use std::path::PathBuf;

use fmc::bulk::{Change, Editor, Purpose};
use fmc::theme::DARK;

use super::*;

fn measure(text: &str) -> usize {
    text.chars().count()
}

fn editor(purpose: Purpose, names: &[&str]) -> Editor {
    let paths = names.iter().map(|name| PathBuf::from("/hogwarts/hogsmeade").join(name)).collect();
    let lines = names.iter().map(|name| name.to_string()).collect();
    Editor::new(purpose, PathBuf::from("/hogwarts/hogsmeade"), paths, lines)
}

/// Every piece's text in a row, in order.
fn texts(row: &[Piece]) -> Vec<&str> {
    row.iter().map(|piece| piece.text.as_str()).collect()
}

#[test]
fn the_box_is_centred_at_its_width_limit_and_as_tall_as_its_lines() {
    let frame = frame((100, 40), &editor(Purpose::Rename, &["owls.txt", "key.txt", "vault.txt"]));
    assert_eq!(frame, Rect { x: 14, y: 16, width: MAX_WIDTH, height: 7 }, "three lines, four rows of chrome");
}

#[test]
fn the_box_shrinks_to_a_narrow_screen_and_keeps_its_minimum_height() {
    let frame = frame((40, 10), &editor(Purpose::Create, &[]));
    assert_eq!((frame.width, frame.height), (36, 6));
    assert_eq!(frame.x, 2);
}

#[test]
fn the_title_names_the_entries_a_rename_covers() {
    let rows = paint(&editor(Purpose::Rename, &["owls.txt", "key.txt"]), 50, 8, &DARK, &measure);
    let top = texts(&rows[0])[0];
    assert!(top.starts_with("╭ Rename 2 entries ") && top.ends_with('╮'), "{top:?}");
    let one = paint(&editor(Purpose::Rename, &["owls.txt"]), 50, 8, &DARK, &measure);
    assert!(texts(&one[0])[0].contains("Rename 1 entry "));
    let create = paint(&editor(Purpose::Create, &[]), 50, 8, &DARK, &measure);
    assert!(texts(&create[0])[0].contains("New entries"));
}

#[test]
fn the_lines_are_numbered_and_the_caret_sits_where_the_typing_is() {
    let mut editor = editor(Purpose::Create, &["Harry", "Potter"]);
    editor.lines.home();
    editor.lines.right();
    editor.lines.right();
    editor.lines.right();
    let rows = paint(&editor, 50, 8, &DARK, &measure);
    let first = texts(&rows[1]);
    assert!(first.contains(&"1") && first.contains(&"Harry"), "{first:?}");
    let caret = texts(&rows[2]);
    assert!(caret.contains(&"2") && caret.contains(&"Pot▏ter"), "the caret after Pot: {caret:?}");
}

#[test]
fn a_rename_review_lists_each_changed_name_as_old_to_new() {
    let mut editor = editor(Purpose::Rename, &["owls.txt", "key.txt"]);
    editor.review = Some(vec![Change { path: PathBuf::from("/hogwarts/hogsmeade/key.txt"), to: "keys.txt".into() }]);
    let rows = paint(&editor, 50, 8, &DARK, &measure);
    assert!(texts(&rows[1]).contains(&"key.txt → keys.txt"), "{:?}", texts(&rows[1]));
    let hint = texts(&rows[5]);
    assert!(hint.iter().any(|text| text.contains("Enter renames 1 entry · Esc goes back")), "{hint:?}");
}

#[test]
fn a_review_longer_than_the_box_counts_the_rest() {
    let mut editor = editor(Purpose::Rename, &["a.txt", "b.txt", "c.txt", "d.txt"]);
    editor.review = Some(
        ["a", "b", "c", "d"]
            .iter()
            .map(|name| Change { path: PathBuf::from(format!("/hogwarts/{name}.txt")), to: format!("{name}2.txt") })
            .collect(),
    );
    let rows = paint(&editor, 50, 6, &DARK, &measure);
    assert!(texts(&rows[1]).contains(&"a.txt → a2.txt"));
    assert!(texts(&rows[2]).contains(&"… and 3 more"), "{:?}", texts(&rows[2]));
}

#[test]
fn a_notice_takes_the_hint_row_in_the_error_colour() {
    let mut editor = editor(Purpose::Rename, &["a.txt", "b.txt"]);
    editor.notice = Some("Lines 1 and 2 both name \"a\".".into());
    let rows = paint(&editor, 60, 6, &DARK, &measure);
    let hint = &rows[3];
    let notice = hint.iter().find(|piece| piece.text.starts_with("Lines 1")).expect("the notice shows");
    assert_eq!(notice.fg, DARK.error);
}
