# Architecture

updated: 2026-11-30T08:21:10+07:00

The architecture and the reasoning behind it. The layout lives in `shape.md`; the binding rules derived from these decisions live in `rules.md` and `rust.md`. This file keeps the why, so a settled decision is not re-litigated.

## Decision records

One record per decision. Format:

```text
### <The decision, stated as the state of the world>

Context: <the forces: the constraint, the problem, the Scouter behavior it touches. One short paragraph.>

Decision: <what was picked, and the one reason that survived the alternatives.>

Consequences:

- (positive) <the benefit, named concretely>
- (negative) <the cost, the trade-off, or the capability given up>

Alternatives considered:

- <alternative> — rejected: <the reason, specific to this tree>
```

A change of behaviour is a record too: it names the behaviour before, the behaviour now, and the owner's approval with its date. Since 2026-11-29 fmc is its own reference (the decision at the end of this file), so a record needs no baseline.

All records below were decided by the owner on 2026-11-26 during the planning of `plan-00001-scouter-parity.md`. Research behind them: `.agents/docs/research/`.

### The UI engine is the official OpenTUI Rust binding, `opentui` and `opentui-sys` pinned at =0.9.9 with the `tree-sitter` feature

Context: Scouter draws everything with `@opentui/core` renderables: `MarkdownRenderable`, `CodeRenderable` with tree-sitter, `DiffRenderable`, `ImageRenderable`, `ScrollBoxRenderable`, flex layout (`research/scouter-inventory.md` §0, §16). `opentui_rust` 0.2.3 is a low-level renderer with no event loop, layout, scroll, Markdown, tree-sitter, or diff view (`research/rendering-research.md`).

Decision: depend on the upstream binding (`packages/rust` of the OpenTUI repository), which drives the same native engine as Scouter and ships the same widgets. It is the shortest path to parity.

Consequences:

- (positive) Markdown, Code, Diff, ScrollBox, and Image come from the same engine Scouter uses, so rendering differences shrink to the 0.9.0 → 0.9.9 skew.
- (negative) A native static library per platform, FFI surface (about 600 `unsafe` mentions, callbacks wrapped in `catch_unwind`), a crate with 4 releases in 3 days and one reverse dependency: pin exactly and budget each upgrade (`research/opentui-binding-risk.md` §5).
- (negative) MSRV rises to the binding's floor (1.88) and the `tree-sitter` crate's (1.90).

Alternatives considered:

- `opentui_rust` 0.2.3 — rejected: the event loop, layout, scroll, Markdown renderer, tree-sitter highlighting, and diff view would all be rebuilt by hand, and their output would still differ from Scouter's.
- Eternal130/opentui-rust — rejected: git-only, pinned to OpenTUI 0.5.14, far behind Scouter's 0.9.0.

### The native library is built from source without video, one path for dev and release

Context: the release `libopentui.a` of v0.9.9 embeds FFmpeg 9.0.2 (LGPL-2.1). Statically linked into a distributed binary, it brings notice and relinking obligations. Scouter never plays video. `zig build -Dvideo=false` swaps FFmpeg for `src/video-shim.c` (upstream `packages/native/build.zig:391`, `:619`); the probe found 0 FFmpeg symbols and a 12.3 MB binary versus 14.6 MB (`research/opentui-binding-risk.md` §3).

Decision: a script builds the native library with zig 0.17.1 and `-Dvideo=false`, once per OpenTUI version, into `~/.cache/fmc/opentui-native/<version>/`; `OPENTUI_LIB_DIR` points there through `.cargo/config.toml`. Dev and release use the same library.

Consequences:

- (positive) No LGPL code in the binary; the dev binary and the release binary are identical.
- (negative) zig 0.17.1 is a required tool; the first build of a version takes about 4 minutes.
- (negative) The crate metadata still says `MIT AND LGPL-2.1-or-later`, so `cargo-deny` carries a documented exception for `opentui` and `opentui-sys`.

Alternatives considered:

- The release zip with LGPL notices — rejected: relinking obligations for a static single-file binary, for a feature fmc does not use.
- Release zip for dev, own build for release — rejected: two paths to keep working and a dev binary that differs from the shipped one, to save 4 minutes once per version.

### fmc is licensed `MIT OR Apache-2.0`

Context: the owner wanted the safest license that keeps the build simple. Phase-1 dependencies are MIT, Apache-2.0, or Unicode-3.0 (`icu_collator`); the video-off native library leaves no LGPL code.

Decision: dual license `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in `Cargo.toml`). `cargo-deny` enforces an allowlist (`rules.md`, "Licenses"); `cargo-about` generates the third-party notices shipped with a release.

Consequences:

- (positive) The Rust ecosystem default: an explicit patent grant through Apache-2.0, GPLv2 compatibility through MIT.
- (negative) Two license files and two tools (`cargo-deny`, `cargo-about`, installed with `cargo install`, not crate dependencies).

Alternatives considered:

- MIT only — rejected: no explicit patent grant, for no saving.

### Platforms: macOS and Linux, on four targets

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

### fmc is a single crate split into a pure core, I/O services, and the UI, with Scouter's areas inside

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

### Formatting and toolchain are pinned in the repository

Context: the owner wants a fixed toolchain and a wider line. The current stable on the dev machine is 1.100.0 (2026-11-09); the MSRV floor from the dependencies is 1.90.

Decision: `rustfmt.toml` with `max_width = 120` and `use_small_heuristics = "Max"`; `rust-toolchain.toml` pins the current stable channel version with `clippy` and `rustfmt`. Both land in `plan-00001` phase 1.

Consequences:

- (positive) Every machine and CI formats and lints the same way.
- (negative) A toolchain bump is a commit.

Alternatives considered:

- rustfmt defaults and whatever rustup provides — rejected by the owner.

### The command line is parsed with `clap`, reproducing Scouter's surface

Context: Scouter takes `-h/--help`, `-v/--version`, and one optional path, with exact error strings and exit codes (`research/scouter-inventory.md` §1).

Decision: `clap` 4 with `derive` and no default features (`rules.md`, "Dependencies"). Help text, version string, and errors are configured to match Scouter's output.

Consequences:

- (positive) Declarative flags; a later file-manager CLI grows on the same parser.
- (negative) clap's own help and error formats must be overridden to match Scouter's text; a test pins them.

Alternatives considered:

- Hand-written `std::env::args` parsing — rejected by the owner.

### Git is read by running `git` as a subprocess, with polling for changes

Context: Scouter runs `git` through `Bun.spawn` (`scouter:src/diff/git.ts:54`) with `--no-ext-diff --no-textconv -M` against a private index copy, and polls every 2 s with back-off (`research/scouter-inventory.md` §11).

Decision: `std::process::Command` with Scouter's arguments and environment, and the same polling. fmc also passes `--no-optional-locks`, so polling never takes the user's index lock. That flag changes no output and nothing on screen, so it is not a parity deviation; if it ever becomes observable, it needs a deviation record.

Consequences:

- (positive) Identical semantics to Scouter, no C dependency, no `git2`/`gix` build cost.
- (negative) Requires `git` on the host, as Scouter does.

Alternatives considered:

- `git2` or `gix` — rejected: different semantics from the `git` CLI that Scouter's output depends on, and a heavy build.
- `notify`-based watching — rejected when this record was written: Scouter polls, and `notify` 9 raises the MSRV to 1.91. Superseded by "Decision: file events replace the browse poll" (owner, 2026-11-29); the MSRV is 1.91 and the pinned toolchain meets it.

### The file tree is sorted with `icu_collator`

Context: Scouter sorts with `Intl.Collator` (CLDR root order, `research/scouter-inventory.md` §9.2). Only ICU reproduces it; lowercase comparison in std matches the sampled order but differs on punctuation (`research/dependency-survey.md`).

Decision: `icu_collator` 2.4 with compiled data (`rules.md`, "Dependencies").

Consequences:

- (positive) Exact sort parity.
- (negative) 33 crates for one sort.

Alternatives considered:

- std lowercase comparison — rejected: known punctuation mismatches, against the 100% parity target.

### The parity reference is Scouter run locally with `@opentui/core` bumped to 0.9.9

Context: Scouter pins `@opentui/core` 0.9.0; fmc's engine is 0.9.9. `Code` and `Diff` are unchanged between them; `Markdown` (+44/−18) and `TextTable` (+120/−2) changed (`research/opentui-binding-risk.md` §4).

Decision: parity is measured against Scouter at commit `434d000` with its `@opentui/core` dependency bumped to 0.9.9 in a scratch checkout outside the repository. Scouter's behavior is the reference; the engine is the same on both sides.

Consequences:

- (positive) An engine difference never masquerades as a port defect.
- (negative) The reference is a modified Scouter; a behavior that only appears under 0.9.0 is not tracked.

Alternatives considered:

- Unmodified Scouter on 0.9.0 — rejected: Markdown table differences would be unavoidable and recorded as permanent deviations.

### Phase 1 ships exactly Scouter's 16 tree-sitter grammars

Superseded for the owner's twelve extra grammars by "Approved deviation: the owner's extra grammars are highlighted" (plan-00006 O2, 2026-11-27). Scouter's set is unchanged.

Context: Scouter highlights JavaScript, TypeScript, TSX, Markdown (with inline), and Zig through OpenTUI's bundled grammars, plus JSON, CSS, HTML, Go, Rust, Python, Bash, YAML, TOML, C, and Java from `scouter:grammars/manifest.json`. The owner's wider Neovim set waits.

Decision: OpenTUI's bundled grammars plus one crate per remaining language, pinned exactly (`rules.md`, "Dependencies"), with Scouter's `highlights.scm` files loaded through `include_str!`.

Consequences:

- (positive) Every file is coloured as Scouter colours it.
- (negative) Grammar crates are native C builds; compile time grows.

Alternatives considered:

- Scouter's set plus the Neovim set — rejected for phase 1: a file Scouter shows plain would be coloured, a deviation; parked in the roadmap.

### The finder matches like Scouter: substring AND words, no fuzzy ranking

Superseded in part by "Approved deviation: the finder can match fuzzily, from `find_mode` and `Ctrl+F`" (plan-00006 O3, 2026-11-27). Scouter's substring match stays the default.

Context: Scouter's finder is a substring AND match with a fixed order (`scouter:src/find/search.ts:56-87`). `fff-search` is typo-tolerant fuzzy ranking with frecency, 96 crates, three C builds, and an effective MSRV of 1.91 (`research/dependency-survey.md`).

Decision: implement Scouter's matcher and order with std.

Consequences:

- (positive) Same results in the same order; no dependency.
- (negative) No fuzzy matching until the post-parity milestone.

Alternatives considered:

- `fff-search` as a dependency — rejected: different result set and order, heavy tree.
- `neo_frizbee` or `nucleo-matcher` — deferred to the roadmap as a fuzzy toggle.

### Keys are dispatched from one key table through a pure pending-key parser

Context: Scouter keeps a keymap for `?` and `--help` (`scouter:src/core/keymap.ts:3-55`) but writes footer hints by hand (`scouter:src/ui/footer-hints.ts`), which let the help card drift from the real keys (`research/scouter-inventory.md` §4.7). The modal editor studied in `research/editor-study.md` uses a pure parser that returns `More`, `Bad`, or `Done` over pending keys.

Decision: one key table drives dispatch and the `?` card (`--help` lists no keys since 2026-11-27); a pure parser over pending keys (counts included) returns `More | Bad | Done`, tested with key-sequence tables. The keys and dispatch order are Scouter's (`research/scouter-inventory.md` §4).

Correction (plan-00015 phase 4): the table is true from that phase, in code (`keys/bindings.rs`), read through the merged keymap (`keys/keymap.rs`). Before it, dispatch was the `match` arms of `keys/parser.rs`, and the card and `--help` were hand-written, so this record's claim was not yet true.

Consequences:

- (positive) Help and dispatch cannot drift; key handling is unit-testable without a terminal.
- (negative) Footer hints stay per context as in Scouter, so they keep their own table.

Alternatives considered:

- A Neovim-style grammar — rejected: `Tab`, `?`, `q`, `w`, `d`, `y`, `m` mean other things in Scouter (`research/editor-study.md` §4); parked as an alternate keymap in the roadmap.

### The default keys are one table, and keymap.json merges over it

Context: Scouter's keys are a fixed list (`scouter:src/core/keymap.ts:3-55`), and its dispatch is a chain of checks (`scouter:src/app/app.ts:760-800`, `handleBrowserKey`, `handleViewerKey`, `handleDiffKey`). fmc's dispatch was the `match` arms of `keys/parser.rs`, so the card and the dispatch could drift. RI-13 asks for user keys in `keymap.json`; the owner chose a file read at start and edited by hand (plan-00015, D11 (a)).

Decision: the default keys are rows of `keys/bindings.rs` (`DEFAULTS`: context, key, typing, action). `keys/keymap.rs` merges the file over them: a user row comes first, a user row at the same context and key replaces the default, and `null` removes it. The parser walks the merged rows (plan-00015, A8), and a pending sequence reads the same rows, so a longer binding that starts with a default key makes that key wait. Count digits and `z` stay in code. The defaults were checked against the old arms with a differential run over 945,024 key, state, and key-pair cases (2026-11-27): no `Step` differs, and `keys/tests.rs` passes unchanged.

Consequences:

- (positive) The defaults and the card read one table, so a key is bound in one place.
- (positive) A rebound key works in the parser and on the card, with no second list to edit.
- (negative) Each row carries its modifier rule in data (`ctrl-`, `alt-`, `*-`, Shift on a letter); a new row needs the rule that its old arm had (`rust.md`, "A key is bound in one row").
- (negative) Count digits and `z` cannot be rebound.

Alternatives considered:

- A second parser beside the match arms — rejected (plan-00015, A8): the card and the dispatch would drift again.
- An in-UI rebinding with a key-capture step (plan-00015, D11 (b)) — rejected for this plan: the legacy encoding cannot send some keys, so a capture cannot finish for them; the owner chose the file.

### Approved deviation: the keys can be changed in keymap.json

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's keys are fixed (`scouter:src/core/keymap.ts:3-55`), and it has no configuration file (`scouter:docs/decision/0001-read-only-and-minimal.md:7`).

Decision: `$XDG_CONFIG_HOME/fmc/keymap.json`, or `~/.config/fmc/keymap.json`, rebinds keys. Each entry is `"<context>.<key>": "<action>"` to bind, or `null` to unbind a default. The file is read at start and never written. The default keys are unchanged, and the card and `--help` show the merged keys. The owner approved the file on 2026-11-27 (plan-00015, D11 (a) and D13 (a); RI-13). The shape and names are in `docs/keymaps.md` and `docs/configuration.md`.

Consequences:

- (positive) A key a terminal cannot send, or one that clashes with a terminal's own, can move to another key.
- (negative) A restart applies a change; a rebind is not checked against other keys beyond the rule that the first matching row wins.
- (negative) A bad entry is skipped with a notice, so a typo costs one key, and the owner must read the footer or the stderr line to see it.

Alternatives considered:

- In-UI rebinding with a key-capture step (D11 (b)) — rejected: the owner chose the file (see the record above).
- JSONC with comments (D10 (b)) — rejected: strict JSON, as the settings file (D10 (a)).

### A bad keymap entry is skipped with a notice that names its line, and the rest apply

Context: a user file can name an unknown action or context, or a key name fmc does not know. RI-13 asks that a bad file is not applied; the owner's answer (plan-00015, A11) is that only the bad entry is skipped. The bad-file rule of the settings file (a file that is not a JSON object keeps every default) applies to a file that is not an object or not JSON.

Decision: each entry is checked alone (`keys/keymap.rs` `parse`). A skipped entry gives one notice, `keymap.json line N: "<entry>": <reason>.`, where N is the entry's line in the file; the other entries apply. A file that is not a JSON object, or is not JSON, keeps every default and gives one notice. The file is read by `services/mod.rs` `read_config`, which refuses a file past 1 MiB and a FIFO before it is opened; the settings file, the theme files, and `keymap.json` all read through it (plan-00015 phase 6). The notices show in the footer at start, after the settings' and the themes' notices (A18). `--help` prints them to stderr.

Consequences:

- (positive) One typo costs one key, and the notice names the line to fix.
- (negative) `serde_json` keeps no line numbers, so a skipped entry's line is found by searching the text, once per skipped entry (`keys/keymap.rs` `line_of`).
- (negative) A FIFO put in place between the check and the open could still block the startup read; only someone who can write the config folder can do that.

Alternatives considered:

- Refusing the whole file at the first bad entry — rejected (A11): one typo would drop every rebind.
- A JSON parser that keeps line numbers — rejected: it needs a dependency the rules do not approve.

### The `?` card shows the merged keys

Context: the card used a hand-written list (`keys/mod.rs` `KEY_SECTIONS`). A rebound key would show its old label, and a new key would show nowhere (plan-00015, A10).

Decision: each card row with actions (`ROW_ACTIONS`) lists the merged keys of those actions. A row keeps its fixed label while its keys are still the defaults, so the card with no file is the card of the previous phase. A binding of an action that has a row joins that row, so a rebound key shows on its action's row. A binding of an action with no row (for example `move_page_down`, which no row names) gets a row of its own under its context's section. Rows without actions (`120G`, `zz`, `: q`) stay fixed text. Read this way, plan-00015 A10's "a new binding gets its own row" applies to actions with no row; the owner may want the other reading.

Consequences:

- (positive) A rebound key shows on the row the user looks at. `--help` lists no keys, so it cannot disagree (the owner, 2026-11-27).
- (negative) A row whose keys are all unbound reads `unbound`.
- (negative) A second key for a documented action joins its row rather than getting its own, which is the reading above.

Amended 2026-11-30 (coordinator-delegated, plan-00033 D7; C15): a row's keys are read in its section's contexts (`Keymap::keys_in`, `keys/mod.rs` `section_contexts`), so a key bound to the row's action in another context does not show on it. Before, the action alone decided, and a key the list no longer used could still show on a list row.

Alternatives considered:

- A separate "custom keys" section — rejected (A10): it repeats what the table already says.

### Approved deviation: revealing a file expands its immediate parent folder

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter, opening a file inside a collapsed nested folder (finder, `o` from the changes screen, or a startup file argument) expands the grandparent but not the parent, so the file has no row and the selection falls to the root (`scouter:src/explorer/file-tree.ts:76-81`, reproduced live). The same happens for a folder picked in the finder.

Decision: fmc expands every ancestor and selects the revealed row. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The revealed file is visible and selected.
- (negative) A deliberate difference from Scouter's screen in that state.

Alternatives considered:

- Reproduce the bug — rejected by the owner.

### Approved deviation: the `?` card lists the Mouse section (superseded)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `--help` prints a Mouse section; the `?` card omits it (`scouter:src/ui/help.ts:55`).

Superseded on 2026-11-26 by "`?` opens the key list as a table in the reader"; the Mouse section lives in that page.

Decision: the `?` card shows the Mouse section too, drawn from the same key table. Approved by the owner on 2026-11-26.

Consequences:

- (positive) `?` and `--help` agree.
- (negative) The card is taller than Scouter's; at small heights it scrolls or clips the same way Scouter's card does with its other sections.

Alternatives considered:

- Reproduce the omission — rejected by the owner.

### Approved deviation: the product name is fmc wherever Scouter says scouter

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter names itself on screen: the welcome wordmark (block letters `SCOUTER` and its version), `--help`, `-v`, and error messages (`scouter:src/ui/welcome.ts`, `scouter:src/index.ts`).

Decision: fmc shows its own name and version in the same places: the wordmark spells `FMC` in Scouter's block-letter style and colours, `-v` prints `fmc <version>`, and help and error text say `fmc`. Layout, colours, and wording around the name stay Scouter's. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The binary never claims to be another product.
- (negative) Text captures differ from Scouter's on the name and version; a parity diff masks those spans.

Alternatives considered:

- Show `SCOUTER` until parity closes — rejected by the owner: it ships a wrong name for the whole milestone.
- A new fmc wordmark — rejected: a larger visual deviation with no design yet.

### The file tree is a list fmc draws from a scroll position, not OpenTUI's ScrollBox

Context: Scouter's tree is a `ScrollBoxRenderable` of row boxes with a custom half-block thumb (`scouter:src/ui/styled.ts:28-51`) and a native scroll-into-view (`scrollChildIntoView`). The row's selection background and the thumb must not overlap, and the folder dot sits at the row's right edge, beside the thumb only while the list overflows (`research/scouter-inventory.md` §9.4, §19.2).

Decision: fmc keeps the selection and the scroll position in the core (`explorer/browser.rs`), draws the visible rows and the thumb itself (`ui/tree.rs`), and keeps the selection at the nearest edge as OpenTUI's scroll-into-view does. Captures at 80x24 match Scouter's text and colours for every tree state in plan-00001 W2 phase 10 (`research/` evidence in the plan note).

Consequences:

- (positive) Scroll, selection, and hit-testing are pure and unit-tested; the thumb matches Scouter's glyphs.
- (positive) A click maps a screen row to a list row by arithmetic, so it is testable without a mouse.
- (negative) fmc keeps its own copy of the scroll rules; a change in OpenTUI's scroll-into-view will not reach the tree on its own.
- (negative) The wheel scrolls one row per tick. Scouter's wheel is OpenTUI's default, not verified (`research/scouter-inventory.md` §4.6); the owner checks it with a mouse.

Alternatives considered:

- OpenTUI `ScrollBox` with a row widget per entry — rejected: its scrollbar glyphs differ from Scouter's, and hit-testing, selection, and the thumb would then be checked only in the terminal.

### JavaScript, TypeScript, TSX, JSX, Markdown, and Zig use Core's highlight queries

Context: Scouter colours these with the queries `@opentui/core` ships (`assets/{javascript,typescript,typescriptreact,markdown,markdown_inline,zig}/highlights.scm`); the Rust binding bundles the grammar crates' own queries, which name some captures differently (TypeScript property: plain text in Scouter, function colour in fmc; `issue-00001-w3-reader-parity-gaps.md`).

Decision: fmc depends directly on `tree-sitter-javascript`, `tree-sitter-typescript`, `tree-sitter-md`, and `tree-sitter-zig` at the exact versions `opentui` 0.9.9 links, and registers Core's copied queries (MIT notice beside them) for those languages. Chosen by the owner on 2026-11-26.

Consequences:

- (positive) Colours match Scouter cell for cell; no extra C build, the crates are already in the graph.
- (negative) Four direct dependencies whose versions must move with every `opentui` bump.

Alternatives considered:

- Keep the binding's bundled queries and record a colour deviation — rejected by the owner: a visible difference on six languages.

### Approved deviation: `Ctrl+q` quits, plain `q` does not

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter quits on `q` or `Ctrl+c`, also from inside the help overlay (`scouter:src/core/keys.ts:7-9`, `src/app/app.ts:740-744`).

Decision: `Ctrl+q` (shown `^q`) and `Ctrl+c` quit; plain `q` does nothing at the global level. `--help`, the `?` card, the footer hints, the welcome hint card, and `docs/keymaps.md` say `^q`. Approved by the owner on 2026-11-26.

Consequences:

- (positive) No quit on a stray key; `q` is free for file-manager actions later.
- (negative) Scouter users' muscle memory for `q` stops working.

Alternatives considered:

- `Ctrl+q` in addition to `q` — rejected by the owner.

### Approved deviation: Enter on a file keeps focus in the sidebar

Superseded on 2026-11-27 by "Auto-preview in the sidebar" below: Enter on a file moves the focus to the reader again, as in Scouter, and `l`/`→` no longer open a file.

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in browse mode, Enter, `l`, or `→` on a file opens it and moves focus to the reader (`scouter:src/app/app.ts:425`, `finishShowing`); a binary file already keeps focus on the list (`:417`).

Decision: opening a file from the tree keeps focus on the list, so `j`/`k` keep browsing; `Tab` or a click on the reader moves focus there. The finder and the changes screen keep Scouter's behaviour. Approved by the owner on 2026-11-26.

Consequences:

- (positive) Browsing file after file needs no `Tab` back.
- (negative) Reading a long file needs one extra `Tab` before scrolling keys apply to it.

Alternatives considered:

- Enter previews, a second Enter on the same file focuses the reader — rejected by the owner.

### Approved deviation: a file refused at startup still shows its folder

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter reads a startup file before it reveals it (`scouter:src/app/app.ts:330-335`), so a refused file (not UTF-8) leaves the sidebar empty under `Files`.

Decision: fmc lists the parent folder and selects the file, then shows the same footer and reader notice as Scouter. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The user can browse away from the refused file at once.
- (negative) The startup capture differs from Scouter's in the sidebar.

Alternatives considered:

- Reproduce the empty sidebar — rejected by the owner: it reads as a defect.

### Approved deviation: dragging selects text, `y` copies it

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter a left drag across text selects it, copies it on release (OSC 52 plus the local clipboard), and clears the selection; `y` copies the active selection, else the current path (`scouter:src/app/app.ts:801-830`, `docs/decision/0033-...`).

Decision: a drag selects and the selection stays on screen; nothing is copied on release. `y` copies the selection, shows Scouter's `Copied N characters.` / `Copied N lines.` notice, and clears the selection; with no selection `y` copies the path as Scouter does. `Esc` clears the selection. Approved by the owner on 2026-11-26.

Consequences:

- (positive) Selecting text no longer overwrites the clipboard by accident; copying works like a yank in Neovim.
- (negative) Copying a drag needs one more key than in Scouter.

Alternatives considered:

- Keep copy on release — rejected by the owner.
- Add a keyboard visual mode (`v`, `V`) now — not asked for; it would be a separate post-parity item.

### Approved deviation: the tree has no root row

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter draws the browsed folder as row 0 of the tree, with a `▾`/`▸` marker, and it collapses like any folder; its children sit one level in (`scouter:src/explorer/explorer.ts:258-293`, `src/explorer/file-tree.ts`). The sidebar title already shows the root folder's name (`scouter:src/app/chrome.ts:29-32`).

Decision: fmc drops the root row. The root's children are the top level, with no depth guide and no extra indent; the name stays in the sidebar title. `h`/`←`/`Backspace` on a top-level row does nothing; `-` still makes the parent folder the root; a selection that loses its row falls back to the first row. Approved by the owner on 2026-11-26.

Consequences:

- (positive) One level less indentation on every row; no way to collapse the whole tree by accident.
- (negative) Every tree capture is one row shorter and one level shallower than Scouter's.

Alternatives considered:

- Keep the root row without a marker, not collapsible — rejected by the owner.

### Approved deviation: `?` opens the key list as a table in the reader

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's `?` draws a centred help card over the panes and consumes the next key (`scouter:src/ui/help.ts`, `src/app/app.ts:746-750`).

Decision: `?` opens a "Keys" page in the reader pane: tables of `Action | Key` with the key table's own sections (Scouter's card groups, Browse, Reader, Changes, Everywhere, and Mouse, with Files split from Browse), each section's rows grouped by act (the owner, 2026-11-27: action column first, related acts together; `--help` keeps the keys first), generated from the key table and drawn with the Markdown table renderer. `--help` no longer lists the keys: it prints the usage, the arguments, the options, and where the keys, the settings, and the docs are (`args.rs` `help_text`; the owner, 2026-11-27, who found the key list in `--help` of little use). Scouter's `--help` lists every key. `?` moves focus to the reader so the reader keys scroll the page; `?` or `Esc` restores the previous document, its scroll position, and the previous focus. Search follows rendered Markdown (Scouter refuses `/` there, `scouter:src/app/app.ts:999-1005`): `/` works in the key page's rendered view too, as in any rendered Markdown file (approved deviation, plan-00010, 2026-11-27). This replaces the card, and with it the earlier deviation that added the Mouse section to the card. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The full list is readable, scrollable, and searchable; it always matches the dispatch table.
- (negative) The help no longer floats over the current view; the reader's document is swapped out while it is open.

Alternatives considered:

- Keep Scouter's card and add the table under another key — rejected by the owner.

### Approved deviation: `q` closes the open document or screen

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter `q` quits from anywhere (`scouter:src/core/keys.ts:7-9`). fmc moved quitting to `Ctrl+q` (record above), which left `q` unbound. Scouter has no key that closes a document: the reader shows the welcome screen only before the first open.

Decision: with focus in the tree or the reader, `q` closes the open document and shows the welcome screen; focus moves to the tree and the file's row stays selected. With no document open, `q` does nothing. On the Keys page, `q` acts as `?`/`Esc` and returns to the previous document. On the Changes screen, `q` goes back to browsing, as `d` does (lands with plan-00001 W5). In a prompt (finder, search), `q` is typed as text; `Esc` closes it, as in Scouter. Approved by the owner on 2026-11-26.

Consequences:

- (positive) A Neovim-like way to put a buffer away; the welcome hints come back.
- (negative) `q` means different things on different screens; muscle memory from Scouter (`q` quits) now closes instead.

Alternatives considered:

- `q` returns to the previously opened document — rejected by the owner.
- `q` only with reader focus — rejected by the owner.

### The context menu and the dialog are fmc views over OpenTUI's absolute views, with a catcher and a scrim

Context: OpenTUI 0.9.9 has no menu, dialog, or modal widget (plan-00012, "Current state"). Its console overlay is an absolute view at `z_index(i32::MAX)` (`opentui-0.9.9/src/console.rs:450`). `Select` cannot disable a row, and a press on a row that is not selected only moves the selection (`opentui-0.9.9/src/widget/select.rs`, the mouse handler). A dialog must dim the page under it, which `Painter::color_matrix` does (`opentui-0.9.9/src/widget/painter.rs:207`).

Decision: the menu is a bordered absolute view at `z_index(i32::MAX)` with fmc's own rows (`ui/menu.rs`). The dialog is the same kind of view with a title, a wrapped message, an `Input`, an error line, and buttons (`ui/dialog.rs`). A catcher view at `i32::MAX - 1` covers the screen beneath both. It takes every mouse event, and a press closes a menu. A dialog adds a scrim, a `Custom` component that dims the page with `ColorMatrix::gain(0.4)`. While an overlay is open, `app/capture.rs` gives every key to it before the parser, except Ctrl+q and Ctrl+c. Placement is pure: a menu sits at its anchor cell, flips above it or moves left to stay on screen, and in the compact tier is a bottom sheet across the width above the bottom bar. A dialog is centred, 56 columns at most, and spans the width less a column each side in the compact tier. The menu's own rows are the one reason to draw them rather than use `Select`: a disabled row and a single press that picks are what a context menu needs. Each row shows its tree key (`Act::hint`, `app/write.rs`), Delete takes `error`, and a rule opens each group after the first (`Act::group`); a rule is its own `Text` above the row in a slot, so the rows stay indexed by item for the pointer (the owner's request on 2026-11-27). A debug build opens a dialog at start for a live capture, `FMC_OVERLAY=confirm` or `name` (`app/overlay.rs`, `debug_open`), as `FMC_PANIC_AFTER_START` does. The file keys open the same dialogs and menu (`app/write.rs`). A pointer over a menu row selects it, as a key does; a pointer over a dialog button only highlights it (`Dialog.hovered`, `app/overlay.rs` `hover_button`), and the focus stays where the keys put it, so Return picks the focused button (the owner's decision on 2026-11-27).

Consequences:

- (positive) Placement at the edges and tiers, disabled-row skipping, and key swallowing are unit tests with no terminal (`ui/menu_tests.rs`, `ui/dialog_tests.rs`, `overlay_tests.rs`, `app/overlay_tests.rs`).
- (positive) Both palettes use the existing tokens. The dim is the engine's own colour transform, so it matches the page's colours cell for cell.
- (negative) fmc owns the placement, the click-away, and the focus: closing an overlay blurs the focus, or a key the parser leaves would type into a dialog's field. An upstream change to OpenTUI's overlay behaviour will not reach these views.
- (negative) A menu holds 16 rows and a dialog 3 buttons; both are `shortcut:` comments in the views.

Alternatives considered:

- OpenTUI `Select` as the menu — rejected: it has no disabled rows, and a click on an unselected row only selects it.
- The finder's footer prompt for every dialog — rejected: it fits a name, not a confirmation that lists paths, nor a floating menu (plan-00012, D1).
- Waiting for an upstream modal widget — rejected: none is in the locked source.

### The file-manager operations are the one write path, bounded to the browsed root

Context: the read-only rule (`AGENTS.md`, `rules.md`) held every write shut until the owner opened the file-manager phase. The owner approved plan-00012 on 2026-11-27, which opens it for five operations and a copy and cut, from the tree (its D2 and D3).

Decision (plan-00012 D10): the read-only rule is amended, not removed. Create, rename, copy, move, and delete (to the Trash) are allowed inside the folder fmc opened, from the tree and its context menu. Any other write still needs the owner: saving a file, a write outside the browsed root, and fmc's own `settings.json`, which only the settings save path writes (plan-00015 D1; "fmc writes its settings.json, atomically").

Consequences:

- (positive) The rule names exactly what may write, so a new write can be checked against this record and `rules.md` ("Writes").
- (negative) fmc now writes the user's files, so a defect in `services/write.rs` can lose data. The rules in `rules.md` and the tests in temporary folders carry that load.

Alternatives considered:

- Keep the phase closed and ship the file list alone: rejected, the owner asked for the operations (RI-4).
- One general write API that the finder and the changes screen also call: rejected, the tree only (plan-00012 D2, out of scope).

### Every write checks its path before it acts, and never overwrites

Context: a link inside the browsed root can point outside it, so a write through a link would escape the root (plan-00012 D6). std has no no-clobber rename and no `O_NOFOLLOW`; both need libc.

Decision (plan-00012 D5, D6): each operation runs the same checks before its one system call: the name is one segment, both folders lie inside the root after resolving, the source exists, a folder does not go into itself, and the destination is vacant. A link is operated on as the link. A file copy opens the source and compares the opened file's device and inode with the `lstat` taken before the open (`services/write.rs`, `open_seen`), so a link swapped in after the `lstat` is refused before a byte is read; this needs no libc constant. A folder copy makes the same check before it creates the destination or reads a child (`copy_seen`). A cross-volume move takes the source's device and inode before the copy and refuses to remove the source when they changed (`Error::Changed`), leaving the copy in place.

Consequences:

- (positive) Each refusal and each swap has a test in a temporary folder (`services/write_tests.rs`), with the fixture names of the sample-data rule.
- (negative) The races that remain are each a `shortcut:` comment in `services/write.rs`. The check and the create, rename, or move: std cannot refuse an existing target atomically. The folder copy: its identity is checked before its children are read, so a folder swapped for a link before the check is refused (LOW, from the 2026-11-27 `security-review`). A swap in the gap between that check and `read_dir` still copies the outside folder (the upgrade reads the checked descriptor, `fdopendir`, a libc call). The check and the Trash call. Each needs a process running as the user, which can already write there.
- (negative) A cross-volume move refused after its copy leaves the copy at the new place and the original where it was.

Alternatives considered:

- A Replace, Keep both, or Cancel dialog for a taken name: rejected for the first cut (D5); more surface, and it can follow. The owner kept it deferred on 2026-11-27: a paste into a folder that has the name keeps the automatic `copy` names (`services/write.rs`, `free_name`).
- `O_NOFOLLOW` through a libc constant: rejected, it needs a new dependency or a per-OS constant that the identity check does not need.

### The clipboard is fmc's own, and the footer names what it holds

Context: plan-00012 D2 and D3 put copy, cut, and paste on the tree, and D8 runs a paste off the frame. A system clipboard for files (Finder's copy and paste between apps) is out of scope.

Decision (owner, 2026-11-27: the footer wording is approved; plan-00014 D11 amends the one-path clause): the clipboard holds the paths of the entries `c` or `x` took, each with its device and inode at that moment, and whether they are a cut, and nothing else; a run leaves an entry alone when its device and inode have changed since, and says so in the footer (the security review of phase 3, finding 1); it lives in the model and is lost when fmc exits. The footer says `Copied <name>. Paste it with v.` or `Cut <name>. Paste it with v.` for one entry, and `Copied 3 items. Paste them with v.` for several. A paste runs as a bulk run on the worker (the record below): a second `v` while one runs says `Still working. Try again when it finishes.`, and the footer says `copying` or `moving` while it runs. A cut row is dimmed in the tree until it is pasted or the cut is dropped; `Esc` in the list drops a copy or a cut (the second `x` was the other option).

Consequences:

- (positive) A copy and a cut are one key each in the tree, with no mode to remember.
- (negative) The clipboard does not survive a restart and does not reach other apps.

Alternatives considered:

- `y` and `p`, as yazi uses: rejected, `y` copies the path here, and `p` toggles the preview (plan-00012 D3).

### Marks are a set of paths in the browser, and Esc drops them after the clipboard

Context: plan-00012 D7 left multi-select out: the tree has one cursor, and each write acts on one row. A mark kept by row index would name another entry once a folder collapses or a listing changes (plan-00014, "Current state").

Decision (owner, 2026-11-27: `s` marks and moves down, `S` clears; plan-00014 D1 to D3, D9, D10, D14): the browser holds the marked paths in a `BTreeSet` (`explorer/browser.rs`). A listing that drops an entry drops its mark, and a new root starts with none. The tree draws `✓` in the bar's cell and the footer counts the marks; the finder and the changes screen draw and count none. Esc in the list drops the clipboard first, then the marks.

Consequences:

- (positive) The set follows the entries: scrolling, folding, and a relisting keep the marks that still exist, and a renamed or trashed entry leaves its mark.
- (negative) A mark under a collapsed folder is not drawn, but the footer counts it, and the confirm of an action names it (plan-00014, D6). A hidden dotfile keeps its mark for the same reason.
- (negative) Marks are not saved: they are lost on exit, as the clipboard is.

Alternatives considered:

- A mark on a row index: rejected, a collapse moves the rows under it.
- A background tint for a mark: rejected, the selection already uses that tint.
- Ctrl+click or Cmd+click: rejected, terminals do not send them; Shift+click is the terminal's own selection (the owner, 2026-11-27).
- Space to mark: rejected, Space opens the menu (plan-00012, D3).

### A bulk run goes to the worker one item at a time, and stops at its first error

Context: plan-00012 D8 ran one paste on the worker. Several marked entries (plan-00014) need a run that the footer can count, that stops at the first error, and that does not race two writes in one folder.

Decision (plan-00014 D7, D12, D13): a run is a queue in the model (`app/write.rs`, `Bulk`). Each item is one job on the worker (`services::spawn`), and it answers with `Event::Written`; the UI starts the next item when the answer arrives, so the footer says `copying 2 of 5…`. The first error stops the run and says how many landed (`Copied 2 of 5. <error>`), and the items the run did not reach stay where they are. A run's marks clear only when every item landed. Copy, move, and duplicate use the queue, and a single entry is a queue of one.

Consequences:

- (positive) One write is in flight at a time, so two items never race each other, and a second write waits (`Still working`).
- (positive) No new thread or channel: the worker and the event path that a paste already used carry each item.
- (negative) A run pays one round trip through the event loop per item. A run of many small entries is slower than one bulk call would be.
- (negative) No cancel key is offered: a run ends at its next answer or at its last item.

Alternatives considered:

- One worker job for the whole run: rejected, the footer could not count the items without a stream, and the stop at the error would live on the worker, away from the tree's relisting.
- Items in parallel: rejected, two writes into one folder race, and the footer cannot count them.

## Pending decisions

- `rust-version` 1.90 was confirmed by `cargo +1.90 check` in `plan-00001` phase 3. Superseded by the owner's decision O4 of `plan-00006` (1.92, for `mermaid-text`; see "Decision: Mermaid is drawn by `mermaid-text`"); `rust.md` records the floor.

Note (2026-11-26, plan-00001 W5): a knock-on of the `Ctrl+q` record above. The footer hint `^q quit` is one column wider than Scouter's `q quit`, so Scouter's own fit (`scouter:src/ui/footer.ts` `fitHints`, width minus 2) drops one more hint at 80 columns; on the changes screen that is `a one file`. Accepted as a consequence of the approved key change; the key list always shows every key.

### Deleted entries go to the Trash through Finder, not through a direct move

Amended for Linux (plan-00025, D5): see "Approved deviation: the Trash per platform" below.

Context: plan-00012 D4 makes a delete recoverable, so Finder's Put Back is the undo. The `trash` crate (5.4.0) moves a macOS entry in one of two ways: its default `DeleteMethod::Finder` runs `osascript` with `tell application "Finder" to delete { POSIX file "…" }`, and `NsFileManager` calls `trashItemAtURL` (`trash-5.4.0/src/macos/mod.rs:13-22`, `:45-47`, `:85-110`). The crate's table says only Finder gives Put Back; `NsFileManager` is faster, makes no sound, and asks for no permission.

Decision: keep the default, Finder through `osascript`. Put Back is the reason D4 chose the Trash, and the plan's undo for delete depends on it. The crate passes the path as an argument with no shell and escapes `"` and `\` (`trash-5.4.0/src/macos/mod.rs:184-192`), so a file name cannot become script text. A non-UTF-8 name is refused before the call, because the crate percent-encodes such a path and names a different entry (`services/write.rs`, `Error::NotUtf8`).

Consequences:

- (positive) Finder's Put Back restores a deleted entry, as D4 and the confirm dialog promise.
- (negative) Each delete runs a subprocess, `osascript`, and waits for Finder.
- (negative) The first delete from a terminal asks macOS for Automation permission to control Finder. A refusal fails the delete with the dialog's error line, and nothing moves.
- (negative) The delete path depends on Finder being available; a Mac without it cannot trash.

Amended (plan-00014, D12 and D15): the Trash runs in the bulk queue on the worker, one entry per job, as copy and move do. A single delete is a run of one. The method stays Finder through `osascript`. Each entry's device and inode are checked before the first call, and again on the worker before each one (a changed entry is skipped and stops the run, with the footer naming it). Errors go to the footer, not to the dialog, which has closed by then.

Links (plan-00014, D16; a live check on 2026-11-27): Finder refuses to delete a symbolic link, dangling or not, with error -5000 (`osascript -e 'tell application "Finder" to delete { POSIX file "…/link" }'`), while a plain file in the same folder goes to the Trash. So fmc refuses a link before its confirm and moves nothing. This amends plan-00012 D6, which said a link is trashed as the link. The owner's options: (1) `NsFileManager` for links only, which the crate's table says gives no Put Back (not checked here); (2) keep the refusal, the current state; (3) another route to the Trash for a link. The owner picks; until then the refusal stands.

The checks before Finder and the Finder call are separate steps. The shortcut in `services/write.rs` (`trash_with`) records that a same-user process can swap an entry or a parent in between (the security review of phase 4, findings 1 and 2).

Alternatives considered:

- `NsFileManager` (`DeleteMethod::NsFileManager`) — rejected: no Put Back, so the delete is not undoable from Finder.
- `std::fs::remove_*` — rejected: not recoverable (D4).
- Calling `osascript` directly — rejected: the crate already does it with the escaping, and a second copy would be ours to keep right.

### Approved deviation: the diff chrome shows settled values after a layout change

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: after `c` folds or unfolds a file in the stacked diff, Scouter updates the footer (hunk index, percentage) and the scrollbar thumb before the layout settles, so they keep the pre-fold values until the next scroll (`scouter:src/app/diff-screen.ts:268-275`, `src/app/diff-blocks.ts:242-252`). Live at 80x24 on the demo repo: Scouter `2/8 · 37%`, fmc `3/8 · 41%`; after one scroll both show `3/8 · 41%`.

Decision: fmc updates the footer and the thumb from the settled layout right after the fold. Approved by the owner on 2026-11-26. Widened by the owner the same day: whenever Scouter's chrome (footer counts, percentage, thumb) lags a layout change on the changes screen until the next scroll, fmc shows the settled values instead, without a new question. First case after folds: `r` reload, where Scouter shows `9/9 hunks · Top` and fmc `1/9 hunks · Top` with identical bodies.

Consequences:

- (positive) The footer and thumb always describe what is on screen.
- (negative) A capture taken right after `c` differs from Scouter's until the next scroll.

Alternatives considered:

- Reproduce the lag — rejected by the owner: it is an ordering accident, not a designed behaviour.

### Approved deviation: `a` and `x` keep the selected file at the top

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: after `a` (one file or all files) or `x` (context size), Scouter's `jumpAfterLayout` intends to put the selected file at the top, but the scroll lands on the file's pre-change row (live: `a` lands at Top with `8/8`; `x` with lumos selected lands at README's end, 14%).

Decision: fmc puts the selected file's header at the top of the body after `a` or `x`, as `jumpAfterLayout` intends. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The file you were reading stays in view after a layout change.
- (negative) The scroll position after `a` or `x` differs from Scouter's.

Alternatives considered:

- Reproduce Scouter's landing row — rejected by the owner.

### Approved deviation: a binary file's footer shows no stale position

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's binary view does not update the footer position and `setDocument` does not clear it, so a binary opened after another document keeps that document's position (`scouter:src/app/app.ts:411-419`, `showBinary`). Live at 80x24: Scouter `4.0 KB · binary · All` for `assets/seal.bin` opened after `assets/marauder-map.png`; fmc `4.0 KB · binary` (audit-00001 F-07, issue-00002).

Decision: fmc shows no position for a binary file. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The footer describes only what is on screen.
- (negative) A binary footer differs from Scouter's after another document was open.

Alternatives considered:

- Copy the stale position — rejected by the owner.

### Approved deviation: no `--upgrade` flag

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's `--help` lists `scouter --upgrade`, which runs its installer (`scouter:src/index.ts:11`, handled at `:26-28`). plan-00001 lists the installer and `--upgrade` as out of scope; fmc installs with `just install` (audit-00001 F-08, issue-00010).

Decision: fmc has no `--upgrade` flag and its `--help` omits the line. Approved by the owner on 2026-11-26.

Superseded on 2026-11-29: `fmc update` is a subcommand (see "Decision: fmc update is a subcommand, and a folder named update opens as `./update`").

Consequences:

- (positive) No self-updating installer or release channel to maintain during parity.
- (negative) Users update by rebuilding or reinstalling.

Alternatives considered:

- Implement `--upgrade` — rejected by the owner: it needs an installer and a release channel.

### Approved deviation: the changes screen opens in one-file mode

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's changes screen starts with every changed file stacked in one body (`scouter:src/diff/diff-screen.ts:82`, `scope: DiffScope = "all"`); `a` toggles to one file.

Decision: fmc opens the changes screen showing only the selected file's diff; `a` toggles to all files and back, as in Scouter. Approved by the owner on 2026-11-26, after the parity evaluation.

Consequences:

- (positive) The diff body shows one file at a time by default, which is easier to read in a large change set.
- (negative) The first frame of the changes screen differs from Scouter's; Scouter users press `a` once more.

Alternatives considered:

- Keep Scouter's all-files default — rejected by the owner.

### Approved deviation: a click focuses the pane under the pointer

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter only rows take a click: a tree row (`scouter:src/explorer/explorer.ts:190`), a change row (`src/diff/changes.ts:188`), and a diff header (`src/diff/diff-blocks.ts:468`). A click elsewhere in a pane, for example in the reader text, does not move the focus; `Tab` does.

Decision: a left click anywhere in a pane (the tree, the reader, the changes list, the diff body), including its scrollbar, focuses that pane. A click on a row keeps its action (open, toggle, select, fold) as before; in the reader a press still starts a drag-select. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The mouse can move the focus without `Tab`.
- (negative) A click in the reader now changes the focus and the footer hints, where Scouter changes nothing.

Alternatives considered:

- Keep Scouter's row-only clicks — rejected by the owner.

### Approved deviation: the sidebar hides below 80 columns, and a border mark or `Ctrl+/` shows or hides it

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter always draws the sidebar. Its width is a quarter of the terminal within 28 to 40 columns, constrained so the reader keeps at least 28 (`scouter:src/explorer/sidebar-resizer.ts:48-53`), and no key or click hides it. `Ctrl+/` is unbound there; Scouter binds `/` only (`scouter:src/app/app.ts:931,965`). A live probe in Rex at 80x24 logged that `Ctrl+/` reaches fmc as `Char('/')` with Ctrl under the Kitty keyboard protocol that OpenTUI enables (`opentui-0.9.9/src/host.rs:147`), and as `Char('_')` with Ctrl from the legacy byte `0x1F` (`opentui-0.9.9/src/input/core_tests.rs:202`).

Decision: below 80 columns the sidebar hides on its own, and the reader takes the full width. At 80 columns or more the layout is Scouter's, so the 80x24 captures do not change. `Ctrl+/`, or a click on the mark on the border, flips the current state: `«` on the sidebar's border while it is shown, `»` on the reader's left border while it is hidden. A manual choice holds until the width crosses 80 again, and a crossing resets to the automatic state. When the focused sidebar hides, the focus moves to the reader. The width is saved across runs in `meta/state.json`; the visibility is not ("Approved deviation: fmc remembers its UI state in meta/state.json"). Approved by the owner on 2026-11-26. Amended by the owner on 2026-11-27: while no document is open (the welcome screen), the sidebar stays shown at any width, and the 80-column rule applies once a document opens; `q` closing the document brings the list back. The mark sits on the top border row (`«` left of the sidebar's top-right corner; `»` at the reader's top-left corner). While hidden: the footer shows `^/ sidebar` and drops `Tab files`; `Tab`, `Esc`, and `Ctrl+←`/`Ctrl+→` neither focus nor resize the sidebar. `Ctrl+_` is bound with `Ctrl+/`, because the legacy encoding (Terminal.app) sends `0x1F`, which OpenTUI reports as `Ctrl+_`.

Consequences:

- (positive) A narrow terminal gets a full-width reader, and 80x24 keeps Scouter's layout.
- (negative) Below 80 columns the tree is out of sight until it is toggled back, where Scouter always shows it.

Alternatives considered:

- Hide below 60 columns — rejected by the owner: a cramped reader from 60 to 79.
- Hide below 100 columns — rejected by the owner: it hides the sidebar at 80x24 and changes every parity capture.
- The sidebar title as the click target — rejected by the owner: hard to see, and nothing to click once the sidebar is hidden.

### Approved deviation: `Ctrl+.` or `.` shows and hides dotfiles, which are shown by default

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter lists every entry except its noise names (`.git`, `.hg`, `.svn`, `.DS_Store`, `.AppleDouble`, `Thumbs.db`, `desktop.ini`; `scouter:src/core/files.ts:34`), so dotfiles are shown, and it has no key that hides them. `.` and `Ctrl+.` are unbound in Scouter. A live probe in Rex logged `Ctrl+.` as `Char('.')` with Ctrl, which only the Kitty keyboard protocol can carry, and a plain `.` as `Char('.')` with no modifiers. Terminal.app cannot send `Ctrl+.`.

Decision: `Ctrl+.` and `.` show or hide dotfiles in the tree and in the finder's index. Dotfiles are shown by default, and the noise names stay hidden in both states. `.` is the fallback for `Ctrl+.`, which reaches fmc only from terminals with the Kitty keyboard protocol. Dotfiles are saved across runs in `meta/state.json` ("Approved deviation: fmc remembers its UI state in meta/state.json"). Approved by the owner on 2026-11-26.

Consequences:

- (positive) Dotfiles are one key away in every terminal, and the default matches Scouter.
- (negative) `.` is a second key for the same toggle, and it is a key Scouter leaves free.

Alternatives considered:

- `Ctrl+.` alone — rejected by the owner: Terminal.app cannot send it.
- Dotfiles hidden by default — rejected by the owner: Scouter shows them.

### Approved deviation: auto-preview in the sidebar, and Enter alone opens

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter a file shows in the reader only when it is opened: Enter, `l`, or `→` on a file opens it and focuses the reader (`scouter:src/app/app.ts:425`), and a click on a tree row opens it (`src/explorer/explorer.ts:190`). Moving the selection with `j`/`k` changes nothing in the reader. fmc's earlier record "Enter on a file keeps focus in the sidebar" is superseded by this one.

Decision (owner, 2026-11-27):

- Auto-preview: while the sidebar is focused, a file that becomes selected (by `j`/`k`, the arrows, `[`/`]`, `g`/`G`, or a click) shows in the reader after a short debounce, without moving the focus. A folder shows its contents as a table in the reader (superseded for folders on 2026-11-29: see "Decision: a selected folder shows its contents as a table in the reader"). On by default; `p` in the sidebar toggles it for the session, and `auto_preview` in `settings.json` sets the default.
- Enter on a file opens it and moves the focus to the reader, as in Scouter. Enter on a folder toggles it.
- `l`/`→` expand a folder and do nothing on a file; `h`/`←` collapse. Only Enter opens.
- A click in the sidebar while another pane is focused only focuses the sidebar: the selection and the reader do not change. Once the sidebar is focused, a click selects the row (and previews a file, or toggles a folder). This amends "a click focuses the pane under the pointer", whose row actions now need the sidebar focused first.
- `Ctrl+/` or a click on the `»` mark that shows the sidebar also focuses it (the mark click added by the owner on 2026-11-27).

Consequences:

- (positive) Browsing shows each file without a key press; reading a file is one Enter away; a stray click on the list never replaces the document being read.
- (negative) Moving through a folder of large files reads each one (bounded by the debounce); a click on the list from the reader needs a second click to act.

Alternatives considered:

- Enter keeps the focus in the sidebar (the superseded record) — rejected by the owner.
- A first click that also moves the selection — rejected by the owner.

### Approved deviation: `[` and `]` jump in the sidebar and the reader

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter `[` and `]` step hunks on the changes screen (`scouter:src/app/app.ts`, diff keys) and do nothing while browsing.

Decision: while browsing, `]` moves the sidebar selection down by `sidebar_jump` rows (default 2) and `[` up; in the reader `]` scrolls down by `reader_jump` lines (default 5) and `[` up. Both values come from `settings.json`. On the changes screen `[`/`]` keep stepping hunks. Approved by the owner on 2026-11-27.

Consequences:

- (positive) A middle step between one row and a page.
- (negative) `[`/`]` mean different things on the two screens.

### Decision: a read-only `settings.json` with its keys

Superseded in part by "fmc writes its settings.json, atomically" (plan-00015, D1): the read, the keys, and the notices below stand; the "never writes the file" part does not.

Context: auto-preview and the `[`/`]` steps must be configurable (owner, 2026-11-27); RI-9 planned `~/.config/fmc/settings.json`.

Decision: fmc reads `~/.config/fmc/settings.json` (under `$XDG_CONFIG_HOME/fmc/` when set) once at start. Keys: `auto_preview` (bool, default `true`), `sidebar_jump` (positive integer, default 2), `reader_jump` (positive integer, default 5). A missing file means the defaults. A file that fails to parse, or a key with a wrong type or a value below 1, is not applied: fmc keeps the defaults for the bad keys and shows a notice once. Unknown keys are ignored. fmc never writes the file in this step; saving UI state and the theme override stay in RI-9. Crate: `serde_json` only (the parse reads a `Value`; `serde` derive, also approved, is not needed). Approved by the owner on 2026-11-27.

### fmc writes its settings.json, atomically, and never over text it cannot read

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`. Scouter has no configuration file (`scouter:docs/decision/0001-read-only-and-minimal.md:7`), so this is a post-parity deviation, approved by the owner on 2026-11-27 (plan-00015, D1 (a)). RI-9 asks for saved settings, and the Settings page (plan-00015 phase 3) edits them; the read-only rule for fmc's own settings (the record above) is amended to allow that one file.

Context: a save must never lose the file the owner keeps. A hand-edited file may hold keys fmc does not know, a dotfile manager may link it, and a crash can happen mid-write. `serde_json` keeps no file order (no `preserve_order`, `Cargo.toml`).

Decision: fmc's own config is written through `services/mod.rs` `save_atomic` only: by `services/settings.rs` `update` on the Settings page's worker (`app/settings.rs`), whose text is `settings::merged` over the file as it is now (A2), and, at start, for the schema file (plan-00016, below). `merged` refuses text that is not a JSON object and keeps every key the change does not name. `save_atomic` writes a temp file beside the target with `create_new`, calls `sync_all`, and renames it over the target, so a crash leaves the old file or the new one; a failed write removes its own temp file and nothing else. A link is written through to its target, and the link stays (D14); a new file takes the old file's mode. Keys are sorted on each save (A3), which the record names so a diff of a saved file is not read as a change of meaning. Themes and the keymap stay read-only (plan-00015 D1 (a)).

Consequences:

- (positive) A save never truncates the file before the new bytes exist, and never replaces a file with an unreadable one; a hand edit made after start is kept, since the save re-reads the file.
- (positive) The write path is a plain function with tests in temporary folders (`services/settings_tests.rs`: a missing file, a link, a read-only folder); no test touches `~/.config/fmc`.
- (negative) A save drops the file's key order and any formatting it had; a commented file is refused by the parser, so comments cannot be lost to a save.
- (negative) A dangling link is an error, not a new file (`fs::canonicalize` on the link fails).

Alternatives considered:

- `fs::write` — rejected: it truncates the file before the new bytes exist, so a crash loses it.
- `tempfile::persist` — rejected: `tempfile` is a dev dependency (`Cargo.toml`), and production code would need the owner's approval (plan-00015, D15).
- Writing the whole in-memory `Settings` — rejected: it drops unknown keys and the hand edits made after start.
- Enabling `preserve_order` for the key order — rejected: a new feature on a pinned dependency, for a cosmetic gain.
- Writing the whole config folder, so the page could also write theme and keymap files — rejected: the owner chose D1 (a); a file the owner did not name would be written.

### Approved deviation: the Settings page edits settings.json on Ctrl+, and saves each change at once

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter has no configuration and no settings page (`scouter:docs/decision/0001-read-only-and-minimal.md:7`, "no configuration file"). RI-9 asks for saved settings, and the owner asked for a page that edits them (2026-11-27, plan-00015).

Decision: `Ctrl+,` opens the Settings page over the content area (`app/settings.rs`, drawn by `ui/settings.rs`), and in the compact tier it is a page of the stack (`Page::Settings`). The page edits eight keys: `auto_preview`, `sidebar_jump`, `reader_jump`, `git_gutter`, `find_mode`, `theme_mode`, `dark_theme`, and `light_theme` (plan-00015, D2 (a)), and fifteen after the record "The settings file takes nine more keys" (plan-00026, D10); `file_associations` is not on it. Each row is fmc's own, drawn like a tree row with a value column, not OpenTUI's `Select` (A6). Enter or Space changes a row: a setting flips, a choice steps to its next value, and a number opens the existing dialog's field, where a whole number in the row's range is typed and the dialog names the range (D4 (a), D5 (a)). Left and Right (`h`, `l`) step a choice back and forward (plan-00015, A19). A choice stops at its ends and does not wrap (`fmc::settings::Settings::step`).

Each change applies to the running app at once, and saves at once: the worker re-reads `settings.json`, sets the changed keys with `settings::merged` (A2), and writes the file with `services::save_atomic` (A1, D14). After start, the UI thread never reads or writes the file. One write is in flight at a time, and a change made during a write waits for the next batch, so two saves never race (plan-00015, A20). A refused or failed save takes back its changes and the queued ones, last first, and the footer says why. A file that does not parse is refused and keeps its bytes (D13, A2). A hand edit made while fmc runs applies on the next start, and the page's save re-reads the file, so it keeps that edit too (D13 (a)). A save writes the keys sorted (A3). The UI state RI-9 also names is saved in its own file, `meta/state.json`, not here ("Approved deviation: fmc remembers its UI state in meta/state.json"); the settings file keeps no UI state.

While the page is open it takes every key, except Ctrl+q and Ctrl+c, and it takes the clicks too: the catcher a dialog uses covers the screen, so the panes beneath do not act (plan-00015, A21). Ctrl+, is the only key for the page (D12, owner): a plain `,` is unbound on every page and `:settings` is not added. Only the kitty keyboard protocol sends `Ctrl+,` (`opentui-0.9.9/src/host.rs:147`, `input-parser.zig:1269-1300`), so a terminal without it has no route to the page; the owner accepted that.

Consequences:

- (positive) A row shows the word the file uses, and a change applies and saves at once; a save the file refuses leaves the file as it was.
- (positive) The rows, their steps, and their ends are pure and tested (`settings_tests.rs`); the keys and the saves are tested through `TestApp` in a temporary config folder (`app/settings_tests.rs`).
- (negative) A save sorts the keys and drops comments (A3, D10), so a hand-ordered file is reordered by its first save.
- (negative) A terminal without the kitty keyboard protocol cannot open the page.

Alternatives considered:

- A dialog-sized overlay built on the menu (D4 (b)) — rejected: the menu closes on a pick, so a value could not stay on screen, and eight rows with a value and a help line do not fit its 16-row limit.
- A Save row at the end (D5 (c)), or preview on move with Esc to revert and Enter to save (D5 (b)) — rejected: each needs a revert path for every row, and a theme could not preview until saved.
- A `:settings` command and a plain `,` (D12) — rejected by the owner, who chose `Ctrl+,` only.
- A watcher that re-reads the file (D13 (c)) — rejected: RI-8 is parked; a restart applies a hand edit.

### Approved deviation: fmc remembers its UI state in meta/state.json

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Superseded in part (plan-00026, 2026-11-29, by the records "fmc remembers the UI state for each browsed folder", "A save takes one lock and writes only the keys it changed", "At most 50 folders are remembered, and the state file is owner-only", and "The old flat state file reads as empty"): the values are kept per folder under `roots`; a save locks the `meta` folder, re-reads the file, and writes only the keys it changed; and a folder the user has not flipped takes `find_mode` from `settings.json`. The rules below stand for the rest.

Context: Scouter keeps the sidebar's width and the reader's wrap in memory and writes no state (`scouter:src/app/app.ts:73`, `scouter:src/explorer/sidebar-resizer.ts:10`, `scouter:docs/decision/0001-read-only-and-minimal.md:7`). RI-9 asked for saved settings, and the owner named the UI state to keep (plan-00020, 2026-11-28).

Decision: fmc keeps seven values across runs in `meta/state.json` in its config folder, beside the schema: the sidebar's width (`sidebar_width`), the reader's wrap (`wrap`), the changes screen's split, wide context, and all files (`diff_split`, `diff_wide`, `diff_all_files`), the dotfiles (`dotfiles`), and the finder's matching (`find_mode`). The rules:

- The sidebar's manual visibility is not saved. `fmc::layout::Visibility` returns it to automatic at each document open or close and at each 80-column crossing, so a saved choice would be undone by the first open.
- The changes screen's folds stay unsaved: they belong to a diff.
- The finder's matching: the state wins over `find_mode` in `settings.json` once the file holds one, and the setting seeds a fresh state. A `Ctrl+F` flip and a change on the Settings page are both saved. A flip never writes `settings.json`.
- Dotfiles survive `-`: a new tree takes the session's choice.
- The file is written about a second after the last change, atomically through `save_atomic`, on a worker. A write still waiting at quit is made before the process ends. A failed write is one footer notice per run.
- The file is read forgivingly. A missing file, a file that does not parse, and a bad value each read as the default for that key, with no notice; the next write replaces the file, and unknown keys are dropped. The file has no schema, since the owner does not edit it.
- No toggle writes the file itself: `app/remember.rs` compares the model's values at each paint.

Rejected: `$XDG_STATE_HOME/fmc/state.json` (the owner chose the config folder, where `settings.json` is); keys in `settings.json` (a toggle would rewrite and re-sort the owner's hand-written file); saving on quit only (a crash would lose the whole session's choices); saving the sidebar's visibility (it would show for one screen, then reset).

Consequences:

- (positive) The layout, wrap, changes view options, dotfiles, and finder matching hold across runs, as the owner asked.
- (negative) fmc writes one more file of its own, so the writes rule (`rules.md`, "Writes", and `AGENTS.md`) grows by it.
- (negative) Once the state holds a `find_mode`, a hand edit of it in `settings.json` does not apply until the state is removed.

Approved by the owner on 2026-11-28 (plan-00020, D1 to D6). The file's reading and failure rules (D7) are the agent's, and they stand.

### Approved deviation: fmc writes a JSON Schema of settings.json to meta/config.schema.json at start

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`. Scouter has no configuration file and ships no schema (`scouter:docs/decision/0001-read-only-and-minimal.md:9`, "no configuration file"), so the file and its schema are fmc's own. The owner asked for the schema on 2026-11-28 (plan-00016).

Context: an editor completes and checks `settings.json` only when it knows the file's schema, and `parse` silently ignores a misspelt key (`src/settings.rs`, the unknown keys are skipped). The owner named the path `~/.config/fmc/meta/config.schema.json`, so fmc checks or writes it at each start.

Decision:

- The start write is `<config folder>/meta/config.schema.json` and nothing else (plan-00016 D1). fmc owns the file and its `meta/` folder, so a hand edit is overwritten at the next start. Rejected: `settings.schema.json` beside `settings.json`, since the owner named the path.
- The schema is built in code, `settings::schema()` (`src/settings.rs`), from `Row::ALL` and their help lines, `Settings::default()`, and the name lists `Matching::ALL`, `ModeChoice::ALL`, `Language::names()`, and `slot_ids` (D2). Rejected: a checked-in `config.schema.json` read by `include_str!`, which needs a sync test for every enum; `schemars`, a new dependency that needs `Settings` to derive serde (`rules.md`, "Dependencies").
- The draft is JSON Schema draft-07, with no `$id` (D3). The languageservice reads that draft (`vscode-json-languageservice` `src/parser/jsonParser.ts:216`, with `normalizeId` at `:193-203`). Rejected: 2020-12, which no feature here needs.
- The schema is strict on keys: `additionalProperties: false`, with `$schema` a string property (D4), so a key the parser would ignore is flagged. A theme key is `anyOf` the slot's bundled ids and `default`, or any string, so a user's theme in `themes/` stays valid (A13). Rejected: `additionalProperties: true`, which loses the typo check.
- `ensure_schema` compares the bytes. It writes when the file is missing, unreadable, or different, and writes nothing when it is equal, so the mtime holds (D5). Rejected: a write at every start, which churns the mtime for dotfile managers.
- The write is `services::save_atomic` (`services/mod.rs`, moved from `services/settings.rs` `save`), so a link is written through and a failed write removes its temp file (D6).
- The check runs for `Command::Open` only, after the terminal check and before `app::run` (D7). `--help`, `--version`, and a refused start write nothing (`tests/cli.rs`).
- The Settings page's save adds `"$schema": "./meta/config.schema.json"` to a file that has none, and keeps a `$schema` the owner wrote (`settings::merged`, `SCHEMA_LINK`; O1 (b), the owner's choice of 2026-11-28). Rejected: O1 (a), the owner adds the line by hand.
- Amended by the owner on 2026-11-28 (O1 (c) added to (b)): an existing `settings.json` without `$schema` would never get the link until a Settings save. At start, `services/settings.rs` `link_schema` inserts `"$schema"` as the first key through `settings::linked`, a text insert that keeps every other byte (values, order, layout), and writes only when the result parses to the file's object plus the key. A missing file, a file that does not parse, and a file with its own `$schema` are left alone; a failed write is a footer notice. Rejected: `merged` at start, which sorts the keys and reformats the owner's file.
- A failed schema write is a footer notice in the startup chain, shown at each start until the write works (O2 (a), the owner's choice). Rejected: O2 (b), a silent failure, which leaves the owner with no completion and no reason.

The path is relative to `settings.json`, and the editors resolve it there. The languageservice resolves a relative `$schema` against the document (`vscode-json-languageservice` `src/services/jsonSchemaService.ts:1367-1372`). Its VS Code host resolves against the document's folder (`microsoft/vscode` `extensions/json-language-features/server/src/jsonServer.ts:67-70`), and Zed's JSON server, `vscode-langservers-extracted` 4.10.0 (`zed-industries/zed` `crates/languages/src/json.rs:41,146`), does the same (`lib/json-language-server/jsonServer.js:115-118`). A completion check in a real editor is the owner's (plan-00016, Owner check).

Consequences:

- (positive) An editor completes the keys, the enum values, and the slot's theme ids, and flags a misspelt key or a value of the wrong type.
- (positive) A key or a name cannot drift from the parser unnoticed: `settings_tests.rs` checks each key against `schema()`, and each name round-trips through `named`.
- (negative) A start with a schema that differs rewrites `meta/config.schema.json`, so a hand edit of it is lost.
- (negative) A save adds a `$schema` line to a file that had none, and the save sorts the keys (A3).
- (negative) The first start after this change writes the owner's `settings.json` once, to insert the `$schema` line.
- (negative) A read-only config folder shows a footer notice at each start until the owner fixes it.

### Approved deviation: fmc offers a theme catalog, chosen in settings.json

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter has one fixed pair of palettes, dark and light, and the terminal alone picks between them (`scouter:src/ui/theme.ts:115-127`, `palettes: { dark, light }` and `setThemeMode`; `scouter:src/app/app.ts:202`, `setThemeMode(mode)` from the terminal's reading). RI-10 asked for a catalog, and the owner asked for the choice to live in `settings.json` (plan-00015, phase 2).

Decision (owner, 2026-11-27, plan-00015 D6, D7, D8, D9, D10; agent picks A4, A7, A9, A13 to A16):

- `theme_mode` is `auto` (the default), `dark`, or `light`; `dark_theme` and `light_theme` name a catalog id for each slot (default `default`). `auto` follows the terminal and uses the id of the mode it found (D6 a).
- The catalog is 16 bundled themes, bjarneo/editor's (MIT), as JSON in `src/theme/catalog/`. A user theme is `$XDG_CONFIG_HOME/fmc/themes/<id>.json`, read once at start; a user file with a bundled id replaces that theme (D7 a).
- A theme file is strict JSON with `mode`, an optional `name`, and bjarneo's 24 colour roles (D8 b, D10 a). fmc maps 18 roles to its tokens and derives 11 by the fixed mixes of `catalog.rs` (A9); bjarneo's `bg2`, `vis`, `cmd`, `ty`, `mac`, and `prop` are read and checked, and not mapped.
- The id `default` is Scouter's pair: `DARK` in a dark slot and `LIGHT` in a light slot (A13). An id used in the other slot, or an unknown id, keeps `default` and adds a notice that names the key.
- The page background is the terminal's background tinted 2.5%, as before (D9 a), when the chosen palette has the terminal's mode. A forced mode that differs from the terminal uses the palette's `fallback-background` (A14).
- The palette fields are `Hex` values of seven bytes, which are `Copy` (A15). This replaces the `Cow` of A5, which would have cloned at each of about 280 reads.
- Contrast: the thresholds of `theme_tests.rs` are unchanged. Twelve bundled themes fall short of 7:1 on a tint or a match pair, and tokyo-night-day is also short of 4.5:1 on three of its tints. Each short pair is listed in `theme_tests.rs` (`SHORT`), and the owner's decision on them is open (plan-00015, A16).

Consequences:

- (positive) The default looks as before: `DARK` and `LIGHT` keep their values, and `design_md_lists_the_same_colors` still pins them to `DESIGN.md`.
- (positive) A theme is one file; the bundled and the user files go through one parser, so the bundled files test it, and a bad file is skipped with a notice that names it.
- (positive) The palette and the segments own their colours, with no leak and no allocation per read.
- (negative) A theme is read once at start, so a change needs a restart, as every key does.
- (negative) Eleven values are fmc's formulas, not the theme author's, and they are not in the source files.
- (negative) Most bundled themes meet the contrast of Scouter's palettes on text, but not all of them meet it on the selection, the tints, and the match colours (above).

Alternatives considered:

- `Box::leak` for a user theme's strings — rejected: a shortcut with no limit, and it hides the lifetime (plan-00015, A5).
- `Arc<Palette>` with `String` fields — rejected: it rewrites `DARK` and `LIGHT`, which `theme_tests.rs` pins to `DESIGN.md`.
- `Cow<'static, str>` palette fields — rejected for A15: every palette read would clone or borrow a `Cow`, about 280 sites, where `Hex` is copied.
- One `theme` id, and the theme's own mode decides — rejected (D6 b): a dark terminal could not pair a dark and a light theme.
- A theme file that names its own id — rejected: the file name is the id, so a file cannot disagree with its name.

### Approved deviation: `:q` quits, as in Neovim

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter quits with `q` or `Ctrl+c`; fmc moved quitting to `Ctrl+q` (record above). `:` is unbound in both.

Decision: `:` outside a prompt opens a one-line command prompt in the footer, Neovim style. `q`, `q!`, `qa`, `qa!`, and `quit` quit on Enter; `Esc` or an empty Enter cancels; anything else shows `Not a command: <text>`. No other commands in this step. `Ctrl+q` and `Ctrl+c` still quit. Approved by the owner on 2026-11-27 (the prompt shape is the agent's pick, open to change).

Consequences:

- (positive) Neovim muscle memory quits fmc.
- (negative) A new prompt mode; `:` is no longer free for another binding.

### Approved deviation: a phone layout below 80 columns

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the owner runs fmc in Rex on a phone (narrow terminal, touch: a tap is a left click, a swipe is the wheel, keys like Esc and Ctrl are hard to type). The phone audit (`audit/audit-00002-mobile.md`, proposals P1 to P8) found a one-cell `»` target, a 12–17 cell sidebar below 56 columns, keyboard-only actions, cut names, and a clipped welcome. Scouter has no narrow-terminal layout.

Decision (owner, 2026-11-27). Everything here applies only below 80 columns, so the layout at 80 columns and wider stays Scouter's (plus the earlier records), except P7:

- P1: while the sidebar is hidden, a tap anywhere on the reader's header row shows it (and focuses it, as the `»` mark does). The `»` mark stays.
- P3: below 60 columns the shown sidebar is a full-width drawer over the reader. Opening a file (Enter or a tap on a file) closes the drawer and shows the reader; `Ctrl+/` or a tap on the header row toggles it. This amends "the sidebar hides below 80 columns" for widths below 60. Amended by the owner on 2026-11-27: below 60 columns the welcome screen shows full width with the list hidden (overriding, for these widths only, the rule that the welcome keeps the sidebar); a header tap opens the list as the drawer and a second tap hides it. While the drawer covers the reader, auto-preview does not run (the reader is not visible, and a preview would close the drawer); a tap or Enter on a file opens it and closes the drawer. The duplicate `[ ]` row in the key list is removed (agent decision: a bug in fmc's own key list, not a Scouter screen).
- P2: footer hints are tappable: a tap runs the hint's action (`Esc close`, `? help`, `/ find`, `Tab`, `d changes`, `q close`, …). `Ctrl+q` stays keyboard-only.
- P4: rows that show a path (finder results, change list) show the file name first and the folder dimmed after it.
- P6: footer hints are fitted in a fixed priority order per screen, so the hint that leaves the current state (`Esc`, `^/ sidebar`, `q`) stays.
- P5: below about 50 columns the welcome drops its card and wraps its lines instead of cutting them.
- P8: while a text selection exists, the footer shows a tappable `Copy` hint that does what `y` does.

Consequences:

- (positive) fmc is usable by touch on a phone; no action needs a hard-to-type key except quitting.
- (negative) Narrow layouts have their own rules and tests; the footer gains click handling.

Amended by the owner on 2026-11-27 (screenshot from a phone): the one-cell `»` mark is not accessible by touch. Below 80 columns, while the list is hidden, the reader's header shows a button to the left of its title, drawn as a filled box like a web menu button (`≡`); a tap shows the list and focuses it. While the drawer is open, its header shows the same box with `✕` to the left of its title; a tap hides it. The `»` mark is not drawn below 80 columns. The tappable `^/ sidebar` footer hint stays as a second target near the thumb. The welcome text names the button while the list is hidden (`Tap ≡ to browse files.`), and its key and reading lines break at the ` · ` instead of mid-phrase. At 80 columns and wider the marks stay as they are: `«` left of the sidebar's top-right corner, `»` on the reader's top-left corner.

Implementation notes (agent, 2026-11-27, under the amendment above; each is a sub-decision, not a new deviation). The box is the palette's pill pair, `accent` behind and `accent_ink` on it (bold), not the `accent_soft` behind `text` the amendment suggested: `text` (`#d4d8de`) on `accent_soft` (`#c7d2fe`) is near-invisible in the dark palette, and `accent_soft` (`#4338ca`) behind `text` (`#1f2328`) is dark on dark in the light one. The menu glyph is `≡` (U+2261), not `☰` (U+2630): opentui's Unicode width method measures `☰` two cells wide (`text_width`), which would widen the box; `≡` and `✕` (U+2715) measure one cell. The close box shows below 80 columns while the list shows and can hide, so a drawer below 60 and a list beside a document from 60 to 79; the welcome's list at 60 to 79 cannot hide, so it has no box. The marks `«` and `»` are not drawn below 80, which also covers `«` that the amendment does not name, since the boxes are the touch targets. The welcome's closing line breaks at its ` · ` below 80 columns, and the separator is dropped at the break.

### Approved deviation: a diff header folds on release, not on press

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter folds a diff file on a press on its header (`scouter:src/diff/diff-blocks.ts:468`). On a phone a swipe that starts on a header folds it.

Decision: a header folds when the button is released over the same header without the pointer having moved; a drag or swipe that starts on a header does not fold. Applies at every width. Approved by the owner on 2026-11-27 (audit-00002 P7).

Consequences:

- (positive) Scrolling by touch no longer folds files by accident.
- (negative) A click folds on release instead of on press, a small timing difference from Scouter.

### Approved deviation: a diff fits the pane when its lines do

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's unified diff is wider than the pane by its gutter, whatever its lines are. The line numbers and the sign sit in a row with the code view, which takes `width: "100%"` (`@opentui/core` 0.9.9, `index.node.js:6290` the row, `:7267` the code view, `:7451` the unified side). The stack is as wide as its widest visible block (`scouter:src/diff/diff-blocks.ts:148-165`, `:400` the block's `minWidth: "100%"`, `:464-470` the header, `:544` the unwrapped content width `auto`). Checked live on 2026-11-28 at 220x50 and 80x24, Scouter 434d000 with `@opentui/core` 0.9.9, on a diff of 125-column lines: at pan 0 the header reads `−8` at the edge with no stat bar; after `l` the bar shows and the gutter is out of view. A diff of short lines still pans by the gutter.

Decision: the stacked body is as wide as the pane, or as wide as the widest line of its unfolded diffs when that line is wider. A line's need is the line-number digits, the gutter's four cells (the sign column included), and the line's text after its sign, in display columns; a tab counts as four. A folded diff and a notice do not widen the stack, and a wrapped body is pane-wide. The split view takes the same width as the unified view. A pan reveals only what the widest line overflows. Approved by the owner on 2026-11-28.

Consequences:

- (positive) A diff whose lines fit has no sideways overflow: its header's counts and stat bar sit at the pane's edge at pan 0, and `h` and `l` do nothing.
- (negative) While a line overflows the pane, the header is as wide as the stack, so its counts and stat bar sit past the pane edge until a pan reveals them, as in Scouter. In split view a long line gives each side half of the wider stack.
- (negative) A tab counts as four columns, not as the native tab stop.

### Approved deviation: the line-number gutter stays put when the reader pans

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's code view wraps the text in a `LineNumberRenderable` (`scouter:src/reader/code-view.ts:121`) inside the reader's `ScrollBoxRenderable` with `scrollX: true` (`src/app/reader-pane.ts:31-48`), so a horizontal pan (`h`/`l`, a sideways wheel) moves the line numbers out of view with the text. fmc matched that.

Decision: the gutter is sticky: a horizontal pan moves only the text, and the line numbers stay in their column, as in common editors. Vertical scrolling is unchanged. Applies to every view with a line-number gutter (the code view, Markdown source, the finder preview if it shows numbers). Approved by the owner on 2026-11-27.

Consequences:

- (positive) The line number of every visible row stays readable while panning long lines.
- (negative) The pan range no longer includes the gutter; a capture after `l` differs from Scouter's.

### Approved deviation: the reader shows git change signs in a strip left of the line numbers

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's code view draws line numbers only. Its gutter is one `LineNumberRenderable` with no signs, and the file makes no git call (`scouter:src/reader/code-view.ts:121-131`; the plan cited 99-108, which holds the fields). Scouter shows a change only on the changes screen (`src/diff/`), so the open file's changes are not visible in place.

Decision: the owner approved (2026-11-27, plan-00008, O1 to O3) a one-column strip left of the line numbers in the text view. A `▎` in `added` (green) marks an added line, a `▎` in `modified` (yellow) a changed line, a `▁` in `removed` (red) the line above a deletion, and a `▔` on line 1 a deletion above it. The base is the changes screen's (HEAD, staged and unstaged together), so the strip and `d` agree. `git_gutter` (bool, default `true`) in `settings.json` turns it off. Inside a repository the strip shows for every text file, with or without changes. Outside a repository, or with the setting off, the reader is as Scouter draws it.

Agent decisions within that approval (`plan-00008`, D1 to D7):

- D1: the strip is reserved by a blank sign on line 1 (`ui/reader.rs` `draw_signs`), so the numbers do not move as signs come and go. "Inside a repository" is the tree's marks (`app/tree.rs`, `m.in_repo`).
- D2: the classes come from a `-U0` patch (`src/diff/signs.rs`). The first new lines of a hunk are modified, as many as the old side had, and the rest are added; a hunk with no new lines marks the line above, or line 1 with `▔`; an untracked file is all added. A renamed file diffs from its old path, found by the listing's rename detection, so a pure rename has no signs, as `d` shows it (`services/git.rs` `file_signs`).
- D3: the text view only. The finder's preview and rendered Markdown, images, binaries, and the changes screen draw no signs. Auto-preview's reader does.
- D4 (refined): the sign job runs when a text is shown and on each browse tick (2 s to 30 s), not only when the file reloads or the change stamp moves. A commit that keeps some of the file's edits leaves its mark at `M`, so the marks cannot show that the signs moved (checked live: after a partial commit only the uncommitted line kept its sign). The job is a `-U0` diff of one file plus an untracked check: about 45 ms on fmc's repository, against about 60 ms for the marks job the same tick runs, and it runs on a worker. An answer is applied only to the showing it was asked for: `Shown::Text.serial` counts showings, and a reload keeps its showing, so the next tick brings the reloaded file's signs (`app/gutter.rs` `apply`). The plan keyed the answer by a reload generation; the showing serial covers the same case with one counter.
- D5: a git failure, or a file outside a repository, clears the signs with no notice.
- D6 (accepted): `LineSign::before` adds one column to the gutter's width (`opentui-0.9.9/src/widget/line_numbers.rs:95-106`). Live at 70 columns, the first digit of line 1 moved from column 3 to column 4 inside a repository.
- D7: every tier shows the strip. Live: 49 columns (compact), 70 (medium), and 100 (wide).

Consequences:

- (positive) A change shows where it is read, and against the base the changes screen uses.
- (negative) A text file in a repository is one column narrower in its text, so a capture taken there differs from Scouter's by one column. Outside a repository and with the setting off, the captures are byte-identical to v0.3.4 for the 80 by 24 case checked live.
- (negative) Each open text costs one more git job per browse tick, about 45 ms on a worker.

Alternatives considered:

- Signs from the changes listing, with each file's patch read once per listing — rejected: an unchanged file has no entry, and the listing stops at 1000 changes.
- Refresh only on a reload or a change in the marks — rejected by D4: a partial commit moves the signs and leaves the marks as they were.
- A strip only while the file has changes — rejected by D1: the numbers would move as the file is edited.

### Decision: three layout tiers, and a phone-native compact tier

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context (2026-11-27): on a real phone (about 49 columns) touch navigation did not work, and the drawer, the filled `≡`/`✕` boxes glued to the title, the two-row footer, the panel borders, and three overlapping ways to toggle the list made the UI clunky (owner screenshots). The owner delegated the redesign ("go wild, no confirmation needed; document every decision and why"). This record supersedes, below 60 columns, the drawer, the header-row tap, the menu and close boxes, the full-width welcome, and the tappable footer hints of "a phone layout below 80 columns" and its amendments; the parts not named here stay.

Decision (agent, on the owner's delegation, 2026-11-27):

1. **Three tiers by terminal width:** compact below 60, medium 60–79, wide 80 and over. Why: each range has a different binding constraint (finger and thumb below 60, column budget at 60–79, Scouter parity at 80+); one set of rules stretched across all three is what made the phone UI clunky.
2. **Wide (80+) stays Scouter plus the earlier records.** Why: parity is the product's base; the owner's desktop complaints were about behaviour already fixed (auto-preview, Enter), not layout.
3. **Compact is a navigation stack, not a drawer.** Two full-screen pages: Files and Reader (plus the existing Changes, Keys, and Find pages). Opening a file pushes Reader; Back returns to Files with the selection and scroll kept. Why: this is how every phone file browser works (iOS Files, Android Files); a drawer over a reader only makes sense when the reader is visible beside it, which it is not at 40–59 columns.
4. **Compact starts on Files, with no welcome card.** Why: on a phone the first useful screen is the list; the welcome card was telling the user to tap something to get to it.
5. **Compact drops the panel border and the header rule.** Chrome becomes one top bar and one bottom bar (2 rows instead of 6, 0 border columns instead of 2). Why: at 49x40 the border, the header rule, and the two-row footer took 6 of 40 rows and 2 of 49 columns; content is what a phone screen is for. Superseded in part by plan-00007 (owner, 2026-11-27): compact draws the border and the two-row header too (the record below).
6. **Top bar:** left, a text back button `‹ Files` on Reader-like pages (the folder name on Files); centre-left, the page title (the file name); right, the existing quiet tag (`files`, `read-only`). Plain text in the accent colour with a space after it, no filled box. Why: the filled box glued to the title read as a rendering glitch; a text back button is the platform idiom and needs no glyph-width tricks. Superseded in part by plan-00007: the back text is a lone `‹`, and the page name is dropped.
7. **Bottom bar:** one row of equal-width segments, each a word, no key glyphs: Files page `Find · Changes · Keys`; Reader page `Back · Search · Keys`; Changes page `Back · All/One · Split`; a prompt (find, search, `:`) replaces the bar while open, with `Cancel` as the first segment. Why: equal segments make every target at least 12 columns wide at 40 columns, thumbs live at the bottom, and words beat `^/` and `?` glyphs for people who are not using a keyboard. The mode pill and the path line go; the top bar carries the location.
8. **Touch rules in every tier:** a row acts on release when the pointer did not move (as the fold rule already does), so a swipe never opens or toggles; a tap on a file opens it (compact: pushes Reader; medium and wide: as today); swipes scroll the pane under them; the whole row is the target. Why: a finger lands, drifts, and lifts; acting on press turns every scroll attempt into an accidental open.
9. **Compact turns auto-preview off.** Why: the reader is not on screen while the list is; a preview there is wasted work.
10. **Medium (60–79) keeps the sidebar-plus-reader split with auto-hide once a document opens (plan-00002 D1), but the toggle becomes a text chevron in the header:** `‹` at the start of the list's title hides it, `›` at the start of the reader's title shows it, each followed by a space. The filled boxes and the border marks are not drawn there. Why: the same idea as the back button, at a size that fits a column budget instead of a thumb.
11. **Keys keep working everywhere** (`Ctrl+/`, `q`, `Esc`, `Tab`, `?`, `/`, `:q`), and in compact `q`/`Esc` mean Back. Why: Rex on a phone has a key bar; touch and keys must reach the same actions.
12. **Touch delivery is verified, not assumed.** A raw-input probe ran in a tab on the phone to see what Rex's phone client sends for a tap, a swipe, and a long-press; whatever it shows decides the event handling (for example, a tap that arrives only as a press without a release). Why: the owner reported that touch did nothing, and SGR clicks from the Mac never showed it.

Consequences:

- (positive) A phone gets a familiar two-page browser with large targets and almost all of its rows for content; the desktop is unchanged at 80+.
- (negative) Compact is a third layout to test; the welcome card and the path line are not shown below 60 columns.

Agent decisions (plan-00005, taken under the owner's delegation; each is reversible and listed here with its reason):

- Phase 1, `DRAWER` is renamed `COMPACT`: agent decision: the constant is the compact edge in the new design, and the drawer it named goes in phase 2 — why: one name per edge, and a name for a removed feature would mislead.
- Phase 1, the row click reuses the header fold's tracker, renamed `Click`: agent decision: one rule for every click (a press and a release at one cell, no drag between) — why: a second tracker would drift from the fold rule and need its own tests.
- Phase 1, the press still focuses the list at once; only the row's action waits for the release: agent decision: focus feedback stays immediate, and the release is what a swipe must not trigger — why: record 8 names the action, not the focus.
- Phase 2, the page stack follows the screens at each paint instead of being pushed at each open: agent decision: Find, Changes, and Keys open and close with their screens, and Reader follows the focus in the reader — why: a file, a key page, a finder, and a change can each open from several places, and one reconciliation keeps the stack in step with the state that draws it. `Pages` keeps each page in place while it is open.
- Phase 2, the compact tier sets the focus from the top page: agent decision: the reader and the key page take the focus, and the list pages hold it with the list — why: the keys and the focus already mean "the reader is on screen" (the keys scroll the reader only while it holds the focus, and move the list only while the list holds it), so a page and its focus cannot disagree.
- Phase 2, `q` and `Esc` go back a page in compact, and `q` on the list page keeps its wide meaning (it closes the open document): agent decision: Back keeps the document open, so the next tap on a file or the next `Enter` shows it again; the list page has nothing to go back to — why: record 11 names `q` and `Esc` as Back, and closing the document there would lose the place without a reason.
- Phase 2, a binary file opens the reader page in compact: agent decision: the compact tier moves the focus to the reader for a binary's notice, where Scouter keeps it on the list — why: a tap that showed nothing would read as a broken tap, and the notice is the page's only content. Medium and wide keep Scouter's focus.
- Phase 2, the startup file opens the reader page as a tapped file does: agent decision: the owner's "start on Files" applies to a start with no file argument; a file named on the command line opens as Scouter opens it — why: the user asked for that file by name.
- Phase 2, Tab and `Ctrl+/` switch between the list and the reader in compact: agent decision: `Tab` already moves the focus between them, and `Ctrl+/` (the sidebar key) takes the same step, so both keys keep working (record 11) — why: a second meaning for `Ctrl+/` in compact is simpler than a hidden key that does nothing.
- Phase 2, the welcome screen's narrow wrap, its menu prompt, and `NARROW_WELCOME` are removed: agent decision: the welcome is not drawn below 60 columns, and the menu prompt only named the drawer — why: a deleted screen's text is dead code, and the medium tier's welcome always shows its list.
- Phase 2, the welcome card at 60 to 79 columns wraps its text beside the 28-column list: an open observation, not changed in this phase: the card's lines are cut or wrapped in the medium tier, as before the plan — why: the medium tier is phase 4's; the owner decides whether the card drops below a width.
- Phase 3, the bottom bar's Changes labels show the scope on screen: `All` while every file shows, `One` while one file shows, and `a` toggles it: agent decision: the label names the state, as the footer's pill does, and the tap runs the key — why: D3 names `All/One` without saying which half is shown, and the state is what a reader needs to read the diff.
- Phase 3, `Copy` takes the Reader bar's middle cell while text is selected: agent decision: the bar keeps P8's tappable copy on a phone, and the search key is one tap away again when the selection is cleared — why: a selection cannot be copied on a phone without a tap, and the plan's bar has no other slot for it.
- Phase 3, a prompt's bar is `Cancel` in the first cell and then the prompt's own text: agent decision: D3 says `Cancel`, then the prompt, so the text stays in the bar where a thumb reads it, and the cell's tap presses `Esc` — why: a segment per prompt key would hide the query the user is typing.
- Phase 3, the back text is followed by two columns, not one: agent decision: one column ran `‹ Files` into the title (`‹ Files README.md`) — why: a gap that reads as a separator, not as one phrase. The spec said a space; this is a visible change of width, and the owner can set it back.
- Phase 3, the back text names the page Back returns to, so the key page over a document reads `‹ Reader`: agent decision: Back goes to that page, and the label says where — why: a fixed `‹ Files` would name a page Back does not reach. Superseded by plan-00007: the back chevron names no page; Back still goes to the page under the top.
- Phase 3, the reader's position (`Top`, `37%`) and the file's path leave the compact footer: agent decision: record 7 removes the path line, and the bar has no room for the position beside its words; the scrollbar still shows where the reader is — why: a second line of facts would bring back the two-row footer the record removes.
- Phase 3, the finder's bar in compact is one row with no rule, as the pane headers are: agent decision: the finder's bar takes the header's place (plan-00005, record 5), so its rows start on the same row as the list — why: the bar's second row was pushing the list below the list top the hit test assumes. Superseded by plan-00007: the finder bar is two rows with its hairline in every tier.
- Phase 4, the chevron and the compact back text share the header's lead cell, and each header has one press handler that acts by tier: agent decision: one cell holds one action at a time, so the handler asks the tier (Back in compact, a toggle in medium) rather than two handlers fighting for the press — why: a second handler on the same cell would stop or miss the press depending on the order of the two.
- Phase 4, a chevron shows only where its action works: `‹` on the list's header while a document is open and the list shows, `›` on the reader's header while the list is hidden, and none on the welcome screen — agent decision: a control that does nothing is a defect, and the welcome's list cannot hide (plan-00002, D7) — why: the chevron must read as a control the user can use.
- Phase 4, a tap on the header row no longer toggles the list at any width below 80 (plan-00004, P1 and P3 retired by record 10): agent decision: the chevron is the toggle, so a tap on a title does nothing — why: the owner's report named three ways to toggle the list as the clunky part, and a title tap that hides the list is one of them.
- Phase 4, the `«` and `»` marks are not drawn below 80 columns, as plan-00004 had them: no change in this phase — why: the plan's removal was already true, and the marks are the wide tier's controls only.
- Phase 5, the probe log (747 chunks, 1087 mouse events, 2026-11-27) shows the phone's touch as press and release pairs for a tap (43 taps, each a press and its release at one cell, none unpaired) and as wheel codes 64 and 65 for a swipe (five runs, 1001 events, no drag and no motion events, no long press): agent decision: the handler needs no change, because the release rule and the wheel scroll already match those bytes, and the commit pins them with tests built from the logged bytes (`app/mouse_tests.rs`) — why: a change to a handler that works would only add a second path to keep right. The owner checks the medium tier by hand (see the report).

Agent decisions after plan-00005 (2026-11-27, owner's delegation), answering the executor's open questions:

- The two-space gap after the back text stays: one space ran `‹ Files` into the title.
- The Changes bar shows the scope on screen (`All`/`One`); `Copy` takes the reader bar's middle cell while text is selected; the compact bars show no reader position (the scrollbar does). Each keeps the bar to words that describe what the user sees.
- Phase 5 keeps its `fix(input)` subject; history is not rewritten.
- The medium-tier chevron's tap target widens to the chevron, the gap, and the title text. Why: a one-cell target fails a finger in landscape, and the title is the next obvious thing to tap.
- The focus-first click rule ("a click in the sidebar while another pane is focused only focuses it") applies only in the wide tier. In compact and medium, the first tap on a row acts. Why: on touch there is no hover or visible focus to aim with, so a tap that does nothing reads as broken; that rule is the likely cause of "touch does nothing" on the phone, since the probe showed taps arrive as clean press-release pairs.
- The welcome card is dropped when the reader beside the list is narrower than the card, leaving the wordmark, the tagline, and the prompt. Why: at 60–79 columns the card wrapped into a ragged block.

Follow-ups to the layout tiers (2026-11-27, the same delegation), decisions the executor took:

- The medium chevron's target is the lead text and the title beside it, and the title's box runs from the chevron to the badges: a press on its blank end toggles the list too. Why: the framework hit-tests the box, not the words, and a box whose edge the finger must find is the trap the chevron had.
- Below 80 columns the first press on a row acts (tree, finder, changes); at 80 and wider it only focuses the list, as the owner's rule says. In compact the page sets the focus on every paint, so the focus-first branch is reached only in medium and wide. Why: tests in compact set the focus by hand, so they pin the handler, not a reachable state.
- The welcome card goes in the medium tier when the reader beside the list is narrower than the card. The test is the reader's inner width (its width less its border) against the card's 45 columns, which the widest hint, `changes in a git repository`, sets. With the default sidebar the card goes below 75 columns. Why: at 60 to 74 the card cut into a ragged block. The wide tier keeps the card as it was, so a sidebar dragged wide at 80 still clips it: an open question for the owner, not decided here.

### Decision: compact has the medium tier's border and two-row header

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context (2026-11-27): the owner's screenshots at about 50 columns put compact next to medium. Compact had no panel border and a one-row header, so it read as a different app. Record 5 removed both to free six rows and two columns; the owner asked for both tiers to look the same.

Decision (owner, 2026-11-27, plan-00007):

1. Compact pages draw the medium tier's rounded panel border. In compact the visible page always holds the focus, so its border is the accent colour.
2. The pane headers and the finder bar are two rows with the hairline in every tier. The `compact` switch on `Header` and `Find` is removed.
3. The compact back chevron is a lone `‹`, styled and spaced as medium's (accent, two columns after it). A press on it or on the title beside it goes Back. The page name is dropped, so `‹ Files` is `‹`. Files has no lead: nothing is underneath it.
4. The bottom bar is unchanged. Its words are the taps, and `Back` names the action.

Why: the tiers differ by their width budget, not by their look, and one frame and one header make the phone read as the medium screen. The page name costs six columns the path needs at 40 to 59 columns, and the bottom bar already says `Back`.

Consequences:

- (positive) Compact and medium share one frame, one header, and one hairline; the whole title box is a back target, not a single glyph.
- (negative) Compact loses two columns and three rows (the top border, the hairline, the bottom border), so the list has five rows fewer than the screen. A long title is cut sooner: at 40 columns the live run shows `hogwarts-00-the-maraude` with `read-only` kept, and the cut has no ellipsis.
- (negative) The chevron no longer names the page Back returns to. The Keys page sits over Files, so Back goes to Files as before, but the header no longer says so.

Alternatives considered:

- Keep the one-row header and draw only the border: rejected, because the owner's screenshots asked for the header too, and the one-row header is what made compact look unlike medium.
- Keep `‹ Files` beside the chevron: rejected, because at 40 to 59 columns the name takes the columns the path needs, and the bottom bar already names Back.
- Move the bottom bar inside the frame: rejected for now (plan-00007, D4). Its words are the phone's tap targets, and the owner did not ask for a change there.

Supersedes: the border and header items of record 5, the `‹ Files` back text of record 6, and the finder-bar note of plan-00005 phase 3.

Agent decisions in plan-00007 (each reversible, with its reason):

- The compact lead and the medium chevron share one drawing, the `PaneHeader` lead (`‹` and two columns): agent decision: one lead for both tiers — why: the owner asked the tiers to match, and the lead is the part they compare.
- The lead and the title run one press handler, `app/layout.rs` `header_press`: it runs Back in compact and the chevron toggle in medium: agent decision: the tier decides the action, not the cell — why: the title box is the back target, and two handlers on one box would fight for the press.
- The list starts on `LIST_TOP` (row 3) in every tier, and `list_top` is removed: agent decision: one offset, since the border and the header are the same in both tiers — why: the row maps then need no compact case to keep right.
- A press on the compact title goes Back, where plan-00005 pinned that it did nothing: agent decision: the whole title box is the target (plan-00007, D3) — why: the chevron alone is a one-column target for a finger.
- The row tests tap the first and last visible rows of the tree, the finder, and the change list at 40 and 59 columns, and check the row that opens is the one drawn there. The diff header's fold is checked live, not in a unit test, because the diff body needs its patches from the worker — agent decision: the diff's row maps follow the laid-out rectangles, so a live tap is the proof — why: the unit harness does not run the worker.

### Approved deviation: search runs in the rendered Markdown view

Context: Scouter refuses `/` in a rendered Markdown file: `startSearch` shows "Press m to search this Markdown file's source." and returns (`scouter:src/app/app.ts:999-1005`). The code view's search matches source lines, but the rendered view shows the text without its markers (`**Harry** Potter` reads `Harry Potter`), so a source match cannot be marked where the reader draws it. Owner objective, plan-00010 (approved 2026-11-27): search in the rendered view, with the matches marked in place and counted in the footer.

Decision: `/` opens the prompt in the rendered view, `n`, `N`, and `p` step, Esc keeps then clears, as in the code view, and the footer reads `/query  k of N` (the code view's text; plan-00010 D1 said `3/12`, refined here). The search reads the text the view draws: each paragraph, heading, and table cell, and each code block's text. A match is an occurrence, not a line, counted in document order, ignoring case (no smart case: the code view ignores case always, `reader/search.rs`). Every match is marked in the match colours; the current one takes `target-bg` (D3). A fence in a highlighted language is marked through a code-block renderer that keeps the default look when no mark is set (plan-00010 phase 1: no differing cell). A fence in another language, an HTML block, and an indented block are counted and reached but not marked (D5). A mermaid diagram has no searchable text. A jump scrolls the block of the current match into view, and inside a block taller than the view to an estimated row: the match's byte offset over the block's text, times the block's rows (D4), because OpenTUI exposes no byte's row. Esc clears the search and its marks, and so does `m`, which switches the view (D8). A shown text that changes keeps the query, with its hits counted again (the code view's rule, D9).

Consequences:

- (positive) A search finds what the reader shows, and the marks sit on the text the reader draws; the key page and any Markdown file are searchable.
- (positive) The hook and renderers need no per-block identity: they count their calls in document order, and an offscreen index of each block's text names the block of every count (`ui/markdown_search.rs`).
- (negative) A search step rebuilds the document: about 3 ms in release on DESIGN.md (the measurement of plan-00010 phase 1); a 1 MiB document is not measured.
- (negative) An estimated row can land a few rows off inside a tall block, such as a long list.
- (negative) A block that is not drawn (a plain fence, HTML) is counted without a mark.

Alternatives considered:

- Search the source and map matches to blocks — rejected: marker and entity text differs from what is drawn, so the marks cannot be placed by source offsets.
- Keep Scouter's refusal — rejected by the owner's objective.
- Smart case, as in the usual editors — rejected: it would make the rendered view disagree with the code view on the same query.
- Exact rows inside a block — rejected: OpenTUI 0.9.9 exposes a block's rows, not a byte's row (`opentui-0.9.9/src/widget/markdown.rs:758`).

### Approved deviation: the rendered view shows git change signs beside its blocks

Context: plan-00008 draws the git signs in the text view's strip and keeps them out of the rendered view (its D3). Scouter's reader has no git signs (`scouter:src/reader/code-view.ts:99-108`). plan-00010 asks for the signs beside the rendered blocks, so a changed paragraph reads as changed where the reader draws it (owner, 2026-11-27).

Decision: each top-level block takes the signs of its source lines (the split of `ui/markdown_blocks.rs`, marked by `reader/rendered_signs.rs`). A block with an added or changed line gets a bar in its strongest colour (`modified` over `added`) for its rows, in a column over the viewer's left edge, where the rendered text's padding is. A deletion is a `▁` in `removed` on the row under the block above it, and a deletion above line 1 is a `▔` over the first block. A sign on a blank line between blocks belongs to no block, so an added blank line draws nothing. The column is absolutely positioned, so the text does not move, and each mark is placed at its block's document row less the scroll at each paint. The signs are plan-00008's (the same base, the same refresh), and `git_gutter` turns them off (plan-00010 D7).

Consequences:

- (positive) A changed paragraph, heading, or list is marked where the reader draws it, and a deletion sits under the block that lost its line.
- (negative) A bar covers the whole block, not the changed line; a deletion inside a block is drawn under the block.
- (negative) A blank line added between blocks is not marked.
- (negative) The column overlays the viewer's first column; a pointer on it does not reach the scroll box (not measured).

Alternatives considered:

- A per-line gutter beside the viewer, as the code view has — rejected: a gutter slot takes its width from the text, which would move the rendered text. The padding is the column the owner asked for (plan-00010 D6).
- Per-line signs inside a block — rejected: OpenTUI draws a block's rows, not its source lines (`opentui-0.9.9/src/widget/markdown.rs:758`), so the block is the unit.

### Approved deviation: a Mermaid fence in rendered Markdown is drawn as a diagram

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter has no Mermaid. A ```` ```mermaid ```` fence in rendered Markdown shows as an ordinary code block with its body as plain text (`research/scouter-inventory.md` §7; no Mermaid code in the repo, `bun.lock`, or `@opentui/core`). The OpenTUI binding has a code-block renderer for a fence language (`opentui-0.9.9/src/widget/markdown.rs:631`), so a diagram is a renderer, not a change to the widget. The roadmap names the feature (RI-1, `roadmap-00001-post-parity.md`).

Decision: the owner approved (2026-11-27, `plan-00006`, O1 and O4) that a `mermaid` fence in the rendered view (`m`) is drawn as a box diagram at the reader's width. Its box lines and arrows take `border`, its labels `text`, and a fallback's reason `muted` (D3). The engine does not mark edge labels apart from node labels, so edge labels take `text`, not `muted`: the simplification D3 allows. The raw code view keeps the fence as highlighted text, and `.mmd` files stay plain (D1), because the renderer belongs to the rendered view.

Consequences:

- (positive) Flowcharts, sequence, class, state, and gantt diagrams read in the preview without leaving fmc.
- (negative) Every Mermaid fence in the rendered view differs from Scouter's plain text. A diagram that does not fit, or that the engine cannot draw, shows its source in a frame, with the reason (see the fallback record below). Edge labels are not muted.

The owner asked on 2026-11-27 for a background on the render area, and said to drop it if it caused problems on resize or at narrow widths. It sits on the palette's `fallback-background` (`#131519` dark, `#f6f8fa` light), over the box only: the widget fills its measured rows up to the last glyph of the widest row, so the engine's trailing padding is not filled. Amended the same day, again at the owner's request (a screenshot of two diagrams on box-wide fills): the fill now spans the reader's text width, and the widget measures the whole bounded width it is given, so diagrams read as full-width blocks; the reader's two padding cells stay clear. It does not move on a resize (`ui/mermaid.rs` `paint` and `measure`; `app/mermaid_tests.rs`, `a_diagram_sits_on_the_panel_tone_at_each_width_and_follows_a_resize`). Checked live at 120, 70, and 49 columns, and across a resize from 120 to 70, in dark: the fill followed the measured width each time, and a framed fallback at 49 columns carries it too. Rejected: `row-active-bg` (the active row's tone reads as a selection), and a new palette token (one fill would need its own `DESIGN.md` entry and theme checks).

Alternatives considered:

- Scouter's plain code block — rejected by the owner: the diagram is the feature the roadmap asked for.
- The raw code view draws the diagram too — rejected: a second renderer on a surface nobody asked for (D1).

### Decision: Mermaid is drawn by `mermaid-text` with a strict column budget

Context: two engines were spiked (`research/mermaid-spike.md`, plan-00006 phase 1). A port of Grok's `mermaid.rs` (Apache-2.0, 5,699 lines; five diagram kinds; a fallback with no reason text; no gantt) and `mermaid-text` 0.58.0 (MIT; about 18 diagram kinds; typed errors; a strict width budget). A fallback needs a reason for each fence, and a diagram wider than the reader must become a fallback, not a clipped drawing (D2).

Decision: `mermaid-text` 0.58.0 with `RenderOptions::max_width_strict` (`src/reader/mermaid.rs`). Its error variants give the reason text, and the strict budget turns "too wide" into an error (`mermaid-text` `lib.rs:180-185`, `539-560`). The owner approved it on 2026-11-27 (O4), with the MSRV raised from 1.90 to 1.92 and the crates in `rules.md` ("Approved for plan-00006 phase 2").

Consequences:

- (positive) One dependency covers the gantt sample and 18 diagram kinds, and the reason comes from the engine's own error text.
- (negative) MSRV 1.92. The lockfile gains packages for other targets, listed in `rules.md`. The engine's quirks are accepted by the owner: class members can be reordered (`+String passcode` is drawn `+passcode String`), and some malformed lines draw without an error (an unclosed bracket in a flowchart still draws its text in a box).
- (negative) The engine is not idempotent at its own width: the gantt sample is 96 columns when drawn within 100, and rendering at 96 falls back. The widget's paint keeps the measured rows for this reason (`rust.md`, "A Mermaid diagram learns its width from layout").

Alternatives considered:

- The Grok port — rejected: a 5,700-line module to keep, five diagram kinds, and no reason text for the fallback.
- `mermaid-rs-renderer` — rejected: it rasterises SVG, and fmc is a text terminal app (RI-1).
- `mermaid-text` with a soft width hint — rejected: a diagram can be wider than the reader, and nothing would catch it.

### Decision: a Mermaid diagram is measured by layout, so a resize measures it again

Context: the renderer runs when a block is built or changes, and when streaming ends (`opentui-0.9.9/src/widget/markdown.rs:928-931`, `1013`, `1359-1375`). `CodeBlock` carries no width (`markdown.rs:157-175`), and a window resize does not rebuild the document, so a renderer that reads the width when it runs keeps the old width. Rebuilding the document on each resize would also reset its scroll.

Decision: the renderer returns a measured `Custom` widget (`Custom::measured`, `opentui-0.9.9/src/widget/custom.rs:155-171`). Layout offers it the reader's width through `Component::measure`, and a resize measures it again. Proof: the TestApp test `a_resize_measures_the_diagram_again` (`app/mermaid_tests.rs`), and a live run, where a 100 to 60 column resize with the document open changed the frame's reason from `the reader has 65` to `the reader has 53` (2026-11-27). Chosen over re-showing the document on resize (`MarkdownView::show`), which rebuilds it.

Consequences:

- (positive) The reader's width reaches the diagram with no resize hook and no shared width cell, and the document keeps its scroll position.
- (negative) `measure` runs inside native layout, so it must not change other widgets. A render happens once per width: about 0.6 ms for the largest sample at 60 columns (spike §7).

Alternatives considered:

- Re-show the document from the resize path — rejected: it rebuilds the whole document and resets its scroll.
- A shared width cell read when the renderer runs — rejected: the renderer does not run on a resize, so an open document would keep the old width.

### Decision: a diagram wider than the reader falls back to its source in a frame

Context: rendered Markdown wraps and has no horizontal pan, so a diagram wider than the reader cannot scroll sideways. Grok's Mermaid falls back to the source in the same way (`xai-grok-markdown/src/mermaid.rs`, the spike's source). Plan-00006 D2 records the rule.

Decision: a diagram that is too wide for the reader (the strict budget) or that the engine cannot draw shows its source in a frame (`│`, `─`), with the source lines wrapped inside it and one reason row in `muted`: `too wide: <N> columns, the reader has <M>`, `unsupported diagram: <keyword>`, or `parse error: <message>`. The reason is cut to the width with `…`. Under five columns there is no room for the frame (`reader/mermaid.rs` `framed`). An empty fence is an ordinary code block. Owner approved (2026-11-27, D2).

Consequences:

- (positive) The source stays readable at every width, and the reason says why the diagram is not drawn. A phone shows a frame, not a broken drawing.
- (negative) A wide flowchart is a frame at phone widths. Its reason gives the width the diagram needs; `m` shows the source as plain text, without the frame.

Alternatives considered:

- Clip the diagram or pan it sideways — rejected: rendered Markdown has no horizontal pan, and a clipped diagram loses its arrows.
- Scale the diagram down to fit — rejected: the engine already compacts within its budget, and a diagram that still does not fit is a fallback.

### Approved deviation: a change-row click keeps the focus on the list

Context: in Scouter, a click on a change row selects it and focuses the diff body (`ChangeList` `onMouseDown` → `openSelected`, Scouter v0.3.4 `434d000f`). The owner asked, on 2026-11-27, for the changes list to behave like the file tree's sidebar: a click there selects and previews but leaves the focus on the list ("Auto-preview in the sidebar").

Decision: in the medium and wide tiers, a click on a change row selects it and shows its file in the body (the one-file body reads it, and the stacked body jumps to it), and the focus stays on the list. Enter, `l`, and `→` still focus the body. In compact the list and the body are separate pages, so a tap opens the body, as Enter does and as a tap on a file in the tree does (`src/app/changes.rs` `click_row`).

Consequences:

- (positive) Clicking through the list keeps `j`/`k` on the list, and the two sidebars act the same.
- (negative) Reaching the body takes Enter, Tab, or a click in the body.

Alternatives considered:

- Keep Scouter's focus move — rejected by the owner.

### Approved deviation: rendered Markdown headings keep their `#` marker

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's preview is a `MarkdownRenderable` with no `conceal` option (`scouter:src/reader/code-view.ts:132-145`), so the widget's default hides every Markdown marker, a heading's `#` run included. A terminal cannot enlarge a heading, so the level reads from colour and weight alone, and `#`, `##`, and `###` look alike (`research/scouter-inventory.md` §7, `index.bun.js:10673`).

Decision (owner, 2026-11-27, `plan-00011`): in the rendered view (`m`), each heading keeps its ATX marker (`#` to `######`, with its space), drawn in the heading's own style. The colours of the heading and the other markers stay as they are.

- D1: only headings keep a marker. Emphasis, code, and link markers stay concealed.
- D2: the marker is the ATX run for the heading's level plus one space. A setext heading (`Title` over `===` or `---`) shows the marker of its level, and its underline row is no longer drawn, so every heading reads the same way.
- D3: the marker is written into the source before the widget reads it (the next record).
- D4: copying from the rendered view includes the marker, because the marker is on screen.
- D5: the source view (`m` again) is unchanged.

Consequences:

- (positive) The heading levels read in a terminal without a larger font.
- (negative) Every heading row is wider by its marker. The setext underline row is gone, where the engine draws it as text today. The `?` key page is rendered Markdown, so its headings show markers too. A copy from a heading includes its marker.

Alternatives considered:

- `conceal(false)` on the widget — rejected: it shows every marker, `**`, backticks, and link brackets included, which D1 forbids.
- Markers only through the inline hook — rejected: the hook cannot tell the levels apart (the next record).

### Decision: heading markers are a source rewrite, not an inline hook

Context: the plan asked for a check first. The inline hook (`opentui-0.9.9/src/widget/markdown.rs:213-223`, `InlineContext`) receives the block's inline text as `source`, which has no `#` run: `# Hogwarts` gives `source="Hogwarts"` (a TestApp probe, 2026-11-27, through `MarkdownView` with the dark palette). The span style does not give the level either: the app's theme sets `markup.heading.1` to `.6` to the same bold function style (`src/ui/syntax/mod.rs:97-99`), and the probe shows the same foreground and attributes for levels 1 to 6. So the hook cannot tell `##` from `###`.

Decision: a pure source rewrite in the core crate (`src/reader/headings.rs`, `with_markers`), called from `MarkdownView::show` before `set_markdown`. Each ATX heading keeps its real run, which the engine conceals, and the same run is written again as HTML entities (`&#35;`) at the start of its text. A setext heading takes the same treatment, and its underline line becomes empty. Fenced code, indented code, and HTML blocks are left as they are. Every source line stays a line, so the line mapping that plan-00010 relies on holds. The entities matter: a backslash escape (`\#`) takes a different colour (`#a7c7a1` in the dark palette), while `&#35;` takes the heading's colour (the TestApp test `each_heading_level_shows_its_marker_in_the_heading_colour`).

Consequences:

- (positive) No engine change and no new dependency. The rewrite is pure and unit-tested (`headings_tests.rs`, 21 cases), and the TestApp test checks the colour on screen.
- (negative) The rewrite is a line scanner that follows CommonMark's block rules only as far as it needs. Known limits, all leaving the heading unmarked rather than marking code: a multi-line setext heading, a setext heading inside a list or a quote, and a line that only opens an HTML tag (start condition 7).

Alternatives considered:

- The inline hook with the level from `source` or the style — rejected: neither carries the level (above).
- Parsing with `tree-sitter-md` — rejected: it needs the `tree-sitter` crate in the core, which `rules.md` does not approve.
- Backslash escapes (`\#\#`) — rejected: they take the escape colour, so the marker would not be in the heading's style.

### Approved deviation: `file_associations` in `settings.json` picks a file's filetype

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's `languageFor` reads only the extension, through OpenTUI's `pathToFiletype` (`scouter:src/reader/code-view.ts:31-34`, with `supportedLanguages` at `:20-29`), and its Markdown view is gated on the same result (`isMarkdown`, `:230-232`). A file such as `vault.rs.bak` or `louvre.env.example` is shown plain, and OpenTUI has no `dotenv` filetype (`plan-00009-file-associations.md`, the owner's request of 2026-11-27: "a setting like VS Code").

Decision (owner, 2026-11-27, with the go-ahead of plan-00009):

- D1. The key `file_associations` is an object of pattern to filetype name, shaped as VS Code's `files.associations`.
- D2. A pattern with no `/` matches the file name; a pattern with `/` matches the path from the folder fmc opened. Syntax: `*`, `**`, `?`, and `{a,b}`. Case follows the filesystem (ignored on macOS and Windows). The matcher is hand-written (`reader/glob.rs`) rather than `globset`: a small function with tests, and no dependency to approve.
- D3. Values are fmc filetype names, plus `shellscript` (bash), `jsonc` (json), and `dotenv` and `env` (bash, which reads `KEY=value` and `#` lines). The core resolves them, so no OpenTUI alias is registered. `plaintext` shows plain text. An unknown value, or a bad pattern, is skipped with a notice that names it.
- D4. An association beats OpenTUI's lookup. Among matches, a path pattern beats a name pattern, then the longer pattern wins, then the pattern that sorts first: `serde_json` keeps no file order (no `preserve_order`), so "the last one wins" is not defined.
- D5. `plaintext` turns highlighting off even where OpenTUI would highlight the file.
- D6. No built-in association for env files: the owner's file decides.
- D7. An association to `markdown` also makes `m` render the file (`reader/markdown.rs` `is_markdown` reads the same language).

One lookup serves every filetype use: `ui/syntax/mod.rs` `language_for(associations, opened, path)`. The reader and the finder's preview pass the path. The changes screen passes the repository root joined with the change's path, since git's paths are repository-relative; a path pattern is matched from the folder fmc opened, so a file outside it matches by name only.

Consequences:

- (positive) A file is highlighted by the name the owner uses for it, in every view that shows it, and `m` follows the same rule.
- (positive) The matcher and the table are pure and unit-tested (`glob_tests.rs`, `associations_tests.rs`); the reader's behaviour has TestApp tests (`app/associations_tests.rs`).
- (negative) A setting is read once at start, so an edit needs a restart, as every key does.
- (negative) A folder opened through a symlink matches path patterns in the reader but only by name on the changes screen, because git reports the real path.

Alternatives considered:

- `globset` — rejected: a new dependency needs the owner's approval, and the matcher is about 150 lines with tests.
- "The last matching entry wins" — rejected: the parsed object has no order, so the rule would not be defined.
- A once-set global for the table — rejected: tests would share it and could not set their own associations; the model carries the table instead.
- Built-in env-file defaults — rejected by the owner's D6 choice; the file decides.

### Approved deviation: the owner's extra grammars are highlighted

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter colours its own sixteen grammars, and a file of any other filetype shows plain: `languageFor` checks `supportedLanguages` (`scouter:src/reader/code-view.ts:31-34`, the set at `:20-29`, with `extraLanguages` from its grammar manifest). The owner's Neovim set (RI-2, `roadmap-00001-post-parity.md`) names nineteen filetypes. Twelve have a crate that loads on the locked `tree-sitter` 0.27.2: diff, elixir, heex, hcl, jsdoc, lua, regex, sql, svelte, xml, astro, and vim. The other seven (json5, just, luadoc, luap, query, vimdoc, eex) have no crate that loads: six pin another `tree-sitter` (0.20 or 0.25), and eex has none published (`research/grammar-load-spike.md`, section 5).

Decision (owner, 2026-11-27, O2 of `plan-00006`: every crate that loads): fmc highlights those twelve filetypes. Each grammar crate is pinned exactly in `Cargo.toml`, and its highlight query and LICENSE sit under `src/ui/syntax/queries/<filetype>/`. HCL ships no query; its query is adapted from nvim-treesitter's (Apache-2.0, a header names it; D7). `.heex`, `.hcl`, `.tf`, and `.tfvars` map to heex and hcl before OpenTUI's lookup (`reader/language.rs`, `EXTENSIONS`), because OpenTUI's table has no entry for them. A capture a query uses is renamed to a Core-style name the palette styles (`keyword.repeat` for Lua's `repeat`, `variable.member` for SQL's `field`, and so on), or drawn plain when the palette styles none (`error`). Injections are registered for these pairs (plan-00013 phase 1): the code in a Svelte or Astro file, the markup and expressions of a HEEx template and of an Elixir `~H` sigil, and the body of Elixir's `~r`, `~SQL`, `~MD`, `~PY`, and `~JS` sigils. A Markdown fence and `file_associations` reach these filetypes by name. The HTML pair and the JavaScript, TypeScript, and Python pairs are Scouter-set differences, each with its own record below.

Consequences:

- (positive) A file in these languages is coloured in every view, as Scouter's are. `file_associations` and Markdown fences accept the names, and `m` renders a `markdown` association.
- (positive) The code inside a Svelte `<script>` or `<style>` body, an Astro frontmatter, and an Elixir sigil is coloured by its own language (`src/ui/syntax/tests.rs`, `injected_code_takes_the_captures_of_its_own_language`).
- (negative) A file in these languages is coloured where Scouter shows it plain. None of them is in Scouter, so no pair has a baseline to match; each injection is fmc's choice.
- (negative) Twelve more C grammars. A clean debug build takes about 4 s more CPU on this machine, and the lockfile gains twelve packages with no transitive additions (`research/grammar-load-spike.md`, section 4).

Alternatives considered:

- Scouter's sixteen only: rejected by the owner (O2).
- Register every injection in one step: not taken. Each injection query was checked against the palette on its own sample, and the Svelte, Astro, and Elixir pairs came first (plan-00013).
- Wait for the nine missing grammars: not taken. The twelve load and compile their queries today; the seven are parked in the roadmap.

### Approved deviation: the owner's remaining grammars are highlighted (plan-00018)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the owner's Neovim set (RI-17) had seven filetypes with no crate that loaded on the locked `tree-sitter` 0.27.2 (`research/grammar-load-spike.md`, section 5). Research on 2026-11-28 found two crates that load (`tree-sitter-tsquery` 0.8.0 for `query`, `tree-sitter-json5-orchard` 0.1.1 for `json5`), and the rest split between vendored parsers and no licence (eex). Scouter has none of these grammars, so each is an addition with no baseline.

Decision (owner, 2026-11-28, plan-00018 O1 to O5): fmc highlights `json5` and `query` through the two crates, pinned exactly, each with its query and `LICENSE` under `src/ui/syntax/queries/<filetype>/` (`rules.md`, "Licenses"). `.json5` and `.scm` map to them, and `justfile` by file name (`reader/language.rs`, `EXTENSIONS` and `NAMES`). A `.scm` file is a query, not Scheme: fmc has no Scheme grammar, so the query grammar wins by use (D3). A file name the table lacks is a key too (`NAMES`, D2). Captures a query uses are the palette's, and the tsquery query's `#lua-match?` rules are `#match?` (the binding ignores the Lua form). Upstream's `@spell` captures are dropped.

Consequences:

- (positive) A `.json5` or a `.scm` file is coloured in every view, and `file_associations` and Markdown fences accept `json5` and `query`.
- (negative) Both files are coloured where Scouter shows them plain. Each is fmc's choice, with no baseline.
- (negative) Two more grammar crates. Each adds no package to the lock: `cc` 1.11.3 is already there for their build scripts.

Alternatives considered:

- Vendored parsers for these two too: not taken. The crates load, so no C is copied (O2 (b) is not needed for them).
- `konomanoasa-tree-sitter-query` for `query`: rejected. It exports `tree_sitter_query`, the symbol `tree-sitter-tsquery` exports, and two such crates cannot link into one binary.
- A `doc/*.txt` default for vimdoc, or leaving `.scm` plain: not taken (plan-00018 D2, D3).

### Approved deviation: Dockerfiles, build files, and common config files are highlighted (plan-00024)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter colours its sixteen grammars (`scouter:src/reader/code-view.ts:20-29`, `scouter:grammars/`), and a `Dockerfile`, a `Makefile`, a `.vue` file, or a `.env` file shows plain. OpenTUI names `dockerfile`, `make`, `ini`, `scss`, and `vue` by file name or extension already; fmc left them plain because no grammar was registered. Research on 2026-11-28 (`research/common-grammars.md`) loaded every candidate on the locked `tree-sitter` 0.27.2 and measured its cost: the fourteen config and build grammars add 0.87 MiB to the release binary. Docker Compose files are YAML by extension in both apps, so they need nothing.

Decision (owner, 2026-11-28, plan-00024 O1 to O4, D1 to D6): fmc highlights `dockerfile`, `make`, `cmake`, `ini`, `properties`, `proto`, `graphql`, `nix`, `scss`, and `vue` through ten crates pinned exactly (`rules.md`, "Dependencies"), each query under `src/ui/syntax/queries/<filetype>/` with its `LICENSE`. The crate's own query is used where it compiles and styles the sample; GraphQL's crate ships none, so its query is nvim-treesitter's. Older capture names are renamed to the palette's (Make's `conditional`, `repeat`, `include`, `exception`, `text.*`), `module` is `namespace`, and `@spell` and `@nospell` are dropped. A Vue file's `<script>` and `<style>` are injected (JavaScript, TypeScript, TSX, CSS, SCSS), and a Dockerfile's `RUN` and heredocs are bash. `.env` files are bash (D5): no dotenv grammar exists, and bash reads `KEY=value` and `#` lines. `reader/language.rs` gains a prefix step between `NAMES` and `EXTENSIONS` (`PREFIXES`): `Dockerfile.*`, `Containerfile.*`, and `.env.*` take the filetype of the name before the dot, as Neovim's rules do. `CMakeLists.txt` and `.env` are names; `.dockerfile`, `.containerfile`, `.mk`, `.mak`, `.cmake`, `.env`, `.properties`, `.proto`, `.graphql`, `.graphqls`, `.gql`, and `.nix` are extensions.

Consequences:

- (positive) The files nearly every repository holds are coloured in every view, and `file_associations` and Markdown fences accept the ten names.
- (negative) These files are coloured where Scouter shows them plain.
- (negative) A prefix rule wins over the extension, so `Dockerfile.json` would read as a Dockerfile. Neovim does the same.
- (negative) `tree-sitter-vue-next` is a fork with no stars, the only Vue crate whose query compiles. nix's `#is-not? local` is not evaluated, so a local binding named like a builtin takes the builtin's colour.

Alternatives considered:

- nvim-treesitter's queries everywhere: rejected. They fail on eleven of the grammars, whose versions differ from nvim's pins (`research/common-grammars.md`, section 3).
- `tree-sitter-dockerfile` 0.2.0: rejected, it pins `tree-sitter` 0.20 (a second C runtime). `-orchard` 0.1.0 and `-updated` 0.2.0: not taken (D4).
- A dotenv grammar: none exists.

### Approved deviation: git and EditorConfig files are highlighted from crates (plan-00024)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter shows a `.gitignore`, a `.gitattributes`, a `.gitconfig`, and an `.editorconfig` plain (none is in `scouter:grammars/`). The grammars nvim-treesitter uses for them commit their `parser.c` and load when vendored; the only crates are four `konomanoasa-*` crates published on 2026-11-26 by one author (`research/common-grammars.md`, sections 3 and 4).

Decision (owner, 2026-11-28, plan-00024 O3 (b), "avoid vendoring"): fmc highlights `gitignore`, `gitattributes`, `gitconfig`, and `editorconfig` through the four crates, pinned exactly, with each crate's own query (nvim's does not fit these grammars); wildcards are `string.special`. `.gitignore` and the ignore files that copy its syntax (`.dockerignore`, `.containerignore`, `.npmignore`, `.prettierignore`, `.vscodeignore`, `.ignore`, `.rgignore`, `.fdignore`) are `gitignore` by name, as are `.gitattributes`, `.gitconfig`, `.gitmodules`, and `.editorconfig`. SSH config is not highlighted: its one loading crate is CC0-1.0, which the licence allowlist does not hold, and vendoring was declined.

Consequences:

- (positive) No C is copied into the tree; `build.rs` is unchanged.
- (negative) Four one-author crates, each pinning `tree-sitter-language` =0.1.9, so a bump of that crate waits for theirs. Their queries are thinner than nvim's (15 captures against 49 on the gitignore sample).
- (negative) These files are coloured where Scouter shows them plain.

Alternatives considered:

- Vendor the nvim-treesitter grammars (about 50 KiB with SSH config's 270 KiB): declined by the owner (O3 (a)).
- `tree-sitter-gitattributes` 0.1.6: rejected, it pins `tree-sitter` 0.20 (a second C runtime).

### Approved deviation: C++, C#, Ruby, PHP, Kotlin, Swift, and Dart are highlighted (plan-00024)

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: OpenTUI names these seven filetypes by extension, and by file name for Ruby's `Gemfile` and `Rakefile` (`opentui-0.9.9/src/generated.rs:136-169`), but Scouter registers no grammar for them (`scouter:src/reader/code-view.ts:20-29`), so they show plain in both apps. Their grammars are the heaviest of the research's common set: 1.4 to 6.9 MiB each, 25 MiB together (`research/common-grammars.md`, section 6).

Decision (owner, 2026-11-28, plan-00024 O1 (a), O2): fmc highlights `cpp`, `csharp`, `ruby`, `php`, `kotlin`, `swift`, and `dart` through seven crates pinned exactly. The crate's own query is used, except C++, whose crate query colours five tokens of a sample: its query is nvim-treesitter's c query followed by its cpp query. nvim's ancestry predicates (`#has-ancestor?`, `#has-parent?`), which OpenTUI does not evaluate and which would otherwise match with no condition, are written as structural patterns (a field under a `field_declaration` is a property) or dropped (the attribute builtins, the template-method rule, the four-deep qualified names). A PHP file's text outside `<?php` is injected as HTML, and a heredoc takes the language its label names. The older capture names (Kotlin's `include`, `conditional`, `parameter`, and so on) are renamed to the palette's, and `module` is `namespace`. Wave 3 (Scala, Haskell, OCaml, Objective-C, R, PowerShell, Groovy) is parked in the roadmap.

Consequences:

- (positive) The common languages outside Scouter's set are coloured in every view, and Markdown fences in them too.
- (negative) The release binary grows by about 25 MiB (+63 %). A clean release build takes about 13 s more CPU (`research/common-grammars.md`, section 6).
- (negative) These files are coloured where Scouter shows them plain. `tree-sitter-kotlin-sg` is a fork with no stars.

Alternatives considered:

- All three waves: not taken, about 46 MiB for languages fewer developers open daily (O1 (c)).
- Wave 1 only, or wave 1 with C++, Ruby, and PHP: not taken (O1 (b), (d)).
- `tree-sitter-kotlin-ng` 1.1.0: rejected, it ships no query, and nvim's does not fit its grammar.

### Approved deviation: front matter is a code block in the rendered view

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: OpenTUI's Markdown has no front matter. An opening `---` is a thematic break, the YAML or TOML lines after it are a paragraph, and the closing `---` turns the line before it into a heading. Scouter draws through the same OpenTUI and has no front matter handling. A live run of Scouter through Rex on 2026-11-28 (the installed binary is 0.3.1, not the v0.3.4 baseline) showed a `vault.md` with YAML front matter as a rule, the fields as a paragraph, and a `---` heading line, and an `owls.md` with TOML front matter as its `+++` lines and fields in plain text.

Decision (owner, 2026-11-28, plan-00020 D11 and D12): in the rendered view only, a front matter block at the very start of the file is written as a code fence before the view reads it. An opening `---` line becomes a `yaml` fence and its closing `---` becomes a fence closing; `+++` lines become a `toml` fence (`reader/frontmatter.rs` `as_fence`). The rewrite runs in `ui/markdown.rs` (`show`, and `block_lines` for the git signs), and in `ui/markdown_search.rs` (`index`), before the block split and the heading markers, so the grammar and OpenTUI read the same fence. Each line stays a line, so the search, the git signs, and the block mapping keep their rows. The source view (`m`) shows the file as it is. A file whose first line is not a marker, with no closing marker, with an empty block, or with a fence inside the block is left alone, and a `---` rule later in the file is untouched. Rejected: a property table (nested values read poorly, and its rows no longer match the source), and hiding the block.

Consequences:

- (positive) The fields are highlighted as YAML or TOML, and the block is set apart from the text below.
- (negative) Front matter is drawn as code, not as text, which Scouter does not do.
- (negative) JSON front matter, and front matter below the first line, are drawn as OpenTUI draws them.

### Approved deviation: `.eex` and `.leex` are read as HEEx

Context: Elixir's EEx templates (`.eex`, and `.leex` for LiveView) have a grammar, connorlay/tree-sitter-eex, that has no licence, so fmc cannot vendor it (plan-00018, O4). Scouter shows these files plain (`docs/parity.md`, "Languages beyond Scouter's"). The HEEx grammar (`tree-sitter-heex`, MIT, registered in `src/reader/language.rs`) covers the tags and HTML of a template, which is most of what an `.eex` file holds.

Decision (owner, 2026-11-28, plan-00020 D9): `.eex` and `.leex` map to `heex` in `reader/language.rs` `EXTENSIONS`, so the tags and HTML are coloured and the text around them stays plain. A file with the extension reads as HEEx in every view and in a Markdown fence's `heex` name. Rejected: asking the author for a licence, and dropping eex from the owner's set.

Consequences:

- (positive) A template's markup is coloured in the same way as a `.heex` file's.
- (negative) Elixir code inside `<%= %>` and `<% %>` is not coloured as Elixir: the HEEx grammar paints what it parses, and fmc has no EEx grammar.

### Approved deviation: vimdoc, just, luadoc, and luap are vendored and highlighted

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: four filetypes of the owner's set had no crate that loaded on the locked `tree-sitter` 0.27.2: vimdoc, just, luadoc, and luap (`research/grammar-load-spike.md`, section 5). Their upstream parsers are C, and each loads once its `parser.c` is compiled with the locked runtime. Scouter has none of them.

Decision (owner, 2026-11-28, plan-00018 O2, O3, O5): the four parsers are vendored under `vendor/grammars/<name>/` at pinned upstream commits, and `build.rs` compiles them with `cc` (`rules.md`, "Dependencies" and "Licenses"). vimdoc is `neovim/tree-sitter-vimdoc` at cf5f037 (Apache-2.0), just is `casey/tree-sitter-just` at 5685543 (Apache-2.0 by its `LICENSE` file, MIT by its `Cargo.toml`), luadoc is `tree-sitter-grammars/tree-sitter-luadoc` at 4d04632 (MIT), and luap is `tree-sitter-grammars/tree-sitter-luap` at c134aae (MIT). `vendor/` is a new top-level directory the owner approved (O5). vimdoc and just are filetypes: just is named `justfile` and `.justfile` by file name, and vimdoc has no default rule, because a `.txt` file is help text only in a Vim plugin's `doc` folder, so a `file_associations` pattern names it (`doc/*.txt`). luadoc and luap are injection-only, with no file of their own; their injections into Lua are the next record's concern.

Consequences:

- (positive) A Vim help file, a `justfile`, and their highlighting follow the same path as the other grammars: one registration each, a query beside its `LICENSE`, and one `CAPTURE_NAMES` check.
- (negative) Four C parsers, about 58,000 lines, compile on every clean build. The build needs a C compiler; macOS ships one with the command line tools.
- (negative) The vendored C is outside `cargo about`'s view, so `about.hbs` lists it by hand.

Alternatives considered:

- The crates' published snapshots (vimdoc 13add92, luap 43916b0, luadoc bb31081, just 5685543): not taken. The pinned commits are the owner's approved sources.
- Leaving the four parked: not taken (O2 (a)).
- A `doc/*.txt` default for vimdoc: rejected (every other `doc` folder is plain text).

### Decision: Lua patterns are an injection; Lua documentation comments take the documentation capture

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the owner's set includes luadoc (`---@param` documentation) and luap (Lua patterns) as injections into Lua (`research/grammar-load-spike.md`, section 5; plan-00018 phase 3). Scouter's Lua has no injection. nvim-treesitter's Lua injections (`runtime/queries/lua/injections.scm`, 04f1788) mark a comment's content for luadoc, and a pattern argument for luap, and cut the luadoc text's leading dash with the offset directive.

Decision: fmc injects luap into the pattern argument of `find`, `match`, `gmatch`, and `gsub`, both as `string.match(s, p)` and as `s:match(p)` (`queries/lua/injections.scm`, Apache-2.0 with `LICENSE.nvim-treesitter`). The luadoc rule is left out. OpenTUI does not evaluate the offset directive, and the luadoc grammar parses a body that starts with optional whitespace and then `@` (`--@param` and `-@param` are a plain comment, `@param` and `@param` are annotations, probed on 2026-11-28). A `---` comment therefore has no luadoc highlighting until OpenTUI evaluates offsets, or until the owner chooses another route (below).

Consequences:

- (positive) A Lua pattern in these four calls is coloured as a pattern (`%d` as a class, `[A-Z]` as a set).
- (negative) Lua strings that are not patterns, `string.format` included, keep the string colour (`src/ui/syntax/tests.rs`, `lua_match_patterns_are_painted_in_their_own_languages_colours`).
- (negative) `---@param` comments are plain comments. Scouter shows them plain too, so the gap is only against the plan.

Amended by the owner on 2026-11-28 (plan-00020, D8): a `---` comment takes the `comment.documentation` capture as a whole line (`queries/lua/highlights.scm`, a `(comment)` whose text matches `^---`). The tag word cannot take a colour of its own: the grammar's `comment` has one `comment_content` child for all the text after `--`, and OpenTUI paints a capture over the whole text of its node. A `#match?` on `comment_content` or on `comment` was probed on 2026-11-28 and paints the whole line, so the sub-span fell back to the line. The palettes give `comment.documentation` the comment's style (`ui/syntax/mod.rs` `theme`, the first-part fallback), so a `---` line still reads as a `--` line; a theme can give documentation its own colour. The luadoc injection itself stays out (its leading dash, as above).

Alternatives considered:

- A luadoc rule that matches the whole comment: not taken; the grammar fails on the leading dash, so the rule adds nothing.
- Patch the vendored Lua grammar or the luadoc grammar to accept the dash: not taken; upstream C is vendored as it is.
- A luadoc rule through OpenTUI with an offset: needs OpenTUI support, a new upstream feature, not available on the locked 0.9.9.

### Decision: an injected sigil's body is left to its injection

Context: Core's cascade orders the captures by fewer dotted parts first, then by start, and a later capture paints over an earlier one (`opentui-0.9.9/src/syntax/highlight.rs`, `highlights`, and `core_captures`). Elixir's highlights paint a whole sigil `string.special` (`src/ui/syntax/queries/elixir/highlights.scm`), a 2-part name, which paints over the 1-part captures inside it. Before the fix, a live run of a `~H` sigil coloured `<div class="owl">` and `if @name do` as strings, although the HEEx injection gave them `tag` and `keyword` (`--format=html` capture, 2026-11-27, plan-00013 phase 1).

Decision: the Elixir highlights do not paint the whole body of a sigil that has an injection (`H`, `LVN`, `HOLO`, `r`, `R`, `SQL`, `MD`, `PY`, `JS`, `VUE`). Its delimiters stay `string.special`, as the crate has them, and `~r` and `~R` keep their `string.regex` delimiters. The rest of the file is the crate's (`tree-sitter-elixir` 0.3.5). Other sigils (`~s`, `~S`, `~w`) keep the whole-body capture. The `~r` rule that captured the whole sigil `string.regex` is dropped too (`fix(syntax)` commit after phase 2, found in the final live run): a 2-part capture over the body hid the regex's operators and escapes.

Rejected: a suppression as Core has for `markup.raw.block` (`highlight.rs`, the injected-container rule in `Run::layer`): it is in the locked binding, which fmc does not change. Rejected: no sigil rule at all: `~s` and `~S` would lose their string colour.

Consequences:

- (positive) A HEEx template inside `~H` is coloured as HEEx, with its expressions as Elixir, and `~r` regex and `~SQL` as their languages.
- (negative) The vendored Elixir highlights are the crate's file with this one rule split in two. `rust.md` names the difference, so a later copy from the crate keeps it.

### Approved deviation: HTML's `<script>` and `<style>` bodies are highlighted

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter registers its HTML grammar with its highlight query only (`scouter:src/reader/grammars.ts:9-17`), and that query has no capture for the `raw_text` of a script or style body (`scouter:grammars/html/highlights.scm`), so both bodies show plain. Core's injections are only Markdown's (`@opentui/core`, `chunk-bun-rgb7yx3r.js:4398-4438`).

Decision (owner, 2026-11-27, plan-00013: the owner named HTML's `<script>` and `<style>` among the pairs): the bodies are highlighted, `<script>` as JavaScript and `<style>` as CSS, by the crate's own `queries/html/injections.scm` (`tree-sitter-html` 0.23.2, verbatim).

Consequences:

- (positive) An HTML page's script and style read as JavaScript and CSS in every view that highlights HTML, including a Markdown `html` block.
- (negative) A `<script>` or `<style>` body in HTML is coloured where Scouter shows it plain. The difference is on `docs/parity.md`.

Alternatives considered:

- Scouter's plain HTML: rejected by the owner's request.
- `<style>` only: not taken. The owner named both, and the crate's file has both.

### Approved deviation: JavaScript, TypeScript, and Python code inside a file is highlighted

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's JavaScript, TypeScript, TSX, and Python grammars have a highlight query and no injection: a regex literal is a `string.special` and a `/** */` comment is a `comment` (`scouter:src/reader/grammars.ts:9-17`; Core's default parsers, `@opentui/core`, `chunk-bun-rgb7yx3r.js:4398-4438`, give JavaScript, TypeScript, and TSX `highlights` only). Core's TypeScript query also paints a `/** */` comment as `comment.documentation`, a 2-part capture over the whole comment.

Decision (owner, 2026-11-27, plan-00013: the owner named JSDoc inside JavaScript and TypeScript comments and regex inside JavaScript and Python literals): the regex literals of JavaScript, TypeScript, and TSX are highlighted by the regex grammar, their `/** */` comments by the JSDoc grammar, and the strings of Python's `re` functions (`re.compile`, `re.match`, and the rest) by the regex grammar. The rules are in `queries/javascript/injections.scm` (the crate's regex and JSDoc rules, the JSDoc one only for `/**`) and `queries/python/injections.scm` (fmc's own, D5 of the plan). Three host rules leave the injected text out, or the host would paint over the injection (`rust.md`, "Core's cascade"): the JavaScript regex literal keeps its delimiters and flags `string.special` and not the pattern; TypeScript and TSX drop `string.regexp` on the pattern; TypeScript and TSX drop `comment.documentation` on a `/** */` comment, which styles as `comment` anyway. A Markdown fence in one of these languages takes the same rules.

Consequences:

- (positive) A JSDoc tag reads as a keyword and its type as a constant, a regex as its own grammar's colours (an escape as a constant, a class's `-` as an operator), and a Python pattern in `re.compile` the same way.
- (negative) A JavaScript, TypeScript, or Python file, and a Markdown fence in one of them, is coloured where Scouter shows its comments and regex literals plain. The difference is on `docs/parity.md`.
- (negative) Cost: the first 1,000,000 bytes of Scouter's `node_modules` JavaScript, a bundle dense in regex literals and comments, highlight in about 1.4 times the time without the injections (medians of seven debug runs, three interleaved pairs on a machine at load 15 to 20: 1.12 to 1.19 s without, 1.55 to 1.58 s with the per-layer rules as committed; `plan-00013` phase 2). A 222,000-byte TypeScript file shows no measurable change (288 to 308 ms without, 300 ms with).

Alternatives considered:

- Scouter's plain comments and regex: rejected by the owner's request.
- Combined injections (`injection.combined`) for the JSDoc and regex layers: measured, no faster (1.60 to 1.64 s combined against 1.55 to 1.58 s per layer, on the same bundle), so the simpler per-layer rules stay.
- JSDoc for every comment, as the crate's rule has it: not taken. The JSDoc grammar gives a `//` comment no captures, so the rule costs parse time for nothing; the `/**` test states what JSDoc is.

### Approved deviation: the finder can match fuzzily, from `find_mode` and `Ctrl+F`

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's finder matches a name by substring: every word of the query must appear in the lowercase path, in a fixed order (`scouter:src/find/search.ts:56-87`). RI-3 (`roadmap-00001-post-parity.md`) asked for a fuzzy option, and the owner chose how it starts and how it is switched (O3, plan-00006, 2026-11-27).

Decision (owner, O3; D4 to D6 of the plan): `find_mode` in `settings.json` is `"substring"`, the default and Scouter's match, or `"fuzzy"`. `Ctrl+F` in the finder flips it for the rest of the run and runs the open query again. Fuzzy is `neo_frizbee` 0.13.3 (D4), with the whole query as one needle, spaces included (D5). Case is ignored, typos are off (`max_typos` 0), and the rows rank by the match's score, then by Scouter's order on a tie (the shorter path, then UTF-16 code units; `find/mod.rs` `fuzzy`). The matched characters take `accent_soft` in bold, the colour the text hits use for their match (`ui/tree.rs` `marked_text`). The footer's status puts the mode first, `fuzzy, 11 matches`, so a narrow sidebar still shows it; the first live run had the count first and cut the mode. Owner confirmed the scope on 2026-11-27: a flip lasts for the run, a restart returns to `find_mode`, and fmc never writes `settings.json`. A per-run flip is the only switch that keeps `find_mode` the one saved value. Superseded on 2026-11-28 (plan-00020, D5): a flip is saved in `meta/state.json`, which wins over `find_mode` once it holds one; a flip still never writes `settings.json`. Superseded again on 2026-11-29 (plan-00026, D6 and D7): a flip is saved for its folder, `find_mode` starts a folder that has no flip yet, and a change of `find_mode` on the Settings page is saved for its folder the same way.

With an empty query the hint carries the mode too (`fuzzy, type to find a file, Tab to search inside files`): a Ctrl+F on an empty prompt changed the match and nothing drawn, which the owner read as "Ctrl+F does not work" (2026-11-27). Raw bytes were not the cause: `0x06` and `\e[102;5u` both reach the toggle (`app/find_tests.rs`). A value that is not `"substring"` or `"fuzzy"` keeps substring and shows a notice (D6). Text search, under `Tab`, is unchanged.

Consequences:

- (positive) Scouter's match and order stay the default, so nothing changes for a user who does not opt in.
- (negative) With fuzzy on, the rows and their order differ from Scouter's. Recorded in `docs/parity.md` (Finder).
- (negative) A sidebar narrower than the status cuts the count (at 26 columns, `fuzzy, 11 matc`). The mode leads, so it survives; the count is the part that is cut.
- (negative) The matcher is a dependency with its own `unsafe` SIMD code. The owner approved it as D4 named it.

Alternatives considered:

- `nucleo-matcher`: rejected; MPL-2.0 is not in the allowlist (`deny.toml`, `rules.md`).
- `fff-search`: rejected; a large tree, LMDB frecency, and a different result set (`research/dependency-survey.md`).
- `frizbee`: the same code under its old name; `neo_frizbee` is the newer release (D4).
- A setting alone, or a key alone: rejected by O3, which asks for both.

### Approved deviation: the welcome screen names fmc a file manager

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's welcome says it is a read-only viewer: the tagline `a quiet, read-only file viewer` (`scouter:src/ui/welcome.ts:46`) and the closing line `No editing. Just reading.` (`scouter:src/ui/welcome.ts:80`). fmc now creates, renames, copies, moves, and deletes files (the record "The file-manager operations are the one write path"), so both lines are false for fmc.

Decision (owner, 2026-11-27; tagline amended 2026-11-29): the tagline reads `A handy terminal file manager`, and the closing line reads `Space opens the menu.`, which names the key that opens the menu (`Space`, plan-00012). The stacked welcome below 80 columns uses the same two parts. The rest of the welcome stays Scouter's: the wordmark, the prompt, the key card, and the layout. At 80 columns Scouter's closing line is cut after `Just readin` (`research/scouter-inventory.md`, section 18); the new line is shorter and fits whole. The `--help` banner says `a minimal terminal file manager` for the same reason.

Consequences:

- (positive) The welcome matches what fmc does, and the menu key is named where a new user looks first.
- (negative) A text capture of the welcome differs from Scouter's on these two lines; a parity diff masks them.
- (negative) At 80 columns the closing line is still cut; a shorter line would fit, and the owner has not chosen one.

Alternatives considered:

- Keep Scouter's text: rejected by the owner, since it says fmc does not write.
- `Space: file menu.`: not taken; `Space opens the menu.` also fits at 80 columns and reads as a sentence.

### Approved deviation: files and folders open in other apps

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter has no action that opens a file or folder in another app. Its only subprocesses are `pbcopy` (`scouter:src/core/clipboard.ts:28`) and `git` (`scouter:src/diff/git.ts:54`); it never runs `open`, `EDITOR`, or `xdg-open`. The owner asked on 2026-11-27 for three actions: a file fmc cannot show opens with its default app (RI-14), the browsed folder opens in Finder or an editor (RI-15), and an Open With picker (RI-16) (`roadmap-00001-post-parity.md`, "Opening with other apps"; `plan-00017-open-with-apps.md`).

Decision (owner, 2026-11-28: every recommendation, O1 to O5 (a), and the go-ahead of plan-00017):

- D1. Every launch is `/usr/bin/open` with argv only: `["--", path]`, `["-a", app, "--", path]`, or `["-R", "--", path]`. The path follows `--` and no shell runs. Without `-g`, the app comes to the front, as a Finder double-click does. Stdin is null and the output is captured, so nothing reaches the terminal. A failure is `open`'s first stderr line. The timeout and the cap are `capture`'s (`services/mod.rs`), shared with git.
- D2. The apps for Open With come from one constant JXA script, run as `osascript -l JavaScript -e <script> -- <path>`. The script reads the path from `argv[0]` and prints one tab-separated line per app: the default mark, the Finder name, the bundle id (`-` when there is none), and the app path. `NSWorkspace.URLsForApplicationsToOpenURL` gives the apps and `URLForApplicationToOpenURL` the default. Measured on this Mac on 2026-11-28: 0.06 to 0.13 s, and a path with quotes or `$(…)` stayed data.
- D3. The list keeps the apps under `/Applications`, `/System/Applications`, `~/Applications`, and `/System/Library/CoreServices/Applications`, matched by path component. Helpers and caches elsewhere are dropped; a Chrome for Testing under `~/Library/Caches` appeared in the measurement. The default comes first, then the rest by name. An app is launched by its path, so two apps with one name stay apart.
- D4. A launch reports in the footer. Success shows `Opened <name> in <app>.` (2 seconds); `o` shows `Opened <name>.`, because `open` does not say which app it used. A failure shows `open`'s first error line, and no timer clears it. A launch runs on a worker and never blocks input.
- D5. The target is the selected row in the tree or the shown file in the reader. A folder is a target. A link goes to `open` as the link's path, which macOS resolves; fmc does not follow it. The target is inside the browsed root, because the tree and the reader reach only entries there.
- D6. The actions are deviations, recorded here and listed in `docs/parity.md`. The launch rules are in `rules.md`, "Launches".
- D7. No new dependency.
- O1. The keys in the tree and the reader: `o` the default app, `O` Open With, `e` the editor or Finder, `E` reveal in Finder. Each is rebindable in `keymap.json` (`open_default`, `open_with`, `open_in_editor`, `reveal_in_finder`).
- O2. `o` works on any file or folder, and a folder opens in Finder. The binary notice names the key.
- O3. `editor` is a string: an app name or an app path, passed to `open -a`. Empty, the default, opens the folder in Finder. It is not on the Settings page, as `file_associations` is not.
- O4. A file or folder row's context menu has an Open group: Open, Open With…, and Show in Finder. Empty space has Open Folder in Editor.
- O5. The picker is the context menu filled with app rows, and every context menu scrolls: its window shows up to sixteen rows, fewer on a short screen, and moves with the selection.

Consequences:

- (positive) The apps are the ones macOS already offers, through Launch Services, so fmc keeps no list of its own.
- (positive) Paths, app names, and the editor value reach `open` as argv, and the script takes its path as data; a test runs the script on a file whose name holds `$(touch …)` and checks that nothing runs (`services/launch_tests.rs`).
- (negative) The launches are macOS and Linux only; Windows stays out of scope (RI-22), as the rest of the file operations are.
- (negative) `o` cannot name the app it used, so its footer has no app name.
- (negative) The picker reads Launch Services at each `O` on a worker, about 0.1 s, and does not cache the list.

Amended (plan-00025, D4; owner, 2026-11-28): Linux launches, in `services/launch/linux.rs`. `o` and `e` run `xdg-open <path>`, and `E` runs `xdg-open <parent>`, since Linux has no standard reveal. An `editor` value or a picker row that names a `.desktop` file (its id or its path) runs `gtk-launch <id> <path>`; any other value is a program on `PATH` that gets the path as its one argument. `O` lists the apps for the file's MIME type (`xdg-mime query filetype`) from `gio mime <type>`, in macOS's order: the default first, then the rest by name. Without `gio`, or when it fails, the `.desktop` files of the XDG application folders that name the type stand in, with `xdg-mime query default` as the default. Every program runs with argv only, and no shell.

A Linux launch captures no output: a launched app keeps the stdio it is given, so a captured pipe would hold the worker until that app quits. The launcher is waited for up to 15 s and its exit status is the answer (`run`). A missing `xdg-open` or `gio` is a footer notice.

Consequences:

- (positive) The same picker, footer, and menu serve both platforms; only the argv and the listing differ, and both sets of argv and parsers are tested on every host (`services/launch_tests.rs`).
- (negative) Linux has no selection in the file manager, so `E` opens the folder rather than selecting the file.
- (negative) The app list depends on the desktop's MIME database and on `gio`; a desktop without either gets the fallback list, which can differ.

Alternatives considered:

- `std::process::Command::new("zed")` or `code`: rejected. A CLI is often not on `PATH` (`code` and `cursor` were not, on this Mac), and `open -a` goes through Launch Services.
- A Launch Services binding through `core-foundation` or `objc2`: rejected, a new dependency (D7).
- `lsregister -dump`: rejected, slow and undocumented.
- An editor command line such as `zed {path}`: rejected by O3(c), which needs a shell or a quoting parser.

### Approved decision: the file manager's name per platform

Context: the Open With picker's last row, the context menu's Show row, and the key help name the file manager. On macOS it is Finder. Linux has no Finder, so its name there is File Manager.

Decision (owner, 2026-11-29): `settings::FILE_MANAGER_NAME` is `Finder` on macOS and `File Manager` on Linux. It labels the picker row and the menu's Show row, and the picker's list drops an app of that name, as it drops Finder on macOS. `settings::FILE_MANAGER` stays the running-sentence form (`Finder`, `the file manager`). Windows' Explorer is not added. Rejected: a `cfg!` branch at each label. The key help is one neutral wording on every platform ("the file manager"): `docs/keymaps.md` must hold each help row exactly (`keys/tests.rs`, `keymaps_doc_lists_every_row`), and a per-platform label would need two rows there. So the macOS key page changes from "show the row in Finder" to "show the row in the file manager", and `docs/keymaps.md` says which app that is on each platform.

- (positive) One constant per label; the Linux menus and picker say File Manager, the proper name for the app.
- (negative) The macOS key help no longer names Finder.

### Approved deviation: the Trash per platform

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: the Trash is Finder's on macOS, and Finder refuses a link to the Trash (error -5000). On Linux, `trash` 5.4.0 with its default features uses the freedesktop Trash, which takes a link. Put Back is Finder's word; the file manager has its own restore.

Decision (owner, 2026-11-28, plan-00025 D5): the link refusal stays on macOS only (`services/write.rs` and `app/write.rs`, `cfg!(target_os = "macos")`). On Linux a link goes to the freedesktop Trash. The dialog's restore sentence is `RESTORE_ONE` and `RESTORE_MANY` in `fmc::settings`: "Finder's Put Back restores it." on macOS, "The file manager's Restore brings it back." on Linux.

Consequences:

- (positive) A Linux user can trash a link, which macOS cannot do through Finder.
- (negative) The Linux Trash is the freedesktop Trash in `~/.local/share/Trash`, not a file manager's own; a file manager without that Trash shows the entry only if it reads the standard location.

### Approved deviation: `:settings` opens the Settings page

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `Ctrl+,` arrives only through the kitty keyboard protocol (`docs/install.md`). A terminal without it cannot open the Settings page at all.

Decision (owner, 2026-11-28, plan-00025 D6): `:settings` and `:set` on the `:` command line open the Settings page on every terminal. `Ctrl+,` stays. Both open the same page (`app/command.rs`, `app/settings.rs` `open`).

Consequences:

- (positive) Every terminal reaches the settings page, and the page's writes stay the only writes to `settings.json`.
- (negative) Two commands open one page; the `:` line gains two words that Neovim does not have as settings commands.

### Approved deviation: a file the reader refuses opens in a hex view, or as text

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter refuses a file with a NUL in its first MiB with the binary notice (`scouter:src/core/files.ts:172`, `BinaryFileError` at `:59-61`; `scouter:src/app/app.ts:329-341,411-419`), whose three lines name the file and say it shows only UTF-8 text and images (`scouter:src/reader/binary-view.ts:60-69`). Text that is not UTF-8 is a footer error (`scouter:src/core/files.ts:178-184`). It has no other way to look inside such a file. The owner asked on 2026-11-28 for a text and a hex view from the notice, fast on files of several GiB, with `o` kept, and for a string search in the hex view (plan-00023; `research/hex-view-research.md`).

Decision (owner, 2026-11-28: every recommendation of plan-00023, O1 to O6, plus the string search):

- The notice keeps its title, name and size, and hint, and its last line is buttons: `t as text`, `X hex view`, and `o open in the default app`. A key or a click takes them. `t` and `X` are bound in the `browse` and `reader` contexts (`open_as_text`, `open_as_hex`), so they work whether the list or the reader has the focus, and they move the focus to the reader. In either view they switch to the other.
- A file that is not UTF-8 shows the same notice, with Scouter's refusal, `Only UTF-8 text files are supported.`, as its title, where Scouter shows it as a footer error. Images past 10 MiB or unreadable keep their footer error, and FIFOs and devices stay refused before their open.
- `t` reads the first 1 MiB into the reader as any text: search, wrap, selection, `y`, line numbers, and the `first 1 MiB` badge. Invalid UTF-8 becomes `�`; NUL, the C0 controls, and DEL become their control pictures (`␀`, `␛`, `␡`), so a NUL and an ESC still look different; tabs, line ends, C1, and bidi controls are as for any text (`reader/document.rs` `decode_lossy`). OpenTUI measures the pictures one cell wide (`app/hex_tests.rs`). The header's badge is `lossy`, and the text is not polled for changes.
- The hex view shows rows of an offset, the hex bytes in groups of eight, and an ASCII column. A row holds 32, 16, 8, or 4 bytes, the widest that fits the pane; the offset has eight hex digits, more past 4 GiB. Bytes take a colour by class: NUL `ignored`, printable ASCII `text`, ASCII whitespace `added`, other ASCII controls `accent_soft`, non-ASCII `modified`; the offset is `dim`. The header's badge is `hex`, and the footer shows the size, `hex`, and the position.
- The reader's scroll keys move it by rows: `j` `k`, `space` `b`, `^d` `^u`, `[` `]`, `gg` `G`, the wheel, and the bar. `:` followed by an offset (`0x1f40`, `8000`, `50%`) puts that offset's row at the top; any other line still runs as a command.
- `/` searches the whole file for a string: its UTF-8 bytes, ASCII case ignored, as the reader's search ignores case. The query is not searched while it is typed. Enter finds the first hit at or after the view's top, then the next; Shift+Enter, `N`, and `p` the one before; each wraps at the ends of the file. The search runs on a worker in 1 MiB chunks (`services/window.rs` `search`), and a newer search or a closed view stops it. The hit is marked in both columns in the search colours and brought half a screen into view when it was off screen. The prompt and the footer say `searching…`, then `at 0x…` or `no matches`. There is no hit count: a count reads the whole file, about 0.5 s per 2 GiB on this Mac, at each step. Measured live on 2026-11-28: a 2 GiB file with no hit answered `no matches` in about 1.5 s, and the view scrolled meanwhile.

Consequences:

- (positive) A file of any size opens and scrolls at once: only the rows on screen are drawn, and only the blocks around them are read (the decision record below).
- (negative) The hex view has no text selection: its rows are cells, not text. `y` copies the path.
- (negative) A file that shrinks while its view is open shows its new end only where fmc reads again; blocks already held keep their old bytes until the view is opened again.

Alternatives considered:

- One key cycling the notice, hex, and text: rejected by the owner (O1), since the order is hidden.
- A fixed 16 bytes per row with a sideways pan: rejected by the owner (O3); at 80 columns half the row would be off screen.

### A huge file is read in blocks on workers, never mapped

Context: the hex view must open, scroll, and jump on files of several GiB without a frame stall, and `rust.md` forbids file I/O on the UI thread. Measured on 2026-11-28 on 2 GiB files (`research/hex-view-research.md` §3): `read_at` through a 64 KiB block cache opens and reads the last page in 0.03 to 0.07 ms, a page scroll costs 2 µs, and a random jump 7.5 µs; a memory map is 5 µs faster per jump, and a file truncated under a map killed the process with SIGBUS (exit status 138).

Decision: `services/window.rs` reads one 64 KiB block per worker job with `std::os::unix::fs::FileExt::read_at`, opening the file read-only each time. The view (`app/hex.rs`) keeps up to 16 blocks (`reader/hex.rs` `Blocks`), asks for the blocks of the visible rows and one block either side at each paint, and drops the block farthest from the view when it holds too many. A block of a file no longer shown is dropped. A short block is the file's end: the view's size moves down to it. The rows are drawn by a `Custom` widget with `Painter::cells`, outside the reader's `ScrollBox`, which would need a content box of 134 M rows for 2 GiB. The formatter is fmc's own: 1.8 µs per screen, eleven times faster than `pretty-hex`, and it gives cells with colours. No new dependency.

Consequences:

- (positive) A file that shrinks reads short instead of crashing fmc.
- (positive) Memory stays near 1 MiB per open view, whatever the file's size.
- (negative) A row whose block is not back yet shows its offset with blank bytes for a frame or two.

Alternatives considered:

- `memmap2`: rejected. SIGBUS on a shrunk file, `unsafe`, and a new dependency, for 5 µs per jump.
- A long-lived worker that owns the file: rejected. A job per block needs nothing to stop when the view closes, and an open costs tens of µs.
- Reads on the UI thread: rejected by `rust.md`; a network volume can stall seconds.

### Approved deviation: `open_with` in settings.json and the Open With picker

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `O` needs a list of apps per kind of file. The owner wants the list macOS offers, with the apps set in `settings.json` first (RI-16, "a picker of relevant apps, or the ones set in `settings.json`").

Decision (owner, 2026-11-28, an amendment to plan-00017 that adds D8 and D9):

- D8. `open_with` is a JSON object: a glob pattern to an array of strings, each an app name or an absolute `.app` path, launched as `open -a <value> -- <path>`. A pattern matches with the matcher and precedence of `file_associations`: `Patterns<T>` in `reader/associations.rs` holds both tables, so the one pattern `file_associations` would pick for a file gives its apps. It is not on the Settings page. A bad entry is skipped with a notice that names its pattern: a pattern that does not parse, or a value that is not an array (the pattern is skipped); an item that is not a non-empty string (only the item is skipped).
- D9. The picker's rows, in order: (1) the configured apps, in their order; (2) the apps macOS lists, minus those configured (by `.app` path, or by a configured name equal to the display name) and minus Finder, the default marked `(default)`; (3) Finder, always last, even when the list is empty or fails. A file is revealed (`open -R -- <path>`) and a folder opens (`open -- <path>`). A configured app is not checked before its launch: `open`'s error shows in the footer. `O` works on files and folders. The list is read on a worker, and the picker opens when it lands for the target still shown.

Consequences:

- (positive) A kind of file can name its apps once, and the picker shows them first with no Launch Services call.
- (positive) One matcher serves the highlighting and the apps, so a pattern that wins for one wins for the other.
- (negative) An app named in settings but not installed fails at launch, not in the picker.
- (negative) The menu's scrolling changes every context menu: a long menu is no longer cut at its last row.

Alternatives considered:

- A second matcher for `open_with`: rejected; two precedence rules would drift apart.
- Checking the configured apps before the picker opens: rejected; it needs a lookup per name, and `open` reports the same error.
- The macOS list alone, without the setting: rejected by the owner's D8.

### Approved deviation: the footer shows the browsed root and the git branch

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's footer shows the selected file's or folder's path after the pill, cut from the left (`research/scouter-inventory.md:106-113`, Scouter `src/ui/footer.ts:198-228`). The reader's header already names the open file, so the owner found the path redundant (2026-11-28). The footer had also changed with the selection on the changes screen, so the same place named different things on different screens.

Decision (owner, 2026-11-28; `plan-00019-footer-root-branch.md`):

- D1. The footer's location is the browsed root, tildified, never the selected entry. Rejected: the selection's folder, and the root with the relative folder.
- D2. From 60 columns up, every screen shows it: the files, the reader, Settings, and the changes screen. The changes screen's selected path leaves the footer, and its diff header names the file. The owner narrowed this on 2026-11-28: below 60 columns the bottom bar keeps record 7's words and shows neither the root nor the branch.
- D3. The branch follows the root after a gap, as `⎇ <name>`, in the name's colour.
- D8 (owner, 2026-11-28). The label is dimmed: the folder part stays `dim`, and the last name and the branch take `muted` instead of `text`, so the label recedes behind the pill, a message, and the facts. Scouter draws the last name in `text`. A detached `HEAD` shows `⎇ <short hash>`. Outside a repository nothing shows. A repository with no commit shows its branch name, which git has before the first commit.
- D4. The branch is read with the browse poll, one git call per poll: `git symbolic-ref -q HEAD` (the name, with `refs/heads/` removed), and on a detached `HEAD` `git rev-parse --short HEAD`. `--short` is not used, because it prints `heads/main` when a tag has the same name. A checkout in another terminal shows within one poll, two seconds at the default interval. Since v0.16.0 a change to `HEAD` reaches the branch through file events within the debounce, and the poll reads it only while the watcher is off ("Decision: file events replace the browse poll"). The first poll is the first timer tick, so the branch shows about two seconds after start.
- D5. Fitting: the root is cut from the left first, down to `…/<last name>`; then the branch is cut from the right. A message replaces both, as it replaced the path.
- D6. The selection's path leaves the model: `Model.location`, `location_of`, `DiffInfo.location`, and the `OpenAt.shown` field that only named the footer's path are removed.
- D7. The branch clears when the browsed root changes (going up a folder), so a branch read for another root never shows. The next browse poll names the new root's branch (owner, 2026-11-28; `fix(footer): clear the branch when the root changes`).
- Decided (owner, 2026-11-28): the compact bottom bar stays as record 7 has it. A second footer row, and a branch in the compact top bar, were the other options and are not taken.

Consequences:

- (positive) The footer answers where the user is and on which branch, on every screen at 60 columns and wider, and the reader's header keeps naming the file.
- (positive) Opening a file or a folder no longer changes the footer's location, so there is one place to track.
- (negative) At 60 to 79 columns a long root is cut from the left, and the branch is cut only once the root is down to its last name.
- (negative) A branch change shows up to one poll late, and the first branch appears about two seconds after start.

Alternatives considered:

- The selection's folder, or the root with the relative folder: rejected by the owner's D1.
- Browse screens only: rejected by the owner's D2.
- A separate timer for the branch: rejected; the poll already runs git on the same folder.
- A Nerd Font icon for the branch: rejected by the owner's D3.

### Approved deviation: the prompts edit at a caret, by word and by line

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's finder query, its in-file search, and its footer prompts only add a character at the end and delete the last one. The caret is always at the end: the finder draws the `▎` after the query (`scouter:src/find/file-finder.ts:49-55`), and its keys edit with `query.slice(0, -1)` and `query + key.sequence` (`scouter:src/find/file-finder.ts:140-154`). The in-file search does the same (`scouter:src/reader/document-search.ts:38-52`). fmc's dialog name field already edits by word and by line through OpenTUI's `Input`. The owner asked that every text input take Ctrl or Option with the arrows (2026-11-28). Scouter has no `:` line; fmc's own takes the same edits.

Decision (owner, 2026-11-28):

- The finder's query, the in-file search, and the `:` line hold a caret. `←` and `→` move it by one character. `Option+←` and `Option+→`, and `Ctrl+←` and `Ctrl+→`, move it by word. `Option+Delete` and `Option+D` delete the word after it, and `Option+Backspace` and `Ctrl+W` the word before it. `Cmd+←` and `Ctrl+A` go to the start of the line, `Cmd+→` and `Ctrl+E` to the end, `Cmd+Backspace` and `Ctrl+U` delete to the start, and `Ctrl+K` deletes to the end. These are the dialog name field's keys (`line_edit.rs` `edit_of`), so a key does the same thing in every text input.
- A word is what OpenTUI's `Input` finds. The native rule at the locked 0.9.9 tag is `packages/native/src/edit-buffer.zig` `getNextWordBoundary` and `getPrevWordBoundary`, with the breaks in `utf8.zig` (`asciiLayoutWrapBreakKind`, `unicodeLayoutWrapBreakKind`, `isCjkAsciiTransition`, and `isWordBoundary`). The crate ships only the native query, so `line_edit_tests.rs` carries the cases of OpenTUI's own test, `tests/edit-buffer_test.zig` "word boundary and line end walks", with CJK positions in characters.
- An edit that changes the text runs what typing runs: the finder finds again and the list follows, and the in-file search finds its hits again. A caret move runs nothing, so it keeps the search's hit and the finder's list.
- While a prompt or a dialog is open, its edit keys reach it before the global bindings (`app/capture.rs` `prompt_takes`). So `Ctrl+←` and `Ctrl+→` edit the query and do not resize the sidebar. Plain keys, Esc, Enter, Tab, and `↑` `↓` keep their meaning, and `Ctrl+F` still flips fuzzy matching.
- The prompt's bar draws the caret where it is, with the same glyph and colours. A query wider than the bar shows the part around the caret, with `…` where text is cut. The wide footer's search prompt draws its glyph and count as the finder's bar does; it used to show the search's text as a notice.

Consequences:

- (positive) A typo in the middle of a query is fixed in place, and the same keys work in the finder, the search, the `:` line, and the dialogs.
- (positive) The word rule is OpenTUI's, so a word here is a word in the dialog's field.
- (negative) In the in-file search, `Ctrl+U` deletes to the start of the query while the prompt is open; it scrolled half a page before. `Esc` closes the prompt, and then `Ctrl+U` scrolls again.
- (negative) The word rule lives in OpenTUI's native library, which the crate does not ship as source. `line_edit_tests.rs` is the check: when OpenTUI moves, its test cases are read again from the new tag.
- (negative) The caret is a glyph, so it takes one column; a long query is cut around it.

Alternatives considered:

- Append-only prompts, as Scouter has: rejected by the owner's request.
- Unicode word segmentation: rejected. It would differ from the dialog's field, which OpenTUI draws, and it needs a crate the owner has not approved.
- OpenTUI's `Input` for each prompt: rejected. Each prompt is a `Text` in a bar the app paints, and an `Input` takes the keyboard focus, which the prompts keep for the list and the reader.

### Approved deviation: local images draw as pictures in rendered Markdown

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's rendered Markdown draws `![alt](path)` as its alt text styled as a link, and an HTML `<img>` or `<picture>` as text. Its preview has no image handling (`scouter:src/reader/code-view.ts:132-142`, `defaultRender()`), and OpenTUI 0.9.9's Markdown has no image block (`opentui-sys-0.9.9/src/generated.rs:483-493`): the inline hook sees the link target, and `![](a.svg)` draws nothing. The owner asked on 2026-11-28 whether the preview can show images (plan-00021), then for the real pictures in the README's logo (plan-00022).

Decision (owner, 2026-11-28, plan-00021 D1 to D3 and D5 to D7; plan-00022 D1 to D3 and D6): a local image that is a top-level paragraph of its own draws as the picture, and so does an HTML block that is one `<img>` or `<picture>` among headings, paragraphs, divs, links, and centres. The picture is as wide as its HTML `width` in pixels (8 px a column) or its own width, never wider than the pane, and no taller than about three fifths of the viewer. A `<picture>` takes its `(prefers-color-scheme: dark)` source in the dark theme and its `<img>` source otherwise, and the picture changes when the theme does. `align="center"` on the image or a wrapper, and a `<center>` wrapper, centre it. A remote image, an SVG, a path outside the browsed root, a missing file, a file over 10 MiB, a format fmc does not show, and a file that does not decode draw the box instead: three text rows in a frame, with the reason. Until its picture is decoded, a box keeps the picture's rows, so the lines below do not move. `Enter` and a click open the picture in the image view as before, and `Ctrl+o` returns to the Markdown. The source view (`m`) shows the file as written.

Mechanics: the rendered view rewrites the source before OpenTUI reads it (`ui/markdown_images.rs`). A lone image paragraph, or an HTML image block, becomes a fence whose info string carries the source (an HTML block's lines joined onto one line), and the fence keeps the block's line count, so the git signs and the search keep their rows (`reader/images.rs` `parse_html`, `reader/html.rs`). The fence's renderer (`ui/markdown_pictures.rs`) returns an `ImageView` for a decoded picture and the box otherwise, sized by explicit columns and an aspect ratio of the picture's pixels times the cell aspect (`widget/image.rs`, `fitted_size`). The native library decodes only on the thread that owns its context (`opentui-0.9.9/src/native/context.rs:31`), so a worker reads the file's bytes (`services::fs::open`), and the UI thread decodes each picture once. The decoded handles are kept in a cache of 32 by path and modification time (`Pictures`), and a rebuild of the document takes them again.

Consequences:

- (positive) An image reads as what it is: the picture, at its size, in place. The README's logo draws as a picture, and `Enter` or a click opens it at full size.
- (positive) Search finds a picture by its alt text and counts it once, and the git signs keep their place beside the block.
- (negative) Each picture decodes once on the UI thread, when its bytes arrive: up to 10 MiB, so a large file can pause one frame.
- (negative) A picture's width is its pixel width at 8 px a column, since fmc does not read the terminal's cell width, so a terminal with wider or narrower cells shows it at another width.
- (negative) On a terminal without a graphics protocol, `ImageProtocol::Auto` draws the picture in coloured blocks, which is coarse.

Deviations from plan-00022 as written, found while building it:

- D5 (decode off the frame): the worker reads the bytes and the UI thread decodes them once. The native `Context` is `Rc`-based, so a worker cannot decode (`opentui-0.9.9/src/native/context.rs:31`).
- D5 (cache key): the key is the path and the modification time, with no target size, since the native paint fits the picture into its rectangle (`packages/native/src/scene.zig:3207`).
- D3 (60 percent of the viewer): the cap is in rows, from the viewer's height at paint. A percent of the parent cannot reach the viewer's height, since the parent is the document's block.
- D3 (width): the width is set in columns from the text's width at paint, not left to layout. In the spike, a maximum width was ignored when a width was set, and a box with no width did not take its maximum.

Alternatives considered:

- Boxes only (plan-00021 D1), superseded by the owner's decision for real pictures (plan-00022 D1).
- A decode on a worker: rejected, since the native context is not `Send`.
- Remote images fetched over HTTP, and SVG rasterised: rejected by the owner (plan-00021 D3). Each needs a client or a rasteriser the approved dependencies do not hold.
- A marker `[image: alt]`: rejected by the owner (plan-00021 D1).

### The Nix package lists libxcb and wayland as runtime dependencies for the clipboard

Context: OpenTUI's Linux clipboard dlopens `libxcb.so.1` and `libwayland-client.so.0` on the first copy, when `DISPLAY` or `WAYLAND_DISPLAY` is set (`packages/native/src/clipboard/linux.zig:352`, `:387`, from `clipboard/host.zig:1542`). fmc's yank reaches it: `scroll.rs:88` calls `App::copy_to_clipboard`, which creates the service on first use (`opentui-0.9.9/src/app/clipboard.rs:40`, `:61`). A failed load falls back to OSC 52 with no message. The same binary dlopens `libasound.so.2` and `libpulse.so.0` (miniaudio, `src/vendor/miniaudio/miniaudio.h:28548`, `:31075`), but only when an audio engine starts (`src/audio.zig:1005`). fmc creates none (`opentui-0.9.9/src/audio/mod.rs:80` is `Audio::new` alone), so no path reaches them.

Decision (owner, 2026-11-29): `flake.nix` sets `runtimeDependencies` to `pkgs.libxcb` and `pkgs.wayland` on Linux. autoPatchelf adds their `lib` directories to the executable's RUNPATH (`pkgs/by-name/au/auto-patchelf/source/auto-patchelf.py`, `runtime_deps` for a dynamic executable), and dlopen searches that. The `nix` CI job reads the RUNPATH with `readelf` and fails when either is missing. `libasound` and `libpulse` are not added: nothing loads them. Add them with the feature that starts an audio engine.

Alternatives considered:

- A wrapper that sets `LD_LIBRARY_PATH`: rejected, since it changes the environment of every process the app starts.
- `DT_NEEDED` on both libraries: rejected, since a missing library would stop the start, not only the copy.
- (positive) A copy works on a Nix Linux desktop with no change to the environment.
- (negative) The closure gains two libraries. A missing entry is silent until a copy, so only the CI check catches it.

### Decision: fmc is its own reference; the origin project is credited, not matched

Context: fmc began as a port of Scouter v0.3.4 (commit `434d000f`). The rules asked for cell-for-cell parity, so each difference was an approved deviation with its record and a line in `docs/parity.md`, and each commit that ported a behaviour carried a `Scouter-Base` trailer. By 2026-11-29 fmc had grown past that baseline (the folder operations, the Markdown and Mermaid views, the Settings page), and each new behaviour had to be argued as a deviation from a reference the app no longer follows.

Decision: fmc's own behaviour is the reference. A change of behaviour is a decision with its record in this file, like any other. The origin project stays credited in `README.md`, and the rules no longer ask for the baseline trailer or a deviation line (owner, 2026-11-29; plan-00026 D1).

Consequences:

- (positive) A new behaviour is judged on its merits and its own tests, not on whether the origin had it; the folder view, Markdown, and the update plans need no deviation record each.
- (negative) No automatic check against the origin remains. A regression in a behaviour fmc inherited is caught by fmc's tests and live runs only.

Alternatives considered:

- Keep the parity rule and tidy the comments only — rejected: the folder view, Markdown, and the update plans each break parity, so the rule would be broken in every release.

### Decision: the rendered Markdown view draws as GitHub does, where a terminal can

Context: the owner's screenshot of fmc's README (2026-11-29) showed code blocks with no panel, a table whose first column took half the width, and HTML as source. The rendered view followed OpenTUI's default look, which was chosen for parity with Scouter (`research/scouter-inventory.md` §7). With the parity goal retired, the reference is GitHub's rendering, which the README and most of the Markdown fmc reads were written for.

Decision (owner, 2026-11-29, plan-00027 D1): each element follows GitHub's rendering where a terminal can draw it. Headings are unchanged: each keeps its `#` marker and gets no rule underneath (plan-00027 D4, the owner's choice; the 2026-11-27 record above stands). Bullets stay `-`, since the engine has no bullet option. Footnotes and math are out of scope.

Consequences:

- (positive) A README and a docs page read the way they read on GitHub: code on a panel, badges as chips, tables that fit their cells.
- (negative) The rendered view no longer matches Scouter's Markdown look; the source view (`m` again) is unchanged.

Alternatives considered:

- Keep the engine's look and wait for parity work — rejected by the owner: the screenshot is the reason for the change.
- Hide the heading markers and draw GitHub's rule under H1 and H2 — rejected by the owner (D4).

### Decision: a `code_bg` theme role paints code panels and code spans

Context: OpenTUI's code blocks take their background from `MarkdownColors.code_bg`, and fmc passed a transparent one, so a block had no panel. A block with a search mark is drawn by fmc's own renderer, which also had no fill. No palette token named a code background.

Decision (owner, 2026-11-29, plan-00027 D2): `Palette.code_bg` is a token of every palette. The built-in dark pair uses `#1c1f26` and the light pair `#f6f8fa` (GitHub's code background). A theme file may set `code_bg`; without it, the value is `bg` mixed halfway toward `sel`, which keeps every bundled theme and every user theme that predates the role working. The view paints it behind a fenced block (the engine's default block, and fmc's renderer with a mark), and `markup.raw` paints it behind an inline code span.

Consequences:

- (positive) A code block is a panel, and an inline code span is a chip, in every bundled theme.
- (negative) The bundled themes' code background is derived, not chosen per theme; the owner can set `code_bg` in a user theme to change it. The source view of a Markdown file shows code spans on the same chip, while its fenced blocks keep no fill (`markup.raw.block`).

Alternatives considered:

- A fixed code background for every theme — rejected: it ignores the theme's own page and selection colours.
- Editing the 16 bundled theme files to add `code_bg` — rejected for now: the files are the bjarneo/editor catalog, and a derived value is the same rule for all of them.

### Decision: tables are as wide as their cells, with light borders and no header fill

Context: OpenTUI's default table is a grid whose columns share the spare width evenly (`opentui-0.9.9/src/widget/text_table.rs:13-22,226`), so a README's two-column table gave its first column half the width. Its header is styled by the `markup.heading` scope, which the source view of a Markdown file shares for its table cells (`queries/markdown/highlights.scm`).

Decision (owner, 2026-11-29, plan-00027 D3): the rendered view sets `ColumnWidthMode::Content`, one cell of padding on each side, and borders in the theme's `border` colour. Alignment and wrapping stay the engine's. The header is bold in the heading colour, with no fill: a fill needs a header style the engine does not offer, and the only scope that reaches it is the source view's table scope, which would fill every source table cell. This is a deviation from D3 as drafted (the header on `code_bg`).

Consequences:

- (positive) Each column is its widest cell plus two cells of padding, so a short key column stays short.
- (negative) The header row has no background, unlike GitHub's.

Alternatives considered:

- A header fill through the source scope — rejected: the source view's pipe table cells use the same scope, so every source cell would be filled.
- A custom table widget — rejected: the engine's table already wraps and aligns, and a second one is more code to keep in step.

### Decision: links lose the underline and keep the address where OSC 8 is missing

Context: the engine underlines a link's label and its URL with the `markup.link` scope, and a terminal without OSC 8 prints the URL in brackets after the label, so the address stays visible.

Decision (owner, 2026-11-29, plan-00027 D5): the label and the URL keep the link colour and lose the underline. The `(url)` suffix stays in terminals without OSC 8: hiding it would lose the address.

Consequences:

- (positive) A link reads as a coloured word, as on GitHub.
- (negative) Without the underline, a link is told apart from text by its colour only.

Alternatives considered:

- Keep the underline — rejected by plan-00027 D5: it is the one visual cue GitHub drops for links.

### Decision: GitHub alerts colour their label, and the quote bar keeps the quote colour

Context: a GitHub alert is a blockquote whose first line is `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`. The engine draws every quote bar in one colour for the whole document (`opentui-0.9.9/src/widget/markdown.rs`, the quote's `border_color(styles.quote_border)`), so a bar cannot take a colour per alert, and the marker is text the inline hook sees.

Decision (owner's plan decision D6, amended by the coordinator on 2026-11-29: option (a)): the hook replaces the marker with a label, the icon and the title, in the alert's colour and bold. The bar stays the quote colour. The colours are palette roles, so each theme sets them: note is the accent, tip the added colour, important the keyword colour, warning the modified colour, and caution the error colour. Icons: `ℹ` note, `✦` tip, `‼` important, `⚠` warning, `✖` caution.

Consequences:

- (positive) Each kind reads at a glance, in every bundled theme, with no engine change.
- (negative) The bar is not coloured per kind, unlike GitHub's.
- (negative) The label is in the palette's colours, not GitHub's, which the coordinator accepted on 2026-11-29.
- (positive) Only a quote's marker is labelled: the quote pass writes a backslash before it (`\\[!NOTE]`), which the engine reads as nothing and the hook sees in the paragraph's source. A `[!NOTE]` outside a quote stays text (fixed in phase 3, the coordinator's instruction of 2026-11-29).

Alternatives considered:

- A custom alert box with its own bar colour — rejected for this release: the body's inline Markdown would have to be drawn again.

### Decision: a badge row is chips, drawn by the inline hook from the shields.io colour

Context: a README's badges are linked images, `[![alt](src)](href)`, which the engine draws as the alt text, a link, and the URL in brackets. The hook receives each span's style, so a span can take a background, and it receives the paragraph's source (`InlineContext.source`), which names the badge's colour.

Decision (owner's plan decision D7, checked on 2026-11-29): a paragraph whose content is only linked or bare images from remote SVG or shields.io sources is drawn as chips. Each chip is the alt text (or the shields.io label and message from the path when the alt is empty) on the shields.io colour (a named colour or a hex `color` parameter or last path part, with shields.io's standard names), else the accent, in bold white. Chips are separated by a space and the URL suffixes are not drawn. Nothing is fetched. A badge's colour is read from its URL only: the image itself is never read.

Consequences:

- (positive) The README's badge row reads as chips, in the colours its URLs name.
- (negative) A paragraph that mixes a badge with text is not a badge row, and keeps its engine look.
- (negative) The chip text is white on the colour; a light colour such as yellow has less contrast.

Alternatives considered:

- Bold text in the badge colour with a `▌` lead, no background — not needed: the hook can set a background per span.

### Decision: simple HTML is rewritten as Markdown, line for line

Context: the rendered view showed raw HTML as source (`opentui-0.9.9/src/widget/markdown.rs`). A README uses `<br>`, `<kbd>`, `<details>`, `<summary>`, `<p align>`, and comments. Search and the git signs count lines of the prepared source, so a rewrite must keep every line.

Decision (owner's plan decision D8, amended by the coordinator on 2026-11-29: `<br>` is a space): `reader/html.rs` `simplified` rewrites, line by line, `<br>` to a space within its line; `<kbd>` to an inline code span; `<summary>` to `▸ ` and its close to nothing; a comment, including one across lines, to nothing; and the wrappers `<p>`, `<div>`, `<details>`, `<center>`, `<sub>`, `<sup>`, and `<small>` to nothing, keeping their text. Fenced code and code spans are left alone. The rewrite runs last in `ui/markdown_images.rs` `prepared`, after the front matter and the boxes, so every site that reads the prepared source reads the same text.

Consequences:

- (positive) A README's `<br>`, `<kbd>`, and `<details>` read as they do on GitHub, and the line count holds for search and the signs.
- (negative) `<sub>`, `<sup>`, and `<small>` are not dimmed: the text is plain, since a source rewrite cannot style it. Accepted by the coordinator on 2026-11-29.
- (negative) `<details>` is not folded: its body shows, as D8 says.

Alternatives considered:

- A line break for `<br>` — rejected by the coordinator: it adds a line, which breaks the line count the search and the signs rely on.

### Decision: an image table is a stack of picture cards, and the source lines of the view are mapped back to the file

Context: a README's screenshot table, `<table>` with a picture and a caption in each cell, is HTML the engine shows as source. Drawn as pictures, each cell is a box and its caption, so the table grows in lines: four cells take twelve source lines in place of the table's ten. The git signs and the rendered search read the source by line (`ui/markdown.rs` `block_lines` feeds `reader/rendered_signs.rs`), so a longer view would put every line below the table out of step with the file.

Decision (owner's plan decision D9, with the coordinator's choice on 2026-11-29: let the table grow and map the lines): `reader/tables.rs` `cards` writes each `<img>` in a cell as a box fence and the cell's text without the images as a paragraph, and it reports for each line of the result the source lines it came from (`Cards::from`). Every line of a table comes from the table's lines. `ui/markdown_images.rs` `prepared_lines` keeps that map with the text, and `ui/markdown.rs` `block_lines` returns each block's source lines through it, so the signs read the file's lines. The search reads blocks by index, and each block is drawn at its own top (`block_tops`), so a hit below the table lands on its own block. A table with no image, or one in a fence, is left as source.

Consequences:

- (positive) The README's screenshots draw as pictures with their captions, and the lines below the table keep their git signs.
- (negative) A changed table marks every card made from it: the card's bar covers the table's lines, since a card cannot name its own line.
- (negative) A cell's links (`<a href>`) are not links in a card's caption: the caption is text. A limit, not a decision.

Alternatives considered:

- Packing the captions into the box fences so the line count holds — rejected: the box format would carry the caption, and four cards still take more lines than the ten a README's table has.
- Keeping the table as source — rejected by the owner: the screenshots are the point of the table.

### Decision: the code panel's language is an option, `code_language`, off by default

Context: the panel names its fence's language (the record above). A language name on every panel adds a label to each block, and the owner's screenshot of the README (2026-11-29) showed the label row as an empty band above the code when it was alone on its row.

Decision (owner, 2026-11-29): `code_language` in `settings.json` (a boolean, default `false`, on the Settings page in the Reading group) turns the label on. When it is on, the label sits on the panel's top padding row, in the top-right corner, dimmed; it takes no extra row. The panel is symmetric: two columns of padding left and right of the code, and one panel row above and below it, whether or not the label is on. The line map is unchanged: the panel is drawn from the same source lines, so the signs and the search read the same blocks.

Consequences:

- (positive) The label is off by default, so a README reads as the owner's screenshot did before the option, with the panel padding.
- (negative) A panel is two rows taller than the code, one above and one below; a block of three lines is five rows.
- (negative) The Settings page edits sixteen keys, not fifteen.

Alternatives considered:

- A label on its own row above the code — rejected by the owner: it reads as an empty band.

### Decision: a highlighted fence's panel names its language, and an unhighlighted fence has no label

Context: the engine picks a fence's renderer by the filetype its info string resolves to, and a renderer is registered for each name fmc highlights (`opentui-0.9.9/src/widget/markdown.rs`, `code_block`). A fence with no language, or one fmc does not highlight, gets no renderer, so no hook can add a label to it. A renderer cannot be registered for every fence: the names are not known until the document is read.

Decision (owner's plan decision D10, the coordinator's choice on 2026-11-29: label the highlighted languages and record the limit): each highlighted fence's panel shows the info string's first word (`sh`, `rust`) in the top-right corner, dimmed, with a column of padding on each side, on a row above the code. A fence without a highlighted language keeps the engine's look with no label. The same panel draws with and without a search mark, so the marks and the count do not change.

Consequences:

- (positive) A highlighted block says what it is, at a glance, in every bundled theme.
- (negative) A plain fence and a fence in a language fmc does not highlight have no label.
- (negative) A highlighted panel is one row taller than before, for its label. The git sign of a changed block covers the label row as well.

Alternatives considered:

- Register a renderer for every language the document names — rejected for this release: it adds a registration step per document, and the unlabelled fences would still need the engine's look.

### fmc remembers the UI state for each browsed folder

Context: The state file held one set of values for every folder. Each instance wrote all of them from its start copy, so two fmc instances in different folders overwrote each other's choices, and the last one to quit won. The owner asked for state that is path-aware (plan-00026, 2026-11-29).

Decision: `meta/state.json` holds `{ "roots": { "<root>": { "used": <unix seconds>, <the seven keys> } } }`, one entry per browsed folder, and each remembered key is kept per folder. The root is the folder's canonical path (`services::state::root_key`), so a folder opened through a link or another spelling has one entry. A folder with no entry starts from the six keys of the most recently used entry, and not from `find_mode`, so a new folder still starts at the `find_mode` in `settings.json`.

Consequences:

- (positive) Two instances in different folders keep their own values, and a new folder starts like the last one, so a new project does not reset every choice.
- (positive) The entries are ordered by `used`, which is what the cap in the next record needs, with no second file.
- (negative) A path that is not UTF-8 is written lossily, so two folders whose paths differ only in such bytes share one entry.
- (negative) The file grows with each folder used, up to the cap in the next record.

Alternatives considered:

- Dotfiles only, per folder — rejected: the owner asked for path-aware state as a whole.
- One state file per folder — rejected: more files, deletes, and a hash scheme.
- A new folder starts from the defaults — rejected: every new project would lose the layout and the wrap the owner set.
- Seeding `find_mode` too — rejected: a copied flip would reach a folder the owner never changed, so a hand edit of `settings.json` could not reach it.

### A save takes one lock and writes only the keys it changed

Context: A save wrote every remembered value from its instance's start copy, so a later save lost the changes another instance had made (a lost update). Also, a saved `find_mode` outranked `find_mode` in `settings.json` in every folder, so a hand edit had no effect once any state existed. The lock needs no crate: `std::fs::File::lock` is stable since Rust 1.89, and an exclusive lock on the `meta` folder's descriptor blocks a second process (a two-process check on macOS, plan-00026).

Decision: a save of the state locks the `meta` folder exclusively (`services::lock_folder`), re-reads `state.json`, sets only the keys this instance changed since its last save, under its own folder, sets `used`, writes the file, and unlocks. The settings file's write (`services/settings.rs` `update`) takes the same lock, so the two never interleave. When the folder cannot be locked, the save goes ahead unlocked, as before. A Settings-page change of `find_mode` is saved for its folder the same way as a `Ctrl+F` flip (the coordinator's option 1 within the owner's go-ahead, 2026-11-29), so `find_mode` in `settings.json` applies only to folders where the user never changed it.

Consequences:

- (positive) Two instances that change different keys both keep them, and a hand edit of `find_mode` reaches every folder the user has not changed.
- (positive) The save runs on a worker, so the lock never holds the UI.
- (negative) Where the folder cannot be locked, a lost update can happen again, and nothing tells the user.
- (negative) A folder that already holds a flip keeps it when `find_mode` changes on the Settings page.

Alternatives considered:

- A lock file beside `state.json` — rejected: it adds a file to `meta/`, and the folder's own descriptor locks the same place.
- The saved state wins over `find_mode` for every folder (plan-00020, D5) — rejected: one save of a flip would stop every hand edit of `settings.json`.

### At most 50 folders are remembered, and the state file is owner-only

Context: The state file lists folder paths, which the flat file did not. Its size must stay bounded. A folder that is missing, such as one on an unmounted drive or a folder moved away, may be back later.

Decision: `state::MAX_ROOTS` is 50. A save drops the least recently used entries past that count, by `used`. A folder whose path is missing keeps its entry, so an unmounted drive keeps its choices. `services::save_private` is the only writer of `state.json`, and it writes mode 0600 whatever the old file had. The settings file keeps its mode, since it lists no folder.

Consequences:

- (positive) The file has a fixed upper size, and only its owner can read the folder paths in it.
- (negative) The fifty-first folder used forgets the least recently used one, with its choices.
- (negative) A deleted folder keeps its entry until it ages out, because a save does not check that a folder exists.

Alternatives considered:

- Dropping the entries of missing folders at each save — rejected: an unmounted drive would lose its choices.
- No cap — rejected: the file would grow with every folder ever opened.
- Mode 0600 on `settings.json` as well — rejected: that file lists no folder, and a save keeps the mode the owner gave it (the record "fmc writes its settings.json, atomically").

### The old flat state file reads as empty, with no migration

Context: Until this change `state.json` held the seven values for the whole app, with no `roots`. The project is early-stage and keeps no backward compatibility (`rules.md`, "Dependencies").

Decision: a text with no `roots` object holds no entries, so the first start after this change uses the defaults and the `find_mode` in `settings.json`, and the first save replaces the file. No migration code is written.

Consequences:

- (positive) No migration code to keep or test.
- (negative) The choices kept from earlier runs (the widths, wrap, the changes view, dotfiles, and the finder's matching) reset once, for every folder.

Alternatives considered:

- Moving the flat values into one folder — rejected: the values belong to no folder, so the first folder would inherit choices made in another.
- Keeping the flat keys as a fallback — rejected: a shim the early-stage rule removes.

### The settings file takes nine more keys, and the Settings page edits fifteen

Context: The settings file had eleven keys. Several behaviours the owner might want to change were constants: the changes view's context (3 and 12 lines), the tab width (4), the Markdown pictures (always on), the Nerd Font icons (always), mouse tracking (always on), the 1 MiB text cap, the 2-second poll, and the names the file list hides. The owner asked to complete the settings (2026-11-29).

Decision: nine keys, each in the schema and the file, with its range or list:

- `hidden_names` (list of names, `[]`): added to the built-in list in every folder. Read at start, and not on the page.
- `diff_context` (0 to 50, `3`) and `diff_context_wide` (0 to 200, `12`): on the page, in the Reading group.
- `tab_width` (1 to 8, `4`), `images` (`true`), and `max_text_size` (whole MiB, 1 to 16, `1`; plan-00033 D4): on the page, in the Reading group. `images` off keeps each Markdown picture box with its name and rows, without the picture.
- `icons` (`"nerd"` or `"plain"`, `"nerd"`): on the page, in Appearance. `plain` draws the folder marker and no file glyph, and the marker keeps the same two columns.
- `mouse` (`true`): read at start, and not on the page.
- `poll_seconds` (1 to 60, `2`): on the page, in Browsing. A check that takes long waits three times its own time, between the interval and fifteen times it (`app/poll.rs` `backoff`).

The number dialog names the range ("Type a whole number from 1 to 60."). The defaults are the values the constants held, so the screens draw as before. Not exposed: the Trash confirmation (the one guard before a delete), the protective caps in `services/git.rs`, `diff/change.rs`, `services/launch.rs`, and `services/mod.rs`, and the keymap (`keymap.json`). The remembered choices (`wrap`, `dotfiles`, `sidebar_width`, the changes view) are state, not settings (the first record of this group).

Consequences:

- (positive) Each behaviour the owner asked to change has a key, and the defaults keep every screen as it was.
- (positive) The schema lists each key, and the settings tests check each key against it.
- (negative) The page has fifteen rows. At 80x24 the list is taller than the content area, so it scrolls: the record "The Settings page's list scrolls to the selection" below.
- (negative) `mouse` and `hidden_names` are not on the page, and `mouse` needs a restart.

Alternatives considered:

- Keeping the constants — rejected by the owner (plan-00026, D10).
- Exposing the Trash confirmation or the protective caps — rejected: the confirmation is the one guard before a delete, and the caps stop a runaway read or subprocess.
- A Settings-page editor for `hidden_names` — rejected: a list needs an editor the page does not have, and that is out of scope.

### The Settings page's list scrolls to the selection

Context: The page's fifteen rows, with their headings and blank lines, are 20 lines, and a content area at 80x24 holds 14 of them beside the key line, the help line, and the padding above the list. The page clipped after the Reading group, so Icons and the theme rows could not be seen or reached. The owner chose a scrolling list (2026-11-29).

Decision: the list is a window of its lines. `ui/settings.rs` `lines` lists each blank line, heading, and row in order, and each one is a view that the paint hides when it is outside the window (a hidden view takes no space). The window's height is the content area's rows less the four under the list (the padding, the key line with its blank line, and the help line), so the key and the help keep their place. `app/settings.rs` `fit` sets the height at each paint from the same viewport the tree uses (`app/mod.rs` `paint`), and `window_top` moves the window the least distance that keeps the selected row in it: a move down stops with the row last, a move up with it first, and a page that fits never moves. The first paint starts at the top, as before. The page has no wheel input and no click selection, and none is added.

Consequences:

- (positive) Every row can be reached at 80x24, and the key and help are on screen with any selection.
- (positive) A page that fits (120x40) draws as before.
- (negative) A group heading scrolls out of view with its rows, so a selection at the top of a group shows the heading only while the window still holds it.

Alternatives considered:

- An OpenTUI `ScrollBox` around the list — rejected: it brings its own wheel scroll, which the page does not have, and its offset is set in cells from a laid-out position that the paint does not measure.
- Dropping the blank lines between groups, or shrinking the rows — rejected: the page keeps its current form, and the rows would still not fit at 24 rows.
- Taking the window's height from the layout's measure — rejected: the first paint has no measure, and the tree's list takes its height from the viewport too.

### Decision: a selected folder shows its contents as a table in the reader

Context: a folder selected in the list left the reader as it was (auto-preview, the record above). The owner asked (2026-11-29) for the selected folder's contents with size, permissions, owner, type, and more, in columns the user picks, with `q` still closing the view to the welcome screen. This record supersedes the line "A folder leaves the reader as it is" for folders; a file's preview is unchanged.

Decision (owner, 2026-11-29):

- A selected folder previews as a table in the reader, on the same 100 ms debounce as a file (`app/preview.rs` `moved` and `due`). The table replaces the shown document as a file's preview does, and neither moves the focus nor records a jump. The reader's header gives the folder's path and two quiet badges: `folder` and the entry count (`1 entry`, `N entries`).
- The table has a header line and one row per entry, in the tree's order: folders first, then names in collation order, with the dotfile and hidden-name rules of the tree (`explorer/folder.rs`, `services/fs.rs` `folder_rows`).
- `q` closes the table to the welcome screen as it closes any shown item (`app/reader.rs` `close`). Enter on a folder still toggles it in the tree, and the focus stays on the list. With the reader focused, the scroll keys move the table's rows; its bar and wheel move it too. No key is added.
- The columns: `name` first, always, cut at its start with `…`; then the columns `folder_columns` names (the next record). `kind` is a file's lowercase extension (`file` without one, `other` for a device, pipe, or socket), `folder`, or `link → <target>`, as the tree's icon lookup reads the extension. A link's size is its `lstat` size. Both are provisional: the owner accepted them for this release and may change them.
- The git column is the tree's mark glyph and colour, keyed by the path relative to the root (`diff/marks.rs`, the same `git::marks` the browse poll reads). It runs no git subprocess of its own. Superseded (2026-11-30, plan-00031 D12): the table has no git column, and the mark's colour names the row ("Decision: the folder table's preview shows the path, the parent line, the details, and the mouse").
- The listing runs on a worker and is answered by an event, with the generation of the request: an answer for an older listing, or for a folder no longer selected, is dropped (`app/folder.rs`). The `items` count runs only for the rows in view, each counted up to 1001 entries, and is kept by path and modification time (`services/fs.rs` `count_folders`). The paint reads only the visible rows.
- A link to a folder shows no table. The tree lists a link as `Kind::Link`, not as a directory, so `tree::is_folder` is false and the reader keeps what it showed (`app/preview.rs` `due`). Only a real folder shows its table. The coordinator accepted this for the release (2026-11-29). The table does not follow a link, as the writes do not (`rules.md`, "Writes").

Consequences:

- (positive) A selected folder shows what it holds, and each file's details are one glance away without a key.
- (positive) A file or a folder selected after it replaces the table, so the reader always shows the selection.
- (negative) The table shows the folder as it was listed until a file event in that folder re-lists it ("Decision: the shown folder's table and a linked worktree refresh on file events"); a change the watch does not report shows when the folder is selected again.
- (negative) `o` and the jump history ignore a folder: `Shown::path` does not name a folder, so a folder table is not a place to jump back to.

Superseded in part (plan-00030, 2026-11-29 to 2026-11-30): the scroll keys move a cursor, not only the view, and the table has its own keys, focus, and file actions ("Decision: the folder table has a focus, a cursor, a visual range, and its own keys"; "the folder table's rows take the file actions, through one target"). A folder shown in the table is a jump place, so `o` and the jump history now take a folder from the table's cursor, not from the shown path.

Alternatives considered:

- Keeping the reader as it was for folders (the record above) — superseded: the owner asked for the view.
- A separate pane beside the reader — rejected: the narrow tiers have no room for a third pane, and the reader already owns the content area.
- A modal table opened by a key — rejected: it adds a key and a focus state, and the owner asked for no new keys.

Recorded 2026-11-29.

### Decision: folder_columns sets a folder's columns, and the name always comes first

Context: the folder view needs columns the user picks. A fixed set would show the same columns to everyone, and a Settings-page editor for a list is outside this release's scope.

Decision (owner, 2026-11-29): a settings key `folder_columns`, an array of column names in display order:

- The names are `git`, `size`, `modified`, `permissions`, `owner`, `group`, `kind`, and `items`. The default is `["git", "size", "modified", "permissions", "owner"]`. `[]` shows the name alone.
- An unknown name is skipped, and its notice names it (`settings.json: folder_columns "<name>" is not a column; it is skipped.`), on the route the other keys use in `settings::parse`. A value that is not a list keeps the default. A list item that is not a string is skipped with its own notice.
- The key is read at start, as the keys the Settings page does not edit are, so a change to the file applies at the next start. Each folder's table takes the columns that start read; the key is not on the Settings page.
- The schema lists the names (`settings::schema`), and `settings_tests.rs` checks the property, the default, and the notices. The file is only read: no write of `settings.json` is added.

Consequences:

- (positive) Each user sees the columns they choose, in their order; the default matches what the owner asked for.
- (negative) The list is edited by hand. The Settings page has no list editor, and a new name needs a release, as the other keys do.

Alternatives considered:

- A fixed set of columns — rejected: the owner asked for columns the user picks.
- A Settings-page editor for the list — rejected: a list editor is out of scope for this release.

Recorded 2026-11-29.

### Decision: narrow widths drop columns from the end until the name keeps 16 cells

Context: a folder's table sits in the reader's pane, which is narrow at 80 columns. Dropping columns from the middle would leave the reader with a gap the user did not choose, and dropping the name would hide what a row is.

Decision (owner, 2026-11-29): the table keeps the leading columns of `folder_columns` that fit. Each column takes its widest cell or its header, whichever is wider, and one cell before it. Columns drop from the end until the name keeps at least 16 cells (`explorer/folder.rs` `NAME_MIN`, `fit`). The name takes the cells the columns leave, and a name that is longer is cut at its end with `…`. The name is never dropped.

Consequences:

- (positive) The leftmost columns the user chose stay; the name stays readable.
- (negative) A user with a narrow pane sees fewer columns, and only the reader's width tells why. The live run at 80 columns kept git, size, and modified, and dropped permissions and owner, with the name at 22 cells.

Alternatives considered:

- Shrinking every column to fit — rejected: the owner's cell widths are fixed by their content, and a truncated date or mode is not readable.
- Wrapping rows — rejected: a folder table is one line per entry.

Recorded 2026-11-29.

### Decision: owner, group, and the local time come from libc, cached per id

Context: a folder's rows show the owner and group names and a modification time in local time. `std` has no lookup from a user or group id to a name, and no time zone rules, so both come from the platform's C library. The owner asked for owner and group columns (2026-11-29). `libc` is already in `Cargo.lock` through `opentui`, so the dependency adds no package.

Decision (owner, 2026-11-29; plan-00028 D6): `libc` is a direct dependency (`rules.md`, "Dependencies"), used in one module, `services/users.rs`: `getpwuid_r` and `getgrgid_r` for the names, and `localtime_r` for the offset of a modification time. Each name is cached per id (`OWNERS` and `GROUPS`), and an id with no entry shows its number. Each `unsafe` call carries a `SAFETY` comment (`rust.md`, "Code rules"), and the local time text is the format of `explorer/folder.rs` `modified_text`.

Consequences:

- (positive) Names show as the user sees them, and the time is local without a time zone crate.
- (negative) Three `unsafe` calls to the C library are fmc's own code, which the compiler does not check; the tests run them on the current user.

Alternatives considered:

- `std` only — rejected: it has no id-to-name lookup and no time zone offset.
- A date and time crate for the offset — rejected: a new dependency, when `libc` is already locked and approved.
- Numbers only — rejected: the owner asked for owner and group names.

Recorded 2026-11-29.

### Decision: file events replace the browse poll

Context: the browse poll (`app/poll.rs`, `services/poll.rs`) re-listed every expanded folder and ran git for the marks and the branch every `poll_seconds` (2 s by default), whether or not anything changed. Each poll spawns git subprocesses, which is where its CPU goes. Measured with the release build over a 30 s idle window, counting fmc and the git children it reaped (bash `times`, the 34 s run less the 4 s run): a 20 001-file git tree cost 3.14 s of CPU, and an empty folder with no repository cost 0.93 s. The owner asked (2026-11-29, RI-8) for event-based watching, and approved `notify` 9.0.0 and `notify-debouncer-mini` 0.8.0 (`rules.md`, "Dependencies").

Decision (owner, 2026-11-29; plan-00028 D8):

- The watches (`app/watch.rs` `wanted`) are each expanded folder, non-recursive; the shown folder's table, non-recursive; the open text document's folder, non-recursive; and, in a repository, `.git` non-recursive (so `index` and `HEAD` show as entries of `.git`) and `.git/refs` recursive. A linked worktree adds its common directory's `refs` (recursive) and the directory itself (for `packed-refs`). A collapsed folder loses its watch at the next paint. The git directories are the ones `git rev-parse --git-dir --git-common-dir` names, asked once per root on a worker (`Event::Repository`).
- The backend is `notify` on the platform's watcher, debounced for 200 ms by `notify-debouncer-mini` (`services/watch.rs` `DEBOUNCE`). A batch of changed paths is one `Event::Watched`.
- What a batch refreshes (`app/watch.rs` `changed`): a changed entry of an expanded folder re-lists that folder, and the marks and the branch follow, since the browse refresh reads both from git when a folder re-lists (`services/poll.rs` `browse`, `read_git`); a changed entry of the shown folder re-lists the table; the git directories' `index`, `HEAD`, `packed-refs`, or anything under `refs` refreshes the marks and the branch; the open document is read again with the poll's check. A rescan refreshes all of them. The refresh is the browse refresh (`services/poll.rs` `browse`), one job for the batch.
- The `.git` directory is watched non-recursively, and each event under it is read by name: `index` and `HEAD` of this worktree's git directory, `packed-refs` of the common one, and anything under `refs` (`app/watch.rs` `is_git_change`). Any other entry, such as `objects`, `logs`, or a lock file, refreshes nothing. Git replaces `index` by renaming a lock file over it, which ends a watch on the old file, so the directory is the watch, not the file.
- With no events nothing runs: the timed browse poll does not start while the watcher runs. The theme poll reads no subprocess and stays. The changes screen keeps its own poll; while it shows, or a file is opening, the browse events are dropped as the browse poll skips those states, and leaving the screen refreshes the tree.
- fmc's own writes (create, rename, paste, trash through `services/write.rs`) are events like any other, and fmc's git reads send none of their own: a read copies the index and never writes the repository's (`services/git.rs` `Repository`), and the copy's temp folder is dropped from the events. A test checks that reads report no change and that a `git add` reports the index.

Consequences:

- (positive) An idle fmc in a repository runs no git. A change shows within one debounce; a file edited from another terminal shows its sign and the tree row (the live run of plan-00028 phase 3).
- (positive) The paths the watcher reports are the spelling the watch was registered with (`notify` 9, `reported_path`), so the app matches them against the tree without a canonical form.
- (negative) Linux holds one inotify watch per expanded folder, bounded by `max_user_watches`; past the limit the watcher fails and the poll takes over (the next record). macOS holds one FSEvents stream.
- (negative) A linked worktree's `refs` and `packed-refs` live in the common directory; they are watched since the record "a linked worktree and the folder table refresh on file events", which adds that directory to the watches.
- (negative) The reader's folder table is watched while it shows its folder (the record "a linked worktree and the folder table refresh on file events"); a change to a folder that is neither expanded nor shown waits until the folder is selected.
- (negative) Each new watch is a syscall, and each wanted folder that is not watched yet gets an `is_dir` check (a stat, no read). Both run on a worker, one registration at a time (the record "the watches are registered on a worker").

Measurement (release build, the same method and tree before and after; `plan-00028` phase 3): before (one run), the 20 001-file git tree cost 3.14 s over 30 s and the empty folder 0.93 s, both with the browse poll running; after (two runs), the git tree cost 0.06 s and 0.03 s, and the empty folder 0.01 s and 0.03 s, with nothing changed in the tree, so the window ran no git subprocess (a poll of the old kind spawns about eight per tick). The owner's target was the git tree within 10 % of the empty folder's baseline: 0.06 s is within 10 % of 0.93 s, and the git tree and the empty folder are both within the noise of the 4 s run that is subtracted.

The watch tests build their repositories with the `git` helpers of `services/git_tests.rs` (`initialized` and `git`), which are `pub(crate)` for that reason.

Alternatives considered:

- `notify`'s `PollWatcher` — rejected: it is a poll of every file's metadata under another name.
- One recursive watch on the root — rejected: one inotify watch per directory of the whole tree, past the limit on large trees, for folders nobody shows.
- Watching `.git/index` and `.git/HEAD` as files — rejected: git replaces the index by renaming a lock file over it, which ends an inotify watch on the old inode, so the parent folder is watched instead.
- Reading the git directory on the UI thread — rejected: it is a git call, and the answer comes from a worker.
- A git watch that refreshes the tree too — rejected: a `.git` change changes the marks and the branch, not the listing.

Recorded 2026-11-29.

### Decision: the browse poll is the fallback when the watcher cannot run

Context: a watcher can fail to start; the kernel can refuse a watch (inotify's `max_user_watches`, which `notify` reports as `ErrorKind::MaxFilesWatch`); or the watcher can report an error after it started. Without a fallback the tree would stop refreshing.

Decision (owner, 2026-11-29; plan-00028 D9): any of these falls back to the timed browse poll at `poll_seconds` (`app/poll.rs`, unchanged: nothing is deleted). The watcher is dropped, the poll's first tick is scheduled, and the footer shows one notice: `File events are off: <reason> The tree refreshes every <n> s.` The fallback is a state, not a retry: fmc does not start the watcher again in the same session. A failure found while a paint syncs the watches sends `Event::WatchFailed`, so the fallback runs as an event and its tick is scheduled by the same path as any other event; a second failure changes nothing.

Consequences:

- (positive) Refreshing never stops, on a system whose watcher cannot run; the behaviour is the one before this release.
- (positive) The reason is in the footer, so a user who expects live refresh can see why it is not live.
- (negative) A session that fell back stays on the poll until it restarts. The notice says so only by its wording; there is no second notice.

Alternatives considered:

- Retrying the watcher on a timer — rejected: a retry hides the reason behind churn, and the owner asked for one notice.
- Failing silently — rejected: the owner asked for the notice in the footer.
- Removing the poll once events work — rejected: the poll is the fallback the owner asked to keep, so the undo of this release is a revert.

Recorded 2026-11-29.

### Decision: the watches are registered on a worker, one registration at a time

Context: the watcher's registration (the `is_dir` check of each wanted folder and the platform's `watch` and `unwatch` calls) ran on the UI thread at each paint (`app/watch.rs` `sync`). `rust.md` keeps file I/O off the UI thread, and the record "Decision: file events replace the browse poll" had left that registration on the UI thread as an open question. The coordinator's decision (2026-11-29) moves it to a worker.

Decision (plan-00028, after phase 3):

- The registration runs on a worker through `services::spawn` (`services/watch.rs` `register`), and answers with `Event::Registered`. The UI thread only sends the list of folders (`app/watch.rs` `sync`) and applies the answer (`registered`). The watch handle is shared with the worker (`Watch` holds the registry and the stored request, each behind its own lock), so the app keeps the handle while the worker makes the calls. Creating the watcher at launch (`services/watch.rs` `Watch::new`) and every event (`changed`, `fall_back`) stay on the UI thread.
- One registration runs at a time (`Model::watch_busy`). Each paint stores its wanted folders on the watch (`Watch::request`, which does no I/O). The answer clears the flag, records the request the registration settled (`Event::Registered`'s `settled`), and starts the next registration when the wanted folders differ from it. A registration error falls back to the poll (the record "Decision: the browse poll is the fallback when the watcher cannot run") through the same answer.
- The worker reads the stored request before each call (`Watch::settle`). A folder the tree let go of before its call is not called at all; a call that returns for a folder let go meanwhile unwatches it at once. The answer arms nothing on the UI thread.
- The git directory is named by a worker as before (`Event::Repository`), and the wanted list waits for that answer like any other change.

Consequences:

- (positive) No stat, watch, or unwatch call runs on the UI thread, and a paint that expands many folders starts one job.
- (negative) A folder expanded while a registration runs is watched after its answer, so a file created in that gap (between the folder's listing and its watch) shows at the next change in the folder, not at once. The gap is one worker job.
- (negative) A call already running when its folder collapses finishes watching that folder, and the same call unwatches it when it returns: the folder is watched for that one call. Closing the gap would make the UI thread wait for the call, and the UI thread does not wait on a syscall.
- (negative) A wanted folder that did not exist when its registration ran is watched at the next change of the wanted list, not at the next paint as before. A folder expanded in the tree exists until its parent's event re-lists it, so the gap is rare.

Alternatives considered:

- A dedicated watcher thread that owns the handle and takes a channel of requests — rejected: the same worker pattern as `services::spawn`, with a thread to keep alive.
- Keeping the registration on the UI thread and timing it — rejected: `rust.md` forbids it, and a slow filesystem would show as a frozen frame.
- Registering every wanted folder on each paint, with one job per paint — rejected: a paint runs on each event and each timer, so the jobs would pile up while a registration is still running.

Recorded 2026-11-29.

### Decision: a linked worktree and the folder table refresh on file events

Context: two gaps of the file event decisions. The folder table showed its folder as it was listed until the folder was selected again (the record "a selected folder shows its contents as a table in the reader"). A linked worktree keeps its refs and `packed-refs` in the repository's common git directory, which the watch did not hold, so a branch moved from another worktree did not refresh this worktree's marks or branch (the record "file events replace the browse poll"). The coordinator's decisions after phase 3 (plan-00028, open questions 1 and 2, option a) settle both.

Decision (coordinator, 2026-11-29):

- The folder the table shows is watched like an expanded folder, non-recursively (`app/watch.rs` `wanted`). A changed entry of that folder re-lists the table through `folder::list`, on the table's generation guard, and the marks follow from git as the tree's do, so the table's refresh reads git too. A table event that names a folder the table does not show is dropped (`app/watch.rs` `changed`).
- A listing of the folder the table already shows keeps the row the table was scrolled to (`app/folder.rs` `show`). A new selection still starts at the top.
- The git directories come from one `git rev-parse --git-dir --git-common-dir` job (`services/git.rs` `git_dirs`, `GitDirs`). In a linked worktree the common directory's `refs` is watched recursively and the directory itself non-recursively, for `packed-refs`. A plain repository has one directory, so nothing is added to its watches.
- A change of a ref, of `packed-refs` in the common directory, or of this worktree's `index` and `HEAD` refreshes the marks and the branch (`is_git_change`). `packed-refs` of a plain repository counts too, which the watch did not refresh before.

Consequences:

- (positive) A file created or removed in the shown folder shows in the table within one debounce, without selecting the folder again.
- (positive) A branch moved from another worktree of the same repository refreshes this worktree's marks and branch.
- (negative) A table re-list costs one listing and one git read per batch, as a tree re-list does.

Alternatives considered:

- Re-listing the table through the browse refresh's folders — rejected: those are the tree's expanded folders, and the shown folder need not be expanded; the table keeps its own generation guard.
- Watching the whole common directory recursively — rejected: it would include `objects` and `logs`, one watch per object folder; the marks and the branch read only refs.
- Watching `packed-refs` as a file — not possible with the watcher, which watches folders; git replaces `packed-refs` by a rename, so its folder is the watch (the reason the index's folder is watched in the record above).

Recorded 2026-11-29.

### Decision: notify's and xxhash-rust's licences are crate-scoped exceptions

Context: `cargo deny check licenses` allows only the licences that `rules.md` ("Licenses") lists. `notify` 9.0.0 is CC0-1.0, and its dependency `xxhash-rust` 0.8.21 is BSL-1.0; neither is on the list. The owner approved `notify` and `notify-debouncer-mini` on 2026-11-29 (`rules.md`, "Dependencies").

Decision (owner, 2026-11-29; plan-00028 D10): each licence is excepted for its one crate, in `deny.toml` (`[[licenses.exceptions]]` with `crate = "notify"` and `allow = ["CC0-1.0"]`, and `crate = "xxhash-rust"` with `allow = ["BSL-1.0"]`). `about.toml` accepts both licences, so the notices list them. The global allow list does not change.

Consequences:

- (positive) The gate still refuses an unknown licence: a third crate under CC0-1.0 or BSL-1.0 fails it.
- (negative) A new `notify` or `xxhash-rust` whose licence changes fails the gate until its exception is reviewed.

Alternatives considered:

- Adding CC0-1.0 and BSL-1.0 to the global allow list — rejected: it would admit any crate under either licence.
- Dropping `notify` for a poll — rejected: see "Decision: file events replace the browse poll".

Recorded 2026-11-29.

### Decision: the folder table has a focus, a cursor, a visual range, and its own keys

Context: the folder table only scrolled, and its keys were the reader's. The owner asked (plan-00030, D5) for rows to be selected, opened, and acted on from the table, with `Tab` moving between the sidebar and the table as it does for a file. The coordinator's amendments (A1 to A3, dated 2026-11-29) add the visual range, the marks, and the jump history.

Decision (owner, 2026-11-29; plan-00030 D5, A1 to A3):

- The table has focus when the reader pane shows a folder, or a folder is selected and still lists (`app/model.rs` `table_focus`). The parser's state carries it (`keys::State` `table`), and the rows of `Context::Table` come before the reader's, so `j`, `k`, `gg`, `G`, `Ctrl+d`, `Ctrl+u`, `space`, `Enter`, `h`, `V`, `Ctrl+a`, and `Ctrl+r` are the table's. The reader's file keys (`o`, `e`, `E`, `O`, `t`, and the rest) still apply to the table until the file actions of plan-00030 phase 4 take them.
- `Tab` from the list moves to the table whenever a folder is selected, shown or still listing. A folder that is not yet shown lists when `Tab` moves, because auto-preview lists only while the list has focus. `Tab` from the table returns to the list.
- The cursor is an index into the listing. The scroll keys move it, and the view follows it past either edge. A wheel step or a bar drag moves the view only. Each folder keeps its cursor's row, by name, for the session (`Model::folder_cursors`).
- `Enter` on a file expands its folder in the sidebar, selects the file, and opens it with the reader focused, as `Enter` in the tree does (`tree::reveal`). `Enter` on a folder expands and selects it and shows it in the table, and the table keeps the focus (`tree::folder_opened`, with `focus_reader_on_open`). `h` shows the folder above, and stops at the browsed folder.
- The browsed folder has no row in the sidebar. When the table shows it, the sidebar's selection falls back to its first row (`Browser::select`), and the table's listing is accepted for it (`app/preview.rs` `folder_read`).
- A folder shown in the table is a jump place: `reader::here` names it with its top row, so `Ctrl+o` and `Alt+i` return to it. This amends "Decision: a selected folder shows its contents as a table in the reader", which left folders out of the history.
- `V` starts a range at the cursor, stored as a path. The range is the listing's rows from the start to the cursor. Esc, Tab, `Enter`, `h`, `q`, a file action, and a sort (phase 3) add the range to the sidebar's marks, and a second `V` drops it without marking. The keys that keep a range open are the cursor's motions, `Ctrl+a`, `Ctrl+r`, copy, and resize (`app/folder.rs` `keeps_visual`).
- `Ctrl+a` marks every row of the listing, including the rows below the screen, and `Ctrl+r` inverts the mark of each one. The marks are the browser's set, the one the sidebar's marks use. "Visible" is read as the table's rows, not the screen's (plan-00030, A3).
- A click on a row selects it and focuses the table (`app/folder.rs` `click`, at `ROWS_TOP`, the first screen line of the rows).

Consequences:

- (positive) The table acts on the row the cursor is on, and its marks are the sidebar's marks: one set, drawn in the bar as the tree draws them.
- (positive) `Ctrl+o` and `Alt+i` return to a folder the table showed.
- (negative) The sidebar's selection shows the first row while the table shows the browsed folder, which has no row.
- (negative) A cursor is kept for the session only, not across runs.

Alternatives considered:

- A `Focus::Table` variant — rejected: `Tab`, the footer, and the reader's rules treat the table as the reader pane, and a flag keeps `Focus` two-valued.
- Copying the reader's keys into a table context and leaving the reader's rows unchanged — rejected: the file keys would need a copy each; the table's rows shadow the reader's instead.
- `Ctrl+a` over the screen's rows only — rejected: a mark on the rows below the screen is the point of select-all.

Recorded 2026-11-29.

### Decision: the folder table is inset, ruled, summed, and iconed as the tree is

Context: the owner's screenshot (2026-11-29, a home folder about 200 columns wide) shows the table's name flush against the pane's left edge, the other columns packed at the right with one space between them, and no icons or colours. The owner asked for the table to look like the sidebar, for a summary line, and for the open file's size in the footer (plan-00030, D1 to D4).

Decision (owner, 2026-11-29):

- Spacing: the name starts after the reader's text inset (`explorer/folder.rs` `INSET`, two cells, the padding a document's text has). Each column has a gap of two cells before it, the table keeps one cell at its right (`RIGHT`), and the name takes the cells that remain. Size and items are right-aligned, their headers with them. The header is dim, and a thin rule in `border` sits under it.
- Icons and colours: each row takes the tree's icon and colour for the same entry (`ui/tree.rs` `icon` and `icon_color`, now shared by both views). The plain set draws the folder marker `▸` for a folder and two blank cells for a file, so the names line up. An ignored entry dims its icon and name, as the tree does.
- Summary: a dim line under the rows, `N folders · M files · <size of the files>`, with `· K hidden` when the noise list or the dotfiles choice hid entries (`explorer/folder.rs` `summary`). A link and any other entry count as files. The size is each file's own size, not a recursive one. The noise count comes from the listing (`services/fs.rs` `Listing`).
- Footer: an open file's size, `4.2 KB` in the reader's units, before the line count.
- A notice takes the size's place: while a notice shows, the footer leaves the size out. Without this the size cut the notice at 80 columns (`Cannot open: outside the f…`), and a notice is read for its two seconds. This is fmc's own rule, not the owner's; it is open to the owner's review (plan-00030, Phase 1 note).

Consequences:

- (positive) The table reads like the sidebar: the name has the same icon and colour, and the summary says what the folder holds.
- (positive) The footer names a file's size without a key, in the units the reader uses.
- (negative) The spacing costs cells. At 80 columns the table keeps git and size and drops modified, which the table kept before this record (the live run at 80 columns, 2026-11-29). A narrow pane shows fewer columns, as before, but one more is gone.
- (negative) While a notice shows, the footer hides the size; it returns when the notice clears.

Alternatives considered:

- Keeping the table's cells packed and only adding icons — rejected: the owner asked for the padding and gaps too.
- A pinned summary at the pane's bottom — rejected: the summary sits under the last visible row, so a short folder shows it as its last line, and a long one keeps it at the bottom.
- Counting the noise list's hidden names from the tree's listing — rejected: the tree drops them at the read, so the table's listing reports them itself.

Recorded 2026-11-29.

### Decision: the folder table sorts by a column, remembered per browsed folder

Context: the folder table showed its rows in the tree's order. The owner asked (plan-00030, D6) for columns to sort by, with folders first, and the choice to be remembered. The coordinator's amendment A4 (2026-11-29) moved the keys to a comma prefix, because `s` and `S` mark rows in the sidebar; the name order is natural, so `scroll-2` reads before `scroll-10`.

Decision (owner, 2026-11-29; plan-00030 D6, D8, A4):

- The keys are `,` and a letter, in the table: `,n` name, `,s` size, `,m` modified, `,e` extension. A capital reverses the order (`,N`, `,S`, `,M`, `,E`). Folders stay first in both directions. The keys are rows of `Context::Table` in the default table (`keys/bindings.rs`), written as a sequence of two chords (`, n`), and `Action::Sort` carries the order (`sort_name`, `sort_size_desc`, and so on by name).
- The order is one choice for the browsed folder, kept in the state file as `folder_sort` (`"size desc"`, or the column's name alone), and every table folder under that root starts from it. This reads D6's "remembered per folder in the UI state" as the state file's per-root entry, as `dotfiles` and `find_mode` are kept. A new root starts from the most recent root's choice, as the other keys do.
- The name order is natural (`explorer/sort.rs` `natural`, a collator with numeric ordering). The tree keeps its own collation, so the sidebar's order is unchanged.
- The header of the column the table is ordered by takes an arrow: `↑` ascending, `↓` reversed. A name sort marks the name header; an extension sort marks the kind column, which shows the extension.
- A sort keeps the cursor on its row and the marks as they are. A sort ends a visual range by marking it, as Tab does (`app/capture.rs`).
- A folder of up to 5 000 rows is sorted in memory on the UI thread. A longer folder is listed again on a worker, which sorts it (`app/folder.rs` `SORT_ON_WORKER`, `services/fs.rs` `folder_rows`), so the UI thread never holds the sort of a large folder. A sort in memory starts a new generation, so an answer for the old order (its counts, by row index) is dropped.

Consequences:

- (positive) A large folder sorts on a worker, and a small one sorts at once.
- (positive) The choice follows the folder across runs, as dotfiles do.
- (negative) A sort is one choice per root: a second folder under the same root shows the same order, not one each. A per-folder order would need a second map in the state file, which the owner did not ask for.
- (negative) A new root starts from the most recent root's order, not from the name order.

Measured (release build, 2026-11-30): the 10 000-row sort in memory (`a_ten_thousand_row_table_sorts_under_100_ms_in_release`) runs under the 100 ms budget, and the 10 000-entry listing with a name sort (`a_ten_thousand_entry_folder_lists_under_200_ms_in_release`) runs under its 200 ms budget.

Alternatives considered:

- Sorting only on the worker — rejected: the cursor's answers and the sort of a small folder would wait for a listing that the UI can do at once.
- One order per folder in the state file — rejected here: a second map keyed by folder, not asked for; see the consequence above.
- `s` and `S` for the sort — rejected by the coordinator: `s` marks rows in the sidebar, and the table shares that key.

Recorded 2026-11-30.

### Decision: the folder table's rows take the file actions, through one target

Context: the folder table showed its rows and moved a cursor over them, but the file actions (create, rename, copy, cut, paste, mark, Trash, open) worked on the sidebar's row only. The owner asked (plan-00030, D7) for the same keys on the table's row, reusing the existing write and open paths, and two copy-path rows in the context menu (plan-00030, D7 amendment of 2026-11-30).

Decision (owner, 2026-11-29 and 2026-11-30; plan-00030 D7, A5, the D7 amendment):

- One target: `app/write.rs` `target` is the table's cursor row while the table has focus, and the sidebar's selected row otherwise. Every file action reads it, as `app/open.rs` and `app/scroll.rs` (`y`) read the table's cursor for `o` and `y`. No new write kind: the actions run the code paths they run in the sidebar.
- The keys are `Context::Table` rows: `a`, `A`, `r`, `R`, `D`, `delete`, `c`, `x`, `v`, `s`, `S`, and `space` (the context menu). The reader's open keys (`o`, `e`, `E`, `O`) already reach the table, since `Context::Reader` stays active under it.
- `s` marks the cursor's row and moves down, as the sidebar's `s` does. Marks are the browser's one set, so the sidebar and the table show the same marks.
- A write relists the table's folder when the table shows it (`app/write.rs` `relist_to`, `relist_shown`), and the entry a write made becomes the table's cursor (`Model::folder_cursors`). A table that shows its folder takes its own listing whatever the sidebar selects, because a write moves the sidebar to the new entry first (`app/preview.rs` `folder_read`).
- Trash keeps its confirm, and the cursor moves to the row after the trashed one (`folder::successor`).
- A rename puts the caret before the extension (`app/write.rs` `caret_before_extension`): backspace takes the stem, and the typed name keeps `.ext`. A name with no extension, or a dot-file, keeps the caret at the end.
- A folder's marks survive a listing while the sidebar does not expand the folder: the browser keeps the marks of the folder the table shows (`explorer/browser.rs` `keep_marks_in`). Before this, the sidebar's listing dropped marks on children it had no row for.
- Copy Relative Path and Copy Full Path (the context menu's two rows, after Show in the file manager) copy the path of the target, or of every marked entry in the tree's order, one per line. The relative path is from the browsed folder, `/`-separated, with no trailing slash for a folder; the full path is the path fmc shows, not resolved through links. They use the clipboard `y` uses and show the same kind of notice (`app/write.rs` `path_text`, `copy_paths`).

Consequences:

- (positive) The table is a file manager for its rows: the same keys, dialogs, and confirms, with one target.
- (positive) The marks are one set, so a mark made in either view is seen in both.
- (negative) A table folder's marks stay in the browser until the browser is rebuilt (`-` or a restart); a mark on a file that a write removed is dropped by the existence check of a later action, not by the listing.
- (negative) Space on a table row opens the menu at the row's line, at the left edge of the screen, rather than beside the pane's name column (the menu's anchor is the row's line only).
- (negative) The table's Space no longer pages; the page keys are `b`, `Ctrl+d`, `Ctrl+u`, and `PageDown`.

Alternatives considered:

- A second set of write functions for the table — rejected: the same checks (names, the root, links, races) would need a copy in each.
- The sidebar's selection follows the table's cursor — rejected: the table shows a folder the sidebar may not have expanded, and the sidebar would move on every table key.
- `Space` pages the table — rejected: the owner's D7 names the Space menu for the table's rows.

### Decision: the folder table's preview shows the path, the parent line, the details, and the mouse

Context: the owner tried the folder preview (2026-11-30) and asked for five changes, D12 to D16 of plan-00031. The table's git column took a cell per row for a mark that the sidebar already shows; the reader's header named only the folder and its parent; the table had no way up but `h`; a folder change either blanked or sat on the old rows with no sign; and the table had no mouse beyond the wheel and a row click.

Decision (owner, 2026-11-30; plan-00031 D12 to D16):

- No git column (D12). `git` is removed from the columns, the default `folder_columns`, and the schema. The git state colours the name: a changed file takes its mark's colour, and a folder with changes inside takes the folder mark's colour. A `git` name left in `settings.json` is skipped with the usual unknown-column notice. The sidebar keeps its letter at the row's right edge. The owner's note said the name colour matches the sidebar; the sidebar does not colour names, so the table is the only one that does. (Open: whether the sidebar should also colour names.)
- The breadcrumb (D13). The reader's header shows the folder's path from the browsed root as segments, `root › src › app`, and a click on a segment shows that folder, as Enter does on a folder (`ui/header.rs` `trail_segments`, `app/folder.rs` `crumb`). When the path is too long for the title's room, the leading segments drop behind `…` and the last ones stay, so the folder itself is always shown. A click on the root's segment shows the browsed root, which has no parent line.
- The parent line (D13). Below the browsed root, the table's first line is `..`, dim, with no icon. Enter, `h`, and a click on it show the parent. The root's table has no `..` line. The cursor starts on the first row, not on `..`, and `s`, `V`, and the file actions do nothing on `..`.
- The details line (D14). One dim line between the rows and the summary holds the selected row: its full name, or a link's `→ target`; a file's or link's exact size in bytes (a folder has none, as its size column is blank); its octal mode (`0644`); its created time where the file system keeps one (`statx` on Linux, `getattrlist` on macOS; left out otherwise); and its modified time as `YYYY-MM-DD HH:MM`. It follows the table's cursor, or the first row while the sidebar has focus, and it is blank on `..`. It is cut at its end, as the summary is.
- Loading, empty, and error states (D15). When the folder changes, the old table stays and is dimmed until the new listing arrives; a listing of the same folder (a file event) is not dimmed. The listing reports how many entries it has read (`services::stream`, `Event::FolderProgress` every 256 entries), and a timer event (`Event::FolderSlow`) after 150 ms makes the summary read `reading… N entries`. An empty folder says `Empty folder · a new file · A new folder`, the create keys, as its note line. An unreadable folder shows the reader's error in the note line, in the error colour, in place of its rows; the `..` line still takes the user up.
- The mouse (D16). A click selects a row and focuses the table; a second click on the same line within 400 ms opens it as Enter does; a click on a header sorts by its column, and a second click reverses it (`ui/folder.rs` `header_at`). Name, size, modified, and extension are the sortable headers; permissions, owner, group, and items headers take no click, since the sort keys have no order for them. The wheel scrolls. A name too long for the table is cut in the middle, so its extension stays (`ui/styled.rs` `fit_middle`); the sidebar still cuts at its end.

Consequences:

- (positive) A folder's git state is one glance away without a column, and the table has room for the details line.
- (positive) The table can always be left by the keyboard and the mouse, and a deep folder shows its last segments.
- (positive) A listing change does not blank the table: a folder change keeps the old rows, dimmed, and a slow listing says what it is doing.
- (negative) The name colour is the git state's only signal in the table: a letter like `M` or `A` no longer shows there, so a change's kind is known from the colour alone. The owner has the sidebar letter when the kind matters.
- (negative) The `..` line is a line the cursor can rest on, so an index into the table's lines counts it (`app/folder.rs` `first`, `row_at`).

Measured: not measured here. The listing's progress events cost one send per 256 entries; the header hit-test and the trail fit are pure, with no listing in them.

Alternatives considered:

- Keeping the git column with a shorter mark — rejected by the owner (D12).
- Showing the breadcrumb as a second line under the header — rejected: the header has one line of title and a badge row, and the table needs its lines.
- Dimming the table by a timer alone — rejected: a folder that lists in 20 ms would show the dim for a frame, and the owner asked for no flicker.
- A permanent `..` above the table at the root too — rejected: the root has no parent in the table, and an empty line of `..` at the root would invite a press that does nothing.

Recorded 2026-11-30.

### Decision: the folder table filters by name, unsets a range, pages with Ctrl+f and Ctrl+b, and copies a name with Y

Context: plan-00031 (owner, 2026-11-30, "all that is recommended and sensible") adds four tools from yazi 26.9.1 to the folder table: a filter as the user types (yazi's `f`, which yazi's filter tests show narrows and needs Esc twice), a range that unmarks its rows (yazi's unset mode), page keys, and a name copy. The keys were checked against `keys/bindings.rs`: `f`, `Alt+v`, `Ctrl+b`, and `Y` are free in the table; `Ctrl+f` is the finder's fuzzy toggle while the finder's prompt is open, so the table's page row is a no-prompt row beside it.

Decision (owner, 2026-11-30; plan-00031 D1 to D4):

- `f` on the table opens the filter's line under the rows, and the line replaces the details line while it takes the keys (`ui/folder.rs` `prompt`). Each typed letter narrows the rows by name at once. The matching is the finder's, in the `find_mode` the settings set (`find/mod.rs` `matches_all`). The finder's cap of 200 matches stays for the finder; the table shows every row that matches, since a cap would hide rows it could show.
- The filter keeps the table's order, and the summary counts the rows shown and appends `· filter <text>`. The `..` line is not filtered. A filter that matches nothing says `No name matches "<text>".` in place of the rows.
- Enter closes the line and keeps the filter; the first Esc closes the line and keeps it too; a second Esc on the table clears it, as yazi does. The filter is kept per folder path in `Model::folder_filters` for the session, and it is not saved in the state file, since the owner asked for no more state (D1). A refresh of the folder keeps it (`app/folder.rs` `refilter`).
- `n` and `N` are not added: the filter covers finding a row (D1).
- `Alt+v` on the table starts a range like `V`; ending it removes its rows from the marks (`browser.remove_marks`) instead of adding them. Esc or a file action ends it as `V` does, and a second `Alt+v` drops it (`app/capture.rs`, `Folder::visual_unset`).
- `Ctrl+f` and `Ctrl+b` page down and up in the table and the reader, where no prompt is open (two no-prompt rows, `NO_PROMPT`, beside the finder's prompt row for `Ctrl+f`).
- `Y` copies the name of the table's cursor row when the table has the focus, and the sidebar's selected entry otherwise (`app/folder.rs` `name_text`). The clipboard and its message are `y`'s (`scroll::yank`).

Consequences:

- (positive) A large folder narrows at once: the filter is a pass over the names, and the rows keep their order and cursor where the cursor's row still shows.
- (positive) A range can unmark a set of rows without leaving the table, as yazi's unset mode does.
- (negative) The filter is one string per folder path for the session, so a second instance of fmc does not see it, and a restart clears it. That is what D1 asked for.
- (negative) Each keystroke rebuilds the index of the folder's names on the UI thread. A folder of 20 000 entries has not been timed for it; a slow filter is the first thing to move to a worker.

Measured: not measured here; the table's matching is linear in the rows, and a filter on a listing of 20 000 entries has not been timed.

Alternatives considered:

- Reusing the finder's capped `matches` for the table — rejected: the 200-match cap would hide rows the table can show.
- Keeping the filter in the state file — rejected: D1 asks for the session only.
- `Ctrl+f` alone for paging — rejected: the finder's fuzzy toggle takes it while its prompt is open, so the table's page row must be a no-prompt row.

Recorded 2026-11-30.

### Decision: several names are renamed or created from one multi-line editor, as a batch

Context: the owner asked (2026-11-30, plan-00031 D5 to D7) for renaming and creating several names at once, as yazi's bulk rename does. yazi opens its list in an editor, shows `old → new` for each change, and asks to continue. The dialogs fmc had were one line, so a list needs its own editor.

Decision (owner, 2026-11-30; plan-00031 D5 to D7):

- One editor serves both: `Alt+r` on the sidebar or the table opens it with the marked entries' names, one per line in path order (the row's name when nothing is marked); `Alt+a` opens it empty. Ctrl+s saves, Esc cancels, and the caret keys, typing, Enter (a new line), and Backspace and Delete edit the lines. The lines and their caret are pure (`lines.rs`); the box is drawn from pieces with line numbers and a caret glyph (`ui/editor.rs`), and it is an overlay like the menu and the dialog, so it takes every key.
- A rename save plans the lines (`bulk.rs` `rename_plan`) and refuses the whole batch with the reason when the line count differs from the names, a line is empty, a line is not one name (`.`, `..`, a `/`, or a NUL), or two lines name one entry in one folder. Entries in different folders may share a name. A plan with no change says `No name changed.`. A valid plan shows its review: `old → new` for each changed line, and Enter runs it, Esc goes back to the lines.
- A taken name is refused on the worker, before the first move (`services/bulk.rs` `rename`): a new name held by an entry the batch does not move stops the batch, and nothing moves. The batch moves each changing entry to a temporary name in its folder first, then to its new name, so a swap or a cycle never needs a name another entry still holds. An error part way through undoes the moves made, in reverse. Renames stay in their folders: a `/` is refused, as a single rename refuses it.
- The marks follow a rename: the old names are unmarked and the new names marked, when the batch succeeded.
- A create save plans the lines (`create_plan`): a blank line is skipped, a trailing `/` makes a folder, and two lines that name one entry are refused. The entries are created on a worker in the folder a new file would go to; a name that is taken is skipped and listed in the footer, and nothing is overwritten. A create has no review: its names are the lines, and a skip is reported, not refused.
- The editor's keys are `Alt+r` and `Alt+a` on the sidebar and the table, in the same contexts as the file actions. `Alt+r` and `Alt+a` were free in the key map (`keys/bindings.rs`).

Consequences:

- (positive) Several names change in one step, and a refusal names the line that caused it before anything moves.
- (positive) A swap or a cycle works, and a batch that fails part way leaves every entry where it began.
- (negative) A rename of an entry that is open in the reader leaves the reader on the old name until the selection moves, as a single rename does (owner check: whether the reader should follow the new name).
- (negative) The undo is best effort: an undo that also fails leaves the batch partly applied, and the footer says which step failed. A create that fails part way keeps the entries it made, as a paste does.

Measured: not measured here; a batch's cost is one rename per entry on the worker.

Alternatives considered:

- A dialog per entry — rejected: a rename of five files would ask five times, and the owner asked for one list.
- OpenTUI's Textarea as the editor — rejected: its focus and keymap would need the same routing the single-line dialog field has, and the lines' rules are easier to test as pure data.
- Renaming in place without temporary names — rejected: a swap would need one name held twice.

Recorded 2026-11-30.

### Decision: the folder menu is the context menu for a folder, opened where no row is

Context: plan-00031 D17 (owner, 2026-11-30) asked for the folder table's empty area, its `..` line, and the sidebar's empty area to open a menu, as the rows do. A row's menu acts on the row, so a folder's acts need the folder they act on.

Decision (owner, 2026-11-30; plan-00031 D17):

- A right-click on a table row selects it and opens the row's menu at the pointer (`app/mouse.rs`). A right-click on the table's `..` line or on the empty area below the rows, and on the details and summary lines, opens the folder menu for the shown folder (`app/folder_menu.rs`). `Space` on the `..` line opens the same menu, since the `..` line is no row. `Space` on a row keeps the row's menu.
- A right-click on a sidebar row opens its menu, as before. A right-click below the sidebar's last row opens the folder menu for the browsed root, which offers Show dotfiles in place of the table's sorts.
- The folder menu's acts run on the folder in its task (`Task::Folder`), not on a row: New file and New folder name a file in that folder, Paste goes into it (`write::paste_into`), Copy Relative Path and Copy Full Path copy the folder's path (`.` for the root), Show in the file manager and Open Folder in Editor take the folder (`open::reveal_path`, `open::editor_at`).
- Select all marks every row of the table, or every row of the sidebar's tree. Sort by is one row for each of name, size, modified time, and extension, as the table's `,` keys sort.
- Menus open at the pointer, clamped to the screen by the menu's frame. Items that cannot apply are dimmed and skipped by the keys, as the existing menu does; Paste is dimmed with an empty clipboard.

Consequences:

- (positive) A folder's acts reach the folder the user pointed at, without a selection step.
- (negative) Right-click and Space are two routes to the same menu; a change to one menu's rows must reach both, which `folder_menu::rows` does by construction.

Recorded 2026-11-30.

### Decision: bookmarks and frequent folders are per root, and merge by folder

Context: the owner asked (2026-11-30, plan-00031 D8 and D9) for folders to bookmark and to find again, and for the folders the table shows most often to be ranked, as yazi and zoxide do. The state file keeps one entry per browsed root, with scalar keys that merge by key: a later write replaces the value. A bookmark list or a visit count replaced as a whole would lose the other instance's changes, and the owner asked that two instances keep each other's bookmarks.

Decision (owner, 2026-11-30; plan-00031 D8 and D9):

- `M` bookmarks the folder under the cursor (the table's folder when the table has the focus, else the sidebar's selected folder) and unmarks it when it is marked. `'` lists the root's bookmarks, and Enter shows the chosen folder in the table and selects it in the sidebar (`app/bookmarks.rs`). `M`, `'`, and `Z` were free in the sidebar and the table; `'` was free, so the plan's fallback to `B` did not apply.
- A bookmark is kept as the folder's path under the browsed root (`Hogwarts/Hogsmeade`), so a root that moves keeps its marks. A folder outside the root, or the root itself, is refused for a bookmark and never counted as a visit.
- `Z` lists the folders the table has shown under the root, ranked by a score: the visit count weighted by how long ago the last visit was (within the hour 4, the day 2, the week 0.5, older 0.25, as zoxide weights its ranks). A tie goes to the more recent visit, then to the name (`visits.rs`). The score uses the last visit's age, not each visit's, because the file keeps the count and the last time; a folder shown many times long ago ranks below one shown twice this hour.
- A visit counts when the table starts showing a folder, not when its listing refreshes (`app/folder.rs` `show`). At most 200 folders are kept per root; the lowest score goes first, and a tie goes to the older visit (`visits::trim`).
- The marks are per root and not seeded from another root, unlike the settings: a new root starts with no bookmarks and no visits.
- The state file's entry for a root gains `bookmarks` (a list of paths in order) and `visits` (each folder's `count` and `last`). The app keeps the marks in `Model::remembered_marks`, and each paint compares them with the last saved values (`app/remember.rs` `sync`). The difference is a `state::Changes`: each bookmark set on or off and each visit set or removed. A save applies those changes to the file's marks under the same lock as the settings, so two instances each keep the other's changes (`state::merge`).

Consequences:

- (positive) A bookmark or a visit made in one instance is not lost when another instance saves a different folder's change.
- (positive) A bookmark is a path under the root, so the picker and the file both name it the same way.
- (negative) Two instances that visit the same folder each add their own visit: the file's count is the last instance's count for that folder, so a visit made in the other instance may be lost. The owner asked for one counter per folder; a per-instance count would need a second structure.
- (negative) The ranking is approximate by design: the file keeps the count and the last visit, not each visit's time.

Measured: not measured here; the ranking sorts the folders of one root, at most 200.

Alternatives considered:

- Keeping bookmarks in `settings.json` — rejected: the settings file is written whole by the Settings page, and the owner asked for the marks in the per-folder state.
- A full list per key, merged by replacing it — rejected: the other instance's bookmark would be lost on each save.
- `B` for the bookmark picker — not needed: `'` is free.

Recorded 2026-11-30.

### Decision: a canary archive prints its canary version

Context: `canary.yml` names a canary `X.Y.Z-canary.N` (`canary.yml:48-52`), but `build.yml` built the crate at `Cargo.toml`'s version (`build.yml:176-178`), so `fmc-0.14.0-canary.6` printed `fmc 0.13.0`. The version job and the build job run on separate checkouts, so an edit made in the version job never reaches the build.

Decision (owner, 2026-11-29; plan-00029 D6): the build job writes the version it is given into `Cargo.toml` and into the `fmc` entry of `Cargo.lock` before it builds, and fails when `--version` does not print `fmc <version>`. A release build runs the same step; its tag already matches the manifest, so the step changes nothing there. `--locked` holds because both files change together.

Consequences:

- (positive) A canary's `--version`, its archive name, and the version `fmc update` compares (`architecture.md`, "fmc update is a subcommand") read the same string.
- (negative) A build from a checkout prints the manifest's version, not a canary's, so a developer build never reports a canary version.

Alternatives considered:

- Edit the version in `canary.yml`'s version job — rejected: the build job never sees that checkout.
- Read the version from an environment variable with `option_env!` — rejected: the crate's own version (the welcome card's `CARGO_PKG_VERSION`) would disagree with `--version` unless both changed, and `Cargo.lock` would still name the old version.

Recorded 2026-11-29.

### Decision: the update check uses ureq, with rustls and the platform's trust store

Context: `fmc update` reads GitHub's release list and downloads an archive, so fmc needs HTTPS. Measured on the locked tree (plan-00029, 2026-11-29, scratch crates): ureq 3.5.2 with rustls and ring adds 2.25 MiB on arm64 macOS and 32 crates; reqwest's blocking client adds 3.60 to 5.06 MiB and 92 crates; hyper adds 2.67 MiB but needs tokio and hand-written redirects, timeouts, and proxy support. ureq's default features fail `cargo deny` on `webpki-roots` (CDLA-Permissive-2.0, not on the allow list).

Decision (owner, 2026-11-29; plan-00029 D4): ureq 3.5.2 with `rustls-no-provider` and `platform-verifier`, and `rustls` 0.23.46 with the ring provider passed in (`src/services/update/http.rs`). The operating system's trust store is used, so a company root certificate works. ureq reads `HTTPS_PROXY` and `NO_PROXY` by its defaults. A call has 10 s to connect and 120 s in all.

Consequences:

- (positive) The client adds about 2.25 MiB, and it follows redirects and reads the proxy without fmc's own code.
- (negative) The binary gains a TLS stack it did not have, and the provider is wired by hand: without the explicit provider, ureq panics at the first HTTPS call (`rust.md`, "Contracts and traps").

Alternatives considered:

- reqwest's blocking client — rejected: 3.6 to 5 MiB more, and its aws-lc-rs default needs cmake.
- hyper — rejected: it needs tokio, and fmc would write the redirects, timeouts, and proxy itself.
- ureq's default features — rejected: `webpki-roots` fails `cargo deny`.

Recorded 2026-11-29.

### Decision: an install is named by its real path, and the first rule that matches decides

Context: fmc can be installed by the install script, Homebrew, Nix, a `.deb`, `.rpm`, or AUR package, or `cargo install`. Each has its own way to update, and a write to a package's or a store's file is not fmc's to make. opencode detects by the binary's real path, then by the package managers (`anomalyco/opencode@1564bd5`, `packages/cli/src/services/updater.ts:254-285`).

Decision (owner, 2026-11-29; plan-00029 D2): `detect` takes the canonical path of the running executable, and checks in this order: `/nix/store/` is Nix; `/Cellar/fmc/` is Homebrew; `/usr/bin/fmc` or `/usr/local/bin/fmc` that `dpkg -S`, `rpm -qf`, or `pacman -Qo` reports as owned is that package manager; under `CARGO_HOME/bin` or inside a git checkout's `target` is a source build; anything else is standalone. Only those two system paths are asked of the package managers, so a copy elsewhere never runs them.

Consequences:

- (positive) A package or a store path is never written, and a standalone copy is the only install fmc may replace.
- (negative) A `/usr/bin/fmc` that no manager owns is standalone, so the update writes to a system folder and fails without write permission, which it reports.

Alternatives considered:

- Ask the package managers first, for every path — rejected: three subprocesses for every copy, and a copy in a home folder could match a stale package entry.
- The name in `argv[0]` — rejected: a symlink, a shell alias, or a `PATH` lookup names a different file than the one that runs.

Recorded 2026-11-29.

### Decision: release versions are read by std, and a canary sorts between the stable releases around it

Context: a release is `X.Y.Z`, and a canary is `X.Y.Z-canary.N` (`canary.yml`). A canary of `X.Y.Z` is built before the stable `X.Y.Z` exists, so it is newer than `X.Y.(Z-1)` and older than `X.Y.Z`. The `semver` crate would need its own approval for one ordering rule.

Decision (owner, 2026-11-29; plan-00029 D5): `services/update/version.rs` parses the two shapes with std, and refuses any other pre-release (`0.17.0-rc.1` is not a canary). A stable release sorts after the canaries of its version. No `semver` or `sha2` crate: the checksum is `sha256sum` or `shasum -a 256`, as the install script runs it.

Consequences:

- (positive) No dependency for the ordering, and the ordering is one test (`version_tests.rs`).
- (negative) A new shape of release tag needs this parser changed; a tag that does not parse is skipped from the list.

Alternatives considered:

- The `semver` crate — rejected: a dependency that the one ordering rule does not justify.

Recorded 2026-11-29.

### Decision: fmc update is a subcommand, and a folder named update opens as `./update`

Context: the record "Approved deviation: no `--upgrade` flag" (2026-11-26) kept fmc's command line to paths, help, and version, and told users to install a new version the same way they installed fmc. Users asked for an update command, and fmc now reads the newest releases from GitHub (`services/update/`).

Decision (owner, 2026-11-29; plan-00029 D1): `fmc update` takes an action, `check`, `stable`, or `canary`, and `fmc update` alone runs `check`. `--force` is accepted only with `stable` or `canary`. `update` is a subcommand only as the first argument, so `fmc ./update` opens a folder named `update`, and the help says so.

Consequences:

- (positive) The update commands are named and listed in `--help`, and a check changes nothing.
- (negative) Running `fmc update` no longer opens a folder named `update`; the way to open it is `fmc ./update`.

Alternatives considered:

- A `--upgrade` flag, as the 2026-11-26 record considered — rejected by the owner: it hides the check and the channels behind one flag.

Recorded 2026-11-29.

### Decision: an update writes one file, the running executable, and only for a standalone install

Context: until this change fmc wrote only the user's files through the file manager, its settings, and its state (`rules.md`, "Writes"). `fmc update stable` and `fmc update canary` need a new build in place of the one that runs. A package, a Nix store path, a Homebrew keg, and a source build each have their own tool for that, and fmc never writes into them.

Decision (owner, 2026-11-29; plan-00029 D3 and D7): for a standalone install only (`detect`, `architecture.md`, "Decision: an install is named by its real path"), fmc downloads the release archive and its `.sha256`, checks the hash, unpacks to a temp folder under the system temp directory, runs the new build's `--version`, and requires it to name the version asked for. Then it writes the new build to a new file beside the running executable, with the new build's mode, and renames it over the executable. Any failure before the rename leaves the executable as it was. A canary archive built before its version was stamped (`architecture.md`, "Decision: a canary archive prints its canary version") prints the last stable version, so the version check refuses it and nothing changes.

Consequences:

- (positive) The install is never half-written, a bad download changes nothing, and a reader of the path sees the old build or the new one.
- (negative) A folder that is not writable is not replaced; fmc prints the reason and the install-script command, and it never uses `sudo`. A canary can be installed only after a canary built with the stamp is published.

Alternatives considered:

- Running the install script from `fmc` — rejected: it pipes a remote script into a shell, and the script has its own paths and checks.
- A self-update crate — rejected: it would need its own approval (`rules.md`, "Dependencies"), and the rename and the version check are a few lines.

Recorded 2026-11-29.

### Decision: `fmc update stable` on Homebrew runs `brew upgrade`, with brew's output shown

Context: a Homebrew install's files are Homebrew's: the keg, its receipt, and the links. The tap publishes stable releases only, and `brew upgrade riipandi/tap/fmc` is the one way that updates them (`docs/install.md`, "Homebrew").

Decision (owner, 2026-11-29; plan-00029 D3): `fmc update stable` runs `brew upgrade riipandi/tap/fmc` with the terminal attached, so brew's output is shown. `fmc update canary` on Homebrew prints the install-script command with `--canary --install-dir ~/.local/bin`, because the tap has no canary formula. A Homebrew keg is never replaced by fmc.

Consequences:

- (positive) Homebrew keeps its receipt and its links, and the output is brew's own.
- (negative) brew's version can lag GitHub's newest stable release; `fmc update check` reads GitHub, so the two can differ until the tap is updated.

Alternatives considered:

- Replacing the keg's binary, as a standalone install is replaced — rejected: Homebrew would not know the version it links.

Recorded 2026-11-29.

### Approved deviation: seven more languages are highlighted (plan-00029)

Context: the seven grammars parked as RI-21 (Scala, Haskell, OCaml, Objective-C, R, PowerShell, Groovy) were measured on the locked tree-sitter 0.27.2 (`common-grammars.md` §6 and §9): each passes `cargo deny`, and each query is either the crate's own or nvim-treesitter's. Scala, PowerShell, and Objective-C have a more complete nvim query than the crate's, so their query comes from nvim-treesitter at the commit that earlier grammars used.

Decision (owner, 2026-11-29; plan-00029 D9): all seven are registered in `src/ui/syntax/mod.rs` and highlighted by the filetypes OpenTUI already names (`scala`, `haskell`, `ocaml`, `objc`, `r`, `powershell`, `groovy`). fmc adds the names OpenTUI lacks: `.gradle` and `Jenkinsfile` (groovy), `.sbt` (scala), `.m` and `.mm` (objc), and `.psd1` (powershell). `.m` is also MATLAB's extension, and the owner chose Objective-C for it. Groovy is `dekobon-tree-sitter-groovy` 0.6.0 (1.45 MiB measured), not 0.7.0 (2.95 MiB), which has the same licence.

The queries are changed where the binding cannot run them: `#lua-match?` becomes `#match?` (the regular expressions are the same), a Lua literal `$` is escaped, and `#has-ancestor?` is not evaluated, so the Objective-C struct-member pattern is dropped rather than painting every identifier. The captures the palette does not name are renamed to the nearest name it does (`type.definition` to `type`, `keyword.control` to `keyword`, `conditional` and `repeat` to `keyword.conditional` and `keyword.repeat`). Each file's header names its source and every change.

Consequences:

- (positive) Code in these seven languages is coloured, and the owner's test (`ui/syntax/tests.rs`) checks one token of each.
- (negative) The release binary grows. Measured: 0.16.0 is 66,589,552 bytes, and this build is 90,634,400 bytes (+22.9 MiB), which includes the update client (`Recorded 2026-11-29`, "Decision: the update check uses ureq") and the seven grammars (about 20.6 MiB by the plan's estimate). The `#offset!` predicates of PowerShell are not applied, so a regex string and a here-string paint their quotes.

Alternatives considered:

- The crates' own queries for Scala, PowerShell, and Objective-C — rejected: they leave method and parameter names unstyled.
- Groovy 0.7.0 — rejected: twice the size for the same language.
- Leaving `.m` as plain text — rejected by the plan's decision D9, which names `.m`.

Recorded 2026-11-30.

### Decision: the folder table's rule runs the panel's inner width, and its details take two lines

Context: the owner's screenshot of the 0.19.0 table (2026-11-30) showed the header rule stopping short of the panel's edges, the details line packed against the rows and cut at its end (`modified 2…`), and the copy-path items in Open's group. The reader header's hairline spans the panel's inner width, so the table's rule is the one that differs.

Decision (owner, 2026-11-30; plan-00032 D1 and D2):

- The rule under the header runs from the panel's inner left edge to its inner right edge: one cell past the table's width, which is the narrow bar's column. A table that does not scroll leaves that column free and the rule reaches the edge; a thumb takes the column and the grid clips the rule before it (`ui/folder.rs` `lines`).
- A blank line follows the rows. The details take two lines: the name, its size in bytes grouped by a thin space every three digits, and its mode; then the created time (where the file system has one) and the modified time. A line drops fields in the order created, mode, size, and the name is cut in the middle last. Both lines are always drawn, so the table's height does not change with the selection; a missing row leaves two empty lines (`ui/folder.rs` `details`, `explorer/folder.rs` `details`, `grouped`).
- The table's chrome is six lines (the header, the rule, the blank line, two details lines, and the summary), so the rows get the rest (`app/folder.rs` `TABLE_CHROME`).

Consequences:

- (positive) The table reads as one panel with the reader header, and a long name keeps its extension at every width the table draws.
- (negative) A table that scrolls ends its rule at the thumb's column, so the rule is not edge to edge in that case.
- (negative) The table's chrome grows by two lines, so a short pane shows fewer rows.

Alternatives considered:

- Keep the rule at the table's width — rejected by the owner's edge-to-edge request.
- Put the thin grouping as a plain space — rejected: a thin space keeps the grouping distinct from the separators, and it is one cell wide in a monospace font.
- Drop the details' second line and fit one line — rejected: the times and the mode would be cut at narrow widths, which the owner asked to avoid.

Recorded 2026-11-30.

### Decision: the context menus set the copy-path items apart with a rule

Context: the owner's screenshot (2026-11-30) showed Copy Relative Path and Copy Full Path in Open's group, so the menu read as one list of open actions.

Decision (owner, 2026-11-30; plan-00032 D3): the menu's groups are opening, copying a path, creating, changing an entry, and deleting, and a rule separates each group from the one before it (`app/write.rs` `Act::group`). The folder menu lists Show in the file manager and Open Folder in Editor before the copy items, so its order matches the row menu's. The row menu, the folder menu, and the sidebar's menus share these rules.

Consequences:

- (positive) A copy of a path is one group of its own, so a misclick on Open does not copy.
- (negative) A menu of the same acts has one rule more than before, so its rows sit one line lower.

Recorded 2026-11-30.

### Decision: the sidebar's show and hide is the status bar's icon at the wide tier

Context: the sidebar's `«` on its border and `»` on the reader's corner were one-cell marks that the owner found hard to aim at, and the footer had room at its start. The owner asked (2026-11-30; plan-00032 D8) for the toggle in the status bar with a better icon.

Decision (owner, 2026-11-30; plan-00032 D8): at 80 columns and wider, while the sidebar can hide, the status bar's first cell holds the sidebar icon and a space: the Nerd Font codicon `layout-sidebar-left` (U+EBF3) while the sidebar shows, and its off variant `layout-sidebar-left-off` (U+EC02) while it is hidden. The plain set draws `◧` and `□`. A press on the icon or its space toggles the sidebar as `Ctrl+/` does (`ui/footer.rs` `sidebar_glyph`, `Footer::sidebar_at`; `app/layout.rs` `toggle_icon`). The sidebar's marks are removed from the wide tier; the medium and compact tiers keep their chevrons. The code points come from the Nerd Fonts glyph index (`glyphnames.json`, master).

Consequences:

- (positive) The toggle sits where the eye already reads the state, and its two glyphs show it.
- (negative) A terminal without a Nerd Font draws the icon as a box; the plain set is the answer, as for the other icons.

Alternatives considered:

- Keep the border mark and add the icon — rejected: two toggles for one action.
- Put the icon in the footer's second row — rejected: the status bar's first row is where the state and the root already are.

Recorded 2026-11-30.

### Decision: a pointer shades the row under it, and the palette's `hover` role becomes `hover_bg`

Context: the owner asked (2026-11-30; plan-00032 D4 to D6) for a mouse hover on the folder table's rows, and asked whether the sidebar should have one too. The palette had a `hover` role, set from `bg3` in every bundled theme and drawn nowhere, and its value is lighter than the selection, so it could not serve as the hover surface.

Decision (owner, 2026-11-30 for the table; the sidebar by the coordinator's recommendation, accepted in the plan): a pointer that rests on a row of the folder table or the sidebar shades that row with `hover_bg`. The table's blank space below the rows shades too, and a sortable header name under the pointer is underlined. The selected row keeps its own surface, and the rule and the text lines do not hover. The shade is a state (`app/model.rs` `Hover`) that a motion sets and a leave or a key clears; a motion that stays on its row changes nothing. A motion selects and focuses nothing. With `mouse: false` OpenTUI requests no motion, so no shade appears.

The palette: `hover` is replaced by `hover_bg`, which a bundled theme derives as `bg` mixed 30% toward `sel` (`theme/catalog.rs`), and a theme file may set with the optional `hover_bg` role. The built-in pair is `#1a1f2e` dark and `#edf1fb` light.

Consequences:

- (positive) Both lists answer the pointer the same way, so the pointer means one thing across the panes.
- (negative) Five bundled themes hold less than 7:1 text on the shade (catppuccin-latte, everforest, one-dark, rose-pine-dawn, tokyo-night-day). The theme tests name them in their shortfall list, as they already name the row tint.
- (negative) A motion repaints the whole frame when the row under the pointer changes. The layout is cheap and nothing is listed again, but the repaint is not limited to the two rows.

Alternatives considered:

- The table only — rejected: two lists that answer the same pointer differently.
- Keep the `hover` role and pick a new value — rejected: a role nothing drew, with a value that is not between the page and the selection.
- Repaint only the two rows — rejected for now: the table's lines are rebuilt by one paint, and the whole frame is the menu's own pattern.

Recorded 2026-11-30.

### Known gap: a folder table has no page in the compact tier (decided 2026-11-30)

Context: plan-00032 phase 1 checked the table at 40 columns and found that the folder table never reaches a page in the compact tier. `app/pages.rs` `sync` counted only documents (`Shown::has_document`), so a selected folder showed the list page and no table.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7): decided, and the gap is closed. Below 60 columns a selected folder's table is a page, as a file is. The record is "Decision: a folder's table is a page in the compact tier", at the end of this file.

Consequences:

- (positive) A folder's contents are reachable on a phone: Enter opens the table, and `‹`, `q`, and `Esc` go back.
- (negative) The 40-column live check covers the menu, the footer, and the table's page.

Recorded 2026-11-30.

### Decision: the sidebar keeps its visible rows, and the table's filter keeps its name index

Context: plan-00033 (audit of 0.19.1, 2026-11-30). The sidebar rebuilt its full visible list on every call (a key, a paint, a hover, a wheel step), so a `j` in a 100 000-entry folder cost about 240 ms, a hover about 100 ms, and a wheel step about 120 ms, against 14 ms at 10 000. The table filter built a name index for every key, and the visual range joined a path for every row on every paint.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D1 and D2): `Tree` keeps `visible`, the rows in order with their depth, and each node keeps its row index. `Tree::rebuild` recomputes both, and the expanded list the watches read, on each change that can move a row: a listing, an expansion, a collapse, a reveal, a changed refresh, and the dotfiles choice. A key or a paint reads one row (`Tree::row`, `Browser::row`) or the count, and a path maps to its index with a field read (`Tree::index_of`). `Browser` answers the finder's flat rows from the same accessors. The selection stays a path, so a rebuild keeps it and moves its index. The table's filter keeps the rows' name index on the folder: the first filter of a listing builds it, and a new listing drops it with the folder. A sort reorders the rows without changing their names, so it keeps the index. The visual range compares names below the folder and returns borrowed names, so a paint allocates nothing per row.

Consequences:

- (positive) At 100 000 entries a `j`, a hover, and a wheel step take about the same time as at 10 000 (the harness's floor), and the idle RSS drops from about 236 MB to about 106 MB.
- (positive) A filter key at 100 000 entries is within 2 times the 10 000 time.
- (negative) A rebuild walks every node, so a listing or an expansion of a huge folder pays one linear pass more. The pass is cheap next to the listing itself, and nothing runs on a key or a paint.
- (negative) The rebuild keeps one more copy of each visible path (`Tree::visible`) and of each expanded path (`Tree::expanded`).

Alternatives considered:

- A `HashMap` from path to index, maintained per change — rejected: the row index on the node needs no second copy of each path.
- Cache the rows as `Row` values — rejected: `Row` borrows the nodes; an index into the nodes keeps the borrow rule simple.
- Invalidate the filter index on each sort — rejected: the names do not change, and the index is only read by name.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: a listing sorts on precomputed keys and reads its metadata on a few threads

Context: plan-00033 audit (2026-11-30). A folder of 100 000 entries took about 0.9 s to show in its table. The worker spent about 350 ms in the sort, which called the natural collator for each comparison (about 1.7 million calls), and about 170 ms in one `lstat` per entry, on one thread.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D3): `sort_rows` builds each row's key once: the folder flag, the column's bytes (the natural collation key from `icu_collator`'s `write_sort_key_to`, the size and the time as big-endian bytes, the extension), and the natural name for a tie. `sort_by_cached_key` sorts on those keys; a descending sort reverses the column's bytes and nothing else. A folder past 4 096 entries has its `lstat` calls split over up to eight scoped threads, and the answers keep the listing's order. Owner, group, the time, and the size strings stay formatted for every row, as they were: the table's column widths need every cell, the formatting is about 30 ms at 100 000 rows, and the targets were met without lazy formatting.

Consequences:

- (positive) The table of 100 000 entries shows in about 0.4 s, under the 0.6 s target, with the same order the collator gave.
- (positive) A sort of 100 000 rows is about 80 ms on the worker, against about 350 ms.
- (negative) A row keeps its key bytes only while the sort runs; memory peaks higher during a listing of a huge folder by one key per row.
- (negative) The metadata reads take more threads on a large folder, so a listing of a folder on a slow network mount reads several entries at once.

Alternatives considered:

- Lazy formatting of every column (plan-00033 D3 as written) — deferred: the targets were met, and lazy columns would make the widths a second pass.
- A parallel `readdir` — rejected: a directory is read by one call.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: an auto-preview reads 256 KiB, and Tab reads the rest up to the cap

Context: plan-00033 audit (2026-11-30). Moving the list onto a 1.8 MB one-line JSON read and highlighted the whole first MiB before the reader showed it, about 280 ms each time, and the preview's memory was 68 MB. A `max_text_size` of up to 64 MiB made a plain text file of that size take over 1 GB.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D4 and D5): `fs::open_preview` reads at most `PREVIEW_BYTES` (256 KiB) of a text file, or the cap when the cap is smaller, and marks the document `preview`. The reader's footer says `preview 256 KiB`. Tab from the list to the reader asks for the whole file up to the cap (`app/reader.rs` `full_read`), through the same `Event::Opened` Enter's read uses, so the reader holds the whole file when it takes the focus. Enter reads the whole file as it did. `max_text_size` caps at 16 MiB (was 64): the setting's range, the page, the configuration page, and the schema follow, and a value above 16 is refused with the default, as any out-of-range value is.

Consequences:

- (positive) The JSON preview shows in about 170 ms (was about 280 ms) and holds 32 MB (was 68 MB).
- (positive) A plain text file at the cap is at most 16 MiB of text, not 64.
- (negative) A preview that is not focused does not show the rest of the file: the footer says `preview 256 KiB` until Tab or Enter. A file under 256 KiB is whole in a preview.
- (negative) Tab on a cut preview reads the file again, so it waits for the read; the first screen is the preview's own.
- (negative, not reached) A Markdown file keeps its memory: 1 MiB of Markdown with about 5 000 fences holds about 510 MB in the rendered view. The cost is the engine's view of the whole document, not the text copies, which the reader already keeps once (the bytes are dropped after the decode). Lazy rendering of the blocks needs the engine to render a window of a document; it is an open question for the owner (see the plan).

Alternatives considered:

- A cap per filetype (Markdown lower) — not decided: a new setting is a product decision for the owner.
- Reading the preview on the UI thread — rejected: no file I/O on the UI thread.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: the finder searches the whole tree, up to 2 000 000 entries or 30 s

Context: plan-00033 audit (2026-11-30). The finder's index walk stopped at 20 000 entries and the text search never learned it had been cut, so on a 200 000-file tree a phrase that exists returned `no matches`. The walk is breadth first and cheap (about 0.3 s for 200 000 entries on the arm64 Mac of the phase's live run, warm cache), so the cap was the limit, not the walk.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D6): `services/find.rs` `index` takes `Bounds` (the entries, the time, and the entries between two progress reports) and the cancel flag. `FINDER` is 2 000 000 entries, 30 s, and a report every 4 096 entries. The walk ends with `Index::stop`: `Complete`, `Entries(limit)`, or `Time(bound)`. A walk that ends exactly at a bound is complete, as the entry bound was before. `Index::stopped` returns the words the footer adds (`stopped at N files (the 2,000,000 entry limit)`, `stopped at N files (the 30 s limit)`), and the name status and the text status both add them after their count. The text scan names the bound it hit: `Bound::Hits` at 200 hits, `Bound::Bytes` at the 64 MiB read (`MAX_SCANNED_UNITS`), in plain words. Name matching is unchanged (`find_mode`). Closing the finder, or walking again after a dotfile toggle, sets the cancel flag, so a walk of a huge tree does not run on after its finder has gone.

Consequences:

- (positive) A phrase in the 200 000-file tree is found (live: `Room of Requirement` finds `house-042/wing-1/room-0403.txt`, `1 match`, the full text scan about 4 s).
- (positive) A stopped search is never silent: the footer names the bound it hit.
- (negative) A tree larger than 2 000 000 entries, or a walk slower than 30 s, is searched only as far as the walk got. The footer says so, and a text search covers those entries only.
- (negative) The index keeps each listed path three times (the path, its lowercase form, and its name's lowercase form), so a walk at the bound holds hundreds of megabytes. This is an estimate from the entry layout, not a measurement; the 20 000 cap bounded it at a few megabytes.

Alternatives considered:

- Let the walk run to its bound after the finder closes — rejected: a closed finder would keep a core busy for up to 30 s on a huge tree.
- A lower bound, such as the old 20 000 — rejected: the owner asked for the whole tree, and the 2 000 000 entry bound is the one the plan set.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: the finder's walk streams its count, and its list waits for the end

Context: plan-00033 D6 (2026-11-30). A walk of 2 000 000 entries takes seconds, and the finder used to show `indexing…` until the whole walk was done. A partial list would change under the cursor as the walk ran, and a text search that starts on a partial index would give hits that a later walk changes.

Decision (coordinator-delegated, 2026-11-30, plan-00033 C13): the walk sends `Event::Indexing` with its count after each batch, and the footer shows `searching… N files`. The list is not drawn while the walk runs: the rows stay empty, and the list and both searches start only when the walk is complete or stopped (`Event::Indexed`). The count is the walk's entries, not the matches. An empty query keeps its hint, and a count does not replace it.

Consequences:

- (positive) The user sees progress on a large tree, and a list that does not change while it is being read.
- (positive) A name or text search always covers a finished index, so its count and its stop words describe the same walk.
- (negative) A search on a huge tree shows nothing in the list for the walk's duration (about 0.3 s at 200 000 entries, up to 30 s at the bound).

Alternatives considered:

- Draw the partial list as it grows — rejected: the rows move under the cursor, and a name search on a partial index gives a count that changes at each batch.
- Show a spinner instead of the count — rejected: the count tells the user how far the walk is, and a bound of 2 000 000 is only useful with it.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: a folder's table is a page in the compact tier

Context: plan-00032 phase 1 (2026-11-30) found that below 60 columns the folder table never reached a page: `Shown::Folder` did not count as a page, so a phone could list a folder but not read its contents (the Known gap above). Auto-preview is off in the compact tier, so moving the list never shows a table there, and a file's page opens only on Enter.

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C14): below 60 columns a selected folder opens as a page, as a file does. `Enter` on a folder, and a tap on it, opens its table as the reader page and keeps the folder expanded in the list. `‹`, `q`, and `Esc` go back, and the table stays shown for the next visit. Enter on an expanded folder opens its table too; it does not collapse the folder in compact, and `h` collapses it. `app/pages.rs` `reader_page` counts a shown table as a page, and keeps the page while the selected folder's listing runs, since the table arrives after the page opens and the compact sync would otherwise hand the focus back to the list. `app/tree.rs` `activate` sends a folder through the reader path in compact. Medium and wide keep Enter's toggle and the table's auto-preview. The page's header drops its badges (`read-only`, `folder`, the entry count) below 60 columns, so the folder's name keeps its cells; the summary line counts the entries.

Consequences:

- (positive) A folder's contents are reachable at 40 columns, with the same back keys as a file, and the header reads `‹  hogwarts › gringotts` (it read `… › gr` with the badges).
- (negative) In compact, Enter on an expanded folder does not collapse it; the collapse is `h` there. A user who learned the wide tier's Enter-to-collapse meets a difference on a phone.
- (negative) `l` on a collapsed folder still only expands it in the list, with no page, as the tree's expand key does.

Alternatives considered:

- Auto-preview of a folder in compact — rejected: a move through the list would swap the page under the finger, and auto-preview is off in compact for files too.
- Enter keeps its collapse and a second key opens the table — rejected: no key is free for it on a phone, and the page is what Enter does for a file.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: the footer's key hints read the merged keymap, in their context

Context: the footer's hints were fixed text (`ui/hints.rs`), while the `?` card read the merged keymap. A key the user moved showed its old label in the footer. The card and the footer also read an action in every context, so a key bound to the same action in the changes screen showed on a list row after the user had unbound it in the list (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C15, C16): `Keymap::keys_in(contexts, actions)` lists the keys of the actions bound in the given contexts and in `everywhere`, each once, in table order. Each footer hint names its actions (`ui/hints.rs` `bound`), and the hints' contexts follow the pane (`contexts`: the table, the changes lists, the reader, the file list). A hint keeps its fixed label while its actions keep their default keys, as a card row does, so the default footer reads as it did; an action with no key reads `unbound`. The prompts and the Settings page keep fixed keys, since their keys are not the keymap's. The defaults are built once (`Keymap::defaults_ref`), because the footer compares on each paint. The footer's rows are rendered from the keymap the app holds (`Parser::keymap`).

Consequences:

- (positive) A rebound key shows its new key in the footer and on the card, and the footer lists the keys of the pane the user is in.
- (negative) A footer key is a tap only when it is one key the taps know (`app/keys.rs` `hint_presses`): a remapped `^b` or `alt+x` shows, but a tap on it does nothing.
- (negative) Below 80 columns the hints are ranked by the displayed key, so a remapped key ranks last and can be cut from a short row.

Alternatives considered:

- Build the hints from the card's rows — rejected: a hint names its action in a word of its own (`open`, `files`), and the card's rows carry longer text.
- Keep the fixed label and mark the changed key — rejected: the old key would still show.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: a notice's timer clears only its own notice

Context: each footer notice armed a two-second timer that cleared the footer's message (`app/wiring.rs` `clear_message_later`). A second notice inside the first one's two seconds was cleared when the first timer fired, so it stayed on screen for half a second (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C17): each arm takes a new generation (`Model::message_generation`). Its timer clears the message only when its generation is still the newest and the message is still the one it armed. A notice set without a timer, which replaces a timed one, is not cleared by that timer.

Consequences:

- (positive) A notice shows its two seconds, whatever notice came before it.
- (negative) A notice set without a timer keeps its text until the next action clears it, as before. A second notice replaces the first; notices are not queued.

Alternatives considered:

- A queue of notices with their own times — rejected: the footer shows one notice at a time, so a queue would hold notices the user cannot read in time.
- A generation on every message set — rejected: about seventy sites set the message; the check on arm covers the timed notices, which are the ones that clear.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: a folder change says which folder it reads

Context: while a listing runs, the table keeps the old folder's rows, dimmed. The summary read `reading… N entries` only when the listing was for the table's own folder, so a folder change showed the old folder's count for the whole listing, with no notice (plan-00033 D7).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D7 and C18): once the listing is slow (`SLOW_LISTING`, 150 ms), the summary reads `reading… N entries` for the listing being read, whichever folder the table shows. The old rows stay dimmed until the listing answers.

Consequences:

- (positive) A slow folder change names the folder it reads, with its count.
- (negative) Before the slow mark, a folder change shows the old folder's rows and count, dimmed, as it did.

Alternatives considered:

- Hide the old rows at once — rejected: the old rows show what is still on screen until the new listing answers, and the dim is the signal that they are old.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: a root whose only child is a folder opens on the welcome screen, and `R` asks before it copies

Context: plan-00033 D7 asked for two checks: the startup case of a root whose only child is a folder, which must show the welcome screen, and `R` (Duplicate), which must ask before it writes.

Decision: no code change; both already behave so and the phase checked them in the tree and live (plan-00033 C19, C20, 2026-11-30). `app/layout_tests.rs` `a_root_whose_only_child_is_a_folder_starts_on_the_welcome_screen` and `app/write_duplicate_tests.rs` `capital_r_writes_nothing_until_the_name_is_confirmed` pin them.

Consequences:

- (positive) The two behaviours are pinned, so a later change cannot drop either one unseen.
- (negative) None.

Alternatives considered:

- A fix anyway — rejected: nothing failed in the tree or in the live run.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: the dim role reads at 4.5:1 on the page

Context: `dim` is the secondary text: the footer's action words, the folder table's header and summary, the Settings group headings, and the key names of the card's rows. The default pair's `dim` was 3.73:1 (light `#7d8590` on white) and 3.63:1 (dark `#666d78` on `#0d1117`); on the palette's own page (`fallback_background`, `#131519` and `#f6f8fa`) it was 3.50:1 in both modes, under the WCAG AA threshold of 4.5:1 for normal text. The bundled themes were measured on their own `bg` and on the page fmc tints from it (`tinted_background`): every `fg3` reaches 5.02:1 on `bg` and 4.68:1 on the tint (plan-00033 D8, C24).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D8 and C24): the default `dim` is `#7f8692` (dark) and `#656d78` (light), 4.98:1 and 4.92:1 on the palette's page, 4.70:1 and 4.66:1 on its tint. The bundled themes keep their `fg3`, since each already reaches the threshold on both pages, so the catalog files do not change. `theme/theme_tests.rs` checks `dim` on the page and on the tint for every palette the app can show, and the shortfall list counts `dim` below 4.5:1. DESIGN.md's frontmatter follows the palette.

Consequences:

- (positive) Secondary text reads at AA in the default pair and in every bundled theme, on the page and on the tint.
- (negative) The default `dim` sits nearer `muted` (5.82:1 dark and 5.74:1 light on the page, both measured), so the two roles read closer together.
- (negative) A terminal that used the old default tone sees a lighter line on the footer and the table.

Alternatives considered:

- Derive `dim` from `fg3` in code, as `ignored` is derived — rejected: the bundled values already pass, and a derived value would hide the source's role.
- Use `muted` for `dim` — rejected: the two roles would be one colour, and the hierarchy the footer uses would be lost.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: Settings values show their unit, and the help line wraps at a space

Context: the Settings page showed `Max text size 1`, `Poll interval 2`, and `Tab width 4` with no unit. The help line under the list was one row with no wrap, so a help line wider than the page was cut mid-word at 40 columns (`Reader shows the file the list sele`); most help lines are wider than 40 columns less the indent (plan-00033 D8, C25, C26).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D8 and C25, C26): a number row shows its number and unit on the page: `2 rows` (`sidebar_jump`), `5 lines` (`reader_jump`), `2 s` (`poll_seconds`), `4 spaces` (`tab_width`), `1 MiB` (`max_text_size`), and `3 lines` and `12 lines` (the two context rows). The unit is singular for one (`1 space`, `1 row`, `1 line`). `Row::with_unit` makes the text; the file keeps the plain number (the schema and `json` are unchanged), and the number dialog types the plain number. The help line is a two-row text with a two-column left margin that wraps at a space (`WrapMode::Word`), so its second row lines up with the first. The list's window leaves five rows below it (`BELOW_LIST`, was four), so the list is one row shorter at each height.

Consequences:

- (positive) A unit names what a number counts, without a change to the file or the schema.
- (positive) A help line wider than the page breaks at a space; a word is cut only when it is wider than the page.
- (negative) The list shows one row less at every height, since a short help leaves its second row blank.

Alternatives considered:

- Shorten each help line to fit one row at 40 columns — rejected: the copy would lose meaning to fit a width.
- Put the unit in the label (`Poll interval (s)`) — rejected: the label column is 18 cells, and the unit names the value.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: one key notation, `Ctrl+` and `Alt+`, on the card and in the footer

Context: the footer wrote `^q`, `^d ^u`, `^o alt+i`, and `^←→` as fixed labels (`ui/hints.rs`), while the card's formatted rows wrote `Ctrl+/` and `Ctrl+o Alt+i` (`Chord::display`) and its fixed labels wrote `^q ^c` and `^f ^b b ^d ^u`. The owner asked for one style, and the card's formatter is the reference (plan-00033 D8, C27).

Decision (coordinator-delegated, 2026-11-30, plan-00033 D8 and C27): a key is written the way `Chord::display` writes it on the card: `Ctrl+q`, `Alt+i`, `Ctrl+← →`, `Ctrl+d Ctrl+u`, and `zz` for a sequence of plain letters. The card's fixed labels, the footer's fixed labels, the welcome card, and `docs/keymaps.md` follow it. `ui/hints_tests.rs` checks every footer key of the default keymap, on each screen state, for no `^` and no `alt+`, and each `Ctrl+` or `Alt+` token must be a key the formatter writes for a default binding. `keys/tests.rs` checks the card's labels the same way. `app/keys.rs` `hint_presses` reads the new labels, so a footer tap still presses the key. The Reader paging row's card label now matches its `KEY_SECTIONS` label, so a remapped paging key shows on that row, as the other rows do.

Consequences:

- (positive) A key reads the same on the card and in the footer, and the footer's key is one the card would name.
- (negative) A `Ctrl+` key takes three more characters on the footer, so at 80 columns the footer drops a hint sooner (`footer_tests.rs` pins the new width).

Alternatives considered:

- Use `^` everywhere — rejected: a remapped row is written by the formatter with `Ctrl+`, so the caret would make the defaults and a remap disagree.
- Build every footer label from the keymap — rejected: a footer label is short by design (`j k`, `Ctrl+q`), and a default footer must keep its text and width (C16).

Recorded 2026-11-30 (coordinator-delegated).

### Known gap: a Markdown table cuts a word in a narrow column (accepted for 0.20.0)

Context: at 40 columns a Markdown table in the reader and the `?` key page break a word in a cell: `Hous|e`, `Founde|r`, `Backspac|e`, measured live on the phase's release build (`house-points.md`, the Keys card). The table is OpenTUI's `TextTable` (`opentui-0.9.9/src/widget/markdown.rs` `table`; `text_table.rs` `column_widths`). With the default `ColumnFitter::Proportional`, each column shrinks by the square root of its excess, and a column can end narrower than its longest word; `WrapMode::Word` breaks at a space only when the word fits. `MarkdownTableOptions` has no minimum width per column, and fmc sets only the colours (`ui/markdown.rs` `table_options`). `ColumnFitter::Balanced` does not fix it: the house table's longest words fit its 35 cells together (34), but neither fitter searches for that layout.

Decision: accepted for 0.20.0 and tracked as an OpenTUI change: a column minimum width from its longest word, which `MarkdownTableOptions` does not offer (coordinator-delegated, 2026-11-30, plan-00033 C32). fmc's own wrap does not reach the table, so the cut stays until the engine gives columns a minimum. The plan's open question recommended a `Header: value` layout below the width where words stay whole; the coordinator chose the accepted gap instead, since that layout is a new look for narrow tables, which the owner has not chosen. Revisit it when an OpenTUI release gives each column a minimum width (read its changelog at each bump), or when the owner asks for the `Header: value` layout.

Consequences:

- (negative) At 40 columns a long word in a narrow column breaks across two lines (`Hous|e`, `Founde|r`, `Backspac|e`), in the reader and on the `?` Keys card, in both modes. `docs/markdown.md` says so.
- (positive) The table is the engine's own layout at every width, with no second rendering mode to keep in step.

Alternatives considered:

- A `Header: value` layout below the width where words stay whole (`ui/markdown.rs`, `reader/tables.rs`) — not built: a new look for narrow tables is a product choice. It is the first option to build if the owner asks.
- `ColumnFitter::Balanced` — rejected: the house table's longest words fit its 35 cells together (34), but neither fitter searches for a layout where each column keeps its longest word.

Recorded 2026-11-30 (coordinator-delegated).

### Known gap: a 1 MiB Markdown file holds about 500 MB in its rendered view, and the cap does not bound it (accepted for 0.20.0)

Context: plan-00033 D4 asked for Markdown blocks to render lazily where the engine allows. The audit measured a 1 MB Markdown file with 5 236 fences at 287 to 485 MB (release). Phase 2 measured the 1 MiB fixture with about 5 000 fences at about 510 MB RSS, and the phase left it there. The text is not the cost: the `Document` keeps one copy of it (`reader/document.rs`), and the rest is the rendered view of the whole document, which the locked `opentui` does not let fmc draw in a window (C9). `max_text_size` caps the bytes read, not this view, so a larger cap raises the Markdown cost too (16 MiB not measured).

Decision: accepted for 0.20.0, and documented in `docs/markdown.md` ("Size") (coordinator-delegated, 2026-11-30, plan-00033 C33). No Markdown-only cap and no windowed rendering in this release. The options that bound the cost are a Markdown-only cap, a new setting (a product choice for the owner, and the first follow-up if the owner wants a bound), or windowed rendering (an engine change, larger).

Consequences:

- (negative) A 1 MiB Markdown file with about 5 000 code blocks holds about 500 MB. A file with fewer blocks costs less; other shapes were not measured.
- (positive) A Markdown file opens and renders as before; nothing changes in what it shows.

Alternatives considered:

- A Markdown-only cap (for example 1 MiB) — not built: a new setting or a fixed limit for Markdown is a product choice.
- Windowed rendering of the blocks — not built: the engine must draw a window of a document, which the locked `opentui` does not offer here.

Recorded 2026-11-30 (coordinator-delegated).

### Decision: the shipped archives use a `dist` profile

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
