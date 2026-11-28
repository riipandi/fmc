# Usage

A tour of the screens, in the order you meet them. Every key is listed in [Keys](keymaps.md).

## Open a folder or a file

```sh
fmc            # the current folder
fmc <folder>   # a folder, as the root of the file list
fmc <file>     # a file: its folder opens, with the file selected
```

fmc opens with the file list on the left and the reader on the right. `?` shows every key, and `Ctrl+q` or `:q` quits.

## The panes

The file list shows the folder as a tree. Each file has a git mark when git reports a change: a status letter, and a dot on a folder that holds changes. Ignored entries are dimmed. A scrollbar appears on long lists and on long text.

`Tab` moves focus between the two panes, and a click focuses the pane under the pointer. `Ctrl+←` and `Ctrl+→` change the list's width two columns at a time, and dragging its edge does the same.

The footer names the pane, then the browsed root (with `~` for the home folder) and the git branch as `⎇ name` (a detached `HEAD` shows its short hash), from 60 columns up. A reader's footer then names the file's line count, language, and position. Below 60 columns the bottom bar shows the page's words and no root or branch. The footer then lists the keys that work here.

fmc follows the terminal's background and switches between a dark and a light palette when the background changes. The tree, the open file, and the changes refresh by themselves, about every two seconds, so a file that an editor or an agent changes shows up without a reload.

## Preview

With the file list focused, the file it selects shows in the reader after a short pause. The focus stays in the list, so you can move through a folder and read as you go. Selecting a folder leaves the reader as it is.

Enter opens the file and moves focus to the reader. `p` turns the preview off or on, and `auto_preview` in the [settings](configuration.md) sets where it starts. Preview is off in the narrow layout below 60 columns.

## Text

Text files show line numbers and syntax colours. `j` and `k` scroll, `gg` and `G` go to the top and bottom, `120G` goes to line 120, and `[` and `]` scroll by the `reader_jump` setting. `w` wraps long lines. `Ctrl+o` and `Alt+i` go back and forward through the places you opened.

A file over 1 MiB shows its first 1 MiB.

`/` searches the file. `Enter` goes to the next match, `n` and `N` step through the matches, and `Esc` ends the prompt and keeps them. Its query takes the same caret keys as the finder's.

## Images and binary files

PNG, JPG, GIF, and WEBP files open scaled to fit the reader, with their size and format in the footer. Any other binary file, or a text file that is not UTF-8, shows a short notice with its name and size, and three choices: `t` to read it as text, `X` for the hex view, and `o` to open it in its default app. Each choice is also a button you can click.

As text, the reader shows the first 1 MiB with a `lossy` badge. A byte sequence that is not UTF-8 shows as `�`, and a control byte as its symbol, such as `␀` for NUL and `␛` for escape. Search, wrap, selection, and copy work as in any text. `X` switches to the hex view, and `t` back.

The hex view shows each row's offset, its bytes in hex, and the same bytes as ASCII, with a dot for a byte that does not print. A row holds 32, 16, 8, or 4 bytes, as many as the pane fits. The colours tell the kinds of byte apart: NUL, printable text, whitespace, other control bytes, and bytes past ASCII. It reads only the part of the file on screen, so a file of several gigabytes opens and scrolls at once. The scroll keys move it by rows, `gg` and `G` go to the start and the end, and `:` followed by an offset jumps there: `:0x1f40` in hex, `:8000` in decimal, or `:50%` for halfway. `/` searches the whole file for a string, ignoring the case of ASCII letters: type it, then Enter finds the next hit and Shift+Enter the one before, wrapping at the ends. The hit is marked in both columns, and the footer says where it is, or `no matches`. `Esc` closes the prompt and keeps the search, so `n` and `N` step through the hits. A search of a large file runs in the background, and the view keeps scrolling meanwhile.

## Markdown

Markdown files open rendered: headings, emphasis, links, lists, task boxes, quotes, tables, and highlighted code blocks. Headings keep their `#` markers in the heading's colour, so the level shows without a bigger font. `m` switches to the source, with line numbers, and back.

Front matter at the top of a file, between `---` lines (YAML) or `+++` lines (TOML), is a highlighted code block in the rendered view, and `m` shows the file as it is.

A local image that is a paragraph of its own draws as its picture in the rendered view, and so does an HTML `<img>` or `<picture>` block that holds nothing else but headings, paragraphs, links, and centring. The picture is as wide as its `width` attribute or its own width, never wider than the pane, and no taller than about three fifths of the viewer. In the dark theme a `<picture>` shows its dark source. `align="center"` centres it. A remote image, an SVG, a file outside the folder you browse, a missing file, and a file that cannot be decoded draw a box with the reason, and `Enter` or a click says why in the footer. While a picture is read, its box keeps the picture's rows. `Enter` opens the first picture whose top is on screen, and a click on a picture opens that one. The picture shows in the image view, and `Ctrl+o` goes back to the Markdown at the same scroll. The tree's selection does not move. An image inside a sentence, a list, or a quote shows its alt text. `m` shows the file as it is.

A `mermaid` code fence is drawn as a box diagram at the reader's width. A diagram too wide for the reader, or one fmc cannot draw, shows its source in a frame with the reason.

`/` searches the rendered text as you read it, so `**Harry** Potter` matches `Harry Potter`. Every match is marked and the current one has its own colour. `n` and `N` step through them.

## Changes

`d` opens the changes screen: every file git reports as changed, with a status letter (`M` modified, `A` added, `D` deleted, `R` renamed, `T` type change, `U` conflict, `?` untracked), its index marks, and its line counts. The diff of the selected file shows on the right.

- `a` stacks every file's diff, and `a` again goes back to one file.
- `s` shows the diff side by side when the reader is 60 columns or wider.
- `c` folds a file, and `x` shows more context lines.
- `n`, `N`, `]`, and `[` move between hunks, and `o` opens the file at the current hunk in the reader.
- `r` reloads the list and the diff.

`d` or `q` returns to browsing.

## Git signs

Inside a git repository, the reader marks the lines that differ from `HEAD`. A strip left of the line numbers shows an added line in green and a changed line in yellow. A red `▁` or `▔` marks where lines were removed. The rendered Markdown view marks its changed blocks in the same way, beside each block. `git_gutter` in the settings turns both off.

## Find a file

`/` in the file list opens the finder. Its matches replace the tree until you press `Esc`, and the tree returns where it was. The query has a caret: `←` and `→` move it, and `Option` or `Ctrl` with them moves by word, with the other [text field keys](keymaps.md#text-fields).

Typing filters by name. By default (`substring`) every word of the query must appear in the path, ignoring case, and up to 200 matches are listed with the total. `Ctrl+F` switches to fuzzy matching: the whole query is one pattern whose letters must appear in order anywhere in the path, the best matches come first, and the matched letters are highlighted. `find_mode` in the settings sets the start. The footer names `fuzzy` while it is on, including before the first letter.

`Enter` opens the file, or reveals the folder that matched. `Tab` switches to search inside the files. From two characters on, it lists the matching lines, and the highlighted line shows in the reader. `Enter` opens that file at the line, and `n` and `N` keep stepping through the matches.

## Copy

Drag across text to select it. The selection stays on screen until you press `y`, which copies it, or `Esc`, which clears it. With nothing selected, `y` copies the path of the current file.

## Managing files

The file list creates, renames, copies, moves, and deletes files. Each action works on the selected row, inside the folder fmc opened.

- `a` creates a file. A name ending in `/` creates a folder, and `A` creates a folder.
- `r` renames the row. `R` duplicates it: a name dialog opens with the name a paste would give (`sophie-neveu copy.md`), and Return copies the row into the same folder under the name you type. A copy of a folder keeps its links as links.
- `c` copies the marked rows, or the selected row when none is marked, and `x` cuts them. `v` pastes them into the selected folder, or beside the selected file. A cut row is dimmed until it is pasted or the cut is dropped with `Esc`. Copy, Cut, and Paste in the menu say how many rows they take, as `Copy 3 items`.
- `D` or `Delete` moves the marked rows, or the row when none is marked, to the Trash, after a dialog that names them (up to five, then the count of the rest). Every entry is checked before the first one moves: one that was replaced since the dialog opened stops the whole delete. A link cannot go to the Trash on macOS, since Finder refuses it: `D` on a link, or on marks that include one, says so and moves nothing. On Linux a link goes to the freedesktop Trash like any other entry. The dialog selects Cancel, so Return keeps the file. Finder's Put Back restores a trashed item on macOS; on Linux, the file manager's Restore does. The first delete asks macOS for permission to let fmc control Finder.
- `Space`, or a right-click on a row, opens a menu with the same actions, and Duplicate. Paste is dimmed until something is copied or cut.
- `s` marks the row and moves down one row, and `S` clears every mark. A marked row shows `✓`, and the footer counts the marks. Marks stay while you scroll or fold a folder, and an entry that leaves the folder takes its mark with it. `Esc` drops a copy or cut first, then the marks. The finder and the changes screen have no marks.

fmc never overwrites. A name that is taken is refused with a notice, and the dialog stays open for another name. A paste into a folder that has the same name takes `copy`, then `copy 2`, before the extension. A copy of a folder keeps its links as links, and fmc does not follow them. A paste runs in the background, and the footer says `copying` or `moving` while it runs, with `copying 2 of 5…` for several rows. The rows go one at a time: the first error stops the paste and the footer says how many landed. A second paste is refused until the first one finishes.

There is no undo beyond the Trash. `r`, `R`, and `a` work on one row; the copy, cut, paste, and delete keys work on every marked row.

## Opening in other apps

fmc hands a file or a folder to the platform's launcher (macOS, or Linux through `xdg-open`), and the app that opens it does what it does with the file. fmc writes nothing.

- `o` opens the selected row, or the file in the reader, with the app the platform picks for it. A folder opens in Finder (the file manager on Linux). A file fmc cannot show, such as a binary, shows a notice that names this key.
- `O` opens a picker. It lists the apps set for the file in [`open_with`](configuration.md#opening-in-other-apps), then the apps the platform lists for it (the default is marked), then Finder (the file manager on Linux). Finder is always last: it reveals a file and opens a folder. Enter opens the file with the row you pick, and Esc closes the picker with nothing opened. A long list scrolls with the arrows or `j` and `k`.
- `e` opens the browsed folder in the editor that [`editor`](configuration.md#opening-in-other-apps) names, or in Finder (the file manager on Linux) when `editor` is empty.
- `E` shows the selected row, or the file in the reader, in Finder, selected in its folder. On Linux there is no selection in the file manager: `E` opens the row's folder instead.
- `Space` opens the menu with these actions: Open, Open With…, and Show in Finder on a row, and Open Folder in Editor on empty space.

A launch reports in the footer: `Opened <name>.` when it works, or the reason the launcher gives when it does not. On Linux, a missing `xdg-open` or `gio` is named in the footer.

## Help

`?` shows the key list as tables in the reader, in place of the document. `?` or `Esc` brings the document back, with its scroll position and search.

## Settings

`Ctrl+,` opens the Settings page in the content area, and `:settings` (or `:set`) opens the same page on any terminal. It lists the eight settings fmc saves in two groups, Browsing and Appearance, each with its value. Under the list it names the selected setting's key in `settings.json` and says what it does. The keys are described in [Configuration](configuration.md).

- `j` and `k`, or the arrows, move between the rows.
- `Enter` or `Space` changes the selected row. A setting that is on or off flips. A choice, such as `theme_mode` or `find_mode`, moves to its next value. `h` and `←` step a choice back, and `l` and `→` step it forward. A choice stops at its first and last value.
- `sidebar_jump` and `reader_jump` are numbers. `Enter` opens a dialog with the value in its field; type a whole number of 1 or more, and press Return.
- Each change applies at once and is saved at once to `settings.json`. A theme change repaints the screen at once. A refused save takes the value back and says why in the footer.
- `Esc` or `q` closes the page, and the screen you were on is still there.

While the page is open it takes every key, except `Ctrl+q` and `Ctrl+c`, and a click does nothing outside it. Below 60 columns the page is a page of the stack, and `q` or `Esc` goes back to the list.

## Layouts by width

fmc changes its layout with the width of the terminal.

- **80 columns and wider.** The file list and the reader sit side by side. A `«` on the list's border hides the list, and a `»` on the reader's left border shows it again. `Ctrl+/` does the same.
- **60 to 79 columns.** The list sits beside the reader and hides while a document is open. A `›` at the start of the reader's title shows the list, and a `‹` at the start of the list's title hides it. `Ctrl+/` works here too.
- **Below 60 columns.** The two panes become two pages. The file list fills the screen, and Enter opens a file full screen. The `‹` in the header goes back, and so do `q` and `Esc`. The bottom bar shows the page's keys as words, and each word is a tap: `Find`, `Changes`, and `Keys` on the list; `Back`, `Search`, and `Keys` on the reader. A tap acts when the finger lifts without moving, so a swipe never opens a file. There is no welcome screen.
