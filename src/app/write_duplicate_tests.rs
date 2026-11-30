//! `R` asks for the copy's name before it writes anything: the dialog opens with the name a paste would give, Esc
//! leaves the tree as it was, and only OK makes the copy. The harness is `write_tests.rs`'s.

use super::browsing;

#[test]
fn capital_r_writes_nothing_until_the_name_is_confirmed() {
    let b = browsing(&["robert-langdon.md"]);
    b.app.press("R");
    assert_eq!(b.dialog().map(|dialog| dialog.title), Some("Duplicate".into()), "the name dialog opens first");
    assert!(!b.has("robert-langdon copy.md"), "nothing is copied while the dialog is open");
    b.app.press("escape");
    assert!(b.dialog().is_none(), "Esc closes the dialog");
    assert!(!b.has("robert-langdon copy.md"), "Esc writes no copy");
    assert!(b.has("robert-langdon.md"), "the original stays");
}
