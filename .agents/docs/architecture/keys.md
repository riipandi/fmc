# Architecture: Keys

updated: 2026-12-25T00:58:40+07:00

Key table, keymap, prompts, and key hints. The record format and the list of every record: `../architecture.md`.

## Keys are dispatched from one key table through a pure pending-key parser

Context: Scouter keeps a keymap for `?` and `--help` (`scouter:src/core/keymap.ts:3-55`) but writes footer hints by hand (`scouter:src/ui/footer-hints.ts`), which let the help card drift from the real keys (`research/scouter-inventory.md` §4.7). The modal editor studied in `research/editor-study.md` uses a pure parser that returns `More`, `Bad`, or `Done` over pending keys.

Decision: one key table drives dispatch and the `?` card (`--help` lists no keys since 2026-11-27); a pure parser over pending keys (counts included) returns `More | Bad | Done`, tested with key-sequence tables. The keys and dispatch order are Scouter's (`research/scouter-inventory.md` §4).

Correction (plan-00015 phase 4): the table is true from that phase, in code (`keys/bindings.rs`), read through the merged keymap (`keys/keymap.rs`). Before it, dispatch was the `match` arms of `keys/parser.rs`, and the card and `--help` were hand-written, so this record's claim was not yet true.

Consequences:

- (positive) Help and dispatch cannot drift; key handling is unit-testable without a terminal.
- (negative) Footer hints stay per context as in Scouter, so they keep their own table.

Alternatives considered:

- A Neovim-style grammar — rejected: `Tab`, `?`, `q`, `w`, `d`, `y`, `m` mean other things in Scouter (`research/editor-study.md` §4); parked as an alternate keymap in the roadmap.

## The default keys are one table, and keymap.json merges over it

Context: Scouter's keys are a fixed list (`scouter:src/core/keymap.ts:3-55`), and its dispatch is a chain of checks (`scouter:src/app/app.ts:760-800`, `handleBrowserKey`, `handleViewerKey`, `handleDiffKey`). fmc's dispatch was the `match` arms of `keys/parser.rs`, so the card and the dispatch could drift. RI-13 asks for user keys in `keymap.json`; the owner chose a file read at start and edited by hand (plan-00015, D11 (a)).

Decision: the default keys are rows of `keys/bindings.rs` (`DEFAULTS`: context, key, typing, action). `keys/keymap.rs` merges the file over them: a user row comes first, a user row at the same context and key replaces the default, and `null` removes it. The parser walks the merged rows (plan-00015, A8), and a pending sequence reads the same rows, so a longer binding that starts with a default key makes that key wait. Count digits and `z` stay in code. The defaults were checked against the old arms with a differential run over 945,024 key, state, and key-pair cases (2026-11-27): no `Step` differs, and `keys/tests.rs` passes unchanged.

Consequences:

- (positive) The defaults and the card read one table, so a key is bound in one place.
- (positive) A rebound key works in the parser and on the card, with no second list to edit.
- (negative) Each row carries its modifier rule in data (`ctrl-`, `alt-`, `*-`, Shift on a letter); a new row needs the rule that its old arm had (`rust.md`, "A key is bound in one row").
- (negative) Count digits and `z` cannot be rebound.

Alternatives considered:

- A second parser beside the match arms — rejected (plan-00015, A8): the card and the dispatch would drift again.
- An in-UI rebinding with a key-capture step (plan-00015, D11 (b)) — rejected for this plan: the legacy encoding cannot send some keys, so a capture cannot finish for them; the owner chose the file.

## Approved deviation: the keys can be changed in keymap.json

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's keys are fixed (`scouter:src/core/keymap.ts:3-55`), and it has no configuration file (`scouter:docs/decision/0001-read-only-and-minimal.md:7`).

Decision: `$XDG_CONFIG_HOME/fmc/keymap.json`, or `~/.config/fmc/keymap.json`, rebinds keys. Each entry is `"<context>.<key>": "<action>"` to bind, or `null` to unbind a default. The file is read at start and never written. The default keys are unchanged, and the card and `--help` show the merged keys. The owner approved the file on 2026-11-27 (plan-00015, D11 (a) and D13 (a); RI-13). The shape and names are in `docs/keymaps.md` and `docs/configuration.md`.

Consequences:

- (positive) A key a terminal cannot send, or one that clashes with a terminal's own, can move to another key.
- (negative) A restart applies a change; a rebind is not checked against other keys beyond the rule that the first matching row wins.
- (negative) A bad entry is skipped with a notice, so a typo costs one key, and the owner must read the footer or the stderr line to see it.

Alternatives considered:

- In-UI rebinding with a key-capture step (D11 (b)) — rejected: the owner chose the file (see the record above).
- JSONC with comments (D10 (b)) — rejected: strict JSON, as the settings file (D10 (a)).

## A bad keymap entry is skipped with a notice that names its line, and the rest apply

Context: a user file can name an unknown action or context, or a key name fmc does not know. RI-13 asks that a bad file is not applied; the owner's answer (plan-00015, A11) is that only the bad entry is skipped. The bad-file rule of the settings file (a file that is not a JSON object keeps every default) applies to a file that is not an object or not JSON.

Decision: each entry is checked alone (`keys/keymap.rs` `parse`). A skipped entry gives one notice, `keymap.json line N: "<entry>": <reason>.`, where N is the entry's line in the file; the other entries apply. A file that is not a JSON object, or is not JSON, keeps every default and gives one notice. The file is read by `services/mod.rs` `read_config`, which refuses a file past 1 MiB and a FIFO before it is opened; the settings file, the theme files, and `keymap.json` all read through it (plan-00015 phase 6). The notices show in the footer at start, after the settings' and the themes' notices (A18). `--help` prints them to stderr.

Consequences:

- (positive) One typo costs one key, and the notice names the line to fix.
- (negative) `serde_json` keeps no line numbers, so a skipped entry's line is found by searching the text, once per skipped entry (`keys/keymap.rs` `line_of`).
- (negative) A FIFO put in place between the check and the open could still block the startup read; only someone who can write the config folder can do that.

Alternatives considered:

- Refusing the whole file at the first bad entry — rejected (A11): one typo would drop every rebind.
- A JSON parser that keeps line numbers — rejected: it needs a dependency the rules do not approve.

## The `?` card shows the merged keys

Context: the card used a hand-written list (`keys/mod.rs` `KEY_SECTIONS`). A rebound key would show its old label, and a new key would show nowhere (plan-00015, A10).

Decision: each card row with actions (`ROW_ACTIONS`) lists the merged keys of those actions. A row keeps its fixed label while its keys are still the defaults, so the card with no file is the card of the previous phase. A binding of an action that has a row joins that row, so a rebound key shows on its action's row. A binding of an action with no row (for example `move_page_down`, which no row names) gets a row of its own under its context's section. Rows without actions (`120G`, `zz`, `: q`) stay fixed text. Read this way, plan-00015 A10's "a new binding gets its own row" applies to actions with no row; the owner may want the other reading.

Consequences:

- (positive) A rebound key shows on the row the user looks at. `--help` lists no keys, so it cannot disagree (the owner, 2026-11-27).
- (negative) A row whose keys are all unbound reads `unbound`.
- (negative) A second key for a documented action joins its row rather than getting its own, which is the reading above.

Amended 2026-11-30 (coordinator-delegated, plan-00033 D7; C15): a row's keys are read in its section's contexts (`Keymap::keys_in`, `keys/mod.rs` `section_contexts`), so a key bound to the row's action in another context does not show on it. Before, the action alone decided, and a key the list no longer used could still show on a list row.

Alternatives considered:

- A separate "custom keys" section — rejected (A10): it repeats what the table already says.

## Approved deviation: the `?` card lists the Mouse section (superseded)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `--help` prints a Mouse section; the `?` card omits it (`scouter:src/ui/help.ts:55`).

Superseded on 2026-11-26 by "`?` opens the key list as a table in the reader"; the Mouse section lives in that page.

Decision: the `?` card shows the Mouse section too, drawn from the same key table. Approved by the owner on 2026-11-26.

Consequences:

- (positive) `?` and `--help` agree.
- (negative) The card is taller than Scouter's; at small heights it scrolls or clips the same way Scouter's card does with its other sections.

Alternatives considered:

- Reproduce the omission — rejected by the owner.

## Approved deviation: `Ctrl+q` quits, plain `q` does not

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter quits on `q` or `Ctrl+c`, also from inside the help overlay (`scouter:src/core/keys.ts:7-9`, `src/app/app.ts:740-744`).

Decision: `Ctrl+q` (shown `^q`) and `Ctrl+c` quit; plain `q` does nothing at the global level. `--help`, the `?` card, the footer hints, the welcome hint card, and `docs/keymaps.md` say `^q`. Approved by the owner on 2026-11-26.

Consequences:

- (positive) No quit on a stray key; `q` is free for file-manager actions later.
- (negative) Scouter users' muscle memory for `q` stops working.

Alternatives considered:

- `Ctrl+q` in addition to `q` — rejected by the owner.

## Approved deviation: `?` opens the key list as a table in the reader

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's `?` draws a centred help card over the panes and consumes the next key (`scouter:src/ui/help.ts`, `src/app/app.ts:746-750`).

Decision: `?` opens a "Keys" page in the reader pane: tables of `Action | Key` with the key table's own sections (Scouter's card groups, Browse, Reader, Changes, Everywhere, and Mouse, with Files split from Browse), each section's rows grouped by act (the owner, 2026-11-27: action column first, related acts together; `--help` keeps the keys first), generated from the key table and drawn with the Markdown table renderer. `--help` no longer lists the keys: it prints the usage, the arguments, the options, and where the keys, the settings, and the docs are (`args.rs` `help_text`; the owner, 2026-11-27, who found the key list in `--help` of little use). Scouter's `--help` lists every key. `?` moves focus to the reader so the reader keys scroll the page; `?` or `Esc` restores the previous document, its scroll position, and the previous focus. Search follows rendered Markdown (Scouter refuses `/` there, `scouter:src/app/app.ts:999-1005`): `/` works in the key page's rendered view too, as in any rendered Markdown file (approved deviation, plan-00010, 2026-11-27). This replaces the card, and with it the earlier deviation that added the Mouse section to the card. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The full list is readable, scrollable, and searchable; it always matches the dispatch table.
- (negative) The help no longer floats over the current view; the reader's document is swapped out while it is open.

Alternatives considered:

- Keep Scouter's card and add the table under another key — rejected by the owner.

## Approved deviation: `q` closes the open document or screen

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter `q` quits from anywhere (`scouter:src/core/keys.ts:7-9`). fmc moved quitting to `Ctrl+q` (record above), which left `q` unbound. Scouter has no key that closes a document: the reader shows the welcome screen only before the first open.

Decision: with focus in the tree or the reader, `q` closes the open document and shows the welcome screen; focus moves to the tree and the file's row stays selected. With no document open, `q` does nothing. On the Keys page, `q` acts as `?`/`Esc` and returns to the previous document. On the Changes screen, `q` goes back to browsing, as `d` does (lands with plan-00001 W5). In a prompt (finder, search), `q` is typed as text; `Esc` closes it, as in Scouter. Approved by the owner on 2026-11-26.

Consequences:

- (positive) A Neovim-like way to put a buffer away; the welcome hints come back.
- (negative) `q` means different things on different screens; muscle memory from Scouter (`q` quits) now closes instead.

Alternatives considered:

- `q` returns to the previously opened document — rejected by the owner.
- `q` only with reader focus — rejected by the owner.

## Approved deviation: `[` and `]` jump in the sidebar and the reader

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter `[` and `]` step hunks on the changes screen (`scouter:src/app/app.ts`, diff keys) and do nothing while browsing.

Decision: while browsing, `]` moves the sidebar selection down by `sidebar_jump` rows (default 2) and `[` up; in the reader `]` scrolls down by `reader_jump` lines (default 5) and `[` up. Both values come from `settings.json`. On the changes screen `[`/`]` keep stepping hunks. Approved by the owner on 2026-11-27.

Consequences:

- (positive) A middle step between one row and a page.
- (negative) `[`/`]` mean different things on the two screens.

## Approved deviation: `:q` quits, as in Neovim

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter quits with `q` or `Ctrl+c`; fmc moved quitting to `Ctrl+q` (record above). `:` is unbound in both.

Decision: `:` outside a prompt opens a one-line command prompt in the footer, Neovim style. `q`, `q!`, `qa`, `qa!`, and `quit` quit on Enter; `Esc` or an empty Enter cancels; anything else shows `Not a command: <text>`. No other commands in this step. `Ctrl+q` and `Ctrl+c` still quit. Approved by the owner on 2026-11-27 (the prompt shape is the agent's pick, open to change).

Consequences:

- (positive) Neovim muscle memory quits fmc.
- (negative) A new prompt mode; `:` is no longer free for another binding.

## Approved deviation: the prompts edit at a caret, by word and by line

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's finder query, its in-file search, and its footer prompts only add a character at the end and delete the last one. The caret is always at the end: the finder draws the `▎` after the query (`scouter:src/find/file-finder.ts:49-55`), and its keys edit with `query.slice(0, -1)` and `query + key.sequence` (`scouter:src/find/file-finder.ts:140-154`). The in-file search does the same (`scouter:src/reader/document-search.ts:38-52`). fmc's dialog name field already edits by word and by line through OpenTUI's `Input`. The owner asked that every text input take Ctrl or Option with the arrows (2026-11-28). Scouter has no `:` line; fmc's own takes the same edits.

Decision (owner, 2026-11-28):

- The finder's query, the in-file search, and the `:` line hold a caret. `←` and `→` move it by one character. `Option+←` and `Option+→`, and `Ctrl+←` and `Ctrl+→`, move it by word. `Option+Delete` and `Option+D` delete the word after it, and `Option+Backspace` and `Ctrl+W` the word before it. `Cmd+←` and `Ctrl+A` go to the start of the line, `Cmd+→` and `Ctrl+E` to the end, `Cmd+Backspace` and `Ctrl+U` delete to the start, and `Ctrl+K` deletes to the end. These are the dialog name field's keys (`line_edit.rs` `edit_of`), so a key does the same thing in every text input.
- A word is what OpenTUI's `Input` finds. The native rule at the locked 0.9.9 tag is `packages/native/src/edit-buffer.zig` `getNextWordBoundary` and `getPrevWordBoundary`, with the breaks in `utf8.zig` (`asciiLayoutWrapBreakKind`, `unicodeLayoutWrapBreakKind`, `isCjkAsciiTransition`, and `isWordBoundary`). The crate ships only the native query, so `line_edit_tests.rs` carries the cases of OpenTUI's own test, `tests/edit-buffer_test.zig` "word boundary and line end walks", with CJK positions in characters.
- An edit that changes the text runs what typing runs: the finder finds again and the list follows, and the in-file search finds its hits again. A caret move runs nothing, so it keeps the search's hit and the finder's list.
- While a prompt or a dialog is open, its edit keys reach it before the global bindings (`app/capture.rs` `prompt_takes`). So `Ctrl+←` and `Ctrl+→` edit the query and do not resize the sidebar. Plain keys, Esc, Enter, Tab, and `↑` `↓` keep their meaning, and `Ctrl+F` still flips fuzzy matching.
- The prompt's bar draws the caret where it is, with the same glyph and colours. A query wider than the bar shows the part around the caret, with `…` where text is cut. The wide footer's search prompt draws its glyph and count as the finder's bar does; it used to show the search's text as a notice.

Consequences:

- (positive) A typo in the middle of a query is fixed in place, and the same keys work in the finder, the search, the `:` line, and the dialogs.
- (positive) The word rule is OpenTUI's, so a word here is a word in the dialog's field.
- (negative) In the in-file search, `Ctrl+U` deletes to the start of the query while the prompt is open; it scrolled half a page before. `Esc` closes the prompt, and then `Ctrl+U` scrolls again.
- (negative) The word rule lives in OpenTUI's native library, which the crate does not ship as source. `line_edit_tests.rs` is the check: when OpenTUI moves, its test cases are read again from the new tag.
- (negative) The caret is a glyph, so it takes one column; a long query is cut around it.

Alternatives considered:

- Append-only prompts, as Scouter has: rejected by the owner's request.
- Unicode word segmentation: rejected. It would differ from the dialog's field, which OpenTUI draws, and it needs a crate the owner has not approved.
- OpenTUI's `Input` for each prompt: rejected. Each prompt is a `Text` in a bar the app paints, and an `Input` takes the keyboard focus, which the prompts keep for the list and the reader.

## Decision: the footer's key hints read the merged keymap, in their context

Context: the footer's hints were fixed text (`ui/hints.rs`), while the `?` card read the merged keymap. A key the user moved showed its old label in the footer. The card and the footer also read an action in every context, so a key bound to the same action in the changes screen showed on a list row after the user had unbound it in the list (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C15, C16): `Keymap::keys_in(contexts, actions)` lists the keys of the actions bound in the given contexts and in `everywhere`, each once, in table order. Each footer hint names its actions (`ui/hints.rs` `bound`), and the hints' contexts follow the pane (`contexts`: the table, the changes lists, the reader, the file list). A hint keeps its fixed label while its actions keep their default keys, as a card row does, so the default footer reads as it did; an action with no key reads `unbound`. The prompts and the Settings page keep fixed keys, since their keys are not the keymap's. The defaults are built once (`Keymap::defaults_ref`), because the footer compares on each paint. The footer's rows are rendered from the keymap the app holds (`Parser::keymap`).

Consequences:

- (positive) A rebound key shows its new key in the footer and on the card, and the footer lists the keys of the pane the user is in.
- (negative) A footer key is a tap only when it is one key the taps know (`app/keys.rs` `hint_presses`): a remapped `^b` or `alt+x` shows, but a tap on it does nothing.
- (negative) Below 80 columns the hints are ranked by the displayed key, so a remapped key ranks last and can be cut from a short row.

Alternatives considered:

- Build the hints from the card's rows — rejected: a hint names its action in a word of its own (`open`, `files`), and the card's rows carry longer text.
- Keep the fixed label and mark the changed key — rejected: the old key would still show.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: one key notation, `Ctrl+` and `Alt+`, on the card and in the footer

Context: the footer wrote `^q`, `^d ^u`, `^o alt+i`, and `^←→` as fixed labels (`ui/hints.rs`), while the card's formatted rows wrote `Ctrl+/` and `Ctrl+o Alt+i` (`Chord::display`) and its fixed labels wrote `^q ^c` and `^f ^b b ^d ^u`. The owner asked for one style, and the card's formatter is the reference (plan-00033 D8, C27).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D8 and C27): a key is written the way `Chord::display` writes it on the card: `Ctrl+q`, `Alt+i`, `Ctrl+← →`, `Ctrl+d Ctrl+u`, and `zz` for a sequence of plain letters. The card's fixed labels, the footer's fixed labels, the welcome card, and `docs/keymaps.md` follow it. `ui/hints_tests.rs` checks every footer key of the default keymap, on each screen state, for no `^` and no `alt+`, and each `Ctrl+` or `Alt+` token must be a key the formatter writes for a default binding. `keys/tests.rs` checks the card's labels the same way. `app/keys.rs` `hint_presses` reads the new labels, so a footer tap still presses the key. The Reader paging row's card label now matches its `KEY_SECTIONS` label, so a remapped paging key shows on that row, as the other rows do.

Consequences:

- (positive) A key reads the same on the card and in the footer, and the footer's key is one the card would name.
- (negative) A `Ctrl+` key takes three more characters on the footer, so at 80 columns the footer drops a hint sooner (`footer_tests.rs` pins the new width).

Alternatives considered:

- Use `^` everywhere — rejected: a remapped row is written by the formatter with `Ctrl+`, so the caret would make the defaults and a remap disagree.
- Build every footer label from the keymap — rejected: a footer label is short by design (`j k`, `Ctrl+q`), and a default footer must keep its text and width (C16).

Recorded 2026-11-30 (coordinator-delegated).

## Notes

Note (2026-11-26, plan-00001 W5): a knock-on of the `Ctrl+q` record above. The footer hint `^q quit` is one column wider than Scouter's `q quit`, so Scouter's own fit (`scouter:src/ui/footer.ts` `fitHints`, width minus 2) drops one more hint at 80 columns; on the changes screen that is `a one file`. Accepted as a consequence of the approved key change; the key list always shows every key.
