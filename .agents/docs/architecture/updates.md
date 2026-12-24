# Architecture: Updates

updated: 2026-12-25T00:58:40+07:00

`fmc update`, versions, and canaries. The record format and the list of every record: `../architecture.md`.

## Approved deviation: no `--upgrade` flag

Scouter baseline: v0.3.4, commit `434d000f0f934fb04fced8b1bc1d0e673c6ed4fe`.

Context: Scouter's `--help` lists `scouter --upgrade`, which runs its installer (`scouter:src/index.ts:11`, handled at `:26-28`). plan-00001 lists the installer and `--upgrade` as out of scope; fmc installs with `just install` (audit-00001 F-08, issue-00010).

Decision: fmc has no `--upgrade` flag and its `--help` omits the line. Approved by the owner on 2026-11-26.

Superseded on 2026-11-29: `fmc update` is a subcommand (see "Decision: fmc update is a subcommand, and a folder named update opens as `./update`").

Consequences:

- (positive) No self-updating installer or release channel to maintain during parity.
- (negative) Users update by rebuilding or reinstalling.

Alternatives considered:

- Implement `--upgrade` — rejected by the owner: it needs an installer and a release channel.

## Decision: a canary archive prints its canary version

Context: `canary.yml` names a canary `X.Y.Z-canary.N` (`canary.yml:48-52`), but `build.yml` built the crate at `Cargo.toml`'s version (`build.yml:176-178`), so `fmc-0.14.0-canary.6` printed `fmc 0.13.0`. The version job and the build job run on separate checkouts, so an edit made in the version job never reaches the build.

Decision (owner, 2026-11-29; plan-00029 D6): the build job writes the version it is given into `Cargo.toml` and into the `fmc` entry of `Cargo.lock` before it builds, and fails when `--version` does not print `fmc <version>`. A release build runs the same step; its tag already matches the manifest, so the step changes nothing there. `--locked` holds because both files change together.

Consequences:

- (positive) A canary's `--version`, its archive name, and the version `fmc update` compares (`architecture.md`, "fmc update is a subcommand") read the same string.
- (negative) A build from a checkout prints the manifest's version, not a canary's, so a developer build never reports a canary version.

Alternatives considered:

- Edit the version in `canary.yml`'s version job — rejected: the build job never sees that checkout.
- Read the version from an environment variable with `option_env!` — rejected: the crate's own version (the welcome card's `CARGO_PKG_VERSION`) would disagree with `--version` unless both changed, and `Cargo.lock` would still name the old version.

Recorded 2026-11-29.

## Decision: the update check uses ureq, with rustls and the platform's trust store

Context: `fmc update` reads GitHub's release list and downloads an archive, so fmc needs HTTPS. Measured on the locked tree (plan-00029, 2026-11-29, scratch crates): ureq 3.5.2 with rustls and ring adds 2.25 MiB on arm64 macOS and 32 crates; reqwest's blocking client adds 3.60 to 5.06 MiB and 92 crates; hyper adds 2.67 MiB but needs tokio and hand-written redirects, timeouts, and proxy support. ureq's default features fail `cargo deny` on `webpki-roots` (CDLA-Permissive-2.0, not on the allow list).

Decision (owner, 2026-11-29; plan-00029 D4): ureq 3.5.2 with `rustls-no-provider` and `platform-verifier`, and `rustls` 0.23.46 with the ring provider passed in (`src/services/update/http.rs`). The operating system's trust store is used, so a company root certificate works. ureq reads `HTTPS_PROXY` and `NO_PROXY` by its defaults. A call has 10 s to connect and 120 s in all.

Consequences:

- (positive) The client adds about 2.25 MiB, and it follows redirects and reads the proxy without fmc's own code.
- (negative) The binary gains a TLS stack it did not have, and the provider is wired by hand: without the explicit provider, ureq panics at the first HTTPS call (`rust.md`, "Contracts and traps").

Alternatives considered:

- reqwest's blocking client — rejected: 3.6 to 5 MiB more, and its aws-lc-rs default needs cmake.
- hyper — rejected: it needs tokio, and fmc would write the redirects, timeouts, and proxy itself.
- ureq's default features — rejected: `webpki-roots` fails `cargo deny`.

Recorded 2026-11-29.

## Decision: an install is named by its real path, and the first rule that matches decides

Context: fmc can be installed by the install script, Homebrew, Nix, a `.deb`, `.rpm`, or AUR package, or `cargo install`. Each has its own way to update, and a write to a package's or a store's file is not fmc's to make. opencode detects by the binary's real path, then by the package managers (`anomalyco/opencode@1564bd5`, `packages/cli/src/services/updater.ts:254-285`).

Decision (owner, 2026-11-29; plan-00029 D2): `detect` takes the canonical path of the running executable, and checks in this order: `/nix/store/` is Nix; `/Cellar/fmc/` is Homebrew; `/usr/bin/fmc` or `/usr/local/bin/fmc` that `dpkg -S`, `rpm -qf`, or `pacman -Qo` reports as owned is that package manager; under `CARGO_HOME/bin` or inside a git checkout's `target` is a source build; anything else is standalone. Only those two system paths are asked of the package managers, so a copy elsewhere never runs them.

Consequences:

- (positive) A package or a store path is never written, and a standalone copy is the only install fmc may replace.
- (negative) A `/usr/bin/fmc` that no manager owns is standalone, so the update writes to a system folder and fails without write permission, which it reports.

Alternatives considered:

- Ask the package managers first, for every path — rejected: three subprocesses for every copy, and a copy in a home folder could match a stale package entry.
- The name in `argv[0]` — rejected: a symlink, a shell alias, or a `PATH` lookup names a different file than the one that runs.

Recorded 2026-11-29.

## Decision: release versions are read by std, and a canary sorts between the stable releases around it

Context: a release is `X.Y.Z`, and a canary is `X.Y.Z-canary.N` (`canary.yml`). A canary of `X.Y.Z` is built before the stable `X.Y.Z` exists, so it is newer than `X.Y.(Z-1)` and older than `X.Y.Z`. The `semver` crate would need its own approval for one ordering rule.

Decision (owner, 2026-11-29; plan-00029 D5): `services/update/version.rs` parses the two shapes with std, and refuses any other pre-release (`0.17.0-rc.1` is not a canary). A stable release sorts after the canaries of its version. No `semver` or `sha2` crate: the checksum is `sha256sum` or `shasum -a 256`, as the install script runs it.

Consequences:

- (positive) No dependency for the ordering, and the ordering is one test (`version_tests.rs`).
- (negative) A new shape of release tag needs this parser changed; a tag that does not parse is skipped from the list.

Alternatives considered:

- The `semver` crate — rejected: a dependency that the one ordering rule does not justify.

Recorded 2026-11-29.

## Decision: fmc update is a subcommand, and a folder named update opens as `./update`

Context: the record "Approved deviation: no `--upgrade` flag" (2026-11-26) kept fmc's command line to paths, help, and version, and told users to install a new version the same way they installed fmc. Users asked for an update command, and fmc now reads the newest releases from GitHub (`services/update/`).

Decision (owner, 2026-11-29; plan-00029 D1): `fmc update` takes an action, `check`, `stable`, or `canary`, and `fmc update` alone runs `check`. `--force` is accepted only with `stable` or `canary`. `update` is a subcommand only as the first argument, so `fmc ./update` opens a folder named `update`, and the help says so.

Consequences:

- (positive) The update commands are named and listed in `--help`, and a check changes nothing.
- (negative) Running `fmc update` no longer opens a folder named `update`; the way to open it is `fmc ./update`.

Alternatives considered:

- A `--upgrade` flag, as the 2026-11-26 record considered — rejected by the owner: it hides the check and the channels behind one flag.

Recorded 2026-11-29.

## Decision: an update writes one file, the running executable, and only for a standalone install

Context: until this change fmc wrote only the user's files through the file manager, its settings, and its state (`rules.md`, "Writes"). `fmc update stable` and `fmc update canary` need a new build in place of the one that runs. A package, a Nix store path, a Homebrew keg, and a source build each have their own tool for that, and fmc never writes into them.

Decision (owner, 2026-11-29; plan-00029 D3 and D7): for a standalone install only (`detect`, `architecture.md`, "Decision: an install is named by its real path"), fmc downloads the release archive and its `.sha256`, checks the hash, unpacks to a temp folder under the system temp directory, runs the new build's `--version`, and requires it to name the version asked for. Then it writes the new build to a new file beside the running executable, with the new build's mode, and renames it over the executable. Any failure before the rename leaves the executable as it was. A canary archive built before its version was stamped (`architecture.md`, "Decision: a canary archive prints its canary version") prints the last stable version, so the version check refuses it and nothing changes.

Consequences:

- (positive) The install is never half-written, a bad download changes nothing, and a reader of the path sees the old build or the new one.
- (negative) A folder that is not writable is not replaced; fmc prints the reason and the install-script command, and it never uses `sudo`. A canary can be installed only after a canary built with the stamp is published.

Alternatives considered:

- Running the install script from `fmc` — rejected: it pipes a remote script into a shell, and the script has its own paths and checks.
- A self-update crate — rejected: it would need its own approval (`rules.md`, "Dependencies"), and the rename and the version check are a few lines.

Recorded 2026-11-29.

## Decision: `fmc update stable` on Homebrew runs `brew upgrade`, with brew's output shown

Context: a Homebrew install's files are Homebrew's: the keg, its receipt, and the links. The tap publishes stable releases only, and `brew upgrade riipandi/tap/fmc` is the one way that updates them (`docs/install.md`, "Homebrew").

Decision (owner, 2026-11-29; plan-00029 D3): `fmc update stable` runs `brew upgrade riipandi/tap/fmc` with the terminal attached, so brew's output is shown. `fmc update canary` on Homebrew prints the install-script command with `--canary --install-dir ~/.local/bin`, because the tap has no canary formula. A Homebrew keg is never replaced by fmc.

Consequences:

- (positive) Homebrew keeps its receipt and its links, and the output is brew's own.
- (negative) brew's version can lag GitHub's newest stable release; `fmc update check` reads GitHub, so the two can differ until the tap is updated.

Alternatives considered:

- Replacing the keg's binary, as a standalone install is replaced — rejected: Homebrew would not know the version it links.

Recorded 2026-11-29.
