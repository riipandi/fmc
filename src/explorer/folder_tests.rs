use super::*;

/// A row with the fields the tests vary; the time is 2023-11-14 22:13 UTC.
fn row(name: &str, kind: &str, size: Option<u64>, mode: u32, owner: &str, items: Option<usize>) -> Row {
    Row {
        name: name.into(),
        kind: kind.into(),
        size,
        modified: Modified { secs: 1_700_000_000, offset: 0 },
        created: None,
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
    assert_eq!(names, ["size", "modified", "permissions", "owner", "group", "kind", "items"]);
}

#[test]
fn a_name_in_settings_is_its_column_and_any_other_text_is_none() {
    assert_eq!(Column::named("permissions"), Some(Column::Permissions));
    assert_eq!(Column::named("git"), None, "the git state colours the name; there is no git column");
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

fn names_of(rows: &[Row]) -> Vec<&str> {
    rows.iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn folders_come_first_and_names_read_in_natural_order() {
    let mut rows = vec![
        row("scroll-10.txt", "txt", Some(1), 0o100644, "hedwig", None),
        row("scroll-2.txt", "txt", Some(1), 0o100644, "hedwig", None),
        row("Hogwarts", "folder", None, 0o040755, "hedwig", None),
        row("scroll-1.txt", "txt", Some(1), 0o100644, "hedwig", None),
    ];
    sort_rows(&mut rows, Sort::default());
    assert_eq!(names_of(&rows), ["Hogwarts", "scroll-1.txt", "scroll-2.txt", "scroll-10.txt"]);
}

#[test]
fn each_column_sorts_and_a_capital_reverses_it_with_folders_still_first() {
    let by = |by: SortBy, desc: bool| {
        let mut rows = sample();
        rows.push(row("owl.bin", "bin", Some(9_000), 0o100644, "hedwig", None));
        sort_rows(&mut rows, Sort { by, desc });
        names_of(&rows).into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    // The names read case-insensitively, so `owl.bin` comes before `README.md`, and `The` after it.
    assert_eq!(by(SortBy::Size, false), ["Gringotts", "Hogwarts", "The Da Vinci Code.epub", "README.md", "owl.bin"]);
    assert_eq!(by(SortBy::Size, true), ["Gringotts", "Hogwarts", "owl.bin", "README.md", "The Da Vinci Code.epub"]);
    assert_eq!(
        by(SortBy::Extension, false),
        ["Gringotts", "Hogwarts", "owl.bin", "The Da Vinci Code.epub", "README.md"]
    );
    assert_eq!(
        by(SortBy::Extension, true),
        ["Gringotts", "Hogwarts", "README.md", "The Da Vinci Code.epub", "owl.bin"]
    );
    assert_eq!(by(SortBy::Name, false), ["Gringotts", "Hogwarts", "owl.bin", "README.md", "The Da Vinci Code.epub"]);
    assert_eq!(by(SortBy::Name, true), ["Hogwarts", "Gringotts", "The Da Vinci Code.epub", "README.md", "owl.bin"]);
    assert_eq!(
        by(SortBy::Modified, false),
        ["Gringotts", "Hogwarts", "owl.bin", "README.md", "The Da Vinci Code.epub"]
    );
}

#[test]
fn a_sort_is_written_as_its_column_and_a_reversal() {
    assert_eq!(Sort::default().text(), "name");
    assert_eq!(Sort { by: SortBy::Size, desc: true }.text(), "size desc");
    assert_eq!(Sort::parse("size desc"), Some(Sort { by: SortBy::Size, desc: true }));
    assert_eq!(Sort::parse("modified"), Some(Sort { by: SortBy::Modified, desc: false }));
    assert_eq!(Sort::parse("Size"), None, "the names are lowercase");
    assert_eq!(Sort::parse("size asc"), None, "a direction is `desc` or nothing");
    assert_eq!(Sort::parse("size desc extra"), None);
}

#[test]
fn a_name_sort_marks_the_name_and_the_extension_sort_marks_the_kind() {
    let size = Sort { by: SortBy::Size, desc: false };
    assert!(size.marks(Some(Column::Size)) && !size.marks(None));
    let extension = Sort { by: SortBy::Extension, desc: false };
    assert!(extension.marks(Some(Column::Kind)) && !extension.marks(Some(Column::Size)));
    assert!(Sort::default().marks(None));
}

/// Sorting ten thousand rows in memory is the table's budget for a big folder: under 100 ms in a release build.
#[test]
fn a_ten_thousand_row_table_sorts_under_100_ms_in_release() {
    let mut rows: Vec<Row> = (0..10_000)
        .map(|number| {
            row(&format!("scroll-{number:05}.txt"), "txt", Some(number as u64 * 7 % 4_096), 0o100644, "h", None)
        })
        .collect();
    let started = std::time::Instant::now();
    sort_rows(&mut rows, Sort { by: SortBy::Name, desc: true });
    let elapsed = started.elapsed();
    assert_eq!(rows[0].name, "scroll-09999.txt");
    // The assertion is for release builds: a debug build's unoptimised collation is not what the budget measures.
    if !cfg!(debug_assertions) {
        assert!(elapsed < std::time::Duration::from_millis(100), "a sort of 10 000 rows took {elapsed:?}");
    }
}

#[test]
fn a_size_is_grouped_by_thousands_with_a_thin_space() {
    assert_eq!(grouped(0), "0");
    assert_eq!(grouped(7), "7");
    assert_eq!(grouped(999), "999");
    assert_eq!(grouped(1_000), "1\u{2009}000");
    assert_eq!(grouped(819_237), "819\u{2009}237");
    assert_eq!(grouped(1_234_567_890), "1\u{2009}234\u{2009}567\u{2009}890");
}

#[test]
fn the_details_name_a_file_with_its_size_mode_and_modified_time() {
    let file = row("Half-Blood Prince.txt", "file", Some(819_237), 0o100644, "hermione", None);
    let fields = details(&file);
    assert_eq!(fields.name, "Half-Blood Prince.txt");
    assert_eq!(fields.bytes.as_deref(), Some("819\u{2009}237 bytes"));
    assert_eq!(fields.mode, "0644");
    assert_eq!(fields.created, None);
    assert_eq!(fields.modified, "modified 2023-11-14 22:13");
}

#[test]
fn a_folder_has_no_size_in_its_details() {
    let folder = row("Owl post", "folder", None, 0o040755, "hermione", Some(3));
    let fields = details(&folder);
    assert_eq!((fields.bytes, fields.mode.as_str()), (None, "0755"));
}
