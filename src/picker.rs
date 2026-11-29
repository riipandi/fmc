//! The folder picker: a list of folders under the browsed root that a query narrows by name, for `'` (the bookmarks) and
//! `Z` (the frequent folders). Typed text narrows the list, and every word of the query must appear in a folder's label,
//! ignoring case; Up and Down move the selection, Enter chooses the selected folder, and Esc closes the picker. Since
//! v0.19.0.

use std::path::PathBuf;

use crate::keys::Key;
use crate::line_edit::{Line, edit_of, is_text};
use crate::overlay::Outcome;

/// One folder a picker lists: its label (its path under the root) and the folder itself. Since v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub label: String,
    pub path: PathBuf,
}

/// A picker on the page: its title, its folders in the order they are listed, the query, and the selection, an index
/// into the folders the query keeps. Since v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picker {
    pub title: String,
    pub items: Vec<Item>,
    pub query: Line,
    pub selected: usize,
}

impl Picker {
    pub fn new(title: &str, items: Vec<Item>) -> Self {
        Self { title: title.into(), items, query: Line::default(), selected: 0 }
    }

    /// The indices of the folders the query keeps, in the order they are listed. Since v0.19.0.
    pub fn matches(&self) -> Vec<usize> {
        let query = self.query.text().to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                let label = item.label.to_lowercase();
                words.iter().all(|word| label.contains(word))
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// The folder the selection is on, or `None` when the query keeps none. Since v0.19.0.
    pub fn chosen(&self) -> Option<&Item> {
        self.matches().get(self.selected).map(|&index| &self.items[index])
    }

    /// A key while the picker is open. Typed text edits the query and puts the selection on its first match. Since
    /// v0.19.0.
    pub fn key(&mut self, key: Key<'_>) -> Outcome {
        match key.name {
            "escape" => return Outcome::Close,
            "return" => return if self.chosen().is_some() { Outcome::Choose } else { Outcome::Stay },
            "up" => self.selected = self.selected.saturating_sub(1),
            "down" => {
                let last = self.matches().len().saturating_sub(1);
                self.selected = (self.selected + 1).min(last);
            }
            "left" => self.query.left(),
            "right" => self.query.right(),
            _ => {
                if let Some(edit) = edit_of(key) {
                    self.query.edit(edit);
                } else if is_text(key.text) && !key.ctrl && !key.alt {
                    self.query.insert(key.text);
                } else {
                    return Outcome::Stay;
                }
                self.selected = 0;
            }
        }
        Outcome::Stay
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
