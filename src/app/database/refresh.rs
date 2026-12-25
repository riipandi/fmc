//! A database that changes on disk is read again in place. One refresh runs at a time and at most one more waits; it
//! reads nothing when the file and its `-wal` are as they were, so fmc's own reads cannot start another. A read of a
//! rollback database blocks another program's commit, so such a database is read at most once a second.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fmc::reader::database::{Kind, OpenMode, count_gap};
use fmc::text::display_label;

use super::super::Model;
use super::super::poll::{Chain, Tick};
use super::{Count, Database, covered_mut};
use crate::services::database::{self, Again, Answer, Listed, Reread, Stamp};
use crate::ui::footer::Message;

/// The least time between two reads of a rollback database, and the wait after another program held a database.
const PACE: Duration = Duration::from_secs(1);

const FAILED: &str = "Could not read the database again: ";

/// Where a showing's refresh stands. Since v0.21.0.
#[derive(Debug, Default)]
pub(super) struct Refresh {
    /// The files as they were when what shows was read.
    pub stamp: Option<Stamp>,
    running: bool,
    /// One more after the one that runs: `true` to read even unchanged files.
    waiting: Option<bool>,
    /// A later refresh is scheduled, for a count that was not due.
    later: bool,
    /// When the refresh that runs, or ran last, was sent.
    started: Option<Instant>,
    /// No read before this; a check asked for earlier waits, and `held` says its tick is scheduled.
    pub hold: Option<Instant>,
    held: bool,
    #[cfg(test)]
    pub sent: usize,
    #[cfg(test)]
    pub applied: usize,
}

/// File events (`Event::Watched`): the shown database is checked when one names it, its `-wal`, or its `-journal`, and
/// read again when the check finds it changed. A platform may report nothing for a file another program keeps open, and
/// then the journal that comes and goes with each commit is all there is. Since v0.21.0.
pub fn changed(m: &mut Model, paths: &[PathBuf], rescan: bool) {
    let Some(database) = covered_mut(m) else { return };
    let touched = [&database.path, &database.file].into_iter().any(|file| {
        let beside = |suffix: &str| {
            let mut name = file.clone().into_os_string();
            name.push(suffix);
            name
        };
        let (log, journal) = (beside("-wal"), beside("-journal"));
        paths.iter().any(|path| path == file || path.as_os_str() == log || path.as_os_str() == journal)
    });
    if rescan || touched {
        check(m, false);
    }
}

/// Reads the shown database again if its files changed, or in any case with `force`. Since v0.21.0.
pub fn check(m: &mut Model, force: bool) {
    let proxy = m.proxy.clone();
    let Some(shown) = covered_mut(m) else { return };
    // Not while the first list, or another refresh, is being read.
    if shown.refresh.running || shown.listed.is_none() {
        shown.refresh.waiting = Some(force || shown.refresh.waiting.unwrap_or(false));
        return;
    }
    if let Some(left) = shown.refresh.hold.and_then(|at| at.checked_duration_since(Instant::now())) {
        shown.refresh.waiting = Some(force || shown.refresh.waiting.unwrap_or(false));
        if !std::mem::replace(&mut shown.refresh.held, true) {
            let chain = Chain::Held(shown.serial);
            m.ticks.push(Tick { chain, delay: left });
        }
        return;
    }
    (shown.refresh.running, shown.refresh.started) = (true, Some(Instant::now()));
    #[cfg(test)]
    {
        shown.refresh.sent += 1;
    }
    let seen = if force { None } else { shown.refresh.stamp };
    let schema = shown.page.as_ref().map(|page| page.table.clone());
    let (page, cursor, again, stop) = match &shown.grid {
        Some(grid) => (Some(grid.id), grid.cursor, grid.again(count_gap(shown.mode, grid.took)), grid.stop.0.clone()),
        None => (None, 0, Again::Nothing, shown.stop.0.clone()),
    };
    shown.ask(&proxy, move |path| {
        let result = database::refresh(path, &stop, seen, schema.as_deref(), &again);
        Answer::Refresh { page, cursor, result }
    });
}

/// Runs the refresh that waited for the first list.
pub(super) fn resume(m: &mut Model) {
    let waiting = covered_mut(m).filter(|shown| !shown.refresh.running).and_then(|shown| shown.refresh.waiting.take());
    if let Some(force) = waiting {
        check(m, force);
    }
}

/// The tick of a check that was held back. Since v0.21.0.
pub fn held(m: &mut Model, serial: u64) {
    let Some(shown) = covered_mut(m).filter(|shown| shown.serial == serial) else { return };
    shown.refresh.held = false;
    resume(m);
}

/// The tick of a count that was not due when the database changed. Since v0.21.0.
pub fn recount(m: &mut Model, serial: u64) {
    let Some(shown) = covered_mut(m).filter(|shown| shown.serial == serial) else { return };
    shown.refresh.later = false;
    check(m, true);
}

fn later(m: &mut Model, delay: Duration) {
    let Some(shown) = covered_mut(m) else { return };
    if !std::mem::replace(&mut shown.refresh.later, true) {
        let chain = Chain::Recount(shown.serial);
        m.ticks.push(Tick { chain, delay });
    }
}

/// A refresh's answer, applied to the showing that asked. `page` and `cursor` are the table's page as it was asked for.
pub(super) fn answered(
    m: &mut Model,
    path: &Path,
    page: Option<u64>,
    cursor: u64,
    result: &Result<Option<Box<Reread>>, String>,
) {
    m.serial += 1;
    let id = m.serial;
    let kept = m.database_places.get(path).and_then(|places| places.table.clone());
    let mut delay = None;
    let mut notice = None;
    let Some(shown) = covered_mut(m) else { return };
    shown.refresh.running = false;
    match result {
        Ok(None) => {}
        Ok(Some(reread)) => {
            #[cfg(test)]
            {
                shown.refresh.applied += 1;
            }
            // A forced read of unchanged files marks nothing.
            let moved = shown.refresh.stamp != Some(reread.listed.stamp);
            if moved {
                shown.age_counts();
            }
            let due = count_gap(shown.mode, shown.count_took);
            if shown.counted_at.is_some_and(|at| at.elapsed() >= due) {
                shown.expire_counts();
                shown.counted_at = None;
            }
            notice = listed(shown, &reread.listed, kept);
            if let Some(schema) = shown.page.as_mut()
                && let Some((table, found)) = &reread.schema
                && schema.table == *table
            {
                schema.schema = Some(Ok(found.clone()));
                schema.lines = None;
            }
            let mut counted = true;
            if let Some(grid) = shown.grid.as_mut().filter(|grid| Some(grid.id) == page) {
                match &reread.rows {
                    Some(fresh) => {
                        counted = fresh.counted;
                        if counted {
                            grid.took = shown.refresh.started.map_or(Duration::ZERO, |began| began.elapsed());
                        }
                        // A read that reaches the table's end knows its rows as well as a count does.
                        let exact = fresh.total.is_some();
                        grid.reread(id, cursor, fresh.clone());
                        grid.old_total = !exact && (moved || grid.old_total);
                    }
                    None if moved => grid.mark_changed(),
                    None => {}
                }
            }
            // A count that fell due while this read ran is owed at once.
            let left = |at: Instant, took| count_gap(shown.mode, took).saturating_sub(at.elapsed());
            delay = match shown.grid.as_ref().filter(|_| !counted) {
                Some(grid) => Some(grid.counted_at.map_or(Duration::ZERO, |at| left(at, grid.took))),
                None => shown.counted_at.map(|at| left(at, shown.count_took)),
            };
        }
        // Stopped with the page that asked: read again for what shows now.
        Err(reason) if reason == "interrupted" => {
            shown.refresh.waiting.get_or_insert(false);
        }
        // What shows stays. Another program's commit holds the file for a moment.
        Err(reason) if database::locked(reason) => {
            shown.refresh.waiting.get_or_insert(false);
            shown.refresh.hold = Some(Instant::now() + PACE);
        }
        Err(reason) => notice = Some(format!("{FAILED}{}", display_label(reason))),
    }
    // A rollback journal's read holds a lock the writer's commit needs.
    if shown.mode == Some(OpenMode::ReadOnly) && !matches!(result, Ok(None)) {
        let next = shown.refresh.started.map(|started| started + PACE);
        shown.refresh.hold = shown.refresh.hold.max(next);
    }
    let waiting = shown.refresh.waiting.take();
    // A read that works again takes its own error back.
    if result.is_ok() && m.message.as_ref().is_some_and(|message| message.text.starts_with(FAILED)) {
        m.message = None;
    }
    if let Some(text) = notice {
        m.message = Some(Message { text, error: true });
    }
    if let Some(delay) = delay {
        later(m, delay);
    }
    if let Some(force) = waiting {
        check(m, force);
    }
}

/// Takes a read of the list of tables. The cursor stays on its table by name, the counts that show stay until new ones
/// come, and the page of a table that is gone closes with a notice.
pub(super) fn listed(shown: &mut Database, listed: &Listed, kept: Option<String>) -> Option<String> {
    let same = shown.tables.len() == listed.tables.len()
        && shown.tables.iter().zip(&listed.tables).all(|((old, _), new)| old.name == new.name && old.kind == new.kind);
    if same {
        for ((old, _), new) in shown.tables.iter_mut().zip(&listed.tables) {
            old.clone_from(new);
        }
    } else {
        // A count is reported by its table's name, and the one that runs has the old list.
        let at = shown.table().map(str::to_owned).or(kept);
        shown.revert_counts();
        shown.counting = None;
        let counts = |name: &str| shown.tables.iter().find(|(table, _)| table.name == name).map(|(_, count)| *count);
        let tables = listed.tables.iter().map(|table| {
            let new = if table.kind == Kind::View { Count::Unknown } else { Count::NotAsked };
            (table.clone(), counts(&table.name).unwrap_or(new))
        });
        shown.tables = tables.collect();
        shown.cursor = at.and_then(|at| listed.tables.iter().position(|table| table.name == at)).unwrap_or(0);
        shown.follow = true;
    }
    shown.mode = Some(listed.mode);
    shown.file.clone_from(&listed.file);
    shown.refresh.stamp = Some(listed.stamp);
    shown.listed = Some(Ok(()));
    // A query's result is no table's page.
    let open = shown.grid.as_ref().filter(|grid| grid.sql.is_none()).map(|grid| (&grid.table, Some(grid.keyed())));
    let open = open.or_else(|| shown.page.as_ref().map(|page| (&page.table, None)));
    if let Some((table, keyed)) = open
        && !listed.tables.iter().any(|new| new.name == *table && keyed.is_none_or(|keyed| keyed == new.keyed))
    {
        let notice = format!("The table {} is gone or changed.", display_label(table));
        (shown.grid, shown.page) = (None, None);
        return Some(notice);
    }
    None
}
