//! The folder table's filter: `f` opens its line, the rows narrow to the names the text matches, and Enter and Esc
//! keep or clear it. The filter is kept per folder for the session (`Model::folder_filters`), and `Y` copies a row's
//! name. Since v0.19.0.

use super::*;

/// `f` on the table: opens the filter's line, with the folder's filter already in it. Since v0.19.0.
pub fn open_filter(m: &mut Model) {
    let Some(path) = m.shown.folder().map(|folder| folder.path.clone()) else { return };
    let text = m.folder_filters.get(&path).cloned().unwrap_or_default();
    m.folder_filter = Some(Line::with_text(&text));
}

/// Whether the shown table keeps a filter, which narrows its rows. Since v0.19.0.
pub fn filter_active(m: &Model) -> bool {
    m.shown.folder().is_some_and(|folder| m.folder_filters.contains_key(&folder.path))
}

/// A key while the filter's line is open: the field edits and the typed text work at its caret, and the rows narrow as
/// the text changes. Enter and Esc close the line and keep the filter; a second Esc on the table clears it. Since v0.19.0.
pub fn filter_key(m: &mut Model, key: Key<'_>) {
    if matches!(key.name, "escape" | "return") {
        m.folder_filter = None;
        return;
    }
    if let Some(line) = m.folder_filter.as_mut() {
        if let Some(edit) = edit_of(key) {
            line.edit(edit);
        } else if key.name == "left" {
            line.left();
        } else if key.name == "right" {
            line.right();
        } else if is_text(key.text) {
            line.insert(key.text);
        }
    }
    let text = m.folder_filter.as_ref().map(|line| line.text().to_owned()).unwrap_or_default();
    set_filter(m, &text);
}

/// A second Esc on the table: clears the filter, so every row shows again. Since v0.19.0.
pub fn clear_filter(m: &mut Model) {
    let Some(path) = m.shown.folder().map(|folder| folder.path.clone()) else { return };
    m.folder_filters.remove(&path);
    apply_filter(m);
}

/// Keeps `text` as the shown folder's filter, which an empty text clears, and narrows the table to it. Since v0.19.0.
fn set_filter(m: &mut Model, text: &str) {
    let Some(path) = m.shown.folder().map(|folder| folder.path.clone()) else { return };
    if text.trim().is_empty() {
        m.folder_filters.remove(&path);
    } else {
        m.folder_filters.insert(path, text.to_owned());
    }
    apply_filter(m);
}

/// Narrows the shown table to its folder's filter, and keeps the cursor on its row when that row still shows. Since
/// v0.19.0.
fn apply_filter(m: &mut Model) {
    let filter = m.shown.folder().and_then(|folder| m.folder_filters.get(&folder.path)).cloned().unwrap_or_default();
    let matching = m.matching;
    if let Shown::Folder(folder) = &mut m.shown {
        folder.refilter(&filter, matching);
    }
    remember(m);
}

/// The indices into `rows` of the rows a filter keeps by name, in order. The matching is the finder's, in the order
/// `find_mode` sets, and an empty filter keeps every row. The finder's list cap does not apply: every matching row shows.
/// `cache` holds the rows' name index: it is built by the first filter of a listing and kept with the folder, so a key
/// only matches. Since v0.19.0.
pub(super) fn filtered(rows: &[Row], cache: &mut Option<Vec<Indexed>>, filter: &str, matching: Matching) -> Vec<usize> {
    if filter.trim().is_empty() {
        return (0..rows.len()).collect();
    }
    let index = cache.get_or_insert_with(|| {
        rows.iter()
            .map(|row| Indexed::new(Entry { name: row.name.clone(), path: PathBuf::new(), kind: kind_of(row) }))
            .collect()
    });
    let names: HashSet<&str> =
        matches_all(index, filter, matching).entries.iter().map(|found| found.entry.name.as_str()).collect();
    (0..rows.len()).filter(|&at| names.contains(rows[at].name.as_str())).collect()
}

/// The name `Y` copies: the table's cursor row when the table has the focus, or else the sidebar's selected entry.
/// Since v0.19.0.
pub fn name_text(m: &Model) -> Option<String> {
    if m.table_focus() {
        return cursor_entry(m).map(|entry| entry.name);
    }
    m.browser.selected().file_name().map(|name| name.to_string_lossy().into_owned())
}
