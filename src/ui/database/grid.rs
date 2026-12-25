//! A table's grid and the page of one row, as pieces the view paints: only the rows and columns in view are laid out.
//! Since v0.21.0.

use fmc::explorer::folder::{INSET, RIGHT};
use fmc::reader::binary::format_size;
use fmc::reader::database::Cell;
use fmc::text::{display_label, display_text, grouped};
use fmc::theme::{Hex, Palette};

use super::super::folder::Piece;
use super::super::styled::{Measure, fit_middle, fit_start};
use super::{Line, Tone, wrap};

/// The lines the grid takes beside its rows: the header, its rule, a second rule, the details, and the summary.
/// Since v0.21.0.
pub const GRID_CHROME: usize = 5;
/// The widest the row page pads a field's name.
const FIELD_PAD: usize = 16;
/// The cells of the longest type name.
const TYPE_CELLS: usize = 7;
/// The cells of a long column that are enough to keep it where it is rather than scroll to it.
const ENOUGH: usize = 24;
/// The most lines one value takes on the row page.
const VALUE_LINES: usize = 1_000;
/// The lines a row's values take together, past which each takes one.
const ROW_LINES: usize = 10_000;
/// The narrowest the row page's values get beside their names before they go below them.
const VALUE_MIN: usize = 20;

/// The cells the row numbers take, up to the row `last`. Since v0.21.0.
pub fn number_width(last: u64) -> usize {
    grouped(usize::try_from(last).unwrap_or(usize::MAX)).len().max(3)
}

/// The widest a column's text is drawn beside row numbers `number` cells wide: the pane less the separator and the two
/// cells around the text.
fn most(number: usize, width: usize) -> usize {
    width.saturating_sub(INSET + number + 4).max(1)
}

/// The columns in view from the column `left`: each with the cell its separator is at, and the cells its text takes.
/// The last may be cut by the pane's edge. Since v0.21.0.
pub fn placed(widths: &[usize], left: usize, number: usize, width: usize) -> Vec<(usize, usize, usize)> {
    let mut at = INSET + number + 1;
    let most = most(number, width);
    let mut placed = Vec::new();
    for (column, &wide) in widths.iter().enumerate().skip(left) {
        let wide = wide.min(most);
        let room = width.saturating_sub(at + 3);
        // A sliver of a column says nothing.
        if room < wide.min(3) {
            break;
        }
        placed.push((column, at, wide.min(room)));
        if wide > room {
            break;
        }
        at += wide + 3;
    }
    placed
}

/// The leftmost column that keeps the column `cursor` in view, moving from `left` as little as it can: whole, or with
/// its first `ENOUGH` cells when it is wider than that. Since v0.21.0.
pub fn scroll_left(widths: &[usize], left: usize, cursor: usize, number: usize, width: usize) -> usize {
    let shows = |left: usize| {
        let wanted = widths.get(cursor).map_or(0, |&wide| wide.min(most(number, width)).min(ENOUGH));
        placed(widths, left, number, width).iter().any(|&(column, _, cells)| column == cursor && cells >= wanted)
    };
    let mut left = left.min(cursor);
    while left < cursor && !shows(left) {
        left += 1;
    }
    left
}

/// What the grid draws. Since v0.21.0.
pub struct GridPage<'a> {
    pub columns: &'a [String],
    pub widths: &'a [usize],
    /// Whether each column holds numbers, once its first value has shown.
    pub numeric: &'a [Option<bool>],
    /// The sorted column, and whether it goes down.
    pub sort: Option<(usize, bool)>,
    pub left: usize,
    /// The rows in view: each one's position from 0, and its cells, `None` while they are read.
    pub rows: &'a [(u64, Option<&'a [Cell]>)],
    /// The cursor's line among the rows, and its column.
    pub cursor: (Option<usize>, usize),
    /// The cells of the row numbers (`number_width`).
    pub number: usize,
    /// A line in place of the rows.
    pub note: Option<(String, Hex)>,
    /// The column's name and the value under the cursor.
    pub detail: Option<(&'a str, &'a Cell)>,
    pub summary: String,
    pub width: usize,
}

/// The grid's lines: the header, a rule, the rows in view, a rule, the value under the cursor, and the summary.
/// Since v0.21.0.
pub fn grid(page: &GridPage<'_>, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let width = page.width;
    let number = page.number;
    let columns = placed(page.widths, page.left, number, width);
    let right = |at: usize, cells: usize, text: String, fg: Hex| {
        Piece::new(at + cells.saturating_sub(measure(&text)), text, fg)
    };
    let rule = || vec![Piece::new(0, "─".repeat(width + 1), p.border)];

    let mut header = vec![right(INSET, number, "#".into(), p.dim)];
    for &(column, at, cells) in &columns {
        header.push(Piece::new(at, "│", p.border));
        let arrow = page.sort.filter(|&(sorted, _)| sorted == column).map(|(_, desc)| if desc { " ↓" } else { " ↑" });
        // The name gives up cells for the arrow, so the direction shows however narrow the column is.
        let mut name =
            fit_start(&display_label(&page.columns[column]), cells - arrow.map_or(0, |_| 2).min(cells), measure);
        name.push_str(arrow.unwrap_or_default());
        let fg = if column == page.cursor.1 { p.text } else { p.dim };
        // A column of numbers has its name over their ends.
        let flush = page.numeric.get(column) == Some(&Some(true));
        header.push(if flush { right(at + 2, cells, name, fg) } else { Piece::new(at + 2, name, fg) });
    }
    let mut lines = vec![header, rule()];

    for (index, &(row, cells_of)) in page.rows.iter().enumerate() {
        let selected = page.cursor.0 == Some(index);
        let position = grouped(usize::try_from(row + 1).unwrap_or(usize::MAX));
        let mut line = vec![Piece::new(0, if selected { "▎" } else { " " }, p.accent)];
        line.push(right(INSET, number, position, if selected { p.accent } else { p.dim }));
        for &(column, at, cells) in &columns {
            let on_cursor = selected && column == page.cursor.1;
            line.push(Piece::new(at, "│", p.border));
            let (text, fg, flush) = match cells_of.map(|cells| cells.get(column)) {
                // Still read: dim dots keep the row's place.
                None => ("·".repeat(cells.min(3)), p.dim, false),
                Some(None) => continue,
                Some(Some(cell)) => {
                    let fg = match cell {
                        // The cursor's surfaces take more of the dim colour's contrast than the value can spare.
                        _ if on_cursor => p.text,
                        Cell::Null if selected => p.muted,
                        Cell::Null => p.dim,
                        Cell::Blob { .. } => p.muted,
                        _ => p.text,
                    };
                    (fit_start(&cell.shown(), cells, measure), fg, matches!(cell, Cell::Integer(_) | Cell::Real(_)))
                }
            };
            let mut text = if flush { right(at + 2, cells, text, fg) } else { Piece::new(at + 2, text, fg) };
            if on_cursor {
                // Brackets and a surface of its own mark the cell, so it shows without colour too.
                let bg = Some(p.selection_bg);
                line.push(Piece { bg, ..Piece::new(at + 1, " ".repeat(cells + 2), p.text) });
                line.push(Piece { bg, ..Piece::new(at + 1, "[", p.accent) });
                line.push(Piece { bg, ..Piece::new(at + 2 + cells, "]", p.accent) });
                text.bg = bg;
                text.bold = true;
            }
            line.push(text);
        }
        if selected {
            for piece in &mut line {
                piece.bg = piece.bg.or(Some(p.row_active_bg));
            }
            line.insert(0, Piece { bg: Some(p.row_active_bg), ..Piece::new(0, " ".repeat(width), p.text) });
        }
        lines.push(line);
    }
    let fit = |text: &str| fit_start(text, width.saturating_sub(INSET + RIGHT), measure);
    if let Some((note, fg)) = &page.note {
        lines.push(vec![Piece::new(INSET, fit(note), *fg)]);
    }
    lines.push(rule());
    lines.push(page.detail.map_or_else(Vec::new, |(name, cell)| detail(name, cell, width, p, measure)));
    lines.push(vec![Piece::new(INSET, fit(&page.summary), p.dim)]);
    lines
}

/// The line under the grid: the column's name, the value's type and size, and as much of the value as fits.
fn detail(name: &str, cell: &Cell, width: usize, p: &Palette, measure: Measure<'_>) -> Vec<Piece> {
    let end = width.saturating_sub(RIGHT);
    let name = fit_middle(&display_label(name), (width / 3).max(8), measure);
    let mut at = INSET;
    let mut line = Vec::new();
    let mut push = |text: String, fg: Hex, bold: bool, gap: usize| {
        let text = fit_start(&text, end.saturating_sub(at), measure);
        if !text.is_empty() {
            let cells = measure(&text);
            line.push(Piece { bold, ..Piece::new(at, text, fg) });
            at += cells + gap;
        }
    };
    let (value, kind, size) = (cell.shown(), cell.type_name(), cell.bytes().map(format_size));
    // A value that does not fit takes the room of its size first, then of its type.
    let room = end.saturating_sub(INSET + measure(&name) + 2 + measure(&value));
    let with_type = measure(kind) + 2;
    let with_size = size.as_ref().map_or(0, |size| measure(size) + 3);
    push(name, p.accent_soft, true, 2);
    if with_type <= room {
        push(kind.into(), p.muted, false, 2);
        if let Some(size) = size.filter(|_| with_type + with_size <= room) {
            push(size, p.muted, false, 3);
        }
    }
    push(value, p.text, false, 0);
    line
}

/// A line in place of the row page: the row being read, or why it cannot be. Since v0.21.0.
pub fn notice(text: &str, fg: Hex, width: usize, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    vec![vec![Piece::new(INSET, fit_start(&display_label(text), width.saturating_sub(INSET + RIGHT), measure), fg)]]
}

/// One line of the row page, with no colour yet. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowLine {
    /// The field the line belongs to.
    pub field: usize,
    /// The field's name and type, on its first line.
    pub label: Option<(String, &'static str)>,
    /// The cells the type starts at.
    pub type_at: usize,
    pub tone: Tone,
    pub at: usize,
    pub text: String,
}

/// The row page's lines for a pane `width` cells wide, and the line each field starts at: the name, the type, and the
/// value, wrapped. A pane too narrow for them beside each other puts the value below. Since v0.21.0.
pub fn row_lines(columns: &[String], cells: &[Cell], width: usize, measure: Measure<'_>) -> (Vec<RowLine>, Vec<usize>) {
    let names: Vec<String> = columns.iter().map(|name| display_label(name)).collect();
    let pad = names.iter().map(|name| measure(name)).max().unwrap_or(0).min(FIELD_PAD);
    let beside = INSET + pad + 2 + TYPE_CELLS + 2;
    let stacked = width < beside + VALUE_MIN;
    let value_at = if stacked { INSET * 3 } else { beside };
    let mut lines = Vec::new();
    let mut starts = Vec::new();
    for (field, (name, cell)) in names.iter().zip(cells).enumerate() {
        starts.push(lines.len());
        let name_cells = if stacked { width.saturating_sub(INSET + 2 + TYPE_CELLS + RIGHT).max(8) } else { pad };
        let name = fit_middle(name, name_cells, measure);
        let type_at = if stacked { INSET + measure(&name) + 2 } else { INSET + pad + 2 };
        let mut label = Some((name, cell.type_name()));
        if stacked {
            let label = label.take();
            lines.push(RowLine { field, label, type_at, tone: Tone::Text, at: value_at, text: String::new() });
            // The type on the line above already says `NULL`.
            if matches!(cell, Cell::Null) {
                continue;
            }
        }
        let most = if lines.len() < ROW_LINES { VALUE_LINES } else { 1 };
        for line in value_lines(cell, value_at, width, measure, most) {
            let Line { tone, at, text } = line;
            lines.push(RowLine { field, label: label.take(), type_at, tone, at, text });
        }
    }
    (lines, starts)
}

/// A value's lines from the cell `at`, each newline its own and each long line wrapped, `most` of them at most and then
/// how much that is of.
fn value_lines(cell: &Cell, at: usize, width: usize, measure: Measure<'_>, most: usize) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut push =
        |tone, text: &str, most| wrap(&mut lines, Line { tone, at, text: text.into() }, width, measure, most);
    match cell {
        Cell::Null => {
            push(Tone::Muted, "NULL", most);
        }
        Cell::Text { text, bytes, cut } => {
            // Line by line, so what is past the bound is neither copied nor wrapped.
            let whole = text.split('\n').all(|line| {
                let line = display_text(line.strip_suffix('\r').unwrap_or(line)).replace('\t', "  ");
                line.split('\n').all(|part| push(Tone::Text, part, most))
            });
            let note = if !whole {
                let shown = if most == 1 { "the first line".into() } else { format!("{} lines", grouped(most)) };
                Some(format!("… shows {shown} of {}", format_size(*bytes)))
            } else {
                cut.then(|| format!("… shows {} of {}", format_size(text.len() as u64), format_size(*bytes)))
            };
            if let Some(note) = note {
                push(Tone::Muted, &note, usize::MAX);
            }
        }
        Cell::Blob { .. } => {
            push(Tone::Muted, &cell.shown(), most);
        }
        Cell::Integer(_) | Cell::Real(_) => {
            push(Tone::Text, &cell.shown(), most);
        }
    }
    lines
}

/// The lines in view as pieces; the lines of the field `selected` take the cursor's surface. Since v0.21.0.
pub fn row_window(lines: &[RowLine], selected: usize, width: usize, p: &Palette) -> Vec<Vec<Piece>> {
    lines
        .iter()
        .map(|line| {
            let on_cursor = line.field == selected;
            let mut pieces = Vec::new();
            if let Some((name, type_name)) = &line.label {
                pieces.push(Piece::new(0, if on_cursor { "▎" } else { " " }, p.accent));
                let fg = if on_cursor { p.accent } else { p.accent_soft };
                pieces.push(Piece { bold: on_cursor, ..Piece::new(INSET, name.clone(), fg) });
                pieces.push(Piece::new(line.type_at, *type_name, p.muted));
            }
            let fg = match line.tone {
                Tone::Muted => p.muted,
                _ => p.text,
            };
            if !line.text.is_empty() {
                pieces.push(Piece::new(line.at, line.text.clone(), fg));
            }
            if on_cursor {
                for piece in &mut pieces {
                    piece.bg = Some(p.row_active_bg);
                }
                pieces.insert(0, Piece { bg: Some(p.row_active_bg), ..Piece::new(0, " ".repeat(width), p.text) });
            }
            pieces
        })
        .collect()
}
