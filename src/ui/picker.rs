//! The folder picker's box over the page: a query line, the folders the query keeps with the selection marked, and a hint.
//! `'` lists the bookmarks and `Z` the frequent folders. The box is drawn from pieces, as the bulk editor's is, and the
//! view places it centred. Since v0.19.0.

use fmc::picker::Picker;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::folder::{Grid, Piece};
use super::menu::Rect;
use super::styled::{Measure, color, fit_start};

/// The widest box, in the medium and wide tiers. Since v0.19.0.
pub const MAX_WIDTH: u16 = 60;

/// The most folders the box lists at once; the rest scroll with the selection. Since v0.19.0.
const MAX_ROWS: usize = 12;

/// The caret drawn in the query. Since v0.19.0.
const CARET: &str = "▏";

/// The cells inside the border on each side: the border and one of padding. Since v0.19.0.
const PAD: usize = 2;

/// The box for `picker` on a screen of `screen` cells: centred, and as tall as the folders it lists (at most `MAX_ROWS`),
/// with the query and the hint. Since v0.19.0.
pub fn frame(screen: (u16, u16), picker: &Picker) -> Rect {
    let (columns, rows) = screen;
    let width = columns.saturating_sub(4).min(MAX_WIDTH);
    let listed = picker.matches().len().clamp(1, MAX_ROWS);
    // The top border, the query, the hint, and the bottom border take four rows.
    let height = (listed as u16 + 4).min(rows);
    Rect { x: columns.saturating_sub(width) / 2, y: rows.saturating_sub(height) / 2, width, height }
}

/// The box's rows, each painted from the left border to the right one, for a box `width` by `height` cells. Since
/// v0.19.0.
pub fn paint(picker: &Picker, width: u16, height: u16, p: &Palette, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let (width, height) = (usize::from(width), usize::from(height));
    let inner = width.saturating_sub(PAD * 2);
    let rows_shown = height.saturating_sub(4);
    let matches = picker.matches();
    let mut rows = vec![top(&format!(" {} ", picker.title), width, p)];
    // The query, with its caret, then the folders: the selection's row takes the accent bar and the accent.
    let query = query_text(picker);
    let mut query_row = side(width, p);
    query_row.push(Piece {
        at: PAD,
        text: fit_start(&query, inner, measure),
        fg: p.text,
        bold: false,
        bg: None,
        underline: false,
    });
    rows.push(query_row);
    let top_row = picker.selected.saturating_sub(rows_shown.saturating_sub(1));
    for row in 0..rows_shown {
        let mut line = side(width, p);
        if let Some(&index) = matches.get(top_row + row) {
            let selected = top_row + row == picker.selected;
            let label = &picker.items[index].label;
            let (bar, fg) = if selected { ("▎", p.accent) } else { (" ", p.text) };
            line.push(Piece { at: 0, text: bar.into(), fg: p.accent, bold: false, bg: None, underline: false });
            line.push(Piece {
                at: PAD,
                text: fit_start(label, inner.saturating_sub(1), measure),
                fg,
                bold: selected,
                bg: None,
                underline: false,
            });
        } else if row == 0 && matches.is_empty() {
            line.push(Piece {
                at: PAD,
                text: "No folder matches the query.".into(),
                fg: p.muted,
                bold: false,
                bg: None,
                underline: false,
            });
        }
        rows.push(line);
    }
    rows.push(hint(width, p));
    rows.push(bottom(width, p));
    rows.truncate(height);
    rows
}

/// The query text, with the caret where typing goes. Since v0.19.0.
fn query_text(picker: &Picker) -> String {
    format!("› {}{CARET}{}", picker.query.before(), picker.query.after())
}

/// The hint under the list: what Enter and Esc do. Since v0.19.0.
fn hint(width: usize, p: &Palette) -> Vec<Piece> {
    let mut row = side(width, p);
    row.push(Piece {
        at: PAD,
        text: "Enter shows the folder · Esc closes".into(),
        fg: p.muted,
        bold: false,
        bg: None,
        underline: false,
    });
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

/// A row with its left and right borders. Since v0.19.0.
fn side(width: usize, p: &Palette) -> Vec<Piece> {
    vec![
        Piece { at: 0, text: "│".into(), fg: p.accent, bold: false, bg: None, underline: false },
        Piece {
            at: width.saturating_sub(1), text: "│".into(), fg: p.accent, bold: false, bg: None, underline: false
        },
    ]
}

/// The picker's view: an absolute box over the page with its pieces in one grid. Since v0.19.0.
pub struct PickerView {
    pub root: View,
    body: Custom<Grid>,
}

impl PickerView {
    pub fn new(app: &App) -> Self {
        let root = View::new(app).absolute().z_index(i32::MAX).visible(false);
        let body = Custom::new(app, Grid::default()).grow(1.0).min_width(0).min_height(0);
        root.add(&body);
        Self { root, body }
    }

    pub fn visible(&self, visible: bool) {
        self.root.visible(visible);
    }

    /// Draws `picker` in `rect` on the `background` tint. Since v0.19.0.
    pub fn show(&self, picker: &Picker, rect: Rect, p: &Palette, background: Hex, measure: Measure<'_>) {
        self.root
            .position(Edge::Left, Length::Cells(f32::from(rect.x)))
            .position(Edge::Top, Length::Cells(f32::from(rect.y)))
            .width(Length::Cells(f32::from(rect.width)))
            .height(Length::Cells(f32::from(rect.height)))
            .bg(color(background));
        let rows = paint(picker, rect.width, rect.height, p, measure);
        self.body.update(|grid| grid.lines = rows);
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
