use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use fmc::keys::{Action, Focus, Keymap, Parser, Screen, State, Step, keymap};
use opentui::testing::TestApp;

use super::*;
use crate::app::{build, new_model, paint};
use crate::ui::hints::{DatabasePage, Mode, Pane, Prompt, Shown, hints_for, prompt_hints};

#[test]
fn a_tap_on_enter_presses_return() {
    let presses = hint_presses("Enter").expect("Enter has a tap");
    assert_eq!(presses.len(), 1);
    assert_eq!(presses[0].name, "return");
}

/// A tap must run what its hint names, as the key does: the parser sees a terminal's `Y` as `y` with Shift.
#[test]
fn a_tap_on_a_hint_runs_the_hints_action() {
    let reader = State {
        screen: Screen::Browse,
        focus: Focus::Reader,
        reader_ready: true,
        previewing: false,
        typing: false,
        table: false,
        database: false,
    };
    let database = State { database: true, ..reader };
    let table = State { table: true, ..reader };
    for (hint, state, action) in [
        ("y", database, Action::Copy),
        ("Y", database, Action::CopyRow),
        ("Q", database, Action::OpenQuery),
        ("V", table, Action::Visual),
        ("G", database, Action::Bottom),
        ("?", database, Action::Help),
        ("[", database, Action::Jump(-1)),
    ] {
        let mut parser = Parser::new(Keymap::defaults());
        let tap = &hint_presses(hint).expect("the hint has a tap")[0];
        assert_eq!(parser.feed(tap.key(), state), Step::Done(action), "a tap on `{hint}`");
    }
    // A tap is the press a terminal sends for the same character.
    for character in ['Y', 'Q', 'V', 'y', '/', ':'] {
        let real = name(&KeyEvent::new(KeyCode::Char(character), Modifiers::from_bits(0))).expect("a press");
        let tap = &hint_presses(&character.to_string()).expect("a tap")[0];
        assert_eq!((&tap.name, &tap.text, tap.shift), (&real.name, &real.text, real.shift), "{character}");
    }
}

#[test]
fn a_tap_on_gg_presses_g_twice() {
    assert_eq!(hint_presses("gg G").map(|presses| presses.len()), Some(2));
}

#[test]
fn quit_has_no_tap() {
    assert!(hint_presses("Ctrl+q").is_none());
}

#[test]
fn every_footer_key_taps_except_the_named_few() {
    // `^q` stays on the keyboard, `h l` and `{ }` are motions with two keys, `^←→` is a resize, and `type` is no key.
    let exempt = ["Ctrl+q", "h l", "{ }", "Ctrl+← →", "type"];
    let mut hints = Vec::new();
    for mode in [Mode::Browse, Mode::Diff] {
        for pane in [Pane::Files, Pane::Reader] {
            for wrap in [false, true] {
                for all_files in [false, true] {
                    for markdown in [None, Some(false), Some(true)] {
                        for image in [false, true] {
                            for open in [false, true] {
                                for sidebar_hidden in [false, true] {
                                    for hex in [false, true] {
                                        for database in [
                                            None,
                                            Some(DatabasePage::Tables),
                                            Some(DatabasePage::Grid),
                                            Some(DatabasePage::Row),
                                            Some(DatabasePage::Schema { rows: false }),
                                            Some(DatabasePage::Editor { result: false }),
                                            Some(DatabasePage::Editor { result: true }),
                                            Some(DatabasePage::NoResult),
                                            Some(DatabasePage::Results { row: false }),
                                            Some(DatabasePage::Results { row: true }),
                                        ] {
                                            let (table, keymap) = (false, Keymap::defaults_ref());
                                            let shown =
                                                Shown { markdown, image, hex, open, sidebar_hidden, table, database };
                                            hints.extend(hints_for(keymap, mode, pane, wrap, all_files, shown));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for prompt in [Prompt::Files, Prompt::Text, Prompt::Reader, Prompt::Command] {
        hints.extend(prompt_hints(prompt));
    }
    for (key, action) in hints {
        if !exempt.contains(&key.as_ref()) {
            assert!(hint_presses(&key).is_some(), "the hint `{key} {action}` has no tap");
        }
    }
}

/// A `keymap.json` that moves the list with `w` and `s` shows those keys in the footer, and the defaults stop showing
/// once `j` and `k` are unbound. The footer's row is read from the screen.
#[test]
fn a_remapped_move_shows_its_keys_in_the_footer() {
    let app = TestApp::new(80, 24);
    let model = Rc::new(RefCell::new(new_model(app.app(), PathBuf::from("/hogwarts"), None)));
    let ui = Rc::new(RefCell::new(build(app.app(), model.borrow().palette(), true)));
    let text = r#"{"browse.w": "move_down", "browse.s": "move_up", "browse.j": null, "browse.k": null, "browse.down": null, "browse.up": null}"#;
    model.borrow_mut().parser = Parser::new(keymap::parse(text).keymap);
    paint(app.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
    let frame = app.render();
    let screen: Vec<String> = (0..24).map(|y| frame.row(y)).collect();
    let screen = screen.join("\n");
    assert!(screen.contains("s w move"), "the footer shows the new keys:\n{screen}");
    assert!(!screen.contains("j k move"), "the defaults are gone:\n{screen}");
}

#[test]
fn super_is_cmd_and_alt_is_not() {
    let cmd_left = name(&KeyEvent::new(KeyCode::Left, Modifiers::SUPER)).expect("a press");
    assert_eq!(cmd_left.key().name, "left");
    assert!(cmd_left.cmd && !cmd_left.alt);
    let option_b = name(&KeyEvent::new(KeyCode::Char('b'), Modifiers::ALT)).expect("a press");
    assert!(option_b.alt && !option_b.cmd);
}
