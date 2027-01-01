#!/usr/bin/env bash
# Makes the three samples and fits them: samples.sh <folder for the fitted pieces> [options of autofit_gear.py]
cd "$(dirname "$0")"; BL="${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"; O="$1"; shift; mkdir -p "$O"; export PYTHONDONTWRITEBYTECODE=1
timeout 150 "$BL" -b ../player_character.blend --python-exit-code 3 --python make_samples.py > "$O/samples.log" 2>&1 || { tail -8 "$O/samples.log"; exit 1; }
for x in "tunic --hide body_torso,Belt_Strap" "helmet --rigid --socket Head --hide Hair_Short" "buckle --rigid --socket Belt"; do set -- $x; n=$1; shift; timeout 150 "$BL" -b --factory-startup --python-exit-code 3 --python autofit_gear.py -- "$@" --out "$O" --save-blend ../gear_samples/$n.blend > "$O/$n.log" 2>&1 || tail -8 "$O/$n.log" & done; wait
grep -hE "SAMPLE|DOME" "$O/samples.log"; grep -h "FITTED" "$O"/*.log | sed 's/.*"name": "\([a-z]*\)".*"notes": \(.*\), "clipping": \(.*\), "poses": \(.*\)/\1 \2\n   \3\n   \4/'
