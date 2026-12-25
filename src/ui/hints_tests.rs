//! The footer's key labels are written in the card's notation: a modifier is `Ctrl+` or `Alt+` and the card's own
//! display function writes it, so a key is never the caret or `alt+` form.

use std::collections::HashSet;

use fmc::keys::Keymap;

use super::{DatabasePage, Mode, Pane, Shown, hints_for};

/// The keys the card writes for the default bindings, one token per key.
fn card_keys(keymap: &Keymap) -> HashSet<String> {
    keymap.bindings().iter().flat_map(|binding| binding.keys.iter().map(|chord| chord.display())).collect()
}

#[test]
fn every_footer_key_of_the_default_keymap_is_written_as_the_card_writes_it() {
    let keymap = Keymap::defaults_ref();
    let card = card_keys(keymap);
    let states = [
        Shown::default(),
        Shown { open: true, ..Shown::default() },
        Shown { markdown: Some(true), open: true, ..Shown::default() },
        Shown { markdown: Some(false), open: true, sidebar_hidden: true, ..Shown::default() },
        Shown { table: true, ..Shown::default() },
        Shown { database: Some(DatabasePage::Tables), open: true, ..Shown::default() },
        Shown { database: Some(DatabasePage::Grid), open: true, ..Shown::default() },
        Shown { database: Some(DatabasePage::Row), open: true, ..Shown::default() },
        Shown { database: Some(DatabasePage::Schema { rows: false }), open: true, ..Shown::default() },
        Shown { image: true, ..Shown::default() },
        Shown { hex: true, open: true, ..Shown::default() },
    ];
    for mode in [Mode::Browse, Mode::Diff, Mode::Settings] {
        for pane in [Pane::Files, Pane::Reader] {
            for shown in states {
                for wrap in [false, true] {
                    for (key, action) in hints_for(keymap, mode, pane, wrap, true, shown) {
                        let key = key.as_ref();
                        assert!(!key.contains('^') && !key.contains("alt+"), "{mode:?} {pane:?}: {key} {action}");
                        for token in key.split(' ').filter(|t| t.starts_with("Ctrl+") || t.starts_with("Alt+")) {
                            assert!(card.contains(token), "{key} {action}: {token} is not a card key");
                        }
                    }
                }
            }
        }
    }
}
