"""Build the same Windows ZIP locally and in CI: the Rust game with everything it needs, and no Java. Run from the repository root with Rust."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import zipfile

import shaders

LIMIT = 2**31  # GitHub requires release assets smaller than 2 GiB.
EXCLUDE = {"art/CHATGPT LIST.txt", "art/EFFECTS LIST.txt", "art/music/MUSIC LIST.txt",
           "res/sounds/tune_town.2.qoa"}  # retired track
# Versions up to 1.0.6 ran on Java and refuse an update without these files. They are never used: once the new game has started, it
# replaces itself without them. Drop them when nobody can have such an old version any more.
STAND_INS = ("app/hollowpeak.jar", "runtime/bin/server/jvm.dll")


def run(*args, **more):
    subprocess.run([str(a) for a in args], check=True, **more)


def git(*args):
    return subprocess.check_output(["git", "-c", "core.quotePath=false", *args]).decode("utf8")


def digest(file):
    with file.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def inputs():
    return [name for name in git("ls-files", "-z", "--", "art", "res").split("\0")
            if name and name not in EXCLUDE and not name.startswith("art/reference/")]


def compiled():
    """LFS files that the compiler puts into the program, like the sounds of the weather. They are not copied into the package."""
    return [name for name in git("lfs", "ls-files", "--name-only").splitlines() if name.startswith(("game/", "core/", "vulkan/"))]


def assets(paths, previous):
    # Reuse only LFS objects whose bytes match the current commit. Download changed objects.
    wanted = set(paths)
    objects = {line[67:]:line[:64] for line in git("lfs", "ls-files", "--long").splitlines()
               if line[67:] in wanted}
    missing = []
    if previous:
        with zipfile.ZipFile(previous) as source:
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
        for name in ["Hollowpeak.exe", "glfw.dll", "OpenAL.dll", "app/res/version.txt", "app/Hollowpeak.cfg",
                     "app/spirv/programs.txt", "app/spirv/pipelines.txt", *STAND_INS]:
            if not z.getinfo("Hollowpeak/"+name).file_size:
                raise ValueError("Empty file: " + name)
    print(dest, dest.stat().st_size, digest(dest), flush=True)


def cargo(target, *more):
    """Builds the game and returns the program."""
    here = shutil.which("cargo") or Path.home() / ".cargo/bin/cargo.exe"
    if not Path(here).exists():
        raise SystemExit("Rust is missing. Install it from https://rustup.rs")
    # a PC that has built this before needs no network
    far = [] if os.environ.get("CI") else ["--offline"]
    run(here, "build", "--release", "--locked", *far, "--bin", "hollowpeak", "--target-dir", target, *more, cwd="game")
    return target / "release/hollowpeak.exe"


def libraries(game):
    """The window and sound libraries out of the archives in lib."""
    for jar in Path("lib").glob("*natives*.jar"):
        with zipfile.ZipFile(jar) as z:
            for name in z.namelist():
                if name.endswith(("/glfw.dll", "/OpenAL.dll")):
                    (game / name.split("/")[-1]).write_bytes(z.read(name))


def build(out, version, previous):
    if not re.fullmatch(r"\d{1,9}\.\d{1,9}\.\d{1,9}", version):
        raise ValueError("Expected major.minor.patch")
    out.mkdir(parents=True)
    game = out / "Hollowpeak"
    app = game / "app"
    paths = inputs()
    assets(paths + compiled(), previous)
    app.mkdir(parents=True)
    target = Path("game/target").resolve()
    tests = out / "checks.exe"
    stamp = Path("res/version.txt")
    before = stamp.read_bytes()
    stamp.write_text(version + "\n", encoding="ascii")  # Windows shows it in the properties of the program
    try:
        shutil.copyfile(cargo(target, "--features", "tests"), tests)
        shutil.copyfile(cargo(target), game / "Hollowpeak.exe")
        if b"VCRUNTIME140" in (game / "Hollowpeak.exe").read_bytes():
            raise SystemExit("The game needs the Microsoft C runtime, see game/.cargo/config.toml")
    finally:
        stamp.write_bytes(before)
    libraries(game)
    for name in ("glfw.dll", "OpenAL.dll"):
        shutil.copyfile(game / name, out / name)
    for name in paths:
        (app/name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(name, app/name)
    (app/"res/version.txt").write_text(version + "\n", encoding="ascii")
    (app/"Hollowpeak.cfg").write_text("# Settings of the program, one name=value in each line\n", encoding="ascii")
    for name in STAND_INS:
        (game/name).parent.mkdir(parents=True, exist_ok=True)
        (game/name).write_text("Not used. Hollowpeak runs without Java; older versions look for this file before they update.\n", encoding="ascii")
    shaders.build(Path("res/shaders").resolve(), app/"spirv", Path("vulkan/shaders/programs.txt").resolve())
    for name in ("package/Hollowpeak Safe Mode.cmd", "docs/UPDATE.md"):
        shutil.copyfile(name, game/Path(name).name)
    (game/"CREDITS.txt").write_bytes(Path("package/CREDITS.txt").read_bytes() + b"\n" +
                                   b"".join(Path("res/sounds/CREDITS.txt").read_bytes().splitlines(True)[2:]))
    # The checks run on the files of the package. The last two also bake the pictures and models of the gear into it.
    made = app / "made"
    made.mkdir()
    home = out / "home"
    for check, *args in (["StartupCheck"], ["StoryCheck"], ["LauncherCheck"], ["InstallerCheck"], ["MaterialCheck", made], ["GripCheck", made]):
        print("Check:", check, flush=True)
        run(tests, f"-Dengine.res={app/'res'}", f"-Dengine.art={app/'art'}", f"-Dhp.home={home}", "--run", check, *args)
    archive(game, out/f"Hollowpeak-Windows-{version}.zip")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--version", default=Path("res/version.txt").read_text().strip())
    parser.add_argument("--previous", type=Path, help="Verified prior release ZIP, whose unchanged assets are reused")
    args = parser.parse_args()
    build(args.output.resolve(), args.version, args.previous)
