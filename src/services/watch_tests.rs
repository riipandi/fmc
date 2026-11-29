use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use super::*;

/// A watch on the platform's watcher that sends its events to a channel.
fn watching() -> (Watch, Receiver<Event>) {
    let (tx, rx) = channel();
    let watch = Watch::new(move |event| {
        let _ = tx.send(event);
    })
    .unwrap();
    (watch, rx)
}

/// The paths of every batch that arrives within `timeout`. It returns when the time is up, so it never waits without a
/// bound.
fn reported_within(rx: &Receiver<Event>, timeout: Duration) -> Vec<PathBuf> {
    let deadline = Instant::now() + timeout;
    let mut paths = Vec::new();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(Event::Watched { paths: batch, .. }) => paths.extend(batch),
            Ok(_) => continue,
            Err(_) => return paths,
        }
    }
}

/// Whether a batch within `timeout` names a path `wanted` accepts. It returns when the time is up, so it never waits
/// without a bound.
fn reported(rx: &Receiver<Event>, timeout: Duration, wanted: impl Fn(&Path) -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(Event::Watched { paths, .. }) if paths.iter().any(|path| wanted(path)) => return true,
            Ok(_) => continue,
            Err(_) => return false,
        }
    }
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
fn a_created_file_is_reported_after_one_debounce() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let (watch, rx) = watching();
    watch.sync(&[(root.clone(), false)]).unwrap();
    let created = root.join("Hedwig.txt");
    fs::write(&created, "Hedwig\n").unwrap();
    assert!(reported(&rx, Duration::from_secs(5), |path| path == created), "the new file is reported");
}

#[test]
fn reads_of_the_repository_report_no_change_and_a_git_add_does() {
    let repo = git::tests::initialized();
    let root = repo.path().canonicalize().unwrap();
    let git_dir = root.join(".git");
    let (watch, rx) = watching();
    watch.sync(&[(git_dir.clone(), false), (git_dir.join("refs"), true)]).unwrap();
    // The commit's own writes can reach a watch that starts just after them, so they are drained before the reads.
    reported_within(&rx, Duration::from_secs(1));
    // fmc's reads copy the index into the temp folder and never write the repository's own, so they send nothing.
    for _ in 0..3 {
        git::marks(&root).unwrap();
        git::branch(&root);
    }
    let sent = reported_within(&rx, Duration::from_millis(800));
    assert!(sent.is_empty(), "a read sends no event, but these paths were reported: {sent:?}");
    fs::write(root.join("Dobby.md"), "Dobby\n").unwrap();
    git::tests::git(&root, &["add", "Dobby.md"]);
    assert!(reported(&rx, Duration::from_secs(5), |path| path.ends_with("index")), "a git add reports the index");
}

#[test]
fn sync_holds_the_wanted_folders_and_stops_a_collapsed_one() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    fs::create_dir(&hogsmeade).unwrap();
    let (watch, _rx) = watching();
    watch.sync(&[(root.clone(), false), (hogsmeade.clone(), false)]).unwrap();
    assert_eq!(watch.watched().len(), 2);
    watch.sync(&[(root.clone(), false)]).unwrap();
    assert_eq!(watch.watched(), [(root.clone(), false)].as_slice(), "collapsing drops the watch");
    // A folder that is not there yet is skipped; a later sync adds it once it exists.
    watch.sync(&[(root.join("Gringotts"), false)]).unwrap();
    assert!(watch.watched().is_empty());
}

#[test]
fn a_refused_watch_is_an_error_and_holds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let watch = Watch::with_backend(Box::new(Refusing));
    let error = watch.sync(&[(dir.path().to_path_buf(), false)]);
    assert_eq!(error, Err("OS file watch limit reached.".into()));
    assert!(watch.watched().is_empty());
}

#[test]
fn an_index_copy_folder_in_the_temp_folder_is_not_a_change() {
    let temp = std::env::temp_dir();
    assert!(is_copy(&temp.join(format!("{}1-0", git::COPY_PREFIX))));
    assert!(!is_copy(&temp.join("Hogwarts.md")), "a name without the prefix is a change");
    assert!(!is_copy(&temp.join(git::COPY_PREFIX).join("index")), "a file inside a copy is not a copy folder");
}

#[test]
fn a_pack_refs_in_a_linked_worktrees_common_directory_is_reported() {
    let repo = git::tests::initialized();
    let main = repo.path().canonicalize().unwrap();
    let parent = tempfile::tempdir().unwrap();
    let worktree = parent.path().canonicalize().unwrap().join("Gryffindor");
    git::tests::git(&main, &["worktree", "add", "-q", "-b", "gryffindor", worktree.to_str().unwrap()]);
    let dirs = git::git_dirs(&worktree).unwrap();
    assert_ne!(dirs.dir, dirs.common, "a linked worktree has its own git directory");
    let (watch, rx) = watching();
    watch.sync(&[(dirs.common.join("refs"), true), (dirs.common.clone(), false)]).unwrap();
    reported_within(&rx, Duration::from_secs(1));
    git::tests::git(&main, &["pack-refs", "--all"]);
    assert!(reported(&rx, Duration::from_secs(5), |path| path.ends_with("packed-refs")), "packed-refs is reported");
}
