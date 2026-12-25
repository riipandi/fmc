//! The database view's lines: the list of tables, one table's schema, and in `grid.rs` its rows, as pieces a grid paints. The layout is pure and
//! runs without a terminal; every name and text from the file is made safe for the screen here. Since v0.21.0.

use fmc::explorer::folder::{GAP, INSET, RIGHT};
use fmc::reader::database::{Kind, Schema};
use fmc::text::{display_label, display_text, grouped};
use fmc::theme::{Hex, Palette};

use super::folder::Piece;
use super::styled::{Measure, fit_middle, fit_start};

mod grid;
mod sql;
pub use grid::{
    GRID_CHROME, GridPage, RowLine, grid, notice, number_width, placed, row_lines, row_window, scroll_left,
};
pub use sql::{editor, said};

/// The lines the list of tables takes beside its tables: the header, its rule, a blank line, and the summary.
/// Since v0.21.0.
pub const CHROME: usize = 4;
/// The narrowest the name column gets before a column beside it is left out.
const NAME_MIN: usize = 14;
/// The cells of the `Kind` and `Columns` columns.
const NARROW: usize = 7;
/// The widest a schema pads a column's name and its type.
const NAME_PAD: usize = 24;
const TYPE_PAD: usize = 16;
/// The most lines the schema page takes.
const SCHEMA_LINES: usize = 10_000;
/// How much of a `CREATE` text the schema page shows.
const SQL_BYTES: usize = 64 * 1024;

/// One table of the list, with its row count as the screen writes it. Since v0.21.0.
pub struct TableRow<'a> {
    pub name: &'a str,
    pub kind: Kind,
    pub columns: Option<usize>,
    pub rows: &'a str,
}

/// What the list of tables shows around its rows. Since v0.21.0.
pub struct Overview {
    /// The index of the selected row among the rows given.
    pub selected: Option<usize>,
    /// The cells the widest row count of the whole list takes, so the column holds still while the list scrolls.
    pub rows_width: usize,
    /// A line in place of the rows: the list being read, none found, or SQLite's reason.
    pub note: Option<(String, Hex)>,
    pub summary: String,
    pub width: usize,
}

/// The word the list and the schema page write for a kind.
fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Table => "table",
        Kind::Virtual => "virtual",
        Kind::View => "view",
    }
}

/// The list's lines for the rows in view: the header, a rule, the rows or the note, a blank line, and the summary. A
/// narrow pane leaves out the column count, then the kind, so the name and the rows stay. Since v0.21.0.
pub fn overview(rows: &[TableRow<'_>], view: &Overview, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let width = view.width;
    let count = view.rows_width.max("Rows".len());
    let room = width.saturating_sub(INSET + RIGHT + count + GAP);
    let columns = room >= NAME_MIN + 2 * (NARROW + GAP);
    let kind = room >= NAME_MIN + NARROW + GAP;
    let name_width = room.saturating_sub((usize::from(columns) + usize::from(kind)) * (NARROW + GAP));
    // Where each column starts; `right` places a number flush with its column's end.
    let kind_at = INSET + name_width + GAP;
    let columns_at = kind_at + if kind { NARROW + GAP } else { 0 };
    let rows_at = columns_at + if columns { NARROW + GAP } else { 0 };
    let right = |at: usize, cells: usize, text: String, fg: Hex| {
        Piece::new(at + cells.saturating_sub(measure(&text)), text, fg)
    };

    let mut header = vec![Piece::new(INSET, "Name", p.dim)];
    if kind {
        header.push(Piece::new(kind_at, "Kind", p.dim));
    }
    if columns {
        header.push(right(columns_at, NARROW, "Columns".into(), p.dim));
    }
    header.push(right(rows_at, count, "Rows".into(), p.dim));
    let mut lines = vec![header, vec![Piece::new(0, "─".repeat(width + 1), p.border)]];

    for (index, row) in rows.iter().enumerate() {
        let selected = view.selected == Some(index);
        let mut line = vec![Piece::new(0, if selected { "▎" } else { " " }, p.accent)];
        let name = fit_middle(&display_label(row.name), name_width, measure);
        line.push(Piece { bold: selected, ..Piece::new(INSET, name, if selected { p.accent } else { p.text }) });
        if kind {
            line.push(Piece::new(kind_at, kind_name(row.kind), p.muted));
        }
        if columns {
            let text = row.columns.map_or_else(|| "–".into(), grouped);
            line.push(right(columns_at, NARROW, text, p.muted));
        }
        line.push(right(rows_at, count, row.rows.to_owned(), p.muted));
        if selected {
            for piece in &mut line {
                piece.bg = Some(p.row_active_bg);
            }
            line.insert(0, Piece { bg: Some(p.row_active_bg), ..Piece::new(0, " ".repeat(width), p.text) });
        }
        lines.push(line);
    }
    let fit = |text: &str| fit_start(text, width.saturating_sub(INSET + RIGHT), measure);
    if let Some((note, fg)) = &view.note {
        lines.push(vec![Piece::new(INSET, fit(note), *fg)]);
    }
    lines.push(Vec::new());
    lines.push(vec![Piece::new(INSET, fit(&view.summary), p.dim)]);
    lines
}

/// What a line of the schema page is, which decides its colour. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Title,
    Heading,
    Text,
    Muted,
}

/// One line of the schema page, with no colour yet, so it holds across a theme change. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub tone: Tone,
    pub at: usize,
    pub text: String,
}

/// The schema page's lines for a pane `width` cells wide: the columns with their types and keys, the indexes, the foreign
/// keys, and the `CREATE` text. A line too long for the pane wraps, so a phone loses nothing. Since v0.21.0.
pub fn schema(name: &str, kind: Kind, schema: &Schema, width: usize, measure: Measure<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut cut = false;
    let mut push = |tone: Tone, at: usize, text: &str| {
        cut |= !wrap(&mut lines, Line { tone, at, text: text.into() }, width, measure, SCHEMA_LINES);
    };
    let heading = |push: &mut dyn FnMut(Tone, usize, &str), title: &str| {
        push(Tone::Muted, 0, "");
        push(Tone::Heading, INSET, title);
    };
    push(Tone::Title, INSET, &format!("{} · {}", display_label(name), kind_name(kind)));

    heading(&mut push, "Columns");
    let names: Vec<String> = schema.columns.iter().map(|column| display_label(&column.name)).collect();
    let types: Vec<String> = schema.columns.iter().map(|column| display_label(&column.declared)).collect();
    let longest = |texts: &[String], most: usize| texts.iter().map(|text| measure(text)).max().unwrap_or(0).min(most);
    let (name_pad, type_pad) = (longest(&names, NAME_PAD), longest(&types, TYPE_PAD));
    for ((column, name), declared) in schema.columns.iter().zip(&names).zip(&types) {
        let mut facts = Vec::new();
        if column.key > 0 {
            facts.push("primary key".to_string());
        }
        if column.not_null {
            facts.push("not null".to_string());
        }
        if let Some(default) = &column.default {
            facts.push(format!("default {}", display_label(default)));
        }
        let pad = |text: &str, cells: usize| " ".repeat(cells.saturating_sub(measure(text)));
        let line =
            format!("{name}{}  {declared}{}  {}", pad(name, name_pad), pad(declared, type_pad), facts.join(" · "));
        push(Tone::Text, INSET * 2, line.trim_end());
    }

    if !schema.indexes.is_empty() {
        heading(&mut push, "Indexes");
        for index in &schema.indexes {
            let columns: Vec<String> = index
                .columns
                .iter()
                .map(|column| column.as_deref().map_or_else(|| "(expression)".into(), display_label))
                .collect();
            let unique = if index.unique { "unique " } else { "" };
            push(Tone::Text, INSET * 2, &format!("{}  {unique}({})", display_label(&index.name), columns.join(", ")));
        }
    }
    if !schema.foreign_keys.is_empty() {
        heading(&mut push, "Foreign keys");
        for key in &schema.foreign_keys {
            let to = key.to.as_deref().map_or_else(String::new, |to| format!(".{}", display_label(to)));
            let text = format!("{} → {}{to}", display_label(&key.from), display_label(&key.table));
            push(Tone::Text, INSET * 2, &text);
        }
    }
    if let Some(sql) = &schema.sql {
        heading(&mut push, "SQL");
        let mut end = sql.len().min(SQL_BYTES);
        while !sql.is_char_boundary(end) {
            end -= 1;
        }
        for line in display_text(&sql[..end]).split('\n') {
            push(Tone::Muted, INSET * 2, &line.replace('\t', "  "));
        }
        if end < sql.len() {
            push(Tone::Muted, INSET * 2, "…");
        }
    }
    if cut {
        lines.push(Line { tone: Tone::Muted, at: INSET, text: "… more than the page holds".into() });
    }
    lines
}

/// Adds `line` to `lines`, cut into as many as the pane needs, at a space where the line has one, while `lines` holds
/// fewer than `most`. `false` when that left some of it out.
fn wrap(lines: &mut Vec<Line>, line: Line, width: usize, measure: Measure<'_>, most: usize) -> bool {
    if lines.len() >= most {
        return false;
    }
    let room = width.saturating_sub(line.at + RIGHT).max(1);
    let mut text = String::new();
    let mut cells = 0;
    for character in line.text.chars() {
        // ASCII is one cell a character, which a value of a megabyte need not ask the terminal about.
        let wide = if character.is_ascii() { 1 } else { measure(character.encode_utf8(&mut [0; 4])) };
        if cells + wide > room && !text.is_empty() {
            // A break at the last space keeps a word whole, unless only the line's indent is left of it.
            let cut = text.rfind(' ').filter(|&at| !text[..at].trim().is_empty()).map_or(text.len(), |at| at + 1);
            let rest = text.split_off(cut);
            lines.push(Line { text: std::mem::replace(&mut text, rest), ..line.clone() });
            if lines.len() >= most {
                return false;
            }
            cells = measure(&text);
        }
        text.push(character);
        cells += wide;
    }
    lines.push(Line { text, ..line });
    true
}

/// The lines in view as pieces, in the palette's colours. Since v0.21.0.
pub fn window(lines: &[Line], p: &Palette) -> Vec<Vec<Piece>> {
    lines
        .iter()
        .map(|line| {
            let (fg, bold) = match line.tone {
                Tone::Title => (p.text, true),
                Tone::Heading => (p.accent_soft, true),
                Tone::Text => (p.text, false),
                Tone::Muted => (p.muted, false),
            };
            vec![Piece { bold, ..Piece::new(line.at, line.text.clone(), fg) }]
        })
        .collect()
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
