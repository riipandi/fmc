---
status: done
created: 2026-11-30T04:40:00+07:00
plan: plan-00032-folder-table-polish
wave: closed with the 0.19.1 release (tag v0.19.1); the PR, the release, the tap, and the Nix flake are done (see the plan's phase 4 note)
---

# Handover: folder table polish, hover, and the status bar's sidebar icon

## What this session did

Ran plan-00032 on `fix/folder-table-polish` (its own worktree, from `origin/main` at `c752394`). The owner's go-ahead covered each phase's commit, and the owner added two things in the thread: the yazi credit in the README, and a re-shoot of all seven README screenshots instead of the folder table alone.

Commits on the branch so far:

- `94d5d27` phase 1: the rule runs the panel's inner width, the details take two lines below a blank line, the copy-path items sit under their own rule in every menu, and the sidebar's `«`/`»` marks at 80 columns and wider are replaced by the status bar's icon (`layout-sidebar-left`, U+EBF3, and its off variant, U+EC02).
- `d00cc7d` phase 2: hover. A pointer shades the row under it in the folder table and in the sidebar (`hover_bg`), underlines a sortable header name, and shades the blank space below the rows; a motion selects and focuses nothing; a leave or a key clears it. The palette's unused `hover` role is replaced by `hover_bg` (derived as `bg` mixed 30% toward `sel`, optional role `hover_bg` in a theme file).
- Phase 3 (this commit): the docs of both phases (`DESIGN.md`, `docs/usage.md`, `docs/configuration.md`, `docs/keymaps.md`, `CHANGELOG.md` under `[Unreleased]`), `architecture.md` records for D1 to D8 and one known gap, the agent docs (`rust.md` contracts, `shape.md`, `index.md`), and this handover.

Tests: `just verify` green at 1327 passed, 2 skipped (the baseline was 1301). The Linux type-check (`cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17`) reached the link step and failed only there, on the missing Linux OpenTUI library, with no `error[E…]`.

## Live checks (Rex, new tabs, closed after)

- 80 columns, dark: the rule to the panel's edge, the blank line, the details (`Deathly Hallows.txt · 1 003 563 bytes · 0644`, then the times), the menu's groups, the icon in the first cell of the status bar, a click on it toggles the sidebar, the hover shade on a row, the blank row and the separator, the header underline on `size`, the shade clearing on a leave and on a key.
- 140 columns, dark: the details with both times, the header underline on `modified` but not on `permissions`, a row shade across the wide table.
- 60 columns: the rule and the details fit.
- 40 columns: the compact menu sheet with its rules. The folder table is not reachable below 60 columns (see the known gap in `architecture.md`), so the table was not seen at 40.
- Light, 80 columns: the rule and the details use `border` and `dim`; the icon click works both ways; the shade is `#edf1fb`.
- `mouse: false`: the emulator's tracking modes 1000, 1002, and 1003 stay unset, so no motion arrives. The injected SGR bytes do show a shade, because fmc parses them whatever the mode is; that is not the real path.

## What is left

- Done after phase 3: the seven README screenshots re-shot in `22c6b1f` (`docs(readme): screenshots follow the folder polish and the status bar`), with the 0.19.0 scenes: the hero is `src/main.rs` in a clean clone of `main`, the search and changes shots use the owner's 0.19.0 scratch repo, the table and bulk rename use the Harry Potter library, the Settings shot uses `tokyo-night`. The frame is `/tmp/fmc-readme-0-19/render/frame.py` (headless Chrome, 1728 px canvas) and the PNGs are quantised to 256 colours (about 80 to 130 KB each). The README credit for yazi is `8430a8e`, and `origin/main` (`8af7e6c`, the AGENTS.md routing change) is merged in `8694166`.
- Differences from 0.19.0, for the owner to judge: the hero's path is under `/tmp/fmc-readme-1-19/fmc` rather than the owner's `~/Developer/...`; the search reads 117 matches (0.19.0: 118); the Markdown and folder shots have a 30-column sidebar at 120 columns (0.19.0's were narrower).
- The PR `fix: folder table polish, hover, and the sidebar toggle in the status bar`: pushing and opening it are the last steps of this run. Not merged, not released.
- The 0.19.1 release (`ship` skill, patch) waits for the owner.
- The known gap: the compact tier has no page for a folder table (`app/pages.rs` `sync` counts documents only). Fixing it changes the page stack, so it needs the owner's decision.

## Traps

- The Rex tab's size is owned by the owner's Rex client once the owner's window shows it: `rex block call resize` is queued, and `session.own_block` does not move it. A new tab that is not shown in the owner's window (`owner: null`) takes a resize at once. `stty cols N rows M` before `exec` sets the pty but Rex resizes the block to 80x24 when it is not shown; check `rex block call -b B size` before a capture.
- Rex's text capture drops Nerd Font glyphs (the folder icons and the sidebar icon read as blanks). Use `rex capture --format=html` and count `&#NNNN;` entities (decimal) for the code points.
- The sandbox refuses a Bash command that combines a worktree path, a heredoc, and a redirect, or a `cd` with a pipe; the Write and Edit tools are not refused. Scratch scripts in `/tmp/fmc-scripts/` run with `python3 <path>`.
- `cargo test --bin fmc` does not run the theme tests: `src/theme/` belongs to the library target, so `cargo test --lib` is the filter for them.
- Live runs before `XDG_CONFIG_HOME` was set wrote the owner's `~/.config/fmc/meta/state.json`, which now holds a `/private/tmp/fmc-polish/library` root (its visits and folder sort). It is the owner's file: delete that key when convenient.
- The table's rule reaches the panel edge only while the table does not scroll: a thumb takes the bar's column and the grid clips the rule before it.

## Owner decisions taken in this run (recorded in `architecture.md`)

- The rule runs one cell past the table's width (the bar's column), which is the panel's inner edge.
- Byte grouping is a thin space (U+2009), one cell wide.
- The sidebar's border mark is removed, not hidden, at 80 columns and wider.
- The hover shade is a whole-frame paint on a change of row (the menu's own pattern), not a two-row repaint.
- Five bundled themes fall below 7:1 text on `hover_bg` and are listed as shortfalls.

Suggested next: the push and the PR (done in this run, see the plan's phase 4 note); then the owner's review of the colours and the screenshots on a real terminal, and the 0.19.1 release.
