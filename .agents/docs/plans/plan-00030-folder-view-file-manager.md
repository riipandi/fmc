---
status: awaiting-approval
created: 2026-11-29T22:30:00+07:00
updated: 2026-11-29T22:30:00+07:00
phases:
    - id: 1
      title: The folder table's look - spacing, icons, colours, summary - and the file size in the footer
      status: pending
      note: —
    - id: 2
      title: Moving inside the folder table
      status: pending
      note: —
    - id: 3
      title: Sorting by column
      status: pending
      note: —
    - id: 4
      title: File-manager actions on the table's rows
      status: pending
      note: —
    - id: 5
      title: Docs sync, agent docs sync, ledger close, handover
      status: pending
      note: —
    - id: 6
      title: Final validation and the 0.18.0 release
      status: pending
      note: —
---

## Make the folder view a small file manager — release 0.18.0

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
