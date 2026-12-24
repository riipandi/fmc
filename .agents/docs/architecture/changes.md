# Architecture: Changes

updated: 2026-12-25T00:58:40+07:00

Git, the changes screen, and change signs. The record format and the list of every record: `../architecture.md`.

## Git is read by running `git` as a subprocess, with polling for changes

Context: Scouter runs `git` through `Bun.spawn` (`scouter:src/diff/git.ts:54`) with `--no-ext-diff --no-textconv -M` against a private index copy, and polls every 2 s with back-off (`research/scouter-inventory.md` §11).

Decision: `std::process::Command` with Scouter's arguments and environment, and the same polling. fmc also passes `--no-optional-locks`, so polling never takes the user's index lock. That flag changes no output and nothing on screen, so it is not a parity deviation; if it ever becomes observable, it needs a deviation record.

Consequences:

- (positive) Identical semantics to Scouter, no C dependency, no `git2`/`gix` build cost.
- (negative) Requires `git` on the host, as Scouter does.

Alternatives considered:

- `git2` or `gix` — rejected: different semantics from the `git` CLI that Scouter's output depends on, and a heavy build.
- `notify`-based watching — rejected when this record was written: Scouter polls, and `notify` 9 raises the MSRV to 1.91. Superseded by "Decision: file events replace the browse poll" (owner, 2026-11-29); the MSRV is 1.91 and the pinned toolchain meets it.

## Approved deviation: the diff chrome shows settled values after a layout change

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: after `c` folds or unfolds a file in the stacked diff, Scouter updates the footer (hunk index, percentage) and the scrollbar thumb before the layout settles, so they keep the pre-fold values until the next scroll (`scouter:src/app/diff-screen.ts:268-275`, `src/app/diff-blocks.ts:242-252`). Live at 80x24 on the demo repo: Scouter `2/8 · 37%`, fmc `3/8 · 41%`; after one scroll both show `3/8 · 41%`.

Decision: fmc updates the footer and the thumb from the settled layout right after the fold. Approved by the owner on 2026-11-26. Widened by the owner the same day: whenever Scouter's chrome (footer counts, percentage, thumb) lags a layout change on the changes screen until the next scroll, fmc shows the settled values instead, without a new question. First case after folds: `r` reload, where Scouter shows `9/9 hunks · Top` and fmc `1/9 hunks · Top` with identical bodies.

Consequences:

- (positive) The footer and thumb always describe what is on screen.
- (negative) A capture taken right after `c` differs from Scouter's until the next scroll.

Alternatives considered:

- Reproduce the lag — rejected by the owner: it is an ordering accident, not a designed behaviour.

## Approved deviation: `a` and `x` keep the selected file at the top

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: after `a` (one file or all files) or `x` (context size), Scouter's `jumpAfterLayout` intends to put the selected file at the top, but the scroll lands on the file's pre-change row (live: `a` lands at Top with `8/8`; `x` with lumos selected lands at README's end, 14%).

Decision: fmc puts the selected file's header at the top of the body after `a` or `x`, as `jumpAfterLayout` intends. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The file you were reading stays in view after a layout change.
- (negative) The scroll position after `a` or `x` differs from Scouter's.

Alternatives considered:

- Reproduce Scouter's landing row — rejected by the owner.

## Approved deviation: the changes screen opens in one-file mode

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's changes screen starts with every changed file stacked in one body (`scouter:src/diff/diff-screen.ts:82`, `scope: DiffScope = "all"`); `a` toggles to one file.

Decision: fmc opens the changes screen showing only the selected file's diff; `a` toggles to all files and back, as in Scouter. Approved by the owner on 2026-11-26, after the parity evaluation.

Consequences:

- (positive) The diff body shows one file at a time by default, which is easier to read in a large change set.
- (negative) The first frame of the changes screen differs from Scouter's; Scouter users press `a` once more.

Alternatives considered:

- Keep Scouter's all-files default — rejected by the owner.

## Approved deviation: a diff header folds on release, not on press

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter folds a diff file on a press on its header (`scouter:src/diff/diff-blocks.ts:468`). On a phone a swipe that starts on a header folds it.

Decision: a header folds when the button is released over the same header without the pointer having moved; a drag or swipe that starts on a header does not fold. Applies at every width. Approved by the owner on 2026-11-27 (audit-00002 P7).

Consequences:

- (positive) Scrolling by touch no longer folds files by accident.
- (negative) A click folds on release instead of on press, a small timing difference from Scouter.

## Approved deviation: a diff fits the pane when its lines do

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's unified diff is wider than the pane by its gutter, whatever its lines are. The line numbers and the sign sit in a row with the code view, which takes `width: "100%"` (`@opentui/core` 0.9.9, `index.node.js:6290` the row, `:7267` the code view, `:7451` the unified side). The stack is as wide as its widest visible block (`scouter:src/diff/diff-blocks.ts:148-165`, `:400` the block's `minWidth: "100%"`, `:464-470` the header, `:544` the unwrapped content width `auto`). Checked live on 2026-11-28 at 220x50 and 80x24, Scouter 434d000 with `@opentui/core` 0.9.9, on a diff of 125-column lines: at pan 0 the header reads `−8` at the edge with no stat bar; after `l` the bar shows and the gutter is out of view. A diff of short lines still pans by the gutter.

Decision: the stacked body is as wide as the pane, or as wide as the widest line of its unfolded diffs when that line is wider. A line's need is the line-number digits, the gutter's four cells (the sign column included), and the line's text after its sign, in display columns; a tab counts as four. A folded diff and a notice do not widen the stack, and a wrapped body is pane-wide. The split view takes the same width as the unified view. A pan reveals only what the widest line overflows. Approved by the owner on 2026-11-28.

Consequences:

- (positive) A diff whose lines fit has no sideways overflow: its header's counts and stat bar sit at the pane's edge at pan 0, and `h` and `l` do nothing.
- (negative) While a line overflows the pane, the header is as wide as the stack, so its counts and stat bar sit past the pane edge until a pan reveals them, as in Scouter. In split view a long line gives each side half of the wider stack.
- (negative) A tab counts as four columns, not as the native tab stop.

## Approved deviation: the reader shows git change signs in a strip left of the line numbers

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's code view draws line numbers only. Its gutter is one `LineNumberRenderable` with no signs, and the file makes no git call (`scouter:src/reader/code-view.ts:121-131`; the plan cited 99-108, which holds the fields). Scouter shows a change only on the changes screen (`src/diff/`), so the open file's changes are not visible in place.

Decision: the owner approved (2026-11-27, plan-00008, O1 to O3) a one-column strip left of the line numbers in the text view. A `▎` in `added` (green) marks an added line, a `▎` in `modified` (yellow) a changed line, a `▁` in `removed` (red) the line above a deletion, and a `▔` on line 1 a deletion above it. The base is the changes screen's (HEAD, staged and unstaged together), so the strip and `d` agree. `git_gutter` (bool, default `true`) in `settings.json` turns it off. Inside a repository the strip shows for every text file, with or without changes. Outside a repository, or with the setting off, the reader is as Scouter draws it.

Agent decisions within that approval (`plan-00008`, D1 to D7):

- D1: the strip is reserved by a blank sign on line 1 (`ui/reader.rs` `draw_signs`), so the numbers do not move as signs come and go. "Inside a repository" is the tree's marks (`app/tree.rs`, `m.in_repo`).
- D2: the classes come from a `-U0` patch (`src/diff/signs.rs`). The first new lines of a hunk are modified, as many as the old side had, and the rest are added; a hunk with no new lines marks the line above, or line 1 with `▔`; an untracked file is all added. A renamed file diffs from its old path, found by the listing's rename detection, so a pure rename has no signs, as `d` shows it (`services/git.rs` `file_signs`).
- D3: the text view only. The finder's preview and rendered Markdown, images, binaries, and the changes screen draw no signs. Auto-preview's reader does.
- D4 (refined): the sign job runs when a text is shown and on each browse tick (2 s to 30 s), not only when the file reloads or the change stamp moves. A commit that keeps some of the file's edits leaves its mark at `M`, so the marks cannot show that the signs moved (checked live: after a partial commit only the uncommitted line kept its sign). The job is a `-U0` diff of one file plus an untracked check: about 45 ms on fmc's repository, against about 60 ms for the marks job the same tick runs, and it runs on a worker. An answer is applied only to the showing it was asked for: `Shown::Text.serial` counts showings, and a reload keeps its showing, so the next tick brings the reloaded file's signs (`app/gutter.rs` `apply`). The plan keyed the answer by a reload generation; the showing serial covers the same case with one counter.
- D5: a git failure, or a file outside a repository, clears the signs with no notice.
- D6 (accepted): `LineSign::before` adds one column to the gutter's width (`opentui-0.9.9/src/widget/line_numbers.rs:95-106`). Live at 70 columns, the first digit of line 1 moved from column 3 to column 4 inside a repository.
- D7: every tier shows the strip. Live: 49 columns (compact), 70 (medium), and 100 (wide).

Consequences:

- (positive) A change shows where it is read, and against the base the changes screen uses.
- (negative) A text file in a repository is one column narrower in its text, so a capture taken there differs from Scouter's by one column. Outside a repository and with the setting off, the captures are byte-identical to v0.3.4 for the 80 by 24 case checked live.
- (negative) Each open text costs one more git job per browse tick, about 45 ms on a worker.

Alternatives considered:

- Signs from the changes listing, with each file's patch read once per listing — rejected: an unchanged file has no entry, and the listing stops at 1000 changes.
- Refresh only on a reload or a change in the marks — rejected by D4: a partial commit moves the signs and leaves the marks as they were.
- A strip only while the file has changes — rejected by D1: the numbers would move as the file is edited.

## Approved deviation: a change-row click keeps the focus on the list

Context: in Scouter, a click on a change row selects it and focuses the diff body (`ChangeList` `onMouseDown` → `openSelected`, Scouter v0.3.4 `434d000f`). The owner asked, on 2026-11-27, for the changes list to behave like the file tree's sidebar: a click there selects and previews but leaves the focus on the list ("Auto-preview in the sidebar").

Decision: in the medium and wide tiers, a click on a change row selects it and shows its file in the body (the one-file body reads it, and the stacked body jumps to it), and the focus stays on the list. Enter, `l`, and `→` still focus the body. In compact the list and the body are separate pages, so a tap opens the body, as Enter does and as a tap on a file in the tree does (`src/app/changes.rs` `click_row`).

Consequences:

- (positive) Clicking through the list keeps `j`/`k` on the list, and the two sidebars act the same.
- (negative) Reaching the body takes Enter, Tab, or a click in the body.

Alternatives considered:

- Keep Scouter's focus move — rejected by the owner.
