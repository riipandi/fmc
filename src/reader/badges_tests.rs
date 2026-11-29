use super::*;

fn badge(label: &str, href: Option<&str>, colour: Option<&str>) -> Badge {
    Badge { label: label.into(), href: href.map(Into::into), colour: colour.map(Into::into) }
}

#[test]
fn linked_shields_badges_give_their_alt_text_link_and_colour() {
    let source = "[![Rust](https://img.shields.io/badge/Rust-1.92-orange)](https://hogwarts.test/rust) \
                  [![CI](https://img.shields.io/badge/CI-passing-green?style=flat)](https://hogwarts.test/ci)";
    assert_eq!(
        of_paragraph(source),
        Some(vec![
            badge("Rust", Some("https://hogwarts.test/rust"), Some("#fe7d37")),
            badge("CI", Some("https://hogwarts.test/ci"), Some("#97ca00")),
        ])
    );
}

#[test]
fn a_bare_remote_svg_is_a_badge_with_no_link_and_no_colour() {
    assert_eq!(of_paragraph("![Hermione](https://hogwarts.test/owl.svg)"), Some(vec![badge("Hermione", None, None)]));
}

#[test]
fn without_alt_text_the_label_and_message_come_from_the_path() {
    let badges = of_paragraph("![](https://img.shields.io/badge/Hogwarts__House-Gryffindor-7F0000)");
    assert_eq!(badges, Some(vec![badge("Hogwarts_House Gryffindor", None, Some("#7f0000"))]));
}

#[test]
fn the_colour_parameter_wins_and_hex_names_expand() {
    let source = "![Lumos](https://img.shields.io/badge/Lumos-light-blue?color=abc)";
    assert_eq!(of_paragraph(source), Some(vec![badge("Lumos", None, Some("#aabbcc"))]));
    assert_eq!(colour("lightgrey"), Some("#9f9f9f".into()));
    assert_eq!(colour("nope"), None);
}

#[test]
fn a_paragraph_with_any_other_content_is_not_a_badge_row() {
    assert_eq!(of_paragraph("Read [![x](https://img.shields.io/badge/x-y-z)](https://hogwarts.test)"), None);
    assert_eq!(of_paragraph("![Hagrid](https://hogwarts.test/hagrid.png)"), None);
    assert_eq!(of_paragraph("![Dobby](https://img.shields.io/badge/a-b-c) and text"), None);
    assert_eq!(of_paragraph("   "), None);
}
