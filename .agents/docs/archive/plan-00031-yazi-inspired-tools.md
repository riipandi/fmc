---
status: done
created: 2026-11-30T00:02:14+07:00
updated: 2026-11-30T02:35:16+07:00
phases:
    - id: 1
      title: Folder preview UX - no git column, breadcrumb and parent row, row details, loading and empty states, full mouse
      status: done
      note: "Commit 01bcaec. `just verify` 1228 passed, 2 skipped; live at 80 and 140 columns, the `..` line, the breadcrumb cut, and the Locked error state. Deviations: the table colours names by git state, but the sidebar shows a letter and does not colour names (open question in architecture.md); header sort covers name, size, modified, extension only."
    - id: 2
      title: Filter the folder table, and the small keys (unset range, paging, copy name)
      status: done
      note: "Commit 777b395. `just verify` 1237 passed, 2 skipped. Keys checked against bindings.rs: f, Alt+v, Ctrl+b, and Y were free in the table; Ctrl+f gets a no-prompt table row beside the finder's prompt row. Deviation: app/folder.rs passed 800 lines inside this phase's commit, so the filter moved to app/folder/filter.rs in the same commit (the code was new, so no separate refactor commit). Live: 80 and 140 columns, dark and light; filter typing, Enter, Esc, Esc."
    - id: 3
      title: A multi-line name editor; bulk rename and bulk create
      status: done
      note: "Commit 87965d1. `just verify` 1270 passed, 2 skipped (new: lines, bulk plans, the batch rename and create in services, the box, the editor flows). Live in a scratch folder under /tmp at 80 columns: five marked files renamed through the review, marks followed, three entries created (a folder and two files), footer `Created 3 entries.`; at 140 columns the review and the `No name changed.` notice; light theme at 80 columns. Keys checked: Alt+r and Alt+a free. Open: a renamed file open in the reader keeps its old name until the selection moves (as a single rename does)."
    - id: 4
      title: Bookmarks and frequent folders
      status: done
      note: "Commit 52a628f. `just verify` 1291 passed, 2 skipped (new: visits, the picker, the state's marks and their merge, the bookmark flows). Keys: ' was free, so no B fallback; M and Z were free in the sidebar and the table. Live at 80 columns: M bookmarks, the picker lists it, Enter shows it in the table and selects it in the list. Two instances merge by folder (state tests), not by value."
    - id: 5
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Docs landed with each phase (`docs/usage.md`, `keymaps.md`, `configuration.md`, `CHANGELOG.md`, `DESIGN.md`, `architecture.md` D1 to D17, `rules.md` Writes and state, `rust.md`, `shape.md`); README unchanged (its Browse line still holds). Ledger closed: this plan and `handover-00031-yazi-inspired-tools.md` moved to `archive/`, the index updated. The phase 5 commit is `docs: filter, bulk rename and create, bookmarks, and frequent folders`."
    - id: 6
      title: Final validation and the 0.19.0 release
      status: done
      note: "Validation done: `just verify` 1297 passed, 2 skipped on the D17 commit; the Linux type-check has no `error[E…]` (the link step lacks the Linux native library, as expected); live runs at 80 and 140 columns, dark and light, in phases 1 to 3, and right-click through Rex at 80 columns for D17. The PR is opened; the 0.19.0 release is not cut (the owner's call after the PR)."
---

## Polish the folder preview, and bring the rest of yazi's sensible tools to the folder table — release 0.19.0

### Objective

The owner asked (2026-11-30) to drop the folder preview's `git` column and to improve how the preview behaves; phase 1 does that first (D12–D16).

plan-00030 adopts yazi's visual select, select all and invert, column sorting, and jump history for the folder table. Research on yazi 26.9.1 (its source at v26.9.1 and a live run in a scratch folder, 2026-11-29) listed more tools that fit fmc. The owner asked (2026-11-30) for every one that is recommended and sensible. After this plan the folder table can be filtered as you type, several files can be renamed or created in one editor, folders can be bookmarked and found again by how often they are visited, and a few small keys from yazi are in place.

### Current state (verify before each phase; plan-00030 lands first)

- **Finder** — `/` narrows the sidebar's rows by name as you type (`src/app/find.rs`), which is yazi's `f`, not yazi's `/`. The folder table has no filter.
- **Writes** — rename and create run through `src/app/write.rs` and `src/services/write.rs` (a free name is taken, never overwrite; `rules.md` "Writes"); the dialogs are single-line inputs (`src/app/overlay.rs`).
- **Keys** — free in Everywhere, Browse, and Reader per the research (2026-11-29, `src/keys/bindings.rs:283-458`): `Ctrl+b`, `Alt+v`, `Alt+a`, `Alt+r`, `f`, `F`, `Z`, `Y`, `M`, `u`, `U`, `i`, `I`, `T`, `W`, `C`. plan-00030 takes `V`, `Ctrl+a`, `Ctrl+r`, and the `,` prefix.
- **State** — per-folder UI state in `meta/state.json` with a lock and key-by-key writes (plan-00026).
- **yazi evidence** — filter narrows and needs Esc twice (input, then filter); unset mode removes a range from the selection; bulk rename opens a list of names, shows `old -> new`, and asks to continue; yank clears the selection (`yazi-actor/src/mgr/{filter,escape,bulk_rename,yank}.rs` at v26.9.1, live captures 2026-11-29).

### Decisions

- **D1: filter the table** with `f` while it has focus: an input under the table narrows the rows by name as you type (the finder's matching, `find_mode`), the summary counts the shown rows, Enter keeps the filter and returns to the rows, Esc clears it (first Esc leaves the input, second clears, as yazi). The filter is per folder for the session, not saved. `n`/`N` are not added: the filter covers finding a row.
- **D2: unset range** with `Alt+v`: like `V`, but committing removes the range from the marks.
- **D3: `Ctrl+f` / `Ctrl+b`** page down and up in the table and the reader, where no prompt is open.
- **D4: `Y` copies the selected entry's name** (the sidebar or the table), as `y` copies its path.
- **D5: a multi-line name editor**, an overlay with one name per line, line numbers, and the usual caret keys, built once for D6 and D7. Save with `Ctrl+s`, cancel with Esc.
- **D6: bulk rename** with `Alt+r`: the editor lists the marked names (or the selected one) in order; on save fmc shows `old → new` for each changed line and asks to confirm; renames run on a worker, swaps and cycles go through a temporary name in the same folder, a name that exists outside the set or two lines with one name stop the whole batch with the reason, and a line count that differs from the list refuses to save. Only renames: no moves across folders (a `/` in a name is refused).
- **D7: bulk create** with `Alt+a`: the editor starts empty; each line is a name to create in the shown folder, a trailing `/` makes a folder; existing names are skipped and listed; nothing is overwritten.
- **D8: bookmarks** per browsed root, stored in the per-folder state: `M` toggles a bookmark on the selected folder (or the table's folder); `'` opens a picker of the root's bookmarks (name and path relative to the root); Enter shows that folder in the table and selects it in the sidebar. If `'` is taken in the key map, use `B` and record it.
- **D9: frequent folders** with `Z`: fmc counts visits to each folder shown in the table (count and last visit, frecency as zoxide ranks: visits weighted by age), per root in the per-folder state, at most 200 folders per root; `Z` opens a picker sorted by that score, with typing to narrow. Only folders inside the browsed root; no shell integration.
- **D10: not adopted.** Tabs (a second model; several fmc instances already keep their own state); a tasks panel (the footer names runs; revisit when a run can be cancelled); spot (the table and footer show the facts); force paste, permanent delete, symlinks and hard links, shell commands, and external fd/rg/fzf (the write and launch rules).
- **D12 (owner, 2026-11-30): no `git` column.** `git` is removed from the column set, the default `folder_columns`, and the schema; the git state shows as the name's colour, as in the sidebar. A `git` name left in a user's `folder_columns` is skipped with the usual unknown-column notice.
- **D13 (owner, 2026-11-30): breadcrumb and parent row.** The reader header shows the folder's path from the root as segments (`root › src › app`); a click on a segment shows that folder. The table's first row is `..` (dim) except at the browsed root; Enter, `h`, or a click on it shows the parent.
- **D14 (owner, 2026-11-30): details of the selected row** on one dim line between the rows and the summary: the full name (or link target `→ …`), the exact size in bytes, the octal mode, created and modified times (`YYYY-MM-DD HH:MM`; created left out where the file system has none). It follows the table's selection, or the first row while the sidebar has focus.
- **D15 (owner, 2026-11-30): loading, empty, and no flicker.** When the shown folder changes, the previous table stays, dimmed, until the new listing arrives (never a blank frame); after 150 ms without it, the summary line reads `reading… N entries` and counts up from the worker. An empty folder shows `Empty folder` and the create keys as a hint; an unreadable folder shows the error instead of rows.
- **D16 (owner, 2026-11-30): full mouse.** A click selects a row (and focuses the table), a double-click (two clicks on one row within 400 ms) opens it as Enter does, a click on a column header sorts by it (a second click reverses), and the wheel scrolls. Long names are cut in the middle so the extension stays (`marauders-ma…-notes.md`), in the table only.
- **D17 (owner, 2026-11-30): context menus on the folder table and the sidebar's empty area.** Right-click on a table row selects it and opens the item menu (the Space menu's items for that row, including Copy Relative Path and Copy Full Path; with marks, the menu acts on the marks as Space does). Right-click on the table's empty area (below the rows, or on the summary and details lines) opens the folder menu for the shown folder: New file, New folder, Paste (when the clipboard holds entries), Select all, Sort by (name, size, modified, extension), Copy relative path, Copy full path, Show in the file manager. The keyboard opens the same folder menu with the Space menu when the `..` row is selected, or with a key verified free (recorded). In the sidebar, a right-click on a row opens that row's menu (selecting it first), and a right-click on the sidebar's empty area (below the last row) opens the folder menu for the browsed root, as above, with Show dotfiles in place of Sort by. Menus open at the click position, clamped inside the screen; Esc closes; items that cannot apply (Paste with an empty clipboard) are dimmed and skipped by j and k, as the menu already does. Built as its own commit after phase 4 (`feat(menu): context menus on the folder table and the sidebar's empty area`), with tests for each entry point (row and empty area, table and sidebar, mouse and keyboard), a live check through Rex where Rex can send mouse events, and docs in `docs/usage.md` and the key help. Rex has no mouse method, but its `write` method sends SGR mouse bytes that fmc reads: a right press on a table row and on the table's blank area opened the menus at the pointer live (80 columns); the sidebar's empty area is covered by the app test, since the expanded tree had no blank rows in the live run.
- **D11:** new items end their doc comment with `Since v0.19.0.`

### Execution rules

- Branch `feat/folder-table-tools` from `main` after plan-00030 is merged. One commit per phase; `just verify` before each; the Linux type-check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`, no `error[E…]`) before pushing.
- Live runs in a new Rex tab with `-b <block>` on every `rex send`/`send-key`/`capture` (never the owner's pane); capitals sent as `shift+<key>`; writes only in a scratch folder under /tmp.
- Phase 2 is the riskiest (several renames at once): its undo is reverting the commit; its tests cover swaps, cycles, collisions, and a refused batch leaving every file untouched.

### Phases

#### Phase 1 — Folder preview UX

D12–D16 in `src/ui/folder.rs`, the reader header, `src/app/folder.rs`, `src/app/mouse.rs`, and the folder listing worker.

Validation: tests: no `git` column and its schema entry gone, a stale `git` name gives the notice; breadcrumb segments and a click on one; `..` present below the root, absent at it, and opens the parent; the details line for a file, a folder, and a link; the previous table kept (dimmed) until the new listing, the counting summary after 150 ms, the empty and error states; click, double-click, header click and reverse, wheel; middle truncation keeps the extension. Live run at 80 and 140 columns moving quickly through folders shows no blank frame.

Commit: `feat(folder): breadcrumb, parent row, row details, steady loading, and the mouse in the folder preview`

#### Phase 2 — Filter and small keys

D1–D4.

Validation: tests: the filter narrows and counts, Esc twice clears, Enter keeps it, it survives a refresh; `Alt+v` removes a range; `Ctrl+f/b` page; `Y` copies the name of the sidebar row and the table row; key help lists them.

Commit: `feat(folder): filter the folder table, unset a range, page, and copy a name`

#### Phase 3 — Bulk rename and bulk create

D5–D7.

Validation: tests for the editor (caret, lines, save, cancel); bulk rename: plain, swap `a↔b`, cycle `a→b→c→a`, a collision with an outside file refuses all, duplicate lines refuse all, a changed line count refuses to save, a `/` is refused; bulk create: files and folders, an existing name skipped; live run in a scratch folder renames five files and creates three entries.

Commit: `feat(write): rename and create several files in one editor`

#### Phase 4 — Bookmarks and frequent folders

D8, D9 through the per-folder state merge.

Validation: tests: toggle a bookmark, pick it, bookmarks kept per root across runs (state round trip), two instances keep each other's bookmarks (the key-by-key merge); frecency ranking on fixed visit times, the 200 cap, folders outside the root never recorded.

Commit: `feat(folder): bookmarks and frequent folders`

#### Phase 5 — Docs sync, agent docs sync, ledger close, handover

`docs/usage.md`, `docs/keymaps.md`, `docs/configuration.md` (the state now holds bookmarks and visits), `CHANGELOG.md`; `architecture.md` records D1–D10; `rules.md` "Writes" (bulk rename is renames only); `index.md`; handover.

Commit: `docs: filter, bulk rename and create, bookmarks, and frequent folders`

#### Phase 6 — Final validation and the 0.19.0 release

`just verify`; live runs; release after 0.18.0.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Preview UX | columns, breadcrumb, `..`, details, loading, empty, mouse, truncation | fast moves at 80/140 |
| Filter and keys | narrow, Esc, Enter, refresh, unset, paging, copy name | table at 80/140 |
| Bulk rename/create | swaps, cycles, collisions, refusals, skips | scratch folder |
| Bookmarks and frecency | toggle, pick, round trip, two instances, ranking, cap | two folders, two runs |
| E2E | n/a: no E2E harness | — |

### Out of scope

Tabs; a tasks panel; spot; jumping outside the browsed root; shell integration; overwrite, permanent delete, links.
