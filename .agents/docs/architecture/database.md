# Architecture: Database

updated: 2026-12-25T07:27:22+07:00

The SQLite viewer. The record format and the list of every record: `../architecture.md`. Measurements: `../research/sqlite-viewer-spike.md`.

## Decision: SQLite itself reads a database, through rusqlite with a bundled build

Context: a database file showed the binary notice. The owner opened the SQLite half of the database viewer on 2026-12-25 and approved `rusqlite` =0.44.0 with `bundled`, `hooks`, and `limits` (plan-00034, D1 and O1).

Decision: fmc links SQLite 3.55.0 from `libsqlite3-sys`, so every valid file opens the same way on every machine. Only `src/services/database.rs` names the crate; the pure rules and the values a read gives are in `src/reader/database.rs`.

Consequences:

- (positive) Every file SQLite reads, fmc reads; FTS5 and views work.
- (negative) A C compile on a clean build, six new packages, and a larger binary.

Alternatives considered:

- `turso` — rejected: a pre-1.0 rewrite, so a file SQLite reads may not open.
- `sqlx` — rejected: async, and heavy for local reads.
- The `sqlite3` command — rejected: missing on some machines, and its output has to be parsed.

## Decision: a database is opened from its header and sidecar files, so nothing is written beside it

Context: `mode=ro` creates `-shm` and `-wal` beside a WAL database, and `immutable=1` misses a live writer's rows (research, section 3).

Decision: each job picks the URI from header bytes 18 and 19 and the files beside the resolved path (`rules::open_mode`). A rollback database takes `mode=ro`. A WAL database with no log, or an empty one, takes `immutable=1`. A log with content and `-shm` takes `mode=ro&readonly_shm=1`. A log with content and no `-shm` takes `immutable=1`, and the log is not read. A hot journal, a lock, or damage gives SQLite's reason, and nothing is waited for. A job that fails because the sidecar files changed is classified and run once more (plan-00034, D3).

A non-empty `-wal` beside a rollback database is a leftover, and takes `immutable=1` too: the plan's table had no row for it, and `mode=ro` read the leftover log in place of the database and created `-shm` (measured, 2026-12-25).

Consequences:

- (positive) The folder keeps its names and bytes in every tested state, with a live writer's rows read.
- (negative) A database with a log and no `-shm` shows its last checkpoint.
- (negative) A writer that closes between the look at the sidecar files and the open makes `readonly_shm=1` fail, and SQLite leaves an empty `-wal` behind. The job then runs again as `immutable=1`. An empty log changes no data.

Alternatives considered:

- `mode=ro` for all — rejected: it leaves files beside the database.
- `immutable=1` for all — rejected: it misses a live writer's rows.
- Copying the database first — rejected: slow and large.

## Decision: a read-only connection is guarded by an authorizer

Context: `VACUUM INTO` writes a new file on a `mode=ro` connection, and the file's schema is not trusted.

Decision: each connection turns on `DEFENSIVE`, turns off `TRUSTED_SCHEMA`, keeps temporary data in memory, limits a value to 64 MiB and a statement to 1 MiB, and then installs an authorizer that allows `Select`, `Read`, `Recursive`, `Function` (except `load_extension`), and six pragmas that describe the schema, `data_version` among them because FTS5 runs it (plan-00034, D4).

Consequences:

- (positive) `VACUUM INTO`, `ATTACH`, extension loading, and every write are refused before they run.
- (negative) Another pragma is refused with SQLite's `not authorized`.
- (negative) An `rtree` virtual table cannot be read: the module prepares its writes when it connects. The other tables of the file, a GeoPackage's feature tables among them, read as usual.

Alternatives considered:

- The read-only flag alone — rejected: `VACUUM INTO` writes.
- Allowing writes to `rtree` shadow tables — rejected: it opens a write path in the guard for one kind of table.

## Decision: each database job opens its own short connection

Context: opening costs about 0.1 ms, and a held connection keeps a lock or a WAL snapshot on the user's database.

Decision: `services::database::run` opens, guards, runs one job, and closes. A job takes a stop flag, which a progress handler reads, and never waits on a lock (plan-00034, D5). A count runs as `count(*) … WHERE 1`: the bare form walks the table in one step that the handler cannot interrupt, for about 20% less time.

Consequences:

- (positive) No lock stays between jobs, no thread waits, and leaving a page cancels its work.
- (negative) Each job reads the schema again.

Alternatives considered:

- One connection for the open file — rejected: an open snapshot blocks checkpoints, and it needs a thread that owns it.

## Decision: rows are read in blocks of 256, by rowid

Context: a sorted `OFFSET` page took 27.7 s on five million rows, and a page after a known rowid 0.4 ms (research, section 5).

Decision: a block next to a known one starts from its rowid, the last block is read in descending order, and only a far jump uses `OFFSET`. The rowid is read as `rowid`, `_rowid_`, or `oid`, whichever no column hides; a view, a virtual table, a `WITHOUT ROWID` table, and a table that hides all three are read by position. A block reads a value whole up to 1 KiB, else its first 256 characters, type, and size, and never reads a blob (plan-00034, D6 and D9).

Consequences:

- (positive) A page costs the same at any depth, and a large value costs nothing until asked for.
- (negative) A far jump counts the rows before it (171 ms at row 4,900,000).

Alternatives considered:

- `LIMIT … OFFSET` for each page — rejected: slower with depth, and rows shift when the table changes.

## Decision: a database is found by its first bytes, not by its name

Context: `.db` is used by other formats, and many databases carry other names or none.

Decision: a regular file whose first 16 bytes are `SQLite format 3\0` opens as a database (`services/fs.rs`, `Opened::Database`), before the image extensions are asked. An empty or encrypted file keeps the text or binary answer, and `X` and `t` still read a database's bytes (plan-00034, D2).

Consequences:

- (positive) `.db`, `.sqlite`, `.gpkg`, and a bare name all open.
- (negative) Every file open reads 20 bytes more, through a descriptor whose close drops the locks a running job holds (`rust.md`).

Alternatives considered:

- A list of extensions — rejected: it opens other formats as databases and misses real ones.

## Decision: a database's pages live in the reader pane

Context: 80 columns leave no room for a third pane, and a phone shows one.

Decision: the list of tables and a table's schema are pages of one shown file (`app/database.rs`, `Shown::Database`), with a breadcrumb in the header. Backspace and `‹` go up one page, and from the list back to the file list. The cursor's table is kept per database for the session (plan-00034, D11).

Consequences:

- (positive) The tree stays where it is, and one layout works at every width.
- (negative) Two tables are never side by side.

Alternatives considered:

- A table list as a third pane — rejected: no room at 80 columns.
- Tables as rows of the file tree — rejected: the tree's file operations would apply to rows that are not files.

## Decision: tables are counted only while the reader has the focus

Context: a count reads a whole table, and a preview passes over many files.

Decision: a preview lists the tables and counts nothing. When the reader takes the focus, one worker counts the tables in order, each on its own connection and for at most 2 s, and stops when the focus or the file is left. A view is never counted, since a view can be any query (plan-00034, D10).

Consequences:

- (positive) Moving through files costs one short schema read each.
- (negative) A large table shows `–` in the list.

Alternatives considered:

- Counting every table at once — rejected: a busy machine, and in rollback-journal mode a long shared lock.
