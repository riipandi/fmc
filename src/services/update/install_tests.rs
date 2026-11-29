use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::{expected_hash, write_over};

// The SHA-256 of the bytes `test`, in the form `shasum -a 256` prints.
const HASH: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

#[test]
fn a_checksum_line_gives_its_hash_in_lower_case() {
    let line = format!("{} fmc-0.16.0-aarch64-apple-darwin.tar.gz", HASH.to_uppercase());
    assert_eq!(expected_hash(&line), Some(HASH.to_string()));
    assert_eq!(expected_hash("abc fmc.tar.gz"), None);
    assert_eq!(expected_hash(&format!("{}zz fmc.tar.gz", &HASH[..62])), None);
    assert_eq!(expected_hash(""), None);
}

#[test]
fn the_new_build_replaces_the_old_with_its_mode_and_leaves_no_temp_file() {
    let dir = tempfile::tempdir().expect("a temp folder");
    let (exe, binary, temp) = (dir.path().join("fmc"), dir.path().join("new-fmc"), dir.path().join(".fmc-update-test"));
    fs::write(&exe, b"old build").expect("the old build");
    fs::write(&binary, b"new build").expect("the new build");
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).expect("its mode");
    write_over(&exe, &binary, &temp).expect("the replace");
    assert_eq!(fs::read(&exe).expect("the executable"), b"new build");
    assert_eq!(fs::metadata(&exe).expect("its metadata").permissions().mode() & 0o777, 0o755);
    assert!(!temp.exists());
}

#[test]
fn a_file_already_at_the_temp_name_is_neither_used_nor_removed() {
    let dir = tempfile::tempdir().expect("a temp folder");
    let (exe, binary, temp) = (dir.path().join("fmc"), dir.path().join("new-fmc"), dir.path().join(".fmc-update-test"));
    fs::write(&exe, b"old build").expect("the old build");
    fs::write(&binary, b"new build").expect("the new build");
    fs::write(&temp, b"not ours").expect("a file at the temp name");
    assert!(write_over(&exe, &binary, &temp).is_err());
    assert_eq!(fs::read(&exe).expect("the executable"), b"old build");
    assert_eq!(fs::read(&temp).expect("the file at the temp name"), b"not ours");
}
