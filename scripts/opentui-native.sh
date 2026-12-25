#!/bin/sh
# Builds the OpenTUI native library for one target without video (no FFmpeg, so no LGPL code in fmc's binary)
# into ~/.cache/fmc/opentui-native/<version>/<target>, and links it at .cache/opentui-native/<version>/<target>.
# The link `host` points at the host's target, where .cargo/config.toml points OPENTUI_LIB_DIR; a cross build
# sets OPENTUI_LIB_DIR to its own target's link. A build is cached per version and target; a second run only links.
# Usage: scripts/opentui-native.sh [target] [version]   (default: the host's target, version 0.9.19)
set -eu

ZIG_VERSION=0.17.1
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) HOST=aarch64-apple-darwin ;;
    Darwin-x86_64) HOST=x86_64-apple-darwin ;;
    Linux-x86_64) HOST=x86_64-unknown-linux-gnu ;;
    Linux-aarch64) HOST=aarch64-unknown-linux-gnu ;;
    *) echo "error: no fmc target for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

TARGET=${1:-$HOST}
VERSION=${2:-0.9.19}

# The zig target is the glibc or macOS floor: Linux binaries keep the native clipboard on old distributions
# (glibc 2.17), and the Intel and Apple silicon libraries share the macOS 13 floor.
case "$TARGET" in
    aarch64-apple-darwin) ZIG_TARGET=aarch64-macos.13.0; OUT_NAME=aarch64-macos ;;
    x86_64-apple-darwin) ZIG_TARGET=x86_64-macos.13.0; OUT_NAME=x86_64-macos ;;
    x86_64-unknown-linux-gnu) ZIG_TARGET=x86_64-linux-gnu.2.17; OUT_NAME=x86_64-linux ;;
    aarch64-unknown-linux-gnu) ZIG_TARGET=aarch64-linux-gnu.2.17; OUT_NAME=aarch64-linux ;;
    *)
        echo "error: unsupported target $TARGET (expected aarch64-apple-darwin, x86_64-apple-darwin, x86_64-unknown-linux-gnu, or aarch64-unknown-linux-gnu)" >&2
        exit 2
        ;;
esac

CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/fmc/opentui-native/$VERSION/$TARGET"
LINKS="$ROOT/.cache/opentui-native/$VERSION"

link() {
    # The earlier layout linked the version folder itself; it has to become a folder of targets.
    if [ -L "$LINKS" ]; then rm -f "$LINKS"; fi
    mkdir -p "$LINKS"
    ln -sfn "$CACHE" "$LINKS/$TARGET"
    if [ "$TARGET" = "$HOST" ]; then ln -sfn "$CACHE" "$LINKS/host"; fi
}

if [ -f "$CACHE/libopentui.a" ] && [ -f "$CACHE/opentui.h" ]; then
    link
    exit 0
fi

command -v zig >/dev/null || { echo "error: zig $ZIG_VERSION is required (brew install zig)" >&2; exit 1; }
found=$(zig version)
[ "$found" = "$ZIG_VERSION" ] || { echo "error: zig $ZIG_VERSION is required, found $found" >&2; exit 1; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

echo "Fetching OpenTUI v$VERSION source"
curl -fsSL "https://codeload.github.com/anomalyco/opentui/tar.gz/refs/tags/v$VERSION" \
    | tar -xz -C "$WORK" --strip-components=1 "opentui-$VERSION/packages/native"

NATIVE="$WORK/packages/native"
sh "$NATIVE/scripts/prepare-zig-deps.sh"

echo "Building libopentui for $TARGET (video off); this takes a few minutes"
(cd "$NATIVE" && zig build -Doptimize=ReleaseFast -Dvideo=false -Dlibrary-target="$ZIG_TARGET")

OUT="$NATIVE/lib/$OUT_NAME"
[ -f "$OUT/libopentui.a" ] || { echo "error: $OUT/libopentui.a was not built" >&2; exit 1; }

# The license exception in deny.toml holds only while the archive has no FFmpeg code.
if nm "$OUT/libopentui.a" 2>/dev/null | grep -qE ' [TtDd] _?(avcodec|avformat|swscale|swresample)_'; then
    echo "error: libopentui.a contains FFmpeg symbols" >&2
    exit 1
fi

mkdir -p "$CACHE.tmp"
# Only the static archive and the header: without a dylib the build cannot fall back to dynamic linking.
cp "$OUT/libopentui.a" "$OUT/opentui.h" "$CACHE.tmp/"
rm -rf "$CACHE"
mv "$CACHE.tmp" "$CACHE"
link
echo "Installed $CACHE"
