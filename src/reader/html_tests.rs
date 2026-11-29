use super::*;

fn names(text: &str) -> Vec<(String, bool)> {
    tags(text).expect("tags").into_iter().map(|tag| (tag.name, tag.closing)).collect()
}

#[test]
fn tags_come_in_order_with_their_closing_marks() {
    assert_eq!(
        names("<h1>\n  <picture>\n</picture>\n</h1>"),
        [("h1", false), ("picture", false), ("picture", true), ("h1", true)].map(|(n, c)| (n.to_owned(), c))
    );
}

#[test]
fn attributes_read_quoted_unquoted_and_bare() {
    let tag = &tags(r#"<img alt="fmc" src='a b.png' width=392 hidden>"#).expect("tags")[0];
    assert_eq!(tag.attr("alt"), Some("fmc"));
    assert_eq!(tag.attr("src"), Some("a b.png"));
    assert_eq!(tag.attr("width"), Some("392"));
    assert_eq!(tag.attr("hidden"), Some(""));
    assert_eq!(tag.attr("missing"), None);
}

#[test]
fn names_and_attribute_keys_read_lowercase_and_self_closing_tags_parse() {
    let tag = &tags(r#"<IMG SRC="a.png"/>"#).expect("tags")[0];
    assert_eq!((tag.name.as_str(), tag.attr("src")), ("img", Some("a.png")));
}

#[test]
fn text_a_comment_or_a_broken_tag_is_not_tags() {
    for text in [
        "Caption <img src=\"a.png\">",
        "<img src=\"a.png\">Caption",
        "<!-- note --><img src=\"a.png\">",
        "<img src=\"a.png\"",
        "<img src=\"a.png",
        "<>",
        "< img>",
        "<img /x>",
    ] {
        assert_eq!(tags(text), None, "{text}");
    }
}

#[test]
fn an_empty_text_has_no_tags() {
    assert_eq!(tags("  \n "), Some(Vec::new()));
}

fn simple(text: &str) -> String {
    simplified(text).into_owned()
}

#[test]
fn a_line_break_tag_is_a_space_and_keeps_the_line() {
    assert_eq!(simple("Sirius<br>Black<br/>and<br />Lupin\n"), "Sirius Black and Lupin\n");
}

#[test]
fn kbd_is_an_inline_code_span() {
    assert_eq!(simple("Press <kbd>Ctrl</kbd>+<kbd>q</kbd>.\n"), "Press `Ctrl`+`q`.\n");
}

#[test]
fn code_is_an_inline_code_span_too() {
    assert_eq!(simple("Run <code>fmc</code> now.\n"), "Run `fmc` now.\n");
}

#[test]
fn details_and_summary_show_the_summary_with_a_marker() {
    let source = "<details>\n<summary>Spells</summary>\n\nLumos.\n</details>\n";
    assert_eq!(simple(source), "\n▸ Spells\n\nLumos.\n\n");
}

#[test]
fn text_grouping_wrappers_go_and_their_text_stays() {
    assert_eq!(simple("<p align=\"center\">Hogwarts</p>\n<div>Gryffindor</div>\n"), "Hogwarts\nGryffindor\n");
    assert_eq!(simple("<sub>small</sub> and <sup>up</sup>\n"), "small and up\n");
}

#[test]
fn a_comment_is_removed_on_one_line_or_across_lines() {
    assert_eq!(simple("a <!-- hidden --> b\n"), "a  b\n");
    assert_eq!(simple("a\n<!--\nDumbledore\n-->\nb\n"), "a\n\n\n\nb\n");
}

#[test]
fn fenced_code_and_code_spans_keep_their_tags() {
    let fenced = "```html\n<br>\n```\n";
    assert_eq!(simple(fenced), fenced);
    assert_eq!(simple("`<br>` and <br>\n"), "`<br>` and  \n");
}

#[test]
fn the_rewrite_keeps_the_line_count_and_the_line_endings() {
    let source = "<p>Ron</p>\r\n<!--\n\n-->\r\nHermione<br>Harry\r\n\r\n";
    let rewritten = simple(source);
    assert_eq!(rewritten.matches('\n').count(), source.matches('\n').count());
    assert_eq!(rewritten, "Ron\r\n\n\n\r\nHermione Harry\r\n\r\n");
}

#[test]
fn a_source_without_a_tag_is_borrowed() {
    assert!(matches!(simplified("# Gryffindor\n"), Cow::Borrowed(_)));
}
