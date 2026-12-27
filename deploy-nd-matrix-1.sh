#!/usr/bin/env bash
# Deploys the staged ND Matrix 1 LV2 bundle to the devices this repo supports.
#
# This script only deploys. Run build-nd-matrix-1.sh first - it never builds.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAGE="$REPO/target/stage"
BUNDLE="nord-stage4.lv2"
SRC="$STAGE/$BUNDLE"
CONTENT=0

# Device table. Self-contained on purpose: no shared file to go stale.
# name|ssh target ("-" = this machine)|bundle directory on that device
DEVICES=(
    "dev Pi 5|-|$HOME/.lv2"
    "Zynthian|root@zynthian.local|/zynthian/zynthian-plugins/lv2"
    "pi-Stomp|pistomp@pistomp.local|/home/pistomp/.lv2"
)
WANTED=()

usage() {
    cat <<HELP
deploy-nd-matrix-1.sh - send the staged ND Matrix 1 bundle to the devices

  (no arguments)   Deploy to every device below.
  --local          The dev Pi 5 only.
  --zynthian       The Zynthian only.
  --pistomp        The pi-Stomp only.
  --content        Send the sounds/ and programs/ folders too. They are
                   gigabytes and go over the network, so they are left out
                   by default. Only what build staged can be sent.
  -n, --dry-run    Show what would be copied, copy nothing.
  -?, -h, --help   This text.

  Several device options may be given together.

  Where the bundle goes:
    dev Pi 5       $HOME/.lv2/$BUNDLE
    Zynthian       root@zynthian.local:/zynthian/zynthian-plugins/lv2/$BUNDLE
    pi-Stomp       pistomp@pistomp.local:/home/pistomp/.lv2/$BUNDLE

  What lives in a bundle:
    libnord_lv2.so, libnord_lv2_ui.so   the plugin and its X11 panel
    manifest.ttl, nord-stage4.ttl       the plugin and port descriptions
    roms/                               the Nord OS file, sent by default
    sounds/                             .ns4b sound banks, only with --content
    programs/                           .ns4p programs, only with --content

  The PiPedal is not a target for this repo: it is a Pi 4 and this plugin is
  built for the Pi 5. MOD-Desktop is not a target either.

  A device that cannot be reached is skipped, the rest still go, the skips are
  listed at the end and the exit status is non-zero.
HELP
}

DRY=0
while [ $# -gt 0 ]; do
    case "$1" in
        --local)     WANTED+=("dev Pi 5") ;;
        --zynthian)  WANTED+=("Zynthian") ;;
        --pistomp)   WANTED+=("pi-Stomp") ;;
        --content)   CONTENT=1 ;;
        -n|--dry-run) DRY=1 ;;
        -\?|-h|--help) usage; exit 0 ;;
        *) echo "Unknown argument: $1" >&2; echo >&2; usage >&2; exit 2 ;;
    esac
    shift
done

[ -d "$SRC" ] || { echo "Nothing staged at $SRC - run ./build-nd-matrix-1.sh first" >&2; exit 1; }

# What travels. The data folders are the user's own files, so nothing is ever deleted
# at the far end: rsync adds and updates, it does not --delete.
FILES=(libnord_lv2.so libnord_lv2_ui.so manifest.ttl nord-stage4.ttl)
DIRS=(roms)
[ "$CONTENT" -eq 1 ] && DIRS+=(sounds programs)

targets=()
for row in "${DEVICES[@]}"; do
    IFS='|' read -r name host dest <<<"$row"
    if [ ${#WANTED[@]} -eq 0 ]; then
        targets+=("$row")
    else
        for w in "${WANTED[@]}"; do [ "$w" = "$name" ] && targets+=("$row"); done
    fi
done

total=${#targets[@]}
step=0
FULL='##############################'
DASH='------------------------------'
say() {
    step=$((step + 1))
    local w=30 n=$((30 * step / total))
    printf '\n[%s%s] %d/%d  %s\n' "${FULL:0:$n}" "${DASH:0:$((w - n))}" "$step" "$total" "$1"
}

echo "deploy-nd-matrix-1: sending $SRC to $total device(s)"
[ "$DRY" -eq 1 ] && echo "  (dry run - nothing will be copied)"

skipped=()
failed=()
started=$(date +%s)

for row in "${targets[@]}"; do
    IFS='|' read -r name host dest <<<"$row"
    say "$name"

    if [ "$host" != "-" ]; then
        if ! ssh -o ConnectTimeout=5 -o BatchMode=yes "$host" true 2>/dev/null; then
            echo "  cannot reach $host - skipped"
            skipped+=("$name ($host)")
            continue
        fi
    fi

    src_list=()
    for f in "${FILES[@]}"; do [ -e "$SRC/$f" ] && src_list+=("$SRC/$f"); done
    for d in "${DIRS[@]}"; do [ -d "$SRC/$d" ] && src_list+=("$SRC/$d"); done

    rsync_args=(-a --human-readable --progress)
    [ "$DRY" -eq 1 ] && rsync_args+=(--dry-run)

    if [ "$host" = "-" ]; then
        mkdir -p "$dest/$BUNDLE"
        rsync "${rsync_args[@]}" "${src_list[@]}" "$dest/$BUNDLE/" || { failed+=("$name"); continue; }
    else
        if [ "$DRY" -eq 0 ]; then
            ssh "$host" "mkdir -p '$dest/$BUNDLE'" || { failed+=("$name"); continue; }
        fi
        rsync "${rsync_args[@]}" "${src_list[@]}" "$host:$dest/$BUNDLE/" || { failed+=("$name"); continue; }
    fi
    echo "  sent to $dest/$BUNDLE"
done

echo
echo "deploy-nd-matrix-1: finished in $(( $(date +%s) - started ))s"
status=0
if [ ${#skipped[@]} -gt 0 ]; then
    echo "  skipped (unreachable):"
    for s in "${skipped[@]}"; do echo "    - $s"; done
    status=1
fi
if [ ${#failed[@]} -gt 0 ]; then
    echo "  failed while copying:"
    for f in "${failed[@]}"; do echo "    - $f"; done
    status=1
fi
[ "$status" -eq 0 ] && echo "  all devices up to date"
echo
echo "The Zynthian and MOD-UI cache their plugin lists; each needs a re-scan to"
echo "pick up a changed plugin."
exit "$status"
