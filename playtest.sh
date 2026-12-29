#!/bin/bash
# Plays all scenes, four windows at a time, and prints only what failed. Usage: ./playtest.sh ["scene scene" ...]
cd "$(dirname "$0")"; N=20 ./b.sh || exit 1
mkdir -p "${TMP:-/tmp}/hp-play"; export L="${TMP:-/tmp}/hp-play"; rm -f "$L"/*.txt
[ $# = 0 ] && set -- "start fight1" "level cards title" "keys" "barter upgrade" "spells1" "arts" "menus story" "hero" "sail build" "flush plans" "fight2 pets" "spirits" "spells2" "brew" "quests" "worlds" "guns limbs" "walk tree dig" "craft save loot" "memory climb cave" "mats armor" "decor rooms" "shapes looks art" "sounds@-Dsound=true" "bares kit" "faces ground" "wall styles" "guide label" "mobs" "siege" "routine village" "nature hearts" "dungeon" "houses" "road" "grave travel" "strip" "soft eyes" "map cavemap" "wind suits lamps" "summit@-Dkind=0" "summit@-Dkind=1" "summit@-Dkind=2" "places@-Dkind=0,-Dlife=true" "places@-Dkind=1,-Dlife=true" "places@-Dkind=7,-Dlife=true" "fiends1" "fiends2" "dragon" "herd stock" "habitat" "mobs@-Dseed=77" "dungeon@-Dtype=10"
one() { f="$L/${1// /_}.txt"; o=""; case "$1" in *@*) o="${1#*@}"; o="${o//,-D/ -D}";; esac; GC="-Xmx4g -XX:+UseZGC" T=${T:-80} ./run-test.sh -Dw=960 -Dh=540 $o Play ${1%%@*} > "$f" 2>&1; echo "exit $?" >> "$f"; }
export -f one
printf '%s\0' "$@" | xargs -0 -P 4 -I{} bash -c 'one "$1"' _ {}
for a in "$@"; do f="$L/${a// /_}.txt"; bad=$(grep -E "FAIL|Exception|^exit [1-9]| errors logged [1-9]" "$f"); echo "$a: $(grep -oE '[0-9]+ of [0-9]+ checks passed' "$f")${bad:+
$bad}"; done
