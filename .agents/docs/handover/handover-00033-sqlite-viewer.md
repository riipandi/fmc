---
status: done
created: 2026-12-25T15:25:00+07:00
plan: plan-00034-sqlite-viewer
wave: —
---

# Handover: the SQLite viewer, read-only

## What this session did

Ran plan-00034 on `feat/sqlite-viewer`, after a dependency update (`3a4b38a`): SQLite files open in the reader as tables, rows, a row page, a schema, a filter, a sort, and a page for one read-only query. The decisions are in `architecture/database.md`, and the plan and its limits in `archive/plan-00034-sqlite-viewer.md`. Ships in 0.21.0 (`Since v0.21.0.` on the new items). Nothing was pushed.

Late finding, resolved: `issue-00018` (a header read dropped a running job's lock, so mixed old and new rows could show). `72902e9` and `9074504` share one descriptor per database file and refuse an answer read while the file changed.

Ledger: plan-00034 and issue-00018 moved to `archive/`; RI-5 reads SQLite landed, DuckDB parked; RI-23 (the SQL editor's mouse) parked.

## Commits (this slice)

`git log main..feat/sqlite-viewer`: the dependency update, the plan, one commit per phase 1 to 6, the fixes from review and the owner's decisions, the lock fix, and the close.

## What stayed open

- The open-time race, **awaiting the owner's word**: a file swapped in and back within the open, or one switched to WAL between the header read and SQLite's first read, is opened as `mode=ro`, which may create `-shm` and `-wal` beside it (the plan, "Limits the plan accepts").
- What the lock comparison misses: `architecture/database.md`, "a file has one shared descriptor".
- A text sort of 5,000,000 rows shows nothing for 2.2 to 2.7 s.
- Not checked: a real terminal or a phone, rendered colours (only the escape codes), a network share, `y` and `Y` live.

## The trap

Closing any descriptor of a file drops every POSIX lock the process holds on it. Read a database, its `-shm`, or its `-wal` through `services/database` `lease` (`rust.md`).

## Owner check

1. Say whether the open-time race above is accepted.
2. Open a database in your own terminal, and on a phone, to judge the colours and the taps.
3. Push the branch and open the pull request when ready.
