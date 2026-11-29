# Release and distribution

The fmc release, as `docs/development.md` ("Releasing") and `.github/workflows/release.yml` define it. Re-read both before a release: they win over this file.

## Version

fmc is before 1.0 (`version` in `Cargo.toml`). The bump comes from `CHANGELOG.md` `## [Unreleased]`:

| `[Unreleased]` holds | Bump | Example |
| --- | --- | --- |
| Any `### Added`, `### Changed`, `### Removed`, or `### Deprecated` entry | minor | 0.5.0 → 0.6.0 |
| Only `### Fixed` or `### Security` | patch | 0.6.0 → 0.6.1 |
| A breaking change after 1.0 | major | 1.4.2 → 2.0.0 |

The owner's `patch`, `minor`, or `major` wins. The version is `X.Y.Z`; the tag is `vX.Y.Z`.

## No release when

- No commit since the last tag touches a shipped path (`src/`, `Cargo.toml`, `Cargo.lock`, `build.rs`, `vendor/`, `rust-toolchain.toml`, `.cargo/`, `scripts/opentui-native.sh`).
- The tag `vX.Y.Z` already exists (`git ls-remote --tags origin vX.Y.Z`): the work is already released; report it.
- The owner said `no-release`.

Say which reason applied.

## Steps

1. **Branch.** From the updated default branch: `git switch -c release/vX.Y.Z`.
2. **Version.** Set `version = "X.Y.Z"` under `[package]` in `Cargo.toml` (an edit that asks for permission by design), then `cargo build` so `Cargo.lock` takes it.
3. **Changelog.** Under `## [Unreleased]`, insert `## [X.Y.Z] - YYYY-MM-DD` (today, from `date +%F`) with a one-sentence lead that names the release's main changes, and move the entries under it; leave `## [Unreleased]` empty above. At the bottom: `[Unreleased]: …/compare/vX.Y.Z...HEAD` and a new `[X.Y.Z]: …/compare/v<previous>...vX.Y.Z` line. The workflow publishes this section as the release notes, so it must read on its own.
4. **Gate and commit.** `just verify`, then commit `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` as `chore(release): X.Y.Z` with the trailer.
5. **PR and merge.** Push, open `chore(release): X.Y.Z` with a one-line body naming the PRs it releases, wait for CI, merge with `--merge --delete-branch` (SKILL.md steps 5 to 8).
6. **Tag.** `git switch <default> && git pull --ff-only`, confirm `grep -m1 '^version' Cargo.toml` shows `X.Y.Z`, then `git tag vX.Y.Z && git push origin vX.Y.Z`.
7. **Workflow.** `gh run list --workflow release --limit 1`, then `gh run watch <id> --exit-status` in the background. It checks the tag against `Cargo.toml` and the changelog section, builds, packages, and publishes the GitHub Release. A failure: read `gh run view <id> --log-failed`; never delete or move a pushed tag without asking the owner.
8. **Assets.** `gh release view vX.Y.Z --json assets` lists, for each of `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`, the archive `fmc-X.Y.Z-<target>.tar.gz` and its `.sha256`; the `.deb` and `.rpm` of both Linux targets; and `fmc.rb`, the Homebrew formula.

## Distribution

The channels are the ones `docs/install.md` lists; check it for a channel added since this file was written. The release workflow publishes the archives, packages, and formula. The rest are steps after it.

### Release archives

Published by the workflow. Verify one in a fresh `mktemp -d`, on a runner or Mac of that target:

```sh
gh release download vX.Y.Z -R riipandi/fmc -D "$dir" -p 'fmc-X.Y.Z-aarch64-apple-darwin.tar.gz*'
cd "$dir" && shasum -a 256 -c fmc-X.Y.Z-aarch64-apple-darwin.tar.gz.sha256
tar xzf fmc-X.Y.Z-aarch64-apple-darwin.tar.gz && ./fmc-X.Y.Z-aarch64-apple-darwin/fmc --version
```

Each archive holds `fmc`, `README.md`, `CHANGELOG.md`, `THIRD_PARTY_LICENSES.html`, and both licences.

### Homebrew tap

`riipandi/homebrew-tap`, file `Formula/fmc.rb`. The release attaches the filled formula as `fmc.rb`, and does not push it (no `HOMEBREW_TAP_TOKEN` secret), so the skill does:

1. `gh release download vX.Y.Z -R riipandi/fmc -p fmc.rb -D "$(mktemp -d)"`, then `gh repo clone riipandi/homebrew-tap "$(mktemp -d)/tap"`.
2. Copy the downloaded `fmc.rb` over `Formula/fmc.rb` in the tap. The formula carries the version and the four URLs with their sums; do not edit it by hand.
3. Commit `fmc X.Y.Z` (the tap's history uses that subject) with the trailer, and `git push origin HEAD` to the tap's default branch (the tap takes direct pushes).
4. `brew update` and `brew info riipandi/tap/fmc` shows `stable X.Y.Z`; on Linux, `brew install riipandi/tap/fmc` installs the same formula.

Upgrading the owner's own install (`brew upgrade riipandi/tap/fmc`) is the owner's step: list it under Owner check.

### Packages (.deb and .rpm)

Published by the workflow for the two Linux targets. The build job installs each package in a container (`ubuntu:24.04` for the .deb, `fedora:latest` for the .rpm) and runs `fmc --version` there. Nothing else to do.

### AUR

`fmc-bin` is pushed by the workflow's `aur` job when the `AUR_SSH_KEY` secret is set, after `makepkg --printsrcinfo` and `namcap` pass in an Arch container. Without the secret, the job says so and pushes nothing: the owner then publishes by hand or sets the secret. Report which happened.

### Nix flake

`flake.nix` names the release's version and the four archive hashes. After the release is published, run `packaging/nix/update.sh X.Y.Z` on a checkout of `main`, review `flake.nix`, and commit it with the release's follow-up change. The CI `nix` job builds the package once the archive for the flake's version exists.

### Install script

`scripts/install.sh` needs no step: its stable channel reads the newest release, and `--canary` the newest canary. Check `curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash -s -- --version X.Y.Z --dry-run` shows the expected archive.

### Canaries

The `canary` workflow publishes `vX.Y.Z-canary.N` on each push to `main` that changes shipped code. The skill does nothing for a canary, and a release never reads one.

## Report

The version, the release URL, the assets verified, each channel's state (archive checksum and `--version`; tap commit and `brew info`), and what is left for the owner.
