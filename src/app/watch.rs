//! File events: the watches follow the expanded folders, the open document's folder, and the repository's `.git`, and
//! an event refreshes what it names. Where no watcher runs, the browse poll does the refresh instead (`app/poll.rs`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::poll::{self, Chain, Tick};
use super::{Model, gutter};
use crate::services;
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
/// `.git` once a worker has named it. Runs at each paint. The registration runs on a worker, one at a time: a change
/// while one runs waits for its answer (`registered`). Since v0.16.0.
pub fn sync(m: &mut Model) {
    let Some(watch) = m.watch.clone() else { return };
    let root = m.browser.tree.root().to_path_buf();
    if m.repo.as_ref().map(|(repo, _)| repo.as_path()) != Some(root.as_path()) && m.repo_asked.as_ref() != Some(&root) {
        m.repo_asked = Some(root.clone());
        services::watch::repository(&m.proxy, root.clone());
    }
    let wanted = wanted(m, &root);
    if m.watch_busy || wanted == m.watch_asked {
        return;
    }
    m.watch_asked = wanted.clone();
    m.watch_busy = true;
    services::watch::register(&m.proxy, watch, wanted);
}

/// The answer to a registration (`Event::Registered`). A refusal falls back to the poll. The registration that follows
/// stops any path the tree let go of while this one ran, so no watch stays on a folder that is no longer wanted.
/// Since v0.16.0.
pub fn registered(m: &mut Model, result: &Result<(), String>) {
    m.watch_busy = false;
    if let Err(message) = result {
        fall_back(m, message);
    }
    sync(m);
}

/// The folders the watches should hold, each with whether it is recursive: the expanded folders, the open document's
/// folder, and the git directory with its `refs`, which is recursive.
fn wanted(m: &Model, root: &Path) -> Vec<(PathBuf, bool)> {
    let mut wanted: Vec<(PathBuf, bool)> = m.browser.tree.expanded().into_iter().map(|path| (path, false)).collect();
    if let Some((document, _)) = poll::open_document(m)
        && let Some(folder) = document.parent()
    {
        wanted.push((folder.to_path_buf(), false));
    }
    if let Some(dir) = git_dir(m, root) {
        wanted.push((dir.join("refs"), true));
        wanted.push((dir, false));
    }
    wanted
}

/// The git directory of the repository that holds `root`, once a worker has answered for it.
fn git_dir(m: &Model, root: &Path) -> Option<PathBuf> {
    m.repo.as_ref().filter(|(repo, _)| repo.as_path() == root).and_then(|(_, dir)| dir.clone())
}

/// A batch of file events (`Event::Watched`). Each path names what to refresh: a folder re-lists and the marks follow;
/// `.git`'s index, HEAD, or refs refresh the marks and the branch; the open document re-reads. A rescan refreshes all.
/// Since v0.16.0.
pub fn changed(m: &mut Model, paths: &[PathBuf], rescan: bool) {
    // The browse poll skips the changes screen and a file that is opening, so events do the same; leaving the screen
    // refreshes the tree.
    if m.watch.is_none() || m.changes.is_some() || m.loading {
        return;
    }
    let root = m.browser.tree.root().to_path_buf();
    let git = git_dir(m, &root);
    let document = poll::open_document(m);
    let mut folders = BTreeSet::new();
    let (mut git_changed, mut document_changed) = (rescan, rescan);
    if rescan {
        folders.extend(m.browser.tree.expanded());
    }
    for path in paths {
        if let Some(dir) = git.as_ref().filter(|dir| path.starts_with(dir)) {
            let name = path.strip_prefix(dir).unwrap_or(path);
            git_changed |=
                path.starts_with(dir.join("refs")) || name == Path::new("index") || name == Path::new("HEAD");
            continue;
        }
        if let Some(parent) = path.parent().filter(|parent| m.browser.tree.is_expanded(parent)) {
            folders.insert(parent.to_path_buf());
        }
        document_changed |= document.as_ref().is_some_and(|(open, _)| open == path);
    }
    // A folder's marks come from git too, so a listing of a folder reads git as well.
    let read_git = git_changed || !folders.is_empty();
    if !read_git && !document_changed {
        return;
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

/// The git directory of the repository of `root` (`Event::Repository`). An answer for a root the tree has left is
/// dropped. Since v0.16.0.
pub fn repository(m: &mut Model, root: &Path, dir: Option<PathBuf>) {
    if root == m.browser.tree.root() {
        m.repo = Some((root.to_path_buf(), dir));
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
