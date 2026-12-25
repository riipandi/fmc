---
status: done
created: 2026-12-25T07:08:23+07:00
updated: 2026-12-25T15:25:00+07:00
phases:
    - id: 1
      title: The read-only database service
      status: done
      note: "A leftover -wal beside a rollback database takes immutable=1, a state D3's table had no row for. rtree virtual tables are refused by D4's authorizer. Release binary 91,463,040 bytes before; 93,450,480 bytes once phase 2 calls the service, 1,987,440 more, its own code included."
    - id: 2
      title: Overview, schema, and the database keys
      status: done
      note: "Only the keys whose pages exist are bound: Enter, Space, the grid keys, and the filter come with their phases. In the compact tier the bottom bar's Search becomes Schema or Tables, and a schema page drops the quiet badges."
    - id: 3
      title: The grid and the row page
      status: done
      note: "painter's review is the coordinator's, on captures of the live run. The position line is the grid's last line inside the pane, so it shows at every width. G before the table's count is in waits for it."
    - id: 4
      title: Filter and sort
      status: done
      note: "As in the folder table, Esc closes the filter's line and keeps the filter, and a second Esc clears it. Filter by this value filters every column by the cell's text. The list of tables filters by a part of the name in any case. On 5,000,000 rows: a text sort lists 1,000,000 rows in 2.7 s with the first at 2.6 s, a filter's first row shows at 2 ms, and a stop ends either within 5 ms."
    - id: 5
      title: File events
      status: done
      note: "A -journal event also asks for the check, against D12's text: macOS reports no write to a database another program keeps open. The check compares the stamps of the database and its -wal, so nothing is read unless one changed. Writer test, 500 commits at 100 a second with no busy timeout: WAL 0 locked, rollback journal 0 to 2 locked once it is read at most once a second."
    - id: 6
      title: The SQL page
      status: done
      note: "Its own modules, app/database/sql.rs and ui/database/sql.rs, with a small line editor rather than the bulk editor's box; no SQL highlighting. Ctrl+s and r run; SQLite's heap is capped at 256 MiB and a row's values at 64 MiB. One long step (a bare count, one function call) is not interrupted, a PRAGMA or EXPLAIN result cannot be filtered, and a running query holds a rollback database's lock. At 80 columns the footer has no room for the Q hint on the list and the grid; ? and Space name it."
    - id: 7
      title: Docs sync, ledger close, handover
      status: done
      note: "Before the sweep, a header read was found to drop a running job's lock (issue-00018, resolved). A database's readers now share one descriptor, and an answer read while the file changed is refused."
    - id: 8
      title: Final validation
      status: done
      note: "just verify (1478 tests, 3 skipped) and the Linux type check pass. On 5,000,000 rows, warm, release: a block reads in 0.5 ms (3 ms the first), a far jump to row 4,900,000 takes 168 ms (415 ms the first), a filter's first row shows in 1.5 ms, and a stop ends a count, a sort, or a filter within 6 ms. A text sort shows nothing until SQLite has sorted, 2.2 to 2.7 s, over the 50 ms the matrix asks of first rows. Live at 140x40, 80x24, and 40x24 in the dark and the light palette, colours read from the captured escape codes. y and Y were left to the tests, since they write the system clipboard."
---

## Open SQLite databases in the reader: tables, rows, and one query, without writing a byte

### Objective

The owner opened the SQLite half of RI-5 (`roadmap-00002-database-viewer.md`) on 2026-12-25 and asked for the best developer and user experience. After this plan, a SQLite file opens in the reader pane as a list of its tables, then as a grid that stays quick on millions of rows, with a page for one row, the schema, a filter, a sort, and a read-only query. fmc never changes the database and never leaves a file beside it.

Ships in 0.21.0: every new item ends its doc comment with `Since v0.21.0.`.

### Current state (verified in the tree, 2026-12-25)

- **A database shows the binary notice.** `src/services/fs.rs:118` `read` decodes the capped bytes, and a NUL gives `Refusal::Binary` (`src/reader/document.rs:65-68`), so the reader shows size, `o`, `X`, and `t` (`src/app/reader.rs:249` `show_binary`).
- **The open result and the shown state are two enums.** `Opened` (`src/services/fs.rs:24`) is matched in `src/app/tree.rs:282-287` and `src/app/preview.rs`; `Shown` (`src/app/reader.rs:24`) holds what the pane draws.
- **Two views already draw their own rows.** The hex view keeps a block cache and a `Stop` flag that cancels its search when dropped (`src/app/hex.rs:23,272`); the folder table has columns, a details block, a filter line, and a context menu (`src/app/folder.rs`, `src/ui/folder.rs:319`).
- **Workers answer with events.** `services::spawn` and `services::stream` (`src/services/mod.rs:223,234`) send an `Event`; an answer for an older request is dropped by its counter.
- **File events re-read a text document only.** `src/app/watch.rs:105` `changed` compares paths with `poll::open_document` (`src/app/poll.rs:97`).
- **A defect: `keymap.json` cannot name `table`.** `Context::from_name` (`src/keys/bindings.rs:42-45`) leaves `Table` out of its list, so a user binding for the folder table is rejected. Phase 2 fixes it, since it adds a context to the same list.
- **SQL highlighting exists.** The `sql` grammar is registered (`src/ui/syntax/mod.rs:100`), and `src/ui/editor.rs` is a multi-line editor whose `Ctrl+s` accepts.
- **Research.** `research/sqlite-viewer-spike.md` holds the measurements this plan cites; `research/sqltui-study.md` section 11 holds the feature reference (ideas only, GPL-3.0).

### What the user sees

The overview, on Enter or as a preview. The counts arrive one by one:

```text
│ library.db                                  SQLite · read-only │
│────────────────────────────────────────────────────────────────│
│  Name                 Kind     Columns        Rows             │
│▎ books                table          6   5,000,000             │
│  loans                table          4      12,408             │
│  search               virtual        2           …             │
│  overdue              view           3           –             │
│                                                                │
│  4 tables and views · 892 MB        Enter rows   m schema      │
```

The grid. The header stays, the cell under the cursor is marked, and the details line shows its whole type and size:

```text
│ library.db › books                          SQLite · read-only │
│────────────────────────────────────────────────────────────────│
│       # │ id  │ title                   │ house      │  score   │
│     119 │ 119 │ Advanced Potion-Making  │ Slytherin  │    9.5   │
│ ▎   120 │ 120 │ Magical Theory          │ Ravenclaw  │ [  8.0 ] │
│     121 │ 121 │ Hogwarts: A History     │ NULL       │    7.25  │
│────────────────────────────────────────────────────────────────│
│ score  REAL  8 bytes   8.0                                     │
│ row 120 of 5,000,000                f filter   , sort   Q SQL  │
```

One row, on Enter. This is the answer for wide tables and for a phone, where a grid shows two columns:

```text
│ library.db › books › 120                    SQLite · read-only │
│────────────────────────────────────────────────────────────────│
│ id      INTEGER   120                                          │
│▎title   TEXT      Magical Theory                               │
│ house   TEXT      Ravenclaw                                    │
│ cover   BLOB      <blob 1.2 MB>                                │
│                                                                │
│ [ ] previous, next row      y copy value      Y copy as JSON   │
```

### Decisions

D1 to D12 are accepted, and O1 to O3 are answered as recommended (owner, 2026-12-25: run every phase in order).

- **D1: `rusqlite` =0.44.0, `default-features = false`, with `bundled`, `hooks`, and `limits`.** SQLite itself reads the file, so every valid file opens, on every machine. Cost: about 1.9 MB on an 83 MiB binary, a C compile of about 20 s on a clean build, and seven new packages at most. Rejected: `turso` — a pre-1.0 rewrite. Rejected: `sqlx` — async, and heavy for local reads. Rejected: the `sqlite3` command — missing on some machines, and its output has to be parsed.

- **D2: a database is found by its content.** The first 16 bytes are `SQLite format 3\0`, whatever the extension, so `.db`, `.sqlite`, `.gpkg`, and a file without an extension all open. An empty or encrypted file keeps today's result. `X` and `t` still open the bytes. Rejected: an extension list — `.db` is used by other formats, and many databases have other names.

- **D3: the way to open is chosen for each job, from the header and the sidecar files.** This is the rule that keeps the folder untouched (spike, section 3):

  | State | Open with |
  | --- | --- |
  | Rollback journal (header bytes 18 and 19 are not 2) | `mode=ro` |
  | WAL, `-wal` missing or empty | `immutable=1` |
  | WAL, `-wal` and `-shm` present | `mode=ro&readonly_shm=1` |
  | WAL, `-wal` with content, no `-shm` | `immutable=1`, and a `WAL not read` pill |
  | Hot journal, locked, or damaged | No data: a notice with SQLite's reason, and `r` tries again |

  **Amendment, approved by the owner 2026-12-25.** The table has no row for a `-wal` with content beside a rollback database. Such a log is a leftover: `mode=ro` read it in place of the database and created `-shm`. It takes `immutable=1` and the `WAL not read` pill, as built in phase 1.

  When an open or a read fails because the sidecar files changed in between, the job classifies once more, then reports the error. The path is percent-encoded byte by byte, because the open is by URI. Cost: a database with a leftover WAL and no `-shm` shows its last checkpoint, and says so. Rejected: `mode=ro` for all — it leaves `-shm` and `-wal` beside the file. Rejected: `immutable=1` for all — it misses a live writer's rows. Rejected: copying the database first — slow and large.

- **D4: a read-only connection is not trusted to be read-only.** `VACUUM INTO` writes a file on one (spike, section 4). Each connection turns on `DEFENSIVE`, turns off `TRUSTED_SCHEMA`, sets `temp_store=MEMORY` so a sort leaves no temporary file, limits a value and a statement's length, and then installs an authorizer that allows only `Select`, `Read`, `Function` (except `load_extension`), `Recursive`, and a named list of schema pragmas. Cost: a query with another pragma is refused with a message.

- **D5: one short connection per worker job.** Opening costs about 0.1 ms, so nothing is held between jobs: no lock stays on the user's database, and no thread waits. Each job carries a generation and a `Stop` flag that a progress handler reads, so leaving a page cancels its work. Rejected: one connection for the open file, as the study suggests — in WAL mode an open snapshot blocks checkpoints, and it would need a thread that owns it.

- **D6: rows are read in blocks of 256, by key.** A block next to a known one starts after its last rowid; the end is read in descending order; only a far jump (`120G`, a drag of the scrollbar) uses `OFFSET`, which took 171 ms at row 4,900,000. The cache keeps 16 blocks. While a block is on its way the grid keeps its place and draws dim dots; keys never wait. Rejected: `LIMIT … OFFSET` for each page — slower with depth, and rows shift when the table changes.

- **D7: a sort or a filter first builds a list of rowids, then reads rows by rowid.** On five million rows the list took 1.2 to 4.3 s once, and each page then 1 to 2 ms, where a sorted `OFFSET` took 27.7 s for one page. The first hits of a filter show while the list grows. The list stops at 1,000,000 rows (8 MB, and a 56 MB peak while sorting), and the footer says `first 1,000,000`. Rejected: sorting only the rows on screen — it looks like a sorted table and is not one.

- **D8: a source without a usable rowid is held in memory, up to 10,000 rows or 64 MiB.** This covers views, `WITHOUT ROWID` tables, virtual tables, tables whose columns hide all three rowid names, and query results. A pill says `first 10,000 rows`. Filter and sort run in SQL over the source, so they cover all rows and hold the first 10,000 of the answer.

- **D9: a large value costs nothing until it is asked for.** The grid reads a value whole only up to 1 KiB, else its first characters, its type, and its size. The row page and `y` read up to 1 MiB; past that, the page says how much it shows, and `y` refuses with the size rather than copying a cut value. Text goes through `display_text` (`src/text.rs:6`), so a stored escape sequence cannot reach the terminal.

- **D10: counting is lazy.** A preview of a database lists the tables and counts nothing. When the reader takes the focus, one worker counts the tables in order, at most 2 s each; a table past that shows `–`. Views are never counted, since a view can be any query. Opening a table counts it without that limit, cancelled on leaving, and until then the footer says `row 120`.

- **D11: the pages live in the reader pane.** Overview, grid, row, schema, and SQL are pages of one shown file, with a breadcrumb in the header; the tree stays where it is, and one pane works on a phone. Backspace goes up one page, and so does `‹` in the compact tier; from the overview it goes back to the list. The table, the cell, the filter, and the sort of each database are kept for the session. Rejected: a table list as a third pane — no room at 80 columns. Rejected: tables as rows of the file tree — the tree's file operations would then apply to rows that are not files.

- **D12: a changed database refreshes in place.** An event for the file or its `-wal` re-reads the visible blocks and keeps the cursor on its rowid; `-shm` and `-journal` are ignored. One refresh runs at a time and at most one waits. The count is repeated at most every 5 s. A built sort or filter list is not rebuilt: a `changed` pill shows, and `r` rebuilds it. Rejected: rebuilding on each event — a busy writer would keep a core at work.

  **Amendment, approved by the owner 2026-12-25.** A `-journal` event also asks for a check, and the check reads nothing unless the database or its `-wal` changed. With the event ignored, a rollback database that another program keeps open never refreshed on macOS, which reports no write to it until it is closed.

  **Amendment, 2026-12-25.** On a rollback database the next automatic count also waits 100 times the length of the last one, with 5 s as the floor, and a count the database may have moved past is written `~5,000,000`. `r` counts at once. A count holds off the writer's commit for as long as it runs, so this keeps about a hundredth of the time for counting.

#### Decided after the review (owner, 2026-12-25)

- The D3 and D12 amendments above are approved.
- A table's own sort keeps SQLite's 256 MiB cap and says that the cap was met.
- While the SQL editor has the keys, the result marks no row: no accent bar, row shade, or bracketed cell. They return when the editor loses the keys.
- Placing the caret with the mouse, scrolling the editor with the wheel, and a SQL button on the compact bar are deferred (`roadmap-00002-database-viewer.md`, RI-23).
- An `rtree` table keeps `–` for its count.

#### Limits the plan accepts

- In rollback-journal mode a read holds a shared lock, so a long count, sort, or query can delay another program's commit. Jobs are short, cancelled on leaving, and never idle on a lock; the limit goes in `docs/usage.md`.
- While an open rollback database is written, it is read again at most once a second. With a writer that waits for no lock, 0, 0, and 2 of 500 commits failed on a table of 1,700 rows (9 to 10 reads in 5 s; 0, 1, and 3 with no pace, and up to 14 on a busier machine). On 5,000,000 rows a count fails the commits made while it runs. With a count at most every 5 s, one of 0.15 to 0.45 s, the writer lost 36, 36, and 15 of 500 commits, 94 of 3,000 with the cursor on the first row, and 209 of 3,000 with it on the last. With the next count waiting 100 times the last one's length it lost 19, 7, and 13 of 500 after 90 s of quiet, 12, 8, and 8 of 500 back to back, 34 of 3,000 on the first row, and 37 of 3,000 on the last (release builds, a writer every 20 ms with no busy timeout). The count that follows a quiet spell costs what it did.
- With `immutable=1`, a program that starts writing during a job can make that one read wrong or fail. The file event that follows reads again.
- Locks on a network share were not tested.
- A read whose lock was dropped all the same is compared with the file and refused. Two cases pass: a WAL writer that keeps its log when it closes, with no size limit, and on Linux a same-size write within one coarse clock tick. On a WAL database's `-shm`, a close by the text view, a copy, the changes screen, or the finder's search drops a running job's lock and nothing compares it (`architecture/database.md`, "a file has one shared descriptor").
- One rare race leaves a file behind: the writing program closes, and removes its `-wal` and `-shm`, after fmc has seen them and before fmc opens the database. SQLite then creates an empty `-wal`. fmc opens the database again and reads it; the empty file holds no data.
- A second one, **awaiting the owner's word** (2026-12-25): the way to open is chosen from what was read before the open. fmc checks after the open that the path names the same file, so a file renamed over it is not read. A file swapped in and back within the open, or a program that switches the same file to WAL between the header read and SQLite's first read, is opened as `mode=ro`, which may create `-shm` and `-wal` beside it.
- An `rtree` virtual table cannot be read, since D4's authorizer refuses the writes its module prepares. The other tables of the file read as usual.

#### Owner questions, all answered yes (owner, 2026-12-25)

- **O1: approve `rusqlite` =0.44.0 (D1)?** Recommended: yes. Without it there is no viewer.
- **O2: approve the `database` context and its keys (below)?** Recommended: yes. Users learn them, so a later change is expensive.
- **O3: include the SQL page (phase 6)?** Recommended: yes. It answers what a filter cannot (joins, groups), and it is a phase of its own, so leaving it out changes nothing else.

### Keys

The context `database` is tried before the reader's keys, as `table` is. New actions are named in `keymap.json` style.

| Key | Page | Does | Action |
| --- | --- | --- | --- |
| `j` `k` `J` `K` `g` `G` `120G`, page and half-page keys | All | Move, as in the folder table | existing |
| `h` `l` `←` `→` | Grid | One column left or right | `column_previous`, `column_next` |
| `H` `L` | Grid | Five columns | `column_previous_five`, `column_next_five` |
| `Enter` | Overview, grid | Open the table, then the row | `toggle` |
| `Backspace` `-` | All | Up one page | `database_back` |
| `[` `]` | Row | Previous and next row | `jump_previous`, `jump_next` |
| `f` `/` | Overview, grid | Filter: a name in the overview, any column in the grid; `Esc` clears it | `filter_table` |
| `, s` `, S` | Grid | Sort by this column, up or down | `sort_column`, `sort_column_desc` |
| `, n` | Grid | Back to the table's own order | `sort_none` |
| `y` | All | Copy the value, or the name in the overview | `copy` |
| `Y` | Grid, row | Copy the row as JSON | `copy_row` |
| `m` | All | Schema: columns, keys, indexes, and the `CREATE` text; `m` again returns | `toggle_markdown` |
| `r` | All | Read again | `reload` |
| `Q` | All | The SQL page | `open_query` |
| `Space` | All | The context menu with the actions of the page | `context_menu` |

`o`, `e`, `E`, `O`, `X`, `t`, `q`, `Tab`, and `Esc` keep what they do. In the grid a click selects a cell, a second click opens the row, a click on a header sorts, and a drag of the scrollbar jumps. The footer and `?` list the keys of the page that shows.

A JSON row keeps numbers as numbers and `NULL` as `null`; a blob becomes `{"blob_bytes": 1234}`, and the copy's notice says so.

### Shape and enforcement points

| What | Where | The record |
| --- | --- | --- |
| Pure rules: header test, open mode from the sidecar state, identifier quoting, page and filter SQL, cell formatting, column widths, row as JSON | `src/reader/database.rs`, `src/reader/database_tests.rs` | No I/O and no `rusqlite` type |
| Connection, guards, jobs | `src/services/database.rs`, `src/services/database_tests.rs` | The only module that names `rusqlite` |
| State, pages, keys, refresh | `src/app/database.rs`, `src/app/database_tests.rs` | One `Event::Database { path, generation, answer }` |
| Drawing | `src/ui/database.rs`, `src/ui/database_tests.rs` | Only visible rows are painted |
| No write and no sidecar file | `rules.md`, "Writes" | D3 and D4: a change to the open rule needs the folder test |
| The approved crate | `rules.md`, "Dependencies" | O1 |
| Traps: rowid aliases, `VACUUM INTO`, `readonly_shm`, URI encoding | `rust.md` | One bullet each |
| The reasoning | `architecture/database.md`, titles in `architecture.md` | D1, D3 to D8, D11, D12 |
| A live-run database | `scripts/demo-database.sh` | Hogwarts and Langdon data; one million rows on request |

Test databases are built in temporary folders by `rusqlite`; none is committed.

### Execution rules

- **Atomic commit per phase** is authorized by the owner's go-ahead for that phase, with the message named there. The last phase's go-ahead covers the closing commit. Nothing is pushed unless asked.
- **The owner's go-ahead covers all phases, in order** (2026-12-25). An executor stops only for a choice this plan does not settle.
- **The dependency upgrade lands first** (branch `chore/update-dependencies`), so `Cargo.lock` is resolved once.
- **No other dependency, no settings key, and no write** is added by this plan.
- **Each phase updates the docs of what it adds** in the same commit; phase 7 is the sweep.
- **Per-phase validation runs before each commit.** A phase that draws or takes keys also gets a live run in a Rex tab with a scratch `XDG_CONFIG_HOME`.
- **`security-review` runs on phases 1 and 6**, since they read untrusted files and run a user's text as SQL. `painter` reviews phase 3 on screenshots at 40, 80, and 140 columns.

### Phases

1. **The read-only database service** — the dependency, `src/reader/database.rs`, and `src/services/database.rs`: header test, open rule (D3), guards (D4), schema, blocks by key, far jump, end, count, value read, cancel. Validation: `cargo test database`; for each state in D3 a test compares the folder's names, sizes, and bytes before and after, with the WAL writer in a separate process; `VACUUM INTO`, `ATTACH`, `load_extension`, and a write are each refused; `cargo deny check`; the Linux type check from `AGENTS.md`; the release binary's size before and after, recorded here. Undo: remove the two modules and the dependency; nothing calls them yet. _Commit: `feat(database): read SQLite files without writing beside them`._
2. **Overview, schema, and the database keys** — `Opened::Database`, `Shown::Database`, both callers in `tree.rs` and `preview.rs`, the overview with lazy counts, the schema page, the `database` context, and `Context::from_name` for `database` and `table`. Validation: `cargo test database keys`; a test that every `Context` survives `from_name(name())`; a test that a preview sends no count job and that leaving cancels one; a live run at 80x24 and 40x24. _Commit: `feat(database): list a database's tables and show their schema`._
3. **The grid and the row page** — cells, cursor, sticky header, column widths from the blocks on screen (4 to 40 columns; a width only grows while the table is open, and the rowid column is sized from the last rowid), details, row page, copy, mouse, and context menu. Validation: `cargo test database`; tests for `NULL`, blob, multi-line text, wide characters, an escape sequence in a value, an empty table, a table with 200 columns, and a table whose columns hide the rowid; a live run on five million rows in which `G`, `g`, and `2500000G` land on the right row; `painter`'s review. _Commit: `feat(database): browse rows in a grid and one row on its own page`._
4. **Filter and sort** — the rowid list, its streaming, its cap, and the held sources of D8. Validation: `cargo test database`; `%`, `_`, `\`, and `'` in a filter match themselves; a sort with equal values and `NULL` keeps a stable order; the cap shows its pill; a key press during a five-million-row sort moves the cursor on the next frame, live. _Commit: `feat(database): filter and sort a table`._
5. **File events** — D12 in `watch.rs` and `poll.rs`. Validation: `cargo test database watch poll`; a writer process inserts 100 times a second for 5 s: one refresh runs at a time, the cursor stays on its rowid, and the folder holds no file fmc made; a dropped table goes back to the overview with a notice. _Commit: `feat(database): refresh an open database when it changes`._
6. **The SQL page** (O3) — the existing editor above the grid, `Ctrl+s` runs one statement, `Esc` leaves the editor and then the page, and the text is kept for the session. A second `Esc`, or leaving the page, cancels a running query; SQLite's own message shows for an error. Validation: `cargo test database`; each write statement, two statements in one text, and an endless recursive query are covered (refused, refused, cancelled); `security-review`. _Commit: `feat(database): run a read-only query`._
7. **Docs sync, ledger close, handover** — `docs/usage.md`, `docs/keymaps.md` (also the `table` context), `README.md`, `DESIGN.md`, `PRODUCT.md` if its scope names file kinds, `CHANGELOG.md`, `shape.md`, `rules.md`, `rust.md`, `architecture/database.md`; RI-5 records the SQLite half as landed and keeps DuckDB parked; this plan moves to `archive/`; the handover is written. Validation: each documented key pressed once in a live run; `rumdl fmt --check .`; the index rows match the tree. _Commit: `docs: document the SQLite viewer and close plan-00034`._
8. **Final validation** — the matrix below on the tree as it stands. _Commit: none when green._

### Test matrix

| What | How | Green |
| --- | --- | --- |
| Gates | `just verify` | Exit 0 |
| Linux build | `cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17` | No `error[E…]` |
| Nothing written | The folder comparison for each state in D3 | Same names, sizes, and bytes |
| Guards | Tests for `VACUUM INTO`, `ATTACH`, `load_extension`, and writes | All refused |
| Speed, 5,000,000 rows, warm | A timing test marked `ignored` | First rows under 50 ms, next block under 20 ms, a far jump under 500 ms |
| Cancel | Leaving during a count, a sort, and an endless query | The worker ends within 100 ms |
| Damaged files | Truncated file, random bytes after the header, a wrong page size | A notice, no panic |
| Live | A Rex tab at 140x40, 80x24, and 40x24, dark and light | The three pages above, no cut footer |
| Phone and real terminal | The owner | Taps select, open, and go back |
| E2E | n/a: the repository has no such harness; the live runs cover it | — |

### Out of scope

- **DuckDB** — it stays parked in RI-5: its C++ build was not measured, and it needs its own decision.
- **Any write**: editing a cell, `INSERT`, `VACUUM`. The owner opens writes phase by phase.
- **Export to a file** — a write too. Copying a value or a row covers the small case.
- **Autocomplete and several statements in one run** — both are in the study; they wait until the SQL page is used enough to ask for them.
- **Encrypted databases (SQLCipher)** — another crate and a password prompt.
- **A search inside a cell's text** — the filter finds the row, and the row page shows the value.
