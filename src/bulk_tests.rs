use super::*;
use crate::keys::Key;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(|name| PathBuf::from("/hogwarts/hogsmeade").join(name)).collect()
}

fn lines(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn key<'a>(name: &'a str, text: &'a str) -> Key<'a> {
    Key { name, text, ctrl: false, alt: false, shift: false, cmd: false }
}

#[test]
fn a_rename_plan_lists_only_the_lines_that_change_in_order() {
    let plan = rename_plan(
        &paths(&["owls.txt", "Honeydukes.md", "key.txt"]),
        &lines(&["owls.txt", "Honeydukes.md", "keys.txt"]),
    )
    .unwrap();
    assert_eq!(plan, vec![Change { path: PathBuf::from("/hogwarts/hogsmeade/key.txt"), to: "keys.txt".into() }]);
}

#[test]
fn a_rename_plan_refuses_a_line_count_that_differs_from_the_names() {
    let error = rename_plan(&paths(&["owls.txt", "key.txt"]), &lines(&["owls.txt"])).unwrap_err();
    assert_eq!(error, "The editor has 1 lines for 2 names, so nothing is renamed.");
}

#[test]
fn a_rename_plan_refuses_two_lines_that_name_one_entry_and_names_both_lines() {
    let error = rename_plan(&paths(&["a.txt", "b.txt"]), &lines(&["same.txt", "same.txt"])).unwrap_err();
    assert_eq!(error, "Lines 1 and 2 both name \"same.txt\", so nothing is renamed.");
}

#[test]
fn a_rename_plan_refuses_an_empty_line_a_dot_name_and_a_slash() {
    let empty = rename_plan(&paths(&["a.txt"]), &lines(&[""])).unwrap_err();
    assert_eq!(empty, "Line 1 is empty, so nothing is changed.");
    assert_eq!(rename_plan(&paths(&["a.txt"]), &lines(&[".."])).unwrap_err(), "Line 1 \"..\" is not a name.");
    let slash = rename_plan(&paths(&["a.txt"]), &lines(&["sub/a.txt"])).unwrap_err();
    assert_eq!(slash, "Line 1 \"sub/a.txt\" has a `/`; a name stays in its folder.");
}

#[test]
fn a_rename_plan_allows_one_name_in_two_folders() {
    let names = [PathBuf::from("/hogwarts/a/owls.txt"), PathBuf::from("/hogwarts/b/key.txt")];
    let plan = rename_plan(&names, &lines(&["same.txt", "same.txt"])).unwrap();
    assert_eq!(plan.len(), 2, "each folder has its own names");
}

#[test]
fn a_create_plan_makes_files_and_folders_and_skips_blank_lines() {
    let plan = create_plan(&lines(&["owls.txt", "", "  ", "Gringotts/", "vault.md"])).unwrap();
    assert_eq!(
        plan,
        vec![
            New { name: "owls.txt".into(), dir: false },
            New { name: "Gringotts".into(), dir: true },
            New { name: "vault.md".into(), dir: false },
        ]
    );
}

#[test]
fn a_create_plan_refuses_a_name_twice_and_a_bare_slash() {
    assert_eq!(
        create_plan(&lines(&["a", "b", "a"])).unwrap_err(),
        "Lines 1 and 3 both name \"a\", so nothing is created."
    );
    assert_eq!(create_plan(&lines(&["/"])).unwrap_err(), "Line 1 is empty, so nothing is changed.");
}

#[test]
fn the_editor_types_and_saves_or_closes_with_the_keys() {
    let mut editor = Editor::new(Purpose::Create, PathBuf::from("/hogwarts"), Vec::new(), Vec::new());
    assert_eq!(editor.key(key("o", "o")), Outcome::Stay);
    assert_eq!(editor.key(key("return", "\r")), Outcome::Stay, "Enter starts a new line");
    assert_eq!(editor.key(key("w", "w")), Outcome::Stay);
    assert_eq!(editor.lines.text(), "o\nw");
    let save = Key { name: "s", text: "s", ctrl: true, alt: false, shift: false, cmd: false };
    assert_eq!(editor.key(save), Outcome::Save, "Ctrl+s asks to save");
    assert_eq!(editor.key(key("escape", "\x1b")), Outcome::Close, "Esc closes the editor");
}

#[test]
fn the_review_takes_enter_to_confirm_and_esc_back_to_the_lines() {
    let mut editor = Editor::new(Purpose::Rename, PathBuf::from("/hogwarts"), paths(&["a.txt"]), lines(&["a.txt"]));
    editor.review = Some(vec![Change { path: PathBuf::from("/hogwarts/a.txt"), to: "b.txt".into() }]);
    assert_eq!(editor.key(key("return", "\r")), Outcome::Confirm);
    assert_eq!(editor.key(key("escape", "\x1b")), Outcome::Stay, "Esc in the review goes back, and the lines stay");
    assert!(editor.review.is_none());
}

#[test]
fn an_entry_follows_the_new_name_of_its_folder() {
    let change = |path: &str, to: &str| Change { path: PathBuf::from(path), to: to.into() };
    let batch = [change("/srv/vault", "gringotts"), change("/srv/vault/key.txt", "griphook.txt")];
    assert_eq!(paths_after(&batch), [Path::new("/srv/gringotts"), Path::new("/srv/gringotts/griphook.txt")]);
}
