//! The polls: the browse poll runs only while file events are off (`app/watch.rs`, the fallback), and the changes poll
//! runs while the changes screen shows its session. A tick starts one job on a worker; the job's answer schedules the
//! next tick, after a back-off of three times the job's duration.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use fmc::settings::Settings;
use opentui::prelude::App;

use super::{Model, Ui, database, gutter, reader};
use crate::services;

/// The wait between polls, and the floor of the back-off: `poll_seconds` in `settings.json`. Since v0.14.0.
pub fn interval(settings: &Settings) -> Duration {
    Duration::from_secs(u64::from(settings.poll_seconds))
}

/// The next wait after a poll that took `elapsed`: three times its duration, within `base` and fifteen times `base`
/// (2 s to 30 s at the default).
pub fn backoff(elapsed: Duration, base: Duration) -> Duration {
    (elapsed * 3).clamp(base, base * 15)
}

/// Which poll a tick belongs to. A changes tick ends when its session has left the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chain {
    Browse,
    Diff(u64),
    /// A shown database's count that was not due yet, by its showing.
    Recount(u64),
    /// A shown database's check that was held back, by its showing.
    Held(u64),
}

/// The next tick the model asks for; `schedule` runs it once, after `delay`.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    pub chain: Chain,
    pub delay: Duration,
}

/// Schedules the ticks the model asked for since the last call. Each chain's timer is kept, so `retime` can cancel it.
pub fn schedule(app: &App, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>) {
    let ticks = std::mem::take(&mut model.borrow_mut().ticks);
    for tick in ticks {
        let (fired_model, fired_ui) = (model.clone(), ui.clone());
        let timer = app.set_timeout(tick.delay, move |cx| {
            fire(cx.app(), &fired_model, &fired_ui, tick.chain);
        });
        let mut m = model.borrow_mut();
        match tick.chain {
            Chain::Browse => m.browse_timer = Some(timer),
            Chain::Diff(_) => m.diff_timer = Some(timer),
            // Never cancelled: a tick for a showing that is gone does nothing.
            Chain::Recount(_) | Chain::Held(_) => {}
        }
    }
}

/// The poll interval changed on the Settings page: the waiting polls are cancelled, and each chain whose poll is not on
/// a worker is due now, so the new interval holds at once. A poll on a worker schedules its next tick at the new
/// interval when it answers. The browse chain runs only while it is the fallback. Since v0.14.0.
pub fn retime(app: &App, m: &mut Model) {
    for timer in [m.browse_timer.take(), m.diff_timer.take()].into_iter().flatten() {
        app.cancel_timer(timer);
    }
    let delay = interval(&m.settings.values);
    if m.polling && m.browse_started.is_none() {
        m.ticks.push(Tick { chain: Chain::Browse, delay });
    }
    if let Some(session) = m.changes.as_ref().map(|changes| changes.session)
        && m.diff_started.is_none()
    {
        m.ticks.push(Tick { chain: Chain::Diff(session), delay });
    }
}

fn fire(app: &App, model: &Rc<RefCell<Model>>, ui: &Rc<RefCell<Ui>>, chain: Chain) {
    {
        let mut m = model.borrow_mut();
        match chain {
            Chain::Browse => browse_tick(&mut m),
            Chain::Diff(session) => diff_tick(&mut m, session),
            Chain::Recount(serial) => database::recount(&mut m, serial),
            Chain::Held(serial) => database::held(&mut m, serial),
        }
    }
    schedule(app, model, ui);
}

fn browse_tick(m: &mut Model) {
    // With no file events, the shown database's stamp says whether to read it again.
    database::check(m, false);
    // Nothing to refresh on the changes screen or while a file opens; the chain still goes on so polling resumes.
    if m.changes.is_some() || m.loading {
        m.ticks.push(Tick { chain: Chain::Browse, delay: interval(&m.settings.values) });
        return;
    }
    m.browse_started = Some(std::time::Instant::now());
    browse_now(m, true);
}

/// The open text document with its stamp, the one a browse refresh re-reads. Since v0.16.0.
pub fn open_document(m: &Model) -> Option<(PathBuf, String)> {
    match &m.shown {
        reader::Shown::Text { path, stamp: Some(stamp), .. } => Some((path.clone(), stamp.clone())),
        _ => None,
    }
}

/// Starts a browse poll now: the expanded folders, the marks, and the open text document.
/// `chain` says whether its answer schedules the next timed poll.
pub fn browse_now(m: &Model, chain: bool) {
    let root = m.browser.tree.root().to_path_buf();
    let folders = m
        .browser
        .tree
        .expanded()
        .into_iter()
        .map(|path| {
            let parents = m.browser.tree.ancestors(&path);
            (path, parents)
        })
        .collect();
    let document = open_document(m);
    services::poll::browse(&m.proxy, chain, root, folders, document, m.settings.values.clone(), true);
    gutter::request(m);
}

fn diff_tick(m: &mut Model, session: u64) {
    let Some(repository) =
        m.changes.as_ref().filter(|changes| changes.session == session).map(|c| c.repository.clone())
    else {
        return;
    };
    m.diff_started = Some(std::time::Instant::now());
    let all = !m.diff_options.one_file;
    let selected = m.change_list.selected().map(|change| change.path.clone());
    services::changes::poll(&m.proxy, session, repository, all, selected);
}

#[cfg(test)]
#[path = "poll_tests.rs"]
mod tests;
