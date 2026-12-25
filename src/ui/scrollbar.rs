//! The viewer's scrollbar: a column at the viewer's right edge, drawn only while the text is taller than the viewport.
//! The thumb is the tree's (`ui/tree.rs` `thumb`), since both bars draw it with the same routine. The columns it takes
//! depend on what fills the pane: plain text leaves one blank before the thumb, filled content (wrapped text, a
//! picture) leaves two, and the rendered view leaves none, because its scroll box draws a one-column bar of its own
//! (`app/mod.rs` paint).
//!
//! A bar's drag, track click, and position come from a transparent `Slider` laid over the column, with the painted
//! thumb drawn under it. The crate's slider does the pointer maths; the glyphs stay ours.

use std::cell::RefCell;
use std::ops::Range;

use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::styled::{Seg, content};
use super::tree::thumb;

/// The drag over a bar's thumb column: the bar's last column, the height of the bar it is added to. The blank columns
/// before the thumb are not the track, so a press there does nothing.
pub fn track(app: &App) -> Slider {
    Slider::new(app)
        .vertical()
        .focusable(false)
        .colors(Color::TRANSPARENT, Color::TRANSPARENT)
        .absolute()
        .position(Edge::Top, 0)
        .position(Edge::Bottom, 0)
        .position(Edge::Right, 0)
        .width(1)
        // Above the thumb's cells, which are added later: a press on a cell must reach the slider.
        .z_index(i32::MAX)
        // A release leaves the thumb where the drag put it: the slider would apply the press's grab offset again,
        // measured on the drawn thumb, and snap the value by up to a row. Preventing the release's default stops that.
        .on_mouse(|cx, event| {
            if event.kind == MouseEventKind::Up(MouseButton::Left) {
                cx.prevent_default();
            }
        })
}

/// Sets the track to the frame's scroll state: `total` rows of which `viewport` show, from row `top`. The thumb is the
/// viewport's share of the range.
pub fn sync(track: &Slider, total: usize, viewport: usize, top: usize) {
    track.range(0.0, total.saturating_sub(viewport) as f64).thumb_size(viewport.max(1) as f64).set_value(top as f64);
}

pub struct ScrollBar {
    root: View,
    track: Slider,
    cells: RefCell<Vec<Text>>,
    /// Blank columns before the thumb.
    gap: usize,
}

impl ScrollBar {
    /// A bar that takes `gap + 1` columns from the row it sits in.
    pub fn new(app: &App, gap: usize) -> Self {
        let root = View::new(app).column().width(gap as u32 + 1).shrink(0.0).visible(false);
        let track = track(app);
        root.add(&track);
        Self { root, track, cells: RefCell::new(Vec::new()), gap }
    }

    pub fn root(&self) -> View {
        self.root.clone()
    }

    /// The drag over this bar, for the app to wire its moves.
    pub fn track(&self) -> Slider {
        self.track.clone()
    }

    /// Draws the thumb for `total` rows of text scrolled to `top`, in a view that takes the lines `rows` of the pane:
    /// lines above them do not scroll with it. The bar shows only when `show` and the text is taller than the view.
    pub fn paint(&self, app: &App, total: usize, rows: Range<usize>, top: usize, show: bool, p: &Palette) {
        let (above, viewport) = (rows.start, rows.len());
        let height = viewport;
        self.track.position(Edge::Top, Length::Cells(above as f32));
        self.root.visible(show && total > viewport && height > 0);
        sync(&self.track, total, viewport, top);
        let glyphs = thumb(total, viewport, top, height);
        let mut cells = self.cells.borrow_mut();
        let width = self.gap as u32 + 1;
        while cells.len() < above + height {
            let cell = Text::new(app, "").height(1).width(width).wrap(WrapMode::None).selectable(false);
            self.root.add(&cell);
            cells.push(cell);
        }
        // The gap is blank; its foreground is a fixed white, so no theme color shows in it.
        let gap = Seg::new(" ".repeat(self.gap), Hex::new("#ffffff"));
        for (index, cell) in cells.iter().enumerate() {
            // Cells past the bar are left from a taller frame; shown, they would squeeze the column (`ui/tree.rs`).
            cell.visible(index < above + height);
            let thumb = index
                .checked_sub(above)
                .and_then(|row| glyphs.get(row))
                .copied()
                .flatten()
                .map_or_else(|| Seg::new(" ", Hex::new("#ffffff")), |g| Seg::new(g, p.muted));
            cell.set_text(content(&[gap.clone(), thumb], p.text));
        }
    }
}

#[cfg(test)]
#[path = "scrollbar_tests.rs"]
mod tests;
