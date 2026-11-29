#!/usr/bin/env bash
# Tests scripts/install.sh on this runner: the stable and canary channels, a pinned version, a real install into a
# temporary folder, a checksum mismatch, and a channel with no release. The archive is built from a binary the caller
# names, with the release's name, and served from a folder (file://), so no release has to exist yet.
# Usage: scripts/test-install.sh <fmc binary> <release triple>
set -euo pipefail

BINARY="${1:?usage: scripts/test-install.sh <fmc binary> <release triple>}"
TRIPLE="${2:?usage: scripts/test-install.sh <fmc binary> <release triple>}"
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
INSTALL="$ROOT/scripts/install.sh"
VERSION=9.9.9

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

# A release folder with one archive for this triple, as the release workflow lays it out.
mkdir -p "$WORK/rel/v$VERSION" "$WORK/pkg/fmc-$VERSION-$TRIPLE" "$WORK/api"
cp "$BINARY" "$WORK/pkg/fmc-$VERSION-$TRIPLE/fmc"
tar -C "$WORK/pkg" -czf "$WORK/rel/v$VERSION/fmc-$VERSION-$TRIPLE.tar.gz" "fmc-$VERSION-$TRIPLE"
(cd "$WORK/rel/v$VERSION" && shasum -a 256 "fmc-$VERSION-$TRIPLE.tar.gz" > "fmc-$VERSION-$TRIPLE.tar.gz.sha256")

# A fixture release list: a newer canary than the one that comes first, a draft, and two stable releases.
cat > "$WORK/api/releases" <<'EOF'
[
 {"tag_name": "v0.12.0-canary.7", "draft": false, "prerelease": true},
 {"tag_name": "v0.12.0-canary.9", "draft": false, "prerelease": true},
 {"tag_name": "v0.13.0", "draft": true, "prerelease": false},
 {"tag_name": "v0.11.0", "draft": false, "prerelease": false},
 {"tag_name": "v0.10.0", "draft": false, "prerelease": false}
]
EOF

export FMC_API_BASE="file://$WORK/api" FMC_RELEASE_BASE="file://$WORK/rel"

expect_tag() {
    local label="$1" want="$2"
    shift 2
    local got
    got=$("$INSTALL" --dry-run "$@" | sed -n 's/^==> fmc \(v[^ ]*\) for .*/\1/p')
    [[ "$got" == "$want" ]] || { echo "FAIL $label: wanted $want, got ${got:-nothing}" >&2; exit 1; }
    echo "ok $label -> $got"
}

expect_tag "canary channel picks the newest canary" "v0.12.0-canary.9" --canary
expect_tag "version pin takes a bare version" "v$VERSION" --version "$VERSION"
expect_tag "version pin takes the leading v" "v$VERSION" --version "v$VERSION"

# The stable channel reads the fixture here, so the draft and the canaries are not chosen.
stable=$("$INSTALL" --dry-run | sed -n 's/^==> fmc \(v[^ ]*\) for .*/\1/p')
[[ "$stable" == "v0.11.0" ]] || { echo "FAIL stable channel: wanted v0.11.0, got $stable" >&2; exit 1; }
echo "ok stable channel -> $stable"

"$INSTALL" --version "$VERSION" --install-dir "$WORK/bin" >/dev/null
[[ "$("$WORK/bin/fmc" --version)" == "$("$BINARY" --version)" ]] || { echo "FAIL installed binary differs" >&2; exit 1; }
echo "ok installed fmc --version into a temporary folder"

echo "0000000000000000000000000000000000000000000000000000000000000000  fmc-$VERSION-$TRIPLE.tar.gz" \
    > "$WORK/rel/v$VERSION/fmc-$VERSION-$TRIPLE.tar.gz.sha256"
if "$INSTALL" --version "$VERSION" --install-dir "$WORK/refused" >/dev/null 2>&1; then
    echo "FAIL a checksum mismatch installed" >&2
    exit 1
fi
[[ ! -e "$WORK/refused/fmc" ]] || { echo "FAIL a refused install left a binary" >&2; exit 1; }
echo "ok a checksum mismatch installs nothing"

rm -rf "$WORK/api2" && mkdir -p "$WORK/api2" && echo '[{"tag_name": "v0.11.0", "draft": false, "prerelease": false}]' > "$WORK/api2/releases"
if FMC_API_BASE="file://$WORK/api2" "$INSTALL" --canary --dry-run >/dev/null 2>&1; then
    echo "FAIL the canary channel resolved with no canary" >&2
    exit 1
fi
echo "ok the canary channel refuses when no canary exists"
