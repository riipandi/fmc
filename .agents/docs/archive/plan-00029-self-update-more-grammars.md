---
status: done
created: 2026-11-29T17:35:28+07:00
updated: 2026-11-30T01:10:00+07:00
phases:
    - id: 1
      title: Canary builds report their canary version
      status: done
      note: 506b21d
    - id: 2
      title: Release lookup and install-method detection
      status: done
      note: b65350c
    - id: 3
      title: fmc update check, stable, and canary
      status: done
      note: d5be89d
    - id: 4
      title: Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy
      status: done
      note: c4ad77f
    - id: 5
      title: Docs sync, agent docs sync, ledger close, handover
      status: done
      note: committed with this docs commit; the ledger archive waits for phase 6
    - id: 6
      title: Final validation and the 0.17.0 release
      status: done
      note: tag `v0.17.0` on `527bd7f` (release PR #71); the standalone update and the Homebrew check are owner checks, see handover-00025—
---

## Update fmc from the command line, and highlight seven more languages — release 0.17.0

### Objective

fmc has no way to update itself, and a user must know which channel installed it. The owner asked (2026-11-29) for `fmc update check`, `fmc update stable`, and `fmc update canary`, which first detect the install method, in the manner of opencode's upgrade command; and for roadmap RI-21, which the owner settled as all seven parked grammars. After this plan `fmc update` reports or installs the newest stable or canary build in the way the install method allows, and the reader highlights Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy.

### Current state (verified 2026-11-29)

- **CLI** — `src/args.rs:11-13` positional paths only; `:48-58` matches `--help` and `--version` before clap; `src/main.rs:45-47` dispatches `Help`, `Version`, `Open`. The 2026-11-26 record "no `--upgrade` flag" (`architecture.md:719-734`); `docs/cli.md:30`.
- **Channels** — install script to `~/.local/bin/fmc` (`scripts/install.sh:28`, `--install-dir`, checksum `:126-131`, copy `:231`); Homebrew `…/Cellar/fmc/<v>/bin/fmc` (verified with `realpath`); Nix `/nix/store/<hash>-fmc-<v>/bin/fmc` (read-only); `.deb`/`.rpm`/AUR `/usr/bin/fmc`; source build `~/.cargo/bin/fmc` or a checkout's `target/`. crates.io `fmc` is another project, so `cargo install fmc` is never suggested. Canaries ship archives only (`docs/install.md:68`); no Homebrew canary.
- **Canary version** — `canary.yml:48-52` computes `X.Y.Z-canary.N` but the build (`build.yml:176-178`) uses `Cargo.toml`'s version: `fmc-0.14.0-canary.6` prints `fmc 0.13.0`. Editing only `Cargo.toml` breaks `--locked`.
- **opencode** — `anomalyco/opencode@1564bd5` `packages/cli/src/services/updater.ts:254-285` detects by the binary's real path (`~/.opencode/bin`, `/Cellar/<name>/`, WinGet) then package managers; upgrades by re-running its install script (`:535-556`), `brew upgrade` (`:557`), or the package manager (`:496-516`); refuses managers it cannot drive (`:168-177`).
- **HTTP** — no client, no tokio in `Cargo.lock`; `serde_json` present. Measured in scratch crates: ureq 3.5.2 minimal with rustls/ring +2.25 MiB (arm64 macOS), 32 crates, 9 s clean build, passes `deny.toml`, reads `HTTPS_PROXY`/`NO_PROXY`, global timeout, follows redirects; ureq's default features fail `deny.toml` (`webpki-roots` CDLA-Permissive-2.0); reqwest blocking +5.06 MiB (aws-lc-rs, cmake) or +3.60 MiB (ring), 92 crates; hyper +2.67 MiB with tokio and hand-written redirects, timeouts, and no proxy. All four cross-build with `cargo zigbuild` to glibc 2.17.
- **GitHub** — `releases/latest` excludes prereleases; canaries need `GET /releases?per_page=…`; unauthenticated limit 60 requests per hour per IP.
- **Grammars (RI-21)** — measured on the locked tree-sitter 0.27.2, all MIT or Apache-2.0 OR MIT, all pass `deny.toml`: `tree-sitter-scala` 0.26.14 (+4.52 MiB), `tree-sitter-haskell` 0.24.1 (+3.78), `tree-sitter-ocaml` 0.26.0 `LANGUAGE_OCAML` (+4.69), `tree-sitter-objc` 3.0.2 (+5.18), `tree-sitter-r` 1.3.0 (+0.53), `tree-sitter-powershell` 0.26.6 (+1.06), `dekobon-tree-sitter-groovy` 0.6.0 (+1.45; 0.7.0 is +2.95). Integrated estimate +20.6 MiB on a 63 MiB binary. Scala, PowerShell, and Objective-C want nvim-treesitter's queries (`research/common-grammars.md` §3). The registration pattern is plan-00024's (`archive/plan-00024-common-grammars.md`).

### Decisions

- **D1 (owner, 2026-11-29): `fmc update` is a subcommand** with `check`, `stable`, and `canary`. A folder named `update` opens as `fmc ./update` (the help says so). `fmc update` alone runs `check`. Supersedes the "no `--upgrade`" record.
- **D2: detection** from `canonicalize(current_exe())`, first match wins: `/nix/store/` → Nix; `/Cellar/fmc/` → Homebrew; `/usr/bin/fmc` or `/usr/local/bin/fmc` owned by `dpkg -S`, `rpm -qf`, or `pacman -Qo` → that package manager; under `$CARGO_HOME/bin` or inside a git checkout's `target/` → source build; anything else → standalone (the install script or a hand-extracted archive).
- **D3: actions.** `check` prints the running version, the method, the newest stable and canary, and the command that would update. `stable`/`canary`:
  - standalone: download the archive and its `.sha256` for this target from the release, verify, extract to a temp folder, run its `--version`, then replace the running binary through a temp file beside it and a rename; an unwritable folder prints the reason and the install-script command (no `sudo`).
  - Homebrew: `stable` runs `brew upgrade riipandi/tap/fmc` with its output shown; `canary` explains there is no Homebrew canary and prints the install-script command with `--canary --install-dir`.
  - Nix, `.deb`, `.rpm`, AUR, source: print the command for that method; never write.
  Already newest: say so and exit 0. Downgrading from a canary to an older stable needs `--force`.
- **D4 (owner, 2026-11-29): HTTP client `ureq` 3.5.2** with `default-features = false, features = ["rustls-no-provider", "platform-verifier"]` and `rustls` 0.23.46 with `default-features = false, features = ["ring", "std", "tls12", "logging"]` as direct dependencies; the OS trust store (`platform-verifier`) so corporate roots work. Rejected: reqwest (2× size, cmake via aws-lc-rs), hyper (needs tokio and hand-written redirects, timeouts, and proxy).
- **D5: no `semver` or `sha2` crate.** A std parser for `X.Y.Z` and `X.Y.Z-canary.N` (canary of `X.Y.Z` is newer than `X.Y.(Z-1)` and older than `X.Y.Z`); the checksum shells out to `sha256sum` or `shasum -a 256`, as the install script does.
- **D6: canary builds carry their version.** `canary.yml` writes `X.Y.Z-canary.N` into `Cargo.toml` and the `fmc` entry of `Cargo.lock` before the build, so `fmc --version` prints it and `--locked` holds.
- **D7: the write rule gains one write:** replacing fmc's own executable during `fmc update stable|canary` for a standalone install, after a verified checksum, through a temp file and a rename (`AGENTS.md` "Writes are bounded", `rules.md` "Writes").
- **D8: timeouts and limits:** 10 s connect and 120 s total per download; a 403 rate-limit response names the 60-per-hour limit and honours `GITHUB_TOKEN` when set (sent only to `api.github.com`).
- **D9 (owner, 2026-11-29): RI-21 takes all seven grammars**, Groovy at 0.6.0 (half the size of 0.7.0, same licence). Queries for Scala, PowerShell, and Objective-C come from nvim-treesitter (Apache-2.0), translated as plan-00024 did; the release notes state the binary growth.
- **D10:** new items end their doc comment with `Since v0.17.0.`

### Execution rules

- Branch `feat/self-update-grammars` from `main` after plan-00028 is released. One commit per phase; `just verify` before each.
- Network tests are not in the unit suite: the HTTP layer sits behind a trait with a fixture implementation; one ignored test hits GitHub for a manual run.

### Phases

#### Phase 1 — Canary builds report their canary version

`canary.yml` (and `build.yml` input if needed) set the version in `Cargo.toml` and `Cargo.lock` (D6).

Validation: a `workflow_dispatch` canary run; the downloaded archive's `fmc --version` prints `X.Y.Z-canary.N`.

Commit: `ci(canary): canary builds report their canary version`

#### Phase 2 — Release lookup and install-method detection

`src/services/update/`: the version parser and ordering (D5), the GitHub release client on ureq (D4, D8), the asset name for this target (matching `release.yml`), and `detect` (D2) as a pure function over a path plus a probe trait for `dpkg`/`rpm`/`pacman`.

Validation: unit tests: version ordering including canaries; every D2 path shape (Cellar, Nix store, `/usr/bin` with each probe, cargo home, checkout, `~/.local/bin`); fixture JSON for latest and the prerelease list; the ignored live test lists v0.16.0.

Commit: `feat(update): find the newest release and how fmc was installed`

#### Phase 3 — fmc update check, stable, and canary

`src/args.rs` subcommand (D1), `src/main.rs` dispatch, the actions (D3), the binary replace (D7) with checksum and the `--version` smoke run, `--force`.

Validation: unit tests for argument parsing (`fmc update`, `fmc ./update`) and action choice per method; a manual run on this Mac: `fmc update check` for the Homebrew install; a standalone copy in `/tmp` updated from 0.16.0 to the newest canary and back with `--force`; an unwritable folder prints the command.

Commit: `feat(update): fmc update check, stable, and canary`

#### Phase 4 — Seven more grammars

Add the D9 crates, queries, filetype and extension mappings (`.scala`, `.sc`, `.hs`, `.ml`, `.mli`, `.m`, `.mm` for Objective-C where not taken, `.R`/`.r`, `.ps1`, `.psm1`, `.groovy`, `.gradle`, `Jenkinsfile`), following plan-00024's registration.

Validation: a highlight test per language on a short Harry Potter-themed sample; `cargo deny check`; the release binary growth recorded (expected about +21 MiB).

Commit: `feat(syntax): Scala, Haskell, OCaml, Objective-C, R, PowerShell, and Groovy`

#### Phase 5 — Docs sync, agent docs sync, ledger close, handover

`docs/cli.md` and `docs/install.md` (updating per method), `docs/usage.md` (languages), `README.md` (an update line in Install), `CHANGELOG.md`; `architecture.md` records D1–D7, D9; `AGENTS.md` and `rules.md` writes and dependencies; roadmap RI-21 → landed; `index.md`; archive; handover.

Commit: `docs: fmc update and seven more languages`

#### Phase 6 — Final validation and the 0.17.0 release

`just verify`; release 0.17.0; after it is published, `fmc update check` from the Homebrew install shows 0.17.0, and a standalone 0.16.0 copy updates itself to 0.17.0.

Result (2026-11-30): `just verify` and `cargo deny check` green on `release/v0.17.0` (1160 tests); the advisory `RUSTSEC-2026-0543` is accepted in `deny.toml` by the owner's decision; release run `46289776520` passed; the arm64 archive checksum and `fmc --version` (0.17.0) were checked from a fresh download, and `fmc update check` ran. Not run here: the standalone 0.16.0 self-update and the Homebrew install's check, both listed in handover-00025.

### Test matrix

| Area | Unit | Live |
| --- | --- | --- |
| Canary version | n/a | dispatch run, `--version` |
| Detection | every path shape, probes | Homebrew on this Mac |
| Update | parse, ordering, fixtures, actions | standalone update and `--force` back |
| Grammars | one highlight test each | open a sample of each |
| Linux | suite in a container | owner's `.deb`/standalone (owner check) |
| E2E | n/a: no E2E harness | — |

### Out of scope

A Homebrew canary formula; Windows; automatic update checks at start; `sudo` elevation; signing or notarising binaries.
