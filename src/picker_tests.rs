use std::path::PathBuf;

use super::*;

fn picker() -> Picker {
    let labels = ["Hogwarts/Hogsmeade", "Hogwarts/Gringotts", "Hogwarts/Azkaban/cells"];
    let items = labels.iter().map(|label| Item { label: label.to_string(), path: PathBuf::from(label) }).collect();
    Picker::new("Bookmarks", items)
}

fn key<'a>(name: &'a str, text: &'a str) -> Key<'a> {
    Key { name, text, ctrl: false, alt: false, shift: false, cmd: false }
}

#[test]
fn every_word_of_the_query_must_appear_in_a_label_ignoring_case() {
    let mut picker = picker();
    assert_eq!(picker.matches(), [0, 1, 2], "an empty query keeps every folder");
    picker.query = Line::with_text("OTTS gring");
    assert_eq!(picker.matches(), [1], "both words, in any order");
    picker.query = Line::with_text("azkaban cell");
    assert_eq!(picker.matches(), [2]);
    picker.query = Line::with_text("nothing");
    assert_eq!(picker.chosen(), None);
}

#[test]
fn typing_narrows_the_list_and_puts_the_selection_on_its_first_match() {
    let mut picker = picker();
    picker.selected = 2;
    assert_eq!(picker.key(key("k", "k")), Outcome::Stay);
    assert_eq!(picker.selected, 0, "a changed query selects its first match");
    assert_eq!(picker.chosen().map(|item| item.label.as_str()), Some("Hogwarts/Azkaban/cells"));
}

#[test]
fn up_and_down_move_the_selection_within_the_matches() {
    let mut picker = picker();
    picker.key(key("down", ""));
    picker.key(key("down", ""));
    picker.key(key("down", ""));
    assert_eq!(picker.selected, 2, "down stops at the last match");
    picker.key(key("up", ""));
    picker.key(key("up", ""));
    picker.key(key("up", ""));
    assert_eq!(picker.selected, 0, "up stops at the first");
}

#[test]
fn enter_chooses_a_match_and_is_ignored_with_none() {
    let mut picker = picker();
    assert_eq!(picker.key(key("return", "\r")), Outcome::Choose);
    picker.query = Line::with_text("no such folder");
    assert_eq!(picker.key(key("return", "\r")), Outcome::Stay);
}

#[test]
fn escape_closes_the_picker() {
    assert_eq!(picker().key(key("escape", "\x1b")), Outcome::Close);
}
