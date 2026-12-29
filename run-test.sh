#!/bin/sh
# ./run-test.sh [-Dname=value ...] Class args
cd "$(dirname "$0")"; JB="${JB:-$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin}"; O=""; while case "$1" in -D*) true;; *) false;; esac; do O="$O $1"; shift; done
exec timeout ${T:-100} "$JB/java" -Dhp.made=test-home/made -Dhp.threads=${THREADS:-10} $O --enable-native-access=ALL-UNNAMED ${GC:--Xmx8g -XX:+UseZGC} -cp "out;out-test;lib/*" "$@"
