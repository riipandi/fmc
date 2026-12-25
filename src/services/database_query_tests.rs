//! A statement the user writes: what is refused, what a result holds, and what stops it.

use super::*;

/// What one statement of the user's gives on the database at `path`.
fn asked(path: &Path, sql: &str, query: &Query) -> Result<(Block, bool), String> {
    run(path, &flag(), |database| database.query(sql, query)).map(|(answer, _)| answer)
}

fn numbers(block: &Block) -> Vec<Vec<Cell>> {
    block.rows.clone()
}

#[test]
fn a_statement_that_would_do_more_than_read_is_refused_and_changes_nothing() {
    let (folder, path) = folder();
    // With an index, so that `REINDEX` has something to rebuild.
    create(&path, &format!("{SPELLS}; CREATE INDEX spell_names ON spells(name);"));
    let before = snapshot(folder.path());
    let copy = folder.path().join("copy.db");
    let attached = format!("ATTACH DATABASE '{}' AS other", copy.display());
    let vacuumed = format!("VACUUM INTO '{}'", copy.display());
    let writes = [
        "INSERT INTO spells VALUES (3, 'Accio')",
        "UPDATE spells SET name='Nox'",
        "DELETE FROM spells",
        "REPLACE INTO spells VALUES (1, 'Accio')",
        "WITH old AS (SELECT 1) DELETE FROM spells",
        "EXPLAIN INSERT INTO spells VALUES (3, 'Accio')",
        "CREATE TABLE owls(id)",
        "CREATE TEMP TABLE owls(id)",
        "CREATE INDEX by_name ON spells(name)",
        "CREATE VIEW all_spells AS SELECT * FROM spells",
        "CREATE TRIGGER t AFTER INSERT ON spells BEGIN SELECT 1; END",
        "CREATE VIRTUAL TABLE words USING fts5(word)",
        "ALTER TABLE spells ADD COLUMN house",
        "DROP TABLE spells",
        "VACUUM",
        &vacuumed,
        &attached,
        "DETACH DATABASE main",
        "PRAGMA journal_mode=wal",
        "PRAGMA user_version=5",
        "PRAGMA writable_schema=1",
        "PRAGMA hard_heap_limit=0",
        "REINDEX",
        "ANALYZE",
        "BEGIN",
        "COMMIT",
        "ROLLBACK",
        "SAVEPOINT here",
        "SELECT load_extension('/tmp/owl')",
    ];
    for sql in writes {
        let refused = asked(&path, sql, &Query::default()).map(|_| ()).expect_err(sql);
        assert!(!refused.is_empty(), "{sql}");
    }
    assert_eq!(
        asked(&path, "DELETE FROM spells", &Query::default()).unwrap_err(),
        "Only a query that reads can run here."
    );
    assert_eq!(snapshot(folder.path()), before);
}

#[test]
fn text_after_the_statement_refuses_it() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    let before = snapshot(folder.path());
    for sql in ["SELECT 1; SELECT 2", "SELECT 1;;SELECT 2", "SELECT 1; ; DELETE FROM spells", ";SELECT 1; SELECT 2"] {
        assert!(asked(&path, sql, &Query::default()).is_err(), "{sql}");
    }
    let one = |sql| asked(&path, sql, &Query::default()).unwrap_err();
    assert_eq!(one("SELECT 1; SELECT 2"), "Run one statement at a time.");
    assert_eq!(one("SELECT 1; DELETE FROM spells"), "Only a query that reads can run here.");
    assert!(one("SELECT 1; owls").contains("syntax error"));
    assert_eq!(one("SELECT 1\0; DELETE FROM spells"), "The query holds a NUL character.");
    assert_eq!(one("  -- nothing here"), "Nothing to run.");
    assert_eq!(one("SELECT ?"), "A query takes no parameters.");
    assert_eq!(one("SELECT * FROM owls"), "no such table: owls");
    for sql in ["SELECT 1;", "SELECT 1; -- a note", "SELECT 1 ; /* a note */ ", "SELECT 1;;"] {
        assert_eq!(asked(&path, sql, &Query::default()).unwrap().0.rows, [[Cell::Integer(1)]], "{sql}");
    }
    assert_eq!(snapshot(folder.path()), before);
}

#[test]
fn a_query_gives_its_rows_whole_and_a_filter_and_a_sort_run_over_them() {
    let (_folder, path) = folder();
    create(&path, SPELLS);
    let long = "SELECT id, name, id, hex(zeroblob(3000)) AS long FROM spells -- every spell";
    let (block, more) = asked(&path, long, &Query::default()).unwrap();
    assert_eq!((block.columns.clone(), more), (["id", "name", "id:1", "long"].map(String::from).to_vec(), false));
    assert!(matches!(&block.rows[0][3], Cell::Text { cut: false, bytes: 6000, .. }), "{:?}", block.rows[0][3]);
    let sorted = |column: &str, desc| Some(Sorted { column: column.into(), desc });
    let query = Query { filter: String::new(), sort: sorted("name", true) };
    let (block, _) = asked(&path, &format!("{long}\n;"), &query).unwrap();
    assert_eq!(block.columns, ["id", "name", "id:1", "long"]);
    assert_eq!(block.rows.iter().map(|row| row[0].clone()).collect::<Vec<_>>(), [Cell::Integer(2), Cell::Integer(1)]);
    assert!(matches!(&block.rows[0][3], Cell::Text { cut: false, bytes: 6000, .. }));
    let query = Query { filter: "umo".into(), sort: sorted("id:1", false) };
    let (block, _) = asked(&path, "WITH s AS (SELECT * FROM spells) SELECT id, id, name FROM s", &query).unwrap();
    assert_eq!(numbers(&block), [[Cell::Integer(1), Cell::Integer(1), Cell::text(b"Lumos", None, 100)]]);
    // A statement that is not a query of rows cannot be wrapped, and says why.
    assert!(asked(&path, "EXPLAIN SELECT 1", &query).is_err());
}

#[test]
fn an_endless_query_stops_at_the_cap_at_the_flag_and_at_the_memory_limit() {
    let (_folder, path) = folder();
    create(&path, SPELLS);
    const ENDLESS: &str = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n)";
    let (block, more) = asked(&path, &format!("{ENDLESS} SELECT i FROM n"), &Query::default()).unwrap();
    assert_eq!((block.rows.len(), more), (rules::HELD_ROWS, true));
    // No row ever comes: only the flag ends it.
    for sql in ["SELECT i FROM n WHERE i<0", "SELECT max(i) FROM n", "SELECT count(*) FROM n"] {
        let stop = flag();
        let started = Instant::now();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(100));
                stop.store(true, Ordering::Relaxed);
            });
            let answer = run(&path, &stop, |database| database.query(&format!("{ENDLESS} {sql}"), &Query::default()));
            assert_eq!(answer.map(|_| ()), Err("interrupted".into()), "{sql}");
        });
        assert!(started.elapsed() < Duration::from_secs(2), "{sql}");
    }
    let sorting = format!("{ENDLESS} SELECT i, randomblob(100000) AS b FROM n ORDER BY b");
    let refused = asked(&path, &sorting, &Query::default()).unwrap_err();
    assert_eq!(refused, "The query needs more than 256 MiB of memory.");

    // A table's sort meets the same cap. It is here, not in a test of its own: the cap is the process's, and two tests
    // that fill it at once would fail each other's neighbours.
    create(
        &path,
        "CREATE TABLE letters(id INTEGER PRIMARY KEY,
            body TEXT GENERATED ALWAYS AS (printf('%.*c', 1000000, 'x') || id) VIRTUAL);
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<400) INSERT INTO letters SELECT i FROM n;",
    );
    let query = Query { filter: String::new(), sort: Some(Sorted { column: "body".into(), desc: false }) };
    let listed = run(&path, &flag(), |database| database.list("letters", &query, |_| {})).map(|_| ());
    assert_eq!(listed, Err(refused));
}

#[test]
fn one_row_that_names_a_large_value_in_every_column_is_held_within_the_bound() {
    let (_folder, path) = folder();
    create(&path, SPELLS);
    let many = std::iter::repeat_n("x", 200).collect::<Vec<_>>().join(",");
    let sql = format!("SELECT {many} FROM (SELECT printf('%.*c', 1000000, 'x') AS x)");
    let (block, _) = asked(&path, &sql, &Query::default()).unwrap();
    let weight: usize = block.rows[0].iter().map(Cell::weight).sum();
    assert_eq!(block.rows[0].len(), 200);
    assert!(weight < rules::HELD_BYTES + (1 << 20), "{weight}");
}

#[test]
fn filtering_by_a_real_value_finds_its_row_whatever_its_size() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE p(id INTEGER PRIMARY KEY, r REAL);
        INSERT INTO p VALUES (1,1e100), (2,1.5e-7), (3,0.1+0.2), (4,2.5), (5,1e16), (6,1e15), (7,-9e999);",
    );
    let block = run(&path, &flag(), |database| database.block("p", At::After(None), 256)).unwrap().0;
    for (id, row) in block.rowids.iter().zip(&block.rows) {
        let query = Query { filter: row[1].copied().unwrap(), sort: None };
        let mut found = Vec::new();
        run(&path, &flag(), |database| database.list("p", &query, |rowids| found.extend(rowids))).unwrap();
        assert!(found.contains(id), "{:?} finds {found:?}", query.filter);
    }
}

#[test]
fn a_row_without_a_key_is_read_by_the_same_query_and_refused_once_it_changed() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE w(k TEXT PRIMARY KEY, n) WITHOUT ROWID;
        INSERT INTO w VALUES ('a',3), ('b',1), ('c',2); CREATE INDEX wn ON w(n);",
    );
    let query = Query { filter: String::new(), sort: Some(Sorted { column: "n".into(), desc: false }) };
    let held = run(&path, &flag(), |database| database.held("w", &query)).unwrap().0.0;
    for (place, shown) in held.rows.iter().enumerate() {
        let read = run(&path, &flag(), |database| database.held_row("w", &query, place as u64, shown));
        assert_eq!(read.unwrap().0.rows, std::slice::from_ref(shown));
    }
    // Another row is at the first place now, and no row is at the fourth.
    create(&path, "UPDATE w SET n=9 WHERE k='b';");
    for place in [0, 3] {
        let read = run(&path, &flag(), |database| database.held_row("w", &query, place, &held.rows[0]));
        assert!(read.map(|_| ()).is_err_and(|reason| reason.contains("changed or moved")), "{place}");
    }
}

#[test]
fn a_query_of_a_table_named_as_the_wrapper_is_filtered_and_sorted() {
    let (_folder, path) = folder();
    create(&path, "CREATE TABLE q(name); CREATE TABLE QQ(name); INSERT INTO q VALUES ('Nox'),('Accio');");
    let sort = |column: &str| Some(Sorted { column: column.into(), desc: false });
    for sql in ["SELECT * FROM q", "SELECT q.name FROM q LEFT JOIN QQ ON QQ.name = q.name"] {
        let filtered = asked(&path, sql, &Query { filter: "Nox".into(), sort: None });
        assert_eq!(filtered.map(|(block, _)| block.rows.len()), Ok(1), "{sql}");
        let sorted = asked(&path, sql, &Query { filter: String::new(), sort: sort("name") });
        assert_eq!(sorted.map(|(block, _)| block.rows.len()), Ok(2), "{sql}");
    }
}
