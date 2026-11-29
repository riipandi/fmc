use super::*;

#[test]
fn each_kind_opens_on_its_own_line() {
    assert_eq!(opening("[!NOTE]\nUseful note."), Some((Alert::Note, 7)));
    assert_eq!(opening("[!TIP]\r\nDo this."), Some((Alert::Tip, 6)));
    assert_eq!(opening("[!IMPORTANT]"), Some((Alert::Important, 12)));
    assert_eq!(opening("[!WARNING]\nMind the stairs."), Some((Alert::Warning, 10)));
    assert_eq!(opening("[!CAUTION]\nWand snapped."), Some((Alert::Caution, 10)));
}

#[test]
fn a_marker_that_does_not_end_its_line_is_not_an_alert() {
    assert_eq!(opening("[!NOTE] more text"), None);
    assert_eq!(opening("[!note]\nlower case"), None);
    assert_eq!(opening("[!DANGER]\nno such kind"), None);
    assert_eq!(opening("Read [!NOTE]"), None);
}
