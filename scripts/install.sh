#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# fmc -- install script (macOS and Linux, x86_64 and aarch64)
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
#   curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash -s -- --canary
#   curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash -s -- --version 0.11.0
#
# Options:
#   --version <version>  Pin a version, with or without the leading v (default: the latest stable release)
#   --canary             Install the newest canary pre-release (vX.Y.Z-canary.N)
#   --install-dir <dir>  Binary install directory (default: ~/.local/bin)
#   --dry-run            Print what would happen, and download nothing
#   --help               Show this help
#
# Env: FMC_VERSION, FMC_CANARY, FMC_INSTALL_DIR, and NO_COLOR. FMC_API_BASE and FMC_RELEASE_BASE point the script
# at another GitHub API or download base (a mirror, or a local folder in tests); the defaults are GitHub's.
# Never runs as root: it installs into a folder you own.
set -euo pipefail

REPO="riipandi/fmc"
API_BASE="${FMC_API_BASE:-https://api.github.com/repos/${REPO}}"
RELEASE_BASE="${FMC_RELEASE_BASE:-https://github.com/${REPO}/releases/download}"

VERSION="${FMC_VERSION:-}"
CANARY="${FMC_CANARY:-}"
INSTALL_DIR="${FMC_INSTALL_DIR:-${HOME}/.local/bin}"
DRY_RUN=""

show_help() {
    cat <<'EOF'
fmc -- install script (macOS and Linux)

Usage:
  curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash
  curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash -s -- --canary

Options:
  --version <version>  Pin a version, with or without the leading v (default: the latest stable release)
  --canary             Install the newest canary pre-release (vX.Y.Z-canary.N)
  --install-dir <dir>  Binary install directory (default: ~/.local/bin)
  --dry-run            Print what would happen, and download nothing
  --help               Show this help

Env: FMC_VERSION, FMC_CANARY, FMC_INSTALL_DIR. NO_COLOR turns the colours off.
EOF
}

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    BOLD=$'\033[1m' DIM=$'\033[2m' GREEN=$'\033[32m' YELLOW=$'\033[33m' RED=$'\033[31m' CYAN=$'\033[36m' RESET=$'\033[0m'
else
    BOLD="" DIM="" GREEN="" YELLOW="" RED="" CYAN="" RESET=""
fi

info() { printf '%s==>%s %s%s%s\n' "$GREEN" "$RESET" "$BOLD" "$*" "$RESET"; }
step() { printf '%s==>%s %s\n' "$CYAN" "$RESET" "$*" >&2; }
warn() { printf '%s==>%s %s%s%s\n' "$YELLOW" "$RESET" "$BOLD" "$*" "$RESET" >&2; }
die() {
    printf '%s==>%s %s%s%s\n' "$RED" "$RESET" "$BOLD" "$*" "$RESET" >&2
    exit 1
}

parse_args() {
    while [[ $# -gt 0 ]]; do
        case "$1" in
        --version)
            [[ $# -ge 2 ]] || die "--version needs a value"
            VERSION="$2"
            shift 2
            ;;
        --version=*)
            VERSION="${1#*=}"
            shift
            ;;
        --install-dir)
            [[ $# -ge 2 ]] || die "--install-dir needs a folder"
            INSTALL_DIR="$2"
            shift 2
            ;;
        --install-dir=*)
            INSTALL_DIR="${1#*=}"
            shift
            ;;
        --canary)
            CANARY=1
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        --help | -h)
            show_help
            exit 0
            ;;
        *)
            die "Unknown option: $1 (see --help)"
            ;;
        esac
    done
}

# The release triple, as the release workflow names its archives.
detect_triple() {
    local os arch
    case "$(uname -s)" in
    Darwin) os="apple-darwin" ;;
    Linux) os="unknown-linux-gnu" ;;
    MINGW* | MSYS* | CYGWIN*)
        die "Windows is not supported by this script. fmc runs on macOS and Linux only."
        ;;
    *) die "Unsupported OS: $(uname -s). fmc runs on macOS and Linux only." ;;
    esac
    case "$(uname -m)" in
    x86_64 | amd64) arch="x86_64" ;;
    aarch64 | arm64) arch="aarch64" ;;
    *) die "Unsupported CPU: $(uname -m). fmc runs on x86_64 and aarch64 only." ;;
    esac
    echo "${arch}-${os}"
}

tool_check() {
    command -v curl >/dev/null 2>&1 || command -v wget >/dev/null 2>&1 || die "Required: curl or wget (not found)"
    command -v tar >/dev/null 2>&1 || die "Required: tar (not found)"
    if command -v shasum >/dev/null 2>&1; then
        SHA256="shasum -a 256"
    elif command -v sha256sum >/dev/null 2>&1; then
        SHA256="sha256sum"
    else
        die "Required: shasum or sha256sum (not found)"
    fi
}

fetch() {
    # curl reads file:// too, which is how the tests serve archives from a folder.
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    else
        wget -qO "$2" "$1"
    fi
}

# The newest release of the channel from the GitHub API: the highest stable vX.Y.Z, or with --canary the highest
# vX.Y.Z-canary.N pre-release. A draft is never a choice.
resolve_latest() {
    local canary="$1" json
    step "Resolving the latest ${canary:+canary }release..."
    json="$(mktemp)"
    fetch "${API_BASE}/releases" "$json" || die "Could not read the release list from ${API_BASE}"
    python3 -c '
import json, re, sys
canary = sys.argv[1] == "1"
stable = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
pre = re.compile(r"^v(\d+)\.(\d+)\.(\d+)-canary\.(\d+)$")
best = None
for release in json.load(open(sys.argv[2])):
    tag = release.get("tag_name", "")
    if release.get("draft"):
        continue
    if canary:
        match = pre.match(tag)
        if not match or not release.get("prerelease"):
            continue
    else:
        match = stable.match(tag)
        if not match or release.get("prerelease"):
            continue
    key = tuple(int(part) for part in match.groups())
    if best is None or key > best[0]:
        best = (key, tag)
if best is None:
    sys.exit(1)
print(best[1])
' "$([[ -n "$canary" ]] && echo 1 || echo 0)" "$json" || {
        rm -f "$json"
        if [[ -n "$canary" ]]; then
            die "No fmc canary pre-release found (vX.Y.Z-canary.N)."
        fi
        die "No stable fmc release found. Use --canary for a pre-release."
    }
    rm -f "$json"
}

main() {
    parse_args "$@"
    tool_check
    local triple tag version archive base tmp
    triple="$(detect_triple)"

    if [[ -n "$VERSION" ]]; then
        tag="v${VERSION#v}"
    else
        tag="$(resolve_latest "$CANARY")"
    fi
    version="${tag#v}"
    archive="fmc-${version}-${triple}.tar.gz"
    base="${RELEASE_BASE}/${tag}"

    if [[ -n "$DRY_RUN" ]]; then
        info "fmc ${tag} for ${triple} (dry run)"
        printf '  %sTag:%s       %s\n' "$BOLD" "$RESET" "$tag"
        printf '  %sArchive:%s   %s/%s\n' "$BOLD" "$RESET" "$base" "$archive"
        printf '  %sChecksum:%s  %s/%s.sha256\n' "$BOLD" "$RESET" "$base" "$archive"
        printf '  %sInstall:%s   %s/fmc\n' "$BOLD" "$RESET" "$INSTALL_DIR"
        exit 0
    fi

    tmp="$(mktemp -d)"
    trap "rm -rf '${tmp}'" EXIT
    info "fmc ${tag} for ${triple}"

    step "Downloading ${archive}..."
    fetch "${base}/${archive}" "${tmp}/${archive}" || die "Download failed: ${base}/${archive}"
    fetch "${base}/${archive}.sha256" "${tmp}/${archive}.sha256" || die "Checksum download failed: ${base}/${archive}.sha256"

    step "Verifying the SHA-256 checksum..."
    local expected actual
    expected="$(awk '{print $1}' "${tmp}/${archive}.sha256")"
    actual="$(cd "$tmp" && $SHA256 "$archive" | awk '{print $1}')"
    [[ -n "$expected" && "$expected" == "$actual" ]] || die "Checksum mismatch for ${archive}: expected ${expected:-none}, got ${actual}"

    step "Extracting..."
    tar -xzf "${tmp}/${archive}" -C "$tmp"
    local binary="${tmp}/fmc-${version}-${triple}/fmc"
    [[ -f "$binary" ]] || die "The archive has no fmc binary (expected fmc-${version}-${triple}/fmc)"
    chmod +x "$binary"
    "$binary" --version >/dev/null 2>&1 || die "The downloaded fmc does not run: '${binary} --version' failed."

    mkdir -p "$INSTALL_DIR"
    cp "$binary" "${INSTALL_DIR}/fmc"
    chmod +x "${INSTALL_DIR}/fmc"

    printf '    %sBinary:%s  %s/fmc\n' "$DIM" "$RESET" "$INSTALL_DIR"
    printf '    %sVersion:%s %s\n' "$DIM" "$RESET" "$("${INSTALL_DIR}/fmc" --version)"
    if ! printf '%s' ":${PATH}:" | grep -qF ":${INSTALL_DIR}:"; then
        warn "${INSTALL_DIR} is not in your PATH. Add this to your shell config:"
        printf '  %sexport PATH="%s:${PATH}"%s\n' "$CYAN" "$INSTALL_DIR" "$RESET"
    fi
    step "Run 'fmc --help' to get started."
}

main "$@"
