#!/bin/bash
# ./views.sh "name:B0,g+1.7,0,30,2,.42 name2:..." "..." : pictures of the world, each group in its own hidden window at the same time (see test/View.java)
cd "$(dirname "$0")"; ./b.sh > /tmp/hv-build.txt 2>&1 || { cut -c1-220 /tmp/hv-build.txt; echo "BUILD FAILED, no pictures"; exit 1; }; i=0; for g in "$@"; do i=$((i+1)); (T=${T:-90} ./run-test.sh $O View $g > /tmp/hv-$i.txt 2>&1; echo "exit $?" >> /tmp/hv-$i.txt) & done; wait; for k in $(seq $i); do grep -hE "biome|error|Error|Exception|exit [1-9]" /tmp/hv-$k.txt | grep -v "errors 0" | cut -c1-${C:-150}; done
