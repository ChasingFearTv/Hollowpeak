#!/usr/bin/env bash
# The three parts of verify_character.py at the same time: verify.sh <folder for the reports>
cd "$(dirname "$0")"; BL="${BLENDER:-/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"; mkdir -p "$1"; export PYTHONDONTWRITEBYTECODE=1
for p in mesh clips glb; do timeout 200 "$BL" -b ../player_character.blend --python-exit-code 3 --python verify_character.py -- $p > "$1/verify_$p.log" 2>&1 || { echo "STOPPED $p"; tail -6 "$1/verify_$p.log"; } & done; wait; grep -hE "^(CHECK|PASS|FAIL)" "$1"/verify_*.log
