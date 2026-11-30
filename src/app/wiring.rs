//! The event and timer wiring the app's frame hangs on: the press that focuses a pane, a bar's drag and wheel, and the
//! repaints that follow a layout or a footer message's timer.

use std::cell::RefCell;
use std::rc::Rc;

use fmc::keys::Focus;
use opentui::prelude::*;

use super::model::Model;
use super::views::Ui;
use super::{changes, paint};

/// Focuses `pane` on a left press anywhere in `panel`.
pub(super) fn focus_on_press(model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>, panel: &View, pane: Focus) {
    panel.on_mouse({
        let (model, ui) = (model.clone(), ui.clone());
        move |cx, event| {
            if event.kind != MouseEventKind::Down(MouseButton::Left) {
                return;
            }
            let mut m = model.borrow_mut();
            m.focus = pane;
            paint(cx.app(), &mut m, &mut ui.borrow_mut());
        }
    });
}

/// Wires a bar's drag (the slider's press, drag, and track click), its wheel, and the press that focuses its pane. A
/// wheel step scrolls the pane by one row and stops there, as the wheel does over the text.
pub(super) fn wire_bar(
    model: &Rc<RefCell<Model>>,
    ui: &Rc<RefCell<Ui>>,
    track: &Slider,
    pane: Focus,
    step: fn(&mut Model, &Ui, isize),
    to: fn(&mut Model, &Ui, usize),
) {
    track.on_mouse({
        let (model, ui) = (model.clone(), ui.clone());
        move |cx, event| {
            let mut m = model.borrow_mut();
            match event.kind {
                MouseEventKind::Down(MouseButton::Left) => m.focus = pane,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                    let rows = if event.kind == MouseEventKind::ScrollUp { -1 } else { 1 };
                    step(&mut m, &ui.borrow(), rows);
                    cx.stop_propagation();
                }
                _ => return,
            }
            paint(cx.app(), &mut m, &mut ui.borrow_mut());
        }
    });
    track.on_change({
        let (model, ui) = (model.clone(), ui.clone());
        move |cx, value| {
            let mut m = model.borrow_mut();
            to(&mut m, &ui.borrow(), value.round() as usize);
            paint(cx.app(), &mut m, &mut ui.borrow_mut());
        }
    });
}

/// The scroll box the reader's bar moves: the preview while the finder shows one, the stacked body on the changes
/// screen, and the viewer otherwise. Each is the box whose rows the bar's thumb counts.
pub(super) fn bar_box(m: &Model, ui: &Ui) -> ScrollBox {
    let previewing = m.finder.as_ref().and_then(|finder| finder.preview.as_ref()).is_some_and(|p| p.shown.is_some());
    if previewing {
        ui.preview_viewer.widget()
    } else if changes::body_shows(m) {
        ui.diff.scroller.widget()
    } else {
        ui.viewer.widget()
    }
}

/// Paints again once the frame has laid out the new text: a rendered Markdown document's rows, which the scrollbar
/// and the footer count, exist only after that layout. The changes body's blocks are measured the same way, and a
/// frame can land after the first repaint, so that repaint keeps going until the blocks have their rows.
pub(super) fn repaint_after_layout(app: &App, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>) {
    repaint_later(app, model, ui, LAYOUT_TRIES);
}

/// How many more repaints a changes body may take to be measured after its blocks are built.
const LAYOUT_TRIES: u8 = 10;

fn repaint_later(app: &App, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>, tries: u8) {
    let (model, ui) = (model.clone(), ui.clone());
    app.set_timeout(std::time::Duration::from_millis(20), move |cx| {
        let (mut m, mut u) = (model.borrow_mut(), ui.borrow_mut());
        paint(cx.app(), &mut m, &mut u);
        if m.bottom_pending && u.diff.tops().is_some() {
            m.bottom_pending = false;
            u.diff.scroller.scroll_to_bottom();
        }
        let unmeasured = changes::body_shows(&m) && !m.change_list.changes().is_empty() && u.diff.tops().is_none();
        drop((m, u));
        if tries > 0 && unmeasured {
            cx.app().request_redraw();
            repaint_later(cx.app(), &model, &ui, tries - 1);
        }
    });
}

/// Clears the footer's message two seconds on, so a copy's confirmation does not linger. Each call takes a new
/// generation, and its timer clears the message only while it is the newest and the message is still the one it
/// armed: a notice that lands in those two seconds keeps its own two seconds. `m` is the caller's borrow of the model,
/// so the arm does not borrow it again.
pub(super) fn clear_message_later(app: &App, m: &mut Model, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>) {
    m.message_generation += 1;
    let (armed, generation) = (m.message.clone(), m.message_generation);
    let (model, ui) = (model.clone(), ui.clone());
    app.set_timeout(std::time::Duration::from_secs(2), move |cx| {
        {
            let mut m = model.borrow_mut();
            // A run's status stays until its answer, whatever timer was set before it.
            if m.message_generation == generation && m.message == armed && m.bulk.is_none() {
                m.message = None;
            }
        }
        paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut())
    });
}

#[cfg(test)]
#[path = "wiring_tests.rs"]
mod tests;
