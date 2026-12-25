//! Styled text segments and fitting to a width. Widths come from a measure function, so the logic runs in tests
//! without a terminal.

use fmc::theme::Hex;
use opentui::prelude::*;

pub use fmc::text::Seg;

/// Display width of a string in cells.
pub type Measure<'a> = &'a dyn Fn(&str) -> usize;

pub fn color(hex: Hex) -> Color {
    Color::parse(&hex).unwrap_or(Color::WHITE)
}

/// Spans for a `Text`; segments without text are skipped, a missing color is `text`.
pub fn content(segments: &[Seg], text: Hex) -> Content {
    let spans: Vec<Span<'static>> = segments
        .iter()
        .filter(|s| !s.text.is_empty())
        .map(|s| {
            let mut span = Span::raw(s.text.clone()).fg(color(s.fg.unwrap_or(text)));
            if let Some(bg) = s.bg {
                span = span.bg(color(bg));
            }
            if s.bold { span.bold() } else { span }
        })
        .collect();
    spans.into()
}

pub fn width(segments: &[Seg], measure: Measure<'_>) -> usize {
    segments.iter().map(|s| measure(&s.text)).sum()
}

/// Keeps the end of `text`, with `…` in front when cut.
pub fn fit_end(text: &str, columns: usize, measure: Measure<'_>) -> String {
    if columns == 0 {
        return String::new();
    }
    if measure(text) <= columns {
        return text.to_string();
    }
    let mut tail = text;
    while !tail.is_empty() && measure(tail) > columns - 1 {
        tail = &tail[tail.chars().next().map_or(0, char::len_utf8)..];
    }
    format!("…{tail}")
}

/// Keeps the start of `text`, with `…` after it when cut.
pub fn fit_start(text: &str, columns: usize, measure: Measure<'_>) -> String {
    if columns == 0 {
        return String::new();
    }
    // A cell holds a few characters at most, so only so many are measured: a name or a value can be a megabyte, and each
    // step below measures what is left.
    let start = text.char_indices().nth(columns.saturating_mul(4)).map_or(text, |(at, _)| &text[..at]);
    if start.len() == text.len() && measure(text) <= columns {
        return text.to_string();
    }
    let mut head = start;
    while !head.is_empty() && measure(head) > columns - 1 {
        head = &head[..head.len() - head.chars().last().map_or(0, char::len_utf8)];
    }
    format!("{head}…")
}

/// Cuts `text` in the middle to `columns` cells, with `…` where the cut is. The end keeps the extension (or half the
/// cells when there is none), so `marauders-mary-notes.md` keeps `.md` and the start tells names apart. Since v0.19.0.
pub fn fit_middle(text: &str, columns: usize, measure: Measure<'_>) -> String {
    if columns == 0 {
        return String::new();
    }
    if measure(text) <= columns {
        return text.to_string();
    }
    let keep = columns - 1;
    let extension = text.rfind('.').filter(|&at| at > 0).map_or(0, |at| text[at..].chars().count());
    let tail: Vec<char> = text.chars().rev().take(extension.max(keep / 2).min(keep)).collect();
    let tail: String = tail.into_iter().rev().collect();
    let budget = keep.saturating_sub(measure(&tail));
    let mut head = String::new();
    for character in text.chars() {
        let next = format!("{head}{character}");
        if measure(&next) > budget {
            break;
        }
        head = next;
    }
    format!("{head}…{tail}")
}
