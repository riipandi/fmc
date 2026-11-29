---
status: done
created: 2026-11-29T17:35:28+07:00
updated: 2026-11-29T23:30:20+07:00
phases:
    - id: 1
      title: The folder listing model and its worker
      status: done
      note: Done. The app/mod.rs split is commit 92157fc (app/model.rs, app/views.rs, app/wiring.rs; mod.rs keeps run and paint). explorer/folder.rs holds the row, the column names, the cell text, the permission string, the local time, the items cap, and the fitting. services/users.rs holds the cached owner and group names and the local offset from libc. services/fs.rs folder_rows lists one folder with one lstat per entry. The row type and the columns leave git out until the marks come in phase 2. A release run of the 10 000-entry listing with formatting measured 46.7 ms.
    - id: 2
      title: The folder view in the reader, and folder_columns
      status: done
      note: Done. Phase 1 is cd76180 and the split is 92157fc. The folder view is reader::Shown::Folder (app/folder.rs), with the table in ui/folder.rs; the listing and counts run on workers with a generation guard, and the counts are cached in services/fs.rs by path, modification time, and dotfiles. folder_columns is read at start (settings.json is read once), so a hand edit applies at the next start. The kind column and link size are provisional, as phase 1 left them. Tests: 8 TestApp tests in app/folder_tests.rs, unit tests for the layout in ui/folder_tests.rs, the settings and worker tests. Live run on the fmc repo at 80 and 140 columns in a new tab, closed afterwards.
    - id: 3
      title: File events replace the browse poll
      status: done
      note: Done. Earlier commits are 92157fc (the app split), cd76180 (phase 1), and b6cee5e (phase 2). The watch is services/watch.rs (notify 9.0.0 with notify-debouncer-mini 0.8.0, a 200 ms debounce) and app/watch.rs (the watches and what each event refreshes); app/poll.rs is the fallback. Measured with the release build over 30 s idle, counting fmc and the git children it reaped: before, the 20 001-file git tree 3.14 s and the empty folder 0.93 s; after, the git tree 0.06 s and 0.03 s (two runs) and the empty folder 0.01 s and 0.03 s. The target holds. The live run edited README.md and created a file from another tab: the sign and the tree row appeared, and a git add moved the row from ? to A. Coordinator decisions after phase 3 (below): the registration moved to a worker in 3f30cc8 (`fix(watch): register watches on a worker`); the folder table and a linked worktree's common directory are watched in the next commit (`feat(watch): refresh the folder table and linked worktrees on events`).
    - id: 4
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: Done. The branch's commits are 92157fc (the app split), cd76180 (phase 1), b6cee5e (phase 2), d5543c4 (phase 3), 3f30cc8 (the registration on a worker), 4051bda (the folder table and linked worktrees on events), and 6c0188d (the skipped registration). The docs commit is `docs: the folder view and file events`. The docs: usage.md (the folder view, the refresh), configuration.md (folder_columns, the Refresh section, poll_seconds), DESIGN.md (the folder table), CHANGELOG.md (Unreleased), README.md (the browse line), architecture.md (the folder view, libc, the file events, the fallback, the worker, the linked worktree, the licence exceptions, the coordinator decisions, and the known limit), roadmap RI-8 landed for 0.16.0, index.md, and handover-00024. The plan is not archived and stays in progress: the owner closes it with the 0.16.0 release.
    - id: 5
      title: Final validation and the 0.16.0 release
      status: done
      note: Done. `just verify` passed on the release branch (1126 tests, licences ok). The 0.16.0 release is PR #64 (merge `aa84f3d`), tag `v0.16.0`; the release workflow passed (run `46283168858`), and its AUR job skipped because `AUR_SSH_KEY` is not set. The arm64 macOS archive's sum matched and `fmc --version` printed `fmc 0.16.0`. The Homebrew tap commit is `e16ea54` (`brew info` shows stable 0.16.0), and the Nix flake is PR #65 (merge `002d42b`). Not run for this release: the live runs on macOS (the folder table at 80 and 140 columns, and an edit from another tab) and the Linux suite in a container (the inotify path). Both remain open.
---

## Show a selected folder's contents in the reader, and refresh on file events — release 0.16.0

### Objective

Selecting a folder in the sidebar leaves the reader as it was, and fmc re-lists folders and re-runs git every two seconds even when nothing changed. The owner asked (2026-11-29) for a folder view: the selected folder's contents with size, permissions, owner, type, and more, in columns the user picks, with `q` still closing it to the welcome screen; and for roadmap RI-8, event-based watching. After this plan the reader previews a folder as a table, and the browse refresh runs only when the file system reports a change.

### Current state (verified 2026-11-29)

- **Folder selection** — `src/app/preview.rs:2-3,45-46,70`: only files preview; a folder result is ignored (`architecture.md:815`, "A folder leaves the reader as it is"). Enter on a folder toggles it (`src/app/tree.rs:41-50`), focus stays on the list (`:162`). Files preview on a 100 ms debounce (`preview.rs:19`).
- **Closing** — `q` is bound everywhere (`src/keys/bindings.rs:304`); `reader::close` (`src/app/reader.rs:309-322`) clears `m.shown`, and an empty reader shows the welcome screen (`src/app/mod.rs:782`, `reader.rs:72-74`).
- **Metadata** — size and mtime already read in `services/fs.rs:58-62`; `std::os::unix::fs::MetadataExt` is used in `services/write.rs:9`; kinds from `d_type` (`services/fs.rs:163-172`); git marks per path (`src/diff/marks.rs:55-60`, keyed by `relative(root, path)`, `src/ui/tree.rs:339`); sort and noise rules (`src/explorer/sort.rs:13-15,29-34`, `explorer/tree.rs:196`). `libc` 0.2.191 is in `Cargo.lock` only through `opentui`.
- **Cost** — measured on 10 500 entries (500 folders × 40 files + 10 000 files), warm cache: `read_dir` 4–13 ms, one lstat each 24–43 ms, item counts of all 525 subfolders 17–29 ms.
- **Browse poll** — `src/app/poll.rs:15-21` (2 s, back-off to 30 s), `browse_tick` (`:59-67`) → `services/poll.rs:12-33`: re-lists every expanded folder, `git::marks` (`services/git.rs:294-304`, about eight git subprocesses including an index copy), `git::branch` (`:306-313`), and stats the open document. Measured over 30 s with the release build: a 20 000-file folder costs +1.07 s CPU outside git and +3.13 s inside a git repo (about 10 % of a core); an empty folder is the baseline.
- **notify** — 9.0.0 (2026-11-21), MSRV 1.91, licence CC0-1.0; it depends on `xxhash-rust` 0.8.21 (BSL-1.0). Both fail `deny.toml` today. Default feature `macos_fsevent`; 11–12 crates; +260 KiB, +279 KiB with `notify-debouncer-mini` 0.8.0 (MIT OR Apache-2.0). On a 20 000-file tree on macOS, events arrived 13–14 ms after a change. Linux inotify is per directory and bounded by `max_user_watches` (`ErrorKind::MaxFilesWatch`); `PollWatcher` is built in.

### Decisions

- **D1 (owner, 2026-11-29): a selected folder previews as a table** in the reader, on the same 100 ms debounce as a file, through a new `reader::Shown::Folder`. Supersedes `architecture.md:815`. `q` closes it to the welcome screen like any shown item. Enter on a folder keeps toggling it in the tree; focus stays on the list; the reader's scroll keys scroll the table when the reader has focus. No new keys.
- **D2: columns.** `name` (always first, truncated with `…`), then any of `git`, `size`, `modified`, `permissions` (`drwxr-xr-x`), `owner`, `group`, `kind` (folder, link → target, or the file type from the extension, as the tree's icon lookup names it), `items` (entries in a subfolder, `1000+` past a thousand). Rows follow the tree's order and dotfile and hidden-name rules.
- **D3 (owner, 2026-11-29): `folder_columns` in `settings.json`**, an array of column names in display order; default `["git", "size", "modified", "permissions", "owner"]`; an unknown name is skipped with a notice; `[]` shows names only. Schema and docs list the names. Not on the Settings page (a list editor is out of scope).
- **D4: narrow widths** drop columns from the end of the user's list until the row fits with at least 16 columns for the name.
- **D5: formats.** Size in the reader's B/KB/MB units (`reader/binary.rs:5-10`), folders blank unless `items`; modified as `YYYY-MM-DD HH:MM` in local time (one fixed format, no locale; std has no time zones, so the local offset comes from `libc::localtime_r`, D6); git as the tree's mark glyph and colour.
- **D6 (owner, 2026-11-29): `libc` becomes a direct dependency** (MIT OR Apache-2.0, already locked, no new crate) for `getpwuid_r`, `getgrgid_r`, and `localtime_r`; names are cached per id; an unknown id shows the number. Each `unsafe` block carries a `// SAFETY:` comment.
- **D7: the listing runs on a worker** (`services::spawn`) with a generation guard, lists and lstats the folder once, counts `items` only for rows in view (each count capped at 1001 entries, cached by path and mtime), and paints only the visible rows.
- **D8 (owner, 2026-11-29): file events replace the browse poll (RI-8).** `notify` 9 with `notify-debouncer-mini` (200 ms). Watches: each expanded folder non-recursively, the open document's folder, and in a git repo `.git/index`, `.git/HEAD`, and `.git/refs` (recursive). A working-tree event re-lists the folder it names and refreshes git marks; a `.git` event refreshes marks and the branch; a document event re-reads the document. With no events nothing runs. The theme poll (no subprocess) stays.
- **D9: fallback.** If the watcher cannot start or reports `MaxFilesWatch`, fmc falls back to today's poll at `poll_seconds` (plan-00026) and says so once in the footer. Events from fmc's own writes are handled like any other.
- **D10 (owner, 2026-11-29): licence exceptions** in `deny.toml`: `CC0-1.0` for `notify` and `BSL-1.0` for `xxhash-rust` only, as crate-scoped exceptions; `about.toml` accepts both so the notices list them; `rules.md` "Dependencies" records `notify`, `notify-debouncer-mini`, and `libc`.
- **D11:** new items end their doc comment with `Since v0.16.0.`

### Decisions after phase 3 (coordinator, under the owner's standing go-ahead, 2026-11-29)

- **C1: the watches are registered on a worker.** The `is_dir` checks, the platform's `watch` and `unwatch` calls run through `services::spawn` (`services/watch.rs` `register`), and the answer is `Event::Registered`; the UI thread sends the list and applies the answer. One registration runs at a time (`Model::watch_busy`), and the answer starts the next one when the wanted folders moved. The worker reads the stored request before each watch call, so a folder collapsed while a registration runs is not called; a call already running finishes and unwatches it at once. Its own commit, `fix(watch): register watches on a worker`. Record: `architecture.md`, "the watches are registered on a worker, one registration at a time" (it replaces the deviation record of this release).
- **C2: the folder table is watched and re-listed.** The folder the table shows is watched, non-recursively, and its table re-lists on its events, as an expanded tree folder does; a table event that names a folder the table no longer shows is dropped. A listing of the same folder keeps its scroll row. Record: `architecture.md`, "a linked worktree and the folder table refresh on file events" (open question 1, option a).
- **C3: a linked worktree's refs are watched.** In a linked worktree the common git directory's `refs` is watched recursively and the directory non-recursively (for `packed-refs`), found with `git rev-parse --git-common-dir` in the same job as `--git-dir`. A ref, `packed-refs`, `index`, or `HEAD` event refreshes the marks and the branch. Record: the same `architecture.md` record (open question 2, option a).

### Execution rules

- Branch `feat/folder-view-file-events` from `main` after plan-00027 is released. One commit per phase; `just verify` (including `cargo deny check`) before each commit.
- Phase 3 is the riskiest: its undo is reverting the commit, which restores the poll intact (the poll code stays as the fallback, so nothing is deleted).

### Phases

#### Phase 1 — The folder listing model and its worker

`src/explorer/` gains a folder-listing type (rows with the D2 fields), pure formatting (D5) and column fitting (D4); `src/services/fs.rs` the worker listing (D7); `services/users.rs` the cached owner and group names (D6).

Validation: unit tests for formats, fitting at 40/60/100 columns, the `items` cap, owner lookup of the current uid, an unknown id; a timing test on a generated 10 000-entry folder stays under 200 ms in release.

Commit: `feat(explorer): list a folder with its file details`

#### Phase 2 — The folder view in the reader, and folder_columns

`reader::Shown::Folder`, a `ui/folder.rs` table widget (header row, viewport paint), `app/preview.rs` previews folders, the reader header shows the folder path and a `folder` badge with the entry count; `folder_columns` in `settings.rs` (parse, schema, notice).

Validation: TestApp tests: selecting a folder shows the table; `q` returns the welcome screen; Enter still toggles; columns follow the setting; a narrow terminal drops columns from the end; live run in a new Rex tab on the fmc repo at 80 and 140 columns.

Commit: `feat(reader): a selected folder shows its contents in columns`

#### Phase 3 — File events replace the browse poll

Add `notify` and `notify-debouncer-mini` (`Cargo.toml`, `deny.toml` exceptions, `about.toml`); `services/watch.rs` owns the watcher and maps events to the existing refresh jobs; `app/poll.rs` becomes the fallback; watched folders follow expand and collapse.

Validation: tests with a temp folder: a created file appears after one debounce; a `git add` refreshes marks; collapse drops the watch; a forced watcher error falls back to polling with the footer notice. Measurement: the same 30 s idle run on the 20 000-file git tree shows CPU within 10 % of the empty-folder baseline (was +3.13 s). Live run: edit a file from another tab and see the sign and the tree update.

Commit: `feat(watch): refresh on file events instead of polling`

#### Phase 4 — Docs sync, agent docs sync, ledger close, handover

`docs/usage.md` (the folder view), `docs/configuration.md` (`folder_columns`, the poll fallback), `DESIGN.md` (the folder table component), `CHANGELOG.md`; `architecture.md` records D1, D3, D6, D8–D10; roadmap RI-8 → landed; `rules.md` "Dependencies"; `index.md`; archive; handover.

Commit: `docs: the folder view and file events`

#### Phase 5 — Final validation and the 0.16.0 release

`just verify`; live runs on macOS; the Linux suite in a container (inotify path); ship 0.16.0.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Listing | formats, fit, cap, owners | 10 000 entries |
| Folder view | select, `q`, Enter, columns, narrow | fmc repo 80/140 |
| Events | create, git, collapse, fallback | edit from another tab; idle CPU |
| Linux | suite in a container | owner's desktop (owner check) |
| E2E | n/a: no E2E harness | — |

### Out of scope

Sorting the folder table by column; selecting or opening rows inside the table; a Settings page editor for `folder_columns`; watching collapsed folders; replacing git subprocesses with a library.
