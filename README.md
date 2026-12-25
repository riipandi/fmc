<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/png/logo-dark@2x.png">
    <img alt="fmc" src="assets/brand/png/logo-light@2x.png" width="200">
  </picture>
</h1>

[![Rust](https://img.shields.io/badge/rust-v1.100-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/riipandi/fmc?logo=github)](https://github.com/riipandi/fmc/releases)
[![CI](https://github.com/riipandi/fmc/actions/workflows/ci.yml/badge.svg)](https://github.com/riipandi/fmc/actions/workflows/ci.yml)
[![Release build](https://github.com/riipandi/fmc/actions/workflows/release.yml/badge.svg)](https://github.com/riipandi/fmc/actions/workflows/release.yml)
[![License](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue.svg)](#license)
[![Contributing](https://img.shields.io/badge/Contributions-welcome-gray.svg)](https://github.com/riipandi/fmc/graphs/contributors)

A fast file viewer and manager for the terminal. Browse a folder, read code with syntax highlighting, preview Markdown with its diagrams and images, look inside SQLite databases, find files and text, review what git reports as changed, and create, rename, copy, move, or delete files without leaving the keyboard.

fmc was originally ported from [Scouter](https://github.com/indrazm/scouter). It adds file operations, a settings page and themes, more languages, pictures in the Markdown preview, opening files in other apps, and support for Linux. [Where fmc comes from](docs/origins.md) tells the origin story.

It runs on macOS (Apple silicon and Intel) and Linux (x86_64 and aarch64).

![fmc browsing its own repository: the file tree with src/main.rs selected, and the file open in the reader with syntax colours](assets/screenshots/browse-code.png)

## Features

fmc reads first. It changes a file only when you ask, from the file list, and only inside the folder you opened.

- **Browse.** A tree of the folder, with git marks on changed files and folders, icons, and ignored entries dimmed. Dotfiles can be hidden. The tree, the folder table, and the open file refresh when the files change, so a change by an editor or an agent shows up without a reload. Selecting a folder shows its contents as a table, with the columns you choose.
- **Read code.** Syntax colours for more than 50 languages and config formats, from Rust and Python to Dockerfile, Nix, and Terraform.
- **Preview Markdown.** Headings, tables, task lists, code blocks on panels, GitHub alerts, and badges as chips, with YAML or TOML front matter. Mermaid diagrams are drawn as boxes, and local images and image tables as pictures. A terminal without image support shows them as coloured blocks.
- **Look into databases.** A SQLite database opens as its tables and rows, with the schema, a filter, a sort, and a page for one read-only query. fmc never changes it.
- **Find.** Find a file by name, with substring or fuzzy matching (`Ctrl+F`), or search the text inside files, with a preview of each match.
- **Review changes.** The changes screen shows every file git reports as changed, as one diff or stacked, unified or side by side, with folding and hunk jumps. The reader marks the lines that differ from `HEAD`.
- **Manage files.** Create, rename, copy, move, and delete from the file list, with marks for several rows. Deletes go to the Trash, and nothing is overwritten.
- **Open in other apps.** Open a file in its default app or one you pick, open a folder in your editor, or show an item in Finder or File Manager.
- **Hex view.** Binary files, and text that is not UTF-8, open in a hex view with offsets, coloured bytes, an ASCII column, and search.
- **Settings and themes.** A Settings page (`Ctrl+,`, or `:settings` in any terminal) for sixteen settings. There are 16 bundled themes, nine dark and seven light, and you can add your own.
- **Remembers your layout.** Sidebar width, wrapping, dotfiles, and the find mode carry over to the next run.

Every action has a key, and the mouse works too. Icons need a [Nerd Font](https://www.nerdfonts.com/) in your terminal.

## Screenshots

<table>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/markdown-preview.png" alt="A Markdown note rendered in fmc: front matter, badge chips, a note alert, a table, and a code panel"><br><sub>Markdown in the reader: front matter, badge chips, a GitHub alert, a table, and a code panel.</sub></td>
    <td width="50%" valign="top"><img src="assets/screenshots/find-content.png" alt="Text search in fmc: the matching lines of several files, with a preview of the selected file and its match highlighted"><br><sub>Find text: <code>/</code>, then <code>Tab</code>, lists each matching line with its file, and previews the match.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/git-changes.png" alt="The changes screen in fmc: the changed files on the left, and the diff of the selected file on the right, with added lines in green"><br><sub>The changes screen: every file git reports as changed, with the diff of the selected one.</sub></td>
    <td width="50%" valign="top"><img src="assets/screenshots/settings-theme.png" alt="The Settings page in fmc: its settings in three groups, with the bundled tokyo-night theme chosen as the dark theme"><br><sub>The Settings page, here with the bundled tokyo-night theme as the dark theme.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/folder-table.png" alt="A folder in fmc as a file manager: a table of files with sizes and dates, three files marked, and the context menu open"><br><sub>The folder table: sort by size, mark files, and open the context menu with <code>Space</code>.</sub></td>
    <td width="50%" valign="top"><img src="assets/screenshots/bulk-rename.png" alt="Bulk rename in fmc: three marked files, each shown with its old name and its new one before the rename is confirmed"><br><sub>Bulk rename: edit the marked names in one editor, then review each <code>old → new</code> before it is applied.</sub></td>
  </tr>
</table>

## Install

With Homebrew, on macOS or Linux:

```sh
brew install riipandi/tap/fmc
```

With the install script, which picks the build for your system and checks its checksum:

```sh
curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
```

Nix, `.deb` and `.rpm` packages, canary builds, and building from source are covered in [docs/install.md](docs/install.md). `fmc update` shows the newest stable and canary releases and how fmc was installed; see [Update](docs/install.md#update).

## Quick start

```sh
fmc            # open the current folder
fmc <path>     # open a folder, or a file and its folder
```

| Key | Does |
| --- | --- |
| `Enter` | Opens the selected file in the reader |
| `Tab` | Switches between the file list and the reader |
| `/` | Finds a file by name, or text inside files |
| `d` | Shows what git reports as changed |
| `Space` | Opens the menu for the selected file |
| `?` | Lists every key |

Quit with `Ctrl+q` or `:q`.

## Documentation

[docs/index.md](docs/index.md) is the starting point: installing, everyday use, every key, configuration and themes, the command line, where fmc comes from, and development.

## Contributions

Welcome, and thank you for your interest in contributing to this project! There are many ways in which you can contribute,
beyond writing code. You can read this repository’s [Contributing Guidelines](./CONTRIBUTING.md) to learn how to contribute.

## Acknowledgements

fmc builds on several open-source projects:

- **[Scouter](https://github.com/indrazm/scouter)** by Indra Zulfi Mushoddaq — the terminal file viewer fmc was originally ported from: its look, its layout, and its keys (MIT).
- **[OpenTUI](https://github.com/anomalyco/opentui)** — the terminal UI framework and native renderer that draws every screen (MIT).
- **[Tree-sitter](https://tree-sitter.github.io/tree-sitter/)** and its grammar authors — syntax highlighting for every language fmc reads (MIT).
- **[mermaid-text](https://github.com/leboiko/markdown-reader/tree/master/crates/mermaid-text)** by Luis Eduardo Boiko Ferreira — Mermaid diagrams drawn as text in the Markdown preview (MIT).
- **[Frizbee](https://github.com/saghen/frizbee)** by Liam Dyer — the fuzzy matcher behind the fuzzy file-name search (MIT).
- **[yazi](https://github.com/sxyazi/yazi)** by sxyazi — inspiration for the folder table's visual select, sorting, filter, bulk rename, and bookmarks (MIT).

Every crate fmc ships, with its license text, is listed in `THIRD_PARTY_LICENSES.html`, included in each release.

## License

Licensed under either of [Apache License 2.0][license-apache] or [MIT license][license-mit] at your option.

> Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you,
> as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

Copyrights in this project are retained by their contributors.

See the [LICENSE-APACHE](./LICENSE-APACHE) and [LICENSE-MIT](./LICENSE-MIT) files for more information.

---

<sub>🤫 Psst! If you like my work you can support me via [GitHub sponsors](https://github.com/sponsors/riipandi).</sub>

[![CreatorBadge](https://badgen.net/badge/icon/Aris%20Ripandi?label=Made+by&color=black&labelColor=black)](https://x.com/intent/follow?screen_name=riipandi)

<!-- References -->

[license-apache]: https://www.tldrlegal.com/license/apache-license-2-0-apache-2-0
[license-mit]: https://www.tldrlegal.com/license/mit-license
