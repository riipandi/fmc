use super::*;

const NOW: u64 = 1_700_000_000;

#[test]
fn a_visit_weighs_more_the_more_recent_it_is() {
    assert_eq!(weight(60), 4.0, "within the hour");
    assert_eq!(weight(3 * HOUR), 2.0, "within the day");
    assert_eq!(weight(3 * DAY), 0.5, "within the week");
    assert_eq!(weight(2 * WEEK), 0.25, "older than a week");
}

#[test]
fn a_score_is_the_count_weighted_by_the_last_visit() {
    let fresh = Visit { count: 3, last: NOW - 60 };
    let stale = Visit { count: 10, last: NOW - 2 * WEEK };
    assert_eq!(score(fresh, NOW), 12.0);
    assert_eq!(score(stale, NOW), 2.5);
}

#[test]
fn folders_rank_by_score_and_a_tie_goes_to_the_more_recent_visit() {
    let mut visits = BTreeMap::new();
    visits.insert("Hogwarts/Gringotts".to_string(), Visit { count: 2, last: NOW - 3 * DAY });
    visits.insert("Hogwarts/Hogsmeade".to_string(), Visit { count: 2, last: NOW - 30 });
    visits.insert("Hogwarts/Azkaban".to_string(), Visit { count: 9, last: NOW - 2 * WEEK });
    let order: Vec<String> = ranked(&visits, NOW).into_iter().map(|(folder, _)| folder).collect();
    assert_eq!(order, ["Hogwarts/Hogsmeade", "Hogwarts/Azkaban", "Hogwarts/Gringotts"], "scores 8, 2.25, then 1");
    let top = ranked(&visits, NOW)[0].1;
    assert_eq!(top, 8.0, "two visits within the hour, weighted four times");
    let mut tie = BTreeMap::new();
    tie.insert("Hogwarts/Gringotts".to_string(), Visit { count: 1, last: NOW - 20 });
    tie.insert("Hogwarts/Hogsmeade".to_string(), Visit { count: 1, last: NOW - 10 });
    let order: Vec<String> = ranked(&tie, NOW).into_iter().map(|(folder, _)| folder).collect();
    assert_eq!(order, ["Hogwarts/Hogsmeade", "Hogwarts/Gringotts"], "equal scores: the more recent visit first");
}

#[test]
fn a_visit_counts_and_sets_its_last_time() {
    let mut visits = BTreeMap::new();
    assert_eq!(record(&mut visits, "Hogwarts/Hogsmeade", NOW), None);
    assert_eq!(record(&mut visits, "Hogwarts/Hogsmeade", NOW + 5), None);
    assert_eq!(visits["Hogwarts/Hogsmeade"], Visit { count: 2, last: NOW + 5 });
}

#[test]
fn the_map_keeps_at_most_two_hundred_folders_and_drops_the_lowest_score() {
    let mut visits = BTreeMap::new();
    for index in 0..MAX_VISITS {
        // Every folder is one visit in the same hour, so the score ties and the oldest visit is the one to drop.
        visits.insert(format!("Hogwarts/room-{index:03}"), Visit { count: 1, last: NOW - 1_000 + index as u64 });
    }
    let dropped = record(&mut visits, "Hogwarts/Diagon", NOW);
    assert_eq!(dropped.as_deref(), Some("Hogwarts/room-000"), "the oldest of the tied folders goes");
    assert_eq!(visits.len(), MAX_VISITS);
    assert!(visits.contains_key("Hogwarts/Diagon"), "the folder just visited stays");
}
