# Architecture: Browsing

updated: 2026-12-25T00:58:40+07:00

The file tree, auto-preview, bookmarks, and file events. The record format and the list of every record: `../architecture.md`.

## The file tree is sorted with `icu_collator`

Context: Scouter sorts with `Intl.Collator` (CLDR root order, `research/scouter-inventory.md` §9.2). Only ICU reproduces it; lowercase comparison in std matches the sampled order but differs on punctuation (`research/dependency-survey.md`).

Decision: `icu_collator` 2.4 with compiled data (`rules.md`, "Dependencies").

Consequences:

- (positive) Exact sort parity.
- (negative) 33 crates for one sort.

Alternatives considered:

- std lowercase comparison — rejected: known punctuation mismatches, against the 100% parity target.

## Approved deviation: revealing a file expands its immediate parent folder

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter, opening a file inside a collapsed nested folder (finder, `o` from the changes screen, or a startup file argument) expands the grandparent but not the parent, so the file has no row and the selection falls to the root (`scouter:src/explorer/file-tree.ts:76-81`, reproduced live). The same happens for a folder picked in the finder.

Decision: fmc expands every ancestor and selects the revealed row. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The revealed file is visible and selected.
- (negative) A deliberate difference from Scouter's screen in that state.

Alternatives considered:

- Reproduce the bug — rejected by the owner.

## The file tree is a list fmc draws from a scroll position, not OpenTUI's ScrollBox

Context: Scouter's tree is a `ScrollBoxRenderable` of row boxes with a custom half-block thumb (`scouter:src/ui/styled.ts:28-51`) and a native scroll-into-view (`scrollChildIntoView`). The row's selection background and the thumb must not overlap, and the folder dot sits at the row's right edge, beside the thumb only while the list overflows (`research/scouter-inventory.md` §9.4, §19.2).

Decision: fmc keeps the selection and the scroll position in the core (`explorer/browser.rs`), draws the visible rows and the thumb itself (`ui/tree.rs`), and keeps the selection at the nearest edge as OpenTUI's scroll-into-view does. Captures at 80x24 match Scouter's text and colours for every tree state in plan-00001 W2 phase 10 (`research/` evidence in the plan note).

Consequences:

- (positive) Scroll, selection, and hit-testing are pure and unit-tested; the thumb matches Scouter's glyphs.
- (positive) A click maps a screen row to a list row by arithmetic, so it is testable without a mouse.
- (negative) fmc keeps its own copy of the scroll rules; a change in OpenTUI's scroll-into-view will not reach the tree on its own.
- (negative) The wheel scrolls one row per tick. Scouter's wheel is OpenTUI's default, not verified (`research/scouter-inventory.md` §4.6); the owner checks it with a mouse.

Alternatives considered:

- OpenTUI `ScrollBox` with a row widget per entry — rejected: its scrollbar glyphs differ from Scouter's, and hit-testing, selection, and the thumb would then be checked only in the terminal.

## Approved deviation: Enter on a file keeps focus in the sidebar

Superseded on 2026-11-27 by "Auto-preview in the sidebar" below: Enter on a file moves the focus to the reader again, as in Scouter, and `l`/`→` no longer open a file.

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in browse mode, Enter, `l`, or `→` on a file opens it and moves focus to the reader (`scouter:src/app/app.ts:425`, `finishShowing`); a binary file already keeps focus on the list (`:417`).

Decision: opening a file from the tree keeps focus on the list, so `j`/`k` keep browsing; `Tab` or a click on the reader moves focus there. The finder and the changes screen keep Scouter's behaviour. Approved by the owner on 2026-11-26.

Consequences:

- (positive) Browsing file after file needs no `Tab` back.
- (negative) Reading a long file needs one extra `Tab` before scrolling keys apply to it.

Alternatives considered:

- Enter previews, a second Enter on the same file focuses the reader — rejected by the owner.

## Approved deviation: a file refused at startup still shows its folder

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter reads a startup file before it reveals it (`scouter:src/app/app.ts:330-335`), so a refused file (not UTF-8) leaves the sidebar empty under `Files`.

Decision: fmc lists the parent folder and selects the file, then shows the same footer and reader notice as Scouter. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The user can browse away from the refused file at once.
- (negative) The startup capture differs from Scouter's in the sidebar.

Alternatives considered:

- Reproduce the empty sidebar — rejected by the owner: it reads as a defect.

## Approved deviation: the tree has no root row

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter draws the browsed folder as row 0 of the tree, with a `▾`/`▸` marker, and it collapses like any folder; its children sit one level in (`scouter:src/explorer/explorer.ts:258-293`, `src/explorer/file-tree.ts`). The sidebar title already shows the root folder's name (`scouter:src/app/chrome.ts:29-32`).

Decision: fmc drops the root row. The root's children are the top level, with no depth guide and no extra indent; the name stays in the sidebar title. `h`/`←`/`Backspace` on a top-level row does nothing; `-` still makes the parent folder the root; a selection that loses its row falls back to the first row. Approved by the owner on 2026-11-26.

Consequences:

- (positive) One level less indentation on every row; no way to collapse the whole tree by accident.
- (negative) Every tree capture is one row shorter and one level shallower than Scouter's.

Alternatives considered:

- Keep the root row without a marker, not collapsible — rejected by the owner.

## Approved deviation: `Ctrl+.` or `.` shows and hides dotfiles, which are shown by default

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter lists every entry except its noise names (`.git`, `.hg`, `.svn`, `.DS_Store`, `.AppleDouble`, `Thumbs.db`, `desktop.ini`; `scouter:src/core/files.ts:34`), so dotfiles are shown, and it has no key that hides them. `.` and `Ctrl+.` are unbound in Scouter. A live probe in Rex logged `Ctrl+.` as `Char('.')` with Ctrl, which only the Kitty keyboard protocol can carry, and a plain `.` as `Char('.')` with no modifiers. Terminal.app cannot send `Ctrl+.`.

Decision: `Ctrl+.` and `.` show or hide dotfiles in the tree and in the finder's index. Dotfiles are shown by default, and the noise names stay hidden in both states. `.` is the fallback for `Ctrl+.`, which reaches fmc only from terminals with the Kitty keyboard protocol. Dotfiles are saved across runs in `meta/state.json` ("Approved deviation: fmc remembers its UI state in meta/state.json"). Approved by the owner on 2026-11-26.

Consequences:

- (positive) Dotfiles are one key away in every terminal, and the default matches Scouter.
- (negative) `.` is a second key for the same toggle, and it is a key Scouter leaves free.

Alternatives considered:

- `Ctrl+.` alone — rejected by the owner: Terminal.app cannot send it.
- Dotfiles hidden by default — rejected by the owner: Scouter shows them.

## Approved deviation: auto-preview in the sidebar, and Enter alone opens

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter a file shows in the reader only when it is opened: Enter, `l`, or `→` on a file opens it and focuses the reader (`scouter:src/app/app.ts:425`), and a click on a tree row opens it (`src/explorer/explorer.ts:190`). Moving the selection with `j`/`k` changes nothing in the reader. fmc's earlier record "Enter on a file keeps focus in the sidebar" is superseded by this one.

Decision (owner, 2026-11-27):

- Auto-preview: while the sidebar is focused, a file that becomes selected (by `j`/`k`, the arrows, `[`/`]`, `g`/`G`, or a click) shows in the reader after a short debounce, without moving the focus. A folder shows its contents as a table in the reader (superseded for folders on 2026-11-29: see "Decision: a selected folder shows its contents as a table in the reader"). On by default; `p` in the sidebar toggles it for the session, and `auto_preview` in `settings.json` sets the default.
- Enter on a file opens it and moves the focus to the reader, as in Scouter. Enter on a folder toggles it.
- `l`/`→` expand a folder and do nothing on a file; `h`/`←` collapse. Only Enter opens.
- A click in the sidebar while another pane is focused only focuses the sidebar: the selection and the reader do not change. Once the sidebar is focused, a click selects the row (and previews a file, or toggles a folder). This amends "a click focuses the pane under the pointer", whose row actions now need the sidebar focused first.
- `Ctrl+/` or a click on the `»` mark that shows the sidebar also focuses it (the mark click added by the owner on 2026-11-27).

Consequences:

- (positive) Browsing shows each file without a key press; reading a file is one Enter away; a stray click on the list never replaces the document being read.
- (negative) Moving through a folder of large files reads each one (bounded by the debounce); a click on the list from the reader needs a second click to act.

Alternatives considered:

- Enter keeps the focus in the sidebar (the superseded record) — rejected by the owner.
- A first click that also moves the selection — rejected by the owner.

## Decision: file events replace the browse poll

Context: the browse poll (`app/poll.rs`, `services/poll.rs`) re-listed every expanded folder and ran git for the marks and the branch every `poll_seconds` (2 s by default), whether or not anything changed. Each poll spawns git subprocesses, which is where its CPU goes. Measured with the release build over a 30 s idle window, counting fmc and the git children it reaped (bash `times`, the 34 s run less the 4 s run): a 20 001-file git tree cost 3.14 s of CPU, and an empty folder with no repository cost 0.93 s. The owner asked (2026-11-29, RI-8) for event-based watching, and approved `notify` 9.0.0 and `notify-debouncer-mini` 0.8.0 (`rules.md`, "Dependencies").

Decision (owner, 2026-11-29; plan-00028 D8):

- The watches (`app/watch.rs` `wanted`) are each expanded folder, non-recursive; the shown folder's table, non-recursive; the open text document's folder, non-recursive; and, in a repository, `.git` non-recursive (so `index` and `HEAD` show as entries of `.git`) and `.git/refs` recursive. A linked worktree adds its common directory's `refs` (recursive) and the directory itself (for `packed-refs`). A collapsed folder loses its watch at the next paint. The git directories are the ones `git rev-parse --git-dir --git-common-dir` names, asked once per root on a worker (`Event::Repository`).
- The backend is `notify` on the platform's watcher, debounced for 200 ms by `notify-debouncer-mini` (`services/watch.rs` `DEBOUNCE`). A batch of changed paths is one `Event::Watched`.
- What a batch refreshes (`app/watch.rs` `changed`): a changed entry of an expanded folder re-lists that folder, and the marks and the branch follow, since the browse refresh reads both from git when a folder re-lists (`services/poll.rs` `browse`, `read_git`); a changed entry of the shown folder re-lists the table; the git directories' `index`, `HEAD`, `packed-refs`, or anything under `refs` refreshes the marks and the branch; the open document is read again with the poll's check. A rescan refreshes all of them. The refresh is the browse refresh (`services/poll.rs` `browse`), one job for the batch.
- The `.git` directory is watched non-recursively, and each event under it is read by name: `index` and `HEAD` of this worktree's git directory, `packed-refs` of the common one, and anything under `refs` (`app/watch.rs` `is_git_change`). Any other entry, such as `objects`, `logs`, or a lock file, refreshes nothing. Git replaces `index` by renaming a lock file over it, which ends a watch on the old file, so the directory is the watch, not the file.
- With no events nothing runs: the timed browse poll does not start while the watcher runs. The theme poll reads no subprocess and stays. The changes screen keeps its own poll; while it shows, or a file is opening, the browse events are dropped as the browse poll skips those states, and leaving the screen refreshes the tree.
- fmc's own writes (create, rename, paste, trash through `services/write.rs`) are events like any other, and fmc's git reads send none of their own: a read copies the index and never writes the repository's (`services/git.rs` `Repository`), and the copy's temp folder is dropped from the events. A test checks that reads report no change and that a `git add` reports the index.

Consequences:

- (positive) An idle fmc in a repository runs no git. A change shows within one debounce; a file edited from another terminal shows its sign and the tree row (the live run of plan-00028 phase 3).
- (positive) The paths the watcher reports are the spelling the watch was registered with (`notify` 9, `reported_path`), so the app matches them against the tree without a canonical form.
- (negative) Linux holds one inotify watch per expanded folder, bounded by `max_user_watches`; past the limit the watcher fails and the poll takes over (the next record). macOS holds one FSEvents stream.
- (negative) A linked worktree's `refs` and `packed-refs` live in the common directory; they are watched since the record "a linked worktree and the folder table refresh on file events", which adds that directory to the watches.
- (negative) The reader's folder table is watched while it shows its folder (the record "a linked worktree and the folder table refresh on file events"); a change to a folder that is neither expanded nor shown waits until the folder is selected.
- (negative) Each new watch is a syscall, and each wanted folder that is not watched yet gets an `is_dir` check (a stat, no read). Both run on a worker, one registration at a time (the record "the watches are registered on a worker").

Measurement (release build, the same method and tree before and after; `plan-00028` phase 3): before (one run), the 20 001-file git tree cost 3.14 s over 30 s and the empty folder 0.93 s, both with the browse poll running; after (two runs), the git tree cost 0.06 s and 0.03 s, and the empty folder 0.01 s and 0.03 s, with nothing changed in the tree, so the window ran no git subprocess (a poll of the old kind spawns about eight per tick). The owner's target was the git tree within 10 % of the empty folder's baseline: 0.06 s is within 10 % of 0.93 s, and the git tree and the empty folder are both within the noise of the 4 s run that is subtracted.

The watch tests build their repositories with the `git` helpers of `services/git_tests.rs` (`initialized` and `git`), which are `pub(crate)` for that reason.

Alternatives considered:

- `notify`'s `PollWatcher` — rejected: it is a poll of every file's metadata under another name.
- One recursive watch on the root — rejected: one inotify watch per directory of the whole tree, past the limit on large trees, for folders nobody shows.
- Watching `.git/index` and `.git/HEAD` as files — rejected: git replaces the index by renaming a lock file over it, which ends an inotify watch on the old inode, so the parent folder is watched instead.
- Reading the git directory on the UI thread — rejected: it is a git call, and the answer comes from a worker.
- A git watch that refreshes the tree too — rejected: a `.git` change changes the marks and the branch, not the listing.

Recorded 2026-11-29.

## Decision: the browse poll is the fallback when the watcher cannot run

Context: a watcher can fail to start; the kernel can refuse a watch (inotify's `max_user_watches`, which `notify` reports as `ErrorKind::MaxFilesWatch`); or the watcher can report an error after it started. Without a fallback the tree would stop refreshing.

Decision (owner, 2026-11-29; plan-00028 D9): any of these falls back to the timed browse poll at `poll_seconds` (`app/poll.rs`, unchanged: nothing is deleted). The watcher is dropped, the poll's first tick is scheduled, and the footer shows one notice: `File events are off: <reason> The tree refreshes every <n> s.` The fallback is a state, not a retry: fmc does not start the watcher again in the same session. A failure found while a paint syncs the watches sends `Event::WatchFailed`, so the fallback runs as an event and its tick is scheduled by the same path as any other event; a second failure changes nothing.

Consequences:

- (positive) Refreshing never stops, on a system whose watcher cannot run; the behaviour is the one before this release.
- (positive) The reason is in the footer, so a user who expects live refresh can see why it is not live.
- (negative) A session that fell back stays on the poll until it restarts. The notice says so only by its wording; there is no second notice.

Alternatives considered:

- Retrying the watcher on a timer — rejected: a retry hides the reason behind churn, and the owner asked for one notice.
- Failing silently — rejected: the owner asked for the notice in the footer.
- Removing the poll once events work — rejected: the poll is the fallback the owner asked to keep, so the undo of this release is a revert.

Recorded 2026-11-29.

## Decision: the watches are registered on a worker, one registration at a time

Context: the watcher's registration (the `is_dir` check of each wanted folder and the platform's `watch` and `unwatch` calls) ran on the UI thread at each paint (`app/watch.rs` `sync`). `rust.md` keeps file I/O off the UI thread, and the record "Decision: file events replace the browse poll" had left that registration on the UI thread as an open question. The coordinator's decision (2026-11-29) moves it to a worker.

Decision (plan-00028, after phase 3):

- The registration runs on a worker through `services::spawn` (`services/watch.rs` `register`), and answers with `Event::Registered`. The UI thread only sends the list of folders (`app/watch.rs` `sync`) and applies the answer (`registered`). The watch handle is shared with the worker (`Watch` holds the registry and the stored request, each behind its own lock), so the app keeps the handle while the worker makes the calls. Creating the watcher at launch (`services/watch.rs` `Watch::new`) and every event (`changed`, `fall_back`) stay on the UI thread.
- One registration runs at a time (`Model::watch_busy`). Each paint stores its wanted folders on the watch (`Watch::request`, which does no I/O). The answer clears the flag, records the request the registration settled (`Event::Registered`'s `settled`), and starts the next registration when the wanted folders differ from it. A registration error falls back to the poll (the record "Decision: the browse poll is the fallback when the watcher cannot run") through the same answer.
- The worker reads the stored request before each call (`Watch::settle`). A folder the tree let go of before its call is not called at all; a call that returns for a folder let go meanwhile unwatches it at once. The answer arms nothing on the UI thread.
- The git directory is named by a worker as before (`Event::Repository`), and the wanted list waits for that answer like any other change.

Consequences:

- (positive) No stat, watch, or unwatch call runs on the UI thread, and a paint that expands many folders starts one job.
- (negative) A folder expanded while a registration runs is watched after its answer, so a file created in that gap (between the folder's listing and its watch) shows at the next change in the folder, not at once. The gap is one worker job.
- (negative) A call already running when its folder collapses finishes watching that folder, and the same call unwatches it when it returns: the folder is watched for that one call. Closing the gap would make the UI thread wait for the call, and the UI thread does not wait on a syscall.
- (negative) A wanted folder that did not exist when its registration ran is watched at the next change of the wanted list, not at the next paint as before. A folder expanded in the tree exists until its parent's event re-lists it, so the gap is rare.

Alternatives considered:

- A dedicated watcher thread that owns the handle and takes a channel of requests — rejected: the same worker pattern as `services::spawn`, with a thread to keep alive.
- Keeping the registration on the UI thread and timing it — rejected: `rust.md` forbids it, and a slow filesystem would show as a frozen frame.
- Registering every wanted folder on each paint, with one job per paint — rejected: a paint runs on each event and each timer, so the jobs would pile up while a registration is still running.

Recorded 2026-11-29.

## Decision: a linked worktree and the folder table refresh on file events

Context: two gaps of the file event decisions. The folder table showed its folder as it was listed until the folder was selected again (the record "a selected folder shows its contents as a table in the reader"). A linked worktree keeps its refs and `packed-refs` in the repository's common git directory, which the watch did not hold, so a branch moved from another worktree did not refresh this worktree's marks or branch (the record "file events replace the browse poll"). The coordinator's decisions after phase 3 (plan-00028, open questions 1 and 2, option a) settle both.

Decision (coordinator, 2026-11-29):

- The folder the table shows is watched like an expanded folder, non-recursively (`app/watch.rs` `wanted`). A changed entry of that folder re-lists the table through `folder::list`, on the table's generation guard, and the marks follow from git as the tree's do, so the table's refresh reads git too. A table event that names a folder the table does not show is dropped (`app/watch.rs` `changed`).
- A listing of the folder the table already shows keeps the row the table was scrolled to (`app/folder.rs` `show`). A new selection still starts at the top.
- The git directories come from one `git rev-parse --git-dir --git-common-dir` job (`services/git.rs` `git_dirs`, `GitDirs`). In a linked worktree the common directory's `refs` is watched recursively and the directory itself non-recursively, for `packed-refs`. A plain repository has one directory, so nothing is added to its watches.
- A change of a ref, of `packed-refs` in the common directory, or of this worktree's `index` and `HEAD` refreshes the marks and the branch (`is_git_change`). `packed-refs` of a plain repository counts too, which the watch did not refresh before.

Consequences:

- (positive) A file created or removed in the shown folder shows in the table within one debounce, without selecting the folder again.
- (positive) A branch moved from another worktree of the same repository refreshes this worktree's marks and branch.
- (negative) A table re-list costs one listing and one git read per batch, as a tree re-list does.

Alternatives considered:

- Re-listing the table through the browse refresh's folders — rejected: those are the tree's expanded folders, and the shown folder need not be expanded; the table keeps its own generation guard.
- Watching the whole common directory recursively — rejected: it would include `objects` and `logs`, one watch per object folder; the marks and the branch read only refs.
- Watching `packed-refs` as a file — not possible with the watcher, which watches folders; git replaces `packed-refs` by a rename, so its folder is the watch (the reason the index's folder is watched in the record above).

Recorded 2026-11-29.

## Decision: bookmarks and frequent folders are per root, and merge by folder

Context: the owner asked (2026-11-30, plan-00031 D8 and D9) for folders to bookmark and to find again, and for the folders the table shows most often to be ranked, as yazi and zoxide do. The state file keeps one entry per browsed root, with scalar keys that merge by key: a later write replaces the value. A bookmark list or a visit count replaced as a whole would lose the other instance's changes, and the owner asked that two instances keep each other's bookmarks.

Decision (owner, 2026-11-30; plan-00031 D8 and D9):

- `M` bookmarks the folder under the cursor (the table's folder when the table has the focus, else the sidebar's selected folder) and unmarks it when it is marked. `'` lists the root's bookmarks, and Enter shows the chosen folder in the table and selects it in the sidebar (`app/bookmarks.rs`). `M`, `'`, and `Z` were free in the sidebar and the table; `'` was free, so the plan's fallback to `B` did not apply.
- A bookmark is kept as the folder's path under the browsed root (`Hogwarts/Hogsmeade`), so a root that moves keeps its marks. A folder outside the root, or the root itself, is refused for a bookmark and never counted as a visit.
- `Z` lists the folders the table has shown under the root, ranked by a score: the visit count weighted by how long ago the last visit was (within the hour 4, the day 2, the week 0.5, older 0.25, as zoxide weights its ranks). A tie goes to the more recent visit, then to the name (`visits.rs`). The score uses the last visit's age, not each visit's, because the file keeps the count and the last time; a folder shown many times long ago ranks below one shown twice this hour.
- A visit counts when the table starts showing a folder, not when its listing refreshes (`app/folder.rs` `show`). At most 200 folders are kept per root; the lowest score goes first, and a tie goes to the older visit (`visits::trim`).
- The marks are per root and not seeded from another root, unlike the settings: a new root starts with no bookmarks and no visits.
- The state file's entry for a root gains `bookmarks` (a list of paths in order) and `visits` (each folder's `count` and `last`). The app keeps the marks in `Model::remembered_marks`, and each paint compares them with the last saved values (`app/remember.rs` `sync`). The difference is a `state::Changes`: each bookmark set on or off and each visit set or removed. A save applies those changes to the file's marks under the same lock as the settings, so two instances each keep the other's changes (`state::merge`).

Consequences:

- (positive) A bookmark or a visit made in one instance is not lost when another instance saves a different folder's change.
- (positive) A bookmark is a path under the root, so the picker and the file both name it the same way.
- (negative) Two instances that visit the same folder each add their own visit: the file's count is the last instance's count for that folder, so a visit made in the other instance may be lost. The owner asked for one counter per folder; a per-instance count would need a second structure.
- (negative) The ranking is approximate by design: the file keeps the count and the last visit, not each visit's time.

Measured: not measured here; the ranking sorts the folders of one root, at most 200.

Alternatives considered:

- Keeping bookmarks in `settings.json` — rejected: the settings file is written whole by the Settings page, and the owner asked for the marks in the per-folder state.
- A full list per key, merged by replacing it — rejected: the other instance's bookmark would be lost on each save.
- `B` for the bookmark picker — not needed: `'` is free.

Recorded 2026-11-30.

## Decision: the sidebar keeps its visible rows, and the table's filter keeps its name index

Context: plan-00033 (audit of 0.19.1, 2026-11-30). The sidebar rebuilt its full visible list on every call (a key, a paint, a hover, a wheel step), so a `j` in a 100 000-entry folder cost about 240 ms, a hover about 100 ms, and a wheel step about 120 ms, against 14 ms at 10 000. The table filter built a name index for every key, and the visual range joined a path for every row on every paint.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D1 and D2): `Tree` keeps `visible`, the rows in order with their depth, and each node keeps its row index. `Tree::rebuild` recomputes both, and the expanded list the watches read, on each change that can move a row: a listing, an expansion, a collapse, a reveal, a changed refresh, and the dotfiles choice. A key or a paint reads one row (`Tree::row`, `Browser::row`) or the count, and a path maps to its index with a field read (`Tree::index_of`). `Browser` answers the finder's flat rows from the same accessors. The selection stays a path, so a rebuild keeps it and moves its index. The table's filter keeps the rows' name index on the folder: the first filter of a listing builds it, and a new listing drops it with the folder. A sort reorders the rows without changing their names, so it keeps the index. The visual range compares names below the folder and returns borrowed names, so a paint allocates nothing per row.

Consequences:

- (positive) At 100 000 entries a `j`, a hover, and a wheel step take about the same time as at 10 000 (the harness's floor), and the idle RSS drops from about 236 MB to about 106 MB.
- (positive) A filter key at 100 000 entries is within 2 times the 10 000 time.
- (negative) A rebuild walks every node, so a listing or an expansion of a huge folder pays one linear pass more. The pass is cheap next to the listing itself, and nothing runs on a key or a paint.
- (negative) The rebuild keeps one more copy of each visible path (`Tree::visible`) and of each expanded path (`Tree::expanded`).

Alternatives considered:

- A `HashMap` from path to index, maintained per change — rejected: the row index on the node needs no second copy of each path.
- Cache the rows as `Row` values — rejected: `Row` borrows the nodes; an index into the nodes keeps the borrow rule simple.
- Invalidate the filter index on each sort — rejected: the names do not change, and the index is only read by name.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: a listing sorts on precomputed keys and reads its metadata on a few threads

Context: plan-00033 audit (2026-11-30). A folder of 100 000 entries took about 0.9 s to show in its table. The worker spent about 350 ms in the sort, which called the natural collator for each comparison (about 1.7 million calls), and about 170 ms in one `lstat` per entry, on one thread.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D3): `sort_rows` builds each row's key once: the folder flag, the column's bytes (the natural collation key from `icu_collator`'s `write_sort_key_to`, the size and the time as big-endian bytes, the extension), and the natural name for a tie. `sort_by_cached_key` sorts on those keys; a descending sort reverses the column's bytes and nothing else. A folder past 4 096 entries has its `lstat` calls split over up to eight scoped threads, and the answers keep the listing's order. Owner, group, the time, and the size strings stay formatted for every row, as they were: the table's column widths need every cell, the formatting is about 30 ms at 100 000 rows, and the targets were met without lazy formatting.

Consequences:

- (positive) The table of 100 000 entries shows in about 0.4 s, under the 0.6 s target, with the same order the collator gave.
- (positive) A sort of 100 000 rows is about 80 ms on the worker, against about 350 ms.
- (negative) A row keeps its key bytes only while the sort runs; memory peaks higher during a listing of a huge folder by one key per row.
- (negative) The metadata reads take more threads on a large folder, so a listing of a folder on a slow network mount reads several entries at once.

Alternatives considered:

- Lazy formatting of every column (plan-00033 D3 as written) — deferred: the targets were met, and lazy columns would make the widths a second pass.
- A parallel `readdir` — rejected: a directory is read by one call.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: an auto-preview reads 256 KiB, and Tab reads the rest up to the cap

Context: plan-00033 audit (2026-11-30). Moving the list onto a 1.8 MB one-line JSON read and highlighted the whole first MiB before the reader showed it, about 280 ms each time, and the preview's memory was 68 MB. A `max_text_size` of up to 64 MiB made a plain text file of that size take over 1 GB.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D4 and D5): `fs::open_preview` reads at most `PREVIEW_BYTES` (256 KiB) of a text file, or the cap when the cap is smaller, and marks the document `preview`. The reader's footer says `preview 256 KiB`. Tab from the list to the reader asks for the whole file up to the cap (`app/reader.rs` `full_read`), through the same `Event::Opened` Enter's read uses, so the reader holds the whole file when it takes the focus. Enter reads the whole file as it did. `max_text_size` caps at 16 MiB (was 64): the setting's range, the page, the configuration page, and the schema follow, and a value above 16 is refused with the default, as any out-of-range value is.

Consequences:

- (positive) The JSON preview shows in about 170 ms (was about 280 ms) and holds 32 MB (was 68 MB).
- (positive) A plain text file at the cap is at most 16 MiB of text, not 64.
- (negative) A preview that is not focused does not show the rest of the file: the footer says `preview 256 KiB` until Tab or Enter. A file under 256 KiB is whole in a preview.
- (negative) Tab on a cut preview reads the file again, so it waits for the read; the first screen is the preview's own.
- (negative, not reached) A Markdown file keeps its memory: 1 MiB of Markdown with about 5 000 fences holds about 510 MB in the rendered view. The cost is the engine's view of the whole document, not the text copies, which the reader already keeps once (the bytes are dropped after the decode). Lazy rendering of the blocks needs the engine to render a window of a document; it is an open question for the owner (see the plan).

Alternatives considered:

- A cap per filetype (Markdown lower) — not decided: a new setting is a product decision for the owner.
- Reading the preview on the UI thread — rejected: no file I/O on the UI thread.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: a folder change says which folder it reads

Context: while a listing runs, the table keeps the old folder's rows, dimmed. The summary read `reading… N entries` only when the listing was for the table's own folder, so a folder change showed the old folder's count for the whole listing, with no notice (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C18): once the listing is slow (`SLOW_LISTING`, 150 ms), the summary reads `reading… N entries` for the listing being read, whichever folder the table shows. The old rows stay dimmed until the listing answers.

Consequences:

- (positive) A slow folder change names the folder it reads, with its count.
- (negative) Before the slow mark, a folder change shows the old folder's rows and count, dimmed, as it did.

Alternatives considered:

- Hide the old rows at once — rejected: the old rows show what is still on screen until the new listing answers, and the dim is the signal that they are old.

Recorded 2026-11-30 (coordinator-delegated).

## Decision: a root whose only child is a folder opens on the welcome screen, and `R` asks before it copies

Context: plan-00033 D7 asked for two checks: the startup case of a root whose only child is a folder, which must show the welcome screen, and `R` (Duplicate), which must ask before it writes.

Decision: no code change; both already behave so and the phase checked them in the tree and live (plan-00033 C19, C20, 2026-11-30). `app/layout_tests.rs` `a_root_whose_only_child_is_a_folder_starts_on_the_welcome_screen` and `app/write_duplicate_tests.rs` `capital_r_writes_nothing_until_the_name_is_confirmed` pin them.

Consequences:

- (positive) The two behaviours are pinned, so a later change cannot drop either one unseen.
- (negative) None.

Alternatives considered:

- A fix anyway — rejected: nothing failed in the tree or in the live run.

Recorded 2026-11-30 (coordinator-delegated).
