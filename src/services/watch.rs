//! File events for the browsed folders. A watch is one folder, watched on its own entries or recursively. The
//! platform's watcher runs behind `Backend`, so a test can stand in a failing one. `app/watch.rs` decides which folders
//! are watched; this module starts the watcher, keeps the watches that are in place, and sends each batch of changes
//! back as `Event::Watched`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};
use opentui::prelude::AppProxy;

use super::{Event, git, spawn};

/// How long a burst of changes waits before its batch is sent. A save or a git command writes a file in several steps,
/// and the debounce sends those steps as one batch. Since v0.16.0.
pub const DEBOUNCE: Duration = Duration::from_millis(200);

/// Where a watch is registered: the platform's watcher, or a stand-in in tests. Since v0.16.0.
pub trait Backend: Send {
    /// Starts watching `path`, its entries only or all of its tree. An error means the watch is not in place.
    fn watch(&mut self, path: &Path, recursive: bool) -> Result<(), String>;
    /// Stops a watch. A path the backend no longer holds is already stopped.
    fn unwatch(&mut self, path: &Path);
}

/// The platform's watcher, debounced.
struct Native(Debouncer<RecommendedWatcher>);

impl Backend for Native {
    fn watch(&mut self, path: &Path, recursive: bool) -> Result<(), String> {
        let mode = if recursive { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
        self.0.watcher().watch(path, mode).map_err(|error| error.to_string())
    }

    fn unwatch(&mut self, path: &Path) {
        let _ = self.0.watcher().unwatch(path);
    }
}

/// The watches in place: each path with whether it is watched recursively. The app holds one handle, and a worker that
/// registers the watches holds another, so the registration runs off the UI thread. Since v0.16.0.
#[derive(Clone)]
pub struct Watch(Arc<Mutex<Registry>>);

/// The backend and the watches it holds.
struct Registry {
    backend: Box<dyn Backend>,
    watched: Vec<(PathBuf, bool)>,
}

impl Watch {
    /// The platform's watcher. Each batch of changes goes to `send` as `Event::Watched`, and a watcher error as
    /// `Event::WatchFailed`. Fails when the watcher cannot start. Since v0.16.0.
    pub fn new(send: impl Fn(Event) + Send + 'static) -> Result<Self, String> {
        let debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
            let event = match result {
                Ok(DebouncedEventBatch::Events(events)) => {
                    let paths: Vec<PathBuf> =
                        events.into_iter().map(|event| event.path).filter(|path| !is_copy(path)).collect();
                    if paths.is_empty() {
                        return;
                    }
                    Event::Watched { paths, rescan: false }
                }
                // The rescan is the only other batch, and a batch a later release adds is read as one: everything is
                // read again.
                Ok(_) => Event::Watched { paths: Vec::new(), rescan: true },
                Err(error) => Event::WatchFailed { message: error.to_string() },
            };
            send(event);
        })
        .map_err(|error| error.to_string())?;
        Ok(Self::with_backend(Box::new(Native(debouncer))))
    }

    /// A watch with nothing in place, over `backend`. Since v0.16.0.
    pub fn with_backend(backend: Box<dyn Backend>) -> Self {
        Self(Arc::new(Mutex::new(Registry { backend, watched: Vec::new() })))
    }

    /// The watches in place, each with whether it is recursive; the tests read them.
    #[cfg(test)]
    pub fn watched(&self) -> Vec<(PathBuf, bool)> {
        self.registry().watched.clone()
    }

    /// Makes the watches match `wanted`, each path with whether it is recursive. A watch that is no longer wanted is
    /// stopped. A wanted folder that is not watched yet is added; a path that is not there yet is skipped, and a later
    /// sync adds it. Since v0.16.0.
    pub fn sync(&self, wanted: &[(PathBuf, bool)]) -> Result<(), String> {
        let mut registry = self.registry();
        let Registry { backend, watched } = &mut *registry;
        watched.retain(|(path, recursive)| {
            let keep = wanted.iter().any(|(want, want_recursive)| want == path && want_recursive == recursive);
            if !keep {
                backend.unwatch(path);
            }
            keep
        });
        for (path, recursive) in wanted {
            let held = watched.iter().any(|(held, held_recursive)| held == path && held_recursive == recursive);
            if held || !path.is_dir() {
                continue;
            }
            backend.watch(path, *recursive)?;
            watched.push((path.clone(), *recursive));
        }
        Ok(())
    }

    /// The registry's lock. A poisoned lock still holds the watches in place, and the next sync corrects them.
    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Registers `wanted` on a worker, as `sync` does, and answers `Event::Registered`. The worker reads the folders on
/// disk and calls the platform's watcher, so the UI thread only sends the list. Since v0.16.0.
pub fn register(proxy: &AppProxy, watch: Watch, wanted: Vec<(PathBuf, bool)>) {
    spawn(proxy, move || Event::Registered { result: watch.sync(&wanted) });
}

/// The git directories of the repository that holds `root`, asked on a worker and answered as `Event::Repository`.
/// Since v0.16.0.
pub fn repository(proxy: &AppProxy, root: PathBuf) {
    spawn(proxy, move || Event::Repository { dirs: git::git_dirs(&root), root });
}

/// Whether `path` is an index copy's folder: a read makes one in the temp folder and removes it, so the watch must not
/// read those as changes of the tree.
fn is_copy(path: &Path) -> bool {
    path.parent() == Some(std::env::temp_dir().as_path())
        && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(git::COPY_PREFIX))
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
