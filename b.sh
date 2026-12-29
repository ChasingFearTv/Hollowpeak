#!/bin/sh
# Builds and prints only short error lines; fails when the build fails.
cd "$(dirname "$0")"; ./build.sh > build.log 2>&1; r=$?; grep -A1 "error" build.log | cut -c1-260 | head -${N:-30}; exit $r
