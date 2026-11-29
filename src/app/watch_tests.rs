//! File events through the app: a change reaches the tree, a git change reaches the marks, a collapsed folder loses its
//! watch, and a watcher that fails falls back to the poll with one notice. Each test watches a temporary folder with
//! the platform's watcher, except the fallback, which refuses every watch.

use std::fs;
use std::time::Duration;

use fmc::settings::Settings;
use opentui::testing::TestApp;

use crate::app::*;
use crate::services::git;
use crate::services::watch::{Backend, Watch};

/// The app on `root`, with its first level listed and the worker events wired as `run` wires them.
struct Harness {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
}

fn harness(root: &Path) -> Harness {
    let app = TestApp::new(120, 40);
    let model = Rc::new(RefCell::new(new_model(app.app(), root.to_path_buf(), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    {
        let (model, ui) = (model.clone(), ui.clone());
        app.app().on_message(move |cx, event: &Event| {
            {
                let mut m = model.borrow_mut();
                let u = ui.borrow();
                tree::apply(&mut m, &u, event);
            }
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
            poll::schedule(cx.app(), &model, &ui);
        });
    }
    let entries = services::fs::list(root, &[], &Settings::default()).unwrap();
    model.borrow_mut().browser.listed(root, entries);
    paint(app.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
    app.render();
    Harness { app, model, ui }
}

/// Starts the platform's watcher the way `run` does: its events go through the app's proxy.
fn attach(h: &Harness) {
    let proxy = h.app.app().proxy();
    let watch = Watch::new(move |event| {
        let _ = proxy.send(event);
    })
    .unwrap();
    h.model.borrow_mut().watch = Some(watch);
    watch::sync(&mut h.model.borrow_mut());
}

/// A backend that refuses every watch, as the kernel does past its limit.
struct Refusing;

impl Backend for Refusing {
    fn watch(&mut self, _: &Path, _: bool) -> Result<(), String> {
        Err("OS file watch limit reached.".into())
    }

    fn unwatch(&mut self, _: &Path) {}
}

#[test]
fn a_created_file_appears_in_the_tree_after_one_debounce() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let h = harness(&root);
    attach(&h);
    let created = root.join("Hedwig.txt");
    fs::write(&created, "Hedwig\n").unwrap();
    let listed = h.app.wait_until(Duration::from_secs(5), || h.model.borrow().browser.tree.entry(&created).is_some());
    assert!(listed, "the new file is listed");
}

#[test]
fn a_git_add_refreshes_the_marks() {
    let repo = git::tests::initialized();
    let root = repo.path().canonicalize().unwrap();
    let h = harness(&root);
    attach(&h);
    // The repository's answer names its git directory, and the watch of `.git` follows it.
    assert!(h.app.wait_until(Duration::from_secs(5), || h.model.borrow().repo.is_some()), "the repository is named");
    fs::write(root.join("Dobby.md"), "Dobby\n").unwrap();
    git::tests::git(&root, &["add", "Dobby.md"]);
    let marked = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        m.marks.mark("Dobby.md", m.palette()).is_some()
    });
    assert!(marked, "the staged file is marked once the index changes");
}

#[test]
fn collapsing_a_folder_drops_its_watch() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    fs::create_dir(&hogsmeade).unwrap();
    let h = harness(&root);
    attach(&h);
    let parents = h.model.borrow().browser.tree.ancestors(&hogsmeade);
    let entries = services::fs::list(&hogsmeade, &parents, &Settings::default()).unwrap();
    {
        let mut m = h.model.borrow_mut();
        m.browser.listed(&hogsmeade, entries);
        watch::sync(&mut m);
        let watched = m.watch.as_ref().unwrap().watched().to_vec();
        assert!(watched.contains(&(hogsmeade.clone(), false)), "an expanded folder is watched");
    }
    {
        let mut m = h.model.borrow_mut();
        m.browser.tree.collapse(&hogsmeade);
        watch::sync(&mut m);
        let watched = m.watch.as_ref().unwrap().watched().to_vec();
        assert!(!watched.contains(&(hogsmeade.clone(), false)), "a collapsed folder is not watched");
        assert!(watched.contains(&(root.clone(), false)), "the root stays watched");
    }
}

#[test]
fn a_refused_watch_falls_back_to_the_poll_with_one_notice() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let h = harness(&root);
    h.model.borrow_mut().watch = Some(Watch::with_backend(Box::new(Refusing)));
    watch::sync(&mut h.model.borrow_mut());
    let fell_back = h.app.wait_until(Duration::from_secs(5), || h.model.borrow().polling);
    assert!(fell_back, "the refusal falls back to the poll");
    {
        let m = h.model.borrow();
        assert!(m.watch.is_none(), "the refused watcher is dropped");
        assert!(m.browse_timer.is_some(), "the poll's first tick is scheduled");
    }
    // A later paint and sync keep the one notice.
    watch::sync(&mut h.model.borrow_mut());
    paint(h.app.app(), &mut h.model.borrow_mut(), &mut h.ui.borrow_mut());
    let text = h.model.borrow().message.as_ref().map(|message| message.text.clone()).unwrap_or_default();
    assert_eq!(text.matches("File events are off").count(), 1, "one notice: {text}");
}
