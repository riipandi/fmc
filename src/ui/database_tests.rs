use fmc::reader::database::{Cell, Column, Index};
use fmc::theme::DARK;

use super::*;
use crate::ui::styled::fit_start;

fn measure(text: &str) -> usize {
    text.chars().count()
}

/// A line's pieces written at their cells.
fn text(line: &[Piece]) -> String {
    let mut cells: Vec<char> = Vec::new();
    for piece in line {
        let end = piece.at + piece.text.chars().count();
        cells.resize(cells.len().max(end), ' ');
        for (cell, character) in cells[piece.at..end].iter_mut().zip(piece.text.chars()) {
            *cell = character;
        }
    }
    cells.into_iter().collect::<String>().trim_end().to_string()
}

fn list(width: usize) -> Vec<String> {
    let rows = [
        TableRow { name: "books", kind: Kind::Table, columns: Some(6), rows: "5,000,000" },
        TableRow { name: "spells\u{1b}[31m\nof the house", kind: Kind::Virtual, columns: None, rows: "…" },
    ];
    let view = Overview { selected: Some(0), rows_width: 9, note: None, summary: "2 tables · 892 MB".into(), width };
    overview(&rows, &view, &DARK, &measure).iter().map(|line| text(line)).collect()
}

#[test]
fn the_list_keeps_names_and_counts_and_drops_columns_as_it_narrows() {
    let wide = list(77);
    for word in ["Name", "Kind", "Columns", "Rows"] {
        assert!(wide[0].contains(word), "{wide:?}");
    }
    assert!(wide[2].starts_with("▎ books") && wide[2].ends_with("5,000,000"), "{wide:?}");
    assert!(wide[3].contains("virtual") && wide[3].contains('–') && wide[3].ends_with('…'), "{wide:?}");
    assert_eq!(wide.last().map(String::as_str), Some("  2 tables · 892 MB"));

    let medium = list(40);
    assert!(medium[0].contains("Kind") && !medium[0].contains("Columns"), "{medium:?}");
    let narrow = list(30);
    assert!(!narrow[0].contains("Kind") && narrow[0].ends_with("Rows"), "{narrow:?}");
    assert!(narrow[2].contains("books") && narrow[2].ends_with("5,000,000"), "{narrow:?}");
    assert!(narrow.iter().all(|line| measure(line) <= 30 || line.starts_with('─')), "{narrow:?}");
}

#[test]
fn a_name_from_the_file_cannot_reach_the_terminal() {
    let lines = list(77);
    assert!(lines[3].contains("spells\u{fffd}[31m of the house"), "{lines:?}");
}

#[test]
fn a_schema_wraps_to_the_pane_and_loses_nothing() {
    let column = |name: &str, key| Column {
        name: name.into(),
        declared: "TEXT".into(),
        not_null: true,
        default: Some("'Gryffindor\u{7}'".into()),
        key,
    };
    let shown = Schema {
        columns: vec![column("house", 1)],
        indexes: vec![Index { name: "by_house".into(), unique: false, columns: vec![None] }],
        foreign_keys: Vec::new(),
        sql: Some("CREATE TABLE houses(\n\thouse TEXT NOT NULL,\u{1b}\n  founder TEXT)".into()),
    };
    let lines = schema("houses", Kind::Table, &shown, 24, &measure);
    assert!(lines.iter().all(|line| line.at + measure(&line.text) <= 24), "{lines:?}");
    let all: String = lines.iter().map(|line| line.text.as_str()).collect();
    for word in ["houses · table", "primary key", "not null", "Gryffindor\u{fffd}", "(expression)", "founder TEXT)"] {
        assert!(all.contains(word), "{word}: {all}");
    }
    assert!(!all.contains('\u{1b}') && !all.contains('\t') && !all.contains("Foreign keys"), "{all}");
}

/// A grid of `width` cells over `rows`, the cursor on its first cell, with every column in view from `left`.
fn drawn(width: usize, left: usize, rows: &[(u64, Option<&[Cell]>)]) -> Vec<String> {
    let columns: Vec<String> = ["id", "title", "house", "cover"].map(String::from).to_vec();
    let cells: Vec<Vec<Cell>> = rows.iter().filter_map(|(_, cells)| cells.map(<[Cell]>::to_vec)).collect();
    let widths = fmc::reader::database::widths(&columns, &cells, &wide);
    let page = GridPage {
        columns: &columns,
        widths: &widths,
        numeric: &[Some(true), Some(false), Some(false), None],
        sort: None,
        left,
        rows,
        cursor: (Some(0), left),
        number: 3,
        note: None,
        detail: cells.first().map(|row| ("title", &row[1])),
        summary: "row 1 of 2".into(),
        width,
    };
    grid(&page, &DARK, &wide).iter().map(|line| text(line)).collect()
}

/// A wide character takes two cells.
fn wide(text: &str) -> usize {
    text.chars().map(|c| if ('\u{3000}'..='\u{9fff}').contains(&c) { 2 } else { 1 }).sum()
}

fn value(text: &str) -> Cell {
    Cell::text(text.as_bytes(), None, 1 << 20)
}

#[test]
fn a_grid_shows_null_blob_newlines_wide_text_and_no_escape() {
    let first = [Cell::Integer(1), value("Magical\nTheory\u{1b}[31m"), Cell::Null, Cell::Blob { bytes: 2048 }];
    let second = [Cell::Integer(2), value("魔法史"), value("Ravenclaw"), Cell::Null];
    let lines = drawn(70, 0, &[(0, Some(&first)), (1, Some(&second)), (2, None)]);
    assert!(lines[0].contains('#') && lines[0].contains("title") && lines[0].contains("cover"), "{lines:?}");
    assert!(lines[2].starts_with('▎') && lines[2].contains("Magical↵Theory\u{fffd}[31m"), "{lines:?}");
    assert!(lines[2].contains("NULL") && lines[2].contains("<blob 2.0 KB>"), "{lines:?}");
    assert!(lines[2].contains("│[") && lines[2].contains(']'), "the cell under the cursor is marked: {lines:?}");
    assert!(lines[3].contains("魔法史"), "{lines:?}");
    assert!(lines[4].contains("···"), "a row on its way keeps its place: {lines:?}");
    assert!(lines[6].contains("title") && lines[6].contains("TEXT") && lines[6].contains("19 B"), "{lines:?}");
    assert_eq!(lines[7], "  row 1 of 2");
    assert!(lines.iter().all(|line| !line.contains('\u{1b}')), "{lines:?}");
    // `id` holds numbers, so its name ends where they end.
    let end = |line: &str| line.split('│').nth(1).map(|cell| cell.trim_end().chars().count());
    assert_eq!(end(&lines[0]), end(&lines[3]), "{lines:?}");
    // A value too long for the details line takes the size's room, then the type's.
    let detail = |width| drawn(width, 0, &[(0, Some(&first))])[4].clone();
    assert!(detail(46).contains("TEXT") && detail(46).contains("19 B"), "{}", detail(46));
    assert!(detail(36).contains("TEXT") && !detail(36).contains("19 B"), "{}", detail(36));
    assert!(!detail(30).contains("TEXT") && detail(30).contains("Magical"), "{}", detail(30));
}

#[test]
fn the_grid_scrolls_only_as_far_as_the_cursors_column_needs() {
    let widths = [4, 40, 9, 12];
    assert_eq!(scroll_left(&widths, 0, 0, 3, 38), 0);
    assert_eq!(scroll_left(&widths, 0, 1, 3, 38), 1, "a column wider than the pane fills it alone");
    assert_eq!(scroll_left(&widths, 0, 3, 3, 38), 2);
    assert_eq!(scroll_left(&widths, 3, 0, 3, 38), 0);
    assert_eq!(scroll_left(&widths, 0, 1, 3, 50), 0, "a long column with its start in view stays put");
    let shown = placed(&widths, 1, 3, 38);
    assert_eq!(shown.len(), 1);
    assert!(shown.iter().all(|&(_, at, cells)| at + cells + 3 <= 38), "{shown:?}");
    assert!(placed(&widths, 0, 3, 8).is_empty() || placed(&widths, 0, 3, 8)[0].2 <= 8);
}

#[test]
fn a_row_page_wraps_every_line_of_a_value_and_says_when_it_is_cut() {
    let columns: Vec<String> = ["id", "notes", "house", "cover"].map(String::from).to_vec();
    let cells = [
        Cell::Integer(120),
        Cell::Text { text: "Langdon arrives\n\tat the Louvre".into(), bytes: 3 << 20, cut: true },
        Cell::Null,
        Cell::Blob { bytes: 1 << 20 },
    ];
    let (lines, starts) = row_lines(&columns, &cells, 80, &wide);
    let all: Vec<String> = row_window(&lines, 1, 80, &DARK).iter().map(|line| text(line)).collect();
    assert_eq!(starts.len(), 4);
    assert!(all[starts[1]].starts_with("▎ notes") && all[starts[1]].contains("TEXT"), "{all:?}");
    assert!(all[starts[1] + 1].trim_start().starts_with("at the Louvre"), "{all:?}");
    assert!(all[starts[1] + 2].contains("of 3.0 MB"), "{all:?}");
    assert!(all[starts[2]].contains("NULL") && all[starts[3]].contains("<blob 1.0 MB>"), "{all:?}");
    // A narrow pane puts each value under its name.
    let (lines, starts) = row_lines(&columns, &cells, 24, &wide);
    assert!(lines.iter().all(|line| line.at + wide(&line.text) <= 24), "{lines:?}");
    assert!(lines[starts[0]].text.is_empty() && lines[starts[0] + 1].text == "120", "{lines:?}");
    assert_eq!(starts[3] - starts[2], 1, "a `NULL` has no value line under its type: {lines:?}");
}

#[test]
fn a_row_of_newlines_is_cut_at_a_bound_of_lines_and_says_so() {
    let columns: Vec<String> = (0..60).map(|i| format!("c{i}")).collect();
    let cells: Vec<Cell> = (0..60).map(|_| Cell::text("\n".repeat(1 << 20).as_bytes(), None, 1 << 20)).collect();
    let (lines, starts) = row_lines(&columns, &cells, 100, &measure);
    assert_eq!(starts.len(), 60, "every field is there");
    assert!(lines.len() <= 10_000 + 60 * 2, "{}", lines.len());
    let said = |text: &str| lines.iter().any(|line| line.text == text);
    assert!(said("… shows 1,000 lines of 1.0 MB") && said("… shows the first line of 1.0 MB"));
}

#[test]
fn a_name_of_a_megabyte_is_cut_without_measuring_it_over_and_over() {
    let measured = std::cell::Cell::new(0);
    let counting = |text: &str| {
        measured.set(measured.get() + text.len());
        text.chars().count()
    };
    let name = "n".repeat(1 << 20);
    assert_eq!(fit_start(&name, 10, &counting), format!("{}…", "n".repeat(9)));
    assert!(measured.get() < 10_000, "{}", measured.get());
}

#[test]
fn a_schema_of_very_long_defaults_is_cut_and_says_so() {
    let default = Some("x".repeat(1 << 20));
    let column = Column { name: "scroll".into(), declared: "TEXT".into(), not_null: false, default, key: 0 };
    let held = Schema { columns: vec![column; 4], indexes: Vec::new(), foreign_keys: Vec::new(), sql: None };
    let lines = schema("scrolls", Kind::Table, &held, 100, &measure);
    assert!(lines.len() <= 10_001, "{}", lines.len());
    assert_eq!(lines.last().unwrap().text, "… more than the page holds");
}
