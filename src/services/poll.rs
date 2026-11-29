//! The browse refresh: one job on a worker re-lists the named folders, reads the git marks and the branch when `git` is
//! set, and checks the open text document. The timed browse poll runs it for every expanded folder while file events
//! are off; a file event runs it for the folders it names. The app applies its `Event::BrowsePolled`.

use std::path::PathBuf;

use fmc::diff::Listing;
use fmc::settings::Settings;
use opentui::prelude::AppProxy;

use super::{Event, fs, git, spawn};

/// What git answered for the browsed folder: its marks, and its branch. Since v0.16.0.
#[derive(Clone, Debug)]
pub struct Git {
    pub marks: Result<Option<Listing>, String>,
    pub branch: Option<String>,
}

/// A browse refresh of `root`. `folders` are the folders to re-list with their loop parents; `document` is the open
/// text document with its stamp. `read_git` asks for the marks and the branch. `chain` marks a timed poll, whose answer
/// schedules the next one.
pub fn browse(
    proxy: &AppProxy,
    chain: bool,
    root: PathBuf,
    folders: Vec<(PathBuf, Vec<PathBuf>)>,
    document: Option<(PathBuf, String)>,
    settings: Settings,
    read_git: bool,
) {
    spawn(proxy, move || {
        // A folder that cannot be listed is left out of the answer, so the tree keeps the rows it already shows.
        let folders = folders
            .into_iter()
            .filter_map(|(path, parents)| fs::list(&path, &parents, &settings).ok().map(|entries| (path, entries)))
            .collect();
        let git = read_git.then(|| Git { marks: git::marks(&root), branch: git::branch(&root) });
        let document = document.map(|(path, stamp)| {
            let reread = fs::reread(&path, &stamp, &settings);
            (path, reread)
        });
        Event::BrowsePolled { root, chain, folders, git, document }
    });
}
