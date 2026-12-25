# Architecture

updated: 2026-12-25T07:27:22+07:00

The architecture and the reasoning behind it. The layout lives in `shape.md`; the binding rules derived from these decisions live in `rules.md` and `rust.md`. The records keep the why, so a settled decision is not re-litigated.

The records live in `architecture/`, one file per area. Find the title under "Records" below, then read that record, not the whole file. Other documents cite a record as `architecture.md` and its title; the title is listed here with its file.

## Decision records

One record per decision, appended to its area's file, with its title added to the list below in the same edit. Format:

```text
## <The decision, stated as the state of the world>

Context: <the forces: the constraint, the problem, the Scouter behavior it touches. One short paragraph.>

Decision: <what was picked, and the one reason that survived the alternatives.>

Consequences:

- (positive) <the benefit, named concretely>
- (negative) <the cost, the trade-off, or the capability given up>

Alternatives considered:

- <alternative> — rejected: <the reason, specific to this tree>
```

A change of behaviour is a record too: it names the behaviour before, the behaviour now, and the owner's approval with its date. Since 2026-11-29 fmc is its own reference ("fmc is its own reference", `architecture/foundations.md`), so a record needs no baseline.

A record without a date was decided by the owner on 2026-11-26, in the planning of `plan-00001-scouter-parity.md`. Research: `.agents/docs/research/`.

## Records

### `architecture/foundations.md`

Engine, platforms, build, licences, packaging, and the reference.

- The UI engine is the official OpenTUI Rust binding, `opentui` and `opentui-sys` pinned at =0.9.19 with the `tree-sitter` feature
- The native library is built from source without video, one path for dev and release
- fmc is licensed `MIT OR Apache-2.0`
- Platforms: macOS and Linux, on four targets
- fmc is a single crate split into a pure core, I/O services, and the UI, with Scouter's areas inside
- Formatting and toolchain are pinned in the repository
- The command line is parsed with `clap`, reproducing Scouter's surface
- The parity reference is Scouter run locally with `@opentui/core` bumped to 0.9.9
- Approved deviation: the product name is fmc wherever Scouter says scouter
- The Nix package lists libxcb and wayland as runtime dependencies for the clipboard
- Decision: fmc is its own reference; the origin project is credited, not matched
- Decision: notify's and xxhash-rust's licences are crate-scoped exceptions
- Decision: the shipped archives use a `dist` profile

### `architecture/updates.md`

`fmc update`, versions, and canaries.

- Approved deviation: no `--upgrade` flag
- Decision: a canary archive prints its canary version
- Decision: the update check uses ureq, with rustls and the platform's trust store
- Decision: an install is named by its real path, and the first rule that matches decides
- Decision: release versions are read by std, and a canary sorts between the stable releases around it
- Decision: fmc update is a subcommand, and a folder named update opens as `./update`
- Decision: an update writes one file, the running executable, and only for a standalone install
- Decision: `fmc update stable` on Homebrew runs `brew upgrade`, with brew's output shown

### `architecture/keys.md`

Key table, keymap, prompts, and key hints.

- Keys are dispatched from one key table through a pure pending-key parser
- The default keys are one table, and keymap.json merges over it
- Approved deviation: the keys can be changed in keymap.json
- A bad keymap entry is skipped with a notice that names its line, and the rest apply
- The `?` card shows the merged keys
- Approved deviation: the `?` card lists the Mouse section (superseded)
- Approved deviation: `Ctrl+q` quits, plain `q` does not
- Approved deviation: `?` opens the key list as a table in the reader
- Approved deviation: `q` closes the open document or screen
- Approved deviation: `[` and `]` jump in the sidebar and the reader
- Approved deviation: `:q` quits, as in Neovim
- Approved deviation: the prompts edit at a caret, by word and by line
- Decision: the footer's key hints read the merged keymap, in their context
- Decision: one key notation, `Ctrl+` and `Alt+`, on the card and in the footer

### `architecture/layout.md`

Tiers, panes, footer, welcome screen, notices, and shared colours.

- Approved deviation: a click focuses the pane under the pointer
- Approved deviation: the sidebar hides below 80 columns, and a border mark or `Ctrl+/` shows or hides it
- Approved deviation: a phone layout below 80 columns
- Decision: three layout tiers, and a phone-native compact tier
- Decision: compact has the medium tier's border and two-row header
- Approved deviation: the welcome screen names fmc a file manager
- Approved deviation: the footer shows the browsed root and the git branch
- Decision: the sidebar's show and hide is the status bar's icon at the wide tier
- Decision: a pointer shades the row under it, and the palette's `hover` role becomes `hover_bg`
- Decision: a notice's timer clears only its own notice
- Decision: the dim role reads at 4.5:1 on the page

### `architecture/browsing.md`

The file tree, auto-preview, bookmarks, and file events.

- The file tree is sorted with `icu_collator`
- Approved deviation: revealing a file expands its immediate parent folder
- The file tree is a list fmc draws from a scroll position, not OpenTUI's ScrollBox
- Approved deviation: Enter on a file keeps focus in the sidebar
- Approved deviation: a file refused at startup still shows its folder
- Approved deviation: the tree has no root row
- Approved deviation: `Ctrl+.` or `.` shows and hides dotfiles, which are shown by default
- Approved deviation: auto-preview in the sidebar, and Enter alone opens
- Decision: file events replace the browse poll
- Decision: the browse poll is the fallback when the watcher cannot run
- Decision: the watches are registered on a worker, one registration at a time
- Decision: a linked worktree and the folder table refresh on file events
- Decision: bookmarks and frequent folders are per root, and merge by folder
- Decision: the sidebar keeps its visible rows, and the table's filter keeps its name index
- Decision: a listing sorts on precomputed keys and reads its metadata on a few threads
- Decision: an auto-preview reads 256 KiB, and Tab reads the rest up to the cap
- Decision: a folder change says which folder it reads
- Decision: a root whose only child is a folder opens on the welcome screen, and `R` asks before it copies

### `architecture/folder-table.md`

A folder's contents as a table.

- Decision: a selected folder shows its contents as a table in the reader
- Decision: folder_columns sets a folder's columns, and the name always comes first
- Decision: narrow widths drop columns from the end until the name keeps 16 cells
- Decision: owner, group, and the local time come from libc, cached per id
- Decision: the folder table has a focus, a cursor, a visual range, and its own keys
- Decision: the folder table is inset, ruled, summed, and iconed as the tree is
- Decision: the folder table sorts by a column, remembered per browsed folder
- Decision: the folder table's rows take the file actions, through one target
- Decision: the folder table's preview shows the path, the parent line, the details, and the mouse
- Decision: the folder table filters by name, unsets a range, pages with Ctrl+f and Ctrl+b, and copies a name with Y
- Decision: the folder table's rule runs the panel's inner width, and its details take two lines
- Known gap: a folder table has no page in the compact tier (decided 2026-11-30)
- Decision: a folder's table is a page in the compact tier

### `architecture/files.md`

File operations, menus, the Trash, and other apps.

- The context menu and the dialog are fmc views over OpenTUI's absolute views, with a catcher and a scrim
- The file-manager operations are the one write path, bounded to the browsed root
- Every write checks its path before it acts, and never overwrites
- The clipboard is fmc's own, and the footer names what it holds
- Marks are a set of paths in the browser, and Esc drops them after the clipboard
- A bulk run goes to the worker one item at a time, and stops at its first error
- Deleted entries go to the Trash through Finder, not through a direct move
- Approved deviation: files and folders open in other apps
- Approved decision: the file manager's name per platform
- Approved deviation: the Trash per platform
- Approved deviation: `open_with` in settings.json and the Open With picker
- Decision: several names are renamed or created from one multi-line editor, as a batch
- Decision: the folder menu is the context menu for a folder, opened where no row is
- Decision: the context menus set the copy-path items apart with a rule

### `architecture/changes.md`

Git, the changes screen, and change signs.

- Git is read by running `git` as a subprocess, with polling for changes
- Approved deviation: the diff chrome shows settled values after a layout change
- Approved deviation: `a` and `x` keep the selected file at the top
- Approved deviation: the changes screen opens in one-file mode
- Approved deviation: a diff header folds on release, not on press
- Approved deviation: a diff fits the pane when its lines do
- Approved deviation: the reader shows git change signs in a strip left of the line numbers
- Approved deviation: a change-row click keeps the focus on the list

### `architecture/reader.md`

The text, binary, and hex views.

- Approved deviation: dragging selects text, `y` copies it
- Approved deviation: a binary file's footer shows no stale position
- Approved deviation: the line-number gutter stays put when the reader pans
- Approved deviation: a file the reader refuses opens in a hex view, or as text
- A huge file is read in blocks on workers, never mapped

### `architecture/markdown.md`

Rendered Markdown, Mermaid, images, and tables.

- Approved deviation: search runs in the rendered Markdown view
- Approved deviation: the rendered view shows git change signs beside its blocks
- Approved deviation: a Mermaid fence in rendered Markdown is drawn as a diagram
- Decision: Mermaid is drawn by `mermaid-text` with a strict column budget
- Decision: a Mermaid diagram is measured by layout, so a resize measures it again
- Decision: a diagram wider than the reader falls back to its source in a frame
- Approved deviation: rendered Markdown headings keep their `#` marker
- Decision: heading markers are a source rewrite, not an inline hook
- Approved deviation: front matter is a code block in the rendered view
- Approved deviation: local images draw as pictures in rendered Markdown
- Decision: the rendered Markdown view draws as GitHub does, where a terminal can
- Decision: a `code_bg` theme role paints code panels and code spans
- Decision: tables are as wide as their cells, with light borders and no header fill
- Decision: links lose the underline and keep the address where OSC 8 is missing
- Decision: GitHub alerts colour their label, and the quote bar keeps the quote colour
- Decision: a badge row is chips, drawn by the inline hook from the shields.io colour
- Decision: simple HTML is rewritten as Markdown, line for line
- Decision: an image table is a stack of picture cards, and the source lines of the view are mapped back to the file
- Decision: the code panel's language is an option, `code_language`, off by default
- Decision: a highlighted fence's panel names its language, and an unhighlighted fence has no label
- Known gap: a Markdown table cuts a word in a narrow column (accepted for 0.20.0)
- Known gap: a 1 MiB Markdown file holds about 500 MB in its rendered view, and the cap does not bound it (accepted for 0.20.0)

### `architecture/syntax.md`

Grammars, highlight queries, injections, and file types.

- Phase 1 ships exactly Scouter's 16 tree-sitter grammars
- JavaScript, TypeScript, TSX, JSX, Markdown, and Zig use Core's highlight queries
- Approved deviation: `file_associations` in `settings.json` picks a file's filetype
- Approved deviation: the owner's extra grammars are highlighted
- Approved deviation: the owner's remaining grammars are highlighted (plan-00018)
- Approved deviation: Dockerfiles, build files, and common config files are highlighted (plan-00024)
- Approved deviation: git and EditorConfig files are highlighted from crates (plan-00024)
- Approved deviation: C++, C#, Ruby, PHP, Kotlin, Swift, and Dart are highlighted (plan-00024)
- Approved deviation: `.eex` and `.leex` are read as HEEx
- Approved deviation: vimdoc, just, luadoc, and luap are vendored and highlighted
- Decision: Lua patterns are an injection; Lua documentation comments take the documentation capture
- Decision: an injected sigil's body is left to its injection
- Approved deviation: HTML's `<script>` and `<style>` bodies are highlighted
- Approved deviation: JavaScript, TypeScript, and Python code inside a file is highlighted
- Approved deviation: seven more languages are highlighted (plan-00029)

### `architecture/settings.md`

settings.json, its page, themes, and the remembered state.

- Decision: a read-only `settings.json` with its keys
- fmc writes its settings.json, atomically, and never over text it cannot read
- Approved deviation: the Settings page edits settings.json on Ctrl+, and saves each change at once
- Approved deviation: fmc remembers its UI state in meta/state.json
- Approved deviation: fmc writes a JSON Schema of settings.json to meta/config.schema.json at start
- Approved deviation: fmc offers a theme catalog, chosen in settings.json
- Approved deviation: `:settings` opens the Settings page
- fmc remembers the UI state for each browsed folder
- A save takes one lock and writes only the keys it changed
- At most 50 folders are remembered, and the state file is owner-only
- The old flat state file reads as empty, with no migration
- The settings file takes nine more keys, and the Settings page edits fifteen
- The Settings page's list scrolls to the selection
- Decision: Settings values show their unit, and the help line wraps at a space

### `architecture/finder.md`

Finding names and text.

- The finder matches like Scouter: substring AND words, no fuzzy ranking
- Approved deviation: the finder can match fuzzily, from `find_mode` and `Ctrl+F`
- Decision: the finder searches the whole tree, up to 2 000 000 entries or 30 s
- Decision: the finder's walk streams its count, and its list waits for the end

### `architecture/database.md`

The SQLite viewer: the crate, the open rule, the guards, and how rows are read.

- Decision: SQLite itself reads a database, through rusqlite with a bundled build
- Decision: a database is opened from its header and sidecar files, so nothing is written beside it
- Decision: a read-only connection is guarded by an authorizer
- Decision: each database job opens its own short connection
- Decision: a file has one shared descriptor, and a read another program wrote under is not answered
- Decision: rows are read in blocks of 256, by rowid
- Decision: a grid column widens for a longer value and never narrows
- Decision: a filter or a sort lists the rowids, then reads rows by rowid
- Decision: the grid's filter is a text in any value, kept per table
- Decision: a source that cannot be paged is held, up to 10,000 rows
- Decision: a value past 1 MiB is shown in part and never copied in part
- Decision: a database is found by its first bytes, not by its name
- Decision: a changed database is read again in place
- Decision: a user's query runs only when asked, as one guarded job
- Decision: a database's pages live in the reader pane
- Decision: tables are counted only while the reader has the focus
