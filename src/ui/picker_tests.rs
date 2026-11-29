use std::path::PathBuf;

use fmc::line_edit::Line;
use fmc::picker::{Item, Picker};
use fmc::theme::DARK;

use super::*;

fn measure(text: &str) -> usize {
    text.chars().count()
}

fn picker(query: &str) -> Picker {
    let labels = ["Hogwarts/Hogsmeade", "Hogwarts/Gringotts", "Hogwarts/Azkaban"];
    let items = labels.iter().map(|label| Item { label: label.to_string(), path: PathBuf::from(label) }).collect();
    let mut picker = Picker::new("Bookmarks", items);
    picker.query = Line::with_text(query);
    picker
}

/// The text of every piece in a row.
fn texts(row: &[Piece]) -> Vec<&str> {
    row.iter().map(|piece| piece.text.as_str()).collect()
}

#[test]
fn the_box_is_as_tall_as_the_folders_it_lists_and_centred() {
    let frame = frame((100, 40), &picker(""));
    assert_eq!(frame, Rect { x: 20, y: 16, width: MAX_WIDTH, height: 7 }, "three folders, four rows of chrome");
}

#[test]
fn the_query_shows_its_caret_and_the_selection_takes_the_bar() {
    let picker = picker("gring");
    let rows = paint(&picker, 50, 7, &DARK, &measure);
    assert_eq!(rows.len(), 7);
    assert!(texts(&rows[1]).contains(&"› gring▏"), "{:?}", texts(&rows[1]));
    assert!(texts(&rows[2]).contains(&"Hogwarts/Gringotts"), "{:?}", texts(&rows[2]));
    assert!(rows[2].iter().any(|piece| piece.text == "▎" && piece.fg == DARK.accent));
}

#[test]
fn an_empty_match_says_so_and_the_hint_names_the_keys() {
    let picker = picker("nothing");
    let rows = paint(&picker, 50, 6, &DARK, &measure);
    assert!(texts(&rows[2]).contains(&"No folder matches the query."), "{:?}", texts(&rows[2]));
    assert!(texts(&rows[rows.len() - 2]).contains(&"Enter shows the folder · Esc closes"));
}
