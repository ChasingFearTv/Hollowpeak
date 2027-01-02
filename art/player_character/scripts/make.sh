#!/usr/bin/env bash
# Builds the player character and paints their textures: bash art/player_character/scripts/make.sh <folder for temporary files>
set -e; cd "$(dirname "$0")"; BL="${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"; T="${1:?folder for temporary files}"; mkdir -p "$T"; export PYTHONDONTWRITEBYTECODE=1
"$BL" -b --factory-startup --python-exit-code 3 --python build_character.py -- "$T" > "$T/build.log" 2>&1 || { tail -12 "$T/build.log"; exit 1; }
"$BL" -b ../player_character.blend --python-exit-code 3 --python animate.py > "$T/animate.log" 2>&1 & p=($!); for w in male female; do python paint_body.py "$T/body_$w.npz" ../textures $w > "$T/paint_$w.log" 2>&1 & p+=($!); done; python paint_gear.py ../textures & p+=($!); for i in "${p[@]}"; do wait $i || { tail -8 "$T"/paint_*.log "$T/animate.log"; exit 1; }; done
grep -h PAINTED "$T"/paint_*.log; grep -h RESULT "$T/build.log" "$T/animate.log"
