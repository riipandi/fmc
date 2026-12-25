//! The app's state: `Model`, the values the screens and workers read and write, its plain helpers (the mode, the
//! palette, the key state), and `new_model`, which builds the state a fresh app starts with.

use std::collections::HashMap;
use std::path::PathBuf;

use fmc::diff::{ChangeList, Marks};
use fmc::explorer::folder::Sort;
use fmc::explorer::{Browser, Tree};
use fmc::keys::{Focus, Parser, Screen, State};
use fmc::theme::{DARK, Hex, LIGHT, Mode, ModeChoice, Palette, page_background};
use opentui::prelude::*;

use fmc::line_edit::Line;

use super::{changes, find, poll, reader, remember, settings, tree, write};
use crate::services;
use crate::ui::footer::Message;

/// Where the pointer rests over a list or the folder table, in screen cells, as its last motion left it. A paint shades
/// the row under it. Since v0.19.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hover {
    /// A sidebar row, by its visible line.
    Tree(usize),
    /// A cell of the folder table. `x` counts from the table's left edge and is kept on the header line only, so a motion
    /// along a row is no change.
    Table { x: u16, y: u16 },
}

/// A reveal in progress: list the folders on the way to `target`, then select it. `expand` also opens the target
/// (going up keeps the old root open).
pub(super) struct Pending {
    pub(super) target: PathBuf,
    pub(super) expand: bool,
    /// Read the target once it is revealed (a file on the command line).
    pub(super) open: bool,
}

pub(super) struct Model {
    pub(super) focus: Focus,
    /// The terminal's mode, from its background (`app/theme.rs`).
    pub(super) mode: Mode,
    pub(super) background: Option<String>,
    /// The palettes the settings chose for each mode, and whether `theme_mode` forces one.
    pub(super) dark: Palette,
    pub(super) light: Palette,
    pub(super) choice: ModeChoice,
    pub(super) parser: Parser,
    pub(super) proxy: AppProxy,
    /// The image headers the rendered view's boxes read, shared by the workers (`app/picture.rs`).
    pub(super) pictures: services::picture::Cache,
    pub(super) browser: Browser,
    pub(super) marks: Marks,
    pub(super) pending: Option<Pending>,
    pub(super) shown: reader::Shown,
    /// A file or folder open is in flight; another open is refused.
    pub(super) loading: bool,
    /// Set when the user chooses to read a file: Enter on it in the list, a pick in the finder or on the changes
    /// screen, or the file named on the command line. The next file shown takes it and opens with the reader focused,
    /// since the user chose to read that one; a failed open clears it.
    pub(super) focus_reader_on_open: bool,
    /// Where the cursor was in each database shown this session.
    pub(super) database_places: HashMap<PathBuf, super::database::Places>,
    /// A database's copy waiting for the clipboard: the text with its notice, or why there is none.
    pub(super) database_copy: Option<Result<(String, String), String>>,
    /// Which copy was asked for last. A database's answer to an earlier one is dropped.
    pub(super) copies: u64,
    pub(super) notice: Option<String>,
    /// Where the pointer rests over the sidebar's list or the folder table: a motion sets it, a leave and a key clear it.
    /// Since v0.19.1.
    pub(super) hover: Option<Hover>,
    pub(super) message: Option<Message>,
    /// The newest footer message timer's generation: only that timer may clear the message it armed.
    pub(super) message_generation: u64,
    /// Wrapping, kept across files.
    pub(super) wrap: bool,
    /// The places opened, back and forward.
    pub(super) jumps: fmc::reader::jump::History,
    /// The reader's viewport rows, and the row it last painted, for the motions and the jump history.
    pub(super) viewport: usize,
    pub(super) top: f64,
    /// The place a jump opens at: applied when that file shows.
    pub(super) restore: Option<(PathBuf, usize)>,
    /// The in-file search, while there is one.
    pub(super) search: Option<fmc::reader::search::Search>,
    /// The `file_associations` table (`settings.json`), and the folder fmc opened: a path pattern matches from it.
    pub(super) associations: fmc::reader::associations::Associations,
    pub(super) opened: PathBuf,
    /// The file finder, while it is open.
    pub(super) finder: Option<find::Finder>,
    /// The text hit Enter opened, to show at its line once its file is read.
    pub(super) open_at: Option<find::OpenAt>,
    /// The row the reader scrolls to once its file shows, and the paints left to set it in (`find::OPEN_SCROLL_TRIES`).
    pub(super) pending_top: Option<(usize, u8)>,
    /// The last finder's number; its index worker answers to it.
    pub(super) find_session: u64,
    /// The width the user set with Ctrl+←/→ or a drag; `None` keeps the default.
    pub(super) sidebar: Option<i64>,
    /// Whether the sidebar shows: the 80-column rule and the user's choice (`fmc::layout`).
    pub(super) visibility: fmc::layout::Visibility,
    /// The changes list, kept between visits.
    pub(super) change_list: ChangeList,
    /// The changes screen, while it shows.
    pub(super) changes: Option<changes::Changes>,
    /// The stacked body's scope, view, and context, kept between visits.
    pub(super) diff_options: changes::Options,
    /// The listing in flight, by its session.
    pub(super) changes_load: Option<u64>,
    /// The listing of a reload in flight, by its session (`r`); a reply for it refreshes the open screen.
    pub(super) changes_reload: Option<u64>,
    /// A rebuilt stacked body was at its end: it scrolls to its new end once the frame has measured it.
    pub(super) bottom_pending: bool,
    /// The next polls to schedule, which `poll::schedule` runs after each event.
    pub(super) ticks: Vec<poll::Tick>,
    /// The timers of the browse and changes polls that are waiting to fire, so a new poll interval can cancel them
    /// (`poll::retime`). Since v0.14.0.
    pub(super) browse_timer: Option<opentui::prelude::TimerId>,
    pub(super) diff_timer: Option<opentui::prelude::TimerId>,
    /// When the browse poll in flight started, and the changes poll's, for the back-off.
    pub(super) browse_started: Option<std::time::Instant>,
    pub(super) diff_started: Option<std::time::Instant>,
    /// The file event watches, while they run (`app/watch.rs`); `None` while the browse poll runs instead.
    /// Since v0.16.0.
    pub(super) watch: Option<services::watch::Watch>,
    /// The browse poll runs because file events are off (`app/watch.rs` `fall_back`). Since v0.16.0.
    pub(super) polling: bool,
    /// A registration of the watches is on a worker, and the request the last one settled the watches to. Since v0.16.0.
    pub(super) watch_busy: bool,
    pub(super) watch_asked: Vec<(PathBuf, bool)>,
    /// The git directory of a root, as a worker answered for it, and the root the last question was for.
    /// Since v0.16.0.
    pub(super) repo: Option<(PathBuf, Option<services::git::GitDirs>)>,
    pub(super) repo_asked: Option<PathBuf>,
    /// The last session of a listing; each `d` takes the next.
    pub(super) changes_session: u64,
    /// The file the body scrolls to once it is laid out, and the paints left to lay it out.
    pub(super) diff_jump: Option<(String, u8)>,
    /// An edge drag in progress: the pointer's start column and the sidebar's width then.
    pub(super) drag: Option<(u16, u16)>,
    /// Whether moving the list selection previews the file it selects (`p` turns it off; `settings.json` sets the start).
    pub(super) auto_preview: bool,
    /// Counts the list's moves, so a preview is read only for the newest move (`app/preview.rs`).
    pub(super) preview_generation: u64,
    /// Counts the folder listings the table asks for, so an answer for an older one is dropped (`app/folder.rs`). Since v0.16.0.
    pub(super) folder_generation: u64,
    /// The listing in flight for the folder table, if any: the table is dimmed while it is for another folder. Since
    /// v0.19.0.
    pub(super) folder_load: Option<super::folder::Load>,
    /// The filter each folder's table keeps for the session, by folder path: its text narrows the rows by name. Since
    /// v0.19.0.
    pub(super) folder_filters: HashMap<PathBuf, String>,
    /// The filter's line while it takes the keys, or `None` while it is closed. Since v0.19.0.
    pub(super) folder_filter: Option<Line>,
    /// The bookmarks and visits of the browsed root, as the state file keeps them (`app/bookmarks.rs`). Since v0.19.0.
    pub(super) remembered_marks: fmc::state::Marks,
    /// The row each folder's table last had its cursor on, by name, so a return to the folder selects it again. Since
    /// v0.18.0.
    pub(super) folder_cursors: HashMap<PathBuf, String>,
    /// The order the folder table shows its rows in, remembered per browsed folder. Since v0.18.0.
    pub(super) folder_sort: Sort,
    /// How the finder matches names: `find_mode` in `settings.json` sets the start, and `Ctrl+F` flips it for the run.
    pub(super) matching: fmc::find::Matching,
    /// The rows `]` and `[` move the list by, and the lines they scroll the reader by (`settings.json`).
    pub(super) sidebar_jump: u32,
    pub(super) reader_jump: u32,
    /// Whether the reader marks git changes in its gutter (`settings.json`), and whether the list's root is a repository:
    /// the strip shows only when both hold (`app/gutter.rs`).
    pub(super) git_gutter: bool,
    pub(super) in_repo: bool,
    /// The branch of the browsed root, from the last browse poll (`None` outside a repository).
    pub(super) branch: Option<String>,
    /// Counts each text shown, so a sign answer finds the showing it was asked for (`app/gutter.rs`).
    pub(super) serial: u64,
    /// The `:` command line while it is open, with its caret (`app/command.rs`).
    pub(super) command: Option<Line>,
    /// The terminal's width at the last paint: the tier reads it (`app/pages.rs`).
    pub(super) columns: u16,
    /// The terminal's height at the last paint: a menu that scrolls sizes its window from it (`app/open.rs`).
    pub(super) rows: u16,
    /// The page stack the compact tier draws.
    pub(super) pages: fmc::layout::Pages,
    /// The open context menu or dialog, which takes every key and click until it closes (`app/overlay.rs`).
    pub(super) overlay: Option<fmc::overlay::Overlay>,
    /// The cell a menu opened from the tree is anchored at.
    pub(super) overlay_at: (u16, u16),
    /// What the open menu or dialog is for (`app/write.rs`); a dialog's task is kept while it reports an error.
    pub(super) overlay_task: Option<write::Task>,
    /// The entries `c` or `x` put on the clipboard (`app/write.rs`); cut rows are drawn muted.
    pub(super) clipboard: Option<write::Clip>,
    /// The run on the worker, while one is going: a second write is refused until it ends.
    pub(super) bulk: Option<write::Bulk>,
    /// The Settings page's values, its page while it is open, and its saves (`app/settings.rs`).
    pub(super) settings: settings::Store,
    /// The remembered UI state's file and its pending write (`app/remember.rs`).
    pub(super) saves: remember::Saves,
}

impl Model {
    /// Puts `text` on the clipboard through the terminal, as the newest copy. `false` when the terminal refused it.
    pub(super) fn copy_text(&mut self, app: &App, text: &str) -> bool {
        self.copies += 1;
        app.copy_to_clipboard(text)
    }

    /// The mode in use: the one `theme_mode` forces, or the terminal's.
    pub(super) fn effective(&self) -> Mode {
        match self.choice {
            ModeChoice::Auto => self.mode,
            ModeChoice::Dark => Mode::Dark,
            ModeChoice::Light => Mode::Light,
        }
    }

    /// Whether the dark palette is shown: a `<picture>` takes its dark source then (`reader/images.rs` `target_for`).
    pub(super) fn dark(&self) -> bool {
        self.effective() == Mode::Dark
    }

    pub(super) fn palette(&self) -> &Palette {
        match self.effective() {
            Mode::Dark => &self.dark,
            Mode::Light => &self.light,
        }
    }

    /// The page background: the terminal's tinted, unless a forced mode differs from the terminal's.
    pub(super) fn tint(&self) -> Hex {
        page_background(self.background.as_deref(), self.mode, self.effective(), self.palette().fallback_background)
    }

    /// The folder table has focus: the reader pane shows a folder, or is about to while a selected folder lists. Since
    /// v0.18.0.
    pub(super) fn table_focus(&self) -> bool {
        self.focus == Focus::Reader
            && self.changes.is_none()
            && (self.shown.folder().is_some() || (!self.shown.has_document() && self.selected_folder()))
    }

    /// Whether the selected row is a folder: Tab moves to the table for it, shown or still listing. Since v0.18.0.
    pub(super) fn selected_folder(&self) -> bool {
        tree::is_folder(self, self.browser.selected())
    }

    pub(super) fn key_state(&self) -> State {
        State {
            // The changes keys hold while the body shows, and while the list has focus over a key page.
            screen: if self.changes.is_some() && (self.focus == Focus::List || !self.shown.shows_keys()) {
                Screen::Changes
            } else {
                Screen::Browse
            },
            focus: self.focus,
            reader_ready: self.shown.has_document(),
            previewing: self.shown.previewing(),
            table: self.table_focus(),
            database: self.focus == Focus::Reader && self.shown.database().is_some(),
            // Ctrl+o and Alt+i are left to a prompt: the finder and the search take text.
            typing: self.finder.is_some()
                || self.search.as_ref().is_some_and(|search| search.editing)
                || self.command.is_some(),
        }
    }
}

/// The state a fresh app starts with: the browse root, the startup `pending` reveal, and the empty reader.
pub(super) fn new_model(app: &App, root: PathBuf, pending: Option<Pending>) -> Model {
    Model {
        focus: Focus::List,
        mode: Mode::Dark,
        background: None,
        dark: DARK,
        light: LIGHT,
        choice: ModeChoice::Auto,
        parser: Parser::default(),
        proxy: app.proxy(),
        pictures: Default::default(),
        browser: Browser::new(Tree::new(root.clone())),
        marks: Marks::default(),
        pending,
        shown: reader::Shown::None,
        wrap: false,
        jumps: Default::default(),
        viewport: 0,
        top: 0.0,
        restore: None,
        search: None,
        finder: None,
        open_at: None,
        pending_top: None,
        find_session: 0,
        loading: false,
        focus_reader_on_open: false,
        database_places: HashMap::new(),
        database_copy: None,
        copies: 0,
        notice: None,
        hover: None,
        message: None,
        message_generation: 0,
        sidebar: None,
        visibility: Default::default(),
        drag: None,
        change_list: ChangeList::default(),
        changes: None,
        changes_load: None,
        changes_reload: None,
        changes_session: 0,
        ticks: Vec::new(),
        browse_timer: None,
        diff_timer: None,
        bottom_pending: false,
        browse_started: None,
        diff_started: None,
        watch: None,
        polling: false,
        watch_busy: false,
        watch_asked: Vec::new(),
        repo: None,
        repo_asked: None,
        diff_options: changes::Options::default(),
        diff_jump: None,
        auto_preview: fmc::settings::AUTO_PREVIEW,
        preview_generation: 0,
        folder_generation: 0,
        folder_load: None,
        folder_filters: HashMap::new(),
        folder_filter: None,
        remembered_marks: fmc::state::Marks::default(),
        folder_cursors: HashMap::new(),
        folder_sort: Sort::default(),
        matching: fmc::settings::FIND_MODE,
        sidebar_jump: fmc::settings::SIDEBAR_JUMP,
        reader_jump: fmc::settings::READER_JUMP,
        git_gutter: fmc::settings::GIT_GUTTER,
        in_repo: false,
        branch: None,
        serial: 0,
        command: None,
        columns: app.size().0,
        rows: app.size().1,
        pages: Default::default(),
        overlay: None,
        overlay_at: (0, 0),
        overlay_task: None,
        settings: Default::default(),
        saves: Default::default(),
        clipboard: None,
        bulk: None,
        associations: Default::default(),
        opened: root,
    }
}
