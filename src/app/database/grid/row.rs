//! The page of one row: its fields, the cursor on them, and how it draws.

use super::*;

/// A row read whole: its position and rowid, and its values or why there are none.
type Record = (u64, Option<i64>, Result<Vec<Cell>, String>);

/// The page of one row: the row at the grid's cursor, a field to a line. Since v0.21.0.
#[derive(Debug, Default)]
pub struct RowPage {
    /// The row last read.
    pub(super) read: Option<Record>,
    pub field: usize,
    pub(super) top: usize,
    pub(super) follow: bool,
    /// The lines at the width they were wrapped for, and the line each field starts at.
    pub(super) lines: Option<(u64, usize, Vec<view::RowLine>, Vec<usize>)>,
}

impl Grid {
    /// The row page's values, once they are read. Since v0.21.0.
    pub fn record(&self) -> Option<&[Cell]> {
        let (_, _, cells) = self.row.as_ref()?.read.as_ref().filter(|(at, ..)| *at == self.cursor)?;
        cells.as_ref().ok().map(Vec::as_slice)
    }

    /// The field under the row page's cursor, once the row is read. Since v0.21.0.
    pub fn field(&self) -> Option<&Cell> {
        self.record()?.get(self.row.as_ref()?.field)
    }

    /// The row page's movement: `j` and `k` take the next field, a line at a time through one taller than the page; the
    /// page keys scroll; `[` and `]` change the row.
    pub(super) fn row_motion(&mut self, action: Action) {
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

    pub(super) fn draw_row(
        &mut self,
        width: usize,
        viewport: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (Vec<Vec<Piece>>, u64, u64) {
        self.viewport = viewport;
        let cursor = self.cursor;
        // A result's row is in what is held; a table's is read whole.
        let held = self.sql.is_some()
            && self.row.as_ref().is_some_and(|page| page.read.as_ref().is_none_or(|(at, ..)| *at != cursor));
        if held && let Some(cells) = self.held_row().map(<[Cell]>::to_vec) {
            self.row.iter_mut().for_each(|page| page.read = Some((cursor, None, Ok(cells.clone()))));
        }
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
