#!/bin/bash
# ./relief.sh tag : measures and draws the mountains of three worlds at the same time (test/Peaks.java)
cd "$(dirname "$0")"; N=20 ./b.sh | cut -c1-250; i=0; for w in "1337 4 peaks_a$1" "5 4 peaks_b$1" "77 1 peaks_c$1"; do i=$((i+1)); (T=60 ./run-test.sh -Xmx4g Peaks $w > /tmp/pk$i.txt 2>&1) & done; wait; cat /tmp/pk[123].txt | cut -c1-200; python tools/sheet.py shots/_w.png 3 640 peaks_a$1 peaks_b$1 peaks_c$1
