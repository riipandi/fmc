# Architecture: Database

updated: 2026-12-25T16:49:43+07:00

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

Decision: each job picks the URI from header bytes 18 and 19 and the files beside the resolved path (`rules::open_mode`). A rollback database takes `mode=ro`. A WAL database with no log, or an empty one, takes `immutable=1`. A log with content and `-shm` takes `mode=ro&readonly_shm=1`. A log with content and no `-shm` takes `immutable=1`, and the log is not read. A hot journal, a lock, or damage gives SQLite's reason, and nothing is waited for. A job that fails because the sidecar files changed is classified and run once more (plan-00034, D3). After the open and before the first read, the job checks that the path still names the file whose header it read, by device and inode (`services/database/opening.rs`); a file renamed over it is not read, and the page asks for `r`.

A non-empty `-wal` beside a rollback database is a leftover, and takes `immutable=1` too: the plan's table had no row for it, and `mode=ro` read the leftover log in place of the database and created `-shm` (measured, 2026-12-25; approved by the owner the same day).

Consequences:

- (positive) The folder keeps its names and bytes in every tested state, with a live writer's rows read.
- (negative) A database with a log and no `-shm` shows its last checkpoint.
- (negative) One rare race leaves a file behind. fmc sees a `-wal` with content and a `-shm`, then the writing program closes and removes both before fmc opens the database. SQLite then creates an empty `-wal`. fmc notices that the files changed, opens the database again as `immutable=1`, and reads it. The empty file holds no data, and the next program that opens the database uses or removes it.
- (negative) The URI is chosen from what was read before the open. A file swapped in and back between those two looks, or a program that switches the same file to WAL between the header read and SQLite's first read, is opened as `mode=ro`, which may create `-shm` and `-wal` beside it. Closing this needs SQLite to say what it opened. The limit awaits the owner's word (2026-12-25).

Alternatives considered:

- `mode=ro` for all — rejected: it leaves files beside the database.
- `immutable=1` for all — rejected: it misses a live writer's rows.
- Copying the database first — rejected: slow and large.

## Decision: a read-only connection is guarded by an authorizer

Context: `VACUUM INTO` writes a new file on a `mode=ro` connection, and the file's schema is not trusted.

Decision: each connection turns on `DEFENSIVE`, turns off `TRUSTED_SCHEMA`, keeps temporary data in memory, limits a value to 64 MiB and a statement to 1 MiB, and then installs an authorizer that allows `Select`, `Read`, `Recursive`, `Function` (except `load_extension`), and six pragmas that describe the schema, `data_version` among them because FTS5 runs it (plan-00034, D4). The schema is read with `PRAGMA main.…` statements, never the `pragma_…` tables, since a table of the file with that name stands in for one. A lock is told by SQLite's code, never by an error's words, which can quote any name. A table or column name that is not UTF-8 is listed lossily and its table is not read; rusqlite panics on such a name in the authorizer callback, catches it, and refuses the column, which is answered as the same notice.

Consequences:

- (positive) `VACUUM INTO`, `ATTACH`, extension loading, and every write are refused before they run.
- (negative) Another pragma is refused with SQLite's `not authorized`.
- (negative) An `rtree` virtual table cannot be read: the module prepares its writes when it connects. The other tables of the file, a GeoPackage's feature tables among them, read as usual. Its count in the list stays `–` (owner, 2026-12-25).

Alternatives considered:

- The read-only flag alone — rejected: `VACUUM INTO` writes.
- Allowing writes to `rtree` shadow tables — rejected: it opens a write path in the guard for one kind of table.

## Decision: each database job opens its own short connection

Context: opening costs about 0.1 ms, and a held connection keeps a lock or a WAL snapshot on the user's database.

Decision: `services::database::run` opens, guards, runs one job, and closes. A job is one transaction, so no commit lands between its statements; no path keeps a connection past its job, and the authorizer refuses a typed `BEGIN`, `COMMIT`, or `ROLLBACK`. A job takes a stop flag, which a progress handler reads, and never waits on a lock (plan-00034, D5). A count runs as `count(*) … WHERE 1`: the bare form walks the table in one step that the handler cannot interrupt, for about 20% less time.

Consequences:

- (positive) No lock stays between jobs, no thread waits, and leaving a page cancels its work.
- (negative) Each job reads the schema again.

Alternatives considered:

- One connection for the open file — rejected: an open snapshot blocks checkpoints, and it needs a thread that owns it.

## Decision: a file has one shared descriptor, and a read another program wrote under is not answered

Context: a process's POSIX locks on a file all go when it closes any descriptor of that file. Each job read the header through its own, so a second job unlocked the first, and another program's commit landed in the middle of a read: one statement returned 19 old and 59,981 new rows, in rollback mode and, when the writer closed its connection, in WAL mode too (measured, 2026-12-25).

Decision: every read of a file that may be a database, or of its `-shm` or `-wal`, takes a lease on one descriptor per device and inode (`services/database/held.rs`). It is opened, without waiting on a pipe, and closed under one mutex, and closed when its last user drops it, after that user's connection. After each job the file is also compared with what stood before it (`services/database/opening.rs`): the database file's identity, size, time, and first 28 bytes, or in live WAL mode the log's identity and salts, which a writer that only appends and checkpoints leaves alone. A writer in the middle of its commit is caught by the time, which its first page changes before the count of commits does. An answer that fails the comparison is told as a lock, so it reaches neither the screen nor the clipboard, and a list gives up the rows it had sent. A job under 1 s is run once more first; a longer one is not run again unasked.

Consequences:

- (positive) Jobs that overlap keep each other's locks, so a long sort, filter, or query succeeds while another program writes, and that program waits for it once, as for any SQLite reader. Measured with a writer at 100 commits a second on 5,000,000 rows (three runs, 2026-12-25): a filter, a sort, and a query showed the lock notice in no frame, and the writer's longest wait was the longest job, 2.1 s.
- (positive) Nothing stays open after the view closes, and a replaced file's old inode is let go.
- (negative) The reader's text and image views, a file copy, the changes screen, and the finder's search open their own descriptors, and closing one drops the locks on that file. On a database file or a log the comparison refuses the answer. On a WAL database's `-shm` nothing does: a checkpoint could then pass a running read unnoticed.
- (negative) A WAL writer that keeps its log when it closes, with no size limit, copies it into the file without changing the salts, so a read whose lock another reader dropped would pass.
- (negative) On Linux a file's time can be coarse: a write of the same size in the same clock tick as the one before it is missed until the count of commits is rewritten.

Alternatives considered:

- A descriptor per job and the comparison alone — rejected: a filter, a sort, and a query on 5,000,000 rows showed the lock notice whenever a writer ran.
- One descriptor per database that is never closed — rejected: it keeps a replaced file's inode until fmc quits.

## Decision: rows are read in blocks of 256, by rowid

Context: a sorted `OFFSET` page took 27.7 s on five million rows, and a page after a known rowid 0.4 ms (research, section 5).

Decision: a block next to a known one starts from its rowid, the last block is read in descending order, and only a far jump uses `OFFSET`. The grid keeps 16 blocks and 64 MiB at most, dropping the oldest ones off screen (`reader::database::Cache`). A page has one read in flight, and the next one is for the place that shows when it ends. The rowid is read as `rowid`, `_rowid_`, or `oid`, whichever no column hides; a view, a virtual table, a `WITHOUT ROWID` table, and a table that hides all three are read by position. A block reads a value whole up to 1 KiB, else its first 256 characters, type, and size, and never reads a blob (plan-00034, D6 and D9).

Consequences:

- (positive) A page costs the same at any depth, and a large value costs nothing until asked for.
- (positive) A held key or a dragged bar never queues a worker a step.
- (negative) A far jump counts the rows before it (171 ms at row 4,900,000).
- (negative) `G` before the table's count is in waits for it (141 ms on five million rows, warm).
- (negative) The blocks on screen are kept even when they alone pass 64 MiB, which a table of hundreds of columns of long text can do.

Alternatives considered:

- `LIMIT … OFFSET` for each page — rejected: slower with depth, and rows shift when the table changes.

## Decision: a grid column widens for a longer value and never narrows

Context: widths taken from the first block alone cut a later value, and a cut number reads as another number.

Decision: each block that comes on screen widens its columns for its values, up to 40 cells, and a width never narrows while the table is open, `r` included. The count job also reads the last row, so the column that holds the rowid is sized before a jump to the end.

Consequences:

- (positive) A number on screen is whole, and the grid does not move back and forth as it scrolls.
- (negative) A column moves the ones after it when a longer value first shows.

Alternatives considered:

- Widths from the first block — rejected: row 5,000,000 showed its rowid cut.
- Widths from every row — rejected: it reads the whole table.

## Decision: a filter or a sort lists the rowids, then reads rows by rowid

Context: a sorted `OFFSET` page took 27.7 s on five million rows, and 256 rows by rowid from a list 1 to 2 ms (research, section 5).

Decision: a filtered or sorted table paged by rowid is first listed: one job selects the rowids in the query's order, up to 1,000,000, and reports the first as it is found and the rest every 100 ms. The grid pages through the list, a row that is gone since being an empty line in its place. A change of the query gives the page a new number and stop flag, so the list and the reads of the old one end. A sort is by the column's name and then the rowid, both in the sort's direction. A held source takes the filter and the sort in its own query, so they cover all its rows and hold the first 10,000 of the answer (plan-00034, D7 and D8).

Consequences:

- (positive) A sorted or filtered page costs the same as any other once the list is made, and typing never queues searches.
- (positive) On five million rows a filter's first row shows in 2 ms, and a stop ends a list within 5 ms.
- (negative) A sort shows nothing until SQLite has sorted: 2.6 s for a text column of five million rows.
- (negative) The list is not rebuilt when the table changes.

Alternatives considered:

- `ORDER BY … LIMIT … OFFSET` for each page — rejected: each page sorts again.
- Sorting the rows on screen — rejected: it looks like a sorted table and is not one.

## Decision: the grid's filter is a text in any value, kept per table

Context: the reader filters before it knows the columns, and a phone has no room for a form of conditions.

Decision: a grid's filter keeps the rows whose values hold the typed text in any column (`LIKE`, with `%`, `_`, and `\` matching themselves, so ASCII case is ignored); a blob is never matched. A filter that reads as a number also keeps the reals equal to it, since SQLite writes a large or a small real in another shape than the grid does. The list of tables filters by name, a part in any case. `Enter` and `Esc` close the filter's line and keep the filter, and a second `Esc` clears it, as in the folder table. "Filter by this value" in the menu puts the cell's text in the same filter. Each database keeps its list's filter, and each table its filter and sort, for the session (plan-00034, D11).

Consequences:

- (positive) One filter works on every table and width.
- (negative) A value cannot be matched in one column only, and letters past ASCII match only in their own case.

## Decision: a source that cannot be paged is held, up to 10,000 rows

Context: a view, a virtual table, a `WITHOUT ROWID` table, and a table whose columns hide every rowid name have no key to page by, and a view can be any query.

Decision: such a source is read once, at most 10,000 rows or 64 MiB (`Database::held`), and the page pages through what is held. A row's whole values, for the row page and a copy, come from the same statement under the same filter and sort, stepped to the row's place, and only while that row still reads as it was shown (`Database::held_row`); otherwise the page says the row changed or moved. A list filtered to nothing, or not read that far, has no row under the cursor (`Grid::cursor_row`). A `first 10,000 rows` pill shows when there are more. The list of tables says which tables are paged (`Table::keyed`).

Consequences:

- (positive) Every source opens in the same grid and row page.
- (negative) The rows past the cap cannot be browsed; a filter or a sort runs over the source and can bring them in.

Alternatives considered:

- `OFFSET` pages over a view — rejected: each page runs the view again, and its order is not promised.

## Decision: a value past 1 MiB is shown in part and never copied in part

Context: a value can hold 64 MiB, and a copy that looks whole but is not misleads.

Decision: the grid reads a value whole up to 1 KiB, and the row page, `y`, and `Y` up to 1 MiB. The row page says how much of a longer value it shows. A copy of it is refused with its size, and a blob is never read: a row's JSON names its size (`{"blob_bytes": n}`) (plan-00034, D9). Every clipboard write is counted, so a worker's answer to an earlier copy is dropped, as is one its page stopped.

Consequences:

- (positive) A copied value or row is the stored one.
- (negative) A value past 1 MiB cannot be taken out through fmc.

Alternatives considered:

- Copying the first 1 MiB with a note — rejected: the note is lost where the text is pasted.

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

Decision: the list of tables, a table's grid, one row, and a table's schema are pages of one shown file (`app/database.rs`, `Shown::Database`), with a breadcrumb in the header. Backspace and `‹` go up one page, and from the list back to the file list. The cursor's table, and the cell in each table opened, are kept per database for the session (plan-00034, D11).

Consequences:

- (positive) The tree stays where it is, and one layout works at every width.
- (negative) Two tables are never side by side.
- (negative) The mouse does not place the SQL editor's caret or scroll its lines, and the compact bar has no SQL button, so a phone types `Q`. All three are deferred (owner, 2026-12-25).

Alternatives considered:

- A table list as a third pane — rejected: no room at 80 columns.
- Tables as rows of the file tree — rejected: the tree's file operations would apply to rows that are not files.

## Decision: tables are counted only while the reader has the focus

Context: a count reads a whole table, and a preview passes over many files.

Decision: a preview lists the tables and counts nothing. When the reader takes the focus on the list, one worker counts the tables in order, each on its own connection and for at most 2 s, and stops when the list, the focus, or the file is left. A view is never counted, since a view can be any query. An open table is counted with no time limit, and the count stops when its page is left (plan-00034, D10).

Consequences:

- (positive) Moving through files costs one short schema read each.
- (negative) A large table shows `–` in the list.

Alternatives considered:

- Counting every table at once — rejected: a busy machine, and in rollback-journal mode a long shared lock.

## Decision: a changed database is read again in place

Context: another program writes the database that shows, and fmc's own reads must not count as a change.

Decision: a file event for the database, its `-wal`, or its `-journal` asks for a check, and the poll asks for one each tick while file events are off. The check compares the identity, size, and time of the file and its `-wal`, and reads nothing when they are as before (`services/database.rs` `stamp`). When they differ, one job reads the list of tables, the shown schema, and the blocks of the grid, around the cursor's rowid (`app/database/refresh.rs`, `Database::around`). One refresh runs at a time and at most one waits, and a rollback database is read at most once a second, the last change after the burst ends. The cursor follows its row, and keeps its place number when the row is gone. The rows are counted at most every 5 s. A rollback database's count holds off the writer for as long as it runs, so there the next one also waits 100 times the last one's length (`reader/database/refresh.rs` `count_gap`), and `r` counts at once. A count the database may have moved past is written `~5,000,000`. Between counts the place number stays, except at the table's start, where the rows before the cursor settle it. A filtered or sorted list and a held source keep their rows and take a `changed` pill until `r`. A lock error keeps what shows and reads again after 1 s. The `-journal` events were approved by the owner against the plan's first text (2026-12-25). Any other error, a database moved or deleted among them, keeps what shows and says so in the footer, and the next read that works takes that message back (plan-00034, D12).

Consequences:

- (positive) An open table follows a writer, and an event with no write behind it costs two `stat` calls.
- (negative) With a rollback journal a refresh holds a shared lock. In the writer test (100 commits a second, no busy timeout on the writer) 0 to 2 of 500 commits failed with `database is locked`; in WAL mode none did. On 5,000,000 rows a count still fails the commits made while it runs, but it now runs at most for about a hundredth of the time.
- (negative) Between counts the row numbers away from the table's start can be off.
- (negative) macOS reports writes to a `-wal` that stays open only now and then, so a busy writer's table is read about once a second there.

Alternatives considered:

- A refresh for each batch of events in rollback mode — rejected: up to 14 of 500 commits failed.
- Ignoring `-journal` events — rejected: macOS reports no write to a database another program keeps open, so a rollback database would not refresh until that program closed it.
- Rebuilding a filter or a sort on each event — rejected: a busy writer would keep a core at work.
- Keeping one connection and watching `data_version` — rejected with D5: an open snapshot blocks checkpoints.

## Decision: a user's query runs only when asked, as one guarded job

Context: the SQL page runs text the user writes against a file fmc must not change. A query can be endless or very large, and a statement kept from before, or a pasted one, must not run by itself.

Decision: `Q` opens the page and only `Ctrl+s` and `r` run it; opening a database, a paste, and a file change run nothing. The text runs through the same connection guards as every read (`services/database.rs` `Database::query`): one statement, with text after it or a NUL refused, and `readonly()` asked beside the authorizer. Its rows are held as a source without a key, with each value whole up to 1 MiB and a row's values to 64 MiB together. A filter or a sort runs the statement again inside a `WITH` clause whose columns are named by their places, so repeated names do not clash, and whose own name does not appear in the statement, so it hides no table the statement reads. SQLite's heap is capped at 256 MiB, and a table's sort that meets it says the same as a query does. A query's rows are read one past the cap and no further. The job stops through the progress handler when the page is left, the view is closed, or the query runs again (plan-00034, D4, D8, O3). An error belongs to the text that ran: an edit takes it away, as does an answer that arrives for a text already changed, and a page without rows offers no row action. While the editor has the keys the result marks no row, so one place looks ready for typing (owner, 2026-12-25).

Consequences:

- (positive) An endless query, with rows or with none, stops with the page.
- (negative) A sort or a grouping that needs more than 256 MiB fails with a message. The cap is SQLite's for the whole process, and the owner kept it (2026-12-25).
- (negative) One long step, such as a bare `count(*)` or a single function call, is not interrupted until it ends.
- (negative) A result of `PRAGMA` or `EXPLAIN` cannot be filtered or sorted, since it cannot stand in a `WITH` clause; the error shows in its place.
- (negative) A query that runs on a rollback database keeps its shared lock, so another program's commit waits or fails until it ends or the page is left.

Alternatives considered:

- Several statements in one run — rejected: one grid shows one result.
- Paging a result with `LIMIT` and `OFFSET` — rejected: each page would run the query again.
- Running again when the database changes — rejected: a heavy query would keep a core at work.
