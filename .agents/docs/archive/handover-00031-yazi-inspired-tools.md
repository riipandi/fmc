# Handover 00031: yazi-inspired folder table tools (plan-00031)

updated: 2026-11-30T02:50:00+07:00

Closes plan-00031 on branch `feat/folder-table-tools` (from `f5dd32e`, the `main` of 2026-11-30). The release (0.19.0) is not cut: the owner decides it after the PR.

## Commits (in order)

| Phase | Commit | Subject |
| --- | --- | --- |
| 1 | `01bcaec` | feat(folder): breadcrumb, parent row, row details, steady loading, and the mouse in the folder preview |
| 2 | `777b395` | feat(folder): filter the folder table, unset a range, page, and copy a name |
| 3 | `87965d1` | feat(write): rename and create several files in one editor |
| 4 | `52a628f` | feat(folder): bookmarks and frequent folders |
| D17 | `9992188` | feat(menu): context menus on the folder table and the sidebar's empty area |
| 5 | (this commit) | docs: filter, bulk rename and create, bookmarks, and frequent folders |

## Validation

- `just verify` on the D17 commit: 1297 passed, 2 skipped (format, lint, test, licences).
- Linux type-check `cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`: no `error[E…]`; the only failure is the link step, which lacks the Linux native library (expected).
- Live runs in new Rex tabs (scratch folders under `/tmp/fmc-live`, `XDG_CONFIG_HOME` scratch): phase 1 at 80 and 140 columns (the `..` line, breadcrumb, details, the Locked error state; a light tab at 80); phase 2 at 80 and 140 columns, dark and light (filter typing, Enter, Esc, Esc); phase 3 at 80 columns (five files renamed through the review, marks followed, three entries created), 140 columns (the review and the `No name changed.` notice), light at 80 (create); phase 4 at 80 columns (`M`, the picker, Enter shows the folder); D17 at 80 columns (right-click through Rex's `write` with SGR mouse bytes: a row's menu and the table's empty-area folder menu opened at the pointer).

## Owner checks

1. Colours: the table's name colour for git state, the dimmed table while a listing runs, the bulk editor box, and the picker box, in dark and light. Captures in Rex carry no colour.
2. Right-click on the sidebar's empty area in a real terminal: the live run's tree had no blank rows at that height; the app test covers it.
3. The reader keeps a renamed file's old name until the selection moves (a single rename does the same). Say if the reader should follow the new name.
4. The folder menu's Sort by is four rows (name, size, modified time, extension); the owner's list named one "Sort by". Say if a submenu is wanted.
5. Header sort covers name, size, modified, and extension; permissions, owner, group, and items headers take no click.
6. Bookmarks are path-relative to the browsed root, and visits are a count and a last time: ranking is approximate by design. Two instances visiting one folder keep the last count written.

## Open questions and deviations

- D12 says the git state shows as the name's colour, "as in the sidebar"; the sidebar draws a letter and does not colour names. The table colours names; the sidebar is unchanged (question recorded in `architecture.md`).
- `app/write_tests.rs` is 1067 lines, over the 800-line rule; it predates this branch and was not split.
- `app/folder.rs` passed 800 lines in phase 2; the filter moved to `app/folder/filter.rs` in that phase's commit (no separate refactor commit).
- The `'` key was free; the plan's `B` fallback was not used. `M`, `Z`, `f`, `F`, `Alt+v`, `Alt+r`, `Alt+a`, `Ctrl+f`, `Ctrl+b`, `Y` were free in the contexts the plan names.
- D17 added "Open Folder in Editor" to the folder menu (the existing root menu's row, kept).

## Where things live

- Folder table: `src/app/folder.rs`, `src/app/folder/filter.rs`, `src/ui/folder.rs`, `src/app/folder_menu.rs`.
- Bulk editor: `src/bulk.rs`, `src/lines.rs`, `src/services/bulk.rs`, `src/app/bulk.rs`, `src/ui/editor.rs`.
- Bookmarks and frequent folders: `src/visits.rs`, `src/picker.rs`, `src/app/bookmarks.rs`, `src/ui/picker.rs`, `src/state.rs` (`Marks`, `Changes`).
- Decisions: `architecture.md` ("the folder table's preview shows the path…", "the folder table filters by name…", "several names are renamed or created…", "bookmarks and frequent folders are per root…", "the folder menu is the context menu…").
