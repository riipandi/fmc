//! The SQLite viewer's pure rules and values: what a database file is, how it is opened so that nothing is written
//! beside it, the SQL that reads a block of its rows, and what a read gives. Since v0.21.0.

use std::collections::{BTreeMap, VecDeque};
use std::fmt::Write as _;

use super::binary::format_size;
use crate::text::display_text;

mod query;
mod refresh;
pub use query::{LIST_ROWS, Query, Sorted, held_sql, list_sql};
pub use refresh::{RECOUNT, around, blocks, count_gap};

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

/// The rows of one block. Since v0.21.0.
pub const BLOCK_ROWS: usize = 256;

/// The most blocks a grid keeps, and the most bytes they may take. The blocks on screen stay whatever they weigh.
/// Since v0.21.0.
pub const CACHE_BLOCKS: usize = 16;
pub const CACHE_BYTES: usize = 64 << 20;

/// The most rows, and bytes, held of a source that cannot be paged by rowid. Since v0.21.0.
pub const HELD_ROWS: usize = 10_000;
pub const HELD_BYTES: usize = 64 << 20;

/// The narrowest and the widest a grid draws a column. Since v0.21.0.
const COLUMN_MIN: usize = 4;
pub const COLUMN_MAX: usize = 40;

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

/// `SELECT` and `FROM` of `table`'s rows: with `key`, the rowid's name, the rowid first; then each column as two result
/// columns, its value and its mark (`block_sql`).
fn select_sql(table: &str, columns: &[String], key: Option<&str>, whole: bool) -> String {
    let table = quoted(table);
    let (most, chars) = if whole { (VALUE_BYTES, VALUE_BYTES) } else { (BLOCK_VALUE_BYTES, PREFIX_CHARS) };
    let guarded = marked(columns.len());
    let mut selected: Vec<String> = key.iter().map(|name| format!("{table}.{name}")).collect();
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
    format!("SELECT {} FROM {table}", selected.join(","))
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
    let mut sql = select_sql(table, columns, key, whole);
    let table = quoted(table);
    let key = key.map(|name| format!("{table}.{name}"));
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

    /// The type SQLite holds the value as. Since v0.21.0.
    pub fn type_name(&self) -> &'static str {
        match self {
            Cell::Null => "NULL",
            Cell::Integer(_) => "INTEGER",
            Cell::Real(_) => "REAL",
            Cell::Text { .. } => "TEXT",
            Cell::Blob { .. } => "BLOB",
        }
    }

    /// The value's size, where it says something: a text's or a blob's bytes, and a real's eight. Since v0.21.0.
    pub fn bytes(&self) -> Option<u64> {
        match self {
            Cell::Null | Cell::Integer(_) => None,
            Cell::Real(_) => Some(8),
            Cell::Text { bytes, .. } | Cell::Blob { bytes } => Some(*bytes),
        }
    }

    /// The value on one line for the screen: a newline shows as `↵`, a cut text ends with `…`, and no control character
    /// is left. Since v0.21.0.
    pub fn shown(&self) -> String {
        match self {
            Cell::Null => "NULL".into(),
            Cell::Integer(number) => number.to_string(),
            Cell::Real(number) => real(*number),
            Cell::Text { text, cut, .. } => {
                // No line of the screen holds more than a block's share of a value.
                let start = &text[..text.floor_char_boundary(BLOCK_VALUE_BYTES)];
                let mut line = display_text(start).replace('\n', "↵").replace('\t', " ");
                if *cut || start.len() < text.len() {
                    line.push('…');
                }
                line
            }
            Cell::Blob { bytes } => format!("<blob {}>", size(*bytes)),
        }
    }

    /// The text a copy of the value takes, or why it takes none: a cut value is never copied, and a blob is never read.
    /// Since v0.21.0.
    pub fn copied(&self) -> Result<String, String> {
        match self {
            Cell::Null => Ok("NULL".into()),
            Cell::Integer(number) => Ok(number.to_string()),
            Cell::Real(number) => Ok(real(*number)),
            Cell::Text { text, cut: false, .. } => Ok(text.clone()),
            Cell::Text { bytes, .. } => {
                Err(format!("This value is {}; a value past {} is not copied.", size(*bytes), size(VALUE_BYTES as u64)))
            }
            Cell::Blob { bytes } => Err(format!("A blob is not read, so its {} are not copied.", size(*bytes))),
        }
    }

    /// The memory the cell takes. Since v0.21.0.
    pub fn weight(&self) -> usize {
        let held = match self {
            Cell::Text { text, .. } => text.capacity(),
            _ => 0,
        };
        size_of::<Cell>() + held
    }
}

/// Whether `whole`, a row read with its values whole, is the one a grid showed as `shown`, whose long texts are cut.
pub fn same_row(shown: &[Cell], whole: &[Cell]) -> bool {
    shown.len() == whole.len()
        && shown.iter().zip(whole).all(|pair| match pair {
            (Cell::Text { text, bytes, cut: true }, Cell::Text { text: all, bytes: size, cut: long }) => {
                // A value cut in both reads says its size twice; the second cut can also be the shorter, when the row
                // as a whole is past what is held.
                all.starts_with(text.as_str()) && (!long || bytes == size) || *long && text.starts_with(all.as_str())
            }
            (Cell::Text { text, .. }, Cell::Text { text: all, .. }) => text == all,
            (shown, whole) => shown == whole,
        })
}

/// A real as SQLite writes it: with its point, `8.0` for a whole one.
fn real(number: f64) -> String {
    format!("{number:?}")
}

fn size(bytes: u64) -> String {
    format_size(bytes)
}

/// The row of `cells` as a JSON object, its keys in column order, and whether it holds a blob, which is written as its
/// size. A number stays a number and `NULL` is `null`. A cut value refuses the whole row. Since v0.21.0.
pub fn row_json(columns: &[String], cells: &[Cell]) -> Result<(String, bool), String> {
    let text = |value: &str| serde_json::Value::from(value).to_string();
    let mut blobs = false;
    let mut fields = Vec::with_capacity(cells.len());
    for (name, cell) in columns.iter().zip(cells) {
        let value = match cell {
            Cell::Null => "null".into(),
            Cell::Integer(number) => number.to_string(),
            // JSON has no infinity: it is written as the text SQLite shows.
            Cell::Real(number) if number.is_infinite() => text(if *number < 0.0 { "-Inf" } else { "Inf" }),
            Cell::Real(number) => real(*number),
            Cell::Text { .. } => text(&cell.copied().map_err(|reason| format!("{name}: {reason}"))?),
            Cell::Blob { bytes } => {
                blobs = true;
                format!("{{\"blob_bytes\":{bytes}}}")
            }
        };
        fields.push(format!("{}:{value}", text(name)));
    }
    Ok((format!("{{{}}}", fields.join(",")), blobs))
}

/// Each column's width in cells, from its name and `rows`, 4 to 40. Since v0.21.0.
pub fn widths(columns: &[String], rows: &[Vec<Cell>], measure: &dyn Fn(&str) -> usize) -> Vec<usize> {
    columns
        .iter()
        .enumerate()
        .map(|(column, name)| {
            let mut wide = measure(&display_text(name));
            for cell in rows.iter().filter_map(|row| row.get(column)) {
                if wide >= COLUMN_MAX {
                    break;
                }
                wide = wide.max(measure(&cell.shown()));
            }
            wide.clamp(COLUMN_MIN, COLUMN_MAX)
        })
        .collect()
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
    /// Whether its rows can be paged by rowid. A view, a virtual table, a table without a rowid, and one whose columns
    /// hide every name of the rowid are held instead.
    pub keyed: bool,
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

/// The blocks a grid holds of a table paged by rowid, by their place: block `b` is the rows from `b * BLOCK_ROWS`.
/// Since v0.21.0.
#[derive(Debug, Default)]
pub struct Cache {
    blocks: BTreeMap<u64, (Block, usize)>,
    /// The blocks in the order they came, the oldest first.
    order: VecDeque<u64>,
    bytes: usize,
}

impl Cache {
    /// Since v0.21.0.
    pub fn contains(&self, block: u64) -> bool {
        self.blocks.contains_key(&block)
    }

    /// Since v0.21.0.
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Since v0.21.0.
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Since v0.21.0.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// The rows of block `block`, when it is held. Since v0.21.0.
    pub fn block(&self, block: u64) -> Option<&[Vec<Cell>]> {
        self.blocks.get(&block).map(|(block, _)| block.rows.as_slice())
    }

    /// The row at position `row`, from 0, when its block is held. Since v0.21.0.
    pub fn row(&self, row: u64) -> Option<&[Cell]> {
        let (block, at) = self.place(row);
        block?.rows.get(at).map(Vec::as_slice)
    }

    /// The rowid of the row at position `row`, when its block is held. Since v0.21.0.
    pub fn rowid(&self, row: u64) -> Option<i64> {
        let (block, at) = self.place(row);
        block?.rowids.get(at).copied()
    }

    fn place(&self, row: u64) -> (Option<&Block>, usize) {
        let rows = BLOCK_ROWS as u64;
        (self.blocks.get(&(row / rows)).map(|(block, _)| block), (row % rows) as usize)
    }

    /// How to read block `block`, and how many rows: from the rowid of a block beside it, the end of the table in
    /// descending order, and by position only for a jump. Since v0.21.0.
    pub fn block_read(&self, block: u64, total: Option<u64>) -> (At, usize) {
        let rows = BLOCK_ROWS as u64;
        let first = block * rows;
        if block == 0 {
            return (At::After(None), BLOCK_ROWS);
        }
        if let Some(rowid) = self.rowid(first - 1) {
            return (At::After(Some(rowid)), BLOCK_ROWS);
        }
        if let Some(rowid) = self.rowid(first + rows) {
            return (At::Before(Some(rowid)), BLOCK_ROWS);
        }
        match total {
            Some(total) if total > first && total <= first + rows => (At::Before(None), (total - first) as usize),
            _ => (At::Offset(first), BLOCK_ROWS),
        }
    }

    /// How to read the one row at position `row`: by its rowid, or from the row beside it, and by position only for a
    /// jump. Since v0.21.0.
    pub fn row_read(&self, row: u64) -> At {
        if let Some(rowid) = self.rowid(row) {
            At::Row(rowid)
        } else if let Some(rowid) = row.checked_sub(1).and_then(|before| self.rowid(before)) {
            At::After(Some(rowid))
        } else if let Some(rowid) = self.rowid(row + 1) {
            At::Before(Some(rowid))
        } else {
            At::Offset(row)
        }
    }

    /// Takes block `block`, and drops the oldest others while there are too many or they weigh too much. The blocks in
    /// `keep` stay. Since v0.21.0.
    pub fn insert(&mut self, block: u64, rows: Block, keep: &[u64]) {
        let weight = rows.rows.iter().flatten().map(Cell::weight).sum();
        if let Some((_, old)) = self.blocks.insert(block, (rows, weight)) {
            self.bytes -= old;
            self.order.retain(|&held| held != block);
        }
        self.bytes += weight;
        self.order.push_back(block);
        let mut at = 0;
        while (self.blocks.len() > CACHE_BLOCKS || self.bytes > CACHE_BYTES) && at < self.order.len() {
            let oldest = self.order[at];
            if oldest == block || keep.contains(&oldest) {
                at += 1;
                continue;
            }
            self.order.remove(at);
            if let Some((_, weight)) = self.blocks.remove(&oldest) {
                self.bytes -= weight;
            }
        }
    }
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
