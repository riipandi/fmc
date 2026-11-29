//! The inline decoration of rendered paragraphs. A paragraph that is only badges draws each as a chip (`reader/badges.rs`),
//! and a paragraph that opens with an alert marker draws its label in the alert's colour (`reader/alerts.rs`). The view's
//! hook and the offscreen index both run `decorate`, so the text the search counts is the text drawn.

use std::borrow::Cow;

use fmc::reader::alerts::{self, Alert};
use fmc::reader::badges::{self, Badge};
use fmc::theme::{Hex, Palette};
use opentui::prelude::*;
use opentui::style::{Span, Style};
use opentui::widget::InlineSpan;

use super::styled::color;

/// The colours the decoration draws with: one per alert kind (in `Alert::ALL` order), and the chip's fill and text.
#[derive(Clone, Copy, Debug)]
pub struct Decor {
    alerts: [Color; 5],
    chip: Color,
    chip_text: Color,
}

impl Decor {
    /// The alert colours come from the palette's own roles: the accent, the added and modified colours, the keyword
    /// colour, and the error colour. A chip without a colour in its URL is the accent. Since v0.15.0.
    pub fn new(p: &Palette) -> Self {
        Self {
            alerts: [color(p.accent), color(p.added), color(p.syntax.keyword), color(p.modified), color(p.error)],
            chip: color(p.accent),
            chip_text: color(Hex::new("#ffffff")),
        }
    }

    /// Transparent colours, for the offscreen index: it counts the text, which the colours do not change.
    pub fn plain() -> Self {
        Self { alerts: [Color::TRANSPARENT; 5], chip: Color::TRANSPARENT, chip_text: Color::TRANSPARENT }
    }
}

/// The spans of one paragraph, decorated from its source: badges become chips, and an alert marker becomes its label.
/// Since v0.15.0.
pub fn decorate(spans: Vec<InlineSpan>, source: &str, decor: &Decor) -> Vec<InlineSpan> {
    if let Some(badges) = badges::of_paragraph(source) {
        return chips(&badges, decor);
    }
    match alerts::opening(source) {
        Some((alert, marker)) => label(spans, marker, alert, decor),
        None => spans,
    }
}

/// Each badge as a chip, the chips separated by a space. The paragraph's text is the badges alone, so the chips replace
/// every span, the link suffixes the engine adds included.
fn chips(badges: &[Badge], decor: &Decor) -> Vec<InlineSpan> {
    let mut out = Vec::with_capacity(badges.len() * 2);
    for (index, badge) in badges.iter().enumerate() {
        if index > 0 {
            out.push(InlineSpan::from(Span::raw(" ")));
        }
        let fill = badge.colour.as_deref().and_then(Hex::parse).map_or(decor.chip, color);
        let mut span = Span::styled(format!(" {} ", badge.label), Style::new().fg(decor.chip_text).bg(fill).bold());
        if let Some(href) = &badge.href {
            span = span.link(href.clone());
        }
        out.push(InlineSpan::from(span));
    }
    out
}

/// The marker at the start of the paragraph becomes the alert's label, in the alert's colour and bold; the text after the
/// marker stays in the style of the span it is in. The engine may split a marker over spans (an escaped `[` is one span),
/// so the marker is matched across them. A paragraph whose spans do not spell the marker is left as it is.
fn label(spans: Vec<InlineSpan>, marker: &str, alert: Alert, decor: &Decor) -> Vec<InlineSpan> {
    let (mut pos, mut index, mut leftover) = (0, 0, None);
    while pos < marker.len() {
        let Some(content) = spans.get(index).map(|span| span.span.content.to_string()) else { return spans };
        let remaining = &marker[pos..];
        if content.len() <= remaining.len() {
            if !remaining.starts_with(&content) {
                return spans;
            }
            pos += content.len();
            index += 1;
        } else {
            if !content.starts_with(remaining) {
                return spans;
            }
            leftover = Some(content[remaining.len()..].to_owned());
            pos = marker.len();
        }
    }
    let mut tail = spans;
    let rest = tail.split_off(index);
    let label = Span::styled(alert.label(), Style::new().fg(decor.alerts[alert as usize]).bold());
    let mut out = vec![InlineSpan::from(label)];
    let mut rest = rest.into_iter();
    if let (Some(text), Some(mut first)) = (leftover.filter(|text| !text.is_empty()), rest.next()) {
        first.span.content = Cow::Owned(text);
        out.push(first);
    }
    out.extend(rest);
    out
}

#[cfg(test)]
#[path = "markdown_decor_tests.rs"]
mod tests;
