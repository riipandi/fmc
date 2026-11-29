---
status: partial
created: 2026-11-29T22:49:25+07:00
plan: plan-00028-folder-view-file-events
---

# Handover: the folder view and file events, phases 1 to 4 landed; 0.16.0 open

## What this session did

plan-00028 on `feat/folder-view-file-events` (from `main` after 0.15.0). Phases 1 to 3 and the watch fixes were already committed; this session ran phase 4, the docs sync, and set phase 4 to `done`. Phase 5 (final validation, the live runs, the Linux suite, and the 0.16.0 release) is `pending` and did not run. The plan stays `in-progress` and is not archived: the owner closes it with the release. Nothing was pushed, no PR opened, and `Cargo.toml` stays at 0.15.0.

The records of the decisions are in `architecture.md`, in the reader group (the folder table, `folder_columns`, the narrow rule) and the file-event group (the events, the fallback, the worker, the linked worktree, the licence exceptions, and the owner, group, and time from libc). The coordinator's decisions are recorded in those same records: the phase 2 provisional choices (the kind column, a link's `lstat` size, `folder_columns` read at start, and a link to a folder showing no table), the phase 3 deviations (the `.git` watch filtered by name, `Event::Repository` once per root, a working-tree event reading the branch, `Rescan` as a full refresh, `Event::WatchFailed` from a paint, the `pub(crate)` git test helpers, packed refs and linked worktrees), and the known limit (a watch call already running when its folder collapses finishes that one call).

Ledger moves: none archived. `handover-00024-folder-view-file-events.md` is new. `roadmap-00001-post-parity.md` RI-8 is `landed`, shipping in 0.16.0, which is not yet cut. `index.md` rows updated for plan-00028 (`in-progress`) and the handover.

Docs changed in the phase 4 commit: `docs/usage.md` (the refresh, the folder view's kind rule, the link rule, the table's refresh), `docs/configuration.md` (the Refresh section, `poll_seconds`, `folder_columns`), `README.md` (the browse line), `DESIGN.md` (the Folder table component, the Panel header badges, and the plan and architecture citations removed, as the owner asked for human docs), `CHANGELOG.md` (`[Unreleased]`, no version heading), and the agent docs above.

## Commits (this slice)

- `92157fc` refactor(app): split the model and wiring out of `app/mod.rs`.
- `cd76180` feat(explorer): list a folder with its file details.
- `b6cee5e` feat(reader): a selected folder shows its contents in columns.
- `d5543c4` feat(watch): refresh on file events instead of polling.
- `3f30cc8` fix(watch): register watches on a worker.
- `4051bda` feat(watch): refresh the folder table and linked worktrees on events.
- `6c0188d` fix(watch): skip a registration for a folder collapsed while it runs.
- The docs commit, `docs: the folder view and file events`, is the branch's last commit (its hash is in the session's report).

## What stayed open

- Phase 5, in this order: `just verify`; the live runs on macOS (the folder table at 80 and 140 columns, and an edit from another tab that moves the sign and the tree row); the Linux suite in a container, which exercises the inotify path and the fallback at the watch limit; then the 0.16.0 release (`Cargo.toml`, the `[0.16.0]` CHANGELOG heading, the ship skill). The `Since v0.16.0.` doc comments are already in place.
- Owner checks: a run of the Linux suite on the owner's desktop; the `kind` column and a link's size are provisional, which the owner accepted for this release and may change later.
- A code comment is wrong and was not changed (the docs phase may not touch Rust): `src/ui/folder.rs` (the `lines` doc comment) says the name is "cut at its start with `…`". `ui/styled.rs` `fit_start` keeps the start and cuts the end, and `ui/folder_tests.rs` asserts the start. The fix is one comment; it belongs in phase 5 or a small follow-up commit.

## The trap

- `rumdl check` reports thousands of MD013 line-length findings in the archived plans. That is the lint mode, not the gate: `just verify` runs `rumdl fmt --check --quiet .`, which passed at exit 0 before and after this phase. Run the gate, not the lint, when judging Markdown.
- A folder expanded or collapsed during a watch registration can be watched one call late (`architecture.md`, the worker record, the negative consequences). That is the accepted limit, not a bug to chase.
