//! `meta/state.json` in the config folder: the UI state fmc remembers across runs, per browsed folder (`state.rs`). The
//! app reads it once before the first frame. A save locks the `meta` folder, re-reads the file, applies its own changes,
//! and writes it privately through `save_private`; a write runs on a worker, never on the UI thread.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fmc::state::{self, Changes, Roots, State};
use fmc::text::display_label;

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

/// The entries the file holds. A missing file, a file that cannot be read, and a file that does not parse all hold none,
/// with no notice: the next save replaces the file.
pub fn load(path: &Path) -> Roots {
    super::read_config(path).map(|text| state::parse(&text)).unwrap_or_default()
}

/// The key a root's entry is filed under: its canonical path, or the path as given when it cannot be canonicalized.
/// Since v0.14.0.
pub fn root_key(root: &Path) -> String {
    std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().into_owned()
}

/// Applies one instance's changes for `root` to the file at `path`. The `meta` folder is locked while the file is read,
/// merged (`state::merge`), and written privately, so two instances on different keys both survive. Without the lock
/// (`lock_folder` gives none) the save goes ahead, as before the lock. The error is the footer's notice.
pub fn save(path: &Path, root: &str, changed: State, snapshot: State, changes: &Changes) -> Result<(), String> {
    let _lock = path.parent().and_then(super::lock_folder);
    let mut roots = load(path);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |age| age.as_secs());
    state::merge(&mut roots, root, changed, snapshot, changes, now);
    super::save_private(path, &state::json(&roots))
        .map_err(|error| format!("meta/state.json could not be written: {}.", display_label(&error.to_string())))
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
