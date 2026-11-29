---
status: done
created: 2026-11-28T23:30:00+07:00
plan: plan-00025-more-platforms
---

# Handover: fmc runs on macOS Intel and Linux

## State

- plan-00025 on `feat/more-platforms`, from `main` at `092b59a` (v0.11.0). Draft PR #37 to `main`, not merged, not tagged, not published.
- Commits, in order:
  - `2abfc41` `build(native): build the OpenTUI library for each target` (phase 1): `scripts/opentui-native.sh [target] [version]`, links `.cache/opentui-native/<version>/<target>` and a `host` link.
  - `19cf0ef` `ci: build and test on macOS Intel and Linux` (phase 2): the Rust job is a four-target matrix; the licence graph covers four targets; the glibc 2.17 floor check on Linux.
  - `515c82d` `feat(open): open files and folders on Linux` (phase 3): `services/launch/macos.rs` and `linux.rs`; `xdg-open`, `gtk-launch`, `gio mime` with the XDG fallback.
  - `6c7b6da` `feat: the Trash per platform, and :settings` (phase 4).
  - `b7b17e7` `ci(release): an archive for every target` (phase 5), then `f15bed7` `fix(build): keep the just scanner's assertions in optimised builds` and `bf66076` `ci(release): generate the notices once, on a runner that installs cargo-about`.
  - `2fca01c` `feat(dist): Homebrew on Linux, .deb, .rpm, Nix, AUR, canary builds, and the install script` (phase 6).
  - Phase 7 (this commit): docs, the roadmap split, the architecture record, this handover, and the plan archived to `archive/`.
- Final CI state (correction, 2026-11-29): the last full green CI run is `46233299943` on `bf66076` (all four Rust jobs, and `nix`, `aur`, `homebrew`, and `markdown`). Every later head's `x86_64-apple-darwin` Rust job was cancelled by concurrency (`ci-refs/pull/37/merge`), by a newer push: runs on `6c7b6da`, `2fca01c`, `2593434`, `9f76fe1`, `245f53d`, `a27278f`, and `7407908`. On the commits from phase 6 on (`2fca01c`, `af0a1fb`, `2593434`, and the owner's later pushes), that job has no green run. A rerun of the `x86_64-apple-darwin` Rust job on the branch's head would close the gap: an owner check.
- Later commits on the branch are not ours: `9f76fe1` and `347fcfa` (`.claude/settings.json`), `245f53d` (`CLAUDE.md` moved into `.claude`), and `a27278f` and `7407908` (docs and the query comments). They were pushed by the owner's account and another agent. We did not revert or edit them.
- Validation: `just verify` green on the Mac at each commit (996 tests at phase 6). The Linux suite passes in a `rust:1.100.0-bookworm` container on arm64 (fmt, clippy, 404 + 582 + 9 tests) as a non-root user. CI on PR #37 at `6c7b6da`: all seven checks green. Release dry runs: `46163990643` (failed on the x86_64 Linux build, the `just` scanner's `NDEBUG` guard), `46232563823` (failed on `cargo-about` on the Intel Mac runner), `46233296648` (green on `bf66076`: `version`, `native`, four `build` jobs, `publish` skipped). Its artifacts are four `fmc-0.11.0-<target>` archives, `opentui-native`, `notices`, and `release-notes`.

## Decisions followed

D1 to D14 as the plan records them. The `architecture.md` platform record is replaced by "Platforms: macOS and Linux, on four targets".

## Deviations and why

- The commit trailer is `Co-Authored-By: Claude Haiku 5.5`, the model that ran the work (the harness attribution); the plan names Opus 5.5.
- D3's per-target `[target.<triple>.env]` does not exist in cargo. `.cargo/config.toml` keeps `[env]` on the host link `host`, and a cross build sets `OPENTUI_LIB_DIR` itself.
- The arm64 library is built with an explicit `aarch64-macos.13.0` flag, not the host default.
- Phase 2: the CLI tests use util-linux `script -qc` on Linux; two launch tests that run `osascript` are macOS-only until phase 3. The phase 2 commit failed clippy on Linux (an unused `std::fs` import); phase 3 fixed it at HEAD.
- Phase 4: the `docs/keymaps.md` row labels still say Finder, because a test matches them to the key table.
- Phase 5: a `fix` commit (`f15bed7`) was needed: zig's optimised C builds define `NDEBUG`, and upstream's `just` scanner stops on that; the grammars now build with `-UNDEBUG`. The notices moved to the `version` job, since the installer had no `cargo-about` for x86_64 macOS. A manual run never publishes; there is no `dry_run` input.
- Phase 6: new workflow files `build.yml` (reusable, called by both) and `canary.yml`. `scripts/install.sh` has two test hooks, `FMC_API_BASE` and `FMC_RELEASE_BASE`, which the CI test uses on fixtures. The Homebrew formula is attached to the release; the tap is not pushed (no token). The canary archives carry Cargo's version string, so a canary binary reports `fmc 0.11.0`. `flake.lock` is not committed: no `nix` ran here (the plan limits packaging tools to CI). The Nix `nix build` check runs once the archive for the flake's version exists. The `.deb` maintainer has no email, since the repository does not give one.

## Owner check

1. Run the Linux desktop checks the plan asks for: `o`, `O`, `e`, `E`, the Trash (a file and a link), the clipboard, and images, on a desktop with `xdg-open` and `gio`.
2. Create the AUR account and the `fmc-bin` package base, then add the `AUR_SSH_KEY` secret. Until then the `aur` job checks the PKGBUILD and pushes nothing.
3. Give the `.deb` maintainer an email address in `Cargo.toml` (`[package.metadata.deb]`).
4. Commit the `flake.lock` that the first CI `nix` run produces (its artifact or the lock from the run).
5. Pick the trailer for future commits: Haiku 5.5 (the model that ran the work) or Opus 5.5 (the plan).
6. After the first real release: run `packaging/nix/update.sh X.Y.Z` and push the Homebrew formula to `riipandi/homebrew-tap`.
7. Merge PR #37 when you approve it. The canary workflow is untested on `main` until then.

## Open questions

- Should a canary archive's binary report its canary version? Today it reports Cargo's version.
- The `:settings` key on Linux and the keymap labels: keep `Finder` in the key table, or name the file manager there?
