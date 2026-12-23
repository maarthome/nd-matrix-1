#!/usr/bin/env bash
# deploy-nd-matrix-1.sh — deploy the built ND Matrix 1 LV2 bundle to the plugin hosts.
#
# Run with no arguments it deploys to every device this repo supports. A device that cannot be
# reached is skipped, the rest still get the plugin, the skips are listed at the end and the
# script exits non-zero.
#
# This script deploys. It never builds: use build-nd-matrix-1.sh for that.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUNDLE="nord-stage4.lv2"
DRY_RUN=0

# Device table (self-contained on purpose: no shared file).
#   name|ssh target (or "local")|LV2 destination|needs sudo|build variant
DEVICES=(
    "devpi|local|$HOME/.lv2|no|pi5"
    "pistomp|pistomp@pistomp.local|/home/pistomp/.lv2|no|pi5"
    "zynthian|root@zynthian.local|/zynthian/zynthian-plugins/lv2|no|pi5"
    "pipedal|pipedal@pipedal.local|/usr/lib/lv2|yes|pi4"
)

usage() {
    cat <<USAGE
Usage: ./deploy-nd-matrix-1.sh [options] [device ...]

With no device named, deploys to all of them: devpi pistomp zynthian pipedal

Options:
  --dry-run      Show what would be copied where, copy nothing
  -?, -h, --help This help

Devices and paths:
  devpi     this dev Pi 5 (local)            LV2 -> \$HOME/.lv2                      [pi5 build]
  pistomp   pistomp@pistomp.local  (Pi 5)    LV2 -> /home/pistomp/.lv2              [pi5 build]
  zynthian  root@zynthian.local    (Pi 5)    LV2 -> /zynthian/zynthian-plugins/lv2  [pi5 build]
  pipedal   pipedal@pipedal.local  (Pi 4)    LV2 -> /usr/lib/lv2 (via sudo)         [pi4 build]

Other paths used by the plugin:
  Programs (.ns4p)   \$XDG_CONFIG_HOME/ns4/programs, default ~/.config/ns4/programs
                     (NS4_PROGRAM_DIR overrides; MIDI Program Change picks the N-th file)
  Build output       dist/pi5/$BUNDLE, dist/pi4/$BUNDLE (made by build-nd-matrix-1.sh)

After deploying: pi-Stomp rescans on MOD-UI restart; the Zynthian picks the plugin up after a
zynthian-ui restart; PiPedal needs 'sudo systemctl restart pipedald'.
USAGE
}

WANTED=()
while [ $# -gt 0 ]; do
    case "$1" in
        --dry-run) DRY_RUN=1 ;;
        -\?|-h|--help) usage; exit 0 ;;
        -*) echo "Unknown option: $1" >&2; echo >&2; usage >&2; exit 2 ;;
        *) WANTED+=("$1") ;;
    esac
    shift
done

wanted() {
    [ ${#WANTED[@]} -eq 0 ] && return 0
    local d
    for d in "${WANTED[@]}"; do [ "$d" = "$1" ] && return 0; done
    return 1
}

DONE=()
SKIPPED=()

for entry in "${DEVICES[@]}"; do
    IFS='|' read -r name target dest needs_sudo variant <<<"$entry"
    wanted "$name" || continue

    src="$ROOT/dist/$variant/$BUNDLE"
    if [ ! -d "$src" ]; then
        hint="./build-nd-matrix-1.sh"
        [ "$variant" = pi4 ] && hint="$hint --pi4"
        SKIPPED+=("$name: no $variant build in dist/$variant — run $hint")
        continue
    fi

    if [ "$DRY_RUN" -eq 1 ]; then
        echo "would copy $src -> ${target}:${dest}/$BUNDLE"
        DONE+=("$name (dry run)")
        continue
    fi

    if [ "$target" = "local" ]; then
        echo "== $name (local) -> $dest/$BUNDLE"
        mkdir -p "$dest"
        rm -rf "${dest:?}/$BUNDLE"
        cp -a "$src" "$dest/"
        DONE+=("$name")
        continue
    fi

    echo "== $name ($target) -> $dest/$BUNDLE"
    if ! ssh -o BatchMode=yes -o ConnectTimeout=5 "$target" true 2>/dev/null; then
        SKIPPED+=("$name: $target not reachable")
        continue
    fi

    if [ "$needs_sudo" = "yes" ]; then
        stage="/tmp/nd-matrix-1-deploy"
        ssh "$target" "rm -rf $stage && mkdir -p $stage"
        scp -q -r "$src" "$target:$stage/"
        if ! ssh "$target" "sudo rm -rf '$dest/$BUNDLE' && sudo mkdir -p '$dest' && sudo cp -a '$stage/$BUNDLE' '$dest/' && rm -rf $stage"; then
            SKIPPED+=("$name: install into $dest failed (sudo?)")
            continue
        fi
    else
        ssh "$target" "mkdir -p '$dest' && rm -rf '$dest/$BUNDLE'"
        scp -q -r "$src" "$target:$dest/"
    fi
    DONE+=("$name")
done

echo
echo "Deployed: ${DONE[*]:-none}"
if [ ${#SKIPPED[@]} -gt 0 ]; then
    echo "Skipped:"
    printf '  - %s\n' "${SKIPPED[@]}"
    exit 1
fi
