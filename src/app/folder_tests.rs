//! The folder table through the model and the key path: a selected folder shows its contents, `q` closes it, Enter still
//! toggles the folder, the columns follow `folder_columns`, the reader's scroll keys move the rows, and the `items`
//! counts of the rows in view arrive from a worker.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fmc::explorer::folder::{Column, Sort, SortBy};
use fmc::keys::Focus;
use fmc::settings::Settings;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use super::{Load, ROWS_TOP, below, crumb_path, crumbs, failed, progress, slow};
use crate::app::reader::Shown;

pub(super) struct Browsing {
    pub(super) app: TestApp,
    pub(super) model: Rc<RefCell<Model>>,
    pub(super) ui: Rc<RefCell<Ui>>,
    pub(super) hogsmeade: PathBuf,
    pub(super) _dir: TempDir,
}

/// A folder `Hogsmeade` (two files, a file of `extra` more names, and the subfolder `Gringotts` with two files) beside
/// `zz.txt`, browsed on a screen `columns` wide with its worker events wired. The selection starts on `zz.txt`, so `k`
/// selects `Hogsmeade`. `folder_columns` replaces the setting when given.
pub(super) fn browsing(columns: u16, folder_columns: Option<Vec<Column>>, extra: usize) -> Browsing {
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
    /// Whether the table shows `path`.
    fn shown_folder_is(&self, path: &Path) -> bool {
        matches!(&self.model.borrow().shown, Shown::Folder(folder) if folder.path == path)
    }

    pub(super) fn paint(&self) {
        paint(self.app.app(), &mut self.model.borrow_mut(), &mut self.ui.borrow_mut());
    }

    pub(super) fn screen(&self) -> String {
        self.paint();
        let capture = self.app.render();
        (0..capture.height).map(|y| capture.row(y)).collect::<Vec<_>>().join("\n")
    }

    /// Waits until the screen shows `text`: the listing and the counts come back from workers.
    pub(super) fn await_screen(&self, text: &str) {
        let shown = self.app.wait_until(Duration::from_secs(5), || self.screen().contains(text));
        assert!(shown, "the screen lacks {text:?}:\n{}", self.screen());
    }

    /// Selects `Hogsmeade` with a move up, which previews it after the debounce.
    pub(super) fn select_hogsmeade(&self) {
        self.app.press("k");
        // The debounce is a timer on the manual clock, which runs only when the test advances it.
        self.app.advance(Duration::from_millis(150));
        self.await_screen("owls.txt");
    }

    pub(super) fn shows_folder(&self) -> bool {
        matches!(self.model.borrow().shown, Shown::Folder(_))
    }

    /// The table's header line: the line above its rule, which sits above the `..` line and the rows.
    pub(super) fn header(&self) -> String {
        let screen = self.screen();
        let lines: Vec<&str> = screen.lines().collect();
        let first = lines.iter().position(|line| line.contains("Gringotts/")).expect("the first row is the subfolder");
        let rule = (0..first).rev().find(|&at| lines[at].contains("──")).expect("the table has a rule");
        lines[rule - 1].to_string()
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

/// The name of the row the table's cursor is on.
fn cursor_name(b: &Browsing) -> String {
    match &b.model.borrow().shown {
        Shown::Folder(folder) => folder.row_at(folder.cursor).expect("the cursor is on a row").name.clone(),
        _ => panic!("no table shows"),
    }
}

/// The table's rows are `Gringotts/`, `Honeydukes.md`, `owls.txt`, then the `scroll-NN.txt` files, so `scroll-00.txt`
/// is row 3. The keys move the cursor, and the view follows it past the bottom of the screen.
#[test]
fn the_table_keys_move_the_cursor_and_the_view_follows_it() {
    let b = browsing(120, Some(vec![Column::Size]), 30);
    b.select_hogsmeade();
    b.model.borrow_mut().focus = Focus::Reader;
    for _ in 0..25 {
        b.app.press("j");
    }
    assert_eq!(cursor_name(&b), "scroll-22.txt");
    b.await_screen("scroll-22.txt");
    let screen = b.screen();
    assert!(!screen.contains("scroll-00.txt"), "the first rows scrolled out of view:\n{screen}");
}

/// Tab moves between the sidebar and the table, as it does for a file.
#[test]
fn tab_moves_from_the_sidebar_to_the_table_of_a_folder_and_back() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    assert_eq!(b.model.borrow().focus, Focus::Reader, "Tab takes the focus to the table");
    assert!(b.shows_folder());
    b.app.press("tab");
    assert_eq!(b.model.borrow().focus, Focus::List, "Tab from the table returns to the sidebar");
}

/// With a folder selected, Tab takes the focus to the table even when the folder is empty and its table has not yet
/// listed. Since the selection is a folder, the focus does not wait for the table.
#[test]
fn tab_takes_the_focus_to_the_table_of_an_empty_folder() {
    let b = browsing_with_empty_folder();
    b.app.press("k");
    b.app.press("tab");
    assert_eq!(b.model.borrow().focus, Focus::Reader, "Tab moves to the table before its listing answers");
    b.await_screen("Empty folder · a new file · A new folder");
    assert!(b.shows_folder());
    b.app.press("tab");
    assert_eq!(b.model.borrow().focus, Focus::List);
}

/// Enter on a file in the table shows it in the reader and selects it in the sidebar.
#[test]
fn enter_on_a_file_shows_it_in_the_reader_and_selects_it_in_the_sidebar() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    assert_eq!(cursor_name(&b), "owls.txt");
    b.app.press("return");
    b.await_screen("Hedwig");
    let model = b.model.borrow();
    assert!(matches!(&model.shown, Shown::Text { path, .. } if *path == b.hogsmeade.join("owls.txt")));
    assert_eq!(model.browser.selected(), b.hogsmeade.join("owls.txt"));
    assert_eq!(model.focus, Focus::Reader, "a file opens with the reader focused, as Enter in the tree does");
}

/// Enter on a folder in the table shows it in the table, and selects and expands it in the sidebar; the table keeps the
/// focus.
#[test]
fn enter_on_a_folder_shows_it_in_the_table_and_selects_it_in_the_sidebar() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    assert_eq!(cursor_name(&b), "Gringotts");
    b.app.press("return");
    let gringotts = b.hogsmeade.join("Gringotts");
    let shown = b.app.wait_until(
        Duration::from_secs(5),
        || matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.path == gringotts),
    );
    assert!(shown, "the table shows Gringotts");
    let model = b.model.borrow();
    assert_eq!(model.browser.selected(), gringotts);
    assert!(model.browser.tree.is_expanded(&gringotts), "the sidebar expands it");
    assert_eq!(model.focus, Focus::Reader, "the table keeps the focus");
}

/// `h` shows the folder above, and stops at the browsed folder, which has none above it.
#[test]
fn h_shows_the_folder_above_and_stops_at_the_browsed_folder() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("return");
    let gringotts = b.hogsmeade.join("Gringotts");
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&gringotts)));
    b.app.press("h");
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&b.hogsmeade)), "h shows Hogsmeade");
    b.app.press("h");
    let root = b.hogsmeade.parent().unwrap().to_path_buf();
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&root)), "h shows the browsed folder");
    b.app.press("h");
    assert!(b.shown_folder_is(&root), "the browsed folder has no folder above it in the table");
}

/// Each folder keeps the row its cursor was on, for the session.
#[test]
fn the_cursor_of_a_folder_is_kept_when_the_table_comes_back_to_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    assert_eq!(cursor_name(&b), "owls.txt");
    b.app.press("h");
    let root = b.hogsmeade.parent().unwrap().to_path_buf();
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&root)));
    b.app.press("return");
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&b.hogsmeade)));
    assert_eq!(cursor_name(&b), "owls.txt", "Hogsmeade's table selects owls.txt again");
}

/// `V` starts a range on the cursor, and Esc marks every row of it in the sidebar's set.
#[test]
fn a_visual_range_marks_its_rows_when_esc_ends_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("V");
    b.app.press("j");
    b.app.press("j");
    b.app.press("escape");
    let marked = b.model.borrow().browser.marked().clone();
    let hogsmeade = &b.hogsmeade;
    let expected: BTreeSet<PathBuf> =
        ["Gringotts", "Honeydukes.md", "owls.txt"].iter().map(|name| hogsmeade.join(name)).collect();
    assert_eq!(marked, expected, "the range is marked");
    assert_eq!(b.model.borrow().focus, Focus::Reader, "Esc in a range keeps the table's focus");
}

/// A second `V` drops the range without marking it.
#[test]
fn a_second_v_drops_the_visual_range() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("V");
    b.app.press("j");
    b.app.press("V");
    assert!(b.model.borrow().browser.marked().is_empty(), "nothing is marked");
    assert!(!super::visual_active(&b.model.borrow()), "the range is gone");
}

/// Leaving the table with Tab marks the range too.
#[test]
fn tab_marks_the_visual_range_and_leaves_the_table() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("V");
    b.app.press("j");
    b.app.press("tab");
    assert_eq!(b.model.borrow().browser.marked().len(), 2, "Gringotts and Honeydukes are marked");
    assert_eq!(b.model.borrow().focus, Focus::List);
}

/// Ctrl+a marks every row of the table, and Ctrl+r inverts the marks.
#[test]
fn ctrl_a_marks_every_row_and_ctrl_r_inverts_them() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("ctrl+a");
    assert_eq!(b.model.borrow().browser.marked().len(), 3, "every row of Hogsmeade is marked");
    b.app.press("ctrl+r");
    assert!(b.model.borrow().browser.marked().is_empty(), "the inversion clears them");
}

/// A click on a row selects it, and focuses the table. The `..` line is the first line, so `Honeydukes.md` is the
/// table's second row, one line down.
#[test]
fn a_click_on_a_row_selects_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.click(40, 7);
    assert_eq!(cursor_name(&b), "Honeydukes.md");
}

/// A fixture like `browsing`, with an empty folder `Azkaban` beside `zz.txt`, selected on `zz.txt`.
fn browsing_with_empty_folder() -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let azkaban = root.join("Azkaban");
    fs::create_dir(&azkaban).unwrap();
    fs::write(root.join("zz.txt"), "Langdon\n").unwrap();
    let app = TestApp::new(120, 24);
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
        m.browser.listed(&root, entries);
        m.browser.select(&root.join("zz.txt"));
    }
    let browsing = Browsing { app, model, ui, hogsmeade: azkaban, _dir: dir };
    browsing.paint();
    browsing
}

#[test]
fn a_narrow_terminal_drops_columns_from_the_end() {
    const DEFAULT: [&str; 4] = ["size", "modified", "permissions", "owner"];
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

/// The header rule runs from the pane's inner left border to its inner right border at 80 and 140 columns, as the reader
/// header's hairline does, when the table does not scroll. Its header text keeps the inset. Since v0.18.0.
#[test]
fn the_header_rule_spans_the_panel_between_its_borders() {
    for columns in [80, 140] {
        let b = browsing(columns, None, 0);
        b.select_hogsmeade();
        let screen = b.screen();
        let lines: Vec<&str> = screen.lines().collect();
        let header = lines.iter().position(|line| line.contains("name") && line.contains("│")).expect("the header row");
        let rule = lines[header + 1];
        let pane = rule.split_once("││").expect("the sidebar and the pane meet").1;
        // The pane's cells, without its right border.
        let inner: Vec<char> = pane.chars().take(pane.chars().count() - 1).collect();
        let text: String = inner.iter().collect();
        assert!(
            inner.iter().all(|&c| c == '─'),
            "the rule covers the pane's inner width at {columns} columns: {text:?}"
        );
        let hairline = lines[header - 1];
        assert!(hairline.contains("─"), "the reader header's hairline sits above the table: {hairline:?}");
    }
}

/// The names of the table's rows, in order.
fn row_names(b: &Browsing) -> Vec<String> {
    match &b.model.borrow().shown {
        Shown::Folder(folder) => folder.rows.iter().map(|row| row.name.clone()).collect(),
        _ => panic!("no table shows"),
    }
}

/// `,` and a letter order the table, folders first, and the cursor stays on its row. Size ascending puts `owls.txt`
/// (seven bytes) before `Honeydukes.md` (thirteen); a capital reverses it. Since v0.18.0.
#[test]
fn the_sort_keys_order_the_table_and_keep_the_cursor_on_its_row() {
    let b = browsing(120, Some(vec![Column::Size]), 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    assert_eq!(cursor_name(&b), "owls.txt");
    b.app.press(",");
    b.app.press("s");
    assert_eq!(row_names(&b), ["Gringotts", "owls.txt", "Honeydukes.md"]);
    assert_eq!(cursor_name(&b), "owls.txt", "the cursor stays on owls.txt");
    assert!(b.screen().contains("size ↑"), "the size header takes an up arrow");
    b.app.press(",");
    b.app.press("S");
    assert_eq!(row_names(&b), ["Gringotts", "Honeydukes.md", "owls.txt"]);
    assert!(b.screen().contains("size ↓"), "a capital reverses it, and the arrow turns");
    assert_eq!(b.model.borrow().folder_sort, Sort { by: SortBy::Size, desc: true });
}

/// A sort ends a pending visual range by marking it, as Tab does.
#[test]
fn a_sort_marks_a_pending_visual_range() {
    let b = browsing(120, Some(vec![Column::Size]), 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("V");
    b.app.press("j");
    b.app.press(",");
    b.app.press("n");
    assert_eq!(b.model.borrow().browser.marked().len(), 2, "Gringotts and Honeydukes are marked");
}

/// The title of the dialog the table opened, if one is open.
fn dialog_title(b: &Browsing) -> Option<String> {
    match &b.model.borrow().overlay {
        Some(fmc::overlay::Overlay::Dialog(dialog)) => Some(dialog.title.clone()),
        _ => None,
    }
}

/// Renaming from the table puts the caret before the extension: four backspaces take `owls`, and `hedwig` types in its
/// place. The renamed row is the cursor's, and the table lists it. Since v0.18.0.
#[test]
fn rename_from_the_table_keeps_the_extension_and_the_cursor_on_the_row() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    assert_eq!(cursor_name(&b), "owls.txt");
    b.app.press("r");
    for _ in 0..4 {
        b.app.press("backspace");
    }
    b.app.type_text("hedwig");
    b.app.press("return");
    let renamed = b.hogsmeade.join("hedwig.txt");
    assert!(b.app.wait_until(Duration::from_secs(5), || renamed.exists()), "the file is renamed");
    assert!(b.app.wait_until(Duration::from_secs(5), || row_names(&b).contains(&"hedwig.txt".to_string())));
    assert_eq!(cursor_name(&b), "hedwig.txt", "the cursor is on the renamed row");
}

/// `D` on a table row asks first, and Delete moves the row to the Trash and out of the table. Since v0.18.0.
#[test]
fn trash_from_the_table_asks_first_and_removes_the_row_once_confirmed() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    assert_eq!(cursor_name(&b), "Honeydukes.md");
    b.app.press("D");
    assert_eq!(dialog_title(&b).as_deref(), Some("Move to Trash?"));
    b.app.press("tab");
    b.app.press("return");
    let gone = b.hogsmeade.join("Honeydukes.md");
    assert!(b.app.wait_until(Duration::from_secs(5), || !gone.exists()), "the file is trashed");
    assert!(b.app.wait_until(Duration::from_secs(5), || !row_names(&b).contains(&"Honeydukes.md".to_string())));
}

/// `c` on a table row and `v` on another paste into the shown folder, not into the row's file. Since v0.18.0.
#[test]
fn paste_from_the_table_goes_into_the_shown_folder() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    b.app.press("c");
    b.app.press("k");
    assert_eq!(cursor_name(&b), "Honeydukes.md");
    b.app.press("v");
    let copy = b.hogsmeade.join("owls copy.txt");
    assert!(b.app.wait_until(Duration::from_secs(5), || copy.exists()), "the copy lands in Hogsmeade");
    assert!(b.app.wait_until(Duration::from_secs(5), || row_names(&b).contains(&"owls copy.txt".to_string())));
}

/// A mark made on a table row is the sidebar's mark, and a listing keeps it while its folder is collapsed in the
/// sidebar: the sidebar has no rows for the folder's children then. Since v0.18.0.
#[test]
fn a_mark_on_a_table_row_survives_a_listing_while_its_folder_is_collapsed() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    b.app.press("s");
    let owls = b.hogsmeade.join("owls.txt");
    assert!(b.model.borrow().browser.marked().contains(&owls), "the table's `s` marks the row");
    let root = b.hogsmeade.parent().unwrap().to_path_buf();
    let entries = crate::services::fs::list(&root, &[], &Settings::default()).unwrap();
    b.model.borrow_mut().browser.listed(&root, entries);
    assert!(b.model.borrow().browser.marked().contains(&owls), "the listing keeps the mark");
}

/// `y` on a table row copies its path, and the footer says so. Since v0.18.0.
#[test]
fn y_on_a_table_row_copies_its_path() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    b.app.press("y");
    // The test run has no system clipboard, so the notice is the copy's, or the refusal the clipboard gives.
    let message = b.model.borrow().message.clone().expect("a notice names the copy");
    assert!(
        (message.text.as_str(), message.error) == ("Copied path.", false)
            || (message.text.as_str(), message.error) == (crate::app::scroll::COPY_FAILED, true),
        "{message:?}"
    );
}

/// The copy-path rows copy the relative path (`/`-separated, from the browsed folder) or the full path fmc shows, for a
/// file, a folder without a trailing slash, a nested entry, and the marks in the tree's order. Since v0.18.0.
#[test]
fn the_copy_path_rows_name_a_file_a_folder_a_nested_entry_and_the_marks() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    // The first row is the folder Gringotts.
    {
        let m = b.model.borrow();
        assert_eq!(crate::app::write::path_text(&m, true), Some(("Hogsmeade/Gringotts".into(), 1)));
    }
    // A file: owls.txt.
    b.app.press("j");
    b.app.press("j");
    {
        let m = b.model.borrow();
        assert_eq!(crate::app::write::path_text(&m, true), Some(("Hogsmeade/owls.txt".into(), 1)));
        let full = b.hogsmeade.join("owls.txt").to_string_lossy().into_owned();
        assert_eq!(crate::app::write::path_text(&m, false), Some((full, 1)));
    }
    // A nested entry: Gringotts' key.txt, in the table Gringotts shows.
    b.app.press("k");
    b.app.press("k");
    b.app.press("return");
    assert!(b.app.wait_until(Duration::from_secs(5), || b.shown_folder_is(&b.hogsmeade.join("Gringotts"))));
    b.app.press("j");
    assert_eq!(cursor_name(&b), "key.txt");
    {
        let m = b.model.borrow();
        assert_eq!(crate::app::write::path_text(&m, true), Some(("Hogsmeade/Gringotts/key.txt".into(), 1)));
    }
    // Marks: two rows of Gringotts, one per line, in the tree's order.
    b.app.press("s");
    b.app.press("k");
    b.app.press("s");
    let m = b.model.borrow();
    assert_eq!(
        crate::app::write::path_text(&m, true),
        Some(("Hogsmeade/Gringotts/galleon.txt\nHogsmeade/Gringotts/key.txt".into(), 2)),
        "the marks, one per line"
    );
}

/// Space on a table row opens the context menu, with the copy-path rows. Since v0.18.0.
#[test]
fn space_on_a_table_row_opens_the_menu() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("space");
    assert!(matches!(b.model.borrow().overlay, Some(fmc::overlay::Overlay::Menu(_))));
}

/// A table below the browsed root leads with the `..` line, and a click on it shows the parent. The root's own table
/// has no `..` line. Since v0.19.0.
#[test]
fn the_parent_line_leads_a_table_below_the_root_and_a_click_shows_the_parent() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    assert!(matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.parent), "Hogsmeade has a parent line");
    b.app.press("tab");
    b.app.click(40, ROWS_TOP as u16);
    let root = b.model.borrow().browser.tree.root().to_path_buf();
    let shown = b.app.wait_until(
        Duration::from_secs(5),
        || matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.path == root && !folder.parent),
    );
    assert!(shown, "the `..` click shows the root, which has no parent line:\n{}", b.screen());
}

/// Each breadcrumb segment names a folder: the root for the first, then each folder down. Since v0.19.0.
#[test]
fn the_breadcrumb_names_each_folder_from_the_root_down() {
    let root = Path::new("/hogwarts");
    let path = Path::new("/hogwarts/hogsmeade/gringotts");
    assert_eq!(crumbs(root, path), ["hogwarts", "hogsmeade", "gringotts"]);
    assert_eq!(crumb_path(root, path, 0), Some(root.to_path_buf()));
    assert_eq!(crumb_path(root, path, 1), Some(PathBuf::from("/hogwarts/hogsmeade")));
    assert!(!below(root, root) && below(root, path), "only the root has no parent line");
}

/// A click on the breadcrumb's root segment shows the browsed root. Since v0.19.0.
#[test]
fn a_breadcrumb_click_shows_its_folder() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    let root_name = b.hogsmeade.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
    let screen = b.screen();
    let (y, line) = screen.lines().enumerate().find(|(_, line)| line.contains(" › ")).expect("the breadcrumb shows");
    let at = line.rfind(&root_name).expect("the root segment");
    b.app.press("tab");
    b.app.click(line[..at].chars().count() as u16, y as u16);
    let root = b.model.borrow().browser.tree.root().to_path_buf();
    let shown = b.app.wait_until(
        Duration::from_secs(5),
        || matches!(&b.model.borrow().shown, Shown::Folder(folder) if folder.path == root),
    );
    assert!(shown, "the root segment shows the root:\n{}", b.screen());
}

/// The details line names the selected row in full, with its exact size and its modified time. Since v0.19.0.
#[test]
fn the_details_line_names_the_selected_row_in_full() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.press("j");
    b.app.press("j");
    let screen = b.screen();
    assert!(screen.contains("owls.txt · 7 bytes · 0"), "the file's size and mode:\n{screen}");
    assert!(screen.contains("modified 20"), "the modified time:\n{screen}");
}

/// A listing that runs past its slow mark says it is reading, with the count it has read. Since v0.19.0.
#[test]
fn a_listing_that_runs_long_says_how_many_entries_it_has_read() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    let generation = b.model.borrow().folder_generation;
    b.model.borrow_mut().folder_load = Some(Load { path: b.hogsmeade.clone(), generation, count: 42, slow: true });
    b.paint();
    assert!(b.screen().contains("reading… 42 entries"), "{}", b.screen());
}

/// Progress and the slow mark apply to the listing they name only, so an older listing's answer changes nothing.
/// Since v0.19.0.
#[test]
fn progress_and_the_slow_mark_apply_to_their_own_listing() {
    let b = browsing(120, None, 0);
    let mut m = b.model.borrow_mut();
    m.folder_load = Some(Load { path: b.hogsmeade.clone(), generation: 7, count: 0, slow: false });
    progress(&mut m, &b.hogsmeade, 6, 256);
    slow(&mut m, &b.hogsmeade, 6);
    assert_eq!(m.folder_load.as_ref().map(|load| (load.count, load.slow)), Some((0, false)));
    progress(&mut m, &b.hogsmeade, 7, 256);
    slow(&mut m, &b.hogsmeade, 7);
    assert_eq!(m.folder_load.as_ref().map(|load| (load.count, load.slow)), Some((256, true)));
}

/// A folder that cannot be read shows its reason in place of its rows. Since v0.19.0.
#[test]
fn an_unreadable_folder_shows_its_error_in_place_of_its_rows() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    let generation = b.model.borrow().folder_generation;
    failed(&mut b.model.borrow_mut(), &b.hogsmeade, generation, "permission denied");
    b.paint();
    let screen = b.screen();
    assert!(screen.contains("permission denied") && !screen.contains("owls.txt"), "{screen}");
}

/// Two clicks on one row within the double-click time open it, as Enter does. Since v0.19.0.
#[test]
fn a_double_click_on_a_file_row_opens_it_as_enter_does() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    let owls = ROWS_TOP as u16 + 3;
    b.app.click(40, owls);
    b.app.click(40, owls);
    let opened = b.app.wait_until(
        Duration::from_secs(5),
        || matches!(&b.model.borrow().shown, Shown::Text { path, .. } if path.ends_with("owls.txt")),
    );
    assert!(opened, "the double-click opens owls.txt:\n{}", b.screen());
}

/// A click on a column's header orders the table by it, and a second click reverses it. Since v0.19.0.
#[test]
fn a_header_click_sorts_by_its_column_and_a_second_click_reverses_it() {
    let b = browsing(120, Some(vec![Column::Size]), 0);
    b.select_hogsmeade();
    b.app.press("tab");
    let header = b.header();
    // The screen column, counted in characters: the header's arrow is wider than one byte.
    let at = header[..header.find("size").expect("the size header")].chars().count() as u16;
    let line = (ROWS_TOP - 2) as u16;
    b.app.click(at, line);
    assert_eq!(b.model.borrow().folder_sort, Sort { by: SortBy::Size, desc: false });
    b.app.click(at, line);
    assert_eq!(b.model.borrow().folder_sort, Sort { by: SortBy::Size, desc: true });
}

/// The screen row of the table's `index`-th body line, where the `..` line is 0 below the root.
fn body_y(index: usize) -> u16 {
    (ROWS_TOP + index) as u16
}

/// The background the frame draws at a cell, after a paint.
fn bg_at(b: &Browsing, x: u16, y: u16) -> Color {
    b.paint();
    b.app.render().cell(u32::from(x), u32::from(y)).expect("the cell is on the screen").bg
}

/// The hover surface the palette names, as the frame draws it.
fn hover_color(b: &Browsing) -> Color {
    crate::ui::styled::color(b.model.borrow().palette().hover_bg)
}

/// A pointer over a row shades it, and no selection or focus moves: the text of the screen stays the same. Since v0.19.1.
#[test]
fn a_pointer_over_a_row_shades_it_and_moves_neither_the_selection_nor_the_focus() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    let focus = b.model.borrow().focus;
    let before = b.screen();
    b.app.hover(45, body_y(2));
    assert_eq!(bg_at(&b, 45, body_y(2)), hover_color(&b), "the row under the pointer is shaded");
    assert_eq!(b.model.borrow().focus, focus, "a motion keeps the focus");
    assert_eq!(b.screen(), before, "a motion changes no text: the selection stays where it was");
}

/// Moving from one row to the next takes the shade off the first and puts it on the second. Since v0.19.1.
#[test]
fn a_row_the_pointer_leaves_loses_its_shade_and_the_next_takes_it() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.hover(45, body_y(2));
    b.app.hover(45, body_y(3));
    assert_eq!(bg_at(&b, 45, body_y(3)), hover_color(&b), "the new row is shaded");
    assert_ne!(bg_at(&b, 45, body_y(2)), hover_color(&b), "the old row is not");
}

/// The pointer leaving the table clears its shade. Since v0.19.1.
#[test]
fn leaving_the_table_clears_its_shade() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.hover(45, body_y(2));
    assert_eq!(bg_at(&b, 45, body_y(2)), hover_color(&b));
    let line = (ROWS_TOP - 2) as u16;
    b.app.hover(5, line + 2);
    assert_ne!(bg_at(&b, 45, body_y(2)), hover_color(&b), "a pointer that left the table clears the shade");
}

/// A key clears the shade, so the keyboard's cursor is the one that shows until the pointer moves. Since v0.19.1.
#[test]
fn a_key_clears_the_shade() {
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    b.app.hover(45, body_y(2));
    b.app.press("j");
    assert_ne!(bg_at(&b, 45, body_y(2)), hover_color(&b), "the key ends the shade");
}

/// A pointer over a sortable column's name underlines it; a column the table cannot sort stays plain. Since v0.19.1.
#[test]
fn a_pointer_over_a_sortable_header_underlines_its_name() {
    let line = super::HEADER_LINE as u16;
    let b = browsing(120, None, 0);
    b.select_hogsmeade();
    b.app.press("tab");
    let header = b.header();
    let at = |word: &str| header[..header.find(word).expect(word)].chars().count() as u16;
    let underlined = |x: u16| {
        b.paint();
        let cell = b.app.render().cell(u32::from(x), u32::from(line)).expect("the header cell").clone();
        cell.attributes.contains(Attributes::UNDERLINE)
    };
    b.app.hover(at("size"), line);
    assert!(underlined(at("size")), "size sorts, so it is underlined: {header:?}");
    b.app.hover(at("permissions"), line);
    assert!(!underlined(at("permissions")), "permissions cannot sort, so it stays plain");
}
