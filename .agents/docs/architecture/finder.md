# Architecture: Finder

updated: 2026-12-25T00:58:40+07:00

Finding names and text. The record format and the list of every record: `../architecture.md`.

## The finder matches like Scouter: substring AND words, no fuzzy ranking

Superseded in part by "Approved deviation: the finder can match fuzzily, from `find_mode` and `Ctrl+F`" (plan-00006 O3, 2026-11-27). Scouter's substring match stays the default.

Context: Scouter's finder is a substring AND match with a fixed order (`scouter:src/find/search.ts:56-87`). `fff-search` is typo-tolerant fuzzy ranking with frecency, 96 crates, three C builds, and an effective MSRV of 1.91 (`research/dependency-survey.md`).

Decision: implement Scouter's matcher and order with std.

Consequences:

- (positive) Same results in the same order; no dependency.
- (negative) No fuzzy matching until the post-parity milestone.

Alternatives considered:

- `fff-search` as a dependency — rejected: different result set and order, heavy tree.
- `neo_frizbee` or `nucleo-matcher` — deferred to the roadmap as a fuzzy toggle.

## Approved deviation: the finder can match fuzzily, from `find_mode` and `Ctrl+F`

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

## Decision: the finder searches the whole tree, up to 2 000 000 entries or 30 s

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

## Decision: the finder's walk streams its count, and its list waits for the end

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
