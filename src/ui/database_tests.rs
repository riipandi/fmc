use fmc::reader::database::{Column, Index};
use fmc::theme::DARK;

use super::*;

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
