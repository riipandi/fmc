//! The folder view: a selected folder's rows as a table in the reader, a header line and the rows in view. The app builds
//! the lines of the rows it shows (`app/folder.rs`), so a folder of any size costs one screen of cells. The layout is pure
//! and runs without a terminal. Since v0.16.0.

use fmc::diff::Mark;
use fmc::explorer::folder::{Column, Row, cell};
use fmc::text::display_label;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::styled::{Measure, color, fit_start};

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

/// The table's lines for the rows in view: the header first, then one line per row, and a note when the folder holds
/// nothing. `columns` are the columns that fit `width` cells, and `widths` their widths (`explorer::folder::fitted`).
/// The name takes the cells the columns leave, cut at its end with `…` so its start, which tells names apart, stays in
/// view. `mark` gives a row's git mark for the git column, and a column's text is `explorer::folder::cell`. Since
/// v0.16.0.
pub fn lines(
    rows: &[Row],
    columns: &[Column],
    widths: &[usize],
    width: usize,
    p: &Palette,
    mark: &dyn Fn(&Row) -> Option<Mark>,
    measure: Measure<'_>,
) -> Vec<Vec<Piece>> {
    let used: usize = widths.iter().map(|column| column + 1).sum();
    let name_width = width.saturating_sub(used);
    // Each column starts one cell after the end of the one before it, which the name's cells come before.
    let starts: Vec<usize> = widths
        .iter()
        .scan(name_width, |at, column| {
            *at += 1;
            let start = *at;
            *at += column;
            Some(start)
        })
        .collect();
    let mut header = vec![Piece { bold: true, ..Piece::new(0, "name", p.dim) }];
    header.extend(
        columns.iter().zip(&starts).map(|(column, &at)| Piece { bold: true, ..Piece::new(at, column.name(), p.dim) }),
    );
    let mut lines = vec![header];
    for row in rows {
        let label = if row.is_folder() { format!("{}/", row.name) } else { row.name.clone() };
        let mut line = vec![Piece::new(0, fit_start(&display_label(&label), name_width, measure), p.text)];
        for (column, &at) in columns.iter().zip(&starts) {
            if *column == Column::Git {
                if let Some(mark) = mark(row) {
                    line.push(Piece { bold: true, ..Piece::new(at, mark.letter, mark.color) });
                }
                continue;
            }
            let text = cell(row, *column);
            if !text.is_empty() {
                line.push(Piece::new(at, text, p.muted));
            }
        }
        lines.push(line);
    }
    if rows.is_empty() {
        lines.push(vec![Piece::new(0, "This folder is empty.", p.muted)]);
    }
    lines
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
