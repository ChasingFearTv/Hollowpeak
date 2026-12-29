#!/bin/bash
# ./measure.sh preset:rt ... : frame times at 2560x1440 in the open forest, one level after another. Run nothing else meanwhile.
cd "$(dirname "$0")"; for l in "$@"; do printf "%s  " "$l"; T=50 ./run-test.sh -Dw=${W:-2560} -Dh=${H:-1440} -Dseed=5 -Dcover=.45 -Dcirrus=.2 -Dpreset=${l%:*} -Drt=${l#*:} -Xmx6g View ${V:-"m:B1,g+1.7,0,40,-8,.42"} 2>&1 | grep -oE "frame [0-9.]+ ms \([0-9]+ fps\)|surfaces [0-9.]+|ray tracing [0-9.]+|clouds [0-9.]+|shadows [0-9.]+" | tr '\n' ' '; echo; done
