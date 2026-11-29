---
status: done
created: 2026-11-29T17:35:28+07:00
updated: 2026-11-29T19:57:38+07:00
phases:
    - id: 1
      title: Retire the parity rules
      status: done
      note: "Commit 3975748 (docs: fmc is its own reference; Scouter stays as attribution). Agent docs, skills, DESIGN.md, PRODUCT.md: no Scouter outside the attribution; parity-audit removed; D1 record added."
    - id: 2
      title: Comments, tests, and human docs speak for fmc
      status: done
      note: "Commit f1277d7 (refactor: comments and tests state their own reasons). Comments rewritten in 88 files (about 440 lines, reasons in fmc's words), 18 tests renamed (test names; the palette labels in theme_tests.rs), docs/parity.md is docs/origins.md, the Scouter comparison section of development.md is removed (its command cloned the origin), shape.md updated. Deviation: the comparison section went although the plan named only its links. Suite unchanged: 996 passed, 1 skipped."
    - id: 3
      title: Remembered state per folder, locked and written key by key
      status: done
      note: "Commit f23fb98 (feat(state): remember the UI state per folder). Coordinator decision (option 1, 2026-11-29): a Settings-page change of find_mode is remembered per folder like a Ctrl+F flip. Resolutions: the root key is the canonical path (`services::state::root_key`, lossy for a non-UTF-8 path); a root's entry created at its first save takes the six keys from the snapshot and find_mode only when it changed; `services::lock_folder` creates the meta folder, so a settings save can create it too; `save_private` writes 0600 and is the only writer of state.json. Live run: two roots in one file, mode 0600. Suite: 1011 passed, 1 skipped (was 996)."
    - id: 4
      title: New settings keys
      status: done
      note: "Commit a6615e1 (feat(settings): hidden names, diff context, tab width, images, icons, mouse, text cap, poll interval). Nine keys in the file and the schema; seven on the page (a Reading group added). Each number row is typed within its range. Live run in a new tab: icons plain, tab_width 2, diff_context 0, images off, each applied at once; settings.json holds them, the schema lists 21 properties. Deviations and open questions: the page at 80x24 clips the Appearance rows (see the phase's report); a source-to-rendered switch leaves image boxes at `reading the image…` (pre-existing, outside the plan). Suite: 1028 passed, 1 skipped (nextest; was 1011)."
    - id: 5
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Commit: this commit (docs: rules, settings, and per-folder state). architecture.md: the records for per-folder state, the one lock, the 50-folder cap and 0600, no migration, and the nine keys; the plan-00020 state record marked superseded in part; rules.md Writes; configuration.md, usage.md, keymaps.md checked; CHANGELOG Unreleased; this plan archived; handover-00022. No code changed: suite 1028 passed, 1 skipped."
    - id: 6
      title: Final validation and the 0.14.0 release
      status: done
      note: "Follow-ups on the branch, each its own commit: b8074bb (the Settings page scrolls to the selection at 80x24), 2272d92 (pictures load after switching to the rendered view), 04d98a1 (the startup-focus comment is corrected). Validation done: just verify 1028 passed, 1 skipped; cargo test 8 of 8 green after the lock-release wait; two instances on two folders keep their own roots in one state.json, mode 0600 (live, final tree). Pull request opened; no merge and no release (the coordinator held both for the owner). Released as 0.14.0: PR #55 merged as `be35dbb` (its head `ca8b155` fixes a Linux-only test call), release PR #56 merged as `0da15d4`, tag `v0.14.0` on `0da15d4`, release workflow passed (AUR skipped: `AUR_SSH_KEY` is not set). The arm64 macOS archive checks with `shasum` and `--version`. Homebrew tap commit `f64833d`. Nix flake in PR #57, its sums match the release's `.sha256` files."
---

## Make fmc its own reference, complete the settings, and remember state per folder — release 0.14.0

### Objective

fmc has moved well past Scouter, yet its rules still demand parity and 463 lines of Rust cite Scouter. The owner retired the parity rule on 2026-11-29. After this plan, the rules, comments, tests, and human docs speak for fmc, with Scouter kept as attribution and inspiration; `settings.json` exposes the behaviours worth configuring; and the remembered UI state is kept per folder, so several fmc instances in different projects stop overwriting each other.

### Current state (verified 2026-11-29)

- **Parity rules** — `AGENTS.md:3,18-21,27,48,70`; `.agents/docs/rules.md:7-17,55,57`; `architecture.md:28` (every record names the v0.3.4 baseline; 57 "Approved deviation" records); `DESIGN.md:3,90,236,243`; `PRODUCT.md:34,53,64`; `.claude/agents/executor.md:10`, `painter.md:10`, `scout.md:3`; `.agents/skills/ship/references/commits.md:47` (the `Scouter-Base` trailer), `pr-body.md:52`; `.agents/skills/parity-audit/` (16 lines).
- **Scouter in the code** — 463 lines in 88 of 201 `.rs` files: 441 comment lines (110 cite a Scouter path, 46 a Scouter function, 307 say "as Scouter does"), 18 test names (`src/reader/binary.rs:19` `sizes_read_like_scouter`, `src/ui/footer_tests.rs:105`, …), labels `src/theme/theme_tests.rs:76`, `src/ui/footer_tests.rs:246`. `src/ui/binary_tests.rs:15` asserts a notice never says "scouter" (keep). Heaviest: `src/app/changes.rs` 44, `src/app/mod.rs` 33, `src/app/find.rs` 23.
- **Human docs** — `docs/parity.md` (54 lines, the "Differences from Scouter" page; `src/ui/markdown_blocks_tests.rs:150-155` reads it by path), `docs/development.md:84-96`, `docs/index.md:10`, `docs/configuration.md:119`, `README.md:17,89,100`, `PRODUCT.md:19`.
- **Settings** — `src/settings.rs`: eleven keys (`:31-36` defaults, `:83-116` `parse`, `:119-131` `KEYS`, `:186-260` schema, `:393-549` `Row`), the page in `src/app/settings.rs:94-139`, the save in `src/services/settings.rs:68-83` (read-merge-write, no lock).
- **State** — `src/state.rs:12-21` seven fields; `src/app/remember.rs:36-46` snapshots every field, `:65-83` saves a second after the last change, `:97-100` flushes on quit; `src/services/state.rs:11-38` reads once at start and writes through `services/mod.rs:74-90` `save_atomic`. Two instances lose each other's changes silently (each writes all seven values from its own start copy). `remember.rs:44,59`: once state is saved, `find_mode` in `settings.json` is ignored. `docs/configuration.md:132` and `docs/keymaps.md:53` say a `Ctrl+F` flip is not saved; the code saves it (`remember_tests.rs:200-210`).
- **Hard-coded candidates** — diff context 3/12 (`src/diff/nav.rs:8-9,15`); hidden names (`src/explorer/sort.rs:11`); tab width 4 (`src/reader/document.rs:53`); pictures always on (`src/app/picture.rs`); Nerd Font icons always (`src/ui/tree.rs:139-165`); mouse always on (`src/app/mod.rs:359-366`); 1 MiB reader cap (`src/reader/document.rs:7`, `services/fs.rs:100`, `services/git.rs:414`, footer `app/reader.rs:365-367`); poll 2 s (`src/app/poll.rs:15-16`).
- **Locking** — `std::fs::File::lock`/`try_lock`/`unlock` are stable since Rust 1.89; the toolchain is 1.100. A two-process scratch test on macOS showed an exclusive lock on the `meta` directory's descriptor blocks a second process.

### Decisions

- **D1 (owner, 2026-11-29): the parity rule is retired.** fmc is its own reference. Behaviour changes need no deviation record; a decision record in `architecture.md` keeps the why as for any other decision. Scouter stays named as the origin and an inspiration: `README.md` (intro and Acknowledgements), `PRODUCT.md:19`, and a short history section on the renamed `docs/parity.md`. Rejected: keep the rule and tidy comments only (the folder view, Markdown, and update plans each break parity).
- **D2: history is not rewritten.** `.agents/docs/archive/`, `.agents/docs/research/` (including `scouter-inventory.md`), released `CHANGELOG.md` sections, the 57 existing records' text, and commits stay as they are. `architecture.md:28` drops the baseline requirement for new records.
- **D3: `docs/parity.md` becomes `docs/origins.md`, "Where fmc comes from".** A short history (ported from Scouter v0.3.4, what fmc added since) and no per-item difference list; the list's facts already live in `usage.md`, `configuration.md`, and `CHANGELOG.md`. The test at `markdown_blocks_tests.rs:150-155` follows the new path. Rejected: delete it (loses the attribution page); keep the list (it rots with every change now that differences are not tracked).
- **D4: the `parity-audit` skill is removed** (`.agents/skills/parity-audit/`) with its `AGENTS.md` line. The theme id `default` keeps its name (it is persisted in users' `settings.json`); its label in tests stops saying Scouter.
- **D5: comments keep their reason in fmc's words.** A Scouter path or function citation goes; "as Scouter does" becomes the reason itself (for example Node's wording for an error, or the reason a value was chosen). A comment whose only content was the citation is removed. Tests named after Scouter are renamed for what they check (`sizes_read_like_scouter` → `sizes_round_half_up`). This is a line-by-line pass, not a regex.
- **D6: state is kept per folder (owner request, 2026-11-29: "state must be path-aware").** `meta/state.json` holds `{ "roots": { "<canonical root>": { "used": <unix secs>, <the seven keys> } } }`. Every remembered key is per root. A root seen for the first time starts from the most recently used root's values, so a new project feels like the last one. Rejected: dotfiles only per root (the owner asked for path-aware state as a whole); one file per root (more files, deletes, a hash scheme).
- **D7: writes are locked and key by key.** A save takes an exclusive `File::lock` on the `meta` directory (no new file, no new crate), re-reads `state.json`, changes only the keys this instance changed since its last save under its own root, sets `used`, writes atomically, and unlocks. This fixes the lost update and lets a hand edit of `find_mode` in `settings.json` win until the user flips it with `Ctrl+F`. A change of `find_mode` on the Settings page is remembered for that folder the same way as a `Ctrl+F` flip (coordinator decision within the owner's go-ahead, 2026-11-29), so a later hand edit of `settings.json` applies only to folders where the user never changed it. `services/settings.rs` `update` takes the same lock. If the directory lock fails (an unsupported filesystem), the save goes ahead unlocked, as today.
- **D8: at most 50 roots,** the least recently used dropped on save. A root whose folder is missing is kept (an unmounted drive keeps its state). New writes of `state.json` use mode 0600: it lists folder paths.
- **D9: no migration shim.** The old flat file has no `roots` key; fmc reads it as empty and starts from defaults once (early-stage rule: no backward compatibility).
- **D10: new settings keys (owner, 2026-11-29: "complete the settings").** In the file and the schema; those marked "page" also get a Settings page row:
  - `hidden_names` (list of names, `[]`): names hidden like `.git`, added to the built-in list.
  - `diff_context` (whole number 0–50, `3`) and `diff_context_wide` (0–200, `12`), page.
  - `tab_width` (1–8, `4`), page.
  - `images` (bool, `true`): pictures in the Markdown view; off shows the image box. Page.
  - `icons` (`"nerd"` or `"plain"`, `"nerd"`): `plain` draws `▸`/`▾` and no file glyphs, for terminals without a Nerd Font. Page.
  - `mouse` (bool, `true`): mouse tracking; read at start only (the help text says so).
  - `max_text_size` (whole MiB 1–64, `1`): the reader's text cap; the footer's "first 1 MiB" follows it.
  - `poll_seconds` (1–60, `2`): the browse poll interval and its back-off base (replaced by events in plan-00028, then the fallback interval).
  Not exposed: the Trash confirmation (the one guard before a delete), permanent delete, the protective caps in `services/git.rs:26-28`, `diff/change.rs:69`, `services/launch.rs:15`, `services/mod.rs:46`; the keymap stays in `keymap.json`. Seeds of remembered state (`wrap`, `dotfiles`, `sidebar_width`, the changes view) are not settings: D6 seeds a new root from the last one.
- **D11 (owner, 2026-11-29): new items carry `Since v0.14.0.`** at the end of their doc comment.

### Execution rules

- Branch `feat/own-rules-settings-state` from `main`; one commit per phase with the message given; `just verify` before each commit.
- No new dependency. No write beyond `settings.json`, `meta/config.schema.json`, and `meta/state.json` (the same three files).
- Phase 2 touches many files but no behaviour: the suite must pass unchanged except for renamed tests.

### Phases

#### Phase 1 — Retire the parity rules

Edit `AGENTS.md` (remove "Scouter is the reference" and "Verify Scouter before porting", the parity sentence in "Ambiguous decisions", the `DESIGN.md` parity sentence, the `parity-audit` skill line; retitle "Parity and read-only" to "Read-only and writes"); `rules.md:7-17` (replace the parity section with one line: fmc's own behaviour is the reference; Scouter is the origin, credited in README), rows `:55,57`; `architecture.md:28`; `.claude/agents/executor.md`, `painter.md`, `scout.md`; `.agents/skills/ship/references/commits.md:47`, `pr-body.md:52`; delete `.agents/skills/parity-audit/`; `DESIGN.md:3,90,236,243`; `PRODUCT.md:34,53,64` (replace the "Parity first" principle).

Validation: `grep -rni scouter AGENTS.md .agents/docs/rules.md .claude .agents/skills DESIGN.md PRODUCT.md` returns only the attribution in `PRODUCT.md:19`; every path `AGENTS.md` names resolves.

Commit: `docs: fmc is its own reference; Scouter stays as attribution`

#### Phase 2 — Comments, tests, and human docs speak for fmc

Line-by-line pass over the 88 `.rs` files (D5); rename the 18 tests; `git mv docs/parity.md docs/origins.md` and rewrite it (D3); update links in `README.md:89`, `docs/index.md:10`, `docs/development.md:84-96`, `docs/configuration.md:119`; the test path in `markdown_blocks_tests.rs`. Also `scripts/demo-repo.sh:1`.

Validation: `/usr/bin/grep -rni scouter src scripts | grep -v binary_tests.rs:15` is empty; `/usr/bin/grep -rni scouter docs README.md` shows only `docs/origins.md` and README's intro and Acknowledgements; `just verify` green with the same test count.

Commit: `refactor: comments and tests state their own reasons`

#### Phase 3 — Remembered state per folder, locked and written key by key

`src/state.rs`: a `Roots` map, `used`, LRU cap, the seed rule, the dirty-key merge (pure, tested). `src/services/state.rs`: lock, re-read, merge, write 0600, unlock; the same lock helper in `services/mod.rs` for `services/settings.rs`. `src/app/remember.rs`: track changed keys since the last save; the root is the canonical browsed root. Drop the "state wins over `find_mode`" rule (D7).

Validation: unit tests for the merge (two writers change different keys, both survive), the seed, the cap, a missing folder kept, the old flat file read as empty; a test spawning two threads with separate file handles proves the lock serialises; a live run with two fmc instances in two Rex tabs on two folders: toggle wrap in one, dotfiles in the other, quit both, `meta/state.json` holds both roots with their own values; `ls -l` shows `-rw-------`.

Commit: `feat(state): remember the UI state per folder`

#### Phase 4 — New settings keys

Add the D10 keys following the pattern in `settings.rs` (default constant, struct, `parse`, `KEYS`, schema property or `Row`, `apply`, `Model` wiring), and wire each behaviour: `explorer/sort.rs` + `services/fs.rs` (hidden names), `diff/nav.rs` + `app/changes.rs` (context), `reader/document.rs` (tab width), `app/picture.rs` (images), `ui/tree.rs` (plain icons), `app/mod.rs` (mouse), the 1 MiB sites (max size), `app/poll.rs` (poll).

Validation: the existing settings tests (`every_key_is_read`, schema per key, default equals constant, every row names its key) cover the new keys; one behaviour test per key; a live run toggles `icons`, `tab_width`, `diff_context`, and `images` from the Settings page.

Commit: `feat(settings): hidden names, diff context, tab width, images, icons, mouse, text cap, poll interval`

#### Phase 5 — Docs sync, agent docs sync, ledger close, handover

`docs/configuration.md` (keys table, remembered state per folder, the `Ctrl+F` fix), `docs/keymaps.md:53`, `docs/usage.md`, `CHANGELOG.md` `[Unreleased]`; `architecture.md` records for D1, D6–D10 (superseding the plan-00020 state record at `:901-925`); `rules.md` "Writes" (state is re-read under a lock, 0600); `index.md`; this plan to `archive/`; a handover.

Commit: `docs: rules, settings, and per-folder state`

#### Phase 6 — Final validation and the 0.14.0 release

`just verify`; a live run of the Settings page and two instances; then the ship skill: merge, release 0.14.0 (minor), Homebrew tap, Nix flake.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Rules | paths resolve, grep counts | n/a |
| Comments | suite unchanged | n/a |
| State | merge, seed, cap, lock, old file | two instances, mode 0600 |
| Settings | schema, parse, rows, one per key | Settings page toggles |
| E2E | n/a: no E2E harness | — |

### Out of scope

Rewriting archived ledger files or released changelog sections; renaming the `default` theme; a Settings page editor for list keys (`hidden_names`, `folder_columns`); keymap changes.
