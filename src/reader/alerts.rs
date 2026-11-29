//! GitHub alerts: a blockquote whose first paragraph opens with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or
//! `[!CAUTION]` on its own line. The view draws the label in the alert's colour (`ui/markdown_decor.rs`).

use std::borrow::Cow;

use super::html::{closes_fence, opens_fence};

/// The five alert kinds, in GitHub's order. Since v0.15.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl Alert {
    pub const ALL: [Self; 5] = [Self::Note, Self::Tip, Self::Important, Self::Warning, Self::Caution];

    /// The word in the marker, in upper case: `NOTE`.
    pub fn marker(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }

    /// The label the view draws: the glyph, then the title.
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "ℹ Note",
            Self::Tip => "✦ Tip",
            Self::Important => "‼ Important",
            Self::Warning => "⚠ Warning",
            Self::Caution => "✖ Caution",
        }
    }
}

/// The backslash the quote pass writes before a marker: `\[!NOTE]` reads as `[!NOTE]` and is never a link or a marker of
/// its own. Only a quote's marker is written so, which is how a marker outside a quote stays text. Since v0.15.0.
pub const ESCAPE: char = '\\';

/// The alert a paragraph's source opens with, and the marker as the view draws it (`[!NOTE]`), when the source opens with
/// a marker the quote pass wrote and the marker ends its line. Since v0.15.0.
pub fn opening(source: &str) -> Option<(Alert, &str)> {
    let text = source.strip_prefix(ESCAPE)?;
    let rest = text.strip_prefix("[!")?;
    let alert = Alert::ALL.into_iter().find(|alert| rest.starts_with(alert.marker()))?;
    let length = 3 + alert.marker().len();
    let end = text.get(length..)?;
    if !text[..length].ends_with(']') || !(end.is_empty() || end.starts_with(['\n', '\r'])) {
        return None;
    }
    Some((alert, &text[..length]))
}

/// `source` with each quote's alert marker escaped (`> [!NOTE]` becomes `> \[!NOTE]`), line for line, outside fenced
/// code. The engine reads the escape as nothing, so the marker draws as it did; the view's hook sees the escape in the
/// paragraph's source, so only a quote's marker is labelled. Since v0.15.0.
pub fn escape_quotes(source: &str) -> Cow<'_, str> {
    if !source.contains("[!") {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len());
    let (mut fence, mut changed) = (None, false);
    for line in source.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        let ending = &line[text.len()..];
        if let Some((marker, length)) = fence {
            if closes_fence(text, marker, length) {
                fence = None;
            }
            out.push_str(line);
        } else if let Some(open) = opens_fence(text) {
            fence = Some(open);
            out.push_str(line);
        } else if let Some(at) = quoted_marker(text) {
            out.push_str(&text[..at]);
            out.push(ESCAPE);
            out.push_str(&text[at..]);
            out.push_str(ending);
            changed = true;
        } else {
            out.push_str(line);
        }
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(source) }
}

/// The byte offset of the marker in a quote line such as `> > [!TIP]`, when the marker is alone on the line.
fn quoted_marker(line: &str) -> Option<usize> {
    let body = line.trim_start();
    if !body.starts_with('>') {
        return None;
    }
    let at = line.len() - body.trim_start_matches(|c: char| c == '>' || c.is_whitespace()).len();
    let marker = line[at..].trim_end();
    Alert::ALL.iter().any(|alert| marker == format!("[!{}]", alert.marker())).then_some(at)
}

#[cfg(test)]
#[path = "alerts_tests.rs"]
mod tests;
