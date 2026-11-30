//! The Settings page's rows: each row is fmc's segments, drawn as the tree draws a row, with the row's
//! name, the value in a column, and the selected row's help line under the list. The rows sit under their group's
//! heading (`Row::section`). Not OpenTUI's `Select`: a value column is what `Select`'s name and description do not give.
//! The list is a window of its lines: a line outside the window takes no space, so the key and help stay below it.

use std::ops::Range;

use fmc::settings::{Row, Settings};
use fmc::text::display_label;
use fmc::theme::Palette;
use opentui::prelude::*;

use super::styled::{Seg, color, content};

/// The label column's width: the row's indent, the longest name (`Light theme`, `Auto preview`), and a gap.
const LABEL_WIDTH: usize = 18;

/// The rows under the list: the padding above it, the key line with its blank line, and the help line's two rows, since
/// a help that does not fit one row (at 40 columns, most of them) wraps at a space onto the second.
const BELOW_LIST: usize = 5;

/// One line of the list: a blank line before a group's heading, the heading, or a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Blank,
    Heading(&'static str),
    Row(Row),
}

/// The list's lines, top to bottom: a blank line and a heading at each group's start, except the first group's, then
/// the group's rows.
pub fn lines() -> Vec<Line> {
    let mut lines = Vec::new();
    let mut section = None;
    for row in Row::ALL {
        if section != Some(row.section()) {
            if section.is_some() {
                lines.push(Line::Blank);
            }
            lines.push(Line::Heading(row.section()));
            section = Some(row.section());
        }
        lines.push(Line::Row(row));
    }
    lines
}

/// The list line of the row at `index` in `Row::ALL`; the selection is always one of them.
pub fn line_of(index: usize) -> usize {
    let row = Row::ALL.get(index).copied();
    lines().iter().position(|line| Some(*line) == row.map(Line::Row)).unwrap_or_default()
}

/// The lines the list takes in a content area `viewport` rows tall.
pub fn list_height(viewport: usize) -> usize {
    viewport.saturating_sub(BELOW_LIST)
}

/// The first line of a `height`-line window that holds `line`. The window moves the least distance that keeps `line`
/// in it, so a move down stops with the line last and a move up with it first; it never runs past the last line.
pub fn window_top(top: usize, line: usize, height: usize) -> usize {
    if height == 0 {
        return 0;
    }
    let top = if line < top {
        line
    } else if line >= top + height {
        line + 1 - height
    } else {
        top
    };
    top.min(lines().len().saturating_sub(height))
}

/// One list line's widget: a text line, or a row's views.
enum Slot {
    Text(Text),
    Row(RowView),
}

impl Slot {
    fn set_visible(&self, shown: bool) {
        match self {
            Slot::Text(text) => {
                text.visible(shown);
            }
            Slot::Row(view) => {
                view.root.visible(shown);
            }
        }
    }
}

/// One row's widgets: the label and the value.
struct RowView {
    root: View,
    label: Text,
    value: Text,
}

impl RowView {
    fn new(app: &App, list: &View) -> Self {
        let root = View::new(app).height(1).width(Length::percent(100.0)).row().shrink(0.0);
        let label =
            Text::new(app, "").height(1).width(LABEL_WIDTH as u32).shrink(0.0).wrap(WrapMode::None).selectable(false);
        let value =
            Text::new(app, "").height(1).grow(1.0).shrink(1.0).min_width(0).wrap(WrapMode::None).selectable(false);
        root.add(&label).add(&value);
        list.add(&root);
        Self { root, label, value }
    }
}

fn text_line(app: &App) -> Text {
    Text::new(app, "").height(1).shrink(0.0).wrap(WrapMode::None).selectable(false)
}

/// The page's body: the list's lines, then the selected row's key and help.
pub struct SettingsView {
    pub root: View,
    lines: Vec<(Line, Slot)>,
    key: Text,
    help: Text,
}

impl SettingsView {
    pub fn new(app: &App) -> Self {
        let root =
            View::new(app).width(Length::percent(100.0)).grow(1.0).min_height(0).column().padding_edge(Edge::Top, 1);
        let list = View::new(app).width(Length::percent(100.0)).column();
        let mut slots = Vec::new();
        for line in lines() {
            let slot = match line {
                Line::Row(_) => Slot::Row(RowView::new(app, &list)),
                Line::Blank | Line::Heading(_) => {
                    let text = text_line(app);
                    list.add(&text);
                    Slot::Text(text)
                }
            };
            slots.push((line, slot));
        }
        let key = text_line(app).margin_edge(Edge::Top, 1);
        let help =
            Text::new(app, "").height(2).shrink(0.0).margin_edge(Edge::Left, 2).wrap(WrapMode::Word).selectable(false);
        root.add(&list).add(&key).add(&help);
        Self { root, lines: slots, key, help }
    }

    /// Paints the lines in `window` (the others are hidden), every shown row's name and value, and the key and help of
    /// the row at `selected`.
    pub fn paint(&self, values: &Settings, selected: usize, window: Range<usize>, p: &Palette) {
        let selected_row = Row::ALL.get(selected).copied();
        for (index, (line, slot)) in self.lines.iter().enumerate() {
            slot.set_visible(window.contains(&index));
            match (line, slot) {
                (Line::Heading(title), Slot::Text(text)) => {
                    text.set_text(content(&[Seg::new(format!("  {}", title.to_uppercase()), p.dim).bold()], p.text));
                }
                (Line::Row(row), Slot::Row(view)) => {
                    let on = Some(*row) == selected_row;
                    view.root.bg(if on { color(p.row_active_bg) } else { Color::TRANSPARENT });
                    let label = Seg::new(
                        format!("{:<LABEL_WIDTH$}", format!("    {}", row.title())),
                        if on { p.text } else { p.muted },
                    );
                    view.label.set_text(content(&[if on { label.bold() } else { label }], p.text));
                    view.value.set_text(content(&value(values, *row, on, p), p.text));
                }
                _ => {}
            }
        }
        let key = selected_row.map_or(String::new(), |row| format!("  settings.json  {}", row.key()));
        self.key.set_text(content(&[Seg::new(key, p.dim)], p.text));
        let help = selected_row.map_or(String::new(), |row| row.help().to_string());
        self.help.set_text(content(&[Seg::new(help, p.muted)], p.text));
    }
}

/// A row's value: on or off with a dot, a number as it is, and a choice between `‹ ›` that the keys step through.
fn value(values: &Settings, row: Row, on: bool, p: &Palette) -> Vec<Seg> {
    // A theme id is the file's own text, so it is shown as the footer shows a name: no control characters.
    let shown = display_label(&values.shown(row));
    if row.toggle() {
        let set = shown == "true";
        let (dot, word, fg) = if set { ("●", "on", p.accent) } else { ("○", "off", p.muted) };
        return vec![Seg::new(format!("{dot} {word}"), fg)];
    }
    if row.number() {
        return vec![Seg::new(row.with_unit(&shown), p.accent_soft)];
    }
    let arrows = if on { p.muted } else { p.dim };
    vec![Seg::new("‹ ", arrows), Seg::new(shown, p.accent_soft), Seg::new(" ›", arrows)]
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
