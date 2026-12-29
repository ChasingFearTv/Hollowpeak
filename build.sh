#!/bin/sh
# Compiles the game into out/ and the tests into out-test/
cd "$(dirname "$0")"; JB="${JB:-$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin}"; mkdir -p out out-test
"$JB/javac" -Xlint:-options -d out -cp "lib/*" $(find src -name '*.java') || exit 1
"$JB/javac" -d out-test -cp "out;lib/*" $(find test -name '*.java') || exit 1
