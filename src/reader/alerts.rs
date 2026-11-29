//! GitHub alerts: a blockquote whose first paragraph opens with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or
//! `[!CAUTION]` on its own line. The view draws the label in the alert's colour (`ui/markdown_decor.rs`).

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

/// The alert a paragraph's source opens with, and the length of its marker (`[!NOTE]`), when the marker ends its line.
/// Since v0.15.0.
pub fn opening(source: &str) -> Option<(Alert, usize)> {
    let rest = source.strip_prefix("[!")?;
    let alert = Alert::ALL.into_iter().find(|alert| rest.starts_with(alert.marker()))?;
    let marker = 2 + alert.marker().len();
    let end = source[marker..].strip_prefix(']')?;
    (end.is_empty() || end.starts_with(['\n', '\r'])).then_some((alert, marker + 1))
}

#[cfg(test)]
#[path = "alerts_tests.rs"]
mod tests;
