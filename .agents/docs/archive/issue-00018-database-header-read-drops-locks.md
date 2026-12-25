---
status: resolved
created: 2026-12-25T13:20:49+07:00
updated: 2026-12-25T15:20:00+07:00
summary: "fmc's own header reads drop the locks a running database job holds, so a rollback database written meanwhile can be read torn and the mixed rows can stay on screen until r."
count: 1
---

# A header read drops another job's lock on a database

## Mixed old and new rows can stay on screen until `r`

- status: resolved (2026-12-25)
  area: the database viewer (`src/services/database/opening.rs` `probe`, `src/services/fs.rs` `File::open` of the first bytes)
  summary: POSIX locks belong to the process, so closing any descriptor of a file drops every lock the process holds on it. Each job reads the header through its own `File` and closes it. A second job on the same database, a count beside a page read for one, therefore unlocks the first. Another program's commit then succeeds mid-read on a rollback database (WAL reads are held by locks on `-shm`). A held source, a query's result, and a filtered or sorted list keep their rows until `r`, marked only by the `changed` pill, and a value copied from them carries no mark. A table paged by rowid is read again by the next refresh. fmc writes nothing, so the database is not harmed.
  plan: plan-00034
  evidence: `72902e9` and `9074504`. A database's readers share one descriptor per file (`services/database/held.rs`), and an answer read while the file changed is refused. `services::database::tests::locks::a_job_that_ends_beside_another_leaves_the_others_lock` fails without the shared descriptor. What still passes is in `architecture/database.md`, "a file has one shared descriptor".
  note: measured 2026-12-25 with a scratch test and `/usr/bin/sqlite3` as the writer. With one job mid-statement the writer got `database is locked`; after a second job's `probe` the same write succeeded, and the first statement, over 60,000 rows, returned 19 old and 59,981 new. The `shortcut:` comment in `probe` has named the lock drop since phase 1 (`2bd97fd`). That the other closers (the first-bytes read, the hex view, the finder's content search) drop it too is from reading the code, not tested.
