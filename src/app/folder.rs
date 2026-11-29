//! The folder view on the UI thread: a selected folder's rows, shown as a table in the reader. The listing and the `items`
//! counts run on workers. Each answer carries the listing's generation, and an answer for an older listing is dropped, so
//! a late count never fills a table that has moved on. The table has a cursor, which its keys move and Enter acts on, and
//! a visual range (`V`) that marks its rows when it ends. Since v0.16.0.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fmc::explorer::folder::{Column, Row, Sort, column_widths, fit, items_text, sort_rows, summary};
use fmc::explorer::relative;
use fmc::explorer::{Entry, Kind};
use fmc::keys::{Action, Focus};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::theme::Palette;

use super::reader::Shown;
use super::{Model, Ui, tree};
use crate::services::{self, Event, fs};
use crate::ui::folder as table;
use crate::ui::styled::Measure;

/// The most rows a sort reorders in memory. A longer folder is listed again on a worker, which sorts it, so the table
/// does not hold the UI thread for a long sort. Since v0.18.0.
pub const SORT_ON_WORKER: usize = 5_000;

/// The first screen row of the table's rows: the header and its rule sit above them, under the reader's header.
/// Since v0.18.0.
pub const ROWS_TOP: usize = crate::ui::tree::LIST_TOP as usize + 2;

/// A folder shown as a table: its rows, the columns they were listed with, and the scroll position and counts the table
/// keeps. Since v0.16.0.
#[derive(Debug)]
pub struct Folder {
    pub path: PathBuf,
    /// The listing's generation (`Model::folder_generation`), which the workers' answers carry.
    pub generation: u64,
    pub rows: Vec<Row>,
    /// The entries the listing hid (the noise list and the dotfiles choice), which the summary counts.
    pub hidden: usize,
    /// The columns the listing was made with, in display order, and each one's width over the rows.
    columns: Vec<Column>,
    widths: Vec<usize>,
    /// The first row the table shows, and the rows the last paint showed.
    top: usize,
    viewport: usize,
    /// The row the table's keys act on, an index into `rows`. Since v0.18.0.
    cursor: usize,
    /// Whether the cursor moved since the last paint, so the paint scrolls to it; a wheel step does not move it. Since
    /// v0.18.0.
    follow: bool,
    /// The row a visual range started on, by path, until the range is marked. Since v0.18.0.
    visual: Option<PathBuf>,
    /// The rows whose `items` count has been asked for in this listing, so each row is asked once.
    asked: HashSet<usize>,
}

impl Folder {
    pub fn new(path: &Path, generation: u64, listing: fs::Listing, columns: Vec<Column>) -> Self {
        let widths = column_widths(&columns, &listing.rows);
        Self {
            path: path.to_path_buf(),
            generation,
            rows: listing.rows,
            hidden: listing.hidden,
            columns,
            widths,
            top: 0,
            viewport: 0,
            cursor: 0,
            follow: false,
            visual: None,
            asked: HashSet::new(),
        }
    }

    /// Puts row `row` at the top, as far as the last screen allows. Since v0.16.0.
    fn set_row(&mut self, row: usize) {
        self.top = row.min(self.rows.len().saturating_sub(self.viewport));
    }

    fn scroll(&mut self, rows: isize) {
        self.set_row(self.top.saturating_add_signed(rows));
    }

    /// Moves the cursor to `index` (clamped to the rows), and asks the next paint to show it. Since v0.18.0.
    fn set_cursor(&mut self, index: usize) {
        self.cursor = index.min(self.rows.len().saturating_sub(1));
        self.follow = true;
    }

    /// The widths the header needs: a column the table is ordered by takes its arrow as well. Since v0.18.0.
    fn header_widths(&self, sort: Sort) -> Vec<usize> {
        self.columns
            .iter()
            .zip(&self.widths)
            .map(
                |(column, &width)| {
                    if sort.marks(Some(*column)) { width.max(column.name().chars().count() + 2) } else { width }
                },
            )
            .collect()
    }

    /// Scrolls the rows so the cursor is on the screen, at the edge it passed. Since v0.18.0.
    fn show_cursor(&mut self) {
        if self.cursor < self.top {
            self.top = self.cursor;
        } else if self.viewport > 0 && self.cursor >= self.top + self.viewport {
            self.top = self.cursor + 1 - self.viewport;
        }
        self.set_row(self.top);
    }

    /// The names of the rows in the visual range: from its start to the cursor, both included. Since v0.18.0.
    fn range(&self) -> HashSet<String> {
        let Some(anchor) = &self.visual else { return HashSet::new() };
        let Some(start) = self.rows.iter().position(|row| self.path.join(&row.name) == *anchor) else {
            return HashSet::new();
        };
        let (low, high) = (start.min(self.cursor), start.max(self.cursor));
        self.rows.get(low..=high).map_or_else(HashSet::new, |rows| rows.iter().map(|row| row.name.clone()).collect())
    }
}

/// Lists a selected folder for the table, on a worker; the answer comes back as `Event::FolderRows`. A new listing takes
/// the next generation, so an answer for the one before is dropped. The rows of the first screen are counted with the
/// listing; the rest are counted as the table scrolls to them. Since v0.16.0.
pub fn list(m: &mut Model, path: PathBuf) {
    m.folder_generation += 1;
    let generation = m.folder_generation;
    let settings = m.settings.values.clone();
    let dotfiles = m.browser.dotfiles();
    let first = 0..m.viewport;
    let sort = m.folder_sort;
    services::spawn(&m.proxy, move || Event::FolderRows {
        result: fs::folder_rows(&path, &settings, dotfiles, first, sort),
        path,
        generation,
    });
}

/// The shown table lists its folder again, as the dotfiles choice changed. The old rows stay until the answer comes. Since v0.16.0.
pub fn relist(m: &mut Model) {
    let Some(path) = m.shown.folder().map(|folder| folder.path.clone()) else { return };
    list(m, path);
}

/// Shows a folder's listing as the table. The reader's notice and search go, as a file's do. A listing of the folder
/// the table already shows keeps its scroll row and its visual range, so a file event re-lists the table where it was.
/// The cursor goes back to the row the folder's last visit left it on, or to the first row. Since v0.16.0.
pub fn show(m: &mut Model, path: &Path, generation: u64, listing: fs::Listing) {
    m.message = None;
    m.notice = None;
    m.search = None;
    m.restore = None;
    m.browser.keep_marks_in(path.to_path_buf());
    let columns = m.settings.values.folder_columns.clone();
    let (top, visual) = match m.shown.folder().filter(|folder| folder.path == path) {
        Some(folder) => (folder.top, folder.visual.clone()),
        None => (0, None),
    };
    let mut folder = Folder::new(path, generation, listing, columns);
    folder.top = top;
    folder.visual = visual;
    let remembered = m.folder_cursors.get(path).and_then(|name| folder.rows.iter().position(|row| row.name == *name));
    folder.cursor = remembered.unwrap_or(0);
    m.shown = Shown::Folder(Box::new(folder));
}

/// The `items` counts a worker read for the table's rows, as each row's index and count. An answer for another folder or
/// an older listing is dropped. The items column grows to the widest count it now holds. Since v0.16.0.
pub fn counted(m: &mut Model, path: &Path, generation: u64, counts: &[(usize, Option<usize>)]) {
    let Shown::Folder(folder) = &mut m.shown else { return };
    if folder.path.as_path() != path || folder.generation != generation {
        return;
    }
    for &(index, count) in counts {
        if let Some(row) = folder.rows.get_mut(index) {
            row.items = count;
        }
    }
    if let Some(at) = folder.columns.iter().position(|column| *column == Column::Items) {
        let widest = counts.iter().filter_map(|&(_, count)| count).map(|n| items_text(Some(n)).chars().count());
        folder.widths[at] = folder.widths[at].max(widest.max().unwrap_or(0));
    }
}

/// Lays the table out for a pane `width` cells wide and `viewport` rows tall, asks for the counts of the folder rows in
/// view, and draws the table's lines. Returns the table's line count (its rows and the header) and its top row, for the
/// bar and the footer, or `None` when no folder shows. Since v0.16.0.
pub fn sync(
    m: &mut Model,
    ui: &Ui,
    width: usize,
    viewport: usize,
    p: &Palette,
    measure: Measure<'_>,
) -> Option<(usize, usize)> {
    let proxy = m.proxy.clone();
    let dotfiles = m.browser.dotfiles();
    let root = m.browser.tree.root().to_path_buf();
    let icons = m.settings.values.icons;
    let sort = m.folder_sort;
    let Shown::Folder(folder) = &mut m.shown else { return None };
    // The header, its rule, and the summary take three lines, so the rows take the rest.
    folder.viewport = viewport.saturating_sub(3);
    if std::mem::take(&mut folder.follow) {
        folder.show_cursor();
    }
    folder.set_row(folder.top);
    let end = (folder.top + folder.viewport).min(folder.rows.len());
    let mut asks = Vec::new();
    for index in folder.top..end {
        let row = &folder.rows[index];
        if row.is_folder() && row.items.is_none() && folder.asked.insert(index) {
            asks.push(index);
        }
    }
    if !asks.is_empty() {
        let paths: Vec<PathBuf> = asks.iter().map(|&index| folder.path.join(&folder.rows[index].name)).collect();
        let (path, generation, settings) = (folder.path.clone(), folder.generation, m.settings.values.clone());
        services::spawn(&proxy, move || Event::FolderCounted {
            counts: asks.iter().copied().zip(fs::count_folders(&paths, &settings, dotfiles)).collect(),
            path,
            generation,
        });
    }
    let widths = folder.header_widths(sort);
    let kept = fit(&widths, width);
    let range = folder.range();
    let (marks, browser) = (&m.marks, &m.browser);
    let mark = |row: &Row| marks.mark(&relative(&root, &folder.path.join(&row.name)), p);
    let ignored = |row: &Row| marks.is_ignored(&relative(&root, &folder.path.join(&row.name)));
    let marked = |row: &Row| range.contains(&row.name) || browser.is_marked(&folder.path.join(&row.name));
    let selected = (folder.cursor >= folder.top && folder.cursor < end).then(|| folder.cursor - folder.top);
    let decor = table::Decor { icons, mark: &mark, ignored: &ignored, marked: &marked, selected, sort };
    let mut lines = table::lines(
        &folder.rows[folder.top..end],
        &folder.columns[..kept],
        &widths[..kept],
        width,
        p,
        &decor,
        measure,
    );
    lines.push(table::summary(&summary(&folder.rows, folder.hidden), width, p, measure));
    ui.folder.show(lines);
    // The header, the rule, and the summary count as lines, so the last row sits above the summary at the bottom.
    Some((folder.rows.len() + 3, folder.top))
}

fn shown_mut(m: &mut Model) -> Option<&mut Folder> {
    match &mut m.shown {
        Shown::Folder(folder) => Some(folder),
        _ => None,
    }
}

impl Folder {
    /// The first row the table shows, which the jump history keeps for a folder. Since v0.18.0.
    pub fn top_row(&self) -> usize {
        self.top
    }
}

/// Remembers the row the cursor is on for its folder, so a return to the folder selects it again. Since v0.18.0.
fn remember(m: &mut Model) {
    if let Shown::Folder(folder) = &m.shown
        && let Some(row) = folder.rows.get(folder.cursor)
    {
        m.folder_cursors.insert(folder.path.clone(), row.name.clone());
    }
}

/// The table's motions: the scroll keys move the cursor, by rows, a page, or to an end. Since v0.18.0.
pub fn motion(m: &mut Model, action: Action) {
    let Some(folder) = shown_mut(m) else { return };
    let viewport = folder.viewport.max(1) as f64;
    let last = folder.rows.len().saturating_sub(1) as isize;
    let cursor = folder.cursor as isize;
    let to = match action {
        Action::Scroll(rows) => cursor + rows as isize,
        Action::Page(direction) => cursor + (f64::from(direction) * PAGE * viewport).round() as isize,
        Action::HalfPage(direction) => cursor + (f64::from(direction) * HALF_PAGE * viewport).round() as isize,
        Action::Top => 0,
        Action::Bottom => last,
        _ => return,
    };
    folder.set_cursor(to.clamp(0, last.max(0)) as usize);
    remember(m);
}

/// A click on the table's row at screen line `y` selects it. Since v0.18.0.
pub fn click(m: &mut Model, y: u16) {
    let Some(folder) = m.shown.folder() else { return };
    let Some(view) = usize::from(y).checked_sub(ROWS_TOP) else { return };
    let index = folder.top + view;
    if index >= folder.rows.len() {
        return;
    }
    m.focus = Focus::Reader;
    if let Some(folder) = shown_mut(m) {
        folder.set_cursor(index);
    }
    remember(m);
}

/// A wheel step or a bar drag: `rows` down (up when negative). The cursor stays where it is. Since v0.16.0.
pub fn scroll(m: &mut Model, rows: isize) {
    if let Some(folder) = shown_mut(m) {
        folder.scroll(rows);
    }
}

/// A bar drag to row `row`. Since v0.16.0.
pub fn to_row(m: &mut Model, row: usize) {
    if let Some(folder) = shown_mut(m) {
        folder.set_row(row);
    }
}

/// Enter on the cursor's row: a file opens in the reader and is selected in the sidebar, and a folder is shown in the
/// table and selected and expanded in the sidebar. The table keeps the focus, as the list keeps it on a folder. The place
/// left goes to the jump history first, as `tree::open` records it. Since v0.18.0.
pub fn enter(m: &mut Model) {
    let Some(folder) = m.shown.folder() else { return };
    let Some(row) = folder.rows.get(folder.cursor) else { return };
    let (path, folder_row) = (folder.path.join(&row.name), row.is_folder());
    tree::reveal(m, path, folder_row, true);
}

/// The cursor's row as an entry, the target of a file action on the table. Since v0.18.0.
pub fn cursor_entry(m: &Model) -> Option<Entry> {
    let folder = m.shown.folder()?;
    let row = folder.rows.get(folder.cursor)?;
    let kind = if row.is_folder() {
        Kind::Directory
    } else if row.is_link() {
        Kind::Link
    } else if row.mode & 0o170000 == 0o100000 {
        Kind::File
    } else {
        Kind::Other
    };
    Some(Entry { name: row.name.clone(), path: folder.path.join(&row.name), kind })
}

/// The screen line of the cursor's row, or `None` when no table shows a row. The menu opens there. Since v0.18.0.
pub fn cursor_line(m: &Model) -> Option<u16> {
    let folder = m.shown.folder()?;
    let line = ROWS_TOP + folder.cursor.checked_sub(folder.top)?;
    u16::try_from(line).ok()
}

/// The cursor's path, or `None` when no table shows a row. Since v0.18.0.
pub fn cursor_path(m: &Model) -> Option<PathBuf> {
    cursor_entry(m).map(|entry| entry.path)
}

/// The path the row after the cursor takes, or the one before it when the cursor is on the last row: where the cursor
/// goes once its row is gone. Since v0.18.0.
pub fn successor(m: &Model) -> Option<PathBuf> {
    let folder = m.shown.folder()?;
    let next =
        folder.rows.get(folder.cursor + 1).or_else(|| folder.cursor.checked_sub(1).and_then(|at| folder.rows.get(at)));
    next.map(|row| folder.path.join(&row.name))
}

/// `s` on the table: marks the cursor's row and moves the cursor down one row, as `s` does in the sidebar. Since v0.18.0.
pub fn toggle_mark(m: &mut Model) {
    let Some(path) = cursor_path(m) else { return };
    m.browser.toggle_mark(&path);
    if let Shown::Folder(folder) = &mut m.shown {
        let at = folder.cursor + 1;
        folder.set_cursor(at);
    }
    remember(m);
}

/// Lists the folder again when the table shows it: a file action changed its entries. Since v0.18.0.
pub fn relist_if_shown(m: &mut Model, folder: &Path) {
    if m.shown.folder().is_some_and(|shown| shown.path == folder) {
        list(m, folder.to_path_buf());
    }
}

/// `h` on the table: shows the folder above it. The browsed folder has none here, so the table stays. Since v0.18.0.
pub fn parent(m: &mut Model) {
    let Some(folder) = m.shown.folder() else { return };
    if folder.path == m.browser.tree.root() {
        return;
    }
    let Some(parent) = folder.path.parent().map(Path::to_path_buf) else { return };
    tree::reveal(m, parent, true, true);
}

/// Orders the table by `sort`, the choice the state remembers for the browsed folder. The cursor stays on its row. A
/// folder above `SORT_ON_WORKER` rows is listed again, so the worker sorts it. Since v0.18.0.
pub fn sort(m: &mut Model, sort: Sort) {
    m.folder_sort = sort;
    let Some(folder) = m.shown.folder() else { return };
    if folder.rows.len() > SORT_ON_WORKER {
        let path = folder.path.clone();
        list(m, path);
        return;
    }
    let Shown::Folder(folder) = &mut m.shown else { return };
    let cursor = folder.rows.get(folder.cursor).map(|row| row.name.clone());
    sort_rows(&mut folder.rows, sort);
    folder.cursor = cursor.and_then(|name| folder.rows.iter().position(|row| row.name == name)).unwrap_or(0);
    // The rows moved, so the answers for the old order (their counts, by index) are dropped, and the counts ask again.
    m.folder_generation += 1;
    folder.generation = m.folder_generation;
    folder.asked.clear();
    folder.follow = true;
    remember(m);
}

/// `V`: starts a visual range on the cursor's row. The range ends in `commit`. Since v0.18.0.
pub fn start_visual(m: &mut Model) {
    let Shown::Folder(folder) = &mut m.shown else { return };
    if let Some(row) = folder.rows.get(folder.cursor) {
        folder.visual = Some(folder.path.join(&row.name));
    }
}

/// Whether a visual range is open. Since v0.18.0.
pub fn visual_active(m: &Model) -> bool {
    m.shown.folder().is_some_and(|folder| folder.visual.is_some())
}

/// Whether an action keeps a visual range open: the cursor's motions, the marks of the table, a copy, and a resize. Any
/// other action ends the range first. Since v0.18.0.
pub fn keeps_visual(action: Action) -> bool {
    matches!(
        action,
        Action::Scroll(_)
            | Action::Page(_)
            | Action::HalfPage(_)
            | Action::Top
            | Action::Bottom
            | Action::SelectAll
            | Action::InvertMarks
            | Action::Copy
            | Action::Resize(_)
    )
}

/// A second `V` ends a visual range without marking it. Since v0.18.0.
pub fn cancel_visual(m: &mut Model) {
    if let Shown::Folder(folder) = &mut m.shown {
        folder.visual = None;
    }
}

/// Ends a visual range by marking its rows: the marks are added to the sidebar's set, and none is removed. Since v0.18.0.
pub fn commit_visual(m: &mut Model) {
    let Shown::Folder(folder) = &mut m.shown else { return };
    if folder.visual.is_none() {
        return;
    }
    let names = folder.range();
    folder.visual = None;
    let paths = folder.rows.iter().filter(|row| names.contains(&row.name)).map(|row| folder.path.join(&row.name));
    m.browser.add_marks(paths.collect::<Vec<PathBuf>>());
}

/// `Ctrl+a` on the table: marks every row. Since v0.18.0.
pub fn select_all(m: &mut Model) {
    let Shown::Folder(folder) = &m.shown else { return };
    let paths: Vec<PathBuf> = folder.rows.iter().map(|row| folder.path.join(&row.name)).collect();
    m.browser.add_marks(paths);
}

/// `Ctrl+r` on the table: inverts the mark of every row. Since v0.18.0.
pub fn invert_marks(m: &mut Model) {
    let Shown::Folder(folder) = &m.shown else { return };
    for row in &folder.rows {
        m.browser.toggle_mark(&folder.path.join(&row.name));
    }
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
