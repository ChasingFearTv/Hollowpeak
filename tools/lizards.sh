#!/bin/sh
# From the cut models (split.py ... -ahead) to the bodies in art/models: bones, tail and head, mouth.
cd "$(dirname "$0")/.."
for n in "Basalt Mason" "Glowcap Tender" "Cistern Keeper" "Ember Potter" "Echo Elder"; do (rm -f "sources/tripo/mute/$n.glb" "sources/tripo/mute/$n.skin"; python -I tools/bind.py "$n" >/dev/null 2>&1; python -I tools/lizard.py "$n"; python -I tools/jaw.py "$n") & done; wait
