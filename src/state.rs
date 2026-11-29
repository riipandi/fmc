//! The UI state fmc remembers across runs, per browsed folder: the sidebar width, the reader's wrap, the changes view's
//! options, the dotfiles, and the finder's matching. The binary reads and writes `meta/state.json`; this module takes its
//! text and returns its text, as `settings.rs` does. A value the file cannot use reads as unset, with no notice, so the
//! next save replaces it.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::explorer::folder::Sort;
use crate::find::Matching;

/// The remembered values. `None` is a value the file does not set: the app starts from its own default for it, and the
/// finder's matching starts from `settings.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub sidebar_width: Option<i64>,
    pub wrap: Option<bool>,
    pub diff_split: Option<bool>,
    pub diff_wide: Option<bool>,
    pub diff_all_files: Option<bool>,
    pub dotfiles: Option<bool>,
    pub find_mode: Option<Matching>,
    /// The folder table's order, which the table starts from in every folder of the root. Since v0.18.0.
    pub folder_sort: Option<Sort>,
}

/// The keys `parse` reads and `json` writes, under each root.
pub const KEYS: [&str; 8] =
    ["sidebar_width", "wrap", "diff_split", "diff_wide", "diff_all_files", "dotfiles", "find_mode", "folder_sort"];

/// The most roots the file keeps. A save drops the least recently used ones past this count. Since v0.14.0.
pub const MAX_ROOTS: usize = 50;

/// A browsed folder's entry: when it was last used (Unix seconds) and the values remembered for it. Since v0.14.0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Root {
    pub used: u64,
    pub state: State,
}

/// The entries of the file, keyed by the canonical path of the root. Since v0.14.0.
pub type Roots = BTreeMap<String, Root>;

impl State {
    /// This state with each key that `newer` sets replaced by `newer`'s value. Since v0.14.0.
    pub fn overlaid_by(self, newer: State) -> State {
        State {
            sidebar_width: newer.sidebar_width.or(self.sidebar_width),
            wrap: newer.wrap.or(self.wrap),
            diff_split: newer.diff_split.or(self.diff_split),
            diff_wide: newer.diff_wide.or(self.diff_wide),
            diff_all_files: newer.diff_all_files.or(self.diff_all_files),
            dotfiles: newer.dotfiles.or(self.dotfiles),
            find_mode: newer.find_mode.or(self.find_mode),
            folder_sort: newer.folder_sort.or(self.folder_sort),
        }
    }

    /// The keys whose value differs from `old`'s, with this state's value for each. The other keys are unset.
    /// Since v0.14.0.
    pub fn changed_from(self, old: State) -> State {
        State {
            sidebar_width: changed(self.sidebar_width, old.sidebar_width),
            wrap: changed(self.wrap, old.wrap),
            diff_split: changed(self.diff_split, old.diff_split),
            diff_wide: changed(self.diff_wide, old.diff_wide),
            diff_all_files: changed(self.diff_all_files, old.diff_all_files),
            dotfiles: changed(self.dotfiles, old.dotfiles),
            find_mode: changed(self.find_mode, old.find_mode),
            folder_sort: changed(self.folder_sort, old.folder_sort),
        }
    }
}

fn changed<T: PartialEq>(new: Option<T>, old: Option<T>) -> Option<T> {
    if new == old { None } else { new }
}

/// The state a browsed root starts from: its own entry, or, for a root the file has no entry for, the keys of the most
/// recently used entry. `find_mode` is not copied, so a new root keeps the `settings.json` value until the finder
/// is flipped. Since v0.14.0.
pub fn seed(roots: &Roots, root: &str) -> State {
    match roots.get(root) {
        Some(entry) => entry.state,
        None => roots
            .values()
            .max_by_key(|entry| entry.used)
            .map_or(State::default(), |recent| State { find_mode: None, ..recent.state }),
    }
}

/// Applies one writer's change to `roots`, the file as it is now. `changed` holds the keys this instance changed for
/// `root` since its last write, and `snapshot` the full values it holds. An entry the file lacks starts from `snapshot`,
/// without `find_mode`, so a new root keeps the values it started with, and `find_mode` is written only when it changed.
/// `used` becomes `now`, and the least recently used roots past `MAX_ROOTS` are dropped. Since v0.14.0.
pub fn merge(roots: &mut Roots, root: &str, changed: State, snapshot: State, now: u64) {
    let entry = roots
        .entry(root.to_owned())
        .or_insert_with(|| Root { used: now, state: State { find_mode: None, ..snapshot } });
    entry.state = entry.state.overlaid_by(changed);
    entry.used = now;
    if roots.len() <= MAX_ROOTS {
        return;
    }
    let mut by_use: Vec<(u64, String)> = roots.iter().map(|(key, entry)| (entry.used, key.clone())).collect();
    by_use.sort_unstable_by(|a, b| b.cmp(a));
    for (_, key) in &by_use[MAX_ROOTS..] {
        roots.remove(key);
    }
}

/// The roots the text holds. A text that is not a JSON object, or has no `roots` object (the flat file of earlier
/// versions), holds none. An entry that is not an object is dropped, and a missing or non-number `used` reads as 0.
pub fn parse(text: &str) -> Roots {
    let Ok(Value::Object(file)) = serde_json::from_str::<Value>(text) else { return Roots::new() };
    let Some(Value::Object(entries)) = file.get("roots") else { return Roots::new() };
    entries
        .iter()
        .filter_map(|(key, value)| {
            let Value::Object(entry) = value else { return None };
            let used = entry.get("used").and_then(Value::as_u64).unwrap_or(0);
            Some((key.clone(), Root { used, state: state_of(entry) }))
        })
        .collect()
}

/// The state an entry's object sets. A value of the wrong type or an unknown name sets nothing for its key, and unknown
/// keys are ignored.
fn state_of(object: &Map<String, Value>) -> State {
    State {
        sidebar_width: object.get("sidebar_width").and_then(Value::as_i64),
        wrap: flag(object, "wrap"),
        diff_split: flag(object, "diff_split"),
        diff_wide: flag(object, "diff_wide"),
        diff_all_files: flag(object, "diff_all_files"),
        dotfiles: flag(object, "dotfiles"),
        find_mode: object.get("find_mode").and_then(Value::as_str).and_then(Matching::named),
        folder_sort: object.get("folder_sort").and_then(Value::as_str).and_then(Sort::parse),
    }
}

fn flag(object: &Map<String, Value>, key: &str) -> Option<bool> {
    object.get(key).and_then(Value::as_bool)
}

/// The file's text for `roots`: `{ "roots": { <key>: { "used": n, <the set keys> } } }` in pretty JSON with a final
/// newline.
pub fn json(roots: &Roots) -> String {
    let entries: Map<String, Value> = roots
        .iter()
        .map(|(key, entry)| {
            let mut object = state_object(&entry.state);
            object.insert("used".into(), json!(entry.used));
            (key.clone(), Value::Object(object))
        })
        .collect();
    // INVARIANT: a map of strings, numbers, and booleans always serializes.
    let text =
        serde_json::to_string_pretty(&json!({ "roots": entries })).expect("a JSON object of plain values serializes");
    text + "\n"
}

/// The keys `state` sets, each under its name.
fn state_object(state: &State) -> Map<String, Value> {
    let mut object = Map::new();
    if let Some(width) = state.sidebar_width {
        object.insert("sidebar_width".into(), json!(width));
    }
    let flags = [
        ("wrap", state.wrap),
        ("diff_split", state.diff_split),
        ("diff_wide", state.diff_wide),
        ("diff_all_files", state.diff_all_files),
        ("dotfiles", state.dotfiles),
    ];
    for (key, value) in flags {
        if let Some(value) = value {
            object.insert(key.into(), json!(value));
        }
    }
    if let Some(sort) = state.folder_sort {
        object.insert("folder_sort".into(), json!(sort.text()));
    }
    if let Some(mode) = state.find_mode {
        object.insert("find_mode".into(), json!(mode.name()));
    }
    object
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
