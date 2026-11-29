//! File events through the app: a change reaches the tree, a git change reaches the marks, a collapsed folder loses its
//! watch, and a watcher that fails falls back to the poll with one notice. Each test watches a temporary folder with
//! the platform's watcher, except the fallback, which refuses every watch.

use std::fs;
use std::sync::mpsc::{Receiver, channel};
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

/// A backend whose first watch waits for `release`, so a test can change the wanted folders while a registration runs.
struct Gated(Option<Receiver<()>>);

impl Backend for Gated {
    fn watch(&mut self, _: &Path, _: bool) -> Result<(), String> {
        if let Some(release) = self.0.take() {
            let _ = release.recv();
        }
        Ok(())
    }

    fn unwatch(&mut self, _: &Path) {}
}

/// Whether the watch holds `path`, read on the test thread while the worker's answers are applied.
fn holds(h: &Harness, path: &Path, recursive: bool) -> bool {
    holds_in(&h.model.borrow(), path, recursive)
}

fn holds_in(m: &Model, path: &Path, recursive: bool) -> bool {
    m.watch.as_ref().is_some_and(|watch| watch.watched().contains(&(path.to_path_buf(), recursive)))
}

#[test]
fn a_created_file_appears_in_the_tree_after_one_debounce() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let h = harness(&root);
    attach(&h);
    assert!(h.app.wait_until(Duration::from_secs(5), || holds(&h, &root, false)), "the registration arms the root");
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
    let git_dir = root.join(".git");
    let armed = h.app.wait_until(Duration::from_secs(5), || holds(&h, &git_dir, false));
    assert!(armed, "the git directory is watched before the change");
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
    }
    assert!(h.app.wait_until(Duration::from_secs(5), || holds(&h, &hogsmeade, false)), "an expanded folder is watched");
    {
        let mut m = h.model.borrow_mut();
        m.browser.tree.collapse(&hogsmeade);
        watch::sync(&mut m);
    }
    let dropped = h.app.wait_until(Duration::from_secs(5), || !holds(&h, &hogsmeade, false));
    assert!(dropped, "a collapsed folder is not watched");
    assert!(holds(&h, &root, false), "the root stays watched");
}

#[test]
fn a_registration_arms_the_folders_when_its_answer_arrives() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let h = harness(&root);
    attach(&h);
    let armed = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        !m.watch_busy && holds_in(&m, &root, false)
    });
    assert!(armed, "the root is watched once its registration is answered");
}

#[test]
fn a_folder_collapsed_during_its_registration_is_unwatched_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    fs::create_dir(&hogsmeade).unwrap();
    let h = harness(&root);
    let (release, gate) = channel();
    h.model.borrow_mut().watch = Some(Watch::with_backend(Box::new(Gated(Some(gate)))));
    let entries =
        services::fs::list(&hogsmeade, &h.model.borrow().browser.tree.ancestors(&hogsmeade), &Settings::default());
    {
        let mut m = h.model.borrow_mut();
        m.browser.listed(&hogsmeade, entries.unwrap());
        // The registration asks for both folders, and its first watch waits for the release.
        watch::sync(&mut m);
        m.browser.tree.collapse(&hogsmeade);
        // The registration is still in flight: this sync stores the new request and starts nothing.
        watch::sync(&mut m);
    }
    release.send(()).unwrap();
    // Settled means the follow-up's answer is applied too: the watch holds only the root, and nothing is in flight.
    let settled = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        !m.watch_busy && m.watch.as_ref().is_some_and(|watch| watch.watched() == [(root.clone(), false)])
    });
    assert!(settled, "the follow-up registration stops the collapsed folder, and its answer is applied");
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

#[test]
fn a_file_created_in_the_shown_folder_relists_its_table() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    fs::create_dir(&hogsmeade).unwrap();
    let h = harness(&root);
    {
        let mut m = h.model.borrow_mut();
        m.browser.select(&hogsmeade);
        folder::list(&mut m, hogsmeade.clone());
    }
    let shown = h.app.wait_until(Duration::from_secs(5), || h.model.borrow().shown.folder().is_some());
    assert!(shown, "the folder table is shown");
    attach(&h);
    let watched = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        !m.watch_busy && holds_in(&m, &hogsmeade, false)
    });
    assert!(watched, "the shown folder is watched");
    fs::write(hogsmeade.join("Hedwig.txt"), "Hedwig\n").unwrap();
    let listed = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        m.shown.folder().is_some_and(|table| table.rows.iter().any(|row| row.name == "Hedwig.txt"))
    });
    assert!(listed, "the table lists the file created in it");
}

#[test]
fn a_table_event_relists_only_the_folder_the_table_shows() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    let gringotts = root.join("Gringotts");
    fs::create_dir(&hogsmeade).unwrap();
    fs::create_dir(&gringotts).unwrap();
    let h = harness(&root);
    // Events need a watcher to be running; this one never registers a watch, so it only receives the events.
    h.model.borrow_mut().watch = Some(Watch::with_backend(Box::new(Refusing)));
    {
        let mut m = h.model.borrow_mut();
        m.browser.select(&hogsmeade);
        folder::list(&mut m, hogsmeade.clone());
    }
    let shown = h.app.wait_until(Duration::from_secs(5), || h.model.borrow().shown.folder().is_some());
    assert!(shown, "the folder table is shown");
    let before = h.model.borrow().folder_generation;
    watch::changed(&mut h.model.borrow_mut(), &[gringotts.join("Hedwig.txt")], false);
    assert_eq!(h.model.borrow().folder_generation, before, "a folder the table does not show is not listed");
    watch::changed(&mut h.model.borrow_mut(), &[hogsmeade.join("Hedwig.txt")], false);
    assert_eq!(h.model.borrow().folder_generation, before + 1, "the shown folder's table is listed again");
}

#[test]
fn a_branch_moved_in_the_common_directory_refreshes_a_linked_worktrees_marks() {
    let repo = git::tests::initialized();
    let main = repo.path().canonicalize().unwrap();
    fs::write(main.join("Hedwig.txt"), "Hedwig\n").unwrap();
    git::tests::git(&main, &["add", "Hedwig.txt"]);
    git::tests::git(&main, &["commit", "-q", "-m", "Hedwig"]);
    let parent = tempfile::tempdir().unwrap();
    let worktree = parent.path().canonicalize().unwrap().join("Gryffindor");
    let path = worktree.to_str().unwrap();
    git::tests::git(&main, &["worktree", "add", "-q", "-b", "gryffindor", path]);
    let h = harness(&worktree);
    attach(&h);
    let named = h
        .app
        .wait_until(Duration::from_secs(5), || h.model.borrow().repo.as_ref().is_some_and(|(_, dirs)| dirs.is_some()));
    assert!(named, "the linked worktree names its git directories");
    let common = h.model.borrow().repo.as_ref().and_then(|(_, dirs)| dirs.as_ref().map(|dirs| dirs.common.clone()));
    let Some(common) = common else { panic!("the linked worktree names its common directory") };
    assert_eq!(common, main.join(".git"), "the common directory is the repository's");
    let watched = h.app.wait_until(Duration::from_secs(5), || {
        let m = h.model.borrow();
        !m.watch_busy && holds_in(&m, &common.join("refs"), true)
    });
    assert!(watched, "the common directory's refs are watched");
    let marked = |h: &Harness| {
        let m = h.model.borrow();
        m.marks.mark("Hedwig.txt", m.palette()).is_some()
    };
    assert!(!marked(&h), "the committed file has no mark before the branch moves");
    // The branch moves from the main worktree: only the common directory changes, and the linked worktree's HEAD
    // follows it.
    git::tests::git(&main, &["update-ref", "refs/heads/gryffindor", "HEAD~1"]);
    assert!(h.app.wait_until(Duration::from_secs(5), || marked(&h)), "the marks follow the moved branch");
}
