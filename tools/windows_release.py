"""Build the same Windows ZIP locally and in CI. Run from the repository root with JDK 25."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import zipfile

from native_build import native

LIMIT = 2**31  # GitHub requires release assets smaller than 2 GiB.
EXCLUDE = {"art/CHATGPT LIST.txt", "art/EFFECTS LIST.txt", "art/music/MUSIC LIST.txt",
           "res/sounds/tune_town.2.qoa"}  # retired track


def run(*args):
    subprocess.run(args, check=True)


def git(*args):
    return subprocess.check_output(["git", "-c", "core.quotePath=false", *args]).decode("utf8")


def digest(file):
    with file.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def inputs():
    return [name for name in git("ls-files", "-z", "--", "art", "res").split("\0")
            if name and name not in EXCLUDE and not name.startswith("art/reference/")]


def assets(paths, previous, made):
    # Reuse only LFS objects whose bytes match the current commit. Download changed objects.
    wanted = set(paths)
    objects = {line[67:]:line[:64] for line in git("lfs", "ls-files", "--long").splitlines()
               if line[67:] in wanted}
    missing = []
    if previous:
        with zipfile.ZipFile(previous) as source:
            for name in source.namelist():
                # Paint caches contain atlas tiles at the old sizes. Bake them from
                # this revision during the UV audit instead of shipping stale data.
                if name.startswith("Hollowpeak/app/made/paint_"):
                    continue
                if re.fullmatch(r"Hollowpeak/app/made/[A-Za-z0-9_.-]+\.bin", name):
                    with source.open(name) as src, (made / Path(name).name).open("wb") as dst:
                        shutil.copyfileobj(src, dst)
            for name, oid in objects.items():
                file = Path(name)
                if digest(file) == oid:
                    continue
                entry = "Hollowpeak/app/" + name
                if entry in source.NameToInfo:
                    data = source.read(entry)
                    if hashlib.sha256(data).hexdigest() == oid:
                        file.write_bytes(data)
                        continue
                missing.append(name)
    else:
        missing = [name for name, oid in objects.items() if digest(Path(name)) != oid]
    if missing:
        print("Fetching missing game assets:", len(missing), flush=True)
        for i in range(0, len(missing), 40):
            run("git", "lfs", "pull", "--include=" + ",".join(missing[i:i+40]))
    for name in paths:
        file = Path(name)
        if name in objects and digest(file) != objects[name]:
            raise ValueError("Wrong LFS contents: " + name)
        with file.open("rb") as stream:
            if stream.read(64).startswith(b"version https://git-lfs.github.com/spec/"):
                raise ValueError("LFS pointer in game files: " + name)


def archive(folder, dest):
    # Only generated caches are optional. Reserve space for the central directory.
    files = sorted(f for f in folder.rglob("*") if f.is_file())
    caches = [f for f in files if f.parent == folder/"app/made"]
    with zipfile.ZipFile(dest, "x", zipfile.ZIP_DEFLATED, compresslevel=5) as out:
        for f in files:
            if f.parent != folder/"app/made":
                out.write(f, f.relative_to(folder.parent).as_posix())
        for f in sorted(caches, key=lambda f: (f.name.startswith("model_"), f.name)):
            if out.fp.tell() + f.stat().st_size < LIMIT - 4*1024*1024:
                out.write(f, f.relative_to(folder.parent).as_posix())
    if dest.stat().st_size >= LIMIT:
        raise ValueError("Required files exceed the GitHub release limit")
    with zipfile.ZipFile(dest) as z:
        if z.testzip() is not None:
            raise ValueError("ZIP integrity check failed")
        for name in ["Hollowpeak.exe", "app/hollowpeak.jar", "runtime/bin/server/jvm.dll", "app/res/version.txt",
                     "app/native/hpcore.dll", "app/native/hpvulkan.dll", "app/native/spirv/programs.txt"]:
            if not z.getinfo("Hollowpeak/"+name).file_size:
                raise ValueError("Empty file: " + name)
    print(dest, dest.stat().st_size, digest(dest), flush=True)


def build(out, version, previous):
    if not re.fullmatch(r"\d{1,9}\.\d{1,9}\.\d{1,9}", version):
        raise ValueError("Expected major.minor.patch")
    java = Path(os.environ["JAVA_HOME"]) / "bin"
    work = out / "input"
    classes, tests, cache = out / "classes", out / "tests", out / "made"
    for d in (work, classes, tests, cache):
        d.mkdir(parents=True)
    paths = inputs()
    assets(paths, previous, cache)
    for folder, dest, cp in [("src", classes, "lib/*"), ("test", tests, f"{classes};lib/*")]:
        sources = list(Path(folder).rglob("*.java"))
        run(java/"javac.exe", "-encoding", "UTF-8", "-d", dest, "-cp", cp, *sources)
    run(java/"jar.exe", "--create", "--file", work/"hollowpeak.jar", "--main-class", "hp.Main", "-C", classes, ".")
    for lib in Path("lib").glob("*.jar"):
        shutil.copyfile(lib, work/lib.name)
    cmd = [java/"jpackage.exe", "--type", "app-image", "--name", "Hollowpeak", "--dest", out,
           "--input", work, "--main-jar", "hollowpeak.jar", "--main-class", "hp.Main",
           "--icon", "package/hollowpeak.ico", "--app-version", version, "--description", "Hollowpeak",
           "--add-modules", "java.base,java.desktop,java.management,jdk.unsupported,jdk.crypto.ec"]
    for opt in ["-Xmx8g", "-XX:+UseZGC", "--enable-native-access=ALL-UNNAMED",
                "-Dengine.res=$APPDIR/res", "-Dengine.art=$APPDIR/art", "-Dengine.made=$APPDIR/made",
                "-Dhp.core=$APPDIR/native/hpcore.dll", "-Dengine.vulkan=$APPDIR/native/hpvulkan.dll",
                "-Dengine.spirv=$APPDIR/native/spirv"]:
        cmd += ["--java-options", opt]
    run(*cmd)
    game = out / "Hollowpeak"
    app = game / "app"
    for name in paths:
        (app/name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(name, app/name)
    (app/"res/version.txt").write_text(version+"\n", encoding="ascii")
    cache.rename(app/"made")
    native(app/"native")
    run(java/"java.exe", "--enable-native-access=ALL-UNNAMED", "-cp", f"{app}/*;{tests}", "NativeCheck", app/"native")
    for name in ("package/Hollowpeak Safe Mode.cmd", "docs/UPDATE.md"):
        shutil.copyfile(name, game/Path(name).name)
    (game/"CREDITS.txt").write_bytes(Path("package/CREDITS.txt").read_bytes() + b"\n" +
                                   b"".join(Path("res/sounds/CREDITS.txt").read_bytes().splitlines(True)[2:]))
    for check in ("StartupCheck", "StoryCheck", "LauncherCheck", "InstallerCheck"):
        run(java/"java.exe", f"-Dengine.res={app/'res'}", "-cp", f"{app}/*;{tests}", "hp."+check)
    run(java/"java.exe", "-Xmx6g", "--enable-native-access=ALL-UNNAMED",
        f"-Dengine.art={app/'art'}", "-cp", f"{app}/*;{tests}", "engine.anim.MaterialCheck", app/"made")
    run(java/"java.exe", "-Xmx6g", "--enable-native-access=ALL-UNNAMED",
        f"-Dengine.art={app/'art'}", f"-Dengine.res={app/'res'}",
        "-cp", f"{app}/*;{tests}", "hp.GripCheck", app/"made")
    archive(game, out/f"Hollowpeak-Windows-{version}.zip")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--version", default=Path("res/version.txt").read_text().strip())
    parser.add_argument("--previous", type=Path, help="Verified prior release ZIP for cached assets")
    args = parser.parse_args()
    build(args.output.resolve(), args.version, args.previous)
