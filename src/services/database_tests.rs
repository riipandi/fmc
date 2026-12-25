use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Instant, SystemTime};

use tempfile::TempDir;

use super::*;
use fmc::reader::database::Sorted;

/// A second process's connection, for a writer that is live, or that was killed: this process's own connections would
/// share its locks.
struct Writer(Child);

const WRITER_PATH: &str = "FMC_TEST_DATABASE_PATH";
const WRITER_SQL: &str = "FMC_TEST_DATABASE_SQL";
const WRITER_CLOSES: &str = "FMC_TEST_DATABASE_CLOSES";
const READY: &str = "the database is held";

/// Not a test of its own: the writer process. It runs its SQL, then holds the connection until it is killed or its
/// input closes.
#[test]
fn writer_process() {
    let (Ok(path), Ok(sql)) = (std::env::var(WRITER_PATH), std::env::var(WRITER_SQL)) else { return };
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(&sql).unwrap();
    if std::env::var_os(WRITER_CLOSES).is_some() {
        connection.close().unwrap();
    }
    println!("{READY}");
    let _ = std::io::stdin().read_line(&mut String::new());
    std::process::exit(0);
}

const INSERTS: &str = "FMC_TEST_DATABASE_INSERTS";

/// Not a test of its own: a writer process that inserts into `books` every 10 ms, below the ids there, with no wait for
/// a lock, and reports how many of its commits failed.
#[test]
fn inserting_process() {
    let (Ok(path), Ok(count)) = (std::env::var(WRITER_PATH), std::env::var(INSERTS)) else { return };
    let connection = Connection::open(path).unwrap();
    connection.busy_timeout(Duration::ZERO).unwrap();
    println!("{READY}");
    let (mut written, mut locked) = (0, 0);
    for id in 1..=count.parse::<i64>().unwrap() {
        match connection.execute("INSERT INTO books(id, title) VALUES (?1, 'Scroll ' || ?1)", [-id]) {
            Ok(_) => written += 1,
            Err(error) if error.to_string().contains("locked") => locked += 1,
            Err(error) => panic!("{error}"),
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("wrote {written} locked {locked}");
    std::process::exit(0);
}

/// Starts `inserting_process` on `path`.
pub(crate) struct Inserter {
    child: Child,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl Inserter {
    pub(crate) fn start(path: &Path, count: u32) -> Inserter {
        let module = module_path!().split_once("::").unwrap().1;
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::inserting_process"), "--nocapture"])
            .env(WRITER_PATH, path)
            .env(INSERTS, count.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(lines.any(|line| line.unwrap().contains(READY)), "the writer process failed");
        Inserter { child, lines }
    }

    pub(crate) fn done(&mut self) -> bool {
        self.child.try_wait().unwrap().is_some()
    }

    /// The rows written, and the commits that failed on a lock.
    pub(crate) fn report(mut self) -> (u32, u32) {
        assert!(self.child.wait().unwrap().success(), "the writer process failed");
        let line = self.lines.map(Result::unwrap).find(|line| line.starts_with("wrote ")).unwrap();
        let mut words = line.split(' ').filter_map(|word| word.parse().ok());
        (words.next().unwrap(), words.next().unwrap())
    }
}

impl Writer {
    /// Runs `sql`, closes its connection as a program that ends well does, and is gone.
    fn once(path: &Path, sql: &str) {
        Writer::spawn(path, sql, true);
    }

    fn start(path: &Path, sql: &str) -> Writer {
        Writer::spawn(path, sql, false)
    }

    /// Whether another process's commit of `sql` goes through, with no wait for a lock.
    fn commits(path: &Path, sql: &str) -> bool {
        let sql = format!("PRAGMA busy_timeout=0; {sql}");
        let mut child = Writer::command(path, &sql, true).stderr(Stdio::null()).spawn().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let ready = lines.map_while(Result::ok).any(|line| line.contains(READY));
        let _ = child.kill();
        let _ = child.wait();
        ready
    }

    fn command(path: &Path, sql: &str, closes: bool) -> Command {
        let module = module_path!().split_once("::").unwrap().1;
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", &format!("{module}::writer_process"), "--nocapture"])
            .env(WRITER_PATH, path)
            .env(WRITER_SQL, sql)
            .envs(closes.then_some((WRITER_CLOSES, "1")))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        command
    }

    fn spawn(path: &Path, sql: &str, closes: bool) -> Writer {
        let mut child = Writer::command(path, sql, closes).spawn().unwrap();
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
        database.held("spells", &Default::default())?;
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
        // The job's own transaction cannot be ended from inside it.
        "COMMIT".into(),
        "ROLLBACK".into(),
    ] {
        let result = run(&path, &flag(), |database| database.connection.execute_batch(&sql).map_err(message));
        let error = result.expect_err(&sql);
        let refusals = ["not authorized", "authorization denied", "from within a transaction"];
        assert!(refusals.iter().any(|refusal| error.contains(refusal)), "{sql}: {error}");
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
    let tables = ["spells".to_string(), "owls".to_string()];
    let counted = |stop: &Arc<AtomicBool>, limit| {
        let mut counts = Vec::new();
        count_each(&path, &tables, stop, limit, |table, rows| counts.push((table.to_string(), rows)));
        counts
    };
    let named = |spells, owls| [("spells".to_string(), spells), ("owls".to_string(), owls)];
    assert_eq!(counted(&flag(), Duration::from_secs(60)), named(Some(100_000), None));
    assert_eq!(counted(&flag(), Duration::ZERO), named(None, None), "past the limit there is no count");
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
        let (owls, more) = database.held("owls", &Default::default())?;
        assert!(more && owls.rows.len() == rules::HELD_ROWS && owls.rowids.is_empty());
        let (post, more) = database.held("post", &Default::default())?;
        assert_eq!((post.rows.len(), more), (3, false));
        let (hidden, _) = database.held("hidden", &Default::default())?;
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

#[test]
fn a_filter_matches_its_marks_themselves_and_a_sort_keeps_equal_values_in_order() {
    let (_folder, path) = folder();
    create(
        &path,
        "CREATE TABLE charms(word TEXT, power, seal BLOB);
         INSERT INTO charms VALUES ('100% Lumos', 2, NULL), ('100 Lumos', 1, x'25'), ('Alohomora_a', NULL, NULL),
             ('Alohomoraxa', 2, NULL), ('back\\slash', 1, NULL), ('Hagrid''s hut', 3, NULL);
         CREATE VIEW post AS SELECT word, power FROM charms;",
    );
    let sorted = |desc| Some(Sorted { column: "power".into(), desc });
    run(&path, &flag(), |database| {
        let list = |filter: &str, sort: Option<Sorted>| {
            let mut rowids = Vec::new();
            let capped = database.list("charms", &Query { filter: filter.into(), sort }, |batch| rowids.extend(batch));
            assert_eq!(capped, Ok(false));
            rowids
        };
        assert_eq!(list("100%", None), [1], "`%` is itself");
        assert_eq!(list("_a", None), [3], "`_` is itself");
        assert_eq!(list("\\", None), [5]);
        assert_eq!(list("d's", None), [6]);
        assert_eq!(list("%", None), [1], "a blob is not matched");
        assert_eq!(list("LUMOS", None), [1, 2]);
        assert_eq!(list("", sorted(false)), [3, 2, 5, 1, 4, 6], "`NULL` first, then equal values by rowid");
        assert_eq!(list("", sorted(true)), [6, 4, 1, 5, 2, 3]);
        assert_eq!(list("lumos", sorted(false)), [2, 1]);

        let block = database.listed("charms", &[6, 99, 1])?;
        assert_eq!(block.rows[0][0], Cell::text(b"Hagrid's hut", None, 99));
        assert!(block.rows[1].is_empty(), "a row that is gone keeps its place");
        assert_eq!(block.rows[2][1], Cell::Integer(2));

        let (post, more) = database.held("post", &Query { filter: "lumos".into(), sort: sorted(true) })?;
        assert_eq!(post.rows.iter().map(|row| row[1].clone()).collect::<Vec<_>>(), [2, 1].map(Cell::Integer));
        assert!(!more);
        Ok(())
    })
    .unwrap();
    let stopped = Arc::new(AtomicBool::new(true));
    create(
        &path,
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<5000) \
                   INSERT INTO charms(power) SELECT i FROM n;",
    );
    let listed = run(&path, &stopped, |database| {
        database.list("charms", &Query { filter: String::new(), sort: sorted(false) }, |_| {})
    });
    assert_eq!(listed.map(|_| ()), Err("interrupted".into()));
}

/// Run by hand on a table `t` of millions of rows, with the text column `name`:
/// `FMC_BIG_DATABASE=<file> cargo test --release -- --ignored --nocapture a_long_sort`.
#[test]
#[ignore = "needs a database of millions of rows"]
fn a_long_sort_and_filter_report_early_and_stop_quickly() {
    let path = PathBuf::from(std::env::var_os("FMC_BIG_DATABASE").expect("FMC_BIG_DATABASE"));
    let by_name = Query { filter: String::new(), sort: Some(Sorted { column: "name".into(), desc: true }) };
    let filtered = Query { filter: "granger 49".into(), sort: None };
    for query in [by_name, filtered] {
        let start = Instant::now();
        let mut first = None;
        let mut listed = 0;
        let capped = run(&path, &flag(), |database| {
            database.list("t", &query, |batch| {
                first.get_or_insert_with(|| start.elapsed());
                listed += batch.len();
            })
        });
        println!("{query:?}: first {first:?}, {listed} rows in {:?}, {capped:?}", start.elapsed());

        for after in [20, 200, 600, 1000, 1500, 2000, 3000] {
            let stop = flag();
            let worker = {
                let (path, stop, query) = (path.clone(), stop.clone(), query.clone());
                std::thread::spawn(move || run(&path, &stop, |database| database.list("t", &query, |_| {})))
            };
            std::thread::sleep(Duration::from_millis(after));
            let set = Instant::now();
            stop.store(true, Ordering::Relaxed);
            let ended = worker.join().unwrap();
            println!("  stopped at {after} ms: ended in {:?}, {}", set.elapsed(), ended.is_err());
        }
    }
}

/// Ids 1000 down to 2000, two apart, so rows can be put before, between, and after them.
const ROSTER: &str = "CREATE TABLE owls(id INTEGER PRIMARY KEY, name TEXT);
    WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<1000)
    INSERT INTO owls SELECT i * 2, 'owl ' || i FROM n;";

/// What a refresh reads with the cursor at `cursor` on the row `rowid`, ten lines down a view of twenty.
fn around(path: &Path, cursor: u64, rowid: i64, count: bool) -> Fresh {
    let again = Again::Around {
        table: "owls".into(),
        cursor,
        rowid: Some(rowid),
        offset: 10.min(cursor),
        viewport: 20,
        count,
        row: true,
    };
    let reread = refresh(path, &flag(), None, None, &again).unwrap().unwrap();
    reread.rows.unwrap()
}

/// The rowid a refresh's blocks hold at position `at`.
fn rowid_at(fresh: &Fresh, at: u64) -> Option<i64> {
    let block = fresh.blocks.iter().find(|(number, _)| *number == at / 256)?;
    block.1.rowids.get((at % 256) as usize).copied()
}

#[test]
fn a_refresh_keeps_the_cursor_on_its_row() {
    let (_folder, path) = folder();
    create(&path, ROSTER);
    // Row 600 (id 1202) has ten new rows before it.
    create(&path, "INSERT INTO owls(id) VALUES (1),(3),(5),(7),(9),(11),(13),(15),(17),(19)");
    let counted = around(&path, 600, 1202, true);
    assert_eq!((counted.cursor, counted.total, counted.counted), (610, Some(1010), true));
    assert_eq!(rowid_at(&counted, 610), Some(1202));
    assert_eq!(counted.row.as_ref().map(|(rowid, _)| *rowid), Some(Some(1202)));
    // Without a count the place keeps its number, and the rows around it are still the ones beside it.
    let kept = around(&path, 600, 1202, false);
    assert_eq!((kept.cursor, kept.total), (600, None));
    assert_eq!(
        (rowid_at(&kept, 600), rowid_at(&kept, 599), rowid_at(&kept, 601)),
        (Some(1202), Some(1200), Some(1204))
    );
}

#[test]
fn a_refresh_at_the_start_finds_the_rows_put_before_the_cursor() {
    let (_folder, path) = folder();
    create(&path, ROSTER);
    create(&path, "INSERT INTO owls(id) VALUES (-3),(-2),(-1)");
    // The cursor was on the first row: it is the fourth now, with no count asked for.
    let fresh = around(&path, 0, 2, false);
    assert_eq!((fresh.cursor, rowid_at(&fresh, 0), rowid_at(&fresh, 3)), (3, Some(-3), Some(2)));
}

#[test]
fn a_refresh_of_a_row_that_is_gone_keeps_the_place() {
    let (_folder, path) = folder();
    create(&path, ROSTER);
    create(&path, "DELETE FROM owls WHERE id=1202");
    for count in [false, true] {
        let fresh = around(&path, 600, 1202, count);
        assert_eq!((fresh.cursor, rowid_at(&fresh, 600)), (600, Some(1204)), "count {count}");
    }
    // The last row gone leaves the cursor on the new last one.
    create(&path, "DELETE FROM owls WHERE id=2000");
    let fresh = around(&path, 998, 2000, false);
    assert_eq!((fresh.cursor, fresh.total), (997, Some(998)));
    // All of them gone.
    create(&path, "DELETE FROM owls");
    let fresh = around(&path, 997, 1998, false);
    assert_eq!((fresh.cursor, fresh.total, fresh.row), (0, Some(0), None));
}

#[test]
fn a_refresh_reads_nothing_until_the_files_change() {
    let (folder, path) = folder();
    create(&path, "PRAGMA journal_mode=wal; CREATE TABLE owls(id INTEGER PRIMARY KEY, name TEXT);");
    let writer = Writer::start(&path, "INSERT INTO owls VALUES (1,'Hedwig')");
    let listed = list_tables(&path, &flag()).unwrap();
    let before = snapshot(folder.path());
    let again = Again::Nothing;
    assert!(refresh(&path, &flag(), Some(listed.stamp), None, &again).unwrap().is_none());
    // A read changes no stamp, so it cannot set off another.
    refresh(&path, &flag(), None, Some("owls"), &again).unwrap().unwrap();
    assert_eq!(stamp(&path), listed.stamp);
    assert_eq!(snapshot(folder.path()).keys().collect::<Vec<_>>(), before.keys().collect::<Vec<_>>());
    drop(writer);
    let writer = Writer::start(&path, "INSERT INTO owls VALUES (2,'Errol')");
    let reread = refresh(&path, &flag(), Some(listed.stamp), Some("owls"), &again).unwrap().unwrap();
    assert_eq!(reread.schema.map(|(table, _)| table), Some("owls".to_string()));
    drop(writer);
}

#[path = "database_hostile_tests.rs"]
mod hostile;
#[test]
fn a_file_swapped_after_its_header_was_read_is_not_read() {
    let (folder, path) = folder();
    create(&path, SPELLS);
    let other = folder.path().join("other.db");
    create(&other, &format!("PRAGMA journal_mode=wal; {SPELLS}"));
    let seen = probe(&path).unwrap();
    fs::rename(&other, &path).unwrap();
    let before = snapshot(folder.path());
    let opened = open_probed(&seen, &flag(), None).map(|_| ());
    assert!(opened.is_err_and(|reason| reason.contains("replaced")));
    assert!(snapshot(folder.path()) == before, "nothing is made beside it");
    // The next look takes the new file's own way.
    assert_eq!(read_untouched(&path).map(|(rows, _)| rows), Ok(2));
}

#[path = "database_locks_tests.rs"]
mod locks;

#[path = "database_query_tests.rs"]
mod query;
