#!/usr/bin/env bash
# Builds the Nord Stage 4 LV2 plugin and installs the bundle into ~/.lv2 (or $LV2_DEST).
#
# Usage (from anywhere in the repo):
#   crates/nord-lv2/install-lv2.sh                 build + install; copy the Nord OS file into
#                                                  the bundle, create the other folders empty
#   crates/nord-lv2/install-lv2.sh content_dirs    copy roms/, sounds/ and programs/ as well
#   crates/nord-lv2/install-lv2.sh -?              this help
#
# The data folders live in the repository root and are the master copy:
#   <repo>/roms/   <repo>/sounds/   <repo>/programs/
# All three are created in the bundle. Only the Nord OS update file is copied by itself: banks
# and programs are gigabytes, so they are copied when asked for (content_dirs) and otherwise
# left to be put in the bundle by hand.
#
# Needs Rust (rustup) and the X11 headers for the GUI:  sudo apt install libx11-dev
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COPY_CONTENT=0

usage() {
    sed -n '2,16p' "${BASH_SOURCE[0]}" | sed 's/^# \?//'
}

for arg in "$@"; do
    case "$arg" in
        content_dirs|--content-dirs|--content) COPY_CONTENT=1 ;;
        -\?|-h|--help) usage; exit 0 ;;
        *) echo "Unknown argument: $arg" >&2; echo >&2; usage >&2; exit 2 ;;
    esac
done
DEST="${LV2_DEST:-$HOME/.lv2}/nord-stage4.lv2"
URI="https://github.com/ymatrix1/nord-stage-4-emulator#lv2"

if ! command -v cargo >/dev/null; then
    echo "cargo not found. Install Rust with rustup:" >&2
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
    exit 1
fi

cd "$ROOT"
# Tune for the CPU it is built on (Pi 5 = Cortex-A76) unless RUSTFLAGS is already set.
export RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}"
cargo build --release -p nord-lv2 -p nord-lv2-ui

mkdir -p "$DEST"
cp crates/nord-lv2/bundle/nord-stage4.lv2/*.ttl "$DEST/"
cp target/release/libnord_lv2.so target/release/libnord_lv2_ui.so "$DEST/"
echo "Installed to $DEST"

# Data that travels with the bundle (see crates/nord-lv2/src/bundle.rs). The repository root
# holds the master copy; the bundle gets a copy so it can be deployed as one package. Nothing
# here is ever deleted from the bundle: the files are the user's own.
# copy_data_dir <name> <auto>   auto=1: copy on a first install, auto=0: only with content_dirs
copy_data_dir() {
    local name="$1" auto="$2" src dst files
    dst="$DEST/$name"
    mkdir -p "$dst"

    # README from the repo's bundle template, never overwriting a newer one.
    cp -n "crates/nord-lv2/bundle/nord-stage4.lv2/$name/README.md" "$dst/" 2>/dev/null || true

    # Master copy: <repo>/<name>, whatever case it was created in.
    src=""
    for d in "$ROOT"/*/; do
        local base="${d%/}"
        base="${base##*/}"
        if [ "${base,,}" = "$name" ]; then src="${d%/}"; break; fi
    done
    if [ -z "$src" ]; then
        echo "  $name/	(no $ROOT/$name to copy from)"
        return 0
    fi

    files=$(find "$src" -mindepth 1 ! -name 'README.md' | wc -l)
    if [ "$files" -eq 0 ]; then
        echo "  $name/	($src is empty)"
        return 0
    fi

    local have
    have=$(find "$dst" -mindepth 1 ! -name 'README.md' | wc -l)
    if [ "$COPY_CONTENT" -eq 0 ]; then
        if [ "$auto" -eq 0 ]; then
            echo "  $name/	folder ready, $have file(s) in it; $src not copied (copy with: content_dirs)"
            return 0
        fi
        if [ "$have" -gt 0 ]; then
            echo "  $name/	kept $have file(s) already in the bundle (re-copy with: content_dirs)"
            return 0
        fi
    fi

    echo "  $name/	copying $files file(s) from $src ..."
    if command -v rsync >/dev/null; then
        rsync -a --human-readable "$src"/ "$dst"/
    else
        cp -a "$src"/. "$dst"/
    fi
    echo "  $name/	$(du -sh "$dst" | cut -f1) in $dst"
}

echo "Data folders:"
copy_data_dir roms 1      # the Nord OS file is small enough to travel with every install
copy_data_dir sounds 0    # banks are gigabytes: only with content_dirs
copy_data_dir programs 0

rom=$(find "$DEST/roms" -maxdepth 1 -type f \( -iname '*.exe' -o -iname '*.zip' -o -iname '*.bin' -o -iname '*.dmg' \) | sort | head -n 1)
bank=$(find "$DEST/sounds" -maxdepth 1 -type f \( -iname '*.ns4b' -o -iname '*.ns4pbundle' \) | sort | head -n 1)
echo "In use:"
echo "  Nord OS file  ${rom:-(none: put the updater .exe in $ROOT/roms)}"
echo "  Sound bank    ${bank:-(none: copy a .ns4b/.ns4pbundle into $DEST/sounds, or run with content_dirs)}"

PROG_DIR="${NS4_PROGRAM_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/ns4/programs}"
mkdir -p "$PROG_DIR"
COUNT=$(find "$PROG_DIR" -maxdepth 4 -iname '*.ns4p' | wc -l)
echo "Programs: $COUNT .ns4p file(s) in $PROG_DIR"

if command -v lv2info >/dev/null; then
    lv2info "$URI" | head -n 5
else
    echo "Tip: sudo apt install lilv-utils, then: lv2info '$URI'"
fi
