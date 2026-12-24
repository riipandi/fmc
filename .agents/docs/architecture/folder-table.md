# Architecture: Folder table

updated: 2026-12-25T00:58:40+07:00

A folder's contents as a table. The record format and the list of every record: `../architecture.md`.

## Decision: a selected folder shows its contents as a table in the reader

Context: a folder selected in the list left the reader as it was (auto-preview, `browsing.md`). The owner asked (2026-11-29) for the selected folder's contents with size, permissions, owner, type, and more, in columns the user picks, with `q` still closing the view to the welcome screen. This record supersedes the line "A folder leaves the reader as it is" for folders; a file's preview is unchanged.

Decision (owner, 2026-11-29):

- A selected folder previews as a table in the reader, on the same 100 ms debounce as a file (`app/preview.rs` `moved` and `due`). The table replaces the shown document as a file's preview does, and neither moves the focus nor records a jump. The reader's header gives the folder's path and two quiet badges: `folder` and the entry count (`1 entry`, `N entries`).
- The table has a header line and one row per entry, in the tree's order: folders first, then names in collation order, with the dotfile and hidden-name rules of the tree (`explorer/folder.rs`, `services/fs.rs` `folder_rows`).
- `q` closes the table to the welcome screen as it closes any shown item (`app/reader.rs` `close`). Enter on a folder still toggles it in the tree, and the focus stays on the list. With the reader focused, the scroll keys move the table's rows; its bar and wheel move it too. No key is added.
- The columns: `name` first, always, cut at its start with `…`; then the columns `folder_columns` names (the next record). `kind` is a file's lowercase extension (`file` without one, `other` for a device, pipe, or socket), `folder`, or `link → <target>`, as the tree's icon lookup reads the extension. A link's size is its `lstat` size. Both are provisional: the owner accepted them for this release and may change them.
- The git column is the tree's mark glyph and colour, keyed by the path relative to the root (`diff/marks.rs`, the same `git::marks` the browse poll reads). It runs no git subprocess of its own. Superseded (2026-11-30, plan-00031 D12): the table has no git column, and the mark's colour names the row ("Decision: the folder table's preview shows the path, the parent line, the details, and the mouse").
- The listing runs on a worker and is answered by an event, with the generation of the request: an answer for an older listing, or for a folder no longer selected, is dropped (`app/folder.rs`). The `items` count runs only for the rows in view, each counted up to 1001 entries, and is kept by path and modification time (`services/fs.rs` `count_folders`). The paint reads only the visible rows.
- A link to a folder shows no table. The tree lists a link as `Kind::Link`, not as a directory, so `tree::is_folder` is false and the reader keeps what it showed (`app/preview.rs` `due`). Only a real folder shows its table. The coordinator accepted this for the release (2026-11-29). The table does not follow a link, as the writes do not (`rules.md`, "Writes").

Consequences:

- (positive) A selected folder shows what it holds, and each file's details are one glance away without a key.
- (positive) A file or a folder selected after it replaces the table, so the reader always shows the selection.
- (negative) The table shows the folder as it was listed until a file event in that folder re-lists it ("Decision: the shown folder's table and a linked worktree refresh on file events"); a change the watch does not report shows when the folder is selected again.
- (negative) `o` and the jump history ignore a folder: `Shown::path` does not name a folder, so a folder table is not a place to jump back to.

Superseded in part (plan-00030, 2026-11-29 to 2026-11-30): the scroll keys move a cursor, not only the view, and the table has its own keys, focus, and file actions ("Decision: the folder table has a focus, a cursor, a visual range, and its own keys"; "the folder table's rows take the file actions, through one target"). A folder shown in the table is a jump place, so `o` and the jump history now take a folder from the table's cursor, not from the shown path.

Alternatives considered:

- Keeping the reader as it was for folders (the record above) — superseded: the owner asked for the view.
- A separate pane beside the reader — rejected: the narrow tiers have no room for a third pane, and the reader already owns the content area.
- A modal table opened by a key — rejected: it adds a key and a focus state, and the owner asked for no new keys.

Recorded 2026-11-29.

## Decision: folder_columns sets a folder's columns, and the name always comes first

Context: the folder view needs columns the user picks. A fixed set would show the same columns to everyone, and a Settings-page editor for a list is outside this release's scope.

Decision (owner, 2026-11-29): a settings key `folder_columns`, an array of column names in display order:

- The names are `git`, `size`, `modified`, `permissions`, `owner`, `group`, `kind`, and `items`. The default is `["git", "size", "modified", "permissions", "owner"]`. `[]` shows the name alone.
- An unknown name is skipped, and its notice names it (`settings.json: folder_columns "<name>" is not a column; it is skipped.`), on the route the other keys use in `settings::parse`. A value that is not a list keeps the default. A list item that is not a string is skipped with its own notice.
- The key is read at start, as the keys the Settings page does not edit are, so a change to the file applies at the next start. Each folder's table takes the columns that start read; the key is not on the Settings page.
- The schema lists the names (`settings::schema`), and `settings_tests.rs` checks the property, the default, and the notices. The file is only read: no write of `settings.json` is added.

Consequences:

- (positive) Each user sees the columns they choose, in their order; the default matches what the owner asked for.
- (negative) The list is edited by hand. The Settings page has no list editor, and a new name needs a release, as the other keys do.

Alternatives considered:

- A fixed set of columns — rejected: the owner asked for columns the user picks.
- A Settings-page editor for the list — rejected: a list editor is out of scope for this release.

Recorded 2026-11-29.

## Decision: narrow widths drop columns from the end until the name keeps 16 cells

Context: a folder's table sits in the reader's pane, which is narrow at 80 columns. Dropping columns from the middle would leave the reader with a gap the user did not choose, and dropping the name would hide what a row is.

Decision (owner, 2026-11-29): the table keeps the leading columns of `folder_columns` that fit. Each column takes its widest cell or its header, whichever is wider, and one cell before it. Columns drop from the end until the name keeps at least 16 cells (`explorer/folder.rs` `NAME_MIN`, `fit`). The name takes the cells the columns leave, and a name that is longer is cut at its end with `…`. The name is never dropped.

Consequences:

- (positive) The leftmost columns the user chose stay; the name stays readable.
- (negative) A user with a narrow pane sees fewer columns, and only the reader's width tells why. The live run at 80 columns kept git, size, and modified, and dropped permissions and owner, with the name at 22 cells.

Alternatives considered:

- Shrinking every column to fit — rejected: the owner's cell widths are fixed by their content, and a truncated date or mode is not readable.
- Wrapping rows — rejected: a folder table is one line per entry.

Recorded 2026-11-29.

## Decision: owner, group, and the local time come from libc, cached per id

Context: a folder's rows show the owner and group names and a modification time in local time. `std` has no lookup from a user or group id to a name, and no time zone rules, so both come from the platform's C library. The owner asked for owner and group columns (2026-11-29). `libc` is already in `Cargo.lock` through `opentui`, so the dependency adds no package.

Decision (owner, 2026-11-29; plan-00028 D6): `libc` is a direct dependency (`rules.md`, "Dependencies"), used in one module, `services/users.rs`: `getpwuid_r` and `getgrgid_r` for the names, and `localtime_r` for the offset of a modification time. Each name is cached per id (`OWNERS` and `GROUPS`), and an id with no entry shows its number. Each `unsafe` call carries a `SAFETY` comment (`rust.md`, "Code rules"), and the local time text is the format of `explorer/folder.rs` `modified_text`.

Consequences:

- (positive) Names show as the user sees them, and the time is local without a time zone crate.
- (negative) Three `unsafe` calls to the C library are fmc's own code, which the compiler does not check; the tests run them on the current user.

Alternatives considered:

- `std` only — rejected: it has no id-to-name lookup and no time zone offset.
- A date and time crate for the offset — rejected: a new dependency, when `libc` is already locked and approved.
- Numbers only — rejected: the owner asked for owner and group names.

Recorded 2026-11-29.

## Decision: the folder table has a focus, a cursor, a visual range, and its own keys

Context: the folder table only scrolled, and its keys were the reader's. The owner asked (plan-00030, D5) for rows to be selected, opened, and acted on from the table, with `Tab` moving between the sidebar and the table as it does for a file. The coordinator's amendments (A1 to A3, dated 2026-11-29) add the visual range, the marks, and the jump history.

Decision (owner, 2026-11-29; plan-00030 D5, A1 to A3):

- The table has focus when the reader pane shows a folder, or a folder is selected and still lists (`app/model.rs` `table_focus`). The parser's state carries it (`keys::State` `table`), and the rows of `Context::Table` come before the reader's, so `j`, `k`, `gg`, `G`, `Ctrl+d`, `Ctrl+u`, `space`, `Enter`, `h`, `V`, `Ctrl+a`, and `Ctrl+r` are the table's. The reader's file keys (`o`, `e`, `E`, `O`, `t`, and the rest) still apply to the table until the file actions of plan-00030 phase 4 take them.
- `Tab` from the list moves to the table whenever a folder is selected, shown or still listing. A folder that is not yet shown lists when `Tab` moves, because auto-preview lists only while the list has focus. `Tab` from the table returns to the list.
- The cursor is an index into the listing. The scroll keys move it, and the view follows it past either edge. A wheel step or a bar drag moves the view only. Each folder keeps its cursor's row, by name, for the session (`Model::folder_cursors`).
- `Enter` on a file expands its folder in the sidebar, selects the file, and opens it with the reader focused, as `Enter` in the tree does (`tree::reveal`). `Enter` on a folder expands and selects it and shows it in the table, and the table keeps the focus (`tree::folder_opened`, with `focus_reader_on_open`). `h` shows the folder above, and stops at the browsed folder.
- The browsed folder has no row in the sidebar. When the table shows it, the sidebar's selection falls back to its first row (`Browser::select`), and the table's listing is accepted for it (`app/preview.rs` `folder_read`).
- A folder shown in the table is a jump place: `reader::here` names it with its top row, so `Ctrl+o` and `Alt+i` return to it. This amends "Decision: a selected folder shows its contents as a table in the reader", which left folders out of the history.
- `V` starts a range at the cursor, stored as a path. The range is the listing's rows from the start to the cursor. Esc, Tab, `Enter`, `h`, `q`, a file action, and a sort (phase 3) add the range to the sidebar's marks, and a second `V` drops it without marking. The keys that keep a range open are the cursor's motions, `Ctrl+a`, `Ctrl+r`, copy, and resize (`app/folder.rs` `keeps_visual`).
- `Ctrl+a` marks every row of the listing, including the rows below the screen, and `Ctrl+r` inverts the mark of each one. The marks are the browser's set, the one the sidebar's marks use. "Visible" is read as the table's rows, not the screen's (plan-00030, A3).
- A click on a row selects it and focuses the table (`app/folder.rs` `click`, at `ROWS_TOP`, the first screen line of the rows).

Consequences:

- (positive) The table acts on the row the cursor is on, and its marks are the sidebar's marks: one set, drawn in the bar as the tree draws them.
- (positive) `Ctrl+o` and `Alt+i` return to a folder the table showed.
- (negative) The sidebar's selection shows the first row while the table shows the browsed folder, which has no row.
- (negative) A cursor is kept for the session only, not across runs.

Alternatives considered:

- A `Focus::Table` variant — rejected: `Tab`, the footer, and the reader's rules treat the table as the reader pane, and a flag keeps `Focus` two-valued.
- Copying the reader's keys into a table context and leaving the reader's rows unchanged — rejected: the file keys would need a copy each; the table's rows shadow the reader's instead.
- `Ctrl+a` over the screen's rows only — rejected: a mark on the rows below the screen is the point of select-all.

Recorded 2026-11-29.

## Decision: the folder table is inset, ruled, summed, and iconed as the tree is

Context: the owner's screenshot (2026-11-29, a home folder about 200 columns wide) shows the table's name flush against the pane's left edge, the other columns packed at the right with one space between them, and no icons or colours. The owner asked for the table to look like the sidebar, for a summary line, and for the open file's size in the footer (plan-00030, D1 to D4).

Decision (owner, 2026-11-29):

- Spacing: the name starts after the reader's text inset (`explorer/folder.rs` `INSET`, two cells, the padding a document's text has). Each column has a gap of two cells before it, the table keeps one cell at its right (`RIGHT`), and the name takes the cells that remain. Size and items are right-aligned, their headers with them. The header is dim, and a thin rule in `border` sits under it.
- Icons and colours: each row takes the tree's icon and colour for the same entry (`ui/tree.rs` `icon` and `icon_color`, now shared by both views). The plain set draws the folder marker `▸` for a folder and two blank cells for a file, so the names line up. An ignored entry dims its icon and name, as the tree does.
- Summary: a dim line under the rows, `N folders · M files · <size of the files>`, with `· K hidden` when the noise list or the dotfiles choice hid entries (`explorer/folder.rs` `summary`). A link and any other entry count as files. The size is each file's own size, not a recursive one. The noise count comes from the listing (`services/fs.rs` `Listing`).
- Footer: an open file's size, `4.2 KB` in the reader's units, before the line count.
- A notice takes the size's place: while a notice shows, the footer leaves the size out. Without this the size cut the notice at 80 columns (`Cannot open: outside the f…`), and a notice is read for its two seconds. This is fmc's own rule, not the owner's; it is open to the owner's review (plan-00030, Phase 1 note).

Consequences:

- (positive) The table reads like the sidebar: the name has the same icon and colour, and the summary says what the folder holds.
- (positive) The footer names a file's size without a key, in the units the reader uses.
- (negative) The spacing costs cells. At 80 columns the table keeps git and size and drops modified, which the table kept before this record (the live run at 80 columns, 2026-11-29). A narrow pane shows fewer columns, as before, but one more is gone.
- (negative) While a notice shows, the footer hides the size; it returns when the notice clears.

Alternatives considered:

- Keeping the table's cells packed and only adding icons — rejected: the owner asked for the padding and gaps too.
- A pinned summary at the pane's bottom — rejected: the summary sits under the last visible row, so a short folder shows it as its last line, and a long one keeps it at the bottom.
- Counting the noise list's hidden names from the tree's listing — rejected: the tree drops them at the read, so the table's listing reports them itself.

Recorded 2026-11-29.

## Decision: the folder table sorts by a column, remembered per browsed folder

Context: the folder table showed its rows in the tree's order. The owner asked (plan-00030, D6) for columns to sort by, with folders first, and the choice to be remembered. The coordinator's amendment A4 (2026-11-29) moved the keys to a comma prefix, because `s` and `S` mark rows in the sidebar; the name order is natural, so `scroll-2` reads before `scroll-10`.

Decision (owner, 2026-11-29; plan-00030 D6, D8, A4):

- The keys are `,` and a letter, in the table: `,n` name, `,s` size, `,m` modified, `,e` extension. A capital reverses the order (`,N`, `,S`, `,M`, `,E`). Folders stay first in both directions. The keys are rows of `Context::Table` in the default table (`keys/bindings.rs`), written as a sequence of two chords (`, n`), and `Action::Sort` carries the order (`sort_name`, `sort_size_desc`, and so on by name).
- The order is one choice for the browsed folder, kept in the state file as `folder_sort` (`"size desc"`, or the column's name alone), and every table folder under that root starts from it. This reads D6's "remembered per folder in the UI state" as the state file's per-root entry, as `dotfiles` and `find_mode` are kept. A new root starts from the most recent root's choice, as the other keys do.
- The name order is natural (`explorer/sort.rs` `natural`, a collator with numeric ordering). The tree keeps its own collation, so the sidebar's order is unchanged.
- The header of the column the table is ordered by takes an arrow: `↑` ascending, `↓` reversed. A name sort marks the name header; an extension sort marks the kind column, which shows the extension.
- A sort keeps the cursor on its row and the marks as they are. A sort ends a visual range by marking it, as Tab does (`app/capture.rs`).
- A folder of up to 5 000 rows is sorted in memory on the UI thread. A longer folder is listed again on a worker, which sorts it (`app/folder.rs` `SORT_ON_WORKER`, `services/fs.rs` `folder_rows`), so the UI thread never holds the sort of a large folder. A sort in memory starts a new generation, so an answer for the old order (its counts, by row index) is dropped.

Consequences:

- (positive) A large folder sorts on a worker, and a small one sorts at once.
- (positive) The choice follows the folder across runs, as dotfiles do.
- (negative) A sort is one choice per root: a second folder under the same root shows the same order, not one each. A per-folder order would need a second map in the state file, which the owner did not ask for.
- (negative) A new root starts from the most recent root's order, not from the name order.

Measured (release build, 2026-11-30): the 10 000-row sort in memory (`a_ten_thousand_row_table_sorts_under_100_ms_in_release`) runs under the 100 ms budget, and the 10 000-entry listing with a name sort (`a_ten_thousand_entry_folder_lists_under_200_ms_in_release`) runs under its 200 ms budget.

Alternatives considered:

- Sorting only on the worker — rejected: the cursor's answers and the sort of a small folder would wait for a listing that the UI can do at once.
- One order per folder in the state file — rejected here: a second map keyed by folder, not asked for; see the consequence above.
- `s` and `S` for the sort — rejected by the coordinator: `s` marks rows in the sidebar, and the table shares that key.

Recorded 2026-11-30.

## Decision: the folder table's rows take the file actions, through one target

Context: the folder table showed its rows and moved a cursor over them, but the file actions (create, rename, copy, cut, paste, mark, Trash, open) worked on the sidebar's row only. The owner asked (plan-00030, D7) for the same keys on the table's row, reusing the existing write and open paths, and two copy-path rows in the context menu (plan-00030, D7 amendment of 2026-11-30).

Decision (owner, 2026-11-29 and 2026-11-30; plan-00030 D7, A5, the D7 amendment):

- One target: `app/write.rs` `target` is the table's cursor row while the table has focus, and the sidebar's selected row otherwise. Every file action reads it, as `app/open.rs` and `app/scroll.rs` (`y`) read the table's cursor for `o` and `y`. No new write kind: the actions run the code paths they run in the sidebar.
- The keys are `Context::Table` rows: `a`, `A`, `r`, `R`, `D`, `delete`, `c`, `x`, `v`, `s`, `S`, and `space` (the context menu). The reader's open keys (`o`, `e`, `E`, `O`) already reach the table, since `Context::Reader` stays active under it.
- `s` marks the cursor's row and moves down, as the sidebar's `s` does. Marks are the browser's one set, so the sidebar and the table show the same marks.
- A write relists the table's folder when the table shows it (`app/write.rs` `relist_to`, `relist_shown`), and the entry a write made becomes the table's cursor (`Model::folder_cursors`). A table that shows its folder takes its own listing whatever the sidebar selects, because a write moves the sidebar to the new entry first (`app/preview.rs` `folder_read`).
- Trash keeps its confirm, and the cursor moves to the row after the trashed one (`folder::successor`).
- A rename puts the caret before the extension (`app/write.rs` `caret_before_extension`): backspace takes the stem, and the typed name keeps `.ext`. A name with no extension, or a dot-file, keeps the caret at the end.
- A folder's marks survive a listing while the sidebar does not expand the folder: the browser keeps the marks of the folder the table shows (`explorer/browser.rs` `keep_marks_in`). Before this, the sidebar's listing dropped marks on children it had no row for.
- Copy Relative Path and Copy Full Path (the context menu's two rows, after Show in the file manager) copy the path of the target, or of every marked entry in the tree's order, one per line. The relative path is from the browsed folder, `/`-separated, with no trailing slash for a folder; the full path is the path fmc shows, not resolved through links. They use the clipboard `y` uses and show the same kind of notice (`app/write.rs` `path_text`, `copy_paths`).

Consequences:

- (positive) The table is a file manager for its rows: the same keys, dialogs, and confirms, with one target.
- (positive) The marks are one set, so a mark made in either view is seen in both.
- (negative) A table folder's marks stay in the browser until the browser is rebuilt (`-` or a restart); a mark on a file that a write removed is dropped by the existence check of a later action, not by the listing.
- (negative) Space on a table row opens the menu at the row's line, at the left edge of the screen, rather than beside the pane's name column (the menu's anchor is the row's line only).
- (negative) The table's Space no longer pages; the page keys are `b`, `Ctrl+d`, `Ctrl+u`, and `PageDown`.

Alternatives considered:

- A second set of write functions for the table — rejected: the same checks (names, the root, links, races) would need a copy in each.
- The sidebar's selection follows the table's cursor — rejected: the table shows a folder the sidebar may not have expanded, and the sidebar would move on every table key.
- `Space` pages the table — rejected: the owner's D7 names the Space menu for the table's rows.

## Decision: the folder table's preview shows the path, the parent line, the details, and the mouse

Context: the owner tried the folder preview (2026-11-30) and asked for five changes, D12 to D16 of plan-00031. The table's git column took a cell per row for a mark that the sidebar already shows; the reader's header named only the folder and its parent; the table had no way up but `h`; a folder change either blanked or sat on the old rows with no sign; and the table had no mouse beyond the wheel and a row click.

Decision (owner, 2026-11-30; plan-00031 D12 to D16):

- No git column (D12). `git` is removed from the columns, the default `folder_columns`, and the schema. The git state colours the name: a changed file takes its mark's colour, and a folder with changes inside takes the folder mark's colour. A `git` name left in `settings.json` is skipped with the usual unknown-column notice. The sidebar keeps its letter at the row's right edge. The owner's note said the name colour matches the sidebar; the sidebar does not colour names, so the table is the only one that does. (Open: whether the sidebar should also colour names.)
- The breadcrumb (D13). The reader's header shows the folder's path from the browsed root as segments, `root › src › app`, and a click on a segment shows that folder, as Enter does on a folder (`ui/header.rs` `trail_segments`, `app/folder.rs` `crumb`). When the path is too long for the title's room, the leading segments drop behind `…` and the last ones stay, so the folder itself is always shown. A click on the root's segment shows the browsed root, which has no parent line.
- The parent line (D13). Below the browsed root, the table's first line is `..`, dim, with no icon. Enter, `h`, and a click on it show the parent. The root's table has no `..` line. The cursor starts on the first row, not on `..`, and `s`, `V`, and the file actions do nothing on `..`.
- The details line (D14). One dim line between the rows and the summary holds the selected row: its full name, or a link's `→ target`; a file's or link's exact size in bytes (a folder has none, as its size column is blank); its octal mode (`0644`); its created time where the file system keeps one (`statx` on Linux, `getattrlist` on macOS; left out otherwise); and its modified time as `YYYY-MM-DD HH:MM`. It follows the table's cursor, or the first row while the sidebar has focus, and it is blank on `..`. It is cut at its end, as the summary is.
- Loading, empty, and error states (D15). When the folder changes, the old table stays and is dimmed until the new listing arrives; a listing of the same folder (a file event) is not dimmed. The listing reports how many entries it has read (`services::stream`, `Event::FolderProgress` every 256 entries), and a timer event (`Event::FolderSlow`) after 150 ms makes the summary read `reading… N entries`. An empty folder says `Empty folder · a new file · A new folder`, the create keys, as its note line. An unreadable folder shows the reader's error in the note line, in the error colour, in place of its rows; the `..` line still takes the user up.
- The mouse (D16). A click selects a row and focuses the table; a second click on the same line within 400 ms opens it as Enter does; a click on a header sorts by its column, and a second click reverses it (`ui/folder.rs` `header_at`). Name, size, modified, and extension are the sortable headers; permissions, owner, group, and items headers take no click, since the sort keys have no order for them. The wheel scrolls. A name too long for the table is cut in the middle, so its extension stays (`ui/styled.rs` `fit_middle`); the sidebar still cuts at its end.

Consequences:

- (positive) A folder's git state is one glance away without a column, and the table has room for the details line.
- (positive) The table can always be left by the keyboard and the mouse, and a deep folder shows its last segments.
- (positive) A listing change does not blank the table: a folder change keeps the old rows, dimmed, and a slow listing says what it is doing.
- (negative) The name colour is the git state's only signal in the table: a letter like `M` or `A` no longer shows there, so a change's kind is known from the colour alone. The owner has the sidebar letter when the kind matters.
- (negative) The `..` line is a line the cursor can rest on, so an index into the table's lines counts it (`app/folder.rs` `first`, `row_at`).

Measured: not measured here. The listing's progress events cost one send per 256 entries; the header hit-test and the trail fit are pure, with no listing in them.

Alternatives considered:

- Keeping the git column with a shorter mark — rejected by the owner (D12).
- Showing the breadcrumb as a second line under the header — rejected: the header has one line of title and a badge row, and the table needs its lines.
- Dimming the table by a timer alone — rejected: a folder that lists in 20 ms would show the dim for a frame, and the owner asked for no flicker.
- A permanent `..` above the table at the root too — rejected: the root has no parent in the table, and an empty line of `..` at the root would invite a press that does nothing.

Recorded 2026-11-30.

## Decision: the folder table filters by name, unsets a range, pages with Ctrl+f and Ctrl+b, and copies a name with Y

Context: plan-00031 (owner, 2026-11-30, "all that is recommended and sensible") adds four tools from yazi 26.9.1 to the folder table: a filter as the user types (yazi's `f`, which yazi's filter tests show narrows and needs Esc twice), a range that unmarks its rows (yazi's unset mode), page keys, and a name copy. The keys were checked against `keys/bindings.rs`: `f`, `Alt+v`, `Ctrl+b`, and `Y` are free in the table; `Ctrl+f` is the finder's fuzzy toggle while the finder's prompt is open, so the table's page row is a no-prompt row beside it.

Decision (owner, 2026-11-30; plan-00031 D1 to D4):

- `f` on the table opens the filter's line under the rows, and the line replaces the details line while it takes the keys (`ui/folder.rs` `prompt`). Each typed letter narrows the rows by name at once. The matching is the finder's, in the `find_mode` the settings set (`find/mod.rs` `matches_all`). The finder's cap of 200 matches stays for the finder; the table shows every row that matches, since a cap would hide rows it could show.
- The filter keeps the table's order, and the summary counts the rows shown and appends `· filter <text>`. The `..` line is not filtered. A filter that matches nothing says `No name matches "<text>".` in place of the rows.
- Enter closes the line and keeps the filter; the first Esc closes the line and keeps it too; a second Esc on the table clears it, as yazi does. The filter is kept per folder path in `Model::folder_filters` for the session, and it is not saved in the state file, since the owner asked for no more state (D1). A refresh of the folder keeps it (`app/folder.rs` `refilter`).
- `n` and `N` are not added: the filter covers finding a row (D1).
- `Alt+v` on the table starts a range like `V`; ending it removes its rows from the marks (`browser.remove_marks`) instead of adding them. Esc or a file action ends it as `V` does, and a second `Alt+v` drops it (`app/capture.rs`, `Folder::visual_unset`).
- `Ctrl+f` and `Ctrl+b` page down and up in the table and the reader, where no prompt is open (two no-prompt rows, `NO_PROMPT`, beside the finder's prompt row for `Ctrl+f`).
- `Y` copies the name of the table's cursor row when the table has the focus, and the sidebar's selected entry otherwise (`app/folder.rs` `name_text`). The clipboard and its message are `y`'s (`scroll::yank`).

Consequences:

- (positive) A large folder narrows at once: the filter is a pass over the names, and the rows keep their order and cursor where the cursor's row still shows.
- (positive) A range can unmark a set of rows without leaving the table, as yazi's unset mode does.
- (negative) The filter is one string per folder path for the session, so a second instance of fmc does not see it, and a restart clears it. That is what D1 asked for.
- (negative) Each keystroke rebuilds the index of the folder's names on the UI thread. A folder of 20 000 entries has not been timed for it; a slow filter is the first thing to move to a worker.

Measured: not measured here; the table's matching is linear in the rows, and a filter on a listing of 20 000 entries has not been timed.

Alternatives considered:

- Reusing the finder's capped `matches` for the table — rejected: the 200-match cap would hide rows the table can show.
- Keeping the filter in the state file — rejected: D1 asks for the session only.
- `Ctrl+f` alone for paging — rejected: the finder's fuzzy toggle takes it while its prompt is open, so the table's page row must be a no-prompt row.

Recorded 2026-11-30.

## Decision: the folder table's rule runs the panel's inner width, and its details take two lines

Context: the owner's screenshot of the 0.19.0 table (2026-11-30) showed the header rule stopping short of the panel's edges, the details line packed against the rows and cut at its end (`modified 2…`), and the copy-path items in Open's group. The reader header's hairline spans the panel's inner width, so the table's rule is the one that differs.

Decision (owner, 2026-11-30; plan-00032 D1 and D2):

- The rule under the header runs from the panel's inner left edge to its inner right edge: one cell past the table's width, which is the narrow bar's column. A table that does not scroll leaves that column free and the rule reaches the edge; a thumb takes the column and the grid clips the rule before it (`ui/folder.rs` `lines`).
- A blank line follows the rows. The details take two lines: the name, its size in bytes grouped by a thin space every three digits, and its mode; then the created time (where the file system has one) and the modified time. A line drops fields in the order created, mode, size, and the name is cut in the middle last. Both lines are always drawn, so the table's height does not change with the selection; a missing row leaves two empty lines (`ui/folder.rs` `details`, `explorer/folder.rs` `details`, `grouped`).
- The table's chrome is six lines (the header, the rule, the blank line, two details lines, and the summary), so the rows get the rest (`app/folder.rs` `TABLE_CHROME`).

Consequences:

- (positive) The table reads as one panel with the reader header, and a long name keeps its extension at every width the table draws.
- (negative) A table that scrolls ends its rule at the thumb's column, so the rule is not edge to edge in that case.
- (negative) The table's chrome grows by two lines, so a short pane shows fewer rows.

Alternatives considered:

- Keep the rule at the table's width — rejected by the owner's edge-to-edge request.
- Put the thin grouping as a plain space — rejected: a thin space keeps the grouping distinct from the separators, and it is one cell wide in a monospace font.
- Drop the details' second line and fit one line — rejected: the times and the mode would be cut at narrow widths, which the owner asked to avoid.

Recorded 2026-11-30.

## Known gap: a folder table has no page in the compact tier (decided 2026-11-30)

Context: plan-00032 phase 1 checked the table at 40 columns and found that the folder table never reaches a page in the compact tier. `app/pages.rs` `sync` counted only documents (`Shown::has_document`), so a selected folder showed the list page and no table.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7): decided, and the gap is closed. Below 60 columns a selected folder's table is a page, as a file is. The record is "Decision: a folder's table is a page in the compact tier", at the end of this file.

Consequences:

- (positive) A folder's contents are reachable on a phone: Enter opens the table, and `‹`, `q`, and `Esc` go back.
- (negative) The 40-column live check covers the menu, the footer, and the table's page.

Recorded 2026-11-30.

## Decision: a folder's table is a page in the compact tier

Context: plan-00032 phase 1 (2026-11-30) found that below 60 columns the folder table never reached a page: `Shown::Folder` did not count as a page, so a phone could list a folder but not read its contents (the Known gap above). Auto-preview is off in the compact tier, so moving the list never shows a table there, and a file's page opens only on Enter.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C14): below 60 columns a selected folder opens as a page, as a file does. `Enter` on a folder, and a tap on it, opens its table as the reader page and keeps the folder expanded in the list. `‹`, `q`, and `Esc` go back, and the table stays shown for the next visit. Enter on an expanded folder opens its table too; it does not collapse the folder in compact, and `h` collapses it. `app/pages.rs` `reader_page` counts a shown table as a page, and keeps the page while the selected folder's listing runs, since the table arrives after the page opens and the compact sync would otherwise hand the focus back to the list. `app/tree.rs` `activate` sends a folder through the reader path in compact. Medium and wide keep Enter's toggle and the table's auto-preview. The page's header drops its badges (`read-only`, `folder`, the entry count) below 60 columns, so the folder's name keeps its cells; the summary line counts the entries.

Consequences:

- (positive) A folder's contents are reachable at 40 columns, with the same back keys as a file, and the header reads `‹  hogwarts › gringotts` (it read `… › gr` with the badges).
- (negative) In compact, Enter on an expanded folder does not collapse it; the collapse is `h` there. A user who learned the wide tier's Enter-to-collapse meets a difference on a phone.
- (negative) `l` on a collapsed folder still only expands it in the list, with no page, as the tree's expand key does.

Alternatives considered:

- Auto-preview of a folder in compact — rejected: a move through the list would swap the page under the finger, and auto-preview is off in compact for files too.
- Enter keeps its collapse and a second key opens the table — rejected: no key is free for it on a phone, and the page is what Enter does for a file.

Recorded 2026-11-30 (coordinator-delegated).
