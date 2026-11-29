//! The folder view on the UI thread: a selected folder's rows, shown as a table in the reader. The listing and the `items`
//! counts run on workers. Each answer carries the listing's generation, and an answer for an older listing is dropped, so
//! a late count never fills a table that has moved on. Since v0.16.0.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fmc::explorer::folder::{Column, Row, column_widths, fit, items_text, summary};
use fmc::explorer::relative;
use fmc::keys::Action;
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::theme::Palette;

use super::reader::Shown;
use super::{Model, Ui};
use crate::services::{self, Event, fs};
use crate::ui::folder as table;
use crate::ui::styled::Measure;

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
    services::spawn(&m.proxy, move || Event::FolderRows {
        result: fs::folder_rows(&path, &settings, dotfiles, first),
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
/// the table already shows keeps its scroll row, so a file event re-lists the table where it was. Since v0.16.0.
pub fn show(m: &mut Model, path: &Path, generation: u64, listing: fs::Listing) {
    m.message = None;
    m.notice = None;
    m.search = None;
    m.restore = None;
    let columns = m.settings.values.folder_columns.clone();
    let top = m.shown.folder().filter(|folder| folder.path == path).map_or(0, |folder| folder.top);
    let mut folder = Folder::new(path, generation, listing, columns);
    folder.top = top;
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
    let Shown::Folder(folder) = &mut m.shown else { return None };
    // The header, its rule, and the summary take three lines, so the rows take the rest.
    folder.viewport = viewport.saturating_sub(3);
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
    let kept = fit(&folder.widths, width);
    let marks = &m.marks;
    let mark = |row: &Row| marks.mark(&relative(&root, &folder.path.join(&row.name)), p);
    let ignored = |row: &Row| marks.is_ignored(&relative(&root, &folder.path.join(&row.name)));
    let decor = table::Decor { icons, mark: &mark, ignored: &ignored };
    let mut lines = table::lines(
        &folder.rows[folder.top..end],
        &folder.columns[..kept],
        &folder.widths[..kept],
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

/// The reader's scroll keys on the table, by rows, as the hex view takes them. Since v0.16.0.
pub fn motion(m: &mut Model, action: Action) {
    let Some(folder) = shown_mut(m) else { return };
    let viewport = folder.viewport.max(1) as f64;
    match action {
        Action::Scroll(rows) => folder.scroll(rows as isize),
        Action::Page(direction) => folder.scroll((f64::from(direction) * PAGE * viewport).round() as isize),
        Action::HalfPage(direction) => folder.scroll((f64::from(direction) * HALF_PAGE * viewport).round() as isize),
        Action::Top => folder.set_row(0),
        Action::Bottom => folder.set_row(usize::MAX),
        _ => {}
    }
}

/// A wheel step or a bar drag: `rows` down (up when negative). Since v0.16.0.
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

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
