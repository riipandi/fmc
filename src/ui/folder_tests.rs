use fmc::diff::Mark;
use fmc::explorer::folder::{Column, Modified, Row, column_widths};
use fmc::theme::DARK;

use super::*;

fn row(name: &str, mode: u32, size: Option<u64>) -> Row {
    Row {
        name: name.into(),
        kind: "file".into(),
        size,
        modified: Modified { secs: 0, offset: 0 },
        mode,
        owner: "hermione".into(),
        group: "gryffindor".into(),
        items: None,
    }
}

const FOLDER: u32 = 0o040755;
const FILE: u32 = 0o100644;

fn measure(text: &str) -> usize {
    text.chars().count()
}

/// The text of each piece of a line, with its cell.
fn texts(line: &[Piece]) -> Vec<(usize, &str)> {
    line.iter().map(|piece| (piece.at, piece.text.as_str())).collect()
}

fn no_marks(_: &Row) -> Option<Mark> {
    None
}

#[test]
fn the_header_names_the_name_and_each_column_at_its_cell() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let columns = [Column::Size, Column::Owner];
    let widths = column_widths(&columns, &rows);
    let lines = lines(&rows, &columns, &widths, 60, &DARK, &no_marks, &measure);
    // Size is four cells wide ("size") and owner eight ("hermione"), each with a gap before it: 60 - 14 leaves 46 for
    // the name, so size starts at 47 and owner at 52.
    assert_eq!(texts(&lines[0]), [(0, "name"), (47, "size"), (52, "owner")]);
    assert_eq!(lines.len(), 3, "a header and two rows");
}

#[test]
fn a_folder_is_named_with_a_slash_and_a_file_is_not() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = lines(&rows, &[], &[], 40, &DARK, &no_marks, &measure);
    assert_eq!(lines[1][0].text, "Hogsmeade/");
    assert_eq!(lines[2][0].text, "owls.txt");
}

#[test]
fn the_name_takes_the_cells_the_columns_leave_and_is_cut_with_an_ellipsis() {
    let rows = [row("Hermione_Granger_notes.txt", FILE, Some(3))];
    let columns = [Column::Size];
    let widths = column_widths(&columns, &rows);
    // 30 cells: the size column takes four and its gap one, so the name has 25.
    let lines = lines(&rows, &columns, &widths, 30, &DARK, &no_marks, &measure);
    let name = &lines[1][0].text;
    assert_eq!(name.chars().count(), 25, "{name:?}");
    assert!(name.ends_with('…') && name.starts_with("Hermione"), "{name:?}");
    assert_eq!(texts(&lines[1])[1], (26, "3 B"), "the size starts after the name and its gap");
}

#[test]
fn the_git_mark_is_drawn_in_the_git_column_with_its_colour() {
    let rows = [row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(7))];
    let columns = [Column::Git];
    let widths = column_widths(&columns, &rows);
    let mark = |row: &Row| (row.name == "owls.txt").then_some(Mark { letter: "M", color: DARK.modified });
    let lines = lines(&rows, &columns, &widths, 40, &DARK, &mark, &measure);
    let piece = lines[1].last().expect("the marked row has its mark");
    assert_eq!((piece.text.as_str(), piece.bold), ("M", true));
    assert_eq!(lines[2].len(), 1, "an unmarked row draws no git text");
}

#[test]
fn an_empty_folder_says_so_under_the_header() {
    let lines = lines(&[], &[Column::Size], &[6], 40, &DARK, &no_marks, &measure);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1][0].text, "This folder is empty.");
}
