# Architecture: Syntax

updated: 2026-12-25T00:58:40+07:00

Grammars, highlight queries, injections, and file types. The record format and the list of every record: `../architecture.md`.

## Phase 1 ships exactly Scouter's 16 tree-sitter grammars

Superseded for the owner's twelve extra grammars by "Approved deviation: the owner's extra grammars are highlighted" (plan-00006 O2, 2026-11-27). Scouter's set is unchanged.

Context: Scouter highlights JavaScript, TypeScript, TSX, Markdown (with inline), and Zig through OpenTUI's bundled grammars, plus JSON, CSS, HTML, Go, Rust, Python, Bash, YAML, TOML, C, and Java from `scouter:grammars/manifest.json`. The owner's wider Neovim set waits.

Decision: OpenTUI's bundled grammars plus one crate per remaining language, pinned exactly (`rules.md`, "Dependencies"), with Scouter's `highlights.scm` files loaded through `include_str!`.

Consequences:

- (positive) Every file is coloured as Scouter colours it.
- (negative) Grammar crates are native C builds; compile time grows.

Alternatives considered:

- Scouter's set plus the Neovim set — rejected for phase 1: a file Scouter shows plain would be coloured, a deviation; parked in the roadmap.

## JavaScript, TypeScript, TSX, JSX, Markdown, and Zig use Core's highlight queries

Context: Scouter colours these with the queries `@opentui/core` ships (`assets/{javascript,typescript,typescriptreact,markdown,markdown_inline,zig}/highlights.scm`); the Rust binding bundles the grammar crates' own queries, which name some captures differently (TypeScript property: plain text in Scouter, function colour in fmc; `issue-00001-w3-reader-parity-gaps.md`).

Decision: fmc depends directly on `tree-sitter-javascript`, `tree-sitter-typescript`, `tree-sitter-md`, and `tree-sitter-zig` at the exact versions `opentui` 0.9.9 links, and registers Core's copied queries (MIT notice beside them) for those languages. Chosen by the owner on 2026-11-26.

Consequences:

- (positive) Colours match Scouter cell for cell; no extra C build, the crates are already in the graph.
- (negative) Four direct dependencies whose versions must move with every `opentui` bump.

Alternatives considered:

- Keep the binding's bundled queries and record a colour deviation — rejected by the owner: a visible difference on six languages.

## Approved deviation: `file_associations` in `settings.json` picks a file's filetype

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

## Approved deviation: the owner's extra grammars are highlighted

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

## Approved deviation: the owner's remaining grammars are highlighted (plan-00018)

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

## Approved deviation: Dockerfiles, build files, and common config files are highlighted (plan-00024)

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

## Approved deviation: git and EditorConfig files are highlighted from crates (plan-00024)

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

## Approved deviation: C++, C#, Ruby, PHP, Kotlin, Swift, and Dart are highlighted (plan-00024)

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

## Approved deviation: `.eex` and `.leex` are read as HEEx

Context: Elixir's EEx templates (`.eex`, and `.leex` for LiveView) have a grammar, connorlay/tree-sitter-eex, that has no licence, so fmc cannot vendor it (plan-00018, O4). Scouter shows these files plain (`docs/parity.md`, "Languages beyond Scouter's"). The HEEx grammar (`tree-sitter-heex`, MIT, registered in `src/reader/language.rs`) covers the tags and HTML of a template, which is most of what an `.eex` file holds.

Decision (owner, 2026-11-28, plan-00020 D9): `.eex` and `.leex` map to `heex` in `reader/language.rs` `EXTENSIONS`, so the tags and HTML are coloured and the text around them stays plain. A file with the extension reads as HEEx in every view and in a Markdown fence's `heex` name. Rejected: asking the author for a licence, and dropping eex from the owner's set.

Consequences:

- (positive) A template's markup is coloured in the same way as a `.heex` file's.
- (negative) Elixir code inside `<%= %>` and `<% %>` is not coloured as Elixir: the HEEx grammar paints what it parses, and fmc has no EEx grammar.

## Approved deviation: vimdoc, just, luadoc, and luap are vendored and highlighted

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

## Decision: Lua patterns are an injection; Lua documentation comments take the documentation capture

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

## Decision: an injected sigil's body is left to its injection

Context: Core's cascade orders the captures by fewer dotted parts first, then by start, and a later capture paints over an earlier one (`opentui-0.9.9/src/syntax/highlight.rs`, `highlights`, and `core_captures`). Elixir's highlights paint a whole sigil `string.special` (`src/ui/syntax/queries/elixir/highlights.scm`), a 2-part name, which paints over the 1-part captures inside it. Before the fix, a live run of a `~H` sigil coloured `<div class="owl">` and `if @name do` as strings, although the HEEx injection gave them `tag` and `keyword` (`--format=html` capture, 2026-11-27, plan-00013 phase 1).

Decision: the Elixir highlights do not paint the whole body of a sigil that has an injection (`H`, `LVN`, `HOLO`, `r`, `R`, `SQL`, `MD`, `PY`, `JS`, `VUE`). Its delimiters stay `string.special`, as the crate has them, and `~r` and `~R` keep their `string.regex` delimiters. The rest of the file is the crate's (`tree-sitter-elixir` 0.3.5). Other sigils (`~s`, `~S`, `~w`) keep the whole-body capture. The `~r` rule that captured the whole sigil `string.regex` is dropped too (`fix(syntax)` commit after phase 2, found in the final live run): a 2-part capture over the body hid the regex's operators and escapes.

Rejected: a suppression as Core has for `markup.raw.block` (`highlight.rs`, the injected-container rule in `Run::layer`): it is in the locked binding, which fmc does not change. Rejected: no sigil rule at all: `~s` and `~S` would lose their string colour.

Consequences:

- (positive) A HEEx template inside `~H` is coloured as HEEx, with its expressions as Elixir, and `~r` regex and `~SQL` as their languages.
- (negative) The vendored Elixir highlights are the crate's file with this one rule split in two. `rust.md` names the difference, so a later copy from the crate keeps it.

## Approved deviation: HTML's `<script>` and `<style>` bodies are highlighted

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter registers its HTML grammar with its highlight query only (`scouter:src/reader/grammars.ts:9-17`), and that query has no capture for the `raw_text` of a script or style body (`scouter:grammars/html/highlights.scm`), so both bodies show plain. Core's injections are only Markdown's (`@opentui/core`, `chunk-bun-rgb7yx3r.js:4398-4438`).

Decision (owner, 2026-11-27, plan-00013: the owner named HTML's `<script>` and `<style>` among the pairs): the bodies are highlighted, `<script>` as JavaScript and `<style>` as CSS, by the crate's own `queries/html/injections.scm` (`tree-sitter-html` 0.23.2, verbatim).

Consequences:

- (positive) An HTML page's script and style read as JavaScript and CSS in every view that highlights HTML, including a Markdown `html` block.
- (negative) A `<script>` or `<style>` body in HTML is coloured where Scouter shows it plain. The difference is on `docs/parity.md`.

Alternatives considered:

- Scouter's plain HTML: rejected by the owner's request.
- `<style>` only: not taken. The owner named both, and the crate's file has both.

## Approved deviation: JavaScript, TypeScript, and Python code inside a file is highlighted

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

## Approved deviation: seven more languages are highlighted (plan-00029)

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
