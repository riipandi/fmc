//! Read-only access to a SQLite database. Each job opens its own short connection, in the way that writes nothing
//! beside the file (`fmc::reader::database::open_mode`), and guards it before its first query: a read-only connection
//! alone still writes a file with `VACUUM INTO`. This is the only module that names `rusqlite`. Since v0.21.0.

use std::ffi::c_int;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use fmc::reader::database::{self as rules, At, Block, Cell, Column, ForeignKey, Index, Kind, OpenMode, Schema, Table};
use rusqlite::config::DbConfig;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, params_from_iter};

/// How many virtual machine steps a query runs between two looks at its stop flag.
const STOP_STEPS: c_int = 1000;
/// The largest value a connection reads, and the longest statement it takes.
const MAX_VALUE: i32 = 64 << 20;
const MAX_SQL: i32 = 1 << 20;
/// The pragmas that only describe the schema, and `data_version`, which FTS5 runs inside its queries.
const PRAGMAS: [&str; 6] =
    ["table_list", "table_xinfo", "index_list", "index_info", "foreign_key_list", "data_version"];

/// A database open for one job.
pub struct Database {
    connection: Connection,
}

/// What a database job answers, for the showing that asked (`Event::Database`). Since v0.21.0.
#[derive(Clone, Debug)]
pub enum Answer {
    /// The tables and views, and how the database was opened.
    Tables(Result<(Vec<Table>, OpenMode), String>),
    /// The row count of the table at `table` in that list, `None` when it took too long or cannot be read.
    Rows {
        table: usize,
        rows: Option<u64>,
    },
    Schema {
        table: String,
        result: Result<Schema, String>,
    },
}

/// Runs `job` on a connection to the database at `path`, and returns its answer with the way it was opened. Setting
/// `stop` interrupts the running query. A job that fails because the sidecar files changed under it is opened and run
/// once more. Since v0.21.0.
pub fn run<T>(
    path: &Path,
    stop: &Arc<AtomicBool>,
    job: impl FnMut(&Database) -> Result<T, String>,
) -> Result<(T, OpenMode), String> {
    run_within(path, stop, None, job)
}

/// Counts each table of `tables` (its place in the list, and its name) in turn, at most `limit` each, and reports each
/// count as it ends. Each count is its own job, so a lock is held for one table at a time. Since v0.21.0.
pub fn count_each(
    path: &Path,
    tables: &[(usize, String)],
    stop: &Arc<AtomicBool>,
    limit: Duration,
    mut report: impl FnMut(usize, Option<u64>),
) {
    for (table, name) in tables {
        let rows = run_within(path, stop, Some(limit), |database| database.count(name));
        if stop.load(Ordering::Relaxed) {
            return;
        }
        report(*table, rows.ok().map(|(rows, _)| rows));
    }
}

/// `run`, with the job interrupted once `limit` has passed.
fn run_within<T>(
    path: &Path,
    stop: &Arc<AtomicBool>,
    limit: Option<Duration>,
    mut job: impl FnMut(&Database) -> Result<T, String>,
) -> Result<(T, OpenMode), String> {
    let deadline = limit.map(|limit| Instant::now() + limit);
    let mut seen = probe(path)?;
    let mut retried = false;
    loop {
        let (file, mode) = &seen;
        let error =
            match Database::open(file, *mode, stop, deadline).map_err(message).and_then(|database| job(&database)) {
                Ok(value) => return Ok((value, *mode)),
                Err(error) => error,
            };
        if retried || stop.load(Ordering::Relaxed) {
            return Err(error);
        }
        let now = probe(path)?;
        if now == seen {
            return Err(error);
        }
        (seen, retried) = (now, true);
    }
}

/// The file to open and how, from its header and sidecar files. The path is resolved first, since SQLite looks for the
/// sidecar files beside the target of a link.
fn probe(path: &Path) -> Result<(PathBuf, OpenMode), String> {
    let path = fs::canonicalize(path).map_err(|error| error.to_string())?;
    // Checked before the open: the open of a FIFO would wait for a writer.
    if !fs::metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return Err("Not a regular file.".into());
    }
    let mut header = Vec::new();
    // shortcut: closing this file drops the POSIX locks another job's connection holds on it, so a rollback database
    // written while two jobs read it can give one of them a torn read; hold one descriptor per database if that shows.
    File::open(&path)
        .and_then(|file| file.take(rules::HEADER_BYTES).read_to_end(&mut header))
        .map_err(|error| error.to_string())?;
    if !rules::is_database(&header) {
        return Err("file is not a database".into());
    }
    let sidecar = |suffix: &str| {
        let mut name = path.clone().into_os_string();
        name.push(suffix);
        fs::metadata(name).ok()
    };
    let wal = sidecar("-wal").map(|metadata| metadata.len());
    let mode = rules::open_mode(&header, wal, sidecar("-shm").is_some());
    Ok((path, mode))
}

/// What the connection may do: read, call functions, and describe the schema.
fn authorize(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Select | AuthAction::Read { .. } | AuthAction::Recursive => Authorization::Allow,
        AuthAction::Function { function_name } if !function_name.eq_ignore_ascii_case("load_extension") => {
            Authorization::Allow
        }
        AuthAction::Pragma { pragma_name, .. } if PRAGMAS.contains(&pragma_name) => Authorization::Allow,
        _ => Authorization::Deny,
    }
}

/// SQLite's own words for an error.
fn message(error: rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqliteFailure(_, Some(text)) => text,
        rusqlite::Error::SqlInputError { msg, .. } => msg,
        error => error.to_string(),
    }
}

impl Database {
    fn open(path: &Path, mode: OpenMode, stop: &Arc<AtomicBool>, deadline: Option<Instant>) -> rusqlite::Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let mut connection = Connection::open_with_flags(rules::uri(path.as_os_str().as_bytes(), mode), flags)?;
        // rusqlite sets a wait of 5 s; a locked database is a notice, never a wait.
        connection.busy_timeout(Duration::ZERO)?;
        connection.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
        connection.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
        // A sort in memory leaves no temporary file.
        connection.pragma_update(None, "temp_store", "MEMORY")?;
        connection.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE)?;
        connection.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, MAX_SQL)?;
        let stop = stop.clone();
        let over = move || stop.load(Ordering::Relaxed) || deadline.is_some_and(|deadline| Instant::now() >= deadline);
        connection.progress_handler(STOP_STEPS, Some(over))?;
        // Last, since it refuses the pragma above.
        connection.authorizer(Some(authorize))?;
        Ok(Self { connection })
    }

    /// The rows of a query, each through `row`.
    fn rows<T>(
        &self,
        sql: &str,
        params: impl rusqlite::Params,
        row: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, String> {
        let mut statement = self.connection.prepare(sql).map_err(message)?;
        let rows = statement.query_map(params, row).and_then(Iterator::collect);
        rows.map_err(message)
    }

    /// The tables, then the views, each by name, with their column counts. SQLite's own tables and the tables behind a
    /// virtual table are left out. Since v0.21.0.
    pub fn tables(&self) -> Result<Vec<Table>, String> {
        let sql = "SELECT name, type FROM pragma_table_list WHERE schema='main' AND type<>'shadow' \
                   AND name NOT LIKE 'sqlite!_%' ESCAPE '!' ORDER BY type='view', name";
        let mut tables = self.rows(sql, [], |row| {
            let kind = match row.get::<_, String>(1)?.as_str() {
                "view" => Kind::View,
                "virtual" => Kind::Virtual,
                _ => Kind::Table,
            };
            Ok(Table { name: row.get(0)?, kind, columns: None })
        })?;
        // One query a table: a view SQLite cannot read would fail the whole list.
        let count = "SELECT count(*) FROM pragma_table_xinfo(?1) WHERE hidden<>1";
        let mut statement = self.connection.prepare(count).map_err(message)?;
        for table in &mut tables {
            table.columns =
                statement.query_row([&table.name], |row| row.get::<_, u32>(0)).ok().map(|count| count as usize);
        }
        Ok(tables)
    }

    /// The columns, keys, indexes, and `CREATE` text of a table or a view. Since v0.21.0.
    pub fn schema(&self, table: &str) -> Result<Schema, String> {
        let sql = "SELECT name, type, \"notnull\", dflt_value, pk FROM pragma_table_xinfo(?1) WHERE hidden<>1";
        let columns = self.rows(sql, [table], |row| {
            Ok(Column {
                name: row.get(0)?,
                declared: row.get(1)?,
                not_null: row.get(2)?,
                default: row.get(3)?,
                key: row.get(4)?,
            })
        })?;
        let mut indexes = self.rows("SELECT name, \"unique\" FROM pragma_index_list(?1)", [table], |row| {
            Ok(Index { name: row.get(0)?, unique: row.get(1)?, columns: Vec::new() })
        })?;
        for index in &mut indexes {
            let sql = "SELECT name FROM pragma_index_info(?1) ORDER BY seqno";
            index.columns = self.rows(sql, [&index.name], |row| row.get(0))?;
        }
        let sql = "SELECT \"from\", \"table\", \"to\" FROM pragma_foreign_key_list(?1) ORDER BY id, seq";
        let foreign_keys =
            self.rows(sql, [table], |row| Ok(ForeignKey { from: row.get(0)?, table: row.get(1)?, to: row.get(2)? }))?;
        let sql = "SELECT sql FROM sqlite_schema WHERE name=?1 AND type IN ('table','view')";
        let sql = self.rows(sql, [table], |row| row.get::<_, Option<String>>(0))?.pop().flatten();
        Ok(Schema { columns, indexes, foreign_keys, sql })
    }

    /// How many rows a table has. Since v0.21.0.
    pub fn count(&self, table: &str) -> Result<u64, String> {
        // `WHERE 1`: a bare `count(*)` walks the table in one step, which the stop flag cannot interrupt.
        let sql = format!("SELECT count(*) FROM {} WHERE 1", rules::quoted(table));
        self.connection.query_row(&sql, [], |row| row.get::<_, i64>(0)).map(i64::cast_unsigned).map_err(message)
    }

    /// A table's columns, and the name that reads its rowid when it has one: a view, a virtual table, and a table
    /// without a rowid have none.
    fn source(&self, table: &str) -> Result<(Vec<String>, Option<&'static str>), String> {
        let sql = "SELECT name, hidden FROM pragma_table_xinfo(?1)";
        let all = self.rows(sql, [table], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;
        if all.is_empty() {
            return Err(format!("no such table: {table}"));
        }
        let sql = "SELECT type='table' AND NOT wr FROM pragma_table_list WHERE schema='main' AND name=?1";
        let has_rowid = self.rows(sql, [table], |row| row.get::<_, bool>(0))?.contains(&true);
        let names: Vec<String> = all.iter().map(|(name, _)| name.clone()).collect();
        let key = has_rowid.then(|| rules::rowid_alias(&names)).flatten();
        Ok((all.into_iter().filter(|(_, hidden)| *hidden != 1).map(|(name, _)| name).collect(), key))
    }

    /// At most `limit` rows of a table, from `at`, in rowid order. Large values are cut and blobs are left unread. A
    /// source without a rowid takes `At::Offset` and `At::After(None)` only. Since v0.21.0.
    // No page reads rows yet.
    #[allow(dead_code)]
    pub fn block(&self, table: &str, at: At, limit: usize) -> Result<Block, String> {
        let (columns, key) = self.source(table)?;
        self.read(table, columns, key, at, limit, false)
    }

    /// One value of one row, up to `VALUE_BYTES`, or `None` when the row is gone. Since v0.21.0.
    // No page reads one value yet.
    #[allow(dead_code)]
    pub fn value(&self, table: &str, at: At, column: usize) -> Result<Option<Cell>, String> {
        let (columns, key) = self.source(table)?;
        let column = columns.get(column).ok_or("The table has fewer columns now.")?.clone();
        let mut block = self.read(table, vec![column], key, at, 1, true)?;
        Ok(block.rows.pop().and_then(|mut row| row.pop()))
    }

    fn read(
        &self,
        table: &str,
        columns: Vec<String>,
        key: Option<&str>,
        at: At,
        limit: usize,
        whole: bool,
    ) -> Result<Block, String> {
        let (sql, value) =
            rules::block_sql(table, &columns, key, at, whole).ok_or("The table has no rowid to page by.")?;
        let params = [Some(i64::try_from(limit).unwrap_or(i64::MAX)), value].into_iter().flatten();
        let most = if whole { rules::VALUE_BYTES } else { rules::BLOCK_VALUE_BYTES };
        let first = usize::from(key.is_some());
        let step = if rules::marked(columns.len()) { 2 } else { 1 };
        let mut rows = self.rows(&sql, params_from_iter(params), |row| {
            let rowid = if key.is_some() { row.get::<_, i64>(0)? } else { 0 };
            let cells = (0..columns.len())
                .map(|column| {
                    let at = first + step * column;
                    let mark = if step == 2 { row.get_ref(at + 1)? } else { ValueRef::Null };
                    Ok(cell(row.get_ref(at)?, mark, most))
                })
                .collect::<rusqlite::Result<Vec<Cell>>>()?;
            Ok((rowid, cells))
        })?;
        if matches!(at, At::Before(_)) {
            rows.reverse();
        }
        let (rowids, rows): (Vec<i64>, Vec<Vec<Cell>>) = rows.into_iter().unzip();
        Ok(Block { columns, rowids: if key.is_some() { rowids } else { Vec::new() }, rows })
    }
}

/// A cell from a result's value and mark (`rules::block_sql`).
fn cell(value: ValueRef<'_>, mark: ValueRef<'_>, most: usize) -> Cell {
    let size = match mark {
        ValueRef::Integer(mark) if mark < 0 => return Cell::Blob { bytes: (-1 - mark).cast_unsigned() },
        ValueRef::Integer(size) => Some(size.cast_unsigned()),
        _ => None,
    };
    match value {
        ValueRef::Null => Cell::Null,
        ValueRef::Integer(number) => Cell::Integer(number),
        ValueRef::Real(number) => Cell::Real(number),
        ValueRef::Text(read) => Cell::text(read, size, most),
        // Only a table too wide for marks reads a blob.
        ValueRef::Blob(blob) => Cell::Blob { bytes: blob.len() as u64 },
    }
}

#[cfg(test)]
#[path = "database_tests.rs"]
pub(crate) mod tests;
