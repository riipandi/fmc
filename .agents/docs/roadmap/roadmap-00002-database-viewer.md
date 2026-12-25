---
status: living
created: 2026-11-30T03:03:28+07:00
updated: 2026-12-25T13:14:57+07:00
references: archive/roadmap-00001-post-parity.md, research/sqltui-study.md, research/sqlite-viewer-spike.md, research/dependency-survey.md
---

# Roadmap — a SQLite and DuckDB viewer

Split out of `roadmap-00001-post-parity.md` when that roadmap closed (owner, 2026-11-30). The entry keeps its ID.

## Status

| ID | Entry | Status | Where | Updated |
| --- | --- | --- | --- | --- |
| RI-5 | SQLite and DuckDB viewer | SQLite: landed (plan-00034); DuckDB: parked | `archive/plan-00034-sqlite-viewer.md` | 2026-12-25 |
| RI-23 | Mouse in the SQL editor, and a SQL button on the compact bar | parked | `architecture/database.md`, the pages record | 2026-12-25 |

## Database files

### RI-5 — SQLite and DuckDB viewer

- status: SQLite landed (plan-00034, opened by the owner 2026-12-25); DuckDB parked (unlock: the owner opens it) · updated 2026-12-25

A read-only database view for `.sqlite`/`.db` and DuckDB files. sqltui (GPL-3.0: ideas only, `rules.md`) offers a table sidebar, schema tab, paged grid with preview, multi-statement runner, autocomplete, and export (`research/sqltui-study.md`). Crates: `rusqlite` 0.44 with `bundled`, measured in `research/sqlite-viewer-spike.md`; `duckdb` 1.20001 with `bundled` (a long C++ build, 103 crates) opened with `AccessMode::ReadOnly`. A cell grid needs a custom widget; the folder table (`src/ui/folder.rs`) is the nearest seam for a paged grid.

**Unlock (DuckDB):** the owner opens it. **First move:** measure the binary size and build time of `duckdb` bundled on the four release targets, then decide whether it is a cargo feature.

### RI-23 — Mouse in the SQL editor, and a SQL button on the compact bar

- status: parked (owner-deferred 2026-12-25; unlock: the owner asks for it after using the SQL page) · updated 2026-12-25

The SQL page's editor takes the keys from a press, but the press does not place the caret and the wheel does not scroll its lines (`src/app/database/actions.rs` `click`, `src/ui/database/sql.rs`). The compact bar has no SQL button, so a phone reaches the page only by typing `Q`.

**Unlock:** the owner asks for it after using the SQL page on a real terminal or a phone. **First move:** map a press in the editor to a line and a character through the sideways scroll, then choose which compact-bar action makes room for the button.
