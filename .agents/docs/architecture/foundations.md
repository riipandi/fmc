# Architecture: Foundations

updated: 2026-12-25T07:05:43+07:00

Engine, platforms, build, licences, packaging, and the reference. The record format and the list of every record: `../architecture.md`.

## The UI engine is the official OpenTUI Rust binding, `opentui` and `opentui-sys` pinned at =0.9.19 with the `tree-sitter` feature

Context: Scouter draws everything with `@opentui/core` renderables: `MarkdownRenderable`, `CodeRenderable` with tree-sitter, `DiffRenderable`, `ImageRenderable`, `ScrollBoxRenderable`, flex layout (`research/scouter-inventory.md` §0, §16). `opentui_rust` 0.2.3 is a low-level renderer with no event loop, layout, scroll, Markdown, tree-sitter, or diff view (`research/rendering-research.md`).

Decision: depend on the upstream binding (`packages/rust` of the OpenTUI repository), which drives the same native engine as Scouter and ships the same widgets. It is the shortest path to parity.

Consequences:

- (positive) Markdown, Code, Diff, ScrollBox, and Image come from the same engine Scouter uses, so rendering differences shrink to the 0.9.0 → 0.9.9 skew.
- (negative) A native static library per platform, FFI surface (about 600 `unsafe` mentions, callbacks wrapped in `catch_unwind`), a crate with 4 releases in 3 days and one reverse dependency: pin exactly and budget each upgrade (`research/opentui-binding-risk.md` §5).
- (negative) MSRV rises to the binding's floor (1.88) and the `tree-sitter` crate's (1.90).

Alternatives considered:

- `opentui_rust` 0.2.3 — rejected: the event loop, layout, scroll, Markdown renderer, tree-sitter highlighting, and diff view would all be rebuilt by hand, and their output would still differ from Scouter's.
- Eternal130/opentui-rust — rejected: git-only, pinned to OpenTUI 0.5.14, far behind Scouter's 0.9.0.

## The native library is built from source without video, one path for dev and release

Context: the release `libopentui.a` of v0.9.9 embeds FFmpeg 9.0.2 (LGPL-2.1). Statically linked into a distributed binary, it brings notice and relinking obligations. Scouter never plays video. `zig build -Dvideo=false` swaps FFmpeg for `src/video-shim.c` (upstream `packages/native/build.zig:391`, `:619`); the probe found 0 FFmpeg symbols and a 12.3 MB binary versus 14.6 MB (`research/opentui-binding-risk.md` §3).

Decision: a script builds the native library with zig 0.17.1 and `-Dvideo=false`, once per OpenTUI version, into `~/.cache/fmc/opentui-native/<version>/`; `OPENTUI_LIB_DIR` points there through `.cargo/config.toml`. Dev and release use the same library.

Consequences:

- (positive) No LGPL code in the binary; the dev binary and the release binary are identical.
- (negative) zig 0.17.1 is a required tool; the first build of a version takes about 4 minutes.
- (negative) The crate metadata still says `MIT AND LGPL-2.1-or-later`, so `cargo-deny` carries a documented exception for `opentui` and `opentui-sys`.

Alternatives considered:

- The release zip with LGPL notices — rejected: relinking obligations for a static single-file binary, for a feature fmc does not use.
- Release zip for dev, own build for release — rejected: two paths to keep working and a dev binary that differs from the shipped one, to save 4 minutes once per version.

## fmc is licensed `MIT OR Apache-2.0`

Context: the owner wanted the safest license that keeps the build simple. Phase-1 dependencies are MIT, Apache-2.0, or Unicode-3.0 (`icu_collator`); the video-off native library leaves no LGPL code.

Decision: dual license `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in `Cargo.toml`). `cargo-deny` enforces an allowlist (`rules.md`, "Licenses"); `cargo-about` generates the third-party notices shipped with a release.

Consequences:

- (positive) The Rust ecosystem default: an explicit patent grant through Apache-2.0, GPLv2 compatibility through MIT.
- (negative) Two license files and two tools (`cargo-deny`, `cargo-about`, installed with `cargo install`, not crate dependencies).

Alternatives considered:

- MIT only — rejected: no explicit patent grant, for no saving.

## Platforms: macOS and Linux, on four targets

Context: the first platform was macOS on Apple silicon only, since the probe built and ran one target and upstream compile-checks the rest (`research/opentui-binding-risk.md` §5). On 2026-11-28 the owner asked for macOS Intel, Linux x86_64, and Linux aarch64; 32-bit Linux and Windows are out. This record supersedes the 2026-11-26 one, which rejected x86_64.

Decision (owner, 2026-11-28, plan-00025 D1 to D3): four targets, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`. Each target's native library is built with its zig target (`aarch64-macos.13.0`, `x86_64-macos.13.0`, `x86_64-linux-gnu.2.17`, `aarch64-linux-gnu.2.17`), and Linux binaries link glibc 2.17, so they run on distributions from about 2014 and keep the native clipboard. Windows is deferred (RI-22).

Consequences:

- (positive) One binary per target runs on every supported platform, and CI builds and tests each one on its own runner (`ci.yml`).
- (positive) The Linux archive keeps the native clipboard (X11, Wayland, OSC 52) without a musl fallback.
- (negative) The native library is built for four targets, once per release and once per cache key; the first CI run of a target takes a few minutes more.
- (negative) The macOS Intel and Linux paths are verified in CI and a container, not on a desktop until the owner checks them (`docs/install.md`).

Alternatives considered:

- A musl static Linux binary — rejected (plan-00025 D2): the clipboard falls back to OSC 52 only.
- Building the native library from source in each release job — rejected (plan-00025 D9): one build, passed as an artifact.

## fmc is a single crate split into a pure core, I/O services, and the UI, with Scouter's areas inside

Context: Scouter's `src/` splits into `app`, `core`, `diff`, `explorer`, `find`, `reader`, `ui` (`research/scouter-inventory.md`), and mixes I/O into its UI modules. The modal editor in `research/editor-study.md` keeps a core with no I/O and no window code, workers that send events back, and an app layer that carries out actions; that split makes the logic testable without a terminal. The owner chose this shape on 2026-11-26.

Decision: one crate with this layout:

- `src/lib.rs` is the pure core, with no I/O and no `opentui`: `keys/` (the key table and the pending-key parser), `explorer/` (tree model, ICU sort), `reader/` (motions, jump history, in-file search), `find/` (finder matching and order), `diff/` (patch parsing, change list, marks), `theme/` (palettes, brightness, tint, the theme catalog in `catalog.rs`).
- `src/services/{git,fs,poll}.rs` are I/O workers. They run off the UI thread and send `Event`s back. No file I/O or process spawn happens on the UI thread.
- `src/app/` holds the `opentui` loop and dispatch: a keymap returns `Action`s, and the app carries them out.
- `src/ui/` holds the views, one per screen or component.
- `src/main.rs` starts the app; `src/args.rs` holds the `clap` definition.

The binding rules (core purity, file size, test placement) live in `rust.md`, "Layout rules".

Consequences:

- (positive) Every behavior Scouter defines in logic (sort, match, motion, patch split, key parse) is a unit test with no terminal and no git.
- (positive) Each core module still maps to one Scouter directory to diff against.
- (negative) An event and action layer between workers, core, and UI that Scouter does not have; a port of a Scouter function may split across core and service.

Alternatives considered:

- Modules that mirror Scouter's `src/` one to one — rejected by the owner: it keeps Scouter's mix of I/O and UI, which is harder to test.
- A Cargo workspace from the start — rejected: crate boundaries before any code exists, and overhead without a second consumer.

## Formatting and toolchain are pinned in the repository

Context: the owner wants a fixed toolchain and a wider line. The current stable on the dev machine is 1.100.0 (2026-11-09); the MSRV floor from the dependencies is 1.90.

Decision: `rustfmt.toml` with `max_width = 120` and `use_small_heuristics = "Max"`; `rust-toolchain.toml` pins the current stable channel version with `clippy` and `rustfmt`. Both land in `plan-00001` phase 1.

Consequences:

- (positive) Every machine and CI formats and lints the same way.
- (negative) A toolchain bump is a commit.

Alternatives considered:

- rustfmt defaults and whatever rustup provides — rejected by the owner.

## The command line is parsed with `clap`, reproducing Scouter's surface

Context: Scouter takes `-h/--help`, `-v/--version`, and one optional path, with exact error strings and exit codes (`research/scouter-inventory.md` §1).

Decision: `clap` 4 with `derive` and no default features (`rules.md`, "Dependencies"). Help text, version string, and errors are configured to match Scouter's output.

Consequences:

- (positive) Declarative flags; a later file-manager CLI grows on the same parser.
- (negative) clap's own help and error formats must be overridden to match Scouter's text; a test pins them.

Alternatives considered:

- Hand-written `std::env::args` parsing — rejected by the owner.

## The parity reference is Scouter run locally with `@opentui/core` bumped to 0.9.9

Context: Scouter pins `@opentui/core` 0.9.0; fmc's engine is 0.9.9. `Code` and `Diff` are unchanged between them; `Markdown` (+44/−18) and `TextTable` (+120/−2) changed (`research/opentui-binding-risk.md` §4).

Decision: parity is measured against Scouter at commit `434d000` with its `@opentui/core` dependency bumped to 0.9.9 in a scratch checkout outside the repository. Scouter's behavior is the reference; the engine is the same on both sides.

Consequences:

- (positive) An engine difference never masquerades as a port defect.
- (negative) The reference is a modified Scouter; a behavior that only appears under 0.9.0 is not tracked.

Alternatives considered:

- Unmodified Scouter on 0.9.0 — rejected: Markdown table differences would be unavoidable and recorded as permanent deviations.

## Approved deviation: the product name is fmc wherever Scouter says scouter

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter names itself on screen: the welcome wordmark (block letters `SCOUTER` and its version), `--help`, `-v`, and error messages (`scouter:src/ui/welcome.ts`, `scouter:src/index.ts`).

Decision: fmc shows its own name and version in the same places: the wordmark spells `FMC` in Scouter's block-letter style and colours, `-v` prints `fmc <version>`, and help and error text say `fmc`. Layout, colours, and wording around the name stay Scouter's. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The binary never claims to be another product.
- (negative) Text captures differ from Scouter's on the name and version; a parity diff masks those spans.

Alternatives considered:

- Show `SCOUTER` until parity closes — rejected by the owner: it ships a wrong name for the whole milestone.
- A new fmc wordmark — rejected: a larger visual deviation with no design yet.

## The Nix package lists libxcb and wayland as runtime dependencies for the clipboard

Context: OpenTUI's Linux clipboard dlopens `libxcb.so.1` and `libwayland-client.so.0` on the first copy, when `DISPLAY` or `WAYLAND_DISPLAY` is set (`packages/native/src/clipboard/linux.zig:352`, `:387`, from `clipboard/host.zig:1542`). fmc's yank reaches it: `scroll.rs:88` calls `App::copy_to_clipboard`, which creates the service on first use (`opentui-0.9.9/src/app/clipboard.rs:40`, `:61`). A failed load falls back to OSC 52 with no message. The same binary dlopens `libasound.so.2` and `libpulse.so.0` (miniaudio, `src/vendor/miniaudio/miniaudio.h:28548`, `:31075`), but only when an audio engine starts (`src/audio.zig:1005`). fmc creates none (`opentui-0.9.9/src/audio/mod.rs:80` is `Audio::new` alone), so no path reaches them.

Decision (owner, 2026-11-29): `flake.nix` sets `runtimeDependencies` to `pkgs.libxcb` and `pkgs.wayland` on Linux. autoPatchelf adds their `lib` directories to the executable's RUNPATH (`pkgs/by-name/au/auto-patchelf/source/auto-patchelf.py`, `runtime_deps` for a dynamic executable), and dlopen searches that. The `nix` CI job reads the RUNPATH with `readelf` and fails when either is missing. `libasound` and `libpulse` are not added: nothing loads them. Add them with the feature that starts an audio engine.

Alternatives considered:

- A wrapper that sets `LD_LIBRARY_PATH`: rejected, since it changes the environment of every process the app starts.
- `DT_NEEDED` on both libraries: rejected, since a missing library would stop the start, not only the copy.
- (positive) A copy works on a Nix Linux desktop with no change to the environment.
- (negative) The closure gains two libraries. A missing entry is silent until a copy, so only the CI check catches it.

## Decision: fmc is its own reference; the origin project is credited, not matched

Context: fmc began as a port of Scouter v0.3.4 (commit `434d000f`). The rules asked for cell-for-cell parity, so each difference was an approved deviation with its record and a line in `docs/parity.md`, and each commit that ported a behaviour carried a `Scouter-Base` trailer. By 2026-11-29 fmc had grown past that baseline (the folder operations, the Markdown and Mermaid views, the Settings page), and each new behaviour had to be argued as a deviation from a reference the app no longer follows.

Decision: fmc's own behaviour is the reference. A change of behaviour is a decision with its record in its area's file, like any other. The origin project stays credited in `README.md`, and the rules no longer ask for the baseline trailer or a deviation line (owner, 2026-11-29; plan-00026 D1).

Consequences:

- (positive) A new behaviour is judged on its merits and its own tests, not on whether the origin had it; the folder view, Markdown, and the update plans need no deviation record each.
- (negative) No automatic check against the origin remains. A regression in a behaviour fmc inherited is caught by fmc's tests and live runs only.

Alternatives considered:

- Keep the parity rule and tidy the comments only — rejected: the folder view, Markdown, and the update plans each break parity, so the rule would be broken in every release.

## Decision: notify's and xxhash-rust's licences are crate-scoped exceptions

Context: `cargo deny check licenses` allows only the licences that `rules.md` ("Licenses") lists. `notify` 9.0.0 is CC0-1.0, and its dependency `xxhash-rust` 0.8.21 is BSL-1.0; neither is on the list. The owner approved `notify` and `notify-debouncer-mini` on 2026-11-29 (`rules.md`, "Dependencies").

Decision (owner, 2026-11-29; plan-00028 D10): each licence is excepted for its one crate, in `deny.toml` (`[[licenses.exceptions]]` with `crate = "notify"` and `allow = ["CC0-1.0"]`, and `crate = "xxhash-rust"` with `allow = ["BSL-1.0"]`). `about.toml` accepts both licences, so the notices list them. The global allow list does not change.

Consequences:

- (positive) The gate still refuses an unknown licence: a third crate under CC0-1.0 or BSL-1.0 fails it.
- (negative) A new `notify` or `xxhash-rust` whose licence changes fails the gate until its exception is reviewed.

Alternatives considered:

- Adding CC0-1.0 and BSL-1.0 to the global allow list — rejected: it would admit any crate under either licence.
- Dropping `notify` for a poll — rejected: see "Decision: file events replace the browse poll".

Recorded 2026-11-29.

## Decision: the shipped archives use a `dist` profile

Context: the default release binary is 86.9 MiB, and about 84 % of it is tree-sitter parse tables, which are const data (plan-00033 D9, research of 2026-11-30: `tree-sitter-sequel` alone is 13.3 MB). The archives and packages came from `cargo build --release` in `.github/workflows/build.yml`, so every shipped byte was the release profile's.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D9 and C30, C31): `Cargo.toml` `[profile.dist]` inherits `release` and sets `lto = "thin"`, `codegen-units = 1`, and `strip = "symbols"`. `panic` stays `unwind`. `build.yml` builds the archives with `--profile dist` (macOS `cargo build`, Linux `cargo zigbuild` at glibc 2.17) and reads `target/<target>/dist/fmc`; its `.deb` and `.rpm` step copies that binary to `target/release/fmc`, the path the package metadata reads. `[profile.release]` and `[profile.dev]` are unchanged, and so are `just build`, `just install`, and the CI builds.

Measured (arm64 macOS, the same tree `cd25049`, clean builds in scratch target directories, cargo's own timer):

- Size: release 91,143,456 bytes (86.9 MiB); dist 87,275,920 bytes (83.2 MiB), 3,867,536 bytes or 4.2 % less. The `__TEXT` segment goes from 86,687,744 to 85,737,472 bytes. The 8ade64c baseline was 91,065,056 bytes.
- Clean build: release 44.7 s; dist 59.6 s.
- Runtime, the 100 000-entry table (`measure.py table`, two runs each): the table shows in 395 and 390 ms on release and 360 and 372 ms on dist; idle RSS 20.5 and 20.4 MB on release, 19.8 and 19.6 MB on dist. `fmc --version` prints the same line from both.
- The Linux dist binary (`cargo zigbuild --profile dist`, glibc 2.17): the highest `GLIBC_` symbol is 2.17, the binary has no symbol table, and it is 94,289,440 bytes. The zigbuild test build (`--tests`) finishes with no `error[E`.
- The suite passes on both profiles. `cargo test --release` runs the release suite: a `should_panic` test of a `debug_assert!` is now debug-only, as the panic-hook test in `tests/cli.rs` already is.

Rejected alternatives:

- `panic = "abort"`: a panic on a worker thread would exit without the UI thread restoring the terminal, which OpenTUI does only there (checked live, plan-00033 D9).
- `opt-level = "s"` or `"z"`: 12 to 75 % slower highlighting for about 1 % less size.
- Fat LTO: about 0.6 MiB less than thin LTO, for about 20 s more per target.
- Compressing or lazily loading the grammar tables: needs forked grammar crates, and a lazy load breaks the single-binary install.
- A newer `tree-sitter-sequel`: `=0.3.13` is the newest version on crates.io (index read 2026-11-30, 0.3.2 to 0.3.13, none yanked), so the pin stays and `rules.md` is unchanged.

Consequences:

- (positive) The shipped binary is 4.2 % smaller at the same speed on the table and the highlighting tests.
- (negative) A clean build of an archive takes about 15 s longer on each release runner. Dev and CI builds are unchanged.
- (negative) A local `cargo build --release` is not the binary the archives ship; `cargo build --profile dist` is.

Recorded 2026-11-30 (coordinator-delegated).

## Notes

- `rust-version` 1.90 was confirmed by `cargo +1.90 check` in `plan-00001` phase 3. Superseded by the owner's decision O4 of `plan-00006` (1.92, for `mermaid-text`; see "Decision: Mermaid is drawn by `mermaid-text`"); `rust.md` records the floor.
