//! Files made to break the reader: names that shadow SQLite's own or are not text, errors that sound like a lock, and
//! reads that would take more memory than is allowed.

use super::*;

/// Rewrites every `cafX` in the file as `caf` and a byte that is no UTF-8.
fn latin1(path: &Path) {
    let mut bytes = fs::read(path).unwrap();
    let found: Vec<usize> = bytes.windows(4).enumerate().filter(|(_, w)| *w == b"cafX").map(|(at, _)| at).collect();
    for at in found {
        bytes[at + 3] = 0xe9;
    }
    fs::write(path, bytes).unwrap();
}

fn listed(path: &Path) -> Vec<(String, Option<usize>, bool)> {
    let tables = list_tables(path, &flag()).unwrap().tables;
    tables.into_iter().map(|table| (table.name, table.columns, table.keyed)).collect()
}

#[test]
fn a_table_named_as_one_of_sqlites_pragmas_does_not_stand_in_for_it() {
    let (_folder, path) = folder();
    create(
        &path,
        &format!(
            "{SPELLS}; CREATE TABLE pragma_table_list(name, type, wr, schema);
        INSERT INTO pragma_table_list VALUES ('ghost','table',0,'main');
        CREATE TABLE pragma_table_xinfo(name, hidden); CREATE TABLE pragma_index_list(x);"
        ),
    );
    let names: Vec<String> = listed(&path).into_iter().map(|(name, ..)| name).collect();
    assert_eq!(names, ["pragma_index_list", "pragma_table_list", "pragma_table_xinfo", "spells"]);
    let schema = run(&path, &flag(), |database| database.schema("spells")).unwrap().0;
    assert_eq!(schema.columns.len(), 2);
    assert_eq!(run(&path, &flag(), |database| database.block("spells", At::After(None), 10)).unwrap().0.rows.len(), 2);
}

#[test]
fn an_error_that_names_a_blocked_table_is_no_lock() {
    let (_folder, path) = folder();
    create(
        &path,
        &format!(
            "{SPELLS}; CREATE TABLE blocked_busy(id); CREATE VIEW v AS SELECT * FROM blocked_busy;
        DROP TABLE blocked_busy;"
        ),
    );
    assert_eq!(listed(&path), [("spells".into(), Some(2), true), ("v".into(), None, false)]);
}

#[test]
fn a_name_that_is_not_utf8_leaves_the_other_tables_listed() {
    let (_folder, path) = folder();
    create(
        &path,
        &format!(
            "{SPELLS}; CREATE TABLE cafX(id INTEGER PRIMARY KEY);
        CREATE TABLE owls(id INTEGER PRIMARY KEY, cafX TEXT); INSERT INTO owls VALUES (1,'Hedwig');"
        ),
    );
    latin1(&path);
    let bad = "caf\u{fffd}".to_string();
    assert_eq!(
        listed(&path),
        [(bad.clone(), None, false), ("owls".into(), None, false), ("spells".into(), Some(2), true)]
    );
    for table in [bad.as_str(), "owls"] {
        let read = run(&path, &flag(), |database| database.held(table, &Query::default())).map(|_| ());
        assert!(read.clone().is_err_and(|reason| reason.contains("not UTF-8")), "{table}: {read:?}");
    }
    // A query of the user's that reaches the name is refused, and its job answers.
    let asked = run(&path, &flag(), |database| database.query("SELECT * FROM owls", &Query::default()));
    assert!(asked.clone().is_err_and(|reason| reason.contains("not UTF-8")), "{:?}", asked.map(|_| ()));
}

#[test]
fn a_query_stops_at_the_row_cap() {
    let (_folder, path) = folder();
    create(&path, SPELLS);
    // The row after the one that says there are more fails when it is read, so reading on would show.
    let sql = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n)
        SELECT CASE WHEN i>10001 THEN abs(-9223372036854775808) ELSE i END FROM n";
    let plain = Query::default();
    let (block, more) = run(&path, &flag(), |database| database.query(sql, &plain)).unwrap().0;
    assert_eq!((block.rows.len(), more), (10_000, true));
}
