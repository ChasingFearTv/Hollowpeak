#!/bin/bash
# ./sounds.sh [name ...]   Makes the sounds in res/sounds out of the recordings in sources/sounds, as written in tools/snd/plan.txt.
# New recordings: put them into a folder of their own in sources/sounds, use them in the plan, and run this again. MP3 and FLAC are converted by Windows.
cd "$(dirname "$0")"; J="$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin"; B="$(cygpath -m "$PWD")"; mkdir -p build/snd build/wav res/sounds; set -e
./b.sh; python -I tools/snd/index.py "$B/sources/sounds" "$B/tools/snd"; mv tools/snd/conv?.txt build/snd/
for i in $(python -I -c "import json; [print(k) for k, v in json.load(open('tools/snd/index.json')).items() if v.lower().endswith(('.mp3', '.flac'))]" | tr -d '\r'); do [ -f build/wav/$i.wav ] || echo $i; done > build/snd/missing.txt
if [ -s build/snd/missing.txt ]; then python -I -c "import json; d = json.load(open('tools/snd/index.json')); m = open('build/snd/missing.txt').read().split(); [open('build/snd/conv%d.txt' % j, 'w', encoding='utf-8').write('\n'.join(('$B/sources/sounds/' + d[k]).replace('/', chr(92)) + '|' + k + '.wav' for k in m[j::3])) for j in range(3)]"
  for j in 0 1 2; do powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/snd/conv.ps1 -List "$(cygpath -w "$PWD/build/snd/conv$j.txt")" -Out "$(cygpath -w "$PWD/build/wav")" & done; wait; fi
"$J/javac" -cp "lib/*;out" -d build/snd tools/snd/*.java; [ $# -gt 0 ] || rm -f res/sounds/*.qoa
"$J/java" -Xmx12g --enable-native-access=ALL-UNNAMED -cp "lib/*;out;build/snd" Mix tools/snd/index.json sources/sounds build/wav tools/snd/plan.txt tools/snd/loud.tsv res/sounds "$@" | grep -vE "^[a-z_]+ +[0-9]+  " ; python -I tools/snd/credits.py
