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
    b.await_screen("running… leaving stops it.");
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
    // A failed query has no rows: no row keys in the footer, and `f` opens no filter.
    b.press(&["escape"]);
    let screen = b.screen();
    assert!(screen.contains("Q edit") && !screen.contains("Enter row") && !screen.contains("h l column"), "{screen}");
    b.press(&["f", "y"]);
    assert!(b.database(|database| database.filter_line.is_none()));
    assert_eq!(b.message(), "Nothing to copy.");
    let edit = Choice::Press(Action::OpenQuery);
    assert_eq!(menu(&b), [edit, Choice::Press(Action::Reload)]);
}

/// The rows of the context menu of the page that shows, which it then closes. None of them has a rule above it first.
fn menu(b: &Browsing) -> Vec<Choice> {
    b.press(&["space"]);
    let found = match &b.model.borrow().overlay {
        Some(fmc::overlay::Overlay::Menu(menu)) => {
            assert!(!menu.items()[0].rule, "a rule above the first row");
            menu.items().len()
        }
        _ => 0,
    };
    let choices = match &b.model.borrow().overlay_task {
        Some(crate::app::write::Task::Database(choices)) => choices.clone(),
        _ => Vec::new(),
    };
    assert_eq!(choices.len(), found);
    b.press(&["escape"]);
    choices
}

#[test]
fn an_edit_takes_the_error_of_the_old_text_away() {
    let b = browsing(100);
    b.sql();
    assert!(b.screen().contains("Esc done"), "there are no results to go to");
    b.type_text("selec");
    b.press(&["ctrl+s"]);
    b.await_screen("syntax error");
    b.press(&["left"]);
    assert!(b.screen().contains("syntax error"), "a move of the caret edits nothing");
    b.press(&["t"]);
    let screen = b.screen();
    assert!(!screen.contains("syntax error") && screen.contains("Ctrl+s runs the query."), "{screen}");
    // Typed while the first run is still read: its error does not land under the new text.
    b.press(&["ctrl+s", "x"]);
    b.await_screen("Ctrl+s runs the query.");

    b.database(|database| database.sql.as_mut().unwrap().lines = Lines::new(vec!["SELECT 1".into()]));
    b.press(&["ctrl+s"]);
    b.await_screen("row 1 of 1");
    assert!(b.screen().contains("Esc results"));
}

#[test]
fn a_right_press_on_the_editor_opens_a_menu_with_no_rule_first() {
    let b = browsing(100);
    b.sql();
    click(&mut b.model.borrow_mut(), 8, 0, Some((40, 4)));
    let Some(fmc::overlay::Overlay::Menu(menu)) = &b.model.borrow().overlay else { panic!("a menu opens") };
    assert!(menu.items().len() == 1 && !menu.items()[0].rule);
}

#[test]
fn the_results_bar_starts_under_the_editor() {
    let b = browsing(100);
    b.sql();
    b.app.paste("SELECT title FROM books");
    b.press(&["ctrl+s"]);
    b.await_screen("Volume 1");
    b.screen();
    let thumb = |line: &str| line.contains(['▐', '▝', '▗']);
    let screen = b.screen();
    let rows: Vec<&str> = screen.lines().collect();
    let rule = 2 + b.database(|database| database.above());
    assert!(!rows[..rule].iter().any(|line| thumb(line)), "{screen}");
    assert!(rows[rule..].iter().any(|line| thumb(line)), "{screen}");
    // The next page's bar starts at the top of the pane again.
    b.press(&["escape", "escape", "return"]);
    b.await_screen("Volume 1");
    b.screen();
    assert!(b.screen().lines().take(rule).any(thumb), "{}", b.screen());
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

#[test]
fn the_result_has_no_row_cursor_while_the_query_is_edited() {
    let b = browsing(100);
    b.sql();
    b.app.paste("SELECT title FROM books ORDER BY id");
    b.press(&["ctrl+s"]);
    b.await_screen("Volume 1");
    // The bracketed cell, and the accent bar before the row's number.
    let marked = |screen: &str| screen.contains("│[") || screen.contains("││▎");
    assert!(!marked(&b.screen()), "{}", b.screen());
    b.press(&["escape"]);
    assert!(b.screen().contains("│[") && b.screen().contains("││▎"), "{}", b.screen());
    b.press(&["shift+q"]);
    assert!(!marked(&b.screen()), "the editor took the keys back:\n{}", b.screen());
    // The tree takes the keys from the editor.
    b.press(&["tab"]);
    assert!(marked(&b.screen()), "{}", b.screen());
}
