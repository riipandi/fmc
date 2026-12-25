//! The file tree's keys and worker events, on the UI thread.

use std::path::{Path, PathBuf};

use fmc::diff::Marks;
use fmc::explorer::{Browser, Expand, Kind, Reveal, Tree};
use fmc::keys::{Action, Focus};
use fmc::text::display_label;

use super::poll::{self, Chain, Tick};
use super::{Model, Pending, Ui, changes, find, folder, gutter, open, preview, reader, remember, watch, write};
use crate::services::{self, Event, fs};
use crate::ui::footer::Message;

/// `Ctrl+.` and `.`: shows or hides dotfiles. The selection falls back as for a removed row, and an open finder walks
/// the folder again.
pub fn toggle_dotfiles(m: &mut Model) {
    let shown = !m.browser.dotfiles();
    m.browser.set_dotfiles(shown);
    find::reindex(m);
    folder::relist(m);
}

/// Runs a list key on the selected row.
pub fn act(m: &mut Model, action: Action) {
    match action {
        Action::Move(delta) => m.browser.move_by(delta as isize),
        Action::MovePage(direction) => m.browser.page(direction > 0),
        Action::Top => m.browser.move_to_edge(false),
        Action::Bottom => m.browser.move_to_edge(true),
        Action::Toggle => activate(m),
        Action::Expand => expand(m),
        Action::Collapse => collapse(m),
        Action::GoUp => go_up(m),
        _ => {}
    }
}

/// Enter: collapse an expanded folder, or open the entry. A file opens with the reader focused, since it was opened
/// to be read; a binary keeps the list (`reader::show_binary`). In compact a folder opens as a page with its table, so
/// Enter shows the table and keeps the folder expanded; `h` collapses it there.
pub fn activate(m: &mut Model) {
    let path = m.browser.selected().to_path_buf();
    let page = m.compact() && is_folder(m, &path);
    if m.browser.tree.is_expanded(&path) && !page {
        m.browser.tree.collapse(&path);
        m.browser.select(&path);
        return;
    }
    m.focus_reader_on_open = is_file(m, &path) || page;
    open(m, path);
}

/// `s`: marks the selected row and moves down one row, so a run of rows takes one key each. The mark is
/// the browser's, so it survives scrolling and collapse.
pub fn toggle_mark(m: &mut Model) {
    let Some(entry) = m.browser.selected_entry() else { return };
    m.browser.toggle_mark(&entry.path);
    m.browser.move_by(1);
}

/// `]` and `[`: the list moves by the settings' sidebar jump.
pub fn jump(m: &mut Model, step: i8) {
    let rows = isize::try_from(m.sidebar_jump).unwrap_or(isize::MAX);
    m.browser.move_by(rows * isize::from(step));
}

/// A click on the focused list: a folder toggles as Enter does; a file is only selected, because only Enter opens one.
pub fn click(m: &mut Model) {
    let file = is_file(m, m.browser.selected());
    if !file {
        activate(m);
    }
}

/// A row in the tree that is a file, not a folder. A row the tree does not know (a finder's flat row) is not a file.
pub fn is_file(m: &Model, path: &Path) -> bool {
    m.browser.tree.entry(path).is_some_and(|entry| entry.kind != Kind::Directory)
}

/// A row in the tree that is a folder. A link to a folder is not one: it is listed as a file is. Since v0.16.0.
pub fn is_folder(m: &Model, path: &Path) -> bool {
    m.browser.tree.entry(path).is_some_and(|entry| entry.kind == Kind::Directory)
}

/// `l` and Right: expand a folder; on an expanded folder with children, step into the first one. A file takes no key:
/// only Enter opens one.
fn expand(m: &mut Model) {
    let path = m.browser.selected().to_path_buf();
    if is_file(m, &path) {
        return;
    }
    if m.browser.tree.is_expanded(&path) {
        let at = m.browser.selected_index();
        let has_children = match (m.browser.row(at), m.browser.row(at + 1)) {
            (Some(row), Some(next)) => next.depth > row.depth,
            _ => false,
        };
        if has_children {
            m.browser.move_by(1);
        }
        return;
    }
    open(m, path);
}

/// `h`, Left, Backspace: collapse an expanded folder, or go to the parent row (a top-level row has none).
fn collapse(m: &mut Model) {
    let path = m.browser.selected().to_path_buf();
    if m.browser.tree.is_expanded(&path) {
        m.browser.tree.collapse(&path);
        m.browser.select(&path);
        return;
    }
    if let Some(parent) = m.browser.tree.parent_row(&path) {
        m.browser.select(&parent);
    }
}

/// `-`: the folder above becomes the root, and the old root stays expanded and selected.
fn go_up(m: &mut Model) {
    let root = m.browser.tree.root().to_path_buf();
    let Some(parent) = root.parent().map(Path::to_path_buf) else {
        m.message = Some(Message { text: "Already at the top of the file system.".into(), error: false });
        return;
    };
    // A new tree shows dotfiles again, so the session's choice is carried over: it is not a property of the root.
    let dotfiles = m.browser.dotfiles();
    let height = m.browser.height();
    m.browser = Browser::new(Tree::new(parent.clone()));
    m.browser.set_height(height);
    m.browser.set_dotfiles(dotfiles);
    // The branch belongs to the root it was read for: a stale one never shows until the next poll answers.
    m.branch = None;
    m.pending = Some(Pending { target: root, expand: true, open: false });
    list(m, parent);
    refresh_marks(m);
}

/// Opens an entry: a folder expands, and a file is read; both off the UI thread when they are not in memory. One
/// open runs at a time: another is refused until it finishes.
/// Opens an entry from the tree; the place left is recorded for the jump history first.
pub fn open(m: &mut Model, path: PathBuf) {
    m.jumps.leave(reader::here(m));
    open_entry(m, path);
}

/// Opens an entry without recording the place left: the open itself, or a jump that is already in the history.
pub fn open_entry(m: &mut Model, path: PathBuf) {
    match m.browser.tree.expand(&path) {
        Expand::Ready => {
            m.browser.select(&path);
            folder_opened(m, &path);
        }
        Expand::NeedsListing if m.loading => {
            m.message = Some(Message { text: "Still loading. Try again when it finishes.".into(), error: false });
        }
        Expand::NeedsListing => {
            m.loading = true;
            m.message = Some(Message { text: "Loading…".into(), error: false });
            let parents = m.browser.tree.ancestors(&path);
            let work = path.clone();
            let settings = m.settings.values.clone();
            services::spawn(&m.proxy, move || Event::Opened {
                path: work.clone(),
                result: fs::open(&work, &parents, &settings),
            });
        }
        Expand::Missing => {}
    }
}

/// A folder just opened takes the focus to the list, since there is nothing to read. An open that came from the table
/// (`focus_reader_on_open`) keeps the focus in the reader, which shows the folder's table. Since v0.18.0.
fn folder_opened(m: &mut Model, path: &Path) {
    m.message = None;
    if std::mem::take(&mut m.focus_reader_on_open) {
        m.focus = Focus::Reader;
        super::folder::list(m, path.to_path_buf());
    } else {
        m.focus = Focus::List;
    }
}

/// An error goes to the footer and to the reader's header notice.
pub fn show_error(m: &mut Model, text: &str) {
    let text = display_label(text);
    m.message = Some(Message { text: text.clone(), error: true });
    m.notice = Some(text);
}

/// Lists a folder for the tree; the result comes back as `Event::Listed`.
pub fn list(m: &mut Model, folder: PathBuf) {
    let parents = m.browser.tree.ancestors(&folder);
    let work = folder.clone();
    let settings = m.settings.values.clone();
    services::spawn(&m.proxy, move || Event::Listed {
        path: work.clone(),
        result: fs::list(&work, &parents, &settings),
    });
}

/// Lists `folder` again, then reveals `target` in it: a write changed the folder, so its listing is stale, and the
/// result is selected, as `app/write.rs` asks.
pub fn relist_to(m: &mut Model, folder: PathBuf, target: PathBuf) {
    m.pending = Some(Pending { target, expand: false, open: false });
    list(m, folder);
}

/// Asks git for the marks of the browsed folder; the result comes back as `Event::Marks`.
pub fn refresh_marks(m: &mut Model) {
    let root = m.browser.tree.root().to_path_buf();
    let work = root.clone();
    services::spawn(&m.proxy, move || Event::Marks { root: work.clone(), result: services::git::marks(&work) });
}

/// Applies a worker's event on the UI thread.
pub fn apply(m: &mut Model, ui: &Ui, event: &Event) {
    match event {
        Event::Indexing { session, files } => find::indexing(m, *session, *files),
        Event::Indexed { session, index } => find::indexed(m, *session, index.clone()),
        Event::ScanDue { session, scan } => find::scan_due(m, *session, *scan),
        Event::Searched { session, scan, progress } => find::searched(m, *session, *scan, progress.clone()),
        Event::Previewed { session, request, result } => find::previewed(m, *session, *request, result.clone()),
        Event::ChangesListed { session, result } => changes::listed(m, *session, result.clone()),
        Event::ChangesPatched { session, request, stamp, result } => {
            changes::patched(m, *session, *request, stamp.clone(), result.clone())
        }
        Event::DiffPolled { session, result } => changes::polled(m, *session, result.clone()),
        Event::BrowsePolled { root, chain, folders, git, document } => {
            if *chain {
                let base = poll::interval(&m.settings.values);
                let elapsed = m.browse_started.take().map_or(base, |started| started.elapsed());
                m.ticks.push(Tick { chain: Chain::Browse, delay: poll::backoff(elapsed, base) });
            }
            if root == m.browser.tree.root() {
                for (path, entries) in folders {
                    m.browser.refreshed(path, entries.clone());
                }
                if let Some(services::poll::Git { marks, branch }) = git {
                    if let Ok(listing) = marks {
                        m.in_repo = listing.is_some();
                        let next = listing.clone().map_or_else(Default::default, Marks::new);
                        if next != m.marks {
                            m.marks = next;
                        }
                    }
                    m.branch = branch.clone();
                }
            }
            if let Some((path, reread)) = document {
                reader::reread(m, ui, path, reread.clone());
            }
        }
        Event::Watched { paths, rescan } => watch::changed(m, paths, *rescan),
        Event::WatchFailed { message } => watch::fall_back(m, message),
        Event::Registered { settled, result } => watch::registered(m, settled, result),
        Event::Repository { root, dirs } => watch::repository(m, root, dirs.clone()),
        Event::Listed { path, result } => match result {
            Ok(entries) => {
                m.browser.listed(path, entries.clone());
                advance(m);
            }
            Err(text) => {
                m.pending = None;
                show_error(m, text);
            }
        },
        Event::Selected { path, result } => preview::read(m, ui, path, result),
        Event::Database { path, generation, answer } => super::database::answer(m, path, *generation, answer),
        Event::Headers { path, serial, headers } => super::picture::apply(m, ui, path, *serial, headers),
        Event::Picture { path, result } => super::picture::opened(m, ui, path, result),
        Event::Reread { path, result } => reader::reread(m, ui, path, result.clone()),
        Event::PictureBytes { path, modified, result } => super::picture::decoded(ui, path, *modified, result),
        Event::Opened { path, result } => {
            m.loading = false;
            match result {
                Ok(fs::Opened::Folder(entries)) => {
                    m.browser.listed(path, entries.clone());
                    m.browser.select(path);
                    folder_opened(m, path);
                }
                Ok(fs::Opened::Text { document, stamp }) => {
                    reader::show_text(m, ui, path, document.clone(), stamp.clone())
                }
                Ok(fs::Opened::Image { info, bytes }) => reader::show_image(m, ui, path, info.clone(), bytes),
                Ok(fs::Opened::Binary { size, refusal }) => reader::show_binary(m, path, *size, *refusal),
                Ok(fs::Opened::Database { size }) => super::database::show(m, path, *size),
                Ok(fs::Opened::Lossy { document, size }) => reader::show_lossy(m, ui, path, document.clone(), *size),
                Err(text) => {
                    m.focus_reader_on_open = false;
                    m.restore = None;
                    m.focus = Focus::List;
                    show_error(m, text);
                }
            }
        }
        Event::Marks { root, result } => {
            if let (true, Ok(listing)) = (root == m.browser.tree.root(), result) {
                m.in_repo = listing.is_some();
                m.marks = listing.clone().map_or_else(Default::default, Marks::new);
            }
        }
        Event::Signed { path, serial, result } => gutter::apply(m, path, *serial, result),
        Event::Written { kind, source, result } => write::written(m, *kind, source, result.clone()),
        // `app/settings.rs` answers it: a refused save takes a colour back, which needs the UI.
        Event::SettingsSaved { .. } => {}
        Event::StateSaved { result } => remember::saved(m, result),
        Event::Launched { done, result } => open::launched(m, done, result),
        Event::Apps { target, result } => open::listed(m, target, result),
        Event::Block { path, index, result } => super::hex::block(m, path, *index, result),
        Event::HexFound { path, search, result } => super::hex::found(m, path, *search, result),
        Event::FolderRows { path, generation, result } => preview::folder_read(m, path, *generation, result),
        Event::FolderCounted { path, generation, counts } => folder::counted(m, path, *generation, counts),
        Event::FolderProgress { path, generation, count } => folder::progress(m, path, *generation, *count),
        Event::FolderSlow { path, generation } => folder::slow(m, path, *generation),
        Event::BulkRenamed { changes, result } => super::bulk::renamed(m, changes, result),
        Event::BulkCreated { folder, result } => super::bulk::created(m, folder.clone(), result),
    }
}

/// Reveals `target`: the folders above it are listed and expanded, the folder itself too when `expand`, then `target`
/// is selected and opened when `open`.
pub fn reveal(m: &mut Model, target: PathBuf, expand: bool, open: bool) {
    m.pending = Some(Pending { target, expand, open });
    advance(m);
}

/// Moves a pending reveal (startup on a file, going up) one step: list the next folder, or finish by selecting
/// the target, expanding it first when going up.
fn advance(m: &mut Model) {
    let Some(pending) = m.pending.take() else { return };
    let target = pending.target.clone();
    match m.browser.tree.reveal(&target) {
        Reveal::Need(folder) => {
            m.pending = Some(pending);
            list(m, folder);
        }
        Reveal::Done | Reveal::Outside => {
            if pending.expand && m.browser.tree.expand(&target) == Expand::NeedsListing {
                m.pending = Some(pending);
                list(m, target);
                return;
            }
            m.browser.select(&target);
            if pending.open {
                m.focus_reader_on_open = true;
                open(m, target);
            }
        }
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
