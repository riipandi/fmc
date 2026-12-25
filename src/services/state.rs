//! `meta/state.json` in the config folder: the UI state fmc remembers across runs, per browsed folder (`state.rs`). The
//! app reads it once before the first frame. A save locks the `meta` folder, re-reads the file, applies its own changes,
//! and writes it privately through `save_private`; a write runs on a worker, never on the UI thread.

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fmc::state::{self, Changes, Roots, State};
use fmc::text::display_label;

use super::ReadError;

/// The most bytes a save writes. Visits past it are dropped (`state::fit`).
const MAX_WRITTEN: usize = 1 << 20;
/// The most bytes a read takes. It is well past `MAX_WRITTEN`, since 0.21.0 and older wrote the file with no cap.
const MAX_READ: u64 = 16 << 20;

/// `meta/state.json` in the config folder (`services::config_folder`).
pub fn path(config_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    Some(super::config_folder(config_home, home)?.join("meta").join("state.json"))
}

/// The remembered roots at the start: the file's path, and the entries it holds.
#[derive(Default)]
pub struct Loaded {
    pub path: Option<PathBuf>,
    pub roots: Roots,
}

/// Reads the file in the config folder once, before the first frame.
pub fn read(config_home: Option<OsString>, home: Option<OsString>) -> Loaded {
    let path = path(config_home, home);
    let roots = path.as_deref().map(load).unwrap_or_default();
    Loaded { path, roots }
}

/// The entries the file holds, for the start. A missing file, a file that cannot be read, and a file that does not parse
/// all hold none, with no notice.
pub fn load(path: &Path) -> Roots {
    held(path).unwrap_or_default()
}

/// The entries a save starts from. A missing file and one that is not the state's text hold none, so the save replaces
/// it. A file that is there but cannot be read is an error: a save over it would erase every other root's entry.
fn held(path: &Path) -> io::Result<Roots> {
    match super::read_text(path, MAX_READ) {
        Ok(text) => Ok(state::parse(&text)),
        Err(ReadError::NotText) => Ok(Roots::new()),
        Err(ReadError::Io(error)) if error.kind() == ErrorKind::NotFound => Ok(Roots::new()),
        Err(ReadError::Io(error)) => Err(error),
        Err(ReadError::TooLarge) => Err(io::Error::new(ErrorKind::FileTooLarge, "it is too large")),
    }
}

/// The key a root's entry is filed under: its canonical path, or the path as given when it cannot be canonicalized.
/// Since v0.14.0.
pub fn root_key(root: &Path) -> String {
    std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().into_owned()
}

/// Applies one instance's changes for `root` to the file at `path`. The `meta` folder is locked while the file is read,
/// merged (`state::merge`), and written privately, so two instances on different keys both survive. Without the lock
/// (`lock_folder` gives none) the save goes ahead, as before the lock. A file that cannot be read is left as it is. The
/// error is the footer's notice.
pub fn save(path: &Path, root: &str, changed: State, snapshot: State, changes: &Changes) -> Result<(), String> {
    let _lock = path.parent().and_then(super::lock_folder);
    let notice = |did: &str, error: io::Error| {
        format!("meta/state.json could not be {did}: {}.", display_label(&error.to_string()))
    };
    let mut roots = held(path).map_err(|error| notice("read", error))?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |age| age.as_secs());
    state::merge(&mut roots, root, changed, snapshot, changes, now);
    super::save_private(path, &state::fit(&mut roots, MAX_WRITTEN)).map_err(|error| notice("written", error))
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
