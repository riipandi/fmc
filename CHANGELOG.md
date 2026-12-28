# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.21.1] - 2026-12-28

Fixes from an audit of fmc's writes, launches, git reads, database queries, and remembered state: a Linux editor is no longer stopped after 15 seconds, bookmarks survive a large state file, and browsing a repository runs none of its hooks.

### Fixed

- On Linux, an app that `editor` or the app picker starts as a program is no longer stopped after 15 seconds.
- A `git` or other command that hangs is stopped with every process it started, so the changes view and the git marks no longer wait past 15 seconds.
- Bookmarks and per-folder choices of other folders are no longer erased when fmc's state file grows past 1 MiB or cannot be read for a moment.
- fmc shows the repository of the folder it opened, even when it starts from a git hook or a shell that sets `GIT_DIR`.
- A rename that changes only the case of letters, such as `hedwig.txt` to `Hedwig.txt`, works on macOS.
- `Alt+r` renames a folder and entries inside it together, and refuses a name that is not UTF-8 or has a control character instead of rewriting it.
- The rows of a query that reads a table named `q` can be filtered and sorted.

### Security

- Browsing a repository no longer runs its `post-index-change` hook, and other users of a shared temporary folder can no longer read fmc's copy of the git index.
- A copy of a private file or folder is private while it is made, not only once it is done.

## [0.21.0] - 2026-12-25

SQLite databases open in the reader, read-only: tables, rows, the schema, a filter, a sort, and a page for one query. The UI engine and the libraries fmc is built on are updated.

### Added

- A SQLite database opens in the reader as a list of its tables and views with their row counts. `Enter` browses a table's rows in a grid that stays quick on millions of them, `Enter` again shows one row on its own page, `y` and `Y` copy a value or the row as JSON, and `m` shows the schema. `f` filters the tables by name or a table's rows by any value, and `,s` `,S` or a click on a header sorts them, over the whole table. `Q` opens a page for a read-only query: `Ctrl+s` runs one statement and shows its rows in the same grid. The page follows the database while another program writes it. fmc finds the file by its content, never changes it, and leaves no file beside it.

### Fixed

- `keymap.json` can bind keys in the folder table's context, `table`; it rejected the name before.
- A tap on a footer hint whose key is a capital letter, such as `V` in the folder table, did nothing.

### Changed

- The UI engine is OpenTUI 0.9.19. In a Markdown quote, code, tables, and list markers take the quote's text colour, and a wrapped line keeps its closing punctuation with the word before it.
- C# files colour more: preprocessor lines, namespaces, property names, and `is not`. The Groovy, PHP, Scala, `.gitignore`, `.gitattributes`, `.gitconfig`, and `.editorconfig` grammars are updated too.

## [0.20.0] - 2026-11-30

Large trees and files stay quick: a folder of 100 000 entries opens in about 0.4 s, the finder searches the whole folder, a large file previews its first 256 KiB, and the release binary is about 4 % smaller.

### Changed

- The sidebar stays as quick in a folder of 100 000 entries as in one of 10 000: a `j`, a hover, and a wheel step no longer wait on the folder's size, and the folder table's filter takes less time per key.
- A folder of 100 000 entries shows in its table in about 0.4 s, down from about 0.9 s, and its sort takes about a quarter of the time.
- Moving through the list reads the first 256 KiB of a file and says so in the footer (`preview 256 KiB`); Tab or Enter reads the rest. A preview of a large JSON file shows in about 170 ms, down from about 280 ms.
- `max_text_size` takes 1 to 16 MiB, down from 1 to 64. A value above 16 falls back to the default, 1, and a notice says so.
- The finder searches the whole folder, up to 2 000 000 entries or 30 s, where it searched only the first 20 000 files: a phrase in a 200 000-file tree is found, where it said `no matches`. While the folder is read the footer counts the entries (`searching… N files`), and the list appears when the count is final. A search that stops says where, in words: `stopped at 2,000,000 files (the 2,000,000 entry limit)`, or `stopped after 64 MiB of text` for a text search.
- Below 60 columns, `Enter` on a folder opens its contents as a page, as it opens a file, so the folder's table is reachable on a phone. `‹`, `q`, and `Esc` go back.
- The footer's key hints show the keys your `keymap.json` binds, as the `?` list does. A key you did not change reads as before.
- The Settings page shows each number's unit: `2 rows`, `5 lines`, `2 s`, `4 spaces`, `1 MiB`. The file keeps the plain number.
- Keys read one way on the footer, the `?` list, and the welcome screen: `Ctrl+q`, `Ctrl+d Ctrl+u`, `Alt+i`. The footer used to mix `^q` and `alt+i`.
- The release binary is smaller: 83.2 MiB, down from 86.9 MiB, about 4 % less, at the same speed. The archives and packages are built with thin LTO and stripped symbols, so their clean build takes about 15 s longer.

### Fixed

- A folder change that takes a while to read says `reading… N entries` for the folder it reads. It used to show the old folder's count while the new one loaded.
- A notice keeps its own two seconds: a second notice that shows while the first one's timer runs no longer vanishes after half a second.
- The `?` list and the footer show a key only where its action applies: a key bound to the same action in the changes screen no longer shows on the file list's row.
- The dim text (the footer's action words, the table's header, the group headings) reads at WCAG AA, 4.5:1 on the page, in the default dark and light palettes. It was about 3.5:1 on fmc's own page. The bundled themes already reached it.
- A Settings help line too long for one row wraps at a space onto a second row, where it was cut mid-word at 40 columns.
- A remapped paging key shows on the `?` list's paging row, as the other rows do.

## [0.19.1] - 2026-11-30

The folder table's header rule and details fit the panel, the context menus set their copy items apart, the folder table and the sidebar shade the row under the pointer, and the status bar's first cell shows and hides the sidebar.

### Changed

- The folder table's rule under the header runs from the panel's left edge to its right edge, as the reader header's hairline does. Only the header text keeps its inset. A table that scrolls has its thumb in the last cell, which the rule stops before.
- The folder table's details take two lines below a blank line: the name, the size with a thin space every three digits (`819 237 bytes`), and the mode; then the created and modified times. A narrow pane drops the created time first, then the mode, then the size, and cuts the name in the middle last.
- The context menus set Copy Relative Path and Copy Full Path apart from the open actions with a rule, in the row menu, the folder menu, and the sidebar's menus. The folder menu lists Show in the file manager and Open Folder in Editor before the copy items.
- At 80 columns and wider the sidebar's `«` and `»` marks are gone. The first cell of the status bar holds a sidebar icon that shows the sidebar's state: a click on it shows or hides the sidebar, as `Ctrl+/` does. Under `icons: "plain"` the icon is `◧` and `□`.

### Added

- A pointer that rests on a row of the folder table or the sidebar shades that row. The table's header names under the pointer are underlined when the column sorts, and the blank space below the rows shades too. The shade selects and focuses nothing; a pointer that leaves the list, or a key, clears it. With `mouse: false` there is no shade.
- A theme file may set `hover_bg`, a `#rrggbb` colour for the row under the pointer. Without it the colour is the page mixed 30% toward the selection, as the bundled themes derive it.

## [0.19.0] - 2026-11-30

The folder table becomes a file manager that filters its rows, renames and creates several entries in one editor, and keeps bookmarks and frequent folders, while `fmc --version` and `fmc update check` name the platform, the commit, and the date.

### Changed

- `fmc update check` lines its values up in one column, names the install and its path on their own lines, and gives the running build and the newest stable release their commit and date, as `0.18.0 (3d1b956 2026-11-29)`.
- `fmc --version` names the platform and the commit with its date, as `fmc 0.19.0 darwin/arm64 (abc1234 2026-11-30)`. `fmc update` in 0.17.0 and 0.18.0 expects the old one-word line, so those builds refuse to update themselves to this release; update them once with Homebrew or the install script.
- The folder view's reader header shows the folder's path from the browsed root as segments, and a click on a segment shows that folder. A long path keeps its last segments behind `…`.
- The folder table's first line is `..` below the browsed root, and a click on it, Enter, or `h` shows the parent.
- The folder table has a details line for the selected row: its full name, exact size in bytes, octal mode, created time where the file system has one, and modified time.
- The folder table stays on screen, dimmed, until the new folder's rows arrive. A slow listing says how many entries it has read, an empty folder says so with the keys that create an entry, and an unreadable folder shows its reason in place of its rows.
- The folder table takes the mouse: a click selects a row, a second click opens it, a click on a column's header sorts by it, and a second click reverses the sort.
- A name too long for the folder table is cut in the middle, so its extension stays.
- The folder table has no git column. The git state colours the name instead.

### Added

- `f` in the folder table filters its rows by name as you type, with the finder's matching. Enter keeps the filter, Esc closes the line, and a second Esc clears it.
- `Alt+v` in the folder table starts a range that unmarks its rows when it ends.
- `Ctrl+f` and `Ctrl+b` page the folder table and the reader down and up.
- `Alt+r` renames the marked entries, or the selected one, in one editor with one name per line. Ctrl+s lists each `old → new` for Enter to confirm. A batch that a taken name, an empty line, or a `/` makes impossible changes nothing.
- `Alt+a` creates several files and folders in one editor, one name per line; a trailing `/` makes a folder, and a name that exists is skipped.
- `Y` copies the name of the folder table's row, or of the sidebar's selected entry.
- A right-click on the folder table's empty area, on its `..` line, or on the sidebar's empty area opens a folder menu: New file, New folder, Paste, Select all, Sort by (or Show dotfiles in the sidebar), Copy Relative Path, Copy Full Path, Show in the file manager, and Open Folder in Editor. A right-click on a table row opens the row's menu at the pointer, and `Space` on the `..` line opens the folder menu.
- `M` bookmarks the folder under the cursor, `'` picks a bookmark, and `Z` picks a frequent folder, most often and most recently shown first. Enter shows the chosen folder in the table and selects it in the list. The marks are kept per browsed folder in the state file.

### Removed

- The `git` column of the folder table, and its `folder_columns` name. A `git` name left in `settings.json` is skipped with the usual notice.

### Fixed

- `Space` on a folder table row opens the row's menu beside the row, at its name, flipping above the row or left when it would leave the screen, instead of at the screen's left edge over the sidebar. `Space` on a sidebar row opens the menu at that row even while the table shows a folder.

## [0.18.0] - 2026-11-30

The folder view is a file manager: the folder table renames, copies, cuts, pastes, and trashes its rows, sorts by name, size, time, or extension, and takes the focus with `Tab`.

### Added

- The folder table ends with a summary line: the number of folders and files, the size of the files, and how many entries the dotfiles choice or the noise list hides.
- The footer shows the open file's size before its line count. While a notice shows, the size is left out.
- The folder table's rows take the file actions: `r` renames, `D` moves to the Trash, `c`, `x`, and `v` copy, cut, and paste into the table's folder, `s` and `S` mark and clear, and `Space` opens the context menu. `y` copies the row's path.
- The context menu has Copy Relative Path and Copy Full Path, which copy the path of the row, or of every marked row, one per line.
- The folder table sorts by name, size, modified time, or extension with `,` and a letter (`,n`, `,s`, `,m`, `,e`); a capital reverses it. Folders stay first, names sort naturally, and the order is remembered for the browsed folder.
- The folder table takes the focus with `Tab`: `j` and `k` move a cursor over its rows, `Enter` opens a file or shows a folder, and `h` shows the folder above. `V` selects a range of rows, `Ctrl+a` marks every row, `Ctrl+r` inverts the marks, and a click selects a row.

### Changed

- The folder table has the reader's text inset before its name, two cells between columns, a dim header over a thin rule, and right-aligned size and items columns. Each row has the tree's icon and colour, and an ignored entry is dimmed. At 80 columns the table keeps fewer columns than before.

## [0.17.0] - 2026-11-30

`fmc update` shows the newest stable and canary releases and installs one where the install allows it, and seven more languages are highlighted: Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy.

### Added

- `fmc update` shows the running version, how fmc was installed, and the newest stable and canary releases. `fmc update stable` and `fmc update canary` install one of them where the install allows it: a standalone copy is replaced after its checksum and its version are checked, and a Homebrew, Nix, package, or source install gets the command for its own tool. `--force` allows an install older than the running build. See the Update section of the install guide.
- Syntax highlighting for Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy, by their extensions (`.scala`, `.sbt`, `.hs`, `.ml`, `.mli`, `.m`, `.mm`, `.R`, `.ps1`, `.psd1`, `.groovy`, `.gradle`) and by the `Jenkinsfile` name. The seven grammars add about 21 MiB to the release binary.

### Fixed

- A canary archive prints its canary version with `--version`. It printed the version of the last stable release before.

## [0.16.0] - 2026-11-29

A selected folder shows its contents as a table in the reader, with the columns you choose in `settings.json`, and the tree, the git marks, and the open file refresh on file events instead of a two-second poll.

### Added

- A selected folder shows its contents as a table in the reader: a header and one row per entry, with the name first and then the columns you choose. The default columns are git, size, modified, permissions, and owner; `kind`, `group`, and `items` (a subfolder's entry count) are available too.
- A `folder_columns` setting in `settings.json` names those columns in the order you want them. `[]` shows the names alone, and an unknown name is skipped with a notice. Narrow panes drop columns from the end, and the name keeps at least 16 cells.

### Changed

- The tree, the folder table, the git marks, and the open file refresh when the files change, not every two seconds. fmc watches the folders it shows and a repository's `.git`, so an idle fmc does no git work. When the watcher cannot start, for example when the system's watch limit is reached, the poll at `poll_seconds` runs instead, and the footer says so once.
- `poll_seconds` now sets the interval of that fallback poll and of the changes screen. The tree does not wait on it while file events work.
- Selecting a folder in the list no longer leaves the reader as it was: it shows the folder's table. A file's preview is unchanged. `q` closes the table, and Enter still opens and closes the folder in the list.

## [0.15.0] - 2026-11-29

The rendered Markdown view follows GitHub's layout: code panels, alerts, badge chips, image tables, and simple HTML, and a setting names the language of each code block.

### Added

- A `code_language` setting in `settings.json` (a boolean, `false` by default, on the Settings page under Reading): when `true`, a highlighted code block in the rendered Markdown view names its language in the top-right corner of its panel.

### Changed

- The rendered Markdown view draws code blocks on a panel and inline code as a chip, sizes tables to their content with light borders, and draws links without an underline. A theme file may set `code_bg`, the code background; without it, fmc derives one from the theme.
- A paragraph of badges (shields.io or remote SVG images) is drawn as chips in the badge's colour. GitHub alerts (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`) draw their label in the alert's colour. An image table (a README's screenshot grid) is drawn as its pictures, each with its caption. Simple HTML is drawn as its Markdown: `<br>` is a space, `<kbd>` a key, `<details>` and `<summary>` a marker and the body, and comments are hidden.

## [0.14.0] - 2026-11-29

Settings gain nine more options, and the choices fmc remembers are now kept for each folder you browse.

### Added

- Settings for more of fmc's behaviour, in `settings.json`: `hidden_names` (names the file list hides in every folder), `diff_context` and `diff_context_wide` (lines of context in the changes view), `tab_width` (spaces a tab takes in the reader), `images` (pictures in the rendered Markdown view), `icons` (`plain` for a terminal without a Nerd Font), `mouse` (mouse tracking, read at start), `max_text_size` (how many MiB of a text file the reader shows), and `poll_seconds` (how often the open folder is checked). Most of them are on the Settings page, which applies each change at once; see [Configuration](docs/configuration.md).

### Changed

- The choices fmc remembers (the file list's width, the reader's wrap, the changes view's options, the dotfiles, and the finder's matching) are kept for each folder you browse, so two fmc windows in different folders no longer overwrite each other. A new folder starts from the choices of the folder you used last. fmc keeps the 50 most recent folders. The choices saved by an earlier version are not carried over.
- The finder's matching is saved for the folder where you set it, with `Ctrl+F` or `find_mode` on the Settings page. A `find_mode` you set in `settings.json` still starts every folder you have not changed.

## [0.13.0] - 2026-11-29

The welcome screen gets a new tagline, and the README lists fmc's features with screenshots.

### Changed

- The welcome screen's tagline reads `A handy terminal file manager`.

## [0.12.0] - 2026-11-29

fmc now runs on macOS Intel and on Linux x86_64 and aarch64, ships through Homebrew, Nix, `.deb` and `.rpm` packages, and an install script with stable, canary, and pinned versions, opens files in other apps on Linux, and `:settings` opens the Settings page on any terminal.

### Added

- fmc runs on macOS on Intel and on Linux on x86_64 and aarch64, in addition to macOS on Apple silicon. Each release publishes an archive per target.
- A `.deb` and a `.rpm` for each Linux target, a Homebrew formula for macOS and Linux, and a Nix flake.
- `scripts/install.sh` installs the newest release, a canary with `--canary`, or a version with `--version`.
- Canary pre-releases (`vX.Y.Z-canary.N`) are built from each change to `main` that touches shipped code.
- `:settings` and `:set` open the Settings page on any terminal.
- Files and folders open in other apps on Linux: `o` and `e` run `xdg-open`, `E` opens the row's folder, and `O` lists the apps that open a file from `gio mime`. A `.desktop` app in the `editor` or `open_with` settings starts through `gtk-launch`.

### Changed

- On Linux, a link goes to the freedesktop Trash, and the Trash dialog names the file manager's Restore. On macOS a link is still refused, since Finder cannot trash it.

## [0.11.0] - 2026-11-28

fmc highlights Dockerfiles, Makefiles, CMake, git and EditorConfig files, `.env` files, common config formats, and C++, C#, Ruby, PHP, Kotlin, Swift, and Dart.

### Added

- Dockerfiles, Makefiles, CMake files, INI and Java properties files, Protocol Buffers, GraphQL, Nix, SCSS, and Vue files are highlighted. A Vue file's `<script>` and `<style>` are coloured as JavaScript, TypeScript, CSS, or SCSS, and a Dockerfile's `RUN` lines as shell. `Dockerfile.dev`, `Containerfile.prod`, and `app.dockerfile` are read as Dockerfiles, `CMakeLists.txt` as CMake, `.mk` as Make, and `.env`, `.env.local`, and `*.env` as shell. Docker Compose files were already highlighted as YAML.
- `.gitignore` (and `.dockerignore`, `.npmignore`, and the other ignore files that share its syntax), `.gitattributes`, `.gitconfig`, `.gitmodules`, and `.editorconfig` are highlighted.
- C++, C#, Ruby, PHP, Kotlin, Swift, and Dart files are highlighted. A PHP file's HTML is coloured as HTML.

### Changed

- Building fmc needs Rust 1.100 or newer (`rust-version` in `Cargo.toml`), the toolchain `rust-toolchain.toml` pins.

## [0.10.0] - 2026-11-28

A file fmc cannot show, a binary or text that is not UTF-8, opens as text or in a hex view that reads only what is on screen, jumps to an offset, and searches the whole file for a string.

### Added

- A binary file, or a text file that is not UTF-8, can open as text or in a hex view: `t` or `X` on its notice, or a click on the notice's buttons, and either key switches between the two. The text is the first 1 MiB, with `�` for bytes that are not UTF-8 and symbols such as `␀` for control bytes. The hex view shows the offset, the bytes in hex coloured by kind, and an ASCII column, and the row width follows the pane. Only the rows on screen are read, so a file of several gigabytes opens, scrolls, and jumps at once. `:` with an offset (`:0x1f40`, `:8000`, `:50%`) jumps there, and `/` searches the whole file for a string, ignoring case, with `n` and `N` for the next and previous hit. Scouter's notice has no action, and it shows a file that is not UTF-8 as a footer error.

## [0.9.0] - 2026-11-28

The rendered Markdown view draws local images as pictures, from Markdown and from HTML `<img>` and `<picture>` blocks, and the changes screen no longer fails when an old index folder is in the way.

### Added

- A local image that is a paragraph of its own draws as its picture in the rendered Markdown view. An HTML `<img>` or `<picture>` block draws its picture too, with its `width` attribute, its dark-theme source in the dark theme, and centring with `align="center"`. Remote images, SVG, and files that are missing or cannot be decoded keep their box with the reason.

### Fixed

- The changes screen no longer fails with "File exists" when an earlier fmc left its temporary index folder behind and the system reused its process id.

## [0.8.0] - 2026-11-28

The rendered Markdown view shows an image paragraph as a box with its alt text, size, and format, and Enter or a click opens the picture.

### Added

- An image that is a paragraph of its own draws as a box in the rendered Markdown view: its name, its path, its size and format, and a hint. `Enter` or a click opens the picture in the image view, and `Ctrl+o` goes back. A remote image, an SVG, or an image outside the browsed folder shows the box with its reason. Scouter shows the alt text as a link.

## [0.7.0] - 2026-11-28

fmc remembers its layout, wrap, diff view, dotfiles, and finder mode across runs, edits its prompts at a caret by word and by line, shows Markdown front matter as a code block, and colours Lua doc comments and eex templates.

### Added

- The finder's query, the in-file search, and the `:` line take a caret. `←` and `→` move it, `Option` or `Ctrl` with them moves by word, `Option+Backspace` and `Ctrl+W` delete a word, and `Cmd+←` or `Ctrl+A` go to the start of the line. The keys match the name field of a dialog. `Ctrl+←` and `Ctrl+→` edit the prompt while one is open, rather than resizing the sidebar.
- A Markdown file's front matter, YAML between `---` lines or TOML between `+++` lines at the very start of the file, is a highlighted code block in the rendered view. The source view shows the file as it is.
- `.eex` and `.leex` templates are highlighted as HEEx: their tags and HTML are coloured, and the text around them stays plain.
- fmc keeps the sidebar's width, the reader's wrap, the changes screen's side by side, wide context, and all-files choices, the dotfiles, and the finder's fuzzy or substring matching across runs, in `meta/state.json` in its config folder. A change is written about a second after it, and the sidebar's visibility is not kept. See [Configuration](docs/configuration.md#remembered-state).

### Changed

- In the in-file search, `Ctrl+U` and `Ctrl+K` edit the query while the prompt is open, rather than scrolling.
- A Lua `---` documentation comment takes the documentation capture, so a theme can colour it apart from other comments. The built-in palettes show it as they show other comments.
- A `find_mode` set on the Settings page, or a `Ctrl+F` in the finder, is kept in `meta/state.json`, and that file wins over `find_mode` in `settings.json` once it holds one.
- Dotfiles stay as you set them when you go up a folder with `-`.
- The footer's root and git branch are drawn in a muted colour, so a message and the facts stand out.

## [0.6.0] - 2026-11-28

fmc opens files and folders in other apps (`o`, `O`, `e`, `E`), highlights JSON5, tree-sitter queries, justfiles, Vim help, and Lua patterns, shows the browsed root and git branch in the footer, and fits short diffs to the pane.

### Added

- `o` opens the selected row, or the shown file, with the macOS default app; a folder opens in Finder. The context menu gets an Open row for it, and the binary notice names the key.
- `e` opens the browsed folder in the editor that `editor` in `settings.json` names (an app name or path); an empty `editor`, the default, opens it in Finder. `E` shows the selected row, or the shown file, in Finder. Both have context menu rows.
- `O` opens a picker of the apps that open the selected row, or the shown file: the apps `open_with` in `settings.json` names for the file's pattern, then the apps macOS lists, then Finder. Context menus scroll when they are longer than the screen.
- The pattern argument of `find`, `match`, `gmatch`, and `gsub` in a Lua file is highlighted as a Lua pattern.
- JSON5 files (`.json5`), tree-sitter queries (`.scm`), `justfile`s, and Vim help files are highlighted. Vim help has no default name: `file_associations` takes `vimdoc` for a pattern such as `doc/*.txt`. `file_associations` accepts `json5`, `just`, `query`, and `vimdoc` as filetypes.

### Changed

- The footer's left side shows the browsed root and the git branch (`⎇ name`) on the files, reader, Settings, and changes screens from 60 columns up, in place of the selected file's path. A detached `HEAD` shows its short hash. The reader's header still names the file.
- The changes screen fits a diff to the pane when its lines do. A diff of short lines no longer pans sideways, and its header's stat bar shows at the right edge. A longer line still pans by its overflow. See [Parity](docs/parity.md#changes-screen).

## [0.5.0] - 2026-11-28

fmc writes a JSON Schema for `settings.json` and links the file to it, so an editor completes and checks your settings.

### Added

- A JSON Schema for `settings.json`, in `meta/config.schema.json` in the config folder. fmc writes it at each start when it is missing or differs from the running build. At start, fmc adds the schema's `$schema` line as the first key of a settings file that has none, and changes nothing else in it; the Settings page adds it to a file it creates, so an editor completes the keys and their values and flags a misspelt key. See [Configuration](docs/configuration.md#editor-completion).

## [0.4.0] - 2026-11-27

fmc gets a Settings page on `Ctrl+,`, a theme catalog, and a keymap file, and each change on the page is saved to `settings.json`.

### Added

- A theme catalog: 16 bundled themes (bjarneo/editor, MIT), chosen with `dark_theme` and `light_theme` in `settings.json`. `default` is the default theme, Scouter's own pair.
- `theme_mode` in `settings.json` (`auto`, `dark`, or `light`) forces a mode; `auto` still follows the terminal.
- User themes: a JSON file per theme in `$XDG_CONFIG_HOME/fmc/themes/` (or `~/.config/fmc/themes/`), read at start. A file with a bundled id replaces that theme; a bad file is skipped with a footer notice.
- The Settings page on `Ctrl+,`: it lists the eight settings fmc saves, with a help line for the selected one. Enter or Space changes a value, `h` and `l` step a choice back and forward, and a number opens a dialog to type it. Esc or `q` closes the page.
- Each change on the Settings page applies at once and saves to `settings.json` at once. A save sets only its key, keeps the other keys, and is refused, with the value put back, when the file does not parse.
- Keys can be changed in `$XDG_CONFIG_HOME/fmc/keymap.json` (or `~/.config/fmc/keymap.json`), read at start: `"<context>.<key>": "<action>"` binds a key, and `null` unbinds the default. A bad entry is skipped with a footer notice that names its line. The defaults are unchanged; see [Keys](docs/keymaps.md#changing-the-keys).
- The `?` list shows the keys the file sets, and a key bound to an action with no row gets a row of its own.

### Changed

- `docs/configuration.md` no longer calls the settings file read-only: the Settings page writes it.
- The `?` key list shows the action first and the key second, groups related acts together, and lists the file acts in a Files section of their own.
- `fmc --help` no longer lists the keys. It prints the usage, the arguments, and the options, and says where the keys (`?`), the settings (`Ctrl+,`), and the docs are.
- The context menu shows each row's key at its right edge, separates its groups with a rule, and colours Delete as a destructive act.

## [0.3.0] - 2026-11-27

Many rows can be marked and copied, moved, or sent to the Trash at once, and code embedded in other languages is coloured as its own language.

### Added

- `s` marks the selected row and moves down one row, and `S` clears the marks. A marked row shows `✓`, and the footer counts the marks. `Esc` drops a copy or cut first, then the marks.
- `c`, `x`, and `v` work on every marked row. A paste of several rows runs one at a time and shows `copying 2 of 5…`; the first error stops it, and the footer says how many rows landed. The menu's Copy, Cut, and Paste say how many rows they take.
- `D` and Delete move every marked row to the Trash after one dialog that names them, up to five and then the count of the rest. The menu's Delete says how many rows it takes.
- A paste or a delete that finds an entry replaced since it was marked leaves that entry alone and stops, with a footer note.
- The code inside some files is coloured as its own language: a Svelte or Astro `<script>` and `<style>` block, an Astro frontmatter, a HEEx template, the HTML of an Elixir `~H` sigil, and the body of Elixir's `~r`, `~SQL`, `~MD`, `~PY`, and `~JS` sigils. HTML's `<script>` and `<style>` blocks are coloured too (`docs/parity.md`).
- In JavaScript, TypeScript, and Python, regex literals and the patterns of Python's `re` functions are coloured as patterns, and the JSDoc tags of a `/** */` comment are coloured as tags.

### Changed

- A Trash runs on the worker, as a paste does. A delete error now shows in the footer, and the dialog closes when the delete starts.
- A link cannot go to the Trash, because Finder refuses it. `D` on a link, or on marks that include one, says so in the footer and moves nothing.

## [0.2.0] - 2026-11-27

fmc becomes a file manager: files can be created, renamed, copied, moved, duplicated, and moved to the Trash from the file list.

### Added

- Files can be managed from the file list. `a` creates a file (a name ending in `/` makes a folder), `A` creates a folder, `r` renames, `c` copies, `x` cuts, and `v` pastes into the selected folder or beside the selected file. `D` or `Delete` moves the row to the Trash after a dialog, and Finder's Put Back restores it. `Space` and a right-click open a context menu with the same actions. A name that is taken is never overwritten.
- A context menu and a confirm dialog, drawn over the page with a dimmed background. The dialog's Cancel is the default.
- The name field of a dialog edits by word and by line, as in a macOS text field: `Option+←` and `Option+→` move by word, `Option+Backspace` and `Option+Delete` delete a word, `Cmd+←` and `Cmd+→` go to the ends of the line, and `Cmd+Backspace` deletes to its start. The Ctrl keys `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+U`, and `Ctrl+K` do the same (`docs/keymaps.md`, "Name field").
- `R` on a file row duplicates it: a name dialog opens with the name a paste would give, and Return copies the row into the same folder under the name typed. The context menu has a Duplicate row too. A taken name keeps the dialog open with its message.

### Changed

- fmc is no longer read-only. Its file operations are the only writes it makes, inside the folder it opened (`docs/parity.md`, "File operations").
- A pointer over a dialog button highlights it and leaves the focus where the keys put it, so Return picks the focused button.
- The welcome screen calls fmc a terminal file manager, and its closing line names the menu key: `Space opens the menu.` It said `a quiet, read-only file viewer` and `No editing. Just reading.`. `fmc --help` calls it a terminal file manager too.

### Fixed

- A folder that is swapped for a link during a copy or move is refused, not copied from the link's target. The check runs before the folder is created, so nothing outside the root is written.

## [0.1.1] - 2026-11-27

### Changed

- A Mermaid diagram in rendered Markdown sits on a panel tone across the reader's width, so it reads as one block. It follows the reader's width on a resize.

### Fixed

- A Mermaid diagram too wide for the reader shows its source in a frame, and long source lines now break between words instead of in the middle of one.
- `Ctrl+F` in the file finder changes what the footer shows before a query is typed: it names `fuzzy` while fuzzy matching is on. Before, a press on an empty prompt changed nothing on screen.

## [0.1.0] - 2026-11-27

The first release. fmc is a read-only terminal viewer for folders, code, Markdown, images, and git changes. It is a port of [Scouter](https://github.com/indrazm/scouter) v0.3.4 with the same screens and keys, except for the differences listed in `docs/parity.md` in the repository. It runs on macOS with Apple silicon.

### Added

- Open a folder with `fmc <folder>`, or a file with `fmc <file>`, which opens the file's folder with the file selected. `fmc --help` lists every key, and `fmc --version` prints the version.
- A file tree with git marks: a status letter on each changed file, a dot on each folder that holds changes, and ignored entries dimmed. Folders come first, then names in Scouter's order.
- Auto-preview: with the list focused, the file the list selects shows in the reader after a short pause. `p` turns it off or on.
- Text files with line numbers and syntax colours for Scouter's languages, and for astro, diff, elixir, heex, hcl, jsdoc, lua, regex, sql, svelte, vim, and xml. A file over 1 MiB shows its first 1 MiB.
- Reading keys: `j` and `k` scroll, `space` and `b` page, `Ctrl+d` and `Ctrl+u` move half a page, `gg` and `G` go to the top and bottom, `120G` goes to line 120, `{` and `}` move by paragraph, `zz` centres the view, and `w` wraps long lines. `Ctrl+o` and `Alt+i` go back and forward through the places you opened.
- Search in a file with `/`: the lines that contain the query are shown, ignoring case, with every match marked. `n` and `N` step through the matches.
- Markdown files open rendered: headings with their `#` markers, emphasis, links, lists, task boxes, quotes, tables, and highlighted code blocks. `m` shows the source with line numbers.
- Mermaid diagrams: a `mermaid` fence in rendered Markdown is drawn as a box diagram at the reader's width, for flowcharts, sequence, class, state, gantt, and the other diagram types the engine draws. A diagram that is too wide, or that fmc cannot draw, shows its source in a frame with the reason.
- Search in the rendered Markdown view: `/` marks every occurrence in the text as it is drawn, and `n`, `N`, and `p` step through them.
- Images (PNG, JPG, GIF, and WEBP) open scaled to fit the reader, with their size and format in the footer. Any other binary file shows a notice with its name and size.
- Git signs in the reader: inside a git repository, a strip left of the line numbers marks added lines in green, changed lines in yellow, and deleted lines in red, against `HEAD`. The rendered Markdown view marks its changed blocks the same way.
- The changes screen (`d`) lists every file git reports as changed, with its status letter, index marks, and line counts, and shows its diff. `a` stacks every file's diff, `s` shows the diff side by side at 60 columns or more, `c` folds a file, `x` shows more context lines, `n`, `N`, `]`, and `[` move between hunks, `o` opens the file at the current hunk, and `r` reloads.
- The file finder (`/`) matches names as substrings by default: every word of the query must appear in the path. `Ctrl+F` switches to fuzzy matching, where the query's letters must appear in order, and `find_mode` in the settings file sets the start. Up to 200 matches are listed. `Tab` searches the text of the files, and Enter opens a file at the matching line.
- Copying: drag across text to select it, then `y` copies the selection. With nothing selected, `y` copies the current file's path.
- Three layouts by width. From 80 columns the file list and the reader sit side by side. From 60 to 79 columns the list hides while a document is open. Below 60 columns the list and the reader are two pages, with a bottom bar of words.
- Mouse support: click to select and to focus a pane, scroll with the wheel, drag scrollbars and the list's edge, and tap the bottom bar's words in the narrow layout.
- Dark and light palettes that follow the terminal's background.
- Live refresh: the file tree, the open file, and the changes update about every two seconds, and back off when a refresh is slow.
- Dotfiles: `Ctrl+.` (or `.`) shows and hides them in the tree and the finder.
- `Ctrl+/` shows and hides the file list. `:q` quits, as in Neovim, and `Ctrl+q` quits too.
- The `?` key list, shown as tables in the reader.
- A settings file, `settings.json` in `$XDG_CONFIG_HOME/fmc` (or `~/.config/fmc`). It sets `auto_preview`, `sidebar_jump`, `reader_jump`, `git_gutter`, `file_associations`, and `find_mode`. fmc reads it when it starts and never writes it.
- `file_associations` maps file patterns to a filetype, as VS Code's `files.associations` does: `*.rs.bak` is highlighted as Rust, `.env.*` as a dotenv file, and `docs/**/*.txt` renders as Markdown.

### Changed

These differ from Scouter v0.3.4, which a Scouter user will notice. `docs/parity.md` in the repository lists every difference.

- `Ctrl+q` quits, and a plain `q` closes the open document or the key list.
- Enter opens a file and moves the focus to the reader. `l` and `→` only expand folders.
- A click anywhere in a pane focuses it, and a row in a list acts when the click is released, so a swipe over a row does nothing.
- `[` and `]` move the list by two rows and scroll the reader by five lines. Scouter uses them only on the changes screen.
- Headings in the rendered view keep their `#` markers, and line numbers stay in place when the text scrolls sideways.
- The changes screen opens on one file's diff. `a` stacks all files.
- `?` shows the key list in the reader, not as a card over the panes.

[Unreleased]: https://github.com/riipandi/fmc/compare/v0.21.1...HEAD
[0.21.1]: https://github.com/riipandi/fmc/compare/v0.21.0...v0.21.1
[0.21.0]: https://github.com/riipandi/fmc/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/riipandi/fmc/compare/v0.19.1...v0.20.0
[0.19.1]: https://github.com/riipandi/fmc/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/riipandi/fmc/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/riipandi/fmc/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/riipandi/fmc/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/riipandi/fmc/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/riipandi/fmc/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/riipandi/fmc/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/riipandi/fmc/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/riipandi/fmc/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/riipandi/fmc/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/riipandi/fmc/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/riipandi/fmc/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/riipandi/fmc/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/riipandi/fmc/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/riipandi/fmc/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/riipandi/fmc/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/riipandi/fmc/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/riipandi/fmc/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/riipandi/fmc/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/riipandi/fmc/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/riipandi/fmc/releases/tag/v0.1.0
