//! The folder view: a selected folder's rows as a table in the reader, a header line and the rows in view. The app builds
//! the lines of the rows it shows (`app/folder.rs`), so a folder of any size costs one screen of cells. The layout is pure
//! and runs without a terminal. Since v0.16.0.

use std::path::Path;

use fmc::diff::Mark;
use fmc::explorer::folder::{Column, GAP, INSET, RIGHT, Row, Sort, cell};
use fmc::settings::Icons;
use fmc::text::display_label;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::styled::{Measure, color, fit_start};
use super::tree::{icon, icon_color};

/// The cells a row's icon (or the folder marker of the plain set) takes before its name. Since v0.18.0.
pub const LEAD: usize = 2;

/// What a row shows beside its text: the icon set, the git mark, whether the entry is ignored (dimmed as the tree dims
/// it), whether it is marked (its bar takes a `✓`, as the tree's does), and which row is selected (an index into the
/// rows the table is given). Since v0.18.0.
pub struct Decor<'a> {
    pub icons: Icons,
    pub mark: &'a dyn Fn(&Row) -> Option<Mark>,
    pub ignored: &'a dyn Fn(&Row) -> bool,
    pub marked: &'a dyn Fn(&Row) -> bool,
    pub selected: Option<usize>,
    /// The order the rows are in: the header of its column takes an arrow. Since v0.18.0.
    pub sort: Sort,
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
}

impl Piece {
    fn new(at: usize, text: impl Into<String>, fg: Hex) -> Self {
        Self { at, text: text.into(), fg, bold: false, bg: None }
    }
}

/// The table's lines for the rows in view: the header, a thin rule, then one line per row, and a note when the folder
/// holds nothing. `columns` are the columns that fit `width` cells, and `widths` their widths (`explorer::folder::fitted`).
/// Each column has a gap before it; the name takes the cells the columns leave, after the inset and the row's lead, and
/// is cut at its end with `…` so its start, which tells names apart, stays in view. Size and items are right-aligned.
/// `decor` gives a row's git mark and whether it is ignored, and a column's text is `explorer::folder::cell`. Since
/// v0.18.0.
pub fn lines(
    rows: &[Row],
    columns: &[Column],
    widths: &[usize],
    width: usize,
    p: &Palette,
    decor: &Decor<'_>,
    measure: Measure<'_>,
) -> Vec<Vec<Piece>> {
    let used: usize = widths.iter().map(|column| column + GAP).sum();
    let name_width = width.saturating_sub(INSET + RIGHT + used);
    // Each column starts a gap after the end of the one before it; the name's cells come before the first column.
    let mut at = INSET + name_width;
    let spans: Vec<(usize, usize)> = widths
        .iter()
        .map(|&column| {
            at += GAP;
            let start = at;
            at += column;
            (start, column)
        })
        .collect();
    let mut header = vec![Piece::new(INSET + LEAD, header_label("name", decor.sort.marks(None), decor.sort), p.dim)];
    header.extend(columns.iter().zip(&spans).map(|(column, &(start, cells))| {
        let label = header_label(column.name(), decor.sort.marks(Some(*column)), decor.sort);
        Piece::new(aligned(*column, start, cells, &label), label, p.dim)
    }));
    let rule = "─".repeat(width.saturating_sub(INSET + RIGHT));
    let mut lines = vec![header, vec![Piece::new(INSET, rule, p.border)]];
    let placed: Vec<(Column, usize, usize)> =
        columns.iter().zip(&spans).map(|(c, &(start, cells))| (*c, start, cells)).collect();
    for (index, row) in rows.iter().enumerate() {
        let selected = decor.selected == Some(index);
        let mut line = row_line(row, &placed, name_width, p, decor, measure, selected);
        if selected {
            // The surface fills the row's whole width, so the pieces sit on it as the tree's selected row does.
            for piece in &mut line {
                piece.bg = Some(p.row_active_bg);
            }
            line.insert(0, Piece { bg: Some(p.row_active_bg), ..Piece::new(0, " ".repeat(width), p.text) });
        }
        lines.push(line);
    }
    if rows.is_empty() {
        lines.push(vec![Piece::new(INSET, "This folder is empty.", p.muted)]);
    }
    lines
}

/// One row's pieces: the selection bar or the mark, its icon (or the plain set's folder marker), its name, and each
/// column's text or git mark. Since v0.18.0.
fn row_line(
    row: &Row,
    columns: &[(Column, usize, usize)],
    name_width: usize,
    p: &Palette,
    decor: &Decor<'_>,
    measure: Measure<'_>,
    selected: bool,
) -> Vec<Piece> {
    let folder = row.is_folder();
    let link = row.is_link();
    let extension = extension(&row.name);
    let ignored = (decor.ignored)(row);
    let bar = if (decor.marked)(row) {
        Piece::new(0, "✓", p.accent_soft)
    } else if selected {
        Piece::new(0, "▎", p.accent)
    } else {
        Piece::new(0, " ", p.accent)
    };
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
        p.text
    };
    let name = fit_start(&display_label(&label), name_width.saturating_sub(LEAD), measure);
    let name_piece = Piece { bold: selected, ..Piece::new(INSET + LEAD, name, name_fg) };
    let mut line = vec![bar, Piece::new(INSET, glyph, glyph_fg), name_piece];
    for &(column, start, cells) in columns {
        if column == Column::Git {
            if let Some(mark) = (decor.mark)(row) {
                line.push(Piece { bold: true, ..Piece::new(start, mark.letter, mark.color) });
            }
            continue;
        }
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

/// The summary line under the rows, dimmed, cut at its end to the table's width. Since v0.18.0.
pub fn summary(text: &str, width: usize, p: &Palette, measure: Measure<'_>) -> Vec<Piece> {
    vec![Piece::new(INSET, fit_start(text, width.saturating_sub(INSET + RIGHT), measure), p.dim)]
}

/// The table's grid: each line's pieces, painted at their cells. Since v0.16.0.
#[derive(Default)]
pub struct Grid {
    lines: Vec<Vec<Piece>>,
}

impl Component for Grid {
    fn paint(&self, painter: &mut Painter<'_>) {
        for (y, line) in self.lines.iter().enumerate() {
            for piece in line {
                let style = Style::new().fg(color(piece.fg));
                let style = if piece.bold { style.bold() } else { style };
                let style = match piece.bg {
                    Some(bg) => style.bg(color(bg)),
                    None => style,
                };
                painter.text(piece.at as i32, y as i32, &piece.text, style);
            }
        }
    }
}

/// The folder table's widget. It is hidden while no folder shows, and takes the reader's pane while one does. Since v0.16.0.
pub struct FolderView {
    root: Custom<Grid>,
}

impl FolderView {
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
