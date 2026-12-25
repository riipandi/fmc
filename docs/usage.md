# Usage

A tour of the screens, in the order you meet them. [Keys](keymaps.md) lists every key.

## Open a folder or a file

```sh
fmc            # the current folder
fmc <folder>   # a folder, as the root of the file list
fmc <file>     # a file: its folder opens, with the file selected
```

fmc opens with the file list on the left and the reader on the right. Until you open a file, the reader shows the welcome screen. Press `?` to see every key, and `Ctrl+q` or `:q` to quit.

## The file list and the footer

The file list shows the folder as a tree. A changed file carries a git mark: a status letter, and a dot on a folder that holds changes. Ignored entries are dimmed. A scrollbar appears on long lists and long text.

`Tab` moves focus between the file list and the reader. A click focuses the pane under the pointer. A pointer that rests on a row of the file list or the folder table shades that row, and the table's header name under it is underlined when the column sorts. The shade selects and focuses nothing; a pointer that leaves the pane, or a key, clears it. `Ctrl+←` and `Ctrl+→` change the width of the list two columns at a time, and dragging its edge does the same.

From 60 columns up, the footer shows the focused pane, the browsed root (with `~` for your home folder), and the git branch as `⎇ name`. A detached `HEAD` shows its short hash. In the reader, the footer also shows the file's size, line count, language, and position. While a notice shows, the size is left out until the notice clears. The key hints show the keys your `keymap.json` binds, so a key you moved shows its new key. Below 60 columns, the bottom bar lists the keys that work on the current page, and it shows no root or branch.

fmc follows the terminal's background and switches between a dark and a light palette when the background changes. The file list, the folder table, the git marks, and the open file refresh when the files change: fmc watches the folders it shows, and an idle fmc runs no git. The changes screen checks every `poll_seconds`. A change that an editor or an agent makes shows up without a reload. If fmc cannot watch files, it checks every `poll_seconds` instead, and the footer says so once; [Configuration](configuration.md#refresh) has the details.

## Preview

With the file list focused, the file it selects shows in the reader after a short pause. Focus stays in the list, so you can move through a folder and read as you go. Selecting a folder shows its contents as a table (see [Folder view](#folder-view)).

`Enter` opens the file and moves focus to the reader. `p` turns the preview on or off. The `auto_preview` setting decides whether it starts on. The preview is off below 60 columns. A preview reads the first 256 KiB of a large file and says so in the footer (`preview 256 KiB`); `Tab` or `Enter` reads the rest, up to `max_text_size`.

## Folder view

Selecting a folder shows its contents in the reader as a table, after the same short pause as a file. The table has a header line and one row for each entry, in the list's order: folders first, then names. The reader's header shows the folder's path from the browsed root as segments, such as `root › src › app`, and a click on a segment shows that folder. A path too long for the header keeps its last segments behind `…`. The header also gives the folder's entry count.

The first column is the name, and it is always shown, after the reader's text inset and the row's icon. A name too long for its cells is cut in the middle, so its extension stays. A rule runs under the header from the panel's left edge to its right edge. A blank line follows the rows, and below it two dim lines give the selected row in full: its name (a link shows `→ target`), its exact size in bytes (`819 237 bytes`), its octal mode, its created time where the file system keeps one, and its modified time. A narrow pane drops the created time first, then the mode, then the size, and cuts the name in the middle last. The table closes with a summary line: the number of folders and files, the size of the files, and how many entries are hidden (`· 2 hidden`) by the dotfiles choice or the noise list. The columns after the name are the ones `folder_columns` in [Configuration](configuration.md) names: by default size, modified time, permissions, and owner. The git state colours a name: a changed file takes its change's colour, and a folder with changes inside takes the folder's colour. The table has no git column. Each column has a gap of two cells before it, and the size and items columns are right-aligned. A narrow pane keeps the first columns that fit. `kind` shows a file's lowercase extension, `file` when it has none, `other` for a device, pipe, or socket, `folder` for a folder, or `link → target` for a link. A link's size is the size of the link itself. `items` shows how many entries a subfolder holds, `1000+` past a thousand. A folder's count appears when its row is on screen.

A link to a folder does not show a table: the reader keeps what it showed. Only a real folder does.

Below the browsed root, the table's first line is `..`, which shows the folder above: `Enter`, `h`, or a click on it does. While another folder's listing runs, the table stays on screen, dimmed, until the new rows arrive; a listing that takes longer than 150 ms says `reading… N entries` in the summary, for the folder it reads. An empty folder says `Empty folder` with the keys that create an entry, and an unreadable folder shows the reason in place of its rows. With the mouse, a click selects a row, a second click on the same row within 400 ms opens it, a click on a column's header sorts by that column (a second click reverses it), and the wheel scrolls. The sortable headers are name, size, modified time, and extension.

`Tab` moves from the list to the table and back. In the table, `j` and `k` move a cursor over the rows, `Enter` opens a file in the reader or shows a folder in the table, and `h` shows the folder above. `V` starts a range of rows; `Esc` or `Tab` marks it, and a second `V` drops it. `Ctrl+a` marks every row and `Ctrl+r` inverts the marks. The file actions work on the table's cursor row, as they do on the list's selected row: `r` renames it (the caret sits before the extension), `D` moves it to the Trash after a confirm, `c`, `x`, and `v` copy, cut, and paste (a paste goes into the folder the table shows, beside a file), and `s` marks the row and moves down. `Space` opens the context menu for the row. The marks are the same set the list uses. The table sorts by `,` and a letter: `,n` name, `,s` size, `,m` modified time, or `,e` extension, and a capital reverses it. Folders stay first, and the header of the column it sorts by shows an arrow. The names sort naturally, so `scroll-2` comes before `scroll-10`. The marks are the list's own, and each folder keeps its cursor for the session. [Keys](keymaps.md#table) lists every key.

`M` bookmarks the folder under the cursor (the table's folder when the table has the focus, else the selected folder in the list), and a second `M` unmarks it. `'` lists the bookmarks, `Z` lists the frequent folders, most often and most recently shown first. Type to narrow either list; Up and Down move, Enter shows the folder in the table and selects it in the list, and Esc closes the list. A folder the table shows counts as a visit when it is shown, not when its rows refresh.

`f` filters the table by name as you type: the rows narrow to the names the text matches, the summary counts the rows left, and the filter stays with its folder for the session. Enter keeps the filter and closes its line, Esc closes the line and keeps the filter, and a second Esc clears it. `Alt+v` starts a range like `V`, and ending it unmarks its rows instead of marking them. `Y` copies the name of the row. `Ctrl+f` and `Ctrl+b` page the table down and up.

The table refreshes when the folder changes on disk. A file created, renamed, or removed in it shows after a short pause, and its git mark follows.

With the reader focused, the scroll keys move the rows, and the bar and the wheel do too. `q` closes the table. In the list, `Enter` on a folder still opens or closes it, and the focus stays in the list. Below 60 columns, `Enter` on a folder opens its table as a page, as it opens a file: `‹`, `q`, and `Esc` go back, the folder stays open in the list, and `h` closes it.

On a narrow pane the table drops columns from the end, so the first columns you chose stay, and the name keeps at least 16 cells.

## Text

Text files show line numbers and syntax colours. `j` and `k` scroll, `gg` and `G` go to the top and bottom, and `120G` goes to line 120. `[` and `]` scroll by the `reader_jump` setting. `w` wraps long lines. `Ctrl+o` and `Alt+i` go back and forward through the places you opened.

A file over 1 MiB shows its first 1 MiB.

`/` searches the file. `Enter` goes to the next match, and `n` and `N` step through the matches. `Esc` ends the prompt and keeps the matches. The search prompt takes the same caret keys as the finder.

## Images and binary files

PNG, JPG, GIF, and WEBP files open scaled to fit the reader. Their size and format show in the footer.

Any other binary file, and any text file that is not UTF-8, shows a notice with its name and size. The notice offers three choices: `t` reads the file as text, `X` opens the hex view, and `o` opens the file in its default app. Each choice is also a button you can click.

As text, the reader shows the first 1 MiB and a `lossy` badge. A byte that is not UTF-8 shows as `�`. A control byte shows as its symbol, such as `␀` for NUL and `␛` for escape. Search, wrap, selection, and copy work as they do for any text. `X` switches to the hex view, and `t` switches back.

The hex view shows each row's offset, its bytes in hex, and the same bytes as ASCII. A byte that does not print shows as a dot. A row holds 32, 16, 8, or 4 bytes, as many as the pane fits. The colours tell apart NUL, printable text, whitespace, other control bytes, and bytes above ASCII. The view reads only the part of the file on screen, so a file of several gigabytes opens at once.

The scroll keys move the view by rows. `gg` and `G` go to the start and the end. `:` followed by an offset jumps there: `:0x1f40` in hex, `:8000` in decimal, or `:50%` for halfway. `/` searches the whole file for a string and ignores the case of ASCII letters. `Enter` finds the next hit and `Shift+Enter` the one before, wrapping at the ends. Each hit is marked in both columns, and the footer shows its position or `no matches`. `Esc` closes the prompt and keeps the search, so `n` and `N` step through the hits. A search of a large file runs in the background, and the view keeps scrolling meanwhile.

## SQLite databases

A SQLite database opens as a list of its tables and views. fmc finds it by its first bytes, so the name does not matter: `.db`, `.sqlite`, `.gpkg`, and a file with no extension all open. An empty or encrypted file shows as it did before.

Each row names a table or a view, its kind, its number of columns, and its number of rows. A preview from the file list counts no rows. Once the reader has the focus, fmc counts the tables one by one; a table that takes more than 2 seconds shows `–`, and so does a view, which is never counted. Leaving the reader stops the counts.

`Enter`, or a second click, opens the table as a grid of its rows. `j` `k` move a row and `h` `l` a column (`H` `L` five); `gg` and `G` go to the first and last row, and `120G` to row 120. The header stays while the rows scroll, and the line under the grid gives the value under the cursor with its type and size. `[` and `]` belong to the row page below.

`Enter` again opens the row on a page of its own, one field a line, with each value whole and wrapped: the way to read a wide table, or any table on a phone. `j` `k` move between fields, the page keys and the wheel scroll, and `[` `]` go to the previous and next row. A value past 1 MiB shows its first part and says how much.

`y` copies the value under the cursor, and `Y` the row as JSON: numbers stay numbers, `NULL` becomes `null`, and a blob becomes its size (`{"blob_bytes": 1234}`). A value past 1 MiB, or a blob, is not copied. `Space` or a right click opens a menu with the page's actions.

`f` or `/` filters: on the list of tables by name, and in a grid by a text in any value of a row, whatever the case of its ASCII letters. The rows narrow as you type, and the first ones show while a long table is still searched. `Enter` or `Esc` closes the filter's line and keeps the filter, and `Esc` again clears it. The `Space` menu also filters by the value under the cursor.

`,s` sorts the grid by the column under the cursor, `,S` the other way, `,n` goes back to the table's own order, and a click on a column's header sorts by it. A filter and a sort cover the whole table, then list up to 1,000,000 rows of the answer. Each database keeps its filter and sort until you quit.

A table with a rowid is read as you go, so millions of rows stay quick. A view, a virtual table, and a table without a rowid are read once, up to 10,000 rows, and a `first 10,000 rows` label shows when there are more.

`m` shows the schema of the table under the cursor, or of the open one: its columns with their types and keys, its indexes, its foreign keys, and its `CREATE` text. `m` returns. `Backspace` goes up one page, and from the list back to the file list. On a narrow terminal `‹` does the same, and the bottom bar's `Schema` button switches to the schema and back with a tap. `r` reads the database again, and `X` and `t` still show the file's bytes.

`Q` opens a page where you write a query. `Ctrl+s` runs it, one statement at a time, and its rows show in a grid under the text. `Esc` leaves the text for the rows, where the grid keys, the row page, `y`, `Y`, `f`, and the sort work as they do on a table; `Q` goes back to the text, and `r` runs the query again and keeps the filter and the sort. A second `Esc` leaves the page, which also stops a query that still runs. The text is kept until you quit, and nothing runs until you press `Ctrl+s` or `r`. Only reading is allowed: a statement that would change anything is refused. A result holds up to 10,000 rows, and a sort or a grouping that needs more than 256 MiB of memory stops with a message. On a database that uses a rollback journal, another program may be unable to commit while your query runs.

While another program writes the database, the list and the grid follow it, and the cursor stays on its row. Row counts are taken again at most every 5 seconds. On a database that uses a rollback journal a count holds off the other program's commits, so fmc also waits 100 times as long as the last count took: 30 seconds for a count of 0.3 seconds. A count that may be old shows `~` before it, as in `~5,000,000`, and `r` counts at once. A filtered or sorted grid, a view, and a query's result keep their rows and take a `changed` label; `r` builds them again.

fmc never changes a database and leaves no file beside it. A database in WAL mode whose `-wal` file cannot be read without writing shows the rows of its last checkpoint, with a `WAL not read` label. While fmc reads a database that uses a rollback journal, another program's commit can wait until the read ends, or fail if that program does not wait for locks. Such a database is read again at most once a second while it is written; counting a very large table takes longest. A sort, a filter, or a query holds that wait for as long as it runs, once. fmc never shows rows that another program changed while they were read: it reads them again, or says `database is locked`, and `r` reads again.

## Markdown

Markdown files open rendered: headings, emphasis, links, lists, task boxes, quotes, tables, and code blocks on a panel. Headings keep their `#` markers in the heading colour, so the level shows without a larger font. `m` switches to the source, with line numbers, and back. Alerts, badges, simple HTML, and image tables are described in [Markdown](markdown.md).

Front matter at the top of a file, between `---` lines (YAML) or `+++` lines (TOML), shows as a highlighted code block in the rendered view. `m` shows the file as it is.

A local image on a line of its own draws as a picture in the rendered view. So does an HTML `<img>` or `<picture>` block that holds only headings, paragraphs, links, and centring. The picture is as wide as its `width` attribute, or its own width, and never wider than the pane. It is no taller than about three fifths of the viewer. In the dark theme, a `<picture>` shows its dark source. `align="center"` centres it.

A remote image, an SVG, a file outside the folder you browse, a missing file, and a file that cannot be decoded draw a box with the reason. `Enter` or a click shows the reason in the footer. While a picture loads, its box keeps the picture's rows. `Enter` opens the first picture whose top is on screen, and a click opens the picture under the pointer. The image view shows the picture, and `Ctrl+o` returns to the Markdown at the same scroll. The file list's selection does not move. An image inside a sentence, a list, or a quote shows its alt text.

A `mermaid` code fence draws as a box diagram at the reader's width. A diagram too wide for the reader, or one fmc cannot draw, shows its source in a frame with the reason.

`/` searches the rendered text as you read it, so `**Harry** Potter` matches `Harry Potter`. Every match is marked, and the current one has its own colour. `n` and `N` step through them.

## Changes screen

`d` opens the changes screen. It lists every file that git reports as changed, with a status letter (`M` modified, `A` added, `D` deleted, `R` renamed, `T` type change, `U` conflict, `?` untracked), its index marks, and its line counts. The diff of the selected file shows on the right.

- `a` stacks every file's diff. `a` again shows one file.
- `s` shows the diff side by side, when the reader is 60 columns or wider.
- `c` folds a file, and `x` shows more context lines.
- `n`, `N`, `]`, and `[` move between hunks. `o` opens the file at the current hunk in the reader.
- `r` reloads the list and the diff.

`d` or `q` returns to browsing.

## Git signs

Inside a git repository, the reader marks the lines that differ from `HEAD`. A strip left of the line numbers shows an added line in green and a changed line in yellow. A red `▁` or `▔` marks where lines were removed. The rendered Markdown view marks its changed blocks the same way, beside each block. The `git_gutter` setting turns both off.

## Find a file

`/` in the file list opens the finder. Its matches replace the tree until you press `Esc`, and then the tree returns where it was. The query has a caret. `←` and `→` move it, and `Option` or `Ctrl` with them moves by word. The other [text field keys](keymaps.md#text-fields) also work.

Typing filters by name. By default (`substring`), every word of the query must appear in the path, ignoring case, and the finder lists up to 200 matches with the total. `Ctrl+F` switches to fuzzy matching. The whole query is then one pattern whose letters must appear in order anywhere in the path. The best matches come first, and the matched letters are highlighted. The footer shows `fuzzy` while fuzzy matching is on, including before you type a letter. The `find_mode` setting picks the starting mode, until you flip it with `Ctrl+F` in a folder; that flip is kept for the folder.

`Enter` opens the file, or reveals the folder that matched. `Tab` switches to search inside the files. From two characters on, the finder lists the matching lines, and the highlighted line shows in the reader. `Enter` opens that file at the line, and `n` and `N` step through the matches.

The finder searches the whole folder, not a sample of it. Before it lists anything it reads the folder's entries, and the footer counts them as `searching… 36,864 files`; the list stays empty until that count is final. The read stops at 2,000,000 entries or after 30 seconds, whichever comes first, and the footer says where it stopped: `stopped at 2,000,000 files (the 2,000,000 entry limit)` or `stopped at 91,004 files (the 30 s limit)`. A name search then covers the entries it read, and it says so after its count, as `1 match, stopped at …`. A text search covers the same entries and states its own limit after its count: `stopped after 64 MiB of text` once it has read 64 MiB. At 200 hits it says `first 200 matches`, as before. Closing the finder stops the read. Dotfiles stay out of the search while they are hidden.

## Copy

Drag across text to select it. The selection stays on screen until you press `y`, which copies it, or `Esc`, which clears it. With nothing selected, `y` copies the path of the current file.

## Manage files

The file list creates, renames, copies, moves, and deletes files. Each action works on the selected row, inside the folder fmc opened.

- `a` creates a file. A name ending in `/` creates a folder, and `A` creates a folder.
- `r` renames the row.
- `Alt+r` renames the marked rows, or the selected row, in one editor with one name per line. Ctrl+s lists each `old → new`, and Enter renames them. A name that is taken, a line that is empty, and a line with a `/` stop the whole batch and say why; the editor keeps your lines. A rename that fails part way is undone.
- `Alt+a` creates several entries in one editor, one name per line in the folder a new file would go to. A trailing `/` makes a folder. A name that already exists is skipped and listed, and nothing is overwritten.
- `R` duplicates the row. A name dialog opens with the name a paste would give, such as `sophie-neveu copy.md`. `Return` copies the row into the same folder under the name you type. A copy of a folder keeps its links as links.
- `c` copies the marked rows, or the selected row when none is marked. `x` cuts them, and `v` pastes them into the selected folder, or beside the selected file. A cut row stays dimmed until you paste it or press `Esc` to drop the cut. The menu's Copy, Cut, and Paste entries say how many rows they take, as in `Copy 3 items`.
- `D` or `Delete` moves the marked rows, or the selected row, to the Trash. A dialog names them, up to five, then gives the count of the rest. fmc checks every entry before the first one moves. If one was replaced after the dialog opened, the whole delete stops. The dialog selects Cancel, so `Return` keeps the file.
- A link cannot go to the Trash on macOS, because Finder refuses it. `D` on a link, or on marks that include one, says so and moves nothing. On Linux, a link goes to the freedesktop Trash like any other entry.
- Finder's Put Back restores a trashed item on macOS. On Linux, the file manager's Restore does. The first delete asks macOS for permission to let fmc control Finder.
- `Space`, or a right-click on a row, opens a menu with the same actions and Duplicate. Paste is dimmed until you copy or cut something. The menu also copies a row's path: Copy Relative Path gives the path from the browsed folder, with `/`, and Copy Full Path gives the path fmc shows. With marks, each copies every marked path, one per line, in the order the tree lists them.
- A right-click on the table's empty area, on its `..` line, or on the sidebar's empty area below the last row opens the folder menu: New file, New folder, Paste, Select all, Sort by (or Show dotfiles in the sidebar), Copy Relative Path, Copy Full Path, Show in the file manager, and Open Folder in Editor. Its acts run on the folder it was opened on. `Space` on the `..` line opens the same menu. Paste is dimmed with an empty clipboard, and the keys skip a dimmed row.
- `s` marks the row and moves down one row. `S` clears every mark. A marked row shows `✓`, and the footer counts the marks. Marks stay while you scroll or fold a folder. An entry that leaves the folder takes its mark with it. `Esc` drops a copy or cut first, then the marks. The finder and the changes screen have no marks.

fmc never overwrites a file. A name that is taken is refused with a notice, and the dialog stays open for another name. A paste into a folder that already has the name takes `copy`, then `copy 2`, before the extension. A copy of a folder keeps its links as links, and fmc does not follow them.

A paste runs in the background. The footer says `copying` or `moving` while it runs, and `copying 2 of 5…` for several rows. The rows move one at a time. The first error stops the paste, and the footer says how many rows landed. A second paste waits until the first one finishes.

There is no undo beyond the Trash. `r`, `R`, and `a` work on one row. `Alt+r` and `Alt+a` work on several, and copy, cut, paste, and delete work on every marked row.

## Open in other apps

fmc hands a file or a folder to the platform's launcher: `open` on macOS, and `xdg-open` on Linux. The app that opens it does what it normally does. fmc writes nothing.

- `o` opens the selected row, or the file in the reader, with the app the platform picks. A folder opens in Finder (macOS) or File Manager (Linux). A file that fmc cannot show, such as a binary, shows a notice that names this key.
- `O` opens a picker. It lists the apps set for the file in [`open_with`](configuration.md#opening-in-other-apps), then the apps the platform lists for it, with the default marked, then Finder (macOS) or File Manager (Linux), which is always last. That row reveals a file and opens a folder. `Enter` opens the file with the app you pick, and `Esc` closes the picker with nothing opened. A long list scrolls with the arrows, or `j` and `k`.
- `e` opens the browsed folder in the editor set by [`editor`](configuration.md#opening-in-other-apps). When `editor` is empty, it opens the folder in Finder (macOS) or File Manager (Linux).
- `E` shows the selected row, or the file in the reader, in Finder (macOS) or File Manager (Linux). On macOS the item is selected in its folder. On Linux the file manager cannot select a file, so `E` opens the row's folder instead.
- `Space` opens a menu. On a row it offers Open, Open With…, and Show in Finder (macOS) / File Manager (Linux). On empty space it offers Open Folder in Editor.

The footer reports the launch. It says `Opened <name>.` when the launch works, or gives the reason the launcher reports when it fails. On Linux, a missing `xdg-open` or `gio` is named in the footer.

## Help

`?` shows the key list as tables in the reader, in place of the document. `?` or `Esc` brings the document back, with its scroll position and search.

## Settings page

`Ctrl+,` opens the Settings page in the content area. `:settings`, or `:set`, opens the same page in any terminal. The page lists the sixteen settings that fmc saves, in three groups, Browsing, Reading, and Appearance. Under the list, it names the selected setting's key in `settings.json` and says what the setting does. On a short screen the list scrolls to follow the selected setting, and the key and its help stay at the bottom. The [configuration](configuration.md) page describes each key.

- `j` and `k`, or the arrows, move between the rows.
- `Enter` or `Space` changes the selected row. A setting that is on or off flips. A choice, such as `theme_mode` or `find_mode`, moves to its next value. `h` and `←` step a choice back, and `l` and `→` step it forward. A choice stops at its first and last values.
- `sidebar_jump`, `reader_jump`, `poll_seconds`, `tab_width`, `max_text_size`, `diff_context`, and `diff_context_wide` are numbers. `Enter` opens a dialog with the value in its field and the whole numbers it takes. Type one of them, and press `Return`.
- Each change applies at once and saves at once to `settings.json`. A theme change repaints the screen at once. A save that fails takes the value back and says why in the footer.
- `Esc` or `q` closes the page, and the screen you were on is still there.

While the page is open, it takes every key except `Ctrl+q` and `Ctrl+c`, and a click outside it does nothing. Below 60 columns, the page is one page of the stack, and `q` or `Esc` returns to the file list.

## Layouts by width

fmc changes its layout with the width of the terminal.

- **80 columns and wider.** The file list and the reader sit side by side. A sidebar icon at the start of the status bar shows and hides the list: a click on it, or `Ctrl+/`, does the same.
- **60 to 79 columns.** The list sits beside the reader and hides while a document is open. A `›` at the start of the reader's title shows the list, and a `‹` at the start of the list's title hides it. `Ctrl+/` works here too.
- **Below 60 columns.** The two panes become two pages. The file list fills the screen, and `Enter` opens a file, or a folder's table, full screen. The `‹` in the header goes back, and so do `q` and `Esc`. The bottom bar shows the page's keys as words, and each word is a tap: `Find`, `Changes`, and `Keys` on the list, and `Back`, `Search`, and `Keys` on the reader. A tap acts when the finger lifts without moving, so a swipe never opens a file. Below 60 columns the welcome card is not shown.
