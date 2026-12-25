# SQLite viewer spike

updated: 2026-12-25T07:06:42+07:00

Point-in-time research, 2026-12-25, for `plan-00034-sqlite-viewer.md`. Agent audience. Measured on macOS arm64 with scratch programs on `rusqlite` 0.44.0; the locked crate and the tree win. Features come from `sqltui-study.md` section 11 (GPL-3.0: ideas only).

## 1. Verdict

- **`rusqlite` =0.44.0 with `bundled`** reads every SQLite file, builds on fmc's targets, and adds about 1.9 MB to the binary.
- **A read-only open is not enough to leave the folder alone.** `mode=ro` creates `-shm` and `-wal` beside a WAL database. The open mode has to follow the header and the sidecar files (section 3).
- **A read-only connection still writes with `VACUUM INTO`.** An authorizer is needed (section 4).
- **Page by key, never by a sorted `OFFSET`.** The worst measured page took 27.7 s with `OFFSET` and 1 to 2 ms by rowid (section 5).

## 2. The crate

| Fact | Value |
| --- | --- |
| Version | `rusqlite` 0.44.0 (2026-12-10), `libsqlite3-sys` 0.41.0, SQLite 3.55.0 |
| Licence, MSRV | MIT (SQLite is public domain); Rust 1.89 |
| Features used | `bundled`; `hooks` (progress handler and authorizer, `src/hooks/mod.rs:441,451`); `limits` (`src/limits.rs:74`), which adds no crate |
| New runtime crates | `rusqlite`, `libsqlite3-sys`, `fallible-iterator`, `fallible-streaming-iterator` (`bitflags` and `smallvec` are locked already) |
| Build crates | `cc`, `pkg-config`, `vcpkg` |
| Licences and advisories | `cargo deny` passes with fmc's `deny.toml` |
| Build time | About 22 s the first time, 5 s for a rebuild of the spike |
| Size | The stripped spike grew from 340 KB to about 2.2 MB |
| Cross builds | x86_64 and aarch64 Linux link at glibc 2.17 (highest symbol `GLIBC_2.17`), and x86_64 macOS links. The Linux binaries were built, not run |

Rejected: `turso` 0.8.4 (a pre-1.0 rewrite, so a file SQLite reads may not open); `sqlx` (async, heavy); the `sqlite3` command (not on every Linux machine, and its output has to be parsed).

DuckDB was not measured.

## 3. Opening without a write

What each URI mode did to a database and its folder:

| State of the database | `mode=ro` | `mode=ro&readonly_shm=1` | `immutable=1` |
| --- | --- | --- | --- |
| Rollback journal, clean | Reads; nothing changed | Same | Same |
| WAL, no sidecar files | Reads; **creates and leaves `-shm` and `-wal`** | Error, and creates `-wal` | Reads; nothing changed |
| WAL, `-wal` and `-shm` present (live or crashed writer) | Reads all rows; changes bytes of `-shm` | **Reads all rows; nothing changed** | Misses the rows in the WAL |
| WAL, `-wal` without `-shm` | Creates `-shm` | Error | Reads without the WAL's rows |
| Hot rollback journal | `attempt to write a readonly database` | Same | Reads inconsistent data |
| Rollback journal, a writer with a spilled transaction | `database is locked` | Same | Would read uncommitted pages |

The rule that follows is decision D3 of the plan. `readonly_shm` is a URI parameter of SQLite's `os_unix.c`. The WAL flag is bytes 18 and 19 of the header (`2`).

## 4. Guards

- `VACUUM INTO '<path>'` wrote a file on a `mode=ro` connection. `ATTACH` of a new file was refused.
- An authorizer that allows `Select`, `Read`, `Function`, and `Recursive`, plus a list of schema pragmas, refused `VACUUM INTO`, `ATTACH`, and every other pragma.
- A progress handler that reads an `AtomicBool` stopped a running query in about 12 µs.

## 5. Speed

A table of 5,000,000 rows in an 892 MB file, warm cache:

| Operation | Time |
| --- | --- |
| Open and read the schema | 0.08 to 0.16 ms (500 tables: 1.3 ms) |
| First 256 rows | 0.12 ms |
| 256 rows after a known key at row 4,900,000 | 0.4 ms |
| 256 rows with `OFFSET 4900000` | 171 ms |
| Last 256 rows, descending | 0.19 ms |
| `count(*)` | 141 ms |
| Sorted by an unindexed column, `OFFSET 2500000` | **27.7 s** |
| `LIKE` filter without a hit | 1.35 s (`instr(lower())`: 2.4 s) |
| Rowids sorted by a text column | 4.3 s, once |
| Rowids sorted by a real column | 1.2 s, once |
| Rowids of a filter with 2,000,000 hits | 1.6 s, the first 256 in 0.25 ms |
| 256 rows by rowid from the middle of a rowid list | 1 to 2 ms |
| 20 rows with 25 MB blobs, plain `SELECT` | 130 ms |
| The same with `CASE WHEN octet_length(c) <= N THEN c END`, `typeof`, and `octet_length` | 0.02 ms |

Sorting in memory (`PRAGMA temp_store=MEMORY`, the system `sqlite3` 3.54.0, the same table by its text column): all 5,000,000 rowids took 2.5 s and a 252 MB peak; the first 1,000,000 took 2.0 s and a 56 MB peak. Without the pragma SQLite may spill a sort to a temporary file.

A cold cache was not measured.

## 6. Traps

- A `WITHOUT ROWID` table and a view have no rowid. A user column named `rowid`, `_rowid_`, or `oid` hides that alias; when all three are taken the rowid cannot be read. `pragma_table_list` gives the kind and the `wr` flag. FTS5 tables have a rowid.
- The open is by URI, so `%`, `?`, and `#` in a path must be percent-encoded.
- SQLite types belong to the value, not the column: alignment and `NULL` styling follow `typeof`.

## 7. Not checked

- A database on a network share, where locks and shared memory may not work.
- SQLCipher files: their header is not SQLite's, so they keep the binary notice.
- The Linux binaries at run time, and a cold disk cache.
