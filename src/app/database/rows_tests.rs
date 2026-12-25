//! The row under the cursor under a filter and a sort: what `Enter`, `y`, and `Y` read, and what a press selects.

use fmc::reader::database::{Block, Cell};

use super::super::actions::anchor;
use super::super::grid::Grid;
use super::*;
use crate::services::database::Answer;

/// A view of three seats, each scroll long enough for the grid to cut it, so it is read again for the row page and a
/// copy. Harry's is past what a copy takes, so a copy that reads his row in another's place says so.
const SEATS: &str = "CREATE VIEW seats AS
    SELECT 1 AS n, 'Harry' AS name, replace(hex(zeroblob(1000000)), '0', 'h') AS scroll
    UNION ALL SELECT 2, 'Ron', replace(hex(zeroblob(1500)), '0', 'r')
    UNION ALL SELECT 3, 'Hermione', replace(hex(zeroblob(1000)), '0', 'e');";

#[test]
fn a_filtered_or_sorted_view_opens_and_copies_the_row_under_the_cursor() {
    let b = opened(100, SEATS, 3);
    b.await_screen("Harry");
    b.press(&[",", "shift+s"]);
    b.await_screen("n ↓");
    b.await_screen("row 1 of 3");
    b.press(&["return"]);
    b.await_screen("seats › 1");
    b.await_screen("Hermione");
    assert!(!b.screen().contains("Harry"), "{}", b.screen());

    b.press(&["backspace", ",", "n", "f", "R", "o", "n", "return"]);
    b.await_screen("row 1 of 1");
    // Both are read whole on a worker first.
    let copies = |key: &str, notice: &str| {
        b.model.borrow_mut().message = None;
        b.press(&[key]);
        assert!(b.app.wait_until(Duration::from_secs(5), || b.copied(notice)), "{key}: {}", b.message());
    };
    b.press(&["l", "l"]);
    copies("y", "Copied 3,000 characters.");
    copies("shift+y", "Copied the row as JSON.");
    // The page opens at the column the cursor is on: Ron's scroll, all `r`.
    b.press(&["return"]);
    b.await_screen("rrrrrrrr");
    assert!(!b.screen().contains("hhhh"), "{}", b.screen());
}

#[test]
fn with_no_row_under_the_cursor_nothing_opens_or_copies() {
    // A table paged by rowid, a view, and a view with no rows.
    let views = "CREATE VIEW every AS SELECT * FROM books; CREATE VIEW nobody AS SELECT * FROM books WHERE 0;";
    for (down, filter) in [(0, true), (2, true), (3, false)] {
        let b = opened(100, views, down);
        if filter {
            b.await_screen("row 1 of");
            b.press(&["f", "z", "z", "return"]);
        }
        b.await_screen("No row");
        for key in ["y", "shift+y"] {
            b.model.borrow_mut().message = None;
            b.press(&[key]);
            assert!(b.app.wait_until(Duration::from_secs(5), || !b.message().is_empty()), "{down} {key}");
            assert_eq!(b.message(), "Nothing to copy.", "{down} {key}");
        }
        b.press(&["return"]);
        assert!(b.grid(|grid| grid.row.is_none()), "{down}: {}", b.screen());
    }
}

#[test]
fn a_press_in_a_filtered_list_takes_the_table_that_shows_there() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "f", "o", "v", "e", "r", "return"]);
    assert_eq!(b.table().as_deref(), Some("overdue"));
    // The list has a header and a rule over its one row.
    assert_eq!(anchor(&b.model.borrow()).1, crate::ui::tree::LIST_TOP + 2);
    super::super::click(&mut b.model.borrow_mut(), 5, 2, None);
    assert_eq!(b.table().as_deref(), Some("overdue"));
}

#[test]
fn a_failed_sort_keeps_its_reason_when_the_database_is_read_again() {
    let b = opened(100, "", 0);
    b.await_screen("row 1 of 1,200");
    let lock = rusqlite::Connection::open(&b.library).unwrap();
    lock.execute_batch("BEGIN EXCLUSIVE; UPDATE books SET house='x' WHERE id=5;").unwrap();
    b.press(&["l", ",", "s"]);
    b.await_screen("locked");
    lock.execute_batch("COMMIT").unwrap();
    b.check();
    b.await_screen("changed");
    assert!(b.screen().contains("locked") && !b.screen().contains("No row"), "{}", b.screen());
}

#[test]
fn a_copy_that_answers_late_or_was_stopped_says_nothing() {
    let b = opened(100, "", 0);
    b.await_screen("row 1 of 1,200");
    let answer = |number: u64, result: Result<&str, &str>| {
        let mut model = b.model.borrow_mut();
        model.message = None;
        let generation = model.shown.database().unwrap().serial;
        let result = result.map(|text| (text.to_string(), "Copied it.".to_string())).map_err(str::to_string);
        super::super::answer(&mut model, &b.library, generation, &Answer::Copy { number, result });
        model.database_copy.take()
    };
    b.press(&["y", "y"]);
    let newest = b.model.borrow().copies;
    assert_eq!(answer(newest - 1, Ok("old")), None, "a later copy was asked for");
    assert_eq!(answer(newest, Err("interrupted")), None, "leaving the page stopped it");
    assert!(answer(newest, Ok("new")).is_some());
}

#[test]
fn a_list_that_starts_over_or_is_refused_keeps_no_row_of_the_first() {
    let mut grid = Grid::new("books".into(), true, 1, None, (0, 0));
    grid.query.filter = "Potions".into();
    assert!(grid.start_list());
    let block = |rowids: &[i64]| Block {
        columns: vec!["id".into()],
        rows: rowids.iter().map(|&id| vec![Cell::Integer(id)]).collect(),
        rowids: rowids.to_vec(),
    };
    let ask = |grid: &mut Grid| grid.next_read().expect("a block to read").0;
    grid.listed(0, &[1, 2], None);
    let read = ask(&mut grid);
    grid.accept(read, Ok((block(&[1, 2]), false)));
    assert_eq!(grid.cell(), Some(&Cell::Integer(1)));

    // The list runs again: what the first one read goes, a block still on its way for it included.
    grid.listed(2, &[3], None);
    let late = ask(&mut grid);
    grid.listed(0, &[7, 8], None);
    assert_eq!(grid.cell(), None);
    grid.accept(late, Ok((block(&[1, 2, 3]), false)));
    assert_eq!(grid.cell(), None);

    let read = ask(&mut grid);
    grid.accept(read, Ok((block(&[7, 8]), false)));
    assert_eq!(grid.cell(), Some(&Cell::Integer(7)));
    grid.listed(0, &[], Some(&Err("database is locked".into())));
    assert_eq!(grid.cell(), None);
}
