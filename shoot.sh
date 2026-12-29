#!/bin/sh
# ./shoot.sh name ... : photographs people without a world (see test/Studio.java); f = front row, k = back row; pictures in shots/s_<name><f|k>.png
cd "$(dirname "$0")"; A=""; for n in "$@"; do A="$A $n${V}=${CAM:-0,1.02,5.9,0,-2,21};x"; done; mkdir -p shots
T=${T:-60} ./run-test.sh -Dw=${W:-1800} -Dh=${H:-960} $O Studio $A 2>&1 | grep -v ok
