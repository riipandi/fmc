//! Bookmarks and frequent folders through the model and the key path: `M` marks and unmarks the selected folder, `'` lists
//! the bookmarks and Enter shows the chosen one, a folder the table shows counts as a visit, and `Z` lists the visited
//! folders. Every folder is made in a temporary folder. Since v0.19.0.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use fmc::overlay::Overlay;
use fmc::settings::Settings;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use super::visited;
use crate::app::reader::Shown;

struct Browsing {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
    root: PathBuf,
    _dir: TempDir,
}

/// A folder `Hogsmeade` with a file in it, beside `zz.txt`, browsed on a 120 by 40 screen with the folder selected.
fn browsing() -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir(root.join("Hogsmeade")).unwrap();
    fs::write(root.join("Hogsmeade/owls.txt"), "Hedwig\n").unwrap();
    fs::write(root.join("zz.txt"), "Langdon\n").unwrap();
    let app = TestApp::new(120, 40);
    let model = Rc::new(RefCell::new(new_model(app.app(), root.clone(), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    wire_mouse(&model, &ui);
    capture::wire(app.app(), &model, &ui);
    {
        let (model, ui) = (model.clone(), ui.clone());
        app.app().on_message(move |cx, event: &Event| {
            {
                let mut m = model.borrow_mut();
                let u = ui.borrow();
                tree::apply(&mut m, &u, event);
            }
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
        });
    }
    let browsing = Browsing { app, model, ui, root, _dir: dir };
    let entries = crate::services::fs::list(&browsing.root, &[], &Settings::default()).unwrap();
    {
        let mut m = browsing.model.borrow_mut();
        m.browser.listed(&browsing.root, entries);
        let folder = browsing.root.join("Hogsmeade");
        m.browser.select(&folder);
    }
    paint(browsing.app.app(), &mut browsing.model.borrow_mut(), &mut browsing.ui.borrow_mut());
    browsing
}

fn bookmarks(b: &Browsing) -> Vec<String> {
    b.model.borrow().remembered_marks.bookmarks.iter().cloned().collect()
}

#[test]
fn m_bookmarks_the_selected_folder_and_again_removes_it() {
    let b = browsing();
    b.app.press("M");
    assert_eq!(bookmarks(&b), ["Hogsmeade"], "the path under the root");
    b.app.press("M");
    assert!(bookmarks(&b).is_empty(), "a second M unmarks it");
}

#[test]
fn the_apostrophe_lists_the_bookmarks_and_enter_shows_the_chosen_one() {
    let b = browsing();
    b.app.press("'");
    assert!(b.model.borrow().overlay.is_none(), "no bookmark yet, so no picker");
    b.app.press("M");
    b.app.press("'");
    assert!(
        matches!(&b.model.borrow().overlay, Some(Overlay::Picker(picker)) if picker.items.len() == 1),
        "the picker lists the bookmark"
    );
    b.app.press("return");
    assert!(b.model.borrow().overlay.is_none(), "Enter closes the picker");
    let shown = b.app.wait_until(
        Duration::from_secs(5),
        || matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.path == b.root.join("Hogsmeade")),
    );
    assert!(shown, "the chosen folder shows in the table");
}

#[test]
fn a_folder_the_table_shows_counts_as_a_visit_and_z_lists_it() {
    let b = browsing();
    // Moving onto the folder previews it after the debounce, which shows its table and counts the visit.
    b.model.borrow_mut().browser.select(&b.root.join("zz.txt"));
    b.app.press("k");
    b.app.advance(Duration::from_millis(150));
    let counted =
        b.app.wait_until(Duration::from_secs(5), || b.model.borrow().remembered_marks.visits.contains_key("Hogsmeade"));
    assert!(counted, "showing the folder is a visit");
    assert_eq!(b.model.borrow().remembered_marks.visits["Hogsmeade"].count, 1);
    b.app.press("Z");
    assert!(
        matches!(&b.model.borrow().overlay, Some(Overlay::Picker(picker)) if picker.items[0].label == "Hogsmeade"),
        "Z lists the visited folder first"
    );
}

#[test]
fn the_root_and_the_folders_outside_it_are_never_counted() {
    let b = browsing();
    let root = b.root.clone();
    visited(&mut b.model.borrow_mut(), &root);
    visited(&mut b.model.borrow_mut(), &PathBuf::from("/elsewhere/Hogsmeade"));
    assert!(b.model.borrow().remembered_marks.visits.is_empty());
}
