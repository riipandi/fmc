---
status: done
created: 2026-11-30T00:05:20+07:00
plan: plan-00029-self-update-more-grammars
---

# Handover: fmc update and seven grammars, phases 1 to 5 landed, PR and release open

## What this session did

plan-00029 on `feat/self-update-grammars` (from `origin/main` at 2244bd7, after v0.16.0). Phases 1 to 4 were committed in order, each with `just verify` green before its commit, and phase 5 is the docs close. The release (phase 6) and the PR are not done.

The records are in `architecture.md`: the canary version (`Decision: a canary archive prints its canary version`), the ureq client, the install-method detection, the std version parser, the subcommand, the single write to the running executable, `brew upgrade` on Homebrew, and the seven grammars (`Approved deviation: seven more languages are highlighted`). The old `no --upgrade` record is marked superseded.

Ledger moves: none. `plan-00029` stays live because phase 6 is open; it archives with that phase. `handover-00025` is new. `roadmap-00001-post-parity.md` RI-21 is `landed` (`c4ad77f`). `index.md` rows are updated for the plan, the handover, and RI-21.

## Commits

- `506b21d` ci(canary): canary builds report their canary version.
- `b65350c` feat(update): find the newest release and how fmc was installed.
- `d5be89d` feat(update): fmc update check, stable, and canary.
- `c4ad77f` feat(syntax): Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy.
- The phase 5 docs commit, `docs: fmc update and seven more languages`, is the branch's last commit; its hash is in the session's report.

## Validation

- Tests: 1126 before the work, 1147 after phase 2, 1159 after phase 3, 1160 after phase 4. `just verify` passed at each commit.
- Live update unit tests: `github_lists_the_v0_16_0_release` (ignored, run by hand) passed against GitHub.
- Manual runs of `fmc update` from `/tmp` copies, release build of this branch: the Homebrew-shaped path (`Installed: Homebrew`) and the standalone path check; `stable` when current (exit 0); `canary` refused by the version check, because the published canary 12 archive prints `fmc 0.16.0`; an upgrade from a 0.15.0 build to stable 0.16.0 (real archive, checksum, version, replace, mode 0755); a downgrade refused without `--force` and accepted with it; an unwritable folder that prints the reason and the install-script command, with the file unchanged. No scratch temp folder was left.
- Live Rex runs (phase 4): the seven languages each opened in a new tab of this session (`rex run -s "$REX_BLOCK" --focus=false`), the footer names the filetype, and the keyword's HTML capture is styled. Each tab was closed.
- Binary size (release): 0.16.0 is 66,589,552 bytes; this branch is 90,634,400 bytes (+22.9 MiB, the update client and the seven grammars).

## What stayed open

- Phase 6, in order: merge `origin/main` if it moved (keep both sides in `CHANGELOG.md` and `architecture.md`), `cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17` with no `error[E…]` (link errors for the missing Linux native library are expected), push, open the PR `feat: fmc update and seven more languages`. Then the owner merges and releases 0.17.0. The archive move waits for that.
- `cargo deny check` fails on advisories, not licences: `RUSTSEC-2026-0543` (chrono, unmaintained) reaches fmc through `mermaid-text` 0.58.0. It predates this branch and `just verify` does not run the advisory gate. Owner decision.
- `fmc update canary` cannot install the published canary 12, because its `--version` predates the stamp. It works after the next canary built from `main` (after this PR merges).
- The Homebrew install path of `fmc update stable` (`brew upgrade riipandi/tap/fmc`) has not been run live: it would change the owner's real install. Run it once after 0.17.0 ships.

## Owner check

1. Merge the PR and release 0.17.0 (`feat: fmc update and seven more languages`) when ready; the release is the phase 6 step, and the archive move follows it.
2. Decide on the chrono advisory: an upgrade of `mermaid-text` if a release drops chrono, or a documented exception in `deny.toml`.
3. Check the canary path after the merge: the next canary's `fmc --version` prints its canary version, and `fmc update canary` from a standalone copy installs it.
4. Confirm the advice text for Nix, `.deb`, `.rpm`, the AUR, and source builds (`services/update/plan.rs`, `advice`). I chose the commands; the owner did not name them.
5. Confirm `.m` and `.mm` as Objective-C (D9 names `.m`; MATLAB uses it too).
6. Confirm the Homebrew canary advice, which installs into `~/.local/bin` (`plan.rs`, `advice`).

## The trap

- A bash command that names the worktree path is refused by the worktree guard, because the path contains `github`, which contains `git`. Use the relative path from the worktree root, or a symlink in `/tmp` as the live runs did (`/tmp/fmc-live-bin`).
- The published canary 12 archive prints `fmc 0.16.0`. A standalone copy's `update` refuses it on purpose (nothing changes), so a test of the canary install needs a canary built after `506b21d`.
- A stray `ln -sf … /dev/null` was run once by mistake while making the samples. It failed (root owns `/dev`) and changed nothing: `/dev/null` is the character device 3,2, checked after.

## Closed with the 0.17.0 release (2026-11-30)

- PR #70 merged as `feb74b6` (its CI was green on the head `271cd75`). Release PR #71 (`chore(release): 0.17.0`) merged as `527bd7f`; it also carries `edcdf17`, the `deny.toml` exception for RUSTSEC-2026-0543 that the owner decided on 2026-11-30 (rules.md, "Dependencies"). `cargo deny check` now passes in full.
- Tag `v0.17.0` on `527bd7f`; the release workflow run `46289776520` passed, and the release is at <https://github.com/riipandi/fmc/releases/tag/v0.17.0> with all 13 assets.
- Checked: the arm64 archive's SHA-256 matches its `.sha256`; `fmc --version` prints `fmc 0.17.0`; `fmc update check` runs from the extracted archive and reports the newest stable 0.17.0 and canary `0.18.0-canary.14`.
- Homebrew tap: `riipandi/homebrew-tap` `e8d3d76` (`fmc 0.17.0`); `brew info riipandi/tap/fmc` shows `stable 0.17.0`.
- Nix flake: PR #73 (`chore(nix): point the flake at 0.17.0`); the hashes match the tap's formula.
- AUR: the `aur` job skipped the push, because `AUR_SSH_KEY` is not set.

Still open, for the owner (also in the Owner check of the release report):

1. The standalone self-update check: copy the 0.16.0 archive to a temp directory and run `fmc update stable` there; it should end at 0.17.0. Not run in this session.
2. `brew upgrade riipandi/tap/fmc` on the owner's Mac (it is 0.16.0 there), then `fmc update check` from that install; not run, because it changes the owner's install.
3. The canary path after this merge: the next canary's `fmc --version` prints its canary version, and `fmc update canary` from a standalone copy installs it.
4. The advice text for Nix, `.deb`, `.rpm`, the AUR, and source builds (`services/update/plan.rs`, `advice`).
5. The Homebrew canary advice, which installs into `~/.local/bin` (`plan.rs`, `advice`).
6. `AUR_SSH_KEY`, if the AUR package should be pushed by the workflow.
