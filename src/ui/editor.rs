//! The bulk name editor's box over the page: its lines with line numbers and a caret, or the review of a rename's plan
//! as `old → new` for each changed line. The box is drawn from pieces, so its layout runs without a terminal, and the
//! view places it centred, as the dialog is. Since v0.19.0.

use fmc::bulk::{Change, Editor, Purpose};
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::folder::{Grid, Piece};
use super::menu::Rect;
use super::styled::{Measure, color, fit_start};

/// The widest box, in the medium and wide tiers. Since v0.19.0.
pub const MAX_WIDTH: u16 = 72;

/// The caret drawn in the line where the typing is. Since v0.19.0.
const CARET: &str = "▏";

/// The cells inside the box's border on each side: the border and one cell of padding. Since v0.19.0.
const PAD: usize = 2;

/// The box for `editor` on a screen of `screen` cells: centred, as wide as the screen allows up to `MAX_WIDTH`, and as
/// tall as its lines take, at least six rows. Since v0.19.0.
pub fn frame(screen: (u16, u16), editor: &Editor) -> Rect {
    let (columns, rows) = screen;
    let width = columns.saturating_sub(4).min(MAX_WIDTH);
    // A title, a hint, and the two borders take four rows; the lines take the rest.
    let body = match &editor.review {
        Some(changes) => changes.len().max(1),
        None => editor.lines.lines().len(),
    };
    let height = (body as u16 + 4).max(6).min(rows);
    Rect { x: columns.saturating_sub(width) / 2, y: rows.saturating_sub(height) / 2, width, height }
}

/// The box's rows, each painted from the left border to the right one, for a box `width` by `height` cells: the title
/// on the top border, the body, the hint or the notice, and the bottom border. Since v0.19.0.
pub fn paint(editor: &Editor, width: u16, height: u16, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let (width, height) = (usize::from(width), usize::from(height));
    let body_rows = height.saturating_sub(4);
    let inner = width.saturating_sub(PAD * 2);
    let body = match &editor.review {
        Some(changes) => review(changes, body_rows, inner, p, measure),
        None => lines(editor, body_rows, inner, p, measure),
    };
    let mut rows = vec![top(&title(editor), width, p)];
    for row in 0..body_rows {
        let mut line = side(width, p);
        for piece in body.get(row).into_iter().flatten() {
            line.push(Piece { at: piece.at + PAD, ..piece.clone() });
        }
        rows.push(line);
    }
    rows.push(hint_row(editor, width, p, measure));
    rows.push(bottom(width, p));
    rows.truncate(height);
    rows
}

/// The title on the top border: what the editor does, and how many entries it covers. Since v0.19.0.
fn title(editor: &Editor) -> String {
    match (editor.purpose, editor.review.as_ref()) {
        (Purpose::Rename, Some(changes)) => format!(" Rename {} ", noun(changes.len())),
        (Purpose::Rename, None) => format!(" Rename {} ", noun(editor.paths.len())),
        (Purpose::Create, _) => " New entries ".into(),
    }
}

/// `1 entry` or `N entries`. Since v0.19.0.
fn noun(count: usize) -> String {
    if count == 1 { "1 entry".into() } else { format!("{count} entries") }
}

/// The numbered lines of the editor, from the top line the caret's line scrolls to, and the caret drawn in its line.
/// Since v0.19.0.
fn lines(editor: &Editor, rows: usize, inner: usize, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let all = editor.lines.lines();
    let gutter = all.len().to_string().len();
    let caret = editor.lines.row();
    let top = if caret >= rows { caret + 1 - rows } else { 0 };
    let text_width = inner.saturating_sub(gutter + 1);
    (top..all.len().min(top + rows))
        .map(|row| {
            let number = format!("{:>gutter$}", row + 1);
            let number_fg = if row == caret { p.accent } else { p.dim };
            let text = if row == caret {
                let (before, after) = split_at_char(&all[row], editor.lines.col());
                fit_start(&format!("{before}{CARET}{after}"), text_width, measure)
            } else {
                fit_start(&all[row], text_width, measure)
            };
            vec![
                Piece { at: 0, text: number, fg: number_fg, bold: false, bg: None, underline: false },
                Piece { at: gutter + 1, text, fg: p.text, bold: false, bg: None, underline: false },
            ]
        })
        .collect()
}

/// The review of a rename: each changed line as `old → new`, and a last line that counts the rest when they do not fit.
/// Since v0.19.0.
fn review(changes: &[Change], rows: usize, inner: usize, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let shown = if changes.len() > rows { rows.saturating_sub(1) } else { changes.len() };
    let mut lines: Vec<Vec<Piece>> = changes[..shown]
        .iter()
        .map(|change| {
            let from = change.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            let text = fit_start(&format!("{from} → {}", change.to), inner, measure);
            vec![Piece { at: 0, text, fg: p.text, bold: false, bg: None, underline: false }]
        })
        .collect();
    if changes.len() > shown {
        let text = format!("… and {} more", changes.len() - shown);
        lines.push(vec![Piece { at: 0, text, fg: p.muted, bold: false, bg: None, underline: false }]);
    }
    lines
}

/// The hint under the body: the keys the editor takes, or the notice of the last save, which is an error. Since v0.19.0.
fn hint_row(editor: &Editor, width: usize, p: &Palette, measure: Measure<'_>) -> Vec<Piece> {
    let inner = width.saturating_sub(PAD * 2);
    let (text, fg) = match (&editor.review, &editor.notice) {
        (Some(changes), _) => (format!("Enter renames {} · Esc goes back", noun(changes.len())), p.muted),
        (None, Some(notice)) => (notice.clone(), p.error),
        (None, None) => ("Ctrl+s saves · Esc cancels".into(), p.muted),
    };
    let mut row = side(width, p);
    row.push(Piece { at: PAD, text: fit_start(&text, inner, measure), fg, bold: false, bg: None, underline: false });
    row
}

/// The top border with the title set into it. Since v0.19.0.
fn top(title: &str, width: usize, p: &Palette) -> Vec<Piece> {
    let fill = width.saturating_sub(title.chars().count() + 2);
    vec![Piece {
        at: 0,
        text: format!("╭{title}{}╮", "─".repeat(fill)),
        fg: p.accent,
        bold: false,
        bg: None,
        underline: false,
    }]
}

/// The bottom border. Since v0.19.0.
fn bottom(width: usize, p: &Palette) -> Vec<Piece> {
    vec![Piece {
        at: 0,
        text: format!("╰{}╯", "─".repeat(width.saturating_sub(2))),
        fg: p.accent,
        bold: false,
        bg: None,
        underline: false,
    }]
}

/// A row with its left and right borders and nothing between. Since v0.19.0.
fn side(width: usize, p: &Palette) -> Vec<Piece> {
    vec![
        Piece { at: 0, text: "│".into(), fg: p.accent, bold: false, bg: None, underline: false },
        Piece {
            at: width.saturating_sub(1), text: "│".into(), fg: p.accent, bold: false, bg: None, underline: false
        },
    ]
}

/// Splits `text` at character `col`: the text before the caret, and after it. Since v0.19.0.
fn split_at_char(text: &str, col: usize) -> (&str, &str) {
    let at = text.char_indices().nth(col).map_or(text.len(), |(at, _)| at);
    text.split_at(at)
}

/// The box's view: an absolute box over the page with its pieces in one grid. Each paint places it at the frame's cells
/// and draws its rows. Since v0.19.0.
pub struct EditorView {
    pub root: View,
    body: Custom<Grid>,
}

impl EditorView {
    pub fn new(app: &App) -> Self {
        let root = View::new(app).absolute().z_index(i32::MAX).visible(false);
        let body = Custom::new(app, Grid::default()).grow(1.0).min_width(0).min_height(0);
        root.add(&body);
        Self { root, body }
    }

    pub fn visible(&self, visible: bool) {
        self.root.visible(visible);
    }

    /// Draws `editor` in `rect` on the `background` tint. Since v0.19.0.
    pub fn show(&self, editor: &Editor, rect: Rect, p: &Palette, background: Hex, measure: Measure<'_>) {
        self.root
            .position(Edge::Left, Length::Cells(f32::from(rect.x)))
            .position(Edge::Top, Length::Cells(f32::from(rect.y)))
            .width(Length::Cells(f32::from(rect.width)))
            .height(Length::Cells(f32::from(rect.height)))
            .bg(color(background));
        let rows = paint(editor, rect.width, rect.height, p, measure);
        self.body.update(|grid| grid.lines = rows);
    }
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
