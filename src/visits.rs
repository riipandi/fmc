//! The frequent folders: how often and how recently each folder under a browsed root was shown in the table, and how the
//! folders rank for `Z`. A visit keeps its count and its last time (Unix seconds); a folder's score is its count weighted
//! by how long ago it was last visited, as zoxide weights its ranks, so a folder used often and recently ranks first. The
//! map keeps at most `MAX_VISITS` folders, and the lowest score goes first. Since v0.19.0.

use std::collections::BTreeMap;

/// The most folders a root keeps visits for. Since v0.19.0.
pub const MAX_VISITS: usize = 200;

/// Seconds in an hour, a day, and a week, which set the weights. Since v0.19.0.
const HOUR: u64 = 3_600;
const DAY: u64 = 86_400;
const WEEK: u64 = 604_800;

/// A folder's visits: how many times it was shown, and when last. Since v0.19.0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visit {
    pub count: u64,
    pub last: u64,
}

/// The weight of a visit that was `age` seconds ago: a visit in the last hour counts four times, in the last day twice,
/// in the last week half, and older a quarter. Since v0.19.0.
pub fn weight(age: u64) -> f64 {
    if age < HOUR {
        4.0
    } else if age < DAY {
        2.0
    } else if age < WEEK {
        0.5
    } else {
        0.25
    }
}

/// A folder's score at `now`: its count, weighted by its last visit's age. Since v0.19.0.
pub fn score(visit: Visit, now: u64) -> f64 {
    visit.count as f64 * weight(now.saturating_sub(visit.last))
}

/// Counts one visit to `folder` at `now`. A folder past `MAX_VISITS` takes the place of the lowest score, which is
/// dropped (its ties go to the older visit). Returns the folder dropped, if any, so a caller can write the removal.
/// Since v0.19.0.
pub fn record(visits: &mut BTreeMap<String, Visit>, folder: &str, now: u64) -> Option<String> {
    let entry = visits.entry(folder.to_owned()).or_default();
    entry.count += 1;
    entry.last = now;
    if visits.len() <= MAX_VISITS {
        return None;
    }
    let lowest = visits
        .iter()
        .filter(|(key, _)| key.as_str() != folder)
        .min_by(|(_, left), (_, right)| {
            score(**left, now).total_cmp(&score(**right, now)).then(left.last.cmp(&right.last))
        })
        .map(|(key, _)| key.clone())?;
    visits.remove(&lowest);
    Some(lowest)
}

/// Drops the lowest-scoring folders until `visits` holds at most `MAX_VISITS`; a tie goes to the older visit. A file
/// merged from several instances can hold more folders than one instance keeps. Since v0.19.0.
pub fn trim(visits: &mut BTreeMap<String, Visit>, now: u64) {
    while visits.len() > MAX_VISITS {
        let lowest = visits
            .iter()
            .min_by(|(_, left), (_, right)| {
                score(**left, now).total_cmp(&score(**right, now)).then(left.last.cmp(&right.last))
            })
            .map(|(key, _)| key.clone());
        let Some(lowest) = lowest else { return };
        visits.remove(&lowest);
    }
}

/// The folders of `visits` by score at `now`, the highest first; a tie goes to the more recent visit, then to the name.
/// Since v0.19.0.
pub fn ranked(visits: &BTreeMap<String, Visit>, now: u64) -> Vec<(String, f64)> {
    let mut ranked: Vec<(String, f64, u64)> =
        visits.iter().map(|(folder, visit)| (folder.clone(), score(*visit, now), visit.last)).collect();
    ranked.sort_by(|left, right| right.1.total_cmp(&left.1).then(right.2.cmp(&left.2)).then(left.0.cmp(&right.0)));
    ranked.into_iter().map(|(folder, score, _)| (folder, score)).collect()
}

#[cfg(test)]
#[path = "visits_tests.rs"]
mod tests;
