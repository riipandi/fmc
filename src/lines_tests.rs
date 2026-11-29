use super::*;

fn lines(text: &[&str]) -> Lines {
    Lines::new(text.iter().map(|line| line.to_string()).collect())
}

#[test]
fn the_caret_starts_at_the_end_of_the_last_line() {
    let editor = lines(&["Hedwig", "Crookshanks"]);
    assert_eq!((editor.row(), editor.col()), (1, 11));
    assert_eq!(Lines::new(Vec::new()).lines(), [""], "no lines is one empty line");
}

#[test]
fn typing_inserts_at_the_caret_and_leaves_control_characters_out() {
    let mut editor = lines(&["Hogwarts"]);
    editor.home();
    editor.insert("The ");
    assert_eq!(editor.text(), "The Hogwarts");
    assert_eq!(editor.col(), 4);
    editor.insert("\t\u{7}");
    assert_eq!(editor.text(), "The Hogwarts", "a control character does not reach the line");
}

#[test]
fn enter_splits_the_line_at_the_caret_and_the_caret_starts_the_new_line() {
    let mut editor = lines(&["Harry Potter"]);
    for _ in 0..7 {
        editor.left();
    }
    assert_eq!(editor.col(), 5);
    editor.newline();
    assert_eq!(editor.lines(), ["Harry", " Potter"]);
    assert_eq!((editor.row(), editor.col()), (1, 0));
}

#[test]
fn backspace_removes_before_the_caret_and_joins_the_line_above_at_its_start() {
    let mut editor = lines(&["Dumbledore", "Snape"]);
    editor.home();
    editor.backspace();
    assert_eq!(editor.lines(), ["DumbledoreSnape"], "the lines join with no break between them");
    assert_eq!((editor.row(), editor.col()), (0, 10), "the caret sits where the lines met");
    editor.backspace();
    assert_eq!(editor.text(), "DumbledorSnape", "the caret's left character goes, which is the e of Dumbledore");
}

#[test]
fn delete_removes_at_the_caret_and_joins_the_next_line_at_the_end() {
    let mut editor = lines(&["Sophie", "Neveu"]);
    editor.up();
    editor.end();
    editor.delete();
    assert_eq!(editor.lines(), ["SophieNeveu"]);
    editor.home();
    editor.delete();
    assert_eq!(editor.text(), "ophieNeveu");
}

#[test]
fn the_caret_moves_across_lines_and_keeps_its_column_where_it_can() {
    let mut editor = lines(&["Langdon", "Vittoria Vetra", "Teabing"]);
    editor.up();
    editor.up();
    assert_eq!((editor.row(), editor.col()), (0, 7), "the column is clamped to the line's length");
    editor.right();
    assert_eq!((editor.row(), editor.col()), (1, 0), "right at a line end starts the next line");
    editor.left();
    assert_eq!((editor.row(), editor.col()), (0, 7), "left at a line start ends the line above");
    editor.down();
    assert_eq!((editor.row(), editor.col()), (1, 7), "down keeps the column");
    editor.down();
    editor.down();
    assert_eq!(editor.row(), 2, "down stops at the last line");
}

#[test]
fn the_caret_counts_characters_and_not_bytes() {
    let mut editor = lines(&["Café"]);
    assert_eq!(editor.col(), 4);
    editor.backspace();
    assert_eq!(editor.text(), "Caf");
    editor.insert("é");
    assert_eq!(editor.text(), "Café");
}
