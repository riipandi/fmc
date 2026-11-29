---
status: done
created: 2026-11-29T22:30:00+07:00
updated: 2026-11-30T01:32:10+07:00
phases:
    - id: 1
      title: The folder table's look - spacing, icons, colours, summary - and the file size in the footer
      status: done
      note: "Commit f129ad1. Live run at 140 columns dark and at the light tab's own width (the 80-column light tab could not be resized: the GUI client owns the block, so its resize only requests it)."
    - id: 2
      title: Moving inside the folder table
      status: done
      note: "Commit 26f2b60. Live runs: dark at 140 (Tab, a visual range ended by Esc, Enter on a file, the table's hints), light at the tab's own width (the cursor bar). Mouse clicks are covered by the app test only; the live run sends no mouse input."
    - id: 3
      title: Sorting by column
      status: done
      note: "Commit: this phase's commit (its hash is recorded with phase 4). Release budgets pass (`cargo test --release`): the 10 000-row sort, and the 10 000-entry listing with a name sort. Live runs: dark at 140 (`,s` ascending, then `,S` on Louvre, where the remembered order applied) and dark at 80 (the arrow beside git). Light is not checked: the light tab cannot be resized (see phase 1)." 
    - id: 4
      title: File-manager actions on the table's rows
      status: done
      note: "Commit: this phase's commit (its hash is recorded with phase 5). Live run, dark at 140 columns in a scratch folder under /tmp: rename from the table (the caret before the extension, the table and the sidebar show the new name), copy and paste into the shown folder (the copy lands and the cursor moves to it), and Trash through the confirm (the file leaves the folder and the cursor moves on). Dark at 80 columns checked for the table. Light is not checked: the light tab cannot be resized. The Space menu's two copy-path rows are covered by app tests, and the live run did not open the menu. Tests: 1171 pass in verify. Rex sends a bare capital as lowercase, so `shift+d` is the Delete key in a live run."

    - id: 5
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Commit: this phase's commit. The records of D1 to D8 and the amendments are in `architecture.md`; `rust.md` and `shape.md` name the table's contracts and modules; the superseded table record says what changed. No handover file was written (the owner asked for the report, not a handover). `docs/usage.md`, `docs/keymaps.md`, `DESIGN.md`, and `CHANGELOG.md` carry each phase's user-visible change; `docs/configuration.md` names the remembered sort."

    - id: 6
      title: Final validation and the 0.18.0 release
      status: done
      note: "Tag `v0.18.0`, release https://github.com/riipandi/fmc/releases/tag/v0.18.0 (the release workflow run 46293668143 succeeded; the AUR job did not push, `AUR_SSH_KEY` is unset). `just verify` exits 0 on the release branch: 1205 tests pass, licenses ok. The Linux type check is the CI `rust` jobs for x86_64 and aarch64 Linux, green on PR #72's head; the 10 000-entry timings are phase 3's release budgets. PR #72 merged without a rebase: it was 7 commits behind main, with no conflict (owner, 2026-11-30). The CHANGELOG entries that PR #72 filed under 0.17.0 moved to 0.18.0 in the release PR #75 (merge `97ed097`). The Homebrew tap is at `ad99cf1` (`fmc 0.18.0`); the Nix PR is #77. No handover file was written, as in phase 5."

---

## Make the folder view a small file manager — release 0.18.0

### Amendments (owner, 2026-11-29)

Recorded before the phase that uses each one.

- **A1 (D5, owner addition, 2026-11-29; phase 2).** With a folder selected in the sidebar, `Tab` always moves focus to the folder table in the reader, also while its listing is still loading and for an empty folder. `Tab` from the table returns to the sidebar, exactly as `Tab` does for a file.
- **A2 (D5, coordinator for the owner, 2026-11-29; phase 2, corrected the same day from a live yazi run).** Visual select, as yazi's visual mode: `V` sets an anchor, stored as a path, not an index. The range is the visible rows between the anchor and the cursor, in the table's current order. `j`, `k`, `gg`, `G`, `Ctrl+d`, `Ctrl+u`, and the mouse extend the range and redraw it. `Esc`, any file action, leaving the table (`Tab`, `h`, `Enter`, `q`), or a sort (phase 3) commits the range by adding it to the shared marks set (`Browser.marked`); a commit never removes a mark. A second `V` discards the pending range: nothing is marked. `Esc` in visual mode only commits: it clears no marks and moves no focus, and it is handled before the list's `Esc` rule (`app/capture.rs`).
- **A3 (phase 2, coordinator for the owner, 2026-11-29).** `Ctrl+a` marks every visible table row, and `Ctrl+r` inverts the marks over the visible table rows. A folder place shown in the table is recorded in the `Ctrl+o` and `Alt+i` jump history, which `Shown::path` did not allow for folders before this amendment. The table is a focus the key parser knows (a state flag), so the list's actions dispatch for it explicitly (yazi's P4).
- **A4 (D6, owner via coordinator, 2026-11-29; phase 3).** Sorting uses a `,` prefix, so `s` and `S` keep their sidebar meanings (`s` marks, as in the sidebar): `,n` name, `,s` size, `,m` modified, `,e` extension, and the uppercase forms `,N`, `,S`, `,M`, `,E` sort descending. Folders stay first. Name order in the table is natural (`icu_collator` with numeric ordering), in the table only; the sidebar's order is unchanged. The choice is remembered per folder, as D6 says. The header marks the column with `↑` or `↓`.
- **A5 (phase 4, owner via coordinator, 2026-11-29).** The rename caret sits before the extension. `y` copies the table row's path when the table has focus (yazi's P2). Marks made on table rows survive a listing or a poll while their folder is collapsed in the sidebar (yazi's P3), with a test.
- **A6 (D9, owner via coordinator, 2026-11-29).** Key help (`?`) lists `V`, `Ctrl+a`, `Ctrl+r`, and the `,` sort keys in the table's context, and the footer's hints follow the table's focus.
- **A7 (D1 amendment, owner, 2026-11-30; phase 1 follow-up).** The rule under the folder table's header spans the table's whole width, from the left inset to the right padding edge. The table area is the pane between its borders, less the bar column at its right edge, which the scrollbar takes when a table overflows. The rule ends at the padding's edge, as the rows' last cells do. The live layout at 80 and 140 columns already did this; the test `the_header_rule_spans_the_table_from_the_inset_to_the_padding_edge` pins it.
- **A8 (D7 amendment, owner, 2026-11-30; phase 4).** The context menu gains two items after "Show in Finder" (the Space menu in the sidebar, and the same menu on a table row): "Copy Relative Path" (relative to the browsed root, `/`-separated, a folder without a trailing slash) and "Copy Full Path" (the absolute path as shown, not canonicalised through symlinks). Both copy through the clipboard path `y` uses and show the same footer confirmation. With marks, they copy one path per line in the tree's order. No existing copy-path item was in the menu, so none is replaced. Key help and `docs/usage.md` follow.
- **Out of scope (owner, 2026-11-29):** a table filter (`f`), `n` and `N` in the table, bulk rename or create, bookmarks, zoxide-style jumps, and tabs.

### Objective

0.16.0 shows a selected folder's contents as a table in the reader. The owner's screenshot (2026-11-29, a Linux home folder at about 200 columns) shows the name flush against the panel's left edge, the other columns packed at the right edge with one space between them, and no icons or colours. The owner asked (2026-11-29) to tidy the padding and gaps, make the folder view usable as a file manager while keeping it light, and show the open file's size in the footer. After this plan the table looks like the sidebar (icons, colours, spacing), its rows can be selected, opened, sorted, and acted on with the actions the sidebar already has, a summary line closes the table, and the footer names the size of the file shown.

### Current state (verify before each phase)

- The table: `src/ui/folder.rs` (`Piece`, `lines`, `Grid`, `FolderView`), the model and worker listing in `src/explorer/` and `src/services/fs.rs`, the preview wiring in `src/app/folder.rs` and `src/app/preview.rs` (plan-00028, `architecture.md` folder-view records). Columns: `folder_columns` in `settings.json`, default `["git","size","modified","permissions","owner"]`; narrow widths drop columns from the end.
- The sidebar's look: icons and colours in `src/ui/tree.rs` (`:139-185`), git marks per path (`src/diff/marks.rs`).
- File actions: create, rename, copy, cut, paste, Trash, marks, open, open with, reveal (`src/app/write.rs`, `src/app/open.rs`, the `Space` menu in `src/app/overlay.rs`), all acting on the sidebar's selected row or marks.
- Focus: `Tab` switches list and reader; the reader's scroll keys move the table when it has focus; Enter on a folder in the tree toggles it.
- Footer: `src/ui/footer.rs` shows lines, language, encoding, and scroll position for a shown file; sizes are formatted by `reader/binary.rs:5-10`.

### Decisions

- **D1 (owner, 2026-11-29): spacing.** The table uses the reader's text inset (the same left padding as a document), one column of right padding, and a gap of two columns between columns. The `name` column takes the remaining width; the others are sized to their content. `size` and `items` are right-aligned. The header row is dim and followed by a thin rule.
- **D2 (owner, 2026-11-29): icons and colours as the sidebar.** Each row gets the tree's icon (or the plain glyph under `icons: "plain"`), folder and link colours, and the git mark's colour; a hidden-by-noise or ignored entry is dimmed as in the tree.
- **D3 (owner, 2026-11-29): a summary line** under the rows, dim: `N folders · M files · <total size of the files>` (not recursive), plus `· K hidden` when dotfiles or hidden names hide entries.
- **D4 (owner, 2026-11-29): the open file's size in the footer**, before the line count, in the same units as the reader (`4.2 KB`).
- **D5 (owner, 2026-11-29): moving inside the table.** With a folder shown, `Tab` (or `l` on the selected folder) focuses the table; `j`/`k`, `gg`/`G`, `Ctrl+d`/`Ctrl+u`, and the mouse select a row, with the selection drawn as the tree's. `Enter` on a file opens it in the reader (as Enter in the tree) and selects it in the sidebar; `Enter` on a folder shows that folder in the table and expands and selects it in the sidebar; `h`/`Backspace` shows the parent folder (not above the browsed root); `Tab` returns to the sidebar; `q` closes to the welcome screen as today. The table's selection is kept per folder for the session.
- **D6 (owner, 2026-11-29): sorting.** With the table focused, `s` cycles the sort column through `name`, `size`, `modified`; `S` reverses; folders stay first; the header marks the column with `↑`/`↓`. The choice is remembered per folder in the UI state (plan-00026's per-folder state). The sidebar's order is unchanged.
- **D7 (owner, 2026-11-29): file-manager actions on the table's rows.** With the table focused, the sidebar's file-action keys, exactly as the key map binds them for the list (create, rename, copy, cut, paste, mark, Trash, open, open with, reveal, and the `Space` menu), act on the table's selected row (or its marks), with the same dialogs and confirmations. Actions reuse the existing code paths with the row's path; no new write kind. Marks made in the table and in the sidebar are one set.
- **D8: performance.** Selection, sorting, and the summary use the listing already in memory; sorting is done on the worker for folders over 5 000 entries; painting stays limited to the visible rows. A 10 000-entry folder sorts and paints in under 100 ms in release.
- **D9:** new items end their doc comment with `Since v0.18.0.`; key help (`?`) and the footer's key hints follow the table's focus.

### Execution rules

- Branch `feat/folder-view-file-manager` from `main`, in its own worktree; it runs alongside plan-00029, which touches other files. Before the PR, merge `origin/main` (never rebase a pushed branch) and resolve `CHANGELOG.md` and `architecture.md` by keeping both sides.
- One commit per phase; `just verify` before each; the Linux type-check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`, no `error[E…]`) before pushing.
- Every phase ends with a live run in a new Rex tab at 80 and 140 columns.

### Phases

#### Phase 1 — Look, summary, and footer size

D1–D4 in `ui/folder.rs` and `ui/footer.rs`.

Phase 2 note (2026-11-30): the table's focus, keys, cursor, visual range, marks, and click are in `architecture.md`, "the folder table has a focus, a cursor, a visual range, and its own keys". The browsed folder has no sidebar row, so the sidebar selects its first row while the table shows it.

Phase 1 note (2026-11-29): the spacing costs cells, so at 80 columns the table keeps git and size, and modified drops (it kept git, size, and modified before). The footer's size yields to a notice while one shows: the size cut the notice's text at 80 columns in `app/picture_tests.rs` `a_box_with_a_reason_does_nothing_and_says_why`. This is fmc's own choice, not the owner's; the owner should confirm it (`architecture.md`, "the folder table is inset, ruled, summed, and iconed as the tree is").

Validation: TestApp tests: the name starts at the reader's inset; two-column gaps; `size` right-aligned; the rule under the header; icons and colours equal the tree's for the same entry; the summary counts on a fixture (2 folders, 3 files, 1 hidden); the footer shows `4.2 KB`-style size for an open file and none for a folder.

Commit: `feat(folder): spacing, icons, colours, and a summary in the folder table; the file size in the footer`

#### Phase 2 — Moving inside the table

D5 in `app/folder.rs`, `app/keys.rs` (or the key map), `app/mouse.rs`.

Validation: tests for focus in and out, j/k bounds, Enter on a file (reader shows it, sidebar selects it), Enter on a folder (table and sidebar follow), `h` stops at the root, selection kept when coming back, `q` to welcome; key help lists the table's keys.

Commit: `feat(folder): select and open rows in the folder table`

#### Phase 3 — Sorting by column

D6, D8.

Validation: tests for each column and direction with folders first, the header arrow, the per-folder memory through the state merge; the 10 000-entry timing test.

Commit: `feat(folder): sort the folder table by name, size, or date`

#### Phase 4 — File-manager actions on the table's rows

D7, reusing `app/write.rs` and `app/open.rs` with the row's path.

Validation: tests for each action from the table (rename shows the new name in the table and the tree; Trash asks and removes the row; paste into the shown folder; marks shared with the sidebar); a live run renames, copies, and trashes a file in a scratch folder from the table.

Commit: `feat(folder): file actions on the folder table's rows`

#### Phase 5 — Docs sync, agent docs sync, ledger close, handover

`docs/usage.md` (the folder view as a file manager), `docs/keymaps.md`, `DESIGN.md` (the table component), `CHANGELOG.md`; `architecture.md` records D1–D8; `index.md`; handover.

Commit: `docs: the folder view as a file manager`

#### Phase 6 — Final validation and the 0.18.0 release

`just verify`; live runs; release after 0.17.0 (plan-00029).

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Look | inset, gaps, alignment, icons, summary, footer size | 80/140 cols, dark and light |
| Moving | focus, keys, Enter, `h`, memory | browse a real tree |
| Sorting | columns, direction, memory, timing | 10 000 entries |
| Actions | each action from the table | rename, copy, Trash in a scratch folder |
| E2E | n/a: no E2E harness | — |

### Out of scope

Editing files; recursive folder sizes; multiple columns of icons (grid view); dragging rows; a second pane (two-pane copy).
