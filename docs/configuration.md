# Configuration

fmc reads one optional settings file when it starts. You can edit it by hand, and a change applies on the next start. The [Settings page](usage.md#settings-page) (`Ctrl+,`) also writes it: each change you make there saves at once.

## Location

`$XDG_CONFIG_HOME/fmc/settings.json`, or `~/.config/fmc/settings.json` when `XDG_CONFIG_HOME` is unset, empty, or relative.

## Keys

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `auto_preview` | `true` or `false` | `true` | Whether moving through the file list shows each file in the reader. |
| `sidebar_jump` | whole number, 1 or more | `2` | How many rows `[` and `]` move the file list. |
| `reader_jump` | whole number, 1 or more | `5` | How many lines `[` and `]` scroll the reader. |
| `poll_seconds` | whole number, 1 to 60 | `2` | Seconds between checks for changes made outside fmc, when fmc cannot watch files and on the changes screen. The tree, the folder table, the git marks, and the open file follow file events instead (see [Refresh](#refresh)). A check that takes long waits longer before the next one, up to fifteen times this. |
| `tab_width` | whole number, 1 to 8 | `4` | How many spaces a tab takes in the text reader. |
| `images` | `true` or `false` | `true` | Whether the rendered Markdown view draws the pictures in its image boxes. Off, a box keeps its name and its rows, without the picture. |
| `code_language` | `true` or `false` | `false` | Whether a highlighted code block in the rendered Markdown view names its language in the top-right corner of its panel. Off, the panel has no label. |
| `icons` | `"nerd"` or `"plain"` | `"nerd"` | `nerd` draws a Nerd Font icon for each file and folder. `plain` draws only `▸` and `▾` for folders, for a terminal without a Nerd Font. |
| `max_text_size` | whole number of MiB, 1 to 16 | `1` | The most of a text file the reader shows, in MiB. A longer file is cut, and the footer says `first N MiB`. A preview reads only the first 256 KiB; Tab or Enter reads the rest up to this size. |
| `diff_context` | whole number, 0 to 50 | `3` | Lines of unchanged text shown around each change in the changes view. |
| `diff_context_wide` | whole number, 0 to 200 | `12` | Lines of unchanged text shown around each change in the wide view, which `x` switches to. |
| `hidden_names` | list of names | `[]` | Names the file list hides in every folder, such as `.Trash`, on top of the names fmc always hides (`.git`, `.DS_Store`, and a few more). Read at start: the Settings page does not edit it. |
| `mouse` | `true` or `false` | `true` | Whether fmc turns on mouse tracking. Read at start, so a change applies the next time fmc starts. |
| `git_gutter` | `true` or `false` | `true` | Whether the reader marks the lines that differ from `HEAD` in a file inside a git repository. The marks appear in a strip left of the line numbers, and beside the changed blocks of the rendered Markdown view. |
| `folder_columns` | list of column names: `size`, `modified`, `permissions`, `owner`, `group`, `kind`, `items` | `["size", "modified", "permissions", "owner"]` | The columns of a selected folder's table in the reader, in order, after its name. `[]` shows the name column alone. An unknown name, such as the `git` column this release removed, is skipped with a notice, and a value that is not a list keeps the default. Read at start: the Settings page does not edit it, so a change applies at the next start. See [Folder view](usage.md#folder-view). |
| `file_associations` | object of pattern to filetype name | none | Which filetype a file is highlighted as, and whether `m` renders it as Markdown. See [File associations](#file-associations). |
| `editor` | string: an app name or an app path | `""` | The app that `e` opens the browsed folder with. Empty opens the folder in Finder (macOS) or File Manager (Linux). See [Opening in other apps](#opening-in-other-apps). |
| `open_with` | object of pattern to a list of app names or `.app` paths | none | The apps the Open With picker (`O`) offers first for a file that matches the pattern. See [Opening in other apps](#opening-in-other-apps). |
| `find_mode` | `"substring"` or `"fuzzy"` | `"substring"` | How the file finder matches names when it opens. See [Finder](#finder). |
| `theme_mode` | `"auto"`, `"dark"`, or `"light"` | `"auto"` | Which palette to show. `auto` follows the terminal's background. `dark` and `light` force one. See [Themes](#themes). |
| `dark_theme` | a theme id | `"default"` | The palette for dark mode: `default`, or a theme id that is dark. See [Themes](#themes). |
| `light_theme` | a theme id | `"default"` | The palette for light mode: `default`, or a theme id that is light. See [Themes](#themes). |

A key that is not listed is ignored.

The settings file holds only these keys. fmc keeps other state in its own file, described in [Remembered state](#remembered-state).

## Refresh

fmc refreshes the file list, the folder table, the git marks, and the open file when the files change. It watches the folders it shows and the `.git` folder of a repository, and a change shows after a pause of about a fifth of a second. Without a change, fmc runs no git.

If the system cannot watch files, fmc checks every `poll_seconds` instead. The footer says `File events are off`, with the reason, once. One cause is a system limit on watched folders: on Linux, the inotify limit `max_user_watches`. The check stays on for that run; restart fmc to try file events again.

## Remembered state

fmc keeps some of your choices across runs, for each folder you browse, in `$XDG_CONFIG_HOME/fmc/meta/state.json`, or `~/.config/fmc/meta/state.json` when `XDG_CONFIG_HOME` is unset, empty, or relative. It writes the file about a second after your last change. A change still waiting when you quit is written before fmc exits.

The file keeps these choices:

- the file list's width (`Ctrl+←` and `Ctrl+→`, or a drag on its edge);
- wrapping in the reader (`w`);
- on the changes screen, side by side (`s`), the wider context (`x`), and all files (`a`);
- the dotfiles (`Ctrl+.` or `.`), which stay as you set them when you go up a folder with `-`;
- the finder's name matching (`Ctrl+F`), and a `find_mode` you set on the Settings page;
- the order of a folder table (`,` and a letter in the table, such as `,s`);
- the bookmarks you set with `M`, and how often each folder under the browsed folder was shown in the table, which `Z` ranks. A root keeps at most 200 folders of visits, the least recently and least often shown going first. Bookmarks and visits belong to the folder you browse and are not carried to a new one.

Each folder keeps its own choices. A folder you open for the first time starts from the choices of the folder you used last, except the finder's matching, which starts from `find_mode` in `settings.json`. fmc keeps the 50 folders you used most recently; a folder you have not used for longer than those is forgotten. A file from an earlier version of fmc is not read, so its choices reset once.

Two choices are not kept. The file list's visibility (`Ctrl+/`) returns to automatic when a document opens or closes, and at the 80-column crossing. The folds of the changes screen reset as well.

A folder's finder matching is saved once you flip it with `Ctrl+F` or change `find_mode` on the Settings page. Until then, `find_mode` in `settings.json` sets the start, so a hand edit of it applies. A file that does not parse, or holds a value of the wrong type, reads as its default with no message. The next save replaces the file. The file lists folder paths, so fmc writes it readable by you alone. If the folder cannot be written, the footer says so once per run.

## Errors

fmc keeps every key at its default when the settings file is not valid JSON, when its top level is not an object, or when it is over 1 MiB. A key with the wrong type, or a jump below 1, keeps its own default. A `file_associations` entry that fails is skipped, and the others still apply. fmc shows these problems in the footer once, at start. A missing file means the defaults, with no message.

## Editor completion

At each start, fmc writes a JSON Schema for the settings file to `$XDG_CONFIG_HOME/fmc/meta/config.schema.json`, or `~/.config/fmc/meta/config.schema.json`. An editor that reads a `$schema` key then completes the keys and their values, and flags a misspelt key or a value of the wrong type.

- When `settings.json` exists and has no `$schema`, fmc adds `"$schema": "./meta/config.schema.json"` as its first key at start. Nothing else changes: your values, their order, and the layout stay. A `$schema` you wrote stays as it is. A file that is not valid JSON is left alone. The Settings page adds the same line when it creates the file.
- The path is relative to the folder of `settings.json`. VS Code and Zed resolve it there. If you move the file, change the path.
- fmc rewrites the schema only when it is missing or differs from the one this version writes. Do not edit it, because the next start overwrites a change.
- A theme id in `dark_theme` or `light_theme` completes from the bundled themes of its mode. The schema accepts any text there, so a theme in your `themes` folder is valid too.
- A folder fmc cannot write, such as a read-only one, shows a footer notice at each start until the write works. fmc still reads the settings file.
- `fmc --help` and `fmc --version` write nothing. Starting fmc writes the schema only when it is missing or out of date.
- VS Code and Zed both use the vscode-json-languageservice library, which reads JSON Schema draft-07.

## Saving from the Settings page

The Settings page edits sixteen keys: `auto_preview`, `sidebar_jump`, `reader_jump`, `git_gutter`, `find_mode`, `poll_seconds`, `tab_width`, `images`, `code_language`, `max_text_size`, `diff_context`, `diff_context_wide`, `icons`, `theme_mode`, `dark_theme`, and `light_theme`. Edit `file_associations`, `hidden_names`, `folder_columns`, `mouse`, `editor`, and `open_with` by hand.

The page shows a number with its unit after it (`2 s`, `4 spaces`, `1 MiB`); the file keeps the plain number, such as `"poll_seconds": 2`.

- Each change saves when you make it. A save reads the file again and sets only the keys the page changed. Every other key stays as it is, including keys fmc does not know and hand edits made since fmc started.
- A save writes the keys in alphabetical order, so the first save of a file that was in another order reorders it. Values keep their types.
- A file that is not valid JSON, or whose top level is not an object, refuses the save. Nothing is written, and the file keeps its bytes. The page shows the value the file has, and the footer says `Not saved: settings.json is not valid JSON (line N); nothing was saved. The value went back.` Fix the file, then make the change again.
- A missing file is created with the one key and the `$schema` line (see [Editor completion](#editor-completion)). A missing folder is created too.
- A `settings.json` that is a symbolic link is written through to the file it points to, and the link stays. The target can be anywhere the link reaches.
- Each save goes to a temporary file beside the target, which then replaces it. A crash leaves either the old file or the new one. Comments are not kept, because the parser refuses them, so a save cannot drop them silently.
- Without a usable home folder (no `HOME`, and no absolute `XDG_CONFIG_HOME`), the page cannot save, and it says so.

## Themes

Each mode has one palette. `dark_theme` picks the dark one, and `light_theme` picks the light one. `theme_mode` picks which one shows. `default` is the palette fmc was originally ported with, and it is the default for both modes. The other ids come from the bundled catalog or from your own files.

- The bundled dark themes are `dark`, `catppuccin`, `tokyo-night`, `gruvbox`, `kanagawa`, `rose-pine`, `one-dark`, `everforest`, and `nord`. The bundled light themes are `light`, `catppuccin-latte`, `tokyo-night-day`, `gruvbox-light`, `rose-pine-dawn`, `one-light`, and `flexoki-light`. They come from bjarneo/editor (MIT).
- A file named `<id>.json` in `$XDG_CONFIG_HOME/fmc/themes/`, or `~/.config/fmc/themes/`, is a theme with that id. A file with the id of a bundled theme replaces it. Other files in the folder are ignored.

A theme file is strict JSON, with no comments:

```json
{
  "name": "Hogwarts Dusk",
  "mode": "dark",
  "bg": "#101418", "bg2": "#0c0f12", "bg3": "#1c232b", "bd": "#2b3440",
  "fg": "#dfe6ee", "fg2": "#9aa6b4", "fg3": "#6f7b89", "ac": "#e0b25a", "ins": "#8fd19e",
  "vis": "#7c9cd6", "cmd": "#d6a0d6", "kw": "#c792ea", "fn": "#82aaff", "str": "#a7c7a1",
  "num": "#f2a65a", "ty": "#5ec4c4", "mac": "#f07a8a", "com": "#7f8a99", "pun": "#b2b9c3",
  "prop": "#e5c07b", "warn": "#e5b880", "err": "#f2a1a1", "sel": "#2c365e", "on": "#101418"
}
```

- `mode` is `"dark"` or `"light"`. The id must be used in the slot of its mode. `name` is optional, and it defaults to the id.
- The 24 colour keys are required, and each is a `#rrggbb` value. fmc checks `bg2`, `vis`, `cmd`, `ty`, `mac`, and `prop`, but does not show them. Any other key is ignored.
- `code_bg` is optional, a `#rrggbb` value for the background of code blocks and inline code. Without it, the background is `bg` mixed halfway toward `sel`.
- `hover_bg` is optional, a `#rrggbb` value for the row under the pointer. Without it, the background is `bg` mixed 30% toward `sel`.
- A file that cannot be read or parsed is skipped, and the footer names it. The id `default` cannot be a file, because the built-in palette uses it.
- A `dark_theme` or `light_theme` that is not a theme, or that names a theme of the other mode, keeps `default` for that slot. The footer says so.
- The page background is the terminal's background, tinted the same way. When `theme_mode` forces a mode that differs from the terminal's, the page uses the palette's own background.
- fmc reads themes once, at start, like the other keys. It only reads theme files. The Settings page does not write them.

## File associations

`file_associations` works like VS Code's `files.associations`. Each key is a pattern, and each value is the filetype that a matching file shows as.

```json
{
  "file_associations": {
    "*.rs.bak": "rust",
    "*.env.example": "dotenv",
    ".env.*": "dotenv",
    "docs/**/*.txt": "markdown"
  }
}
```

- A pattern with no `/` matches the file name in any folder. A pattern with a `/` matches the path from the folder fmc opened. A file outside that folder matches by its name only.
- `*` matches any run of characters within one name or folder. `**` matches any number of folders, so `docs/**/*.txt` matches `docs/owls.txt` too. `?` matches one character, and `{a,b}` matches either alternative.
- Case follows the filesystem. A pattern ignores case on macOS and Windows, and matches case exactly elsewhere.
- Values are fmc's filetype names, such as `rust`, `bash`, `json`, `markdown`, or `typescriptreact`. Besides the languages fmc colours from its first port, it highlights `astro`, `cmake`, `cpp`, `csharp`, `dart`, `diff`, `dockerfile`, `editorconfig`, `elixir`, `gitattributes`, `gitconfig`, `gitignore`, `graphql`, `groovy`, `haskell`, `heex`, `hcl`, `ini`, `jsdoc`, `json5`, `just`, `kotlin`, `lua`, `make`, `nix`, `objc`, `ocaml`, `php`, `powershell`, `properties`, `proto`, `query`, `r`, `regex`, `ruby`, `scala`, `scss`, `sql`, `svelte`, `swift`, `vim`, `vimdoc`, `vue`, and `xml`.
- `query` is a tree-sitter query (`.scm` files). `shellscript` means `bash`, and `jsonc` means `json`. `dotenv` and `env` mean `bash`, which reads `KEY=value` lines and `#` comments. `plaintext` shows a file as plain text, with no highlighting.
- `vimdoc` is Vim help. A file gets it only from an association, such as `"doc/*.txt": "vimdoc"` for a plugin's help folder, because a `.txt` file is plain text by default.
- A name fmc does not know is skipped with a notice that names the pattern.
- Some names need no association. `Dockerfile.*`, `Containerfile.*`, and `*.dockerfile` files read as `dockerfile`. `CMakeLists.txt` reads as `cmake`. `.env`, `.env.*`, and `*.env` read as `bash`. The ignore files, such as `.dockerignore` and `.npmignore`, read as `gitignore`. `.eex` and `.leex` files read as `heex`.
- When several patterns match a file, a path pattern wins over a name pattern. Then the longer pattern wins, and then the pattern that sorts first.
- An association sets the highlighting in the reader, in the finder's preview, and on the changes screen. A file with a `markdown` association opens rendered, and `m` shows its source.
- fmc has no built-in association for env files. The example above is only an example.

## Finder

`find_mode` sets how the file finder (`/`) matches a name when it opens. `"substring"` is the default. Every word of the query must appear in the path, ignoring case. `"fuzzy"` takes the whole query as one pattern, spaces included, and matches its letters in order anywhere in the path, ignoring case. The best matches come first, and the matched letters are highlighted.

`Ctrl+F` in the finder flips the match, and the query runs again. The footer shows `fuzzy` while fuzzy matching is on. The flip is saved for the folder you browse, so a restart there keeps it; a new folder starts from `find_mode`. To change the start for every folder that has no flip yet, change `find_mode` on the Settings page. A value that is neither name is ignored with a notice, and `"substring"` is used.

## Opening in other apps

`editor` names the app that `e` opens the browsed folder with. `open_with` names the apps that the Open With picker (`O`) offers for a file.

```json
{
  "editor": "Zed",
  "open_with": {
    "*.md": ["Zed", "Typora"],
    "**/*.png": ["/Applications/Pixelmator Pro.app"]
  }
}
```

- `editor` is an app name or an app path. On macOS, fmc passes it to `open -a`. On Linux, it is a `.desktop` file, named or given by path as `gtk-launch` takes it, or a program on `PATH`. A program gets the folder as its one argument. When `editor` is empty, the default, fmc opens the folder in Finder (macOS) or File Manager (Linux). An app that is not installed shows the reason the launcher gives, in the footer.
- `open_with` takes the patterns of [File associations](#file-associations). The one pattern that `file_associations` would pick for a file gives its apps. The picker lists those apps first, then the apps the platform lists for the file with the default marked, then Finder (macOS) or File Manager (Linux), which is always last.
- An entry that does not parse is skipped, and so is a value that is not a list, or an item that is not a non-empty text. Each skip gets a notice that names its pattern. The rest of the file still applies.
- Neither key is on the Settings page. Edit them by hand. fmc reads them at start.

## Keymap file

`$XDG_CONFIG_HOME/fmc/keymap.json`, or `~/.config/fmc/keymap.json`, sets key bindings. It is a JSON object of `"<context>.<key>": "<action>"` entries, and a `null` value unbinds a default key. fmc reads it only at start. A bad entry is skipped with a footer notice that names its line, and the other entries still apply. A file that is not a JSON object keeps every default. The format, the context and action names, and the notices are in [Keys](keymaps.md#changing-the-keys).
