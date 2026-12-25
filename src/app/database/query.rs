//! The filter and the sort of a database's pages: the filter's line, a name filter on the list of tables, a filter and
//! a sort of a table's rows, and the worker that lists the rows they keep. Since v0.21.0.

use std::sync::atomic::Ordering;

use fmc::keys::{Focus, Key};
use fmc::line_edit::{Line, edit_of, is_text};
use fmc::reader::database::{Cell, Query, Sorted};
use fmc::text::display_label;
use fmc::theme::Palette;
use opentui::prelude::AppProxy;

use super::super::Model;
use super::{Database, remember, shown_mut};
use crate::services::database::{self, Answer};
use crate::services::{self, Event};
use crate::ui::folder::Piece;
use crate::ui::styled::Measure;

impl Database {
    /// Lists, on a worker, the rows the shown table's filter and sort keep, when the table is read by such a list.
    pub(super) fn list_rows(&mut self, proxy: &AppProxy) {
        let Some(grid) = &mut self.grid else { return };
        if !grid.start_list() {
            return;
        }
        let (page, table, query, stop) = (grid.id, grid.table.clone(), grid.query.clone(), grid.stop.0.clone());
        let (path, generation) = (self.path.clone(), self.serial);
        services::stream(proxy, move |send| {
            let send = |from, rowids, done| {
                let answer = Answer::List { page, from, rowids, done };
                send(Event::Database { path: path.clone(), generation, answer });
            };
            let mut listed = 0;
            let result = database::run(&path, &stop, |database| {
                // A second attempt lists again from the first row.
                listed = 0;
                database.list(&table, &query, |rowids| {
                    let from = listed;
                    listed += rowids.len();
                    send(from, rowids, None);
                })
            });
            if !stop.load(Ordering::Relaxed) {
                // A list read around another program's write keeps none of its rows.
                let kept = if result.as_ref().is_err_and(|reason| database::locked(reason)) { 0 } else { listed };
                send(kept, Vec::new(), Some(result.map(|(capped, _)| capped)));
            }
        });
    }

    /// Whether the page that shows is a table's grid.
    fn on_grid(&self) -> bool {
        self.page.is_none() && self.grid.as_ref().is_some_and(|grid| grid.row.is_none())
    }

    /// The filter of the page that shows, or `None` for a page with none.
    pub(super) fn page_filter(&self) -> Option<&str> {
        match &self.grid {
            _ if self.page.is_some() => None,
            Some(grid) => {
                // A query with no answer offers no filter; one that failed stays, to be changed or cleared.
                let none = grid.sql.is_some() && !grid.has_rows() && grid.query.filter.is_empty();
                (grid.row.is_none() && !none).then_some(grid.query.filter.as_str())
            }
            None => self.sql.is_none().then_some(&self.filter),
        }
    }

    /// The text "filter by this value" takes from the cell under the cursor, when the value can be matched: a number, or
    /// a text read whole.
    pub(super) fn value_filter(&self) -> Option<String> {
        let cell = self.grid.as_ref().filter(|_| self.on_grid())?.cell()?;
        match cell {
            Cell::Integer(_) | Cell::Real(_) | Cell::Text { cut: false, .. } => {
                cell.copied().ok().filter(|text| !text.trim().is_empty())
            }
            _ => None,
        }
    }

    /// The filter's line as it is drawn in place of the page's summary, while it is open.
    pub(super) fn prompt(&self, p: &Palette, measure: Measure<'_>) -> Option<Vec<Piece>> {
        let line = self.filter_line.as_ref()?;
        let (before, after) = (display_label(line.before()), display_label(line.after()));
        Some(crate::ui::folder::prompt(&before, &after, self.width, p, measure))
    }
}

/// Reads the shown table again under the query `change` leaves, if it differs.
fn requery(m: &mut Model, change: impl FnOnce(&mut Query)) {
    let proxy = m.proxy.clone();
    m.serial += 1;
    let id = m.serial;
    let Some(database) = shown_mut(m) else { return };
    let Some(grid) = &mut database.grid else { return };
    let mut query = grid.query.clone();
    change(&mut query);
    if query == grid.query {
        return;
    }
    // The reads and the list of the old query stop here, so keys typed quickly leave one search running.
    grid.requery(id, query);
    if grid.total.is_none() {
        database.count_table(&proxy);
    }
    database.list_rows(&proxy);
    remember(m);
}

/// Filters the page that shows by `text`, where a blank one filters nothing.
fn set_filter(m: &mut Model, text: &str) {
    let text = if text.trim().is_empty() { "" } else { text };
    let Some(database) = shown_mut(m) else { return };
    if database.grid.is_some() {
        return requery(m, |query| query.filter = text.into());
    }
    if database.filter != text {
        database.filter = text.into();
        let visible = database.visible();
        if !visible.contains(&database.cursor) {
            database.cursor = visible.first().copied().unwrap_or(0);
        }
        (database.top, database.follow) = (0, true);
        remember(m);
    }
}

/// `f` and `/`: opens the filter's line on the list of tables or on a grid, with its filter already in it.
/// Since v0.21.0.
pub(super) fn open_filter(m: &mut Model) {
    let Some(database) = shown_mut(m) else { return };
    let Some(text) = database.page_filter() else { return };
    database.filter_line = Some(Line::with_text(text));
}

/// Whether the filter's line is open and takes the keys. Since v0.21.0.
pub fn filtering(m: &Model) -> bool {
    m.focus == Focus::Reader && m.shown.database().is_some_and(|database| database.filter_line.is_some())
}

/// A key while the filter's line is open: the rows narrow as the text changes, and `Enter` and `Esc` close the line and
/// keep the filter, as in the folder table. Since v0.21.0.
pub fn filter_key(m: &mut Model, key: Key<'_>) {
    let Some(database) = shown_mut(m) else { return };
    if matches!(key.name, "escape" | "return") {
        database.filter_line = None;
        return;
    }
    let Some(line) = database.filter_line.as_mut() else { return };
    if let Some(edit) = edit_of(key) {
        line.edit(edit);
    } else if key.name == "left" {
        line.left();
    } else if key.name == "right" {
        line.right();
    } else if is_text(key.text) {
        line.insert(key.text);
    }
    let text = line.text().to_owned();
    set_filter(m, &text);
}

/// `Esc` on a filtered page: shows every row again. `false` when the page has no filter. Since v0.21.0.
pub(super) fn clear_filter(m: &mut Model) -> bool {
    let active = shown_mut(m).is_some_and(|database| database.page_filter().is_some_and(|text| !text.is_empty()));
    if active {
        set_filter(m, "");
    }
    active
}

/// "Filter by this value" in the grid's menu. Since v0.21.0.
pub(super) fn filter_by_value(m: &mut Model) {
    let Some(text) = shown_mut(m).and_then(|database| database.value_filter()) else { return };
    set_filter(m, &text);
}

/// The name of the grid's column `column`, when the grid shows.
fn column_name(m: &mut Model, column: Option<usize>) -> Option<(String, Query)> {
    let database = shown_mut(m)?;
    let grid = database.grid.as_ref().filter(|_| database.on_grid())?;
    Some((grid.columns.get(column.unwrap_or(grid.column))?.clone(), grid.query.clone()))
}

/// `, s`, `, S`, and `, n`: sorts by the cursor's column, down when `desc`, or goes back to the table's own order with
/// `None`. Since v0.21.0.
pub(super) fn sort(m: &mut Model, desc: Option<bool>) {
    let Some((column, _)) = column_name(m, None) else { return };
    requery(m, |query| query.sort = desc.map(|desc| Sorted { column, desc }));
}

/// A press on a column's header: sorts by it, and a second press turns the order round. Since v0.21.0.
pub(super) fn sort_by_header(m: &mut Model, column: usize) {
    let Some((column, current)) = column_name(m, Some(column)) else { return };
    let desc = current.sort.is_some_and(|sort| sort.column == column && !sort.desc);
    requery(m, |query| query.sort = Some(Sorted { column, desc }));
}
