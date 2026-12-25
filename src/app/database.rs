//! The database view on the UI thread: a SQLite file's tables as a list, one table's rows, one row, a table's schema,
//! and the page of a query. Every read is a short job (`database/jobs.rs`), stopped with the page or the showing that
//! asked for it. The list counts nothing until the reader takes the focus. Since v0.21.0.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fmc::keys::{Action, Focus};
use fmc::line_edit::Line;
use fmc::reader::database::{HELD_ROWS, OpenMode, Query, Schema, Table};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::text::{display_label, grouped};
use fmc::theme::Palette;

use super::hex::Stop;
use super::reader::{self, Shown};
use super::{Model, Ui};
use crate::services::database::Answer;
use crate::ui::database as view;
use crate::ui::footer::Message;
use crate::ui::hints::DatabasePage;
use crate::ui::styled::Measure;

mod actions;
mod grid;
mod jobs;
mod overview;
mod query;
mod refresh;
mod sql;

use grid::Fetch;

pub use actions::{Choice, choose, click, deliver};
use actions::{anchor, copy, copy_row, open_menu};
use query::{clear_filter, open_filter, sort};
pub use query::{filter_key, filtering};
use refresh::Refresh;
pub use refresh::{changed, check, held, recount};
use sql::Sql;
pub use sql::{above, key as sql_key, paste, takes as sql_takes};

/// How long one table's count on the list may take before it shows `–`.
const COUNT_LIMIT: Duration = Duration::from_secs(2);

/// What is known of a table's row count. A view's is never asked: a view can be any query. A count taken before the
/// database changed stays on screen, marked, until it is taken again. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    NotAsked,
    Pending,
    Known(u64),
    /// Taken before the database changed, and not due again yet.
    Aged(u64),
    Stale(u64),
    Recounting(u64),
    Unknown,
}

impl Count {
    /// The count as the list writes it: nothing until it is asked for, `…` while it runs, `–` when there is none, and
    /// `~` before one the database may have moved past.
    fn text(self) -> String {
        match self {
            Count::NotAsked => String::new(),
            Count::Pending => "…".into(),
            Count::Known(rows) => grouped(usize::try_from(rows).unwrap_or(usize::MAX)),
            Count::Aged(rows) | Count::Stale(rows) | Count::Recounting(rows) => {
                format!("~{}", grouped(usize::try_from(rows).unwrap_or(usize::MAX)))
            }
            Count::Unknown => "–".into(),
        }
    }
}

/// Where a database was left this session: its table, the filter of the list, and the cell, filter, and sort of each
/// table opened. Since v0.21.0.
#[derive(Clone, Debug, Default)]
pub struct Places {
    table: Option<String>,
    filter: String,
    cells: HashMap<String, (u64, usize)>,
    queries: HashMap<String, Query>,
    /// The SQL page's text.
    sql: String,
}

/// The schema page of one table. Since v0.21.0.
#[derive(Debug)]
struct Page {
    table: String,
    /// `None` while it is read.
    schema: Option<Result<Schema, String>>,
    top: usize,
    /// The page's lines at the width they were wrapped for.
    lines: Option<(usize, Vec<view::Line>)>,
}

/// One shown database. Since v0.21.0.
#[derive(Debug)]
pub struct Database {
    pub path: PathBuf,
    pub size: u64,
    /// The file that is read, links resolved, once the list is in.
    pub file: PathBuf,
    refresh: Refresh,
    /// When the tables' counts were last asked for.
    counted_at: Option<Instant>,
    /// How long the last pass over the tables took.
    count_took: Duration,
    /// Which showing this is: an answer for another one is dropped.
    serial: u64,
    mode: Option<OpenMode>,
    tables: Vec<(Table, Count)>,
    /// `None` while the list is read, then whether SQLite could read it, with its reason when not.
    listed: Option<Result<(), String>>,
    /// The name filter of the list of tables.
    filter: String,
    /// Some while the filter's line is open.
    filter_line: Option<Line>,
    cursor: usize,
    top: usize,
    /// The table rows of the last paint, which the page keys move by.
    viewport: usize,
    /// A move of the cursor scrolls to it at the next paint; a wheel does not.
    follow: bool,
    /// The cells of the pane's width at the last paint, which a press is placed by.
    width: usize,
    last_click: Option<(usize, Instant)>,
    /// Some while a table's page shows, under the schema page when that is open too.
    grid: Option<Box<grid::Grid>>,
    /// Some while the schema page shows.
    page: Option<Page>,
    /// Some while the SQL page shows; `grid` then holds its result.
    sql: Option<Sql>,
    /// Stops the list and schema reads when the showing ends.
    stop: Stop,
    /// Stops the counts: with the showing, and when the reader loses the focus.
    counting: Option<Stop>,
}

impl Database {
    fn new(path: &Path, size: u64, serial: u64) -> Self {
        Self {
            path: path.to_path_buf(),
            size,
            file: PathBuf::new(),
            refresh: Refresh::default(),
            counted_at: None,
            count_took: Duration::ZERO,
            serial,
            mode: None,
            tables: Vec::new(),
            listed: None,
            filter: String::new(),
            filter_line: None,
            cursor: 0,
            top: 0,
            viewport: 0,
            follow: true,
            width: 0,
            last_click: None,
            grid: None,
            page: None,
            sql: None,
            stop: Stop::default(),
            counting: None,
        }
    }

    /// The table of the page that shows, else the one under the cursor.
    fn table(&self) -> Option<&str> {
        if self.sql.is_some() {
            return None;
        }
        match (&self.page, &self.grid) {
            (Some(page), _) => Some(&page.table),
            (None, Some(grid)) => Some(&grid.table),
            (None, None) => {
                let shown = self.visible().contains(&self.cursor);
                self.tables.get(self.cursor).filter(|_| shown).map(|(table, _)| table.name.as_str())
            }
        }
    }

    /// The breadcrumb of a page under the list, after the file's name. Since v0.21.0.
    pub fn trail(&self) -> Option<Vec<String>> {
        let row = |cursor: u64| grouped(usize::try_from(cursor.saturating_add(1)).unwrap_or(usize::MAX));
        let file = display_label(&self.path.file_name().unwrap_or_default().to_string_lossy());
        if self.sql.is_some() {
            let cursor = self.grid.as_ref().filter(|grid| grid.row.is_some()).map(|grid| row(grid.cursor));
            return Some([file, "SQL".into()].into_iter().chain(cursor).collect());
        }
        let table = display_label(match (&self.page, &self.grid) {
            (Some(page), _) => &page.table,
            (None, Some(grid)) => &grid.table,
            (None, None) => return None,
        });
        let mut trail = vec![file, table];
        match (&self.page, &self.grid) {
            (Some(_), _) => trail.push("schema".into()),
            (None, Some(grid)) if grid.row.is_some() => trail.push(row(grid.cursor)),
            _ => {}
        }
        Some(trail)
    }

    /// Which page shows, for the footer's keys. Since v0.21.0.
    pub fn shown_page(&self) -> DatabasePage {
        if let Some(sql) = &self.sql {
            let rows = self.grid.as_ref().filter(|grid| grid.has_rows());
            return match rows {
                _ if sql.editing => DatabasePage::Editor { result: rows.is_some() },
                Some(grid) => DatabasePage::Results { row: grid.row.is_some() },
                None => DatabasePage::NoResult,
            };
        }
        match (&self.page, &self.grid) {
            (Some(_), grid) => DatabasePage::Schema { rows: grid.is_some() },
            (None, Some(grid)) if grid.row.is_some() => DatabasePage::Row,
            (None, Some(_)) => DatabasePage::Grid,
            (None, None) => DatabasePage::Tables,
        }
    }

    /// The most rows held of a source that has more, when the shown table is one. Since v0.21.0.
    pub fn capped(&self) -> Option<usize> {
        self.grid.as_ref().filter(|grid| grid.capped()).map(|_| HELD_ROWS)
    }

    /// Whether the file has a log that was not read, so the rows are those of its last checkpoint. Since v0.21.0.
    pub fn wal_unread(&self) -> bool {
        self.mode == Some(OpenMode::WalUnread)
    }

    /// Whether the database changed since the shown filter, sort, or held rows were read. Since v0.21.0.
    pub fn changed(&self) -> bool {
        self.grid.as_ref().is_some_and(|grid| grid.changed)
    }

    /// Puts back the counts that were running.
    fn revert_counts(&mut self) {
        for (_, count) in &mut self.tables {
            *count = match *count {
                Count::Pending => Count::NotAsked,
                Count::Recounting(rows) => Count::Stale(rows),
                count => count,
            };
        }
    }

    /// Marks the counts taken before the database changed.
    fn age_counts(&mut self) {
        for (_, count) in &mut self.tables {
            if let Count::Known(rows) = *count {
                *count = Count::Aged(rows);
            }
        }
    }

    /// Asks every count again, the old ones staying on screen.
    fn expire_counts(&mut self) {
        self.counting = None;
        self.revert_counts();
        for (_, count) in &mut self.tables {
            if let Count::Known(rows) | Count::Aged(rows) = *count {
                *count = Count::Stale(rows);
            }
        }
    }

    /// The scroll's row in the page that shows.
    fn set_top(&mut self, top: usize) {
        if self.sql.is_some() && self.grid.is_none() {
            return;
        }
        match (&mut self.page, &mut self.grid) {
            (Some(page), _) => {
                let lines = page.lines.as_ref().map_or(0, |(_, lines)| lines.len());
                page.top = top.min(lines.saturating_sub(self.viewport));
            }
            (None, Some(grid)) => grid.scroll_to(top as u64),
            (None, None) => self.top = top.min(self.visible().len().saturating_sub(self.viewport)),
        }
    }

    fn top(&self) -> usize {
        match (&self.page, &self.grid) {
            (Some(page), _) => page.top,
            (None, Some(grid)) => usize::try_from(grid.top()).unwrap_or(usize::MAX),
            (None, None) => self.top,
        }
    }
}

/// The database on screen, or under the key page. Since v0.21.0.
pub fn covered(m: &Model) -> Option<&Database> {
    match &m.shown {
        Shown::Database(database) => Some(database),
        Shown::Keys { back, .. } => match &back.shown {
            Shown::Database(database) => Some(database),
            _ => None,
        },
        _ => None,
    }
}

/// The shown database, also while the key page covers it, so an answer that arrives then is kept.
fn covered_mut(m: &mut Model) -> Option<&mut Database> {
    match &mut m.shown {
        Shown::Database(database) => Some(database),
        Shown::Keys { back, .. } => match &mut back.shown {
            Shown::Database(database) => Some(database),
            _ => None,
        },
        _ => None,
    }
}

fn shown_mut(m: &mut Model) -> Option<&mut Database> {
    shown_mut_in(&mut m.shown)
}

/// `shown_mut` for a caller that holds another part of the model too.
fn shown_mut_in(shown: &mut Shown) -> Option<&mut Database> {
    match shown {
        Shown::Database(database) => Some(database),
        _ => None,
    }
}

/// Shows the database at `path` and reads its list of tables. The file already shown keeps its page and is read again,
/// as `r` reads it. Since v0.21.0.
pub fn show(m: &mut Model, path: &Path, size: u64) {
    if !reader::reveal(m, path, true) {
        return;
    }
    if let Shown::Database(shown) = &mut m.shown
        && shown.path == path
    {
        shown.size = size;
        reload(m);
        return;
    }
    m.serial += 1;
    let mut database = Database::new(path, size, m.serial);
    database.filter = m.database_places.get(path).map(|places| places.filter.clone()).unwrap_or_default();
    database.list(&m.proxy);
    m.shown = Shown::Database(Box::new(database));
    m.search = None;
    m.restore = None;
}

/// A job's answer. One for another showing is dropped. Since v0.21.0.
pub fn answer(m: &mut Model, path: &Path, generation: u64, answer: &Answer) {
    if let Answer::Refresh { page, cursor, result } = answer {
        if covered_mut(m).is_some_and(|shown| shown.path == path && shown.serial == generation) {
            refresh::answered(m, path, *page, *cursor, result);
        }
        return;
    }
    // A copy is the user's, whatever shows by now. One asked for since makes this one old, and one that its page
    // stopped has nothing to say.
    if let Answer::Copy { number, result } = answer {
        if *number == m.copies && !matches!(result, Err(reason) if reason == "interrupted") {
            m.database_copy = Some(result.clone());
        }
        return;
    }
    let kept = m.database_places.get(path).and_then(|places| places.table.clone());
    let proxy = m.proxy.clone();
    let Some(shown) = covered_mut(m).filter(|shown| shown.path == path && shown.serial == generation) else { return };
    let mut notice = None;
    let mut gone = false;
    match answer {
        Answer::Tables(Ok(listed)) => {
            notice = refresh::listed(shown, listed, kept);
            if let Some(page) = &shown.page {
                let table = page.table.clone();
                shown.read_schema(&proxy, table);
            }
        }
        Answer::Tables(Err(reason)) => {
            shown.tables.clear();
            (shown.grid, shown.page, shown.sql) = (None, None, None);
            shown.counting = None;
            shown.listed = Some(Err(reason.clone()));
        }
        Answer::Rows { table, rows } => {
            if let Some((_, count)) = shown.tables.iter_mut().find(|(found, _)| found.name == *table) {
                *count = rows.map_or(Count::Unknown, Count::Known);
            }
            if !shown.tables.iter().any(|(_, count)| matches!(count, Count::Pending | Count::Recounting(_))) {
                shown.count_took = shown.counted_at.map_or(Duration::ZERO, |began| began.elapsed());
            }
        }
        Answer::Schema { table, result } => {
            if let Some(page) = shown.page.as_mut().filter(|page| page.table == *table) {
                page.schema = Some(result.clone());
                page.lines = None;
            }
        }
        Answer::Page { page, read, result } => {
            if let Some(grid) = shown.grid.as_mut().filter(|grid| grid.id == *page) {
                // A query's own mistake stays with its result.
                let missing = result.as_ref().is_err_and(|reason| reason.starts_with("no such table"));
                gone = missing && grid.sql.is_none();
                if gone {
                    notice = Some(format!("The table {} is gone.", display_label(&grid.table)));
                    shown.grid = None;
                } else {
                    notice = grid.accept(*read, result.clone());
                    // The text may have changed while its first run was still read.
                    if grid.columns.is_empty() {
                        shown.drop_stale_error();
                    }
                }
            }
        }
        Answer::Total { page, rows, last, took } => {
            if let Some(grid) = shown.grid.as_mut().filter(|grid| grid.id == *page) {
                grid.last.clone_from(last);
                grid.counted(*rows);
                grid.took = *took;
                let counted = shown.tables.iter_mut().find(|(table, _)| table.name == grid.table);
                if let (Some((_, count)), Some(rows)) = (counted, *rows) {
                    *count = Count::Known(rows);
                }
            }
        }
        Answer::Copy { .. } | Answer::Refresh { .. } => {}
        Answer::List { page, from, rowids, done } => {
            if let Some(grid) = shown.grid.as_mut().filter(|grid| grid.id == *page) {
                grid.listed(*from, rowids, done.as_ref());
            }
        }
    }
    if let Some(text) = notice {
        m.message = Some(Message { text, error: true });
    }
    if gone {
        reload(m);
    }
    // A change that came while the first list was read.
    if matches!(answer, Answer::Tables(_)) {
        refresh::resume(m);
    }
}

/// Keeps the cursor's table and cell for the next time this file is shown.
fn remember(m: &mut Model) {
    let Shown::Database(database) = &m.shown else { return };
    let places = m.database_places.entry(database.path.clone()).or_default();
    places.filter.clone_from(&database.filter);
    if let Some((table, _)) = database.tables.get(database.cursor) {
        places.table = Some(table.name.clone());
    }
    if let Some(grid) = database.grid.as_ref().filter(|grid| grid.sql.is_none()) {
        places.cells.insert(grid.table.clone(), (grid.cursor, grid.column));
        places.queries.insert(grid.table.clone(), grid.query.clone());
    }
}

/// The keys a focused database takes; `false` leaves the key to the rest. Since v0.21.0.
pub fn press(m: &mut Model, action: Action) -> bool {
    match action {
        Action::ToggleMarkdown => schema(m),
        Action::DatabaseBack => back(m),
        Action::OpenQuery => sql::open(m),
        // On the SQL page, reading again runs the query again.
        Action::Reload if covered(m).is_some_and(|shown| shown.sql.is_some()) => sql::run(m, true),
        Action::Reload => reload(m),
        Action::Toggle => open(m),
        Action::ContextMenu => {
            let cell = anchor(m);
            open_menu(m, cell);
        }
        Action::Copy => copy(m),
        Action::CopyRow => copy_row(m),
        Action::Column(step) => column(m, step),
        Action::FilterTable => open_filter(m),
        Action::SortColumn(desc) => sort(m, Some(desc)),
        Action::SortNone => sort(m, None),
        // With no filter, `Esc` leaves the SQL page, and elsewhere keeps what it does there.
        Action::Escape => return clear_filter(m) || shown_mut(m).is_some_and(|shown| shown.sql.is_some()) && up(m),
        Action::Scroll(_)
        | Action::Page(_)
        | Action::HalfPage(_)
        | Action::Top
        | Action::Bottom
        | Action::GoToLine(_)
        | Action::Jump(_) => motion(m, action),
        // The view has no columns to pan, no paragraphs, no line to centre, and no text search to step through.
        Action::Pan(_) | Action::Centre | Action::Paragraph(_) => {}
        Action::Search | Action::NextMatch | Action::PreviousMatch => {}
        _ => return false,
    }
    true
}

/// The movement keys: the list moves its cursor, a table's page its row or field, and the schema page scrolls.
fn motion(m: &mut Model, action: Action) {
    let Some(database) = shown_mut(m) else { return };
    let viewport = database.viewport.max(1) as f64;
    if database.sql.is_some() && database.grid.is_none() {
        return;
    }
    if database.page.is_none()
        && let Some(grid) = &mut database.grid
    {
        grid.motion(action);
        return remember(m);
    }
    let visible = database.visible();
    let from = match database.page {
        Some(_) => database.top(),
        None => visible.iter().position(|&at| at == database.cursor).unwrap_or(0),
    } as isize;
    let to = match action {
        Action::Scroll(rows) => from + rows as isize,
        Action::Page(direction) => from + (f64::from(direction) * PAGE * viewport).round() as isize,
        Action::HalfPage(direction) => from + (f64::from(direction) * HALF_PAGE * viewport).round() as isize,
        Action::Top => 0,
        Action::Bottom => isize::MAX,
        Action::GoToLine(line) => line as isize - 1,
        _ => return,
    };
    let to = to.max(0) as usize;
    match database.page {
        Some(_) => database.set_top(to),
        None => {
            let Some(&at) = visible.get(to.min(visible.len().saturating_sub(1))) else { return };
            database.cursor = at;
            database.follow = true;
            remember(m);
        }
    }
}

/// `h` and `l` in the grid.
fn column(m: &mut Model, step: i8) {
    let Some(database) = shown_mut(m) else { return };
    let Some(grid) = database.grid.as_mut().filter(|grid| database.page.is_none() && grid.row.is_none()) else {
        return;
    };
    grid.move_column(step);
    remember(m);
}

/// `Enter`: the table under the cursor, and from its grid the row.
fn open(m: &mut Model) {
    let Some(database) = shown_mut(m) else { return };
    if database.page.is_some() {
        return;
    }
    match &mut database.grid {
        Some(grid) => grid.open_row(),
        None if database.sql.is_none() => open_table(m),
        None => {}
    }
}

/// Opens the page of the table under the cursor, at the cell last left in it, and counts it.
fn open_table(m: &mut Model) {
    let proxy = m.proxy.clone();
    m.serial += 1;
    let id = m.serial;
    let Some(database) = shown_mut_in(&mut m.shown) else { return };
    if database.table().is_none() {
        return;
    }
    let Some((table, count)) = database.tables.get(database.cursor) else { return };
    let places = m.database_places.get(&database.path);
    let place = places.and_then(|places| places.cells.get(&table.name));
    let query = places.and_then(|places| places.queries.get(&table.name)).cloned().unwrap_or_default();
    let total = match count {
        Count::Known(rows) if table.keyed => Some(*rows),
        _ => None,
    };
    let mut grid = grid::Grid::new(table.name.clone(), table.keyed, id, total, place.copied().unwrap_or_default());
    grid.query = query;
    database.filter_line = None;
    database.grid = Some(Box::new(grid));
    database.count_table(&proxy);
    database.list_rows(&proxy);
}

/// `m`: the schema of the table under the cursor or of the shown one, and back.
fn schema(m: &mut Model) {
    let proxy = m.proxy.clone();
    let Some(database) = shown_mut(m) else { return };
    if database.sql.is_some() || database.page.take().is_some() {
        return;
    }
    let Some(table) = database.table().map(str::to_owned) else { return };
    database.page = Some(Page { table: table.clone(), schema: None, top: 0, lines: None });
    database.read_schema(&proxy, table);
}

/// Goes up one page of the database; `false` on the list of tables, which has no page above it. Since v0.21.0.
pub fn up(m: &mut Model) -> bool {
    remember(m);
    let Some(database) = shown_mut(m) else { return false };
    if database.sql.is_some() {
        match &mut database.grid {
            Some(grid) if grid.row.is_some() => grid.row = None,
            _ => sql::leave(m),
        }
        return true;
    }
    if database.page.take().is_some() {
        return true;
    }
    match &mut database.grid {
        Some(grid) if grid.row.is_some() => grid.row = None,
        Some(_) => database.grid = None,
        None => return false,
    }
    true
}

/// Backspace and `-`: up one page, and from the list of tables to the file list.
fn back(m: &mut Model) {
    if !up(m) {
        m.focus = Focus::List;
    }
}

/// A press on a breadcrumb segment: the file's name goes back to the list of tables, and the table's name to its page.
/// Since v0.21.0.
pub fn crumb(m: &mut Model, segment: usize) {
    match segment {
        0 => while up(m) {},
        1 => {
            let deeper = shown_mut(m).is_some_and(|database| {
                database.page.is_some() || database.grid.as_ref().is_some_and(|grid| grid.row.is_some())
            });
            if deeper {
                up(m);
            }
        }
        _ => {}
    }
}

/// `r`: reads the list, and the shown page, again. The list and the schema stay until their answers.
fn reload(m: &mut Model) {
    let proxy = m.proxy.clone();
    m.serial += 2;
    let (serial, page) = (m.serial - 1, m.serial);
    let Some(database) = shown_mut(m) else { return };
    // The SQL page's query runs only when asked: the list alone is read again, and a query that runs goes on.
    if database.sql.is_some() {
        database.expire_counts();
        database.counted_at = None;
        return database.list(&proxy);
    }
    database.serial = serial;
    database.stop = Stop::default();
    database.expire_counts();
    database.counted_at = None;
    database.refresh = Refresh::default();
    database.listed = None;
    if let Some(grid) = &mut database.grid {
        grid.reset(page);
        database.count_table(&proxy);
        database.list_rows(&proxy);
    }
    database.list(&proxy);
}

/// The name `y` copies on the list of tables and on the schema page. Since v0.21.0.
pub fn name_text(m: &Model) -> Option<String> {
    let database = m.shown.database().filter(|_| m.focus == Focus::Reader && m.changes.is_none())?;
    database.table().map(str::to_owned)
}

/// The wheel: moves the page's rows and leaves the cursor. Since v0.21.0.
pub fn scroll(m: &mut Model, lines: isize) {
    let Some(database) = shown_mut(m) else { return };
    database.set_top(database.top().saturating_add_signed(lines));
}

/// The bar's drag: puts `line` at the top. Since v0.21.0.
pub fn to_row(m: &mut Model, line: usize) {
    let Some(database) = shown_mut(m) else { return };
    database.set_top(line);
}

/// Lays the page out for a pane of `width` by `viewport` rows, draws the rows in view, and starts or stops the counts.
/// Returns the page's rows and the top row, for the bar and the footer, or `None` when no database shows.
/// Since v0.21.0.
pub fn sync(
    m: &mut Model,
    ui: &Ui,
    width: usize,
    viewport: usize,
    p: &Palette,
    measure: Measure<'_>,
) -> Option<(usize, usize)> {
    let proxy = m.proxy.clone();
    let reading = m.focus == Focus::Reader && m.changes.is_none() && m.finder.is_none();
    let Shown::Database(database) = &mut m.shown else { return None };
    database.width = width;
    database.count(&proxy, reading && database.grid.is_none() && database.sql.is_none());
    if !reading {
        database.filter_line = None;
    }
    if let Some(sql) = &database.sql {
        let typing = reading && sql.editing;
        if let Some(grid) = &mut database.grid {
            grid.no_cursor = typing;
        }
        return Some(database.draw_sql(ui, width, viewport, p, measure, &proxy));
    }
    if database.page.is_none()
        && let Some(grid) = &mut database.grid
    {
        database.viewport = viewport;
        let (mut lines, total, top) = grid.draw(width, viewport, p, measure);
        if let Some(prompt) = database.prompt(p, measure)
            && let Some(summary) = lines.last_mut()
        {
            *summary = prompt;
        }
        ui.database.show(lines);
        database.read_rows(&proxy);
        let size = |number: u64| usize::try_from(number).unwrap_or(usize::MAX);
        return Some((size(total), size(top)));
    }
    if let Some(page) = &mut database.page {
        database.viewport = viewport;
        if page.lines.as_ref().is_none_or(|(wrapped, _)| *wrapped != width) {
            let kind = database.tables.iter().find(|(table, _)| table.name == page.table).map(|(table, _)| table.kind);
            page.lines = match (&page.schema, kind) {
                (Some(Ok(schema)), Some(kind)) => {
                    Some((width, view::schema(&page.table, kind, schema, width, measure)))
                }
                _ => None,
            };
        }
        let lines: &[view::Line] = page.lines.as_ref().map_or(&[], |(_, lines)| lines);
        page.top = page.top.min(lines.len().saturating_sub(viewport));
        let shown = &lines[page.top..(page.top + viewport).min(lines.len())];
        let drawn = match &page.schema {
            _ if !shown.is_empty() => view::window(shown, p),
            Some(Err(reason)) => view::window(&message(reason, width, measure), p),
            _ => view::window(&message("reading…", width, measure), p),
        };
        ui.database.show(drawn);
        return Some((lines.len(), page.top));
    }
    Some(database.draw_overview(ui, viewport, p, measure))
}

/// A line of text on the schema page in place of the schema.
fn message(text: &str, width: usize, measure: Measure<'_>) -> Vec<view::Line> {
    let text = crate::ui::styled::fit_start(&display_label(text), width.saturating_sub(2), measure);
    vec![view::Line { tone: view::Tone::Muted, at: 2, text }]
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
