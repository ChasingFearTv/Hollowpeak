#!/bin/bash
# ./delve.sh "1,4:peace" "2:fight" ... : visits dungeons of the given kinds, each group in its own hidden window at the same time (at most 4).
cd "$(dirname "$0")"; N=${N:-20} ./b.sh > /tmp/dv-build.txt 2>&1 || { cut -c1-220 /tmp/dv-build.txt; echo "BUILD FAILED, nothing was tested"; exit 1; }
i=0; for g in "$@"; do i=$((i+1)); (T=${T:-80} ./run-test.sh $O -Dtype=${g%%:*} -Dend=${g##*:} Play dungeon > /tmp/dv-$i.txt 2>&1; echo "exit $?" >> /tmp/dv-$i.txt) & done; wait
for k in $(seq $i); do cut -c1-${C:-260} /tmp/dv-$k.txt | grep -v "memory grew\|^  ok    world opens\|^        t[0-9]" | awk '!s[$0]++' | head -${L:-24}; done
