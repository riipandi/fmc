//! The SQL page: one statement the user writes, above the grid of its rows. It runs on `Ctrl+s` or `r` and never by
//! itself, in a short read-only job that leaving the page stops. Since v0.21.0.

use fmc::keys::{Focus, Key};
use fmc::line_edit::is_text;
use fmc::lines::Lines;
use fmc::theme::Palette;
use opentui::prelude::AppProxy;

use super::super::{Model, Ui, changes};
use super::grid::Grid;
use super::{Database, open_table, remember, shown_mut, shown_mut_in};
use crate::services::database::MAX_SQL;
use crate::ui::database as view;
use crate::ui::footer::Message;
use crate::ui::styled::Measure;

/// The fewest lines the editor takes.
const EDITOR_MIN: usize = 3;

/// The SQL page of one showing. Its rows are the showing's grid.
#[derive(Debug)]
pub(super) struct Sql {
    pub lines: Lines,
    pub editing: bool,
    /// The table whose page was open, which leaving this page opens again.
    under: Option<String>,
    /// The editor's first line in view.
    top: usize,
    /// The editor's lines of the last paint, without the rule under them; zero while it is not drawn.
    pub height: usize,
}

/// `Q`: the SQL page, or back to its editor. Nothing runs. Since v0.21.0.
pub(super) fn open(m: &mut Model) {
    remember(m);
    let Some(database) = shown_mut_in(&mut m.shown) else { return };
    if !matches!(database.listed, Some(Ok(()))) {
        return;
    }
    database.filter_line = None;
    if let Some(sql) = &mut database.sql {
        sql.editing = true;
        if let Some(grid) = &mut database.grid {
            grid.row = None;
        }
        return;
    }
    database.page = None;
    let under = database.grid.take().map(|grid| grid.table);
    let text = m.database_places.get(&database.path).map_or("", |places| places.sql.as_str());
    let lines = Lines::new(text.split('\n').map(str::to_owned).collect());
    database.sql = Some(Sql { lines, editing: true, under, top: 0, height: 0 });
}

/// Leaves the page: a query that runs is stopped, and the table's page under it is read afresh.
pub(super) fn leave(m: &mut Model) {
    let Some(database) = shown_mut(m) else { return };
    let Some(sql) = database.sql.take() else { return };
    database.grid = None;
    database.filter_line = None;
    database.follow = true;
    let under = sql.under.and_then(|under| database.tables.iter().position(|(table, _)| table.name == under));
    if let Some(at) = under {
        database.cursor = at;
        open_table(m);
    }
}

/// Runs the editor's text. With `again`, the statement that already ran keeps its filter and sort.
pub(super) fn run(m: &mut Model, again: bool) {
    m.serial += 1;
    let id = m.serial;
    let Some(database) = shown_mut(m) else { return };
    let Some(sql) = &database.sql else { return };
    let text = sql.lines.text();
    database.filter_line = None;
    match &mut database.grid {
        // The old read stops with the grid it belonged to.
        Some(grid) if again && grid.sql.as_ref() == Some(&text) => grid.reset(id),
        grid => *grid = Some(Box::new(Grid::result(text, id))),
    }
}

/// Whether the SQL page takes this key itself, before any command: `Ctrl+s`, and in the editor every plain key but
/// `Tab`. Since v0.21.0.
pub fn takes(m: &Model, key: Key<'_>) -> bool {
    let Some(sql) = shown(m).and_then(|database| database.sql.as_ref()) else { return false };
    (key.ctrl && key.name == "s") || (sql.editing && key.plain() && key.name != "tab")
}

/// The database on screen with the reader focused.
fn shown(m: &Model) -> Option<&Database> {
    m.shown.database().filter(|_| m.focus == Focus::Reader && !changes::body_shows(m))
}

/// A key `takes` said yes to. Since v0.21.0.
pub fn key(m: &mut Model, key: Key<'_>) {
    if key.ctrl && key.name == "s" {
        return run(m, false);
    }
    edit(m, |sql| match key.name {
        "escape" => sql.editing = false,
        "return" | "linefeed" => sql.lines.newline(),
        "backspace" => sql.lines.backspace(),
        "delete" => sql.lines.delete(),
        "left" => sql.lines.left(),
        "right" => sql.lines.right(),
        "up" => sql.lines.up(),
        "down" => sql.lines.down(),
        "home" => sql.lines.home(),
        "end" => sql.lines.end(),
        _ if is_text(key.text) => sql.lines.insert(key.text),
        _ => {}
    });
}

/// A paste into the editor, which runs nothing. `false` when the editor does not take it. Since v0.21.0.
pub fn paste(m: &mut Model, text: &str) -> bool {
    let covered = m.overlay.is_some() || m.settings.page.is_some() || m.finder.is_some() || m.command.is_some();
    let editor = shown(m).filter(|database| database.filter_line.is_none()).and_then(|database| database.sql.as_ref());
    let Some(sql) = editor.filter(|sql| sql.editing && !covered) else { return false };
    if sql.lines.text().len().saturating_add(text.len()) > MAX_SQL as usize {
        m.message = Some(Message { text: "The query is too long to paste.".into(), error: true });
        return true;
    }
    // A terminal sends a pasted line break as `\r` as often as `\n`, and a tab would not be typed.
    let text = text.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "  ");
    edit(m, |sql| {
        for (number, line) in text.split('\n').enumerate() {
            if number > 0 {
                sql.lines.newline();
            }
            sql.lines.insert(line);
        }
    });
    true
}

/// Applies `change` to the editor and keeps its text for the next time the page opens.
fn edit(m: &mut Model, change: impl FnOnce(&mut Sql)) {
    let Some(database) = shown_mut_in(&mut m.shown) else { return };
    let Some(sql) = &mut database.sql else { return };
    let before = sql.lines.text();
    change(sql);
    let text = sql.lines.text();
    if text != before {
        m.database_places.entry(database.path.clone()).or_default().sql = text;
        database.drop_stale_error();
    }
}

/// The lines above the result on the SQL page, which the result's scrollbar starts under. Since v0.21.0.
pub fn above(m: &Model) -> usize {
    m.shown.database().map_or(0, Database::above)
}

impl Database {
    /// An error belongs to the text that ran: once the editor holds another, it goes.
    pub(super) fn drop_stale_error(&mut self) {
        let Some(text) = self.sql.as_ref().map(|sql| sql.lines.text()) else { return };
        if self.grid.as_ref().is_some_and(|grid| grid.error().is_some() && grid.sql.as_ref() != Some(&text)) {
            self.grid = None;
        }
    }

    /// The lines of the SQL page above its grid: the editor's and the rule.
    pub(super) fn above(&self) -> usize {
        self.sql.as_ref().filter(|sql| sql.height > 0).map_or(0, |sql| sql.height + 1)
    }

    /// Draws the SQL page: the editor, then the result's grid, its failure, or what to press. A row of the result
    /// takes the whole pane. Returns the result's rows and its top one, without the editor's lines.
    pub(super) fn draw_sql(
        &mut self,
        ui: &Ui,
        width: usize,
        viewport: usize,
        p: &Palette,
        measure: Measure<'_>,
        proxy: &AppProxy,
    ) -> (usize, usize) {
        let whole = self.grid.as_ref().is_some_and(|grid| grid.row.is_some());
        let mut lines = Vec::new();
        if let Some(sql) = &mut self.sql {
            sql.height = 0;
            if !whole {
                let most = (viewport / 3).max(EDITOR_MIN);
                sql.height = sql.lines.lines().len().clamp(EDITOR_MIN, most);
                let caret = sql.lines.row();
                sql.top = sql.top.min(caret).max((caret + 1).saturating_sub(sql.height));
                lines = view::editor(&sql.lines, sql.top, sql.height, sql.editing, width, p, measure);
            }
        }
        let rest = viewport.saturating_sub(lines.len());
        self.viewport = rest;
        let (mut total, mut top) = (0, 0);
        match &mut self.grid {
            Some(grid) => match grid.error() {
                Some(reason) => {
                    lines.extend(view::said(reason, p.error, width, measure));
                    // A line for the filter's prompt to take.
                    lines.push(Vec::new());
                }
                None => {
                    let (drawn, rows, first) = grid.draw(width, rest, p, measure);
                    lines.extend(drawn);
                    let size = |number: u64| usize::try_from(number).unwrap_or(usize::MAX);
                    (total, top) = (size(rows), size(first));
                }
            },
            None => lines.extend(view::said("Ctrl+s runs the query.", p.muted, width, measure)),
        }
        if let Some(prompt) = self.prompt(p, measure)
            && let Some(summary) = lines.last_mut()
        {
            *summary = prompt;
        }
        ui.database.show(lines);
        self.read_rows(proxy);
        (total, top)
    }
}
