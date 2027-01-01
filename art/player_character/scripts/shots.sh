#!/usr/bin/env bash
# Renders pictures in four processes (wire and look_down change the scene, so name them last): shots.sh <folder> who:view ...
cd "$(dirname "$0")"; BL="${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"; O="$1"; shift; mkdir -p "$O"; n=4; export PYTHONDONTWRITEBYTECODE=1
for ((i=0;i<n;i++)); do s=(); j=0; for x in "$@"; do ((j++%n==i)) && s+=("$x"); done; [ ${#s[@]} -gt 0 ] && { "$BL" -b ../hollowpeak_mannequins.blend --python-exit-code 3 --python beauty.py -- "$O" "${s[@]}" > "$O/shots_$i.log" 2>&1 || tail -8 "$O/shots_$i.log"; } & done; wait
