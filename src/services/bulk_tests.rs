use std::fs;

use fmc::bulk::{Change, New};
use tempfile::TempDir;

use super::*;

/// A folder with files named for Harry Potter and Dan Brown, each holding its own name, so a move is visible in content.
fn tree(files: &[&str]) -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for name in files {
        fs::write(root.join(name), name).unwrap();
    }
    (dir, root)
}

fn change(root: &Path, from: &str, to: &str) -> Change {
    Change { path: root.join(from), to: to.into() }
}

fn names(root: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(root).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn a_rename_moves_the_entry_and_keeps_its_content() {
    let (_dir, root) = tree(&["owls.txt"]);
    assert_eq!(rename(&root, &[change(&root, "owls.txt", "hedwig.txt")]), Ok(1));
    assert_eq!(names(&root), ["hedwig.txt"]);
    assert_eq!(fs::read_to_string(root.join("hedwig.txt")).unwrap(), "owls.txt");
}

#[test]
fn a_swap_renames_both_entries_through_a_temporary_name() {
    let (_dir, root) = tree(&["a.txt", "b.txt"]);
    assert_eq!(rename(&root, &[change(&root, "a.txt", "b.txt"), change(&root, "b.txt", "a.txt")]), Ok(2));
    assert_eq!(names(&root), ["a.txt", "b.txt"]);
    assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "b.txt", "a.txt now holds what was b.txt");
    assert_eq!(fs::read_to_string(root.join("b.txt")).unwrap(), "a.txt");
}

#[test]
fn a_cycle_renames_every_entry_round_the_loop() {
    let (_dir, root) = tree(&["a.txt", "b.txt", "c.txt"]);
    let batch = [change(&root, "a.txt", "b.txt"), change(&root, "b.txt", "c.txt"), change(&root, "c.txt", "a.txt")];
    assert_eq!(rename(&root, &batch), Ok(3));
    assert_eq!(fs::read_to_string(root.join("b.txt")).unwrap(), "a.txt");
    assert_eq!(fs::read_to_string(root.join("c.txt")).unwrap(), "b.txt");
    assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "c.txt");
}

#[test]
fn a_name_held_by_an_entry_the_batch_keeps_refuses_the_whole_batch() {
    let (_dir, root) = tree(&["a.txt", "b.txt", "c.txt"]);
    let error = rename(&root, &[change(&root, "a.txt", "b.txt")]).unwrap_err();
    assert_eq!(error, "\"b.txt\" is taken, so nothing is renamed.");
    assert_eq!(names(&root), ["a.txt", "b.txt", "c.txt"], "no entry moved");
}

#[cfg(unix)]
#[test]
fn an_error_part_way_through_undoes_the_moves_made() {
    use std::os::unix::fs::PermissionsExt;

    let (_dir, root) = tree(&[]);
    fs::create_dir(root.join("open")).unwrap();
    fs::create_dir(root.join("locked")).unwrap();
    fs::write(root.join("open/owls.txt"), "owls").unwrap();
    fs::write(root.join("locked/key.txt"), "key").unwrap();
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o555)).unwrap();
    let batch = [
        Change { path: root.join("open/owls.txt"), to: "hedwig.txt".into() },
        Change { path: root.join("locked/key.txt"), to: "vault.txt".into() },
    ];
    let result = rename(&root, &batch);
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err(), "the locked folder refuses its move");
    assert_eq!(names(&root.join("open")), ["owls.txt"], "the move made before the error is undone");
    assert_eq!(fs::read_to_string(root.join("open/owls.txt")).unwrap(), "owls");
}

#[test]
fn a_create_makes_files_and_folders_and_skips_the_names_taken() {
    let (_dir, root) = tree(&["owls.txt"]);
    let items = [
        New { name: "owls.txt".into(), dir: false },
        New { name: "vault.md".into(), dir: false },
        New { name: "Gringotts".into(), dir: true },
    ];
    let created = create(&root, &root, &items).unwrap();
    assert_eq!(
        created,
        Created { made: vec!["vault.md".into(), "Gringotts".into()], skipped: vec!["owls.txt".into()] }
    );
    assert_eq!(fs::read_to_string(root.join("owls.txt")).unwrap(), "owls.txt", "nothing is overwritten");
    assert!(root.join("Gringotts").is_dir());
}
