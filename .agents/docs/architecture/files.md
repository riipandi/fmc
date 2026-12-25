# Architecture: Files

updated: 2026-12-25T16:49:05+07:00

File operations, menus, the Trash, and other apps. The record format and the list of every record: `../architecture.md`.

## The context menu and the dialog are fmc views over OpenTUI's absolute views, with a catcher and a scrim

Context: OpenTUI 0.9.9 has no menu, dialog, or modal widget (plan-00012, "Current state"). Its console overlay is an absolute view at `z_index(i32::MAX)` (`opentui-0.9.9/src/console.rs:450`). `Select` cannot disable a row, and a press on a row that is not selected only moves the selection (`opentui-0.9.9/src/widget/select.rs`, the mouse handler). A dialog must dim the page under it, which `Painter::color_matrix` does (`opentui-0.9.9/src/widget/painter.rs:207`).

Decision: the menu is a bordered absolute view at `z_index(i32::MAX)` with fmc's own rows (`ui/menu.rs`). The dialog is the same kind of view with a title, a wrapped message, an `Input`, an error line, and buttons (`ui/dialog.rs`). A catcher view at `i32::MAX - 1` covers the screen beneath both. It takes every mouse event, and a press closes a menu. A dialog adds a scrim, a `Custom` component that dims the page with `ColorMatrix::gain(0.4)`. While an overlay is open, `app/capture.rs` gives every key to it before the parser, except Ctrl+q and Ctrl+c. Placement is pure: a menu sits at its anchor cell, flips above it or moves left to stay on screen, and in the compact tier is a bottom sheet across the width above the bottom bar. A dialog is centred, 56 columns at most, and spans the width less a column each side in the compact tier. The menu's own rows are the one reason to draw them rather than use `Select`: a disabled row and a single press that picks are what a context menu needs. Each row shows its tree key (`Act::hint`, `app/write.rs`), Delete takes `error`, and a rule opens each group after the first (`Act::group`); a rule is its own `Text` above the row in a slot, so the rows stay indexed by item for the pointer (the owner's request on 2026-11-27). A debug build opens a dialog at start for a live capture, `FMC_OVERLAY=confirm` or `name` (`app/overlay.rs`, `debug_open`), as `FMC_PANIC_AFTER_START` does. The file keys open the same dialogs and menu (`app/write.rs`). A pointer over a menu row selects it, as a key does; a pointer over a dialog button only highlights it (`Dialog.hovered`, `app/overlay.rs` `hover_button`), and the focus stays where the keys put it, so Return picks the focused button (the owner's decision on 2026-11-27).

Consequences:

- (positive) Placement at the edges and tiers, disabled-row skipping, and key swallowing are unit tests with no terminal (`ui/menu_tests.rs`, `ui/dialog_tests.rs`, `overlay_tests.rs`, `app/overlay_tests.rs`).
- (positive) Both palettes use the existing tokens. The dim is the engine's own colour transform, so it matches the page's colours cell for cell.
- (negative) fmc owns the placement, the click-away, and the focus: closing an overlay blurs the focus, or a key the parser leaves would type into a dialog's field. An upstream change to OpenTUI's overlay behaviour will not reach these views.
- (negative) A menu holds 16 rows and a dialog 3 buttons; both are `shortcut:` comments in the views.

Alternatives considered:

- OpenTUI `Select` as the menu — rejected: it has no disabled rows, and a click on an unselected row only selects it.
- The finder's footer prompt for every dialog — rejected: it fits a name, not a confirmation that lists paths, nor a floating menu (plan-00012, D1).
- Waiting for an upstream modal widget — rejected: none is in the locked source.

## The file-manager operations are the one write path, bounded to the browsed root

Context: the read-only rule (`AGENTS.md`, `rules.md`) held every write shut until the owner opened the file-manager phase. The owner approved plan-00012 on 2026-11-27, which opens it for five operations and a copy and cut, from the tree (its D2 and D3).

Decision (plan-00012 D10): the read-only rule is amended, not removed. Create, rename, copy, move, and delete (to the Trash) are allowed inside the folder fmc opened, from the tree and its context menu. Any other write still needs the owner: saving a file, a write outside the browsed root, and fmc's own `settings.json`, which only the settings save path writes (plan-00015 D1; "fmc writes its settings.json, atomically").

Consequences:

- (positive) The rule names exactly what may write, so a new write can be checked against this record and `rules.md` ("Writes").
- (negative) fmc now writes the user's files, so a defect in `services/write.rs` can lose data. The rules in `rules.md` and the tests in temporary folders carry that load.

Alternatives considered:

- Keep the phase closed and ship the file list alone: rejected, the owner asked for the operations (RI-4).
- One general write API that the finder and the changes screen also call: rejected, the tree only (plan-00012 D2, out of scope).

## Every write checks its path before it acts, and never overwrites

Context: a link inside the browsed root can point outside it, so a write through a link would escape the root (plan-00012 D6). std has no no-clobber rename and no `O_NOFOLLOW`; both need libc.

Decision (plan-00012 D5, D6): each operation runs the same checks before its one system call: the name is one segment, both folders lie inside the root after resolving, the source exists, a folder does not go into itself, and the destination is vacant. A link is operated on as the link. A file copy opens the source and compares the opened file's device and inode with the `lstat` taken before the open (`services/write.rs`, `open_seen`), so a link swapped in after the `lstat` is refused before a byte is read; this needs no libc constant. A folder copy makes the same check before it creates the destination or reads a child (`copy_seen`). A cross-volume move takes the source's device and inode before the copy and refuses to remove the source when they changed (`Error::Changed`), leaving the copy in place.

Consequences:

- (positive) Each refusal and each swap has a test in a temporary folder (`services/write_tests.rs`), with the fixture names of the sample-data rule.
- (negative) The races that remain are each a `shortcut:` comment in `services/write.rs`. The check and the create, rename, or move: std cannot refuse an existing target atomically. The folder copy: its identity is checked before its children are read, so a folder swapped for a link before the check is refused (LOW, from the 2026-11-27 `security-review`). A swap in the gap between that check and `read_dir` still copies the outside folder (the upgrade reads the checked descriptor, `fdopendir`, a libc call). The check and the Trash call. Each needs a process running as the user, which can already write there.
- (negative) A cross-volume move refused after its copy leaves the copy at the new place and the original where it was.

Alternatives considered:

- A Replace, Keep both, or Cancel dialog for a taken name: rejected for the first cut (D5); more surface, and it can follow. The owner kept it deferred on 2026-11-27: a paste into a folder that has the name keeps the automatic `copy` names (`services/write.rs`, `free_name`).
- `O_NOFOLLOW` through a libc constant: rejected, it needs a new dependency or a per-OS constant that the identity check does not need.

## The clipboard is fmc's own, and the footer names what it holds

Context: plan-00012 D2 and D3 put copy, cut, and paste on the tree, and D8 runs a paste off the frame. A system clipboard for files (Finder's copy and paste between apps) is out of scope.

Decision (owner, 2026-11-27: the footer wording is approved; plan-00014 D11 amends the one-path clause): the clipboard holds the paths of the entries `c` or `x` took, each with its device and inode at that moment, and whether they are a cut, and nothing else; a run leaves an entry alone when its device and inode have changed since, and says so in the footer (the security review of phase 3, finding 1); it lives in the model and is lost when fmc exits. The footer says `Copied <name>. Paste it with v.` or `Cut <name>. Paste it with v.` for one entry, and `Copied 3 items. Paste them with v.` for several. A paste runs as a bulk run on the worker (the record below): a second `v` while one runs says `Still working. Try again when it finishes.`, and the footer says `copying` or `moving` while it runs. A cut row is dimmed in the tree until it is pasted or the cut is dropped; `Esc` in the list drops a copy or a cut (the second `x` was the other option).

Consequences:

- (positive) A copy and a cut are one key each in the tree, with no mode to remember.
- (negative) The clipboard does not survive a restart and does not reach other apps.

Alternatives considered:

- `y` and `p`, as yazi uses: rejected, `y` copies the path here, and `p` toggles the preview (plan-00012 D3).

## Marks are a set of paths in the browser, and Esc drops them after the clipboard

Context: plan-00012 D7 left multi-select out: the tree has one cursor, and each write acts on one row. A mark kept by row index would name another entry once a folder collapses or a listing changes (plan-00014, "Current state").

Decision (owner, 2026-11-27: `s` marks and moves down, `S` clears; plan-00014 D1 to D3, D9, D10, D14): the browser holds the marked paths in a `BTreeSet` (`explorer/browser.rs`). A listing that drops an entry drops its mark, and a new root starts with none. The tree draws `✓` in the bar's cell and the footer counts the marks; the finder and the changes screen draw and count none. Esc in the list drops the clipboard first, then the marks.

Consequences:

- (positive) The set follows the entries: scrolling, folding, and a relisting keep the marks that still exist, and a renamed or trashed entry leaves its mark.
- (negative) A mark under a collapsed folder is not drawn, but the footer counts it, and the confirm of an action names it (plan-00014, D6). A hidden dotfile keeps its mark for the same reason.
- (negative) Marks are not saved: they are lost on exit, as the clipboard is.

Alternatives considered:

- A mark on a row index: rejected, a collapse moves the rows under it.
- A background tint for a mark: rejected, the selection already uses that tint.
- Ctrl+click or Cmd+click: rejected, terminals do not send them; Shift+click is the terminal's own selection (the owner, 2026-11-27).
- Space to mark: rejected, Space opens the menu (plan-00012, D3).

## A bulk run goes to the worker one item at a time, and stops at its first error

Context: plan-00012 D8 ran one paste on the worker. Several marked entries (plan-00014) need a run that the footer can count, that stops at the first error, and that does not race two writes in one folder.

Decision (plan-00014 D7, D12, D13): a run is a queue in the model (`app/write.rs`, `Bulk`). Each item is one job on the worker (`services::spawn`), and it answers with `Event::Written`; the UI starts the next item when the answer arrives, so the footer says `copying 2 of 5…`. The first error stops the run and says how many landed (`Copied 2 of 5. <error>`), and the items the run did not reach stay where they are. A run's marks clear only when every item landed. Copy, move, and duplicate use the queue, and a single entry is a queue of one.

Consequences:

- (positive) One write is in flight at a time, so two items never race each other, and a second write waits (`Still working`).
- (positive) No new thread or channel: the worker and the event path that a paste already used carry each item.
- (negative) A run pays one round trip through the event loop per item. A run of many small entries is slower than one bulk call would be.
- (negative) No cancel key is offered: a run ends at its next answer or at its last item.

Alternatives considered:

- One worker job for the whole run: rejected, the footer could not count the items without a stream, and the stop at the error would live on the worker, away from the tree's relisting.
- Items in parallel: rejected, two writes into one folder race, and the footer cannot count them.

## Deleted entries go to the Trash through Finder, not through a direct move

Amended for Linux (plan-00025, D5): see "Approved deviation: the Trash per platform" below.

Context: plan-00012 D4 makes a delete recoverable, so Finder's Put Back is the undo. The `trash` crate (5.4.0) moves a macOS entry in one of two ways: its default `DeleteMethod::Finder` runs `osascript` with `tell application "Finder" to delete { POSIX file "…" }`, and `NsFileManager` calls `trashItemAtURL` (`trash-5.4.0/src/macos/mod.rs:13-22`, `:45-47`, `:85-110`). The crate's table says only Finder gives Put Back; `NsFileManager` is faster, makes no sound, and asks for no permission.

Decision: keep the default, Finder through `osascript`. Put Back is the reason D4 chose the Trash, and the plan's undo for delete depends on it. The crate passes the path as an argument with no shell and escapes `"` and `\` (`trash-5.4.0/src/macos/mod.rs:184-192`), so a file name cannot become script text. A non-UTF-8 name is refused before the call, because the crate percent-encodes such a path and names a different entry (`services/write.rs`, `Error::NotUtf8`).

Consequences:

- (positive) Finder's Put Back restores a deleted entry, as D4 and the confirm dialog promise.
- (negative) Each delete runs a subprocess, `osascript`, and waits for Finder.
- (negative) The first delete from a terminal asks macOS for Automation permission to control Finder. A refusal fails the delete with the dialog's error line, and nothing moves.
- (negative) The delete path depends on Finder being available; a Mac without it cannot trash.

Amended (plan-00014, D12 and D15): the Trash runs in the bulk queue on the worker, one entry per job, as copy and move do. A single delete is a run of one. The method stays Finder through `osascript`. Each entry's device and inode are checked before the first call, and again on the worker before each one (a changed entry is skipped and stops the run, with the footer naming it). Errors go to the footer, not to the dialog, which has closed by then.

Links (plan-00014, D16; a live check on 2026-11-27): Finder refuses to delete a symbolic link, dangling or not, with error -5000 (`osascript -e 'tell application "Finder" to delete { POSIX file "…/link" }'`), while a plain file in the same folder goes to the Trash. So fmc refuses a link before its confirm and moves nothing. This amends plan-00012 D6, which said a link is trashed as the link. The owner's options: (1) `NsFileManager` for links only, which the crate's table says gives no Put Back (not checked here); (2) keep the refusal, the current state; (3) another route to the Trash for a link. The owner picks; until then the refusal stands.

The checks before Finder and the Finder call are separate steps. The shortcut in `services/write.rs` (`trash_with`) records that a same-user process can swap an entry or a parent in between (the security review of phase 4, findings 1 and 2).

Alternatives considered:

- `NsFileManager` (`DeleteMethod::NsFileManager`) — rejected: no Put Back, so the delete is not undoable from Finder.
- `std::fs::remove_*` — rejected: not recoverable (D4).
- Calling `osascript` directly — rejected: the crate already does it with the escaping, and a second copy would be ours to keep right.

## Approved deviation: files and folders open in other apps

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter has no action that opens a file or folder in another app. Its only subprocesses are `pbcopy` (`scouter:src/core/clipboard.ts:28`) and `git` (`scouter:src/diff/git.ts:54`); it never runs `open`, `EDITOR`, or `xdg-open`. The owner asked on 2026-11-27 for three actions: a file fmc cannot show opens with its default app (RI-14), the browsed folder opens in Finder or an editor (RI-15), and an Open With picker (RI-16) (`roadmap-00001-post-parity.md`, "Opening with other apps"; `plan-00017-open-with-apps.md`).

Decision (owner, 2026-11-28: every recommendation, O1 to O5 (a), and the go-ahead of plan-00017):

- D1. Every launch is `/usr/bin/open` with argv only: `["--", path]`, `["-a", app, "--", path]`, or `["-R", "--", path]`. The path follows `--` and no shell runs. Without `-g`, the app comes to the front, as a Finder double-click does. Stdin is null and the output is captured, so nothing reaches the terminal. A failure is `open`'s first stderr line. The timeout and the cap are `capture`'s (`services/mod.rs`), shared with git.
- D2. The apps for Open With come from one constant JXA script, run as `osascript -l JavaScript -e <script> -- <path>`. The script reads the path from `argv[0]` and prints one tab-separated line per app: the default mark, the Finder name, the bundle id (`-` when there is none), and the app path. `NSWorkspace.URLsForApplicationsToOpenURL` gives the apps and `URLForApplicationToOpenURL` the default. Measured on this Mac on 2026-11-28: 0.06 to 0.13 s, and a path with quotes or `$(…)` stayed data.
- D3. The list keeps the apps under `/Applications`, `/System/Applications`, `~/Applications`, and `/System/Library/CoreServices/Applications`, matched by path component. Helpers and caches elsewhere are dropped; a Chrome for Testing under `~/Library/Caches` appeared in the measurement. The default comes first, then the rest by name. An app is launched by its path, so two apps with one name stay apart.
- D4. A launch reports in the footer. Success shows `Opened <name> in <app>.` (2 seconds); `o` shows `Opened <name>.`, because `open` does not say which app it used. A failure shows `open`'s first error line, and no timer clears it. A launch runs on a worker and never blocks input.
- D5. The target is the selected row in the tree or the shown file in the reader. A folder is a target. A link goes to `open` as the link's path, which macOS resolves; fmc does not follow it. The target is inside the browsed root, because the tree and the reader reach only entries there.
- D6. The actions are deviations, recorded here and listed in `docs/parity.md`. The launch rules are in `rules.md`, "Launches".
- D7. No new dependency.
- O1. The keys in the tree and the reader: `o` the default app, `O` Open With, `e` the editor or Finder, `E` reveal in Finder. Each is rebindable in `keymap.json` (`open_default`, `open_with`, `open_in_editor`, `reveal_in_finder`).
- O2. `o` works on any file or folder, and a folder opens in Finder. The binary notice names the key.
- O3. `editor` is a string: an app name or an app path, passed to `open -a`. Empty, the default, opens the folder in Finder. It is not on the Settings page, as `file_associations` is not.
- O4. A file or folder row's context menu has an Open group: Open, Open With…, and Show in Finder. Empty space has Open Folder in Editor.
- O5. The picker is the context menu filled with app rows, and every context menu scrolls: its window shows up to sixteen rows, fewer on a short screen, and moves with the selection.

Consequences:

- (positive) The apps are the ones macOS already offers, through Launch Services, so fmc keeps no list of its own.
- (positive) Paths, app names, and the editor value reach `open` as argv, and the script takes its path as data; a test runs the script on a file whose name holds `$(touch …)` and checks that nothing runs (`services/launch_tests.rs`).
- (negative) The launches are macOS and Linux only; Windows stays out of scope (RI-22), as the rest of the file operations are.
- (negative) `o` cannot name the app it used, so its footer has no app name.
- (negative) The picker reads Launch Services at each `O` on a worker, about 0.1 s, and does not cache the list.

Amended (plan-00025, D4; owner, 2026-11-28): Linux launches, in `services/launch/linux.rs`. `o` and `e` run `xdg-open <path>`, and `E` runs `xdg-open <parent>`, since Linux has no standard reveal. An `editor` value or a picker row that names a `.desktop` file (its id or its path) runs `gtk-launch <id> <path>`; any other value is a program on `PATH` that gets the path as its one argument. `O` lists the apps for the file's MIME type (`xdg-mime query filetype`) from `gio mime <type>`, in macOS's order: the default first, then the rest by name. Without `gio`, or when it fails, the `.desktop` files of the XDG application folders that name the type stand in, with `xdg-mime query default` as the default. Every program runs with argv only, and no shell.

A Linux launch captures no output: a launched app keeps the stdio it is given, so a captured pipe would hold the worker until that app quits. The launcher is waited for up to 15 s and its exit status is the answer (`run`). A program still running then is the app itself: it counts as opened and is never killed, since it can hold unsaved work (audit-00003, F-01). A missing `xdg-open` or `gio` is a footer notice.

Consequences:

- (positive) The same picker, footer, and menu serve both platforms; only the argv and the listing differ, and both sets of argv and parsers are tested on every host (`services/launch_tests.rs`).
- (negative) Linux has no selection in the file manager, so `E` opens the folder rather than selecting the file.
- (negative) The app list depends on the desktop's MIME database and on `gio`; a desktop without either gets the fallback list, which can differ.

Alternatives considered:

- `std::process::Command::new("zed")` or `code`: rejected. A CLI is often not on `PATH` (`code` and `cursor` were not, on this Mac), and `open -a` goes through Launch Services.
- A Launch Services binding through `core-foundation` or `objc2`: rejected, a new dependency (D7).
- `lsregister -dump`: rejected, slow and undocumented.
- An editor command line such as `zed {path}`: rejected by O3(c), which needs a shell or a quoting parser.

## Approved decision: the file manager's name per platform

Context: the Open With picker's last row, the context menu's Show row, and the key help name the file manager. On macOS it is Finder. Linux has no Finder, so its name there is File Manager.

Decision (owner, 2026-11-29): `settings::FILE_MANAGER_NAME` is `Finder` on macOS and `File Manager` on Linux. It labels the picker row and the menu's Show row, and the picker's list drops an app of that name, as it drops Finder on macOS. `settings::FILE_MANAGER` stays the running-sentence form (`Finder`, `the file manager`). Windows' Explorer is not added. Rejected: a `cfg!` branch at each label. The key help is one neutral wording on every platform ("the file manager"): `docs/keymaps.md` must hold each help row exactly (`keys/tests.rs`, `keymaps_doc_lists_every_row`), and a per-platform label would need two rows there. So the macOS key page changes from "show the row in Finder" to "show the row in the file manager", and `docs/keymaps.md` says which app that is on each platform.

- (positive) One constant per label; the Linux menus and picker say File Manager, the proper name for the app.
- (negative) The macOS key help no longer names Finder.

## Approved deviation: the Trash per platform

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the Trash is Finder's on macOS, and Finder refuses a link to the Trash (error -5000). On Linux, `trash` 5.4.0 with its default features uses the freedesktop Trash, which takes a link. Put Back is Finder's word; the file manager has its own restore.

Decision (owner, 2026-11-28, plan-00025 D5): the link refusal stays on macOS only (`services/write.rs` and `app/write.rs`, `cfg!(target_os = "macos")`). On Linux a link goes to the freedesktop Trash. The dialog's restore sentence is `RESTORE_ONE` and `RESTORE_MANY` in `fmc::settings`: "Finder's Put Back restores it." on macOS, "The file manager's Restore brings it back." on Linux.

Consequences:

- (positive) A Linux user can trash a link, which macOS cannot do through Finder.
- (negative) The Linux Trash is the freedesktop Trash in `~/.local/share/Trash`, not a file manager's own; a file manager without that Trash shows the entry only if it reads the standard location.

## Approved deviation: `open_with` in settings.json and the Open With picker

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `O` needs a list of apps per kind of file. The owner wants the list macOS offers, with the apps set in `settings.json` first (RI-16, "a picker of relevant apps, or the ones set in `settings.json`").

Decision (owner, 2026-11-28, an amendment to plan-00017 that adds D8 and D9):

- D8. `open_with` is a JSON object: a glob pattern to an array of strings, each an app name or an absolute `.app` path, launched as `open -a <value> -- <path>`. A pattern matches with the matcher and precedence of `file_associations`: `Patterns<T>` in `reader/associations.rs` holds both tables, so the one pattern `file_associations` would pick for a file gives its apps. It is not on the Settings page. A bad entry is skipped with a notice that names its pattern: a pattern that does not parse, or a value that is not an array (the pattern is skipped); an item that is not a non-empty string (only the item is skipped).
- D9. The picker's rows, in order: (1) the configured apps, in their order; (2) the apps macOS lists, minus those configured (by `.app` path, or by a configured name equal to the display name) and minus Finder, the default marked `(default)`; (3) Finder, always last, even when the list is empty or fails. A file is revealed (`open -R -- <path>`) and a folder opens (`open -- <path>`). A configured app is not checked before its launch: `open`'s error shows in the footer. `O` works on files and folders. The list is read on a worker, and the picker opens when it lands for the target still shown.

Consequences:

- (positive) A kind of file can name its apps once, and the picker shows them first with no Launch Services call.
- (positive) One matcher serves the highlighting and the apps, so a pattern that wins for one wins for the other.
- (negative) An app named in settings but not installed fails at launch, not in the picker.
- (negative) The menu's scrolling changes every context menu: a long menu is no longer cut at its last row.

Alternatives considered:

- A second matcher for `open_with`: rejected; two precedence rules would drift apart.
- Checking the configured apps before the picker opens: rejected; it needs a lookup per name, and `open` reports the same error.
- The macOS list alone, without the setting: rejected by the owner's D8.

## Decision: several names are renamed or created from one multi-line editor, as a batch

Context: the owner asked (2026-11-30, plan-00031 D5 to D7) for renaming and creating several names at once, as yazi's bulk rename does. yazi opens its list in an editor, shows `old → new` for each change, and asks to continue. The dialogs fmc had were one line, so a list needs its own editor.

Decision (owner, 2026-11-30; plan-00031 D5 to D7):

- One editor serves both: `Alt+r` on the sidebar or the table opens it with the marked entries' names, one per line in path order (the row's name when nothing is marked); `Alt+a` opens it empty. Ctrl+s saves, Esc cancels, and the caret keys, typing, Enter (a new line), and Backspace and Delete edit the lines. The lines and their caret are pure (`lines.rs`); the box is drawn from pieces with line numbers and a caret glyph (`ui/editor.rs`), and it is an overlay like the menu and the dialog, so it takes every key.
- A rename save plans the lines (`bulk.rs` `rename_plan`) and refuses the whole batch with the reason when the line count differs from the names, a line is empty, a line is not one name (`.`, `..`, a `/`, or a NUL), or two lines name one entry in one folder. Entries in different folders may share a name. A name that is not UTF-8 or has a control character refuses the editor, since its line cannot hold it. A plan with no change says `No name changed.`. A valid plan shows its review: `old → new` for each changed line, and Enter runs it, Esc goes back to the lines.
- A taken name is refused on the worker, before the first move (`services/bulk.rs` `rename`): a new name held by an entry the batch does not move stops the batch, and nothing moves. The batch moves each changing entry to a temporary name in its folder first, then to its new name, so a swap or a cycle never needs a name another entry still holds. The deepest entries go first, so a folder and entries inside it can be in one batch (audit-00003, F-07). An error part way through undoes the moves made, in reverse. Renames stay in their folders: a `/` is refused, as a single rename refuses it.
- The marks follow a rename: the old names are unmarked and the new names marked, when the batch succeeded.
- A create save plans the lines (`create_plan`): a blank line is skipped, a trailing `/` makes a folder, and two lines that name one entry are refused. The entries are created on a worker in the folder a new file would go to; a name that is taken is skipped and listed in the footer, and nothing is overwritten. A create has no review: its names are the lines, and a skip is reported, not refused.
- The editor's keys are `Alt+r` and `Alt+a` on the sidebar and the table, in the same contexts as the file actions. `Alt+r` and `Alt+a` were free in the key map (`keys/bindings.rs`).

Consequences:

- (positive) Several names change in one step, and a refusal names the line that caused it before anything moves.
- (positive) A swap or a cycle works, and a batch that fails part way leaves every entry where it began.
- (negative) A rename of an entry that is open in the reader leaves the reader on the old name until the selection moves, as a single rename does (owner check: whether the reader should follow the new name).
- (negative) The undo is best effort: an undo that also fails leaves the batch partly applied, and the footer says which step failed. A create that fails part way keeps the entries it made, as a paste does.

Measured: not measured here; a batch's cost is one rename per entry on the worker.

Alternatives considered:

- A dialog per entry — rejected: a rename of five files would ask five times, and the owner asked for one list.
- OpenTUI's Textarea as the editor — rejected: its focus and keymap would need the same routing the single-line dialog field has, and the lines' rules are easier to test as pure data.
- Renaming in place without temporary names — rejected: a swap would need one name held twice.

Recorded 2026-11-30.

## Decision: the folder menu is the context menu for a folder, opened where no row is

Context: plan-00031 D17 (owner, 2026-11-30) asked for the folder table's empty area, its `..` line, and the sidebar's empty area to open a menu, as the rows do. A row's menu acts on the row, so a folder's acts need the folder they act on.

Decision (owner, 2026-11-30; plan-00031 D17):

- A right-click on a table row selects it and opens the row's menu at the pointer (`app/mouse.rs`). A right-click on the table's `..` line or on the empty area below the rows, and on the details and summary lines, opens the folder menu for the shown folder (`app/folder_menu.rs`). `Space` on the `..` line opens the same menu, since the `..` line is no row. `Space` on a row keeps the row's menu.
- A right-click on a sidebar row opens its menu, as before. A right-click below the sidebar's last row opens the folder menu for the browsed root, which offers Show dotfiles in place of the table's sorts.
- The folder menu's acts run on the folder in its task (`Task::Folder`), not on a row: New file and New folder name a file in that folder, Paste goes into it (`write::paste_into`), Copy Relative Path and Copy Full Path copy the folder's path (`.` for the root), Show in the file manager and Open Folder in Editor take the folder (`open::reveal_path`, `open::editor_at`).
- Select all marks every row of the table, or every row of the sidebar's tree. Sort by is one row for each of name, size, modified time, and extension, as the table's `,` keys sort.
- Menus open at the pointer, clamped to the screen by the menu's frame. Items that cannot apply are dimmed and skipped by the keys, as the existing menu does; Paste is dimmed with an empty clipboard.

Consequences:

- (positive) A folder's acts reach the folder the user pointed at, without a selection step.
- (negative) Right-click and Space are two routes to the same menu; a change to one menu's rows must reach both, which `folder_menu::rows` does by construction.

Recorded 2026-11-30.

## Decision: the context menus set the copy-path items apart with a rule

Context: the owner's screenshot (2026-11-30) showed Copy Relative Path and Copy Full Path in Open's group, so the menu read as one list of open actions.

Decision (owner, 2026-11-30; plan-00032 D3): the menu's groups are opening, copying a path, creating, changing an entry, and deleting, and a rule separates each group from the one before it (`app/write.rs` `Act::group`). The folder menu lists Show in the file manager and Open Folder in Editor before the copy items, so its order matches the row menu's. The row menu, the folder menu, and the sidebar's menus share these rules.

Consequences:

- (positive) A copy of a path is one group of its own, so a misclick on Open does not copy.
- (negative) A menu of the same acts has one rule more than before, so its rows sit one line lower.

Recorded 2026-11-30.
