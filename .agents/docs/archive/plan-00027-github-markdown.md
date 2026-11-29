---
status: done
created: 2026-11-29T17:35:28+07:00
updated: 2026-11-29T21:03:00+07:00
phases:
    - id: 1
      title: Block styles - code panels, inline code, tables, quotes, links
      status: done
      note: "Verify green (1036 tests, 4 new). Live run on README and the fixture, dark and light, 80 and 140 columns: code panels and chips on code_bg, tables content-sized, no underline. Deviations: bundled themes derive code_bg (bg mixed halfway toward sel) instead of an edited file; the table header is bold with no fill (the header scope is shared with the source view's table cells); five bundled themes list text/code-bg in SHORT (below 7:1, all above 4.5:1); the source view's inline code spans also take the chip fill. Docs landed with the phase: architecture records, rust.md, DESIGN.md token, configuration.md, CHANGELOG. Commit ad65fba."

    - id: 2
      title: Source rewrites - HTML tags, badges, alerts
      status: done
      note: "Verify green (1057 tests). Live run on the fixture and README, dark and light, 80 and 140 columns: badge rows are chips in their shields colours, the alert label takes the kind colour, <br> is a space, <kbd> a key, <details> a marker with its body, the comment is hidden, and the code panels hold. Checked: the engine emits a badge as alt text, a link, and the URL in brackets, and the hook sets a per-span background, so chips use the hook. Deviations: <sub>, <sup>, and <small> are not dimmed (a source rewrite cannot style text), the alert glyphs are not checked against wide-glyph terminals, and the alert colours are palette roles (accent, added, keyword, modified, error) rather than GitHub's. Commit is recorded in phase 3's note."

    - id: 3
      title: HTML image tables as cards, code labels
      status: done
      note: "Commit 8067067 (the owner's feedback folded in, 2026-11-29: panel padding and the code_language setting). Verify green (1071 tests). Live run on README, dark at 140 columns: the four screenshot cells draw as pictures with their captions (the picture rows are blank in text capture), the captions have no tags, the code panels hold. Fixture, dark at 80: rust and sh top-right on their panels; a plain fence has no label. Decisions: D9 option 1 (the table grows, with a line map for the signs and search; tests: a sign below a grown table on its drawn row, a search hit's block names its source line and drawn row, the map is identity without a table). D10: a highlighted fence is labelled, an unhighlighted one is not (the engine finds a renderer only by an exact registered filetype). Alert marker outside a quote: fixed (the quote pass escapes it). Phase 2 commit is ab1597a. Owner feedback (2026-11-29): the panel has two columns of padding and one row above and below the code, and the language label sits on the top row when code_language is on (off by default). The garbled dotted row above the Settings caption is not reproduced: the Settings screenshot itself has a dark shadow band at its bottom edge, and the terminal here draws no graphics; the owner is asked for the terminal name. Owner feedback (2026-11-29): the panel has two columns of padding and one row above and below the code, and the language label sits on the top row when code_language is on (off by default). The garbled dotted row above the Settings caption is not reproduced: the Settings screenshot has a dark shadow band at its bottom edge, and the terminal used here draws no graphics; the owner is asked for the terminal name."

    - id: 4
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: "Docs: docs/markdown.md (every element's look, the limits), docs/index.md, docs/usage.md (pointer), DESIGN.md (the Rendered Markdown section and code-bg), README.md (the Preview Markdown bullet), CHANGELOG.md (Unreleased). Architecture records for D2, D3, D5 to D10 and the coordinator's amendments; rust.md contracts for the panel, the line map, and the decoration. Ledger: index.md rows; handover-00023 (partial); handover-00020 to -00022 archived as done. Commit is recorded in phase 5's note."
    - id: 5
      title: Final validation and the 0.15.0 release
      status: done
      note: "Released as 0.15.0, tag v0.15.0, at https://github.com/riipandi/fmc/releases/tag/v0.15.0. PR #59 merged (42970ea, from feat/github-markdown); release PR #60 merged (df8d98a, the version and changelog; merge d472fbd); `just verify` green on the release branch (1071 tests, licences ok); the release workflow succeeded, and its AUR job pushed nothing because AUR_SSH_KEY is not set. The arm64 archive's sum checks and `fmc --version` prints 0.15.0. Homebrew tap commit 7b992fb (stable 0.15.0). Nix flake PR #61 merged (60881e8, merge 490b029); flake.lock was not refreshed because nix is not installed on the release machine. Docs commit 8bd6279 (phase 4). The live terminal checks on the README and docs/markdown.md are the owner checks in handover-00023, not run in the release."
---

## Render Markdown the way GitHub does — release 0.15.0

### Objective

The owner's screenshot of fmc's README (2026-11-29) shows code blocks with no panel, a table whose first column takes half the width, and HTML shown as source. The owner prefers GitHub-flavoured rendering, as close to a GUI as a terminal allows. After this plan the rendered Markdown view draws code on a panel with its language, inline code as a chip, tables sized to their content with light borders, GitHub alerts, badges as chips, simple HTML (`<br>`, `<sub>`, `<details>`, comments, image tables) as GitHub would show it. Headings stay as they are, `#` marker included.

### Current state (verified 2026-11-29)

- **Engine** — OpenTUI 0.9.9's native Markdown (CommonMark 0.31.2 with GFM tables, strikethrough, task lists, autolinks; `.cache/opentui-native/0.9.9/host/opentui.h:1877-1883`); raw HTML is shown as source (`:1939`); no alerts, no footnotes.
- **Pipeline** — `src/ui/markdown.rs` `MarkdownView::show`: `frontmatter::as_fence` → `markdown_images::as_boxes` → `headings::with_markers` → `set_markdown`. `restyle` (`:97-135`): `code_bg` transparent (`:105`), table and rule colour `#888888` (`:110`), renderers for Mermaid, image boxes, and highlighted languages.
- **Scopes** — `src/ui/syntax/mod.rs:210-243`: `markup.raw` no background (`:234`), `markup.link` underlined (`:235`), headings bold only (`:240`).
- **Tables** — fmc sets no `table_options`; OpenTUI defaults to Grid, `ColumnWidthMode::Full`, which shares spare width evenly (`opentui-0.9.9/src/widget/text_table.rs:13-22,226`). A probe at 100 columns gave `Key`/`Does` 10/83 columns; with `Content` width and padding 1, `Key` is 7.
- **Images and HTML** — `src/reader/images.rs:61-66` `parse_html` reads one `<img>`; `src/reader/html.rs` reads tags without a parser; a `<table>` of images stays source. Badges (`[![alt](shields)](href)`) are several images in one paragraph, so the engine prints alt text and `(url)` where OSC 8 is missing. Fetching remote images and rasterising SVG were declined (`architecture.md:1899`).
- **Headings** — `src/reader/headings.rs` keeps the `#` markers (`architecture.md:1326`, plan-00011).
- **Search** — the rendered view's search counts lines of the prepared source (`src/ui/markdown_search.rs:127,182`): every rewrite must keep the line count.
- **Theme** — no code-background token; DARK `row_active_bg` `#222633` (`src/theme/mod.rs:166`), LIGHT `fallback_background` `#f6f8fa` (`:223`, GitHub's code background).

### Decisions

- **D1 (owner, 2026-11-29): GitHub-flavoured look.** Each element below follows GitHub's rendering where a terminal can draw it. Parity with Scouter no longer applies (plan-00026 D1).
- **D2: a `code_bg` theme token** in every bundled theme and the theme file format (optional in user themes, falling back to the selection background mixed with the page). Code panels, inline code chips, and the front-matter panel use it.
- **D3: tables** use `ColumnWidthMode::Content`, cell padding 1, borders in the theme's `border` colour, and a bold header on `code_bg`. Alignment and wrapping stay the engine's.
- **Amendments (coordinator, 2026-11-29, within the owner's go-ahead).** D6: option (a), the label and icon in the alert's colour, the bar stays the quote colour. D8: `<br>` is a single space within its line (option (a)); the line count holds. The table header without a fill is accepted. D7: the engine's per-span background is available in the inline hook, so chips are drawn as planned, with no fetch. D10: decided in phase 3 (see its note).
- **D4 (owner, 2026-11-29): headings are unchanged.** They keep their `#` marker (the 2026-11-27 record, `architecture.md:1326`, stands) and get no rule underneath. Rejected: hiding the markers; GitHub's rule under H1 and H2 (the owner declined both).
- **D5: links lose the underline** and keep the link colour; the `(url)` suffix in terminals without OSC 8 stays (hiding it would lose the address).
- **D6: GitHub alerts** (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`) draw their label with GitHub's icon glyph and colour (blue, green, purple, amber, red) and the quote bar in that colour.
- **D7: badges become chips.** A paragraph whose content is only linked or bare images with remote SVG or shields.io sources draws each as a chip: the alt text (or shields' label and message from the URL path) on a coloured background (shields' colour parameter when it names one, else the accent), chips separated by a space, wrapping as words. No fetch.
- **D8: simple HTML** is rewritten in place, keeping the line count: `<br>` → a line break inside the cell or paragraph, `<sub>`/`<sup>`/`<small>` → their text dimmed, `<details><summary>X</summary>` → `▸ X` with the body shown (no folding), `<!-- … -->` → hidden, `<p align=…>`/`<div align=…>` → their content (alignment is not drawn), `<kbd>` → a chip.
- **D9: an HTML `<table>` whose cells hold images** becomes a stacked list of picture boxes, each followed by its caption (`<sub>` or text in the cell). Rejected: a real grid (cell layout is beyond the engine's custom renderer; L effort).
- **D10: a fenced code panel shows its language** in the top-right corner, dimmed, with one column of padding left and right.
- **D11: bullets stay `-`** (the engine has no bullet option); footnotes and math are out (see Out of scope).
- **D12:** new items end their doc comment with `Since v0.15.0.`

### Execution rules

- Branch `feat/github-markdown` from `main` after plan-00026 is released. One commit per phase; `just verify` before each commit.
- No new dependency; every source rewrite is a pure function with its own `*_tests.rs` and keeps the line count (asserted).
- Every phase ends with a live run in a new Rex tab on `README.md` and a Harry Potter fixture (dark and light theme, 80 and 140 columns).

### Phases

#### Phase 1 — Block styles

`theme/mod.rs` and the theme JSON format gain `code_bg` (D2); `markdown.rs` `restyle`: `code_bg`, table options (D3), border colour; `syntax/mod.rs`: `markup.raw` background, `markup.link` no underline (D5), quote colour.

Validation: TestApp tests at 60 and 100 columns assert the code cell background equals `code_bg`, the `Key` column width is its content plus padding, the link cell has no underline; theme tests: every bundled theme has `code_bg`, a user theme without it loads.

Commit: `feat(markdown): code panels, inline code chips, and content-sized tables`

#### Phase 2 — Source rewrites

`src/reader/html.rs` grows the D8 rewrites; a badge pass (D7) in `reader/`; an alert pass (D6) through the inline hook (`markdown.rs:213`).

Validation: pure tests per tag, per alert kind, per badge shape (shields path, query colour, plain image); line counts equal before and after; README renders its badges as chips and the `<br>`/`<sub>` cells cleanly.

Commit: `feat(markdown): GitHub alerts, badge chips, and simple HTML`

#### Phase 3 — Image tables and code labels

The `<table>` image rewrite (D9) feeding the existing picture fences; the code panel label and padding (D10) in the code renderer, keeping the search index in step.

Validation: README's screenshot table draws four picture boxes with captions; a fenced `sh` block shows `sh` top-right; search finds text inside a labelled block at the right line.

Commit: `feat(markdown): image tables as pictures, and the language on code panels`

#### Phase 4 — Docs sync, agent docs sync, ledger close, handover

`docs/markdown.md` (every element's look), `DESIGN.md` (the `code_bg` token, the Markdown component), `docs/configuration.md` (themes' `code_bg`), `CHANGELOG.md`; `architecture.md` records D2, D3, and D5–D10; `index.md`; archive; handover.

Commit: `docs: GitHub-flavoured Markdown rendering`

#### Phase 5 — Final validation and the 0.15.0 release

`just verify`; live run on README, `docs/*.md`, and the fixture in dark and light; ship 0.15.0.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Styles | cell colours, table widths | dark, light, 80/140 cols |
| Rewrites | per tag, alert, badge; line counts | README badges and table |
| Cards and labels | rewrite output, search lines | README screenshots |
| E2E | n/a: no E2E harness | — |

### Out of scope

Footnotes; math (`$…$`); centred alignment; folding `<details>`; fetching remote images or SVG; replacing the native Markdown engine.
