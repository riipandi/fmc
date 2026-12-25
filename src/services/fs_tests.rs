use fmc::settings::Settings;
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use fmc::explorer::Kind;
use fmc::explorer::folder::{Column, ITEMS_CAP, Sort, cell, items_text};
use fmc::reader::document::Refusal;
use std::time::{Duration, Instant};
use tempfile::TempDir;

use super::{
    Opened, PREVIEW_BYTES, Reread, count_folders, describe, folder_rows, list, open, open_lossy, open_preview, reread,
};

/// A vault with Harry Potter and Dan Brown names, plus the noise files the tree drops.
fn vault() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for folder in ["hogwarts", "Gringotts", "assets", "node_modules", ".git"] {
        fs::create_dir(root.join(folder)).unwrap();
    }
    for file in ["README.md", "app.log", ".gitignore", ".DS_Store", "Thumbs.db"] {
        fs::write(root.join(file), "Hermione\n").unwrap();
    }
    dir
}

#[test]
fn lists_folders_first_without_noise() {
    let dir = vault();
    let entries = list(dir.path(), &[], &Settings::default()).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["assets", "Gringotts", "hogwarts", "node_modules", ".gitignore", "app.log", "README.md"]);
    assert_eq!(entries[0].kind, Kind::Directory);
    assert_eq!(entries[6].kind, Kind::File);
    assert_eq!(entries[0].path, dir.path().join("assets"));
}

#[test]
fn a_missing_folder_is_an_error() {
    let dir = vault();
    assert!(list(&dir.path().join("azkaban"), &[], &Settings::default()).is_err());
}

#[test]
fn symlink_kinds_are_not_followed() {
    let dir = vault();
    symlink(dir.path().join("README.md"), dir.path().join("readme-link")).unwrap();
    symlink(dir.path().join("hogwarts"), dir.path().join("hogwarts-link")).unwrap();
    let entries = list(dir.path(), &[], &Settings::default()).unwrap();
    let kind = |name: &str| entries.iter().find(|e| e.name == name).unwrap().kind;
    assert_eq!(kind("readme-link"), Kind::Link);
    assert_eq!(kind("hogwarts-link"), Kind::Link);
}

#[test]
fn a_link_back_into_the_tree_is_a_loop() {
    let dir = vault();
    let root = dir.path();
    let inner = root.join("hogwarts");
    symlink("..", inner.join("loop")).unwrap();
    let parents: Vec<PathBuf> = vec![inner.clone(), root.to_path_buf()];

    let refused = list(&inner.join("loop"), &parents, &Settings::default());
    assert_eq!(refused.unwrap_err(), "Cannot expand a symbolic-link loop.");
    // Only a link that is itself being expanded is checked for a loop.
    assert!(list(&inner, &parents, &Settings::default()).is_ok());
}

#[test]
fn a_link_outside_the_tree_expands() {
    let dir = vault();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("Azkaban.md"), "Sirius\n").unwrap();
    symlink(outside.path(), dir.path().join("outside")).unwrap();
    let parents = [dir.path().to_path_buf()];
    let entries = list(&dir.path().join("outside"), &parents, &Settings::default()).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "Azkaban.md");
}

#[test]
fn file_errors_read_like_node() {
    let dir = vault();
    let missing = dir.path().join("azkaban");
    assert_eq!(
        list(&missing, &[], &Settings::default()).unwrap_err(),
        format!("ENOENT: no such file or directory, lstat '{}'", missing.display())
    );
    let file = dir.path().join("README.md");
    assert_eq!(
        list(&file, &[], &Settings::default()).unwrap_err(),
        format!("ENOTDIR: not a directory, scandir '{}'", file.display())
    );
}

#[test]
fn a_read_error_has_no_path_like_node() {
    let error = io::Error::from(io::ErrorKind::IsADirectory);
    assert_eq!(describe(&error, "read", None), "EISDIR: illegal operation on a directory, read");
    let error = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(
        describe(&error, "scandir", Some(Path::new("/var/root"))),
        "EACCES: permission denied, scandir '/var/root'"
    );
}

#[test]
fn a_text_file_opens_as_a_document() {
    let dir = vault();
    let path = dir.path().join("README.md");
    fs::write(&path, "Hermione\r\nGranger\n").unwrap();
    let Opened::Text { document, .. } = open(&path, &[], &Settings::default()).unwrap() else { panic!("a text file") };
    assert_eq!(document.text, "Hermione\nGranger\n");
    assert_eq!(document.lines, 2);
}

/// An auto-preview reads the first `PREVIEW_BYTES` of a larger file and says so; `open` reads up to the cap. A file under
/// the preview size is whole in both. Since v0.20.0.
#[test]
fn a_preview_reads_the_start_of_a_large_file_and_open_reads_to_the_cap() {
    let dir = vault();
    let path = dir.path().join("hogwarts-chronicles.txt");
    fs::write(&path, "Hermione Granger\n".repeat(100_000)).unwrap();
    let Opened::Text { document, .. } = open_preview(&path, &[], &Settings::default()).unwrap() else {
        panic!("a text file")
    };
    assert!(document.preview && document.truncated);
    assert_eq!(document.text.len(), PREVIEW_BYTES, "the preview holds the bytes it read, and no more");
    assert_eq!(document.size, 1_700_000, "the size is the whole file's");
    let Opened::Text { document, .. } = open(&path, &[], &Settings::default()).unwrap() else { panic!("a text file") };
    assert!(!document.preview && document.truncated);
    assert_eq!(document.text.len(), fmc::reader::document::MIB, "open reads up to max_text_size");

    let small = dir.path().join("owl.txt");
    fs::write(&small, "Hedwig\n").unwrap();
    let Opened::Text { document, .. } = open_preview(&small, &[], &Settings::default()).unwrap() else {
        panic!("a text file")
    };
    assert!(document.preview && !document.truncated && document.text == "Hedwig\n");
}

#[test]
fn a_binary_or_non_utf8_file_opens_as_its_size_and_refusal_and_reads_lossily_on_request() {
    let dir = vault();
    fs::write(dir.path().join("owl.bin"), b"Hedwig\0").unwrap();
    fs::write(dir.path().join("owl.txt"), b"Hedwig \xff").unwrap();
    let Opened::Binary { size, refusal } = open(&dir.path().join("owl.bin"), &[], &Settings::default()).unwrap() else {
        panic!("a binary")
    };
    assert_eq!((size, refusal), (7, Refusal::Binary));
    let Opened::Binary { refusal, .. } = open(&dir.path().join("owl.txt"), &[], &Settings::default()).unwrap() else {
        panic!("refused")
    };
    assert_eq!(refusal.message(), "Only UTF-8 text files are supported.");
    let Opened::Lossy { document, size } = open_lossy(&dir.path().join("owl.txt"), &Settings::default()).unwrap()
    else {
        panic!("lossy")
    };
    assert_eq!((document.text.as_str(), size), ("Hedwig \u{fffd}", 8));
    assert!(open_lossy(dir.path(), &Settings::default()).is_err(), "a folder is not read as text");
}

/// A 1x1 PNG, the smallest valid header the decoder reads.
const PNG_1X1: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, b'I', b'H', b'D', b'R', 0, 0, 0, 1, 0, 0, 0, 1, 8,
    6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, b'I', b'D', b'A', b'T', 0x78, 0x9c, 0x63, 0x60, 0xf8, 0xff,
    0xff, 0x3f, 0, 0x05, 0xfe, 0x02, 0xfe, 0xa7, 0xd8, 0x9c, 0x0a, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xae, 0x42,
    0x60, 0x82,
];

#[test]
fn an_image_opens_with_its_header_facts() {
    let dir = vault();
    let path = dir.path().join("marauder-map.PNG");
    fs::write(&path, PNG_1X1).unwrap();
    let Opened::Image { info, bytes } = open(&path, &[], &Settings::default()).unwrap() else { panic!("an image") };
    assert_eq!((info.width, info.height, info.format), (1, 1, "png"));
    assert_eq!(bytes, PNG_1X1);
}

#[test]
fn an_image_that_will_not_decode_is_unreadable_and_a_big_one_is_refused_unread() {
    let dir = vault();
    let broken = dir.path().join("seal.png");
    fs::write(&broken, b"Hedwig").unwrap();
    assert_eq!(open(&broken, &[], &Settings::default()).unwrap_err(), "This image could not be read.");
    let big = dir.path().join("map.jpg");
    fs::File::create(&big).unwrap().set_len(10 * 1024 * 1024 + 1).unwrap();
    assert_eq!(open(&big, &[], &Settings::default()).unwrap_err(), "Image is too large (limit: 10 MiB).");
}

#[test]
fn a_missing_file_is_an_error_with_the_stat_call() {
    let dir = vault();
    let path = dir.path().join("azkaban.txt");
    assert_eq!(
        open(&path, &[], &Settings::default()).unwrap_err(),
        format!("ENOENT: no such file or directory, stat '{}'", path.display())
    );
}

#[test]
fn a_poll_rereads_a_changed_file_and_reports_a_missing_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault-713.md");
    fs::write(&path, "Gringotts\n").unwrap();
    let Opened::Text { stamp, .. } = open(&path, &[], &Settings::default()).unwrap() else { panic!("a text file") };
    assert!(matches!(reread(&path, &stamp, &Settings::default()), Reread::Unchanged));
    fs::write(&path, "Gringotts and the Louvre\n").unwrap();
    let Reread::Changed { document, stamp: next } = reread(&path, &stamp, &Settings::default()) else {
        panic!("a changed file")
    };
    assert_eq!(document.text, "Gringotts and the Louvre\n");
    assert_ne!(next, stamp);
    fs::remove_file(&path).unwrap();
    assert!(matches!(reread(&path, &next, &Settings::default()), Reread::Missing));
}

#[test]
fn a_listing_leaves_out_the_hidden_names_the_settings_add() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("Marauders.map"), "").unwrap();
    fs::write(dir.path().join("owls.txt"), "").unwrap();
    let settings = Settings { hidden_names: vec!["Marauders.map".into()], ..Settings::default() };
    let names: Vec<String> = list(dir.path(), &[], &settings).unwrap().into_iter().map(|entry| entry.name).collect();
    assert_eq!(names, ["owls.txt"]);
}

/// The names of a folder's rows, in order.
fn names(rows: &[fmc::explorer::folder::Row]) -> Vec<&str> {
    rows.iter().map(|row| row.name.as_str()).collect()
}

/// A folder past the parallel `lstat` threshold lists every entry once, with its own size, in the tree's order. Since
/// v0.20.0.
#[test]
fn a_large_folder_lists_each_entry_once_with_its_own_size_in_tree_order() {
    let dir = vault();
    let count = 4_200;
    for number in 0..count {
        fs::write(dir.path().join(format!("spell-{number:05}.txt")), "x".repeat(number % 97)).unwrap();
    }
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    let spells: Vec<&fmc::explorer::folder::Row> = rows.iter().filter(|row| row.name.starts_with("spell-")).collect();
    assert_eq!(spells.len(), count);
    assert_eq!(spells[0].name, "spell-00000.txt");
    assert_eq!(spells[count - 1].name, "spell-04199.txt");
    assert!(spells.iter().all(|row| row.size == Some((row.name[6..11].parse::<usize>().unwrap() % 97) as u64)));
}

#[test]
fn a_folder_row_follows_the_tree_order_and_its_kind_and_size() {
    let dir = vault();
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    assert_eq!(names(&rows), ["assets", "Gringotts", "hogwarts", "node_modules", "app.log", "README.md"]);
    let folder = &rows[0];
    assert_eq!((folder.kind.as_str(), folder.size, folder.items), ("folder", None, None));
    assert_eq!(rows[4].kind, "log");
    assert_eq!(rows[4].size, Some("Hermione\n".len() as u64), "the vault's files hold one line");
    assert_eq!(rows[5].kind, "md");
    assert!(rows.iter().all(|row| !row.owner.is_empty() && !row.group.is_empty()));
    assert!(cell(folder, Column::Permissions).starts_with('d'));
}

#[test]
fn the_listing_counts_the_noise_and_the_dotfiles_it_hides() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("Gringotts")).unwrap();
    fs::create_dir(dir.path().join("Hogsmeade")).unwrap();
    for name in ["owls.txt", "Honeydukes.md", ".secret", ".DS_Store"] {
        fs::write(dir.path().join(name), "").unwrap();
    }
    // `.DS_Store` is noise, so it is hidden in both states; `.secret` is a dotfile, hidden until dotfiles show.
    let hidden = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap();
    assert_eq!((hidden.rows.len(), hidden.hidden), (4, 2));
    let shown = folder_rows(dir.path(), &Settings::default(), true, 0..0, Sort::default(), &|_| {}).unwrap();
    assert_eq!((shown.rows.len(), shown.hidden), (5, 1));
}

#[test]
fn dotfiles_follow_the_setting_and_the_noise_stays_out() {
    let dir = vault();
    let hidden = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    assert!(!names(&hidden).contains(&".gitignore"), "a dotfile is hidden while dotfiles are off");
    let shown = folder_rows(dir.path(), &Settings::default(), true, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    assert_eq!(
        names(&shown),
        ["assets", "Gringotts", "hogwarts", "node_modules", ".gitignore", "app.log", "README.md"]
    );
    assert_eq!(shown[4].kind, "file", "a dotfile has no extension");
}

#[test]
fn a_link_reads_its_target_and_is_not_followed() {
    let dir = vault();
    let target = dir.path().join("hogwarts");
    symlink(&target, dir.path().join("Diagon Alley")).unwrap();
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    let link = rows.iter().find(|row| row.name == "Diagon Alley").unwrap();
    assert_eq!(link.kind, format!("link → {}", target.display()));
    assert_eq!(link.items, None, "a link is not a folder, so it has no items");
}

#[test]
fn items_count_only_the_rows_asked_and_stop_at_the_cap() {
    let dir = vault();
    fs::write(dir.path().join("hogwarts").join("owl.txt"), "").unwrap();
    for number in 0..ITEMS_CAP + 4 {
        fs::write(dir.path().join("Gringotts").join(format!("galleon-{number}.txt")), "").unwrap();
    }
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..3, Sort::default(), &|_| {}).unwrap().rows;
    assert_eq!(rows[0].items, Some(0), "an empty folder counts zero");
    assert_eq!(rows[1].items, Some(ITEMS_CAP), "a folder past the cap counts the cap");
    assert_eq!(items_text(rows[1].items), "1000+");
    assert_eq!(rows[2].items, Some(1));
    let uncounted = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    assert!(uncounted.iter().all(|row| row.items.is_none()), "rows outside the range are not counted");
}

#[test]
fn a_folder_without_read_access_has_no_items() {
    let dir = vault();
    let locked = dir.path().join("hogwarts");
    fs::set_permissions(&locked, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..6, Sort::default(), &|_| {});
    fs::set_permissions(&locked, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let rows = rows.unwrap().rows;
    assert_eq!(rows[2].items, None, "an unreadable folder shows no count");
}

#[test]
fn a_ten_thousand_entry_folder_lists_under_200_ms_in_release() {
    let dir = TempDir::new().unwrap();
    for number in 0..10_000 {
        fs::write(dir.path().join(format!("scroll-{number:05}.txt")), "").unwrap();
    }
    let started = Instant::now();
    let rows = folder_rows(dir.path(), &Settings::default(), false, 0..0, Sort::default(), &|_| {}).unwrap().rows;
    let text: usize =
        rows.iter().map(|row| Column::ALL.iter().map(|&column| cell(row, column).len()).sum::<usize>()).sum();
    let elapsed = started.elapsed();
    eprintln!("listed and formatted {} entries in {elapsed:?} ({text} cell bytes)", rows.len());
    assert_eq!(rows.len(), 10_000);
    // The assertion is for release builds: a debug build's unoptimised formatting is not what the budget measures.
    if !cfg!(debug_assertions) {
        assert!(elapsed < Duration::from_millis(200), "listing took {elapsed:?}");
    }
}

#[test]
fn a_count_is_kept_until_the_folder_changes_and_a_file_has_none() {
    let dir = TempDir::new().unwrap();
    let gringotts = dir.path().join("Gringotts");
    fs::create_dir(&gringotts).unwrap();
    fs::write(gringotts.join("galleon.txt"), "").unwrap();
    fs::write(gringotts.join("key.txt"), "").unwrap();
    fs::write(dir.path().join("vault.txt"), "").unwrap();
    let paths = [gringotts.clone(), dir.path().join("vault.txt"), dir.path().join("missing")];
    let settings = Settings::default();
    assert_eq!(count_folders(&paths, &settings, false), [Some(2), None, None]);
    // A new entry moves the folder's modification time, so the count is read again. The pause keeps a coarse clock from
    // giving the folder the time it had.
    std::thread::sleep(Duration::from_millis(20));
    fs::write(gringotts.join("sword.txt"), "").unwrap();
    assert_eq!(count_folders(&paths[..1], &settings, false), [Some(3)]);
}

#[test]
fn a_database_is_found_by_its_first_bytes_whatever_its_name() {
    let dir = vault();
    for name in ["library", "library.png"] {
        let path = dir.path().join(name);
        crate::services::database::tests::create(&path, "CREATE TABLE spells(x)");
        let opened = |result| matches!(result, Ok(Opened::Database { size }) if size > 0);
        assert!(opened(open(&path, &[], &Settings::default())), "{name}");
        assert!(opened(open_preview(&path, &[], &Settings::default())), "{name}");
        assert!(matches!(open_lossy(&path, &Settings::default()), Ok(Opened::Lossy { .. })), "`t` reads its bytes");
    }
    // An empty or encrypted file has no header to tell it by.
    fs::write(dir.path().join("empty.db"), b"").unwrap();
    fs::write(dir.path().join("cipher.db"), b"\x8a\x00cipher").unwrap();
    assert!(matches!(open(&dir.path().join("empty.db"), &[], &Settings::default()), Ok(Opened::Text { .. })));
    assert!(matches!(open(&dir.path().join("cipher.db"), &[], &Settings::default()), Ok(Opened::Binary { .. })));
}
