#!/bin/bash
# Makes the double-click game for Windows in dist/Hollowpeak, with its own Java inside. Nothing has to be installed to play it.
cd "$(dirname "$0")"; J="$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin"; set -e
if [ "$1" = swap ]; then if tasklist | grep -qi "^Hollowpeak.exe"; then echo "Hollowpeak is still open"; exit 1; fi; [ -f dist/next/Hollowpeak/Hollowpeak.exe ] && rm -rf dist/Hollowpeak && mv dist/next/Hollowpeak dist/Hollowpeak && rm -rf dist/next && echo "dist/Hollowpeak is up to date"; exit; fi
./b.sh; rm -rf package/in dist/next; mkdir -p package/in dist/next; [ -f package/hollowpeak.ico ] || python tools/icon.py
"$J/jar" --create --file package/in/hollowpeak.jar --main-class hp.Main -C out .
cp lib/*.jar package/in/; cp -r res package/in/res
if [ -d art ]; then cp -r art package/in/art; rm -rf package/in/art/reference "package/in/art/CHATGPT LIST.txt" "package/in/art/EFFECTS LIST.txt" "package/in/art/music/MUSIC LIST.txt"; fi
JAVA_HOME="$(cygpath -m "$J/..")" python tools/native_build.py package/in/native
"$J/jpackage" --type app-image --name Hollowpeak --dest dist/next --input package/in --main-jar hollowpeak.jar --main-class hp.Main --icon package/hollowpeak.ico \
  --app-version "$(tr -d '\r\n' < res/version.txt)" --description "Hollowpeak" --add-modules java.base,java.desktop,java.management,jdk.unsupported,jdk.crypto.ec \
  --java-options "-Xmx8g" --java-options "-XX:+UseZGC" --java-options "--enable-native-access=ALL-UNNAMED" --java-options "-Dengine.res=\$APPDIR/res" --java-options "-Dengine.art=\$APPDIR/art" --java-options "-Dengine.made=\$APPDIR/made" \
  --java-options "-Dhp.core=\$APPDIR/native/hpcore.dll" --java-options "-Dengine.vulkan=\$APPDIR/native/hpvulkan.dll" --java-options "-Dengine.spirv=\$APPDIR/native/spirv"
cp "package/Hollowpeak Safe Mode.cmd" dist/next/Hollowpeak/
cp docs/UPDATE.md dist/next/Hollowpeak/
cp package/CREDITS.txt dist/next/Hollowpeak/CREDITS.txt; tail -n +3 res/sounds/CREDITS.txt >> dist/next/Hollowpeak/CREDITS.txt # who made what, for everybody the game is shared with
rm -rf package/in dist/check; mkdir -p dist/check
# the first start paints textures and shapes models; what it made is packed along, so that the player's first start is quick
dist/next/Hollowpeak/Hollowpeak.exe --check "$(cygpath -w "$PWD/dist/check")" && mv dist/check/made dist/next/Hollowpeak/app/made && rm -rf dist/check && mkdir -p dist/check
if dist/next/Hollowpeak/Hollowpeak.exe --check "$(cygpath -w "$PWD/dist/check")"; then echo "the packaged game works"; else echo "FAIL the packaged game does not work, see dist/check/log.txt"; exit 1; fi
# Test the actual title path with a clean profile. Stale artwork should fail the release check.
dist/next/Hollowpeak/Hollowpeak.exe --startup-check "$(cygpath -w "$PWD/dist/first-launch")"
if ! grep -q "local=0 generated=0" dist/first-launch/log.txt; then echo "Stale or incomplete bundled cache"; exit 1; fi
du -sh dist/next/Hollowpeak | cut -f1
# a game that is being played keeps its folder; the new one waits beside it
if tasklist | grep -qi "^Hollowpeak.exe"; then echo "WAITING Hollowpeak is open: the new game is in dist/next/Hollowpeak. Close the game and run ./package.sh swap"; else rm -rf dist/Hollowpeak && mv dist/next/Hollowpeak dist/Hollowpeak && rm -rf dist/next && echo "dist/Hollowpeak is up to date"; fi
