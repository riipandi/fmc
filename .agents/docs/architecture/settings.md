# Architecture: Settings

updated: 2026-12-25T16:47:27+07:00

settings.json, its page, themes, and the remembered state. The record format and the list of every record: `../architecture.md`.

## Decision: a read-only `settings.json` with its keys

Superseded in part by "fmc writes its settings.json, atomically" (plan-00015, D1): the read, the keys, and the notices below stand; the "never writes the file" part does not.

Context: auto-preview and the `[`/`]` steps must be configurable (owner, 2026-11-27); RI-9 planned `~/.config/fmc/settings.json`.

Decision: fmc reads `~/.config/fmc/settings.json` (under `$XDG_CONFIG_HOME/fmc/` when set) once at start. Keys: `auto_preview` (bool, default `true`), `sidebar_jump` (positive integer, default 2), `reader_jump` (positive integer, default 5). A missing file means the defaults. A file that fails to parse, or a key with a wrong type or a value below 1, is not applied: fmc keeps the defaults for the bad keys and shows a notice once. Unknown keys are ignored. fmc never writes the file in this step; saving UI state and the theme override stay in RI-9. Crate: `serde_json` only (the parse reads a `Value`; `serde` derive, also approved, is not needed). Approved by the owner on 2026-11-27.

## fmc writes its settings.json, atomically, and never over text it cannot read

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

## Approved deviation: the Settings page edits settings.json on Ctrl+, and saves each change at once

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

## Approved deviation: fmc remembers its UI state in meta/state.json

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

## Approved deviation: fmc writes a JSON Schema of settings.json to meta/config.schema.json at start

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

## Approved deviation: fmc offers a theme catalog, chosen in settings.json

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

## Approved deviation: `:settings` opens the Settings page

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: `Ctrl+,` arrives only through the kitty keyboard protocol (`docs/install.md`). A terminal without it cannot open the Settings page at all.

Decision (owner, 2026-11-28, plan-00025 D6): `:settings` and `:set` on the `:` command line open the Settings page on every terminal. `Ctrl+,` stays. Both open the same page (`app/command.rs`, `app/settings.rs` `open`).

Consequences:

- (positive) Every terminal reaches the settings page, and the page's writes stay the only writes to `settings.json`.
- (negative) Two commands open one page; the `:` line gains two words that Neovim does not have as settings commands.

## fmc remembers the UI state for each browsed folder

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

## A save takes one lock and writes only the keys it changed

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

## At most 50 folders are remembered, and the state file is owner-only

Context: The state file lists folder paths, which the flat file did not. Its size must stay bounded. A folder that is missing, such as one on an unmounted drive or a folder moved away, may be back later.

Decision: `state::MAX_ROOTS` is 50. A save drops the least recently used entries past that count, by `used`. A folder whose path is missing keeps its entry, so an unmounted drive keeps its choices. `services::save_private` is the only writer of `state.json`, and it writes mode 0600 whatever the old file had. The settings file keeps its mode, since it lists no folder. A save writes at most 1 MiB: past it, visits are dropped, the least recently used root's first (`state::fit`), and bookmarks and values stay. A read takes up to 16 MiB. A file that is there but cannot be read refuses the save, since a save over it would erase the other roots (audit-00003, F-02).

Consequences:

- (positive) The file has a fixed upper size, and only its owner can read the folder paths in it.
- (negative) The fifty-first folder used forgets the least recently used one, with its choices.
- (negative) A deleted folder keeps its entry until it ages out, because a save does not check that a folder exists.

Alternatives considered:

- Dropping the entries of missing folders at each save — rejected: an unmounted drive would lose its choices.
- No cap — rejected: the file would grow with every folder ever opened.
- Mode 0600 on `settings.json` as well — rejected: that file lists no folder, and a save keeps the mode the owner gave it (the record "fmc writes its settings.json, atomically").

## The old flat state file reads as empty, with no migration

Context: Until this change `state.json` held the seven values for the whole app, with no `roots`. The project is early-stage and keeps no backward compatibility (`rules.md`, "Dependencies").

Decision: a text with no `roots` object holds no entries, so the first start after this change uses the defaults and the `find_mode` in `settings.json`, and the first save replaces the file. No migration code is written.

Consequences:

- (positive) No migration code to keep or test.
- (negative) The choices kept from earlier runs (the widths, wrap, the changes view, dotfiles, and the finder's matching) reset once, for every folder.

Alternatives considered:

- Moving the flat values into one folder — rejected: the values belong to no folder, so the first folder would inherit choices made in another.
- Keeping the flat keys as a fallback — rejected: a shim the early-stage rule removes.

## The settings file takes nine more keys, and the Settings page edits fifteen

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

## The Settings page's list scrolls to the selection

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

## Decision: Settings values show their unit, and the help line wraps at a space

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
