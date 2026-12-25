use std::fs;

use super::fs::{Opened, open};
use fmc::settings::Settings;

#[test]
fn open_lists_a_folder_and_names_a_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("Gringotts")).unwrap();
    fs::write(dir.path().join("vault-713.md"), "Griphook\n").unwrap();
    match open(&dir.path().join("Gringotts"), &[], &Settings::default()).unwrap() {
        Opened::Folder(entries) => assert!(entries.is_empty()),
        _ => panic!("a folder opened as something else"),
    }
    assert!(matches!(open(&dir.path().join("vault-713.md"), &[], &Settings::default()).unwrap(), Opened::Text { .. }));
}

#[test]
fn a_command_ends_at_its_timeout_with_the_processes_it_started() {
    // The second script exits at once and leaves a process that holds its output.
    for script in ["sleep 30 & sleep 60", "sleep 30 &"] {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", script]);
        let began = std::time::Instant::now();
        let _ = super::capture(command, 1024, false, std::time::Duration::from_millis(300));
        assert!(began.elapsed() < std::time::Duration::from_secs(10), "{script}: {:?}", began.elapsed());
    }
}
