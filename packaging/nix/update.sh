#!/bin/sh
# Writes a release's version and the four archives' SHA-256 sums into flake.nix.
# Usage: packaging/nix/update.sh <version>   (run after the release is published; the archives must exist)
set -eu

VERSION=${1:?usage: packaging/nix/update.sh <version>}
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
BASE="https://github.com/riipandi/fmc/releases/download/v$VERSION"

sums=$(mktemp)
trap 'rm -f "$sums"' EXIT
for triple in aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu; do
    curl -fsSL "$BASE/fmc-$VERSION-$triple.tar.gz.sha256" | awk -v t="$triple" '{print t, $1}' >> "$sums"
done

python3 - "$ROOT/flake.nix" "$VERSION" "$sums" <<'PY'
import re
import sys

path, version, sums_path = sys.argv[1], sys.argv[2], sys.argv[3]
sums = dict(line.split() for line in open(sums_path))
text = open(path).read()
text = re.sub(r'version = "[^"]*";', f'version = "{version}";', text, count=1)
for system, triple in [
    ("aarch64-darwin", "aarch64-apple-darwin"),
    ("x86_64-darwin", "x86_64-apple-darwin"),
    ("x86_64-linux", "x86_64-unknown-linux-gnu"),
    ("aarch64-linux", "aarch64-unknown-linux-gnu"),
]:
    pattern = re.compile(r'(' + system + r' = \{\s*triple = "' + triple + r'";\s*sha256 = ")[0-9a-f]+(";)')
    text, count = pattern.subn(lambda m: m.group(1) + sums[triple] + m.group(2), text, count=1)
    if count != 1:
        sys.exit(f"flake.nix has no entry for {system}")
open(path, "w").write(text)
PY
echo "Updated $ROOT/flake.nix to $VERSION"
