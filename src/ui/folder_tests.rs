use fmc::diff::Mark;
use fmc::explorer::folder::{Column, Modified, Row, Sort, column_widths};
use fmc::settings::Icons;
use fmc::theme::DARK;

use super::*;

fn row(name: &str, mode: u32, size: Option<u64>) -> Row {
    Row {
        name: name.into(),
        kind: "file".into(),
        size,
        modified: Modified { secs: 0, offset: 0 },
        mode,
        owner: "hermione".into(),
        group: "gryffindor".into(),
        items: None,
    }
}

const FOLDER: u32 = 0o040755;
const FILE: u32 = 0o100644;

fn measure(text: &str) -> usize {
    text.chars().count()
}

/// The text of each piece of a line, with its cell.
fn texts(line: &[Piece]) -> Vec<(usize, &str)> {
    line.iter().map(|piece| (piece.at, piece.text.as_str())).collect()
}

fn no_marks(_: &Row) -> Option<Mark> {
    None
}

fn nothing_ignored(_: &Row) -> bool {
    false
}

fn nothing_marked(_: &Row) -> bool {
    false
}

/// The decor of a table with no git marks, no ignored rows, and no selection.
fn decor(icons: Icons) -> Decor<'static> {
    Decor {
        icons,
        mark: &no_marks,
        ignored: &nothing_ignored,
        marked: &nothing_marked,
        selected: None,
        sort: Sort::default(),
    }
}

#[test]
fn the_name_starts_after_the_inset_and_each_column_has_a_gap() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let columns = [Column::Size, Column::Owner];
    let widths = column_widths(&columns, &rows);
    let lines = lines(&rows, &columns, &widths, 60, &DARK, &decor(Icons::Nerd), &measure);
    // Size is four cells and owner eight. The name has 41 cells after the inset (2), and a column starts two cells
    // after the one before it, so size starts at 45 and owner at 51.
    assert_eq!(texts(&lines[0]), [(4, "name ↑"), (45, "size"), (51, "owner")], "the table starts ordered by name");
    assert_eq!(lines.len(), 4, "a header, a rule, and two rows");
}

#[test]
fn size_is_right_aligned_and_the_rule_is_under_the_header() {
    // "2.9 KB" is six cells wide, so "12 B" ends at the column's last cell.
    let rows = [row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(2_930))];
    let columns = [Column::Size];
    let widths = column_widths(&columns, &rows);
    let lines = lines(&rows, &columns, &widths, 40, &DARK, &decor(Icons::Nerd), &measure);
    assert_eq!(texts(&lines[2]).last(), Some(&(35, "12 B")));
    assert_eq!(texts(&lines[3]).last(), Some(&(33, "2.9 KB")));
    assert_eq!(texts(&lines[0]).last(), Some(&(35, "size")), "the header is aligned with the column's right edge");
    let rule = &lines[1][0];
    assert_eq!((rule.at, rule.text.chars().count(), rule.fg), (2, 37, DARK.border));
}

#[test]
fn the_header_is_dim_and_a_folder_is_named_with_a_slash() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor(Icons::Nerd), &measure);
    assert_eq!(lines[0][0].fg, DARK.dim);
    assert_eq!(lines[2][2].text, "Hogsmeade/");
    assert_eq!(lines[3][2].text, "owls.txt");
}

#[test]
fn an_icon_and_its_colour_are_the_trees_for_the_same_entry() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor(Icons::Nerd), &measure);
    let folder = &lines[2][1];
    assert_eq!(folder.text, format!("{} ", icon(true, false, false, "")));
    assert_eq!((folder.fg, folder.at), (DARK.folder, 2));
    let file = &lines[3][1];
    assert_eq!(file.text, format!("{} ", icon(false, false, false, "txt")));
    assert_eq!(file.fg, icon_color(false, false, "txt", &DARK));
}

#[test]
fn the_plain_set_draws_the_folder_marker_and_keeps_a_file_in_line() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor(Icons::Plain), &measure);
    assert_eq!(lines[2][1].text, "▸ ");
    assert_eq!(lines[3][1].text, "  ", "a file keeps the marker's two cells so the names line up");
    assert_eq!(lines[2][2].at, lines[3][2].at);
}

#[test]
fn an_ignored_row_is_dimmed_in_its_icon_and_name() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let ignored = |_: &Row| true;
    let decor = Decor {
        icons: Icons::Nerd,
        mark: &no_marks,
        ignored: &ignored,
        marked: &nothing_marked,
        selected: None,
        sort: Sort::default(),
    };
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor, &measure);
    assert_eq!((lines[2][1].fg, lines[2][2].fg), (DARK.ignored, DARK.ignored));
}

#[test]
fn the_name_takes_the_cells_the_columns_leave_and_is_cut_with_an_ellipsis() {
    let rows = [row("Hermione_Granger_notes.txt", FILE, Some(3))];
    let columns = [Column::Size];
    let widths = column_widths(&columns, &rows);
    // 30 cells: the size column takes four and its gap two, so the name column has 21, and two of them are the icon.
    let lines = lines(&rows, &columns, &widths, 30, &DARK, &decor(Icons::Nerd), &measure);
    let name = &lines[2][2].text;
    assert_eq!(name.chars().count(), 19, "{name:?}");
    assert!(name.ends_with('…') && name.starts_with("Hermione"), "{name:?}");
    assert_eq!(texts(&lines[2]).last(), Some(&(26, "3 B")), "the size is right-aligned in its column");
}

#[test]
fn the_git_mark_is_drawn_in_the_git_column_with_its_colour() {
    let rows = [row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(7))];
    let columns = [Column::Git];
    let widths = column_widths(&columns, &rows);
    let mark = |row: &Row| (row.name == "owls.txt").then_some(Mark { letter: "M", color: DARK.modified });
    let decor = Decor {
        icons: Icons::Nerd,
        mark: &mark,
        ignored: &nothing_ignored,
        marked: &nothing_marked,
        selected: None,
        sort: Sort::default(),
    };
    let lines = lines(&rows, &columns, &widths, 40, &DARK, &decor, &measure);
    let piece = lines[2].last().expect("the marked row has its mark");
    assert_eq!((piece.text.as_str(), piece.bold), ("M", true));
    assert_eq!(lines[3].len(), 3, "an unmarked row draws its bar, icon, and name and no git text");
}

#[test]
fn an_empty_folder_says_so_under_the_rule() {
    let lines = lines(&[], &[Column::Size], &[6], 40, &DARK, &decor(Icons::Nerd), &measure);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2][0].text, "This folder is empty.");
}

#[test]
fn the_summary_sits_at_the_inset_and_is_cut_to_the_table() {
    let line = summary("2 folders · 3 files · 4.2 KB", 20, &DARK, &measure);
    assert_eq!(texts(&line), [(2, "2 folders · 3 fi…")]);
    assert_eq!(line[0].fg, DARK.dim);
}

#[test]
fn the_selected_row_takes_the_bar_the_accent_and_the_surface() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let decor = Decor { selected: Some(1), ..decor(Icons::Nerd) };
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor, &measure);
    assert_eq!((lines[2][0].text.as_str(), lines[2][0].fg), (" ", DARK.accent));
    let selected = &lines[3];
    assert_eq!(selected[1].text, "▎", "the bar sits in the first cell");
    assert_eq!(selected[1].fg, DARK.accent);
    assert!(selected.iter().all(|piece| piece.bg == Some(DARK.row_active_bg)), "every piece takes the surface");
    assert!(
        selected[0].text.chars().all(|c| c == ' ') && selected[0].text.chars().count() == 40,
        "the surface fills the row"
    );
    assert!(lines[2].iter().all(|piece| piece.bg.is_none()), "an unselected row has no surface");
}

#[test]
fn a_marked_row_takes_a_check_in_the_bar_and_the_selection_keeps_it() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let marked = |_: &Row| true;
    let decor = Decor { marked: &marked, selected: Some(0), ..decor(Icons::Nerd) };
    let lines = lines(&rows, &[], &[], 40, &DARK, &decor, &measure);
    assert_eq!(lines[2][1].text, "✓");
    assert_eq!(lines[2][1].fg, DARK.accent_soft);
}

#[test]
fn the_header_of_the_column_the_table_is_ordered_by_takes_an_arrow() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let columns = [Column::Size, Column::Owner];
    let widths = column_widths(&columns, &rows);
    let up = Decor { sort: Sort { by: fmc::explorer::folder::SortBy::Size, desc: false }, ..decor(Icons::Nerd) };
    let rendered = lines(&rows, &columns, &widths, 60, &DARK, &up, &measure);
    assert!(texts(&rendered[0]).iter().any(|(_, text)| *text == "size ↑"), "{:?}", texts(&rendered[0]));
    let down = Decor { sort: Sort { by: fmc::explorer::folder::SortBy::Extension, desc: true }, ..decor(Icons::Nerd) };
    let rendered = lines(&rows, &columns, &widths, 60, &DARK, &down, &measure);
    assert_eq!(texts(&rendered[0]).iter().filter(|(_, text)| text.contains('↓')).count(), 0, "owner is not a sort");
    let name = Decor { sort: Sort { by: fmc::explorer::folder::SortBy::Name, desc: true }, ..decor(Icons::Nerd) };
    let rendered = lines(&rows, &columns, &widths, 60, &DARK, &name, &measure);
    assert_eq!(rendered[0][0].text, "name ↓", "a name sort marks the name header");
}
