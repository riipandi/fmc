//! The bulk name editor on the page. `Alt+r` opens it with the marked entries' names (or the row's), and `Alt+a` opens it
//! empty to create several entries. A save plans its lines (`fmc::bulk`); a rename then waits for Enter in the review,
//! and the writes run on a worker (`services/bulk.rs`). The entries' marks follow a rename. Since v0.19.0.

use std::path::{Path, PathBuf};

use fmc::bulk::{Change, Editor, Purpose, create_plan, paths_after, rename_plan};
use fmc::overlay::Overlay;
use opentui::prelude::*;

use super::{Model, overlay, write};
use crate::services::bulk::Created;
use crate::services::{self, Event, bulk as writes};
use crate::ui::footer::Message;

/// `Alt+r`: opens the editor with the marked entries' names, one per line in path order, or the row's name when nothing
/// is marked. A name the lines cannot hold as it is refuses the editor, since a save would rename it untouched. Since
/// v0.19.0.
pub fn open_rename(m: &mut Model) {
    let mut paths: Vec<PathBuf> = m.browser.marked().iter().cloned().collect();
    if paths.is_empty() {
        match write::target(m) {
            Some(entry) => paths.push(entry.path),
            None => {
                m.message = Some(Message { text: "Nothing to rename.".into(), error: true });
                return;
            }
        }
    }
    if let Some((path, reason)) = paths.iter().find_map(|path| Some((path, write::rename_refusal(path)?))) {
        m.message = Some(Message { text: format!("{}: {reason}", write::label(path)), error: true });
        return;
    }
    let lines = paths.iter().map(|path| name_of(path)).collect();
    let folder = m.browser.tree.root().to_path_buf();
    m.overlay = Some(Overlay::Editor(Box::new(Editor::new(Purpose::Rename, folder, paths, lines))));
}

/// `Alt+a`: opens the editor empty, in the folder a new file would go to. Since v0.19.0.
pub fn open_create(m: &mut Model) {
    let folder = write::target_folder(m, write::target(m).as_ref());
    m.overlay = Some(Overlay::Editor(Box::new(Editor::new(Purpose::Create, folder, Vec::new(), Vec::new()))));
}

/// Ctrl+s in the editor: plans the lines. A rename shows its review, and a refused plan keeps the lines and says why. A
/// create runs at once, and the editor closes. Since v0.19.0.
pub fn save(app: &App, m: &mut Model) {
    let Some(Overlay::Editor(editor)) = m.overlay.as_mut() else { return };
    let text = editor.lines.lines().to_vec();
    match editor.purpose {
        Purpose::Rename => match rename_plan(&editor.paths, &text) {
            Ok(changes) if changes.is_empty() => editor.notice = Some("No name changed.".into()),
            Ok(changes) => editor.review = Some(changes),
            Err(reason) => editor.notice = Some(reason),
        },
        Purpose::Create => match create_plan(&text) {
            Ok(items) if items.is_empty() => editor.notice = Some("No name to create.".into()),
            Ok(items) => {
                let folder = editor.folder.clone();
                let root = m.browser.tree.root().to_path_buf();
                overlay::close(app, m);
                services::spawn(&m.proxy, move || Event::BulkCreated {
                    result: writes::create(&root, &folder, &items),
                    folder,
                });
            }
            Err(reason) => editor.notice = Some(reason),
        },
    }
}

/// Enter in the review: runs the renames the review shows, on a worker, and closes the editor. Since v0.19.0.
pub fn confirm(app: &App, m: &mut Model) {
    let Some(Overlay::Editor(editor)) = m.overlay.as_ref() else { return };
    let Some(changes) = editor.review.clone() else { return };
    let root = m.browser.tree.root().to_path_buf();
    overlay::close(app, m);
    services::spawn(&m.proxy, move || {
        let result = writes::rename(&root, &changes);
        Event::BulkRenamed { changes, result }
    });
}

/// The answer of a rename batch. On success the marks follow the entries to their new names, and the folders the
/// renames touched are listed again. Since v0.19.0.
pub fn renamed(m: &mut Model, changes: &[Change], result: &Result<usize, String>) {
    match result {
        Ok(count) => {
            m.browser.remove_marks(changes.iter().map(|change| change.path.clone()));
            let paths = paths_after(changes);
            m.browser.add_marks(paths.iter().cloned());
            m.message = Some(Message { text: format!("Renamed {}.", entries(*count)), error: false });
            for folder in folders(&paths) {
                write::relist_shown(m, folder);
            }
        }
        Err(reason) => m.message = Some(Message { text: reason.clone(), error: true }),
    }
}

/// The answer of a create batch: how many it made, and the names it skipped because they were taken. Since v0.19.0.
pub fn created(m: &mut Model, folder: PathBuf, result: &Result<Created, String>) {
    match result {
        Ok(created) => {
            let mut text = format!("Created {}.", entries(created.made.len()));
            if !created.skipped.is_empty() {
                text.push_str(&format!(" Skipped {}, which exist.", created.skipped.join(", ")));
            }
            m.message = Some(Message { text, error: false });
            write::relist_shown(m, folder);
        }
        Err(reason) => m.message = Some(Message { text: reason.clone(), error: true }),
    }
}

/// The distinct folders `paths` are in, in order. Since v0.19.0.
fn folders(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    for folder in paths.iter().filter_map(|path| path.parent()) {
        if !folders.iter().any(|known| known == folder) {
            folders.push(folder.to_path_buf());
        }
    }
    folders
}

/// An entry's name as a line shows it. Since v0.19.0.
fn name_of(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `1 entry` or `N entries`. Since v0.19.0.
fn entries(count: usize) -> String {
    if count == 1 { "1 entry".into() } else { format!("{count} entries") }
}

#[cfg(test)]
#[path = "bulk_tests.rs"]
mod tests;
