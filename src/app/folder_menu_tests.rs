//! The folder menu through the model and the key path and the mouse: `Space` on the table's `..` line, a right press on the
//! table's empty area, a right press on a row, and a right press on the sidebar's empty area. The menu's folder acts run on
//! the folder it was opened on. Every folder is made in a temporary folder. Since v0.19.0.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use fmc::layout::tier;
use fmc::overlay::Overlay;
use fmc::settings::Settings;
use opentui::testing::TestApp;
use tempfile::TempDir;

use super::super::*;
use crate::app::reader::Shown;
use crate::ui::menu;
use crate::ui::tree::LIST_TOP;

const RIGHT: MouseEventKind = MouseEventKind::Down(MouseButton::Right);

struct Browsing {
    app: TestApp,
    model: Rc<RefCell<Model>>,
    ui: Rc<RefCell<Ui>>,
    root: PathBuf,
    _dir: TempDir,
}

/// A folder `Hogsmeade` with an owl file in it, beside `zz.txt`, browsed on a 120 by 40 screen. The table shows
/// `Hogsmeade`, with the cursor on its first row, so the `..` line is one key up.
fn browsing() -> Browsing {
    browsing_in(120, 40, &["owls.txt".to_string()])
}

/// A folder `Hogsmeade` holding `files`, beside `zz.txt`, browsed on a `columns` by `rows` screen, the table shown with
/// the cursor on its first row.
fn browsing_in(columns: u16, rows: u16, files: &[String]) -> Browsing {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir(root.join("Hogsmeade")).unwrap();
    for name in files {
        fs::write(root.join("Hogsmeade").join(name), "Hedwig\n").unwrap();
    }
    fs::write(root.join("zz.txt"), "Langdon\n").unwrap();
    let app = TestApp::new(columns, rows);
    let model = Rc::new(RefCell::new(new_model(app.app(), root.clone(), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    wire_mouse(&model, &ui);
    capture::wire(app.app(), &model, &ui);
    {
        let (model, ui) = (model.clone(), ui.clone());
        app.app().on_message(move |cx, event: &Event| {
            {
                let mut m = model.borrow_mut();
                let u = ui.borrow();
                tree::apply(&mut m, &u, event);
            }
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
        });
    }
    let browsing = Browsing { app, model, ui, root, _dir: dir };
    let entries = crate::services::fs::list(&browsing.root, &[], &Settings::default()).unwrap();
    {
        let mut m = browsing.model.borrow_mut();
        m.browser.listed(&browsing.root, entries);
        m.browser.select(&browsing.root.join("zz.txt"));
    }
    paint(browsing.app.app(), &mut browsing.model.borrow_mut(), &mut browsing.ui.borrow_mut());
    // A frame lays the panes out, so a press lands on the widget it is over.
    browsing.app.render();
    // Moving onto the folder previews it after the debounce, which shows its table.
    browsing.app.press("k");
    browsing.app.advance(Duration::from_millis(150));
    let shown = browsing.app.wait_until(Duration::from_secs(5), || {
        matches!(&browsing.model.borrow().shown, Shown::Folder(folder) if folder.path == browsing.root.join("Hogsmeade"))
    });
    assert!(shown, "the table shows Hogsmeade");
    // The table's pane is laid out once it shows, so a press on it finds the widget.
    browsing.app.render();
    browsing
}

/// The labels of the menu that is open, or none when no menu is.
fn menu_labels(b: &Browsing) -> Vec<String> {
    match &b.model.borrow().overlay {
        Some(Overlay::Menu(menu)) => menu.items().iter().map(|item| item.label.clone()).collect(),
        _ => Vec::new(),
    }
}

/// Whether the menu that is open is the folder menu, which acts on a folder rather than a row.
fn folder_menu_open(b: &Browsing) -> bool {
    matches!(&b.model.borrow().overlay_task, Some(write::Task::Folder { .. }))
}

/// The screen row of the table's first row: the header, its rule, and the `..` line sit above it.
fn first_row() -> u16 {
    folder::ROWS_TOP as u16 + 1
}

#[test]
fn space_on_the_parent_line_opens_the_folder_menu_for_the_table() {
    let b = browsing();
    b.app.press("tab");
    b.app.press("k");
    assert_eq!(
        folder::hit(&b.model.borrow(), folder::ROWS_TOP as u16),
        folder::Hit::Parent,
        "the table has a `..` line"
    );
    b.app.press("space");
    assert!(folder_menu_open(&b), "Space on `..` opens the folder menu");
    let labels = menu_labels(&b);
    assert!(labels.contains(&"Select all".to_string()) && labels.contains(&"Sort by name".to_string()), "{labels:?}");
    assert!(labels.contains(&"Copy Relative Path".to_string()), "{labels:?}");
}

#[test]
fn a_right_press_below_the_table_rows_opens_the_folder_menu_for_the_shown_folder() {
    let b = browsing();
    b.app.mouse(RIGHT, 40, 30);
    assert!(folder_menu_open(&b), "the empty area opens the folder menu");
    match &b.model.borrow().overlay_task {
        Some(write::Task::Folder { folder, .. }) => assert_eq!(folder, &b.root.join("Hogsmeade")),
        other => panic!("the folder menu acts on the shown folder, got {other:?}"),
    }
}

#[test]
fn a_right_press_on_a_row_selects_it_and_opens_the_row_menu() {
    let b = browsing();
    b.app.press("tab");
    b.app.press("j");
    b.app.mouse(RIGHT, 40, first_row());
    assert!(!folder_menu_open(&b), "a row opens the row's menu");
    assert!(menu_labels(&b).contains(&"Copy Relative Path".to_string()), "{:?}", menu_labels(&b));
    assert_eq!(folder_cursor(&b), Some(ROWS_LINE + 1), "the right press selects the row it was on");
}

#[test]
fn a_right_press_below_the_sidebar_rows_opens_the_folder_menu_for_the_root() {
    let b = browsing();
    b.app.mouse(RIGHT, 5, 30);
    assert!(folder_menu_open(&b), "the sidebar's empty area opens the folder menu");
    let labels = menu_labels(&b);
    assert!(labels.iter().any(|label| label.ends_with("dotfiles")), "the sidebar's menu offers dotfiles: {labels:?}");
    assert!(!labels.iter().any(|label| label.starts_with("Sort by")), "and not the table's sorts");
    match &b.model.borrow().overlay_task {
        Some(write::Task::Folder { folder, .. }) => assert_eq!(folder, &b.root),
        other => panic!("the sidebar's menu acts on the browsed root, got {other:?}"),
    }
}

#[test]
fn new_file_from_the_folder_menu_makes_it_in_the_shown_folder() {
    let b = browsing();
    b.app.press("tab");
    b.app.press("k");
    b.app.press("space");
    // The first row is New file.
    b.app.press("return");
    for key in "wand.txt".chars() {
        b.app.press(&key.to_string());
    }
    b.app.press("return");
    let made = b.app.wait_until(Duration::from_secs(5), || b.root.join("Hogsmeade/wand.txt").exists());
    assert!(made, "the new file lands in the folder the menu was opened on");
    assert!(!b.root.join("wand.txt").exists(), "and not in the browsed root");
}

/// With no clipboard, Paste is dimmed in the folder menu, so the keys skip it, and the sidebar's menu offers no sorts.
/// Since v0.19.0.
#[test]
fn paste_is_dimmed_without_a_clipboard_and_the_sidebar_menu_has_no_sorts() {
    let b = browsing();
    b.app.press("tab");
    b.app.press("k");
    b.app.press("space");
    let paste = match &b.model.borrow().overlay {
        Some(Overlay::Menu(menu)) => menu.items().iter().find(|item| item.label == "Paste").map(|item| item.enabled),
        _ => None,
    };
    assert_eq!(paste, Some(false), "Paste cannot apply with an empty clipboard");
    b.app.press("escape");
    b.app.mouse(RIGHT, 5, 30);
    assert!(!menu_labels(&b).iter().any(|label| label.starts_with("Sort by")));
}

/// The screen line of the table's cursor.
fn folder_cursor(b: &Browsing) -> Option<u16> {
    folder::cursor_line(&b.model.borrow())
}

/// The screen line of the table's first line, the `..` line.
const ROWS_LINE: u16 = folder::ROWS_TOP as u16;

/// The screen column of a table row's name on a `columns` screen: the sidebar's width, the reader's border, then the
/// table's inset and the row's lead, which the table draws four cells in.
fn name_column(b: &Browsing, columns: u16) -> u16 {
    layout::width(&b.model.borrow(), columns) + 1 + 4
}

#[test]
fn space_on_a_table_row_opens_the_menu_beside_the_row_at_80_columns() {
    let b = browsing_in(80, 40, &["owls.txt".to_string()]);
    b.app.press("tab");
    b.app.press("space");
    assert!(menu_labels(&b).contains(&"Copy Relative Path".to_string()), "the row menu opens: {:?}", menu_labels(&b));
    assert_eq!(b.model.borrow().overlay_at, (name_column(&b, 80), first_row()));
}

#[test]
fn space_on_a_table_row_opens_the_menu_beside_the_row_at_140_columns() {
    let b = browsing_in(140, 40, &["owls.txt".to_string()]);
    b.app.press("tab");
    b.app.press("space");
    assert!(menu_labels(&b).contains(&"Copy Relative Path".to_string()), "the row menu opens: {:?}", menu_labels(&b));
    let at = b.model.borrow().overlay_at;
    assert_eq!(at, (name_column(&b, 140), first_row()));
    assert!(at.0 > layout::width(&b.model.borrow(), 140), "the menu is past the sidebar, not over it");
}

/// A table of 60 files with the cursor on its last row sits near the bottom of the screen: the menu flips above the row
/// and stays on the screen, at 80 and at 140 columns.
#[test]
fn a_menu_on_a_bottom_row_flips_above_the_row_and_stays_on_the_screen() {
    for columns in [80, 140] {
        let files: Vec<String> = (0..60).map(|n| format!("owl-{n:02}.txt")).collect();
        let b = browsing_in(columns, 40, &files);
        b.app.press("tab");
        b.app.press("G");
        b.app.render();
        b.app.press("space");
        let line = folder_cursor(&b).expect("the table shows the cursor's row");
        assert!(line >= 30, "the cursor's row is near the bottom: {line}");
        let model = b.model.borrow();
        let Some(Overlay::Menu(open)) = &model.overlay else { panic!("the row menu is open at {columns} columns") };
        let rect = menu::frame(open.window(), model.overlay_at, (columns, 40), tier(columns));
        assert_eq!(model.overlay_at, (name_column(&b, columns), line), "anchored at the row at {columns} columns");
        assert!(rect.y + rect.height <= line, "the menu sits above its row at {columns} columns: {rect:?} row {line}");
        assert!(rect.x + rect.width <= columns, "the menu stays on the screen at {columns} columns: {rect:?}");
    }
}

#[test]
fn space_on_a_sidebar_row_opens_the_menu_at_that_row() {
    let b = browsing();
    b.app.press("space");
    assert!(!menu_labels(&b).is_empty(), "the sidebar's row menu opens");
    let model = b.model.borrow();
    let row = model.browser.selected_index().saturating_sub(model.browser.top());
    assert_eq!(model.overlay_at, (2, LIST_TOP + row as u16), "the sidebar's menu opens at its row, not the table's");
}
