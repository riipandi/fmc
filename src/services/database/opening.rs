//! How a database is opened: what its header and sidecar files say, and that the file opened is the one they were read
//! from.

use super::*;

/// The file to open and how, and which file that was said of.
#[derive(PartialEq, Eq)]
pub(super) struct Probe {
    file: PathBuf,
    pub(super) mode: OpenMode,
    /// The device and inode of the file whose header was read.
    identity: (u64, u64),
}

/// Opens the file `seen` describes, unless another has taken its place since: how to open was decided by its header.
/// Nothing is read yet, so nothing has been made beside the file.
pub(super) fn open_probed(seen: &Probe, stop: &Arc<AtomicBool>, deadline: Option<Instant>) -> Result<Database, String> {
    let database = Database::open(&seen.file, seen.mode, stop, deadline).map_err(message)?;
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
    let mut header = Vec::new();
    // shortcut: closing this file drops the POSIX locks another job's connection holds on it, so a rollback database
    // written while two jobs read it can give one of them a torn read; hold one descriptor per database if that shows.
    let identity = File::open(&path)
        .and_then(|file| {
            let metadata = file.metadata()?;
            file.take(rules::HEADER_BYTES).read_to_end(&mut header)?;
            Ok((metadata.dev(), metadata.ino()))
        })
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
    Ok(Probe { file: path, mode, identity })
}
