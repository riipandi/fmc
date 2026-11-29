use fmc::diff::Mark;
use fmc::explorer::folder::{Column, Details, Modified, Row, Sort, SortBy, column_widths};
use fmc::settings::Icons;
use fmc::theme::DARK;

use super::*;

fn row(name: &str, mode: u32, size: Option<u64>) -> Row {
    Row {
        name: name.into(),
        kind: "file".into(),
        size,
        modified: Modified { secs: 0, offset: 0 },
        created: None,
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

/// The decor of a table with no git state, no ignored rows, and no selection.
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

/// The table's lines for `rows` in a pane `width` cells wide, with the given columns and no `..` line or note.
fn draw(rows: &[Row], columns: &[Column], width: usize, decor: &Decor<'_>) -> Vec<Vec<Piece>> {
    let widths = column_widths(columns, rows);
    let refs: Vec<&Row> = rows.iter().collect();
    lines(&refs, false, Fit { columns, widths: &widths, width }, None, &DARK, decor, &measure)
}

#[test]
fn the_name_starts_after_the_inset_and_each_column_has_a_gap() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let columns = [Column::Size, Column::Owner];
    let lines = draw(&rows, &columns, 60, &decor(Icons::Nerd));
    // Size is four cells and owner eight. The name has 41 cells after the inset (2), and a column starts two cells
    // after the one before it, so size starts at 45 and owner at 51.
    assert_eq!(texts(&lines[0]), [(4, "name ↑"), (45, "size"), (51, "owner")], "the table starts ordered by name");
    assert_eq!(lines.len(), 4, "a header, a rule, and two rows");
}

#[test]
fn size_is_right_aligned_and_the_rule_is_under_the_header() {
    // "2.9 KB" is six cells wide, so "12 B" ends at the column's last cell.
    let rows = [row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(2_930))];
    let lines = draw(&rows, &[Column::Size], 40, &decor(Icons::Nerd));
    assert_eq!(texts(&lines[2]).last(), Some(&(35, "12 B")));
    assert_eq!(texts(&lines[3]).last(), Some(&(33, "2.9 KB")));
    assert_eq!(texts(&lines[0]).last(), Some(&(35, "size")), "the header is aligned with the column's right edge");
    let rule = &lines[1][0];
    assert_eq!(
        (rule.at, rule.text.chars().count(), rule.fg),
        (0, 41, DARK.border),
        "one cell past the table: the bar's column"
    );
}

#[test]
fn the_rule_spans_the_panel_at_every_width_and_the_header_keeps_its_inset() {
    let rows = [row("owls.txt", FILE, Some(12))];
    for width in [40, 80, 140] {
        let lines = draw(&rows, &[Column::Size], width, &decor(Icons::Nerd));
        let rule = &lines[1][0];
        assert_eq!((rule.at, rule.text.chars().count()), (0, width + 1), "the rule at {width}");
        assert_eq!(lines[0][0].at, INSET + LEAD, "the header's name keeps the inset at {width}");
    }
}

#[test]
fn the_header_is_dim_and_a_folder_is_named_with_a_slash() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = draw(&rows, &[], 40, &decor(Icons::Nerd));
    assert_eq!(lines[0][0].fg, DARK.dim);
    assert_eq!(lines[2][2].text, "Hogsmeade/");
    assert_eq!(lines[3][2].text, "owls.txt");
}

#[test]
fn an_icon_and_its_colour_are_the_trees_for_the_same_entry() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let lines = draw(&rows, &[], 40, &decor(Icons::Nerd));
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
    let lines = draw(&rows, &[], 40, &decor(Icons::Plain));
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
    let lines = draw(&rows, &[], 40, &decor);
    assert_eq!((lines[2][1].fg, lines[2][2].fg), (DARK.ignored, DARK.ignored));
}

#[test]
fn the_name_takes_the_cells_the_columns_leave_and_is_cut_in_the_middle() {
    let rows = [row("Hermione_Granger_notes.txt", FILE, Some(3))];
    // 30 cells: the size column takes four and its gap two, so the name column has 21, and two of them are the icon.
    let lines = draw(&rows, &[Column::Size], 30, &decor(Icons::Nerd));
    let name = &lines[2][2].text;
    assert_eq!(name.chars().count(), 19, "{name:?}");
    assert!(name.contains('…') && name.starts_with("Hermione") && name.ends_with("notes.txt"), "{name:?}");
    assert_eq!(texts(&lines[2]).last(), Some(&(26, "3 B")), "the size is right-aligned in its column");
}

#[test]
fn a_git_state_colours_the_name_and_leaves_no_column_text() {
    let rows = [row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(7))];
    let mark = |row: &Row| (row.name == "owls.txt").then_some(Mark { letter: "M", color: DARK.modified });
    let decor = Decor { mark: &mark, ..decor(Icons::Nerd) };
    let lines = draw(&rows, &[Column::Size], 40, &decor);
    assert_eq!(lines[2][2].fg, DARK.modified, "the changed row's name takes the mark's colour");
    assert_eq!(lines[3][2].fg, DARK.text, "an unchanged row keeps the text colour");
    assert_eq!(lines[2].len(), 4, "the bar, the icon, the name, and the size; no git text");
}

#[test]
fn the_parent_line_leads_the_table_as_two_dots_with_no_icon() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let widths = column_widths(&[], &rows);
    let refs: Vec<&Row> = rows.iter().collect();
    let lines = lines(
        &refs,
        true,
        Fit { columns: &[], widths: &widths, width: 40 },
        None,
        &DARK,
        &decor(Icons::Nerd),
        &measure,
    );
    assert_eq!(lines.len(), 4, "the header, the rule, the `..` line, and the row");
    assert_eq!(texts(&lines[2]), [(0, " "), (4, "..")], "the name column, with no icon before it");
    assert_eq!(lines[2][1].fg, DARK.dim);
    assert_eq!(lines[3][2].text, "owls.txt", "the rows follow the `..` line");
}

#[test]
fn the_selected_parent_line_takes_the_bar_and_the_accent() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let widths = column_widths(&[], &rows);
    let decor = Decor { selected: Some(0), ..decor(Icons::Nerd) };
    let refs: Vec<&Row> = rows.iter().collect();
    let lines = lines(&refs, true, Fit { columns: &[], widths: &widths, width: 40 }, None, &DARK, &decor, &measure);
    assert_eq!(lines[2][1].text, "▎");
    assert_eq!(lines[2][2].fg, DARK.accent);
    assert!(lines[2].iter().all(|piece| piece.bg == Some(DARK.row_active_bg)), "the surface fills the parent line");
}

#[test]
fn an_empty_folder_shows_the_note_under_the_rule() {
    let note = ("Empty folder · a new file · A new folder", DARK.muted);
    let widths = [6];
    let lines = lines(
        &[],
        false,
        Fit { columns: &[Column::Size], widths: &widths, width: 40 },
        Some(note),
        &DARK,
        &decor(Icons::Nerd),
        &measure,
    );
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2][0].text, "Empty folder · a new file · A new folder");
    assert_eq!(lines[2][0].fg, DARK.muted);
}

#[test]
fn an_unreadable_folder_shows_its_error_in_the_note_line() {
    let note = ("permission denied", DARK.error);
    let lines = lines(
        &[],
        true,
        Fit { columns: &[], widths: &[], width: 40 },
        Some(note),
        &DARK,
        &decor(Icons::Nerd),
        &measure,
    );
    assert_eq!(lines.len(), 4, "the header, the rule, the `..` line, and the note");
    assert_eq!((lines[3][0].text.as_str(), lines[3][0].fg), ("permission denied", DARK.error));
}

#[test]
fn the_summary_sits_at_the_inset_and_is_cut_to_the_table() {
    let line = summary("2 folders · 3 files · 4.2 KB", 20, &DARK, &measure);
    assert_eq!(texts(&line), [(2, "2 folders · 3 fi…")]);
    assert_eq!(line[0].fg, DARK.dim);
}

/// A file's details as the table reads them: a name, its size, its mode, and its two times.
fn file_details() -> Details {
    Details {
        name: "Half-Blood Prince.txt".into(),
        bytes: Some("819\u{2009}237 bytes".into()),
        mode: "0644".into(),
        created: Some("created 2026-11-06 09:00".into()),
        modified: "modified 2026-11-06 09:00".into(),
    }
}

/// The details block's two lines at `width`, as their text.
fn detail_text(detail: &Details, width: usize) -> [String; 2] {
    let [name, times] = details(Some(detail), width, &DARK, &measure);
    [name, times].map(|line| line.iter().map(|piece| piece.text.as_str()).collect())
}

#[test]
fn the_details_block_is_two_dim_lines_and_nothing_is_cut_at_80_or_140() {
    let [name, times] = details(Some(&file_details()), 140, &DARK, &measure);
    assert_eq!(texts(&name), [(2, "Half-Blood Prince.txt · 819\u{2009}237 bytes · 0644")]);
    assert_eq!(texts(&times), [(2, "created 2026-11-06 09:00 · modified 2026-11-06 09:00")]);
    assert!(name[0].fg == DARK.dim && times[0].fg == DARK.dim, "both lines are dim");
    assert_eq!(detail_text(&file_details(), 80), detail_text(&file_details(), 140), "80 fits what 140 does");
}

#[test]
fn the_fields_drop_created_then_mode_then_size_and_the_name_is_cut_last() {
    let detail = file_details();
    assert_eq!(detail_text(&detail, 60)[1], "created 2026-11-06 09:00 · modified 2026-11-06 09:00");
    // At 40 columns the times lose `created`, and the name's line loses the mode first.
    let [name, times] = detail_text(&detail, 40);
    assert_eq!(name, "Half-Blood Prince.txt · 819\u{2009}237 bytes");
    assert_eq!(times, "modified 2026-11-06 09:00");
    // At 30 columns the size goes too, and the name stays whole.
    assert_eq!(detail_text(&detail, 30)[0], "Half-Blood Prince.txt");
}

#[test]
fn a_name_too_long_for_its_line_is_cut_in_the_middle_and_keeps_its_extension() {
    let [name, _] = detail_text(&file_details(), 16);
    assert!(name.contains('…') && name.ends_with(".txt"), "{name}");
    assert_eq!(name.chars().count(), 13, "the table's room is 16 less the inset and the right margin");
}

#[test]
fn a_missing_row_leaves_two_empty_lines_so_the_table_keeps_its_height() {
    assert!(details(None, 80, &DARK, &measure).iter().all(Vec::is_empty));
}

#[test]
fn a_dimmed_table_keeps_its_text_in_the_dim_colour_and_loses_its_selection() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let decor = Decor { selected: Some(0), ..decor(Icons::Nerd) };
    let mut lines = draw(&rows, &[Column::Size], 40, &decor);
    dim(&mut lines, &DARK);
    assert!(lines.iter().flatten().all(|piece| piece.fg == DARK.dim && piece.bg.is_none() && !piece.bold));
}

#[test]
fn the_selected_row_takes_the_bar_the_accent_and_the_surface() {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12))];
    let decor = Decor { selected: Some(1), ..decor(Icons::Nerd) };
    let lines = draw(&rows, &[], 40, &decor);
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
    let lines = draw(&rows, &[], 40, &decor);
    assert_eq!(lines[2][1].text, "✓");
    assert_eq!(lines[2][1].fg, DARK.accent_soft);
}

#[test]
fn the_header_of_the_column_the_table_is_ordered_by_takes_an_arrow() {
    let rows = [row("owls.txt", FILE, Some(12))];
    let columns = [Column::Size, Column::Owner];
    let up = Decor { sort: Sort { by: SortBy::Size, desc: false }, ..decor(Icons::Nerd) };
    let rendered = draw(&rows, &columns, 60, &up);
    assert!(texts(&rendered[0]).iter().any(|(_, text)| *text == "size ↑"), "{:?}", texts(&rendered[0]));
    let down = Decor { sort: Sort { by: SortBy::Extension, desc: true }, ..decor(Icons::Nerd) };
    let rendered = draw(&rows, &columns, 60, &down);
    assert_eq!(texts(&rendered[0]).iter().filter(|(_, text)| text.contains('↓')).count(), 0, "owner is not a sort");
    let name = Decor { sort: Sort { by: SortBy::Name, desc: true }, ..decor(Icons::Nerd) };
    let rendered = draw(&rows, &columns, 60, &name);
    assert_eq!(rendered[0][0].text, "name ↓", "a name sort marks the name header");
}

#[test]
fn a_header_click_names_the_name_or_the_column_under_it() {
    let columns = [Column::Size, Column::Owner];
    let widths = [4, 8];
    let fit = Fit { columns: &columns, widths: &widths, width: 60 };
    // The name takes 41 cells from the inset; size starts at 45 and owner at 51, as the header test above pins.
    assert_eq!(header_at(fit, 2), Some(HeaderCell::Name));
    assert_eq!(header_at(fit, 45), Some(HeaderCell::Column(Column::Size)));
    assert_eq!(header_at(fit, 48), Some(HeaderCell::Column(Column::Size)), "the column's last cell");
    assert_eq!(header_at(fit, 44), None, "the gap between the name and size");
    assert_eq!(header_at(fit, 52), Some(HeaderCell::Column(Column::Owner)));
}

#[test]
fn a_long_name_is_cut_in_the_middle_and_keeps_its_extension() {
    assert_eq!(fit_middle("marauders-mary-notes.md", 30, &measure), "marauders-mary-notes.md");
    let cut = fit_middle("marauders-mary-hermione-notes.md", 20, &measure);
    assert_eq!(measure(&cut), 20, "{cut:?}");
    assert!(cut.starts_with("marauders-") && cut.ends_with("notes.md") && cut.contains('…'), "{cut:?}");
    assert_eq!(fit_middle("Gringotts", 4, &measure), "Gr…s", "no extension: the end keeps half the cells");
    assert_eq!(fit_middle("Gringotts", 0, &measure), "");
}

/// The rows of a folder and two files, with the header and the rule, as a table of `width` cells draws them.
fn three_rows(width: usize) -> Vec<Vec<Piece>> {
    let rows = [row("Hogsmeade", FOLDER, None), row("owls.txt", FILE, Some(12)), row("vault.txt", FILE, Some(2_930))];
    draw(&rows, &[Column::Size, Column::Owner], width, &decor(Icons::Nerd))
}

/// The fit of a table with `columns` and `widths` in a pane `width` cells wide.
fn fit_of<'a>(columns: &'a [Column], widths: &'a [usize], width: usize) -> Fit<'a> {
    Fit { columns, widths, width }
}

/// A column's header cell, read from the table's own spans.
fn header_at_column(fit: Fit<'_>, column: Column) -> usize {
    let (_, placed) = spans(fit.columns, fit.widths, fit.width);
    placed.iter().find(|&&(placed, ..)| placed == column).map_or(0, |&(_, start, _)| start)
}

#[test]
fn a_row_under_the_pointer_takes_the_hover_surface_and_the_selected_row_keeps_its_own() {
    let columns = [Column::Size, Column::Owner];
    let widths = [7, 8];
    let mut lines = three_rows(60);
    hover(&mut lines, Under::Line(3), 2..5, Some(2), fit_of(&columns, &widths, 60), &|_| true, &DARK);
    assert_eq!(lines[3][0].bg, Some(DARK.hover_bg), "the hovered row is shaded");
    assert_eq!(lines[3][0].at, 0, "the shade starts at the table's left edge");
    assert!(lines[3].iter().skip(1).all(|piece| piece.bg == Some(DARK.hover_bg)), "every piece takes the surface");
    // The selected row is the one `lines` gives its own surface; a hover on it adds nothing.
    let mut selected = three_rows(60);
    for piece in selected[2].iter_mut() {
        piece.bg = Some(DARK.row_active_bg);
    }
    hover(&mut selected, Under::Line(2), 2..5, Some(2), fit_of(&columns, &widths, 60), &|_| true, &DARK);
    assert!(selected[2].iter().all(|piece| piece.bg == Some(DARK.row_active_bg)), "the selected row keeps its surface");
}

#[test]
fn the_header_underlines_a_name_or_a_sortable_column_and_no_other() {
    let columns = [Column::Size, Column::Owner];
    let widths = [7, 8];
    let fit = fit_of(&columns, &widths, 60);
    let underlined = |lines: &[Vec<Piece>]| lines[0].iter().map(|piece| piece.underline).collect::<Vec<_>>();
    let size_at = header_at_column(fit, Column::Size);
    let mut lines = three_rows(60);
    hover(&mut lines, Under::Header(size_at), 2..5, None, fit, &|column| column == Column::Size, &DARK);
    assert_eq!(underlined(&lines), [false, true, false], "size is underlined, the name and owner are not");
    let mut lines = three_rows(60);
    hover(&mut lines, Under::Header(size_at), 2..5, None, fit, &|_| false, &DARK);
    assert_eq!(underlined(&lines), [false, false, false], "a column that cannot sort is not underlined");
    let mut lines = three_rows(60);
    hover(&mut lines, Under::Header(INSET + 2), 2..5, None, fit, &|_| false, &DARK);
    assert_eq!(underlined(&lines), [true, false, false], "the name always sorts");
}

#[test]
fn the_rule_and_a_text_line_do_not_hover() {
    let columns = [Column::Size, Column::Owner];
    let widths = [7, 8];
    let fit = fit_of(&columns, &widths, 60);
    let mut lines = three_rows(60);
    lines.push(vec![Piece::new(INSET, "2 folders · 3 files", DARK.dim)]);
    hover(&mut lines, Under::Line(1), 2..5, None, fit, &|_| true, &DARK);
    hover(&mut lines, Under::Line(5), 2..5, None, fit, &|_| true, &DARK);
    assert_eq!(lines[1][0].bg, None, "the rule does not hover");
    assert_eq!(lines[5][0].bg, None, "a text line does not hover");
}

#[test]
fn the_blank_space_below_the_lines_takes_the_hover_surface() {
    let columns = [Column::Size, Column::Owner];
    let widths = [7, 8];
    let mut lines = three_rows(60);
    let below = lines.len() + 2;
    hover(&mut lines, Under::Line(below), 2..5, None, fit_of(&columns, &widths, 60), &|_| true, &DARK);
    assert_eq!(lines.len(), below + 1, "the blank line is added where the pointer rests");
    assert_eq!(lines[below][0].bg, Some(DARK.hover_bg));
    assert_eq!(lines[below][0].text.chars().count(), 60, "it spans the table");
}
