//! Read-only access to a SQLite database. Each job opens its own short connection, in the way that writes nothing
//! beside the file (`fmc::reader::database::open_mode`), and guards it before its first query: a read-only connection
//! alone still writes a file with `VACUUM INTO`. This is the only module that names `rusqlite`. Since v0.21.0.

use std::ffi::c_int;
use std::fs::{self, File};
use std::io::Read;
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
use rusqlite::{Connection, OpenFlags, params_from_iter};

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
/// The pragmas that only describe the schema, and `data_version`, which FTS5 runs inside its queries.
const PRAGMAS: [&str; 6] =
    ["table_list", "table_xinfo", "index_list", "index_info", "foreign_key_list", "data_version"];

/// A database open for one job.
pub struct Database {
    connection: Connection,
    /// The file opened, links resolved.
    file: PathBuf,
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
    /// The text a copy takes with its notice, or why there is none.
    Copy(Result<(String, String), String>),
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

/// Whether `reason` is another program's lock.
pub fn locked(reason: &str) -> bool {
    reason.contains("locked") || reason.contains("busy")
}

/// The parameters of `rules::held_sql`: the most rows, one more than are held to say whether there is more, and the
/// filter's pattern.
fn held_params(query: &Query) -> impl Iterator<Item = Value> {
    std::iter::once(Value::Integer(rules::HELD_ROWS as i64 + 1)).chain(query.pattern().map(Value::Text))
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
        if weight > rules::HELD_BYTES {
            over = true;
            break;
        }
    }
    let more = over || rows.len() > rules::HELD_ROWS;
    rows.truncate(rules::HELD_ROWS);
    Ok((rows, more))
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
            reason if reason == "out of memory" => "The query needs more than 256 MiB of memory.".into(),
            reason => reason,
        },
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
        connection.pragma_update(None, "hard_heap_limit", MAX_HEAP)?;
        connection.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE)?;
        connection.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, MAX_SQL)?;
        let stop = stop.clone();
        let over = move || stop.load(Ordering::Relaxed) || deadline.is_some_and(|deadline| Instant::now() >= deadline);
        connection.progress_handler(STOP_STEPS, Some(over))?;
        // Last, since it refuses the pragma above.
        connection.authorizer(Some(authorize))?;
        Ok(Self { connection, file: path.to_path_buf() })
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
        let sql = "SELECT name, type, wr FROM pragma_table_list WHERE schema='main' AND type<>'shadow' \
                   AND name NOT LIKE 'sqlite!_%' ESCAPE '!' ORDER BY type='view', name";
        let mut tables = self.rows(sql, [], |row| {
            let kind = match row.get::<_, String>(1)?.as_str() {
                "view" => Kind::View,
                "virtual" => Kind::Virtual,
                _ => Kind::Table,
            };
            let keyed = kind == Kind::Table && !row.get::<_, bool>(2)?;
            Ok(Table { name: row.get(0)?, kind, columns: None, keyed })
        })?;
        // One query a table: a view SQLite cannot read would fail the whole list.
        for table in &mut tables {
            match self.columns(&table.name) {
                Ok((names, shown)) => {
                    table.columns = Some(shown.len());
                    table.keyed &= rules::rowid_alias(&names).is_some();
                }
                // A lock passes: it says nothing about the table.
                Err(reason) if locked(&reason) => return Err(reason),
                Err(_) => table.keyed = false,
            }
        }
        Ok(tables)
    }

    /// Every column name of a table, and the names of those a `SELECT *` shows.
    fn columns(&self, table: &str) -> Result<(Vec<String>, Vec<String>), String> {
        let sql = "SELECT name, hidden FROM pragma_table_xinfo(?1)";
        let all = self.rows(sql, [table], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;
        let names = all.iter().map(|(name, _)| name.clone()).collect();
        Ok((names, all.into_iter().filter(|(_, hidden)| *hidden != 1).map(|(name, _)| name).collect()))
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
        let (names, shown) = self.columns(table)?;
        if names.is_empty() {
            return Err(format!("no such table: {table}"));
        }
        let sql = "SELECT type='table' AND NOT wr FROM pragma_table_list WHERE schema='main' AND name=?1";
        let has_rowid = self.rows(sql, [table], |row| row.get::<_, bool>(0))?.contains(&true);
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
        let held = rules::held_sql("q", &names, &query, true);
        let mut statement = self.prepare_read(&format!("WITH \"q\"({listed}) AS (\n{inner}\n) {held}"))?;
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
        let params = std::iter::once(Value::Integer(rules::LIST_ROWS as i64 + 1));
        let params = params.chain(query.pattern().map(Value::Text));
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

    /// One value of one row, up to `VALUE_BYTES`, or `None` when the row is gone. Since v0.21.0.
    pub fn value(&self, table: &str, at: At, column: usize) -> Result<Option<Cell>, String> {
        let (columns, key) = self.source(table)?;
        let column = columns.get(column).ok_or("The table has fewer columns now.")?.clone();
        let mut block = self.read(table, vec![column], key, at, 1, true)?;
        Ok(block.rows.pop().and_then(|mut row| row.pop()))
    }

    /// How many rows of a table come before `rowid`, walking only those.
    fn count_before(&self, table: &str, key: &str, rowid: i64) -> Result<u64, String> {
        let table = rules::quoted(table);
        let sql = format!("SELECT count(*) FROM {table} WHERE {table}.{key}<?1");
        self.connection.query_row(&sql, [rowid], |row| row.get::<_, i64>(0)).map(i64::cast_unsigned).map_err(message)
    }

    /// The blocks around the cursor of a table paged by rowid, after it changed. The cursor stays on the row `rowid`,
    /// and on the place `cursor` when that row is gone. Without `count` the cursor keeps its place number, unless the
    /// read reaches the table's start, which settles it.
    fn around(
        &self,
        table: &str,
        cursor: u64,
        rowid: Option<i64>,
        (offset, viewport): (u64, u64),
        count: bool,
        whole: bool,
    ) -> Result<Fresh, String> {
        let (_, key) = self.source(table)?;
        let key = key.ok_or("The table has no rowid to page by.")?;
        let (mut total, mut place) = (None, cursor);
        if count {
            let rows = self.count(table)?;
            total = Some(rows);
            place = match rowid {
                Some(rowid) => self.count_before(table, key, rowid)?,
                None => cursor.min(rows.saturating_sub(1)),
            };
        }
        let most = |rows: u64| usize::try_from(rows).unwrap_or(usize::MAX);
        // Once, so a program that keeps inserting cannot keep this reading.
        let mut settle = !count;
        loop {
            let (above, below) = rules::around(place, offset, viewport);
            // One row more before the cursor says whether the block at the start is the table's first.
            let (mut read, present, at) = match rowid {
                Some(rowid) => {
                    let after = self.block(table, At::After(rowid.checked_sub(1)), most(below))?;
                    let before = self.block(table, At::Before(Some(rowid)), most(above) + 1)?;
                    (before, after.rowids.first() == Some(&rowid), Some(after))
                }
                None => (self.block(table, At::Offset(place - above), most(above + below))?, false, None),
            };
            let mut start = place - above;
            let mut ends = read.rows.len() < most(above + below);
            if let Some(after) = at {
                let preceding = read.rows.len() as u64;
                if preceding > above {
                    if start == 0
                        && std::mem::take(&mut settle)
                        && let Some(rowid) = rowid
                    {
                        let before = self.count_before(table, key, rowid)?;
                        if before != place {
                            place = before;
                            continue;
                        }
                    }
                    read.rows.remove(0);
                    read.rowids.remove(0);
                } else if !count {
                    // Every row before the cursor's is here, so its place is known.
                    (place, start) = (preceding, 0);
                } else {
                    start = place.saturating_sub(preceding);
                }
                ends = after.rows.len() < most(below);
                read.rowids.extend(after.rowids);
                read.rows.extend(after.rows);
            }
            let past = start + read.rows.len() as u64;
            // A row that is gone leaves the cursor at its place.
            let cursor = if present { place } else { cursor };
            let total = total.or_else(|| (ends && (past > 0 || start == 0)).then_some(past));
            let cursor = total.map_or(cursor, |total| cursor.min(total.saturating_sub(1)));
            let row = if whole && total != Some(0) {
                let at = match rowid {
                    Some(rowid) if present => At::Row(rowid),
                    _ => At::Offset(cursor),
                };
                let mut found = self.row(table, at)?;
                found.rows.pop().map(|cells| (found.rowids.first().copied(), cells))
            } else {
                None
            };
            let blocks = rules::blocks(start, read, ends);
            return Ok(Fresh { blocks, cursor, total, counted: count, row });
        }
    }

    /// The blocks of a filtered or sorted list by their rowids, with the row `row` whole.
    fn relisted(&self, table: &str, blocks: &[(u64, Vec<i64>)], row: Option<i64>) -> Result<Fresh, String> {
        let blocks = blocks
            .iter()
            .map(|(number, rowids)| Ok((*number, self.listed(table, rowids)?)))
            .collect::<Result<_, String>>()?;
        let row = match row {
            Some(rowid) => {
                let mut found = self.row(table, At::Row(rowid))?;
                found.rows.pop().map(|cells| (Some(rowid), cells))
            }
            None => None,
        };
        Ok(Fresh { blocks, row, ..Fresh::default() })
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
