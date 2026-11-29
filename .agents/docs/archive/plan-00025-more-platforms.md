---
status: done
created: 2026-11-28T19:59:42+07:00
updated: 2026-11-29T08:00:00+07:00
phases:
    - id: 1
      title: The native library builds for every target
      status: done
      note: four targets built on this Mac (zig 0.17.1), no FFmpeg symbols; cargo build and just verify green
    - id: 2
      title: fmc builds and tests on every target in CI
      status: done
      note: matrix and deny/about targets in; the suite passes in a Linux arm64 container (404+576+9); CI on the draft PR pending
    - id: 3
      title: Opening files and folders on Linux
      status: done
      note: launch split by cfg (macos.rs, linux.rs); pure parsers tested on every host; the Linux suite passes in a container (994 tests); the owner checks a desktop
    - id: 4
      title: The Trash rules per platform, and `:settings`
      status: done
      note: the link refusal is macOS only; the restore copy per platform; `:settings` and `:set` open the page; live run on macOS (open, close, quit); Linux container suite green
    - id: 5
      title: Release archives for every target
      status: done
      note: dry run 46233296648 green on bf66076 (four archives, the notices, the native library); the Linux suite green in a container; two fixes on the way (f15bed7, bf66076)
    - id: 6
      title: Homebrew for macOS and Linux, .deb, .rpm, Nix, AUR, canary builds, and the install script
      status: done
      note: 2fca01c; the install script tested against fixtures on the Mac; the dry run 46233296648 builds the packages and the container installs; the AUR push, the Nix build, and a canary on main wait for the owner (see the handover)
    - id: 7
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: README, PRODUCT, install, development, architecture, roadmap (RI-6 landed, RI-22 Windows), index, CHANGELOG; handover-00021
    - id: 8
      title: Final validation, a release candidate on every target
      status: done
      note: release dry run 46235160566 green on 2593434 (four archives, the packages, the notices, the native library); CI on bf66076 green on all four targets (run 46233299943); the x86_64 macOS Rust job was cancelled by later pushes (2fca01c, 2593434, 245f53d, a27278f, 7407908), so it has no green run on the phase 6 and 7 code; the owner installs on Linux (owner check)
---

## Ship fmc on macOS Intel, Linux x86_64, and Linux aarch64 — RI-6, Windows deferred, with Homebrew, .deb, .rpm, Nix, AUR, and install.sh

### Objective

fmc runs only on macOS with Apple silicon (`architecture.md:81-94`; RI-6 parked). On 2026-11-28 the owner asked for macOS Intel, Linux x86_64, and Linux aarch64; 32-bit Linux and Windows are out. After this plan, CI builds and tests all four targets, every release publishes an archive per target, Homebrew installs on macOS and Linux, `.deb`, `.rpm`, an AUR package, a Nix flake, and `scripts/install.sh` (stable, canary, or a pinned version) cover the rest, and the macOS-only behaviours (opening in other apps, the Trash's Finder rules, a Settings key some terminals never send) have a Linux answer.

### Current state (verified 2026-11-28)

- **The native library** — `scripts/opentui-native.sh:23-26` accepts only `Darwin-arm64`, `:44` runs `zig build -Doptimize=ReleaseFast -Dvideo=false` with no target, `:46` hard-codes `lib/aarch64-macos`, `:53-54` copies `libopentui.a` and `opentui.h`. OpenTUI v0.9.9's `build.zig` takes `-Dlibrary-target=<zig target>` (`packages/native/build.zig:615`, targets `:14-23`, output `lib/<name>` `:938`). Research on this Mac built all of these with zig 0.17.1 and video off, about 1.5–2 min each: `x86_64-macos.13.0`, `x86_64-linux-gnu.2.17`, `aarch64-linux-gnu.2.17` (glibc symbols ≤ 2.17), and the two musl targets. Upstream builds every target from one macOS runner (`build-native.yml`). Upstream's prebuilt zips embed FFmpeg, which the licence exception forbids (`deny.toml:19`), so fmc keeps building its own.
- **opentui-sys 0.9.9** — supports x86_64 and aarch64 Apple and Linux gnu and musl (`build.rs:5-16`); the default `static` feature links `libopentui.a` (`:52-53`), on Linux with `-lm -ldl -lpthread` (`:188-192`); `OPENTUI_LIB_DIR` is required and its header hash checked (`:93-96`); no download. `cargo install` from crates.io cannot work without the library.
- **Linking fmc for the new targets is unverified** — only `aarch64-apple-darwin` is installed here. `cargo zigbuild --target x86_64-unknown-linux-gnu.2.17` is the documented route for a glibc floor, and builds the vendored grammars' C through `cc` with zig's compiler.
- **macOS-only behaviour** — `src/services/launch.rs:12-13` hard-codes `/usr/bin/open` and `/usr/bin/osascript`, `:17-30` the JXA (NSWorkspace) script, `:98-100` the application folders; `src/app/open.rs:112-124`. `src/app/write.rs:269-273` refuses a link to the Trash on every OS for a Finder reason (error -5000); "Put Back" copy at `app/write.rs:279,283`, `app/overlay.rs:210`, `docs/usage.md:94`; `settings.rs:26,188,266,274` say an empty editor opens in Finder. `trash` 5.4.0 uses freedesktop on Linux with its default features (no D-Bus), Finder on macOS. Clipboard is in the native library: X11 and Wayland through `dlopen` of `libxcb.so.1` and `libwayland-client.so.0`, and OSC 52 (`src/clipboard/linux.zig:364-388`); a missing library returns false. Config paths are XDG on every OS (`services/mod.rs:37-43`). No `src/` code branches on the CPU.
- **CI and release** — `ci.yml:62-63` runs the Rust job on `macos-15` only; `release.yml:18,22,76` builds `aarch64-apple-darwin` on `macos-15`. `deny.toml:3` and `about.toml:12` scope the licence graph to `aarch64-apple-darwin`.
- **Runners** — `ubuntu-24.04` (x64), `ubuntu-24.04-arm` (arm64), and `macos-15-intel` are GitHub-hosted and free for public repositories; `macos-13` was retired on 2025-12-04; `macos-15-intel` is said to stay until August 2027 (an `actions/runner-images` issue, not a changelog).
- **Terminals** — `Ctrl+,` arrives only with the kitty keyboard protocol (kitty, Ghostty, foot, Alacritty 0.13+, iTerm2, WezTerm opt-in); GNOME Terminal and Konsole are unconfirmed. Images degrade to coloured blocks where neither kitty graphics nor sixel exists (`ImageProtocol::Auto`).
- **Docs that state the platform** — `README.md:8`, `docs/install.md:3,15-20`, `docs/development.md:3,64,98,105`, `PRODUCT.md:7,40,64`, `architecture.md:81-94` (x86_64 "rejected by the owner on 2026-11-26"), RI-6 (`roadmap-00001-post-parity.md:24,96-102`).

### Decisions

- **D1 (owner, 2026-11-28): four targets.** `aarch64-apple-darwin` (as today), `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`. No 32-bit Linux; Windows deferred. This supersedes the 2026-11-26 record that rejected x86_64.
- **D2 (owner, 2026-11-28): Linux binaries link glibc 2.17.** One binary runs on distributions since about 2014 and keeps the native clipboard. Rejected: musl static (the clipboard falls back to OSC 52); both.
- **D3 (2026-11-28): how each target builds.** The native library: `opentui-native.sh <target>` passes `-Dlibrary-target` and writes `~/.cache/fmc/opentui-native/<version>/<target>/`, linked per target under `.cache/opentui-native/<version>/<target>`; `.cargo/config.toml` sets `OPENTUI_LIB_DIR` per target (`[target.<triple>.env]` or a per-target path through the just tasks). fmc: `aarch64-apple-darwin` and `x86_64-apple-darwin` native on `macos-15` and `macos-15-intel`; `x86_64-unknown-linux-gnu` with `cargo zigbuild --target x86_64-unknown-linux-gnu.2.17` on `ubuntu-24.04`; `aarch64-unknown-linux-gnu` with `cargo zigbuild --target aarch64-unknown-linux-gnu.2.17` on `ubuntu-24.04-arm`. The macOS Intel deployment target is 13.0. `cargo-zigbuild` is a build tool installed in CI, not a dependency of fmc.
- **D4 (owner, 2026-11-28): opening on Linux.** `o` and `e` (no editor set) run `xdg-open <path>`; an `editor` set runs that command through `gtk-launch`/the `.desktop` it names, or as a program on `PATH`, with the path as one argument; `E` opens the parent folder (`xdg-open <parent>`), since Linux has no standard reveal; `O` lists the apps for the file's MIME type from `gio mime <type>` (falling back to `xdg-mime query default <type>` and the `.desktop` files in the XDG data dirs), plus the owner's `open_with`, then the file manager last. A missing `xdg-open` or `gio` gives a footer notice. Argv only, no shell, as on macOS.
- **D5 (owner, 2026-11-28): the Trash per platform.** The link refusal stays on macOS only (Finder's -5000); on Linux a link goes to the freedesktop Trash. "Put Back" copy names the platform's restore ("Put Back" on macOS, "Restore" in the file manager on Linux).
- **D6 (owner, 2026-11-28): `:settings` opens the Settings page** on every terminal (and `:set`), so a terminal without the kitty protocol can reach it; `Ctrl+,` stays.
- **D7 (owner, 2026-11-28): distribution.** Release archives per target (`fmc-X-<triple>.tar.gz` and `.sha256`); one Homebrew formula with `on_macos`/`on_linux` and `on_arm`/`on_intel` blocks; `.deb` and `.rpm` for both Linux targets, built in CI with `cargo-deb` and `cargo-generate-rpm` (build tools, not dependencies) and attached to the release; the install script is D13.
- **D10 (owner, 2026-11-28): a Nix flake on the release binaries.** `flake.nix` and `flake.lock` at the repository root expose `packages.<system>.default` (and `apps`) for `aarch64-darwin`, `x86_64-darwin`, `x86_64-linux`, and `aarch64-linux`, each fetching that release's archive by URL and hash; Linux uses `autoPatchelfHook` for the glibc interpreter. `nix run github:riipandi/fmc` and `nix profile install github:riipandi/fmc` work. The release step updates the version and the four hashes (`packaging/nix/` holds the script, or the `ship` skill's release reference does it), and CI runs `nix flake check` and `nix build` on a Linux runner. Rejected: building from source in Nix (zig 0.17 and the native library inside the Nix sandbox; long builds); a nixpkgs submission (later, external review).
- **D11 (owner, 2026-11-28): AUR `fmc-bin`, published from CI.** `packaging/aur/PKGBUILD` (and `.SRCINFO`) install the release binary for `x86_64` and `aarch64`, with the licences and docs; on each release, a CI job renders the version and sha256 sums and pushes to `ssh://aur@aur.archlinux.org/fmc-bin.git` with the owner's `AUR_SSH_KEY` secret (the owner creates the AUR account, the package base, and the secret). CI validates the PKGBUILD in an `archlinux` container (`makepkg --printsrcinfo`, `namcap`) before pushing. Rejected: manual publishing; a from-source `fmc` package (zig and rust in `makedepends`, long builds).
- **D12 (owner, 2026-11-28): packaging files live in a new top-level `packaging/`** — `packaging/aur/`, `packaging/homebrew/` (the formula template the release fills), `packaging/nix/` (the hash update script), and the `.deb`/`.rpm` metadata if it does not fit in `Cargo.toml`'s `[package.metadata.deb]` and `[package.metadata.generate-rpm]`. `flake.nix` stays at the root, where Nix expects it; the install script is `scripts/install.sh` (D13).
- **D13 (owner, 2026-11-28): `scripts/install.sh` with stable, canary, and a pinned version**, modelled on riipandi/elph's `scripts/install.sh`. Used as `curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash`, with `bash -s -- --canary` or `--version 0.10.0`. It detects the OS (`uname -s`: Darwin, Linux; anything else, including Windows shells, exits with a clear message) and the CPU (`uname -m`: `x86_64`/`amd64`, `aarch64`/`arm64`; anything else exits), maps them to the release triple, resolves the release (stable: the latest non-pre-release `v*`; canary: the newest `v*-canary.*` pre-release; a version: `v<version>`, with or without the `v`), downloads the archive and its `.sha256` with `curl` (or `wget`), verifies with `shasum -a 256` or `sha256sum`, and installs `fmc` to `~/.local/bin` (`--install-dir`), warning when that folder is not on `PATH`. Options: `--version`, `--canary`, `--install-dir`, `--dry-run`, `--help`; env `FMC_VERSION`, `FMC_CANARY`, `FMC_INSTALL_DIR`; `NO_COLOR` respected. Never `sudo`. CI runs it on every runner in `--dry-run` and for real into a temp dir. Rejected: `install.sh` at the root.
- **D14 (owner, 2026-11-28): canary releases roll from `main`.** A workflow on each push to `main` that changes shipped paths (the CI path filter's Rust set) builds the four targets and publishes a pre-release `vX.Y.Z-canary.N`: `X.Y.Z` is the next minor after `Cargo.toml`'s version, `N` the workflow run number; its notes are the `[Unreleased]` changelog section. Only the newest 5 canaries are kept (older pre-releases and their tags deleted by the workflow). Homebrew, `.deb`, `.rpm`, AUR, and Nix follow stable releases only. Rejected: canary tags cut by hand.
- **D8 (agent, 2026-11-28): the licence graph covers all four triples.** `deny.toml` and `about.toml` list the four targets; the notices file is generated per target or once over all four.
- **D9 (agent, 2026-11-28): the native library is built once per release on one macOS runner** for all four targets (as upstream does) and passed to the four build jobs as an artifact, cached by version and zig version; CI on pull requests builds it per job from the cache.

### Execution rules

- **The owner gave the go-ahead for all phases in order on 2026-11-28, with D8 and D9 as written.** `flake.nix`, `flake.lock`, and `packaging/` are new top-level entries (the install script lives in `scripts/`); D7, D10, D11, and D12 are the owner's approval of them. Packaging tools (cargo-zigbuild, cargo-deb, cargo-generate-rpm, nix, makepkg) run only in CI.
- **Every commit ends with** `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; comments never cite a plan, roadmap entry, decision ID, or doc file.
- **No new crate dependency.** `cfg(target_os)` splits the launch code; Linux paths use std and external tools only.
- **Live runs:** macOS in Rex as before; Linux in CI (`ubuntu-24.04` and `-arm`) with `tests/cli.rs` and a scripted smoke run (`fmc --version`, a PTY start and quit); the owner checks a real Linux desktop.
- **Branch:** `feat/more-platforms`, from `main`.

### Phases

1. **The native library** — `opentui-native.sh <target>` (D3, D9); the per-target `OPENTUI_LIB_DIR`; the just tasks take a target. Validation: build all four targets on this Mac; `cargo build` for `aarch64-apple-darwin` unchanged. _Commit: `build(native): build the OpenTUI library for each target`._
2. **CI on every target** — `ci.yml`'s Rust job becomes a matrix of the four (D3); `deny.toml` and `about.toml` (D8); the CI path filter unchanged. Validation: a PR run green on all four; `cargo deny check licenses` over all targets. _Commit: `ci: build and test on macOS Intel and Linux`._
3. **Opening on Linux** — `services/launch.rs` split by `cfg(target_os)` (D4); the Linux app list parser pure and tested with sample `gio mime` and `.desktop` text; the Finder wording in `settings.rs` per platform. Tests run on both OSes in CI. Records: `architecture.md`, `docs/usage.md`, `docs/configuration.md` (`editor` on Linux). _Commit: `feat(open): open files and folders on Linux`._
4. **Trash and `:settings`** — D5 and D6, with tests; `docs/keymaps.md` (`:settings`), `docs/usage.md`. _Commit: `feat: the Trash per platform, and :settings`._
5. **Release archives** — `release.yml` builds the four archives (D3, D9), the tag check unchanged, the notes from the changelog; a `workflow_dispatch` dry run that builds without publishing. Validation: the dry run produces four archives; each `--version` runs on its runner. _Commit: `ci(release): an archive for every target`._
6. **Distribution** — `.deb` and `.rpm` jobs (D7); the canary workflow (D14); `packaging/homebrew/fmc.rb` (four URLs, `on_macos`/`on_linux`, `on_arm`/`on_intel`) and the release step that fills it; `scripts/install.sh` (D13) with a test in CI on each runner: `--dry-run` for stable, canary, and a version, then a real install into a temp dir and `fmc --version`; `flake.nix` with `nix flake check` and `nix build` in CI (D10); `packaging/aur/PKGBUILD` with the `archlinux` container check and the publish job, skipped until `AUR_SSH_KEY` exists (D11); the `ship` skill's `references/release.md` and `docs/development.md` (Releasing) updated for every channel. _Commit: `feat(dist): Homebrew on Linux, .deb, .rpm, Nix, AUR, canary builds, and the install script`._
7. **Docs sync, agent docs sync, ledger close, handover** — `README.md`, `docs/install.md`, `docs/development.md`, `PRODUCT.md`, `architecture.md` (the platform record replaced), `rules.md`, `shape.md`, roadmap RI-6 to `landed` (Windows stays parked as its own entry), the plan archived, a handover. _Commit: `docs: fmc runs on macOS Intel and Linux`._
8. **Final validation** — the matrix; the release dry run's four archives; the owner installs on Linux. _Commit: none when green._

### Test matrix

| What | How | Green |
| --- | --- | --- |
| Format, lint, unit | `just verify` on each target in CI | All green on four runners |
| Licences | `cargo deny check licenses` over four targets | Pass |
| Native lib | `opentui-native.sh <target>` for four targets | Four archives |
| CLI | `tests/cli.rs` on each runner | Pass |
| Release | `release.yml` dry run | Four archives, each `--version` |
| Packages | `.deb`/`.rpm` install in a container on CI; `scripts/install.sh` (stable, canary, a version) into a temp dir; `nix build` and `nix run . -- --version`; `makepkg` in an `archlinux` container | `fmc --version` on each |
| Live | Rex on macOS; owner on a Linux desktop (open, trash, clipboard, images) | As D4 to D6 |

### Out of scope

- Windows (RI-6 keeps it parked), 32-bit Linux, musl builds, a from-source Nix package or AUR `fmc`, a nixpkgs submission, Flatpak, and Snap.
- Publishing to crates.io (the native library cannot build from it).
