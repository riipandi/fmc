//! The SQLite viewer's pure rules and values: what a database file is, how it is opened so that nothing is written
//! beside it, the SQL that reads a block of its rows, and what a read gives. Since v0.21.0.

use std::fmt::Write as _;

/// The first bytes of every SQLite 3 database file. Since v0.21.0.
pub const MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The bytes of the header the open rule reads: the magic, the page size, then the write and read versions. Since
/// v0.21.0.
pub const HEADER_BYTES: u64 = 20;

/// The most result columns SQLite takes.
const MAX_RESULT_COLUMNS: usize = 2000;

/// Whether a table of `columns` columns is read with a mark for each value (`block_sql`). A wider one does not fit two
/// result columns for each, so its values are read whole and have no marks. Since v0.21.0.
pub fn marked(columns: usize) -> bool {
    columns * 2 < MAX_RESULT_COLUMNS
}

/// A block's text longer than this many bytes is cut to its first `PREFIX_CHARS` characters. Since v0.21.0.
pub const BLOCK_VALUE_BYTES: usize = 1024;

/// The characters a block keeps of a long text. Since v0.21.0.
const PREFIX_CHARS: usize = 256;

/// The most bytes one value is read with, for the row page and a copy. Since v0.21.0.
pub const VALUE_BYTES: usize = 1 << 20;

/// Whether a file that starts with `start` is a SQLite database, whatever its name. Since v0.21.0.
pub fn is_database(start: &[u8]) -> bool {
    start.starts_with(MAGIC)
}

/// How a database is opened, so that nothing is written beside it. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// A rollback journal: `mode=ro`.
    ReadOnly,
    /// A WAL database with no log to read: `immutable=1`.
    Immutable,
    /// A WAL database with its log and its shared memory: `mode=ro&readonly_shm=1`.
    SharedWal,
    /// A log with content that SQLite cannot read without writing: `immutable=1`, so the log's rows are missing.
    WalUnread,
}

/// The way to open a database, from its `header`, the size of its `-wal` file if there is one, and whether it has a
/// `-shm` file. `mode=ro` alone would create `-shm` and `-wal` beside a WAL database. Since v0.21.0.
pub fn open_mode(header: &[u8], wal: Option<u64>, shm: bool) -> OpenMode {
    // Bytes 18 and 19 are the file format's write and read versions; 2 is WAL.
    let wal_header = header.get(18..20).is_some_and(|versions| versions.contains(&2));
    let logged = wal.is_some_and(|size| size > 0);
    match (wal_header, logged, shm) {
        (true, true, true) => OpenMode::SharedWal,
        // Without `-shm` SQLite would have to create it. A log beside a rollback database is a leftover, which `mode=ro`
        // would read in place of the database, and create `-shm` for.
        (_, true, _) => OpenMode::WalUnread,
        (true, false, _) => OpenMode::Immutable,
        (false, false, _) => OpenMode::ReadOnly,
    }
}

/// The URI that opens the database at the absolute path `path` in `mode`. The path is percent-encoded byte by byte, so
/// a `%`, `?`, or `#` in a name stays part of the name. Since v0.21.0.
pub fn uri(path: &[u8], mode: OpenMode) -> String {
    let mut uri = String::from("file:");
    for &byte in path {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri.push_str(match mode {
        OpenMode::ReadOnly => "?mode=ro",
        OpenMode::Immutable | OpenMode::WalUnread => "?immutable=1",
        OpenMode::SharedWal => "?mode=ro&readonly_shm=1",
    });
    uri
}

/// A name as an SQL identifier. Since v0.21.0.
pub fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The name that reads a table's rowid: a column of the same name hides each of the three, and a table that hides them
/// all has no rowid that can be read. Since v0.21.0.
pub fn rowid_alias(columns: &[String]) -> Option<&'static str> {
    ["rowid", "_rowid_", "oid"].into_iter().find(|alias| !columns.iter().any(|name| name.eq_ignore_ascii_case(alias)))
}

/// Which rows of a table a block holds. A block next to a known one starts from its rowid; only a far jump counts rows.
/// Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The rows after this rowid, or the first rows.
    After(Option<i64>),
    /// The rows before this rowid, or the last rows.
    Before(Option<i64>),
    /// The rows from this position, counted from 0.
    Offset(u64),
    /// The row with this rowid.
    Row(i64),
}

/// The query of a block of `table`'s rows, and the value of its `?2`; `?1` is the most rows. With `key`, the rowid's
/// name, the first result column is the rowid and the rows are in its order (`Before` rows come last first). Then each
/// column is two result columns: its value, cut or left out when it is large, and a mark, which is `-1 - size` for a
/// blob and the size for a text that was cut (one result column, the value, when the table is not `marked`). `whole` reads a value for the row page, not for a cell. `None` when `at`
/// names a rowid and there is no `key`. Since v0.21.0.
pub fn block_sql(
    table: &str,
    columns: &[String],
    key: Option<&str>,
    at: At,
    whole: bool,
) -> Option<(String, Option<i64>)> {
    let table = quoted(table);
    let (most, chars) = if whole { (VALUE_BYTES, VALUE_BYTES) } else { (BLOCK_VALUE_BYTES, PREFIX_CHARS) };
    let guarded = marked(columns.len());
    let key = key.map(|name| format!("{table}.{name}"));
    let mut selected: Vec<String> = key.iter().cloned().collect();
    selected.extend(columns.iter().map(|name| {
        // Qualified: SQLite reads a quoted name it does not know as a string.
        let column = format!("{table}.{}", quoted(name));
        if !guarded {
            return column;
        }
        // `typeof` and `octet_length` do not load the value, so a large blob costs nothing.
        format!(
            "CASE WHEN typeof({column})='blob' THEN NULL WHEN octet_length({column})>{most} \
             THEN substr({column},1,{chars}) ELSE {column} END,\
             CASE WHEN typeof({column})='blob' THEN -1-octet_length({column}) \
             WHEN octet_length({column})>{most} THEN octet_length({column}) END"
        )
    }));
    let mut sql = format!("SELECT {} FROM {table}", selected.join(","));
    let value = match (at, &key) {
        (At::After(None), Some(key)) => {
            let _ = write!(sql, " ORDER BY {key} LIMIT ?1");
            None
        }
        (At::After(Some(rowid)), Some(key)) => {
            let _ = write!(sql, " WHERE {key}>?2 ORDER BY {key} LIMIT ?1");
            Some(rowid)
        }
        (At::Before(None), Some(key)) => {
            let _ = write!(sql, " ORDER BY {key} DESC LIMIT ?1");
            None
        }
        (At::Before(Some(rowid)), Some(key)) => {
            let _ = write!(sql, " WHERE {key}<?2 ORDER BY {key} DESC LIMIT ?1");
            Some(rowid)
        }
        (At::Row(rowid), Some(key)) => {
            let _ = write!(sql, " WHERE {key}=?2 LIMIT ?1");
            Some(rowid)
        }
        (At::Offset(offset), key) => {
            if let Some(key) = key {
                let _ = write!(sql, " ORDER BY {key}");
            }
            sql.push_str(" LIMIT ?1 OFFSET ?2");
            Some(i64::try_from(offset).unwrap_or(i64::MAX))
        }
        (At::After(None), None) => {
            sql.push_str(" LIMIT ?1");
            None
        }
        _ => return None,
    };
    Some((sql, value))
}

/// One value of a row. SQLite types belong to the value, not to its column. Since v0.21.0.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    /// A text of `bytes` bytes; `cut` when `text` holds only its start.
    Text {
        text: String,
        bytes: u64,
        cut: bool,
    },
    /// A blob, which is never read: its size alone.
    Blob {
        bytes: u64,
    },
}

impl Cell {
    /// A text cell from `read`, the bytes that were read of a value of `bytes` bytes (the whole value when `None`),
    /// cut to at most `most` bytes at a character. Since v0.21.0.
    pub fn text(read: &[u8], bytes: Option<u64>, most: usize) -> Cell {
        // Only the start is converted, and no more than that is held: a value can be far larger than the cell keeps.
        let start = &read[..read.len().min(most.saturating_add(4))];
        let mut text = String::from_utf8_lossy(start).into_owned();
        let cut = bytes.is_some() || read.len() > most || text.len() > most;
        text.truncate(text.floor_char_boundary(most));
        text.shrink_to_fit();
        Cell::Text { bytes: bytes.unwrap_or(read.len() as u64), text, cut }
    }
}

/// What a name in the schema is. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Table,
    Virtual,
    View,
}

/// A table or a view, as the overview lists it. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub kind: Kind,
    /// `None` when SQLite cannot read the columns, as for a view of a function it does not have.
    pub columns: Option<usize>,
}

/// A column of a table. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// The type as the `CREATE` text declares it, which may be empty.
    pub declared: String,
    pub not_null: bool,
    pub default: Option<String>,
    /// The column's position in the primary key, from 1, or 0.
    pub key: u32,
}

/// An index of a table. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index {
    pub name: String,
    pub unique: bool,
    /// The indexed columns in order; an expression has no name.
    pub columns: Vec<Option<String>>,
}

/// One column of a foreign key. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignKey {
    pub from: String,
    pub table: String,
    /// `None` when the key names the other table's primary key.
    pub to: Option<String>,
}

/// What the schema page shows of a table or a view. Since v0.21.0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Schema {
    pub columns: Vec<Column>,
    pub indexes: Vec<Index>,
    pub foreign_keys: Vec<ForeignKey>,
    /// The `CREATE` text.
    pub sql: Option<String>,
}

/// A run of a table's rows. Since v0.21.0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub columns: Vec<String>,
    /// Each row's rowid, or empty when the source has none that can be read.
    pub rowids: Vec<i64>,
    pub rows: Vec<Vec<Cell>>,
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
