# Development

fmc builds on macOS (Apple silicon and Intel) and on Linux (x86_64 and aarch64). Windows is not supported yet.

## Prerequisites

- Rust 1.100 or newer. `rustup` installs the pinned toolchain from `rust-toolchain.toml` the first time you run `cargo`.
- Zig 0.17.1, exactly. fmc uses Zig once per OpenTUI version to build the native library, and the build stops on any other version. `brew install zig` may not install that version, so check with `zig version`.
- [kache](https://github.com/kunobi-ninja/kache) (`cargo install kache --locked`), the compiler cache that the just tasks use. Optional with `KACHE=false`.
- Git.
- [just](https://just.systems) (`brew install just`) for the task shortcuts. Optional: every task is a plain command you can run yourself.
- A terminal with a Nerd Font, for the file icons.

## First build

Build the OpenTUI native library, then build fmc:

```sh
scripts/opentui-native.sh
cargo build
```

With just, `just build` does both. Run `just` alone to list every task.

To put fmc on your `PATH`, run `just install`. It builds a release binary and copies it to `~/.local/bin/fmc`. `just install debug` installs a debug build as `fmc-debug`. Set `INSTALL_DIR` to use another folder.

The native library builds without video support, so the fmc binary contains no FFmpeg code. The first build takes a few minutes. The result is kept in `~/.cache/fmc/opentui-native/<version>/<target>`, so later builds and other checkouts finish at once. To build another target, pass it to the script: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, or `aarch64-unknown-linux-gnu`. With no argument, the script builds the host's target.

## Build cache

The just tasks run cargo through kache. It keeps compiled crates and reuses them across builds, checkouts, and `cargo clean`. If kache is missing, the task stops and says how to install it.

To run plain cargo, set `KACHE` to `false`, `0`, or `no`:

```sh
KACHE=false just verify
```

`kache stats` shows the hit rate and the time saved. Plain `cargo` commands follow your own Cargo setup. `kache init` makes them use kache too.

## Checks

Run `just verify` before you send a change. It runs the checks below, and it checks the Markdown format with `rumdl` when that tool is installed:

```sh
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check licenses
```

Run `cargo build` too before a commit that changes code.

`cargo deny` and `cargo about` are separate tools:

```sh
cargo install cargo-deny
cargo install cargo-about --locked --features cli
```

CI runs on every push to `main`, on every pull request, and on demand. It first checks which files changed, then runs only the checks they need:

- A change to the Rust code, the build files, the vendored grammars under `vendor/`, the just tasks, `DESIGN.md`, or `docs/keymaps.md` runs `just verify` on the runner of each of the four targets. Kache's store is kept in the GitHub Actions cache. The tests read `DESIGN.md` and `docs/keymaps.md`.
- A change to any Markdown file checks its format with rumdl, on Linux.
- A change to anything else, such as `.claude/` or the release workflow, runs no check.

The `ci` job reports one result for the whole run. A manual run, or a push with no earlier commit to compare against, runs every check.

When a pull request closes, `cleanup.yml` deletes the caches its runs saved. To list them for a pull request by hand, run that workflow with the pull request number; it only lists them unless `dry-run` is turned off.

## Demo repository

The demo repository is a small git repository with every kind of file and change that fmc shows. It has Markdown, code in several languages, an image, a binary file, and staged, unstaged, untracked, deleted, and renamed files. It also has ignored folders, a very large log, a very wide line, text that is not UTF-8, and symbolic links, one of them a loop. Build it with:

```sh
scripts/demo-repo.sh /tmp/fmc-demo
```

Run it again at any time to get the same repository back. The script only replaces a folder that it made itself, or an empty one.

## Parity reference

fmc was originally ported from Scouter. To compare the two, run Scouter on the same OpenTUI version as fmc (0.9.9). You need [Bun](https://bun.sh).

```sh
git clone https://github.com/indrazm/scouter /tmp/scouter
cd /tmp/scouter
git checkout 434d000f0f934fb04fced8b1bc1d0e673c6ed4fe
bun install
bun add @opentui/core@0.9.9 --exact
cd /tmp/fmc-demo
bun --config=/dev/null --no-env-file /tmp/scouter/src/index.ts .
```

Open fmc on the same folder in a terminal of the same size, press the same keys, and compare the two screens. [Differences from Scouter](parity.md) lists the differences that are expected.

## Releasing

A release is a version number, a changelog section, and a tag. The tag starts the `release` workflow, which builds every archive and package and publishes the GitHub Release. Each target builds on its own runner: macOS on Apple silicon and Intel, and Linux on x86_64 and aarch64. The Linux binaries link glibc 2.17, so they run on distributions from about 2014 on. A manual run of the workflow (`gh workflow run release.yml --ref <branch>`) builds the same files and uploads them as artifacts, without publishing.

1. Set the new version in `version` under `[package]` in `Cargo.toml`, for example `0.1.1`. Run `cargo build` so that `Cargo.lock` takes the same version.
2. In `CHANGELOG.md`, move the entries under `## [Unreleased]` into a new section, `## [0.1.1] - YYYY-MM-DD`. Keep an empty `## [Unreleased]` above it, and update the compare and tag links at the bottom. The workflow uses that section as the release notes, so it must read well on its own.
3. Run `just verify`, then commit `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md`.
4. Merge the change into `main`.
5. On `main`, create the tag and push it: `git tag v0.1.1` and `git push origin v0.1.1`.
6. The `release` workflow stops unless the tag matches the version in `Cargo.toml` and the changelog has a `## [0.1.1]` section. When the checks pass, it publishes the GitHub Release with these assets: `fmc-0.1.1-<target>.tar.gz` and its `.sha256` for each of the four targets, the `.deb` and `.rpm` for both Linux targets, and `fmc.rb`, the Homebrew formula with the four sums.
7. Update the Nix flake: run `packaging/nix/update.sh 0.1.1`. It writes the version and the four hashes into `flake.nix`. Commit that in a follow-up change to `main`. The `nix` job then builds the package from the new archives. The committed `flake.lock` pins the nixpkgs input; refresh it with `nix flake update` and commit the result.
8. Update the Homebrew tap, `riipandi/homebrew-tap`, file `Formula/fmc.rb`: copy the release's `fmc.rb` over it. The release workflow does not push to the tap, so this step is manual. Pushing from the workflow would need a `HOMEBREW_TAP_TOKEN` secret.
9. Install from the tap on a clean Mac, or from the archive, and run `fmc --version`.

Other channels need no manual step on the release:

- The `release` workflow pushes the AUR package `fmc-bin` when the `AUR_SSH_KEY` secret is set. Without it, the workflow says so and pushes nothing.
- `scripts/install.sh` installs the newest stable release. `--version` pins one, and `--canary` takes the newest canary. It needs no release step of its own.
- The `canary` workflow builds a pre-release, `vX.Y.Z-canary.N`, on each push to `main` that changes shipped code. Its version is the next minor after the version in `Cargo.toml`. The newest five canaries are kept. Canaries carry only the archives: no packages, formula, AUR package, or Nix flake.
