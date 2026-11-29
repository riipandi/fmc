---
status: open
created: 2026-11-29T16:25:49+07:00
updated: 2026-11-29T16:25:49+07:00
summary: "On Linux, `cargo zigbuild` under kache logs `failed to compute cache key for fmc`, so the `fmc` crate is not cached in the canary build or the CI glibc-floor step; its dependencies still cache. The rollup carries one open item."
count: 1
---

# Kache cannot key the fmc crate under zigbuild on Linux

## The fmc crate is not cached when zigbuild links on Linux

- status: open
  area: CI (`.github/workflows/build.yml`, `.github/workflows/ci.yml`)
  summary: Kache's wrapper cannot compute the cache key for the `fmc` crate when `cargo zigbuild` links on Linux. The warning reads `failed to compute cache key for fmc: determining native Linux CRT/libc identity: the linker driver resolved no startup object, so its links cannot be identified`. The `fmc` crate therefore runs uncached, while its dependencies are cached. The Linux zigbuild calls are `.github/workflows/build.yml:176` (`cargo zigbuild --release --locked --target "$TARGET.2.17"`, in the `build` job for `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`; kache-action at `build.yml:131`, gated by `compiler-cache`, which `.github/workflows/canary.yml:76` sets) and `.github/workflows/ci.yml:140` (`cargo zigbuild --target "$TARGET.2.17"`, in the `rust` job's `Check the glibc floor` step; kache-action at `ci.yml:92`, always on). The CI call is the one that runs on every CI run.
  plan: none yet
  trigger: a kache release that resolves zig's linker driver to a startup object (bump the `kache-action` `version:` pin, `v2.4.0` at `build.yml:134` and `ci.yml:94`, and confirm the warning is gone in a canary run); or the owner decides to build the Linux targets with native `cargo build` on the arm and x64 runners, which drops the zig-linked glibc 2.17 floor that `ci.yml:134` documents, so that decision needs the floor's replacement named first.
  note: seen on 2026-11-29 in canary run 46244298098 (`workflow_dispatch` on `ci/canary-cache`, the `build (x86_64-unknown-linux-gnu)` and `build (aarch64-unknown-linux-gnu)` jobs, `kache::wrapper` WARN at 08:50:36 and 08:52:39 UTC) and in CI run 46245434385 (push to `main` for PR #46, the `rust (x86_64-unknown-linux-gnu)` and `rust (aarch64-unknown-linux-gnu)` jobs, step `Check the glibc floor`, 09:05:32 and 09:05:36 UTC). The claim that `fmc` is uncached follows from the warning text; the log has no separate hit or miss line for `fmc`, and kache's source was not read.
