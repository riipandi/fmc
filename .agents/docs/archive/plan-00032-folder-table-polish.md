---
status: done
created: 2026-11-30T03:17:18+07:00
updated: 2026-11-30T04:37:35+07:00
phases:
    - id: 1
      title: The header rule, the details block, the menu separator, and the sidebar toggle in the status bar
      status: done
      note: "Verify 1315 passed (baseline 1301). Live at 80 (table, row menu, icon click), 140 (details), 60 (table), 40 (compact sheet), light 80 (colours, icon click both ways). The folder table has no page below 60 columns (`app/pages.rs` `reading` counts documents only), which predates this plan, so 40 checks the menu and the footer. Decisions taken: the rule runs one cell past the table to the inner edge (the bar's column; a thumb cuts it); the thin grouping is U+2009; the `hover` palette role, which nothing drew, becomes `hover_bg` in phase 2; the mark widget is removed, not hidden. Commit 94d5d27."
    - id: 2
      title: Hover on the folder table's rows and the sidebar's rows
      status: done
      note: "Verify 1327 passed. Live at 80, 140, and light 80 (dark and light shade, header underline on size and modified, not on permissions at 140, blank rows and the separator shade, the summary and details do not, the shade clears on leave and on a key); mouse false: the tracking modes 1000, 1002, and 1003 stay unset, so no motion arrives (checked with the mode read, not by injected bytes). The shade repaints the whole frame on a change of row (the menu's hover does the same); it lists nothing. Decisions taken: the palette's unused `hover` role becomes `hover_bg` (derived `bg` mixed 30% toward `sel`, optional `hover_bg` role in a theme file); five bundled themes fall below 7:1 text on it (catppuccin-latte, everforest, one-dark, rose-pine-dawn, tokyo-night-day), and the shortfall list names them, as it does their row tint. Commit d00cc7d."
    - id: 3
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Docs of both phases (DESIGN.md, usage, configuration, keymaps, CHANGELOG `[Unreleased]`), architecture records D1 to D8 and a known gap, rust.md contracts (hover, the table's chrome), shape.md, index.md, handover-00032. Commit 9fc8620."
    - id: 4
      title: Final validation and the 0.19.1 release
      status: done
      note: "Validation: `just verify` green at 1327 passed on the merged tree; the Linux check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`) has no compiler error, only the link errors from the missing Linux OpenTUI library; the live runs are in the phase notes; mouse off checked by the tracking modes (1000, 1002, 1003 unset). The seven README shots re-shot with their 0.19.0 scenes (`22c6b1f`, the hero's path is under /tmp and the search has 117 matches, one fewer than 0.19.0); the README credit `8430a8e`; origin/main merged (`8694166`). The polish PR #88 merged as `556abd8`. The 0.19.1 release PR #89 merged as `35b7447`, tag `v0.19.1` on it; the release workflow (run 46316197042) published the four archives with their checksums, the .deb and .rpm, and `fmc.rb`. The AUR job pushed nothing: `AUR_SSH_KEY` is not set. The Homebrew tap commit is `dc9c2c9` (`brew info` reads stable 0.19.1), and the Nix flake PR #90 merged as `ce3a664`. The owner's own install still shows 0.19.0 until `brew upgrade`."
---

## Polish the folder table and add hover — release 0.19.1

### Objective

The owner's screenshot of the 0.19.0 folder table (2026-11-30, `assets/screenshots/folder-table.png`) shows the header rule stopping short of the panel's edges, the details line packed against the rows and cut at its end (`modified 2…`), and the context menu's copy-path items in the same group as Open. The owner asked (2026-11-30) to run the rule edge to edge, give the details room and make them fit narrow terminals, separate the copy-path items, move the sidebar toggle (`«` on the sidebar's border) to the left end of the status bar on the desktop layout with a better icon, and add a mouse hover to the folder table, asking whether the sidebar should have one too. After this plan the table reads as one panel, the details fit any width, the menu groups read clearly, and both lists show the row under the pointer.

### Current state (verify before each phase)

- **Rule** — `src/ui/folder.rs:116-117` draws `─` from `INSET` for `width - INSET - RIGHT` cells, so it stops at the table's padding, not at the panel's inner edges.
- **Details** — `src/ui/folder.rs:221-222` `details`: one dim line under the rows, fields joined by ` · `, cut at its end to the table's width; the summary line follows directly. No gap above it.
- **Menu** — `src/ui/menu.rs` (and `menu_tests.rs`): groups separated by a rule row; Copy Relative Path and Copy Full Path sit in the Open group after Show in the file manager (plan-00030 D7 amendment).
- **Mouse** — OpenTUI's mouse tracking is on unless `mouse: false` (plan-00026); `src/app/mouse.rs` handles clicks, double-clicks, right-clicks, and the wheel; no motion handling for rows.

### Decisions

- **D1 (owner, 2026-11-30): the header rule runs edge to edge**, from the panel's inner left border to its inner right border (the same span as the reader header's own separator), joined to nothing (no `├`/`┤`). The header text keeps its inset.
- **D2 (owner, 2026-11-30): the details become a block with room.** One blank line separates the rows from the details. The details show as labelled fields on as many lines as the width needs, never cut mid-field: at 80 columns and wider two lines (`Half-Blood Prince.txt · 819 237 bytes · 0644` then `created 2026-11-06 09:00 · modified 2026-11-06 09:00`); below the width a field needs, fields drop in this order: created, mode, exact bytes; the name is cut in the middle (as the rows) as the last resort. The summary line follows after the details, also dim. Byte counts get thin grouping (`819 237`).
- **D3 (owner, 2026-11-30): a separator in the context menu** between the open actions (Open, Open With…, Show in the file manager) and the copy-path actions (Copy Relative Path, Copy Full Path), in the row menu, the folder menu, and the sidebar's menus.
- **D4 (owner, 2026-11-30): hover on the folder table's rows.** The row under the pointer gets a subtle background (a theme token `hover_bg`, between the panel background and `selection_bg`; bundled themes derive it, user themes may set it); the selected row keeps its own colour; the `..` row and blank space hover too; the header row shows hover on sortable column names (underline). Hover never moves the selection or the focus, and clears when the pointer leaves the table or a key is pressed.
- **D5 (coordinator recommendation, 2026-11-30, answering the owner's question): the sidebar gets the same hover**, for one consistent rule across both lists; same token, same clearing rules. Rejected: table only (two lists that behave differently under the same pointer).
- **D6:** with `mouse: false` there is no hover. Motion events repaint only the two rows that changed (old and new hover), so moving the pointer costs no listing work.
- **D8 (owner, 2026-11-30): the sidebar toggle moves to the status bar on the desktop tier.** At the widest layout tier (the one with the sidebar beside the reader, `src/layout.rs`), the `«` mark on the sidebar's top border goes, and the status bar's first cell (before the mode badge) holds a sidebar icon: the Nerd Font "layout sidebar left" glyph while the sidebar shows and its "off" variant while it is hidden (verify the code points against the Nerd Fonts cheat sheet for the codicons set before use); under `icons: "plain"` it is `◧` and `□`. A click toggles the sidebar as `Ctrl+/` does; the footer's text shifts right by the icon and one space; the narrower tiers keep today's chevrons. The footer tests at 80 and 140 columns and the click target follow.
- **D7:** new items end their doc comment with `Since v0.19.1.` The release is a patch by the owner's choice (`ship` skill override `patch`), although D4–D5 add behaviour.

### Execution rules

- Branch `fix/folder-table-polish` from `main` after 0.19.0 is released; its own worktree. One commit per phase; `just verify` before each; the Linux type-check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`, no `error[E…]`) before pushing.
- Live runs in a new Rex tab with `-b <block>` on every `rex send`/`send-key`/`capture`; capitals as `shift+<key>`; scratch folders and `XDG_CONFIG_HOME` under /tmp. Mouse motion is sent as SGR bytes with `write` (as plan-00031 did).
- After the release, re-shoot `assets/screenshots/folder-table.png` with the same scene so the README matches.

### Phases

#### Phase 1 — Rule, details, menu separator

D1–D3 in `src/ui/folder.rs` and `src/ui/menu.rs`; D8 in `src/ui/footer.rs`, the sidebar border mark, and `src/app/mouse.rs`.

Validation: tests: the rule's span equals the panel's inner width at 40, 80, and 140 columns; the details block at 140 (two lines, nothing cut), 80, 60, and 40 (fields dropped in order, never mid-field), the blank line above it, byte grouping; the separator sits between Show in the file manager and Copy Relative Path in each menu; at the desktop tier the border mark is gone, the footer's first cell shows the icon for each state, a click on it toggles the sidebar, and the narrower tiers are unchanged. Live run at 60, 80, and 140 columns.

Commit: `fix(folder): the header rule spans the panel, the details fit narrow widths, the menu groups copy paths, and the sidebar toggle sits in the status bar`

#### Phase 2 — Hover

D4–D6 in `src/app/mouse.rs`, `src/ui/folder.rs`, `src/ui/tree.rs`, and the theme (`hover_bg`).

Validation: tests: motion over a row sets the hover and repaints two rows; leaving the list, a key, or `mouse: false` clears it; the selection and focus never change on motion; header hover on sortable columns only; every bundled theme has `hover_bg` between background and selection in lightness; a user theme without it loads. Live run moving the pointer over both lists.

Commit: `feat(folder): hover on the folder table's and the sidebar's rows`

#### Phase 3 — Docs sync, agent docs sync, ledger close, handover

`docs/usage.md` (hover, the details), `docs/configuration.md` (`hover_bg` in themes), `DESIGN.md` (the token, the table and menu components), `CHANGELOG.md`; `architecture.md` records D1–D6; `index.md`; handover.

Commit: `docs: folder table polish and hover`

#### Phase 4 — Final validation and the 0.19.1 release

`just verify`; live runs; the release as a patch (0.19.0 → 0.19.1); re-shoot `folder-table.png`.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Rule and details | spans, widths 40–140, drop order, grouping | 60/80/140 |
| Menu | separator in each menu | right-click and Space |
| Sidebar toggle | icon per state, click, tiers | click at 80 and 140 |
| Hover | motion, clearing, no selection change, theme token | pointer over both lists |
| E2E | n/a: no E2E harness | — |

### Out of scope

Hover in the reader's text, the changes screen, or the finder; tooltips; dragging rows.
