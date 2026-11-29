//! The folder menu: the context menu for a folder, opened where no row is. The folder table's empty area and its `..` line
//! open it, `Space` does on the `..` line, and the sidebar's empty area opens it for the browsed root. Its acts run on the
//! folder it was opened on, not on a row, so New file and Paste land there. Since v0.19.0.

use std::path::Path;

use fmc::explorer::folder::{Sort, SortBy};
use fmc::explorer::relative;
use fmc::settings::FILE_MANAGER_NAME;
use opentui::prelude::*;

use super::write::{self, Act, Task};
use super::{Model, Ui, folder, open, tree};
use crate::ui::footer::Message;

/// The folder menu's rows, each with its label and whether it can act. The table's menu sorts its rows; the sidebar's
/// shows the dotfiles in their place. Since v0.19.0.
fn rows(m: &Model, table: bool) -> Vec<(Act, String, bool)> {
    let clipped = m.clipboard.as_ref().map_or(0, |clip| clip.paths.len());
    let paste = if clipped > 1 { format!("Paste {clipped} items") } else { "Paste".into() };
    let mut rows = vec![
        (Act::NewFile, "New file…".into(), true),
        (Act::NewFolder, "New folder…".into(), true),
        (Act::Paste, paste, clipped > 0),
    ];
    rows.push((Act::SelectAll, "Select all".into(), true));
    if table {
        for (by, label) in [
            (SortBy::Name, "Sort by name"),
            (SortBy::Size, "Sort by size"),
            (SortBy::Modified, "Sort by modified time"),
            (SortBy::Extension, "Sort by extension"),
        ] {
            rows.push((Act::SortBy(Sort { by, desc: false }), label.into(), true));
        }
    } else {
        let dotfiles = if m.browser.dotfiles() { "Hide dotfiles" } else { "Show dotfiles" };
        rows.push((Act::ShowDotfiles, dotfiles.into(), true));
    }
    // The open actions come before the copy-path items, which the menu sets apart with a rule.
    rows.extend([
        (Act::Reveal, format!("Show in {FILE_MANAGER_NAME}"), true),
        (Act::Editor, "Open Folder in Editor".into(), true),
        (Act::CopyRelative, "Copy Relative Path".into(), true),
        (Act::CopyFull, "Copy Full Path".into(), true),
    ]);
    rows
}

/// The table's folder menu at `cell`, for the folder the table shows. Since v0.19.0.
pub fn open_table(m: &mut Model, cell: (u16, u16)) {
    let Some(folder) = m.shown.folder().map(|shown| shown.path.clone()) else { return };
    show(m, cell, folder, true);
}

/// The sidebar's folder menu at `cell`, for the browsed root. Since v0.19.0.
pub fn open_sidebar(m: &mut Model, cell: (u16, u16)) {
    let root = m.browser.tree.root().to_path_buf();
    show(m, cell, root, false);
}

/// `Space` on the table's `..` line: the table's folder menu, at the cell the cursor's line is on. Since v0.19.0.
pub fn open_at_cursor(m: &mut Model) {
    let cell = write::anchor(m);
    open_table(m, cell);
}

/// Opens the folder menu for `folder` at `cell`. Since v0.19.0.
fn show(m: &mut Model, cell: (u16, u16), folder: std::path::PathBuf, table: bool) {
    let rows = rows(m, table);
    let acts = rows.iter().map(|(act, ..)| *act).collect();
    write::show(m, cell, &rows, Task::Folder { acts, folder });
}

/// Carries out one row of the folder menu on `folder`. Each act reaches the folder the menu was opened on, so a new entry
/// is made in it and a path is the folder's. Since v0.19.0.
pub fn start(app: &App, m: &mut Model, ui: &Ui, act: Act, folder: &Path) {
    match act {
        Act::NewFile | Act::NewFolder => write::name_dialog(m, ui, act == Act::NewFolder, folder.to_path_buf()),
        Act::Paste => write::paste_into(m, folder.to_path_buf()),
        Act::SelectAll if m.table_focus() => folder::select_all(m),
        Act::SelectAll => {
            let paths: Vec<_> = m.browser.tree.rows().iter().map(|row| row.entry.path.clone()).collect();
            m.browser.add_marks(paths);
        }
        Act::SortBy(sort) => folder::sort(m, sort),
        Act::ShowDotfiles => tree::toggle_dotfiles(m),
        Act::CopyRelative => copy(app, m, &relative_text(m, folder)),
        Act::CopyFull => copy(app, m, &folder.to_string_lossy()),
        Act::Reveal => open::reveal_path(m, folder),
        Act::Editor => open::editor_at(m, folder),
        _ => {}
    }
}

/// A folder's path under the browsed root, with `.` for the root itself. Since v0.19.0.
fn relative_text(m: &Model, folder: &Path) -> String {
    let text = relative(m.browser.tree.root(), folder);
    if text.is_empty() { ".".into() } else { text }
}

/// Copies `text` through the terminal's clipboard, and says so in the footer. Since v0.19.0.
fn copy(app: &App, m: &mut Model, text: &str) {
    m.message = Some(if app.copy_to_clipboard(text) {
        Message { text: "Copied path.".into(), error: false }
    } else {
        Message { text: super::scroll::COPY_FAILED.into(), error: true }
    });
}

#[cfg(test)]
#[path = "folder_menu_tests.rs"]
mod tests;
