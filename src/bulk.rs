//! The bulk name editor: one name per line, for renaming the marked entries or creating several entries at once. The
//! editor keeps its lines and its review; a save plans what the lines ask for, and the plan is refused as a whole when a
//! line cannot be used. A name that is already taken is the service's check, made on a worker before the first write
//! (`services/bulk.rs`). Since v0.19.0.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::keys::Key;
use crate::line_edit::is_text;
use crate::lines::Lines;
use crate::overlay::Outcome;

/// What the editor's lines do: rename the entries they name, or create the entries they name. Since v0.19.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Rename,
    Create,
}

/// One rename a save plans: the entry, and its new name in the same folder. Since v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    pub to: String,
}

/// One entry a create plans: its name in the folder, and whether it is a folder, which a trailing `/` makes. Since
/// v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct New {
    pub name: String,
    pub dir: bool,
}

/// A bulk editor on the page. A rename's lines start as the entries' names, in the order `paths` lists them; a create's
/// lines start empty. `review` holds the renames a save planned, until Enter confirms them or Esc goes back. Since v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    pub purpose: Purpose,
    /// The folder a create writes into.
    pub folder: PathBuf,
    /// The entries a rename changes, one per line in order.
    pub paths: Vec<PathBuf>,
    pub lines: Lines,
    pub review: Option<Vec<Change>>,
    /// The reason the last save was refused, or the note it made, under the lines. Since v0.19.0.
    pub notice: Option<String>,
}

impl Editor {
    /// An editor for `purpose`, with its lines given. Since v0.19.0.
    pub fn new(purpose: Purpose, folder: PathBuf, paths: Vec<PathBuf>, lines: Vec<String>) -> Self {
        Self { purpose, folder, paths, lines: Lines::new(lines), review: None, notice: None }
    }

    /// A key while the editor is open. Ctrl+s asks to save and Esc closes it; in the review, Enter confirms the renames
    /// and Esc goes back to the lines. The lines take the typed text and the caret keys. Since v0.19.0.
    pub fn key(&mut self, key: Key<'_>) -> Outcome {
        if self.review.is_some() {
            return match key.name {
                "return" => Outcome::Confirm,
                "escape" => {
                    self.review = None;
                    Outcome::Stay
                }
                _ => Outcome::Stay,
            };
        }
        if key.ctrl && key.name == "s" {
            return Outcome::Save;
        }
        if key.name == "escape" {
            return Outcome::Close;
        }
        if key.name != "return" && !key.ctrl && !key.alt && !is_text(key.text) && !is_caret(key.name) {
            return Outcome::Stay;
        }
        self.notice = None;
        match key.name {
            "return" => self.lines.newline(),
            "backspace" => self.lines.backspace(),
            "delete" => self.lines.delete(),
            "left" => self.lines.left(),
            "right" => self.lines.right(),
            "up" => self.lines.up(),
            "down" => self.lines.down(),
            "home" => self.lines.home(),
            "end" => self.lines.end(),
            _ if !key.ctrl && !key.alt => self.lines.insert(key.text),
            _ => {}
        }
        Outcome::Stay
    }
}

/// The caret and edit keys the lines take.
fn is_caret(name: &str) -> bool {
    matches!(name, "backspace" | "delete" | "left" | "right" | "up" | "down" | "home" | "end")
}

/// The plan of a rename save: one change for each line that differs from its entry's name, or the reason the whole
/// batch is refused. A refusal names the line: a line count that differs from the entries, an empty line, a name that
/// is not one name, or two lines that name one entry folder alike. Entries in different folders may share a name.
/// Since v0.19.0.
pub fn rename_plan(paths: &[PathBuf], lines: &[String]) -> Result<Vec<Change>, String> {
    if lines.len() != paths.len() {
        return Err(format!("The editor has {} lines for {} names, so nothing is renamed.", lines.len(), paths.len()));
    }
    let mut named: HashMap<(&Path, &str), usize> = HashMap::new();
    let mut changes = Vec::new();
    for (index, (path, line)) in paths.iter().zip(lines).enumerate() {
        let number = index + 1;
        if let Some(problem) = name_problem(line) {
            return Err(format!("Line {number} {problem}"));
        }
        let folder = path.parent().unwrap_or(Path::new(""));
        if let Some(first) = named.insert((folder, line.as_str()), number) {
            return Err(format!("Lines {first} and {number} both name \"{line}\", so nothing is renamed."));
        }
        if path.file_name().is_none_or(|name| name != line.as_str()) {
            changes.push(Change { path: path.clone(), to: line.clone() });
        }
    }
    Ok(changes)
}

/// Where each entry of `changes` is once the whole batch is made: under its new name, in a folder that the batch may have
/// renamed too.
pub fn paths_after(changes: &[Change]) -> Vec<PathBuf> {
    let named: HashMap<&Path, &str> =
        changes.iter().map(|change| (change.path.as_path(), change.to.as_str())).collect();
    let after = |path: &Path| {
        let (mut before, mut after) = (PathBuf::new(), PathBuf::new());
        for part in path.components() {
            before.push(part);
            match named.get(before.as_path()) {
                Some(name) => after.push(name),
                None => after.push(part),
            }
        }
        after
    };
    changes.iter().map(|change| after(&change.path)).collect()
}

/// The plan of a create save: one entry for each line that names one, or the reason the whole batch is refused. A blank
/// line is skipped; a trailing `/` makes a folder. Two lines that name one entry are refused. Since v0.19.0.
pub fn create_plan(lines: &[String]) -> Result<Vec<New>, String> {
    let mut named: HashMap<&str, usize> = HashMap::new();
    let mut items = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() {
            continue;
        }
        let (name, dir) = match line.strip_suffix('/') {
            Some(name) => (name, true),
            None => (line.as_str(), false),
        };
        if let Some(problem) = name_problem(name) {
            return Err(format!("Line {number} {problem}"));
        }
        if let Some(first) = named.insert(name, number) {
            return Err(format!("Lines {first} and {number} both name \"{name}\", so nothing is created."));
        }
        items.push(New { name: name.to_string(), dir });
    }
    Ok(items)
}

/// Why a line is not one name, or `None` when it is. A name is not empty, `.` or `..`, and has no `/` or NUL, as the
/// write layer checks it. Since v0.19.0.
fn name_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        Some("is empty, so nothing is changed.".into())
    } else if name == "." || name == ".." {
        Some(format!("\"{name}\" is not a name."))
    } else if name.contains('/') {
        Some(format!("\"{name}\" has a `/`; a name stays in its folder."))
    } else if name.contains('\0') {
        Some("has a NUL character.".into())
    } else {
        None
    }
}

#[cfg(test)]
#[path = "bulk_tests.rs"]
mod tests;
