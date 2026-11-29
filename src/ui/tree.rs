//! The file tree's rows and scrollbar.
//! The row text comes from `row_segments` and the thumb from `thumb`; both are pure, so tests run without a terminal.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use fmc::diff::Marks;
use fmc::explorer::{Browser, Entry, Kind, Row, relative};
use fmc::find::text::Snippet;
use fmc::layout::{Tier, tier};
use fmc::settings::Icons;
use fmc::text::display_label;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::scrollbar;
use super::styled::{Seg, color, content};

/// The screen row the list starts on, in every tier: the panel's top border and the two header rows.
pub const LIST_TOP: u16 = 3;

/// One row's text: the selection bar, depth guides, folder marker, icon, and name. A cut row is
/// muted until its paste or Esc, even when it is selected, so the cut stays visible. A marked row
/// takes a `✓` in the bar's cell; its background still shows the selection.
// The flags are independent booleans: a struct would only rename them at every call.
#[allow(clippy::too_many_arguments)]
pub fn row_segments(
    row: &Row<'_>,
    selected: bool,
    ignored: bool,
    name_first: bool,
    cut: bool,
    marked: bool,
    icons: Icons,
    p: &Palette,
) -> Vec<Seg> {
    if let Some((line, snippet)) = row.hit {
        return hit_segments(row.entry, line, snippet, selected, icons, p);
    }
    let folder = row.folder;
    let marker = match (folder, row.expanded) {
        (true, true) => "▾ ",
        (true, false) => "▸ ",
        _ => "  ",
    };
    let name_fg = if cut {
        p.muted
    } else if selected {
        p.accent
    } else if ignored {
        p.ignored
    } else {
        p.text
    };
    let glyph_fg = if cut {
        p.muted
    } else if selected {
        p.accent
    } else if ignored {
        p.ignored
    } else {
        icon_color(folder, row.entry.kind == Kind::Link, &extension(row.entry), p)
    };
    let bar = match (marked, selected) {
        (true, _) => Seg::new("✓", p.accent_soft),
        (false, true) => Seg::new("▎", p.accent),
        (false, false) => Seg::new(" ", p.accent),
    };
    let mut segments = vec![bar];
    if row.depth > 0 {
        segments.push(Seg::new("│ ".repeat(row.depth), p.ignored));
    }
    segments.push(Seg::new(marker, if selected { p.accent } else { p.dim }));
    // The plain set draws no glyph: the folder marker above is the row's whole icon, and it takes the same two columns.
    if icons == Icons::Nerd {
        segments.push(Seg::new(
            format!("{} ", icon(folder, row.expanded, row.entry.kind == Kind::Link, &extension(row.entry))),
            glyph_fg,
        ));
    }
    // A finder row names the file first and its folder after it, dimmed, so a cut row keeps the name.
    let (parent, label) = match row.entry.name.rsplit_once('/') {
        Some((parent, label)) if name_first => (Some(parent), label),
        _ => (None, row.entry.name.as_str()),
    };
    // The label is the path's last part, so its first character is the path's count less the label's.
    let label_at = row.entry.name.chars().count() - label.chars().count();
    let slash = if folder { "/" } else { "" };
    for seg in marked_text("", label, slash, label_at, row.matched, name_fg, p) {
        segments.push(if selected { seg.bold() } else { seg });
    }
    if let Some(parent) = parent {
        segments.extend(marked_text("  ", parent, "/", 0, row.matched, p.dim, p));
    }
    segments
}

/// A name's text as segments. The characters of `text` that a fuzzy match landed on (`matched`, positions in the whole
/// path, from `first`) take the match colour in bold; the rest, and the `lead` and `tail` around them, take `fg`. An
/// unmatched name is one segment, as it was before matches were drawn.
fn marked_text(lead: &str, text: &str, tail: &str, first: usize, matched: &[usize], fg: Hex, p: &Palette) -> Vec<Seg> {
    let characters = lead
        .chars()
        .map(|c| (c, false))
        .chain(text.chars().enumerate().map(|(at, c)| (c, matched.binary_search(&(first + at)).is_ok())))
        .chain(tail.chars().map(|c| (c, false)));
    let mut segments = Vec::new();
    let mut run = String::new();
    let mut run_marked = false;
    for (character, marked) in characters {
        if marked != run_marked && !run.is_empty() {
            segments.push(run_seg(&run, run_marked, fg, p));
            run.clear();
        }
        run_marked = marked;
        run.push(character);
    }
    if !run.is_empty() {
        segments.push(run_seg(&run, run_marked, fg, p));
    }
    segments
}

fn run_seg(text: &str, marked: bool, fg: Hex, p: &Palette) -> Seg {
    if marked { Seg::new(display_label(text), p.accent_soft).bold() } else { Seg::new(display_label(text), fg) }
}

/// A text hit's row: the file's name and line, the snippet with the match in accent, and the folder dimmed at the end.
fn hit_segments(entry: &Entry, line: usize, snippet: &Snippet, selected: bool, icons: Icons, p: &Palette) -> Vec<Seg> {
    let (folder, name) = match entry.name.rsplit_once('/') {
        Some((folder, name)) => (Some(folder), name),
        None => (None, entry.name.as_str()),
    };
    let name_fg = if selected { p.accent } else { p.text };
    let glyph = if icons == Icons::Nerd {
        format!("{} ", icon(false, false, entry.kind == Kind::Link, &extension(entry)))
    } else {
        String::new()
    };
    let name = Seg::new(format!("{glyph}{}", display_label(name)), name_fg);
    let mut segments =
        vec![Seg::new(if selected { "▎" } else { " " }, p.accent), if selected { name.bold() } else { name }];
    segments.push(Seg::new(format!(":{line}  "), p.dim));
    segments.push(Seg::new(display_label(&snippet.before), p.muted));
    segments.push(Seg::new(display_label(&snippet.matched), p.accent_soft).bold());
    segments.push(Seg::new(display_label(&snippet.after), p.muted));
    if let Some(folder) = folder {
        segments.push(Seg::new(format!("  {}/", display_label(folder)), p.dim));
    }
    segments
}

/// The Nerd Font glyph of an entry: a folder's open or closed icon, a link's, or one by the file's extension. The folder
/// table draws the same glyphs for its rows. Since v0.18.0.
pub fn icon(folder: bool, expanded: bool, link: bool, extension: &str) -> &'static str {
    if folder {
        return if expanded { "\u{f07c}" } else { "\u{f07b}" };
    }
    if link {
        return "\u{f0c1}";
    }
    match extension {
        "js" | "mjs" | "cjs" => "\u{e74e}",
        "ts" | "mts" | "cts" => "\u{e628}",
        "jsx" | "tsx" => "\u{e7ba}",
        "json" => "\u{e60b}",
        "md" | "mdx" => "\u{f48a}",
        "py" => "\u{e73c}",
        "go" => "\u{e627}",
        "rs" => "\u{e7a8}",
        "zig" => "\u{e6a9}",
        "html" => "\u{e736}",
        "css" => "\u{e749}",
        "sh" => "\u{f489}",
        "yaml" | "yml" | "toml" => "\u{f013}",
        _ => "\u{f016}",
    }
}

/// The icon's color: a folder's, a link's, or one by the file's extension. Since v0.18.0.
pub fn icon_color(folder: bool, link: bool, extension: &str, p: &Palette) -> Hex {
    if folder {
        return p.folder;
    }
    if link {
        return p.accent_soft;
    }
    match extension {
        "ts" | "mts" | "cts" | "tsx" | "jsx" | "go" | "css" => p.syntax.function,
        "js" | "mjs" | "cjs" | "json" | "yaml" | "yml" | "toml" | "zig" => p.syntax.constant,
        "md" | "mdx" => p.accent_soft,
        "py" | "sh" => p.syntax.string,
        "rs" | "html" => p.syntax.keyword,
        _ => p.muted,
    }
}

/// The lowercase extension without its dot; a dot-file such as `.gitignore` has none.
fn extension(entry: &Entry) -> String {
    entry.path.extension().map_or_else(String::new, |ext| ext.to_string_lossy().to_lowercase())
}

/// The scrollbar thumb for each of `height` rows, in half-block glyphs. Nothing is drawn when the list fits.
pub fn thumb(total: usize, viewport: usize, top: usize, height: usize) -> Vec<Option<&'static str>> {
    if height == 0 || total <= viewport {
        return vec![None; height];
    }
    let track = height * 2;
    let range = (total - viewport) as f64;
    let ratio = (top as f64 / range).clamp(0.0, 1.0);
    let size = (((viewport as f64 / total as f64) * track as f64).round() as usize).min(track).max(2.min(track));
    let start = (ratio * (track - size) as f64).round() as usize;
    let end = start + size;
    (0..height)
        .map(|row| {
            let (upper, lower) = (start <= row * 2 && end > row * 2, start <= row * 2 + 1 && end > row * 2 + 1);
            match (upper, lower) {
                (true, true) => Some("▐"),
                (true, false) => Some("▝"),
                (false, true) => Some("▗"),
                (false, false) => None,
            }
        })
        .collect()
}

/// The list line under screen row `y`, if the list starts at `top` and is `height` lines tall.
pub fn line_at(y: u16, top: u16, height: usize) -> Option<usize> {
    let line = usize::from(y.checked_sub(top)?);
    (line < height).then_some(line)
}

/// One list line as the view paints it: its text, whether it is selected, its mark, and its thumb glyph.
struct Line {
    segments: Vec<Seg>,
    selected: bool,
    mark: Option<(&'static str, Hex)>,
    thumb: Option<&'static str>,
}

/// A row's widgets: the name and the mark at the right. The row's background stops before the thumb column.
struct RowView {
    root: View,
    name: Text,
    mark: Text,
}

impl RowView {
    fn new(app: &App, rows: &View) -> Self {
        let root = View::new(app).height(1).width(Length::percent(100.0)).row().shrink(0.0);
        let name =
            Text::new(app, "").height(1).grow(1.0).shrink(1.0).min_width(0).wrap(WrapMode::None).selectable(false);
        let mark = Text::new(app, "").height(1).shrink(0.0).margin_edge(Edge::Left, 1).wrap(WrapMode::None);
        root.add(&name).add(&mark);
        rows.add(&root);
        Self { root, name, mark }
    }
}

/// The file tree's list: rows from the browser's scroll position, and the scrollbar column beside them.
pub struct TreeView {
    /// The list area; the app sizes it, and its top row sets `LIST_TOP`.
    pub root: View,
    rows: View,
    bar: View,
    track: Slider,
    views: Vec<RowView>,
    thumbs: Vec<Text>,
    /// The glyph set the rows draw (`icons` in `settings.json`), set by the app before each paint. Since v0.14.0.
    icons: Cell<Icons>,
    /// The visible line under the pointer, which shades its row unless it is selected. Since v0.19.1.
    hover: Cell<Option<usize>>,
}

impl TreeView {
    pub fn new(app: &App) -> Self {
        let root = View::new(app).width(Length::percent(100.0)).grow(1.0).min_height(0).column();
        let body = View::new(app).width(Length::percent(100.0)).grow(1.0).min_height(0).row();
        let rows = View::new(app).grow(1.0).min_width(0).column();
        let bar = View::new(app).width(1).shrink(0.0).column();
        let track = scrollbar::track(app);
        bar.add(&track);
        body.add(&rows).add(&bar);
        root.add(&body);
        Self {
            root,
            rows,
            bar,
            track,
            views: Vec::new(),
            thumbs: Vec::new(),
            icons: Cell::new(Icons::Nerd),
            hover: Cell::new(None),
        }
    }

    /// Sets the glyph set the next paint draws. Since v0.14.0.
    pub fn set_icons(&self, icons: Icons) {
        self.icons.set(icons);
    }

    /// Sets the visible line the pointer rests on, which the next paint shades. Since v0.19.1.
    pub fn set_hover(&self, line: Option<usize>) {
        self.hover.set(line);
    }

    /// The drag over the list's bar, for the app to wire its moves.
    pub fn track(&self) -> Slider {
        self.track.clone()
    }

    /// Paints the visible rows; `cut` holds the rows on the clipboard to move, which are muted. Before the root is listed the
    /// list is empty (no flash of a collapsed root).
    pub fn paint(
        &mut self,
        app: &App,
        browser: &Browser,
        marks: &Marks,
        p: &Palette,
        root: &Path,
        cut: Option<&[PathBuf]>,
    ) {
        // The finder's rows come from a flat search and need no listed root; the tree draws nothing until it lists.
        let lines = if browser.is_flat() || browser.tree.is_listed(root) {
            self.lines(browser, marks, p, root, tier(app.size().0) != Tier::Wide, cut)
        } else {
            Vec::new()
        };
        // The thumb column exists only while the list scrolls; a hidden widget takes no space.
        self.bar.visible(browser.row_count() > browser.height());
        scrollbar::sync(&self.track, browser.row_count(), browser.height(), browser.top());
        while self.views.len() < lines.len() {
            self.views.push(RowView::new(app, &self.rows));
            let thumb = Text::new(app, "").height(1).width(1).wrap(WrapMode::None).selectable(false);
            self.bar.add(&thumb);
            self.thumbs.push(thumb);
        }
        let hovered = self.hover.get();
        for (index, ((view, thumb), line)) in self.views.iter().zip(&self.thumbs).zip(&lines).enumerate() {
            view.root.visible(true);
            thumb.visible(true);
            view.name.set_text(content(&line.segments, p.text));
            let (letter, color_hex) = line.mark.unwrap_or(("", p.text));
            view.mark.set_text(content(&[Seg::new(letter, color_hex).bold()], p.text));
            // The selected row keeps its surface; a row under the pointer takes the hover surface.
            let surface = if line.selected {
                color(p.row_active_bg)
            } else if hovered == Some(index) {
                color(p.hover_bg)
            } else {
                Color::TRANSPARENT
            };
            view.root.bg(surface);
            thumb.set_text(match line.thumb {
                Some(glyph) => content(&[Seg::new(glyph, p.muted)], p.text),
                None => content(&[], p.text),
            });
        }
        for (view, thumb) in self.views.iter().zip(&self.thumbs).skip(lines.len()) {
            // A cell left from a taller frame must leave the column: a visible empty cell still takes a row, and the
            // column then squeezes its cells, so the thumb stops short of the bottom after the terminal shrinks.
            view.root.visible(false);
            thumb.visible(false);
        }
    }

    fn lines(
        &self,
        browser: &Browser,
        marks: &Marks,
        p: &Palette,
        root: &Path,
        narrow: bool,
        cut: Option<&[PathBuf]>,
    ) -> Vec<Line> {
        let visible = browser.visible_rows();
        let thumbs = thumb(browser.row_count(), browser.height(), browser.top(), visible.len());
        // The selection is a row, not a path: a file with several text hits has a row for each (Browser `flat_at`).
        let selected_row = browser.selected_index();
        visible
            .iter()
            .zip(thumbs)
            .enumerate()
            .map(|(line, (row, thumb))| {
                let selected = browser.top() + line == selected_row;
                let key = relative(root, &row.entry.path);
                Line {
                    segments: row_segments(
                        row,
                        selected,
                        marks.is_ignored(&key),
                        browser.is_flat() && narrow,
                        cut.is_some_and(|paths| paths.contains(&row.entry.path)),
                        // The finder's rows take no marks: the set is the tree's.
                        !browser.is_flat() && browser.is_marked(&row.entry.path),
                        self.icons.get(),
                        p,
                    ),
                    selected,
                    mark: marks.mark(&key, p).map(|mark| (mark.letter, mark.color)),
                    thumb,
                }
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
