//! The Settings page on a 40-column frame: a help line that is too long for one row wraps at a space, and a number row
//! shows its unit.

use std::ops::Range;

use fmc::settings::{Row, Settings};
use fmc::theme::DARK;
use opentui::testing::{Capture, TestApp};

use super::*;

/// The text of row `y` of a frame, without its trailing blanks.
fn text(capture: &Capture, y: u32) -> String {
    (0..capture.width)
        .filter_map(|x| capture.cell(x, y))
        .map(|cell| cell.symbol.to_string())
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// The page drawn in a 40 by 30 frame, with `selected` as the row the help names, and every line of the list shown.
fn frame(selected: Row) -> Vec<String> {
    let app = TestApp::new(40, 30);
    let view = SettingsView::new(app.app());
    app.app().root().add(&view.root);
    let index = Row::ALL.iter().position(|row| *row == selected).unwrap_or_default();
    let window: Range<usize> = 0..lines().len();
    view.paint(&Settings::default(), index, window, &DARK);
    let capture = app.render();
    (0..capture.height).map(|y| text(&capture, y)).collect()
}

/// The row of the frame that holds `label`, from the list.
fn row_of<'a>(rows: &'a [String], label: &str) -> &'a str {
    rows.iter().find(|row| row.contains(label)).map_or("", String::as_str)
}

#[test]
fn a_help_line_too_long_for_one_row_wraps_at_a_space_at_40_columns() {
    let rows = frame(Row::AutoPreview);
    let first = rows.iter().position(|row| row.contains("Reader shows the file the list")).unwrap_or_default();
    assert_eq!(rows[first].trim(), "Reader shows the file the list", "{rows:?}");
    assert_eq!(rows[first + 1].trim(), "selects.", "{rows:?}");
}

#[test]
fn the_number_rows_show_their_unit_on_the_page() {
    let rows = frame(Row::AutoPreview);
    assert!(row_of(&rows, "Poll interval").ends_with("2 s"), "{rows:?}");
    assert!(row_of(&rows, "Tab width").ends_with("4 spaces"), "{rows:?}");
    assert!(row_of(&rows, "Max text size").ends_with("1 MiB"), "{rows:?}");
    assert!(row_of(&rows, "List jump").ends_with("2 rows"), "{rows:?}");
    assert!(row_of(&rows, "Context lines").ends_with("3 lines"), "{rows:?}");
}
