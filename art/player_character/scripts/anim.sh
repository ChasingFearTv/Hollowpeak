#!/usr/bin/env bash
# Only the clips again, a few seconds: writes them into the file and lists reach, wrist bend and turn of the forearm of each.
cd "$(dirname "$0")"; PYTHONDONTWRITEBYTECODE=1 "${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}" -b ../player_character.blend --python-exit-code 3 --python animate.py 2>&1 | grep -E "RESULT|Error|rror:|line [0-9]" | tr '[' '\n' | sed 's/"loop", //;s/"once", //' | cut -c1-190
