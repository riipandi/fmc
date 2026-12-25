//! The database view on the UI thread: a SQLite file's tables as a list, one table's schema, and the worker jobs that
//! read them. Every read is a short job (`services/database.rs`), stopped with the showing that asked for it. The list
//! counts nothing until the reader takes the focus. Since v0.21.0.

use std::path::{Path, PathBuf};
use std::time::Duration;

use fmc::keys::{Action, Focus};
use fmc::reader::binary::format_size;
use fmc::reader::database::{Kind, OpenMode, Schema, Table};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::text::{display_label, grouped};
use fmc::theme::Palette;
use opentui::prelude::AppProxy;

use super::hex::Stop;
use super::reader::{self, Shown};
use super::{Model, Ui};
use crate::services::database::{self, Answer};
use crate::services::{self, Event};
use crate::ui::database as view;
use crate::ui::styled::Measure;

/// How long one table's count on the list may take before it shows `–`.
const COUNT_LIMIT: Duration = Duration::from_secs(2);

/// What is known of a table's row count. A view's is never asked: a view can be any query. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    NotAsked,
    Pending,
    Known(u64),
    Unknown,
}

impl Count {
    /// The count as the list writes it: nothing until it is asked for, `…` while it runs, `–` when there is none.
    fn text(self) -> String {
        match self {
            Count::NotAsked => String::new(),
            Count::Pending => "…".into(),
            Count::Known(rows) => grouped(usize::try_from(rows).unwrap_or(usize::MAX)),
            Count::Unknown => "–".into(),
        }
    }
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
    /// Which showing this is: an answer for another one is dropped.
    serial: u64,
    mode: Option<OpenMode>,
    tables: Vec<(Table, Count)>,
    /// `None` while the list is read, then whether SQLite could read it, with its reason when not.
    listed: Option<Result<(), String>>,
    cursor: usize,
    top: usize,
    /// The table rows of the last paint, which the page keys move by.
    viewport: usize,
    /// A move of the cursor scrolls to it at the next paint; a wheel does not.
    follow: bool,
    /// Some while the schema page shows.
    page: Option<Page>,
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
            serial,
            mode: None,
            tables: Vec::new(),
            listed: None,
            cursor: 0,
            top: 0,
            viewport: 0,
            follow: true,
            page: None,
            stop: Stop::default(),
            counting: None,
        }
    }

    /// The table the schema page is about, else the one under the cursor.
    fn table(&self) -> Option<&str> {
        match &self.page {
            Some(page) => Some(&page.table),
            None => self.tables.get(self.cursor).map(|(table, _)| table.name.as_str()),
        }
    }

    /// The breadcrumb of a page under the list, after the file's name. Since v0.21.0.
    pub fn trail(&self) -> Option<Vec<String>> {
        let page = self.page.as_ref()?;
        let file = display_label(&self.path.file_name().unwrap_or_default().to_string_lossy());
        Some(vec![file, display_label(&page.table), "schema".into()])
    }

    /// Whether a table's schema page shows. Since v0.21.0.
    pub fn on_schema(&self) -> bool {
        self.page.is_some()
    }

    /// Whether the file has a log that was not read, so the rows are those of its last checkpoint. Since v0.21.0.
    pub fn wal_unread(&self) -> bool {
        self.mode == Some(OpenMode::WalUnread)
    }

    /// The scroll's row in the page that shows.
    fn set_top(&mut self, top: usize) {
        match &mut self.page {
            Some(page) => {
                let lines = page.lines.as_ref().map_or(0, |(_, lines)| lines.len());
                page.top = top.min(lines.saturating_sub(self.viewport));
            }
            None => self.top = top.min(self.tables.len().saturating_sub(self.viewport)),
        }
    }

    fn top(&self) -> usize {
        self.page.as_ref().map_or(self.top, |page| page.top)
    }

    fn list(&self, proxy: &AppProxy) {
        let (path, generation, stop) = (self.path.clone(), self.serial, self.stop.0.clone());
        services::spawn(proxy, move || {
            let answer = Answer::Tables(database::run(&path, &stop, |database| database.tables()));
            Event::Database { path, generation, answer }
        });
    }

    fn read_schema(&self, proxy: &AppProxy, table: String) {
        let (path, generation, stop) = (self.path.clone(), self.serial, self.stop.0.clone());
        services::spawn(proxy, move || {
            let result = database::run(&path, &stop, |database| database.schema(&table)).map(|(schema, _)| schema);
            Event::Database { path, generation, answer: Answer::Schema { table, result } }
        });
    }

    /// Counts the tables not yet counted while `reading`, on one worker, and stops it when the reader is left.
    fn count(&mut self, proxy: &AppProxy, reading: bool) {
        if !reading {
            if self.counting.take().is_some() {
                for (_, count) in &mut self.tables {
                    if *count == Count::Pending {
                        *count = Count::NotAsked;
                    }
                }
            }
            return;
        }
        // Not while the list is read: a count is reported by its table's place, which a new list may move.
        if self.counting.is_some() || !matches!(self.listed, Some(Ok(()))) {
            return;
        }
        let mut wanted = Vec::new();
        for (index, (table, count)) in self.tables.iter_mut().enumerate() {
            if *count == Count::NotAsked {
                *count = Count::Pending;
                wanted.push((index, table.name.clone()));
            }
        }
        if wanted.is_empty() {
            return;
        }
        let stop = Stop::default();
        let flag = stop.0.clone();
        self.counting = Some(stop);
        let (path, generation) = (self.path.clone(), self.serial);
        services::stream(proxy, move |send| {
            database::count_each(&path, &wanted, &flag, COUNT_LIMIT, |table, rows| {
                let answer = Answer::Rows { table, rows };
                send(Event::Database { path: path.clone(), generation, answer });
            });
        });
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
    match &mut m.shown {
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
    let database = Database::new(path, size, m.serial);
    database.list(&m.proxy);
    m.shown = Shown::Database(Box::new(database));
    m.search = None;
    m.restore = None;
}

/// A job's answer. One for another showing is dropped. Since v0.21.0.
pub fn answer(m: &mut Model, path: &Path, generation: u64, answer: &Answer) {
    let kept = m.database_places.get(path).cloned();
    let proxy = m.proxy.clone();
    let Some(shown) = covered_mut(m).filter(|shown| shown.path == path && shown.serial == generation) else { return };
    match answer {
        Answer::Tables(Ok((tables, mode))) => {
            // The cursor stays on its table by name, across a reload and a showing left and come back to.
            let at = shown.table().map(str::to_owned).or(kept);
            shown.tables = tables
                .iter()
                .map(|table| {
                    let count = if table.kind == Kind::View { Count::Unknown } else { Count::NotAsked };
                    (table.clone(), count)
                })
                .collect();
            shown.cursor = at.and_then(|at| tables.iter().position(|table| table.name == at)).unwrap_or(0);
            shown.follow = true;
            shown.mode = Some(*mode);
            shown.listed = Some(Ok(()));
            shown.counting = None;
            // The schema page of a table that is gone closes; another is read again.
            shown.page = shown.page.take().filter(|page| tables.iter().any(|table| table.name == page.table));
            if let Some(page) = &shown.page {
                let table = page.table.clone();
                shown.read_schema(&proxy, table);
            }
        }
        Answer::Tables(Err(reason)) => {
            shown.tables.clear();
            shown.page = None;
            shown.counting = None;
            shown.listed = Some(Err(reason.clone()));
        }
        Answer::Rows { table, rows } => {
            if let Some((_, count)) = shown.tables.get_mut(*table) {
                *count = rows.map_or(Count::Unknown, Count::Known);
            }
        }
        Answer::Schema { table, result } => {
            if let Some(page) = shown.page.as_mut().filter(|page| page.table == *table) {
                page.schema = Some(result.clone());
                page.lines = None;
            }
        }
    }
}

/// Keeps the cursor's table for the next time this file is shown.
fn remember(m: &mut Model) {
    let Shown::Database(database) = &m.shown else { return };
    let Some((table, _)) = database.tables.get(database.cursor) else { return };
    m.database_places.insert(database.path.clone(), table.name.clone());
}

/// The reader's movement keys: the list moves its cursor, the schema page scrolls. Since v0.21.0.
pub fn motion(m: &mut Model, action: Action) {
    let Some(database) = shown_mut(m) else { return };
    let viewport = database.viewport.max(1) as f64;
    let last = database.tables.len().saturating_sub(1) as isize;
    let from = match database.page {
        Some(_) => database.top(),
        None => database.cursor,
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
            database.cursor = to.min(last.max(0) as usize);
            database.follow = true;
            remember(m);
        }
    }
}

/// `m`: the schema of the table under the cursor, and back. Since v0.21.0.
pub fn schema(m: &mut Model) {
    let proxy = m.proxy.clone();
    let Some(database) = shown_mut(m) else { return };
    if database.page.take().is_some() {
        return;
    }
    let Some(table) = database.table().map(str::to_owned) else { return };
    database.page = Some(Page { table: table.clone(), schema: None, top: 0, lines: None });
    database.read_schema(&proxy, table);
}

/// Goes up one page of the database; `false` on the list of tables, which has no page above it. Since v0.21.0.
pub fn up(m: &mut Model) -> bool {
    let Some(database) = shown_mut(m) else { return false };
    database.page.take().is_some()
}

/// Backspace and `-`: up one page, and from the list of tables to the file list. Since v0.21.0.
pub fn back(m: &mut Model) {
    if !up(m) {
        m.focus = Focus::List;
    }
}

/// A press on a breadcrumb segment: the file's name goes back to the list of tables. Since v0.21.0.
pub fn crumb(m: &mut Model, segment: usize) {
    if segment == 0 {
        up(m);
    }
}

/// `r`: reads the list, and the schema page's table, again. What shows stays until the answer. Since v0.21.0.
pub fn reload(m: &mut Model) {
    let proxy = m.proxy.clone();
    m.serial += 1;
    let serial = m.serial;
    let Some(database) = shown_mut(m) else { return };
    database.serial = serial;
    database.stop = Stop::default();
    database.counting = None;
    database.listed = None;
    database.list(&proxy);
}

/// The name `y` copies: the table of the focused reader's database. Since v0.21.0.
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
    database.count(&proxy, reading);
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
    database.viewport = viewport.saturating_sub(view::CHROME);
    let visible = database.viewport.max(1);
    if std::mem::take(&mut database.follow) {
        database.top = database.top.min(database.cursor).max((database.cursor + 1).saturating_sub(visible));
    }
    database.set_top(database.top);
    let end = (database.top + database.viewport).min(database.tables.len());
    let counts: Vec<String> = database.tables.iter().map(|(_, count)| count.text()).collect();
    let rows: Vec<view::TableRow<'_>> = (database.top..end)
        .map(|index| {
            let (table, _) = &database.tables[index];
            view::TableRow { name: &table.name, kind: table.kind, columns: table.columns, rows: &counts[index] }
        })
        .collect();
    let note = match &database.listed {
        None if database.tables.is_empty() => Some(("reading…".to_string(), p.muted)),
        Some(Err(reason)) => Some((display_label(reason), p.error)),
        Some(Ok(())) if database.tables.is_empty() => Some(("No tables.".to_string(), p.muted)),
        _ => None,
    };
    let overview = view::Overview {
        selected: database.cursor.checked_sub(database.top).filter(|&line| line < rows.len()),
        rows_width: counts.iter().map(|count| measure(count)).max().unwrap_or(0),
        note,
        summary: match database.listed {
            Some(Ok(())) => summary(&database.tables, database.size),
            _ => format_size(database.size),
        },
        width,
    };
    let lines = view::overview(&rows, &overview, p, measure);
    ui.database.show(lines);
    Some((database.tables.len() + view::CHROME, database.top))
}

/// A line of text on the schema page in place of the schema.
fn message(text: &str, width: usize, measure: Measure<'_>) -> Vec<view::Line> {
    let text = crate::ui::styled::fit_start(&display_label(text), width.saturating_sub(2), measure);
    vec![view::Line { tone: view::Tone::Muted, at: 2, text }]
}

/// The line under the list: how many tables and views, and the file's size.
fn summary(tables: &[(Table, Count)], size: u64) -> String {
    let views = tables.iter().filter(|(table, _)| table.kind == Kind::View).count();
    let what = match (tables.len() - views, views) {
        (1, 0) => "1 table".into(),
        (tables, 0) => format!("{} tables", grouped(tables)),
        (0, 1) => "1 view".into(),
        (0, views) => format!("{} views", grouped(views)),
        _ => format!("{} tables and views", grouped(tables.len())),
    };
    format!("{what} · {}", format_size(size))
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
