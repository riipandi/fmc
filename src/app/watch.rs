//! File events: the watches follow the expanded folders, the shown folder, the open document's folder, and the
//! repository's git directories, and an event refreshes what it names. Where no watcher runs, the browse poll does the
//! refresh instead (`app/poll.rs`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::poll::{self, Chain, Tick};
use super::{Model, database, folder, gutter};
use crate::services;
use crate::services::git::GitDirs;
use crate::ui::footer::Message;

/// Starts the watcher at launch. A watcher that cannot start leaves the browse poll running. Since v0.16.0.
pub fn start(m: &mut Model) {
    let proxy = m.proxy.clone();
    match services::watch::Watch::new(move |event| {
        let _ = proxy.send(event);
    }) {
        Ok(watch) => m.watch = Some(watch),
        Err(reason) => fall_back(m, &reason),
    }
}

/// Brings the watches in line with the model: each expanded folder, the open document's folder, and the repository's
/// `.git` once a worker has named it. Runs at each paint. The list is stored on the watch at each paint, so a
/// registration that is running skips a folder the tree has let go of. The registration runs on a worker, one at a time:
/// a change while one runs waits for its answer (`registered`). Since v0.16.0.
pub fn sync(m: &mut Model) {
    let Some(watch) = m.watch.clone() else { return };
    let root = m.browser.tree.root().to_path_buf();
    if m.repo.as_ref().map(|(repo, _)| repo.as_path()) != Some(root.as_path()) && m.repo_asked.as_ref() != Some(&root) {
        m.repo_asked = Some(root.clone());
        services::watch::repository(&m.proxy, root.clone());
    }
    let wanted = wanted(m, &root);
    watch.request(&wanted);
    if m.watch_busy || wanted == m.watch_asked {
        return;
    }
    m.watch_busy = true;
    services::watch::register(&m.proxy, watch);
}

/// The answer to a registration (`Event::Registered`). The watches now match the request it `settled`, so that is what
/// the next check compares with. A refusal falls back to the poll. The next registration starts here when the wanted
/// folders differ from that request. Since v0.16.0.
pub fn registered(m: &mut Model, settled: &[(PathBuf, bool)], result: &Result<(), String>) {
    m.watch_busy = false;
    m.watch_asked = settled.to_vec();
    if let Err(message) = result {
        fall_back(m, message);
    }
    sync(m);
}

/// The folders the watches should hold, each with whether it is recursive: the expanded folders, the shown folder, the
/// open document's folder, and the git directories. A linked worktree's refs and `packed-refs` live in the common
/// directory, so it is watched as well; the `refs` watch is recursive.
fn wanted(m: &Model, root: &Path) -> Vec<(PathBuf, bool)> {
    let mut wanted: Vec<(PathBuf, bool)> = m.browser.tree.expanded().into_iter().map(|path| (path, false)).collect();
    if let Some(shown) = shown_folder(m) {
        wanted.push((shown, false));
    }
    if let Some((document, _)) = poll::open_document(m)
        && let Some(folder) = document.parent()
    {
        wanted.push((folder.to_path_buf(), false));
    }
    // A database behind a link has its `-wal` beside the target.
    if let Some(shown) = database::covered(m) {
        let folders = [&shown.path, &shown.file].into_iter().filter_map(|file| file.parent());
        wanted.extend(
            folders.filter(|folder| !folder.as_os_str().is_empty()).map(|folder| (folder.to_path_buf(), false)),
        );
    }
    if let Some(dirs) = git_dirs(m, root) {
        wanted.push((dirs.common.join("refs"), true));
        if dirs.common != dirs.dir {
            wanted.push((dirs.common.clone(), false));
        }
        wanted.push((dirs.dir, false));
    }
    wanted
}

/// The folder the folder table shows, if one is shown.
fn shown_folder(m: &Model) -> Option<PathBuf> {
    m.shown.folder().map(|folder| folder.path.clone())
}

/// The git directories of the repository that holds `root`, once a worker has answered for it.
fn git_dirs(m: &Model, root: &Path) -> Option<GitDirs> {
    m.repo.as_ref().filter(|(repo, _)| repo.as_path() == root).and_then(|(_, dirs)| dirs.clone())
}

/// Whether a file event under a git directory changes what the marks and the branch show: a ref or `packed-refs` in the
/// common directory, which a linked worktree shares with the repository, or this worktree's `index` and `HEAD`.
fn is_git_change(dirs: &GitDirs, path: &Path) -> bool {
    if path.starts_with(dirs.common.join("refs")) {
        return true;
    }
    let name = path.file_name().and_then(|name| name.to_str());
    let parent = path.parent();
    (parent == Some(dirs.common.as_path()) && name == Some("packed-refs"))
        || (parent == Some(dirs.dir.as_path()) && matches!(name, Some("index" | "HEAD")))
}

/// A batch of file events (`Event::Watched`). Each path names what to refresh: a folder re-lists and the marks follow;
/// a git change refreshes the marks and the branch; the shown folder's table re-lists; the open document re-reads. A
/// rescan refreshes all. Since v0.16.0.
pub fn changed(m: &mut Model, paths: &[PathBuf], rescan: bool) {
    if m.watch.is_none() {
        return;
    }
    // A shown database stays through the changes screen and a file that is opening, so it does not miss a change.
    database::changed(m, paths, rescan);
    // The browse poll skips the changes screen and a file that is opening, so events do the same; leaving the screen
    // refreshes the tree.
    if m.changes.is_some() || m.loading {
        return;
    }
    let root = m.browser.tree.root().to_path_buf();
    let git = git_dirs(m, &root);
    let document = poll::open_document(m);
    let table = shown_folder(m);
    let mut folders = BTreeSet::new();
    let (mut git_changed, mut document_changed, mut table_changed) = (rescan, rescan, rescan);
    if rescan {
        folders.extend(m.browser.tree.expanded());
    }
    for path in paths {
        if let Some(dirs) = git.as_ref().filter(|dirs| path.starts_with(&dirs.dir) || path.starts_with(&dirs.common)) {
            git_changed |= is_git_change(dirs, path);
            continue;
        }
        let parent = path.parent();
        if let Some(parent) = parent.filter(|parent| m.browser.tree.is_expanded(parent)) {
            folders.insert(parent.to_path_buf());
        }
        // A table event names a folder the table no longer shows when the table has moved on, and is dropped.
        table_changed |= table.as_deref().is_some_and(|shown| parent == Some(shown));
        document_changed |= document.as_ref().is_some_and(|(open, _)| open == path);
    }
    // A folder's marks come from git too, so a listing of a folder reads git as well, and so does the table's.
    let read_git = git_changed || !folders.is_empty() || table_changed;
    if !read_git && !document_changed {
        return;
    }
    if let Some(shown) = table.filter(|_| table_changed) {
        folder::list(m, shown);
    }
    let folders: Vec<(PathBuf, Vec<PathBuf>)> = folders
        .into_iter()
        .map(|path| {
            let parents = m.browser.tree.ancestors(&path);
            (path, parents)
        })
        .collect();
    let document = if document_changed { document } else { None };
    services::poll::browse(&m.proxy, false, root, folders, document, m.settings.values.clone(), read_git);
    if read_git || document_changed {
        gutter::request(m);
    }
}

/// The git directories of the repository of `root` (`Event::Repository`). An answer for a root the tree has left is
/// dropped. Since v0.16.0.
pub fn repository(m: &mut Model, root: &Path, dirs: Option<GitDirs>) {
    if root == m.browser.tree.root() {
        m.repo = Some((root.to_path_buf(), dirs));
    }
}

/// The watcher is not running: the browse poll starts at `poll_seconds`, and the footer says why, once. A later failure
/// changes nothing. Since v0.16.0.
pub fn fall_back(m: &mut Model, reason: &str) {
    if m.polling {
        return;
    }
    m.polling = true;
    m.watch = None;
    let delay = poll::interval(&m.settings.values);
    m.ticks.push(Tick { chain: Chain::Browse, delay });
    let notice =
        format!("File events are off: {reason} The tree refreshes every {} s.", m.settings.values.poll_seconds);
    let text = match m.message.take() {
        Some(previous) => format!("{} {notice}", previous.text),
        None => notice,
    };
    m.message = Some(Message { text, error: true });
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
