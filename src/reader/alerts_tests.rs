use super::*;

#[test]
fn an_escaped_marker_opens_an_alert_on_its_own_line() {
    assert_eq!(opening("\\[!NOTE]\nUseful note."), Some((Alert::Note, "[!NOTE]")));
    assert_eq!(opening("\\[!TIP]\r\nDo this."), Some((Alert::Tip, "[!TIP]")));
    assert_eq!(opening("\\[!IMPORTANT]"), Some((Alert::Important, "[!IMPORTANT]")));
    assert_eq!(opening("\\[!WARNING]\nMind the stairs."), Some((Alert::Warning, "[!WARNING]")));
    assert_eq!(opening("\\[!CAUTION]\nWand snapped."), Some((Alert::Caution, "[!CAUTION]")));
}

#[test]
fn a_marker_that_is_not_escaped_or_does_not_end_its_line_is_not_an_alert() {
    assert_eq!(opening("[!NOTE]\nOutside a quote."), None);
    assert_eq!(opening("\\[!NOTE] more text"), None);
    assert_eq!(opening("\\[!note]\nlower case"), None);
    assert_eq!(opening("\\[!DANGER]\nno such kind"), None);
}

#[test]
fn a_quote_marker_is_escaped_line_for_line_and_a_plain_one_is_not() {
    let source = "> [!NOTE]\n> Useful note.\n\n[!NOTE]\nOutside.\n";
    assert_eq!(escape_quotes(source), "> \\[!NOTE]\n> Useful note.\n\n[!NOTE]\nOutside.\n");
}

#[test]
fn a_nested_quote_and_a_crlf_line_keep_their_endings() {
    assert_eq!(escape_quotes("> > [!TIP]\r\n> > Do this.\r\n"), "> > \\[!TIP]\r\n> > Do this.\r\n");
    assert_eq!(escape_quotes("> [!NOTE] with text\n"), "> [!NOTE] with text\n");
}

#[test]
fn a_marker_in_a_fence_is_left_alone() {
    let fenced = "```md\n> [!NOTE]\n```\n";
    assert_eq!(escape_quotes(fenced), fenced);
}
