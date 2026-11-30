use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use opentui::testing::TestApp;

use fmc::explorer::{Entry, Kind};

use super::super::{Model, Ui, build, new_model};
use super::clear_message_later;
use crate::ui::footer::Message;

/// A model and its UI on an 80-column screen, with no message shown.
fn harness() -> (TestApp, Rc<RefCell<Model>>, Rc<RefCell<Ui>>) {
    let app = TestApp::new(80, 24);
    let model = Rc::new(RefCell::new(new_model(app.app(), PathBuf::from("/hogwarts"), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    (app, model, ui)
}

/// Shows `text` in the footer, as a notice does, and arms its clear timer.
fn notice(app: &TestApp, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>, text: &str) {
    let mut m = model.borrow_mut();
    m.message = Some(Message { text: text.into(), error: false });
    clear_message_later(app.app(), &mut m, model, ui);
}

fn shown(model: &Rc<RefCell<Model>>) -> Option<String> {
    model.borrow().message.as_ref().map(|message| message.text.clone())
}

/// A notice that lands while an earlier notice's timer is pending keeps its own two seconds: the first timer, due at
/// two seconds, does not clear it.
#[test]
fn a_second_notice_keeps_its_own_two_seconds() {
    let (app, model, ui) = harness();
    notice(&app, &model, &ui, "Copied Hedwig.");
    app.advance(Duration::from_millis(1500));
    notice(&app, &model, &ui, "Cancelled.");
    app.advance(Duration::from_millis(600));
    assert_eq!(shown(&model).as_deref(), Some("Cancelled."), "the first timer is due at 2 s, the second at 3.5 s");
    app.advance(Duration::from_millis(1300));
    assert_eq!(shown(&model).as_deref(), Some("Cancelled."), "still shown at 3.4 s");
    app.advance(Duration::from_millis(200));
    assert_eq!(shown(&model), None, "the second notice clears on its own timer, at 3.5 s");
}

/// A timed notice does not clear a notice that replaced it without a timer, since the timer did not arm that notice.
#[test]
fn a_timer_leaves_an_untimed_notice_that_replaced_its_own() {
    let (app, model, ui) = harness();
    notice(&app, &model, &ui, "Copied Hedwig.");
    app.advance(Duration::from_millis(500));
    model.borrow_mut().message = Some(Message { text: "Not a command: owls".into(), error: true });
    app.advance(Duration::from_millis(2000));
    assert_eq!(shown(&model).as_deref(), Some("Not a command: owls"));
}

/// The copy-name key arms its clear timer from inside the key handler, which still holds the model: the arm must not
/// borrow the model again, or the key would panic and fmc would end. The test clipboard refuses the copy, and the
/// message says so, as it does for a real refusal.
#[test]
fn the_copy_name_key_clears_its_message_after_two_seconds() {
    let (app, model, ui) = harness();
    {
        let mut m = model.borrow_mut();
        let root = PathBuf::from("/hogwarts");
        m.browser.listed(&root, vec![Entry::new(&root, "owls.txt", Kind::File)]);
        m.browser.select(&root.join("owls.txt"));
    }
    crate::app::capture::wire(app.app(), &model, &ui);
    app.press("Y");
    assert!(shown(&model).is_some(), "the copy sets a message");
    app.advance(Duration::from_millis(2100));
    assert_eq!(shown(&model), None, "the copy's message clears after two seconds");
}

/// A notice clears two seconds after it was set, as before the generations.
#[test]
fn a_notice_clears_two_seconds_on() {
    let (app, model, ui) = harness();
    notice(&app, &model, &ui, "Copied Hedwig.");
    app.advance(Duration::from_millis(1900));
    assert_eq!(shown(&model).as_deref(), Some("Copied Hedwig."));
    app.advance(Duration::from_millis(200));
    assert_eq!(shown(&model), None);
}
