//! One table's page on the UI thread: its grid of rows, the page of one row, where both are, and the reads they need.
//! At most one read is in flight; when it ends, the next one is for the place that shows then, so a held key or a
//! dragged bar never queues a read a step. Since v0.21.0.

use std::collections::BTreeSet;
use std::time::Instant;

use fmc::explorer::folder::{INSET, RIGHT};
use fmc::keys::Action;
use fmc::reader::database::{At, BLOCK_ROWS, Block, COLUMN_MAX, Cache, Cell, LIST_ROWS, Query, widths};
use fmc::reader::motion::{HALF_PAGE, PAGE};
use fmc::text::{display_label, grouped};
use fmc::theme::Palette;

use super::super::folder::DOUBLE_CLICK;
use super::super::hex::Stop;
use crate::services::database::PageRead;
use crate::ui::database as view;
use crate::ui::folder::Piece;
use crate::ui::styled::Measure;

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
}

/// What a read asks the database for: rows from a place, at most so many, or the rows with these rowids.
#[derive(Debug, PartialEq)]
pub enum Fetch {
    At(At, usize),
    Rows(Vec<i64>),
}

/// A row read whole: its position and rowid, and its values or why there are none.
type Record = (u64, Option<i64>, Result<Vec<Cell>, String>);

/// The page of one row: the row at the grid's cursor, a field to a line. Since v0.21.0.
#[derive(Debug, Default)]
pub struct RowPage {
    /// The row last read.
    read: Option<Record>,
    pub field: usize,
    top: usize,
    follow: bool,
    /// The lines at the width they were wrapped for, and the line each field starts at.
    lines: Option<(u64, usize, Vec<view::RowLine>, Vec<usize>)>,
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
    last_click: Option<(u64, usize, Instant)>,
    /// Stops the page's reads and its count when the page ends.
    pub stop: Stop,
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
            to_end: false,
            loading: None,
            error: None,
            row: None,
            last_click: None,
            stop: Stop::default(),
        }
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
        let grid = Grid::new(std::mem::take(&mut self.table), self.keyed, id, None, place);
        *self = Grid { row, top, columns, widths, numeric, query, ..grid };
    }

    /// Reads the rows again under `query`, from the first one. The table's count stays. Since v0.21.0.
    pub fn requery(&mut self, id: u64, query: Query) {
        let total = self.total;
        self.reset(id);
        (self.query, self.total, self.cursor, self.top) = (query, total, 0, 0);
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
        list.rowids.truncate(from);
        list.rowids.extend_from_slice(rowids);
        let Some(done) = done else { return };
        list.done = true;
        match done {
            Ok(capped) => list.capped = *capped,
            Err(reason) => self.error = Some(reason.clone()),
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

    /// The field under the row page's cursor, once the row is read. Since v0.21.0.
    pub fn field(&self) -> Option<&Cell> {
        self.record()?.get(self.row.as_ref()?.field)
    }

    /// The row page's values, once they are read. Since v0.21.0.
    pub fn record(&self) -> Option<&[Cell]> {
        let (_, _, cells) = self.row.as_ref()?.read.as_ref().filter(|(at, ..)| *at == self.cursor)?;
        cells.as_ref().ok().map(Vec::as_slice)
    }

    /// The row under the cursor as a query reads it: by its rowid when that is known. Since v0.21.0.
    pub fn at_cursor(&self) -> At {
        match &self.rows {
            Rows::Keyed(cache) => match &self.list {
                Some(list) => {
                    let rowid = usize::try_from(self.cursor).ok().and_then(|at| list.rowids.get(at));
                    rowid.map_or(At::Offset(self.cursor), |&rowid| At::Row(rowid))
                }
                None => cache.row_read(self.cursor),
            },
            Rows::Held(_) => At::Offset(self.cursor),
        }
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

    /// The row page's movement: `j` and `k` take the next field, a line at a time through one taller than the page; the
    /// page keys scroll; `[` and `]` change the row.
    fn row_motion(&mut self, action: Action) {
        let viewport = self.viewport.max(1);
        if let Action::Jump(step) = action {
            let row = self.cursor.saturating_add_signed(i64::from(step));
            return self.move_to(row);
        }
        let Some(page) = &mut self.row else { return };
        let Some((_, _, lines, starts)) = &page.lines else { return };
        let last = starts.len().saturating_sub(1);
        let bottom = lines.len().saturating_sub(viewport);
        let by = |part: f64, direction: i8| (f64::from(direction) * part * viewport as f64).round() as isize;
        match action {
            Action::Scroll(steps) => {
                for _ in 0..steps.unsigned_abs() {
                    let start = starts.get(page.field).copied().unwrap_or(0);
                    let end = starts.get(page.field + 1).copied().unwrap_or(lines.len());
                    if steps > 0 && end > page.top + viewport {
                        page.top += 1;
                    } else if steps < 0 && start < page.top {
                        page.top -= 1;
                    } else {
                        page.field = page.field.saturating_add_signed(if steps > 0 { 1 } else { -1 }).min(last);
                        page.follow = true;
                        // A field below or above the page comes into view here, so the next step sees where it is.
                        show_field(page.field, starts, lines.len(), viewport, &mut page.top);
                    }
                }
            }
            Action::Page(direction) | Action::HalfPage(direction) => {
                let part = if matches!(action, Action::Page(_)) { PAGE } else { HALF_PAGE };
                page.top = page.top.saturating_add_signed(by(part, direction)).min(bottom);
                page.field = starts.iter().rposition(|&start| start <= page.top).unwrap_or(0);
                if starts.get(page.field).is_some_and(|&start| start < page.top) && page.field < last {
                    page.field += 1;
                }
            }
            Action::Top => (page.field, page.top) = (0, 0),
            Action::Bottom => (page.field, page.follow) = (last, true),
            Action::GoToLine(line) => (page.field, page.follow) = ((line as usize).saturating_sub(1).min(last), true),
            _ => {}
        }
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
        self.total = Some(rows);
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

    /// The read the page needs now, if none is in flight. Since v0.21.0.
    pub fn next_read(&mut self) -> Option<(PageRead, Fetch)> {
        if self.loading.is_some() || self.error.is_some() {
            return None;
        }
        let (read, fetch) = if matches!(self.rows, Rows::Held(None)) {
            (PageRead::Held, Fetch::At(At::After(None), 0))
        } else if let Some(page) = &self.row {
            (PageRead::Row(self.cursor), Fetch::At(self.row_place(page)?, 1))
        } else if let Rows::Keyed(cache) = &self.rows {
            match &self.list {
                Some(list) => {
                    let (block, rowids) = self.missing_listed(cache, list)?;
                    (PageRead::Block(block), Fetch::Rows(rowids))
                }
                None => {
                    let (block, at, limit) = self.missing_block(cache)?;
                    (PageRead::Block(block), Fetch::At(at, limit))
                }
            }
        } else {
            return None;
        };
        let asked = match &fetch {
            Fetch::At(_, limit) => *limit,
            Fetch::Rows(rowids) => rowids.len(),
        };
        self.loading = Some((read, asked));
        Some((read, fetch))
    }

    /// The first block in view that holds fewer rows than the list now has for it, with their rowids.
    fn missing_listed(&self, cache: &Cache, list: &List) -> Option<(u64, Vec<i64>)> {
        // Nothing matched: a read of no rows still gives the columns for the header.
        if list.done && list.rowids.is_empty() {
            return self.columns.is_empty().then(|| (0, Vec::new()));
        }
        self.shown_blocks().into_iter().find_map(|block| {
            let first = usize::try_from(block).ok()?.checked_mul(BLOCK_ROWS)?;
            let rowids = list.rowids.get(first..(first + BLOCK_ROWS).min(list.rowids.len()))?;
            (cache.block(block).map_or(0, <[_]>::len) < rowids.len()).then(|| (block, rowids.to_vec()))
        })
    }

    /// Where the row page reads its row from, or `None` when it has it.
    fn row_place(&self, page: &RowPage) -> Option<At> {
        let cursor = self.cursor;
        let last = page.read.as_ref();
        if last.is_some_and(|(at, ..)| *at == cursor) {
            return None;
        }
        // A list names the row; the rows beside it by rowid are not the ones beside it on screen.
        if self.list.is_some() {
            return Some(self.at_cursor()).filter(|at| matches!(at, At::Row(_)));
        }
        // Beside the row last read, its rowid finds this one without counting rows.
        let beside = last.and_then(|&(at, rowid, _)| {
            let rowid = rowid?;
            if at.checked_add(1) == Some(cursor) {
                Some(At::After(Some(rowid)))
            } else {
                (cursor.checked_add(1) == Some(at)).then_some(At::Before(Some(rowid)))
            }
        });
        Some(match (&self.rows, beside) {
            (Rows::Keyed(cache), Some(beside)) if cache.rowid(cursor).is_none() => beside,
            _ => self.at_cursor(),
        })
    }

    /// The blocks of the rows in view and of the cursor's row.
    fn shown_blocks(&self) -> Vec<u64> {
        let rows = BLOCK_ROWS as u64;
        let end = self.end().unwrap_or(u64::MAX);
        let past = self.top.saturating_add(self.viewport.max(1) as u64).min(end);
        let mut blocks: Vec<u64> = (self.top / rows..past.div_ceil(rows)).collect();
        if self.cursor < end && !blocks.contains(&(self.cursor / rows)) {
            blocks.push(self.cursor / rows);
        }
        blocks
    }

    fn missing_block(&self, cache: &Cache) -> Option<(u64, At, usize)> {
        let block = self.shown_blocks().into_iter().find(|&block| !cache.contains(block))?;
        let (at, limit) = cache.block_read(block, self.total);
        Some((block, at, limit))
    }

    /// A read's answer. Returns a notice for the footer when there is something to say. Since v0.21.0.
    pub fn accept(&mut self, read: PageRead, result: Result<(Block, bool), String>) -> Option<String> {
        let (asked, limit) = self.loading.take_if(|(asked, _)| *asked == read)?;
        let (block, more) = match result {
            Ok(answer) => answer,
            Err(reason) => {
                match (asked, &mut self.row) {
                    (PageRead::Row(row), Some(page)) => page.read = Some((row, None, Err(reason))),
                    _ => self.error = Some(reason),
                }
                return None;
            }
        };
        // Columns added or dropped since the first read: what is held names the wrong ones, so it goes.
        if self.columns != block.columns && !block.columns.is_empty() {
            if let Rows::Keyed(cache) = &mut self.rows {
                *cache = Cache::default();
            }
            self.columns.clone_from(&block.columns);
            self.column = self.column.min(self.columns.len().saturating_sub(1));
            self.widths.clear();
        }
        match asked {
            PageRead::Held => {
                self.rows = Rows::Held(Some((block, more)));
                self.total = None;
                if self.to_end {
                    self.to_end = false;
                    self.cursor = u64::MAX;
                }
                self.move_to(self.cursor);
            }
            PageRead::Block(number) => {
                let first = number * BLOCK_ROWS as u64;
                let found = block.rows.len();
                // A short block is the table's end, wherever the count stood.
                if self.list.is_none() && found < limit && (found > 0 || number == 0 || self.total.is_some()) {
                    self.total = Some(first + found as u64);
                    self.counted(self.total);
                }
                let keep = self.shown_blocks();
                if let Rows::Keyed(cache) = &mut self.rows {
                    cache.insert(number, block, &keep);
                }
            }
            PageRead::Row(row) => {
                let at_end = self.total;
                let Some(page) = &mut self.row else { return None };
                let rowid = block.rowids.first().copied();
                match block.rows.into_iter().next() {
                    Some(cells) => page.read = Some((row, rowid, Ok(cells))),
                    None if at_end.is_none() && row > 0 => {
                        self.total = Some(row);
                        self.move_to(row - 1);
                        return Some("No more rows.".into());
                    }
                    None => page.read = Some((row, None, Err("This row is gone. Press r to read again.".into()))),
                }
            }
        }
        None
    }

    /// `Enter` on the grid: the page of the cursor's row, at the field of its column, once there is a row to show.
    /// Since v0.21.0.
    pub fn open_row(&mut self) {
        if self.row.is_none() && !self.columns.is_empty() && self.end() != Some(0) {
            self.row = Some(RowPage { field: self.column, follow: true, ..RowPage::default() });
        }
    }

    /// A press on the row page: the field at line `line` takes the cursor. Since v0.21.0.
    pub fn press_field(&mut self, line: usize) {
        let Some(page) = &mut self.row else { return };
        let Some((_, _, lines, _)) = &page.lines else { return };
        if let Some(line) = lines.get(page.top + line) {
            page.field = line.field;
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
    /// that it still runs or was cut, and the filter's text. A line longer than `room` cells leaves out the column.
    fn summary(&self, room: usize, measure: Measure<'_>) -> String {
        let number = |row: u64| grouped(usize::try_from(row).unwrap_or(usize::MAX));
        let mut text = match self.end() {
            Some(0) => "0 rows".into(),
            Some(end) => format!("row {} of {}", number(self.cursor + 1), number(end)),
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
            cursor: (self.cursor.checked_sub(self.top).map(|line| line as usize), self.column),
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

    fn draw_row(
        &mut self,
        width: usize,
        viewport: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (Vec<Vec<Piece>>, u64, u64) {
        self.viewport = viewport;
        let cursor = self.cursor;
        let Some(page) = &mut self.row else { return (Vec::new(), 0, 0) };
        let message = |text: &str, fg| (view::notice(text, fg, width, measure), 1, 0);
        let cells = match page.read.as_ref().filter(|(at, ..)| *at == cursor) {
            Some((_, _, Ok(cells))) => cells,
            Some((_, _, Err(reason))) => return message(reason, p.error),
            None => return message("reading…", p.muted),
        };
        if page.lines.as_ref().is_none_or(|(row, wrapped, ..)| (*row, *wrapped) != (cursor, width)) {
            let (lines, starts) = view::row_lines(&self.columns, cells, width, measure);
            page.lines = Some((cursor, width, lines, starts));
            page.follow = true;
        }
        let Some((_, _, lines, starts)) = &page.lines else { return (Vec::new(), 0, 0) };
        page.field = page.field.min(starts.len().saturating_sub(1));
        if std::mem::take(&mut page.follow) {
            show_field(page.field, starts, lines.len(), viewport, &mut page.top);
        }
        page.top = page.top.min(lines.len().saturating_sub(viewport));
        let shown = &lines[page.top..(page.top + viewport).min(lines.len())];
        (view::row_window(shown, page.field, width, p), lines.len() as u64, page.top as u64)
    }
}

/// Moves `top` so the field shows: all of it when it fits, and its start when it does not.
fn show_field(field: usize, starts: &[usize], lines: usize, viewport: usize, top: &mut usize) {
    let start = starts.get(field).copied().unwrap_or(0);
    let end = starts.get(field + 1).copied().unwrap_or(lines);
    if start < *top || end - start >= viewport {
        *top = start;
    } else if end > *top + viewport {
        *top = end - viewport;
    }
}
