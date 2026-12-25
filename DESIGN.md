---
name: fmc
description: A handy terminal viewer and file manager. Two bordered panels, colour for meaning, and a menu and a dialog of its own.
colors:
  dark:
    text: "#d4d8de"
    muted: "#8b929c"
    dim: "#7f8692"
    ignored: "#4a505a"
    border: "#2a2f3a"
    row-active-bg: "#222633"
    folder: "#8fa3bf"
    selection-bg: "#2c365e"
    accent: "#818cf8"
    accent-soft: "#c7d2fe"
    accent-ink: "#0f1117"
    error: "#f2a1a1"
    hover-bg: "#1a1f2e"
    added: "#8fd3a8"
    removed: "#f2a1a1"
    modified: "#e5b880"
    added-bg: "#12281c"
    removed-bg: "#2b1518"
    added-gutter: "#173a27"
    removed-gutter: "#3b1b20"
    match-fg: "#0f1117"
    match-bg: "#e5b880"
    target-bg: "#262b46"
    target-gutter: "#343b66"
    wordmark: ["#a5b4fc", "#818cf8", "#6366f1"]
    fallback-background: "#131519"
    code-bg: "#1c1f26"
    syntax-keyword: "#c792ea"
    syntax-string: "#a7c7a1"
    syntax-comment: "#8b929c"
    syntax-constant: "#e5b880"
    syntax-function: "#82aaff"
    syntax-punctuation: "#b2b9c3"
  light:
    text: "#1f2328"
    muted: "#59636e"
    dim: "#656d78"
    ignored: "#b1b8c0"
    border: "#d0d7de"
    row-active-bg: "#eaeef2"
    folder: "#4c5c75"
    selection-bg: "#d8e0ff"
    accent: "#4f46e5"
    accent-soft: "#4338ca"
    accent-ink: "#ffffff"
    error: "#cf222e"
    hover-bg: "#edf1fb"
    added: "#1a7f37"
    removed: "#cf222e"
    modified: "#9a6700"
    added-bg: "#dafbe1"
    removed-bg: "#ffebe9"
    added-gutter: "#aceebb"
    removed-gutter: "#ffcecb"
    match-fg: "#1f2328"
    match-bg: "#ffdf5d"
    target-bg: "#e0e7ff"
    target-gutter: "#c7d2fe"
    wordmark: ["#6366f1", "#4f46e5", "#3730a3"]
    fallback-background: "#f6f8fa"
    code-bg: "#f6f8fa"
    syntax-keyword: "#8250df"
    syntax-string: "#116329"
    syntax-comment: "#646e78"
    syntax-constant: "#953800"
    syntax-function: "#0550ae"
    syntax-punctuation: "#57606a"
typography: none (the terminal font is the user's; a Nerd Font is needed for icons)
layout:
  sidebar-width: "min(40, max(28, floor(terminal width × 0.25))) columns"
  sidebar-min: 24
  reader-min: 28
  compact-below: 60
  header-rows: 2
  footer-rows: 2
  find-bar-rows: 2
  compact-footer-rows: 1
  split-diff-min-reader: 60
  resize-step: 2
  tint: 0.025
---

# Design System: fmc

## Overview

This file describes fmc's screens as they are. If the app and this file disagree, this file is wrong and gets fixed.

The interface is quiet: two bordered panels, a two-row footer (one row below 60 columns), and colour used for meaning (focus, git state, matches), not decoration.

## Colors

Two complete palettes, dark and light, in the frontmatter. fmc picks one from the terminal background: brightness `0.299 r + 0.587 g + 0.114 b` below 0.5 is dark. It checks again when the terminal announces a change, and every 3 seconds while the terminal answers. With no answer, it uses dark.

### Named Rules

- Any colour outside the palette is a bug.
- The footer band and the diff file headers use the terminal background mixed 2.5% toward white (dark) or black (light). With an unknown background they use `fallback-background`. The sidebar is not tinted.
- Accent (indigo) marks focus: the focused panel border, pills, the selected row marker `▎`, prompt marks.
- Git states always pair a colour with a letter: `M` modified, `A` added, `D` deleted, `R` renamed, `T` type change, `U` conflict, `?` untracked.

### Catalog

The pair above is the default for both modes, and `theme_mode`, `dark_theme`, and `light_theme` in the settings file choose another (`docs/configuration.md`, "Themes"). The catalog holds 16 bundled themes, from bjarneo/editor (MIT): nine dark and seven light. Each has 24 colour roles, and fmc takes its tokens from them:

- `bg` to `fallback-background` and `match-fg`; `fg` to `text`; `fg2` to `muted`; `fg3` to `dim`; `bd` to `border`; `bg3` to `row-active-bg`; `ac` to `accent`; `on` to `accent-ink`; `sel` to `selection-bg`; `err` to `error` and `removed`; `warn` to `modified` and `match-bg`; `ins` to `added`; and `kw`, `fn`, `str`, `num`, `com`, and `pun` to the six syntax tokens.
- The other tokens are mixes of two roles, with fmc's own weights: `accent-soft`, `ignored`, `folder`, `hover-bg` (`bg` mixed 30% toward `sel`), `added-bg`, `removed-bg`, `added-gutter`, `removed-gutter`, `target-bg`, `target-gutter`, and the first and last `wordmark`. The middle `wordmark` is `accent`.
- `code-bg` is the code background of fenced blocks and inline code. A theme file may set it with a `code_bg` role; without one, it is `bg` mixed halfway toward `sel`.

The page background is the terminal's, tinted as above. Not every bundled theme reaches the contrast the default pair does on its selection, tints, and match colours; the theme tests name which pairs fall short. `dim` is the one role that must read at WCAG AA (4.5:1) everywhere: on the page and on its tint, in the default pair and in every bundled theme, which the theme tests check.

## Typography

The terminal font is the user's. Emphasis is bold and colour; comments are italic. File icons are Nerd Font glyphs, not emoji.

A heading in the rendered Markdown view keeps its marker (`# `, `## `, `### `, and so on) in the heading's own colour and weight, so the level reads without a larger font. Emphasis, code, and link markers stay hidden.

## Rendered Markdown

The rendered view follows GitHub where a terminal can draw it, and takes its colours from the palette. A fenced code block is a panel on `code-bg`, with its language dimmed in the top-right corner. Inline code is a chip on `code-bg`. Table borders are `border`, and the header is bold in `text`'s heading colour on the page. A quote's bar and its text are `muted`. A link is `function` without an underline. GitHub alerts take the accent for a note, `added` for a tip, the keyword colour for important, `modified` for a warning, and `error` for a caution. Badges are chips on the colour their URL names, else the accent, in white. The full list of looks is in `docs/markdown.md`.

## Layout

A column: a row of two panels that fills the screen, then the footer.

- **Sidebar** (left): the file tree, or the change list on the changes screen. Width `min(40, max(28, 25% of the terminal))`; at least 24 columns, and the reader keeps at least 28. A width the user sets is kept for the session. From 60 to 79 columns it hides while a document is open: the `›` at the reader's title shows it and the `‹` at the list's title hides it. Below 60 columns the list is a page of its own. At 80 columns and wider `Ctrl+/` or the sidebar icon at the start of the status bar shows it.
- **Reader** (right): the file, the rendered Markdown, the image, or the stacked diff.
- **Panels**: rounded borders in every tier; the focused panel border is accent, the other is `border`.
- **Header**: two rows at the top of each panel, with a hairline under it, in every tier.
- **Footer**: two rows from 60 columns up. Row one: at 80 columns and wider, the sidebar icon and a space (when the sidebar can hide), then a pill, the browsed root and its git branch (`⎇ name`), dimmed (the folder part `dim`, the last name and the branch `muted`), or a message, and facts on the right separated by ` · `. Row two: key hints, dropped from the end to fit, with `Ctrl+q quit` kept last. Below 60 columns it is one row of words, with no root or branch (see Tiers).

### Tiers

The width picks one of three layouts. The sketches are excerpts from live runs on the demo repository.

- **Compact, below 60 columns**: two pages in the medium tier's frame. The file list fills the screen; a file opens the reader full screen. The header's `‹` goes back, and so does a tap on the title beside it (`q` and `Esc` do too). The bottom bar is one row of equal words: `Find`, `Changes`, `Keys` on the list; `Back`, `Search`, `Keys` on the reader. A notice or an open prompt takes that row.

```text
╭──────────────────────────────────────╮
│ demo-fmc                       files │
│──────────────────────────────────────│
│▎▸  assets/                         •│
│ ▸  docs/                           •│
│    README.md                       M│
│                                      │
╰──────────────────────────────────────╯
    Find     ·   Changes   ·    Keys
```

```text
╭──────────────────────────────────────╮
│ ‹  README.md      read-only rendered │
│──────────────────────────────────────│
│  Marauder's Map                     ▐│
│                                     ▐│
│  A small ledger and symbology       ▐│
╰──────────────────────────────────────╯
    Back     ·   Search    ·    Keys
```

- **Medium, 60 to 79 columns**: the list beside the reader, with the two-row header and footer. The list hides while a document is open; `‹` at the start of the list's title hides it, and `›` at the start of the reader's title shows it. The panels keep their rounded borders, and the `«` and `»` marks are not drawn.

```text
╭──────────────────────────╮╭────────────────────────────────────────╮
│ ‹  demo-fmc        files ││ README.md           read-only rendered │
│──────────────────────────││────────────────────────────────────────│
│ ▸  assets/             •││  Marauder's Map                       ▐│
  FILES  …c-ref/demo-fmc/README.md  78 lines · markdown · UTF-8 · Top
 q close   ? help   / find   d changes   Enter open   Ctrl+q quit
```

- **Wide, 80 columns and wider**: the sidebar and the reader side by side. The sidebar's show and hide is the icon at the start of the status bar: the layout glyph while the sidebar shows, its off variant while it is hidden (`◧` and `□` under plain icons). The sidebar's border carries no mark.

## Components

### Tree row

`▎` on the selected row, depth guides `│ `, the folder chevron `▾` or `▸`, the icon, the name (folders end with `/`), and on the right a bold git letter or a `•` for a folder with changes. The selected row has the `row-active-bg` surface and an accent, bold name. A row under the pointer takes the `hover-bg` surface, and the selected row keeps its own; a pointer that leaves the list clears it. Ignored files use `ignored`. A marked row (`s`) shows `✓` in `accent-soft` in the bar's cell, in place of `▎`, and keeps its name; a marked row that is also selected keeps the surface. The mark is fmc's own.

The footer's facts start with `N marked` in `accent-soft` while marks exist, and the compact bottom bar starts its Files page with the same text.

### Panel header

The sidebar shows the folder name with a quiet `files` badge (`no dotfiles` while dotfiles are hidden), or `Changes` with a count. From 60 to 79 columns a chevron leads a header's title: `›` on the reader's header while the list is hidden, and `‹` on the list's header while the list shows and can hide. A tap on the chevron, its gap, or the title beside it does the same. Each is plain accent text. Below 60 columns a `‹` leads the header's title on every page but Files; a tap on it or on the title goes back, and the bottom bar is one row of words. The reader shows a dim parent path and a bold file name, then badges: quiet (`read-only`, `rendered`, `image`, `binary`, `hex`, `lossy`, `folder`, `N entries`, `all files`, `one file`) or pills (`first 1 MiB`, `wrap`, `split`, `wide context`, `preview`). An error replaces the badges in `error`, bold, until the next key.

### Binary notice and hex view

The notice for a refused file is centred: a bold title in `text` (the refusal), the name in `accent-soft` and the size in `muted` split by a `·` in `ignored`, the hint in `dim`, then a row of buttons three columns apart, each a key in bold `accent-soft` and its action in `dim` (`t as text`, `X hex view`, `o open in the default app`), like the footer hints. The hex view fills the reader: an offset in `dim`, two spaces, the hex bytes with one space between and two between groups of eight, two spaces, then the ASCII column with `.` for a byte that does not print. A byte takes the colour of its kind in both columns: NUL `ignored`, printable ASCII `text`, ASCII whitespace `added`, other ASCII controls `accent-soft`, and bytes past ASCII `modified`. A search hit takes `match-fg` on `match-bg`, the spaces between its bytes included. The narrow bar sits at the right edge.

### Reader sign strip

One column left of the line numbers in the text view, inside a git repository. `▎` in `added` marks an added line and `▎` in `modified` a changed one. `▁` in `removed` sits on the line above a deletion, and `▔` on line 1 when the deletion is above it. The column stays blank while nothing changed, so the numbers do not move. Rendered Markdown, images, and the changes screen have none.

### Folder table

The folder table (the selected folder's contents in the reader) takes the reader's text inset, two cells, before its icon and name. The header and the summary are dim, and a thin rule in `border` runs under the header from the panel's inner left edge to its inner right edge, as the reader header's hairline does; a thumb takes the last cell where the table scrolls. Only the header's text keeps the inset. Each row has the tree's icon and colour; an ignored row dims in `ignored`. Columns have two cells between them, and size and items are right-aligned. The summary line closes the rows. The header of the column the table is ordered by takes an arrow, `↑` ascending or `↓` reversed. The row under the cursor takes the tree's selection: a `▎` bar in `accent`, an accent bold name, and the `row-active-bg` surface across the whole row. The row under the pointer takes the `hover-bg` surface across its width, and the blank space below the rows takes it too; the selected row keeps its own. A sortable column's name is underlined under the pointer. A pointer that leaves the table clears the shade, and a key clears it as well. A marked row shows `✓` in `accent-soft` in its bar, as the tree does.

A selected folder fills the reader with a table: a header line, then one line per entry in the tree's order, folders first. The header names `name` and each chosen column in `dim`. A row's name is `text`, a folder's name ends in `/`, and a name too long for its cells is cut in the middle, with `…`, so its extension stays. The git state colours a name: `M` changes in `modified`, `A` in `added`, `D` and `U` in `removed`, `R` in `accent-soft`, `T` and `?` in `muted`, and a folder with changes inside in `modified`. There is no git column. Every other cell is `muted`, and each column is as wide as its widest cell or its name, with one cell between columns. A narrow pane drops the columns from the end until the name keeps at least 16 cells, so the name is never dropped. A subfolder's count reads `1000+` past a thousand. Below the browsed root the first line is a dim `..` with no icon. A blank line follows the rows. Below it, two dim details lines give the selected row in full: its name, its size in bytes with a thin space every three digits (`819 237 bytes`), and its mode; then its created and modified times. A field drops, in the order created, mode, size, when the width needs it, and the name is cut in the middle last. The summary closes the table. A folder with no entries says `Empty folder · a new file · A new folder` in `muted`; a folder that cannot be read shows its error in `error` in place of the rows. While another folder's listing runs, the table is dimmed, and a listing past 150 ms reads `reading… N entries` in the summary. The filter's line takes the first details line's place while it takes keys: `filter` and the text in `text`, with a `▏` caret, and the summary appends `· filter <text>` while a filter is kept. The reader's header gives the folder's path as segments (`root › src › app`, with a leading `…` when the path is cut) and the quiet badges `folder` and `N entries`.

### Database view

The database view takes the folder table's inset, its plain `dim` header, `border` rule, and selected row. The list of tables has the columns `Name`, `Kind`, `Columns`, and `Rows`, the last two right-aligned; a pane too narrow drops `Columns`, then `Kind`, and keeps the name and the rows. A row not yet counted is blank, `…` while it is counted, and `–` when there is no count. A count the database may have moved past since it was taken is written `~5,000,000`, in the list and in the grid's place line, until it is taken again. A dim summary names the tables and the file's size. The schema page has a bold title, its section names in bold `accent-soft`, the columns, indexes, and keys in `text`, and the `CREATE` text in `muted`; a long line wraps at a space.

A table's grid keeps the header over its rows: `#` and each column's name in `dim`, the cursor's column name in `text`, the row numbers in `dim`, and a `│` in `border` between columns. A column whose first value that is not `NULL` is a number has its name right-aligned, as its values are. A column is 4 to 40 cells wide, from its name and the blocks of rows that have shown: it widens for a longer value and never narrows while the table is open, and the rowid's column is sized from the last row, so a jump to the end does not move the grid. Numbers are right-aligned, `NULL` is `dim` (`muted` on the cursor's row), a blob is `<blob 1.2 MB>` in `muted`, a newline is `↵`, and a cut value ends with `…`. The cursor's row takes `▎` and `row_active_bg`, and its cell `selection_bg` between `[` and `]` in `accent`, so it shows without colour too; the cell's text is `text` whatever its type. A row still being read draws `···` in `dim`. Under a `border` rule, one line gives the cell's column, type, size, and value, leaving out the size and then the type when the value does not fit, and a `dim` line the row's and the column's place (`row 120 of 5,000,000 · column 2 of 6`), the column part left out when the line is too narrow for it. The grid scrolls sideways only as far as the cursor's column needs.

The sorted column's header ends with `↑` or `↓`, and the column is wide enough to keep its name beside the arrow. A kept filter is appended to the summary (`· filter <text>`), and while its line takes keys it stands in the summary's place as the folder table's filter does: `filter`, the text, and a `▏` caret. A list still being made says `searching…` or `sorting…` in the summary, rows on their way are `···`, and a list cut at its cap says `first 1,000,000`. The header carries the quiet badges `read-only` and `SQLite`, and pills for what the rows do not say themselves: `WAL not read`, `first 10,000 rows` for a source held in part, and `changed` for a grid, filtered, sorted, or held, whose rows no longer match the database. A filter with no hit leaves the header and says `No row matches.`; the list of tables filtered by name says `No name matches "<text>".` and counts what it keeps (`1 of 3 tables and views`).

The SQL page puts the query above the grid: numbered lines, the numbers in `dim` and the caret's in `accent`, a `│` in `border`, the text in `text`, and a `▏` caret while the lines take keys. A line longer than the pane is cut, and the caret's line scrolls sideways to it. The lines take three rows, growing with the text to a third of the pane, and a `border` rule parts them from the grid. While the lines take keys the grid marks no row: no `▎`, no row surface, and no bracketed cell, so one place only looks ready for typing; they return when the lines lose the keys. Before a run one `muted` line says what to press, a query that runs says so in the grid's place (`running… leaving stops it.`), and a failed one shows its reason wrapped in `error` until the text is edited, when the line that says what to press returns. A scrollbar belongs to the result and starts under the rule, never beside the text. Without rows to act on, before a run or after a refusal, the footer and the row menu offer only the text and the run, with no filter and no row keys; `Esc` reads `done` while there is no result to return to. A row of the result takes the whole pane.

The row page is one field a line: the name in `accent-soft`, the type in `muted`, and the value in `text`, `NULL` in `muted`, wrapped under its column; a pane too narrow puts the value under the name, and a `NULL` there has no value line, since its type says it. The field under the cursor takes `▎`, `row_active_bg`, and its name in bold `accent`. A value shows up to 1,000 lines, and after 10,000 lines of a row each later value shows its first line; a `muted` line says so (`… shows 1,000 lines of 1.0 MB`). A schema ends at 10,000 lines with `… more than the page holds`.

### Bulk editor

The bulk name editor (`Alt+r` renames the marked entries, `Alt+a` creates several) is a box centred over the page with the scrim, as the dialog is: its border is `accent`, its background the dialog's tint. Its title sits in the top border (`Rename 5 entries`, `New entries`). Each line has its number in `accent` on the caret's line and in `dim` on the others, its text in `text`, and the caret is a `▏` in the line where the typing is. The hint row under the lines says `Ctrl+s saves · Esc cancels` in `muted`; a refusal replaces it in `error`. A rename's review lists `old → new` in `text`, with `… and N more` in `muted` when the box cannot hold them all, and its hint says `Enter renames N entries · Esc goes back`.

### Folder picker

The folder picker (`'` lists the bookmarks, `Z` the frequent folders) is a box centred over the page, like the bulk editor's. Its title is in the top border (`Bookmarks`, `Frequent folders`). A query line starts with `›` in `muted` and carries the caret `▏`, and each folder's path under the root is a row in `text`; the selected row takes the `▎` bar and `accent` bold. A query that keeps nothing says `No folder matches the query.` in `muted`, and the hint names Enter and Esc in `muted`.

### Rendered search marks

In the rendered Markdown view, `/` marks each occurrence of the query in the text the view draws. Every match takes `match-fg` on `match-bg`, as the code view's match does. The current match takes the text colour on `target-bg`, so `n` and `N` show which one they reached. A fenced block in a highlighted language is marked the same way; a block of another language is counted and not marked. The marks are fmc's own.

In the rendered view, the same signs sit at the left edge beside each changed block: a bar in `added` or `modified` for the block's rows (the stronger one when a block has both), and `▁` in `removed` under the block above a deletion. The text does not move. The sign column is over the padding, so a block with a change keeps its width.

### Footer pills and hints

Pills name the context: `FILES`, `READER`, `CHANGES`, `DIFF`, `FIND`, `TEXT`, `SEARCH`. A pill is `accent-ink` on `accent`, bold. Hints show the key in `accent-soft` and the action in `dim`. A key is written as the `?` card writes it: `Ctrl+q`, `Alt+i`, never `^q` or `alt+i`. Position reads `All`, `Top`, `Bot`, or a percentage.

### Mermaid diagram

A `mermaid` fence in the rendered view is drawn on `fallback-background`, across the reader's text width, the same span a code block takes, with the diagram at its left. Box lines take `border`, labels `text`, and a fallback's reason `muted`; a fallback's framed source sits on the same fill.

### Diff file band

One band per changed file on the tinted background: the marker, a fold chevron, the bold coloured letter, the bold name (`accent-soft` when active), `← old` for a rename, the dim folder, and on the right the counts and a five-cell stat bar of `▪` (green for added, red for removed, at least one cell each when both exist). Hunk header lines are not drawn. The stacked body is as wide as the pane, or wider only while a line of an unfolded diff overflows it, so a diff whose lines fit shows its bar at the right edge with nothing to pan.

### Key list

`?` shows the key list in the reader, in place of the document, as tables: Browse, Reader, Changes, Everywhere, and Mouse. `?` or `Esc` brings the document back, with its scroll position and search.

### Context menu

A rounded border in `accent` on the `tint` background, over the page at the pointer or at the selected row (`Space`, or a right-click on a row). Each row is one line, padded two columns on each side: the label in `text` and the row's key at the right edge in `muted`. The selected row fills with `row-active-bg` and its label is bold; it has no `▎` marker (the owner, 2026-11-27). Delete's label is in `error`. A disabled row (Paste with nothing copied) is `muted`, its key `dim`, and the selection skips it. A rule is never drawn above the first row. A rule in `border` separates the groups: opening (Open, Open With…, Show in the file manager), copying a path (Copy Relative Path, Copy Full Path), creating (New file, New folder), changing an entry (Rename to Duplicate), and Delete. The folder menu has the same rules between its groups. The box is the longest label, a three-column gap, and the longest key, plus six columns wide, and the rows and rules plus two tall. It sits at its anchor and flips above it, or moves left, to stay on the screen. In the compact tier it is a bottom sheet across the full width, above the bottom bar. The menu is fmc's own.

A menu longer than its window scrolls. The window shows up to sixteen rows, or fewer on a short screen, and moves with the selection, so the Open With picker fits any terminal. The menu's look does not change while it scrolls.

### Dialog

A rounded border in `accent` on the `tint` background, centred and at most 56 columns wide. It has a bold title in `text`, a wrapped message, an optional one-line field (the terminal cursor shows in it while the field has the focus), an error line in `error`, and buttons on the right. The focused button is filled with `accent` and its label is `accent-ink` in bold. A pointer over a button tints its label in `accent` with no fill, and does not move the focus, so Return still picks the focused button. In the compact tier the dialog spans the width less a column on each side. A scrim dims the page under it with a colour gain of 0.4, and the page takes no clicks while a dialog or the Settings page is open.

### Settings page

The Settings page fills the content area as the changes screen does, and in the compact tier it is a page of the stack. The rows sit in three groups, Browsing, Reading, and Appearance, each under an uppercase heading in bold `dim`, with a blank row above the page and between the groups. When the rows are taller than the content area, the list scrolls to follow the selected row, and the key and help stay at the bottom. One row per setting, indented four columns: its name (`Auto preview`) in `muted` in an 18-column label column, then the value. An on-or-off value is `● on` in `accent` or `○ off` in `muted`; a number is in `accent-soft` with its unit after it (`2 rows`, `5 lines`, `2 s`, `4 spaces`, `1 MiB`); a choice is in `accent-soft` between `‹ ›`, which are `dim`, or `muted` on the selected row. The selected row fills with `row-active-bg` and its name is bold in `text`. Under the rows, after a blank row: `settings.json` and the selected row's key in `dim`, then its help line in `muted`, which wraps at a space onto a second row when the page is narrower than the line. There are no boxes or Save button: Enter or Space changes a row, and the change saves at once.

### Welcome

A three-row block wordmark in the three `wordmark` colours, a tagline with the version, a rounded hint card, and a line that says there is no editing. Below 80 columns the closing line breaks at its ` · `. From 60 to 74 columns the card goes, since the reader beside the list is narrower than it; the wordmark, tagline, and prompt stay. Below 60 columns there is no welcome screen: the list is the first page.

## Do's and Don'ts

### Do

- Keep the look the app has; describe it here.
- Use the palette tokens by name.

### Don't

- Add colour for decoration.
- Use emoji for icons.
- Let the app drift from this file without a fix to one of them.
