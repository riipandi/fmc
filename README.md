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

A fast file viewer and manager for the terminal. Browse a folder, read code with syntax highlighting, preview Markdown with its diagrams and images, find files and text, review what git reports as changed, and create, rename, copy, move, or delete files without leaving the keyboard.

fmc was originally ported from [Scouter](https://github.com/indrazm/scouter). It adds file operations, a settings page and themes, more languages, pictures in the Markdown preview, opening files in other apps, and support for Linux. [Differences from Scouter](docs/parity.md) lists each change.

It runs on macOS (Apple silicon and Intel) and Linux (x86_64 and aarch64).

## Install

With Homebrew, on macOS or Linux:

```sh
brew install riipandi/tap/fmc
```

With the install script, which picks the build for your system and checks its checksum:

```sh
curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
```

Nix, the AUR (`fmc-bin`), `.deb` and `.rpm` packages, canary builds, and building from source are covered in [docs/install.md](docs/install.md).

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

[docs/index.md](docs/index.md) is the starting point: installing, everyday use, every key, configuration and themes, the command line, the differences from Scouter, and development.

## Contributions

Welcome, and thank you for your interest in contributing to this project! There are many ways in which you can contribute,
beyond writing code. You can read this repository’s [Contributing Guidelines](./CONTRIBUTING.md) to learn how to contribute.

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
