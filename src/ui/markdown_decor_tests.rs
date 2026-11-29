use fmc::theme::DARK;

use super::*;

fn plain_span(text: &str) -> InlineSpan {
    InlineSpan::from(Span::raw(text.to_owned()))
}

#[test]
fn a_badge_row_is_chips_and_the_link_suffixes_go() {
    let source = "[![Rust](https://img.shields.io/badge/Rust-1.92-orange)](https://hogwarts.test/rust) \
                  [![CI](https://img.shields.io/badge/CI-passing-green)](https://hogwarts.test/ci)";
    let spans = vec![plain_span("Rust"), plain_span(" (https://hogwarts.test/rust)")];
    let chips = decorate(spans, source, &Decor::new(&DARK));
    let texts: Vec<&str> = chips.iter().map(|span| span.span.content.as_ref()).collect();
    assert_eq!(texts, [" Rust ", " ", " CI "]);
    assert_eq!(chips[0].span.style.bg, Some(color(Hex::new("#fe7d37"))));
    assert_eq!(chips[2].span.style.bg, Some(color(Hex::new("#97ca00"))));
    assert_eq!(chips[0].span.link.as_deref(), Some("https://hogwarts.test/rust"));
}

#[test]
fn an_alert_marker_becomes_its_label_and_the_rest_keeps_its_text() {
    let source = "\\[!WARNING]\nMind the stairs.";
    let spans = vec![plain_span("[!WARNING]\nMind the stairs.")];
    let out = decorate(spans, source, &Decor::new(&DARK));
    let texts: Vec<&str> = out.iter().map(|span| span.span.content.as_ref()).collect();
    assert_eq!(texts, ["⚠ Warning", "\nMind the stairs."]);
    assert_eq!(out[0].span.style.fg, Some(color(DARK.modified)));
}

#[test]
fn a_paragraph_that_is_neither_is_left_alone() {
    let spans = vec![plain_span("Lumos, and [a link](https://hogwarts.test).")];
    let out = decorate(spans.clone(), "Lumos, and [a link](https://hogwarts.test).", &Decor::new(&DARK));
    assert_eq!(out, spans);
}

#[test]
fn a_marker_the_engine_split_over_spans_still_becomes_the_label() {
    let source = "\\[!TIP]\nDo this.";
    let spans = vec![plain_span("["), plain_span("!TIP]\nDo this.")];
    let out = decorate(spans, source, &Decor::new(&DARK));
    let texts: Vec<&str> = out.iter().map(|span| span.span.content.as_ref()).collect();
    assert_eq!(texts, ["✦ Tip", "\nDo this."]);
}
