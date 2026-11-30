//! A folder's listing as the folder view reads it: one row per entry with the details its columns show, and the pure
//! formatting of each cell and the fitting of the columns to a width. The listing itself is I/O and lives in
//! `services/fs.rs`; the owner and group names come from `services/users.rs`. Since v0.16.0.

use std::cmp::Ordering;
use std::path::Path;

use crate::reader::binary::format_size;

use super::natural_key;

/// The cells before the first column's text: the reader's text inset, which the table's name starts after. Since v0.18.0.
pub const INSET: usize = 2;

/// The cells after the last column, so the rule and the summary end short of the pane's edge. Since v0.18.0.
pub const RIGHT: usize = 1;

/// The cells between two columns, and between the name and the first column. Since v0.18.0.
pub const GAP: usize = 2;

/// What the folder table sorts its rows by. The names are the ones `folder_sort` keeps in the state file. Since v0.18.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    Name,
    Size,
    Modified,
    Extension,
}

impl SortBy {
    /// The column's name in the state file. Since v0.18.0.
    pub fn name(self) -> &'static str {
        match self {
            SortBy::Name => "name",
            SortBy::Size => "size",
            SortBy::Modified => "modified",
            SortBy::Extension => "extension",
        }
    }

    /// The column a name in the state file names. Since v0.18.0.
    pub fn named(value: &str) -> Option<Self> {
        [SortBy::Name, SortBy::Size, SortBy::Modified, SortBy::Extension].into_iter().find(|by| by.name() == value)
    }
}

/// The table's order: its column, and whether it runs in reverse. Since v0.18.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sort {
    pub by: SortBy,
    pub desc: bool,
}

impl Sort {
    /// The state file's text for the order: the column's name, and ` desc` when it runs in reverse. Since v0.18.0.
    pub fn text(self) -> String {
        if self.desc { format!("{} desc", self.by.name()) } else { self.by.name().into() }
    }

    /// The order a state file's text names, or `None` for any other text. Since v0.18.0.
    pub fn parse(text: &str) -> Option<Self> {
        let mut words = text.split(' ');
        let by = SortBy::named(words.next()?)?;
        let desc = match words.next() {
            None => false,
            Some("desc") => true,
            Some(_) => return None,
        };
        words.next().is_none().then_some(Self { by, desc })
    }

    /// Whether the header of `column` marks this order: `None` is the name column. The extension sort marks the kind
    /// column, which shows each file's extension. Since v0.18.0.
    pub fn marks(self, column: Option<Column>) -> bool {
        match column {
            None => self.by == SortBy::Name,
            Some(column) => match self.by {
                SortBy::Name => false,
                SortBy::Size => column == Column::Size,
                SortBy::Modified => column == Column::Modified,
                SortBy::Extension => column == Column::Kind,
            },
        }
    }
}

/// Orders rows for the table: folders first, then the column in its order (reversed when `desc`), then the name. The
/// name order is natural (`scroll-2` before `scroll-10`), as the folder table's names read. Since v0.18.0.
pub fn sort_rows(rows: &mut [Row], sort: Sort) {
    // Each row's key is built once: a collator call per comparison took most of a 100 000-row listing. The natural name
    // is the last key, so a name that sorts equal by the column keeps the name order.
    rows.sort_by_cached_key(|row| {
        let column = match sort.by {
            SortBy::Name => natural_key(&row.name),
            SortBy::Size => row.size.unwrap_or(0).to_be_bytes().to_vec(),
            // The sign bit flips so that the bytes of a time before the epoch sort first.
            SortBy::Modified => ((row.modified.secs as u64) ^ (1 << 63)).to_be_bytes().to_vec(),
            SortBy::Extension => extension(&row.name).into_bytes(),
        };
        let name = if sort.by == SortBy::Name { Vec::new() } else { natural_key(&row.name) };
        (u8::from(!row.is_folder()), Ordered { bytes: column, desc: sort.desc }, name)
    });
}

/// A column's sort key: its bytes, in reverse order when the sort is descending. Since v0.20.0.
#[derive(PartialEq, Eq)]
struct Ordered {
    bytes: Vec<u8>,
    desc: bool,
}

impl Ord for Ordered {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = self.bytes.cmp(&other.bytes);
        if self.desc { order.reverse() } else { order }
    }
}

impl PartialOrd for Ordered {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A name's lowercase extension, or an empty text. Since v0.18.0.
fn extension(name: &str) -> String {
    Path::new(name).extension().map_or_else(String::new, |ext| ext.to_string_lossy().to_lowercase())
}

/// The most entries a folder's `items` counts: a folder past a thousand shows `1000+`. Since v0.16.0.
pub const ITEMS_CAP: usize = 1001;

/// The least cells the name keeps when columns drop to fit a row. Since v0.16.0.
pub const NAME_MIN: usize = 16;

/// The columns after the name, named as `folder_columns` names them. The git state is the name's colour, not a column.
/// Since v0.16.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Size,
    Modified,
    Permissions,
    Owner,
    Group,
    Kind,
    Items,
}

impl Column {
    /// Every column, in the order the schema lists them. Since v0.16.0.
    pub const ALL: [Column; 7] = [
        Column::Size,
        Column::Modified,
        Column::Permissions,
        Column::Owner,
        Column::Group,
        Column::Kind,
        Column::Items,
    ];

    /// The column's name in `settings.json`, which is also its header. Since v0.16.0.
    pub fn name(self) -> &'static str {
        match self {
            Column::Size => "size",
            Column::Modified => "modified",
            Column::Permissions => "permissions",
            Column::Owner => "owner",
            Column::Group => "group",
            Column::Kind => "kind",
            Column::Items => "items",
        }
    }

    /// The column a name in `settings.json` names, or `None` for any other text. Since v0.16.0.
    pub fn named(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column| column.name() == value)
    }
}

/// A modification time: seconds since the Unix epoch, and the local offset from UTC at that instant, in seconds. The
/// offset is read from the system's time zone rules by the service, so the core formats the time without I/O.
/// Since v0.16.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Modified {
    pub secs: i64,
    pub offset: i32,
}

/// One entry of a folder listing. Since v0.16.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    /// `folder`, `link → ` and the target, `other` for a device, pipe, or socket, or the file's lowercase extension
    /// (`file` when it has none).
    pub kind: String,
    /// The size in bytes; `None` for a folder, whose size column is blank.
    pub size: Option<u64>,
    pub modified: Modified,
    /// The birth time, where the file system keeps one; the details line leaves it out otherwise. Since v0.19.0.
    pub created: Option<Modified>,
    /// The file type and permission bits, as `lstat` reports them.
    pub mode: u32,
    pub owner: String,
    pub group: String,
    /// The entries of a folder, at most `ITEMS_CAP`; `None` when the row was not counted or the folder cannot be read.
    pub items: Option<usize>,
}

impl Row {
    /// Whether the row is a folder, by its file type (a link to one is not). Since v0.16.0.
    pub fn is_folder(&self) -> bool {
        self.mode & 0o170000 == 0o040000
    }

    /// Whether the row is a symbolic link, by its file type. Since v0.18.0.
    pub fn is_link(&self) -> bool {
        self.mode & 0o170000 == 0o120000
    }
}

/// The text of one column of a row. Since v0.16.0.
pub fn cell(row: &Row, column: Column) -> String {
    match column {
        Column::Size => row.size.map_or_else(String::new, format_size),
        Column::Modified => modified_text(row.modified),
        Column::Permissions => permissions(row.mode),
        Column::Owner => row.owner.clone(),
        Column::Group => row.group.clone(),
        Column::Kind => row.kind.clone(),
        Column::Items => items_text(row.items),
    }
}

/// The fields of a row's details line, before the table fits them to its width. The size is `None` for a folder, and
/// the created time for a file system that keeps none. Since v0.19.1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Details {
    /// The name, or a link's target as `→ …`.
    pub name: String,
    /// The size in bytes, grouped as `819 237 bytes`.
    pub bytes: Option<String>,
    /// The octal mode, as `0644`.
    pub mode: String,
    /// `created …`, where the file system has one.
    pub created: Option<String>,
    /// `modified …`.
    pub modified: String,
}

/// The details of a row, as the table's details block fits them. Since v0.19.0.
pub fn details(row: &Row) -> Details {
    let target = row.is_link().then(|| row.kind.strip_prefix("link → ")).flatten();
    Details {
        name: target.map_or_else(|| row.name.clone(), |target| format!("→ {target}")),
        bytes: row.size.map(|size| format!("{} bytes", grouped(size))),
        mode: format!("{:04o}", row.mode & 0o7777),
        created: row.created.map(|created| format!("created {}", modified_text(created))),
        modified: format!("modified {}", modified_text(row.modified)),
    }
}

/// A count with a thin space every three digits (`819 237`), so a long size reads at a glance. A thin space draws as a
/// space in a monospace font and is one cell wide. Since v0.19.1.
pub fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push('\u{2009}');
        }
        text.push(digit);
    }
    text
}

/// The local time as `YYYY-MM-DD HH:MM`: one fixed format with no locale, shown in the offset's zone. Since v0.16.0.
pub fn modified_text(time: Modified) -> String {
    let local = time.secs + i64::from(time.offset);
    let (year, month, day) = civil(local.div_euclid(86_400));
    let minutes = local.rem_euclid(86_400) / 60;
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", minutes / 60, minutes % 60)
}

/// The civil date of a day count from 1970-01-01, in the proleptic Gregorian calendar (Howard Hinnant's
/// `civil_from_days`). Since v0.16.0.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// The `ls -l` string of a mode: the file type's letter, then read, write, and execute for the owner, the group, and
/// the others. Setuid, setgid, and the sticky bit show in the execute slot, lowercase when the slot is executable and
/// uppercase when it is not. Since v0.16.0.
pub fn permissions(mode: u32) -> String {
    const KINDS: [(u32, char); 7] = [
        (0o040000, 'd'),
        (0o120000, 'l'),
        (0o100000, '-'),
        (0o010000, 'p'),
        (0o020000, 'c'),
        (0o060000, 'b'),
        (0o140000, 's'),
    ];
    // The special bit and its lowercase and uppercase letters, for the owner, the group, and the others.
    const SPECIAL: [(u32, char, char); 3] = [(0o4000, 's', 'S'), (0o2000, 's', 'S'), (0o1000, 't', 'T')];
    let kind = KINDS.iter().find(|(bits, _)| mode & 0o170000 == *bits).map_or('?', |(_, letter)| *letter);
    let mut text = String::with_capacity(10);
    text.push(kind);
    for (shift, (special, lower, upper)) in [6u32, 3, 0].into_iter().zip(SPECIAL) {
        let bits = mode >> shift;
        text.push(if bits & 4 != 0 { 'r' } else { '-' });
        text.push(if bits & 2 != 0 { 'w' } else { '-' });
        text.push(match (mode & special != 0, bits & 1 != 0) {
            (true, true) => lower,
            (true, false) => upper,
            (false, true) => 'x',
            (false, false) => '-',
        });
    }
    text
}

/// The items column: the count, `1000+` past a thousand, and blank when the row was not counted. Since v0.16.0.
pub fn items_text(items: Option<usize>) -> String {
    match items {
        None => String::new(),
        Some(count) if count >= ITEMS_CAP => format!("{}+", ITEMS_CAP - 1),
        Some(count) => count.to_string(),
    }
}

/// The cells each column needs across `rows`: its header, or its widest cell, whichever is wider. Since v0.16.0.
pub fn column_widths(columns: &[Column], rows: &[Row]) -> Vec<usize> {
    columns
        .iter()
        .map(|&column| rows.iter().map(|row| cell(row, column).chars().count()).fold(column.name().len(), usize::max))
        .collect()
}

/// How many of the leading columns fit a row `width` cells wide. Each column takes its entry of `widths` and a gap
/// before it, and the inset and right padding are not used; the name keeps at least `NAME_MIN` cells, so columns drop
/// from the end until it does. Since v0.16.0.
pub fn fit(widths: &[usize], width: usize) -> usize {
    let width = width.saturating_sub(INSET + RIGHT);
    let mut used = 0;
    let mut kept = 0;
    for &column in widths {
        used += column + GAP;
        if width.saturating_sub(used) < NAME_MIN {
            break;
        }
        kept += 1;
    }
    kept
}

/// The columns of `columns` that fit a row `width` cells wide across `rows`, in their order. Since v0.16.0.
pub fn fitted(columns: &[Column], rows: &[Row], width: usize) -> Vec<Column> {
    let kept = fit(&column_widths(columns, rows), width);
    columns[..kept].to_vec()
}

/// The summary under the rows: `N folders · M files · <size of the files>`, with `K hidden` when the noise list or the
/// dotfiles choice hid entries. A link and any other entry count as files, and the size is each file's own `lstat`
/// size, not a sum over folders. Since v0.18.0.
pub fn summary<'a>(rows: impl IntoIterator<Item = &'a Row>, hidden: usize) -> String {
    let rows: Vec<&Row> = rows.into_iter().collect();
    let folders = rows.iter().filter(|row| row.is_folder()).count();
    let files = rows.len() - folders;
    let bytes: u64 = rows.iter().filter(|row| !row.is_folder()).filter_map(|row| row.size).sum();
    let noun = |count: usize, one: &str, many: &str| format!("{count} {}", if count == 1 { one } else { many });
    let mut text =
        format!("{} · {} · {}", noun(folders, "folder", "folders"), noun(files, "file", "files"), format_size(bytes));
    if hidden > 0 {
        text.push_str(&format!(" · {hidden} hidden"));
    }
    text
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
