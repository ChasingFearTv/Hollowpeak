#!/bin/sh
# Builds the engine alone plus examples/Starter.java and starts it. "test" plays it by script in a hidden window.
cd "$(dirname "$0")"; JB="${JB:-$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin}"; mkdir -p out-starter
"$JB/javac" -Xlint:-options -d out-starter -cp "lib/*" $(find src/engine -name '*.java') examples/Starter.java || exit 1
exec timeout ${T:-60000} "$JB/java" --enable-native-access=ALL-UNNAMED -Xmx2g -XX:+UseZGC -cp "out-starter;lib/*" Starter "$@"
