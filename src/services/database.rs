//! Read-only access to a SQLite database. Each job opens its own short connection, in the way that writes nothing
//! beside the file (`fmc::reader::database::open_mode`), and guards it before its first query: a read-only connection
//! alone still writes a file with `VACUUM INTO`. This is the only module that names `rusqlite`. Since v0.21.0.

use std::ffi::c_int;
use std::fs::{self, File};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use fmc::reader::database::{
    self as rules, At, Block, Cell, Column, ForeignKey, Index, Kind, OpenMode, Query, Schema, Table,
};
use rusqlite::config::DbConfig;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, ErrorCode, OpenFlags, params_from_iter};

/// How long a list waits before it reports the rowids found since its last report.
const LIST_WAIT: Duration = Duration::from_millis(100);
/// How many virtual machine steps a query runs between two looks at its stop flag.
const STOP_STEPS: c_int = 1000;
/// The largest value a connection reads, and the longest statement it takes.
const MAX_VALUE: i32 = 64 << 20;
pub const MAX_SQL: i32 = 1 << 20;
/// The most memory SQLite takes, over all of fmc's connections: a query's sort or grouping is built in memory, and
/// fails past this.
const MAX_HEAP: i64 = 256 << 20;
/// What a statement that would do more than read is answered with.
const READ_ONLY: &str = "Only a query that reads can run here.";
/// What another program's lock is answered with, told by SQLite's code and not by the words of an error, which can
/// quote any name.
const LOCKED: &str = "database is locked";
const RETRY_UNDER: Duration = Duration::from_secs(1);
const NOT_UTF8: &str = "A name here is not UTF-8, so this cannot be read.";
const OUT_OF_MEMORY: &str = "The query needs more than 256 MiB of memory.";
/// The pragmas that only describe the schema, and `data_version`, which FTS5 runs inside its queries.
const PRAGMAS: [&str; 6] =
    ["table_list", "table_xinfo", "index_list", "index_info", "foreign_key_list", "data_version"];

mod around;
mod held;
mod opening;

pub use held::{Lease, lease};
use opening::{open_probed, probe};

/// A database open for one job.
pub struct Database {
    connection: Connection,
    /// The file opened, links resolved.
    file: PathBuf,
    /// Declared after the connection, so the descriptors close only once it has.
    held: Arc<Vec<Lease>>,
}

/// What a database job answers, for the showing that asked (`Event::Database`). Since v0.21.0.
#[derive(Clone, Debug)]
pub enum Answer {
    /// The tables and views.
    Tables(Result<Listed, String>),
    /// The row count of a table, `None` when it took too long or cannot be read.
    Rows {
        table: String,
        rows: Option<u64>,
    },
    Schema {
        table: String,
        result: Result<Schema, String>,
    },
    /// The rows a table's page asked for, `page` being that page. `true` when a held source has more rows.
    Page {
        page: u64,
        read: PageRead,
        result: Result<(Block, bool), String>,
    },
    /// Rowids of the filtered or sorted list of page `page`, the first of them at `from`. `done` ends the list: whether
    /// it was cut at its cap, or why it failed.
    List {
        page: u64,
        from: usize,
        rowids: Vec<i64>,
        done: Option<Result<bool, String>>,
    },
    /// The row count of the table of page `page`, its last row, and how long reading them took.
    Total {
        page: u64,
        rows: Option<u64>,
        last: Option<Block>,
        took: Duration,
    },
    /// The text copy `number` takes with its notice, or why there is none.
    Copy {
        number: u64,
        result: Result<(String, String), String>,
    },
    /// What a refresh of the showing read again: `None` when the files are as they were. `page` is the table's page
    /// that asked, with its cursor then.
    Refresh {
        page: Option<u64>,
        cursor: u64,
        result: Result<Option<Box<Reread>>, String>,
    },
}

/// The list of tables, how the database was opened, the file it resolves to, and its stamp from before the read. Since
/// v0.21.0.
#[derive(Clone, Debug)]
pub struct Listed {
    pub tables: Vec<Table>,
    pub mode: OpenMode,
    pub file: PathBuf,
    pub stamp: Stamp,
}

/// The identity, size, and modification time of a database and of its `-wal`: a change to either changes it, and a read
/// changes neither. Since v0.21.0.
pub type Stamp = [Option<(u64, u64, i64, i64)>; 2];

/// What a refresh reads of a table's page. Since v0.21.0.
#[derive(Clone, Debug, PartialEq)]
pub enum Again {
    /// No table's page shows, or one whose rows are held.
    Nothing,
    /// The blocks around the cursor of a table in rowid order. `rowid` is the cursor's row, when it is known, `offset`
    /// its line in a view of `viewport`. `count` also counts the rows, and `row` also reads the cursor's row whole.
    Around { table: String, cursor: u64, rowid: Option<i64>, offset: u64, viewport: u64, count: bool, row: bool },
    /// The blocks on screen of a filtered or sorted list, by their rowids, and the cursor's row for the row page.
    Listed { table: String, blocks: Vec<(u64, Vec<i64>)>, row: Option<i64> },
}

/// What a refresh read again. Since v0.21.0.
#[derive(Clone, Debug)]
pub struct Reread {
    pub listed: Listed,
    pub schema: Option<(String, Schema)>,
    /// The rows of the table's page, unless its table is gone or its rows are held.
    pub rows: Option<Fresh>,
}

/// The rows of a table's page, read again. Since v0.21.0.
#[derive(Clone, Debug, Default)]
pub struct Fresh {
    pub blocks: Vec<(u64, Block)>,
    /// Where the cursor's row is now; the place asked for when that row is gone.
    pub cursor: u64,
    /// The table's rows, when they were counted or the read reached their end.
    pub total: Option<u64>,
    /// Whether `total` and `cursor` come from a count.
    pub counted: bool,
    /// The cursor's row whole, with its rowid, for the row page.
    pub row: Option<(Option<i64>, Vec<Cell>)>,
}

/// What a table's page reads: one block, one row for the row page, or a source held whole. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRead {
    Block(u64),
    Row(u64),
    Held,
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

/// What tells whether the database at `path` changed since it was last read. Since v0.21.0.
pub fn stamp(path: &Path) -> Stamp {
    let file = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut log = file.clone().into_os_string();
    log.push("-wal");
    let of = |path: &Path| {
        let found = fs::metadata(path).ok()?;
        Some((found.ino(), found.len(), found.mtime(), found.mtime_nsec()))
    };
    [of(&file), of(Path::new(&log))]
}

/// The list of tables of the database at `path`. Since v0.21.0.
pub fn list_tables(path: &Path, stop: &Arc<AtomicBool>) -> Result<Listed, String> {
    let stamp = stamp(path);
    let ((tables, file), mode) = run(path, stop, |database| Ok((database.tables()?, database.file.clone())))?;
    Ok(Listed { tables, mode, file, stamp })
}

/// Reads the list of tables, the schema of `schema`, and `again` of a table's page, unless the files are as `seen` had
/// them. Since v0.21.0.
pub fn refresh(
    path: &Path,
    stop: &Arc<AtomicBool>,
    seen: Option<Stamp>,
    schema: Option<&str>,
    again: &Again,
) -> Result<Option<Box<Reread>>, String> {
    // Taken before the reads: a write during them is found by the next one.
    let stamp = stamp(path);
    if seen == Some(stamp) {
        return Ok(None);
    }
    let ((tables, file, schema, rows), mode) = run(path, stop, |database| {
        let tables = database.tables()?;
        let listed = |name: &str| tables.iter().find(|table| table.name == name);
        let schema = match schema.filter(|name| listed(name).is_some()) {
            Some(name) => Some((name.to_string(), database.schema(name)?)),
            None => None,
        };
        let paged = |name: &str| listed(name).is_some_and(|table| table.keyed);
        let rows = match again {
            Again::Around { table, .. } | Again::Listed { table, .. } if !paged(table) => None,
            Again::Around { table, cursor, rowid, offset, viewport, count, row } => {
                Some(database.around(table, *cursor, *rowid, (*offset, *viewport), *count, *row)?)
            }
            Again::Listed { table, blocks, row } => Some(database.relisted(table, blocks, *row)?),
            Again::Nothing => None,
        };
        Ok((tables, database.file.clone(), schema, rows))
    })?;
    Ok(Some(Box::new(Reread { listed: Listed { tables, mode, file, stamp }, schema, rows })))
}

/// Counts each table of `tables` in turn, at most `limit` each, and reports each count as it ends. Each count is its own job, so a lock is held for one table at a time. Since v0.21.0.
pub fn count_each(
    path: &Path,
    tables: &[String],
    stop: &Arc<AtomicBool>,
    limit: Duration,
    mut report: impl FnMut(&str, Option<u64>),
) {
    for name in tables {
        let rows = run_within(path, stop, Some(limit), |database| database.count(name));
        if stop.load(Ordering::Relaxed) {
            return;
        }
        report(name, rows.ok().map(|(rows, _)| rows));
    }
}

/// `run`, with the job interrupted once `limit` has passed.
fn run_within<T>(
    path: &Path,
    stop: &Arc<AtomicBool>,
    limit: Option<Duration>,
    job: impl FnMut(&Database) -> Result<T, String>,
) -> Result<(T, OpenMode), String> {
    run_timed(path, stop, limit, RETRY_UNDER, job)
}

/// `run_within`, where a job that read around a write is run again only if it took less than `retry_under`: a long one
/// is not run twice unasked.
fn run_timed<T>(
    path: &Path,
    stop: &Arc<AtomicBool>,
    limit: Option<Duration>,
    retry_under: Duration,
    mut job: impl FnMut(&Database) -> Result<T, String>,
) -> Result<(T, OpenMode), String> {
    let deadline = limit.map(|limit| Instant::now() + limit);
    let mut seen = probe(path)?;
    let mut retried = false;
    loop {
        let mode = seen.mode;
        let began = Instant::now();
        let mut disturbed = false;
        let result = open_probed(&seen, stop, deadline).and_then(|database| {
            let value = job(&database);
            disturbed = !seen.undisturbed();
            value
        });
        let stopped = stop.load(Ordering::Relaxed);
        let error = match result {
            Ok(value) if !disturbed => return Ok((value, mode)),
            Err(error) if !disturbed || stopped => error,
            // Old and new pages may have been read together. Told as a lock: what shows stays, and is read again.
            _ => LOCKED.into(),
        };
        if retried || stopped {
            return Err(error);
        }
        let now = probe(path)?;
        let again = if disturbed { began.elapsed() < retry_under } else { !now.same_way(&seen) };
        if !again {
            return Err(error);
        }
        (seen, retried) = (now, true);
    }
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

/// Whether `reason` is another program's lock.
pub fn locked(reason: &str) -> bool {
    reason == LOCKED
}

/// The filter's pattern, and the filter as a number when it is one.
fn filter_params(query: &Query) -> impl Iterator<Item = Value> {
    query.pattern().map(Value::Text).into_iter().chain(query.number().map(Value::Real))
}

/// The parameters of `rules::held_sql`: the most rows, one more than are held to say whether there is more, and the
/// filter's pattern.
fn held_params(query: &Query) -> impl Iterator<Item = Value> {
    std::iter::once(Value::Integer(rules::HELD_ROWS as i64 + 1)).chain(filter_params(query))
}

/// The rows of `found`, each read by `read`, up to `HELD_ROWS` rows or `HELD_BYTES`, and whether it has more.
fn hold(
    mut found: rusqlite::Rows<'_>,
    mut read: impl FnMut(&rusqlite::Row<'_>) -> Result<Vec<Cell>, String>,
) -> Result<(Vec<Vec<Cell>>, bool), String> {
    let (mut rows, mut weight, mut over) = (Vec::new(), 0, false);
    while let Some(row) = found.next().map_err(refusal)? {
        let cells = read(row)?;
        weight += cells.iter().map(Cell::weight).sum::<usize>();
        rows.push(cells);
        // One row past the cap says there are more, and nothing past it is read.
        if weight > rules::HELD_BYTES || rows.len() > rules::HELD_ROWS {
            over = true;
            break;
        }
    }
    rows.truncate(rules::HELD_ROWS);
    Ok((rows, over))
}

/// `names` with a number after each that came before, as SQLite renames them in a subquery.
fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut taken: Vec<String> = Vec::new();
    for name in names {
        let mut free = name.clone();
        let mut number = 0;
        while taken.contains(&free) {
            number += 1;
            free = format!("{name}:{number}");
        }
        taken.push(free);
    }
    taken
}

/// A refusal of a user's statement in plainer words where SQLite's say little.
fn refusal(error: rusqlite::Error) -> String {
    match error {
        rusqlite::Error::MultipleStatement => "Run one statement at a time.".into(),
        rusqlite::Error::InvalidParameterCount(..) => "A query takes no parameters.".into(),
        rusqlite::Error::Empty => "Nothing to run.".into(),
        error => match message(error) {
            reason if reason.contains("not authorized") || reason.contains("readonly database") => READ_ONLY.into(),
            reason => reason,
        },
    }
}

/// SQLite's own words for an error.
fn message(error: rusqlite::Error) -> String {
    let code = match &error {
        rusqlite::Error::SqliteFailure(failure, _) => Some(failure.code),
        rusqlite::Error::SqlInputError { error, .. } => Some(error.code),
        _ => None,
    };
    match code {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => return LOCKED.into(),
        // A sort of a table meets the heap's cap as a query does.
        Some(ErrorCode::OutOfMemory) => return OUT_OF_MEMORY.into(),
        _ => {}
    }
    match error {
        // rusqlite panics on a name that is not UTF-8 before the authorizer runs, and catches it, which refuses the
        // column. The authorizer itself refuses no read.
        rusqlite::Error::SqliteFailure(_, Some(text)) | rusqlite::Error::SqlInputError { msg: text, .. }
            if text.starts_with("access to ") && text.ends_with(" is prohibited") =>
        {
            NOT_UTF8.into()
        }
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
        connection.pragma_update(None, "hard_heap_limit", MAX_HEAP)?;
        connection.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE)?;
        connection.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, MAX_SQL)?;
        let stop = stop.clone();
        let over = move || stop.load(Ordering::Relaxed) || deadline.is_some_and(|deadline| Instant::now() >= deadline);
        connection.progress_handler(STOP_STEPS, Some(over))?;
        // One transaction for the job, so no commit lands between its statements.
        connection.execute_batch("BEGIN")?;
        // Last, since it refuses the statements above.
        connection.authorizer(Some(authorize))?;
        Ok(Self { connection, file: path.to_path_buf(), held: Arc::default() })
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
    /// virtual table are left out. A name that is not UTF-8 is shown as near as it can be, its table without columns.
    /// Since v0.21.0.
    pub fn tables(&self) -> Result<Vec<Table>, String> {
        // The `PRAGMA` statements, never the `pragma_…` tables: a table of the file with that name stands in for one.
        let listed = self.rows("PRAGMA main.table_list", [], |row| {
            Ok((text(row, 1)?, row.get::<_, String>(2)?, row.get::<_, bool>(4)?))
        })?;
        let mut tables: Vec<Table> = listed
            .into_iter()
            .filter(|(name, kind, _)| kind != "shadow" && !name.to_ascii_lowercase().starts_with("sqlite_"))
            .map(|(name, kind, without_rowid)| {
                let kind = match kind.as_str() {
                    "view" => Kind::View,
                    "virtual" => Kind::Virtual,
                    _ => Kind::Table,
                };
                Table { name, kind, columns: None, keyed: kind == Kind::Table && !without_rowid }
            })
            .collect();
        tables.sort_by(|a, b| (a.kind == Kind::View, &a.name).cmp(&(b.kind == Kind::View, &b.name)));
        // One query a table: a view SQLite cannot read would fail the whole list.
        for table in &mut tables {
            match self.columns(&table.name) {
                Ok((names, shown)) if !shown.is_empty() => {
                    table.columns = Some(shown.len());
                    table.keyed &= rules::rowid_alias(&names).is_some();
                }
                // A lock passes: it says nothing about the table.
                Err(reason) if locked(&reason) => return Err(reason),
                _ => table.keyed = false,
            }
        }
        Ok(tables)
    }

    /// Every column name of a table, and the names of those a `SELECT *` shows. A name that is not UTF-8 cannot be put
    /// in a statement, so its table is not read.
    fn columns(&self, table: &str) -> Result<(Vec<String>, Vec<String>), String> {
        let sql = format!("PRAGMA main.table_xinfo({})", rules::quoted(table));
        let all = self.rows(&sql, [], |row| Ok((row.get::<_, String>(1), row.get::<_, i64>(6)?)))?;
        let all: Vec<(String, i64)> = all
            .into_iter()
            .map(|(name, hidden)| Ok((name.map_err(|_| NOT_UTF8)?, hidden)))
            .collect::<Result<_, &str>>()?;
        let names = all.iter().map(|(name, _)| name.clone()).collect();
        Ok((names, all.into_iter().filter(|(_, hidden)| *hidden != 1).map(|(name, _)| name).collect()))
    }

    /// The columns, keys, indexes, and `CREATE` text of a table or a view. Since v0.21.0.
    pub fn schema(&self, table: &str) -> Result<Schema, String> {
        let pragma = |name: &str, of: &str| format!("PRAGMA main.{name}({})", rules::quoted(of));
        // `cid, name, type, notnull, dflt_value, pk, hidden`
        let columns = self.rows(&pragma("table_xinfo", table), [], |row| {
            let column = Column {
                name: text(row, 1)?,
                declared: text(row, 2)?,
                not_null: row.get(3)?,
                default: optional(row, 4)?,
                key: row.get(5)?,
            };
            Ok((column, row.get::<_, i64>(6)?))
        })?;
        let columns = columns.into_iter().filter(|(_, hidden)| *hidden != 1).map(|(column, _)| column).collect();
        // `seq, name, unique, origin, partial`
        let mut indexes = self.rows(&pragma("index_list", table), [], |row| {
            Ok(Index { name: text(row, 1)?, unique: row.get(2)?, columns: Vec::new() })
        })?;
        for index in &mut indexes {
            // `seqno, cid, name`
            let mut found = self
                .rows(&pragma("index_info", &index.name), [], |row| Ok((row.get::<_, i64>(0)?, optional(row, 2)?)))?;
            found.sort_by_key(|(at, _)| *at);
            index.columns = found.into_iter().map(|(_, name)| name).collect();
        }
        // `id, seq, table, from, to`
        let mut keys = self.rows(&pragma("foreign_key_list", table), [], |row| {
            let key = ForeignKey { from: text(row, 3)?, table: text(row, 2)?, to: optional(row, 4)? };
            Ok(((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?), key))
        })?;
        keys.sort_by_key(|(at, _)| *at);
        let foreign_keys = keys.into_iter().map(|(_, key)| key).collect();
        let sql = "SELECT sql FROM sqlite_schema WHERE name=?1 AND type IN ('table','view')";
        let sql = self.rows(sql, [table], |row| optional(row, 0))?.pop().flatten();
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
        let (names, shown) = self.columns(table)?;
        if names.is_empty() {
            // A name shown in another shape than the file holds it is not one that is gone.
            let shown_as = table.contains(char::REPLACEMENT_CHARACTER);
            return Err(if shown_as { NOT_UTF8.into() } else { format!("no such table: {table}") });
        }
        let listed = self.rows(&format!("PRAGMA main.table_list({})", rules::quoted(table)), [], |row| {
            Ok((text(row, 1)?, row.get::<_, String>(2)?, row.get::<_, bool>(4)?))
        })?;
        let has_rowid = listed.iter().any(|(name, kind, wr)| name == table && kind == "table" && !wr);
        let key = has_rowid.then(|| rules::rowid_alias(&names)).flatten();
        Ok((shown, key))
    }

    /// At most `limit` rows of a table, from `at`, in rowid order. Large values are cut and blobs are left unread. A
    /// source without a rowid takes `At::Offset` and `At::After(None)` only. Since v0.21.0.
    pub fn block(&self, table: &str, at: At, limit: usize) -> Result<Block, String> {
        let (columns, key) = self.source(table)?;
        self.read(table, columns, key, at, limit, false)
    }

    /// The first rows of a source that cannot be paged, filtered and sorted by `query`, up to `HELD_ROWS` rows or
    /// `HELD_BYTES`, and whether it has more. Since v0.21.0.
    pub fn held(&self, table: &str, query: &Query) -> Result<(Block, bool), String> {
        let (columns, _) = self.source(table)?;
        let sql = rules::held_sql(table, &columns, query, false);
        let mut statement = self.connection.prepare(&sql).map_err(message)?;
        let found = statement.query(params_from_iter(held_params(query))).map_err(message)?;
        let (rows, more) = hold(found, |row| cells(row, columns.len(), 0, rules::BLOCK_VALUE_BYTES))?;
        Ok((Block { columns, rowids: Vec::new(), rows }, more))
    }

    /// The rows of one statement the user wrote, filtered and sorted by `query`, held as a source that cannot be paged
    /// is, with each value whole up to `VALUE_BYTES`. Text after the statement refuses it, and so does anything but a
    /// read: nothing of a refused text runs. Since v0.21.0.
    pub fn query(&self, sql: &str, query: &Query) -> Result<(Block, bool), String> {
        // SQLite stops reading at a NUL, so what follows would be left out without a word.
        if sql.contains('\0') {
            return Err("The query holds a NUL character.".into());
        }
        let mut statement = self.prepare_read(sql)?;
        let columns = unique(statement.column_names().map(str::to_owned));
        let count = columns.len();
        if query.is_empty() {
            let found = statement.query([]).map_err(refusal)?;
            let (rows, more) = hold(found, |row| {
                bounded(count, rules::VALUE_BYTES, |column, most| Ok(cell(row.get_ref(column)?, ValueRef::Null, most)))
            })?;
            return Ok((Block { columns, rowids: Vec::new(), rows }, more));
        }
        // The statement as SQLite took it, without what follows it, named so a filter and a sort reach each column.
        let inner = statement.expanded_sql().ok_or("The query is too long to filter or sort.")?;
        let inner = inner.trim_end().trim_end_matches(';');
        let names: Vec<String> = (0..count).map(|column| column.to_string()).collect();
        let listed = names.iter().map(|name| rules::quoted(name)).collect::<Vec<_>>().join(",");
        let mut query = query.clone();
        if let Some(sort) = &mut query.sort {
            let at = columns.iter().position(|name| *name == sort.column).ok_or("The sorted column is gone.")?;
            sort.column.clone_from(&names[at]);
        }
        // A table the statement reads would be hidden by a wrapper of its name, so the name is one the text does not hold.
        let mut wrapper = String::from("q");
        while inner.to_ascii_lowercase().contains(&wrapper) {
            wrapper.push('q');
        }
        let held = rules::held_sql(&wrapper, &names, &query, true);
        let mut statement = self.prepare_read(&format!("WITH \"{wrapper}\"({listed}) AS (\n{inner}\n) {held}"))?;
        let found = statement.query(params_from_iter(held_params(&query))).map_err(refusal)?;
        let (rows, more) = hold(found, |row| cells(row, count, 0, rules::VALUE_BYTES))?;
        Ok((Block { columns, rowids: Vec::new(), rows }, more))
    }

    /// One statement that only reads, or why `sql` is not one.
    fn prepare_read(&self, sql: &str) -> Result<rusqlite::Statement<'_>, String> {
        let statement = self.connection.prepare(sql).map_err(refusal)?;
        // The authorizer refuses a write already; SQLite's own word on the statement is asked too.
        if statement.readonly() { Ok(statement) } else { Err(READ_ONLY.into()) }
    }

    /// Lists the rowids of the rows `query` keeps, in its order, up to `LIST_ROWS`, and says whether there are more.
    /// The first rowid is reported as it is found, and the next ones as they gather. Since v0.21.0.
    pub fn list(&self, table: &str, query: &Query, mut report: impl FnMut(Vec<i64>)) -> Result<bool, String> {
        let (columns, key) = self.source(table)?;
        let sql = rules::list_sql(table, &columns, key.ok_or("The table has no rowid to page by.")?, query);
        let params = std::iter::once(Value::Integer(rules::LIST_ROWS as i64 + 1)).chain(filter_params(query));
        let mut statement = self.connection.prepare(&sql).map_err(message)?;
        let mut found = statement.query(params_from_iter(params)).map_err(message)?;
        let (mut batch, mut listed, mut reported) = (Vec::new(), 0, None::<Instant>);
        while let Some(row) = found.next().map_err(message)? {
            if listed == rules::LIST_ROWS {
                report(batch);
                return Ok(true);
            }
            batch.push(row.get::<_, i64>(0).map_err(message)?);
            listed += 1;
            if reported.is_none_or(|at| at.elapsed() >= LIST_WAIT) {
                report(std::mem::take(&mut batch));
                reported = Some(Instant::now());
            }
        }
        report(batch);
        Ok(false)
    }

    /// The rows with `rowids`, in their order. A row that is gone is an empty one, so the others keep their places.
    /// Since v0.21.0.
    pub fn listed(&self, table: &str, rowids: &[i64]) -> Result<Block, String> {
        let (columns, key) = self.source(table)?;
        let (sql, _) =
            rules::block_sql(table, &columns, key, At::Row(0), false).ok_or("The table has no rowid to page by.")?;
        let mut statement = self.connection.prepare(&sql).map_err(message)?;
        let rows = rowids
            .iter()
            .map(|&rowid| {
                let mut found = statement.query([1, rowid]).map_err(message)?;
                let row = found.next().map_err(message)?;
                row.map_or_else(|| Ok(Vec::new()), |row| cells(row, columns.len(), 1, rules::BLOCK_VALUE_BYTES))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Block { columns, rowids: rowids.to_vec(), rows })
    }

    /// The row at `at`, its values whole up to `VALUE_BYTES` each, as a block of one row or none. Since v0.21.0.
    pub fn row(&self, table: &str, at: At) -> Result<Block, String> {
        let (columns, key) = self.source(table)?;
        self.read(table, columns, key, at, 1, true)
    }

    /// The row at place `at` of a source that cannot be paged, listed as `held` lists it under `query`, with its values
    /// whole. Such a source names no row, so the one at that place is taken only while it reads as `shown` did.
    pub fn held_row(&self, table: &str, query: &Query, at: u64, shown: &[Cell]) -> Result<Block, String> {
        let (columns, _) = self.source(table)?;
        // The statement `held` ran, so rows with equal sort values come in the same order.
        let sql = rules::held_sql(table, &columns, query, true);
        let mut statement = self.connection.prepare(&sql).map_err(message)?;
        let mut found = statement.query(params_from_iter(held_params(query))).map_err(message)?;
        let mut place = 0;
        while let Some(row) = found.next().map_err(message)? {
            if place == at {
                let cells = cells(row, columns.len(), 0, rules::VALUE_BYTES)?;
                if !rules::same_row(shown, &cells) {
                    break;
                }
                return Ok(Block { columns, rowids: Vec::new(), rows: vec![cells] });
            }
            place += 1;
        }
        Err("This row changed or moved. Press r to read again.".into())
    }

    /// One value of one row, up to `VALUE_BYTES`, or `None` when the row is gone. Since v0.21.0.
    pub fn value(&self, table: &str, at: At, column: usize) -> Result<Option<Cell>, String> {
        let (columns, key) = self.source(table)?;
        let column = columns.get(column).ok_or("The table has fewer columns now.")?.clone();
        let mut block = self.read(table, vec![column], key, at, 1, true)?;
        Ok(block.rows.pop().and_then(|mut row| row.pop()))
    }

    /// The rows of a block query.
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
        let mut statement = self.connection.prepare(&sql).map_err(message)?;
        let mut found = statement.query(params_from_iter(params)).map_err(message)?;
        let (mut rowids, mut rows) = (Vec::new(), Vec::new());
        while let Some(row) = found.next().map_err(message)? {
            if key.is_some() {
                rowids.push(row.get::<_, i64>(0).map_err(message)?);
            }
            rows.push(cells(row, columns.len(), first, most)?);
        }
        if matches!(at, At::Before(_)) {
            rowids.reverse();
            rows.reverse();
        }
        Ok(Block { columns, rowids, rows })
    }
}

/// A name or a text of the schema, as near as UTF-8 takes it.
fn text(row: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<String> {
    Ok(optional(row, column)?.unwrap_or_default())
}

/// `text`, or `None` for `NULL`.
fn optional(row: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<Option<String>> {
    Ok(match row.get_ref(column)? {
        ValueRef::Null => None,
        ValueRef::Text(read) => Some(String::from_utf8_lossy(read).into_owned()),
        _ => row.get::<_, Option<String>>(column)?,
    })
}

/// The `count` values of a result row, from its column `first` (`rules::block_sql`).
fn cells(row: &rusqlite::Row<'_>, count: usize, first: usize, most: usize) -> Result<Vec<Cell>, String> {
    let step = if rules::marked(count) { 2 } else { 1 };
    bounded(count, most, |column, most| {
        let at = first + step * column;
        let mark = if step == 2 { row.get_ref(at + 1)? } else { ValueRef::Null };
        Ok(cell(row.get_ref(at)?, mark, most))
    })
}

/// The `count` values of one row, each up to `most` bytes and together up to `HELD_BYTES`: one row of a view or a
/// query can name the same large value in every column.
fn bounded(
    count: usize,
    most: usize,
    mut read: impl FnMut(usize, usize) -> rusqlite::Result<Cell>,
) -> Result<Vec<Cell>, String> {
    let mut left = rules::HELD_BYTES;
    (0..count)
        .map(|column| {
            let value = read(column, most.min(left))?;
            left = left.saturating_sub(value.weight());
            Ok(value)
        })
        .collect::<rusqlite::Result<Vec<Cell>>>()
        .map_err(message)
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
