//! The database view through the model and the key path: the list of tables with its lazy counts, the schema page, and
//! the ways back.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use fmc::keys::Focus;
use fmc::reader::database::{At, Block, Cell};
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use super::grid::Fetch;
use super::{Choice, Count, choose, click, grid, name_text};
use crate::app::reader::Shown;
use crate::services::database::PageRead;
use crate::services::database::tests::{Inserter, create};

const LIBRARY: &str = "CREATE TABLE books(id INTEGER PRIMARY KEY, title TEXT NOT NULL, house TEXT DEFAULT 'none');
    CREATE UNIQUE INDEX books_title ON books(title);
    CREATE TABLE loans(id INTEGER PRIMARY KEY, book INTEGER REFERENCES books(id));
    CREATE VIEW overdue AS SELECT * FROM loans;
    WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<1200)
    INSERT INTO books(id, title) SELECT i, 'Volume ' || i FROM n;";

struct Browsing {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
    library: PathBuf,
    _dir: TempDir,
}

/// `library.db` above `notes.txt`, browsed on a screen `columns` wide with its worker events wired. The selection starts
/// on `notes.txt`, so `k` selects the database.
fn browsing(columns: u16) -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let library = root.join("library.db");
    create(&library, LIBRARY);
    fs::write(root.join("notes.txt"), "Langdon\n").unwrap();
    let app = TestApp::new(columns, 24);
    let model = Rc::new(RefCell::new(new_model(app.app(), root.clone(), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    wire_mouse(&model, &ui);
    capture::wire(app.app(), &model, &ui);
    {
        let (model, ui) = (model.clone(), ui.clone());
        app.app().on_message(move |cx, event: &Event| {
            tree::apply(&mut model.borrow_mut(), &ui.borrow(), event);
            database::deliver(cx.app(), &mut model.borrow_mut());
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
            poll::schedule(cx.app(), &model, &ui);
        });
    }
    let entries = crate::services::fs::list(&root, &[], &Default::default()).unwrap();
    {
        let mut m = model.borrow_mut();
        m.browser.listed(&root, entries);
        m.browser.select(&root.join("notes.txt"));
    }
    let browsing = Browsing { app, model, ui, library, _dir: dir };
    browsing.screen();
    browsing
}

impl Browsing {
    fn screen(&self) -> String {
        paint(self.app.app(), &mut self.model.borrow_mut(), &mut self.ui.borrow_mut());
        let capture = self.app.render();
        (0..capture.height).map(|y| capture.row(y)).collect::<Vec<_>>().join("\n")
    }

    fn await_screen(&self, text: &str) {
        let shown = self.app.wait_until(Duration::from_secs(10), || self.screen().contains(text));
        assert!(shown, "the screen lacks {text:?}:\n{}", self.screen());
    }

    fn press(&self, keys: &[&str]) {
        for key in keys {
            self.app.press(key);
        }
    }

    /// Moves up to the database, which previews it after the debounce, and waits for its list.
    fn preview(&self) {
        self.press(&["k"]);
        self.app.advance(Duration::from_millis(150));
        self.await_screen("overdue");
    }

    fn focus(&self) -> Focus {
        self.model.borrow().focus
    }

    fn table(&self) -> Option<String> {
        self.model.borrow().shown.database().and_then(|database| database.table().map(str::to_owned))
    }

    /// The running counts' stop flag.
    fn counting(&self) -> Option<Arc<AtomicBool>> {
        self.model.borrow().shown.database().and_then(|database| database.counting.as_ref().map(|stop| stop.0.clone()))
    }

    fn counts(&self) -> Vec<Count> {
        let model = self.model.borrow();
        model.shown.database().map_or_else(Vec::new, |database| database.tables.iter().map(|(_, c)| *c).collect())
    }
}

#[test]
fn a_preview_lists_the_tables_and_counts_nothing() {
    let b = browsing(100);
    b.preview();
    assert_eq!(b.focus(), Focus::List);
    assert!(b.counting().is_none(), "no count job was sent");
    assert_eq!(b.counts(), [Count::NotAsked, Count::NotAsked, Count::Unknown]);
    let screen = b.screen();
    assert!(screen.contains("books") && screen.contains("loans") && screen.contains("SQLite"), "{screen}");
    assert!(screen.contains("3 tables and views"), "{screen}");
    assert!(!screen.contains("1,200"), "{screen}");
}

#[test]
fn the_reader_counts_the_tables_and_leaving_it_cancels() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab"]);
    let flag = b.counting().expect("the reader's focus starts the counts");
    b.await_screen("1,200");
    assert!(b.app.wait_until(Duration::from_secs(5), || b.counts()[1] == Count::Known(0)), "{:?}", b.counts());
    assert_eq!(b.counts()[2], Count::Unknown, "a view is never counted");
    assert!(!flag.load(Ordering::Relaxed));
    b.press(&["tab"]);
    b.screen();
    assert!(flag.load(Ordering::Relaxed), "leaving the reader stops the counts");
    assert!(b.counting().is_none());

    b.press(&["tab"]);
    b.press(&["r"]);
    assert!(b.app.wait_until(Duration::from_secs(5), || b.counting().is_some()), "a reload counts again");
    let flag = b.counting().unwrap();
    b.press(&["q"]);
    assert!(!b.model.borrow().shown.is_some() && flag.load(Ordering::Relaxed), "closing the view stops them");
}

#[test]
fn m_shows_the_schema_and_backspace_goes_up_one_page() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "m"]);
    b.await_screen("CREATE TABLE books");
    let screen = b.screen();
    for text in ["library.db › books › schema", "id", "primary key", "not null", "default 'none'", "unique (title)"]
    {
        assert!(screen.contains(text), "the schema lacks {text:?}:\n{screen}");
    }
    b.press(&["backspace"]);
    assert!(!b.screen().contains("CREATE TABLE"));
    assert_eq!(b.focus(), Focus::Reader);
    b.press(&["j", "m"]);
    b.await_screen("book → books.id");
    b.press(&["m"]);
    assert_eq!(b.table().as_deref(), Some("loans"), "`m` again returns to the same table");
    b.press(&["backspace"]);
    assert_eq!(b.focus(), Focus::List, "from the list of tables, back to the file list");
    assert!(b.model.borrow().shown.database().is_some());
}

#[test]
fn the_cursor_is_kept_by_name_across_a_reload_and_a_close() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "j"]);
    create(&b.library, "CREATE TABLE archive(x)");
    b.press(&["r"]);
    b.await_screen("archive");
    assert_eq!(b.table().as_deref(), Some("loans"));
    b.press(&["q"]);
    assert!(!b.model.borrow().shown.is_some());
    b.press(&["return"]);
    b.await_screen("archive");
    assert_eq!((b.focus(), b.table().as_deref()), (Focus::Reader, Some("loans")));
}

#[test]
fn y_copies_the_tables_name_and_x_shows_the_bytes() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "y"]);
    assert_eq!(name_text(&b.model.borrow()).as_deref(), Some("books"));
    // A headless run may have no clipboard, so either notice stands.
    let message = b.model.borrow().message.clone().map(|message| message.text).unwrap_or_default();
    assert!(message == "Copied 5 characters." || message == crate::app::scroll::COPY_FAILED, "{message}");
    b.press(&["shift+x"]);
    assert!(matches!(&b.model.borrow().shown, Shown::Hex(hex) if hex.path == b.library));
}

#[test]
fn a_damaged_database_says_why_and_r_reads_it_again() {
    let b = browsing(100);
    fs::write(&b.library, [b"SQLite format 3\0".as_slice(), &[0xff; 4096]].concat()).unwrap();
    b.press(&["k", "return"]);
    b.await_screen("file is not a database");
    fs::remove_file(&b.library).unwrap();
    create(&b.library, LIBRARY);
    b.press(&["r"]);
    b.await_screen("overdue");
}

#[test]
fn a_compact_terminal_goes_back_a_page_at_a_time() {
    let b = browsing(40);
    b.press(&["k", "return"]);
    b.await_screen("overdue");
    assert_eq!(b.focus(), Focus::Reader);
    assert!(b.screen().contains("Schema"), "the bottom bar offers the schema:\n{}", b.screen());
    b.press(&["m"]);
    b.await_screen("CREATE TABLE");
    assert!(b.screen().contains("library.db › books › schema") && b.screen().contains("Tables"), "{}", b.screen());
    b.press(&["q"]);
    assert!(!b.screen().contains("CREATE TABLE") && b.focus() == Focus::Reader, "back to the tables");
    b.press(&["q"]);
    b.screen();
    assert_eq!(b.focus(), Focus::List);
}

#[test]
fn a_dropped_tables_schema_page_closes_on_a_reload() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "j", "m"]);
    b.await_screen("CREATE TABLE loans");
    create(&b.library, "DROP VIEW overdue; DROP TABLE loans;");
    b.press(&["r"]);
    b.await_screen("1 table ·");
    assert!(!b.screen().contains("CREATE TABLE loans"), "{}", b.screen());
    assert_eq!(b.table().as_deref(), Some("books"));
}

/// Previews the database, moves into it, and opens the table `down` rows below the first.
fn opened(columns: u16, more: &str, down: usize) -> Browsing {
    let b = browsing(columns);
    if !more.is_empty() {
        create(&b.library, more);
    }
    b.preview();
    b.press(&["tab"]);
    for _ in 0..down {
        b.press(&["j"]);
    }
    b.press(&["return"]);
    b
}

impl Browsing {
    fn message(&self) -> String {
        self.model.borrow().message.clone().map(|message| message.text).unwrap_or_default()
    }

    /// A headless run may have no clipboard, so either notice stands.
    fn copied(&self, notice: &str) -> bool {
        let message = self.message();
        message == notice || message == crate::app::scroll::COPY_FAILED
    }
}

#[test]
fn enter_opens_the_rows_and_one_row_and_backspace_keeps_the_place() {
    let b = opened(100, "", 0);
    b.await_screen("row 1 of 1,200");
    b.press(&["shift+g"]);
    b.await_screen("row 1,200 of 1,200");
    b.await_screen("│[1200]│");
    b.press(&["g"]);
    b.await_screen("row 1 of 1,200");
    b.press(&["6", "0", "0", "shift+g"]);
    b.await_screen("Volume 600");
    b.press(&["l"]);
    b.await_screen("title  TEXT");
    b.press(&["y"]);
    assert!(b.copied("Copied 10 characters."), "{}", b.message());
    b.press(&["shift+y"]);
    assert!(b.app.wait_until(Duration::from_secs(5), || b.copied("Copied the row as JSON.")), "{}", b.message());
    b.press(&["return"]);
    b.await_screen("library.db › books › 600");
    b.await_screen("Volume 600");
    b.press(&["]"]);
    b.await_screen("Volume 601");
    b.press(&["[", "["]);
    b.await_screen("Volume 599");
    b.press(&["backspace"]);
    b.await_screen("row 599 of 1,200");
    b.press(&["backspace"]);
    assert!(b.screen().contains("overdue"), "back to the tables");
    b.press(&["return"]);
    b.await_screen("row 599 of 1,200");
}

#[test]
fn m_shows_the_schema_over_a_table_and_returns_to_it() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    b.press(&["m"]);
    b.await_screen("CREATE TABLE books");
    b.press(&["m"]);
    b.await_screen("row 1 of 1,200");
}

#[test]
fn a_table_with_no_rows_two_hundred_columns_or_no_rowid_opens() {
    let columns: Vec<String> = (1..=200).map(|i| format!("charm_{i}")).collect();
    let more = format!(
        "CREATE TABLE archive(x);
         CREATE TABLE charms({}); INSERT INTO charms(charm_200) VALUES ('Expecto Patronum');
         CREATE TABLE ghosts(rowid TEXT, _rowid_ TEXT, oid TEXT); INSERT INTO ghosts VALUES ('Nick', 'Myrtle', 'Peeves');",
        columns.join(",")
    );
    // Tables by name: archive, books, charms, ghosts, loans, then the view.
    let b = opened(100, &more, 0);
    b.await_screen("No rows.");
    b.press(&["shift+g", "return", "y"]);
    assert!(b.screen().contains("No rows."), "no row to open:\n{}", b.screen());
    b.press(&["backspace", "j", "j", "return"]);
    b.await_screen("charm_1 ");
    for _ in 0..40 {
        b.press(&["shift+l"]);
    }
    b.await_screen("Expecto Patronum");
    b.press(&["backspace", "j", "return"]);
    b.await_screen("Peeves");
    assert!(b.screen().contains("row 1 of 1") && !b.screen().contains("first 10,000"), "{}", b.screen());
    b.press(&["return"]);
    b.await_screen("library.db › ghosts › 1");
    b.await_screen("Myrtle");
}

#[test]
fn a_source_past_its_cap_says_so() {
    let more = "CREATE VIEW everyone AS WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<12000)
                SELECT i AS seat FROM n;";
    // The view sorts before `overdue`, after the two tables.
    let b = opened(100, more, 2);
    b.await_screen("first 10,000 rows");
    b.press(&["shift+g"]);
    b.await_screen("row 10,000 of 10,000");
}

#[test]
fn a_deleted_row_and_a_dropped_table_give_a_notice() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    create(&b.library, "DELETE FROM books WHERE id=1;");
    b.press(&["return"]);
    b.await_screen("This row is gone.");
    b.press(&["backspace"]);
    create(&b.library, "DROP VIEW overdue; DROP TABLE loans; DROP TABLE books;");
    b.press(&["r"]);
    assert!(
        b.app.wait_until(Duration::from_secs(5), || b.message().contains("The table books is gone")),
        "{}",
        b.screen()
    );
    b.await_screen("No tables.");
}

#[test]
fn a_column_dropped_under_a_grid_is_not_shown_under_another_name() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    create(&b.library, "DROP INDEX books_title; ALTER TABLE books DROP COLUMN title;");
    b.press(&["shift+g"]);
    b.await_screen("row 1,200 of 1,200");
    assert!(b.app.wait_until(Duration::from_secs(5), || !b.screen().contains("title")), "{}", b.screen());
}

#[test]
fn a_column_widens_for_a_longer_value_and_never_narrows() {
    let more = "CREATE TABLE owls(id INTEGER PRIMARY KEY, name TEXT, house TEXT);
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<600)
        INSERT INTO owls SELECT CASE i WHEN 600 THEN 123456789 ELSE i END,
          CASE i WHEN 600 THEN 'Hedwig of Privet Drive' ELSE 'Errol' END, 'Weasley' FROM n;";
    let b = opened(100, more, 2);
    b.await_screen("row 1 of 600");
    // The count can come before the first rows do.
    b.await_screen("Errol");
    // Where the headers of the second and third columns start.
    let headers = || {
        let screen = b.screen();
        let line = screen.lines().find(|line| line.contains("name") && line.contains("house"));
        let line = line.unwrap_or_else(|| panic!("no header:\n{screen}"));
        (line.find("name").unwrap(), line.find("house").unwrap())
    };
    let first = headers();
    b.press(&["shift+g"]);
    b.await_screen("Hedwig of Privet Drive");
    b.await_screen("123456789");
    let at_end = headers();
    assert_eq!(at_end.0, first.0, "the rowid was sized from the last row before the jump");
    assert!(at_end.1 > first.1, "the longer name widens its column");
    b.press(&["g"]);
    b.await_screen("row 1 of 600");
    assert_eq!(headers(), at_end, "a width never narrows");
    b.press(&["r"]);
    b.await_screen("row 1 of 600");
    assert_eq!(headers(), at_end, "nor across a reload");
}

#[test]
fn a_held_key_keeps_one_read_in_flight() {
    use fmc::keys::Action;
    let mut grid = grid::Grid::new("books".into(), true, 1, None, (0, 0));
    assert_eq!(grid.next_read().map(|(read, ..)| read), Some(PageRead::Block(0)));
    grid.move_to(5000);
    grid.motion(Action::Page(1));
    assert_eq!(grid.next_read(), None, "the next read waits for the one in flight");
    let rows = vec![vec![Cell::Integer(1)]; 256];
    let block = Block { columns: vec!["id".into()], rowids: (1..=256).collect(), rows };
    grid.accept(PageRead::Block(0), Ok((block, false)));
    // The place that shows now, not the places passed on the way.
    let next = grid.next_read();
    assert!(matches!(next, Some((PageRead::Block(block), Fetch::At(At::Offset(_), 256))) if block > 0), "{next:?}");
}

#[test]
fn the_filter_narrows_the_rows_as_it_is_typed_and_esc_twice_clears_it() {
    let b = opened(100, "", 0);
    // The keys below need the columns, which can come after the count.
    b.await_screen("Volume 1");
    b.await_screen("row 1 of 1,200");
    b.press(&["f", "1", "1", "1"]);
    b.await_screen("filter 111▏");
    b.press(&["return"]);
    b.await_screen("row 1 of 11 · column 1 of 3 · filter 111");
    b.press(&["n", "shift+n"]);
    assert!(b.model.borrow().search.is_none(), "there is no text search to step through");
    b.press(&["shift+g"]);
    b.await_screen("row 11 of 11");
    b.press(&["return"]);
    b.await_screen("Volume 1119");
    b.press(&["backspace", "escape"]);
    b.await_screen("row 1 of 1,200");
    b.press(&["/", "z", "z"]);
    b.await_screen("No row matches.");
    assert!(b.screen().contains("title"), "the header stays:\n{}", b.screen());
    b.press(&["escape", "escape"]);
    b.await_screen("row 1 of 1,200");
    assert_eq!(b.focus(), Focus::Reader);
}

#[test]
fn a_sort_shows_its_direction_and_is_kept_with_the_filter_for_the_session() {
    let b = opened(100, "", 0);
    // The keys below need the columns, which can come after the count.
    b.await_screen("Volume 1");
    b.await_screen("row 1 of 1,200");
    b.press(&["l", ",", "shift+s"]);
    b.await_screen("title ↓");
    b.await_screen("Volume 999");
    b.press(&[",", "s"]);
    b.await_screen("title ↑");
    b.press(&[",", "n"]);
    b.await_screen("row 1 of 1,200");
    assert!(!b.screen().contains('↑'), "{}", b.screen());

    // A press on the header of `title` sorts by it, and a second one turns the order round.
    click(&mut b.model.borrow_mut(), 18, 0, None);
    b.await_screen("title ↑");
    click(&mut b.model.borrow_mut(), 18, 0, None);
    b.await_screen("title ↓");
    b.await_screen("Volume 999");

    choose(&mut b.model.borrow_mut(), Choice::FilterByValue);
    b.await_screen("row 1 of 1 · column 2 of 3 · filter Volume 999");
    b.press(&["backspace", "return"]);
    b.await_screen("row 1 of 1 · column 2 of 3 · filter Volume 999");
    b.await_screen("title ↓");
    b.press(&["q", "return"]);
    b.await_screen("overdue");
    b.press(&["return"]);
    b.await_screen("row 1 of 1 · column 2 of 3 · filter Volume 999");
    b.press(&["space"]);
    for row in ["Filter by this value", "Clear filter", "Sort ascending", "Table's own order"] {
        assert!(b.screen().contains(row), "the menu lacks {row:?}:\n{}", b.screen());
    }
}

#[test]
fn the_list_of_tables_filters_by_name() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab", "f", "L", "O", "return"]);
    let screen = b.screen();
    assert!(screen.contains("loans") && !screen.contains("books"), "{screen}");
    assert!(screen.contains("1 of 3 tables and views"), "{screen}");
    assert_eq!(b.table().as_deref(), Some("loans"));
    b.press(&["j", "return"]);
    b.await_screen("library.db › loans");
    b.press(&["backspace"]);
    b.await_screen("filter LO");
    b.press(&["f", "z"]);
    b.await_screen("No name matches");
    b.press(&["return", "return"]);
    assert_eq!(b.table(), None, "there is no table to open");
    b.press(&["escape"]);
    b.await_screen("books");
    assert_eq!(b.focus(), Focus::Reader);
}

#[test]
fn a_narrow_pane_leaves_the_column_out_of_the_count_line() {
    let b = browsing(40);
    b.press(&["k", "return"]);
    b.await_screen("overdue");
    b.press(&["return"]);
    b.await_screen("Volume 1");
    b.await_screen("row 1 of 1,200 · column 1 of 3");
    b.press(&["f", "1", "1", "1", "return"]);
    b.await_screen("row 1 of 11 · filter 111");
    assert!(!b.screen().contains("column"), "{}", b.screen());
}

#[test]
fn a_view_is_filtered_and_sorted_over_all_its_rows() {
    let more = "CREATE VIEW everyone AS WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<12000)
                SELECT i AS seat FROM n;";
    let b = opened(100, more, 2);
    b.await_screen("first 10,000 rows");
    b.press(&[",", "shift+s"]);
    b.await_screen("[ 12000]");
    b.press(&["f", "1", "1", "9", "9", "9", "return"]);
    b.await_screen("row 1 of 1 · column 1 of 1 · filter 11999");
}

#[test]
fn a_list_past_its_cap_says_so() {
    let more = "CREATE TABLE owls(n INTEGER);
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<1000001) INSERT INTO owls SELECT i FROM n;";
    let b = opened(100, more, 2);
    b.await_screen("row 1 of 1,000,001");
    b.press(&[",", "shift+s"]);
    b.await_screen("row 1 of 1,000,000 · column 1 of 1 · first 1,000,000");
    b.await_screen("1000001");
}

impl Browsing {
    /// The platform's watcher, started as `run` starts it.
    fn watch(&self) {
        let proxy = self.app.app().proxy();
        let watch = crate::services::watch::Watch::new(move |event| {
            let _ = proxy.send(event);
        });
        self.model.borrow_mut().watch = Some(watch.unwrap());
        watch::sync(&mut self.model.borrow_mut());
    }

    /// Runs the app, its clock in step with the real one, until `done` says so.
    fn pump(&self, what: &str, mut done: impl FnMut() -> bool) {
        let mut last = Instant::now();
        let passed = self.app.wait_until(Duration::from_secs(30), || {
            let now = Instant::now();
            self.app.advance(now - last);
            last = now;
            done()
        });
        assert!(passed, "{what} never came:\n{}", self.screen());
    }

    fn database<T>(&self, read: impl FnOnce(&mut super::Database) -> T) -> T {
        read(super::covered_mut(&mut self.model.borrow_mut()).expect("a database shows"))
    }

    fn grid<T>(&self, read: impl FnOnce(&mut grid::Grid) -> T) -> T {
        self.database(|database| read(database.grid.as_mut().expect("a table shows")))
    }

    /// The refresh jobs sent, and the ones that read the database again.
    fn refreshes(&self) -> (usize, usize) {
        self.database(|database| (database.refresh.sent, database.refresh.applied))
    }

    /// Checks now, as an event would once the pace of a rollback database allows it.
    fn check(&self) {
        self.database(|database| database.refresh.hold = None);
        super::check(&mut self.model.borrow_mut(), false);
    }

    fn names(&self) -> Vec<String> {
        let folder = self.library.parent().unwrap();
        let mut names: Vec<String> =
            fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

/// A writer inserts 100 rows a second above the cursor's row, for five seconds.
fn follows_a_writer(journal: &str, files: &[&str]) {
    let b = opened(100, &format!("PRAGMA journal_mode={journal}"), 0);
    b.await_screen("row 1 of 1,200");
    b.grid(|grid| grid.move_to(599));
    b.await_screen("Volume 600");
    b.watch();
    let mut writer = Inserter::start(&b.library, 500);
    let cursor_row = || b.grid(|grid| grid.cell().cloned());
    b.pump("the writer's end", || {
        assert!(matches!(cursor_row(), None | Some(Cell::Integer(600))), "the cursor left its row");
        writer.done()
    });
    let (written, locked) = writer.report();
    println!("{journal}: wrote {written} locked {locked}");
    assert_eq!(written + locked, 500);
    let rows = u64::from(written);
    b.pump("the last count", || b.grid(|grid| (grid.total, grid.cursor)) == (Some(1200 + rows), 599 + rows));
    assert_eq!(cursor_row(), Some(Cell::Integer(600)));
    let (sent, applied) = b.refreshes();
    println!("{journal}: {sent} refresh jobs, {applied} read again");
    assert!((2..=60).contains(&applied), "{sent} {applied}");
    assert_eq!(b.names(), files);
}

#[test]
fn a_table_follows_a_writer_in_wal_mode() {
    let files = ["library.db", "library.db-shm", "library.db-wal", "notes.txt"];
    follows_a_writer("wal", &files);
}

#[test]
fn a_table_follows_a_writer_with_a_rollback_journal() {
    follows_a_writer("delete", &["library.db", "notes.txt"]);
}

#[test]
fn one_refresh_runs_at_a_time_and_an_unchanged_file_is_not_read_again() {
    let b = opened(100, "PRAGMA journal_mode=wal", 0);
    b.await_screen("row 1 of 1,200");
    for _ in 0..3 {
        b.check();
    }
    assert_eq!(b.refreshes(), (1, 0), "the others wait, as one");
    b.pump("the waiting one", || b.refreshes() == (2, 0));
    // Events that no write is behind, as fmc's own reads would send, and then a quiet second.
    b.watch();
    let paths = [b.library.clone(), b.library.with_extension("db-wal")];
    super::changed(&mut b.model.borrow_mut(), &paths, false);
    let quiet = Instant::now();
    b.pump("a quiet second", || quiet.elapsed() > Duration::from_secs(1));
    assert_eq!(b.refreshes(), (3, 0));
    // Its `-shm` says nothing, and its `-journal` only asks for the check.
    super::changed(&mut b.model.borrow_mut(), &[b.library.with_extension("db-shm")], false);
    assert_eq!(b.refreshes(), (3, 0));
    super::changed(&mut b.model.borrow_mut(), &[b.library.with_extension("db-journal")], false);
    let quiet = Instant::now();
    b.pump("a quiet second", || quiet.elapsed() > Duration::from_secs(1));
    assert_eq!(b.refreshes(), (4, 0));
}

#[test]
fn a_dropped_table_goes_back_to_the_list_with_a_notice() {
    let b = opened(100, "", 0);
    b.await_screen("row 1 of 1,200");
    create(&b.library, "DROP TABLE books");
    b.check();
    b.await_screen("2 tables and views");
    assert_eq!(b.message(), "The table books is gone or changed.");
}

#[test]
fn a_sorted_list_and_a_view_say_they_changed_and_r_builds_them_again() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    b.press(&["l", ",", "shift+s"]);
    b.await_screen("Volume 999");
    create(&b.library, "INSERT INTO books(id, title) VALUES (1201, 'Zonko')");
    b.check();
    b.await_screen("changed");
    assert!(!b.screen().contains("Zonko"), "{}", b.screen());
    b.press(&["r"]);
    b.await_screen("Zonko");
    assert!(!b.screen().contains("changed"), "{}", b.screen());

    // A view is held, so it keeps what it read.
    let b = opened(100, "INSERT INTO loans VALUES (1, 7)", 2);
    b.await_screen("row 1 of 1");
    create(&b.library, "INSERT INTO loans VALUES (2, 9)");
    b.check();
    b.await_screen("changed");
    assert!(b.screen().contains("row 1 of 1"), "{}", b.screen());
    b.press(&["r"]);
    b.await_screen("row 1 of 2");
}

#[test]
fn the_counts_stay_on_screen_until_new_ones_come() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab"]);
    b.await_screen("1,200");
    b.pump("the counts", || b.counts()[..2] == [Count::Known(1200), Count::Known(0)]);
    create(&b.library, "INSERT INTO books(id, title) VALUES (1201, 'Zonko')");
    // Within five seconds of the last count the numbers are kept and not asked again.
    b.check();
    b.pump("the refresh", || b.refreshes().1 == 1);
    assert_eq!(b.counts()[..2], [Count::Known(1200), Count::Known(0)]);
    b.database(|database| database.counted_at = Instant::now().checked_sub(Duration::from_secs(6)));
    create(&b.library, "INSERT INTO books(id, title) VALUES (1202, 'Zonko again')");
    b.check();
    b.pump("the new count", || {
        assert!(b.screen().contains("1,200") || b.screen().contains("1,202"), "{}", b.screen());
        b.counts()[0] == Count::Known(1202)
    });
}

#[test]
fn the_poll_reads_a_changed_database_when_file_events_are_off() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    crate::app::watch::fall_back(&mut b.model.borrow_mut(), "OS file watch limit reached.");
    poll::schedule(b.app.app(), &b.model, &b.ui);
    create(&b.library, "INSERT INTO books(id, title) VALUES (-1, 'Zonko')");
    // The cursor stays on its row, the second one now, and the new first row is above it.
    b.pump("the poll", || b.grid(|grid| grid.cursor) == 1);
    b.press(&["g"]);
    b.await_screen("Zonko");
}

#[test]
fn the_row_page_and_the_schema_page_show_what_changed() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    b.press(&["return"]);
    b.await_screen("house");
    create(&b.library, "UPDATE books SET title='The Lost Symbol' WHERE id=1");
    b.check();
    b.await_screen("The Lost Symbol");
    // The row itself gone: the one now at its place shows.
    create(&b.library, "DELETE FROM books WHERE id=1");
    b.check();
    b.await_screen("Volume 2");
    b.press(&["backspace", "m"]);
    b.await_screen("books_title");
    create(&b.library, "CREATE INDEX books_house ON books(house)");
    b.check();
    b.await_screen("books_house");
}

#[test]
fn a_rollback_database_is_read_at_most_once_a_second_and_a_wal_one_is_not_held() {
    for (journal, paced) in [("delete", true), ("wal", false)] {
        let b = opened(100, &format!("PRAGMA journal_mode={journal}"), 0);
        b.await_screen("row 1 of 1,200");
        let change = |title: &str| {
            create(&b.library, &format!("UPDATE books SET title='{title}' WHERE id=1"));
            super::check(&mut b.model.borrow_mut(), false);
            poll::schedule(b.app.app(), &b.model, &b.ui);
            b.pump(title, || b.screen().contains(title));
        };
        change("Inferno");
        let read = Instant::now();
        // The last change of a burst: it shows once the second has passed, with no other event.
        change("Origin");
        assert_eq!(read.elapsed() > Duration::from_millis(500), paced, "{journal}: {:?}", read.elapsed());
    }
}

#[path = "database/sql_tests.rs"]
mod sql;
