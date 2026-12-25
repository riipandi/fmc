use fmc::state::Changes;
use std::fs::{self, File, TryLockError};
use std::os::unix::fs::PermissionsExt;
use std::thread;

use fmc::find::Matching;
use tempfile::TempDir;

use super::*;
use crate::services::lock_folder;

const LIBRARY: &str = "/srv/hogwarts/library";

/// A config folder in a temporary directory, with `meta/state.json` at the returned path.
fn config() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fmc").join("meta").join("state.json");
    (dir, file)
}

#[test]
fn the_path_is_meta_state_json_in_the_config_folder() {
    let home = Some(OsString::from("/home/hermione"));
    assert_eq!(path(None, home).unwrap(), PathBuf::from("/home/hermione/.config/fmc/meta/state.json"));
    assert_eq!(path(Some(OsString::from("/srv/xdg")), None).unwrap(), PathBuf::from("/srv/xdg/fmc/meta/state.json"));
}

#[test]
fn a_missing_file_loads_as_no_roots() {
    let (_dir, file) = config();
    assert!(load(&file).is_empty());
}

#[test]
fn a_file_that_does_not_parse_loads_as_no_roots() {
    let (_dir, file) = config();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{ wrap: true").unwrap();
    assert!(load(&file).is_empty());
}

#[test]
fn saved_changes_load_back_and_a_later_save_keeps_the_others() {
    let (_dir, file) = config();
    let snapshot =
        State { wrap: Some(true), sidebar_width: Some(36), find_mode: Some(Matching::Fuzzy), ..State::default() };
    save(&file, LIBRARY, snapshot, snapshot, &Changes::default()).unwrap();
    assert_eq!(load(&file)[LIBRARY].state, snapshot);
    save(&file, LIBRARY, State { wrap: Some(false), ..State::default() }, snapshot, &Changes::default()).unwrap();
    assert_eq!(load(&file)[LIBRARY].state.wrap, Some(false));
    assert_eq!(load(&file)[LIBRARY].state.sidebar_width, Some(36));
}

#[test]
fn a_folder_that_cannot_be_written_is_an_error_for_the_footer() {
    let (dir, file) = config();
    let folder = dir.path().join("fmc");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let changed = State { wrap: Some(true), ..State::default() };
    let error = save(&file, LIBRARY, changed, changed, &Changes::default()).unwrap_err();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(error.starts_with("meta/state.json could not be written: "), "{error}");
    assert!(!file.exists());
}

#[test]
fn a_held_meta_lock_makes_a_second_handle_wait_until_it_is_dropped() {
    let (_dir, file) = config();
    let meta = file.parent().unwrap();
    fs::create_dir_all(meta).unwrap();
    let held = File::open(meta).unwrap();
    held.lock().unwrap();
    let other = File::open(meta).unwrap();
    assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
    drop(held);
    assert!(lock_released(&other));
}

#[test]
fn lock_folder_creates_the_folder_and_holds_the_lock_until_the_handle_drops() {
    let (_dir, file) = config();
    let meta = file.parent().unwrap();
    let held = lock_folder(meta).expect("a folder on a local filesystem locks");
    assert!(meta.is_dir(), "the meta folder is created");
    let other = File::open(meta).unwrap();
    assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
    drop(held);
    assert!(lock_released(&other));
}

/// Whether the folder's lock is free: a child process forked by another test can hold the descriptor until it execs, so
/// a release may lag by a moment, and the check waits for it. A lock still held after that is a real failure.
fn lock_released(folder: &File) -> bool {
    (0..200).any(|_| {
        folder.try_lock().is_ok() || {
            thread::sleep(std::time::Duration::from_millis(10));
            false
        }
    })
}

#[test]
fn two_threads_saving_different_keys_under_one_root_keep_both() {
    let (_dir, file) = config();
    let writers: Vec<_> = (0..2)
        .map(|writer| {
            let file = file.clone();
            thread::spawn(move || {
                for turn in 0..20 {
                    let set = Some(turn % 2 == 1);
                    let changed = if writer == 0 {
                        State { wrap: set, ..State::default() }
                    } else {
                        State { dotfiles: set, ..State::default() }
                    };
                    save(&file, LIBRARY, changed, changed, &Changes::default()).unwrap();
                }
            })
        })
        .collect();
    for writer in writers {
        writer.join().unwrap();
    }
    let state = load(&file)[LIBRARY].state;
    assert_eq!((state.wrap, state.dotfiles), (Some(true), Some(true)), "both keys survive every save");
}

#[test]
fn a_saved_file_is_owner_only_even_over_an_existing_wider_file() {
    let (_dir, file) = config();
    let changed = State { wrap: Some(true), ..State::default() };
    save(&file, LIBRARY, changed, changed, &Changes::default()).unwrap();
    assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    save(&file, LIBRARY, changed, changed, &Changes::default()).unwrap();
    assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn a_file_past_the_written_cap_keeps_every_bookmark_and_drops_the_oldest_visits() {
    use fmc::state::{MAX_ROOTS, merge};
    use fmc::visits::{MAX_VISITS, Visit};
    let (_dir, file) = config();
    let mut roots = Roots::new();
    for root in 0..MAX_ROOTS {
        let mut changes = Changes::default();
        changes.bookmarks.insert("dumbledore".into(), true);
        for folder in 0..MAX_VISITS {
            let name = format!("packages/hogwarts/src/houses/gryffindor/{folder:03}");
            changes.visits.insert(name, Some(Visit { count: 3, last: 1_766_000_000 }));
        }
        merge(&mut roots, &format!("/srv/{root:02}"), State::default(), State::default(), &changes, root as u64 + 1);
    }
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, state::json(&roots)).unwrap();
    assert!(fs::metadata(&file).unwrap().len() > MAX_WRITTEN as u64);
    save(&file, "/srv/49", State::default(), State::default(), &Changes::default()).unwrap();
    let kept = load(&file);
    assert!(fs::metadata(&file).unwrap().len() <= MAX_WRITTEN as u64);
    assert_eq!(kept.len(), MAX_ROOTS);
    assert!(kept.values().all(|root| root.marks.bookmarks.contains("dumbledore")));
    assert!(kept["/srv/00"].marks.visits.is_empty(), "the least recently used root gives its visits first");
    assert_eq!(kept["/srv/49"].marks.visits.len(), MAX_VISITS);
}

#[test]
fn a_save_over_a_file_that_cannot_be_read_is_refused_and_leaves_it() {
    let (_dir, file) = config();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    File::create(&file).unwrap().set_len(MAX_READ + 1).unwrap();
    let error = save(&file, LIBRARY, State::default(), State::default(), &Changes::default()).unwrap_err();
    assert_eq!(error, "meta/state.json could not be read: it is too large.");
    assert_eq!(fs::metadata(&file).unwrap().len(), MAX_READ + 1);
}
