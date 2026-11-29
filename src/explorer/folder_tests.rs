use super::*;

/// A row with the fields the tests vary; the time is 2023-11-14 22:13 UTC.
fn row(name: &str, kind: &str, size: Option<u64>, mode: u32, owner: &str, items: Option<usize>) -> Row {
    Row {
        name: name.into(),
        kind: kind.into(),
        size,
        modified: Modified { secs: 1_700_000_000, offset: 0 },
        mode,
        owner: owner.into(),
        group: "hogwarts".into(),
        items,
    }
}

/// Folders and files named for Harry Potter and Dan Brown.
fn sample() -> Vec<Row> {
    vec![
        row("Hogwarts", "folder", None, 0o040755, "dumbledore", Some(12)),
        row("Gringotts", "folder", None, 0o040700, "dumbledore", Some(ITEMS_CAP)),
        row("The Da Vinci Code.epub", "epub", Some(1_280), 0o100644, "langdon", None),
        row("README.md", "md", Some(2_048), 0o100644, "langdon", None),
    ]
}

#[test]
fn sizes_read_in_the_binary_units_and_a_folder_is_blank() {
    let file = row("owl.bin", "bin", Some(1_280), 0o100644, "hedwig", None);
    assert_eq!(cell(&file, Column::Size), "1.3 KB");
    let empty = row("empty", "file", Some(0), 0o100644, "hedwig", None);
    assert_eq!(cell(&empty, Column::Size), "0 B");
    let folder = row("Hogwarts", "folder", None, 0o040755, "hedwig", None);
    assert_eq!(cell(&folder, Column::Size), "");
}

#[test]
fn modified_is_local_time_in_one_fixed_format() {
    let at = |secs, offset| modified_text(Modified { secs, offset });
    assert_eq!(at(0, 0), "1970-01-01 00:00");
    assert_eq!(at(1_700_000_000, 0), "2023-11-14 22:13");
    assert_eq!(at(1_700_000_000, 25_200), "2023-11-15 05:13", "a zone ahead moves the day");
    assert_eq!(at(1_700_000_000, -18_000), "2023-11-14 17:13", "a zone behind moves the hour back");
    assert_eq!(at(1_709_164_800, 0), "2024-02-29 00:00", "a leap day");
    assert_eq!(at(-86_400, 0), "1969-12-31 00:00", "a time before the epoch");
}

#[test]
fn permissions_read_like_ls() {
    assert_eq!(permissions(0o040755), "drwxr-xr-x");
    assert_eq!(permissions(0o100644), "-rw-r--r--");
    assert_eq!(permissions(0o120777), "lrwxrwxrwx");
    assert_eq!(permissions(0o010644), "prw-r--r--");
    assert_eq!(permissions(0o104755), "-rwsr-xr-x", "setuid in an executable owner slot");
    assert_eq!(permissions(0o102640), "-rw-r-S---", "setgid over a slot without execute");
    assert_eq!(permissions(0o041777), "drwxrwxrwt", "sticky on an executable other slot");
    assert_eq!(permissions(0o041776), "drwxrwxrwT", "sticky on a non-executable other slot");
}

#[test]
fn items_count_and_cap_at_a_thousand_plus() {
    assert_eq!(items_text(None), "");
    assert_eq!(items_text(Some(0)), "0");
    assert_eq!(items_text(Some(1_000)), "1000");
    assert_eq!(items_text(Some(ITEMS_CAP)), "1000+");
}

#[test]
fn a_column_names_the_setting_and_the_header() {
    let names: Vec<&str> = Column::ALL.iter().map(|column| column.name()).collect();
    assert_eq!(names, ["git", "size", "modified", "permissions", "owner", "group", "kind", "items"]);
}

#[test]
fn a_name_in_settings_is_its_column_and_any_other_text_is_none() {
    assert_eq!(Column::named("permissions"), Some(Column::Permissions));
    assert_eq!(Column::named("git"), Some(Column::Git));
    assert_eq!(Column::named("Size"), None, "the names are lowercase, as the schema lists them");
    assert_eq!(Column::named("name"), None, "the name column is always first and is not a setting");
}

#[test]
fn column_widths_take_the_widest_cell_or_the_header() {
    let rows = sample();
    let columns = [Column::Size, Column::Modified, Column::Permissions, Column::Owner];
    assert_eq!(column_widths(&columns, &rows), [6, 16, 11, 10], "the header `permissions` is eleven cells");
    assert_eq!(column_widths(&[Column::Items], &rows), [5], "the header `items` is wider than `1000+`");
}

#[test]
fn a_row_at_forty_columns_keeps_the_name_sixteen_cells() {
    let rows = sample();
    let columns = [Column::Size, Column::Modified, Column::Permissions, Column::Owner];
    // Size takes 8 cells with its gap and modified 18 more; at 40 cells, less the inset and right cell, the name would
    // keep 11 of them with modified, so modified drops.
    assert_eq!(fitted(&columns, &rows, 40), [Column::Size]);
}

#[test]
fn a_row_at_sixty_columns_drops_the_owner_first() {
    let rows = sample();
    let columns = [Column::Size, Column::Modified, Column::Permissions, Column::Owner];
    assert_eq!(fitted(&columns, &rows, 60), [Column::Size, Column::Modified, Column::Permissions]);
}

#[test]
fn a_row_at_a_hundred_columns_keeps_every_column() {
    let rows = sample();
    let columns = [Column::Size, Column::Modified, Column::Permissions, Column::Owner];
    assert_eq!(fitted(&columns, &rows, 100), columns);
}

#[test]
fn a_name_keeps_its_minimum_before_a_column_fits() {
    // The inset and the right cell take three, and a column takes its width and a gap of two.
    assert_eq!(fit(&[9], 29), 0, "fifteen cells would be left for the name");
    assert_eq!(fit(&[9], 30), 1, "sixteen cells are left");
    assert_eq!(fit(&[], 80), 0);
}

#[test]
fn the_summary_counts_folders_and_files_and_sums_the_files() {
    // The sample's files are 1,280 and 2,048 bytes: 3.3 KB in the binary units the reader uses.
    assert_eq!(summary(&sample(), 0), "2 folders · 2 files · 3.3 KB");
    assert_eq!(summary(&sample(), 1), "2 folders · 2 files · 3.3 KB · 1 hidden");
}

#[test]
fn the_summary_is_singular_for_one_and_says_zero_for_none() {
    let folder = row("Hogwarts", "folder", None, 0o040755, "dumbledore", None);
    assert_eq!(summary(&[folder], 0), "1 folder · 0 files · 0 B");
    assert_eq!(summary(&[], 0), "0 folders · 0 files · 0 B");
}
