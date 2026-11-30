//! The tree of folders and their children. Every rule here is pure: a folder's
//! listing arrives as values, so a test builds the tree without a disk.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{Entry, Kind};
use crate::find::text::Snippet;

struct Node {
    entry: Entry,
    parent: Option<PathBuf>,
    expanded: bool,
    /// `None` until the folder is listed; a listed folder keeps its children when collapsed.
    children: Option<Vec<PathBuf>>,
    /// The node's index in `Tree::visible`, or `None` while it has no row. `Tree::rebuild` keeps it in step.
    row: Option<usize>,
}

/// One visible row. `folder` is true for a directory and for any entry that has been listed.
/// `hit` is a text hit's line and snippet, which only the finder's rows carry; `matched` is a fuzzy name match's
/// character positions in the path (empty for the tree and for a substring match).
pub struct Row<'a> {
    pub entry: &'a Entry,
    pub depth: usize,
    pub folder: bool,
    pub expanded: bool,
    pub hit: Option<(usize, &'a Snippet)>,
    pub matched: &'a [usize],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Expand {
    /// Expanded; the children were already listed.
    Ready,
    /// The folder must be listed first; call [`Tree::listed`] with its entries.
    NeedsListing,
    /// The path is not in the tree.
    Missing,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reveal {
    /// List this folder, then call [`Tree::reveal`] again.
    Need(PathBuf),
    /// Every folder above the path is expanded, so the path has a row (if it exists).
    Done,
    /// The path is not under the root; the caller re-roots the tree at its parent.
    Outside,
}

pub struct Tree {
    root: PathBuf,
    nodes: HashMap<PathBuf, Node>,
    /// Whether dotfiles and the folders named with a dot show. Hidden, they and their children have no
    /// rows; the listing keeps them, so showing them again needs no read.
    dotfiles: bool,
    /// The visible rows in order, with each one's depth. Only the changes that can move a row rebuild it
    /// (`Tree::rebuild`), so a key or a paint reads it without walking the tree.
    visible: Vec<(PathBuf, usize)>,
    /// The expanded folders, root included, in path order, which the watches follow. `Tree::rebuild` keeps it, so a
    /// paint reads it without walking every node. Since v0.20.0.
    expanded: Vec<PathBuf>,
}

/// A dotfile or a dot folder: a name that starts with `.`.
pub fn is_dotfile(name: &str) -> bool {
    name.starts_with('.')
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        let name = root.file_name().map_or_else(|| root.display().to_string(), |n| n.to_string_lossy().into_owned());
        let entry = Entry { name, path: root.clone(), kind: Kind::Directory };
        let node = Node { entry, parent: None, expanded: false, children: None, row: None };
        Self {
            nodes: HashMap::from([(root.clone(), node)]),
            root,
            dotfiles: true,
            visible: Vec::new(),
            expanded: Vec::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Expands a folder whose children are listed, or says that it must be listed first.
    pub fn expand(&mut self, path: &Path) -> Expand {
        let result = match self.nodes.get_mut(path) {
            None => Expand::Missing,
            Some(node) if node.children.is_none() => Expand::NeedsListing,
            Some(node) => {
                node.expanded = true;
                Expand::Ready
            }
        };
        if result == Expand::Ready {
            self.rebuild();
        }
        result
    }

    /// Stores a folder's sorted listing and expands it; loading and expanding both end here. A folder that is
    /// listed again (a write in it, `app/write.rs`) keeps the children that stay, with their expansion.
    pub fn listed(&mut self, path: &Path, entries: Vec<Entry>) -> bool {
        if !self.nodes.contains_key(path) {
            return false;
        }
        self.replace_children(path, entries);
        if let Some(node) = self.nodes.get_mut(path) {
            node.expanded = true;
        }
        self.rebuild();
        true
    }

    /// A fresh listing of an expanded folder: a child that stays keeps its expansion and
    /// its own children, a child that is gone is forgotten, and a new one starts collapsed. Returns whether the rows
    /// changed; a folder that is not expanded and listed is left alone.
    pub fn refreshed(&mut self, path: &Path, entries: Vec<Entry>) -> bool {
        let Some(node) = self.nodes.get(path) else { return false };
        if !node.expanded || node.children.is_none() {
            return false;
        }
        let before = self.child_kinds(path);
        self.replace_children(path, entries);
        let changed = before != self.child_kinds(path);
        if changed {
            self.rebuild();
        }
        changed
    }

    /// The children of `path` with their kinds, in listing order.
    fn child_kinds(&self, path: &Path) -> Vec<(PathBuf, Kind)> {
        let children = self.nodes.get(path).and_then(|node| node.children.as_ref());
        children.into_iter().flatten().map(|child| (child.clone(), self.nodes[child].entry.kind)).collect()
    }

    /// Replaces the children of `path` with `entries`, as [`Tree::refreshed`] describes.
    fn replace_children(&mut self, path: &Path, entries: Vec<Entry>) {
        let old = self.nodes.get_mut(path).and_then(|node| node.children.take()).unwrap_or_default();
        let mut previous: HashMap<PathBuf, Node> =
            old.iter().filter_map(|child| self.nodes.remove(child).map(|node| (child.clone(), node))).collect();
        let mut children = Vec::with_capacity(entries.len());
        for entry in entries {
            let child = entry.path.clone();
            let node = match previous.remove(&child) {
                Some(existing) if existing.entry.kind == entry.kind => Node { entry, ..existing },
                Some(existing) => {
                    self.forget_children(&existing);
                    Node { entry, parent: Some(path.to_path_buf()), expanded: false, children: None, row: None }
                }
                None => Node { entry, parent: Some(path.to_path_buf()), expanded: false, children: None, row: None },
            };
            self.nodes.insert(child.clone(), node);
            children.push(child);
        }
        for gone in previous.values() {
            self.forget_children(gone);
        }
        if let Some(node) = self.nodes.get_mut(path) {
            node.children = Some(children);
        }
    }

    /// The folders that are expanded, root included. Since v0.20.0 it reads the list `rebuild` keeps, so the watches
    /// that sync at each paint do not walk the tree.
    pub fn expanded(&self) -> Vec<PathBuf> {
        self.expanded.clone()
    }

    pub fn collapse(&mut self, path: &Path) {
        if let Some(node) = self.nodes.get_mut(path) {
            node.expanded = false;
        }
        self.rebuild();
    }

    /// Whether the folder's children are in the tree (a folder that was never expanded is not listed).
    pub fn is_listed(&self, path: &Path) -> bool {
        self.nodes.get(path).is_some_and(|node| node.children.is_some())
    }

    pub fn is_expanded(&self, path: &Path) -> bool {
        self.nodes.get(path).is_some_and(|node| node.expanded)
    }

    /// The entry at `path`, if it is in the tree.
    pub fn entry(&self, path: &Path) -> Option<&Entry> {
        self.nodes.get(path).map(|node| &node.entry)
    }

    pub fn dotfiles(&self) -> bool {
        self.dotfiles
    }

    pub fn set_dotfiles(&mut self, shown: bool) {
        self.dotfiles = shown;
        self.rebuild();
    }

    /// The number of visible rows. Since v0.20.0.
    pub fn row_count(&self) -> usize {
        self.visible.len()
    }

    /// The visible row at `index`, depth first. Since v0.20.0.
    pub fn row(&self, index: usize) -> Option<Row<'_>> {
        let (path, depth) = self.visible.get(index)?;
        let node = self.nodes.get(path)?;
        Some(Row {
            entry: &node.entry,
            depth: *depth,
            folder: node.entry.kind == Kind::Directory || node.children.is_some(),
            expanded: node.expanded,
            hit: None,
            matched: &[],
        })
    }

    /// The index of the visible row of `path`, or `None` when it has no row. Since v0.20.0.
    pub fn index_of(&self, path: &Path) -> Option<usize> {
        self.nodes.get(path)?.row
    }

    /// Every visible row, depth first, for a caller that walks them all; a key or a paint reads one row at a time
    /// through `row`. The root is not a row: its children are the top level, at depth 0.
    pub fn rows(&self) -> Vec<Row<'_>> {
        (0..self.row_count()).filter_map(|index| self.row(index)).collect()
    }

    /// Whether a child has a row: a dotfile does only while dotfiles show.
    fn shows(&self, path: &Path) -> bool {
        self.dotfiles || !self.nodes.get(path).is_some_and(|node| is_dotfile(&node.entry.name))
    }

    /// Recomputes the visible rows from the tree. Called by each change that can move a row (a listing, an expansion,
    /// a collapse, the dotfiles choice), so reads never walk the tree.
    fn rebuild(&mut self) {
        self.expanded.clear();
        for (path, node) in self.nodes.iter_mut() {
            node.row = None;
            if node.expanded && node.children.is_some() {
                self.expanded.push(path.clone());
            }
        }
        self.expanded.sort();
        self.visible.clear();
        self.place_children(&self.root.clone(), 0);
    }

    /// Places the visible children of `path` at `depth`.
    fn place_children(&mut self, path: &Path, depth: usize) {
        let count = self.nodes.get(path).and_then(|node| node.children.as_ref()).map_or(0, Vec::len);
        for at in 0..count {
            let Some(child) = self.nodes.get(path).and_then(|node| node.children.as_ref()?.get(at).cloned()) else {
                return;
            };
            if self.shows(&child) {
                self.place(&child, depth);
            }
        }
    }

    /// Places `path` as the next visible row, then its visible children when it is expanded.
    fn place(&mut self, path: &Path, depth: usize) {
        let Some(node) = self.nodes.get_mut(path) else { return };
        node.row = Some(self.visible.len());
        let expanded = node.expanded;
        self.visible.push((path.to_path_buf(), depth));
        if expanded {
            self.place_children(path, depth + 1);
        }
    }

    /// The folder above `path` when that folder has a row: `None` for a top-level row, whose parent is the root.
    pub fn parent_row(&self, path: &Path) -> Option<PathBuf> {
        self.nodes.get(path)?.parent.clone().filter(|parent| *parent != self.root)
    }

    /// The folders above `path` in the tree, nearest first, up to the root.
    pub fn ancestors(&self, path: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut at = self.nodes.get(path).and_then(|node| node.parent.clone());
        while let Some(parent) = at {
            at = self.nodes.get(&parent).and_then(|node| node.parent.clone());
            out.push(parent);
        }
        out
    }

    /// One step toward showing `path`: the first folder above it that is not listed yet, or `Done` once every
    /// folder above it is expanded. The file's own parent is expanded too, so the file has a row to select.
    pub fn reveal(&mut self, path: &Path) -> Reveal {
        let result = self.expand_above(path);
        self.rebuild();
        result
    }

    /// The expansion `reveal` makes, without the rebuild: the folders above `path` that are listed are expanded.
    fn expand_above(&mut self, path: &Path) -> Reveal {
        let Ok(rest) = path.strip_prefix(&self.root) else { return Reveal::Outside };
        let parts: Vec<&OsStr> = rest.iter().collect();
        let mut folder = self.root.clone();
        for (index, part) in parts.iter().enumerate() {
            let Some(node) = self.nodes.get_mut(&folder) else { return Reveal::Done };
            if node.children.is_none() {
                return Reveal::Need(folder);
            }
            node.expanded = true;
            if index + 1 == parts.len() {
                break;
            }
            folder.push(part);
        }
        Reveal::Done
    }

    /// Drops a node that left the listing, with the nodes below it.
    fn forget_children(&mut self, node: &Node) {
        node.children.iter().flatten().for_each(|child| self.forget(child));
    }

    fn forget(&mut self, path: &Path) {
        if let Some(node) = self.nodes.remove(path) {
            node.children.iter().flatten().for_each(|child| self.forget(child));
        }
    }
}
