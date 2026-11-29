//! Bookmarks and frequent folders. `M` bookmarks the folder under the cursor, `'` picks a bookmark, and `Z` picks a
//! frequent folder; Enter in the picker shows the folder in the table and selects it in the sidebar. The marks belong to
//! the browsed root and live in the state file (`app/remember.rs` saves them). A folder the table shows counts as a visit
//! when it is shown, not when its listing is refreshed. Since v0.19.0.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fmc::explorer::Kind;
use fmc::explorer::relative;
use fmc::overlay::Overlay;
use fmc::picker::{Item, Picker};
use fmc::visits;
use opentui::prelude::*;

use super::{Model, overlay, tree};
use crate::ui::footer::Message;

/// `M`: marks the folder under the cursor, or unmarks it when it is marked. The folder is the table's when the table has
/// the focus, else the sidebar's selected row when it is a folder. Since v0.19.0.
pub fn toggle(m: &mut Model) {
    let root = m.browser.tree.root().to_path_buf();
    let Some(path) = target(m) else {
        m.message = Some(Message { text: "Select a folder to bookmark.".into(), error: true });
        return;
    };
    if path == root || !path.starts_with(&root) {
        m.message =
            Some(Message { text: "Only a folder under the browsed folder can be bookmarked.".into(), error: true });
        return;
    }
    let key = relative(&root, &path);
    let text = if m.remembered_marks.bookmarks.remove(&key) {
        format!("Removed the bookmark on {key}.")
    } else {
        m.remembered_marks.bookmarks.insert(key.clone());
        format!("Bookmarked {key}.")
    };
    m.message = Some(Message { text, error: false });
}

/// `'`: lists the browsed root's bookmarks, by path under the root. Since v0.19.0.
pub fn open_bookmarks(m: &mut Model) {
    let root = m.browser.tree.root().to_path_buf();
    let items: Vec<Item> =
        m.remembered_marks.bookmarks.iter().map(|key| Item { label: key.clone(), path: root.join(key) }).collect();
    if items.is_empty() {
        m.message =
            Some(Message { text: "No bookmarks yet. M bookmarks the folder under the cursor.".into(), error: false });
        return;
    }
    m.overlay = Some(Overlay::Picker(Box::new(Picker::new("Bookmarks", items))));
}

/// `Z`: lists the folders the table has shown under the browsed root, by score, the highest first. Since v0.19.0.
pub fn open_frequent(m: &mut Model) {
    let root = m.browser.tree.root().to_path_buf();
    let ranked = visits::ranked(&m.remembered_marks.visits, now());
    let items: Vec<Item> = ranked.into_iter().map(|(key, _)| Item { path: root.join(&key), label: key }).collect();
    if items.is_empty() {
        m.message =
            Some(Message { text: "No frequent folders yet. Shown folders are counted here.".into(), error: false });
        return;
    }
    m.overlay = Some(Overlay::Picker(Box::new(Picker::new("Frequent folders", items))));
}

/// Enter in the picker: closes it and shows the chosen folder, as Enter does on a folder in the sidebar. Since v0.19.0.
pub fn choose(app: &App, m: &mut Model) {
    let Some(Overlay::Picker(picker)) = m.overlay.as_ref() else { return };
    let Some(item) = picker.chosen().cloned() else { return };
    overlay::close(app, m);
    tree::reveal(m, item.path, true, true);
}

/// Counts a visit to `path` when the table shows it, if it is a folder under the browsed root. The root itself and the
/// folders outside it are not counted. Since v0.19.0.
pub fn visited(m: &mut Model, path: &Path) {
    let root = m.browser.tree.root().to_path_buf();
    if path == root || !path.starts_with(&root) {
        return;
    }
    let key = relative(&root, path);
    visits::record(&mut m.remembered_marks.visits, &key, now());
}

/// The folder `M` marks: the table's shown folder when the table has the focus, or the sidebar's selected row when that is
/// a folder. Since v0.19.0.
fn target(m: &Model) -> Option<PathBuf> {
    if m.table_focus() {
        return m.shown.folder().map(|folder| folder.path.clone());
    }
    m.browser.selected_entry().filter(|entry| entry.kind == Kind::Directory).map(|entry| entry.path)
}

/// The time in Unix seconds, which the visits are weighted by. Since v0.19.0.
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |age| age.as_secs())
}

#[cfg(test)]
#[path = "bookmarks_tests.rs"]
mod tests;
