use super::*;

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
