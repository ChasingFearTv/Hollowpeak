#!/bin/bash
# cuts every set (or the named ones), a few at a time: ./all.sh <pictures> <out> [set ...]
P="$1"; O="$2"; shift 2; [ $# = 0 ] && set -- iron dark ice fire diamond gold wood stone
one=$1; shift; python cut.py "$P" "$O" $one 2>&1 | tail -3   # the first one also compiles
for s in "$@"; do python cut.py "$P" "$O" $s 2>&1 | tail -3 & while [ $(jobs -r | wc -l) -ge 7 ]; do sleep .2; done; done; wait
