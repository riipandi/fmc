//! The SQL page through the model and the key path: nothing runs unasked, `Esc` leaves the editor and then the page,
//! and what stops a query.

use fmc::lines::Lines;

use super::*;

/// A query that never gives a row and never ends.
const ENDLESS: &str = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n) SELECT * FROM n WHERE i<0";

impl Browsing {
    /// The database with the reader focused and its SQL page open.
    fn sql(&self) {
        self.preview();
        self.press(&["tab", "shift+q"]);
        self.await_screen("Ctrl+s runs the query.");
    }

    fn type_text(&self, text: &str) {
        for character in text.chars() {
            match character {
                ' ' => self.app.press("space"),
                '\n' => self.app.press("return"),
                upper if upper.is_uppercase() => self.app.press(&format!("shift+{}", upper.to_ascii_lowercase())),
                other => self.app.press(&other.to_string()),
            };
        }
    }

    fn editor(&self) -> String {
        self.database(|database| database.sql.as_ref().map_or_else(String::new, |sql| sql.lines.text()))
    }

    fn result(&self) -> Option<(u64, Arc<AtomicBool>)> {
        self.database(|database| {
            let grid = database.grid.as_ref().filter(|grid| grid.sql.is_some())?;
            Some((grid.id, grid.stop.0.clone()))
        })
    }
}

#[test]
fn a_query_runs_only_when_asked_and_its_rows_are_read_as_a_tables_are() {
    let b = browsing(100);
    b.sql();
    // Plain keys are text in the editor, the ones that move and quit too.
    b.type_text("select id, title from books\nwhere id <= 3 order by id");
    assert_eq!(b.editor(), "select id, title from books\nwhere id <= 3 order by id");
    assert!(b.result().is_none(), "typing runs nothing");
    b.press(&["ctrl+s"]);
    b.await_screen("Volume 3");
    let screen = b.screen();
    assert!(screen.contains("library.db › SQL") && screen.contains("row 1 of 3"), "{screen}");

    // The first `Esc` leaves the editor: the keys are the grid's.
    b.press(&["escape", "j", "l", "y"]);
    assert!(b.copied("Copied 8 characters."), "{}", b.message());
    b.press(&["shift+y"]);
    assert!(b.copied("Copied the row as JSON."), "{}", b.message());
    b.press(&["return"]);
    b.await_screen("library.db › SQL › 2");
    assert!(b.screen().contains("Volume 2"));
    b.press(&["escape"]);
    assert!(b.screen().contains("row 2 of 3"), "`Esc` on a row goes back to the rows");

    // The second leaves the page, and the text is there the next time without running.
    b.press(&["escape"]);
    assert_eq!(b.table().as_deref(), Some("books"));
    assert!(b.database(|database| database.sql.is_none() && database.grid.is_none()));
    b.press(&["shift+q"]);
    assert_eq!(b.editor(), "select id, title from books\nwhere id <= 3 order by id");
    assert!(b.result().is_none() && !b.screen().contains("Volume 3"), "{}", b.screen());
    b.press(&["escape", "escape"]);
    assert_eq!(b.focus(), Focus::Reader);
    assert!(b.database(|database| database.sql.is_none()));
}

#[test]
fn leaving_the_page_or_running_again_stops_an_endless_query() {
    let b = browsing(100);
    b.sql();
    b.app.paste(ENDLESS);
    assert_eq!(b.editor(), ENDLESS);
    assert!(b.result().is_none(), "a paste runs nothing");
    b.press(&["ctrl+s"]);
    b.await_screen("running…");
    let (first, stop) = b.result().unwrap();
    b.press(&["ctrl+s"]);
    let (second, again) = b.result().unwrap();
    assert!(second != first && stop.load(Ordering::Relaxed) && !again.load(Ordering::Relaxed));
    b.press(&["escape"]);
    assert!(!again.load(Ordering::Relaxed), "leaving the editor does not stop it");
    b.press(&["escape"]);
    assert!(again.load(Ordering::Relaxed), "leaving the page does");

    b.press(&["shift+q", "ctrl+s"]);
    let (_, closed) = b.result().unwrap();
    b.press(&["escape", "q"]);
    assert!(!b.model.borrow().shown.is_some() && closed.load(Ordering::Relaxed), "closing the view does too");
}

#[test]
fn a_refused_statement_says_why_under_the_editor() {
    let b = browsing(100);
    b.sql();
    for (text, reason) in [
        ("DELETE FROM books", "Only a query that reads can run here."),
        ("SELECT 1; SELECT 2", "Run one statement at a time."),
        ("SELECT 1; DROP TABLE books", "Only a query that reads can run here."),
        ("SELEC 1", "syntax error"),
        ("SELECT * FROM owls", "no such table: owls"),
    ] {
        b.database(|database| database.sql.as_mut().unwrap().lines = Lines::new(vec![text.into()]));
        b.press(&["ctrl+s"]);
        b.await_screen(reason);
        assert!(b.database(|database| database.grid.is_some()), "{text} closed the result");
    }
    b.press(&["escape", "f", "escape"]);
    assert!(b.screen().contains("no such table: owls"));
}

#[test]
fn a_changed_or_reopened_database_runs_nothing_and_r_keeps_the_filter() {
    let b = browsing(100);
    b.sql();
    b.app.paste("SELECT title\r\nFROM books\r\nORDER BY id DESC");
    assert_eq!(b.editor(), "SELECT title\nFROM books\nORDER BY id DESC");
    b.press(&["ctrl+s"]);
    b.await_screen("Volume 1200");
    b.press(&["escape", "f", "7", "return"]);
    b.await_screen("Volume 1197");
    let id = b.result().unwrap().0;

    create(&b.library, "INSERT INTO books(id, title) VALUES (9007, 'Volume 9007')");
    b.check();
    b.await_screen("changed");
    assert_eq!(b.result().unwrap().0, id, "a change runs no query");
    assert!(!b.screen().contains("Volume 9007"));

    // Shown again, as a press on the file in the list does: the list alone is read.
    let (path, size) = b.database(|database| (database.path.clone(), database.size));
    super::super::show(&mut b.model.borrow_mut(), &path, size);
    b.screen();
    assert_eq!(b.result().unwrap().0, id, "a reopened database runs no query");
    b.await_screen("Volume 1197");

    b.press(&["r"]);
    b.await_screen("Volume 9007");
    let screen = b.screen();
    assert!(screen.contains("filter 7") && !screen.contains("changed"), "{screen}");

    // The page's header sorts the result, as it sorts a table.
    b.press(&[",", "s"]);
    b.await_screen("title ↑");
    b.press(&["escape"]);
    assert!(b.database(|database| database.sql.is_some()), "`Esc` cleared the filter first");
    b.press(&["backspace"]);
    assert!(b.database(|database| database.sql.is_none()));
}

#[test]
fn a_press_moves_the_keys_between_the_editor_and_the_rows() {
    let b = browsing(100);
    b.sql();
    b.app.paste("SELECT title FROM books ORDER BY id");
    b.press(&["ctrl+s"]);
    b.await_screen("Volume 1");
    let editing = || b.database(|database| database.sql.as_ref().is_some_and(|sql| sql.editing));
    let above = b.database(|database| database.above());
    assert_eq!(above, 4);
    // A row of the grid, under the editor, its rule, and the grid's header.
    click(&mut b.model.borrow_mut(), 8, above + 3, None);
    assert!(!editing() && b.database(|database| database.grid.as_ref().unwrap().cursor) == 1);
    click(&mut b.model.borrow_mut(), 8, above - 1, None);
    assert!(!editing(), "the rule is no part of the editor");
    click(&mut b.model.borrow_mut(), 8, 0, None);
    assert!(editing());
}
