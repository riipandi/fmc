//! The folder view on the UI thread: a selected folder's rows, shown as a table in the reader. The listing and the `items`
//! counts run on workers. Each answer carries the listing's generation, and an answer for an older listing is dropped, so
//! a late count never fills a table that has moved on. The table has a cursor, which its keys move and Enter acts on, and
//! a visual range (`V`) that marks its rows when it ends. Below the browsed root its first line is `..`, which shows the
//! parent. Since v0.16.0.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fmc::explorer::folder::{Column, Row, Sort, SortBy, column_widths, details, fit, items_text, sort_rows, summary};
use fmc::explorer::relative;
use fmc::explorer::{Entry, Kind};
use fmc::find::{Indexed, Matching, matches_all};
use fmc::keys::{Action, Focus, Key};
use fmc::line_edit::{Line, edit_of, is_text};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::text::display_label;
use fmc::theme::Palette;

use super::model::Hover;
use super::reader::Shown;
use super::{Model, Ui, tree};
use crate::services::fs::Listing;
use crate::services::{self, Event, fs};
use crate::ui::folder as table;
use crate::ui::styled::Measure;

mod filter;
use filter::filtered;
pub use filter::{clear_filter, filter_active, filter_key, name_text, open_filter};

/// The most rows a sort reorders in memory. A longer folder is listed again on a worker, which sorts it, so the table
/// does not hold the UI thread for a long sort. Since v0.18.0.
pub const SORT_ON_WORKER: usize = 5_000;

/// The first screen row of the table's lines: the header and its rule sit above them, under the reader's header.
/// Since v0.18.0.
pub const ROWS_TOP: usize = crate::ui::tree::LIST_TOP as usize + 2;

/// The screen row of the table's header line, which a click sorts by and a motion over the header reads. Since v0.19.0.
pub const HEADER_LINE: usize = ROWS_TOP - 2;

/// The lines the table takes besides its rows: the header, its rule, a blank line, the two details lines, and the summary.
/// Since v0.19.1.
const TABLE_CHROME: usize = 6;

/// How long a listing runs before the summary says it is still reading. Since v0.19.0.
pub const SLOW_LISTING: Duration = Duration::from_millis(150);

/// Two clicks on one line this close together are a double-click, which opens the row as Enter does. Since v0.19.0.
pub const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// The entries a listing reads between two progress events. Since v0.19.0.
const PROGRESS_EVERY: usize = 256;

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
    /// Whether the `..` line leads the table: the folder is below the browsed root. Since v0.19.0.
    parent: bool,
    /// Why the folder cannot be read, shown in place of its rows. Since v0.19.0.
    error: Option<String>,
    /// The columns the listing was made with, in display order, and each one's width over the rows.
    columns: Vec<Column>,
    widths: Vec<usize>,
    /// The first line the table shows, and the lines the last paint showed.
    top: usize,
    viewport: usize,
    /// The line the table's keys act on: the `..` line is line 0 when shown, and the rows follow it. Since v0.18.0.
    cursor: usize,
    /// Whether the cursor moved since the last paint, so the paint scrolls to it; a wheel step does not move it. Since
    /// v0.18.0.
    follow: bool,
    /// The row a visual range started on, by path, until the range is marked. Since v0.18.0.
    visual: Option<PathBuf>,
    /// Whether the range removes its rows from the marks when it ends, as `Alt+v` starts it. Since v0.19.0.
    visual_unset: bool,
    /// The indices into `rows` of the rows the table shows, in order: every row, or those the filter keeps. Since v0.19.0.
    view: Vec<usize>,
    /// The rows' name index that the filter matches against, built by the first filter of this listing.
    filter_index: Option<Vec<Indexed>>,
    /// The rows whose `items` count has been asked for in this listing, so each row is asked once.
    asked: HashSet<usize>,
    /// The pane width the table last laid out for, which a click on the header is measured against. Since v0.19.0.
    width: usize,
    /// The line of the last click and when it came, for a double-click. Since v0.19.0.
    last_click: Option<(usize, Instant)>,
}

/// A listing in flight: the folder it is for, its generation, and how far it has read. `slow` turns on after
/// `SLOW_LISTING`, and the summary then says it is reading. Since v0.19.0.
#[derive(Clone, Debug)]
pub struct Load {
    pub path: PathBuf,
    pub generation: u64,
    pub count: usize,
    pub slow: bool,
}

impl Folder {
    pub fn new(path: &Path, generation: u64, listing: Listing, columns: Vec<Column>, parent: bool) -> Self {
        let widths = column_widths(&columns, &listing.rows);
        let view = (0..listing.rows.len()).collect();
        Self {
            path: path.to_path_buf(),
            generation,
            rows: listing.rows,
            hidden: listing.hidden,
            parent,
            error: None,
            columns,
            widths,
            top: 0,
            viewport: 0,
            cursor: 0,
            follow: false,
            visual: None,
            visual_unset: false,
            view,
            filter_index: None,
            asked: HashSet::new(),
            width: 0,
            last_click: None,
        }
    }

    /// The lines the table's body takes: the `..` line and the shown rows. Since v0.19.0.
    fn items(&self) -> usize {
        self.view.len() + usize::from(self.parent)
    }

    /// The first line that is a row, below the `..` line. Since v0.19.0.
    fn first(&self) -> usize {
        usize::from(self.parent)
    }

    /// The index into `rows` of the row a line shows, or `None` for the `..` line and past the shown rows. Since v0.19.0.
    fn row_index(&self, line: usize) -> Option<usize> {
        line.checked_sub(self.first()).and_then(|index| self.view.get(index).copied())
    }

    /// The row a line shows, or `None` for the `..` line and past the shown rows. Since v0.19.0.
    fn row_at(&self, line: usize) -> Option<&Row> {
        self.row_index(line).map(|row| &self.rows[row])
    }

    /// Narrows the shown rows to those `filter` keeps by name, in the table's order, and keeps the cursor on its row when
    /// that row still shows. An empty filter keeps every row. Since v0.19.0.
    fn refilter(&mut self, filter: &str, matching: Matching) {
        let kept = self.row_at(self.cursor).map(|row| row.name.clone());
        self.view = filtered(&self.rows, &mut self.filter_index, filter, matching);
        let first = self.first();
        self.cursor = kept
            .and_then(|name| self.view.iter().position(|&row| self.rows[row].name == name))
            .map_or(first, |index| index + first)
            .min(self.items().saturating_sub(1));
        self.follow = true;
    }

    /// Whether `line` is the `..` line. Since v0.19.0.
    fn is_parent(&self, line: usize) -> bool {
        self.parent && line == 0
    }

    /// The table's lines in all: the header, its rule, the body, a blank line, the two details lines, and the summary,
    /// plus the note an empty or unreadable folder adds. Since v0.19.0.
    fn lines_total(&self) -> usize {
        self.items() + usize::from(self.view.is_empty()) + TABLE_CHROME
    }

    /// Puts line `line` at the top, as far as the last screen allows. Since v0.16.0.
    fn set_row(&mut self, line: usize) {
        self.top = line.min(self.items().saturating_sub(self.viewport));
    }

    fn scroll(&mut self, lines: isize) {
        self.set_row(self.top.saturating_add_signed(lines));
    }

    /// Moves the cursor to `line` (clamped to the table's lines), and asks the next paint to show it. Since v0.18.0.
    fn set_cursor(&mut self, line: usize) {
        self.cursor = line.min(self.items().saturating_sub(1));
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

    /// Scrolls the lines so the cursor is on the screen, at the edge it passed. Since v0.18.0.
    fn show_cursor(&mut self) {
        if self.cursor < self.top {
            self.top = self.cursor;
        } else if self.viewport > 0 && self.cursor >= self.top + self.viewport {
            self.top = self.cursor + 1 - self.viewport;
        }
        self.set_row(self.top);
    }

    /// The names of the rows in the visual range: from its start to the cursor, both included, and never the `..` line.
    /// Since v0.18.0.
    fn range(&self) -> HashSet<&str> {
        let Some(anchor) = &self.visual else { return HashSet::new() };
        // The anchor is a row of this folder, so its name below the folder is the row's name.
        let anchor_name = anchor.strip_prefix(&self.path).ok().and_then(|rest| rest.to_str());
        let Some(start) = self.view.iter().position(|&row| Some(self.rows[row].name.as_str()) == anchor_name) else {
            return HashSet::new();
        };
        // The anchor's line and the cursor's, both included. Both are at or below the first row's line, so the range
        // never takes the `..` line.
        let first = self.first();
        let anchor_line = start + first;
        let (low, high) = (anchor_line.min(self.cursor).max(first) - first, anchor_line.max(self.cursor) - first);
        self.view
            .get(low..=high)
            .map_or_else(HashSet::new, |rows| rows.iter().map(|&row| self.rows[row].name.as_str()).collect())
    }
}

/// Lists a selected folder for the table, on a worker; the answer comes back as `Event::FolderRows`. A new listing takes
/// the next generation, so an answer for the one before is dropped. The rows of the first screen are counted with the
/// listing; the rest are counted as the table scrolls to them. The listing reports how far it has read, and a timer
/// tells the table when it has run `SLOW_LISTING`. Since v0.16.0.
pub fn list(m: &mut Model, path: PathBuf) {
    m.folder_generation += 1;
    let generation = m.folder_generation;
    let settings = m.settings.values.clone();
    let dotfiles = m.browser.dotfiles();
    let first = 0..m.viewport;
    let sort = m.folder_sort;
    m.folder_load = Some(Load { path: path.clone(), generation, count: 0, slow: false });
    let slow = path.clone();
    services::stream(&m.proxy, move |send| {
        let progress = path.clone();
        let listing = fs::folder_rows(&path, &settings, dotfiles, first, sort, &|count| {
            if count % PROGRESS_EVERY == 0 {
                send(Event::FolderProgress { path: progress.clone(), generation, count });
            }
        });
        send(Event::FolderRows { result: listing, path, generation });
    });
    services::stream(&m.proxy, move |send| {
        std::thread::sleep(SLOW_LISTING);
        send(Event::FolderSlow { path: slow, generation });
    });
}

/// The shown table lists its folder again, as the dotfiles choice changed. The old rows stay until the answer comes. Since v0.16.0.
pub fn relist(m: &mut Model) {
    let Some(path) = m.shown.folder().map(|folder| folder.path.clone()) else { return };
    list(m, path);
}

/// Whether the `..` line leads a table of `path` under `root`: every folder but the browsed root has a parent in it.
/// Since v0.19.0.
fn below(root: &Path, path: &Path) -> bool {
    path != root
}

/// Shows a folder's listing as the table. The reader's notice and search go, as a file's do. A listing of the folder
/// the table already shows keeps its scroll row and its visual range, so a file event re-lists the table where it was.
/// The cursor goes back to the row the folder's last visit left it on, or to the first row. Since v0.16.0.
pub fn show(m: &mut Model, path: &Path, generation: u64, listing: Listing) {
    m.message = None;
    m.notice = None;
    m.search = None;
    m.restore = None;
    m.browser.keep_marks_in(path.to_path_buf());
    let columns = m.settings.values.folder_columns.clone();
    let parent = below(m.browser.tree.root(), path);
    let (top, visual, visual_unset) = match m.shown.folder().filter(|folder| folder.path == path) {
        Some(folder) => (folder.top, folder.visual.clone(), folder.visual_unset),
        None => (0, None, false),
    };
    // The filter line stays open only for the folder it was opened on.
    if m.shown.folder().is_none_or(|folder| folder.path != path) {
        m.folder_filter = None;
    }
    let filter = m.folder_filters.get(path).cloned().unwrap_or_default();
    let mut folder = Folder::new(path, generation, listing, columns, parent);
    folder.top = top;
    folder.visual = visual;
    folder.visual_unset = visual_unset;
    folder.refilter(&filter, m.matching);
    let remembered =
        m.folder_cursors.get(path).and_then(|name| folder.view.iter().position(|&row| folder.rows[row].name == *name));
    folder.cursor = remembered.map_or(folder.first(), |index| index + folder.first());
    folder.cursor = folder.cursor.min(folder.items().saturating_sub(1));
    let previous = m.shown.folder().map(|shown| shown.path.clone());
    m.shown = Shown::Folder(Box::new(folder));
    // Only a change of folder is a visit: a refresh of the same folder's listing is not.
    if previous.as_deref() != Some(path) {
        super::bookmarks::visited(m, path);
    }
}

/// The table of a folder that cannot be read: no rows, and the reason in their place. Since v0.19.0.
pub fn failed(m: &mut Model, path: &Path, generation: u64, text: &str) {
    m.message = None;
    m.notice = None;
    m.search = None;
    m.restore = None;
    let columns = m.settings.values.folder_columns.clone();
    let parent = below(m.browser.tree.root(), path);
    let mut folder = Folder::new(path, generation, Listing { rows: Vec::new(), hidden: 0 }, columns, parent);
    folder.error = Some(text.to_string());
    m.shown = Shown::Folder(Box::new(folder));
}

/// A listing's progress: how many entries it has read. An answer for another listing is dropped. Since v0.19.0.
pub fn progress(m: &mut Model, path: &Path, generation: u64, count: usize) {
    if let Some(load) = m.folder_load.as_mut().filter(|load| load.path == path && load.generation == generation) {
        load.count = count;
    }
}

/// The listing has run `SLOW_LISTING`: the summary says it is reading. An answer for another listing is dropped.
/// Since v0.19.0.
pub fn slow(m: &mut Model, path: &Path, generation: u64) {
    if let Some(load) = m.folder_load.as_mut().filter(|load| load.path == path && load.generation == generation) {
        load.slow = true;
    }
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

/// Lays the table out for a pane `width` cells wide and `viewport` lines tall, asks for the counts of the folder rows in
/// view, and draws the table's lines. Returns the table's line count and its top line, for the bar and the footer, or
/// `None` when no folder shows. While a listing of another folder is in flight, the table stays and is dimmed; a
/// listing that runs past `SLOW_LISTING` makes the summary read `reading… N entries`. Since v0.16.0.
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
    let list_focus = m.focus == Focus::List;
    let pointer = m.hover;
    let load = m.folder_load.clone();
    let filter = m.shown.folder().and_then(|folder| m.folder_filters.get(&folder.path)).cloned().unwrap_or_default();
    let prompt = m.folder_filter.as_ref().map(|line| (line.before().to_owned(), line.after().to_owned()));
    let Shown::Folder(folder) = &mut m.shown else { return None };
    folder.width = width;
    // The header, its rule, a blank line, the two details lines, and the summary take six lines, so the rows take the rest.
    folder.viewport = viewport.saturating_sub(TABLE_CHROME);
    if std::mem::take(&mut folder.follow) {
        folder.show_cursor();
    }
    folder.set_row(folder.top);
    let end = (folder.top + folder.viewport).min(folder.items());
    let mut asks = Vec::new();
    for line in folder.top..end {
        let Some(index) = folder.row_index(line) else { continue };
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
    let marked = |row: &Row| range.contains(row.name.as_str()) || browser.is_marked(&folder.path.join(&row.name));
    let selected = (folder.cursor >= folder.top && folder.cursor < end).then(|| folder.cursor - folder.top);
    let decor = table::Decor { icons, mark: &mark, ignored: &ignored, marked: &marked, selected, sort };
    let fit = table::Fit { columns: &folder.columns[..kept], widths: &widths[..kept], width };
    // The `..` line is in view only from the top, and the rows in view are the lines past it.
    let parent_shown = folder.parent && folder.top == 0 && end > 0;
    let first = folder.first();
    let window: Vec<&Row> =
        (folder.top.saturating_sub(first)..end.saturating_sub(first)).map(|at| &folder.rows[folder.view[at]]).collect();
    let rows = usize::from(parent_shown) + window.len();
    let note = match &folder.error {
        Some(text) => Some((text.clone(), p.error)),
        None if folder.rows.is_empty() => Some(("Empty folder · a new file · A new folder".to_string(), p.muted)),
        None if folder.view.is_empty() => Some((format!("No name matches \"{filter}\"."), p.muted)),
        None => None,
    };
    let note = note.as_ref().map(|(text, fg)| (text.as_str(), *fg));
    let mut lines = table::lines(&window, parent_shown, fit, note, p, &decor, measure);
    lines.push(Vec::new());
    match &prompt {
        Some((before, after)) => {
            lines.push(table::prompt(before, after, width, p, measure));
            lines.push(Vec::new());
        }
        None => {
            let detail = if list_focus {
                folder.view.first().map(|&row| &folder.rows[row])
            } else {
                folder.row_at(folder.cursor)
            };
            lines.extend(table::details(detail.map(details).as_ref(), width, p, measure));
        }
    }
    // A folder change keeps the old rows until the new listing answers, so the summary names the listing being read.
    let reading = load.as_ref().filter(|load| load.slow);
    let text = match reading {
        Some(load) => format!("reading… {} {}", load.count, if load.count == 1 { "entry" } else { "entries" }),
        None => {
            let mut text = summary(folder.view.iter().map(|&row| &folder.rows[row]), folder.hidden);
            if !filter.trim().is_empty() {
                text.push_str(&format!(" · filter {filter}"));
            }
            text
        }
    };
    lines.push(table::summary(&text, width, p, measure));
    // The row under the pointer is shaded, and the header's sortable name underlined; a dimmed table shows neither.
    let under = match pointer {
        Some(Hover::Table { x, y }) => usize::from(y).checked_sub(HEADER_LINE).map(|line| match line {
            0 => table::Under::Header(usize::from(x)),
            line => table::Under::Line(line),
        }),
        _ => None,
    };
    if let Some(under) = under {
        let selected = selected.map(|index| index + 2);
        table::hover(&mut lines, under, 2..2 + rows, selected, fit, &|column: Column| sort_of(column).is_some(), p);
    }
    // A table left on screen by a folder change is dimmed until its listing arrives.
    if load.as_ref().is_some_and(|load| load.path != folder.path) {
        table::dim(&mut lines, p);
    }
    let total = folder.lines_total();
    ui.folder.show(lines);
    Some((total, folder.top))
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
        && let Some(row) = folder.row_at(folder.cursor)
    {
        m.folder_cursors.insert(folder.path.clone(), row.name.clone());
    }
}

/// The table's motions: the scroll keys move the cursor, by rows, a page, or to an end. Since v0.18.0.
pub fn motion(m: &mut Model, action: Action) {
    let Some(folder) = shown_mut(m) else { return };
    let viewport = folder.viewport.max(1) as f64;
    let last = folder.items().saturating_sub(1) as isize;
    let cursor = folder.cursor as isize;
    let to = match action {
        Action::Scroll(rows) => cursor + rows as isize,
        Action::Page(direction) => cursor + (f64::from(direction) * PAGE * viewport).round() as isize,
        Action::HalfPage(direction) => cursor + (f64::from(direction) * HALF_PAGE * viewport).round() as isize,
        Action::Top => folder.first() as isize,
        Action::Bottom => last,
        _ => return,
    };
    folder.set_cursor(to.clamp(0, last.max(0)) as usize);
    remember(m);
}

/// A press at column `x` from the table's left edge, and screen row `y`. A press on the header sorts by its column, a second press
/// reverses it; a press on a line selects it, and a second press on the same line within `DOUBLE_CLICK` opens it as Enter
/// does. A press on the `..` line shows the parent. Since v0.19.0.
pub fn click(m: &mut Model, x: u16, y: u16) {
    let (x, y) = (usize::from(x), usize::from(y));
    let Some(folder) = m.shown.folder() else { return };
    m.focus = Focus::Reader;
    if y == HEADER_LINE {
        let fit_widths = folder.header_widths(m.folder_sort);
        let fit_kept = fit(&fit_widths, folder.width);
        let cell = table::header_at(
            table::Fit { columns: &folder.columns[..fit_kept], widths: &fit_widths[..fit_kept], width: folder.width },
            x,
        );
        let by = match cell {
            Some(table::HeaderCell::Name) => Some(SortBy::Name),
            Some(table::HeaderCell::Column(column)) => sort_of(column),
            None => None,
        };
        if let Some(by) = by {
            let current = m.folder_sort;
            sort(m, Sort { by, desc: current.by == by && !current.desc });
        }
        return;
    }
    let Some(view) = y.checked_sub(ROWS_TOP) else { return };
    let line = folder.top + view;
    if line >= folder.items() {
        return;
    }
    let double = folder.last_click.is_some_and(|(at, when)| at == line && when.elapsed() <= DOUBLE_CLICK);
    if folder.is_parent(line) {
        parent(m);
        return;
    }
    if let Some(folder) = shown_mut(m) {
        folder.set_cursor(line);
        folder.last_click = if double { None } else { Some((line, Instant::now())) };
    }
    remember(m);
    if double {
        enter(m);
    }
}

/// The sort a column's header click orders by, or `None` for a column the table cannot sort by. Since v0.19.0.
fn sort_of(column: Column) -> Option<SortBy> {
    match column {
        Column::Size => Some(SortBy::Size),
        Column::Modified => Some(SortBy::Modified),
        Column::Kind => Some(SortBy::Extension),
        _ => None,
    }
}

/// A wheel step or a bar drag: `lines` down (up when negative). The cursor stays where it is. Since v0.16.0.
pub fn scroll(m: &mut Model, lines: isize) {
    if let Some(folder) = shown_mut(m) {
        folder.scroll(lines);
    }
}

/// A bar drag to line `line`. Since v0.16.0.
pub fn to_row(m: &mut Model, line: usize) {
    if let Some(folder) = shown_mut(m) {
        folder.set_row(line);
    }
}

/// Enter on the cursor's line: the `..` line shows the parent; a file opens in the reader and is selected in the sidebar,
/// and a folder is shown in the table and selected and expanded in the sidebar. The table keeps the focus, as the list
/// keeps it on a folder. The place left goes to the jump history first, as `tree::open` records it. Since v0.18.0.
pub fn enter(m: &mut Model) {
    let Some(folder) = m.shown.folder() else { return };
    if folder.is_parent(folder.cursor) {
        parent(m);
        return;
    }
    let Some(row) = folder.row_at(folder.cursor) else { return };
    let (path, folder_row) = (folder.path.join(&row.name), row.is_folder());
    tree::reveal(m, path, folder_row, true);
}

/// The cursor's row as an entry, the target of a file action on the table. The `..` line is no entry. Since v0.18.0.
pub fn cursor_entry(m: &Model) -> Option<Entry> {
    let folder = m.shown.folder()?;
    let row = folder.row_at(folder.cursor)?;
    Some(Entry { name: row.name.clone(), path: folder.path.join(&row.name), kind: kind_of(row) })
}

/// What a press at screen row `y` took in the table: a row, the `..` line, or the empty area, which is the space below the
/// rows and the details and summary lines. Since v0.19.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Row,
    Parent,
    Blank,
}

/// What a press at screen row `y` took in the shown table. Since v0.19.0.
pub fn hit(m: &Model, y: u16) -> Hit {
    let Some(folder) = m.shown.folder() else { return Hit::Blank };
    let Some(view) = usize::from(y).checked_sub(ROWS_TOP) else { return Hit::Blank };
    let line = folder.top + view;
    if line >= folder.items() {
        Hit::Blank
    } else if folder.is_parent(line) {
        Hit::Parent
    } else {
        Hit::Row
    }
}

/// Moves the cursor to the row a press at screen row `y` took, as a right press does; the click rules do not apply.
/// Since v0.19.0.
pub fn select_at(m: &mut Model, y: u16) {
    let Some(view) = usize::from(y).checked_sub(ROWS_TOP) else { return };
    if let Some(folder) = shown_mut(m) {
        let line = folder.top + view;
        folder.set_cursor(line);
    }
    remember(m);
}

/// Whether the table has the focus and its cursor is on the `..` line. Since v0.19.0.
pub fn on_parent_line(m: &Model) -> bool {
    m.table_focus() && m.shown.folder().is_some_and(|folder| folder.is_parent(folder.cursor))
}

/// The screen line of the cursor's line, or `None` when no table shows one. The menu opens there. Since v0.18.0.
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
    let at = folder.cursor.checked_sub(folder.first())?;
    let next = folder.view.get(at + 1).or_else(|| at.checked_sub(1).and_then(|prev| folder.view.get(prev)));
    next.map(|&row| folder.path.join(&folder.rows[row].name))
}

/// `s` on the table: marks the cursor's row and moves the cursor down one line, as `s` does in the sidebar. The `..`
/// line marks nothing. Since v0.18.0.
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

/// `h` on the table, and the `..` line: shows the folder above it. The browsed folder has none here, so the table stays.
/// Since v0.18.0.
pub fn parent(m: &mut Model) {
    let Some(folder) = m.shown.folder() else { return };
    if folder.path == m.browser.tree.root() {
        return;
    }
    let Some(parent) = folder.path.parent().map(Path::to_path_buf) else { return };
    tree::reveal(m, parent, true, true);
}

/// The breadcrumb of a folder under `root`: the root's name, then each folder down to `path`, as the reader's header
/// shows them. Since v0.19.0.
pub fn crumbs(root: &Path, path: &Path) -> Vec<String> {
    let name = |part: &Path| display_label(&part.file_name().unwrap_or(part.as_os_str()).to_string_lossy());
    let mut names = vec![name(root)];
    if let Ok(rest) = path.strip_prefix(root) {
        names.extend(rest.components().map(|part| display_label(&part.as_os_str().to_string_lossy())));
    }
    names
}

/// The folder a breadcrumb segment names: the root for segment 0, then each folder down to it. Since v0.19.0.
pub fn crumb_path(root: &Path, path: &Path, segment: usize) -> Option<PathBuf> {
    let rest = path.strip_prefix(root).ok()?;
    let mut target = root.to_path_buf();
    target.extend(rest.components().take(segment));
    Some(target)
}

/// A click on a breadcrumb segment shows the folder it names, as Enter does on a folder. Since v0.19.0.
pub fn crumb(m: &mut Model, segment: usize) {
    let root = m.browser.tree.root().to_path_buf();
    let Some(folder) = m.shown.folder() else { return };
    let Some(target) = crumb_path(&root, &folder.path, segment) else { return };
    tree::reveal(m, target, true, true);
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
    let filter = m.folder_filters.get(&folder.path).cloned().unwrap_or_default();
    let matching = m.matching;
    let Shown::Folder(folder) = &mut m.shown else { return };
    let cursor = folder.row_at(folder.cursor).map(|row| row.name.clone());
    sort_rows(&mut folder.rows, sort);
    folder.view = filtered(&folder.rows, &mut folder.filter_index, &filter, matching);
    let first = folder.first();
    folder.cursor = cursor
        .and_then(|name| folder.view.iter().position(|&row| folder.rows[row].name == name))
        .map_or(first, |index| index + first);
    // The rows moved, so the answers for the old order (their counts, by index) are dropped, and the counts ask again.
    m.folder_generation += 1;
    folder.generation = m.folder_generation;
    folder.asked.clear();
    folder.follow = true;
    remember(m);
}

/// `V`: starts a visual range on the cursor's row. The range ends in `commit`. Since v0.18.0.
pub fn start_visual(m: &mut Model) {
    start(m, false);
}

/// `Alt+v`: starts a visual range like `V`, which removes its rows from the marks when it ends. Since v0.19.0.
pub fn start_visual_unset(m: &mut Model) {
    start(m, true);
}

/// Starts a visual range on the cursor's row, which removes its rows from the marks when `unset`. Since v0.19.0.
fn start(m: &mut Model, unset: bool) {
    let Shown::Folder(folder) = &mut m.shown else { return };
    if let Some(path) = folder.row_at(folder.cursor).map(|row| folder.path.join(&row.name)) {
        folder.visual = Some(path);
        folder.visual_unset = unset;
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
    let unset = folder.visual_unset;
    let paths: Vec<PathBuf> = folder
        .rows
        .iter()
        .filter(|row| names.contains(row.name.as_str()))
        .map(|row| folder.path.join(&row.name))
        .collect();
    folder.visual = None;
    if unset {
        m.browser.remove_marks(paths);
    } else {
        m.browser.add_marks(paths);
    }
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

/// A row's kind as the table's actions read it: a folder, a link, a file, or another entry. Since v0.19.0.
fn kind_of(row: &Row) -> Kind {
    if row.is_folder() {
        Kind::Directory
    } else if row.is_link() {
        Kind::Link
    } else if row.mode & 0o170000 == 0o100000 {
        Kind::File
    } else {
        Kind::Other
    }
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "folder_table_tests.rs"]
mod table_tests;
