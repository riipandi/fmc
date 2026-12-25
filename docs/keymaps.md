# Keys

Press `?` inside fmc to see this list in the reader. The screens are explained in [Usage](usage.md).

The file manager is Finder on macOS and File Manager on Linux; the rows that name it say "the file manager" on both.

## Browse

| Action | Keys |
| --- | --- |
| move | `j` `k` `↑` `↓` |
| top / bottom | `gg` `G` |
| jump the list or reader | `[` `]` |
| open file, toggle folder | `Enter` |
| expand a folder | `l` `→` |
| collapse a folder or go back | `h` `←` `Backspace` |
| open the folder above | `-` |
| find a file by name; Tab: text in files; Ctrl+F: fuzzy on or off | `/` |
| auto-preview on or off | `p` |
| resize the list, or drag its edge | `Ctrl+←` `→` |

The file the list selects shows in the reader after a short pause, and the focus stays in the list. `p` turns that preview off or on for the session, and `auto_preview` in the settings sets the start. In the list, `[` and `]` move the selection by `sidebar_jump` rows and scroll the reader by `reader_jump` lines. On the changes screen they step through the hunks. See [Configuration](configuration.md).

## Table

The folder table is the reader's pane while a folder is selected: `Tab` moves to it from the file list, and `Tab` returns. Its cursor is the row the keys act on; each folder keeps its cursor for the session.

| Action | Keys |
| --- | --- |
| move the selected row | `j` `k` `↑` `↓` |
| top / bottom | `gg` `G` |
| page down and up; half a page | `Ctrl+f` `Ctrl+b` `b` `Ctrl+d` `Ctrl+u` |
| open the file in the reader; show the folder in the table | `Enter` |
| show the folder above, not above the browsed folder | `h` `←` `Backspace` |
| select a range of rows: Esc or Tab marks it; a second V drops it | `V` |
| select a range that unmarks its rows when it ends | `Alt+v` |
| filter the rows by name as you type; Enter keeps the filter, Esc closes the line, a second Esc clears it | `f` |
| copy the name of the row (or of the sidebar's selected entry) | `Y` |
| bookmark the folder, or unmark it | `M` |
| pick a bookmark; Enter shows it | `'` |
| pick a frequent folder, the most visited first | `Z` |
| mark every row | `Ctrl+a` |
| invert the marks of the rows | `Ctrl+r` |
| sort by name, size, modified, or extension; a capital reverses it | `,n` `,s` `,m` `,e` |
| new file, new folder, rename, duplicate | `a` `A` `r` `R` |
| rename the marked rows, or the row, in one editor | `Alt+r` |
| create several entries in one editor; a trailing / makes a folder | `Alt+a` |
| move the marked rows, or the row, to the Trash | `D` `delete` |
| copy, cut, and paste the marked rows, or the row | `c` `x` `v` |
| mark the row and move down; clear the marks | `s` `S` |
| context menu: the row's, or the folder's on the `..` line | `space` |
| open the row in its app, the editor, the file manager, or a picked app | `o` `e` `E` `O` |

## Files

The file acts work on the selected row, or on every marked row when some are marked.

| Action | Keys |
| --- | --- |
| context menu for the row | `space` |
| new file; a name ending in / makes a folder | `a` |
| new folder | `A` |
| rename | `r` |
| duplicate the row under a new name | `R` |
| copy the marked rows, or the row | `c` |
| cut the marked rows, or the row; a paste moves them | `x` |
| paste into the folder, or beside the file | `v` |
| move the marked rows, or the row, to the Trash | `D` `Delete` |
| mark the row and move down | `s` |
| clear the marks | `S` |
| open in the default app; a folder opens in the file manager | `o` |
| pick an app to open the row with | `O` |
| open the folder in the editor from settings, or in the file manager | `e` |
| show the row in the file manager | `E` |

## Find a file

`/` in the file list opens the finder. Its matches replace the tree until it closes.

| Action | Keys |
| --- | --- |
| filter by name: every word must appear in the path (or, when fuzzy is on, the whole query in order); in text search, the lines that contain the text | type |
| flip name matching between substring and fuzzy (saved for this folder); the footer says `fuzzy` when it is on | `Ctrl+F` |
| delete the character before the caret | `Backspace` |
| switch between file names and text in files | `Tab` |
| move the caret by character; the [text field](#text-fields) keys edit by word and by line | `←` `→` |
| move the highlight; on a text hit the reader shows its line in a preview | `↑` `↓` |
| open the file, at the line for a text hit; reveal the folder the query found; with no text, open or toggle the row | `Enter` |
| close the finder; the tree is back where it was | `Esc` |

Text search starts at two characters and lists at most 200 hits, ten from one file.

## Text fields

The name field of a dialog (a new file or folder, a rename), the finder's query, the search in a file, and the `:` line hold one line, each with a caret. The same keys edit all four. These keys are not in the `?` list.

| Action | Keys |
| --- | --- |
| insert at the caret | type |
| delete the character before the caret | `Backspace` |
| move the caret by word | `Option+←` `Option+→` `Option+B` `Option+F` `Ctrl+←` `Ctrl+→` |
| delete the word before the caret | `Option+Backspace` `Ctrl+W` |
| delete the word after the caret | `Option+Delete` `Option+D` |
| move the caret to the start or the end of the line | `Cmd+←` `Cmd+→` `Ctrl+A` `Ctrl+E` |
| delete to the start of the line | `Cmd+Backspace` `Ctrl+U` |
| delete to the end of the line | `Ctrl+K` |
| in a dialog, move the focus between the field and the buttons | `←` `→` `Tab` |
| in a dialog, confirm; cancel | `Enter` `Esc` |

The Option keys need the terminal to send Option as Alt. The Cmd keys need the terminal to pass Cmd on to fmc; a terminal that does neither sends what its own keymap maps the chord to, such as `Ctrl+A` for `Cmd+←`. In a dialog the bare arrows move the focus between the field and the buttons; in the finder, the search, and the `:` line they move the caret by one character, and the keys above move it by word and by line.

## Reader

| Action | Keys |
| --- | --- |
| scroll | `j` `k` |
| page / half a page | `space` `Ctrl+f` `b` `Ctrl+b` `Ctrl+d` `Ctrl+u` |
| top / bottom | `gg` `G` |
| go to line 120 | `120G` |
| previous / next paragraph | `{` `}` |
| search the file; Enter next, Esc keeps it for n N | `/` |
| next / previous match | `n` `N` `p` |
| centre the match, or the middle line | `zz` |
| wrap long lines | `w` |
| Markdown: rendered / source | `m` |
| open the file in its default app | `o` |
| pick an app to open the file with | `O` |
| open the image box in view | `Enter` |
| a file fmc cannot show: read it as text | `t` |
| a file fmc cannot show: the hex view | `X` |
| hex view: go to an offset, in hex, decimal, or a share such as 50% | `:0x1f40` |
| open the folder in the editor from settings, or in the file manager | `e` |
| show the file in the file manager | `E` |

## Database

A SQLite database in the reader shows its tables, a table's rows, one row, and a table's schema. `Tab` or `Enter` moves to it from the file list. These keys apply while the reader has the focus; the reader's other keys keep what they do, except that `n` `N` `p` do nothing, since a database has no text search.

The filter narrows the list or the rows as you type. `Enter` and `Esc` close its line and keep it, and a second `Esc` clears it. It matches a text anywhere in any value of a row, ignoring the case of ASCII letters; a blob is not searched. In a grid a click on a column's header sorts by it, and a second click turns the order round.

| Action | Keys |
| --- | --- |
| move | `j` `k` `↑` `↓` |
| move five rows | `J` `K` |
| top / bottom / go to a row | `gg` `G` `120G` |
| open the table, then the row | `Enter` |
| one column left / right | `h` `l` `←` `→` |
| five columns | `H` `L` |
| previous / next row, on a row's page | `[` `]` |
| filter the tables by name, or the rows by any value | `f` `/` |
| clear the filter; on the SQL page, leave the editor, then the page | `Esc` |
| sort by this column, up or down; the table's own order | `,s` `,S` `,n` |
| the table's schema; m again returns | `m` |
| up one page; from the tables, back to the file list | `Backspace` `-` |
| read the database again | `r` |
| the SQL page, or its editor again; Ctrl+s there runs the query | `Q` |
| copy the value, or the table's name in the list | `y` |
| copy the row as JSON | `Y` |
| the actions of the page | `space` |

## Changes

| Action | Keys |
| --- | --- |
| show / hide the changes screen | `d` |
| next / previous hunk | `n` `N` `p` |
| open the file at the current hunk | `o` |
| all files / one file | `a` |
| split / unified | `s` |
| collapse / expand file diff | `c` |
| more / normal context lines | `x` |
| reload | `r` |

## Everywhere

| Action | Keys |
| --- | --- |
| switch panes | `Tab` |
| jump back / forward through opened places | `Ctrl+o` `Alt+i` |
| copy selection, or the current path | `y` |
| clear selection or search, or back to the file list; in the list, drop a copy or cut, then the marks | `Esc` |
| close the open document or key list; back from the changes | `q` |
| this key list; ? or Esc closes it | `?` |
| show / hide the sidebar | `Ctrl+/` |
| show / hide dotfiles in the tree and the finder | `Ctrl+.` `.` |
| the Settings page; each change saves to settings.json | `Ctrl+,` |
| quit | `:` `q` |
| quit | `Ctrl+q` `Ctrl+c` |
| select file, or toggle folder | `Left` `click` |
| focus the pane under the pointer | `Click` |
| scroll the pane under the pointer | `Wheel` |
| select; y copies it | `Drag` `text` |
| context menu for the row | `Right` `click` |
| select a context-menu row; highlight a dialog button | `Hover` |
| resize the list | `Drag` `edge` |
| show / hide the sidebar, from the status bar | `Click` `icon` |

`Ctrl+,` opens the [Settings page](usage.md#settings-page). Only a terminal that supports the kitty keyboard protocol can send `Ctrl+,`, and a terminal without it cannot open the page; the other keys still work. There is no other key for the page.

`:` opens a command line in the footer, as in Neovim. `:q`, `:q!`, `:qa`, `:qa!`, and `:quit` quit; `:settings` and `:set` open the [Settings page](usage.md#settings-page). `Esc`, or Enter on an empty line, cancels; any other command shows `Not a command: <name>`. The line takes the same edit keys as the [text fields](#text-fields).

## Mouse

| Action | Keys |
| --- | --- |
| select file, or toggle folder | `Left` `click` |
| focus the pane under the pointer | `Click` |
| scroll the pane under the pointer | `Wheel` |
| select; y copies it | `Drag` `text` |
| context menu for the row | `Right` `click` |
| select a context-menu row; highlight a dialog button | `Hover` |
| resize the list | `Drag` `edge` |
| show / hide the sidebar, from the status bar | `Click` `icon` |

Clicks and taps in the narrow layouts, the header chevrons, and the bottom bar's words are described in [Usage](usage.md#layouts-by-width). A click on a diff file's header folds it, and a row in the file list, the finder, or the changes list acts when the button is released, so a drag over a row does nothing. Dragging a scrollbar's thumb scrolls its pane, a click on the track jumps there, and the wheel over a bar scrolls one row.

Some keys work but are not in the lists above: `J` and `K` move five rows, Page Up and Page Down move a screen, Home and End go to the top and bottom, and `Shift+n` goes to the previous hunk on the changes screen.

## Changing the keys

fmc reads `keymap.json` when it starts, from `$XDG_CONFIG_HOME/fmc/keymap.json` or `~/.config/fmc/keymap.json` when `XDG_CONFIG_HOME` is unset, empty, or relative. fmc only reads the file, and a change applies the next time fmc starts. A missing file keeps the keys above. The `?` list and the footer's key hints show the keys the file sets.

The file is one JSON object. Each entry names a context and a key, then an action name, or `null` to unbind the default key in that context:

```json
{
  "everywhere.w": null,
  "reader.x": "toggle_wrap",
  "browse.g x": "open_settings"
}
```

Here `w` no longer wraps anywhere, `x` wraps in the reader, and `g x` in the tree opens the Settings page. Keys are separated by spaces for a sequence. A longer sequence that starts with a key makes that key wait for the next one; a key that cannot follow cancels the wait and is read on its own.

### Contexts

| Name | Where it applies |
| --- | --- |
| `everywhere` | every screen and focus; a prompt keeps the keys it reads |
| `browse` | the file tree, with the focus in the list |
| `reader` | the open file, with the focus in the reader |
| `table` | the folder table, with the focus in the reader |
| `database` | a database, with the focus in the reader |
| `changes` | the changes screen, in either focus |
| `changes_list` | the changes screen's list |
| `changes_reader` | the changes screen's diff |

### Key names

- A letter or a digit is itself: `g`, `7`. An uppercase letter is Shift with the letter: `G` is Shift+g.
- A symbol is itself: `?`, `:`, `/`, `.`, `[`, `{`.
- `ctrl-` and `alt-` add Ctrl or Alt: `ctrl-q`, `alt-i`, `ctrl-alt-q`. A Ctrl or Alt key ignores Shift.
- `shift-` marks Shift on a letter or a named key: `shift-down`.
- Named keys: `enter`, `escape`, `space`, `tab`, `backspace`, `delete`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`.
- `*-` before a key matches it with any modifiers, as the defaults do for `tab` and `escape`.

A key name fmc does not know, a context it does not have, or an action it does not have skips that entry with a notice.

### Notices

fmc shows each notice in the footer at start. Each names the file and the line of its entry:

- `keymap.json line 3: "reader.ctrl-zz": "ctrl-zz" is not a key name.`
- `keymap.json line 2: "nowhere.j": names no context "nowhere".`
- `keymap.json line 4: "reader.x": names no action "scroll_sideways".`

A file that is not a JSON object, or is not JSON, keeps every key and gives one notice. A file over 1 MiB is not read.

### Action names

The names are fixed; a name that changes is a breaking change to the file. A default key listed below is the key the action has before a file changes it.

| Name | Default keys (file syntax) |
| --- | --- |
| `quit` | `ctrl-q` `ctrl-c` `ctrl-alt-q` `ctrl-alt-c` |
| `help` | `?` |
| `close` | `q` |
| `toggle_sidebar` | `ctrl-/` `ctrl-_` |
| `toggle_dotfiles` | `ctrl-.` `.` |
| `switch_pane` | `*-tab` |
| `escape` | `*-escape` |
| `resize_narrower` | `ctrl-left` |
| `resize_wider` | `ctrl-right` |
| `jump_back` | `ctrl-o` |
| `jump_forward` | `alt-i` |
| `toggle_wrap` | `w` |
| `toggle_markdown` | `m` |
| `toggle_changes` | `d` |
| `copy` | `y` |
| `move_down` | `j` `down` |
| `move_up` | `k` `up` |
| `move_down_five` | `shift-down` `J` |
| `move_up_five` | `shift-up` `K` |
| `move_page_down` | `pagedown` |
| `move_page_up` | `pageup` |
| `top` | `g` `home` |
| `bottom` | `G` `end` |
| `toggle` | `enter` |
| `expand` | `l` `L` `right` |
| `collapse` | `h` `H` `left` `backspace` |
| `go_up` | `-` |
| `toggle_preview` | `p` `P` |
| `jump_next` | `]` |
| `jump_previous` | `[` |
| `open_command` | `:` |
| `open_settings` | `ctrl-,` |
| `find` | `/` |
| `context_menu` | `space` |
| `new_file` | `a` |
| `new_folder` | `A` |
| `duplicate` | `R` |
| `rename` | `r` |
| `delete` | `D` `delete` |
| `copy_file` | `c` |
| `cut_file` | `x` |
| `paste_file` | `v` |
| `toggle_mark` | `s` |
| `clear_marks` | `S` |
| `visual_unset` | `alt-v` |
| `filter_table` | `f` (table and database), `/` (database) |
| `sort_column` | `, s` |
| `sort_column_desc` | `, S` |
| `sort_none` | `, n` |
| `open_query` | `Q` |
| `database_back` | `backspace` `-` |
| `column_previous` | `h` `left` |
| `column_next` | `l` `right` |
| `column_previous_five` | `H` |
| `column_next_five` | `L` |
| `copy_row` | `Y` |
| `copy_name` | `Y` |
| `bulk_rename` | `alt-r` |
| `bulk_create` | `alt-a` |
| `toggle_bookmark` | `M` |
| `open_bookmarks` | `'` |
| `frequent_folders` | `Z` |
| `open_default` | `o` |
| `open_with` | `O` |
| `open_image` | `enter` |
| `open_as_text` | `t` |
| `open_as_hex` | `X` |
| `open_in_editor` | `e` |
| `reveal_in_finder` | `E` |
| `toggle_fuzzy` | `ctrl-f` |
| `focus_diff` | `enter` `l` `L` `right` |
| `scroll_down` | `J` `j` `down` |
| `scroll_up` | `K` `k` `up` |
| `pan_left` | `H` `h` `left` |
| `pan_right` | `L` `l` `right` |
| `page_down` | `space` `pagedown` `ctrl-f` |
| `page_up` | `B` `b` `pageup` `ctrl-b` |
| `half_page_down` | `ctrl-d` |
| `half_page_up` | `ctrl-u` |
| `paragraph_previous` | `{` |
| `paragraph_next` | `}` |
| `centre` | none |
| `search` | `/` |
| `next_match` | `n` |
| `previous_match` | `N` `p` `P` |
| `toggle_split` | `s` `S` |
| `toggle_scope` | `a` `A` |
| `toggle_fold` | `c` `C` |
| `toggle_context` | `x` `X` |
| `reload` | `r` `R` |
| `open_changed` | `o` `O` |
| `next_hunk` | `]` `n` |
| `previous_hunk` | `[` `N` `p` `P` |

Count digits (`120G`) and `zz` are not in the file: the reader keeps them.
