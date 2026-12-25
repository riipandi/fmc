use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Instant, SystemTime};

use tempfile::TempDir;

use super::*;

/// A second process's connection, for a writer that is live, or that was killed: this process's own connections would
/// share its locks.
struct Writer(Child);

const WRITER_PATH: &str = "FMC_TEST_DATABASE_PATH";
const WRITER_SQL: &str = "FMC_TEST_DATABASE_SQL";
const READY: &str = "the database is held";

/// Not a test of its own: the writer process. It runs its SQL, then holds the connection until it is killed or its
/// input closes.
#[test]
fn writer_process() {
    let (Ok(path), Ok(sql)) = (std::env::var(WRITER_PATH), std::env::var(WRITER_SQL)) else { return };
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(&sql).unwrap();
    println!("{READY}");
    let _ = std::io::stdin().read_line(&mut String::new());
    std::process::exit(0);
}

impl Writer {
    fn start(path: &Path, sql: &str) -> Writer {
        let module = module_path!().split_once("::").unwrap().1;
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::writer_process"), "--nocapture"])
            .env(WRITER_PATH, path)
            .env(WRITER_SQL, sql)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(lines.any(|line| line.unwrap().contains(READY)), "the writer process failed");
        Writer(child)
    }
}

impl Drop for Writer {
    /// Killed, so it cleans nothing up, as a crashed writer.
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const SPELLS: &str = "CREATE TABLE spells(id INTEGER PRIMARY KEY, name TEXT);
    INSERT INTO spells VALUES (1,'Lumos'), (2,'Nox');";
/// Two rows in the database file, and one only in the log.
const LOGGED: &str = "PRAGMA journal_mode=wal;
    CREATE TABLE spells(id INTEGER PRIMARY KEY, name TEXT);
    INSERT INTO spells VALUES (1,'Lumos'), (2,'Nox');
    PRAGMA wal_checkpoint(truncate);
    INSERT INTO spells VALUES (3,'Accio');";
/// A transaction large enough to spill into the database file, left open.
const SPILLED: &str = "PRAGMA cache_size=1; PRAGMA cache_spill=1; BEGIN;
    WITH RECURSIVE n(i) AS (SELECT 3 UNION ALL SELECT i+1 FROM n WHERE i<2000)
    INSERT INTO spells SELECT i, hex(randomblob(100)) FROM n;";

fn folder() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Hogwarts.db");
    (folder, path)
}

/// A database made by `sql`, for the tests of the views that show one.
pub(crate) fn create(path: &Path, sql: &str) {
    Connection::open(path).unwrap().execute_batch(sql).unwrap();
}

/// Every file of the folder, with its bytes and its modification time.
fn snapshot(folder: &Path) -> BTreeMap<String, (Vec<u8>, SystemTime)> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            let modified = entry.metadata().unwrap().modified().unwrap();
            (name, (fs::read(entry.path()).unwrap(), modified))
        })
        .collect()
}

fn names(folder: &Path) -> Vec<String> {
    snapshot(folder).into_keys().collect()
}

fn flag() -> Arc<AtomicBool> {
    Arc::default()
}

/// Every kind of read the service has, as one job: the number of rows, and the way the file was opened.
fn read_all(path: &Path) -> Result<(u64, OpenMode), String> {
    run(path, &flag(), |database| {
        let tables = database.tables()?;
        assert_eq!(tables[0].columns, Some(2), "{tables:?}");
        database.schema("spells")?;
        for at in [At::After(None), At::After(Some(1)), At::Before(None), At::Before(Some(2)), At::Offset(1)] {
            database.block("spells", at, 256)?;
        }
        database.value("spells", At::Row(1), 1)?;
        database.row("spells", At::Row(1))?;
        database.held("spells")?;
        database.count("spells")
    })
}

/// Reads the database, and checks that its folder holds the same names and bytes afterwards.
fn read_untouched(path: &Path) -> Result<(u64, OpenMode), String> {
    let folder = fs::canonicalize(path).unwrap().parent().unwrap().to_path_buf();
    let before = snapshot(&folder);
    let result = read_all(path);
    let after = snapshot(&folder);
    assert_eq!(before.keys().collect::<Vec<_>>(), after.keys().collect::<Vec<_>>(), "{result:?}");
    assert!(before == after, "a file changed: {result:?}");
    result
}

#[test]
fn a_rollback_database_is_left_untouched() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    assert_eq!(read_untouched(&path), Ok((2, OpenMode::ReadOnly)));
    assert_eq!(names(folder.path()), ["Hogwarts.db"]);
}

#[test]
fn a_wal_database_with_no_sidecar_files_gets_none() {
    let (folder, path) = folder();
    create(&path, &format!("PRAGMA journal_mode=wal; {SPELLS}"));
    assert_eq!(names(folder.path()), ["Hogwarts.db"]);
    assert_eq!(read_untouched(&path), Ok((2, OpenMode::Immutable)));
    // A leftover `-shm` alone changes nothing.
    fs::write(folder.path().join("Hogwarts.db-shm"), [0; 32768]).unwrap();
    assert_eq!(read_untouched(&path), Ok((2, OpenMode::Immutable)));
}

#[test]
fn a_live_wal_writer_is_read_whole_and_left_untouched() {
    let (folder, path) = folder();
    let writer = Writer::start(&path, LOGGED);
    assert_eq!(names(folder.path()), ["Hogwarts.db", "Hogwarts.db-shm", "Hogwarts.db-wal"]);
    assert_eq!(read_untouched(&path), Ok((3, OpenMode::SharedWal)));
    // Killed: the log and the shared memory stay.
    drop(writer);
    assert_eq!(names(folder.path()).len(), 3);
    assert_eq!(read_untouched(&path), Ok((3, OpenMode::SharedWal)));
}

#[test]
fn an_empty_log_with_shared_memory_is_left_untouched() {
    let (folder, path) = folder();
    let _writer = Writer::start(&path, &format!("{LOGGED} PRAGMA wal_checkpoint(truncate);"));
    assert_eq!(fs::metadata(folder.path().join("Hogwarts.db-wal")).unwrap().len(), 0);
    assert_eq!(read_untouched(&path), Ok((3, OpenMode::Immutable)));
}

#[test]
fn a_log_without_shared_memory_is_not_read() {
    let (_source, path) = folder();
    let _writer = Writer::start(&path, LOGGED);
    let (copy, orphan) = folder();
    fs::copy(&path, &orphan).unwrap();
    fs::copy(path.with_file_name("Hogwarts.db-wal"), copy.path().join("Hogwarts.db-wal")).unwrap();
    assert_eq!(read_untouched(&orphan), Ok((2, OpenMode::WalUnread)));
}

#[test]
fn a_leftover_log_beside_a_rollback_database_is_not_read() {
    let (_source, logged) = folder();
    let _writer = Writer::start(&logged, "PRAGMA journal_mode=wal; CREATE TABLE owls(name);");
    let (folder, path) = folder();
    create(&path, SPELLS);
    fs::copy(logged.with_file_name("Hogwarts.db-wal"), folder.path().join("Hogwarts.db-wal")).unwrap();
    assert_eq!(read_untouched(&path), Ok((2, OpenMode::WalUnread)));
}

#[test]
fn a_hot_journal_is_a_notice_and_stays() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    drop(Writer::start(&path, SPILLED));
    assert_eq!(names(folder.path()), ["Hogwarts.db", "Hogwarts.db-journal"]);
    let error = read_untouched(&path).unwrap_err();
    assert!(error.contains("readonly"), "{error}");
}

#[test]
fn a_writer_that_holds_the_lock_is_a_notice_at_once() {
    let (_folder, path) = folder();
    create(&path, SPELLS);
    let _writer = Writer::start(&path, SPILLED);
    let start = Instant::now();
    assert_eq!(read_untouched(&path), Err("database is locked".into()));
    assert!(start.elapsed() < Duration::from_secs(1), "a locked database is not waited for");
}

#[test]
fn a_link_to_a_database_finds_the_sidecar_files_beside_its_target() {
    let (target, path) = folder();
    let _writer = Writer::start(&path, LOGGED);
    let (links, link) = folder();
    std::os::unix::fs::symlink(&path, &link).unwrap();
    let before = snapshot(target.path());
    assert_eq!(read_all(&link), Ok((3, OpenMode::SharedWal)));
    assert!(before == snapshot(target.path()));
    assert_eq!(names(links.path()), ["Hogwarts.db"]);
}

#[test]
fn a_name_with_uri_characters_opens() {
    let folder = tempfile::tempdir().unwrap();
    let inner = folder.path().join("50% of #7?");
    fs::create_dir(&inner).unwrap();
    let path = inner.join("Weasley's vault?mode=rwc #1%41.db");
    create(&path, SPELLS);
    assert_eq!(read_untouched(&path), Ok((2, OpenMode::ReadOnly)));
}

#[test]
fn a_damaged_or_foreign_file_is_a_notice() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    let whole = fs::read(&path).unwrap();
    let mut noise = whole[..20].to_vec();
    noise.extend((0..4096_u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 11) as u8));
    let mut page_size = whole.clone();
    page_size[16..18].copy_from_slice(&[0x03, 0x01]);
    let cut = whole[..whole.len() / 2].to_vec();
    for bytes in [noise, page_size, cut, b"Hogwarts".to_vec(), Vec::new()] {
        fs::write(&path, bytes).unwrap();
        assert!(read_untouched(&path).is_err());
    }
    let fifo = folder.path().join("fifo.db");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    assert_eq!(read_all(&fifo), Err("Not a regular file.".into()));
}

#[test]
fn a_connection_refuses_every_write() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    let before = snapshot(folder.path());
    let elsewhere = folder.path().join("copy.db").display().to_string();
    for sql in [
        format!("VACUUM INTO '{elsewhere}'"),
        format!("ATTACH '{elsewhere}' AS other"),
        "SELECT load_extension('peeves')".into(),
        "INSERT INTO spells VALUES (9,'Obliviate')".into(),
        "UPDATE spells SET name='Obliviate'".into(),
        "DELETE FROM spells".into(),
        "DROP TABLE spells".into(),
        "CREATE TABLE owls(name)".into(),
        "CREATE TEMP TABLE owls(name)".into(),
        "PRAGMA journal_mode=wal".into(),
        "PRAGMA writable_schema=1".into(),
        "SELECT * FROM pragma_journal_mode".into(),
        "BEGIN".into(),
    ] {
        let result = run(&path, &flag(), |database| database.connection.execute_batch(&sql).map_err(message));
        let error = result.expect_err(&sql);
        assert!(error.contains("not authorized") || error.contains("authorization denied"), "{sql}: {error}");
    }
    assert!(before == snapshot(folder.path()));
}

#[test]
fn a_search_table_reads_and_a_broken_view_leaves_the_others() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE VIRTUAL TABLE search USING fts5(body); INSERT INTO search VALUES ('the Louvre');
         CREATE TABLE zeta(a); CREATE VIEW broken AS SELECT nosuchspell(a) FROM zeta;",
    );
    let (tables, _) = run(&path, &flag(), |database| {
        let hits =
            database.rows("SELECT body FROM search WHERE search MATCH 'louvre'", [], |row| row.get::<_, String>(0))?;
        assert_eq!(hits, ["the Louvre"]);
        assert_eq!(database.block("search", At::Offset(0), 10)?.rows.len(), 1);
        assert!(database.block("search", At::After(Some(0)), 10).is_err(), "a virtual table is not paged by rowid");
        database.tables()
    })
    .unwrap();
    let listed: Vec<_> = tables.iter().map(|table| (table.name.as_str(), table.kind, table.columns)).collect();
    assert_eq!(
        listed,
        [("search", Kind::Virtual, Some(1)), ("zeta", Kind::Table, Some(1)), ("broken", Kind::View, None)]
    );
}

#[test]
fn a_block_starts_from_a_rowid_or_a_position() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE wands(wood TEXT); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<10)
         INSERT INTO wands(rowid, wood) SELECT i*10, 'holly ' || i FROM n;
         CREATE TABLE houses(name TEXT PRIMARY KEY) WITHOUT ROWID; INSERT INTO houses VALUES ('Slytherin'), ('Gryffindor');
         CREATE VIEW woods AS SELECT wood FROM wands;
         CREATE TABLE hidden(rowid, _rowid_, oid); INSERT INTO hidden VALUES (1,2,3);
         CREATE TABLE shadowed(rowid); INSERT INTO shadowed VALUES ('Dobby');",
    );
    run(&path, &flag(), |database| {
        let block = |at| database.block("wands", at, 3).map(|block| block.rowids);
        assert_eq!(block(At::After(None))?, [10, 20, 30]);
        assert_eq!(block(At::After(Some(30)))?, [40, 50, 60]);
        assert_eq!(block(At::Before(None))?, [80, 90, 100]);
        assert_eq!(block(At::Before(Some(40)))?, [10, 20, 30]);
        assert_eq!(block(At::Offset(8))?, [90, 100]);
        for table in ["houses", "woods", "hidden"] {
            let block = database.block(table, At::Offset(0), 3)?;
            assert!(block.rowids.is_empty() && !block.rows.is_empty(), "{table}: {block:?}");
        }
        let shadowed = database.block("shadowed", At::After(None), 3)?;
        assert_eq!(shadowed.rowids, [1], "`_rowid_` reads the rowid a column hides");
        assert_eq!(database.value("houses", At::Offset(1), 0)?, Some(Cell::text(b"Slytherin", None, 99)));
        assert_eq!(database.value("wands", At::Row(11), 0)?, None);
        assert!(database.block("owls", At::Offset(0), 3).is_err());
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_large_value_is_cut_and_a_blob_is_left_unread() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE vault(a, b, c, d, e);
         INSERT INTO vault VALUES (NULL, 7.5, zeroblob(3000000), replace(hex(zeroblob(1000000)),'0','a'), x'');",
    );
    run(&path, &flag(), |database| {
        let row = database.block("vault", At::After(None), 1)?.rows.remove(0);
        assert_eq!(row[..3], [Cell::Null, Cell::Real(7.5), Cell::Blob { bytes: 3_000_000 }]);
        assert_eq!(row[3], Cell::Text { text: "a".repeat(256), bytes: 2_000_000, cut: true });
        assert_eq!(row[4], Cell::Blob { bytes: 0 });
        let whole = database.value("vault", At::Row(1), 3)?;
        assert_eq!(whole, Some(Cell::Text { text: "a".repeat(rules::VALUE_BYTES), bytes: 2_000_000, cut: true }));
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_table_too_wide_for_marks_still_reads() {
    let (_folder, path) = folder();
    let columns: Vec<String> = (0..1200).map(|i| format!("c{i}")).collect();
    create(
        &path,
        &format!("CREATE TABLE wide({}); INSERT INTO wide(c0, c1) VALUES (x'0102', 'Nox');", columns.join(",")),
    );
    let (row, _) =
        run(&path, &flag(), |database| Ok(database.block("wide", At::After(None), 1)?.rows.remove(0))).unwrap();
    assert_eq!(row.len(), 1200);
    assert_eq!(row[..2], [Cell::Blob { bytes: 2 }, Cell::text(b"Nox", None, 99)]);
}

#[test]
fn a_stop_ends_a_count_and_an_endless_query() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE owls(n); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<5000)
         INSERT INTO owls SELECT i FROM n;",
    );
    let stopped = Arc::new(AtomicBool::new(true));
    let count = run(&path, &stopped, |database| database.count("owls"));
    assert_eq!(count, Err("interrupted".into()));

    let stop = flag();
    let endless = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n) SELECT count(*) FROM n";
    let worker = {
        let (path, stop) = (path.clone(), stop.clone());
        std::thread::spawn(move || run(&path, &stop, |database| database.rows(endless, [], |_| Ok(()))))
    };
    std::thread::sleep(Duration::from_millis(100));
    let set = Instant::now();
    stop.store(true, Ordering::Relaxed);
    assert_eq!(worker.join().unwrap().map(|_| ()), Err("interrupted".into()));
    assert!(set.elapsed() < Duration::from_millis(100));
}

#[test]
fn a_job_runs_again_only_when_the_sidecar_files_changed() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    let mut calls = 0;
    let failed: Result<((), OpenMode), String> = run(&path, &flag(), |_| {
        calls += 1;
        Err("torn".into())
    });
    assert_eq!((failed, calls), (Err("torn".into()), 1));
    calls = 0;
    let retried = run(&path, &flag(), |_| {
        calls += 1;
        if calls > 1 {
            return Ok(());
        }
        fs::write(folder.path().join("Hogwarts.db-wal"), [0; 32]).unwrap();
        Err("torn".into())
    });
    assert_eq!((retried, calls), (Ok(((), OpenMode::WalUnread)), 2));
}

#[test]
fn counts_come_one_at_a_time_and_stop_at_the_limit_or_the_flag() {
    let (_folder, path) = folder();
    create(&path, "CREATE TABLE spells(id INTEGER PRIMARY KEY); CREATE VIEW broken AS SELECT * FROM spells;
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<100000) INSERT INTO spells SELECT i FROM n;");
    let tables = [(0, "spells".to_string()), (1, "owls".to_string())];
    let counted = |stop: &Arc<AtomicBool>, limit| {
        let mut counts = Vec::new();
        count_each(&path, &tables, stop, limit, |table, rows| counts.push((table, rows)));
        counts
    };
    assert_eq!(counted(&flag(), Duration::from_secs(60)), [(0, Some(100_000)), (1, None)]);
    assert_eq!(counted(&flag(), Duration::ZERO), [(0, None), (1, None)], "past the limit there is no count");
    assert_eq!(counted(&Arc::new(AtomicBool::new(true)), Duration::from_secs(60)), [], "a stopped job reports nothing");
}

#[test]
fn a_source_with_no_rowid_is_held_up_to_its_cap() {
    let (_folder, path) = folder();
    let columns: Vec<String> = (0..200).map(|i| format!("c{i}")).collect();
    create(
        &path,
        &format!(
            "CREATE TABLE owls(name TEXT PRIMARY KEY) WITHOUT ROWID;
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<10001)
             INSERT INTO owls SELECT printf('Hedwig %05d', i) FROM n;
             CREATE VIEW post AS SELECT name FROM owls LIMIT 3;
             CREATE TABLE hidden(rowid, _rowid_, oid); INSERT INTO hidden VALUES (1,2,3);
             CREATE TABLE shadowed(rowid, _rowid_);
             CREATE VIRTUAL TABLE search USING fts5(body);
             CREATE TABLE wide({}); INSERT INTO wide(c199) VALUES ('Fawkes');",
            columns.join(",")
        ),
    );
    run(&path, &flag(), |database| {
        let keyed: Vec<(String, bool)> = database.tables()?.into_iter().map(|t| (t.name, t.keyed)).collect();
        let keyed: Vec<(&str, bool)> = keyed.iter().map(|(name, keyed)| (name.as_str(), *keyed)).collect();
        let expected = [
            ("hidden", false),
            ("owls", false),
            ("search", false),
            ("shadowed", true),
            ("wide", true),
            ("post", false),
        ];
        assert_eq!(keyed, expected);
        let (owls, more) = database.held("owls")?;
        assert!(more && owls.rows.len() == rules::HELD_ROWS && owls.rowids.is_empty());
        let (post, more) = database.held("post")?;
        assert_eq!((post.rows.len(), more), (3, false));
        let (hidden, _) = database.held("hidden")?;
        assert_eq!(hidden.rows[0], [Cell::Integer(1), Cell::Integer(2), Cell::Integer(3)]);
        assert_eq!(database.row("hidden", At::Offset(0))?.rows, hidden.rows);
        let wide = database.block("wide", At::After(None), 1)?;
        assert_eq!((wide.columns.len(), wide.rows[0].len()), (200, 200));
        assert_eq!(wide.rows[0][199], Cell::text(b"Fawkes", None, 99));
        assert_eq!(database.row("post", At::Offset(2))?.rows.len(), 1);
        assert!(database.row("post", At::Offset(3))?.rows.is_empty());
        Ok(())
    })
    .unwrap();
}
