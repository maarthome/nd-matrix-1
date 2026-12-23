#!/usr/bin/env bash
# build-nd-matrix-1.sh — build the ND Matrix 1 LV2 plugin (LV2 only).
#
# Builds crates/nord-lv2 (libnord_lv2.so) and crates/nord-lv2-ui (libnord_lv2_ui.so) and stages
# a ready-to-copy bundle under dist/. Nothing else in the workspace is built: no CLAP, no VST3,
# no standalone, no eval harness.
#
# Always builds for the Raspberry Pi 5 (Cortex-A76). The Pi 4 build (Cortex-A72, for PiPedal)
# is made only when asked for with --pi4.
#
# This script builds. It never deploys: use deploy-nd-matrix-1.sh for that.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JOBS="${JOBS:-4}"
BUILD_PI4=0
BUILD_PI5=1
CLEAN=0
FORCE=0

usage() {
    cat <<'USAGE'
Usage: ./build-nd-matrix-1.sh [options]

Options:
  (no options)   Build the LV2 plugin for the Raspberry Pi 5 (Cortex-A76) -> dist/pi5
  --pi4          Also build for the Raspberry Pi 4 (Cortex-A72, the PiPedal box) -> dist/pi4
  --pi4-only     Build only the Pi 4 variant, skip the Pi 5 one
  --clean        Remove dist/ and the cargo target dirs for both variants first
  -j N, --jobs N Parallel cargo jobs (default 4, or $JOBS)
  --force        Build even when this machine is not aarch64 (no cross toolchain is set up)
  -?, -h, --help This help

Builds (release, LTO off, -C target-cpu per variant):
  dist/pi5/nord-stage4.lv2    target dir: target/          (Cortex-A76, Pi 5: dev Pi, pi-Stomp, Zynthian)
  dist/pi4/nord-stage4.lv2    target dir: target-pi4/      (Cortex-A72, Pi 4: PiPedal)

Each bundle holds: manifest.ttl, nord-stage4.ttl, libnord_lv2.so, libnord_lv2_ui.so

Needs: rustup toolchain, and the X11 headers for the GUI (sudo apt install libx11-dev).
USAGE
}

while [ $# -gt 0 ]; do
    case "$1" in
        --pi4) BUILD_PI4=1 ;;
        --pi4-only) BUILD_PI4=1; BUILD_PI5=0 ;;
        --clean) CLEAN=1 ;;
        -j|--jobs) shift; JOBS="${1:?-j needs a number}" ;;
        --force) FORCE=1 ;;
        -\?|-h|--help) usage; exit 0 ;;
        *) echo "Unknown option: $1" >&2; echo >&2; usage >&2; exit 2 ;;
    esac
    shift
done

if ! command -v cargo >/dev/null; then
    echo "cargo not found. Install Rust with rustup:" >&2
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
    exit 1
fi

if [ "$(uname -m)" != "aarch64" ] && [ "$FORCE" -eq 0 ]; then
    echo "This machine is $(uname -m), not aarch64. Build on the dev Pi 5, or pass --force." >&2
    exit 1
fi

cd "$ROOT"

if [ "$CLEAN" -eq 1 ]; then
    echo "== cleaning dist/, target/, target-pi4/"
    rm -rf dist target target-pi4
fi

build_variant() {
    local name="$1" cpu="$2" target_dir="$3"
    local out="$ROOT/dist/$name/nord-stage4.lv2"

    echo "== building $name (target-cpu=$cpu, -j $JOBS)"
    CARGO_TARGET_DIR="$ROOT/$target_dir" \
    RUSTFLAGS="-C target-cpu=$cpu" \
        cargo build --release -j "$JOBS" -p nord-lv2 -p nord-lv2-ui

    mkdir -p "$out"
    cp "$ROOT/crates/nord-lv2/bundle/nord-stage4.lv2/"*.ttl "$out/"
    cp "$ROOT/$target_dir/release/libnord_lv2.so" "$out/"
    cp "$ROOT/$target_dir/release/libnord_lv2_ui.so" "$out/"
    echo "   -> $out"
    ls -lh "$out" | tail -n +2 | awk '{print "      " $9 "  " $5}'
}

[ "$BUILD_PI5" -eq 1 ] && build_variant pi5 cortex-a76 target
[ "$BUILD_PI4" -eq 1 ] && build_variant pi4 cortex-a72 target-pi4

echo
echo "Done. Deploy with: ./deploy-nd-matrix-1.sh"
