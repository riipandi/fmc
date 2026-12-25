//! The bulk name editor through the model and the key path: `Alt+a` creates several entries, `Alt+r` renames the marked
//! entries after a review, a refused save keeps the lines and says why, and Esc writes nothing. Every write goes to a
//! temporary folder. Since v0.19.0.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use fmc::overlay::Overlay;
use fmc::settings::Settings;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;

struct Browsing {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
    root: PathBuf,
    _dir: TempDir,
}

/// A folder that holds `names`, browsed on a 120 by 40 screen with its listing read and the first row selected.
fn browsing(names: &[&str]) -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for name in names {
        fs::write(root.join(name), "Hedwig\n").unwrap();
    }
    let app = TestApp::new(120, 40);
    let model = Rc::new(RefCell::new(new_model(app.app(), root.clone(), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    wire_mouse(&model, &ui);
    capture::wire(app.app(), &model, &ui);
    overlay::wire_views(&model, &ui);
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
        let first = m.browser.tree.rows().first().map(|row| row.entry.path.clone());
        if let Some(first) = first {
            m.browser.select(&first);
        }
    }
    paint(browsing.app.app(), &mut browsing.model.borrow_mut(), &mut browsing.ui.borrow_mut());
    browsing
}

/// The editor's lines while it is open.
fn editor_lines(b: &Browsing) -> Vec<String> {
    match &b.model.borrow().overlay {
        Some(Overlay::Editor(editor)) => editor.lines.lines().to_vec(),
        _ => panic!("the editor is not open"),
    }
}

/// The screen as text, for a check that a notice or a review shows.
fn screen(b: &Browsing) -> String {
    let capture = b.app.render();
    (0..capture.height).map(|y| capture.row(y)).collect::<Vec<_>>().join("\n")
}

/// Types `text` one key at a time, as a keyboard does.
fn type_text(b: &Browsing, text: &str) {
    for key in text.chars() {
        b.app.press(&key.to_string());
    }
}

#[test]
fn alt_a_creates_files_and_folders_from_one_editor_and_names_the_taken_ones() {
    let b = browsing(&["owls.txt"]);
    b.app.press("alt+a");
    assert!(
        matches!(&b.model.borrow().overlay, Some(Overlay::Editor(editor)) if editor.purpose == fmc::bulk::Purpose::Create),
        "Alt+a opens the create editor"
    );
    type_text(&b, "vault.md");
    b.app.press("return");
    type_text(&b, "Gringotts/");
    b.app.press("return");
    type_text(&b, "owls.txt");
    b.app.press("ctrl+s");
    // The wait covers every state the asserts below read: the files, the closed editor, and the message the run leaves.
    let done = b.app.wait_until(Duration::from_secs(5), || {
        b.root.join("vault.md").exists()
            && b.root.join("Gringotts").is_dir()
            && b.model.borrow().overlay.is_none()
            && b.model.borrow().message.as_ref().is_some_and(|m| m.text.contains("Created 2 entries"))
    });
    assert!(done, "the editor's names are created:\n{}", screen(&b));
    assert!(b.model.borrow().overlay.is_none(), "the editor closes once it has run");
    assert_eq!(fs::read_to_string(b.root.join("owls.txt")).unwrap(), "Hedwig\n", "the taken name is kept");
    let message = b.model.borrow().message.as_ref().map(|m| m.text.clone()).unwrap_or_default();
    assert!(message.contains("Created 2 entries") && message.contains("owls.txt"), "{message}");
}

#[test]
fn alt_r_renames_the_marked_entries_after_a_review_and_the_marks_follow() {
    let b = browsing(&["owls.txt", "key.txt"]);
    b.model.borrow_mut().browser.add_marks([b.root.join("owls.txt"), b.root.join("key.txt")]);
    b.app.press("alt+r");
    assert_eq!(editor_lines(&b), ["key.txt", "owls.txt"], "the marked names, in path order");
    b.app.press("up");
    b.app.press("end");
    for _ in 0..4 {
        b.app.press("left");
    }
    b.app.press("s");
    b.app.press("ctrl+s");
    assert!(screen(&b).contains("key.txt → keys.txt"), "the review shows old to new:\n{}", screen(&b));
    assert!(b.root.join("key.txt").exists(), "nothing is renamed before Enter");
    b.app.press("return");
    // The file is renamed on the worker before its result moves the marks, so wait for both.
    let done = b.app.wait_until(Duration::from_secs(5), || {
        b.root.join("keys.txt").exists() && b.model.borrow().browser.is_marked(&b.root.join("keys.txt"))
    });
    assert!(done, "the rename runs and the marks follow:\n{}", screen(&b));
    assert!(!b.root.join("key.txt").exists());
    let m = b.model.borrow();
    assert!(m.browser.is_marked(&b.root.join("keys.txt")), "the new name is marked");
    assert!(!m.browser.is_marked(&b.root.join("key.txt")), "the old name is unmarked");
}

#[test]
fn a_refused_save_keeps_the_lines_and_says_why_and_writes_nothing() {
    let b = browsing(&["a.txt", "b.txt"]);
    b.model.borrow_mut().browser.add_marks([b.root.join("a.txt"), b.root.join("b.txt")]);
    b.app.press("alt+r");
    for _ in 0..5 {
        b.app.press("backspace");
    }
    type_text(&b, "a.txt");
    b.app.press("ctrl+s");
    assert!(screen(&b).contains("both name \"a.txt\""), "the reason shows under the lines:\n{}", screen(&b));
    assert_eq!(editor_lines(&b), ["a.txt", "a.txt"], "the lines are kept for a fix");
    assert!(b.root.join("a.txt").exists() && b.root.join("b.txt").exists(), "nothing is renamed");
}

#[test]
fn escape_closes_the_editor_and_writes_nothing() {
    let b = browsing(&["owls.txt"]);
    b.model.borrow_mut().browser.add_marks([b.root.join("owls.txt")]);
    b.app.press("alt+r");
    b.app.press("escape");
    assert!(b.model.borrow().overlay.is_none(), "Esc closes the editor");
    assert!(b.root.join("owls.txt").exists(), "nothing is renamed");
}

#[test]
fn a_marked_name_that_is_not_utf8_refuses_the_editor_and_is_named() {
    use std::os::unix::ffi::OsStrExt;
    let b = browsing(&["owls.txt"]);
    // APFS refuses such a name, so the mark alone names it.
    let path = b.root.join(std::ffi::OsStr::from_bytes(b"Herm\xefone.txt"));
    b.model.borrow_mut().browser.add_marks([b.root.join("owls.txt"), path]);
    b.app.press("alt+r");
    let m = b.model.borrow();
    assert!(m.overlay.is_none(), "no line can hold the name");
    let message = m.message.as_ref().map(|message| message.text.as_str());
    assert_eq!(message, Some("Herm\u{fffd}one.txt: This name is not UTF-8, so fmc cannot rename it."));
}
