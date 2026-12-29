#!/bin/bash
# ./check.sh "scene scene" "scene" ... : builds, then plays each group of scenes in its own hidden window at the same time and prints the results.
# Without arguments every scene is played, plus the ragdoll check. Extra java options: O="-Dpreset=3" ./check.sh ...
cd "$(dirname "$0")"; N=${N:-20} ./b.sh > /tmp/hp-build.txt 2>&1 || { cut -c1-220 /tmp/hp-build.txt; echo "BUILD FAILED, nothing was tested"; exit 1; }
[ $# = 0 ] && set -- "start walk craft save" "tree dig guns" "fight" "limbs build plans" "village climb" "cave mobs" && LIMP=1
i=0; for g in "$@"; do i=$((i+1)); (T=${T:-100} ./run-test.sh $O Play $g > /tmp/hp-$i.txt 2>&1; echo "exit $?" >> /tmp/hp-$i.txt) & done; [ -n "$LIMP" ] && (T=90 ./run-test.sh Limp > /tmp/hp-limp.txt 2>&1; echo "exit $?" >> /tmp/hp-limp.txt) & wait
bad=0; [ -n "$LIMP" ] && tail -2 /tmp/hp-limp.txt; for k in $(seq $i); do cut -c1-${C:-170} /tmp/hp-$k.txt | grep -v "^  ok    world opens" ; grep -q "^exit 0" /tmp/hp-$k.txt || bad=$((bad+1)); done; echo "$i groups, $bad with problems"; exit $bad
