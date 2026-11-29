# Install

fmc runs on macOS (Apple silicon and Intel) and on Linux (x86_64 and aarch64). Windows is not supported yet.

The install script works on any supported system. The other methods suit a package manager you already use.

## Install script

```sh
curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
```

The script installs the newest stable release into `~/.local/bin`. It checks the archive's SHA-256 sum, runs the binary once, and warns if that folder is not on your `PATH`. It never uses `sudo`.

- `--version 0.11.0` installs a version you choose.
- `--canary` installs the newest canary (see [Canaries](#canaries)).
- `--install-dir <dir>` installs into another folder.
- `--dry-run` prints what the script would do and downloads nothing.

The environment variables `FMC_VERSION`, `FMC_CANARY`, and `FMC_INSTALL_DIR` do the same as the options. `NO_COLOR` turns the colours off.

## Homebrew

```sh
brew install riipandi/tap/fmc
```

The formula comes from the `riipandi/homebrew-tap` tap. `brew upgrade fmc` installs a newer release.

## Nix

```sh
nix run github:riipandi/fmc
nix profile install github:riipandi/fmc
```

The flake builds fmc from the release archive for your system and checks its hash. It follows the release named in `flake.nix`.

## Arch Linux (AUR)

The AUR package `fmc-bin` is not published yet, because AUR account registration is closed for now. Until it opens, Arch users can use the [install script](#install-script) or the [release archive](#release-archive).

## Debian, Ubuntu, and Fedora packages

Each Linux release has a `.deb` and a `.rpm` for `x86_64` and `aarch64`. Download one from the [releases page](https://github.com/riipandi/fmc/releases), then install it:

```sh
sudo apt install ./fmc-<version>-x86_64-unknown-linux-gnu.deb
sudo dnf install ./fmc-<version>-x86_64-unknown-linux-gnu.rpm
```

## Release archive

Each release has an archive per target, `fmc-<version>-<target>.tar.gz`, with a `.sha256` file beside it. The targets are `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`. Download both files from the [releases page](https://github.com/riipandi/fmc/releases), then run:

```sh
shasum -a 256 -c fmc-<version>-<target>.tar.gz.sha256
tar -xzf fmc-<version>-<target>.tar.gz
mv fmc-<version>-<target>/fmc ~/.local/bin/
```

Use `sha256sum -c` on Linux if you have no `shasum`. The check prints `OK` when the archive is intact. Move `fmc` into a folder on your `PATH`, then run `fmc --version` to check.

The archive unpacks into a folder of the same name. It holds the `fmc` binary, the README, the changelog, the two licence files, and `THIRD_PARTY_LICENSES.html`, which lists the licences of the code fmc includes.

## Canaries

A canary is a pre-release, `vX.Y.Z-canary.N`, built from each change to `main` that touches shipped code. Canaries carry only the archives. They have no packages, Homebrew formula, AUR package, or Nix flake.

## Update

`fmc update` shows the running version, how fmc was installed, and the newest stable and canary releases. `fmc update stable` and `fmc update canary` install one of them. What each does depends on how fmc was installed:

| Installed by | `fmc update stable` | `fmc update canary` |
| --- | --- | --- |
| The install script, or an archive you unpacked | Downloads the archive and its checksum, checks both, and replaces the `fmc` file it runs from. Nothing changes if a check fails. | The same, for the newest canary. |
| Homebrew | Runs `brew upgrade riipandi/tap/fmc` and shows its output. | Prints the install-script command with `--canary`, because the tap has no canary formula. |
| Nix, `.deb`, `.rpm`, or the AUR | Prints the command for that tool. fmc does not change the install. | The same command. |
| A source build | Prints the commands that rebuild it. | The same commands. |

A file that is not writable is not replaced: fmc prints the reason and the install-script command to run instead. fmc never uses `sudo`. `--force` allows an install older than the one running, such as a stable release after a canary.

GitHub allows 60 requests an hour from one address. A `GITHUB_TOKEN` in the environment raises that limit; fmc sends it to GitHub's API only.

## Linux notes

- Opening a file in another app uses `xdg-open`, and the Open With list uses `gio mime`. Both come with a desktop. On a minimal system, install `xdg-utils` and `glib2`, or your distribution's `gio` package.
- The Trash is the freedesktop Trash, and it accepts links.
- `E` opens the row's folder, because the file manager has no standard way to select a file.

## Build from source

See [Development](development.md#first-build). You need Rust 1.100 or newer and Zig 0.17.1.

## Font and terminal

- Use a [Nerd Font](https://www.nerdfonts.com/) in your terminal. fmc draws its file icons with that font's glyphs.
- fmc asks the terminal for the Kitty keyboard protocol, which lets it receive keys such as `Ctrl+.`, `Ctrl+/`, and `Ctrl+,`. Terminal.app cannot send `Ctrl+.`, so use `.` there to show or hide dotfiles. In a terminal that cannot send `Ctrl+,`, `:settings` opens the Settings page.

## Uninstall

Remove fmc with the channel you installed it from. To remove your settings too, see [Remove your settings and data](#remove-your-settings-and-data).

### Homebrew

```sh
brew uninstall fmc
```

To remove the tap as well, run `brew untap riipandi/tap`.

### Install script

The script copies `fmc` into `~/.local/bin`, or into the folder you gave with `--install-dir` or `FMC_INSTALL_DIR`. Delete that copy:

```sh
rm ~/.local/bin/fmc
```

### Nix

```sh
nix profile remove fmc
```

### Debian and Ubuntu

```sh
sudo apt remove fmc
```

### Fedora

```sh
sudo dnf remove fmc
```

### Release archive

Delete the `fmc` binary you copied out of the archive. If you followed the steps above, that is `~/.local/bin/fmc`. Delete the unpacked folder too, if you kept it.

## Remove your settings and data

fmc keeps its files in one folder: `$XDG_CONFIG_HOME/fmc/` when `XDG_CONFIG_HOME` is set to an absolute path, and `~/.config/fmc/` otherwise. It holds:

- `settings.json`, your settings.
- `keymap.json`, your key bindings.
- `themes/`, your themes.
- `meta/`, the schema for `settings.json` and the state fmc keeps between runs.

Remove the folder with:

```sh
rm -r ~/.config/fmc
```

Use `$XDG_CONFIG_HOME/fmc` instead if you set that variable. Your own files are not in this folder, so removing it leaves them alone.
