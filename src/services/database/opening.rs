//! How a database is opened: what its header and sidecar files say, that the file opened is the one they were read
//! from, and whether another program wrote it while it was read.

use std::io;
use std::os::unix::fs::FileExt;

use super::*;

/// The bytes of the header up to the end of the count of commits.
const COUNTED_BYTES: usize = 28;
/// The bytes of a log's header up to the end of its salts, which change when the log starts over.
const SALTED_BYTES: usize = 24;

/// The file to open and how, which file that was said of, and what of it stood before the read.
pub(super) struct Probe {
    file: PathBuf,
    pub(super) mode: OpenMode,
    /// The device and inode of the file whose header was read.
    identity: (u64, u64),
    watched: Option<Mark>,
    /// The database file's descriptor, and in `SharedWal` mode the shared memory's, held so that no other reader in
    /// this process closes either while a job locks them.
    held: Arc<Vec<Lease>>,
}

/// What a commit would change under a read that lost its lock.
#[derive(PartialEq, Eq)]
struct Mark {
    identity: (u64, u64),
    /// The length, and the time of the last write. A writer's first page changes it, before the count of commits does.
    written: (u64, i64, i64),
    start: Vec<u8>,
}

impl Probe {
    /// Whether the next open would be made of the same file in the same way.
    pub(super) fn same_way(&self, other: &Probe) -> bool {
        (&self.file, self.mode, self.identity) == (&other.file, other.mode, other.identity)
    }

    /// Whether nothing a read depends on was written since this probe. A job's lock is lost when any other descriptor
    /// of the file closes in this process, so the lock alone says nothing.
    pub(super) fn undisturbed(&self) -> bool {
        let named = fs::metadata(&self.file).is_ok_and(|now| (now.dev(), now.ino()) == self.identity);
        named && self.watched.is_some() && watched(&self.file, self.mode, self.held.first()) == self.watched
    }
}

/// The mark of `file`, whose start is `bytes` long.
fn mark(file: &File, bytes: usize) -> io::Result<Mark> {
    let metadata = file.metadata()?;
    let mut start = vec![0; bytes];
    let read = file.read_at(&mut start, 0)?;
    start.truncate(read);
    let written = (metadata.len(), metadata.mtime(), metadata.mtime_nsec());
    Ok(Mark { identity: (metadata.dev(), metadata.ino()), written, start })
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.to_path_buf().into_os_string();
    name.push(suffix);
    name.into()
}

/// What to compare after a read in `mode`. A writer of a write-ahead database appends to the log and copies it into
/// the file while a read holds its place there, so only the log starting over, or going, says that the place was lost.
/// Otherwise any write of the database file, `held`, says it.
fn watched(file: &Path, mode: OpenMode, held: Option<&Lease>) -> Option<Mark> {
    if mode != OpenMode::SharedWal {
        return mark(held?, COUNTED_BYTES).ok();
    }
    // SQLite locks nothing of the log, so it takes a descriptor of its own.
    let log = File::open(beside(file, "-wal")).and_then(|log| mark(&log, SALTED_BYTES)).ok()?;
    Some(Mark { written: (0, 0, 0), ..log })
}

/// Opens the file `seen` describes, unless another has taken its place since: how to open was decided by its header.
/// Nothing is read yet, so nothing has been made beside the file.
pub(super) fn open_probed(seen: &Probe, stop: &Arc<AtomicBool>, deadline: Option<Instant>) -> Result<Database, String> {
    let mut database = Database::open(&seen.file, seen.mode, stop, deadline).map_err(message)?;
    database.held = seen.held.clone();
    // By `stat`: closing a file would drop the locks another job's connection holds on it.
    let now = fs::metadata(&seen.file).map(|metadata| (metadata.dev(), metadata.ino()));
    match now {
        Ok(identity) if identity == seen.identity => Ok(database),
        _ => Err("The file was replaced while it was opened. Press r to read again.".into()),
    }
}

/// The file to open and how, from its header and sidecar files. The path is resolved first, since SQLite looks for the
/// sidecar files beside the target of a link.
pub(super) fn probe(path: &Path) -> Result<Probe, String> {
    let path = fs::canonicalize(path).map_err(|error| error.to_string())?;
    // Checked before the open: the open of a FIFO would wait for a writer.
    if !fs::metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return Err("Not a regular file.".into());
    }
    let database = lease(&path).map_err(|error| error.to_string())?;
    let found = mark(&database, COUNTED_BYTES).map_err(|error| error.to_string())?;
    if !rules::is_database(&found.start) {
        return Err("file is not a database".into());
    }
    let sidecar = |suffix: &str| fs::metadata(beside(&path, suffix)).ok();
    let wal = sidecar("-wal").map(|metadata| metadata.len());
    let mode = rules::open_mode(&found.start, wal, sidecar("-shm").is_some());
    let identity = found.identity;
    let mut held = vec![database];
    let watched = if mode == OpenMode::SharedWal {
        held.push(lease(&beside(&path, "-shm")).map_err(|error| error.to_string())?);
        watched(&path, mode, None)
    } else {
        Some(found)
    };
    Ok(Probe { file: path, mode, identity, watched, held: Arc::new(held) })
}
