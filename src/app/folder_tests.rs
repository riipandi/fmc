//! The folder table through the model and the key path: a selected folder shows its contents, `q` closes it, Enter still
//! toggles the folder, the columns follow `folder_columns`, the reader's scroll keys move the rows, and the `items`
//! counts of the rows in view arrive from a worker.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use fmc::explorer::folder::Column;
use fmc::keys::Focus;
use fmc::settings::Settings;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use crate::app::reader::Shown;

struct Browsing {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
    hogsmeade: PathBuf,
    _dir: TempDir,
}

/// A folder `Hogsmeade` (two files, a file of `extra` more names, and the subfolder `Gringotts` with two files) beside
/// `zz.txt`, browsed on a screen `columns` wide with its worker events wired. The selection starts on `zz.txt`, so `k`
/// selects `Hogsmeade`. `folder_columns` replaces the setting when given.
fn browsing(columns: u16, folder_columns: Option<Vec<Column>>, extra: usize) -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let hogsmeade = root.join("Hogsmeade");
    fs::create_dir_all(hogsmeade.join("Gringotts")).unwrap();
    fs::write(hogsmeade.join("owls.txt"), "Hedwig\n").unwrap();
    fs::write(hogsmeade.join("Honeydukes.md"), "# Honeydukes\n").unwrap();
    fs::write(hogsmeade.join("Gringotts/galleon.txt"), "").unwrap();
    fs::write(hogsmeade.join("Gringotts/key.txt"), "").unwrap();
    for number in 0..extra {
        fs::write(hogsmeade.join(format!("scroll-{number:02}.txt")), "").unwrap();
    }
    fs::write(root.join("zz.txt"), "Langdon\n").unwrap();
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
    let entries = crate::services::fs::list(&root, &[], &Settings::default()).unwrap();
    {
        let mut m = model.borrow_mut();
        if let Some(columns) = folder_columns {
            m.settings.values.folder_columns = columns;
        }
        m.browser.listed(&root, entries);
        m.browser.select(&root.join("zz.txt"));
    }
    let browsing = Browsing { app, model, ui, hogsmeade: hogsmeade.clone(), _dir: dir };
    browsing.paint();
    browsing
}

impl Browsing {
    fn paint(&self) {
        paint(self.app.app(), &mut self.model.borrow_mut(), &mut self.ui.borrow_mut());
    }

    fn screen(&self) -> String {
        self.paint();
        let capture = self.app.render();
        (0..capture.height).map(|y| capture.row(y)).collect::<Vec<_>>().join("\n")
    }

    /// Waits until the screen shows `text`: the listing and the counts come back from workers.
    fn await_screen(&self, text: &str) {
        let shown = self.app.wait_until(Duration::from_secs(5), || self.screen().contains(text));
        assert!(shown, "the screen lacks {text:?}:\n{}", self.screen());
    }

    /// Selects `Hogsmeade` with a move up, which previews it after the debounce.
    fn select_hogsmeade(&self) {
        self.app.press("k");
        // The debounce is a timer on the manual clock, which runs only when the test advances it.
        self.app.advance(Duration::from_millis(150));
        self.await_screen("owls.txt");
    }

    fn shows_folder(&self) -> bool {
        matches!(self.model.borrow().shown, Shown::Folder(_))
    }

    /// The table's header line: two lines above its first row, which is the subfolder (folders come first), since the
    /// rule sits between them.
    fn header(&self) -> String {
        let screen = self.screen();
        let lines: Vec<&str> = screen.lines().collect();
        let first = lines.iter().position(|line| line.contains("Gringotts/")).expect("the first row is the subfolder");
        lines[first - 2].to_string()
    }
}

#[test]
fn selecting_a_folder_shows_its_contents_as_a_table() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    assert!(b.shows_folder(), "the reader shows the folder's table");
    let screen = b.screen();
    assert!(screen.contains("Honeydukes.md") && screen.contains("Gringotts/"), "{screen}");
    assert!(screen.contains("folder") && screen.contains("3 entries"), "the header names the folder and its entries");
    assert!(screen.contains("drwx") || screen.contains("rwx"), "the default columns include permissions");
}

#[test]
fn q_closes_the_table_to_the_welcome_screen() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("q");
    assert!(!b.model.borrow().shown.is_some(), "q closes the shown folder");
    assert_eq!(b.model.borrow().focus, Focus::List, "focus goes to the list");
}

#[test]
fn enter_still_toggles_the_folder_and_the_table_stays_with_the_list_focused() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("return");
    let expanded = b.app.wait_until(Duration::from_secs(5), || b.model.borrow().browser.tree.is_expanded(&b.hogsmeade));
    assert!(expanded, "Enter expands the folder");
    assert_eq!(b.model.borrow().focus, Focus::List, "focus stays on the list");
    assert!(b.shows_folder(), "the table stays");
    b.app.press("return");
    assert!(!b.model.borrow().browser.tree.is_expanded(&b.hogsmeade), "a second Enter collapses it");
}

#[test]
fn the_columns_follow_folder_columns_in_the_order_given() {
    let b = browsing(120, Some(vec![Column::Owner, Column::Kind]), 0);
    b.select_hogsmeade();
    let header = b.header();
    assert!(header.contains("owner") && header.contains("kind"), "{header}");
    assert!(header.find("owner") < header.find("kind"), "owner comes before kind: {header}");
    assert!(!b.screen().contains("permissions"), "a column the setting leaves out is not shown");
}

#[test]
fn empty_folder_columns_shows_the_names_alone() {
    let b = browsing(120, Some(Vec::new()), 0);
    b.select_hogsmeade();
    let header = b.header();
    assert!(!header.contains("size") && !header.contains("owner"), "{header}");
    assert!(header.contains("name"), "{header}");
}

#[test]
fn items_counts_the_entries_of_a_subfolder_in_view() {
    let b = browsing(120, Some(vec![Column::Items]), 0);
    b.select_hogsmeade();
    b.await_screen("Gringotts/");
    let counted = b.app.wait_until(Duration::from_secs(5), || {
        b.screen().lines().any(|line| line.contains("Gringotts/") && line.trim_end_matches(['│', ' ']).ends_with('2'))
    });
    assert!(counted, "the subfolder's row shows its two entries:\n{}", b.screen());
}

#[test]
fn the_reader_scroll_keys_move_the_rows_when_the_reader_has_focus() {
    let b = browsing(120, Some(vec![Column::Size]), 30);
    b.select_hogsmeade();
    b.model.borrow_mut().focus = Focus::Reader;
    // Five rows down puts `scroll-02` first: the folder, `Honeydukes`, and `owls` and two names are above it.
    for _ in 0..5 {
        b.app.press("j");
    }
    b.await_screen("scroll-02.txt");
    let screen = b.screen();
    assert!(!screen.contains("scroll-00.txt"), "the first rows scrolled out of view:\n{screen}");
}

#[test]
fn a_narrow_terminal_drops_columns_from_the_end() {
    const DEFAULT: [&str; 5] = ["git", "size", "modified", "permissions", "owner"];
    let kept = |columns: u16| {
        let b = browsing(columns, None, 0);
        b.select_hogsmeade();
        let header = b.header();
        DEFAULT.into_iter().filter(|name| header.contains(name)).collect::<Vec<&str>>()
    };
    assert_eq!(kept(140), DEFAULT, "a wide pane shows every default column");
    let narrow = kept(80);
    assert!(narrow.len() < DEFAULT.len(), "a narrow pane drops some: {narrow:?}");
    assert_eq!(narrow, DEFAULT[..narrow.len()], "the columns it keeps are the first of the list");
}

#[test]
fn the_summary_closes_the_table_with_its_counts_and_the_sizes_of_the_files() {
    // The fixture holds one folder (Gringotts) and two files, `owls.txt` (7 bytes) and `Honeydukes.md` (13 bytes).
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.await_screen("1 folder · 2 files · 20 B");
}

#[test]
fn the_footer_names_the_size_of_an_open_file_and_no_size_for_a_folder() {
    let b = browsing(120, None, 0);
    // `zz.txt` is the selection, and holds eight bytes.
    b.app.press("return");
    b.await_screen("8 B");
    b.model.borrow_mut().focus = Focus::List;
    b.select_hogsmeade();
    assert!(!b.screen().contains("lines"), "a folder's table has no line count:\n{}", b.screen());
}
