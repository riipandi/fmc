# Architecture: Markdown

updated: 2026-12-25T00:58:40+07:00

Rendered Markdown, Mermaid, images, and tables. The record format and the list of every record: `../architecture.md`.

## Approved deviation: search runs in the rendered Markdown view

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

## Approved deviation: the rendered view shows git change signs beside its blocks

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

## Approved deviation: a Mermaid fence in rendered Markdown is drawn as a diagram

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

## Decision: Mermaid is drawn by `mermaid-text` with a strict column budget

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

## Decision: a Mermaid diagram is measured by layout, so a resize measures it again

Context: the renderer runs when a block is built or changes, and when streaming ends (`opentui-0.9.9/src/widget/markdown.rs:928-931`, `1013`, `1359-1375`). `CodeBlock` carries no width (`markdown.rs:157-175`), and a window resize does not rebuild the document, so a renderer that reads the width when it runs keeps the old width. Rebuilding the document on each resize would also reset its scroll.

Decision: the renderer returns a measured `Custom` widget (`Custom::measured`, `opentui-0.9.9/src/widget/custom.rs:155-171`). Layout offers it the reader's width through `Component::measure`, and a resize measures it again. Proof: the TestApp test `a_resize_measures_the_diagram_again` (`app/mermaid_tests.rs`), and a live run, where a 100 to 60 column resize with the document open changed the frame's reason from `the reader has 65` to `the reader has 53` (2026-11-27). Chosen over re-showing the document on resize (`MarkdownView::show`), which rebuilds it.

Consequences:

- (positive) The reader's width reaches the diagram with no resize hook and no shared width cell, and the document keeps its scroll position.
- (negative) `measure` runs inside native layout, so it must not change other widgets. A render happens once per width: about 0.6 ms for the largest sample at 60 columns (spike §7).

Alternatives considered:

- Re-show the document from the resize path — rejected: it rebuilds the whole document and resets its scroll.
- A shared width cell read when the renderer runs — rejected: the renderer does not run on a resize, so an open document would keep the old width.

## Decision: a diagram wider than the reader falls back to its source in a frame

Context: rendered Markdown wraps and has no horizontal pan, so a diagram wider than the reader cannot scroll sideways. Grok's Mermaid falls back to the source in the same way (`xai-grok-markdown/src/mermaid.rs`, the spike's source). Plan-00006 D2 records the rule.

Decision: a diagram that is too wide for the reader (the strict budget) or that the engine cannot draw shows its source in a frame (`│`, `─`), with the source lines wrapped inside it and one reason row in `muted`: `too wide: <N> columns, the reader has <M>`, `unsupported diagram: <keyword>`, or `parse error: <message>`. The reason is cut to the width with `…`. Under five columns there is no room for the frame (`reader/mermaid.rs` `framed`). An empty fence is an ordinary code block. Owner approved (2026-11-27, D2).

Consequences:

- (positive) The source stays readable at every width, and the reason says why the diagram is not drawn. A phone shows a frame, not a broken drawing.
- (negative) A wide flowchart is a frame at phone widths. Its reason gives the width the diagram needs; `m` shows the source as plain text, without the frame.

Alternatives considered:

- Clip the diagram or pan it sideways — rejected: rendered Markdown has no horizontal pan, and a clipped diagram loses its arrows.
- Scale the diagram down to fit — rejected: the engine already compacts within its budget, and a diagram that still does not fit is a fallback.

## Approved deviation: rendered Markdown headings keep their `#` marker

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

## Decision: heading markers are a source rewrite, not an inline hook

Context: the plan asked for a check first. The inline hook (`opentui-0.9.9/src/widget/markdown.rs:213-223`, `InlineContext`) receives the block's inline text as `source`, which has no `#` run: `# Hogwarts` gives `source="Hogwarts"` (a TestApp probe, 2026-11-27, through `MarkdownView` with the dark palette). The span style does not give the level either: the app's theme sets `markup.heading.1` to `.6` to the same bold function style (`src/ui/syntax/mod.rs:97-99`), and the probe shows the same foreground and attributes for levels 1 to 6. So the hook cannot tell `##` from `###`.

Decision: a pure source rewrite in the core crate (`src/reader/headings.rs`, `with_markers`), called from `MarkdownView::show` before `set_markdown`. Each ATX heading keeps its real run, which the engine conceals, and the same run is written again as HTML entities (`&#35;`) at the start of its text. A setext heading takes the same treatment, and its underline line becomes empty. Fenced code, indented code, and HTML blocks are left as they are. Every source line stays a line, so the line mapping that plan-00010 relies on holds. The entities matter: a backslash escape (`\#`) takes a different colour (`#a7c7a1` in the dark palette), while `&#35;` takes the heading's colour (the TestApp test `each_heading_level_shows_its_marker_in_the_heading_colour`).

Consequences:

- (positive) No engine change and no new dependency. The rewrite is pure and unit-tested (`headings_tests.rs`, 21 cases), and the TestApp test checks the colour on screen.
- (negative) The rewrite is a line scanner that follows CommonMark's block rules only as far as it needs. Known limits, all leaving the heading unmarked rather than marking code: a multi-line setext heading, a setext heading inside a list or a quote, and a line that only opens an HTML tag (start condition 7).

Alternatives considered:

- The inline hook with the level from `source` or the style — rejected: neither carries the level (above).
- Parsing with `tree-sitter-md` — rejected: it needs the `tree-sitter` crate in the core, which `rules.md` does not approve.
- Backslash escapes (`\#\#`) — rejected: they take the escape colour, so the marker would not be in the heading's style.

## Approved deviation: front matter is a code block in the rendered view

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: OpenTUI's Markdown has no front matter. An opening `---` is a thematic break, the YAML or TOML lines after it are a paragraph, and the closing `---` turns the line before it into a heading. Scouter draws through the same OpenTUI and has no front matter handling. A live run of Scouter through Rex on 2026-11-28 (the installed binary is 0.3.1, not the v0.3.4 baseline) showed a `vault.md` with YAML front matter as a rule, the fields as a paragraph, and a `---` heading line, and an `owls.md` with TOML front matter as its `+++` lines and fields in plain text.

Decision (owner, 2026-11-28, plan-00020 D11 and D12): in the rendered view only, a front matter block at the very start of the file is written as a code fence before the view reads it. An opening `---` line becomes a `yaml` fence and its closing `---` becomes a fence closing; `+++` lines become a `toml` fence (`reader/frontmatter.rs` `as_fence`). The rewrite runs in `ui/markdown.rs` (`show`, and `block_lines` for the git signs), and in `ui/markdown_search.rs` (`index`), before the block split and the heading markers, so the grammar and OpenTUI read the same fence. Each line stays a line, so the search, the git signs, and the block mapping keep their rows. The source view (`m`) shows the file as it is. A file whose first line is not a marker, with no closing marker, with an empty block, or with a fence inside the block is left alone, and a `---` rule later in the file is untouched. Rejected: a property table (nested values read poorly, and its rows no longer match the source), and hiding the block.

Consequences:

- (positive) The fields are highlighted as YAML or TOML, and the block is set apart from the text below.
- (negative) Front matter is drawn as code, not as text, which Scouter does not do.
- (negative) JSON front matter, and front matter below the first line, are drawn as OpenTUI draws them.

## Approved deviation: local images draw as pictures in rendered Markdown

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

## Decision: the rendered Markdown view draws as GitHub does, where a terminal can

Context: the owner's screenshot of fmc's README (2026-11-29) showed code blocks with no panel, a table whose first column took half the width, and HTML as source. The rendered view followed OpenTUI's default look, which was chosen for parity with Scouter (`research/scouter-inventory.md` §7). With the parity goal retired, the reference is GitHub's rendering, which the README and most of the Markdown fmc reads were written for.

Decision (owner, 2026-11-29, plan-00027 D1): each element follows GitHub's rendering where a terminal can draw it. Headings are unchanged: each keeps its `#` marker and gets no rule underneath (plan-00027 D4, the owner's choice; the 2026-11-27 record above stands). Bullets stay `-`, since the engine has no bullet option. Footnotes and math are out of scope.

Consequences:

- (positive) A README and a docs page read the way they read on GitHub: code on a panel, badges as chips, tables that fit their cells.
- (negative) The rendered view no longer matches Scouter's Markdown look; the source view (`m` again) is unchanged.

Alternatives considered:

- Keep the engine's look and wait for parity work — rejected by the owner: the screenshot is the reason for the change.
- Hide the heading markers and draw GitHub's rule under H1 and H2 — rejected by the owner (D4).

## Decision: a `code_bg` theme role paints code panels and code spans

Context: OpenTUI's code blocks take their background from `MarkdownColors.code_bg`, and fmc passed a transparent one, so a block had no panel. A block with a search mark is drawn by fmc's own renderer, which also had no fill. No palette token named a code background.

Decision (owner, 2026-11-29, plan-00027 D2): `Palette.code_bg` is a token of every palette. The built-in dark pair uses `#1c1f26` and the light pair `#f6f8fa` (GitHub's code background). A theme file may set `code_bg`; without it, the value is `bg` mixed halfway toward `sel`, which keeps every bundled theme and every user theme that predates the role working. The view paints it behind a fenced block (the engine's default block, and fmc's renderer with a mark), and `markup.raw` paints it behind an inline code span.

Consequences:

- (positive) A code block is a panel, and an inline code span is a chip, in every bundled theme.
- (negative) The bundled themes' code background is derived, not chosen per theme; the owner can set `code_bg` in a user theme to change it. The source view of a Markdown file shows code spans on the same chip, while its fenced blocks keep no fill (`markup.raw.block`).

Alternatives considered:

- A fixed code background for every theme — rejected: it ignores the theme's own page and selection colours.
- Editing the 16 bundled theme files to add `code_bg` — rejected for now: the files are the bjarneo/editor catalog, and a derived value is the same rule for all of them.

## Decision: tables are as wide as their cells, with light borders and no header fill

Context: OpenTUI's default table is a grid whose columns share the spare width evenly (`opentui-0.9.9/src/widget/text_table.rs:13-22,226`), so a README's two-column table gave its first column half the width. Its header is styled by the `markup.heading` scope, which the source view of a Markdown file shares for its table cells (`queries/markdown/highlights.scm`).

Decision (owner, 2026-11-29, plan-00027 D3): the rendered view sets `ColumnWidthMode::Content`, one cell of padding on each side, and borders in the theme's `border` colour. Alignment and wrapping stay the engine's. The header is bold in the heading colour, with no fill: a fill needs a header style the engine does not offer, and the only scope that reaches it is the source view's table scope, which would fill every source table cell. This is a deviation from D3 as drafted (the header on `code_bg`).

Consequences:

- (positive) Each column is its widest cell plus two cells of padding, so a short key column stays short.
- (negative) The header row has no background, unlike GitHub's.

Alternatives considered:

- A header fill through the source scope — rejected: the source view's pipe table cells use the same scope, so every source cell would be filled.
- A custom table widget — rejected: the engine's table already wraps and aligns, and a second one is more code to keep in step.

## Decision: links lose the underline and keep the address where OSC 8 is missing

Context: the engine underlines a link's label and its URL with the `markup.link` scope, and a terminal without OSC 8 prints the URL in brackets after the label, so the address stays visible.

Decision (owner, 2026-11-29, plan-00027 D5): the label and the URL keep the link colour and lose the underline. The `(url)` suffix stays in terminals without OSC 8: hiding it would lose the address.

Consequences:

- (positive) A link reads as a coloured word, as on GitHub.
- (negative) Without the underline, a link is told apart from text by its colour only.

Alternatives considered:

- Keep the underline — rejected by plan-00027 D5: it is the one visual cue GitHub drops for links.

## Decision: GitHub alerts colour their label, and the quote bar keeps the quote colour

Context: a GitHub alert is a blockquote whose first line is `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`. The engine draws every quote bar in one colour for the whole document (`opentui-0.9.9/src/widget/markdown.rs`, the quote's `border_color(styles.quote_border)`), so a bar cannot take a colour per alert, and the marker is text the inline hook sees.

Decision (owner's plan decision D6, amended by the coordinator on 2026-11-29: option (a)): the hook replaces the marker with a label, the icon and the title, in the alert's colour and bold. The bar stays the quote colour. The colours are palette roles, so each theme sets them: note is the accent, tip the added colour, important the keyword colour, warning the modified colour, and caution the error colour. Icons: `ℹ` note, `✦` tip, `‼` important, `⚠` warning, `✖` caution.

Consequences:

- (positive) Each kind reads at a glance, in every bundled theme, with no engine change.
- (negative) The bar is not coloured per kind, unlike GitHub's.
- (negative) The label is in the palette's colours, not GitHub's, which the coordinator accepted on 2026-11-29.
- (positive) Only a quote's marker is labelled: the quote pass writes a backslash before it (`\\[!NOTE]`), which the engine reads as nothing and the hook sees in the paragraph's source. A `[!NOTE]` outside a quote stays text (fixed in phase 3, the coordinator's instruction of 2026-11-29).

Alternatives considered:

- A custom alert box with its own bar colour — rejected for this release: the body's inline Markdown would have to be drawn again.

## Decision: a badge row is chips, drawn by the inline hook from the shields.io colour

Context: a README's badges are linked images, `[![alt](src)](href)`, which the engine draws as the alt text, a link, and the URL in brackets. The hook receives each span's style, so a span can take a background, and it receives the paragraph's source (`InlineContext.source`), which names the badge's colour.

Decision (owner's plan decision D7, checked on 2026-11-29): a paragraph whose content is only linked or bare images from remote SVG or shields.io sources is drawn as chips. Each chip is the alt text (or the shields.io label and message from the path when the alt is empty) on the shields.io colour (a named colour or a hex `color` parameter or last path part, with shields.io's standard names), else the accent, in bold white. Chips are separated by a space and the URL suffixes are not drawn. Nothing is fetched. A badge's colour is read from its URL only: the image itself is never read.

Consequences:

- (positive) The README's badge row reads as chips, in the colours its URLs name.
- (negative) A paragraph that mixes a badge with text is not a badge row, and keeps its engine look.
- (negative) The chip text is white on the colour; a light colour such as yellow has less contrast.

Alternatives considered:

- Bold text in the badge colour with a `▌` lead, no background — not needed: the hook can set a background per span.

## Decision: simple HTML is rewritten as Markdown, line for line

Context: the rendered view showed raw HTML as source (`opentui-0.9.9/src/widget/markdown.rs`). A README uses `<br>`, `<kbd>`, `<details>`, `<summary>`, `<p align>`, and comments. Search and the git signs count lines of the prepared source, so a rewrite must keep every line.

Decision (owner's plan decision D8, amended by the coordinator on 2026-11-29: `<br>` is a space): `reader/html.rs` `simplified` rewrites, line by line, `<br>` to a space within its line; `<kbd>` to an inline code span; `<summary>` to `▸ ` and its close to nothing; a comment, including one across lines, to nothing; and the wrappers `<p>`, `<div>`, `<details>`, `<center>`, `<sub>`, `<sup>`, and `<small>` to nothing, keeping their text. Fenced code and code spans are left alone. The rewrite runs last in `ui/markdown_images.rs` `prepared`, after the front matter and the boxes, so every site that reads the prepared source reads the same text.

Consequences:

- (positive) A README's `<br>`, `<kbd>`, and `<details>` read as they do on GitHub, and the line count holds for search and the signs.
- (negative) `<sub>`, `<sup>`, and `<small>` are not dimmed: the text is plain, since a source rewrite cannot style it. Accepted by the coordinator on 2026-11-29.
- (negative) `<details>` is not folded: its body shows, as D8 says.

Alternatives considered:

- A line break for `<br>` — rejected by the coordinator: it adds a line, which breaks the line count the search and the signs rely on.

## Decision: an image table is a stack of picture cards, and the source lines of the view are mapped back to the file

Context: a README's screenshot table, `<table>` with a picture and a caption in each cell, is HTML the engine shows as source. Drawn as pictures, each cell is a box and its caption, so the table grows in lines: four cells take twelve source lines in place of the table's ten. The git signs and the rendered search read the source by line (`ui/markdown.rs` `block_lines` feeds `reader/rendered_signs.rs`), so a longer view would put every line below the table out of step with the file.

Decision (owner's plan decision D9, with the coordinator's choice on 2026-11-29: let the table grow and map the lines): `reader/tables.rs` `cards` writes each `<img>` in a cell as a box fence and the cell's text without the images as a paragraph, and it reports for each line of the result the source lines it came from (`Cards::from`). Every line of a table comes from the table's lines. `ui/markdown_images.rs` `prepared_lines` keeps that map with the text, and `ui/markdown.rs` `block_lines` returns each block's source lines through it, so the signs read the file's lines. The search reads blocks by index, and each block is drawn at its own top (`block_tops`), so a hit below the table lands on its own block. A table with no image, or one in a fence, is left as source.

Consequences:

- (positive) The README's screenshots draw as pictures with their captions, and the lines below the table keep their git signs.
- (negative) A changed table marks every card made from it: the card's bar covers the table's lines, since a card cannot name its own line.
- (negative) A cell's links (`<a href>`) are not links in a card's caption: the caption is text. A limit, not a decision.

Alternatives considered:

- Packing the captions into the box fences so the line count holds — rejected: the box format would carry the caption, and four cards still take more lines than the ten a README's table has.
- Keeping the table as source — rejected by the owner: the screenshots are the point of the table.

## Decision: the code panel's language is an option, `code_language`, off by default

Context: the panel names its fence's language (the record above). A language name on every panel adds a label to each block, and the owner's screenshot of the README (2026-11-29) showed the label row as an empty band above the code when it was alone on its row.

Decision (owner, 2026-11-29): `code_language` in `settings.json` (a boolean, default `false`, on the Settings page in the Reading group) turns the label on. When it is on, the label sits on the panel's top padding row, in the top-right corner, dimmed; it takes no extra row. The panel is symmetric: two columns of padding left and right of the code, and one panel row above and below it, whether or not the label is on. The line map is unchanged: the panel is drawn from the same source lines, so the signs and the search read the same blocks.

Consequences:

- (positive) The label is off by default, so a README reads as the owner's screenshot did before the option, with the panel padding.
- (negative) A panel is two rows taller than the code, one above and one below; a block of three lines is five rows.
- (negative) The Settings page edits sixteen keys, not fifteen.

Alternatives considered:

- A label on its own row above the code — rejected by the owner: it reads as an empty band.

## Decision: a highlighted fence's panel names its language, and an unhighlighted fence has no label

Context: the engine picks a fence's renderer by the filetype its info string resolves to, and a renderer is registered for each name fmc highlights (`opentui-0.9.9/src/widget/markdown.rs`, `code_block`). A fence with no language, or one fmc does not highlight, gets no renderer, so no hook can add a label to it. A renderer cannot be registered for every fence: the names are not known until the document is read.

Decision (owner's plan decision D10, the coordinator's choice on 2026-11-29: label the highlighted languages and record the limit): each highlighted fence's panel shows the info string's first word (`sh`, `rust`) in the top-right corner, dimmed, with a column of padding on each side, on a row above the code. A fence without a highlighted language keeps the engine's look with no label. The same panel draws with and without a search mark, so the marks and the count do not change.

Consequences:

- (positive) A highlighted block says what it is, at a glance, in every bundled theme.
- (negative) A plain fence and a fence in a language fmc does not highlight have no label.
- (negative) A highlighted panel is one row taller than before, for its label. The git sign of a changed block covers the label row as well.

Alternatives considered:

- Register a renderer for every language the document names — rejected for this release: it adds a registration step per document, and the unlabelled fences would still need the engine's look.

## Known gap: a Markdown table cuts a word in a narrow column (accepted for 0.20.0)

Context: at 40 columns a Markdown table in the reader and the `?` key page break a word in a cell: `Hous|e`, `Founde|r`, `Backspac|e`, measured live on the phase's release build (`house-points.md`, the Keys card). The table is OpenTUI's `TextTable` (`opentui-0.9.9/src/widget/markdown.rs` `table`; `text_table.rs` `column_widths`). With the default `ColumnFitter::Proportional`, each column shrinks by the square root of its excess, and a column can end narrower than its longest word; `WrapMode::Word` breaks at a space only when the word fits. `MarkdownTableOptions` has no minimum width per column, and fmc sets only the colours (`ui/markdown.rs` `table_options`). `ColumnFitter::Balanced` does not fix it: the house table's longest words fit its 35 cells together (34), but neither fitter searches for that layout.

Decision: accepted for 0.20.0 and tracked as an OpenTUI change: a column minimum width from its longest word, which `MarkdownTableOptions` does not offer (coordinator-delegated, 2026-11-30, plan-00033 C32). fmc's own wrap does not reach the table, so the cut stays until the engine gives columns a minimum. The plan's open question recommended a `Header: value` layout below the width where words stay whole; the coordinator chose the accepted gap instead, since that layout is a new look for narrow tables, which the owner has not chosen. Revisit it when an OpenTUI release gives each column a minimum width (read its changelog at each bump), or when the owner asks for the `Header: value` layout.

Consequences:

- (negative) At 40 columns a long word in a narrow column breaks across two lines (`Hous|e`, `Founde|r`, `Backspac|e`), in the reader and on the `?` Keys card, in both modes. `docs/markdown.md` says so.
- (positive) The table is the engine's own layout at every width, with no second rendering mode to keep in step.

Alternatives considered:

- A `Header: value` layout below the width where words stay whole (`ui/markdown.rs`, `reader/tables.rs`) — not built: a new look for narrow tables is a product choice. It is the first option to build if the owner asks.
- `ColumnFitter::Balanced` — rejected: the house table's longest words fit its 35 cells together (34), but neither fitter searches for a layout where each column keeps its longest word.

Recorded 2026-11-30 (coordinator-delegated).

## Known gap: a 1 MiB Markdown file holds about 500 MB in its rendered view, and the cap does not bound it (accepted for 0.20.0)

Context: plan-00033 D4 asked for Markdown blocks to render lazily where the engine allows. The audit measured a 1 MB Markdown file with 5 236 fences at 287 to 485 MB (release). Phase 2 measured the 1 MiB fixture with about 5 000 fences at about 510 MB RSS, and the phase left it there. The text is not the cost: the `Document` keeps one copy of it (`reader/document.rs`), and the rest is the rendered view of the whole document, which the locked `opentui` does not let fmc draw in a window (C9). `max_text_size` caps the bytes read, not this view, so a larger cap raises the Markdown cost too (16 MiB not measured).

Decision: accepted for 0.20.0, and documented in `docs/markdown.md` ("Size") (coordinator-delegated, 2026-11-30, plan-00033 C33). No Markdown-only cap and no windowed rendering in this release. The options that bound the cost are a Markdown-only cap, a new setting (a product choice for the owner, and the first follow-up if the owner wants a bound), or windowed rendering (an engine change, larger).

Consequences:

- (negative) A 1 MiB Markdown file with about 5 000 code blocks holds about 500 MB. A file with fewer blocks costs less; other shapes were not measured.
- (positive) A Markdown file opens and renders as before; nothing changes in what it shows.

Alternatives considered:

- A Markdown-only cap (for example 1 MiB) — not built: a new setting or a fixed limit for Markdown is a product choice.
- Windowed rendering of the blocks — not built: the engine must draw a window of a document, which the locked `opentui` does not offer here.

Recorded 2026-11-30 (coordinator-delegated).
