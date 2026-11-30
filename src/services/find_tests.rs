use fmc::settings::Settings;
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use fmc::explorer::Kind;
use fmc::find::{Index, Stop};
use tempfile::TempDir;

use super::{Bounds, index};

/// Harry Potter names in a folder tree, with the noise the index drops and one link that must not be followed.
fn tree() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("hogwarts/gryffindor")).unwrap();
    fs::create_dir_all(root.join("azkaban")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join("hogwarts/gryffindor/common-room.md"), "Hermione\n").unwrap();
    fs::write(root.join("hogwarts/owls.txt"), "Hedwig\n").unwrap();
    fs::write(root.join("azkaban/cell.txt"), "Sirius\n").unwrap();
    fs::write(root.join("Thumbs.db"), "noise\n").unwrap();
    fs::write(root.join("README.md"), "Dumbledore\n").unwrap();
    symlink(root.join("hogwarts"), root.join("hogwarts-link")).unwrap();
    dir
}

/// A walk of `root` that is bounded by `entries` alone, with a time bound no test reaches and reports nothing.
fn walk(root: &Path, skip: impl Fn(&Path) -> bool, entries: usize) -> Index {
    let bounds = Bounds { entries, time: Duration::from_secs(60), batch: 4_096 };
    index(root, skip, bounds, &Settings::default(), &AtomicBool::new(false), &|_| {}).unwrap()
}

fn relatives(found: &Index) -> Vec<&str> {
    found.entries.iter().map(|entry| entry.entry.name.as_str()).collect()
}

#[test]
fn walks_one_level_at_a_time_with_folders_first_and_no_noise() {
    let dir = tree();
    let found = walk(dir.path(), |_| false, 100);
    assert_eq!(found.stop, Stop::Complete);
    assert_eq!(
        relatives(&found),
        [
            "azkaban",
            "hogwarts",
            "README.md",
            "hogwarts-link",
            "azkaban/cell.txt",
            "hogwarts/gryffindor",
            "hogwarts/owls.txt",
            "hogwarts/gryffindor/common-room.md",
        ]
    );
    let link = found.entries.iter().find(|entry| entry.entry.name == "hogwarts-link").unwrap();
    assert_eq!(link.entry.kind, Kind::Link);
}

#[test]
fn a_skipped_folder_is_left_out_with_everything_under_it() {
    let dir = tree();
    let skipped = dir.path().join("hogwarts");
    let found = walk(dir.path(), |path: &Path| path == skipped, 100);
    assert!(!relatives(&found).iter().any(|name| name.starts_with("hogwarts/")));
    assert!(relatives(&found).contains(&"hogwarts-link"));
}

#[test]
fn the_walk_stops_at_the_entry_bound_and_says_so() {
    let dir = tree();
    let found = walk(dir.path(), |_| false, 3);
    assert_eq!(found.stop, Stop::Entries(3));
    assert_eq!(found.entries.len(), 3);
    assert_eq!(found.stopped().as_deref(), Some("stopped at 3 files (the 3 entry limit)"));
    let exact = walk(dir.path(), |_| false, 8);
    assert_eq!(exact.stop, Stop::Complete);
    assert_eq!(exact.entries.len(), 8);
    assert_eq!(exact.stopped(), None);
}

#[test]
fn the_walk_stops_at_the_time_bound_before_the_next_entry() {
    let dir = tree();
    let bounds = Bounds { entries: 100, time: Duration::ZERO, batch: 4_096 };
    let found = index(dir.path(), |_| false, bounds, &Settings::default(), &AtomicBool::new(false), &|_| {}).unwrap();
    assert_eq!(found.stop, Stop::Time(Duration::ZERO));
    assert!(found.entries.is_empty(), "the bound is checked before the first entry");
    let empty = tempfile::tempdir().unwrap();
    let done = index(empty.path(), |_| false, bounds, &Settings::default(), &AtomicBool::new(false), &|_| {}).unwrap();
    assert_eq!(done.stop, Stop::Complete, "an empty tree ends before the bound is read");
}

#[test]
fn the_walk_reports_its_count_after_each_batch() {
    let dir = tree();
    let reports = RefCell::new(Vec::new());
    let bounds = Bounds { entries: 100, time: Duration::from_secs(60), batch: 3 };
    let found = index(dir.path(), |_| false, bounds, &Settings::default(), &AtomicBool::new(false), &|count| {
        reports.borrow_mut().push(count)
    })
    .unwrap();
    assert_eq!(found.entries.len(), 8);
    assert_eq!(*reports.borrow(), [3, 6], "a report at each full batch, none for the partial one");
}

#[test]
fn a_cancelled_walk_answers_nothing() {
    let dir = tree();
    let cancelled = AtomicBool::new(true);
    let found = index(dir.path(), |_| false, super::FINDER, &Settings::default(), &cancelled, &|_| {});
    assert!(found.is_none());
}

#[test]
fn a_dotfile_and_its_folder_are_left_out_of_the_index_while_hidden() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".owls")).unwrap();
    fs::write(root.join(".owls/owl.md"), "Hedwig\n").unwrap();
    fs::write(root.join(".gitignore"), "target\n").unwrap();
    fs::write(root.join("Notes.md"), "Dumbledore\n").unwrap();
    let hidden = |path: &Path| path.file_name().is_some_and(|name| fmc::explorer::is_dotfile(&name.to_string_lossy()));

    let shown = walk(root, |_| false, 100);
    let names = relatives(&shown);
    for name in [".owls", ".owls/owl.md", ".gitignore", "Notes.md"] {
        assert!(names.contains(&name), "{name} is listed while dotfiles show: {names:?}");
    }
    let left = walk(root, hidden, 100);
    assert_eq!(relatives(&left), ["Notes.md"]);
}
