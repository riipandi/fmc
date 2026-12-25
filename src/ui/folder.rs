//! The folder view: a selected folder's rows as a table in the reader, a header line, the rows in view, a details line for
//! the selected row, and a summary. The app builds the lines of the rows it shows (`app/folder.rs`), so a folder of any
//! size costs one screen of cells. The layout is pure and runs without a terminal. Since v0.16.0.

use std::ops::Range;
use std::path::Path;

use fmc::diff::Mark;
use fmc::explorer::folder::{Column, Details, GAP, INSET, RIGHT, Row, Sort, cell};
use fmc::settings::Icons;
use fmc::text::display_label;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::styled::{Measure, color, fit_middle, fit_start};
use super::tree::{icon, icon_color};

/// The cells a row's icon (or the folder marker of the plain set) takes before its name. Since v0.18.0.
pub const LEAD: usize = 2;

/// What a row shows beside its text: the icon set, the git state (which colours the name, as the table has no git
/// column), whether the entry is ignored (dimmed as the tree dims it), whether it is marked (its bar takes a `✓`, as the
/// tree's does), and which line is selected (an index into the lines the table is given, the `..` row first when shown).
/// Since v0.19.0.
pub struct Decor<'a> {
    pub icons: Icons,
    pub mark: &'a dyn Fn(&Row) -> Option<Mark>,
    pub ignored: &'a dyn Fn(&Row) -> bool,
    pub marked: &'a dyn Fn(&Row) -> bool,
    pub selected: Option<usize>,
    /// The order the rows are in: the header of its column takes an arrow. Since v0.18.0.
    pub sort: Sort,
}

/// The columns that fit a row, their widths, and the width of the pane they fit (`explorer::folder::fitted`). Since
/// v0.19.0.
#[derive(Clone, Copy)]
pub struct Fit<'a> {
    pub columns: &'a [Column],
    pub widths: &'a [usize],
    pub width: usize,
}

/// One piece of a table line: the cell it starts at, its text, its colour, and the row's background. Since v0.16.0.
#[derive(Clone, Debug)]
pub struct Piece {
    pub at: usize,
    pub text: String,
    pub fg: Hex,
    pub bold: bool,
    /// The selected row's surface, which every piece of the row takes. Since v0.18.0.
    pub bg: Option<Hex>,
    /// The header name under the pointer, which the table underlines when the column can sort. Since v0.19.1.
    pub underline: bool,
}

impl Piece {
    pub(super) fn new(at: usize, text: impl Into<String>, fg: Hex) -> Self {
        Self { at, text: text.into(), fg, bold: false, bg: None, underline: false }
    }
}

/// Where the pointer is over the table: its header at a column, counted from the table's left edge, or a line of the
/// body by its index in the table's lines (the header is line 0). Since v0.19.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    Header(usize),
    Line(usize),
}

/// Where the name's cells end and each column starts: the name takes the cells the columns leave, after the inset and
/// the row's lead, and each column takes a gap before it. Since v0.19.0.
pub fn spans(columns: &[Column], widths: &[usize], width: usize) -> (usize, Vec<(Column, usize, usize)>) {
    let used: usize = widths.iter().map(|column| column + GAP).sum();
    let name_width = width.saturating_sub(INSET + RIGHT + used);
    let mut at = INSET + name_width;
    let placed = columns
        .iter()
        .zip(widths)
        .map(|(&column, &cells)| {
            at += GAP;
            let start = at;
            at += cells;
            (column, start, cells)
        })
        .collect();
    (name_width, placed)
}

/// Shows the pointer over the table's lines. A sortable column's name on the header is underlined. A row, the `..` line
/// included, and the blank space take `hover_bg`, except the selected row, which keeps its own surface. The rule and the
/// text lines (the note, the details, the summary) do not hover. `rows` are the rows' line indices, `selected` the
/// selected row's line, and `sortable` says which columns the header sorts by. Since v0.19.1.
pub fn hover(
    lines: &mut Vec<Vec<Piece>>,
    under: Under,
    rows: Range<usize>,
    selected: Option<usize>,
    fit: Fit<'_>,
    sortable: &dyn Fn(Column) -> bool,
    p: &Palette,
) {
    match under {
        Under::Header(x) => {
            let (_, placed) = spans(fit.columns, fit.widths, fit.width);
            let index = match header_at(fit, x) {
                Some(HeaderCell::Name) => Some(0),
                Some(HeaderCell::Column(column)) if sortable(column) => {
                    placed.iter().position(|&(placed, ..)| placed == column).map(|index| index + 1)
                }
                _ => None,
            };
            if let Some(piece) = index.and_then(|index| lines.first_mut()?.get_mut(index)) {
                piece.underline = true;
            }
        }
        Under::Line(line) => {
            let blank = lines.get(line).is_none_or(Vec::is_empty);
            if !(rows.contains(&line) || blank) || selected == Some(line) {
                return;
            }
            while lines.len() <= line {
                lines.push(Vec::new());
            }
            let shaded = &mut lines[line];
            for piece in shaded.iter_mut() {
                piece.bg = Some(p.hover_bg);
            }
            shaded.insert(0, Piece { bg: Some(p.hover_bg), ..Piece::new(0, " ".repeat(fit.width), p.text) });
        }
    }
}

/// What a click on the header line names: the name, or a column. Since v0.19.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderCell {
    Name,
    Column(Column),
}

/// The header cell at screen column `x` (relative to the table's left edge), or `None` in a gap. Since v0.19.0.
pub fn header_at(fit: Fit<'_>, x: usize) -> Option<HeaderCell> {
    let (name_width, placed) = spans(fit.columns, fit.widths, fit.width);
    if (INSET..INSET + name_width).contains(&x) {
        return Some(HeaderCell::Name);
    }
    placed
        .iter()
        .find(|&&(_, start, cells)| (start..start + cells).contains(&x))
        .map(|&(column, ..)| HeaderCell::Column(column))
}

/// The table's lines for the rows in view: the header, a thin rule, then one line per row, with the `..` row first when
/// `parent` shows it, and the `note` line when there is one (an empty folder, or an unreadable one). `decor` gives a
/// row's git state and whether it is ignored, and a column's text is `explorer::folder::cell`. Since v0.19.0.
pub fn lines(
    rows: &[&Row],
    parent: bool,
    fit: Fit<'_>,
    note: Option<(&str, Hex)>,
    p: &Palette,
    decor: &Decor<'_>,
    measure: Measure<'_>,
) -> Vec<Vec<Piece>> {
    let (name_width, placed) = spans(fit.columns, fit.widths, fit.width);
    let mut header = vec![Piece::new(INSET + LEAD, header_label("name", decor.sort.marks(None), decor.sort), p.dim)];
    header.extend(placed.iter().map(|&(column, start, cells)| {
        let label = header_label(column.name(), decor.sort.marks(Some(column)), decor.sort);
        Piece::new(aligned(column, start, cells, &label), label, p.dim)
    }));
    // The rule runs to the panel's inner edge, as the reader's header hairline does, so one cell past the table's width:
    // the narrow bar's column, which is free while the table does not scroll. The grid clips the rule where a thumb
    // takes the column. Only the header text is inset.
    let rule = "─".repeat(fit.width + 1);
    let mut lines = vec![header, vec![Piece::new(0, rule, p.border)]];
    let items = parent.then_some(None).into_iter().chain(rows.iter().copied().map(Some));
    for (index, item) in items.enumerate() {
        let selected = decor.selected == Some(index);
        let mut line = row_line(item, &placed, name_width, p, decor, measure, selected);
        if selected {
            // The surface fills the row's whole width, so the pieces sit on it as the tree's selected row does.
            for piece in &mut line {
                piece.bg = Some(p.row_active_bg);
            }
            line.insert(0, Piece { bg: Some(p.row_active_bg), ..Piece::new(0, " ".repeat(fit.width), p.text) });
        }
        lines.push(line);
    }
    if let Some((text, fg)) = note {
        lines.push(vec![Piece::new(INSET, text, fg)]);
    }
    lines
}

/// One row's pieces: the selection bar or the mark, its icon (or the plain set's folder marker), its name, and each
/// column's text. The `..` row (`None`) is its bar and its name alone. Since v0.19.0.
fn row_line(
    row: Option<&Row>,
    columns: &[(Column, usize, usize)],
    name_width: usize,
    p: &Palette,
    decor: &Decor<'_>,
    measure: Measure<'_>,
    selected: bool,
) -> Vec<Piece> {
    let marked = row.is_some_and(|row| (decor.marked)(row));
    let bar = if marked {
        Piece::new(0, "✓", p.accent_soft)
    } else if selected {
        Piece::new(0, "▎", p.accent)
    } else {
        Piece::new(0, " ", p.accent)
    };
    let Some(row) = row else {
        let fg = if selected { p.accent } else { p.dim };
        return vec![bar, Piece { bold: selected, ..Piece::new(INSET + LEAD, "..", fg) }];
    };
    let folder = row.is_folder();
    let link = row.is_link();
    let extension = extension(&row.name);
    let ignored = (decor.ignored)(row);
    let (glyph, glyph_fg) = match decor.icons {
        Icons::Nerd => {
            let fg = if ignored { p.ignored } else { icon_color(folder, link, &extension, p) };
            (format!("{} ", icon(folder, false, link, &extension)), fg)
        }
        Icons::Plain => (if folder { "▸ " } else { "  " }.to_string(), if ignored { p.ignored } else { p.dim }),
    };
    let label = if folder { format!("{}/", row.name) } else { row.name.clone() };
    let name_fg = if selected {
        p.accent
    } else if ignored {
        p.ignored
    } else {
        (decor.mark)(row).map_or(p.text, |mark| mark.color)
    };
    let name = fit_middle(&display_label(&label), name_width.saturating_sub(LEAD), measure);
    let name_piece = Piece { bold: selected, ..Piece::new(INSET + LEAD, name, name_fg) };
    let mut line = vec![bar, Piece::new(INSET, glyph, glyph_fg), name_piece];
    for &(column, start, cells) in columns {
        let text = cell(row, column);
        if !text.is_empty() {
            line.push(Piece::new(aligned(column, start, cells, &text), text, p.muted));
        }
    }
    line
}

/// A header's text: the column's name, and an arrow when the table is ordered by it (`↑` up, `↓` reversed). Since
/// v0.18.0.
fn header_label(name: &str, marked: bool, sort: Sort) -> String {
    match (marked, sort.desc) {
        (false, _) => name.to_string(),
        (true, false) => format!("{name} ↑"),
        (true, true) => format!("{name} ↓"),
    }
}

/// Where a column's text starts: at its start, or flush with its end for the numeric columns. Since v0.18.0.
fn aligned(column: Column, start: usize, cells: usize, text: &str) -> usize {
    match column {
        Column::Size | Column::Items => start + cells.saturating_sub(text.chars().count()),
        _ => start,
    }
}

/// The lowercase extension of a name, without its dot, as the tree's icon lookup reads it. Since v0.18.0.
fn extension(name: &str) -> String {
    Path::new(name).extension().map_or_else(String::new, |ext| ext.to_string_lossy().to_lowercase())
}

/// The filter's line under the rows while it takes the keys: the text before the caret, the caret, and the text after it.
/// Since v0.19.0.
pub fn prompt(before: &str, after: &str, width: usize, p: &Palette, measure: Measure<'_>) -> Vec<Piece> {
    let text = format!("filter {before}▏{after}");
    vec![Piece::new(INSET, fit_start(&text, width.saturating_sub(INSET + RIGHT), measure), p.text)]
}

/// The details block under the rows, dimmed: the name with its size and mode, then the times. Each line fits the table's
/// width on its own. A field drops in the order created, mode, size, and the name is cut in the middle only when nothing
/// else fits. A missing row leaves two empty lines, so the table keeps its height. Since v0.19.0.
pub fn details(detail: Option<&Details>, width: usize, p: &Palette, measure: Measure<'_>) -> [Vec<Piece>; 2] {
    let Some(detail) = detail else { return [Vec::new(), Vec::new()] };
    let room = width.saturating_sub(INSET + RIGHT);
    let name_line = [(true, true), (true, false), (false, false)]
        .into_iter()
        .map(|(bytes, mode)| {
            let mut fields = vec![detail.name.as_str()];
            fields.extend(detail.bytes.as_deref().filter(|_| bytes));
            if mode {
                fields.push(detail.mode.as_str());
            }
            fields.join(" · ")
        })
        .find(|text| measure(text) <= room)
        .unwrap_or_else(|| fit_middle(&detail.name, room, measure));
    let both = detail.created.as_ref().map(|created| format!("{created} · {}", detail.modified));
    let times = both.filter(|text| measure(text) <= room).unwrap_or_else(|| fit_start(&detail.modified, room, measure));
    [vec![Piece::new(INSET, name_line, p.dim)], vec![Piece::new(INSET, times, p.dim)]]
}

/// The summary line under the rows, dimmed, cut at its end to the table's width. Since v0.18.0.
pub fn summary(text: &str, width: usize, p: &Palette, measure: Measure<'_>) -> Vec<Piece> {
    vec![Piece::new(INSET, fit_start(text, width.saturating_sub(INSET + RIGHT), measure), p.dim)]
}

/// Paints every line in the dim colour, with no selection: the table a folder change leaves on screen until its listing
/// arrives. Since v0.19.0.
pub fn dim(lines: &mut [Vec<Piece>], p: &Palette) {
    for piece in lines.iter_mut().flatten() {
        piece.fg = p.dim;
        piece.bold = false;
        piece.bg = None;
    }
}

/// The table's grid: each line's pieces, painted at their cells. Since v0.16.0.
#[derive(Default)]
pub struct Grid {
    /// The pieces of each line, painted at their cells. The bulk editor's box draws its lines with the same grid. Since
    /// v0.19.0.
    pub lines: Vec<Vec<Piece>>,
}

impl Component for Grid {
    fn paint(&self, painter: &mut Painter<'_>) {
        for (y, line) in self.lines.iter().enumerate() {
            for piece in line {
                let style = Style::new().fg(color(piece.fg));
                let style = if piece.bold { style.bold() } else { style };
                let style = if piece.underline { style.underline() } else { style };
                let style = match piece.bg {
                    Some(bg) => style.bg(color(bg)),
                    None => style,
                };
                painter.text(piece.at as i32, y as i32, &piece.text, style);
            }
        }
    }
}

/// A grid of pieces as a widget, which the folder table and the database view draw on. It is hidden while its view does
/// not show, and takes the reader's pane while it does. Since v0.16.0.
pub struct GridView {
    root: Custom<Grid>,
}

impl GridView {
    pub fn new(app: &App) -> Self {
        let root = Custom::new(app, Grid::default()).grow(1.0).min_width(0).min_height(0).visible(false);
        Self { root }
    }

    pub fn widget(&self) -> Custom<Grid> {
        self.root.clone()
    }

    pub fn visible(&self, visible: bool) {
        self.root.visible(visible);
    }

    /// Draws `lines`, replacing the last paint's. Since v0.16.0.
    pub fn show(&self, lines: Vec<Vec<Piece>>) {
        self.root.update(|grid| grid.lines = lines);
    }
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
