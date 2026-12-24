# Architecture: Reader

updated: 2026-12-25T00:58:40+07:00

The text, binary, and hex views. The record format and the list of every record: `../architecture.md`.

## Approved deviation: dragging selects text, `y` copies it

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: in Scouter a left drag across text selects it, copies it on release (OSC 52 plus the local clipboard), and clears the selection; `y` copies the active selection, else the current path (`scouter:src/app/app.ts:801-830`, `docs/decision/0033-...`).

Decision: a drag selects and the selection stays on screen; nothing is copied on release. `y` copies the selection, shows Scouter's `Copied N characters.` / `Copied N lines.` notice, and clears the selection; with no selection `y` copies the path as Scouter does. `Esc` clears the selection. Approved by the owner on 2026-11-26.

Consequences:

- (positive) Selecting text no longer overwrites the clipboard by accident; copying works like a yank in Neovim.
- (negative) Copying a drag needs one more key than in Scouter.

Alternatives considered:

- Keep copy on release — rejected by the owner.
- Add a keyboard visual mode (`v`, `V`) now — not asked for; it would be a separate post-parity item.

## Approved deviation: a binary file's footer shows no stale position

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's binary view does not update the footer position and `setDocument` does not clear it, so a binary opened after another document keeps that document's position (`scouter:src/app/app.ts:411-419`, `showBinary`). Live at 80x24: Scouter `4.0 KB · binary · All` for `assets/seal.bin` opened after `assets/marauder-map.png`; fmc `4.0 KB · binary` (audit-00001 F-07, issue-00002).

Decision: fmc shows no position for a binary file. Approved by the owner on 2026-11-26.

Consequences:

- (positive) The footer describes only what is on screen.
- (negative) A binary footer differs from Scouter's after another document was open.

Alternatives considered:

- Copy the stale position — rejected by the owner.

## Approved deviation: the line-number gutter stays put when the reader pans

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's code view wraps the text in a `LineNumberRenderable` (`scouter:src/reader/code-view.ts:121`) inside the reader's `ScrollBoxRenderable` with `scrollX: true` (`src/app/reader-pane.ts:31-48`), so a horizontal pan (`h`/`l`, a sideways wheel) moves the line numbers out of view with the text. fmc matched that.

Decision: the gutter is sticky: a horizontal pan moves only the text, and the line numbers stay in their column, as in common editors. Vertical scrolling is unchanged. Applies to every view with a line-number gutter (the code view, Markdown source, the finder preview if it shows numbers). Approved by the owner on 2026-11-27.

Consequences:

- (positive) The line number of every visible row stays readable while panning long lines.
- (negative) The pan range no longer includes the gutter; a capture after `l` differs from Scouter's.

## Approved deviation: a file the reader refuses opens in a hex view, or as text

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

## A huge file is read in blocks on workers, never mapped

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
