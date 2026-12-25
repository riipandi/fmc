use std::time::Duration;

use super::*;

#[test]
fn a_slow_count_of_a_rollback_database_waits_longer() {
    let millis = Duration::from_millis;
    assert_eq!(count_gap(Some(OpenMode::ReadOnly), millis(10)), RECOUNT);
    assert_eq!(count_gap(Some(OpenMode::ReadOnly), millis(300)), Duration::from_secs(30));
    assert_eq!(count_gap(Some(OpenMode::SharedWal), millis(300)), RECOUNT, "a log's reader holds no writer off");
    assert_eq!(count_gap(None, millis(300)), RECOUNT);
}

#[test]
fn a_database_is_found_by_its_first_bytes() {
    assert!(is_database(b"SQLite format 3\0\x10\x00"));
    assert!(!is_database(b"SQLite format 3"), "a cut magic is not a database");
    assert!(!is_database(b""));
}

#[test]
fn the_open_mode_follows_the_header_and_the_sidecar_files() {
    let header = |version: u8| {
        let mut header = [0; 20];
        header[..16].copy_from_slice(MAGIC);
        header[18] = version;
        header[19] = version;
        header
    };
    let (rollback, wal) = (header(1), header(2));
    assert_eq!(open_mode(&rollback, None, false), OpenMode::ReadOnly);
    assert_eq!(open_mode(&rollback, Some(0), false), OpenMode::ReadOnly);
    assert_eq!(open_mode(&rollback, Some(32), false), OpenMode::WalUnread, "a leftover log is not read");
    assert_eq!(open_mode(&wal, None, false), OpenMode::Immutable);
    assert_eq!(open_mode(&wal, None, true), OpenMode::Immutable);
    assert_eq!(open_mode(&wal, Some(0), true), OpenMode::Immutable);
    assert_eq!(open_mode(&wal, Some(32), true), OpenMode::SharedWal);
    assert_eq!(open_mode(&wal, Some(32), false), OpenMode::WalUnread);
}

#[test]
fn a_uri_keeps_every_byte_of_the_path() {
    let uri = uri(b"/tmp/50%? #1/Ravenclaw\xff.db", OpenMode::SharedWal);
    assert_eq!(uri, "file:/tmp/50%25%3F%20%231/Ravenclaw%FF.db?mode=ro&readonly_shm=1");
}

#[test]
fn a_column_hides_the_rowid_name_it_takes() {
    let names = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    assert_eq!(rowid_alias(&names(&["title"])), Some("rowid"));
    assert_eq!(rowid_alias(&names(&["ROWID"])), Some("_rowid_"));
    assert_eq!(rowid_alias(&names(&["rowid", "_rowid_"])), Some("oid"));
    assert_eq!(rowid_alias(&names(&["rowid", "_rowid_", "Oid"])), None);
}

#[test]
fn a_rowid_block_needs_a_rowid() {
    let columns = vec!["a \"b\"".to_string()];
    assert!(block_sql("t", &columns, None, At::After(Some(3)), false).is_none());
    assert!(block_sql("t", &columns, None, At::Before(None), false).is_none());
    let (sql, value) = block_sql("t", &columns, None, At::Offset(7), false).unwrap();
    assert!(sql.ends_with("FROM \"t\" LIMIT ?1 OFFSET ?2"), "{sql}");
    assert_eq!(value, Some(7));
    assert!(sql.contains("\"t\".\"a \"\"b\"\"\""), "{sql}");
}

#[test]
fn a_text_is_cut_at_a_character() {
    let cell = Cell::text("Lumós".as_bytes(), None, 4);
    assert_eq!(cell, Cell::Text { text: "Lum".into(), bytes: 6, cut: true });
    assert_eq!(Cell::text(b"Nox", None, 4), Cell::Text { text: "Nox".into(), bytes: 3, cut: false });
}

#[test]
fn a_cut_text_holds_only_what_it_shows() {
    let Cell::Text { text, bytes, cut } = Cell::text(&vec![b'a'; 1 << 20], None, 16) else { panic!("a text") };
    assert_eq!((text.len(), bytes, cut), (16, 1 << 20, true));
    assert!(text.capacity() < 64, "{}", text.capacity());
}

fn text(value: &str) -> Cell {
    Cell::text(value.as_bytes(), None, VALUE_BYTES)
}

/// A block of the rows `first..first + rows` of a table whose rowid is the position plus one.
fn block(first: u64, rows: usize, value: &str) -> Block {
    Block {
        columns: vec!["title".into()],
        rowids: (first..first + rows as u64).map(|row| row as i64 + 1).collect(),
        rows: (0..rows).map(|_| vec![text(value)]).collect(),
    }
}

#[test]
fn a_block_is_read_from_the_nearest_known_row() {
    let mut cache = Cache::default();
    assert_eq!(cache.block_read(0, None), (At::After(None), BLOCK_ROWS));
    assert_eq!(cache.block_read(9, None), (At::Offset(9 * 256), BLOCK_ROWS), "a far jump counts rows");
    assert_eq!(cache.block_read(9, Some(2350)), (At::Before(None), 46), "the end is read from the end");
    cache.insert(1, block(256, 256, "Nox"), &[]);
    assert_eq!(cache.block_read(2, None), (At::After(Some(512)), BLOCK_ROWS));
    cache.insert(3, block(768, 256, "Nox"), &[]);
    assert_eq!(cache.block_read(4, None), (At::After(Some(1024)), BLOCK_ROWS));
    assert_eq!(cache.block_read(0, None), (At::After(None), BLOCK_ROWS));
    let mut far = Cache::default();
    far.insert(9, block(9 * 256, 46, "Lumos"), &[]);
    assert_eq!(far.block_read(8, Some(2350)), (At::Before(Some(2305)), BLOCK_ROWS));
    assert_eq!(far.row_read(2304), At::Row(2305));
    assert_eq!(far.row_read(2303), At::Before(Some(2305)));
    assert_eq!(far.row_read(2350), At::After(Some(2350)));
    assert_eq!(far.row_read(7), At::Offset(7));
}

#[test]
fn the_cache_holds_sixteen_blocks_and_no_more_bytes_than_its_bound() {
    let mut cache = Cache::default();
    for number in 0..40 {
        cache.insert(number, block(number * 256, 256, "Alohomora"), &[0]);
    }
    assert_eq!(cache.len(), CACHE_BLOCKS);
    assert!(cache.contains(0) && cache.contains(39) && !cache.contains(1), "a block on screen stays");
    // A megabyte a row is 256 MB a block: far past the bound, so only the newest and the kept one stay.
    let heavy = "a".repeat(VALUE_BYTES);
    cache.insert(40, block(40 * 256, 100, &heavy), &[0]);
    assert!(cache.contains(40) && cache.contains(0) && cache.len() == 2, "{}", cache.len());
    assert!(cache.bytes() >= 100 * VALUE_BYTES);
}

#[test]
fn a_value_is_shown_on_one_line_and_copied_only_whole() {
    let cut = Cell::Text { text: "Magical".into(), bytes: 3 << 20, cut: true };
    let blob = Cell::Blob { bytes: 1_258_291 };
    assert_eq!(Cell::Null.shown(), "NULL");
    assert_eq!(Cell::Real(8.0).shown(), "8.0");
    assert_eq!(Cell::Integer(-7).shown(), "-7");
    assert_eq!(text("Mischief\r\nmanaged\there\u{1b}[31m").shown(), "Mischief↵managed here\u{fffd}[31m");
    assert_eq!(cut.shown(), "Magical…");
    assert_eq!(blob.shown(), "<blob 1.2 MB>");
    assert_eq!(text("a\nb").copied(), Ok("a\nb".into()));
    assert_eq!(Cell::Null.copied(), Ok("NULL".into()));
    assert!(cut.copied().unwrap_err().contains("3.0 MB"), "{:?}", cut.copied());
    assert!(blob.copied().unwrap_err().contains("1.2 MB"));
    assert_eq!((blob.type_name(), blob.bytes(), Cell::Real(1.5).bytes()), ("BLOB", Some(1_258_291), Some(8)));
}

#[test]
fn a_row_is_json_with_numbers_nulls_and_blob_sizes() {
    let columns: Vec<String> = ["id", "score", "house", "cover", "note \"x\""].map(String::from).to_vec();
    let cells =
        [Cell::Integer(120), Cell::Real(8.0), Cell::Null, Cell::Blob { bytes: 1234 }, text("line\nbreak \"q\"")];
    let (json, blobs) = row_json(&columns, &cells).unwrap();
    assert_eq!(
        json,
        r#"{"id":120,"score":8.0,"house":null,"cover":{"blob_bytes":1234},"note \"x\"":"line\nbreak \"q\""}"#
    );
    assert!(blobs);
    assert_eq!(row_json(&columns[..1], &[Cell::Real(f64::INFINITY)]).unwrap().0, r#"{"id":"Inf"}"#);
    let cut = Cell::Text { text: "a".into(), bytes: 2 << 20, cut: true };
    assert!(row_json(&columns[..1], &[cut]).unwrap_err().starts_with("id: "));
}

#[test]
fn a_column_is_as_wide_as_the_first_rows_within_four_and_forty_cells() {
    let columns: Vec<String> = ["id", "title", "a very long column name", "紅"].map(String::from).to_vec();
    let rows = vec![vec![Cell::Integer(7), text(&"x".repeat(99)), Cell::Null, text("漢字漢字")]];
    let wide = |text: &str| text.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
    assert_eq!(widths(&columns, &rows, &wide), [4, 40, 23, 8]);
    assert_eq!(widths(&columns, &[], &wide), [4, 5, 23, 4]);
}

#[test]
fn a_filters_marks_match_themselves_and_a_blank_one_filters_nothing() {
    let query = |filter: &str| Query { filter: filter.into(), sort: None };
    assert_eq!(query(r"50%_\'").pattern().as_deref(), Some(r"%50\%\_\\'%"));
    assert_eq!(query("  ").pattern(), None);
    assert!(query("  ").is_empty() && !query("Nox").is_empty());
}

#[test]
fn a_list_orders_by_the_rowid_in_the_sorts_direction() {
    let columns = vec!["house".to_string()];
    let sorted = |desc| Query { filter: String::new(), sort: Some(Sorted { column: "house".into(), desc }) };
    let sql = list_sql("owls", &columns, "rowid", &sorted(true));
    assert_eq!(sql, r#"SELECT "owls".rowid FROM "owls" ORDER BY "owls"."house" DESC,"owls".rowid DESC LIMIT ?1"#);
    let sql = held_sql("post", &columns, &sorted(false), false);
    assert!(sql.ends_with(r#"FROM "post" ORDER BY "post"."house" LIMIT ?1"#), "{sql}");
}

#[test]
fn a_refresh_reads_the_whole_blocks_around_the_cursor() {
    // The cursor on row 700, ten lines down a view of 20: blocks 2 (512 to 767).
    assert_eq!(around(700, 10, 20), (188, 68));
    // A view across a block's edge reads both.
    assert_eq!(around(520, 10, 20), (520 - 256, 768 - 520));
    // The table's start, and a cursor scrolled out of view.
    assert_eq!(around(0, 0, 20), (0, 256));
    assert_eq!(around(900, 900, 20), (900, 124));
}

#[test]
fn a_refreshs_rows_fill_the_blocks_they_cover() {
    let read = |count: i64| Block {
        columns: vec!["id".into()],
        rowids: (0..count).collect(),
        rows: (0..count).map(|row| vec![Cell::Integer(row)]).collect(),
    };
    let held = |found: Vec<(u64, Block)>| -> Vec<(u64, i64, usize)> {
        found.into_iter().map(|(number, block)| (number, block.rowids[0], block.rows.len())).collect()
    };
    assert_eq!(held(blocks(0, read(600), false)), [(0, 0, 256), (1, 256, 256)]);
    assert_eq!(held(blocks(0, read(600), true)), [(0, 0, 256), (1, 256, 256), (2, 512, 88)]);
    // Rows that start inside a block do not fill it.
    assert_eq!(held(blocks(200, read(400), false)), [(1, 56, 256)]);
    assert_eq!(held(blocks(200, read(10), true)), []);
    assert_eq!(blocks(0, Block { columns: vec!["id".into()], ..Block::default() }, true).len(), 1);
}
