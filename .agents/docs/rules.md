# Rules

updated: 2026-11-28T16:56:09+07:00

The cross-area rules behind `AGENTS.md`. Rust code contracts: `rust.md`. Reasoning and decisions: `architecture.md`. Read the section a change touches before touching it.

## Parity with Scouter

Scouter (<https://github.com/indrazm/scouter>, MIT) is the reference: a read-only terminal file browser with a Markdown and Mermaid preview and a git diff viewer, written in TypeScript on `@opentui`. Phase 1 goal: 100% visual and functional parity with it. Later phases grow fmc into a full file manager.

- **Parity-first.** A behavior difference is a defect unless the owner approved it and the approval is recorded in `architecture.md`.
- **Verify before porting.** Establish a Scouter behavior from its source or from a live run through Rex, never from memory or from this file. Scouter's `docs/decision/` records (0001 to 0037) and its `src/` tree (`app/`, `core/`, `explorer/`, `reader/`, `diff/`, `find/`, `ui/`) are the starting map. Record the evidence in the plan or issue that carries the port.
- **Writes are bounded to the file-manager operations.** The owner opened the file-manager phase on 2026-11-27 (plan-00012; `architecture.md`, "The file-manager operations are the one write path"): create, rename, copy, move, and delete, from the tree only, inside the browsed root, under "Writes" below. Any other write to the user's files (saving a file, a write outside the root) still needs the owner. fmc writes its own `settings.json` only through the settings save path, from the Settings page, and `meta/config.schema.json` in its config folder at start (plan-00015, D1; plan-00016, D1; "Writes" below). The remembered UI state (`meta/state.json`, below) is the one other file of fmc's own that it writes. No other config file is written.
- **Library source.** The UI crates `opentui` and `opentui-sys` are read from the locked version (`Cargo.lock`), in the copy under `~/.cargo/registry/src/`. Their source wins over docs, READMEs, and examples.
- **Baseline.** fmc ports Scouter v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`. Every deviation record in `architecture.md` and the top of `docs/parity.md` names it once for the whole page. A commit that ports Scouter behavior ends with the trailer `Scouter-Base: v0.3.4 (434d000f)`. Moving the baseline is an owner decision; it re-checks every deviation and `research/scouter-inventory.md` against the new commit.
- **Every deviation is documented.** An owner-approved difference lands in the same commit as its `architecture.md` record (rationale) and its `docs/parity.md` line (what users see). An unrecorded difference is a defect.
- **Parity reference.** Scouter at commit `434d000` with `@opentui/core` bumped to 0.9.9, run from a scratch checkout outside this repository (`architecture.md`). Research snapshots of its behavior live in `research/`.

## Writes

The file-manager operations (plan-00012) are fmc's only writes to the user's files. `services/write.rs` enforces these rules, and `services/write_tests.rs` and `app/write_tests.rs` test each one in a temporary folder.

- **Never overwrite.** A create, rename, or move to a taken name is refused with a notice, and the dialog stays open for a new name. A paste into a folder that has the name takes `copy`, `copy 2`, and so on before the extension (D5).
- **One name, one segment.** A name is not empty, not `.` or `..`, and has no `/` or NUL (D6).
- **Inside the root.** Every target folder is resolved after joining, and must lie inside the browsed root; a `..` or a link that leaves it is refused (D6).
- **A link is the entry.** A link is created, renamed, copied, and moved as the link, never followed; a folder copy recurses without following links, and a folder cannot go into itself (D6). A link cannot go to the macOS Trash: Finder refuses it (error -5000), so `D` refuses a link before its confirm and nothing moves (plan-00014, D16; `architecture.md`, "Deleted entries go to the Trash through Finder"). On Linux a link goes to the freedesktop Trash (plan-00025, D5; "Approved deviation: the Trash per platform").
- **Existence is checked right before the call.** The race with another process is accepted and recorded as a `shortcut:` comment, because std has no no-clobber rename without libc (`architecture.md`, "Every write checks its path before it acts").
- **Delete is the Trash.** On macOS a deleted entry goes to the Trash through Finder, where Put Back restores it; on Linux it goes to the freedesktop Trash, where the file manager's Restore does. There is no permanent delete (`architecture.md`, "Deleted entries go to the Trash through Finder" and "the Trash per platform").
- **fmc's settings file is written whole, atomically, and never over text it cannot read.** The Settings page writes it (`app/settings.rs`, through `services/settings.rs` `update`), and that save adds `"$schema": "./meta/config.schema.json"` when the file has none (plan-00016, O1 (b)). The one other write is at start: `services/settings.rs` `link_schema` inserts that `$schema` as the first key of an existing file that parses and has none, through `settings::linked`, which keeps every other byte and checks that the result parses to the same values plus the key (O1 amended by the owner, 2026-11-28). A missing file is not created at start; a failed insert is a footer notice. `services/mod.rs` `save_atomic` writes a temp file beside the target (`create_new`, `sync_all`), then renames it over the target; the temp file is removed on any error. The new text is `settings::merged` over the file as it is now: a file that is not a JSON object is refused and keeps its bytes (plan-00015, A2). A link is written through to its target, and the link stays (D14). Keys are sorted on each save (A3). Themes and the keymap are never written.
- **fmc's remembered state is written a second after the last change, atomically, on a worker, as a whole file.** `meta/state.json` in the config folder holds the values `fmc::state` names (the sidebar's width, wrap, the changes view's options, dotfiles, and the finder's matching). `app/remember.rs` `sync` compares the model's values at each paint and arms one write; `services/state.rs` `save` writes it through `save_atomic`. A write still waiting when the app quits is made before the process ends. The file is read once at start, and a value it cannot use reads as its default with no notice. A failed write is one footer notice per run.
- **fmc's schema file is written at start, when it differs, and the `$schema` insert is the only other start write.** `meta/config.schema.json` in the config folder is fmc's own. At each start that opens the UI, `services/settings.rs` `ensure_schema` writes it through `save_atomic` when it is missing, unreadable, or differs from `settings::schema()`, and a failed write is a footer notice. A hand edit is overwritten (plan-00016, D1, D5, O2 (a)).
- **Copy, move, duplicate, and Trash run on a worker, one item at a time.** A paste or a duplicate runs off the frame, and the footer says `copying` or `moving` while it runs, with `copying 2 of 5…` for several entries. The first error stops a run, and the marks clear only when every item landed (plan-00014, D7 and D13). Create and rename run inline, as one call each (D8). A Trash is a run too, since each one waits for Finder (plan-00014, D12). A duplicate checks its name first, so a taken name keeps its dialog open.

## Launches

fmc hands a file or folder to the platform's launcher through `services/launch.rs`, the only place that starts another app (plan-00017, D1 to D3; plan-00025, D4; `architecture.md`, "Approved deviation: files and folders open in other apps"). macOS uses `services/launch/macos.rs`; Linux uses `services/launch/linux.rs`; `cfg!` picks one, and both compile on every host.

- **Programs, and only these.** macOS: `/usr/bin/open` for every launch and `/usr/bin/osascript` for the picker's app list. Linux: `xdg-open` for a file or folder, `gtk-launch` for a `.desktop` app, and `xdg-mime` and `gio mime` for the picker's list. Git stays the other subprocess (`services/git.rs`). Every program runs with argv only, never through a shell.
- **Stdio is decided per platform.** A macOS launch captures its output, so nothing reaches the terminal. A Linux launch sets stdio to null: a launched app keeps the stdio it is given, and a captured pipe would hold the worker until the app quits (`architecture.md`, "Linux launches").
- **A path follows `--`, or is the last argument.** Every `open` call puts the target after `--`, so a name that starts with `-` is never read as a flag. The Linux programs take the target as their last argument, and fmc's paths are absolute where the launcher reads them as options (`std::path::absolute` for the MIME query).
- **Paths are data.** The macOS app list comes from one constant script (`APPS_SCRIPT`), which reads its path from `argv[0]` and builds no script text from it. A value from `editor` or `open_with` reaches the launcher as one argument, `open -a` on macOS and `gtk-launch` or a program on Linux. Nothing a user types is parsed as code.
- **A launch never blocks input.** It runs on a worker (`services::spawn`) and answers with an `Event`; the footer shows the answer. A launch writes no file.
- **Tests never start an app.** The launcher and the app list are stood in (`app/open.rs`, `launch` and `list`), as the Trash is in the write tests. The argv builders and the parsers are tested directly, on every host, and one macOS test runs the script on a file with a hostile name.

## Where a fact lives

| A change that lands… | updates |
| --- | --- |
| A Rust contract or trap | `rust.md` |
| A contract or trap across areas | this file |
| A decision, its rejected alternatives, or an approved parity deviation | `architecture.md`; a deviation also gets a line in `docs/parity.md` |
| A path, tool, or command | `shape.md` |
| A dependency approved, or a license rule | this file ("Dependencies", "Licenses") |
| A new or moved agent document | `index.md` |
| A user-visible behavior | the `docs/` page it belongs to (`usage.md` for a screen, `keymaps.md` for a key, `configuration.md` for a settings key, `cli.md` for an argument, `parity.md` for a difference from Scouter, `install.md` or `development.md` for setup and releases; `docs/index.md` lists them), `README.md` when the front page changes, and the `[Unreleased]` section of `CHANGELOG.md` (Keep a Changelog) |
| Product purpose, users, principles | `PRODUCT.md` |
| A palette token, layout metric, or component look | `DESIGN.md` (describes Scouter's look during parity; Scouter wins on disagreement) and `theme/` (`mod.rs`, `catalog.rs`, the `catalog/*.json` files) |

## Dependencies

- A new dependency needs the owner's approval. Declare it once in `[dependencies]` of `Cargo.toml`, at the version the owner approved.
- `cargo add`, `cargo remove`, `cargo install`, and edits to `Cargo.toml` are behind a permission prompt (`.claude/settings.json`).
- No backward compatibility (early-stage project): a replaced name, shape, or stored value is removed, not aliased or migrated.

### Approved for phase 1 (owner, 2026-11-26)

Versions are the crates.io snapshot of 2026-11-26 (`research/dependency-survey.md`); each lands in the plan phase that first uses it, and the phase confirms the version still resolves. Anything not listed needs a new approval.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `opentui`, `opentui-sys` | `=0.9.9` | default (`static`), `tree-sitter` | UI engine and native library binding |
| `clap` | `4.6` | `default-features = false`, `std`, `derive`, `help`, `usage` | Command line |
| `anyhow` | `1.0` | default | Error plumbing |
| `imagesize` | `0.15` | default | Image width, height, and format from the header |
| `icu_collator` | `2.4` | default (`compiled_data`) | Tree sort order (`Intl.Collator` parity) |
| `tree-sitter-json` `=0.24.8`, `tree-sitter-css` `=0.25.0`, `tree-sitter-html` `=0.23.2`, `tree-sitter-go` `=0.25.0`, `tree-sitter-python` `=0.25.0`, `tree-sitter-bash` `=0.25.1`, `tree-sitter-yaml` `=0.7.2`, `tree-sitter-toml-ng` `=0.7.0`, `tree-sitter-c` `=0.24.2`, `tree-sitter-java` `=0.23.5` | exact | default | The grammars Scouter vendors beyond OpenTUI's bundled set |
| `tree-sitter-javascript` `=0.25.0`, `tree-sitter-typescript` `=0.23.2`, `tree-sitter-md` `=0.5.4`, `tree-sitter-zig` `=1.1.2` | exact (the versions `opentui` already links) | default | Language handles to register Core's highlight queries for JS, TS, TSX, JSX, Markdown, and Zig (owner, 2026-11-26) |
| dev: `insta` `1.49`, `assert_cmd` `2.2`, `tempfile` `3.27` | | default | Snapshots, CLI tests, fixture repositories |

Tools (installed, not crate dependencies): zig `0.17.1` (native library build), `cargo-deny` (license and advisory gate), `cargo-about` (third-party notices), kache `2.4.0` (Apache-2.0, compiler cache for the just tasks and CI; owner, 2026-11-27). Std covers git (`std::process::Command`), the filesystem, file-type checks, text search, and temp-file guards; clipboard and terminal theme come from `opentui`.

### Approved for plan-00006 phase 2 (owner, 2026-11-27)

Decision O4 of `plan-00006-mermaid-grammars-fuzzy.md`, with the MSRV raised from 1.90 to 1.92 (`Cargo.toml`, `rust.md`).

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `mermaid-text` | `=0.58.0` | default (it declares none) | Mermaid diagrams as box text in rendered Markdown (`src/reader/mermaid.rs`); MIT; MSRV 1.92 |
| `unicode-width` | `0.2.3` | default | Display width of the Mermaid frame's rows (`src/reader/mermaid.rs`); MIT OR Apache-2.0; `mermaid-text` uses it too |

Dependencies that come with `mermaid-text` and are not declared in `Cargo.toml`: `ascii-dag` 0.9.1, `chrono` 0.4.45 (with `std` and `clock`, `default-features = false`, as `mermaid-text` declares it), `iana-time-zone` 0.1.65, `core-foundation-sys` 0.8.7, `num-traits` 0.2.19, and `autocfg` 1.5.1 (a build dependency of `num-traits`). These are the crates `cargo tree` lists for `aarch64-apple-darwin`. `Cargo.lock` also holds packages that only other targets build (`wasm-bindgen`, `js-sys`, the `windows-*` crates, `android_system_properties`, `iana-time-zone-haiku`, `futures-*`, `log`, `slab`, `pin-project-lite`, `rustversion`, `bumpalo`). `cargo deny check licenses` passes with all of them.

### Approved for plan-00006 phase 4 (owner, 2026-11-27)

Decision O2 of `plan-00006-mermaid-grammars-fuzzy.md`: every grammar crate that loads on the locked `tree-sitter` 0.27.2 (`research/grammar-load-spike.md`, sections 2 and 4). Each is pinned exactly and is registered in `src/ui/syntax/mod.rs`. Each brings no other crate: the lock gains these twelve packages and no transitive ones.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `tree-sitter-diff` | `=0.1.0` | default | Diff and patch files (`diff`); MIT |
| `tree-sitter-elixir` | `=0.3.5` | default | Elixir (`.ex`, `.exs`); Apache-2.0 |
| `tree-sitter-heex` | `=0.8.1` | default | HEEx templates (`.heex`); MIT |
| `tree-sitter-hcl` | `=1.1.0` | default | HCL and Terraform (`.hcl`, `.tf`, `.tfvars`); Apache-2.0; ships no query, so fmc's query is adapted from nvim-treesitter (Apache-2.0, D7) |
| `tree-sitter-jsdoc` | `=0.25.0` | default | JSDoc, reached by association or fence; MIT |
| `tree-sitter-lua` | `=0.5.0` | default | Lua (`.lua`); MIT |
| `tree-sitter-regex` | `=0.25.0` | default | Regular expressions, reached by association or fence; MIT |
| `tree-sitter-sequel` | `=0.3.13` | default | SQL (`.sql`); MIT |
| `tree-sitter-svelte-ng` | `=1.0.2` | default | Svelte (`.svelte`); MIT |
| `tree-sitter-xml` | `=0.7.0` | default | XML (`.xml`); MIT |
| `tree-sitter-astro-next` | `=0.1.1` | default | Astro (`.astro`); MIT or Apache-2.0 |
| `tree-sitter-vim` | `=0.4.0` | default | Vim script (`.vim`, `.vimrc`); MIT; depends on `tree-sitter` directly (`>=0.21`), which resolves to 0.27.2 |

### Approved for plan-00006 phase 5 (owner, 2026-11-27)

Decision D4 of `plan-00006-mermaid-grammars-fuzzy.md`: the fuzzy name match of the finder (`src/find/mod.rs`, `Matching::Fuzzy`). The owner approved `neo_frizbee` as a dependency on 2026-11-27. It has no required dependencies (its `serde` is optional and off), so the lock gains this one package.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `neo_frizbee` | `=0.13.3` | default (`std`) | Fuzzy name matching in the finder; MIT; MSRV 1.89 |

### Approved for plan-00012 phase 1 (owner, 2026-11-27)

Decision D4 of `plan-00012-write-operations.md`: deleted entries go to the macOS Trash, where Finder's Put Back restores them. The lock gains five packages on the macOS build (`trash`, `objc2`, `objc2-encode`, `objc2-foundation`, `percent-encoding`; `cargo tree` for `aarch64-apple-darwin`) and twelve more for the other targets the lock covers.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `trash` | `=5.4.0` | default | Move to the Trash (`src/services/write.rs`); MIT |

### Approved for plan-00018 phase 1 (owner, 2026-11-28)

Decision O1 of `plan-00018-remaining-grammars.md`: two grammar crates that load on the locked `tree-sitter` 0.27.2 with no vendored C (`research/grammar-load-spike.md`, section 5 as corrected by plan-00018). Each is pinned exactly and registered in `src/ui/syntax/mod.rs`; each brings no crate that the lock does not already hold.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `tree-sitter-tsquery` | `=0.8.0` | default | Tree-sitter query files (`.scm`, filetype `query`); Apache-2.0; its build script uses `cc` 1.11.3, already in the lock |
| `tree-sitter-json5-orchard` | `=0.1.1` | default | JSON5 (`.json5`); MIT; a fork of the grammar Neovim uses; its build script uses `cc` 1.11.3 |

### Approved for plan-00018 phase 2 (owner, 2026-11-28)

Decision O2 of `plan-00018-remaining-grammars.md`: a build dependency that compiles the vendored grammar parsers in `build.rs`. `cc` 1.11.3 is already in the lock, as a dependency of the grammar crates' build scripts, so the lock gains no package for fmc's own build script.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `cc` (build dependency) | `=1.11.3` | default | Compiles `vendor/grammars/<name>/src/parser.c` (and `scanner.c` where present) for `build.rs`; MIT OR Apache-2.0 |

### Approved for plan-00024 phase 1 (owner, 2026-11-28)

Decisions O1 and O2 of `plan-00024-common-grammars.md`: the wave-1 grammar crates, each loading on the locked `tree-sitter` 0.27.2 (`research/common-grammars.md`, section 3). Each is pinned exactly and registered in `src/ui/syntax/mod.rs`; each adds one package to the lock and no transitive one. `tree-sitter-scss` depends on `tree-sitter` directly (`>=0.21`), which resolves to 0.27.2.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `tree-sitter-containerfile` | `=0.9.2` | default | Dockerfiles (`dockerfile`); MIT |
| `tree-sitter-make` | `=1.1.1` | default | Makefiles (`make`); MIT |
| `tree-sitter-cmake` | `=0.7.6` | default | CMake (`cmake`); MIT |
| `tree-sitter-ini` | `=1.4.0` | default | INI (`ini`); Apache-2.0 |
| `tree-sitter-properties` | `=0.3.0` | default | Java properties (`properties`); MIT |
| `tree-sitter-proto` | `=0.6.1` | default | Protocol Buffers (`proto`); MIT |
| `tree-sitter-graphql` | `=0.3.0` | default | GraphQL (`graphql`); MIT; ships no query, so fmc's is nvim-treesitter's |
| `tree-sitter-nix` | `=0.3.0` | default | Nix (`nix`); MIT |
| `tree-sitter-scss` | `=1.0.0` | default | SCSS (`scss`); MIT |
| `tree-sitter-vue-next` | `=0.1.0` | default | Vue single-file components (`vue`); MIT |

### Approved for plan-00024 phase 2 (owner, 2026-11-28)

Decision O3 (b) of `plan-00024-common-grammars.md` ("avoid vendoring"): the only crates for these four filetypes. Each is one author's, published on 2026-11-26, and pins `tree-sitter-language` =0.1.9 exactly, the locked version; a later bump of that crate waits for theirs. Each adds one package to the lock.

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `konomanoasa-tree-sitter-gitignore` | `=0.7.3` | default | `.gitignore` and the ignore files that copy its syntax (`gitignore`); MIT |
| `konomanoasa-tree-sitter-gitattributes` | `=0.8.2` | default | `.gitattributes` (`gitattributes`); MIT |
| `konomanoasa-tree-sitter-gitconfig` | `=0.7.3` | default | `.gitconfig`, `.gitmodules` (`gitconfig`); MIT |
| `konomanoasa-tree-sitter-editorconfig` | `=0.9.2` | default | `.editorconfig` (`editorconfig`); MIT |

### Approved for plan-00024 phase 3 (owner, 2026-11-28)

Decisions O1 (a) and O2 of `plan-00024-common-grammars.md`: the wave-2 language grammars, each loading on the locked `tree-sitter` 0.27.2 (`research/common-grammars.md`, section 3). Each is pinned exactly and adds one package to the lock. Together they take the release binary from about 38 to 63 MiB (65,972,256 bytes measured after this phase).

| Crate | Version | Features | For |
| --- | --- | --- | --- |
| `tree-sitter-cpp` | `=0.23.4` | default | C++ (`cpp`); MIT; its query colours little, so fmc's is nvim-treesitter's |
| `tree-sitter-c-sharp` | `=0.24.0` | default | C# (`csharp`); MIT |
| `tree-sitter-ruby` | `=0.23.1` | default | Ruby (`ruby`); MIT |
| `tree-sitter-php` | `=0.25.2` | default | PHP (`php`), with its HTML; MIT |
| `tree-sitter-kotlin-sg` | `=0.4.1` | default | Kotlin (`kotlin`); MIT; ast-grep's fork of the grammar Neovim uses, the only Kotlin crate whose query compiles |
| `tree-sitter-swift` | `=0.7.4` | default | Swift (`swift`); MIT |
| `tree-sitter-dart` | `=0.3.0` | default | Dart (`dart`); MIT |

### Approved for after parity (owner, 2026-11-26)

- `serde` (feature `derive`) and `serde_json`: persistent settings and themes (`roadmap-00001-post-parity.md`, RI-9 and RI-10). Not before plan-00001 closes.

## Licenses

- fmc is `MIT OR Apache-2.0` (`architecture.md`).
- Allowed dependency licenses: `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `Unicode-3.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`. `cargo deny check licenses` enforces it.
- One documented exception: `opentui-sys` declares `MIT AND LGPL-2.1-or-later` (`opentui` itself is `MIT`) because the upstream release library embeds FFmpeg. fmc links a library built with `-Dvideo=false`, which contains no FFmpeg code; the exception is valid only while that holds.
- Never copy code from a GPL project (sqltui is GPL-3.0): ideas only.
- The bundled theme catalog (`src/theme/catalog/*.json`, the 16 themes) is bjarneo/editor's (`src/theme.rs` of that project, MIT, `Copyright (c) 2026 The editor authors`), with its `LICENSE` beside the files (plan-00015, A4). Its colour values are the source's; fmc's derived values are its own (`architecture.md`, "Approved deviation: fmc offers a theme catalog").
- The vendored highlight queries (`src/ui/syntax/queries/<filetype>/highlights.scm`) are Scouter's copies, or `@opentui/core` 0.9.9's for JavaScript, TypeScript, TSX, Markdown, and Zig, each with its MIT `LICENSE` beside it; a copy keeps both files together.
- An `injections.scm` beside a highlight query (plan-00013) is the grammar crate's own file, copied under the crate's licence (the header of each file names the crate and version), or fmc's own where no crate ships one (MIT, the project's licence). The Elixir highlights differ from the crate's by one rule, and the JavaScript, TypeScript, and TSX highlights differ from Core's by three host rules that leave injected text to its injection (`rust.md`, "Contracts and traps").
- The owner's twelve queries (plan-00006 phase 4) are the grammar crates' own, each with its upstream `LICENSE` beside it: MIT for most, Apache-2.0 for elixir and astro (the `LICENSE` each crate ships), and nvim-treesitter's Apache-2.0 `LICENSE` for hcl, whose query is adapted from nvim-treesitter's. The archives of heex, lua, diff, svelte, vim, and xml ship no `LICENSE`, so theirs come from the upstream repository.
- The query and JSON5 queries (plan-00018 phase 1) are the crates' own: `queries/query/` is `tree-sitter-tsquery` 0.8.0's (Apache-2.0, with its `LICENSE`; its header names the three changes), and `queries/json5/` is `tree-sitter-json5-orchard` 0.1.1's (MIT, with its `LICENSE`, unchanged).
- The Lua injections (`queries/lua/injections.scm`, the pattern rules for find, match, gmatch, and gsub) are nvim-treesitter's (Apache-2.0, `runtime/queries/lua/injections.scm` at 04f1788, with its `LICENSE` beside the file as `LICENSE.nvim-treesitter`, since the lua directory's `LICENSE` is the grammar crate's MIT).
- The vendored grammars are `vendor/grammars/{vimdoc,luadoc,luap,just}/`: each has `src/parser.c` (and `scanner.c` for just), `src/tree_sitter/parser.h`, the repository's `LICENSE`, and a `SOURCE` file (the repository URL and the full commit). vimdoc and just are Apache-2.0; luadoc and luap are MIT. just's `Cargo.toml` says MIT, but its repository `LICENSE` file is Apache-2.0, and the `LICENSE` file is the licence. Their highlight queries (`src/ui/syntax/queries/{vimdoc,luadoc,luap,just}/`) carry the same `LICENSE`, and each query's header names the upstream file and each change. `cargo about` cannot see vendored C, so `about.hbs` lists these grammars by hand: the MIT texts in full, and the Apache-2.0 text through the Apache-2.0 entry the crates already produce.
- The plan-00024 queries (`queries/{dockerfile,make,cmake,ini,properties,proto,nix,scss,vue}/`) are the grammar crates' own, each with its `LICENSE` beside it: the crate's file, or the upstream repository's where the archive ships none (make, properties, scss). `dockerfile/` also keeps `LICENSE-MIT-CamdenCheek`, the licence of the grammar the crate forks. `queries/graphql/` is nvim-treesitter's (`runtime/queries/graphql/highlights.scm` at 04f1788, Apache-2.0, with its `LICENSE`). `queries/vue/injections.scm` is adapted from the crate's (MIT), and `queries/dockerfile/injections.scm` is the crate's with one rule dropped. Each file's header names its source and every change. `queries/{gitignore,gitattributes,gitconfig,editorconfig}/` (plan-00024 phase 2) are the konomanoasa crates' own (MIT, with each crate's `LICENSE`). The plan-00024 phase 3 queries are the crates' own for csharp, ruby (the upstream `LICENSE`: the archive ships none), php, swift, and dart; `queries/kotlin/` is the crate's, which is based on nvim-treesitter's, so it carries both the crate's MIT `LICENSE` and nvim-treesitter's as `LICENSE.nvim-treesitter`; `queries/cpp/` is nvim-treesitter's c and cpp queries at 04f1788 (Apache-2.0, with its `LICENSE`); `queries/php/injections.scm` is adapted from the crate's two injection files (MIT).

## Sample data

Every made-up value (test fixtures, fixture file and directory names, mock files, placeholder copy and labels) names people, places, and things from Dan Brown's novels (Robert Langdon, Sophie Neveu, Leigh Teabing, Katherine Solomon, Vittoria Vetra, the Louvre, CERN) or Harry Potter (Hermione Granger, Harry Potter, Albus Dumbledore, Minerva McGonagall, Hogwarts, Gringotts, Diagon Alley). Never `John Doe`, `Jane`, `Alice`/`Bob`, `foo`/`bar`, `test@`, `dummy`, or lorem ipsum. New copy follows this in every language.

- Addresses and hosts keep reserved names: `<first>.<last>@example.com`, `*.test`; never a real domain (`hogwarts.edu`).
- IPs come from the documentation ranges (`192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24`, `2001:db8::/32`).
- Codes and tokens may borrow spells (`EXPECTO-PATRONUM`), never something resembling a real secret.

## Secrets

- The project holds no secrets today. Never print a secret; never rewrite a `.env` file without consent.
