---
status: open
created: 2026-11-30T08:47:23+07:00
updated: 2026-11-30T08:47:23+07:00
summary: "Live runs of 0.20.0 found names and counts cut inside a word at 40 to 140 columns: a file name in the reader header and the sidebar, a finder row's folder and file name, and the finder count in a narrow header. The rollup carries one open item."
count: 1
---

# Names and counts cut inside a word in narrow layouts

## Names and counts are cut without an ellipsis at 40 to 140 columns

- status: open
  area: the sidebar and the reader header (`ui/tree.rs`, `ui/reader.rs`, the finder rows in `ui/tree.rs`), found live in phase 8 of plan-00033
  summary: The live runs at 40, 60, 80, and 140 columns, in dark and light, found words cut where a name or count does not fit. At 40 columns the reader header reads `‹  json-one- read-only  first 1 MiB`, with the file name cut to `json-one-` and no ellipsis. At 60 columns the sidebar reads `json-one-line-1p3mb` for `json-one-line-1p3mb.json` and `markdown-fences-1mb` for `markdown-fences-1mb.md`. At 80 columns the reader header with the preview badge reads `json-one-line-1p3mb. read-only  preview 256 KiB`, which loses `json`. At 60 and 80 columns the finder header reads `800 matche` while its footer reads `800 matches`. At 60 columns the finder row reads `room-0999.txt  hou` for `house-000/wing-0/room-0999.txt`, and at 80 columns `house-000/wing-0/r`, so the file name is cut to one letter. At 140 columns the finder row reads `house-000/wing-0/room-099` and loses `.txt`, because the sidebar is about 33 columns wide. The folder table elides the middle of a long name with `…` (`spell-0…000.txt` at 60 columns), so the cut is not a design rule here.
  plan: none yet; the owner chooses between an ellipsis at the cut and a wider sidebar at these widths
  trigger: the owner decides how names and counts are cut in the sidebar, the reader header, and the finder rows; or a widening of the sidebar at 60 to 140 columns

## note: seen on 2026-11-30 in a live run of `/tmp/fmc-perf-bin/fmc-final` (the 0.20.0 candidate at `388998d`, release profile, scratch `XDG_CONFIG_HOME`), tree `/tmp/fmc-perf-data`, dark and light. The capture is text only (`rex capture`), so colour is not in this record. The clipped cells are in the captures; the layout around them is correct, and the footer counts are whole
