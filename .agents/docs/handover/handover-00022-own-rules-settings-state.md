---
status: partial
created: 2026-11-29T19:00:05+07:00
plan: plan-00026-own-rules-settings-state
---

# Handover: fmc is its own reference, settings complete, UI state per folder

## State

- plan-00026 on `feat/own-rules-settings-state`, from `main` at `6fd0f1b`. Pushed, with pull request #55 open against `main`. Not merged and not released: the merge and the 0.14.0 release (phase 6) wait for the owner. The plan file is in `archive/` with status `partial` until the release is done.
- Commits, in order:
  - `3975748` `docs: fmc is its own reference; Scouter stays as attribution` (phase 1): the parity rules retired in `AGENTS.md`, `rules.md`, the agent docs, the skills, `DESIGN.md`, and `PRODUCT.md`; the `parity-audit` skill removed; the D1 record added.
  - `f1277d7` `refactor: comments and tests state their own reasons` (phase 2): about 440 comment lines in 88 files rewritten in fmc's words; 18 tests renamed (listed below); `docs/parity.md` is now `docs/origins.md`; the Scouter comparison section of `development.md` removed.
  - `f23fb98` `feat(state): remember the UI state per folder` (phase 3): `meta/state.json` holds one entry per browsed folder; a save locks the `meta` folder, re-reads the file, and writes only the keys it changed, with mode 0600; the settings file's write takes the same lock; at most 50 folders.
  - `a6615e1` `feat(settings): hidden names, diff context, tab width, images, icons, mouse, text cap, poll interval` (phase 4): nine more keys in the file and the schema; seven of them on the Settings page, in a new Reading group, with the number dialog naming each range.
  - the phase 5 commit, `docs: rules, settings, and per-folder state` (this commit, added by the orchestrator): records in `architecture.md`; `rules.md` "Writes"; `docs/configuration.md`, `docs/usage.md`; `CHANGELOG.md` `[Unreleased]`; the plan archived; this handover.
- Validation: the suite at phase 4 was 1028 passed, 1 skipped (nextest, was 996 before phase 2 and 1011 before phase 4). Phase 5 changes no code. Live runs: phase 3 with two fmc instances in two Rex tabs on two folders (two roots in one file, mode `-rw-------`); phase 4 on the Settings page (`icons` plain, `tab_width` 2, `diff_context` 0, `images` off, each applied at once; the schema lists 21 properties).

## Decisions followed

- D1: the parity rule is retired; fmc is its own reference, Scouter is credited as the origin (`architecture.md`, the last record).
- D2: history is not rewritten: archives, research, released changelog sections, and the 57 existing records keep their text.
- D3: `docs/parity.md` becomes `docs/origins.md`, "Where fmc comes from", with no difference list.
- D4: the `parity-audit` skill is removed; the theme id `default` keeps its name.
- D5: comments keep their reason in fmc's words; a comment whose only content was a Scouter citation is removed; the tests named after Scouter are renamed for what they check.
- D6: remembered state is kept per folder; a new folder starts from the most recently used folder's six keys.
- D7: writes take an exclusive lock on the `meta` folder, re-read the file, and write only the changed keys; a Settings-page change of `find_mode` is remembered per folder, like a `Ctrl+F` flip.
- D8: at most 50 folders, least recently used dropped; a missing folder keeps its entry; `state.json` is mode 0600.
- D9: no migration; the old flat file reads as empty.
- D10: nine new settings keys with their ranges; seven on the page; the Trash confirmation, permanent delete, the protective caps, and the keymap are not exposed.
- D11: new items carry `Since v0.14.0.` in their doc comment.

## Deviations and why

- Phase 2: the Scouter comparison section of `development.md` was removed, though the plan named only its links there.
- Phase 3: `services::lock_folder` creates the `meta` folder, so a Settings save can create it too. The root key is the canonical path (`services::state::root_key`); a path that is not UTF-8 is written lossily, so two such folders can share one entry.
- Phase 3: a root's entry created at its first save takes the six keys from the snapshot, and `find_mode` only when it changed.
- Phase 4: `icons = plain` draws the folder marker (`▸`, `▾`) and no file glyph; the marker keeps the glyph's two columns. `poll_seconds` backs off to at most fifteen times the interval (`app/poll.rs` `backoff`). The number dialog names the range ("Type a whole number from 1 to 60.").
- Phase 5: the plan's `status: done` is held until phase 6 is accepted, so the archived plan reads `in-progress`, and `index.md` says so. The handover reads `partial` for the same reason.
- The records of the old state (plan-00020) and of the finder (plan-00006, O3) are marked superseded in part, not rewritten; their text stays (D2).

## Follow-ups after the PR was opened

- `b8074bb` `fix(settings): the page scrolls to keep the selected row in view`: at 80x24 the Settings list scrolls to follow the selection; the help and file lines keep their place. Open question a is resolved by this (option 1).
- `2272d92` `fix(markdown): pictures load after switching to the rendered view`: `toggle_markdown` asks for the picture headers. The reported path (open, `m`, `m`) did not reproduce on the unfixed code; the path that did reproduce is the key page (`?` out and back, then `m`), because closing the key page clears the headers and a source view asks for none. The test drives that path; the owner should confirm the reported path on the fixed build. Open question b is resolved by this.
- `04d98a1` `refactor: the startup-focus comment states what sets the flag`: the comment on `focus_reader_on_open` now lists the actions that set it (Enter in the list, a pick in the finder or on the changes screen, the file named at startup) and says the next file shown takes it. It resolves the `src/app/mod.rs:138-139` check: the old wording ("each open sets this") was wrong.
- Settings page clicks: the page has no click handler and takes every click, so a click on a row does nothing (the brief's click check could not apply). Owner decision: add click-to-select on the Settings rows, or leave the page keyboard-only.

## Open questions

a. The Settings page clips at 80x24 after the Reading group ("Wide context"), so Icons and the theme rows are out of view. Options: (1) scroll the page to follow the selection; (2) compact the layout; (3) accept a 24-row minimum. Recommended: (1), scroll to follow the selection, since it keeps every row reachable at the size fmc already supports.

b. Pre-existing, outside the plan: switching a Markdown file from source to rendered (`toggle_markdown`, `src/app/reader.rs:277`) never requests the picture headers, so the image boxes stay at "reading the image…" until something else asks. The fix is one call to the picture request in `toggle_markdown`. Recommended: fix it in its own small change, not in phase 6.

c. Length (over the 800-line rule): `src/app/mod.rs` is 1000 lines and `src/app/write_tests.rs` is 1053 lines. The test file was already over the limit before this plan. Options: split both now, or record a split as a roadmap item. Recommended: record it, since the split changes no behaviour and would widen phase 6.

d. The lock tests were flaky under `cargo test`: a child process forked by another test can hold the lock's descriptor until it execs, so a release is not seen at once. The test helpers now wait a short time for the release. The exclusion checks stay strict (a second writer must not get the lock while the first holds it).

## Comment reasons inferred in phase 2 (owner review)

Phase 2 wrote these comment reasons without a source check. Each is a reason the code cannot show; a wrong one is a defect. Confirm or reword each.

- `src/app/changes.rs:302`: browse_now on leaving (inferred from `poll.rs`).
- `src/app/mod.rs:357`: the terminal background.
- `src/app/changes.rs:596`: the one-file header.
- `src/app/mod.rs:138-139`: `focus_reader_on_open`. The old clause was dropped; the new text says each open sets the flag. A possible behaviour statement to confirm against `tree.rs:48`.
- `src/app/find.rs:440`: "the top is where a live run puts the match". A fact, not a reason.
- `src/app/reader.rs:114`: a binary keeps the list.
- `src/app/tree.rs:39`: a file opens with the reader focused, since it was opened to be read.
- `src/app/associations_tests.rs:2`: keeps the default lookup.
- `src/app/scroll.rs:77`: the caller clears a successful notice after two seconds. A fact.
- `src/ui/reader.rs:56`: the three-column gutter minimum and the two-column padding, inferred from constants, not checked against opentui.
- `src/ui/scrollbar.rs:89`: the gap is a fixed white. A fact, not a reason.
- `src/ui/diff.rs:93`: the origin's claim that a pane-wide diff overflows by its gutter; not verified.
- `src/services/git.rs:25` and `:27`: the output cap and the 15 s kill; reasons inferred.
- `src/find/text.rs:9,11,13,15,18`: scan limits and debounce; inferred.
- `src/find/mod.rs:15,17`: index cap and row cap; inferred.
- `src/keys/parser.rs:9`: count cap; inferred from `MAX_COUNT`.
- `src/services/fs.rs:188`: Node wording, the plan's example.
- `src/reader/motion.rs:48`: an empty text is one blank line; a guess.
- `src/diff/change.rs:68`: a bounded huge tree; inferred from the cap.
- `src/reader/search.rs:10`: the cap bounds the marks for a huge file; inferred.
- `src/reader/motion.rs:4`: a page keeps a tenth of the view, derived from the 0.9 factor.
- `src/reader/document.rs:26`: the message's origin is now unstated. Proposed wording: "The message is the reader's own."
- `src/reader/image.rs:15`: the decoder's reported ones; unverified.

## Test renames for review (phase 2, 18 names)

Old name, then new name:

1. `a_selection_is_copied_with_scouters_count_and_no_selection_copies_the_path` → `a_selection_is_copied_with_its_count_and_no_selection_copies_the_path`
2. `the_empty_state_and_the_truncation_note_read_as_scouter_writes_them` → `the_empty_state_and_the_truncation_note_read_as_written`
3. `the_list_sorts_by_utf16_units_as_scouter_does` → `the_list_sorts_by_utf16_units`
4. `fuzzy_ranks_by_score_then_by_scouters_order_on_ties` → `fuzzy_ranks_by_score_then_by_length_then_by_name`
5. `sizes_read_like_scouter` → `sizes_round_half_up`
6. `counts_lines_as_scouter_does` → `counts_lines_by_newlines`
7. `highlights_scouters_languages_and_the_owners_extra_ones_and_no_others` → `highlights_the_listed_languages_and_no_others`
8. `labels_follow_scouter` → `labels_are_all_top_bot_or_a_percentage`
9. `a_timed_out_command_ends_with_scouters_status` → `a_timed_out_command_ends_with_status_143`
10. `the_summary_counts_lines_or_characters_like_scouter` → `the_summary_counts_lines_or_characters`
11. `text_is_readable_in_the_scouter_pair_and_every_bundled_theme` → `text_is_readable_in_the_default_pair_and_every_bundled_theme`
12. `tint_matches_scouter_output` → `tint_of_a_dark_and_a_light_background_is_pinned`
13. `the_binary_notice_on_screen_names_fmc_and_never_scouter` → `the_binary_notice_on_screen_names_fmc_and_no_other_project`
14. `hints_at_160_columns_match_scouter` → `hints_at_160_columns_are_in_order`
15. `facts_drop_in_scouter_order` → `facts_drop_in_the_footer_order`
16. `a_path_gets_the_filetype_scouter_names_or_none` → `a_path_gets_its_filetype_or_none`
17. `a_selected_folder_row_reads_like_scouter` → `a_selected_folder_row_shows_bar_chevron_icon_and_accent_name`
18. `a_text_hit_row_reads_name_line_snippet_and_folder_like_scouter` → `a_text_hit_row_reads_name_line_snippet_and_folder`

## Owner checks

1. Confirm the 80x24 scroll on a real terminal (fmc's capture shows the page following the selection; a real terminal has not been checked).
2. Confirm the picture fix on the fixed build with the path you use (open, `m`, `m`): the reported path did not reproduce on the unfixed code, so a check by you on a real terminal settles it.
3. Decide on the two files over 800 lines (open question c): split now, or record the split as a roadmap item.
4. Read the comment reasons above, file by file, and confirm or reword each one. Each is a reason written without a source check.
5. Read the 18 test renames above. Each new name states what the test checks; say if one reads wrong.
6. Read the CHANGELOG `[Unreleased]` entries (per-folder state, the Settings page's `find_mode`, the nine keys) before the release notes are written.
7. Review pull request #55 and merge it when satisfied, then approve the 0.14.0 release (version, tag, Homebrew tap, Nix flake). Nothing is merged or released.
8. Decide click-to-select on the Settings page rows (see the follow-ups above).
