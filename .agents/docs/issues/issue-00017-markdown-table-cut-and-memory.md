---
status: open
created: 2026-11-30T15:30:11+07:00
updated: 2026-11-30T15:30:11+07:00
summary: "Two Markdown costs accepted for 0.20.0: a narrow table cuts a word in its cells, and a 1 MiB Markdown file holds about 510 MB in its rendered view. Both are open; the owner's layout choice or a Markdown-only cap would close them."
count: 2
---

# Markdown table word cut and rendered-Markdown memory

## A Markdown table cuts a word in a narrow column

- status: open
  area: the rendered Markdown view and the `?` Keys card (`ui/markdown.rs` `table_options`; the engine's column fitter, `opentui-0.9.9/src/widget/text_table.rs` `column_widths`)
  summary: A table's narrow column cuts a word in the middle at 40 columns, in both the reader and the Keys card, in dark and light: `Hous|e`, `Founde|r`, `Backspac|e` (measured live in plan-00033 phase 5). The engine gives no per-column minimum width, and fmc passes only colours to `MarkdownTableOptions`, so no option in fmc fixes it. Accepted for 0.20.0 by the owner's delegation (2026-11-30; plan-00033, C32).
  plan: none yet; the recommended fix is a `Header: value` layout for a table whose longest word would not fit, which keeps every word whole (a new look for narrow tables, so the owner chooses it); the other route is an OpenTUI change that gives each column a minimum width
  trigger: the owner chooses the narrow layout, or an OpenTUI release gives table columns a minimum width

## A 1 MiB Markdown file holds about 510 MB in its rendered view

- status: open
  area: the rendered Markdown view (`ui/markdown.rs`, `ui/markdown_blocks.rs`, `ui/markdown_images.rs`) and the `max_text_size` cap (`settings.rs`, `docs/markdown.md` "Size")
  summary: A 1 MiB Markdown file with about 5 000 code fences holds about 510 MB in its rendered view (plan-00033 phase 2, C10). The cap, 1 to 16 MiB, does not bound it, because the engine draws the whole document and the window cannot be rendered lazily without an engine change. The 1.0 MB Markdown file's first screen measured 1025.7 ms and 508 MB resident before the release and 603 ms and 507.5 MB after it (plan-00033 phase 8). Accepted for 0.20.0 by the owner's delegation (2026-11-30; plan-00033, C33) and documented in `docs/markdown.md` and `architecture.md`.
  plan: none yet; the recommended fix is windowed rendering (an engine-side change, the larger option), with a Markdown-only cap as the first step if the owner wants a bound sooner
  trigger: a report of a Markdown file that exhausts memory on a user's machine, or the owner's choice of a Markdown-only cap (a new setting, so a product decision)

## note: recorded on 2026-11-30 when plan-00033 closed with the 0.20.0 release; the two items are the costs the owner accepted for that release, so this file is the place they are tracked after the plan's archive
