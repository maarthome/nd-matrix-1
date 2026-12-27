#!/usr/bin/env bash
# Builds the ND Matrix 1 LV2 plugin and stages the bundle, ready for deploy-nd-matrix-1.sh.
#
# This script only builds. It never touches a device - that is deploy-nd-matrix-1.sh's job.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAGE="$REPO/target/stage"
BUNDLE="nord-stage4.lv2"
JOBS="${JOBS:-4}"
CONTENT=0

usage() {
    cat <<'HELP'
build-nd-matrix-1.sh - build the ND Matrix 1 LV2 plugin and stage its bundle

  (no arguments)   Build for the Pi 5 and stage the bundle.
  --content        Stage the sounds/ and programs/ folders as well. They are
                   gigabytes, so by default only the Nord OS file travels and
                   the other two folders are created empty.
  -j N             Parallel compile jobs. Default 4, or $JOBS from the
                   environment.
  -?, -h, --help   This text.

  Staged to:       target/stage/nord-stage4.lv2
  Built crates:    nord-lv2 (the plugin), nord-lv2-ui (the X11 panel)

  This repo builds for the Pi 5 only. The Zynthian and the pi-Stomp are both
  Pi 5, so there is no Pi 4 target here and no argument for one.

  The compile uses -C target-cpu=native, so the binary suits the machine that
  built it. That is correct for the dev Pi 5, the Zynthian and the pi-Stomp,
  which are all Cortex-A76.

  Needs: Rust (rustup), libx11-dev, libgl1-mesa-dev, libx11-xcb-dev.
HELP
}

while [ $# -gt 0 ]; do
    case "$1" in
        --content|--content-dirs|content_dirs) CONTENT=1 ;;
        -j) shift; JOBS="${1:?-j needs a number}" ;;
        -\?|-h|--help) usage; exit 0 ;;
        *) echo "Unknown argument: $1" >&2; echo >&2; usage >&2; exit 2 ;;
    esac
    shift
done

STEPS=4
step=0
FULL='##############################'
DASH='------------------------------'
say() {
    step=$((step + 1))
    local w=30 n=$((30 * step / STEPS))
    printf '\n[%s%s] %d/%d  %s\n' "${FULL:0:$n}" "${DASH:0:$((w - n))}" "$step" "$STEPS" "$1"
}

started=$(date +%s)
echo "build-nd-matrix-1: building in $REPO with $JOBS job(s)"

say "checking the toolchain"
command -v cargo >/dev/null || { echo "cargo not found - install Rust with rustup" >&2; exit 1; }
for pc in x11 gl; do
    pkg-config --exists "$pc" || echo "  warning: pkg-config cannot find '$pc'; the X11 panel may fail to build" >&2
done
cargo --version

say "compiling nord-lv2 and nord-lv2-ui (this is the long part)"
cd "$REPO"
CARGO_BUILD_JOBS="$JOBS" cargo build --release -p nord-lv2 -p nord-lv2-ui

say "staging the bundle"
rm -rf "$STAGE/$BUNDLE"
mkdir -p "$STAGE"
if [ "$CONTENT" -eq 1 ]; then
    LV2_DEST="$STAGE" "$REPO/crates/nord-lv2/install-lv2.sh" content_dirs
else
    LV2_DEST="$STAGE" "$REPO/crates/nord-lv2/install-lv2.sh"
fi

say "checking what was staged"
ls -lh "$STAGE/$BUNDLE"/*.so "$STAGE/$BUNDLE"/*.ttl
uri=$(grep -ohE 'https://[^>"]*#lv2' "$STAGE/$BUNDLE/manifest.ttl" | head -1)
echo "  plugin URI: ${uri:-NOT FOUND}"

echo
echo "build-nd-matrix-1: done in $(( $(date +%s) - started ))s. Staged at $STAGE/$BUNDLE"
echo "Next: ./deploy-nd-matrix-1.sh"
