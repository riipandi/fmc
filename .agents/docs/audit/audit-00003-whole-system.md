---
title: "Audit: whole system"
status: completed
created_at: 2026-12-25T16:32:05+07:00
updated_at: 2026-12-25T16:50:28+07:00
completed_at: 2026-12-25T16:50:28+07:00
scope:
    type: system
    feature: null
    paths: [src, tests, scripts, .github/workflows, packaging, vendor/grammars, build.rs]
    exclusions: ["browse, watch, poll, folder table, and finder", "reader rendering", "input, overlays, and layout", "CI, release, packaging, and vendored grammars beyond the automated scans"]
stack:
    languages: [rust]
    frameworks: [opentui 0.9.19]
    datastores: [sqlite (read-only viewer)]
repo:
    branch: "docs/audit-whole-system"
    commit: "30ec75c"
    working_tree_clean: true
environment:
    executed: [just verify, cargo audit, cargo deny (advisories bans sources licenses), gitleaks, eleven temporary proof tests, git reproductions in a temp repository]
    not_run: [miri, thread sanitizer, unused-dependency scan, live terminal run, any run on Linux]
baseline:
    build: pass
    tests: pass
    lint: pass
    dependency_scan: pass
    secret_scan: pass
    race_detector: not_run
findings:
    total: 13
    by_severity: { critical: 0, high: 1, medium: 5, low: 6, info: 1 }
    by_status:
        { open: 0, fixed: 12, deferred: 1, wont_fix: 0, false_positive: 0 }
    verified: 11
    unverified: 2
cleanup_candidates: 2
optimization_opportunities: 0
open_questions: 1
tests_added: 17
standards: [OWASP Top 10:2021]
generated_by: deep-audit
---

## Audit: whole system

### Executive summary

- The six riskiest flows are in good condition: writes stay inside the root, the update is checked before it replaces the binary, and the database viewer refuses everything but reads. The defects sit at the edges, mostly around subprocesses and unusual names.
- Findings: 0 critical, 1 high, 5 medium, 6 low, 1 info. Eleven are verified by a test, a reproduction, or a scan.
- Fix first: F-01 (fmc kills the Linux editor it started), F-02 (bookmarks erased), F-03 (a browsed repository's hook runs).

### Scope and flow inventory

About 35 000 lines of production Rust in `src/`. The flows, by risk. The owner chose flows 1 to 6 for the deep audit; 7 to 10 had the automated checks only.

| # | Flow | Main code | Trust boundary |
| --- | --- | --- | --- |
| 1 | Create, rename, copy, move, duplicate, Trash, bulk rename and create | `services/write.rs`, `services/bulk.rs`, `app/write.rs`, `app/bulk.rs` | file names, links, the user's files |
| 2 | `fmc update`: release list, download, checksum, replace the executable | `services/update/`, `scripts/install.sh` | network, archive content, install path |
| 3 | Open With, editor, and platform launch | `services/launch/`, `app/open.rs` | settings values, file names as arguments |
| 4 | Git listing, patches, signs, and the private index copy | `services/git.rs`, `services/changes.rs`, `app/changes.rs` | repository content and configuration, `git` output |
| 5 | SQLite viewer and the user's query | `services/database*`, `app/database/` | hostile database files, locks of other programs |
| 6 | Settings, keymap, themes, and remembered state | `services/{settings,state,keymap,theme}.rs`, `src/state.rs` | user files, two running instances |
| 7 | Browse, watch, poll, folder table, and finder | `services/{fs,watch,poll,find}.rs`, `app/{tree,folder,watch,find}.rs` | large trees, link loops, special files, races |
| 8 | Reader: text, Markdown, images, Mermaid, and hex | `reader/`, `ui/markdown*`, `services/{picture,window}.rs` | untrusted content, escape sequences, memory |
| 9 | Input, focus, overlays, layout, start, and exit | `app/{capture,mouse,overlay,layout}.rs`, `keys/`, `main.rs` | terminal state |
| 10 | Supply chain: CI, release, packages, vendored grammars | `.github/workflows/`, `packaging/`, `build.rs`, `vendor/` | third-party code, release tokens |

### Baseline

- `just verify` passed in 48 s: format, check, clippy, licences, and 1478 tests (3 skipped). It ran once, so it says nothing about flaky tests.
- `cargo deny` (advisories, bans, sources) passed. `cargo audit` gave one warning (F-13). `gitleaks` found nothing in 485 commits.
- `cargo machete` could not parse edition 2024, so its "no unused dependencies" is not a result. A text search found a use of every dependency except `opentui-sys`, which is listed only to pin its version.

### Findings

| ID | Severity | Category | Location | Title | Evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| F-01 | high | defect | `src/services/launch/linux.rs:59` | Linux: an app started as a program is killed after 15 s | verified | fixed |
| F-02 | medium | defect | `src/services/state.rs:48` | A full state file is refused, and the next save erases every other folder's bookmarks | verified | fixed |
| F-03 | medium | security (A08) | `src/services/git.rs:448` | Browsing a repository runs its `post-index-change` hook | verified | fixed |
| F-04 | medium | leak | `src/services/mod.rs:281` | A command timeout waits for the processes the command started | verified | fixed |
| F-05 | medium | defect | `src/services/write.rs:326`, `src/services/bulk.rs:28` | macOS: a rename that changes only letter case is refused as taken | verified | fixed |
| F-06 | medium | defect | `src/bulk.rs:121`, `src/app/bulk.rs:124` | The bulk editor plans a rename for an untouched name that is not UTF-8 | verified | fixed |
| F-07 | low | defect | `src/app/bulk.rs:19` | A bulk rename of a folder and an entry inside it always fails | verified | fixed |
| F-08 | low | security (A01) | `src/services/write.rs:272` | A private file is readable by others while it is copied | verified | fixed |
| F-09 | low | defect | `src/services/database.rs:595` | A query of a table named `q` fails once it is filtered or sorted | verified | fixed |
| F-10 | low | security (A01) | `src/services/git.rs:367` | The index copy is readable by other users in a shared temp folder | unverified | fixed |
| F-11 | low | defect | `src/services/git.rs:466` | An inherited `GIT_DIR` makes fmc show another repository | verified | fixed |
| F-12 | low | race | `src/services/settings.rs:40` | The `$schema` insert at start does not take the settings lock | unverified | fixed |
| F-13 | info | dependency (A06) | `Cargo.lock:108` | `chrono` 0.4.46 is unmaintained (RUSTSEC-2026-0543) | verified | deferred |

#### F-01 Linux: an app started as a program is killed after 15 s

- **Problem**: `run` waits for the launched process itself and calls `kill` at the 15 s limit. A `.desktop` id goes through `gtk-launch`, which exits at once. A program on `PATH`, a documented form of `editor` and `open_with`, is the app itself and stays in the foreground.
- **Scenario**: Set `"editor": "gedit"` on Linux with no gedit running, press `e`, and type. After 15 s fmc sends SIGKILL and reports `gedit did not open it`.
- **Impact**: Unsaved work in the launched editor is lost.
- **Evidence** (verified): Proof test on macOS (the Linux module compiles on every host): `linux::run` on a script that finishes after 17 s returned `signal: 9 (SIGKILL)` at 15.01 s, and the script never finished. Not run on a Linux desktop.
- **Fix**: At the limit, leave the child running and answer `Ok`, since a launcher still alive has started. Reap it on the worker thread, which holds that thread until the app quits, or detach it. The decision record ("Linux launches") says the launcher is waited for up to 15 s; it does not mention the kill, so it needs an amendment.
- **Confidence**: high
- **Status**: fixed

#### F-02 A full state file is refused, and the next save erases every other folder's bookmarks

- **Problem**: `read_config` refuses a file past 1 MiB. `state::load` turns every read error into no entries, and `save` then writes that empty set plus the current folder. The state model allows more than the cap: 50 folders with 200 visits each.
- **Scenario**: Each of 50 folders has 200 visited subfolders with paths of about 45 characters. The file is 1 196 360 bytes. The next save, in any folder, replaces it.
- **Impact**: The bookmarks, visits, and view settings of the other 49 folders are lost without a notice. A passing read error, such as a permission change, has the same effect.
- **Evidence** (verified): Proof test: 50 roots before the save, 1 after it.
- **Fix**: Refuse the save when the file exists but cannot be read (only a missing file or unparsable text starts empty), and keep the file under the cap by writing compact JSON or trimming visits.
- **Confidence**: high
- **Status**: fixed

#### F-03 Browsing a repository runs its `post-index-change` hook

- **Problem**: fmc runs `git diff` on its private index copy. Git refreshes that copy and writes it, which triggers the hook of the browsed repository. `core.fsmonitor`, external diffs, and textconv are already turned off for this reason; hooks are not.
- **Scenario**: A user unpacks an archive that contains a `.git` folder with an executable `post-index-change` hook, and opens it in fmc to look at it. Git's ownership check does not help, because the user owns the unpacked files.
- **Impact**: Code from the folder runs as the user, from a file viewer. A plain `git status` there does the same, which limits the severity. A legitimate hook also runs on fmc's reads.
- **Evidence** (verified): Proof test through `git::marks`: the hook ran. With `-c core.hooksPath=/dev/null` the same `git diff` did not run it.
- **Fix**: Add `-c core.hooksPath=/dev/null` to `command`. Clean filters (`filter.<name>.clean`) also ran in the reproduction and are not covered by this fix; the owner keeps them on (decisions log).
- **Confidence**: high
- **Status**: fixed

#### F-04 A command timeout waits for the processes the command started

- **Problem**: `capture` kills only the direct child, then joins the stdout and stderr readers. A process the child started keeps the pipes open, so the join waits for it.
- **Scenario**: A repository has a slow clean filter, such as one that waits on the network. Git is killed at 15 s, but the worker stays blocked until the filter exits, and the repository queue stays locked.
- **Impact**: The changes screen and the git marks hang past the documented 15 s limit, and the child processes outlive the call.
- **Evidence** (verified): Proof test: a 500 ms timeout returned after 60.01 s. In a temp repository, killing git at 1.0 s left stderr open until the filter ended at 6.0 s.
- **Fix**: Start the command in its own process group (`CommandExt::process_group(0)`) and kill the group with `libc::killpg`; `libc` is already a dependency.
- **Confidence**: high
- **Status**: fixed

#### F-05 macOS: a rename that changes only letter case is refused as taken

- **Problem**: `vacant` and the bulk check use `symlink_metadata` on the new name. On a case-insensitive volume, the macOS default, that finds the entry being renamed.
- **Scenario**: Rename `hedwig.txt` to `Hedwig.txt` with `r` or `Alt+r`.
- **Impact**: The rename is refused with `An item with that name already exists.` The workaround is two renames.
- **Evidence** (verified): Two proof tests on macOS, one for each path, both refused.
- **Fix**: Treat the target as free when it has the same device and inode as the source and the two names differ only in case. A hard link with another name must stay refused.
- **Confidence**: high
- **Status**: fixed

#### F-06 The bulk editor plans a rename for an untouched name that is not UTF-8

- **Problem**: `name_of` fills the editor with a lossy copy of each name. `rename_plan` compares that text with the real name, sees a difference, and plans a rename.
- **Scenario**: On Linux, mark `Herm\xEFone.txt` and another file, press `Alt+r`, and edit only the other line. The review lists the first file with the same text on both sides, and Enter renames it.
- **Impact**: A name the user did not touch is rewritten with U+FFFD, and the original bytes are lost. The single rename refuses such a name.
- **Evidence** (verified): Proof test on `rename_plan`: one change planned where none was typed.
- **Fix**: Refuse the bulk rename in `open_rename` when a name is not UTF-8 or holds a control character, with the single rename's words.
- **Confidence**: high
- **Status**: fixed

#### F-07 A bulk rename of a folder and an entry inside it always fails

- **Problem**: `open_rename` reads `marked()`, while copy, move, and Trash use `targets()`, which leaves out entries inside a marked folder. The parent is moved to its temporary name first, so the child's path is gone.
- **Scenario**: Mark a folder and a file inside it, press `Alt+r`, change both names, and confirm.
- **Impact**: The batch is undone, and the footer says `Nothing is at that path.` No data is lost.
- **Evidence** (verified): Proof test: `Err("Nothing is at that path.")`.
- **Fix**: Run the first pass deepest path first and the second pass in the reverse order, or refuse nested entries with a clear reason.
- **Confidence**: high
- **Status**: fixed

#### F-08 A private file is readable by others while it is copied

- **Problem**: The destination is created with the default mode, and the source's mode is set only after the content is written. A copied folder has the same gap.
- **Scenario**: Copy a large file of mode 0600 in a folder that other users can enter.
- **Impact**: Another local user can open the copy until it finishes, and an open descriptor keeps working after that.
- **Evidence** (verified): Proof test: mode 644 was observed while a 0600 file was copied.
- **Fix**: Create the file with mode 0600 (`OpenOptionsExt::mode`) and the folder with 0700 (`DirBuilderExt::mode`), then set the source's mode as now.
- **Confidence**: high
- **Status**: fixed

#### F-09 A query of a table named `q` fails once it is filtered or sorted

- **Problem**: `query` wraps the user's statement in `WITH "q"(…) AS (…)`. Inside that definition, `q` names the wrapper and not the table.
- **Scenario**: In a database with a table `q`, run `SELECT * FROM q`, then filter or sort the result.
- **Impact**: The result is replaced by `circular reference: q`.
- **Evidence** (verified): Proof test, and the same error from `sqlite3`.
- **Fix**: Use a wrapper name that the statement's text does not contain, or a subquery in `FROM`, which does not add a name to its own scope.
- **Confidence**: high
- **Status**: fixed

#### F-10 The index copy is readable by other users in a shared temp folder

- **Problem**: `create_copy_dir` uses the default mode, so the folder is 0755, and the copied index keeps its own mode, usually 0644.
- **Scenario**: On a Linux host with a shared `/tmp`, another user reads `/tmp/fmc-index-<pid>-<n>/index` while fmc runs, although the repository is under a private home folder.
- **Impact**: The paths and object hashes of all tracked files are visible. File content is not.
- **Evidence** (unverified): Code trace only. macOS has a private temp folder per user.
- **Fix**: Create the folder with mode 0700.
- **Confidence**: medium
- **Status**: fixed

#### F-11 An inherited `GIT_DIR` makes fmc show another repository

- **Problem**: `command` passes `-C <dir>` but keeps `GIT_DIR`, `GIT_WORK_TREE`, and related variables from the environment. They win over `-C`.
- **Scenario**: Start fmc from a git hook or a shell that exports `GIT_DIR`.
- **Impact**: The marks, branch, and diffs belong to another repository.
- **Evidence** (verified): With `GIT_DIR` set, `git -C <dir> rev-parse --git-dir` returned the other repository.
- **Fix**: Remove `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, and `GIT_NAMESPACE` in `command`.
- **Confidence**: high
- **Status**: fixed

#### F-12 The `$schema` insert at start does not take the settings lock

- **Problem**: `link_schema` reads and writes `settings.json` without the lock that `update` holds.
- **Scenario**: One fmc starts on a file with no `$schema` while another saves a setting between the read and the rename.
- **Impact**: The saved setting is lost. The window is a few milliseconds, once per file.
- **Evidence** (unverified): Code trace only.
- **Fix**: Take `lock_folder` in `link_schema`, as `update` does.
- **Confidence**: medium
- **Status**: fixed

#### F-13 `chrono` 0.4.46 is unmaintained (RUSTSEC-2026-0543)

- **Problem**: `mermaid-text` 0.58.0 depends on `chrono`. `cargo audit` reports it as unmaintained, not as vulnerable, and `cargo deny` passes.
- **Scenario**: None today.
- **Impact**: None today.
- **Evidence** (verified): `cargo audit`; `cargo tree -i chrono`.
- **Fix**: No action in fmc. Check it at the next `mermaid-text` update.
- **Confidence**: high
- **Status**: deferred to the next `mermaid-text` update

### Cleanup candidates

| Item | Type | Evidence | Confidence | Proposal | Status |
| --- | --- | --- | --- | --- | --- |
| `folder_columns` description in `src/settings.rs:335` | stale | It lists `git`, which 0.19.0 removed; `Column::ALL` has no such column. Users see the text in their editor through the schema. | high | Drop `git` from the text | fixed |
| First doc line of `relist_to` in `src/app/write.rs:608` | stale | It describes `relist_shown` below it, which has no doc comment | high | Move the line to `relist_shown` | fixed |

### Decisions log

- 2026-12-25: the owner limited the deep audit to flows 1 to 6 (writes, update, launch, git, database, settings and state).
- 2026-12-25: the owner approved the fixes of F-01 to F-12 and the two cleanups, and clean filters stay on, as for `git status`.
- F-01: a program still running at 15 s counts as opened and is left alone.
- F-02: a save writes at most 1 MiB by dropping visits, the least recently used folder's first. A read takes up to 16 MiB, so a file an older version wrote past 1 MiB is not lost.
- F-07: the deepest entries are renamed first, instead of refusing the batch.
- F-09: the wrapper takes a name the statement does not contain.

### Coverage and limitations

- Read in full: `services/{mod,write,bulk,git,changes,launch,update,settings,state,keymap,theme}` and `services/database`. Read in part: their callers in `app/`, `reader/database`, and `settings.rs`.
- Checked with no finding: the root and name checks of each write, the undo of a bulk rename, archive and version checks of the update, the token's scope, SQL quoting and the authorizer, and control characters in the bulk editor (a proof test passed).
- Not audited in depth: flows 7 to 10.
- Nothing ran on Linux. F-01, F-06, and F-10 matter there and rest on tests of the shared code on macOS or on a code trace.
- Miri and the thread sanitizer were not tried.
- The eleven proof tests were removed after the audit. Ten failed as the findings describe, and the fixes carry regression tests in their place. F-08 is tested on the created file's mode, not by watching a copy.

### Open questions

1. Should flows 7 to 10 get their own deep audit? Recommended: yes, after these fixes, as a separate report.

### Change log

- 2026-12-25T16:32:05+07:00: created as draft.
- 2026-12-25T16:39:30+07:00: status draft -> in_review.
- 2026-12-25T16:50:28+07:00: status in_review -> completed; F-01 to F-12 and both cleanups fixed on `fix/audit-findings`, F-13 deferred.
