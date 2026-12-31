#!/bin/bash
# tools/rust_package.sh <new folder> [home]: the Rust game for Windows with everything it needs, and no Java, in <new folder>/Hollowpeak.
# With "home" its worlds and settings stay in <new folder>/home: for test copies. MADE=folder reuses finished pictures and models, VERSION=text is shown in the start window.
set -e; cd "$(dirname "$0")/.."; TO=$1; [ -n "$TO" ] && [ ! -e "$TO" ] || { echo "give a folder that is not there yet"; exit 1; }
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"; (cd game && "$CARGO" build --offline --release --bin hollowpeak)
G="$TO/Hollowpeak"; mkdir -p "$G/app"; cp game/target/release/hollowpeak.exe "$G/Hollowpeak.exe"; python - "$G" <<'P'
import glob, sys, zipfile
for j in glob.glob("lib/*natives*.jar"):
    z = zipfile.ZipFile(j)
    for n in z.namelist():
        if n.endswith(("/glfw.dll", "/OpenAL.dll")): open(sys.argv[1] + "/" + n.split("/")[-1], "wb").write(z.read(n))
P
[ -f "$G/glfw.dll" ] && [ -f "$G/OpenAL.dll" ] || { echo "window and sound libraries are missing in lib"; exit 1; }
cp -r res "$G/app/res"; cp -r art "$G/app/art"; rm -rf "$G/app/art/reference" "$G/app/art/CHATGPT LIST.txt" "$G/app/art/EFFECTS LIST.txt" "$G/app/art/music/MUSIC LIST.txt"; cp -r vulkan/spirv "$G/app/spirv"
[ -z "$VERSION" ] || printf %s "$VERSION" > "$G/app/res/version.txt"
if grep -rlm1 "^version https://git-lfs" "$G/app/res" "$G/app/art" | head -3 | grep .; then echo "these files are LFS pointers: git lfs pull"; exit 1; fi
cp "package/Hollowpeak Safe Mode.cmd" docs/UPDATE.md "$G/"; cp package/CREDITS.txt "$G/CREDITS.txt"; tail -n +3 res/sounds/CREDITS.txt >> "$G/CREDITS.txt"
echo "# Settings of the program, one name=value in each line" > "$G/app/Hollowpeak.cfg"; [ "$2" = home ] && echo 'hp.home=$ROOTDIR/../home' >> "$G/app/Hollowpeak.cfg"
if [ -n "$MADE" ]; then cp -r "$MADE" "$G/app/made"; else
T="$TO/check"; mkdir -p "$T"; "$G/Hollowpeak.exe" --check "$(cygpath -w "$(realpath "$T")")" && mv "$T/made" "$G/app/made"; rm -rf "$T"; fi
T="$TO/check"; mkdir -p "$T"; if "$G/Hollowpeak.exe" --check "$(cygpath -w "$(realpath "$T")")"; then echo "the packaged game works"; else echo "FAIL, see $T/log.txt"; exit 1; fi
grep -h "local=" "$T/log.txt" | cut -c1-200; rm -rf "$T"; du -sh "$G" | cut -f1
