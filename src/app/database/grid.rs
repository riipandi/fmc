//! One table's page on the UI thread: its grid of rows, the page of one row, where both are, and the reads they need.
//! At most one read is in flight; when it ends, the next one is for the place that shows then, so a held key or a
//! dragged bar never queues a read a step. Since v0.21.0.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use fmc::explorer::folder::{INSET, RIGHT};
use fmc::keys::Action;
use fmc::reader::database::{At, BLOCK_ROWS, Block, COLUMN_MAX, Cache, Cell, LIST_ROWS, Query, widths};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::text::{display_label, grouped};
use fmc::theme::Palette;

use super::super::folder::DOUBLE_CLICK;
use super::super::hex::Stop;
use crate::services::database::{Again, Fresh, PageRead};
use crate::ui::database as view;
use crate::ui::folder::Piece;
use crate::ui::styled::Measure;

mod read;
mod refresh;
mod row;

pub use read::Fetch;
pub use row::RowPage;

/// The rows a page holds: blocks of a table paged by rowid, or a source that cannot be paged, read whole, with whether
/// it has more rows than are held.
#[derive(Debug)]
enum Rows {
    Keyed(Cache),
    Held(Option<(Block, bool)>),
}

/// The rows a filter or a sort keeps of a table paged by rowid, as they are listed.
#[derive(Debug, Default)]
struct List {
    rowids: Vec<i64>,
    done: bool,
    /// The list was cut at its cap.
    capped: bool,
    /// The list ended in an error, which holds until the rows are read anew.
    failed: bool,
}

/// One open table. Since v0.21.0.
#[derive(Debug)]
pub struct Grid {
    pub table: String,
    keyed: bool,
    /// Which page this is: an answer for another one is dropped.
    pub id: u64,
    rows: Rows,
    /// The filter and the sort of the rows.
    pub query: Query,
    /// Some while a table paged by rowid is filtered or sorted.
    list: Option<List>,
    pub columns: Vec<String>,
    widths: Vec<usize>,
    /// Whether each column holds numbers, decided by the first value of it that shows.
    numeric: Vec<Option<bool>>,
    /// The blocks whose values the widths cover.
    measured: BTreeSet<u64>,
    /// The table's last row, until its rowid has sized the column that holds it.
    pub last: Option<Block>,
    /// The table's row count, once it is known.
    pub total: Option<u64>,
    /// The row and the column under the cursor, from 0.
    pub cursor: u64,
    pub column: usize,
    top: u64,
    left: usize,
    /// The row lines of the last paint, which the page keys move by.
    viewport: usize,
    /// A move of the cursor scrolls to it at the next paint; a wheel does not.
    follow: bool,
    /// The end was asked for before the count was in.
    to_end: bool,
    /// The read in flight, with the rows it asked for.
    loading: Option<(PageRead, usize)>,
    /// Why the rows cannot be read.
    error: Option<String>,
    pub row: Option<RowPage>,
    /// The keys go to something else, a query's editor, so no row is marked. Since v0.21.0.
    pub no_cursor: bool,
    last_click: Option<(u64, usize, Instant)>,
    /// Stops the page's reads and its count when the page ends.
    pub stop: Stop,
    /// When the rows were last counted.
    pub counted_at: Option<Instant>,
    /// How long the last count took.
    pub took: Duration,
    /// The database changed since `total` was counted.
    pub old_total: bool,
    /// The database changed since the filter or sort was built, or since a held source was read.
    pub changed: bool,
    /// Some when the rows are a query's result: the statement that ran. A sort or a filter runs it again.
    pub sql: Option<String>,
}

impl Grid {
    /// The page of `table`, with the cursor at `place`, a row and a column. Since v0.21.0.
    pub fn new(table: String, keyed: bool, id: u64, total: Option<u64>, place: (u64, usize)) -> Self {
        Self {
            table,
            keyed,
            id,
            rows: if keyed { Rows::Keyed(Cache::default()) } else { Rows::Held(None) },
            query: Query::default(),
            list: None,
            columns: Vec::new(),
            widths: Vec::new(),
            numeric: Vec::new(),
            measured: BTreeSet::new(),
            last: None,
            total,
            cursor: place.0,
            column: place.1,
            top: 0,
            left: 0,
            viewport: 0,
            follow: true,
            no_cursor: false,
            to_end: false,
            loading: None,
            error: None,
            row: None,
            last_click: None,
            stop: Stop::default(),
            counted_at: None,
            took: Duration::ZERO,
            old_total: false,
            changed: false,
            sql: None,
        }
    }

    /// The page of the rows `sql` gives, held as a source that cannot be paged is. Since v0.21.0.
    pub fn result(sql: String, id: u64) -> Self {
        Self { sql: Some(sql), ..Self::new(String::new(), false, id, None, (0, 0)) }
    }

    /// Why the rows cannot be read. Since v0.21.0.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Whether the page has an answer to act on: none before the first read ends, nor after one failed. Since v0.21.0.
    pub fn has_rows(&self) -> bool {
        self.error.is_none() && !self.columns.is_empty()
    }

    /// The values of the row under the cursor, as the grid holds them. Since v0.21.0.
    pub fn held_row(&self) -> Option<&[Cell]> {
        self.values(self.cursor)
    }

    /// Forgets what was read, for `r`: the cursor, the pages, and the filter and sort stay. Since v0.21.0.
    pub fn reset(&mut self, id: u64) {
        let row = self.row.take().map(|row| RowPage { field: row.field, follow: true, ..RowPage::default() });
        let place = (self.cursor, self.column);
        let top = self.top;
        // The widths stay: the table is still open, and a column that narrowed would move the grid.
        let (columns, widths) = (std::mem::take(&mut self.columns), std::mem::take(&mut self.widths));
        let numeric = std::mem::take(&mut self.numeric);
        let query = std::mem::take(&mut self.query);
        let sql = self.sql.take();
        // The count shows until the new one is in.
        let grid = Grid::new(std::mem::take(&mut self.table), self.keyed, id, self.total, place);
        let old_total = self.old_total;
        *self = Grid { row, top, columns, widths, numeric, query, sql, old_total, ..grid };
    }

    /// Reads the rows again under `query`, from the first one. The table's count stays. Since v0.21.0.
    pub fn requery(&mut self, id: u64, query: Query) {
        self.reset(id);
        (self.query, self.cursor, self.top) = (query, 0, 0);
    }

    /// Starts the list a filter or a sort of a table paged by rowid reads by, and says whether there is one to read.
    /// Since v0.21.0.
    pub fn start_list(&mut self) -> bool {
        self.list = (self.keyed && !self.query.is_empty()).then(List::default);
        self.list.is_some()
    }

    /// Rowids of the list, the first of them at `from`, and at its end whether it was cut or why it failed.
    /// Since v0.21.0.
    pub fn listed(&mut self, from: usize, rowids: &[i64], done: Option<&Result<bool, String>>) {
        let Some(list) = &mut self.list else { return };
        // A list that starts over, or is refused, leaves nothing read by its first rows.
        if from < list.rowids.len()
            && let Rows::Keyed(cache) = &mut self.rows
        {
            *cache = Cache::default();
        }
        list.rowids.truncate(from);
        list.rowids.extend_from_slice(rowids);
        let Some(done) = done else { return };
        list.done = true;
        match done {
            Ok(capped) => list.capped = *capped,
            Err(reason) => (list.failed, self.error) = (true, Some(reason.clone())),
        }
        let found = list.rowids.len() as u64;
        if std::mem::take(&mut self.to_end) {
            self.move_to(found.saturating_sub(1));
        } else if self.cursor >= found {
            self.move_to(self.cursor);
        }
    }

    /// Whether the list is still growing.
    fn listing(&self) -> bool {
        self.list.as_ref().is_some_and(|list| !list.done)
    }

    /// Since v0.21.0.
    pub fn keyed(&self) -> bool {
        self.keyed
    }

    /// Whether a held source has more rows than the page holds. Since v0.21.0.
    pub fn capped(&self) -> bool {
        matches!(self.rows, Rows::Held(Some((_, true))))
    }

    /// The rows the page can show: the count, what is listed so far, or what is held.
    fn end(&self) -> Option<u64> {
        if let Some(list) = &self.list {
            return (list.done || !list.rowids.is_empty()).then_some(list.rowids.len() as u64);
        }
        match &self.rows {
            Rows::Keyed(_) => self.total,
            Rows::Held(held) => held.as_ref().map(|(block, _)| block.rows.len() as u64),
        }
    }

    fn values(&self, row: u64) -> Option<&[Cell]> {
        match &self.rows {
            Rows::Keyed(cache) => cache.row(row),
            Rows::Held(held) => held.as_ref()?.0.rows.get(usize::try_from(row).ok()?).map(Vec::as_slice),
        }
    }

    /// The cell under the cursor, once its row is read. Since v0.21.0.
    pub fn cell(&self) -> Option<&Cell> {
        self.values(self.cursor)?.get(self.column)
    }

    /// How the row under the cursor is read whole, by its rowid when that is known, or `None` when there is no row there:
    /// no rows at all, or a list or a source not read that far. Since v0.21.0.
    pub fn cursor_row(&self) -> Option<Fetch> {
        match &self.rows {
            Rows::Keyed(cache) => match &self.list {
                Some(list) => {
                    let rowid = usize::try_from(self.cursor).ok().and_then(|at| list.rowids.get(at));
                    rowid.map(|&rowid| Fetch::At(At::Row(rowid), 1))
                }
                None => {
                    let there = self.total.is_none_or(|total| self.cursor < total);
                    there.then(|| Fetch::At(cache.row_read(self.cursor), 1))
                }
            },
            Rows::Held(_) => Some(Fetch::Held(self.cursor, self.values(self.cursor)?.to_vec())),
        }
    }

    /// Why there is nothing to copy while `cursor_row` is `None`. Since v0.21.0.
    pub fn no_row(&self) -> &'static str {
        if self.end() == Some(0) { "Nothing to copy." } else { "The row is still being read." }
    }

    /// Puts the cursor on `row`, within the rows there are. Since v0.21.0.
    pub fn move_to(&mut self, row: u64) {
        self.to_end = false;
        self.cursor = self.end().map_or(row, |end| row.min(end.saturating_sub(1)));
        self.follow = true;
    }

    /// Since v0.21.0.
    pub fn move_column(&mut self, step: i8) {
        let last = self.columns.len().saturating_sub(1);
        self.column = self.column.saturating_add_signed(isize::from(step)).min(last);
    }

    /// The reader's movement keys, on the grid or on the row page. Since v0.21.0.
    pub fn motion(&mut self, action: Action) {
        if self.row.is_some() {
            return self.row_motion(action);
        }
        let viewport = self.viewport.max(1) as f64;
        let by = |part: f64, direction: i8| (f64::from(direction) * part * viewport).round() as i64;
        let row = match action {
            Action::Scroll(rows) => self.cursor.saturating_add_signed(i64::from(rows)),
            Action::Page(direction) => self.cursor.saturating_add_signed(by(PAGE, direction)),
            Action::HalfPage(direction) => self.cursor.saturating_add_signed(by(HALF_PAGE, direction)),
            Action::Top => 0,
            Action::Bottom => {
                let end = self.end();
                if let Some(end) = end {
                    self.move_to(end.saturating_sub(1));
                }
                // The end is not in yet: the cursor follows it when it is.
                self.to_end = end.is_none() || self.listing();
                return;
            }
            Action::GoToLine(line) => u64::from(line).saturating_sub(1),
            _ => return,
        };
        self.move_to(row);
    }

    /// The wheel and the bar: moves the rows in view and leaves the cursor. Since v0.21.0.
    pub fn scroll_to(&mut self, top: u64) {
        match &mut self.row {
            Some(page) => {
                let lines = page.lines.as_ref().map_or(0, |(_, _, lines, _)| lines.len());
                page.top = usize::try_from(top).unwrap_or(usize::MAX).min(lines.saturating_sub(self.viewport));
            }
            None => {
                let end = self.end().unwrap_or(u64::MAX);
                self.top = top.min(end.saturating_sub(self.viewport as u64));
            }
        }
    }

    /// Since v0.21.0.
    pub fn top(&self) -> u64 {
        self.row.as_ref().map_or(self.top, |page| page.top as u64)
    }

    /// The table's count came in, or `None` when it cannot be counted. Since v0.21.0.
    pub fn counted(&mut self, rows: Option<u64>) {
        let Some(rows) = rows else { return };
        (self.total, self.counted_at, self.old_total) = (Some(rows), Some(Instant::now()), false);
        // A list has its own end.
        if self.list.is_some() {
            return;
        }
        if std::mem::take(&mut self.to_end) {
            self.move_to(rows.saturating_sub(1));
        } else if self.cursor >= rows {
            self.move_to(self.cursor);
        }
    }

    /// A press on the grid: selects the cell, and returns `true` for a second press on it, which opens the row.
    /// Since v0.21.0.
    pub fn press(&mut self, row: u64, column: Option<usize>) -> bool {
        let column = column.unwrap_or(self.column);
        let double =
            self.last_click.is_some_and(|(at, to, when)| (at, to) == (row, column) && when.elapsed() <= DOUBLE_CLICK);
        self.last_click = (!double).then(|| (row, column, Instant::now()));
        self.move_to(row);
        self.column = column;
        double
    }

    /// The row at line `line` of the grid's rows, if there is one. Since v0.21.0.
    pub fn row_at(&self, line: usize) -> Option<u64> {
        let row = self.top + line as u64;
        (line < self.viewport && self.end().is_none_or(|end| row < end)).then_some(row)
    }

    /// The column at `x` cells from the pane's left edge. Since v0.21.0.
    pub fn column_at(&self, x: usize, width: usize) -> Option<usize> {
        let number = self.number_width();
        view::placed(&self.widths, self.left, number, width)
            .into_iter()
            .find(|&(_, at, cells)| x >= at && x < at + cells + 3)
            .map(|(column, ..)| column)
    }

    /// The screen line, from the pane's top, of the cursor's row or field. Since v0.21.0.
    pub fn cursor_line(&self) -> Option<usize> {
        match &self.row {
            Some(page) => {
                let (_, _, _, starts) = page.lines.as_ref()?;
                starts.get(page.field)?.checked_sub(page.top)
            }
            None => Some(usize::try_from(self.cursor.checked_sub(self.top)?).ok()? + 2),
        }
    }

    fn number_width(&self) -> usize {
        view::number_width(self.end().unwrap_or(0).max(self.top + self.viewport as u64))
    }

    /// `row 120 of 5,000,000 · column 2 of 6`, without the count until it is known, then what a filter or a sort adds:
    /// that it still runs or was cut, and the filter's text. A count the database may have moved past is `~5,000,000`.
    /// A line longer than `room` cells leaves out the column.
    fn summary(&self, room: usize, measure: Measure<'_>) -> String {
        // A result has no place until its rows are in.
        if self.sql.is_some() && self.end().is_none() {
            return String::new();
        }
        let number = |row: u64| grouped(usize::try_from(row).unwrap_or(usize::MAX));
        // A list has its own end.
        let about = if self.old_total && self.list.is_none() { "~" } else { "" };
        let mut text = match self.end() {
            Some(0) => format!("{about}0 rows"),
            Some(end) => format!("row {} of {about}{}", number(self.cursor + 1), number(end)),
            None if self.to_end && self.list.is_none() => format!("row {} · counting…", number(self.cursor + 1)),
            None => format!("row {}", number(self.cursor + 1)),
        };
        let mut rest = String::new();
        if self.listing() {
            rest.push_str(if self.query.filters() { " · searching…" } else { " · sorting…" });
        }
        if self.list.as_ref().is_some_and(|list| list.capped) {
            rest.push_str(&format!(" · first {}", grouped(LIST_ROWS)));
        }
        if self.query.filters() {
            rest.push_str(&format!(" · filter {}", display_label(&self.query.filter)));
        }
        if !self.columns.is_empty() && self.end() != Some(0) {
            let column = format!(" · column {} of {}", grouped(self.column + 1), grouped(self.columns.len()));
            if measure(&text) + measure(&column) + measure(&rest) <= room {
                text.push_str(&column);
            }
        }
        text + &rest
    }

    /// The sorted column's place among the columns, and whether it goes down. Since v0.21.0.
    fn sorted(&self) -> Option<(usize, bool)> {
        let sort = self.query.sort.as_ref()?;
        Some((self.columns.iter().position(|name| *name == sort.column)?, sort.desc))
    }

    /// Draws the grid or the row page for a pane `width` by `viewport` lines. Returns the lines to paint, the page's
    /// rows and its top one, for the bar and the footer. Since v0.21.0.
    pub fn draw(
        &mut self,
        width: usize,
        viewport: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (Vec<Vec<Piece>>, u64, u64) {
        if self.row.is_some() {
            return self.draw_row(width, viewport, p, measure);
        }
        self.viewport = viewport.saturating_sub(view::GRID_CHROME);
        let visible = self.viewport.max(1) as u64;
        if std::mem::take(&mut self.follow) {
            self.top = self.top.min(self.cursor).max((self.cursor + 1).saturating_sub(visible));
        }
        self.scroll_to(self.top);
        self.fit_widths(measure);
        let number = self.number_width();
        self.left = view::scroll_left(&self.widths, self.left, self.column, number, width);
        // Before the first answer a table's rows are not known: one line of dots stands for them.
        let end = self.end().unwrap_or(u64::MAX);
        let past = self.top.saturating_add(self.viewport as u64).min(end);
        let known = !self.columns.is_empty();
        let rows: Vec<(u64, Option<&[Cell]>)> =
            if known { (self.top..past).map(|row| (row, self.values(row))).collect() } else { Vec::new() };
        let note = match &self.error {
            Some(reason) => Some((display_label(reason), p.error)),
            None if self.end() == Some(0) && self.query.filters() => Some(("No row matches.".to_string(), p.muted)),
            None if self.end() == Some(0) => Some(("No rows.".to_string(), p.muted)),
            None if !known && self.sql.is_some() => Some(("running… leaving stops it.".to_string(), p.muted)),
            None if !known => Some(("reading…".to_string(), p.muted)),
            None => None,
        };
        let detail = self.cell().map(|cell| (self.columns[self.column].as_str(), cell));
        let page = view::GridPage {
            columns: &self.columns,
            widths: &self.widths,
            numeric: &self.numeric,
            sort: self.sorted(),
            left: self.left,
            rows: &rows,
            cursor: (
                self.cursor.checked_sub(self.top).filter(|_| !self.no_cursor).map(|line| line as usize),
                self.column,
            ),
            number,
            note,
            detail,
            summary: self.summary(width.saturating_sub(INSET + RIGHT), measure),
            width,
        };
        let lines = view::grid(&page, p, measure);
        let total = self.end().unwrap_or_else(|| past.max(self.cursor + 1).min(end));
        (lines, total + view::GRID_CHROME as u64, self.top)
    }

    /// Widens each column for the values of the blocks on screen, and the rowid's for the last row. A width never
    /// narrows while the table is open, so the grid does not move back and forth as it scrolls.
    fn fit_widths(&mut self, measure: Measure<'_>) {
        if self.widths.len() != self.columns.len() {
            self.widths = widths(&self.columns, &[], measure);
            self.numeric = vec![None; self.columns.len()];
            self.measured.clear();
        }
        let grow = |held: &mut [usize], found: Vec<usize>| {
            held.iter_mut().zip(found).for_each(|(wide, found)| *wide = (*wide).max(found));
        };
        for number in self.shown_blocks() {
            if self.measured.contains(&number) {
                continue;
            }
            let rows = match &self.rows {
                Rows::Keyed(cache) => cache.block(number),
                Rows::Held(held) => {
                    held.as_ref().and_then(|(block, _)| block.rows.chunks(BLOCK_ROWS).nth(number as usize))
                }
            };
            let Some(rows) = rows else { continue };
            grow(&mut self.widths, widths(&self.columns, rows, measure));
            for (column, numeric) in self.numeric.iter_mut().enumerate().filter(|(_, numeric)| numeric.is_none()) {
                let first = rows.iter().filter_map(|row| row.get(column)).find(|cell| **cell != Cell::Null);
                *numeric = first.map(|cell| matches!(cell, Cell::Integer(_) | Cell::Real(_)));
            }
            self.measured.insert(number);
        }
        if self.columns.is_empty() {
            return;
        }
        // The sorted column has room for its arrow beside its name.
        if let Some((column, _)) = self.sorted() {
            let wanted = (measure(&display_label(&self.columns[column])) + 2).min(COLUMN_MAX);
            self.widths[column] = self.widths[column].max(wanted);
        }
        let Some(last) = self.last.take().filter(|last| last.columns == self.columns) else { return };
        let (Some(&rowid), Some(cells)) = (last.rowids.first(), last.rows.first()) else { return };
        // Only the values that are the rowid: a `NULL` is no wider than the narrowest column.
        let held = cells.iter().map(|cell| if *cell == Cell::Integer(rowid) { cell.clone() } else { Cell::Null });
        grow(&mut self.widths, widths(&self.columns, &[held.collect()], measure));
    }
}
