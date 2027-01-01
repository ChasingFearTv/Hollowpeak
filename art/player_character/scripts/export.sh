#!/usr/bin/env bash
# Writes export/ afresh: the character, its lighter body and the three samples of fitted gear.
cd "$(dirname "$0")"; BL="${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"; T="${1:?folder for temporary files}"; mkdir -p "$T"; export PYTHONDONTWRITEBYTECODE=1
"$BL" -b ../player_character.blend --python-exit-code 3 --python export_glb.py > "$T/export.log" 2>&1 || tail -8 "$T/export.log" & "$BL" -b ../player_character.blend --python-exit-code 3 --python export_glb.py -- lod1 > "$T/lod1.log" 2>&1 || tail -8 "$T/lod1.log" & bash samples.sh "$T/gear" > "$T/samples.log" & wait
mkdir -p ../export/gear; cp "$T"/gear/*.glb "$T"/gear/*.gear.json ../export/gear/; grep -h RESULT "$T/export.log"
