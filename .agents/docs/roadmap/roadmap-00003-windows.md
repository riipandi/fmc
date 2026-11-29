---
status: living
created: 2026-11-30T03:03:28+07:00
updated: 2026-11-30T03:03:28+07:00
references: archive/roadmap-00001-post-parity.md, research/opentui-binding-risk.md
---

# Roadmap — Windows

Split out of `roadmap-00001-post-parity.md` when that roadmap closed (owner, 2026-11-30). The entry keeps its ID.

## Status

| ID | Entry | Status | Where | Updated |
| --- | --- | --- | --- | --- |
| RI-22 | Windows | parked | unlock: an owner request, and a Windows native library that links | 2026-11-30 |

## Platforms

### RI-22 — Windows

- status: parked (owner-deferred 2026-11-28, split from RI-6; unlock: an owner request) · updated 2026-11-30

fmc ships on macOS (Apple silicon and Intel) and Linux (x86_64 and aarch64). Upstream only compile-checks the Windows native library (`research/opentui-binding-risk.md` §5), and the launch (`src/services/launch/`), the Trash, the clipboard, the file events, the folder table's owner and permission columns (`libc`), and `fmc update`'s install detection need Windows code of their own. "Show in the file manager" would name Explorer.

**Unlock:** an owner request, and a Windows native library that links. **First move:** build `x86_64-windows-gnu` with zig and link fmc against it.
