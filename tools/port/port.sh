#!/bin/sh
# tools/port/port.sh [folder]: Java to Rust, into game/src; prints how many places have no Rust yet, then the list
cd "$(dirname "$0")/../.."; JB="${JB:-$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin}"; L=tools/port/missing.txt
"$JB/java" tools/port/Port.java src "$(ls lib/*.jar | tr '\n' ';')" "${1:-game}" tools/port/hand test "$(tr -d '\n\r' < tools/port/tests.txt)" > $L 2>&1; wc -l < $L
python tools/port/tests.py
