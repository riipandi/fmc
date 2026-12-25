//! Footer pills and key hints per context.

use std::borrow::Cow;

use super::styled::{Measure, Seg};
use fmc::keys::{Action, Context, Keymap};
use fmc::theme::Palette;

pub const HINT_GAP: &str = "   ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Diff,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Files,
    Reader,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    Files,
    Text,
    Reader,
    Command,
}

/// A footer hint: the key it shows, as the merged keymap names it, and what the key does.
pub type Hint = (Cow<'static, str>, &'static str);

pub fn prompt_label(prompt: Prompt) -> &'static str {
    match prompt {
        Prompt::Files => "FIND",
        Prompt::Text => "TEXT",
        Prompt::Reader => "SEARCH",
        Prompt::Command => "COMMAND",
    }
}

pub fn pill_label(mode: Mode, pane: Pane) -> &'static str {
    match (mode, pane) {
        (Mode::Browse, Pane::Files) => "FILES",
        (Mode::Browse, Pane::Reader) => "READER",
        (Mode::Diff, Pane::Files) => "CHANGES",
        (Mode::Diff, Pane::Reader) => "DIFF",
        (Mode::Settings, _) => "SETTINGS",
    }
}

/// A hint with fixed keys: the prompts and the Settings page read no keymap.
fn fixed(key: &'static str, action: &'static str) -> Hint {
    (Cow::Borrowed(key), action)
}

/// A hint whose key is what its actions have in the merged keymap. The fixed label stays while the actions keep their
/// default keys, as a row of the `?` card does, so a key the user did not change reads as it always did.
pub(super) fn bound(
    keymap: &Keymap,
    contexts: &[Context],
    label: &'static str,
    action: &'static str,
    actions: &[Action],
) -> Hint {
    let keys = keymap.keys_in(contexts, actions);
    let key = if keys == Keymap::defaults_ref().keys_in(contexts, actions) {
        Cow::Borrowed(label)
    } else if keys.is_empty() {
        Cow::Borrowed("unbound")
    } else {
        Cow::Owned(keys.join(" "))
    };
    (key, action)
}

pub fn prompt_hints(prompt: Prompt) -> Vec<Hint> {
    match prompt {
        Prompt::Files => {
            vec![
                fixed("type", "filter"),
                fixed("↑ ↓", "move"),
                fixed("Enter", "open"),
                fixed("Tab", "text"),
                fixed("Esc", "cancel"),
            ]
        }
        Prompt::Text => {
            vec![
                fixed("type", "search"),
                fixed("↑ ↓", "move"),
                fixed("Enter", "open"),
                fixed("Tab", "files"),
                fixed("Esc", "cancel"),
            ]
        }
        Prompt::Reader => {
            vec![fixed("type", "search"), fixed("Enter", "next"), fixed("↑ ↓", "prev / next"), fixed("Esc", "close")]
        }
        Prompt::Command => vec![fixed("type", "command"), fixed("Enter", "run"), fixed("Esc", "cancel")],
    }
}

/// What the reader shows, as far as the hints care.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// `Some(rendered)` for a Markdown document, `None` for anything else.
    pub markdown: Option<bool>,
    pub image: bool,
    /// The hex view: its keys are rows, offsets, and the views it switches to.
    pub hex: bool,
    /// Something is open, so `q` closes it; the welcome screen has nothing to close.
    pub open: bool,
    /// The folder table has focus: its keys replace the reader's. Since v0.18.0.
    pub table: bool,
    /// The page of the database the focused reader shows. Since v0.21.0.
    pub database: Option<DatabasePage>,
    /// The sidebar is hidden: `Tab` cannot reach it, and `Ctrl+/` shows it.
    pub sidebar_hidden: bool,
}

/// The pane-switch hint: `Tab` moves to the sidebar while it shows. While it is hidden, `Tab` cannot reach it, so the
/// slot names the key that shows it. The slot sits early in the list, where it fits at 80 columns.
fn switch_hint(keymap: &Keymap, shown: Shown) -> Hint {
    if shown.sidebar_hidden {
        bound(keymap, &[], "Ctrl+/", "sidebar", &[Action::ToggleSidebar])
    } else {
        bound(keymap, &[], "Tab", "files", &[Action::SwitchPane])
    }
}

/// The reader's sideways scroll, which a wrapped text does not offer.
fn pan(keymap: &Keymap, ctx: &[Context], wrap: bool) -> Option<Hint> {
    (!wrap).then(|| bound(keymap, ctx, "h l", "pan", &[Action::Pan(-4), Action::Pan(4)]))
}

/// A page of a database, which names its keys. Since v0.21.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatabasePage {
    Tables,
    Grid,
    Row,
    /// The schema of a table; `rows` when the table's page is under it, which `m` returns to.
    Schema {
        rows: bool,
    },
    /// The SQL page while its editor takes the keys; `result` when there is one to go to.
    Editor {
        result: bool,
    },
    /// The SQL page with the keys and no result: before a run, while one runs, or after one failed.
    NoResult,
    /// The SQL page's result, and with `row` the page of one of its rows.
    Results {
        row: bool,
    },
}

/// The keys of a database's page. At a phone width only the first few fit, so the way in and the way out come early.
fn database_hints(keymap: &Keymap, ctx: &[Context], page: DatabasePage, shown: Shown) -> Vec<Hint> {
    let key = |label, name, actions: &[Action]| bound(keymap, ctx, label, name, actions);
    let back = key("Backspace", "back", &[Action::DatabaseBack]);
    let schema = key("m", "schema", &[Action::ToggleMarkdown]);
    let moved = |name| key("j k", name, &[Action::Scroll(1), Action::Scroll(-1)]);
    let value = [key("y", "copy", &[Action::Copy]), key("Y", "copy row", &[Action::CopyRow])];
    let sql = key("Q", "SQL", &[Action::OpenQuery]);
    let edit = key("Q", "edit", &[Action::OpenQuery]);
    let mut hints = match page {
        // The editor takes every plain key, so only these act.
        DatabasePage::Editor { result } => {
            return vec![
                fixed("Ctrl+s", "run"),
                fixed("Esc", if result { "results" } else { "done" }),
                switch_hint(keymap, shown),
                key("Ctrl+q", "quit", &[Action::Quit]),
            ];
        }
        DatabasePage::NoResult => vec![edit, key("r", "run", &[Action::Reload]), back],
        DatabasePage::Results { row: false } => {
            let [copy, row] = value;
            vec![
                moved("move"),
                key("Enter", "row", &[Action::Toggle]),
                back,
                edit,
                key("r", "run again", &[Action::Reload]),
                key("h l", "column", &[Action::Column(-1), Action::Column(1)]),
                key("f", "filter", &[Action::FilterTable]),
                copy,
                row,
            ]
        }
        DatabasePage::Results { row: true } => {
            let [copy, row] = value;
            vec![
                moved("field"),
                key("[", "previous", &[Action::Jump(-1)]),
                key("]", "next", &[Action::Jump(1)]),
                back,
                edit,
                copy,
                row,
                key("r", "run again", &[Action::Reload]),
            ]
        }
        DatabasePage::Tables => vec![
            moved("move"),
            key("Enter", "rows", &[Action::Toggle]),
            schema,
            back,
            key("f", "filter", &[Action::FilterTable]),
            sql,
        ],
        DatabasePage::Grid => {
            let [copy, row] = value;
            vec![
                moved("move"),
                key("Enter", "row", &[Action::Toggle]),
                back,
                key("h l", "column", &[Action::Column(-1), Action::Column(1)]),
                key("f", "filter", &[Action::FilterTable]),
                sql,
                copy,
                row,
                schema,
            ]
        }
        DatabasePage::Row => {
            let [copy, row] = value;
            vec![
                moved("field"),
                key("[", "previous", &[Action::Jump(-1)]),
                key("]", "next", &[Action::Jump(1)]),
                back,
                copy,
                row,
                schema,
                sql,
            ]
        }
        DatabasePage::Schema { rows } => {
            let under = if rows { "rows" } else { "tables" };
            vec![moved("scroll"), back, key("m", under, &[Action::ToggleMarkdown]), sql]
        }
    };
    hints.push(switch_hint(keymap, shown));
    if !matches!(page, DatabasePage::Results { .. } | DatabasePage::NoResult) {
        hints.push(key("r", "reload", &[Action::Reload]));
    }
    if matches!(page, DatabasePage::Tables | DatabasePage::Schema { .. }) {
        hints.push(key("y", "copy", &[Action::Copy]));
    }
    hints.extend([
        key("q", "close", &[Action::Close]),
        key("?", "help", &[Action::Help]),
        key("Ctrl+q", "quit", &[Action::Quit]),
    ]);
    hints
}

/// The contexts whose keys a screen's hints read: the screen's own, and `everywhere` is always read.
fn contexts(mode: Mode, pane: Pane, shown: Shown) -> &'static [Context] {
    if mode == Mode::Settings {
        &[]
    } else if shown.table && mode == Mode::Browse && pane != Pane::Files {
        &[Context::Table]
    } else if shown.database.is_some() && mode == Mode::Browse && pane != Pane::Files {
        &[Context::Database, Context::Reader]
    } else if mode == Mode::Diff {
        match pane {
            Pane::Files => &[Context::ChangesList, Context::Changes],
            Pane::Reader => &[Context::ChangesReader, Context::Changes],
        }
    } else if pane == Pane::Files {
        &[Context::Browse]
    } else {
        &[Context::Reader]
    }
}

pub fn hints_for(keymap: &Keymap, mode: Mode, pane: Pane, wrap: bool, all_files: bool, shown: Shown) -> Vec<Hint> {
    let ctx = contexts(mode, pane, shown);
    if mode == Mode::Settings {
        return vec![
            fixed("j k", "move"),
            fixed("Enter", "change"),
            fixed("Esc q", "close"),
            bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
        ];
    }
    if shown.table && mode == Mode::Browse && pane != Pane::Files {
        return vec![
            bound(keymap, ctx, "j k", "move", &[Action::Scroll(1), Action::Scroll(-1)]),
            bound(keymap, ctx, "Enter", "open", &[Action::Toggle]),
            bound(keymap, ctx, "h", "up", &[Action::Collapse]),
            bound(keymap, ctx, "V", "select", &[Action::Visual]),
            bound(keymap, ctx, "Tab", "files", &[Action::SwitchPane]),
            bound(keymap, ctx, "q", "close", &[Action::Close]),
            bound(keymap, ctx, "?", "help", &[Action::Help]),
            bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
        ];
    }
    if let Some(page) = shown.database
        && mode == Mode::Browse
        && pane != Pane::Files
    {
        return database_hints(keymap, ctx, page, shown);
    }
    if mode == Mode::Diff {
        let other = bound(keymap, ctx, "a", if all_files { "one file" } else { "all files" }, &[Action::ToggleScope]);
        return if pane == Pane::Files {
            vec![
                bound(keymap, ctx, "j k", "move", &[Action::Move(1), Action::Move(-1)]),
                bound(keymap, ctx, "Enter", "view", &[Action::FocusDiff]),
                bound(keymap, ctx, "o", "open file", &[Action::OpenChanged]),
                bound(keymap, ctx, "Tab", "diff", &[Action::SwitchPane]),
                bound(keymap, ctx, "s", "split", &[Action::ToggleSplit]),
                other,
                bound(keymap, ctx, "d", "back", &[Action::ToggleChanges]),
                bound(keymap, ctx, "Ctrl+← →", "resize", &[Action::Resize(-1), Action::Resize(1)]),
                bound(keymap, ctx, "?", "help", &[Action::Help]),
                bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
            ]
        } else {
            // A hidden sidebar's key comes second: at a phone width the footer keeps only the first few hints.
            let mut hints = vec![bound(keymap, ctx, "j k", "scroll", &[Action::Scroll(1), Action::Scroll(-1)])];
            if shown.sidebar_hidden {
                hints.push(switch_hint(keymap, shown));
            }
            hints.extend([
                bound(keymap, ctx, "n N", "hunk", &[Action::Hunk(1), Action::Hunk(-1)]),
                bound(keymap, ctx, "o", "open file", &[Action::OpenChanged]),
                bound(keymap, ctx, "s", "split", &[Action::ToggleSplit]),
                other,
                bound(keymap, ctx, "c", "fold", &[Action::ToggleFold]),
                bound(keymap, ctx, "x", "context", &[Action::ToggleContext]),
                bound(keymap, ctx, "y", "copy", &[Action::Copy]),
                bound(keymap, ctx, "w", "wrap", &[Action::ToggleWrap]),
            ]);
            if !shown.sidebar_hidden {
                hints.push(switch_hint(keymap, shown));
            }
            hints.extend(pan(keymap, ctx, wrap));
            hints.extend([
                bound(keymap, ctx, "gg G", "top/bottom", &[Action::Top, Action::Bottom]),
                bound(keymap, ctx, "Ctrl+d Ctrl+u", "page", &[Action::HalfPage(1), Action::HalfPage(-1)]),
                bound(keymap, ctx, "d", "back", &[Action::ToggleChanges]),
                bound(keymap, ctx, "?", "help", &[Action::Help]),
                bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
            ]);
            hints
        };
    }
    if shown.image && pane != Pane::Files {
        return vec![
            switch_hint(keymap, shown),
            bound(keymap, ctx, "d", "changes", &[Action::ToggleChanges]),
            bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
        ];
    }
    if shown.hex && pane != Pane::Files {
        return vec![
            bound(keymap, ctx, "j k", "scroll", &[Action::Scroll(1), Action::Scroll(-1)]),
            switch_hint(keymap, shown),
            bound(keymap, ctx, "gg G", "top/bottom", &[Action::Top, Action::Bottom]),
            bound(keymap, ctx, "Ctrl+d Ctrl+u", "page", &[Action::HalfPage(1), Action::HalfPage(-1)]),
            bound(keymap, ctx, "/", "search", &[Action::Search]),
            bound(keymap, ctx, ":", "offset", &[Action::OpenCommand]),
            bound(keymap, ctx, "t", "text", &[Action::OpenAsText]),
            bound(keymap, ctx, "y", "copy", &[Action::Copy]),
            bound(keymap, ctx, "q", "close", &[Action::Close]),
            bound(keymap, ctx, "?", "help", &[Action::Help]),
            bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
        ];
    }
    if pane == Pane::Files {
        return vec![
            bound(keymap, ctx, "j k", "move", &[Action::Move(1), Action::Move(-1)]),
            bound(keymap, ctx, "Enter", "open", &[Action::Toggle]),
            bound(keymap, ctx, "/", "find", &[Action::Find]),
            bound(keymap, ctx, "-", "up", &[Action::GoUp]),
            bound(keymap, ctx, "h", "back", &[Action::Collapse]),
            bound(keymap, ctx, "Tab", "reader", &[Action::SwitchPane]),
            bound(keymap, ctx, "q", "close", &[Action::Close]),
            bound(keymap, ctx, "d", "changes", &[Action::ToggleChanges]),
            bound(keymap, ctx, "w", "wrap", &[Action::ToggleWrap]),
            bound(keymap, ctx, "Ctrl+← →", "resize", &[Action::Resize(-1), Action::Resize(1)]),
            bound(keymap, ctx, "Ctrl+o Alt+i", "jump", &[Action::JumpBack, Action::JumpForward]),
            bound(keymap, ctx, "?", "help", &[Action::Help]),
            bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
        ]
        .into_iter()
        .filter(|(_, action)| *action != "close" || shown.open)
        .collect();
    }
    let rendered = shown.markdown == Some(true);
    // A hidden sidebar's key comes second: at a phone width the footer keeps only the first few hints.
    let mut hints = vec![bound(keymap, ctx, "j k", "scroll", &[Action::Scroll(1), Action::Scroll(-1)])];
    if shown.sidebar_hidden {
        hints.push(switch_hint(keymap, shown));
    }
    if !rendered {
        hints.extend(pan(keymap, ctx, wrap));
    }
    hints.push(bound(keymap, ctx, "gg G", "top/bottom", &[Action::Top, Action::Bottom]));
    if !rendered {
        hints.push(bound(keymap, ctx, "{ }", "paragraph", &[Action::Paragraph(-1), Action::Paragraph(1)]));
    }
    hints.extend([
        bound(keymap, ctx, "zz", "centre", &[Action::Centre]),
        bound(keymap, ctx, "Ctrl+d Ctrl+u", "page", &[Action::HalfPage(1), Action::HalfPage(-1)]),
    ]);
    if !shown.sidebar_hidden {
        hints.push(switch_hint(keymap, shown));
    }
    if let Some(rendered) = shown.markdown {
        let action = if rendered { "source" } else { "preview" };
        hints.push(bound(keymap, ctx, "m", action, &[Action::ToggleMarkdown]));
    }
    if !rendered {
        hints.push(bound(keymap, ctx, "/", "search", &[Action::Search]));
    }
    hints.extend([
        bound(keymap, ctx, "y", "copy", &[Action::Copy]),
        bound(keymap, ctx, "d", "changes", &[Action::ToggleChanges]),
        bound(keymap, ctx, "Ctrl+o Alt+i", "jump", &[Action::JumpBack, Action::JumpForward]),
    ]);
    if !rendered {
        hints.push(bound(keymap, ctx, "w", "wrap", &[Action::ToggleWrap]));
    }
    if shown.open {
        hints.push(bound(keymap, ctx, "q", "close", &[Action::Close]));
    }
    hints.extend([
        bound(keymap, ctx, "?", "help", &[Action::Help]),
        bound(keymap, ctx, "Ctrl+q", "quit", &[Action::Quit]),
    ]);
    hints
}

/// The footer's hint row as text: each hint as `key action`, with the gap between hints.
pub fn row_text(hints: &[Hint]) -> String {
    hints.iter().map(|(key, action)| format!("{key} {action}")).collect::<Vec<_>>().join(HINT_GAP)
}

/// The hints that fit in `columns`, in order: the first that does not fit ends the row.
pub fn fit_hints(hints: &[Hint], columns: usize, measure: Measure<'_>) -> Vec<Hint> {
    let mut fitted: Vec<Hint> = Vec::new();
    for hint in hints {
        fitted.push(hint.clone());
        if measure(&row_text(&fitted)) > columns {
            fitted.pop();
            break;
        }
    }
    fitted
}

/// The segments of a hint row: each key in `accent-soft`, its action in `dim`, and the gap between hints.
pub fn hint_segments(hints: &[Hint], palette: &Palette) -> Vec<Seg> {
    let mut segments = Vec::new();
    for (i, (key, action)) in hints.iter().enumerate() {
        if i > 0 {
            segments.push(Seg::plain(HINT_GAP));
        }
        segments.push(Seg::new(key.to_string(), palette.accent_soft));
        segments.push(Seg::new(format!(" {action}"), palette.dim));
    }
    segments
}

/// Below 80 columns a short row keeps these hints first: the one that leaves the current state, then
/// help, find, and the pane switch. A sort is stable, so the other hints keep their order after them.
pub fn phone_rank(hint: &Hint) -> u8 {
    match (hint.0.as_ref(), hint.1) {
        ("y", "Copy") => 0,
        ("Esc", _) => 1,
        ("Ctrl+/", _) => 2,
        ("q", _) => 3,
        ("?", _) => 4,
        ("/", _) => 5,
        ("d", _) => 6,
        ("Enter", _) => 7,
        ("Tab", _) => 8,
        _ => 9,
    }
}

#[cfg(test)]
#[path = "hints_tests.rs"]
mod tests;
