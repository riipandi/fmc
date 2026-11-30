---
status: in-progress
created: 2026-11-30T06:16:30+07:00
updated: 2026-11-30T08:21:10+07:00
phases:
    - id: 1
      title: The sidebar's rows are cached, the table filter keeps its index, and the visual range is cheap
      status: done
      note: "100 000 entries, before → after (release, same harness): j 242 → 14 ms, hover 104 → 14 ms, wheel 120 → 14 ms, idle RSS 236 → 105 MB; mixed 100k (100k sidebar rows, table of 100k): filter key 200 → 23 ms; 10 000 unchanged (j 25 → 14 ms, filter 15 → 15 ms)."
    - id: 2
      title: Large listings and large files stay light
      status: done
      note: "Before → after (release, same harness): table of 100 000 entries 877 → 395 ms; idle RSS 105 MB (unchanged in the sidebar case, 236 → 105 MB from phase 1); JSON 1.8 MB preview 282 → 170 ms and 68 → 32 MB; the 1 MiB Markdown stays at about 510 MB (the rendered view, an open question); text 1 MiB 28 → 29 MB. Lazy formatting and the 16 MiB cap decisions are in the decisions list."
    - id: 3
      title: The finder searches the whole tree and says when it stops
      status: done
      note: "Before: the walk stopped at 20 000 entries (first 20,000 files), and a phrase on the 200 000-file tree returned no matches. After (release, arm64 macOS, warm cache, 200 000 files): the name query house-199/wing-3/room-0999 shows 1 match about 330 ms after the open; the walk streamed searching… 36,864 to 192,512 files with an empty list until it ended. room-0999 alone shows 800 matches, the list its first 200 rows from house-000 (the row cap is unchanged). Text search Room of Requirement finds house-042/wing-1/room-0403.txt (line 1), 1 match, after about 4 s, with no stop words. No 20,000 text on screen. The stop messages (entry and time bounds, byte and hit limits) are unit-tested; this tree does not reach the bounds."
    - id: 4
      title: Behaviour fixes - the loading gate, notices, footer hints, the compact folder page
      status: done
      note: "Live (release build, Rex tabs, scratch XDG config and /tmp/fmc-p4 folders): at 40 columns Enter on a folder opens its table as a page (`‹  hogwarts › gringotts`, the rows, the details, `0 folders · 2 files · 0 B`); `q` goes back and keeps the folder expanded, Enter opens the page again, `h` collapses it. At 80 columns Enter toggles the folder as before and the footer keeps `j k move`. A keymap.json moving the list to `w`/`s` (and unbinding `j`, `k`, and the arrows) shows `s w move` in the list's footer at 80 columns, and the reader's footer keeps `j k scroll`. Two `Y` copies 1.5 s apart: the second notice still shows 2.5 s after the first and clears about 2 s after itself. A move from flat-10k to flat-100k: 0.35 s later the summary reads `reading… 99840 entries` for flat-100k while flat-10k's rows stay dimmed. A root whose only child is a folder starts on the welcome screen. `R` opens the Duplicate name dialog (`hogsmeade copy`, Cancel, OK), Esc writes nothing. `just verify`: 1351 tests run, 1351 passed, 2 skipped (the existing ignores)."
    - id: 5
      title: Readability - the dim role, word wrapping, units, key notation
      status: done
      note: "Contrast of dim (on the palette's page, then on its tint): default dark 3.50 → 4.98 (4.70), default light 3.50 → 4.92 (4.66); the bundled themes unchanged, every one already 5.02 or more on its bg and 4.68 or more on the tint. Live (release build, Rex tabs at 40 and 100 columns, scratch config, dark and light): the reader's dim header reads rgb(127,134,146) dark and rgb(101,109,120) light; Settings shows `2 rows`, `5 lines`, `2 s`, `4 spaces`, `1 MiB`, `3 lines`, `12 lines`, and the help wraps as `Reader shows the file the list` / `selects.`; the footer at 100 columns reads `Ctrl+d Ctrl+u page   Tab files   Ctrl+q quit` (dark) and `zz centre   Ctrl+d Ctrl+u page   Tab files   m source   Ctrl+q quit` (light). NOT fixed: a Markdown table's narrow column still cuts a word, `Hous|e`, `Founde|r` in the reader and `Backspac|e` on the Keys card, in both modes; an owner decision (C28, architecture.md \"Pending decision\"). `just verify`: 1357 tests run, 1357 passed, 2 skipped; `cargo build` ok."
    - id: 6
      title: The release profile
      status: done
      note: "Measured (arm64 macOS, tree cd25049, clean builds in scratch targets): release 91,143,456 bytes (86.9 MiB), dist 87,275,920 bytes (83.2 MiB), 4.2 % less; the 8ade64c baseline 91,065,056 bytes. Clean build: release 44.7 s, dist 59.6 s. Table of 100 000 entries (measure.py table, two runs each): shown in 395 and 390 ms on release and 360 and 372 ms on dist (baseline 1308 and 865 ms, the first run cold); idle RSS 20.5 and 20.4 MB on release, 19.8 and 19.6 MB on dist. fmc --version from dist prints the same line as release. just verify: 1357 tests run, 1357 passed, 2 skipped; cargo build ok; cargo build --profile dist ok; cargo test --release: 1355 passed, 2 ignored (after C30). Linux cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17 --profile dist: no error[E; the Linux dist binary's highest GLIBC symbol is 2.17. tree-sitter-sequel stays =0.3.13: the newest version on crates.io (read 2026-11-30), so no bump. The decision is in architecture.md, 'the shipped archives use a dist profile'."
    - id: 7
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Eight files changed: CHANGELOG.md (the 0.20.0 list in one place, Changed and Fixed, no version header), docs/markdown.md (a narrow table's word cut; a Size section for the Markdown memory), docs/development.md (the dist profile for the archives), .agents/docs/architecture.md (the Known gap records for the table and the memory, a record for the welcome and `R` checks, one fence count corrected), rust.md (the preview contract, the finder's limits), shape.md (the release workflow's build row names build.yml), index.md (the plan row). Checked against the tree, unchanged: README.md, DESIGN.md, PRODUCT.md, docs/usage.md, docs/keymaps.md, docs/configuration.md, rules.md. No handover written (on request only; C34). `just verify`: 1357 tests run, 1357 passed, 2 skipped; `cargo build` ok; `rumdl` clean."
    - id: 8
      title: Final validation and the 0.20.0 release
      status: pending
      note: —
---

## Make fmc fast on large trees and files, fix the behaviour the audit found, and trim the binary — release 0.20.0

### Objective

The owner asked (2026-11-30) for an audit of performance and UI/UX behaviour after 0.19.1, a plan for the improvements (performance and behaviour first), a balanced cut in build size, and authority to decide without asking. The audit (release build of `35b7447`, arm64 macOS, pty and tmux harness plus Rex tabs at 40, 60, 80, and 140 columns) found the sidebar's work growing with the folder size (a `j` in a 100 000-entry folder takes 200–300 ms), the table filter rebuilding its index per key, reader memory several times the file size, a finder that silently searches only the first 20 000 files, and a set of smaller behaviour defects. After this plan large folders and files feel as quick as small ones, the finder covers the whole tree or says why not, the behaviour defects are gone, and the release binary is smaller at the same speed.

### Current state (audit, 2026-11-30; verify each before its phase)

- **Sidebar** — `src/explorer/tree.rs:185-193` `rows` builds the full visible list with a hash lookup per node; `src/explorer/browser.rs:125,176,247,308` and `src/ui/tree.rs:376-378` call it from paint, `row_count`, `selected_index`, `set_index`, `clamped_top`, and `move_by`. 100 000 entries: `j` 200–300 ms, hover 106–124 ms per row, wheel 66–214 ms; 10 000: about 15 ms.
- **Table filter** — `src/app/folder/filter.rs:77-80` clones each name and builds a `PathBuf` per row on every key (`src/app/folder.rs:154-165`): 109–324 ms per key at 100 000. The visual range joins paths per row per paint (`src/app/folder.rs:216-228`).
- **Listing** — `src/services/fs.rs:210-270` lstats each entry and formats owner, group, and local time per row; `src/services/users.rs:11-16,30-42`. 100 000 entries: the table shows after 1.1 s, about 2 s of CPU, 243 MB idle RSS (10 000: 31 MB).
- **Reader** — `src/reader/document.rs:62-73` keeps several full copies (`from_utf8`, strip, `display_text`, tabs); `src/ui/reader.rs:105` one gutter row per line; `max_text_size` accepts 1–64 MiB (`src/settings/row.rs:144`). 1 MiB text 47–49 MB RSS; 1.3 MB one-line JSON 116–120 MB; 1 MB Markdown with 5 236 fences 287–485 MB; 64 MiB 1.15 GB. Auto-preview of the JSON stalls 649 ms (`src/app/preview.rs:19`, display on the UI thread `src/ui/reader.rs:100-112`).
- **Finder** — the walk stops at 20 000 entries (`src/find/mod.rs:16`, `src/services/find.rs:21-50`); text search never learns the index was cut (`src/services/find.rs:55-88`, `src/find/text.rs:142-158`, `src/app/find.rs:334-364`): on a 200 000-file tree a phrase that exists returns "no matches".
- **Behaviour** — the "reading…" state gates on `load.path == folder.path` (`src/app/folder.rs:442`), so a folder change keeps the old rows and count for about 1 s with no notice; each notice arms its own 2 s clear timer (`src/app/wiring.rs:108-116`), so a second notice can vanish after 0.5 s; footer hints are fixed text (`src/ui/hints.rs:85,160-175,201`) while `?` reads the merged `keymap.json`; below 60 columns a folder's contents have no page; the `dim` role is 3.73:1 (light `#7d8590`) and 3.63:1 (dark `#666d78`), under WCAG AA (`src/theme/mod.rs:166,204`); words break mid-word at 40 columns (reader table headers, the key page, Settings descriptions); Settings shows numbers without units; the footer mixes `^o` and `alt+i`.
- **Fine** — startup 0.27–0.44 s to the first entries (100 000: 0.75 s), idle CPU 0 %, table hover 14–15 ms at any size, resize storms 1–30 ms, event storms of 10 000 files about 1 s at 37 % CPU.
- **Build** — `Cargo.toml` has no `[profile.*]` sections; release and canary build with Cargo's default release profile.

### Decisions

All taken by the coordinator on the owner's delegation (2026-11-30: "decide by the best recommendation, research when needed, record the decisions").

- **D1: the sidebar caches its flat visible rows** and a path-to-index map in `Browser`, rebuilt only when the tree changes (expand, collapse, listing, dotfiles, hidden names, finder narrowing, marks do not affect it); paint, counts, selection, and movement read the cache; paint touches only the window. Target: `j`, hover, and wheel at 100 000 entries within 2× of 10 000.
- **D2: the table filter's index is built once per listing** and kept with the folder; a key refilters only. The visual range resolves its anchor to an index once per change, not a path join per row per paint.
- **D3: listings format lazily.** The worker keeps raw metadata (mode, uid, gid, size, mtime); owner, group, time, and size strings are formatted for visible rows only and cached per id or per row; per-entry allocations are cut (a profile with `sample`/Instruments guides it). Targets at 100 000 entries: table shown under 600 ms, idle RSS under 120 MB.
- **D4: the reader keeps one copy of the text** (decode once, tabs and display handled per visible line) and renders Markdown blocks lazily for the window where the engine allows; `max_text_size` caps at 16 MiB (64 MiB measured at 1.15 GB is not a sensible default ceiling); the setting's schema and page follow.
- **D5: auto-preview reads at most 256 KiB** of a file while moving through the list (the reader shows `preview` with the size); Enter or focusing the reader loads the whole file up to the cap. Display work moves off the UI thread where the engine allows.
- **D6: the finder searches the whole tree.** The index walk continues past 20 000 on the worker in batches, results stream in, and the status shows `searching… N files`; a hard bound (2 000 000 entries or 30 s) ends it with `stopped at N files` — never silent. Text search uses the full index and states the bound it hit. Name matching stays as today (`find_mode`).
- **D7: behaviour fixes.** The loading gate compares the loading path, so a folder change dims the old rows only briefly and the summary reads `reading… N entries` for the new folder; notices carry a generation, and only the latest notice's timer clears it; footer hints are built from the merged keymap, as the `?` card is; below 60 columns, a selected folder opens as a page (as a file does), with `‹`/`q` back, so its contents are reachable; the startup case of a root whose only child is a folder shows the welcome screen. `R` (Duplicate) stays beside `r` (Rename): it asks first.
- **D8: readability.** The `dim` role moves to at least 4.5:1 on each bundled theme's background (the default pair first, measured), `DESIGN.md` follows; text wraps at word boundaries where fmc wraps it (table headers, the key page, Settings help); Settings values show units (`1 MiB`, `2 s`, `4 spaces`); key notation in the footer hints follows the `?` card's style for every key (no mix of `^o` and `alt+i`).
- **D9: a `dist` profile for shipped builds.** Measured on arm64 macOS (2026-11-30, `/tmp/fmc-profile-research.9EXszB`): the default release binary is 86.9 MiB, 84 % of it tree-sitter parse tables (const data; `tree-sitter-sequel` alone 13.3 MB). `[profile.release]` and `[profile.dev]` stay as they are (dev and CI builds keep their 37–39 s clean build). A new `[profile.dist]` inherits release with `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`: 83.1 MiB (−4.3 %), highlighting and `--version` within noise, clean build about 65 s. `build.yml` builds the archives and packages with `--profile dist` (macOS `cargo build`, Linux `cargo zigbuild`, the glibc 2.17 floor held in the research build) and reads `target/<target>/dist/fmc`; the packages step copies it to the path `cargo-deb` and `cargo-generate-rpm` read. Rejected: `panic = "abort"` (opentui restores the terminal only on the UI thread, so a worker-thread panic leaves the alternate screen; checked live), `opt-level = "s"`/`"z"` (12–75 % slower highlighting for ~1 % size), fat LTO (−0.6 MiB more for +20 s per target), compressing or lazy-loading grammar tables (needs forked grammar crates; breaks the single-binary install). Phase 6 also checks whether a newer `tree-sitter-sequel` that loads on the locked `tree-sitter` 0.27 is smaller, and takes it only if its highlight tests pass unchanged.
- **D10:** new items end their doc comment with `Since v0.20.0.`; the release is a minor bump.

Decisions taken while executing (coordinator-delegated, 2026-11-30; the owner's delegation covers each):

- **C1 (phase 1):** the sidebar's expanded list is computed in `Tree::rebuild` with the rows, not walked at each paint. The watch sync runs on every paint, and walking the nodes there cost about 0.6 ms per key at 100 000 nodes (`sample`).
- **C2 (phase 1):** the table filter's name index is built by the first filter of a listing, not by the listing itself, so a folder that is never filtered pays nothing. A sort keeps it: the names do not change.
- **C3 (phase 1):** `matches_all` skips its sort. Its only caller, the table filter, keeps rows by name membership and never reads the order.
- **C4 (phase 1):** the visual range resolves its anchor by name with a linear scan and returns borrowed names. The scan costs under a millisecond at 100 000 rows, so a cached index was not added.
- **C5 (phase 1):** the measurement harness drives fmc through a private tmux server, with `capture-pane -e` (so a colour-only change, such as a hover, counts), a 3 s timeout per step, and key timings from the send to the first changed capture. A tmux call costs about 13 ms, which is the floor of every key figure below 20 ms.
- **C6 (phase 1):** the JSON fixture is 1.8 MB (16 000 records), not the plan's 1.3 MB; the audit's 1.3 MB figure was not reproduced exactly. Phase 2 uses the same file in both measurements.
- **C7 (phase 2, D3):** the listing's formatting stays eager. The targets (table under 600 ms, idle RSS under 120 MB) were met by the sort keys and the threaded `lstat`; lazy columns would have needed a second pass for the widths. The commit message names what the commit does, not the plan's "lazy listing details".
- **C8 (phase 2, D3):** a folder past 4 096 entries reads its metadata on up to eight scoped threads (`services/fs.rs` `lstat_all`). The sort keys come from `icu_collator`'s sort-key writer, already in the lock; no dependency changed.
- **C9 (phase 2, D4):** the `Document` keeps one copy of the text, as the code already did (the bytes are dropped after the decode). The plan's "several full copies" was not the memory cost: the rendered Markdown view and the highlighter hold the rest. The Markdown view's lazy rendering needs the engine to draw a window of a document, which the locked `opentui` does not offer here; it is recorded as an open question below.
- **C10 (phase 2, D4):** `max_text_size` takes 1 to 16 MiB. The owner's worst case for Markdown is not solved by the cap: 1 MiB of Markdown with 5 000 fences holds about 510 MB.
- **C11 (phase 2, D5):** the preview cut is 256 KiB (`PREVIEW_BYTES`); Tab reads the rest through `Event::Opened`. A focus change, not Enter, starts that read, so Enter on a previewed file keeps its own read.
- **C12 (phase 2):** `ui/markdown_images.rs` `targets` returns early for a source with no image and no HTML tag, which is the common case. It was 130 ms of UI-thread work for a 1 MiB Markdown file (`sample`).
- **C13 (phase 3, D6):** the finder's list is not drawn while the index walk runs. The walk streams its count (`searching… N files`), and the rows, the name search, and the text search start when the index is complete or stopped. A partial list would move under the cursor and give counts that change per batch. Closing the finder cancels the walk; the plan did not name it, and a closed finder would otherwise keep a walk of up to 30 s running.
- **C14 (phase 4, D7, coordinator-delegated 2026-11-30):** below 60 columns Enter on a folder opens its table as a page, as Enter opens a file; the folder stays expanded, and in compact Enter on an expanded folder opens the page instead of collapsing it (`h` collapses). Medium and wide keep the toggle. Reason: the Known gap, decided here as D7 directed. Recorded in `architecture.md`, "Decision: a folder's table is a page in the compact tier".
- **C15 (phase 4, D7, coordinator-delegated):** keys are read per context: `Keymap::keys_in(contexts, actions)` replaces `keys_for`, and each card section and each footer hint reads its own contexts. Before, `keys_for` matched the action in every context, so the changes screen's `j` showed on the list's row after the list's `j` was unbound (found by the live remap). The card changes with it, which the phase's brief did not name; `architecture.md`, "The `?` card shows the merged keys", records the amendment.
- **C16 (phase 4, D7, coordinator-delegated):** a footer hint keeps its fixed label while its actions keep their default keys, as a card row does, so the default footer is the same text. An action with no key reads `unbound`. Prompts and the Settings page keep their fixed keys (their keys are not keymap entries). Limits, recorded: a remapped key that is not one key taps nothing (`app/keys.rs` `hint_presses`), and below 80 columns a remapped key ranks last on a phone row.
- **C17 (phase 4, D7, coordinator-delegated):** a notice's timer clears the message only while its generation is the newest and the message is still the one it armed. The first version borrowed the model inside `clear_message_later`, which the copy keys call while they hold it, so `Y` ended fmc (found live, with no stderr); the function now takes the caller's `&mut Model`, and `the_copy_name_key_clears_its_message_after_two_seconds` runs the key through the handler.
- **C18 (phase 4, D7, coordinator-delegated):** the loading summary reads `reading… N entries` for the listing being read, once it is slow, whichever folder the table shows; the old rows stay dimmed, and the header still names the old folder until the answer. "Dims the old rows only briefly" was read as: the dim lasts the load, and the summary names the new folder from the slow mark on.
- **C19 (phase 4, D7):** the startup welcome already matched D7 (the first paint selects the folder and no preview runs at startup). Verified in the tree and live; a test pins it. No code change.
- **C20 (phase 4, D7):** `R` already asks first: `Act::Duplicate` opens the Duplicate name dialog (Cancel, OK) and copies only on OK. Verified in the tree and live; a test pins that nothing is written until OK. No code change.
- **C21 (phase 4, D7, coordinator-delegated):** below 60 columns the compact folder page's header drops its badges (`read-only`, `folder`, the entry count), so the name keeps its cells (live: `… › gr` became `hogwarts › gringotts`). The summary line counts the entries.
- **C22 (phase 4):** `pages.rs` `reader_page` keeps the compact page while the selected folder's listing runs. The table arrives after the page opens, and the sync reset the focus to the list in between, so the page never opened (found live at 40 columns, not by the tests, which fed the answers at once).
- **C23 (phase 4):** `docs/keymaps.md` said `fmc --help` lists the keys the file sets; it lists none (checked with the release build), so the sentence names the footer and the `?` list only.
- **C24 (phase 5, D8, coordinator-delegated, 2026-11-30):** `dim` moves on the default pair only: dark `#666d78` → `#7f8692` (4.98:1 on `fallback_background`, 4.70:1 on its tint), light `#7d8590` → `#656d78` (4.92:1, 4.66:1). The bundled themes keep their `fg3`: each reads 5.02:1 or more on its `bg` and 4.68:1 or more on the tint (one-dark, the lowest), so no catalog file changed. "Update the theme files where dim is set" was read as "where a value fails". `theme/theme_tests.rs` `dim_text_reaches_4_5_on_the_page_and_its_tint_in_every_palette`; the shortfall list counts `dim` below 4.5:1 (was 3.0). Recorded in `architecture.md`, "Decision: the dim role reads at 4.5:1 on the page".
- **C25 (phase 5, D8, coordinator-delegated):** a number row's unit comes from `Row::with_unit` (`settings/row.rs`): `2 rows`, `5 lines` (reader jump and both context rows), `2 s`, `4 spaces`, `1 MiB`; singular for one (`1 row`, `1 line`, `1 space`). The file, the schema, and the number dialog keep the plain number. The unit tests are in `settings_tests.rs`; the page test in `ui/settings_tests.rs` reads a 40-column frame.
- **C26 (phase 5, D8, coordinator-delegated):** the Settings help line is two rows with a two-column left margin, and wraps at a space (found live at 40 columns: `Reader shows the file the list sele` was clipped mid-word). `BELOW_LIST` goes from 4 to 5, so the list is one row shorter at every height. Recorded in `architecture.md`, "Decision: Settings values show their unit, and the help line wraps at a space".
- **C27 (phase 5, D8, coordinator-delegated):** one key notation, the card's `Chord::display`: `Ctrl+q`, `Alt+i`, `Ctrl+← →`, and `zz` for plain letters. It covers the footer's fixed labels (`ui/hints.rs`), the card's fixed labels (`keys/mod.rs` `KEY_SECTIONS`, `ROW_ACTIONS`), the welcome card, `docs/keymaps.md`, and the taps (`app/keys.rs` `hint_presses`, `phone_rank`). The footer's `z z` becomes `zz`, the card's form. One drive-by fix: the Reader paging row's `ROW_ACTIONS` label never matched its `KEY_SECTIONS` label, so a remapped paging key never showed on that row; the labels match now. Tests: `ui/hints_tests.rs` (every footer key of the default keymap, on every screen state), `keys/tests.rs` `the_card_writes_no_caret_or_lowercase_alt_keys`. Recorded in `architecture.md`, "Decision: one key notation".
- **C28 (phase 5, D8, open question, not decided by the coordinator):** a Markdown table's narrow column cuts a word, in the reader and on the `?` Keys card, in both modes (`Hous|e`, `Founde|r`, `Backspac|e`, measured live). The engine's column fitter gives no per-column minimum (`opentui-0.9.9/src/widget/text_table.rs` `column_widths`), and fmc passes only colours to `MarkdownTableOptions` (`ui/markdown.rs` `table_options`), so no option in fmc fixes it. The owner chooses among three options (`architecture.md`, "Pending decision: a Markdown table cuts a word in a narrow column"); the recommendation is a `Header: value` layout below the width where words stay whole. So D8's item 2 is done for the Settings help and open for the tables.
- **C29 (phase 5, live run):** the live run used `/tmp/fmc-p5-data`, a small Harry Potter folder with a Markdown table, not `/tmp/fmc-perf-data`: the perf folders hold 10 000 to 200 000 entries and no table to read. Scratch configs `/tmp/fmc-p5-cfg-dark` and `/tmp/fmc-p5-cfg-light` set `theme_mode`; the owner's config was not touched.
- **C30 (phase 6, coordinator-delegated, 2026-11-30):** `settings_tests.rs` `a_key_read_outside_keys_fails_the_tests` expects a panic from the `debug_assert!` in `settings.rs` `field`, which release builds compile out, so `cargo test --release` failed on it (found by the phase's release run; CI runs no release tests). It is `#[cfg(debug_assertions)]` now, as the panic-hook test in `tests/cli.rs` already is. The debug suite runs 1357 tests, the release suite 1355; the two differences are these debug-only tests.
- **C31 (phase 6, coordinator-delegated):** `[profile.dist]` builds the shipped archives and packages only. `just build`, `just install`, the dev profile, and the CI builds stay on their profiles, so a local `target/release/fmc` is unchanged. Recorded in `architecture.md`, "Decision: the shipped archives use a dist profile".
- **C32 (phase 7, coordinator-delegated, 2026-11-30):** the Markdown table cut (C28) is accepted for 0.20.0 and tracked as an OpenTUI change (a column minimum width). The plan's recommendation was option 1 (a `Header: value` layout below the width where words stay whole); the coordinator chose the accepted gap, because that layout is a new look for narrow tables, a product choice the owner has not made. Recorded in `architecture.md`, "Known gap: a Markdown table cuts a word in a narrow column (accepted for 0.20.0)", and `docs/markdown.md` says so.
- **C33 (phase 7, coordinator-delegated, 2026-11-30):** the Markdown memory (about 510 MB for 1 MiB with about 5 000 fences) is accepted for 0.20.0 and documented: `docs/markdown.md` ("Size") and `architecture.md`, "Known gap: a 1 MiB Markdown file holds about 500 MB in its rendered view, and the cap does not bound it (accepted for 0.20.0)". No Markdown-only cap and no windowed rendering in this release; a Markdown-only cap is the first follow-up if the owner wants a bound.
- **C34 (phase 7, coordinator-delegated, 2026-11-30):** no handover is written in phase 7. `agent-docs` writes a handover at a plan's close, and the `handoff` skill writes one only on request; phase 8 closes the plan, so it is the point to ask. The plan's phase 7 "handover" is read as that.

Open question for the owner (decided 2026-11-30 as C33: accepted for 0.20.0, documented): the 1 MiB Markdown file with about 5 000 fences holds about 510 MB in the rendered view. Options: (1) a lower default cap for Markdown only (a new setting, a product decision); (2) accept the engine's cost and document it; (3) render the document in windows (an engine change, larger). Recommendation: (2) for 0.20.0, with (1) as a follow-up if the owner wants a bound.

Open question for the owner (phase 5, C28; decided 2026-11-30 as C32: accepted for 0.20.0): a Markdown table cuts a word in a narrow column (at 40 columns, the reader's table headers and the `?` Keys card). Options: (1) fmc lays out a table whose longest word would not fit as `Header: value` lines (new look for narrow tables; `ui/markdown.rs`, `reader/tables.rs`); (2) accept the cut and document it; (3) an OpenTUI change that gives each column a minimum width (waits on the engine). Recommendation: (1). Details in `architecture.md`, "Pending decision: a Markdown table cuts a word in a narrow column".

### Execution rules

- Branch `perf/large-trees-and-files` from `main`, in an executor worktree; one commit per phase; `just verify` before each; the Linux type-check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`, no `error[E…]`) before pushing; async tests wait for the final state they assert.
- Each performance phase records before and after numbers from the same harness (fixtures under /tmp: 10 000 and 100 000 entries, a 200 000-file tree, 1 MiB text, 1.3 MB JSON, 1 MB Markdown with 5 000 fences) in its phase note.
- Live runs in a new Rex tab with `-b <block>` on every send/capture, capitals as `shift+<key>`, scratch `XDG_CONFIG_HOME`.
- Phase 1 is the riskiest (the sidebar's core): its undo is reverting the commit; its tests cover every cache invalidation.

### Phases

#### Phase 1 — Sidebar cache, filter index, visual range

D1, D2. Validation: tests for each invalidation (expand, collapse, list, dotfiles, hidden names, finder), selection kept across a rebuild, filter results equal to the old path; numbers at 10 000 and 100 000 for `j`, hover, wheel, filter key. Commit: `perf(explorer): cache the sidebar's rows and the table filter's index`

#### Phase 2 — Large listings and large files

D3, D4, D5. Validation: listing and RSS numbers at 100 000; reader RSS for the four files; preview latency on the JSON; tests for the preview cut, the 16 MiB cap, and the lazy formatting matching the old strings. Commit: `perf(reader): one copy of the text, a light preview, and lazy listing details`

#### Phase 3 — The finder covers the whole tree

D6. Validation: on the 200 000-file tree the name search finds `house-199/wing-3/room-0999.txt` and the text search finds "Room of Requirement"; the stop message on a bound; streaming status. Commit: `feat(find): search the whole tree and say when the search stops`

#### Phase 4 — Behaviour fixes

D7. Validation: tests for the loading gate, notice generations, hints after a `keymap.json` remap, the compact folder page (open, back, `q`), the startup welcome; live at 40 and 80 columns. Commit: `fix(ui): the loading state, notices, keymap hints, and the folder page on narrow screens`

#### Phase 5 — Readability

D8. Validation: contrast tests for `dim` on every bundled theme; wrapping tests at 40 columns; units on the Settings page; hint notation; live dark and light. Commit: `fix(ui): readable dim text, whole words, units, and one key notation`

#### Phase 6 — The release profile

D9. Validation: binary size, build time, and runtime numbers before and after; the release and canary workflows build with it; `fmc --version` and the suite pass on the release profile. Commit: `build: a smaller release binary`

#### Phase 7 — Docs sync, agent docs sync, ledger close, handover

`docs/` (finder, folder page, settings units, cap), `DESIGN.md`, `CHANGELOG.md`, `architecture.md` records D1–D9, `rules.md` if a rule moved, `index.md`, handover. Commit: `docs: performance, behaviour, and the release profile`

#### Phase 8 — Final validation and the 0.20.0 release

`just verify`, the full harness once more, live runs; ship 0.20.0 with the tap and Nix.

### Test matrix

| Area | Unit | Live / measured |
| --- | --- | --- |
| Sidebar and filter | invalidations, selection, filter equality | 10k/100k latencies |
| Listing and reader | lazy strings, preview cut, cap | RSS and latency table |
| Finder | whole-tree hits, bound message | 200k tree |
| Behaviour | gate, notices, hints, compact page, welcome | 40/80 cols |
| Readability | contrast, wrapping, units, notation | dark and light |
| Profile | — | size, build time, runtime |
| E2E | n/a: no E2E harness | — |

### Out of scope

Replacing the native Markdown engine; a database of the tree; Windows; new features beyond the audit's findings.
