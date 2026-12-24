# Architecture: Layout

updated: 2026-12-25T00:58:40+07:00

Tiers, panes, footer, welcome screen, notices, and shared colours. The record format and the list of every record: `../architecture.md`.

## Approved deviation: a click focuses the pane under the pointer

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter only rows take a click: a tree row (`scouter:src/explorer/explorer.ts:190`), a change row (`src/diff/changes.ts:188`), and a diff header (`src/diff/diff-blocks.ts:468`). A click elsewhere in a pane, for example in the reader text, does not move the focus; `Tab` does.

Decision: a left click anywhere in a pane (the tree, the reader, the changes list, the diff body), including its scrollbar, focuses that pane. A click on a row keeps its action (open, toggle, select, fold) as before; in the reader a press still starts a drag-select. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The mouse can move the focus without `Tab`.
- (negative) A click in the reader now changes the focus and the footer hints, where Scouter changes nothing.

Alternatives considered:

- Keep Scouter's row-only clicks — rejected by the owner.

## Approved deviation: the sidebar hides below 80 columns, and a border mark or `Ctrl+/` shows or hides it

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter always draws the sidebar. Its width is a quarter of the terminal within 28 to 40 columns, constrained so the reader keeps at least 28 (`scouter:src/explorer/sidebar-resizer.ts:48-53`), and no key or click hides it. `Ctrl+/` is unbound there; Scouter binds `/` only (`scouter:src/app/app.ts:931,965`). A live probe in Rex at 80x24 logged that `Ctrl+/` reaches fmc as `Char('/')` with Ctrl under the Kitty keyboard protocol that OpenTUI enables (`opentui-0.9.9/src/host.rs:147`), and as `Char('_')` with Ctrl from the legacy byte `0x1F` (`opentui-0.9.9/src/input/core_tests.rs:202`).

Decision: below 80 columns the sidebar hides on its own, and the reader takes the full width. At 80 columns or more the layout is Scouter's, so the 80x24 captures do not change. `Ctrl+/`, or a click on the mark on the border, flips the current state: `«` on the sidebar's border while it is shown, `»` on the reader's left border while it is hidden. A manual choice holds until the width crosses 80 again, and a crossing resets to the automatic state. When the focused sidebar hides, the focus moves to the reader. The width is saved across runs in `meta/state.json`; the visibility is not ("Approved deviation: fmc remembers its UI state in meta/state.json"). Approved by the owner on 2026-11-26. Amended by the owner on 2026-11-27: while no document is open (the welcome screen), the sidebar stays shown at any width, and the 80-column rule applies once a document opens; `q` closing the document brings the list back. The mark sits on the top border row (`«` left of the sidebar's top-right corner; `»` at the reader's top-left corner). While hidden: the footer shows `^/ sidebar` and drops `Tab files`; `Tab`, `Esc`, and `Ctrl+←`/`Ctrl+→` neither focus nor resize the sidebar. `Ctrl+_` is bound with `Ctrl+/`, because the legacy encoding (Terminal.app) sends `0x1F`, which OpenTUI reports as `Ctrl+_`.

Consequences:

- (positive) A narrow terminal gets a full-width reader, and 80x24 keeps Scouter's layout.
- (negative) Below 80 columns the tree is out of sight until it is toggled back, where Scouter always shows it.

Alternatives considered:

- Hide below 60 columns — rejected by the owner: a cramped reader from 60 to 79.
- Hide below 100 columns — rejected by the owner: it hides the sidebar at 80x24 and changes every parity capture.
- The sidebar title as the click target — rejected by the owner: hard to see, and nothing to click once the sidebar is hidden.

## Approved deviation: a phone layout below 80 columns

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the owner runs fmc in Rex on a phone (narrow terminal, touch: a tap is a left click, a swipe is the wheel, keys like Esc and Ctrl are hard to type). The phone audit (`audit/audit-00002-mobile.md`, proposals P1 to P8) found a one-cell `»` target, a 12–17 cell sidebar below 56 columns, keyboard-only actions, cut names, and a clipped welcome. Scouter has no narrow-terminal layout.

Decision (owner, 2026-11-27). Everything here applies only below 80 columns, so the layout at 80 columns and wider stays Scouter's (plus the earlier records), except P7:

- P1: while the sidebar is hidden, a tap anywhere on the reader's header row shows it (and focuses it, as the `»` mark does). The `»` mark stays.
- P3: below 60 columns the shown sidebar is a full-width drawer over the reader. Opening a file (Enter or a tap on a file) closes the drawer and shows the reader; `Ctrl+/` or a tap on the header row toggles it. This amends "the sidebar hides below 80 columns" for widths below 60. Amended by the owner on 2026-11-27: below 60 columns the welcome screen shows full width with the list hidden (overriding, for these widths only, the rule that the welcome keeps the sidebar); a header tap opens the list as the drawer and a second tap hides it. While the drawer covers the reader, auto-preview does not run (the reader is not visible, and a preview would close the drawer); a tap or Enter on a file opens it and closes the drawer. The duplicate `[ ]` row in the key list is removed (agent decision: a bug in fmc's own key list, not a Scouter screen).
- P2: footer hints are tappable: a tap runs the hint's action (`Esc close`, `? help`, `/ find`, `Tab`, `d changes`, `q close`, …). `Ctrl+q` stays keyboard-only.
- P4: rows that show a path (finder results, change list) show the file name first and the folder dimmed after it.
- P6: footer hints are fitted in a fixed priority order per screen, so the hint that leaves the current state (`Esc`, `^/ sidebar`, `q`) stays.
- P5: below about 50 columns the welcome drops its card and wraps its lines instead of cutting them.
- P8: while a text selection exists, the footer shows a tappable `Copy` hint that does what `y` does.

Consequences:

- (positive) fmc is usable by touch on a phone; no action needs a hard-to-type key except quitting.
- (negative) Narrow layouts have their own rules and tests; the footer gains click handling.

Amended by the owner on 2026-11-27 (screenshot from a phone): the one-cell `»` mark is not accessible by touch. Below 80 columns, while the list is hidden, the reader's header shows a button to the left of its title, drawn as a filled box like a web menu button (`≡`); a tap shows the list and focuses it. While the drawer is open, its header shows the same box with `✕` to the left of its title; a tap hides it. The `»` mark is not drawn below 80 columns. The tappable `^/ sidebar` footer hint stays as a second target near the thumb. The welcome text names the button while the list is hidden (`Tap ≡ to browse files.`), and its key and reading lines break at the ` · ` instead of mid-phrase. At 80 columns and wider the marks stay as they are: `«` left of the sidebar's top-right corner, `»` on the reader's top-left corner.

Implementation notes (agent, 2026-11-27, under the amendment above; each is a sub-decision, not a new deviation). The box is the palette's pill pair, `accent` behind and `accent_ink` on it (bold), not the `accent_soft` behind `text` the amendment suggested: `text` (`#d4d8de`) on `accent_soft` (`#c7d2fe`) is near-invisible in the dark palette, and `accent_soft` (`#4338ca`) behind `text` (`#1f2328`) is dark on dark in the light one. The menu glyph is `≡` (U+2261), not `☰` (U+2630): opentui's Unicode width method measures `☰` two cells wide (`text_width`), which would widen the box; `≡` and `✕` (U+2715) measure one cell. The close box shows below 80 columns while the list shows and can hide, so a drawer below 60 and a list beside a document from 60 to 79; the welcome's list at 60 to 79 cannot hide, so it has no box. The marks `«` and `»` are not drawn below 80, which also covers `«` that the amendment does not name, since the boxes are the touch targets. The welcome's closing line breaks at its ` · ` below 80 columns, and the separator is dropped at the break.

## Decision: three layout tiers, and a phone-native compact tier

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context (2026-11-27): on a real phone (about 49 columns) touch navigation did not work, and the drawer, the filled `≡`/`✕` boxes glued to the title, the two-row footer, the panel borders, and three overlapping ways to toggle the list made the UI clunky (owner screenshots). The owner delegated the redesign ("go wild, no confirmation needed; document every decision and why"). This record supersedes, below 60 columns, the drawer, the header-row tap, the menu and close boxes, the full-width welcome, and the tappable footer hints of "a phone layout below 80 columns" and its amendments; the parts not named here stay.

Decision (agent, on the owner's delegation, 2026-11-27):

1. **Three tiers by terminal width:** compact below 60, medium 60–79, wide 80 and over. Why: each range has a different binding constraint (finger and thumb below 60, column budget at 60–79, Scouter parity at 80+); one set of rules stretched across all three is what made the phone UI clunky.
2. **Wide (80+) stays Scouter plus the earlier records.** Why: parity is the product's base; the owner's desktop complaints were about behaviour already fixed (auto-preview, Enter), not layout.
3. **Compact is a navigation stack, not a drawer.** Two full-screen pages: Files and Reader (plus the existing Changes, Keys, and Find pages). Opening a file pushes Reader; Back returns to Files with the selection and scroll kept. Why: this is how every phone file browser works (iOS Files, Android Files); a drawer over a reader only makes sense when the reader is visible beside it, which it is not at 40–59 columns.
4. **Compact starts on Files, with no welcome card.** Why: on a phone the first useful screen is the list; the welcome card was telling the user to tap something to get to it.
5. **Compact drops the panel border and the header rule.** Chrome becomes one top bar and one bottom bar (2 rows instead of 6, 0 border columns instead of 2). Why: at 49x40 the border, the header rule, and the two-row footer took 6 of 40 rows and 2 of 49 columns; content is what a phone screen is for. Superseded in part by plan-00007 (owner, 2026-11-27): compact draws the border and the two-row header too (the record below).
6. **Top bar:** left, a text back button `‹ Files` on Reader-like pages (the folder name on Files); centre-left, the page title (the file name); right, the existing quiet tag (`files`, `read-only`). Plain text in the accent colour with a space after it, no filled box. Why: the filled box glued to the title read as a rendering glitch; a text back button is the platform idiom and needs no glyph-width tricks. Superseded in part by plan-00007: the back text is a lone `‹`, and the page name is dropped.
7. **Bottom bar:** one row of equal-width segments, each a word, no key glyphs: Files page `Find · Changes · Keys`; Reader page `Back · Search · Keys`; Changes page `Back · All/One · Split`; a prompt (find, search, `:`) replaces the bar while open, with `Cancel` as the first segment. Why: equal segments make every target at least 12 columns wide at 40 columns, thumbs live at the bottom, and words beat `^/` and `?` glyphs for people who are not using a keyboard. The mode pill and the path line go; the top bar carries the location.
8. **Touch rules in every tier:** a row acts on release when the pointer did not move (as the fold rule already does), so a swipe never opens or toggles; a tap on a file opens it (compact: pushes Reader; medium and wide: as today); swipes scroll the pane under them; the whole row is the target. Why: a finger lands, drifts, and lifts; acting on press turns every scroll attempt into an accidental open.
9. **Compact turns auto-preview off.** Why: the reader is not on screen while the list is; a preview there is wasted work.
10. **Medium (60–79) keeps the sidebar-plus-reader split with auto-hide once a document opens (plan-00002 D1), but the toggle becomes a text chevron in the header:** `‹` at the start of the list's title hides it, `›` at the start of the reader's title shows it, each followed by a space. The filled boxes and the border marks are not drawn there. Why: the same idea as the back button, at a size that fits a column budget instead of a thumb.
11. **Keys keep working everywhere** (`Ctrl+/`, `q`, `Esc`, `Tab`, `?`, `/`, `:q`), and in compact `q`/`Esc` mean Back. Why: Rex on a phone has a key bar; touch and keys must reach the same actions.
12. **Touch delivery is verified, not assumed.** A raw-input probe ran in a tab on the phone to see what Rex's phone client sends for a tap, a swipe, and a long-press; whatever it shows decides the event handling (for example, a tap that arrives only as a press without a release). Why: the owner reported that touch did nothing, and SGR clicks from the Mac never showed it.

Consequences:

- (positive) A phone gets a familiar two-page browser with large targets and almost all of its rows for content; the desktop is unchanged at 80+.
- (negative) Compact is a third layout to test; the welcome card and the path line are not shown below 60 columns.

Agent decisions (plan-00005, taken under the owner's delegation; each is reversible and listed here with its reason):

- Phase 1, `DRAWER` is renamed `COMPACT`: agent decision: the constant is the compact edge in the new design, and the drawer it named goes in phase 2 — why: one name per edge, and a name for a removed feature would mislead.
- Phase 1, the row click reuses the header fold's tracker, renamed `Click`: agent decision: one rule for every click (a press and a release at one cell, no drag between) — why: a second tracker would drift from the fold rule and need its own tests.
- Phase 1, the press still focuses the list at once; only the row's action waits for the release: agent decision: focus feedback stays immediate, and the release is what a swipe must not trigger — why: record 8 names the action, not the focus.
- Phase 2, the page stack follows the screens at each paint instead of being pushed at each open: agent decision: Find, Changes, and Keys open and close with their screens, and Reader follows the focus in the reader — why: a file, a key page, a finder, and a change can each open from several places, and one reconciliation keeps the stack in step with the state that draws it. `Pages` keeps each page in place while it is open.
- Phase 2, the compact tier sets the focus from the top page: agent decision: the reader and the key page take the focus, and the list pages hold it with the list — why: the keys and the focus already mean "the reader is on screen" (the keys scroll the reader only while it holds the focus, and move the list only while the list holds it), so a page and its focus cannot disagree.
- Phase 2, `q` and `Esc` go back a page in compact, and `q` on the list page keeps its wide meaning (it closes the open document): agent decision: Back keeps the document open, so the next tap on a file or the next `Enter` shows it again; the list page has nothing to go back to — why: record 11 names `q` and `Esc` as Back, and closing the document there would lose the place without a reason.
- Phase 2, a binary file opens the reader page in compact: agent decision: the compact tier moves the focus to the reader for a binary's notice, where Scouter keeps it on the list — why: a tap that showed nothing would read as a broken tap, and the notice is the page's only content. Medium and wide keep Scouter's focus.
- Phase 2, the startup file opens the reader page as a tapped file does: agent decision: the owner's "start on Files" applies to a start with no file argument; a file named on the command line opens as Scouter opens it — why: the user asked for that file by name.
- Phase 2, Tab and `Ctrl+/` switch between the list and the reader in compact: agent decision: `Tab` already moves the focus between them, and `Ctrl+/` (the sidebar key) takes the same step, so both keys keep working (record 11) — why: a second meaning for `Ctrl+/` in compact is simpler than a hidden key that does nothing.
- Phase 2, the welcome screen's narrow wrap, its menu prompt, and `NARROW_WELCOME` are removed: agent decision: the welcome is not drawn below 60 columns, and the menu prompt only named the drawer — why: a deleted screen's text is dead code, and the medium tier's welcome always shows its list.
- Phase 2, the welcome card at 60 to 79 columns wraps its text beside the 28-column list: an open observation, not changed in this phase: the card's lines are cut or wrapped in the medium tier, as before the plan — why: the medium tier is phase 4's; the owner decides whether the card drops below a width.
- Phase 3, the bottom bar's Changes labels show the scope on screen: `All` while every file shows, `One` while one file shows, and `a` toggles it: agent decision: the label names the state, as the footer's pill does, and the tap runs the key — why: D3 names `All/One` without saying which half is shown, and the state is what a reader needs to read the diff.
- Phase 3, `Copy` takes the Reader bar's middle cell while text is selected: agent decision: the bar keeps P8's tappable copy on a phone, and the search key is one tap away again when the selection is cleared — why: a selection cannot be copied on a phone without a tap, and the plan's bar has no other slot for it.
- Phase 3, a prompt's bar is `Cancel` in the first cell and then the prompt's own text: agent decision: D3 says `Cancel`, then the prompt, so the text stays in the bar where a thumb reads it, and the cell's tap presses `Esc` — why: a segment per prompt key would hide the query the user is typing.
- Phase 3, the back text is followed by two columns, not one: agent decision: one column ran `‹ Files` into the title (`‹ Files README.md`) — why: a gap that reads as a separator, not as one phrase. The spec said a space; this is a visible change of width, and the owner can set it back.
- Phase 3, the back text names the page Back returns to, so the key page over a document reads `‹ Reader`: agent decision: Back goes to that page, and the label says where — why: a fixed `‹ Files` would name a page Back does not reach. Superseded by plan-00007: the back chevron names no page; Back still goes to the page under the top.
- Phase 3, the reader's position (`Top`, `37%`) and the file's path leave the compact footer: agent decision: record 7 removes the path line, and the bar has no room for the position beside its words; the scrollbar still shows where the reader is — why: a second line of facts would bring back the two-row footer the record removes.
- Phase 3, the finder's bar in compact is one row with no rule, as the pane headers are: agent decision: the finder's bar takes the header's place (plan-00005, record 5), so its rows start on the same row as the list — why: the bar's second row was pushing the list below the list top the hit test assumes. Superseded by plan-00007: the finder bar is two rows with its hairline in every tier.
- Phase 4, the chevron and the compact back text share the header's lead cell, and each header has one press handler that acts by tier: agent decision: one cell holds one action at a time, so the handler asks the tier (Back in compact, a toggle in medium) rather than two handlers fighting for the press — why: a second handler on the same cell would stop or miss the press depending on the order of the two.
- Phase 4, a chevron shows only where its action works: `‹` on the list's header while a document is open and the list shows, `›` on the reader's header while the list is hidden, and none on the welcome screen — agent decision: a control that does nothing is a defect, and the welcome's list cannot hide (plan-00002, D7) — why: the chevron must read as a control the user can use.
- Phase 4, a tap on the header row no longer toggles the list at any width below 80 (plan-00004, P1 and P3 retired by record 10): agent decision: the chevron is the toggle, so a tap on a title does nothing — why: the owner's report named three ways to toggle the list as the clunky part, and a title tap that hides the list is one of them.
- Phase 4, the `«` and `»` marks are not drawn below 80 columns, as plan-00004 had them: no change in this phase — why: the plan's removal was already true, and the marks are the wide tier's controls only.
- Phase 5, the probe log (747 chunks, 1087 mouse events, 2026-11-27) shows the phone's touch as press and release pairs for a tap (43 taps, each a press and its release at one cell, none unpaired) and as wheel codes 64 and 65 for a swipe (five runs, 1001 events, no drag and no motion events, no long press): agent decision: the handler needs no change, because the release rule and the wheel scroll already match those bytes, and the commit pins them with tests built from the logged bytes (`app/mouse_tests.rs`) — why: a change to a handler that works would only add a second path to keep right. The owner checks the medium tier by hand (see the report).

Agent decisions after plan-00005 (2026-11-27, owner's delegation), answering the executor's open questions:

- The two-space gap after the back text stays: one space ran `‹ Files` into the title.
- The Changes bar shows the scope on screen (`All`/`One`); `Copy` takes the reader bar's middle cell while text is selected; the compact bars show no reader position (the scrollbar does). Each keeps the bar to words that describe what the user sees.
- Phase 5 keeps its `fix(input)` subject; history is not rewritten.
- The medium-tier chevron's tap target widens to the chevron, the gap, and the title text. Why: a one-cell target fails a finger in landscape, and the title is the next obvious thing to tap.
- The focus-first click rule ("a click in the sidebar while another pane is focused only focuses it") applies only in the wide tier. In compact and medium, the first tap on a row acts. Why: on touch there is no hover or visible focus to aim with, so a tap that does nothing reads as broken; that rule is the likely cause of "touch does nothing" on the phone, since the probe showed taps arrive as clean press-release pairs.
- The welcome card is dropped when the reader beside the list is narrower than the card, leaving the wordmark, the tagline, and the prompt. Why: at 60–79 columns the card wrapped into a ragged block.

Follow-ups to the layout tiers (2026-11-27, the same delegation), decisions the executor took:

- The medium chevron's target is the lead text and the title beside it, and the title's box runs from the chevron to the badges: a press on its blank end toggles the list too. Why: the framework hit-tests the box, not the words, and a box whose edge the finger must find is the trap the chevron had.
- Below 80 columns the first press on a row acts (tree, finder, changes); at 80 and wider it only focuses the list, as the owner's rule says. In compact the page sets the focus on every paint, so the focus-first branch is reached only in medium and wide. Why: tests in compact set the focus by hand, so they pin the handler, not a reachable state.
- The welcome card goes in the medium tier when the reader beside the list is narrower than the card. The test is the reader's inner width (its width less its border) against the card's 45 columns, which the widest hint, `changes in a git repository`, sets. With the default sidebar the card goes below 75 columns. Why: at 60 to 74 the card cut into a ragged block. The wide tier keeps the card as it was, so a sidebar dragged wide at 80 still clips it: an open question for the owner, not decided here.

## Decision: compact has the medium tier's border and two-row header

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context (2026-11-27): the owner's screenshots at about 50 columns put compact next to medium. Compact had no panel border and a one-row header, so it read as a different app. Record 5 removed both to free six rows and two columns; the owner asked for both tiers to look the same.

Decision (owner, 2026-11-27, plan-00007):

1. Compact pages draw the medium tier's rounded panel border. In compact the visible page always holds the focus, so its border is the accent colour.
2. The pane headers and the finder bar are two rows with the hairline in every tier. The `compact` switch on `Header` and `Find` is removed.
3. The compact back chevron is a lone `‹`, styled and spaced as medium's (accent, two columns after it). A press on it or on the title beside it goes Back. The page name is dropped, so `‹ Files` is `‹`. Files has no lead: nothing is underneath it.
4. The bottom bar is unchanged. Its words are the taps, and `Back` names the action.

Why: the tiers differ by their width budget, not by their look, and one frame and one header make the phone read as the medium screen. The page name costs six columns the path needs at 40 to 59 columns, and the bottom bar already says `Back`.

Consequences:

- (positive) Compact and medium share one frame, one header, and one hairline; the whole title box is a back target, not a single glyph.
- (negative) Compact loses two columns and three rows (the top border, the hairline, the bottom border), so the list has five rows fewer than the screen. A long title is cut sooner: at 40 columns the live run shows `hogwarts-00-the-maraude` with `read-only` kept, and the cut has no ellipsis.
- (negative) The chevron no longer names the page Back returns to. The Keys page sits over Files, so Back goes to Files as before, but the header no longer says so.

Alternatives considered:

- Keep the one-row header and draw only the border: rejected, because the owner's screenshots asked for the header too, and the one-row header is what made compact look unlike medium.
- Keep `‹ Files` beside the chevron: rejected, because at 40 to 59 columns the name takes the columns the path needs, and the bottom bar already names Back.
- Move the bottom bar inside the frame: rejected for now (plan-00007, D4). Its words are the phone's tap targets, and the owner did not ask for a change there.

Supersedes: the border and header items of record 5, the `‹ Files` back text of record 6, and the finder-bar note of plan-00005 phase 3.

Agent decisions in plan-00007 (each reversible, with its reason):

- The compact lead and the medium chevron share one drawing, the `PaneHeader` lead (`‹` and two columns): agent decision: one lead for both tiers — why: the owner asked the tiers to match, and the lead is the part they compare.
- The lead and the title run one press handler, `app/layout.rs` `header_press`: it runs Back in compact and the chevron toggle in medium: agent decision: the tier decides the action, not the cell — why: the title box is the back target, and two handlers on one box would fight for the press.
- The list starts on `LIST_TOP` (row 3) in every tier, and `list_top` is removed: agent decision: one offset, since the border and the header are the same in both tiers — why: the row maps then need no compact case to keep right.
- A press on the compact title goes Back, where plan-00005 pinned that it did nothing: agent decision: the whole title box is the target (plan-00007, D3) — why: the chevron alone is a one-column target for a finger.
- The row tests tap the first and last visible rows of the tree, the finder, and the change list at 40 and 59 columns, and check the row that opens is the one drawn there. The diff header's fold is checked live, not in a unit test, because the diff body needs its patches from the worker — agent decision: the diff's row maps follow the laid-out rectangles, so a live tap is the proof — why: the unit harness does not run the worker.

## Approved deviation: the welcome screen names fmc a file manager

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's welcome says it is a read-only viewer: the tagline `a quiet, read-only file viewer` (`scouter:src/ui/welcome.ts:46`) and the closing line `No editing. Just reading.` (`scouter:src/ui/welcome.ts:80`). fmc now creates, renames, copies, moves, and deletes files (the record "The file-manager operations are the one write path"), so both lines are false for fmc.

Decision (owner, 2026-11-27; tagline amended 2026-11-29): the tagline reads `A handy terminal file manager`, and the closing line reads `Space opens the menu.`, which names the key that opens the menu (`Space`, plan-00012). The stacked welcome below 80 columns uses the same two parts. The rest of the welcome stays Scouter's: the wordmark, the prompt, the key card, and the layout. At 80 columns Scouter's closing line is cut after `Just readin` (`research/scouter-inventory.md`, section 18); the new line is shorter and fits whole. The `--help` banner says `a minimal terminal file manager` for the same reason.

Consequences:

- (positive) The welcome matches what fmc does, and the menu key is named where a new user looks first.
- (negative) A text capture of the welcome differs from Scouter's on these two lines; a parity diff masks them.
- (negative) At 80 columns the closing line is still cut; a shorter line would fit, and the owner has not chosen one.

Alternatives considered:

- Keep Scouter's text: rejected by the owner, since it says fmc does not write.
- `Space: file menu.`: not taken; `Space opens the menu.` also fits at 80 columns and reads as a sentence.

## Approved deviation: the footer shows the browsed root and the git branch

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's footer shows the selected file's or folder's path after the pill, cut from the left (`research/scouter-inventory.md:106-113`, Scouter `src/ui/footer.ts:198-228`). The reader's header already names the open file, so the owner found the path redundant (2026-11-28). The footer had also changed with the selection on the changes screen, so the same place named different things on different screens.

Decision (owner, 2026-11-28; `plan-00019-footer-root-branch.md`):

- D1. The footer's location is the browsed root, tildified, never the selected entry. Rejected: the selection's folder, and the root with the relative folder.
- D2. From 60 columns up, every screen shows it: the files, the reader, Settings, and the changes screen. The changes screen's selected path leaves the footer, and its diff header names the file. The owner narrowed this on 2026-11-28: below 60 columns the bottom bar keeps record 7's words and shows neither the root nor the branch.
- D3. The branch follows the root after a gap, as `⎇ <name>`, in the name's colour.
- D8 (owner, 2026-11-28). The label is dimmed: the folder part stays `dim`, and the last name and the branch take `muted` instead of `text`, so the label recedes behind the pill, a message, and the facts. Scouter draws the last name in `text`. A detached `HEAD` shows `⎇ <short hash>`. Outside a repository nothing shows. A repository with no commit shows its branch name, which git has before the first commit.
- D4. The branch is read with the browse poll, one git call per poll: `git symbolic-ref -q HEAD` (the name, with `refs/heads/` removed), and on a detached `HEAD` `git rev-parse --short HEAD`. `--short` is not used, because it prints `heads/main` when a tag has the same name. A checkout in another terminal shows within one poll, two seconds at the default interval. Since v0.16.0 a change to `HEAD` reaches the branch through file events within the debounce, and the poll reads it only while the watcher is off ("Decision: file events replace the browse poll"). The first poll is the first timer tick, so the branch shows about two seconds after start.
- D5. Fitting: the root is cut from the left first, down to `…/<last name>`; then the branch is cut from the right. A message replaces both, as it replaced the path.
- D6. The selection's path leaves the model: `Model.location`, `location_of`, `DiffInfo.location`, and the `OpenAt.shown` field that only named the footer's path are removed.
- D7. The branch clears when the browsed root changes (going up a folder), so a branch read for another root never shows. The next browse poll names the new root's branch (owner, 2026-11-28; `fix(footer): clear the branch when the root changes`).
- Decided (owner, 2026-11-28): the compact bottom bar stays as record 7 has it. A second footer row, and a branch in the compact top bar, were the other options and are not taken.

Consequences:

- (positive) The footer answers where the user is and on which branch, on every screen at 60 columns and wider, and the reader's header keeps naming the file.
- (positive) Opening a file or a folder no longer changes the footer's location, so there is one place to track.
- (negative) At 60 to 79 columns a long root is cut from the left, and the branch is cut only once the root is down to its last name.
- (negative) A branch change shows up to one poll late, and the first branch appears about two seconds after start.

Alternatives considered:

- The selection's folder, or the root with the relative folder: rejected by the owner's D1.
- Browse screens only: rejected by the owner's D2.
- A separate timer for the branch: rejected; the poll already runs git on the same folder.
- A Nerd Font icon for the branch: rejected by the owner's D3.

## Decision: the sidebar's show and hide is the status bar's icon at the wide tier

Context: the sidebar's `«` on its border and `»` on the reader's corner were one-cell marks that the owner found hard to aim at, and the footer had room at its start. The owner asked (2026-11-30; plan-00032 D8) for the toggle in the status bar with a better icon.

Decision (owner, 2026-11-30; plan-00032 D8): at 80 columns and wider, while the sidebar can hide, the status bar's first cell holds the sidebar icon and a space: the Nerd Font codicon `layout-sidebar-left` (U+EBF3) while the sidebar shows, and its off variant `layout-sidebar-left-off` (U+EC02) while it is hidden. The plain set draws `◧` and `□`. A press on the icon or its space toggles the sidebar as `Ctrl+/` does (`ui/footer.rs` `sidebar_glyph`, `Footer::sidebar_at`; `app/layout.rs` `toggle_icon`). The sidebar's marks are removed from the wide tier; the medium and compact tiers keep their chevrons. The code points come from the Nerd Fonts glyph index (`glyphnames.json`, master).

Consequences:

- (positive) The toggle sits where the eye already reads the state, and its two glyphs show it.
- (negative) A terminal without a Nerd Font draws the icon as a box; the plain set is the answer, as for the other icons.

Alternatives considered:

- Keep the border mark and add the icon — rejected: two toggles for one action.
- Put the icon in the footer's second row — rejected: the status bar's first row is where the state and the root already are.

Recorded 2026-11-30.

## Decision: a pointer shades the row under it, and the palette's `hover` role becomes `hover_bg`

Context: the owner asked (2026-11-30; plan-00032 D4 to D6) for a mouse hover on the folder table's rows, and asked whether the sidebar should have one too. The palette had a `hover` role, set from `bg3` in every bundled theme and drawn nowhere, and its value is lighter than the selection, so it could not serve as the hover surface.

Decision (owner, 2026-11-30 for the table; the sidebar by the coordinator's recommendation, accepted in the plan): a pointer that rests on a row of the folder table or the sidebar shades that row with `hover_bg`. The table's blank space below the rows shades too, and a sortable header name under the pointer is underlined. The selected row keeps its own surface, and the rule and the text lines do not hover. The shade is a state (`app/model.rs` `Hover`) that a motion sets and a leave or a key clears; a motion that stays on its row changes nothing. A motion selects and focuses nothing. With `mouse: false` OpenTUI requests no motion, so no shade appears.

The palette: `hover` is replaced by `hover_bg`, which a bundled theme derives as `bg` mixed 30% toward `sel` (`theme/catalog.rs`), and a theme file may set with the optional `hover_bg` role. The built-in pair is `#1a1f2e` dark and `#edf1fb` light.

Consequences:

- (positive) Both lists answer the pointer the same way, so the pointer means one thing across the panes.
- (negative) Five bundled themes hold less than 7:1 text on the shade (catppuccin-latte, everforest, one-dark, rose-pine-dawn, tokyo-night-day). The theme tests name them in their shortfall list, as they already name the row tint.
- (negative) A motion repaints the whole frame when the row under the pointer changes. The layout is cheap and nothing is listed again, but the repaint is not limited to the two rows.

Alternatives considered:

- The table only — rejected: two lists that answer the same pointer differently.
- Keep the `hover` role and pick a new value — rejected: a role nothing drew, with a value that is not between the page and the selection.
- Repaint only the two rows — rejected for now: the table's lines are rebuilt by one paint, and the whole frame is the menu's own pattern.

Recorded 2026-11-30.

## Decision: a notice's timer clears only its own notice

Context: each footer notice armed a two-second timer that cleared the footer's message (`app/wiring.rs` `clear_message_later`). A second notice inside the first one's two seconds was cleared when the first timer fired, so it stayed on screen for half a second (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C17): each arm takes a new generation (`Model::message_generation`). Its timer clears the message only when its generation is still the newest and the message is still the one it armed. A notice set without a timer, which replaces a timed one, is not cleared by that timer.

Consequences:

- (positive) A notice shows its two seconds, whatever notice came before it.
- (negative) A notice set without a timer keeps its text until the next action clears it, as before. A second notice replaces the first; notices are not queued.

Alternatives considered:

- A queue of notices with their own times — rejected: the footer shows one notice at a time, so a queue would hold notices the user cannot read in time.
- A generation on every message set — rejected: about seventy sites set the message; the check on arm covers the timed notices, which are the ones that clear.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: the dim role reads at 4.5:1 on the page

Context: `dim` is the secondary text: the footer's action words, the folder table's header and summary, the Settings group headings, and the key names of the card's rows. The default pair's `dim` was 3.73:1 (light `#7d8590` on white) and 3.63:1 (dark `#666d78` on `#0d1117`); on the palette's own page (`fallback_background`, `#131519` and `#f6f8fa`) it was 3.50:1 in both modes, under the WCAG AA threshold of 4.5:1 for normal text. The bundled themes were measured on their own `bg` and on the page fmc tints from it (`tinted_background`): every `fg3` reaches 5.02:1 on `bg` and 4.68:1 on the tint (plan-00033 D8, C24).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D8 and C24): the default `dim` is `#7f8692` (dark) and `#656d78` (light), 4.98:1 and 4.92:1 on the palette's page, 4.70:1 and 4.66:1 on its tint. The bundled themes keep their `fg3`, since each already reaches the threshold on both pages, so the catalog files do not change. `theme/theme_tests.rs` checks `dim` on the page and on the tint for every palette the app can show, and the shortfall list counts `dim` below 4.5:1. DESIGN.md's frontmatter follows the palette.

Consequences:

- (positive) Secondary text reads at AA in the default pair and in every bundled theme, on the page and on the tint.
- (negative) The default `dim` sits nearer `muted` (5.82:1 dark and 5.74:1 light on the page, both measured), so the two roles read closer together.
- (negative) A terminal that used the old default tone sees a lighter line on the footer and the table.

Alternatives considered:

- Derive `dim` from `fg3` in code, as `ignored` is derived — rejected: the bundled values already pass, and a derived value would hide the source's role.
- Use `muted` for `dim` — rejected: the two roles would be one colour, and the hierarchy the footer uses would be lost.

Recorded 2026-11-30 (coordinator-delegated).
