---
status: living
created: 2026-11-30T03:03:28+07:00
updated: 2026-11-30T03:03:28+07:00
references: archive/roadmap-00001-post-parity.md, research/sqltui-study.md, research/dependency-survey.md
---

# Roadmap — a SQLite and DuckDB viewer

Split out of `roadmap-00001-post-parity.md` when that roadmap closed (owner, 2026-11-30). The entry keeps its ID.

## Status

| ID | Entry | Status | Where | Updated |
| --- | --- | --- | --- | --- |
| RI-5 | SQLite and DuckDB viewer | parked | owner-deferred | 2026-11-30 |

## Database files

### RI-5 — SQLite and DuckDB viewer

- status: parked (owner-deferred 2026-11-26; unlock: the owner opens it) · updated 2026-11-30

A read-only database view for `.sqlite`/`.db` and DuckDB files. sqltui (GPL-3.0: ideas only, `rules.md`) offers a table sidebar, schema tab, paged grid with preview, multi-statement runner, autocomplete, and export (`research/sqltui-study.md`). Crates: `rusqlite` 0.43 with `bundled`, opened with `SQLITE_OPEN_READ_ONLY`; `duckdb` 1.20001 with `bundled` (a long C++ build, 103 crates) opened with `AccessMode::ReadOnly`. A cell grid needs a custom widget; the folder table (`src/ui/folder.rs`) is the nearest seam for a paged grid.

**Unlock:** the owner opens it. **First move:** measure the binary size and build time of `rusqlite` and `duckdb` bundled on the four release targets, then decide whether DuckDB is a cargo feature.
