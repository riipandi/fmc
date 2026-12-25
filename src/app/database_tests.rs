//! The database view through the model and the key path: the list of tables with its lazy counts, the schema page, and
//! the ways back.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use fmc::keys::Focus;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use super::{Count, name_text};
use crate::app::reader::Shown;
use crate::services::database::tests::create;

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
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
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
