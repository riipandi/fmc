//! The folder table's filter, its unset range, its paging, and its name copy, through the model and the key path. The
//! table's helpers are in `folder_tests.rs`. Since v0.19.0.

use std::fs;
use std::time::Duration;

use fmc::explorer::folder::{Column, Row};
use fmc::find::Matching;
use fmc::keys::Focus;

use super::tests::{Browsing, browsing};
use super::*;

/// The shown table's filter, as the model keeps it for the folder.
fn filter_of(b: &Browsing) -> Option<String> {
    let m = b.model.borrow();
    let path = m.shown.folder()?.path.clone();
    m.folder_filters.get(&path).cloned()
}

/// The table's cursor line, for the paging check.
fn cursor_line(b: &Browsing) -> usize {
    match &b.model.borrow().shown {
        Shown::Folder(folder) => folder.cursor,
        _ => panic!("no table shows"),
    }
}

/// `f` opens the filter's line; each typed letter narrows the rows by name, and the summary counts what is left.
#[test]
fn f_opens_a_filter_that_narrows_the_rows_and_counts_them() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("f");
    for key in ["o", "w", "l"] {
        b.app.press(key);
    }
    let screen = b.screen();
    assert!(screen.contains("filter owl▏"), "the filter's line shows its text and caret:\n{screen}");
    assert!(screen.contains("owls.txt") && !screen.contains("Honeydukes"), "{screen}");
    assert!(screen.contains("1 file") && screen.contains("filter owl"), "the summary counts the shown rows:\n{screen}");
    assert_eq!(filter_of(&b).as_deref(), Some("owl"));
}

/// Enter closes the filter's line and keeps the filter; the first Esc closes the line and keeps it too, and the second
/// Esc on the table clears it. Since v0.19.0.
#[test]
fn enter_keeps_the_filter_and_esc_clears_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("f");
    for key in ["o", "w", "l"] {
        b.app.press(key);
    }
    b.app.press("return");
    assert!(b.model.borrow().folder_filter.is_none(), "Enter closes the line");
    assert_eq!(filter_of(&b).as_deref(), Some("owl"), "and keeps the filter");
    assert!(!b.screen().contains("Honeydukes"), "the rows stay narrowed");
    b.app.press("escape");
    assert_eq!(filter_of(&b), None, "Esc on the table clears a kept filter");
    assert!(b.screen().contains("Honeydukes"), "every row shows again");
}

/// Esc with the filter's line open closes the line and keeps the filter; the next Esc on the table clears it.
/// Since v0.19.0.
#[test]
fn esc_in_the_open_line_keeps_the_filter_and_a_second_esc_clears_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("f");
    b.app.press("o");
    b.app.press("escape");
    assert!(b.model.borrow().folder_filter.is_none(), "the first Esc closes the line");
    assert_eq!(filter_of(&b).as_deref(), Some("o"), "and keeps the filter");
    b.app.press("escape");
    assert_eq!(filter_of(&b), None, "the second Esc clears it");
}

/// The filter stays through a listing of the same folder, so a file event does not clear it. Since v0.19.0.
#[test]
fn the_filter_survives_a_refresh_of_its_folder() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("f");
    b.app.press("o");
    b.app.press("w");
    b.app.press("return");
    fs::write(b.hogsmeade.join("owls-2.txt"), "").unwrap();
    {
        let mut m = b.model.borrow_mut();
        relist(&mut m);
    }
    let shown = b.app.wait_until(Duration::from_secs(5), || b.screen().contains("owls-2.txt"));
    assert!(shown, "the relisted table shows the new file:\n{}", b.screen());
    assert!(!b.screen().contains("Honeydukes"), "and keeps the filter:\n{}", b.screen());
    assert_eq!(filter_of(&b).as_deref(), Some("ow"));
}

/// A filter that matches nothing says so in place of the rows, and the `..` line stays to go up with. Since v0.19.0.
#[test]
fn a_filter_with_no_match_says_so_and_keeps_the_parent_line() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("f");
    for key in ["z", "z", "z"] {
        b.app.press(key);
    }
    let screen = b.screen();
    assert!(screen.contains("No name matches \"zzz\"."), "{screen}");
    assert!(screen.contains(".."), "the parent line stays:\n{screen}");
}

/// `Alt+v` starts a range that removes its rows from the marks when it ends, where `V` adds them. Since v0.19.0.
#[test]
fn alt_v_removes_its_range_from_the_marks() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    let gringotts = b.hogsmeade.join("Gringotts");
    let honeydukes = b.hogsmeade.join("Honeydukes.md");
    b.model.borrow_mut().browser.add_marks([gringotts.clone(), honeydukes.clone()]);
    b.app.press("alt+v");
    assert!(visual_active(&b.model.borrow()), "Alt+v starts a range");
    b.app.press("escape");
    let m = b.model.borrow();
    assert!(!m.browser.is_marked(&gringotts), "the range's row is unmarked");
    assert!(m.browser.is_marked(&honeydukes), "a row outside the range keeps its mark");
}

/// `Ctrl+f` and `Ctrl+b` page the table down and up. Since v0.19.0.
#[test]
fn ctrl_f_and_ctrl_b_page_the_table() {
    let b = browsing(120, Some(vec![Column::Size]), 30);
    b.select_hogsmeade();
    b.app.press("tab");
    let start = cursor_line(&b);
    b.app.press("ctrl+f");
    let paged = cursor_line(&b);
    assert!(paged > start, "a page down moves the cursor down: {start} to {paged}");
    b.app.press("ctrl+b");
    assert_eq!(cursor_line(&b), start, "a page up moves it back");
}

/// `Y` copies the table's cursor row name when the table has the focus, and the sidebar's selected name otherwise.
/// Since v0.19.0.
#[test]
fn y_names_the_table_row_or_the_sidebar_entry() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    assert_eq!(name_text(&b.model.borrow()).as_deref(), Some("Honeydukes.md"), "the table's cursor row, one down");
    b.app.press("tab");
    assert_eq!(b.model.borrow().focus, Focus::List);
    assert_eq!(name_text(&b.model.borrow()).as_deref(), Some("Hogsmeade"), "the sidebar's selected entry");
}

/// The filter keeps every matching row: the finder's list cap does not apply to the table. Since v0.19.0.
#[test]
fn the_filter_keeps_every_matching_row_past_the_finder_cap() {
    let rows: Vec<Row> = (0..250).map(|n| row(&format!("scroll-{n:03}.txt"))).collect();
    let mut cache = None;
    assert_eq!(filtered(&rows, &mut cache, "scroll", Matching::Substring).len(), 250);
    assert_eq!(filtered(&rows, &mut cache, "  ", Matching::Substring).len(), 250, "a blank filter keeps every row");
    assert_eq!(filtered(&rows, &mut cache, "scroll-1", Matching::Substring).len(), 100);
    let fresh = filtered(&rows, &mut None, "scroll-1", Matching::Substring);
    assert_eq!(
        filtered(&rows, &mut cache, "scroll-1", Matching::Substring),
        fresh,
        "a kept index answers as a new one"
    );
}

/// A row for the matching test: a file with the name, and no other detail. Since v0.19.0.
fn row(name: &str) -> Row {
    Row {
        name: name.into(),
        kind: "txt".into(),
        size: Some(0),
        modified: fmc::explorer::folder::Modified { secs: 0, offset: 0 },
        created: None,
        mode: 0o100644,
        owner: String::new(),
        group: String::new(),
        items: None,
    }
}

/// A folder change keeps the old rows until its listing answers, and once the listing is slow the summary reads the
/// entries of the folder being listed, not the old folder's count.
#[test]
fn a_slow_folder_change_reads_the_new_folder_and_keeps_the_old_rows_until_then() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    let gringotts = b.hogsmeade.join("Gringotts");
    let generation = {
        let mut m = b.model.borrow_mut();
        m.folder_generation += 1;
        let generation = m.folder_generation;
        m.folder_load = Some(Load { path: gringotts.clone(), generation, count: 0, slow: false });
        generation
    };
    let screen = b.screen();
    assert!(screen.contains("Honeydukes.md"), "the old rows stay until the listing answers:\n{screen}");
    assert!(!screen.contains("reading…"), "a listing that is not slow yet says nothing:\n{screen}");
    {
        let mut m = b.model.borrow_mut();
        progress(&mut m, &gringotts, generation, 42);
        slow(&mut m, &gringotts, generation);
    }
    let screen = b.screen();
    assert!(screen.contains("reading… 42 entries"), "the summary reads the folder being listed:\n{screen}");
    assert!(
        matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.path == b.hogsmeade),
        "the table still shows the old folder until the listing answers"
    );
}
