//! What acts on a database's page beside moving: the copies, the context menu, and the presses. Since v0.21.0.

use std::time::Instant;

use fmc::keys::{Action, Focus};
use fmc::reader::database::{Cell, row_json};
use fmc::text::{copied_summary, display_label};
use opentui::prelude::*;

use super::super::folder::DOUBLE_CLICK;
use super::super::{Model, layout, write};
use super::grid::Fetch;
use super::query::{filter_by_value, sort_by_header};
use super::{Database, name_text, open, press, remember, shown_mut};
use crate::services::database::{self, Answer};
use crate::ui::footer::Message;
use crate::ui::hints::DatabasePage;
use crate::ui::tree::LIST_TOP;

/// A value's text with the notice its copy takes.
fn copied(cell: &Cell) -> Result<(String, String), String> {
    cell.copied().map(|text| {
        let notice = copied_summary(&text);
        (text, notice)
    })
}

/// A row's JSON with the notice its copy takes.
fn copied_row(columns: &[String], cells: &[Cell]) -> Result<(String, String), String> {
    row_json(columns, cells).map(|(json, blobs)| {
        let notice = if blobs { "Copied the row as JSON; a blob is its size." } else { "Copied the row as JSON." };
        (json, notice.to_string())
    })
}

/// Reads the row under the cursor whole on a worker, for a copy of it or of one of its values.
fn copy_whole(database: &Database, proxy: &AppProxy, column: Option<usize>, number: u64) {
    let Some(grid) = &database.grid else { return };
    let Some(place) = grid.cursor_row() else { return };
    let (table, query, stop) = (grid.table.clone(), grid.query.clone(), grid.stop.0.clone());
    database.ask(proxy, move |path| {
        let gone = || "This row is gone. Press r to read again.".to_string();
        let result = database::run(path, &stop, |database| {
            let mut block = match (&place, column) {
                // By its rowid, one value is read alone.
                (Fetch::At(at, _), Some(column)) => {
                    return database.value(&table, *at, column)?.ok_or_else(gone).and_then(|cell| copied(&cell));
                }
                (Fetch::At(at, _), None) => database.row(&table, *at)?,
                (Fetch::Held(at, shown), _) => database.held_row(&table, &query, *at, shown)?,
                (Fetch::Rows(_), _) => return Err(gone()),
            };
            let cells = block.rows.pop().ok_or_else(gone)?;
            match column {
                Some(column) => cells.get(column).ok_or_else(gone).and_then(copied),
                None => copied_row(&block.columns, &cells),
            }
        });
        Answer::Copy { number, result: result.map(|(text, _)| text) }
    });
}

/// Why the grid that shows has no row to copy, when its cursor is on none.
fn no_row(database: &Database) -> Option<&'static str> {
    let grid = database.grid.as_ref().filter(|grid| database.page.is_none() && grid.row.is_none())?;
    grid.cursor_row().is_none().then(|| grid.no_row())
}

/// `y`: the value under the cursor, or the table's name on a page with no values. A value the grid cut is read whole
/// first. Since v0.21.0.
pub(super) fn copy(m: &mut Model) {
    let proxy = m.proxy.clone();
    let name = name_text(m);
    // Asking is enough to make the copies before this one old, whether or not this one has anything to take.
    m.copies += 1;
    let number = m.copies;
    let Some(database) = shown_mut(m) else { return };
    // A query that has not run, or failed, has no value.
    if database.sql.is_some() && database.grid.as_ref().is_none_or(|grid| !grid.has_rows()) {
        m.database_copy = Some(Err("Nothing to copy.".into()));
        return;
    }
    if let Some(reason) = no_row(database) {
        m.database_copy = Some(Err(reason.into()));
        return;
    }
    let result = match database.grid.as_ref().filter(|_| database.page.is_none()) {
        None => name.map(|name| {
            let notice = copied_summary(&name);
            Ok((name, notice))
        }),
        Some(grid) if grid.row.is_some() => grid.field().map(copied),
        Some(grid) => match grid.cell() {
            // A result holds its values as whole as they are copied.
            Some(Cell::Text { cut: true, .. }) if grid.sql.is_none() => {
                return copy_whole(database, &proxy, Some(grid.column), number);
            }
            cell => cell.map(copied),
        },
    };
    m.database_copy = Some(result.unwrap_or_else(|| Err("The row is still being read.".into())));
}

/// `Y`: the row under the cursor as JSON. Since v0.21.0.
pub(super) fn copy_row(m: &mut Model) {
    let proxy = m.proxy.clone();
    m.copies += 1;
    let number = m.copies;
    let Some(database) = shown_mut(m) else { return };
    let Some(grid) = database.grid.as_ref().filter(|_| database.page.is_none()) else { return };
    if let Some(reason) = no_row(database) {
        m.database_copy = Some(Err(reason.into()));
        return;
    }
    match grid.record().or_else(|| grid.held_row().filter(|_| grid.sql.is_some())) {
        Some(cells) => m.database_copy = Some(copied_row(&grid.columns, cells)),
        None if grid.sql.is_none() => copy_whole(database, &proxy, None, number),
        None => m.database_copy = Some(Err("Nothing to copy yet.".into())),
    }
}

/// Puts what a key or a job asked to copy on the clipboard, and says so in the footer. `false` when there was nothing.
/// Since v0.21.0.
pub fn deliver(app: &App, m: &mut Model) -> bool {
    let Some(copy) = m.database_copy.take() else { return false };
    let (text, error) = match copy {
        Ok((text, notice)) if m.copy_text(app, &text) => (notice, false),
        Ok(_) => (crate::app::scroll::COPY_FAILED.into(), true),
        Err(reason) => (reason, true),
    };
    m.message = Some(Message { text: display_label(&text), error });
    true
}

/// The cell the context menu opens at for `Space`: beside the cursor's line. Since v0.21.0.
pub(super) fn anchor(m: &Model) -> (u16, u16) {
    let line = m.shown.database().and_then(|database| match (&database.page, &database.grid) {
        (Some(_), _) => None,
        (None, Some(grid)) => grid.cursor_line().map(|line| line + database.above()),
        (None, None) => {
            let at = database.visible().iter().position(|&at| at == database.cursor);
            at.and_then(|at| at.checked_sub(database.top)).map(|line| line + 2)
        }
    });
    let line = u16::try_from(line.unwrap_or(0)).unwrap_or(0);
    (layout::width(m, m.columns) + 5, LIST_TOP + line)
}

/// A row of the database's context menu: a key's action, or the one row no key has. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Press(Action),
    FilterByValue,
}

/// Runs the menu row `choice`. Since v0.21.0.
pub fn choose(m: &mut Model, choice: Choice) {
    match choice {
        Choice::Press(action) => {
            press(m, action);
        }
        Choice::FilterByValue => filter_by_value(m),
    }
}

/// The context menu of the page that shows, its rows the page's actions. Since v0.21.0.
pub(super) fn open_menu(m: &mut Model, cell: (u16, u16)) {
    let Some(database) = m.shown.database() else { return };
    let (page, grid) = (database.shown_page(), database.grid.as_ref());
    let row = |action, label, hint| (Choice::Press(action), label, hint, true);
    let schema = row(Action::ToggleMarkdown, "Schema", "m");
    let value = [row(Action::Copy, "Copy value", "y"), row(Action::CopyRow, "Copy row as JSON", "Y")];
    let reload = row(Action::Reload, "Read again", "r");
    let filter = row(Action::FilterTable, "Filter", "f");
    let write = row(Action::OpenQuery, "SQL", "Q");
    let edit = row(Action::OpenQuery, "Edit query", "Q");
    let again = row(Action::Reload, "Run again", "r");
    let filtered = database.page_filter().is_some_and(|text| !text.is_empty());
    let clear = filtered.then(|| row(Action::Escape, "Clear filter", "Esc"));
    let rows: Vec<(Choice, &str, &str, bool)> = match page {
        DatabasePage::Tables => {
            let mut rows = vec![row(Action::Toggle, "Open table", "Enter"), schema];
            rows.extend([row(Action::Copy, "Copy name", "y"), filter]);
            rows.extend(clear);
            rows.extend([write, reload]);
            rows
        }
        DatabasePage::Grid | DatabasePage::Results { row: false } => {
            let result = matches!(page, DatabasePage::Results { .. });
            let by_value = database.value_filter().is_some();
            let mut rows = vec![row(Action::Toggle, "Open row", "Enter"), value[0], value[1], filter];
            rows.push((Choice::FilterByValue, "Filter by this value", "", by_value));
            rows.extend(clear);
            rows.push(row(Action::SortColumn(false), "Sort ascending", ", s"));
            rows.push(row(Action::SortColumn(true), "Sort descending", ", S"));
            if grid.is_some_and(|grid| grid.query.sort.is_some()) {
                rows.push(row(Action::SortNone, "Table's own order", ", n"));
            }
            rows.extend(if result { [edit, again] } else { [schema, write] });
            if !result {
                rows.push(reload);
            }
            rows
        }
        DatabasePage::Row | DatabasePage::Results { row: true } => {
            let tail = if page == DatabasePage::Row { vec![schema, write, reload] } else { vec![edit, again] };
            let step = [row(Action::Jump(-1), "Previous row", "["), row(Action::Jump(1), "Next row", "]")];
            value.into_iter().chain(step).chain(tail).collect()
        }
        DatabasePage::Schema { rows } => {
            let under = if rows { "Rows" } else { "Tables" };
            vec![row(Action::ToggleMarkdown, under, "m"), row(Action::Copy, "Copy table name", "y"), write, reload]
        }
        DatabasePage::Editor { .. } => vec![row(Action::Reload, "Run", "Ctrl+s")],
        DatabasePage::NoResult => [edit, again].into_iter().chain(clear).collect(),
    };
    // A rule parts the groups: the filter, the sort, and what acts on the page as a whole.
    let parts = |choice| {
        matches!(
            choice,
            Choice::Press(
                Action::FilterTable
                    | Action::SortColumn(false)
                    | Action::ToggleMarkdown
                    | Action::Reload
                    | Action::OpenQuery
            )
        )
    };
    let items: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(index, &(choice, label, hint, enabled))| fmc::overlay::Item {
            label: label.into(),
            enabled,
            hint,
            danger: false,
            rule: index > 0 && parts(choice),
        })
        .collect();
    write::show_items(m, cell, items, write::Task::Database(rows.iter().map(|&(choice, ..)| choice).collect()));
}

/// A press at column `x` of the pane and line `line` under its header: a row, a cell, or a field takes the cursor, and a
/// second press on a table or a cell opens it, as `Enter` does. With `menu`, a right press, the menu opens there.
/// Since v0.21.0.
pub fn click(m: &mut Model, x: usize, line: usize, menu: Option<(u16, u16)>) {
    m.focus = Focus::Reader;
    let Some(database) = shown_mut(m) else { return };
    let width = database.width;
    let mut double = false;
    let above = database.above();
    // A press on the editor gives it the keys, and one below it takes them back.
    let editor = line < above;
    if let Some(sql) = &mut database.sql
        && line + 1 != above
    {
        sql.editing = editor;
    }
    // Below the editor, `line` counts from the grid's header.
    let line = line.saturating_sub(above);
    if database.page.is_none() && !editor {
        match &mut database.grid {
            Some(grid) if grid.row.is_some() => grid.press_field(line),
            // A failed or unfinished query has no rows and no header to press.
            Some(grid) if grid.sql.is_some() && !grid.has_rows() => {}
            Some(grid) if line == 0 => {
                if let Some(column) = grid.column_at(x, width) {
                    sort_by_header(m, column);
                }
                return;
            }
            Some(grid) => {
                // The first two lines are the header and its rule.
                if let Some(row) = line.checked_sub(2).and_then(|line| grid.row_at(line)) {
                    let column = grid.column_at(x, width);
                    double = grid.press(row, column);
                }
            }
            None => {
                // The lines are of the tables the name filter keeps.
                let at = line.checked_sub(2).filter(|&line| line < database.viewport).map(|line| database.top + line);
                if let Some(at) = at.and_then(|at| database.visible().get(at).copied()) {
                    double =
                        database.last_click.is_some_and(|(last, when)| last == at && when.elapsed() <= DOUBLE_CLICK);
                    database.last_click = (!double).then(|| (at, Instant::now()));
                    database.cursor = at;
                }
            }
        }
    }
    remember(m);
    match menu {
        Some(cell) => open_menu(m, cell),
        None if double => open(m),
        None => {}
    }
}
