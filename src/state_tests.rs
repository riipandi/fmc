use super::*;

const LIBRARY: &str = "/srv/hogwarts/library";
const DIAGON: &str = "/srv/hogwarts/diagon-alley";
const GRINGOTTS: &str = "/srv/hogwarts/gringotts";

/// A root entry set to `state`, last used at `used`.
fn entry(used: u64, state: State) -> Root {
    Root { used, state }
}

/// The root keys of `roots`, in key order.
fn keys(roots: &Roots) -> Vec<&str> {
    roots.keys().map(String::as_str).collect()
}

#[test]
fn every_key_is_read_under_its_name() {
    let text = r#"{"roots": {"/srv/hogwarts/library": {"used": 7, "sidebar_width": 34, "wrap": true,
        "diff_split": true, "diff_wide": true, "diff_all_files": true, "dotfiles": false, "find_mode": "fuzzy",
        "folder_sort": "size desc"}}}"#;
    assert_eq!(
        parse(text)[LIBRARY],
        Root {
            used: 7,
            state: State {
                sidebar_width: Some(34),
                wrap: Some(true),
                diff_split: Some(true),
                diff_wide: Some(true),
                diff_all_files: Some(true),
                dotfiles: Some(false),
                find_mode: Some(Matching::Fuzzy),
                folder_sort: Some(crate::explorer::folder::Sort {
                    by: crate::explorer::folder::SortBy::Size,
                    desc: true
                }),
            },
        }
    );
    let mode = format!(r#"{{"roots": {{"{LIBRARY}": {{"find_mode": "substring"}}}}}}"#);
    assert_eq!(parse(&mode)[LIBRARY].state.find_mode, Some(Matching::Substring));
}

#[test]
fn a_bad_value_is_unset_for_its_key_alone() {
    let text = format!(
        r#"{{"roots": {{"{LIBRARY}": {{"sidebar_width": "34", "wrap": 1, "diff_split": "yes", "diff_wide": null,
        "diff_all_files": [], "dotfiles": "false", "find_mode": "Fuzzy"}}}}}}"#
    );
    assert_eq!(parse(&text)[LIBRARY].state, State::default());
    let width = format!(r#"{{"roots": {{"{LIBRARY}": {{"sidebar_width": 30.5, "wrap": true}}}}}}"#);
    assert_eq!(parse(&width)[LIBRARY].state, State { wrap: Some(true), ..State::default() });
}

#[test]
fn a_text_that_is_not_an_object_holds_no_roots() {
    for text in ["", "not json", "[true]", "true", "34", r#""fuzzy""#, r#"{"roots": []}"#, r#"{"roots": true}"#] {
        assert!(parse(text).is_empty(), "{text:?}");
    }
}

#[test]
fn the_flat_file_of_earlier_versions_holds_no_roots() {
    assert!(parse(r#"{"wrap": true, "sidebar_width": 34, "find_mode": "fuzzy"}"#).is_empty());
}

#[test]
fn an_entry_that_is_not_an_object_is_dropped_and_a_missing_used_reads_as_zero() {
    let text =
        format!(r#"{{"roots": {{"{LIBRARY}": 3, "{DIAGON}": {{"wrap": true}}, "{GRINGOTTS}": {{"used": "9"}}}}}}"#);
    let roots = parse(&text);
    assert_eq!(keys(&roots), [DIAGON, GRINGOTTS]);
    assert_eq!(roots[DIAGON], entry(0, State { wrap: Some(true), ..State::default() }));
    assert_eq!(roots[GRINGOTTS].used, 0);
}

#[test]
fn unknown_keys_are_dropped_on_the_next_write() {
    let text = r#"{"roots": {"/srv/hogwarts": {"used": 5, "theme": "tokyo-night", "wrap": true}}}"#;
    let roots = parse(text);
    assert_eq!(roots["/srv/hogwarts"], entry(5, State { wrap: Some(true), ..State::default() }));
    assert_eq!(
        json(&roots),
        "{\n  \"roots\": {\n    \"/srv/hogwarts\": {\n      \"used\": 5,\n      \"wrap\": true\n    }\n  }\n}\n"
    );
}

#[test]
fn no_roots_write_an_empty_roots_object() {
    assert_eq!(json(&Roots::new()), "{\n  \"roots\": {}\n}\n");
}

#[test]
fn the_written_text_reads_back_to_the_same_roots() {
    let roots = Roots::from([
        (
            LIBRARY.to_owned(),
            entry(
                20,
                State {
                    sidebar_width: Some(-3),
                    wrap: Some(false),
                    diff_split: Some(true),
                    diff_wide: None,
                    diff_all_files: Some(true),
                    dotfiles: Some(true),
                    find_mode: Some(Matching::Fuzzy),
                    folder_sort: None,
                },
            ),
        ),
        (DIAGON.to_owned(), entry(3, State { dotfiles: Some(false), ..State::default() })),
    ]);
    assert_eq!(parse(&json(&roots)), roots);
    assert_eq!(parse(&json(&Roots::new())), Roots::new());
}

#[test]
fn the_keys_under_a_root_are_the_ones_parse_reads_and_used() {
    let roots = Roots::from([(
        LIBRARY.to_owned(),
        entry(
            1,
            State {
                sidebar_width: Some(1),
                wrap: Some(true),
                diff_split: Some(true),
                diff_wide: Some(true),
                diff_all_files: Some(true),
                dotfiles: Some(true),
                find_mode: Some(Matching::Fuzzy),
                folder_sort: Some(crate::explorer::folder::Sort::default()),
            },
        ),
    )]);
    let written: Value = serde_json::from_str(&json(&roots)).unwrap();
    let mut written_keys: Vec<&str> =
        written["roots"][LIBRARY].as_object().unwrap().keys().map(String::as_str).collect();
    written_keys.sort_unstable();
    let mut listed = KEYS.to_vec();
    listed.push("used");
    listed.sort_unstable();
    assert_eq!(written_keys, listed);
}

#[test]
fn a_new_root_seeds_six_keys_from_the_most_recently_used_root_and_not_find_mode() {
    let roots = Roots::from([
        (
            LIBRARY.to_owned(),
            entry(
                10,
                State {
                    sidebar_width: Some(20),
                    wrap: Some(false),
                    dotfiles: Some(true),
                    find_mode: Some(Matching::Substring),
                    folder_sort: None,
                    ..State::default()
                },
            ),
        ),
        (
            DIAGON.to_owned(),
            entry(
                20,
                State {
                    sidebar_width: Some(40),
                    wrap: Some(true),
                    diff_split: Some(true),
                    diff_wide: Some(false),
                    diff_all_files: Some(true),
                    dotfiles: Some(false),
                    find_mode: Some(Matching::Fuzzy),
                    folder_sort: None,
                },
            ),
        ),
    ]);
    assert_eq!(
        seed(&roots, GRINGOTTS),
        State {
            sidebar_width: Some(40),
            wrap: Some(true),
            diff_split: Some(true),
            diff_wide: Some(false),
            diff_all_files: Some(true),
            dotfiles: Some(false),
            find_mode: None,
            folder_sort: None,
        }
    );
    assert_eq!(seed(&roots, LIBRARY).wrap, Some(false), "a known root starts from its own entry");
    assert_eq!(seed(&roots, LIBRARY).find_mode, Some(Matching::Substring));
    assert_eq!(seed(&Roots::new(), GRINGOTTS), State::default(), "no entries: every value is unset");
}

#[test]
fn two_writers_that_changed_different_keys_keep_both_values() {
    let mut roots = Roots::new();
    let first = State { wrap: Some(true), ..State::default() };
    let first_view = State { wrap: Some(true), dotfiles: Some(true), ..State::default() };
    merge(&mut roots, LIBRARY, first, first_view, 100);
    // The second writer started before the first wrote: its snapshot still holds the old wrap value.
    let second = State { dotfiles: Some(false), ..State::default() };
    let second_view = State { wrap: Some(false), dotfiles: Some(false), ..State::default() };
    merge(&mut roots, LIBRARY, second, second_view, 101);
    assert_eq!(roots[LIBRARY].state.wrap, Some(true), "the first writer's wrap survives");
    assert_eq!(roots[LIBRARY].state.dotfiles, Some(false), "the second writer's dotfiles is kept");
    assert_eq!(roots[LIBRARY].used, 101);
}

#[test]
fn a_new_root_starts_from_the_full_snapshot_without_find_mode() {
    let mut roots = Roots::new();
    let snapshot = State {
        sidebar_width: Some(30),
        wrap: Some(true),
        diff_split: Some(false),
        diff_wide: Some(true),
        diff_all_files: Some(false),
        dotfiles: Some(true),
        find_mode: Some(Matching::Fuzzy),
        folder_sort: None,
    };
    merge(&mut roots, DIAGON, State { wrap: Some(true), ..State::default() }, snapshot, 50);
    assert_eq!(
        roots[DIAGON],
        entry(
            50,
            State {
                sidebar_width: Some(30),
                wrap: Some(true),
                diff_split: Some(false),
                diff_wide: Some(true),
                diff_all_files: Some(false),
                dotfiles: Some(true),
                find_mode: None,
                folder_sort: None,
            },
        )
    );
}

#[test]
fn a_new_root_writes_find_mode_only_when_it_changed() {
    let mut roots = Roots::new();
    let snapshot = State { wrap: Some(false), find_mode: Some(Matching::Fuzzy), ..State::default() };
    merge(&mut roots, DIAGON, State { wrap: Some(false), ..State::default() }, snapshot, 50);
    assert_eq!(roots[DIAGON].state.find_mode, None);
    merge(&mut roots, DIAGON, State { find_mode: Some(Matching::Substring), ..State::default() }, snapshot, 51);
    assert_eq!(roots[DIAGON].state.find_mode, Some(Matching::Substring));
}

#[test]
fn a_changed_key_is_one_that_differs_from_the_last_paint() {
    let before = State { wrap: Some(false), dotfiles: Some(true), ..State::default() };
    let after = State { wrap: Some(true), dotfiles: Some(true), sidebar_width: Some(30), ..State::default() };
    assert_eq!(after.changed_from(before), State { wrap: Some(true), sidebar_width: Some(30), ..State::default() });
    let pending = State { dotfiles: Some(false), ..State::default() };
    assert_eq!(
        pending.overlaid_by(after.changed_from(before)),
        State { dotfiles: Some(false), wrap: Some(true), sidebar_width: Some(30), ..State::default() },
        "a key that changed twice keeps its latest value"
    );
}

#[test]
fn the_cap_keeps_fifty_roots_and_drops_the_least_recently_used() {
    let mut roots: Roots = (1..=MAX_ROOTS as u64)
        .map(|used| (format!("/srv/hogwarts/room-{used:02}"), entry(used, State::default())))
        .collect();
    merge(&mut roots, DIAGON, State { wrap: Some(true), ..State::default() }, State::default(), 100);
    assert_eq!(roots.len(), MAX_ROOTS);
    assert!(!roots.contains_key("/srv/hogwarts/room-01"), "the least recently used root is dropped");
    assert!(roots.contains_key("/srv/hogwarts/room-02"));
    assert!(roots.contains_key(DIAGON));
}

#[test]
fn a_root_whose_folder_is_missing_is_kept() {
    let missing = "/srv/hogwarts/no-longer-mounted";
    let mut roots = Roots::from([(missing.to_owned(), entry(1, State { wrap: Some(true), ..State::default() }))]);
    merge(&mut roots, LIBRARY, State { wrap: Some(false), ..State::default() }, State::default(), 2);
    assert_eq!(roots[missing].state.wrap, Some(true), "the entry is kept with its values");
    assert_eq!(keys(&roots), [LIBRARY, missing], "keys in order");
}

#[test]
fn the_folder_table_order_is_remembered_per_root() {
    use crate::explorer::folder::{Sort, SortBy};
    let sort = Sort { by: SortBy::Size, desc: true };
    let state = State { folder_sort: Some(sort), ..State::default() };
    let roots = BTreeMap::from([(DIAGON.to_owned(), entry(2, state))]);
    let text = json(&roots);
    assert!(text.contains("\"folder_sort\": \"size desc\""), "{text}");
    assert_eq!(parse(&text)[DIAGON].state.folder_sort, Some(sort));
    assert_eq!(parse(r#"{"roots":{"/a":{"used":1,"folder_sort":"Size"}}}"#)["/a"].state.folder_sort, None);
}
