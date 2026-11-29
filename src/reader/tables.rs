//! Image tables as cards: an HTML `<table>` whose cells hold images is written as a stacked list, each image a box
//! (`reader/images.rs`) followed by its cell's caption. The rewrite changes the line count, so `Cards::from` says which
//! source lines each output line came from; the git signs and the search read the source through it.

use std::ops::Range;

use super::html::{self, opens_fence};
use super::images;

/// The rewritten source, and for each of its lines the source lines it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cards {
    pub text: String,
    pub from: Vec<Range<usize>>,
}

/// `source` with each image table written as cards, or `None` when it holds no such table. A line that is not in a table
/// comes from itself; every line of a table comes from the table's lines. Since v0.15.0.
pub fn cards(source: &str) -> Option<Cards> {
    if !source.to_ascii_lowercase().contains("<table") {
        return None;
    }
    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let (mut text, mut from) = (String::with_capacity(source.len()), Vec::with_capacity(lines.len()));
    let (mut fence, mut at, mut changed) = (None, 0, false);
    while at < lines.len() {
        let line = lines[at];
        if let Some((marker, length)) = fence {
            if html::closes_fence(line.trim_end_matches(['\r', '\n']), marker, length) {
                fence = None;
            }
        } else if let Some(open) = opens_fence(line.trim_end_matches(['\r', '\n'])) {
            fence = Some(open);
        } else if starts_table(line) {
            let end = (at..lines.len())
                .find(|&i| lines[i].to_ascii_lowercase().contains("</table>"))
                .map_or(lines.len(), |i| i + 1);
            if let Some(out) = table(&lines[at..end].concat()) {
                for piece in out.split_inclusive('\n') {
                    text.push_str(piece);
                    from.push(at..end);
                }
                changed = true;
                at = end;
                continue;
            }
        }
        text.push_str(line);
        from.push(at..at + 1);
        at += 1;
    }
    changed.then_some(Cards { text, from })
}

/// Whether a line opens a table: its first tag is `<table`, in either case.
fn starts_table(line: &str) -> bool {
    line.trim_start().to_ascii_lowercase().starts_with("<table")
}

/// The cards of one table's text, or `None` when no cell holds an image fmc shows, or a cell is not read.
fn table(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let (mut out, mut found, mut at) = (String::new(), false, 0);
    while let Some(open) = lower[at..].find("<td").map(|i| at + i) {
        let start = lower[open..].find('>').map(|i| open + i + 1)?;
        let close = lower[start..].find("</td>").map(|i| start + i)?;
        out.push_str(&cell(&text[start..close], &mut found)?);
        at = close + "</td>".len();
    }
    found.then_some(out)
}

/// One cell: a card for each image in it, then its caption (the text without the images) as one paragraph.
fn cell(text: &str, found: &mut bool) -> Option<String> {
    let (mut out, mut caption, mut rest) = (String::new(), String::new(), text);
    while let Some(at) = rest.find('<') {
        caption.push_str(&rest[..at]);
        let here = &rest[at..];
        match html::tag(here) {
            Some((tag, after)) => {
                let raw = &here[..here.len() - after.len()];
                if tag.name == "img" {
                    images::parse_html(raw)?;
                    out.push_str(&format!("{}\n```\n\n", images::opening(raw)));
                    *found = true;
                } else {
                    caption.push_str(raw);
                }
                rest = after;
            }
            None => {
                caption.push('<');
                rest = &here[1..];
            }
        }
    }
    caption.push_str(rest);
    let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
    if !caption.is_empty() {
        out.push_str(&format!("{caption}\n\n"));
    }
    Some(out)
}

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
