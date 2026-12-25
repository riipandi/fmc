//! The argv of each launch, the listings' parsers, and the macOS script run on a temporary text file. The argv and the
//! parsers are pure and run on every host; no test launches an app: `open` runs only on a missing file, which it refuses.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use super::linux;
use super::macos;
use super::*;

const HOME: &str = "/Users/langdon";
const TARGET: &str = "/Users/langdon/Notes/Symbologist.md";

fn argv(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn each_how_builds_its_argv() {
    let target = Path::new(TARGET);
    assert_eq!(macos::open_call(target, How::Default).args, argv(&["--", TARGET]));
    assert_eq!(macos::open_call(target, How::App("Zed")).args, argv(&["-a", "Zed", "--", TARGET]));
    assert_eq!(
        macos::open_call(target, How::App("/Applications/Zed.app")).args,
        argv(&["-a", "/Applications/Zed.app", "--", TARGET])
    );
    assert_eq!(macos::open_call(target, How::Reveal).args, argv(&["-R", "--", TARGET]));
    assert_eq!(macos::open_call(target, How::Default).program, OsString::from("/usr/bin/open"));
}

#[test]
fn a_path_that_starts_with_a_dash_comes_after_the_separator() {
    assert_eq!(macos::open_call(Path::new("-Notes.md"), How::Reveal).args, argv(&["-R", "--", "-Notes.md"]));
    assert_eq!(macos::open_call(Path::new("-Notes.md"), How::Default).args, argv(&["--", "-Notes.md"]));
}

#[test]
fn the_linux_launches_are_xdg_open_and_gtk_launch() {
    let target = Path::new("/home/hermione/Notes/Symbologist.md");
    let folder = Path::new("/home/hermione/Notes");
    let open = |how| linux::open_call(target, how);
    assert_eq!(open(How::Default), Call { program: "xdg-open".into(), args: argv(&[target.to_str().unwrap()]) });
    assert_eq!(open(How::Reveal), Call { program: "xdg-open".into(), args: argv(&[folder.to_str().unwrap()]) });
    assert_eq!(
        open(How::App("org.gnome.gedit.desktop")),
        Call { program: "gtk-launch".into(), args: argv(&["org.gnome.gedit", target.to_str().unwrap()]) }
    );
    assert_eq!(
        open(How::App("/usr/share/applications/nvim.desktop")),
        Call { program: "gtk-launch".into(), args: argv(&["nvim", target.to_str().unwrap()]) }
    );
    assert_eq!(open(How::App("nvim")), Call { program: "nvim".into(), args: argv(&[target.to_str().unwrap()]) });
}

#[test]
fn the_listing_keeps_the_application_folders_with_the_default_first() {
    let text = [
        " \tMarauder's Map\tcom.example.map\t/System/Applications/Marauders.app",
        "*\tPensieve\t-\t/Applications/Pensieve.app",
        " \tGringotts Vault\tcom.example.vault\t/Users/langdon/Applications/Gringotts.app",
        " \tChrome for Testing\tcom.example.chrome\t/Users/langdon/Library/Caches/ms-playwright/Chrome.app",
        " \tLookalike\t-\t/ApplicationsX/Lookalike.app",
        " \tNo Path\t-\t",
    ]
    .join("\n");
    let apps = macos::parse_apps(&text, Path::new(HOME));
    let names: Vec<(&str, bool)> = apps.iter().map(|app| (app.name.as_str(), app.default)).collect();
    assert_eq!(names, [("Pensieve", true), ("Gringotts Vault", false), ("Marauder's Map", false)]);
    assert_eq!(apps[0].path, Path::new("/Applications/Pensieve.app"));
}

#[test]
fn a_listing_with_no_apps_is_empty() {
    assert!(macos::parse_apps("(none)", Path::new(HOME)).is_empty());
    assert!(macos::parse_apps("", Path::new(HOME)).is_empty());
}

#[test]
fn gio_names_the_default_and_the_apps_once_each() {
    let text = "Default application for “text/plain”: org.gnome.TextEditor.desktop\n\
                Registered applications:\n\
                \torg.gnome.TextEditor.desktop\n\
                \torg.gnome.gedit.desktop\n\
                Recommended applications:\n\
                \torg.gnome.TextEditor.desktop\n\
                \tcode.desktop\n";
    let (default, ids) = linux::parse_gio_mime(text);
    assert_eq!(default.as_deref(), Some("org.gnome.TextEditor.desktop"));
    assert_eq!(ids, ["org.gnome.TextEditor.desktop", "org.gnome.gedit.desktop", "code.desktop"]);
}

#[test]
fn gio_with_no_app_for_a_type_lists_none() {
    let (default, ids) = linux::parse_gio_mime("No applications found for “application/x-spellbook”.\n");
    assert_eq!(default, None);
    assert!(ids.is_empty());
}

#[test]
fn a_desktop_entry_names_the_app_and_the_types_it_handles() {
    let text = "[Desktop Entry]\nName=Hogwarts Journal\nName[de]=Hogwarts Tagebuch\nExec=journal %U\n\
                MimeType=text/plain;text/markdown;\n\n[Desktop Action New]\nName=Ignored\n";
    assert_eq!(linux::desktop_name(text).as_deref(), Some("Hogwarts Journal"));
    assert!(linux::desktop_handles(text, "text/markdown"));
    assert!(!linux::desktop_handles(text, "image/png"));
    assert_eq!(linux::desktop_name("[Desktop Action New]\nName=Ignored\n"), None);
}

#[test]
#[cfg(target_os = "macos")]
fn the_macos_script_lists_well_formed_lines_for_a_text_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Hogwarts.txt");
    fs::write(&file, "Hogwarts\n").unwrap();
    assert!(macos::list(&file, Path::new(HOME)).is_ok());
}

#[test]
fn a_path_with_shell_syntax_is_only_a_path() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Hogwarts \"$(touch PWNED)\".txt");
    fs::write(&file, "Hogwarts\n").unwrap();
    let _ = macos::list(&file, Path::new(HOME));
    assert!(!dir.path().join("PWNED").exists(), "the path ran as a shell command");
}

#[test]
fn a_missing_file_is_refused_by_open() {
    let call = macos::open_call(Path::new("/nonexistent-fmc/Hogwarts.txt"), How::Default);
    assert!(macos::run(&call).is_err());
}

#[test]
fn a_program_that_stays_open_past_the_limit_is_left_running() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("saved");
    let script = format!("sleep 1; touch '{}'", saved.display());
    let call = Call { program: "sh".into(), args: argv(&["-c", &script]) };
    assert_eq!(linux::run_within(&call, Duration::from_millis(100)), Ok(()));
    assert!(!saved.exists(), "the launch answers while the program still runs");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !saved.exists() {
        assert!(Instant::now() < deadline, "the program was stopped before it could finish");
        std::thread::sleep(Duration::from_millis(20));
    }
}
