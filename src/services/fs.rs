//! Filesystem reads for the tree and the reader. Pure in shape: a path in, values out.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::ops::Range;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use fmc::explorer::folder::{ITEMS_CAP, Modified, Row, Sort, sort_rows};
use fmc::explorer::{Entry, Kind, is_dotfile, is_noise, sort_entries};
use fmc::reader::database;
use fmc::reader::document::{self, Document};
use fmc::reader::image;
use fmc::settings::Settings;
use imagesize::ImageType;

use crate::services::users;

/// What opening an entry found: a folder's listing, a text document, an image's header facts and bytes, or the size
/// of a binary file.
#[derive(Clone, Debug)]
pub enum Opened {
    Folder(Vec<Entry>),
    /// A SQLite database of `size` bytes, found by its first bytes; the reader reads it through short jobs of its own
    /// (`services/database.rs`). Since v0.21.0.
    Database {
        size: u64,
    },
    /// A text document and its stamp (`stamp`), which a poll compares with the file's stamp now.
    Text {
        document: Document,
        stamp: String,
    },
    Image {
        info: image::Info,
        bytes: Vec<u8>,
    },
    /// A file the reader refuses as text: its size, and why (binary, or not UTF-8).
    Binary {
        size: u64,
        refusal: document::Refusal,
    },
    /// A refused file read as text on request (`t`): its first bytes up to the text cap, decoded lossily, and its size.
    Lossy {
        document: Document,
        size: u64,
    },
}

/// Opens an entry. It follows a link and asks whether the target is a folder. A link to a folder lists it; an image
/// extension reads an image; any other regular file is read as text, and one the reader refuses (binary, or not UTF-8)
/// is reported by its size and why. The settings give the listing's hidden names and the text's limits.
pub fn open(path: &Path, loop_parents: &[PathBuf], settings: &Settings) -> Result<Opened, String> {
    open_with(path, loop_parents, settings, settings.limits(), false)
}

/// The most bytes an auto-preview reads of a text file. A move through the list reads this much; Tab or Enter reads
/// the file up to `max_text_size`. Since v0.20.0.
pub const PREVIEW_BYTES: usize = 256 * 1024;

/// `open` for an auto-preview: a text file is read up to `PREVIEW_BYTES` (or the cap, when it is smaller), and the
/// document says it is a preview. Folders and images are opened as `open` opens them. Since v0.20.0.
pub fn open_preview(path: &Path, loop_parents: &[PathBuf], settings: &Settings) -> Result<Opened, String> {
    let limits = settings.limits();
    let limits = document::Limits { max_bytes: limits.max_bytes.min(PREVIEW_BYTES), ..limits };
    open_with(path, loop_parents, settings, limits, true)
}

fn open_with(
    path: &Path,
    loop_parents: &[PathBuf],
    settings: &Settings,
    limits: document::Limits,
    preview: bool,
) -> Result<Opened, String> {
    let metadata = fs::metadata(path).map_err(|error| describe(&error, "stat", Some(path)))?;
    if metadata.is_dir() {
        return list(path, loop_parents, settings).map(Opened::Folder);
    }
    // By content, whatever the name says, so this comes before the extension's say.
    if metadata.is_file() && is_database(path) {
        return Ok(Opened::Database { size: metadata.len() });
    }
    if image::is_image_path(path) {
        return read_image(path, &metadata);
    }
    // Checked before the open, so a FIFO or a device is never opened: its open would wait for a writer.
    if !metadata.is_file() {
        return Err("Only regular text files can be viewed.".into());
    }
    read(path, &metadata, limits, preview)
}

/// Whether the regular file at `path` starts as a SQLite database does. A file that cannot be read is not one: the
/// read that follows says why.
fn is_database(path: &Path) -> bool {
    let mut start = Vec::new();
    // shortcut: closing this file drops the POSIX locks a running database job holds on it, so a rollback database
    // written while it is opened again can give that job a torn read; hold one descriptor per database if that shows.
    let read = File::open(path).and_then(|file| file.take(database::HEADER_BYTES).read_to_end(&mut start));
    read.is_ok() && database::is_database(&start)
}

/// A file's stamp: its modification time and size, which change when its text does.
pub fn stamp(metadata: &fs::Metadata) -> String {
    let modified = metadata.modified().ok().and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok());
    format!("{}:{}", modified.map_or(0, |time| time.as_nanos()), metadata.len())
}

/// What a poll found of an open text document.
#[derive(Clone, Debug)]
pub enum Reread {
    /// The file is gone (or cannot be stat'ed): the reader keeps its content and says so.
    Missing,
    /// The file changed and reads again: its new document and stamp.
    Changed { document: Document, stamp: String },
    /// The stamp is the one shown, or the file no longer reads as text; the reader keeps what it shows.
    Unchanged,
}

/// Checks the open text document shown with `shown` as its stamp: a changed file is read again.
pub fn reread(path: &Path, shown: &str, settings: &Settings) -> Reread {
    let Ok(metadata) = fs::metadata(path) else { return Reread::Missing };
    if stamp(&metadata) == shown {
        return Reread::Unchanged;
    }
    match open(path, &[], settings) {
        Ok(Opened::Text { document, stamp }) => Reread::Changed { document, stamp },
        _ => Reread::Unchanged,
    }
}

/// Reads a text document. It reads one byte past the cap, so the cut can be told from a file that
/// ends at it.
fn read(path: &Path, metadata: &fs::Metadata, limits: document::Limits, preview: bool) -> Result<Opened, String> {
    match document::decode(&read_capped(path, limits.max_bytes)?, limits) {
        Ok(document) => Ok(Opened::Text {
            document: Document { size: metadata.len(), preview, ..document },
            stamp: stamp(metadata),
        }),
        Err(refusal) => Ok(Opened::Binary { size: metadata.len(), refusal }),
    }
}

/// The first `max_bytes` of a file, and one byte more when there is more, so the caller can tell the cut.
fn read_capped(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|error| describe(&error, "open", Some(path)))?;
    let mut bytes = Vec::new();
    file.take(max_bytes as u64 + 1).read_to_end(&mut bytes).map_err(|error| describe(&error, "read", None))?;
    Ok(bytes)
}

/// Reads a file the reader refused as text anyway: its first `max_bytes`, with invalid UTF-8 and control bytes made
/// visible (`document::decode_lossy`). A FIFO or a device is refused before its open, as `open` refuses it.
pub fn open_lossy(path: &Path, settings: &Settings) -> Result<Opened, String> {
    let metadata = fs::metadata(path).map_err(|error| describe(&error, "stat", Some(path)))?;
    if !metadata.is_file() {
        return Err("Only regular text files can be viewed.".into());
    }
    let limits = settings.limits();
    let bytes = read_capped(path, limits.max_bytes)?;
    let document = Document { size: metadata.len(), ..document::decode_lossy(&bytes, limits) };
    Ok(Opened::Lossy { document, size: metadata.len() })
}

/// Reads an image up to the cap and reads its header. A format the decoder does not report, or a header it cannot
/// parse, is unreadable.
fn read_image(path: &Path, metadata: &fs::Metadata) -> Result<Opened, String> {
    if !metadata.is_file() {
        return Err("Only regular files can be viewed.".into());
    }
    if metadata.len() > image::MAX_BYTES {
        return Err(image::TOO_LARGE.into());
    }
    let file = File::open(path).map_err(|error| describe(&error, "open", Some(path)))?;
    let mut bytes = Vec::new();
    file.take(image::MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|error| describe(&error, "read", None))?;
    if bytes.len() as u64 > image::MAX_BYTES {
        return Err(image::TOO_LARGE.into());
    }
    let format = match imagesize::image_type(&bytes) {
        Ok(ImageType::Png) => "png",
        Ok(ImageType::Jpeg) => "jpeg",
        Ok(ImageType::Webp) => "webp",
        Ok(ImageType::Gif) => "gif",
        _ => return Err(image::UNREADABLE.into()),
    };
    let size = imagesize::blob_size(&bytes).map_err(|_| image::UNREADABLE.to_string())?;
    let info = image::Info { width: size.width as u32, height: size.height as u32, format };
    Ok(Opened::Image { info, bytes })
}

/// Lists a folder: noise and the `hidden_names` dropped, folders first, names in collation order. A symbolic link is
/// refused when it resolves to one of `loop_parents`, the folders above it in the tree.
pub fn list(path: &Path, loop_parents: &[PathBuf], settings: &Settings) -> Result<Vec<Entry>, String> {
    if fs::symlink_metadata(path).map_err(|error| describe(&error, "lstat", Some(path)))?.file_type().is_symlink() {
        reject_loop(path, loop_parents)?;
    }
    let mut entries = read_entries(path, settings)?;
    sort_entries(&mut entries);
    Ok(entries)
}

/// A folder's entries with the noise dropped, in directory order. A link stays a link: a folder is not followed.
pub fn read_entries(path: &Path, settings: &Settings) -> Result<Vec<Entry>, String> {
    read_counted(path, settings, &|_| {}).map(|(entries, _)| entries)
}

/// The entries of a folder, and how many the noise list hid. `progress` gets the count of entries read so far, as each
/// one is read. Since v0.18.0.
fn read_counted(path: &Path, settings: &Settings, progress: &dyn Fn(usize)) -> Result<(Vec<Entry>, usize), String> {
    let mut entries = Vec::new();
    let mut hidden = 0;
    for (read, dirent) in fs::read_dir(path).map_err(|error| describe(&error, "scandir", Some(path)))?.enumerate() {
        progress(read + 1);
        let dirent = dirent.map_err(|error| describe(&error, "scandir", Some(path)))?;
        let name = dirent.file_name().to_string_lossy().into_owned();
        if is_noise(&name, &settings.hidden_names) {
            hidden += 1;
            continue;
        }
        let file_type = dirent.file_type().map_err(|error| describe(&error, "lstat", Some(&dirent.path())))?;
        let kind = if file_type.is_dir() {
            Kind::Directory
        } else if file_type.is_file() {
            Kind::File
        } else if file_type.is_symlink() {
            Kind::Link
        } else {
            Kind::Other
        };
        entries.push(Entry { name, path: dirent.path(), kind });
    }
    Ok((entries, hidden))
}

/// A folder's listing for the folder view: its rows, and how many entries the noise list and the dotfiles choice hid.
/// Since v0.18.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub rows: Vec<Row>,
    pub hidden: usize,
}

/// A folder's rows for the folder view, in the tree's order: folders first, then names in collation order. The noise
/// and the `hidden_names` are dropped as the tree drops them, and the dotfiles unless `dotfiles` shows them. The folder
/// is read once and each entry is `lstat`ed once. `items` is counted only for the rows whose position in that order
/// `counted` holds, and it stops at `ITEMS_CAP`. `progress` gets the count of entries read so far. Since v0.16.0.
pub fn folder_rows(
    path: &Path,
    settings: &Settings,
    dotfiles: bool,
    counted: Range<usize>,
    sort: Sort,
    progress: &dyn Fn(usize),
) -> Result<Listing, String> {
    let (mut entries, mut hidden) = read_counted(path, settings, progress)?;
    if !dotfiles {
        let before = entries.len();
        entries.retain(|entry| !is_dotfile(&entry.name));
        hidden += before - entries.len();
    }
    let mut rows = Vec::with_capacity(entries.len());
    for (entry, metadata) in entries.iter().zip(lstat_all(&entries)) {
        // An entry that vanished since the read is left out; the next listing shows it gone.
        let Some(metadata) = metadata else { continue };
        let folder = metadata.is_dir();
        let kind = if folder {
            "folder".to_string()
        } else if metadata.file_type().is_symlink() {
            link_kind(&entry.path)
        } else if metadata.is_file() {
            extension_kind(&entry.path)
        } else {
            "other".to_string()
        };
        rows.push(Row {
            name: entry.name.clone(),
            kind,
            size: (!folder).then_some(metadata.len()),
            modified: Modified { secs: metadata.mtime(), offset: users::local_offset(metadata.mtime()) },
            created: birth(&metadata),
            mode: metadata.mode(),
            owner: users::owner(metadata.uid()),
            group: users::group(metadata.gid()),
            items: None,
        });
    }
    // The order comes first, so the folders the first screen counts are the ones it shows.
    sort_rows(&mut rows, sort);
    for (index, row) in rows.iter_mut().enumerate() {
        if !row.is_folder() || !counted.contains(&index) {
            continue;
        }
        let child = path.join(&row.name);
        if let Ok(metadata) = fs::symlink_metadata(&child) {
            row.items = counted_items(&child, &metadata, settings, dotfiles);
        }
    }
    Ok(Listing { rows, hidden })
}

/// Entries past this count have their `lstat` calls split over threads: one call per entry is most of a large listing.
/// Since v0.20.0.
const PARALLEL_LSTAT: usize = 4096;

/// The `lstat` of each entry, in the order of `entries`; `None` for an entry that cannot be read. A large folder's calls
/// run on a few scoped threads, each on its own part, so the answers keep the listing's order. Since v0.20.0.
fn lstat_all(entries: &[Entry]) -> Vec<Option<fs::Metadata>> {
    let stat = |entry: &Entry| fs::symlink_metadata(&entry.path).ok();
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get()).min(8);
    if threads < 2 || entries.len() < PARALLEL_LSTAT {
        return entries.iter().map(stat).collect();
    }
    let part = entries.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let workers: Vec<_> =
            entries.chunks(part).map(|chunk| scope.spawn(move || chunk.iter().map(stat).collect::<Vec<_>>())).collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    })
}

/// A file's birth time, where the file system keeps one (`statx` on Linux, `getattrlist` on macOS). Since v0.19.0.
fn birth(metadata: &fs::Metadata) -> Option<Modified> {
    let time = metadata.created().ok()?;
    let secs = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).ok()?,
        Err(before) => -i64::try_from(before.duration().as_secs()).ok()?,
    };
    Some(Modified { secs, offset: users::local_offset(secs) })
}

/// A link's kind: `link → ` and where it points, or `link` when the target cannot be read.
fn link_kind(path: &Path) -> String {
    fs::read_link(path).map_or_else(|_| "link".into(), |target| format!("link → {}", target.display()))
}

/// A file's kind: its lowercase extension, as the tree's icon lookup reads it, or `file` without one.
fn extension_kind(path: &Path) -> String {
    path.extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .filter(|ext| !ext.is_empty())
        .unwrap_or_else(|| "file".into())
}

/// The entries of each folder in `paths`, for the `items` column of the rows the folder view shows: `None` for a path
/// that is not a folder or cannot be read. Since v0.16.0.
pub fn count_folders(paths: &[PathBuf], settings: &Settings, dotfiles: bool) -> Vec<Option<usize>> {
    paths
        .iter()
        .map(|path| {
            let metadata = fs::symlink_metadata(path).ok().filter(fs::Metadata::is_dir)?;
            counted_items(path, &metadata, settings, dotfiles)
        })
        .collect()
}

/// The most counts the cache keeps before it starts again. Since v0.16.0.
const COUNT_CACHE_MAX: usize = 4096;

/// A count's key: the folder, its modification time (seconds and nanoseconds), and whether dotfiles count. Since v0.16.0.
type CountKey = (PathBuf, i64, i64, bool);

static COUNTS: LazyLock<Mutex<HashMap<CountKey, usize>>> = LazyLock::new(Default::default);

/// A folder's count up to `ITEMS_CAP`, from the cache while the folder's modification time has not moved: a folder's
/// own entries change its modification time, so a count stays right until one is added or removed. Since v0.16.0.
fn counted_items(path: &Path, metadata: &fs::Metadata, settings: &Settings, dotfiles: bool) -> Option<usize> {
    let key = (path.to_path_buf(), metadata.mtime(), metadata.mtime_nsec(), dotfiles);
    if let Some(count) = COUNTS.lock().ok().and_then(|cache| cache.get(&key).copied()) {
        return Some(count);
    }
    let count = count_entries(path, settings, dotfiles)?;
    if let Ok(mut cache) = COUNTS.lock() {
        // shortcut: a full cache starts again rather than evicting the least recent count, so a folder counted
        // again after the clear costs one read; upgrade to an LRU when folders are browsed in the thousands.
        if cache.len() >= COUNT_CACHE_MAX {
            cache.clear();
        }
        cache.insert(key, count);
    }
    Some(count)
}

/// The entries a folder lists, counted up to `ITEMS_CAP`, with the noise and the dotfiles left out as `folder_rows`
/// leaves them out. `None` when the folder cannot be read.
fn count_entries(path: &Path, settings: &Settings, dotfiles: bool) -> Option<usize> {
    let mut count = 0;
    for dirent in fs::read_dir(path).ok()? {
        let name = dirent.ok()?.file_name().to_string_lossy().into_owned();
        if is_noise(&name, &settings.hidden_names) || (!dotfiles && is_dotfile(&name)) {
            continue;
        }
        count += 1;
        if count == ITEMS_CAP {
            break;
        }
    }
    Some(count)
}

fn reject_loop(path: &Path, loop_parents: &[PathBuf]) -> Result<(), String> {
    let target = fs::canonicalize(path).map_err(|error| describe(&error, "realpath", Some(path)))?;
    for parent in loop_parents {
        if fs::canonicalize(parent).map_err(|error| describe(&error, "realpath", Some(parent)))? == target {
            return Err("Cannot expand a symbolic-link loop.".into());
        }
    }
    Ok(())
}

/// The I/O error in Node's wording (`ENOENT: no such file or directory, scandir '<path>'`). A read has no path, as
/// Node's read errors have none. One place for the wording, so every view that reports a file error reads the same.
pub fn describe(error: &io::Error, syscall: &str, path: Option<&Path>) -> String {
    let (code, message) = match error.kind() {
        io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        io::ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
        io::ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
        io::ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
        // shortcut: the other codes keep Rust's text until a tree or a reader shows one, then add its row here.
        _ => return error.to_string(),
    };
    match path {
        Some(path) => format!("{code}: {message}, {syscall} '{}'", path.display()),
        None => format!("{code}: {message}, {syscall}"),
    }
}

#[cfg(test)]
#[path = "fs_tests.rs"]
mod tests;
