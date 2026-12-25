//! The bulk writes of the name editor, run on a worker: a batch of renames, which is all or nothing, and a batch of
//! creates, which skips the names taken. Each step goes through `services/write.rs`, so a name is checked the same way
//! a single rename or create checks it. Since v0.19.0.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use fmc::bulk::{Change, New};

use super::write::{self, Error};

/// What a create batch made, and the names it skipped because they were taken. Since v0.19.0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Created {
    pub made: Vec<String>,
    pub skipped: Vec<String>,
}

/// Renames the entries of `changes`, each to its new name in its folder, as one batch. Every changing entry first moves
/// to a temporary name in its folder, and then to its new name, so a swap or a cycle never needs a name that an entry
/// of the batch still holds. A new name taken by an entry the batch does not move refuses the batch before its first
/// move. A folder and entries inside it can be in one batch. An error part way through undoes the moves made, in reverse. Returns the number of entries renamed. Since v0.19.0.
pub fn rename(root: &Path, changes: &[Change]) -> Result<usize, String> {
    let moved: HashSet<PathBuf> = changes.iter().map(|change| change.path.clone()).collect();
    for change in changes {
        let target = folder_of(&change.path)?.join(&change.to);
        if fs::symlink_metadata(&target).is_ok()
            && !moved.contains(&target)
            && !moved.iter().any(|path| write::is_recased(path, &target))
        {
            return Err(format!("\"{}\" is taken, so nothing is renamed.", change.to));
        }
    }
    let mut done: Vec<(PathBuf, PathBuf)> = Vec::new();
    match move_all(root, changes, &mut done) {
        Ok(()) => Ok(changes.len()),
        Err(error) => {
            for (from, to) in done.iter().rev() {
                let _ = fs::rename(to, from);
            }
            Err(error)
        }
    }
}

/// The two passes of a rename batch, made for the deepest entries first and then a level up, so a path stands until its
/// own turn: a folder moves only once the entries inside it have their names. `done` records each move as `(from, to)`,
/// so a failure can undo it.
fn move_all(root: &Path, changes: &[Change], done: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), String> {
    let depth = |change: &Change| change.path.components().count();
    let mut order: Vec<&Change> = changes.iter().collect();
    order.sort_by_key(|change| Reverse(depth(change)));
    for level in order.chunk_by(|a, b| depth(a) == depth(b)) {
        let mut temps = Vec::with_capacity(level.len());
        for (index, change) in level.iter().enumerate() {
            let name = temp_name(folder_of(&change.path)?, index);
            let temp = write::rename(root, &change.path, &name).map_err(|error| error.to_string())?;
            done.push((change.path.clone(), temp.clone()));
            temps.push(temp);
        }
        for (change, temp) in level.iter().zip(&temps) {
            let to = write::rename(root, temp, &change.to).map_err(|error| error.to_string())?;
            done.push((temp.clone(), to));
        }
    }
    Ok(())
}

/// The folder an entry is in. An entry with no folder above it is not renamed. Since v0.19.0.
fn folder_of(path: &Path) -> Result<&Path, String> {
    path.parent().ok_or_else(|| format!("\"{}\" has no folder, so nothing is renamed.", path.display()))
}

/// A name in `folder` that no entry holds, for the entry at `index` of a batch. Since v0.19.0.
fn temp_name(folder: &Path, index: usize) -> String {
    let mut attempt = 0;
    loop {
        let name = format!(".fmc-rename-{}-{index}-{attempt}", std::process::id());
        if fs::symlink_metadata(folder.join(&name)).is_err() {
            return name;
        }
        attempt += 1;
    }
}

/// Creates the entries of `items` in `folder`. A name that is taken is skipped and listed, and nothing is overwritten.
/// Any other error stops the run; the entries made before it stay, and the error names the entry it stopped at. Since
/// v0.19.0.
pub fn create(root: &Path, folder: &Path, items: &[New]) -> Result<Created, String> {
    let mut created = Created::default();
    for item in items {
        let result = if item.dir {
            write::create_dir(root, folder, &item.name)
        } else {
            write::create_file(root, folder, &item.name)
        };
        match result {
            Ok(_) => created.made.push(item.name.clone()),
            Err(Error::Exists) => created.skipped.push(item.name.clone()),
            Err(error) => return Err(format!("\"{}\" could not be created: {error}", item.name)),
        }
    }
    Ok(created)
}

#[cfg(test)]
#[path = "bulk_tests.rs"]
mod tests;
