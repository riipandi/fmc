//! The remembered UI state (`meta/state.json`, `fmc::state`), kept per browsed folder: the sidebar width, the reader's
//! wrap, the changes view's options, the dotfiles, and the finder's matching. Each paint compares what the model holds
//! with the values the last paint saw, so a toggle needs no code of its own. A change is written once the changes stop
//! for `DELAY`, on a worker, and only the keys that changed; a write still waiting when the app quits is made before the
//! process ends.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use fmc::state::{self, Changes, Marks, State};
use opentui::prelude::*;

use super::Model;
use crate::services::state::Loaded;
use crate::services::{self, Event};
use crate::ui::footer::Message;

/// How long after the last change the file is written: a burst of toggles is one write.
const DELAY: Duration = Duration::from_secs(1);

/// The save's bookkeeping: the file, the browsed root's key, the values the last paint saw, and the write waiting for its
/// timer.
#[derive(Default)]
pub struct Saves {
    path: Option<PathBuf>,
    root: String,
    seen: State,
    /// The bookmarks and visits the last paint saw, so a change to them is written with the keys. Since v0.19.0.
    seen_marks: Marks,
    /// The write the next timer makes. The timer takes it when it fires, and a quit takes it too.
    due: Rc<RefCell<Option<Due>>>,
    /// Counts the changes, so a timer set by an older change finds a newer count and does nothing.
    clock: Rc<Cell<u64>>,
    /// A failed write is a footer notice once per run, so a folder that stays unwritable does not repeat it.
    warned: bool,
}

/// A write waiting for its timer: the keys changed since the last write, the full values the last paint saw, and the
/// bookmark and visit changes. Since v0.19.0 (`changes`).
#[derive(Clone)]
struct Due {
    changed: State,
    snapshot: State,
    changes: Changes,
}

/// What the model holds, in the file's terms. Every value is set, so a change to any one differs from the last paint.
fn snapshot(m: &Model) -> State {
    State {
        sidebar_width: m.sidebar,
        wrap: Some(m.wrap),
        diff_split: Some(m.diff_options.split),
        diff_wide: Some(m.diff_options.wide),
        diff_all_files: Some(!m.diff_options.one_file),
        dotfiles: Some(m.browser.dotfiles()),
        find_mode: Some(m.matching),
        folder_sort: Some(m.folder_sort),
    }
}

/// Starts from the file for the browsed `root`: its own entry, or the most recently used root's values for a root the
/// file has no entry for (`state::seed`). Each value it sets replaces the default, and a value it does not set keeps the
/// model's. The finder's matching keeps the `settings.json` value until the file sets one. Nothing is written at the
/// start: the values read are the ones the first paint sees.
pub fn start(m: &mut Model, loaded: Loaded, root: &Path) {
    let key = services::state::root_key(root);
    let remembered = state::seed(&loaded.roots, &key);
    m.remembered_marks = state::marks(&loaded.roots, &key);
    m.saves.seen_marks = m.remembered_marks.clone();
    m.sidebar = remembered.sidebar_width.or(m.sidebar);
    m.wrap = remembered.wrap.unwrap_or(m.wrap);
    m.diff_options.split = remembered.diff_split.unwrap_or(m.diff_options.split);
    m.diff_options.wide = remembered.diff_wide.unwrap_or(m.diff_options.wide);
    m.diff_options.one_file = remembered.diff_all_files.map_or(m.diff_options.one_file, |all| !all);
    m.browser.set_dotfiles(remembered.dotfiles.unwrap_or(m.browser.dotfiles()));
    m.matching = remembered.find_mode.unwrap_or(m.matching);
    m.folder_sort = remembered.folder_sort.unwrap_or(m.folder_sort);
    m.saves.path = loaded.path;
    m.saves.root = key;
    m.saves.seen = snapshot(m);
}

/// Runs at each paint: a remembered value that changed since the last paint is written `DELAY` after the last change.
/// The changed keys accumulate until the timer fires, so a write holds every key a burst touched.
pub fn sync(app: &App, m: &mut Model) {
    let now = snapshot(m);
    let marks = Changes::between(&m.saves.seen_marks, &m.remembered_marks);
    if now == m.saves.seen && marks.is_empty() {
        return;
    }
    let changed = now.changed_from(m.saves.seen);
    m.saves.seen = now;
    m.saves.seen_marks = m.remembered_marks.clone();
    let Some(path) = m.saves.path.clone() else { return };
    let (pending, pending_changes) = m
        .saves
        .due
        .borrow()
        .as_ref()
        .map_or((State::default(), Changes::default()), |due| (due.changed, due.changes.clone()));
    *m.saves.due.borrow_mut() =
        Some(Due { changed: pending.overlaid_by(changed), snapshot: now, changes: pending_changes.then(marks) });
    let turn = m.saves.clock.get() + 1;
    m.saves.clock.set(turn);
    let (due, clock, proxy, root) = (m.saves.due.clone(), m.saves.clock.clone(), m.proxy.clone(), m.saves.root.clone());
    app.set_timeout(DELAY, move |_| {
        if clock.get() != turn {
            return;
        }
        let Some(Due { changed, snapshot, changes }) = due.borrow_mut().take() else { return };
        services::spawn(&proxy, move || Event::StateSaved {
            result: services::state::save(&path, &root, changed, snapshot, &changes),
        });
    });
}

/// The worker's answer. A failure is the footer's notice, and only the first one of a run is shown.
pub fn saved(m: &mut Model, result: &Result<(), String>) {
    if let Err(text) = result
        && !m.saves.warned
    {
        m.saves.warned = true;
        m.message = Some(Message { text: text.clone(), error: true });
    }
}

/// Writes the change still waiting for its timer when the app quits. The loop has ended, so the write runs on a thread
/// that is joined here, and a write that fails has no footer left to say so.
pub fn flush(m: &Model) {
    let (Some(path), Some(Due { changed, snapshot, changes })) =
        (m.saves.path.clone(), m.saves.due.borrow_mut().take())
    else {
        return;
    };
    let root = m.saves.root.clone();
    let _ = std::thread::spawn(move || services::state::save(&path, &root, changed, snapshot, &changes)).join();
}

#[cfg(test)]
#[path = "remember_tests.rs"]
mod tests;
