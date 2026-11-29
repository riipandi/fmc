# Install

fmc runs on macOS (Apple silicon and Intel) and on Linux (x86_64 and aarch64). Windows is not supported yet. Pick the way that suits your system below.

## Install script

```sh
curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
```

The script installs the newest stable release into `~/.local/bin`. `--version 0.11.0` pins a version, `--canary` installs the newest canary, `--install-dir <dir>` picks another folder, and `--dry-run` prints what it would do and downloads nothing. It checks the archive's SHA-256 sum, runs the binary once, warns when the folder is not on your `PATH`, and never uses `sudo`. The environment variables `FMC_VERSION`, `FMC_CANARY`, and `FMC_INSTALL_DIR` do the same as the options, and `NO_COLOR` turns the colours off.

## Homebrew (macOS and Linux)

```sh
brew install riipandi/tap/fmc
```

The formula `fmc` comes from the `riipandi/homebrew-tap` tap. `brew upgrade fmc` installs a newer release.

## Nix

```sh
nix run github:riipandi/fmc
nix profile install github:riipandi/fmc
```

The flake takes the release archive for your system, so it works once a release is published.

## Arch Linux (AUR)

```sh
yay -S fmc-bin
```

`fmc-bin` installs the release binary, with its licences and docs, for `x86_64` and `aarch64`.

## Debian, Ubuntu, and Fedora packages

Each Linux release has a `.deb` and a `.rpm` for `x86_64` and `aarch64`, on the [releases page](https://github.com/riipandi/fmc/releases):

```sh
sudo apt install ./fmc-<version>-x86_64-unknown-linux-gnu.deb
sudo dnf install ./fmc-<version>-x86_64-unknown-linux-gnu.rpm
```

## Release archive

Every release has an archive per target, `fmc-<version>-<target>.tar.gz`, with a `.sha256` file beside it, on the [releases page](https://github.com/riipandi/fmc/releases). The targets are `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`.

```sh
shasum -a 256 -c fmc-<version>-<target>.tar.gz.sha256
tar -xzf fmc-<version>-<target>.tar.gz
mv fmc-<version>-<target>/fmc ~/.local/bin/
```

Use `sha256sum -c` on Linux if you have no `shasum`. The check prints `OK` when the archive is intact. The archive unpacks into a folder of the same name. It holds the `fmc` binary, the README, the changelog, the licenses, and `THIRD_PARTY_LICENSES.html`, the licenses of the code fmc includes. Move `fmc` into a folder on your `PATH`, then run `fmc --version` to check.

## Canaries

A canary is a pre-release, `vX.Y.Z-canary.N`, built from each change to `main` that touches shipped code. Install the newest with `--canary`. Canaries carry only the archives.

## Linux notes

- Opening a file in another app uses `xdg-open`, and the Open With list uses `gio mime`. Both come with a desktop; on a minimal system, install `xdg-utils` and `glib2` (or your distribution's `gio` package).
- `E` opens the file's folder, since the file manager has no standard way to select a file.
- The Trash is the freedesktop Trash, and a link can go there.

## Build from source

See [Development](development.md#first-build). You need Rust 1.100 or newer and Zig 0.17.1.

## Font and terminal

- A [Nerd Font](https://www.nerdfonts.com/) in your terminal draws the file icons. fmc uses its glyphs, so the icons need one.
- fmc asks the terminal for the Kitty keyboard protocol, which lets it receive keys such as `Ctrl+.`, `Ctrl+/`, and `Ctrl+,`. Terminal.app cannot send `Ctrl+.`, so use `.` there to show or hide dotfiles. Where a terminal cannot send `Ctrl+,`, `:settings` opens the Settings page.
