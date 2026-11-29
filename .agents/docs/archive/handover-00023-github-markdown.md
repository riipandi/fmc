---
status: done
created: 2026-11-29T20:25:01+07:00
plan: plan-00027-github-markdown
---

# Handover: GitHub-flavoured Markdown rendering, released as 0.15.0

## State

- plan-00027 on `feat/github-markdown`, from `main` at `ee175a7` (0.14.0 released). Commits, in order: `ad65fba` (phase 1, code panels, chips, content-sized tables, links without underline, the `code-bg` role), `ab1597a` (phase 2, GitHub alerts, badge chips, simple HTML), `8067067` (phase 3, image tables as pictures with a line map, the language on code panels), and `8bd6279` (phase 4, the docs).
- Merged as PR #59 (`42970ea`), released as 0.15.0 (tag `v0.15.0`, release PR #60). The plan and this handover are in `archive/` with status `done`.
- The live terminal checks are still open: they are owner checks below. Nothing else is waiting on the agent.

## Decisions followed

- The owner's decisions D1 to D12 of the plan, and the coordinator's: D6 option (a) (the alert label is coloured, the bar keeps the quote colour); D8 option (a) (`<br>` is a space); the table header has no fill; D7 chips through the inline hook (the engine's per-span background is available); D10 labels the highlighted fences only; D9 option 1 (the image table grows, with a line map from the view's lines to the file's, read by the git signs and the search).
- The alert marker outside a quote is fixed: the quote pass escapes the marker (`\[!NOTE]`), which the engine reads as nothing and the hook sees in the paragraph's source.
- The architecture records for D2, D3, D5 to D10 are in `architecture.md`, and the coordinator's amendments are dated in the plan.

## Deviations and why

- `<sub>`, `<sup>`, and `<small>` are not dimmed (a source rewrite cannot style text). Accepted by the coordinator.
- The table header has no fill: the header style is the scope the source view's table cells share. Accepted by the coordinator.
- Alert colours are palette roles (accent, added, keyword, modified, error), not GitHub's. Accepted by the coordinator.
- D10: a fence with no language, or in a language fmc does not highlight, has no label. The engine finds a renderer only for an exact registered filetype, and a renderer cannot be registered for every fence.
- Bundled themes derive `code_bg` (their `bg` mixed halfway toward `sel`); the catalog files are unchanged. Five bundled themes are below 7:1 for text on `code_bg` and are listed in `SHORT`.
- A changed image table marks every card made from it, since a card cannot name its own line.
- A cell's `<a href>` in a card caption is text, not a link.
- Two existing tests changed, each for a stated reason: the front-matter sign test now covers the label row (the bar covers the whole panel), and the default-look renderer test became a test of the panel's label.

## Open questions

- None blocking. The release and the merge are the owner's call.

## Owner checks

1. Look at the README and `docs/markdown.md` in your terminal, dark and light: the code labels, the alert labels, the badge chips, and the four screenshot cards. The picture rows are blank in a text capture, so only a real terminal shows them.
2. Check the alert icons (`ℹ ✦ ‼ ⚠ ✖`) in your terminal's font: a glyph that is wider than one cell would shift a label.
3. Confirm the table header without a fill is acceptable, and the `<sub>` text without dimming.
4. Upgrade the installed copy with `brew upgrade riipandi/tap/fmc`, once the terminal checks above pass.

The `flake.lock` refresh (`nix flake update`, in `docs/development.md` step 7) was not run: nix is not installed on the release machine. The flake's `nix` CI job builds the package against the lock as committed.
