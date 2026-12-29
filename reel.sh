#!/bin/bash
# Pictures of the first-person arms: ./reel.sh SWORD,RIFLE empty,cast ... (one window per argument, at most four). Pictures: shots/play_r_*.png
cd "$(dirname "$0")"; mkdir -p "${TMP:-/tmp}/hp-play"; one() { GC="-Xmx4g -XX:+UseZGC" T=${T:-110} ./run-test.sh -Dw=960 -Dh=540 "-Dreel=$1" Play reel > "${TMP:-/tmp}/hp-play/reel_$1.txt" 2>&1; grep -hE "FAIL|xception|^reel" "${TMP:-/tmp}/hp-play/reel_$1.txt"; }; export -f one
printf '%s\0' "$@" | xargs -0 -P 4 -I{} bash -c 'one "$1"' _ {}
