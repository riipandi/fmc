//! The two-row footer: a band with the pill, the browsed root and its branch or a message,
//! and facts on the right; then a row of key hints that fit. In the compact tier the footer is one row, the bottom bar (`ui/bars.rs`).
//! `FooterState::render` is pure; `Footer` holds the widgets.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::path::Path;

use fmc::keys::{Action, Keymap};
use fmc::layout::{Page, Tier, tier};
use fmc::settings::Icons;
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;

use super::bars;
use super::find::PromptLine;
use super::hints::{
    DatabasePage, HINT_GAP, Hint, Mode, Pane, Prompt, Shown, bound, fit_hints, hint_segments, hints_for, phone_rank,
    pill_label, prompt_hints, prompt_label, row_text,
};
use super::styled::{Measure, Seg, content, fit_end, fit_start, width};

const MIN_LOCATION_COLUMNS: usize = 16;

/// What the reader shows, for the facts on the right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentInfo {
    Text {
        lines: usize,
        /// The file's size as the reader formats it (`4.2 KB`), shown before the line count. Since v0.18.0.
        size: String,
        language: String,
        truncated: bool,
        rendered: Option<bool>,
    },
    Image {
        width: u32,
        height: u32,
        format: String,
    },
    Binary {
        size: String,
    },
    /// The hex view: the file's size.
    Hex {
        size: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffInfo {
    pub files: usize,
    pub all_files: bool,
    pub truncated: bool,
    pub counts: Option<(usize, usize)>,
    pub hunks: Option<usize>,
    pub hunk_index: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub error: bool,
}

#[derive(Clone, Debug)]
pub struct FooterState {
    pub mode: Mode,
    pub pane: Pane,
    pub prompt: Option<Prompt>,
    pub message: Option<Message>,
    /// The browsed root, already shortened with `~` for the home folder (`tildify`).
    pub root: String,
    /// The root's branch, or the short hash of a detached `HEAD`; `None` outside a repository.
    pub branch: Option<String>,
    pub document: Option<DocumentInfo>,
    pub diff: Option<DiffInfo>,
    /// Scroll position per mode: browse, diff.
    pub positions: [Option<String>; 2],
    pub wrap: bool,
    pub pending: Option<u32>,
    /// The sidebar is hidden, which the hints name (`Shown::sidebar_hidden`).
    pub sidebar_hidden: bool,
    /// The folder table has focus, so the footer's keys are the table's. Since v0.18.0.
    pub table: bool,
    /// The page of the database the focused reader shows. Since v0.21.0.
    pub database: Option<DatabasePage>,
    /// A text selection exists: below 80 columns the hints lead with `Copy`, which does what `y` does.
    pub selection: bool,
    /// The page on screen, which names the compact bottom bar's segments (`ui/bars.rs`).
    pub page: Page,
    /// The open prompt's line (the finder, the in-file search, or the `:` command line): the footer's left side shows it,
    /// and the compact bottom bar shows it after `Cancel`.
    pub editing: Option<PromptLine>,
    /// How many tree rows are marked; zero hides the count.
    pub marked: usize,
    /// The sidebar icon at the start of the status bar: `Some(shown)` at the wide tier while the sidebar can hide, else
    /// `None`. Since v0.19.1.
    pub sidebar: Option<bool>,
    /// The glyph set the sidebar icon draws (`icons` in `settings.json`). Since v0.19.1.
    pub icons: Icons,
}

impl Default for FooterState {
    fn default() -> Self {
        Self {
            mode: Mode::Browse,
            pane: Pane::Files,
            prompt: None,
            message: None,
            root: String::new(),
            branch: None,
            document: None,
            diff: None,
            positions: [None, None],
            wrap: false,
            pending: None,
            sidebar_hidden: false,
            table: false,
            database: None,
            selection: false,
            page: Page::Files,
            editing: None,
            marked: 0,
            sidebar: None,
            icons: Icons::Nerd,
        }
    }
}

/// `~` for the home folder.
pub fn tildify(path: &str, home: Option<&Path>) -> String {
    let Some(home) = home.and_then(Path::to_str) else { return path.to_string() };
    match path.strip_prefix(home) {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("~{rest}"),
        _ => path.to_string(),
    }
}

/// The gap between the root and the branch on the footer's left side.
const BRANCH_GAP: &str = "  ";

/// The cells the sidebar icon takes at the start of the status bar: the icon and one space after it. Since v0.19.1.
pub const SIDEBAR_CELLS: usize = 2;

/// The sidebar icon: the layout glyph while the sidebar shows and its off variant while it is hidden. The Nerd Font
/// codicons are `layout-sidebar-left` (U+EBF3) and `layout-sidebar-left-off` (U+EC02); the plain set draws `◧` and `□`.
/// Since v0.19.1.
pub fn sidebar_glyph(shown: bool, icons: Icons) -> &'static str {
    match (icons, shown) {
        (Icons::Nerd, true) => "\u{ebf3}",
        (Icons::Nerd, false) => "\u{ec02}",
        (Icons::Plain, true) => "◧",
        (Icons::Plain, false) => "□",
    }
}

/// The root as the footer's narrowest form: its last name after `…/`. A root with no folder part, or one short enough
/// that `/` and its name are shorter than `…/`, is its own form.
fn last_name(root: &str) -> String {
    let trimmed = root.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(i) if i > 0 => format!("…/{}", &trimmed[i + 1..]),
        _ => root.to_string(),
    }
}

/// The folder part dim and the last name muted, so the label stays quieter than a message; a trailing `/` stays with
/// the name (JS
/// `lastIndexOf("/", length - 2)`, which still looks at index 0 of a one-character string).
fn root_segments(shown: &str, p: &Palette) -> Vec<Seg> {
    let end = shown.len().saturating_sub(1).max(shown.len().min(1));
    let cut = shown.as_bytes()[..end].iter().rposition(|&b| b == b'/').map_or(0, |i| i + 1);
    vec![Seg::new(&shown[..cut], p.dim), Seg::new(&shown[cut..], p.muted)]
}

/// The root's segments with the branch after the gap, in the name's muted colour.
fn with_branch(mut segments: Vec<Seg>, branch: &str, p: &Palette) -> Vec<Seg> {
    segments.push(Seg::plain(BRANCH_GAP));
    segments.push(Seg::new(branch, p.muted));
    segments
}

struct Fact {
    key: &'static str,
    segments: Vec<Seg>,
}

impl FooterState {
    /// The band's left and right segments and the hint row, for a terminal `columns` wide.
    pub fn render(
        &self,
        keymap: &Keymap,
        columns: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (Vec<Seg>, Vec<Seg>, Vec<Seg>) {
        let icon = self.sidebar.map(|shown| Seg::new(format!("{} ", sidebar_glyph(shown, self.icons)), p.dim));
        let inner = columns.saturating_sub(2 + if icon.is_some() { SIDEBAR_CELLS } else { 0 });
        let label = self.prompt.map_or_else(|| pill_label(self.mode, self.pane), prompt_label);
        let pill = Seg::new(format!(" {label} "), p.accent_ink).on(p.accent).bold();
        let pill_width = measure(&pill.text);
        let facts = self.fit_facts(inner.saturating_sub(pill_width + 1 + MIN_LOCATION_COLUMNS), p, measure);
        let facts_width = width(&facts, measure);
        let room = inner.saturating_sub(pill_width + 1 + if facts_width > 0 { facts_width + 2 } else { 0 });
        let mut left: Vec<Seg> = icon.into_iter().collect();
        left.extend([pill, Seg::plain(" ")]);
        left.extend(self.describe(room, p, measure));
        let mut hints = vec![Seg::plain(" ")];
        hints.extend(hint_segments(&self.hint_row(keymap, columns, measure), p));
        (left, facts, hints)
    }

    /// The compact bottom bar: an open prompt replaces it, a notice shows in it for its time, and
    /// otherwise the page's segments. Returns each tap's cell and key with the text.
    pub fn bar(
        &self,
        columns: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (Vec<Seg>, Vec<(Range<usize>, &'static str)>) {
        if let Some(prompt) = &self.editing {
            return bars::prompt(&prompt.segments(bars::prompt_room(columns), p, measure), columns, p);
        }
        if let Some(message) = &self.message {
            let fg = if message.error { p.error } else { p.accent_soft };
            return (vec![Seg::new(fit_start(&message.text, columns, measure), fg)], Vec::new());
        }
        let all_files = self.diff.as_ref().is_none_or(|d| d.all_files);
        let mut segments = bars::page_segments(self.page, self.mode == Mode::Diff, all_files, self.selection);
        // A database has nothing to search: its page offers the schema, and the way back from it.
        if let (Page::Reader, Some(page), false) = (self.page, self.database, self.selection) {
            let (label, key) = match page {
                DatabasePage::Schema { rows: true } => ("Rows", "m"),
                DatabasePage::Schema { rows: false } => ("Tables", "m"),
                DatabasePage::Results { .. } | DatabasePage::NoResult => ("Edit", "Q"),
                _ => ("Schema", "m"),
            };
            segments[1] = bars::Segment { label: label.into(), key };
            // The editor takes a plain key as text, so its bar has only keys that are not.
            if matches!(page, DatabasePage::Editor { .. }) {
                segments = [("Done", "Esc"), ("Run", "Ctrl+s")]
                    .map(|(label, key)| bars::Segment { label: label.into(), key })
                    .into();
            }
        }
        // Its key is empty, so a tap on the count does nothing: `S` clears the marks from the keyboard.
        if self.marked > 0 && self.page == Page::Files {
            segments.insert(0, bars::Segment { label: format!("{} marked", self.marked), key: "" });
        }
        bars::render(&segments, columns, p)
    }

    fn describe(&self, columns: usize, p: &Palette, measure: Measure<'_>) -> Vec<Seg> {
        if let Some(prompt) = &self.editing {
            return prompt.segments(columns, p, measure);
        }
        if let Some(message) = &self.message {
            let fg = if message.error { p.error } else { p.accent_soft };
            return vec![Seg::new(fit_start(&message.text, columns, measure), fg)];
        }
        let Some(branch) = &self.branch else { return root_segments(&fit_end(&self.root, columns, measure), p) };
        let branch = format!("⎇ {branch}");
        let branch_width = measure(&branch);
        let gap = BRANCH_GAP.len();
        if measure(&self.root) + gap + branch_width <= columns {
            return with_branch(root_segments(&self.root, p), &branch, p);
        }
        // The root is cut from the left until it is down to its last name, then the branch is cut from the right.
        let last = last_name(&self.root);
        let last_width = measure(&last);
        if last_width + gap + branch_width <= columns {
            let root = fit_end(&self.root, columns - gap - branch_width, measure);
            return with_branch(root_segments(&root, p), &branch, p);
        }
        if last_width + gap < columns {
            let branch = fit_start(&branch, columns - last_width - gap, measure);
            return with_branch(root_segments(&last, p), &branch, p);
        }
        root_segments(&fit_end(&self.root, columns, measure), p)
    }

    fn candidate_facts(&self, p: &Palette) -> Vec<Fact> {
        let mut facts = Vec::new();
        let muted = |text: String| vec![Seg::new(text, p.muted)];
        match (self.mode, &self.document, &self.diff) {
            (Mode::Diff, _, Some(diff)) => {
                let plus = if diff.truncated { "+" } else { "" };
                let noun = if diff.files == 1 && !diff.truncated { "file" } else { "files" };
                facts.push(Fact { key: "files", segments: muted(format!("{}{plus} {noun}", diff.files)) });
                if let Some(hunks) = diff.hunks {
                    let label = match diff.hunk_index {
                        Some(index) if hunks > 1 => format!("{index}/{hunks} hunks"),
                        _ => format!("{hunks} {}", if hunks == 1 { "hunk" } else { "hunks" }),
                    };
                    facts.push(Fact { key: "hunks", segments: muted(label) });
                }
                if let Some((added, removed)) = diff.counts {
                    let segments = vec![
                        Seg::new(format!("+{added}"), p.added),
                        Seg::plain(" "),
                        Seg::new(format!("−{removed}"), p.removed),
                    ];
                    facts.push(Fact { key: "counts", segments });
                }
            }
            (Mode::Diff, _, None) => {}
            (Mode::Browse, Some(DocumentInfo::Image { width, height, format }), _) => {
                facts.push(Fact { key: "size", segments: muted(format!("{width}×{height}")) });
                facts.push(Fact { key: "language", segments: muted(format.clone()) });
            }
            (Mode::Browse, Some(DocumentInfo::Hex { size }), _) => {
                facts.push(Fact { key: "size", segments: muted(size.clone()) });
                facts.push(Fact { key: "language", segments: muted("hex".into()) });
            }
            (Mode::Browse, Some(DocumentInfo::Binary { size }), _) => {
                facts.push(Fact { key: "size", segments: muted(size.clone()) });
                facts.push(Fact { key: "language", segments: muted("binary".into()) });
            }
            (Mode::Browse, Some(DocumentInfo::Text { size, lines, language, truncated, .. }), _) => {
                let plus = if *truncated { "+" } else { "" };
                facts.push(Fact { key: "size", segments: muted(size.clone()) });
                facts.push(Fact { key: "lines", segments: muted(format!("{lines}{plus} lines")) });
                facts.push(Fact { key: "language", segments: muted(language.clone()) });
                facts.push(Fact { key: "encoding", segments: muted("UTF-8".into()) });
            }
            (Mode::Browse, None, _) | (Mode::Settings, ..) => {}
        }
        let index = usize::from(self.mode == Mode::Diff);
        if let Some(position) = &self.positions[index] {
            facts.push(Fact { key: "position", segments: vec![Seg::new(position.clone(), p.text)] });
        }
        if let Some(pending) = self.pending.filter(|&n| n > 0) {
            facts.push(Fact { key: "count", segments: vec![Seg::new(pending.to_string(), p.accent_soft)] });
        }
        if self.marked > 0 {
            facts.insert(
                0,
                Fact { key: "marked", segments: vec![Seg::new(format!("{} marked", self.marked), p.accent_soft)] },
            );
        }
        facts
    }

    fn fit_facts(&self, columns: usize, p: &Palette, measure: Measure<'_>) -> Vec<Seg> {
        let mut facts = self.candidate_facts(p);
        // A notice is read for its two seconds, and the size would cut its text, so the size yields to a notice. Since v0.18.0.
        if self.message.is_some() {
            facts.retain(|fact| fact.key != "size");
        }
        let total = |facts: &[Fact]| -> usize {
            facts
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    width(&f.segments, measure)
                        + if i == 0 {
                            0
                        } else if f.key == "count" {
                            2
                        } else {
                            3
                        }
                })
                .sum()
        };
        for key in ["encoding", "language", "files", "lines", "size", "hunks", "counts", "position", "count"] {
            if total(&facts) <= columns {
                break;
            }
            if let Some(i) = facts.iter().position(|f| f.key == key) {
                facts.remove(i);
            }
        }
        if total(&facts) > columns {
            return Vec::new();
        }
        let mut segments = Vec::new();
        for (i, fact) in facts.into_iter().enumerate() {
            if i > 0 {
                segments.push(if fact.key == "count" { Seg::plain("  ") } else { Seg::new(" · ", p.ignored) });
            }
            segments.extend(fact.segments);
        }
        segments
    }

    /// The hints on the second row, in order, for a terminal `columns` wide. `render` draws them; `hint_cells` taps them.
    pub fn hint_row(&self, keymap: &Keymap, columns: usize, measure: Measure<'_>) -> Vec<Hint> {
        let inner = columns.saturating_sub(2);
        let mut hints = match self.prompt {
            Some(prompt) => prompt_hints(prompt),
            None => {
                let all_files = self.diff.as_ref().is_none_or(|d| d.all_files);
                let open = self.document.is_some() || self.database.is_some();
                let sidebar_hidden = self.sidebar_hidden;
                let table = self.table;
                let shown = match &self.document {
                    Some(DocumentInfo::Text { rendered, .. }) => {
                        Shown { markdown: *rendered, open, sidebar_hidden, table, ..Shown::default() }
                    }
                    Some(DocumentInfo::Image { .. }) => {
                        Shown { image: true, open, sidebar_hidden, table, ..Shown::default() }
                    }
                    Some(DocumentInfo::Hex { .. }) => {
                        Shown { hex: true, open, sidebar_hidden, table, ..Shown::default() }
                    }
                    _ => Shown { open, sidebar_hidden, table, database: self.database, ..Shown::default() },
                };
                hints_for(keymap, self.mode, self.pane, self.wrap, all_files, shown)
            }
        };
        // Below 80 columns a short row keeps the hints that leave the state first, and `Copy` leads while a selection
        // exists. At 80 columns and wider every hint keeps its fixed order.
        if tier(u16::try_from(columns).unwrap_or(u16::MAX)) != Tier::Wide {
            if self.selection && self.prompt.is_none() {
                hints.retain(|hint| hint.1 != "copy");
                hints.push(bound(keymap, &[], "y", "Copy", &[Action::Copy]));
            }
            hints.sort_by_key(phone_rank);
        }
        let (quit, rest): (Vec<Hint>, Vec<Hint>) = hints.into_iter().partition(|(_, action)| *action == "quit");
        let tail = fit_hints(&quit, inner, measure);
        let room = inner.saturating_sub(if tail.is_empty() { 0 } else { measure(&row_text(&tail)) + HINT_GAP.len() });
        let mut shown = fit_hints(&rest, room, measure);
        shown.extend(tail);
        shown
    }

    /// Each hint's cells on the second row, from its left edge (`render` starts the row with a space), with its key.
    pub fn hint_cells(
        &self,
        keymap: &Keymap,
        columns: usize,
        measure: Measure<'_>,
    ) -> Vec<(Range<usize>, Cow<'static, str>)> {
        let mut cells = Vec::new();
        let mut at = 1;
        for (i, (key, action)) in self.hint_row(keymap, columns, measure).into_iter().enumerate() {
            if i > 0 {
                at += HINT_GAP.len();
            }
            let end = at + measure(&format!("{key} {action}"));
            cells.push((at..end, key));
            at = end;
        }
        cells
    }
}

/// The footer's widgets.
pub struct Footer {
    pub root: View,
    band: View,
    left: Text,
    right: Text,
    hints: Text,
    /// Where the last paint put each hint, so a tap finds its key.
    targets: RefCell<Vec<(Range<usize>, Cow<'static, str>)>>,
    /// Whether the last paint drew the sidebar icon at the start of the status bar. Since v0.19.1.
    sidebar: Cell<bool>,
}

impl Footer {
    pub fn new(app: &App) -> Self {
        let root = View::new(app).width(Length::percent(100.0)).height(2).column().shrink(0.0);
        let band = View::new(app).width(Length::percent(100.0)).height(1).row().shrink(0.0).padding_x(1);
        let left =
            Text::new(app, "").height(1).grow(1.0).shrink(1.0).min_width(0).wrap(WrapMode::None).selectable(false);
        let right = Text::new(app, "").height(1).shrink(0.0).wrap(WrapMode::None).selectable(false);
        let hints = Text::new(app, "")
            .height(1)
            .width(Length::percent(100.0))
            .shrink(0.0)
            .wrap(WrapMode::None)
            .selectable(false);
        band.add(&left).add(&right);
        root.add(&band).add(&hints);
        Self { root, band, left, right, hints, targets: RefCell::new(Vec::new()), sidebar: Cell::new(false) }
    }

    pub fn set_background(&self, hex: Hex) {
        self.band.bg(super::styled::color(hex));
    }

    pub fn paint(&self, state: &FooterState, keymap: &Keymap, columns: usize, p: &Palette, measure: Measure<'_>) {
        // The compact footer is the bottom bar alone, one row.
        if tier(u16::try_from(columns).unwrap_or(u16::MAX)) == Tier::Compact {
            self.root.height(1);
            self.band.visible(false);
            let (drawn, targets) = state.bar(columns, p, measure);
            self.hints.set_text(content(&drawn, p.text));
            *self.targets.borrow_mut() = targets.into_iter().map(|(cells, key)| (cells, Cow::Borrowed(key))).collect();
            self.sidebar.set(false);
            return;
        }
        self.root.height(2);
        self.band.visible(true);
        self.sidebar.set(state.sidebar.is_some());
        let (left, right, hints) = state.render(keymap, columns, p, measure);
        self.left.set_text(content(&left, p.text));
        self.right.set_text(content(&right, p.text));
        self.hints.set_text(content(&hints, p.text));
        *self.targets.borrow_mut() = state.hint_cells(keymap, columns, measure);
    }

    /// The key the last paint's hint at `column` names, for a tap on the hint row.
    pub fn key_at(&self, column: usize) -> Option<Cow<'static, str>> {
        self.targets.borrow().iter().find(|(cells, _)| cells.contains(&column)).map(|(_, key)| key.clone())
    }

    /// Runs `handler` on a press in the hint row.
    pub fn on_hint_press(&self, handler: impl FnMut(&mut Cx<'_>, &MouseEvent) + 'static) {
        self.hints.on_mouse(handler);
    }

    /// Runs `handler` on a press in the status bar's text, where the sidebar icon sits. Since v0.19.1.
    pub fn on_sidebar_press(&self, handler: impl FnMut(&mut Cx<'_>, &MouseEvent) + 'static) {
        self.left.on_mouse(handler);
    }

    /// Whether a press at screen column `x` is on the sidebar icon and its space, as the last paint drew them. Since v0.19.1.
    pub fn sidebar_at(&self, x: u16) -> bool {
        let at = f64::from(x) - self.left.rect().screen_x;
        self.sidebar.get() && (0.0..SIDEBAR_CELLS as f64).contains(&at)
    }
}

#[cfg(test)]
#[path = "footer_tests.rs"]
mod tests;
