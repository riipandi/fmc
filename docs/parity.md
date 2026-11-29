# Differences from Scouter

fmc was originally ported from [Scouter](https://github.com/indrazm/scouter), a read-only terminal file browser. It has since added file operations, a settings page, and more. This page lists each difference from Scouter. Each one was chosen on purpose. Any other difference from Scouter is a defect.

"Scouter" on this page means the baseline fmc was ported from: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

## Name and command line

- fmc shows its own name and version where Scouter shows `scouter`: on the welcome screen, in `--help` and `--version`, and in error messages.
- The welcome screen's tagline reads `A handy terminal file manager`, and its closing line reads `Space opens the menu.`. Scouter reads `a quiet, read-only file viewer` and `No editing. Just reading.`, because fmc now changes files.
- There is no `--upgrade`. To update fmc, install a new build (see [Install](install.md)).

## Keys

- `Ctrl+q` quits. A plain `q` closes the open document, so the welcome screen returns, or it closes the key list. On the changes screen, `q` goes back to browsing, as `d` does. `Ctrl+c` still quits.
- `:q` and Enter quit too, as in Neovim. `:q!`, `:qa`, and `:quit` work as well. `Esc` cancels the `:` prompt.
- The finder's query, the in-file search, and the `:` line have a caret. `←` and `→` move it, and `Option` or `Ctrl` with them moves by word. The [text field keys](keymaps.md#text-fields) edit there. Scouter's prompts only add and delete at the end of the line. In the in-file search, `Ctrl+U` deletes to the start of the query, where Scouter scrolls half a page. `Ctrl+←` and `Ctrl+→` edit the prompt, so they do not resize the sidebar while a prompt is open.
- Only Enter opens a file, and it moves focus to the reader. `l` and `→` only expand folders. In Scouter they also open a file.
- `]` and `[` move the list selection by two rows and scroll the reader by five lines. The [settings](configuration.md) set both amounts. Scouter uses them only on the changes screen.
- `Ctrl+,` opens the Settings page, which fmc adds. Scouter has no settings page. Its own decision record keeps it read-only and without configuration. Only a terminal with the kitty keyboard protocol can send `Ctrl+,`. `:settings`, or `:set`, opens the same page in any terminal.
- `Ctrl+/` shows or hides the sidebar. `Ctrl+.` shows or hides dotfiles in the tree and the finder. `.` does the same in terminals that cannot send `Ctrl+.`, such as Terminal.app. Dotfiles show by default, as in Scouter. Scouter has none of these keys.
- `Ctrl+F` in the finder switches name matching to fuzzy. See [Finder](#finder).
- At 80 columns, the footer can drop one more hint than Scouter's does. On the changes screen, it drops `a one file`, because `^q quit` is one column wider than `q quit`. The key list always shows every key.
- Keys can be changed in `keymap.json`, which fmc reads at start. Scouter's keys are fixed. The defaults are Scouter's keys, with the differences on this page. The file is described in [Keys](keymaps.md#changing-the-keys).

## Mouse and focus

- A click anywhere in a pane (the file list, the reader, the changes list, or the diff) moves focus there. In Scouter, only a click on a row does that.
- A row in the file list, the finder, or the changes list acts when you release the click, not when you press it. A drag or swipe over a row does nothing. Scouter acts on the press.
- A diff file folds when you release the click on its header, so a swipe that starts on a header does not fold it. Scouter folds on the press.
- A click on a changed file in the changes list selects it and shows its diff. The list keeps focus, as the file tree does. Enter moves focus to the diff. Scouter moves focus on the click.
- At 80 columns and wider, while another pane has focus, the first click on the file list only moves focus there, and the next click selects the row. Below 80 columns, the first tap on a row acts.
- Dragging across text selects it and keeps the selection on screen. Nothing is copied until you press `y`, and `Esc` clears the selection. Scouter copies as soon as the mouse is released. With no selection, `y` copies the path, as Scouter does.

## Layout

- Below 80 columns, the sidebar hides once a file is open, and the reader takes the full width. The welcome screen keeps the sidebar from 60 columns up. Scouter always shows the sidebar.
- At 80 columns and wider, a mark on the border shows or hides the sidebar when clicked: `«` on the sidebar's border while it shows, and `»` on the reader's left border while it is hidden. Below 80 columns, those marks are not drawn. From 60 to 79 columns, the `‹` and `›` chevrons at the start of the header titles take their place, and a tap on the title beside a chevron does the same. A manual choice holds until the width crosses 80 again.
- The sidebar's visibility is not saved across runs. The sidebar's width, wrap, the changes screen's options, the dotfile choice, and the finder's matching are kept in `meta/state.json` ([Configuration](configuration.md#remembered-state)). Scouter keeps them for the session only.
- The footer's left side shows the browsed root, with `~` for the home folder, and the git branch as `⎇ name`. A detached `HEAD` shows `⎇` and its short hash. The footer shows this on the file, reader, Settings, and changes screens from 60 columns up. The root is cut from the left before the branch. Scouter shows the selected file's or folder's path there, and the reader's header already names that. Below 60 columns, the bottom bar keeps its words, and it shows neither the root nor the branch. fmc draws the root's last name and the branch in a muted colour. Scouter draws the path's last name in the normal text colour.
- Below 60 columns (a phone), fmc is a two-page browser. The file list fills the screen. Opening a file shows it full screen, and the header's `‹` (or `q` or `Esc`) goes back. The bottom bar has large buttons with words: `Find`, `Changes`, and `Keys` on the list, and `Back`, `Search`, and `Keys` on the reader. There is no sidebar and no welcome card. From 60 to 74 columns, the welcome screen keeps its wordmark, tagline, and prompt, and drops its card. A tap acts when the finger lifts without moving, so a swipe never opens a file.
- From 60 to 79 columns, the list sits beside the reader and hides once a file is open. `‹` and `›` in the titles hide and show it.

## Settings

- fmc reads a settings file, and it writes that file from the Settings page (see [Configuration](configuration.md)). Each change saves at once. Scouter has no settings file, and the values it uses are fixed.
- The state that fmc keeps across runs lives in `meta/state.json`, not in the settings file. Scouter writes no state at all.
- At each start, fmc writes a JSON Schema for the settings file to `meta/config.schema.json` in its config folder. An editor can then complete and check `settings.json` ([Configuration](configuration.md#editor-completion)). Scouter has no configuration file and no schema.
- Scouter has one fixed palette pair, dark and light, and the terminal picks between them. fmc offers a catalog of 16 themes and a theme mode, chosen in the settings file. Its default is the original pair ([Configuration](configuration.md#themes)).

## Reader

- A Markdown file that starts with YAML front matter (`---`) or TOML front matter (`+++`) shows it as a highlighted code block in the rendered view. Scouter draws the `---` as a rule, the fields as a paragraph, and the closing `---` as a heading. The source view (`m`) shows the file as it is.
- Moving through the file list previews each file in the reader, and the list keeps focus. This is auto-preview. Press `p` in the list to turn it off or on, or set `auto_preview` in the settings file. Scouter shows a file only when you open it.
- Highlighting follows `file_associations` in the settings file. A pattern can name the filetype a file shows as: `*.rs.bak` as Rust, `.env.*` as an env file, or `docs/**/*.txt` as Markdown. `plaintext` shows a file with no highlighting. Scouter reads the extension only.
- fmc colours these languages, which Scouter does not: astro, cmake, cpp, csharp, dart, diff, dockerfile, editorconfig, elixir, gitattributes, gitconfig, gitignore, graphql, heex, hcl, ini, jsdoc, json5, just, kotlin, lua, make, nix, php, properties, proto, query, regex, ruby, scss, sql, svelte, swift, vim, vimdoc, vue, and xml.
- File names and extensions that fmc reads as another language: `Dockerfile.*`, `Containerfile.*`, and `*.dockerfile` as dockerfile; `CMakeLists.txt` as cmake; `.mk` as make; `.env`, `.env.*`, and `*.env` as bash; `.dockerignore`, `.npmignore`, and the other ignore files as gitignore; `.heex`, `.eex`, and `.leex` (Elixir templates) as heex; `.hcl`, `.tf`, and `.tfvars` (Terraform) as hcl; `.json5` as json5; `.scm` (a tree-sitter query) as query; and `justfile` as just. Scouter shows all of these plain.
- In a Lua file, the pattern argument of `find`, `match`, `gmatch`, and `gsub` is coloured as a Lua pattern. Scouter shows these strings plain.
- Some files colour their embedded code as its own language: a Svelte, Astro, or Vue `<script>` and `<style>` block, a Dockerfile's `RUN` lines, the HTML of a PHP file, an Astro frontmatter, the markup of a HEEx template, and the HTML of an Elixir `~H` sigil. Scouter shows these plain.
- HTML's `<script>` and `<style>` blocks are coloured as JavaScript and CSS. Scouter shows them plain.
- In JavaScript, TypeScript, and Python, a regex is coloured as a pattern. That covers a regex literal and the string of Python's `re` functions, such as `re.compile(r"...")`. A `/** */` comment is coloured by its JSDoc tags, so `@param` reads as a keyword. A `//` comment and an ordinary string are unchanged. Scouter shows these plain. A fenced block in one of these languages, inside Markdown, is coloured the same way.
- Line numbers stay in place when you scroll sideways. In Scouter, they scroll away with the text.
- In a file inside a git repository, the reader shows a one-column strip left of the line numbers. A green bar marks an added line, and a yellow bar marks a changed line. A red `▁` sits on the line above a deletion, and a `▔` on line 1 marks a deletion above it. The strip keeps its column in a file with no changes, so the numbers do not move. The `git_gutter` setting turns it off. Scouter's code view has no change signs.
- A heading in the rendered Markdown view keeps its `#` marker (`#`, `##`, and so on) in the heading's colour, so the levels read without a larger font. Scouter hides the marker. Emphasis, code, and link markers stay hidden. A setext heading (a title underlined with `===` or `---`) shows the marker of its level, and its underline is not drawn.
- In a rendered Markdown file inside a git repository, each block with an added or changed line gets a bar at its left edge: green for added, yellow for changed. A removed line shows a `▁` under the block above it, or a `▔` above the first line. The `git_gutter` setting controls these bars too. Scouter's rendered view has no change signs.
- `/` searches the rendered Markdown view. Each occurrence is marked in the text the view draws, so `**Harry** Potter` matches `Harry Potter`. The current match has its own colour, and `n`, `N`, and `p` step through the matches. The footer counts them as `k of N`. A fence in a language fmc does not highlight is counted and reached, but not marked. Scouter refuses `/` in a rendered Markdown file.
- A local image on a line of its own draws as a picture in the rendered view. So does an HTML `<img>` or `<picture>` block that holds only headings, paragraphs, links, and centring. A picture is as wide as its `width` attribute, or its own width, and never wider than the pane. It is no taller than about three fifths of the viewer. A `<picture>` shows its dark-theme source in the dark theme. A remote image, an SVG, a missing or unreadable file, and a file that cannot be decoded draw a box with the reason. `Enter` or a click on a picture opens it in the image view, and `Ctrl+o` goes back. Scouter draws the alt text as a link, and it has no image handling in its preview.
- A `mermaid` fence in the rendered view draws as a box diagram at the reader's width. A diagram too wide for the reader, or one fmc cannot draw, shows its source in a frame with the reason. Scouter shows the fence as plain code. The diagram sits on a panel tone, `fallback-background`, across the reader's width. The source view (`m`) keeps the fence as text, and edge labels take the text colour rather than the muted one.
- The footer of a binary file shows only its size and `binary`. Scouter can keep the position of the document opened before it.
- The binary notice ends with three buttons: `t as text`, `X hex view`, and `o open in the default app`. `X`, or a click, shows the file in a hex view. The view has offsets, the bytes in hex coloured by kind, and an ASCII column, for a file of any size. `:` with an offset jumps there. `/` searches the whole file for a string, ignoring case, and `n` and `N` step to the next and previous hit. `t` shows the first 1 MiB as text, with `�` for bytes that are not UTF-8, and symbols such as `␀` and `␛` for control bytes. Scouter's notice has no actions.
- A text file that is not UTF-8 shows the same notice, titled `Only UTF-8 text files are supported.`, so it can be read as text or in hex. Scouter shows that sentence as an error in the footer.

## Changes screen

- The changes screen opens showing one file's diff. Press `a` to stack all files, which is how Scouter shows them at first.
- After a change that moves the diff, such as folding with `c` or reloading with `r`, the footer and the scrollbar show the new position at once. Scouter can show the old values until you scroll.
- After switching between one file and all files (`a`), or changing the context (`x`), the selected file stays at the top. Scouter can land elsewhere.
- A diff whose lines fit the pane does not pan. Its header's counts and stat bar sit at the right edge, and `h` and `l` do nothing. Scouter's diff is wider than the pane by its gutter, so it pans and hides the bar until you pan. A longer line still pans, by its own overflow.

## Finder

- `Ctrl+F` in the finder switches name matching between substring and fuzzy. fmc keeps the choice across runs in `meta/state.json`, and `find_mode` in the settings file sets the start until the state holds a choice. The default, `substring`, is the match Scouter uses. With fuzzy on, the query is one pattern matched in order anywhere in the path. The rows rank by how well they match, and the matched letters are highlighted. Scouter has no fuzzy match.

## File tree

- The tree has no root row. The folder's own files and folders start at the top, with no indent, and the folder's name stays in the sidebar's title. Scouter draws the folder as the first row, which collapses like any other folder.
- Opening a file inside a collapsed folder expands every folder down to the file, so the file's row is visible. Scouter can leave the file's own folder collapsed.
- When fmc starts on a file it cannot show (one that is not UTF-8 text), the tree still lists the file's folder. Scouter leaves the tree empty.

## File operations

- fmc creates, renames, copies, moves, and deletes files from the file list, and it has a context menu for them (`Space`, or a right-click). Scouter is read-only and has none of this. Writes stay inside the folder fmc opened, and links are never followed. A delete goes to the Trash, except for a link, which Finder will not trash, so fmc refuses it.
- The Trash on Linux accepts a link. Its dialog says that the file manager's Restore brings an item back.
- Marks (`s`), and the bulk copy, cut, and delete over them, are fmc's own.

## Opening in other apps

- fmc opens a file or folder in another app. `o` uses the app that macOS picks for the file. `O` lists the apps that open it. `e` opens the folder in the editor set in the settings, and `E` shows the row in Finder (macOS) or File Manager (Linux). Scouter has none of these. It starts only `pbcopy` and `git`. On macOS, every launch goes through `/usr/bin/open`. On Linux, it goes through `xdg-open` and `gtk-launch`. See [Usage](usage.md#open-in-other-apps). On Linux, `E` opens the row's folder, because the file manager has no selection to show.
- The `O` picker's list, and its file manager row (always last), are fmc's own.

## Help

- `?` shows the key list as tables in the reader, with the mouse actions in a table of their own. `--help` prints the usage and the options, and it points to `?` for the keys. Scouter's `--help` lists every key. `?` or `Esc` brings the document back where it was. Scouter shows its key list as a card over the panes.
- The key list is Markdown, so `/` searches it in the rendered view, like any rendered Markdown file.
