//! Locks against a second process that writes: one job never drops another's, and a read that lost its lock all the
//! same is not answered.

use std::fs::File;

use super::*;

/// What a part of fmc that knows nothing of databases does to their locks: a descriptor of its own, closed.
fn unlock(path: &Path) {
    drop(File::open(path).unwrap());
}

/// Enough rows that a statement past its first one still has pages to read from the file.
const OLD: &str = "CREATE TABLE t(id INTEGER PRIMARY KEY, v TEXT);
    WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<20000)
    INSERT INTO t SELECT i, printf('old %0200d', i) FROM n;";
const UPDATE: &str = "UPDATE t SET v = 'new' || substr(v, 4)";

/// Reads every `v` in one statement, and after its first row lets `write` run, on the first attempt only. Returns the
/// answer and the attempts.
fn read_around(path: &Path, retry_under: Duration, write: impl Fn()) -> (Result<Vec<String>, String>, u32) {
    let mut attempts = 0;
    let answer = run_timed(path, &flag(), None, retry_under, |database| {
        attempts += 1;
        let mut statement =
            database.connection.prepare("SELECT substr(v, 1, 3) FROM t ORDER BY id").map_err(message)?;
        let mut rows = statement.query([]).map_err(message)?;
        let mut read = Vec::new();
        while let Some(row) = rows.next().map_err(message)? {
            read.push(row.get::<_, String>(0).map_err(message)?);
            if read.len() == 1 && attempts == 1 {
                write();
            }
        }
        Ok(read)
    });
    (answer.map(|(read, _)| read), attempts)
}

fn all(read: &[String], value: &str) -> bool {
    read.len() == 20000 && read.iter().all(|found| found == value)
}

#[test]
fn a_rollback_read_that_lost_its_lock_to_a_writer_is_read_again_or_refused() {
    for (retry_under, attempts) in [(RETRY_UNDER, 2), (Duration::ZERO, 1)] {
        let (_folder, path) = folder();
        create(&path, OLD);
        let (answer, tried) = read_around(&path, retry_under, || {
            unlock(&path);
            drop(Writer::start(&path, UPDATE));
        });
        match answer {
            Ok(read) => assert!(attempts == 2 && all(&read, "new"), "old and new rows were answered together"),
            Err(reason) => assert!(attempts == 1 && locked(&reason), "{reason}"),
        }
        assert_eq!(tried, attempts);
    }
}

#[test]
fn a_write_ahead_read_is_refused_when_a_closing_writer_copies_its_log_under_it() {
    let (_folder, path) = folder();
    create(&path, &format!("PRAGMA journal_mode=wal; {OLD} PRAGMA wal_checkpoint(truncate);"));
    // A killed writer leaves a log with content and its shared memory.
    drop(Writer::start(&path, "CREATE TABLE owls(id)"));
    let (answer, tried) = read_around(&path, RETRY_UNDER, || {
        unlock(&path);
        Writer::once(&path, UPDATE);
    });
    assert!(all(&answer.unwrap(), "new"), "old and new rows were answered together");
    assert_eq!(tried, 2);
}

#[test]
fn a_write_ahead_writer_that_only_appends_disturbs_no_read() {
    let (_folder, path) = folder();
    create(&path, &format!("PRAGMA journal_mode=wal; {OLD} PRAGMA wal_checkpoint(truncate);"));
    drop(Writer::start(&path, "CREATE TABLE owls(id)"));
    let held = std::cell::RefCell::new(None);
    let (answer, tried) = read_around(&path, RETRY_UNDER, || {
        unlock(&path);
        *held.borrow_mut() = Some(Writer::start(&path, UPDATE));
    });
    assert_eq!(tried, 1);
    assert!(all(&answer.unwrap(), "old"), "the snapshot is the one the read began with");
}

#[test]
fn a_job_that_ends_beside_another_leaves_the_others_lock() {
    let (_folder, path) = folder();
    create(&path, OLD);
    assert!(Writer::commits(&path, UPDATE), "nothing holds the database yet");
    let (_, tried) = read_around(&path, RETRY_UNDER, || {
        // A second job, and the reader's and the hex view's reads of the same file.
        run(&path, &flag(), |database| database.count("t")).unwrap();
        crate::services::fs::open(&path, &[], &fmc::settings::Settings::default()).unwrap();
        crate::services::window::read_block(&path, 0).unwrap();
        assert_eq!(held::users(&path), 1, "the first job still uses the descriptor");
        assert!(!Writer::commits(&path, UPDATE), "the first job's lock was lost");
    });
    assert_eq!(tried, 1);
    // The job that failed, and the job that was stopped, leave no transaction either.
    let failed = run(&path, &flag(), |database| database.count("nosuchspell"));
    assert!(failed.is_err());
    assert!(Writer::commits(&path, UPDATE), "a finished job kept the database");
    assert_eq!(held::users(&path), 0);
}
