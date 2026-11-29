//! The folder view: a selected folder's rows as a table in the reader, a header line and the rows in view. The app builds
//! the lines of the rows it shows (`app/folder.rs`), so a folder of any size costs one screen of cells. The layout is pure
//! and runs without a terminal. Since v0.16.0.

use std::path::Path;

use fmc::diff::Mark;
use fmc::explorer::folder::{Column, GAP, INSET, RIGHT, Row, cell};
use fmc::settings::Icons;
use fmc::text::display_label;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::styled::{Measure, color, fit_start};
use super::tree::{icon, icon_color};

/// The cells a row's icon (or the folder marker of the plain set) takes before its name. Since v0.18.0.
pub const LEAD: usize = 2;

/// What a row shows beside its text: the icon set, the git mark, and whether the entry is ignored (dimmed as the tree
/// dims it). Since v0.18.0.
pub struct Decor<'a> {
    pub icons: Icons,
    pub mark: &'a dyn Fn(&Row) -> Option<Mark>,
    pub ignored: &'a dyn Fn(&Row) -> bool,
}

/// One piece of a table line: the cell it starts at, its text, and its colour. Since v0.16.0.
#[derive(Clone, Debug)]
pub struct Piece {
    pub at: usize,
    pub text: String,
    pub fg: Hex,
    pub bold: bool,
}

impl Piece {
    fn new(at: usize, text: impl Into<String>, fg: Hex) -> Self {
        Self { at, text: text.into(), fg, bold: false }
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
    let mut header = vec![Piece::new(INSET + LEAD, "name", p.dim)];
    header.extend(columns.iter().zip(&spans).map(|(column, &(start, cells))| {
        Piece::new(aligned(*column, start, cells, column.name()), column.name(), p.dim)
    }));
    let rule = "─".repeat(width.saturating_sub(INSET + RIGHT));
    let mut lines = vec![header, vec![Piece::new(INSET, rule, p.border)]];
    for row in rows {
        lines.push(row_line(row, columns, &spans, name_width, p, decor, measure));
    }
    if rows.is_empty() {
        lines.push(vec![Piece::new(INSET, "This folder is empty.", p.muted)]);
    }
    lines
}

/// One row's pieces: its icon (or the plain set's folder marker), its name, and each column's text or git mark. Since
/// v0.18.0.
fn row_line(
    row: &Row,
    columns: &[Column],
    spans: &[(usize, usize)],
    name_width: usize,
    p: &Palette,
    decor: &Decor<'_>,
    measure: Measure<'_>,
) -> Vec<Piece> {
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
    let name_fg = if ignored { p.ignored } else { p.text };
    let name = fit_start(&display_label(&label), name_width.saturating_sub(LEAD), measure);
    let mut line = vec![Piece::new(INSET, glyph, glyph_fg), Piece::new(INSET + LEAD, name, name_fg)];
    for (column, &(start, cells)) in columns.iter().zip(spans) {
        if *column == Column::Git {
            if let Some(mark) = (decor.mark)(row) {
                line.push(Piece { bold: true, ..Piece::new(start, mark.letter, mark.color) });
            }
            continue;
        }
        let text = cell(row, *column);
        if !text.is_empty() {
            line.push(Piece::new(aligned(*column, start, cells, &text), text, p.muted));
        }
    }
    line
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
