"""Builds what the game needs beside its Java code: the Rust core, the Vulkan renderer and the compiled shaders.

    python tools/native_build.py <folder>

puts hpcore.dll, hpvulkan.dll and spirv/ into that folder. package.sh and tools/windows_release.py use it, on a PC and on the build machine alike.
Needs Rust and JDK 25 (JAVA_HOME). The shader compiler comes from the Gradle cache, or from Maven Central, and only with the known checksum.
"""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
LWJGL = "3.4.3"
JARS = {
    f"lwjgl/{LWJGL}/lwjgl-{LWJGL}.jar": "46eeca5471833c3cf5da3c1da015b41e3bb3eb16dd3da03f366886da10096751",
    f"lwjgl/{LWJGL}/lwjgl-{LWJGL}-natives-windows.jar": "19949bca7b780f55e5d2db12ac061a7657a4c1b7c860c30607f5406e7017aa2b",
    f"lwjgl-shaderc/{LWJGL}/lwjgl-shaderc-{LWJGL}.jar": "82c7b5270d2c78458f5720c639459710c8f086ca050eea9ab0c44256fee7a626",
    f"lwjgl-shaderc/{LWJGL}/lwjgl-shaderc-{LWJGL}-natives-windows.jar": "e8e631d007b36edf1440cb4d42654a9b5c03bcb91b9c333c6a81ec6a3911f8bc",
}


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def compiler(folder):
    """The jars of the shader compiler."""
    cache = Path.home() / ".gradle/caches/modules-2/files-2.1/org.lwjgl"
    found = []
    for name, want in JARS.items():
        module, version, file = name.split("/")
        near = [f for f in (cache / module / version).glob("*/" + file) if digest(f) == want]
        if near:
            found.append(near[0])
            continue
        folder.mkdir(parents=True, exist_ok=True)
        dest = folder / file
        if not dest.exists() or digest(dest) != want:
            print("Fetching", file, flush=True)
            with urllib.request.urlopen("https://repo1.maven.org/maven2/org/lwjgl/" + name, timeout=120) as r:
                dest.write_bytes(r.read())
        if digest(dest) != want:
            dest.unlink()
            raise ValueError("Wrong checksum: " + file)
        found.append(dest)
    return found


def cargo():
    here = shutil.which("cargo") or Path.home() / ".cargo/bin/cargo.exe"
    if not Path(here).exists():
        raise SystemExit("Rust is missing. Install it from https://rustup.rs")
    return str(here)


def native(out):
    java = Path(os.environ["JAVA_HOME"]) / "bin"
    # a PC that has built this before needs no network
    far = [] if os.environ.get("CI") else ["--offline"]
    env = dict(os.environ, PATH=str(Path(cargo()).parent) + os.pathsep + os.environ["PATH"])
    for crate in ("core", "vulkan"):
        subprocess.run([cargo(), "build", "--release", "--locked", *far], cwd=ROOT / crate, env=env, check=True)
    tool = ROOT / "vulkan/target/tool"
    tool.mkdir(parents=True, exist_ok=True)
    jars = ";".join(map(str, compiler(ROOT / "vulkan/target/jars")))
    subprocess.run([java / "javac.exe", "-cp", jars, "-d", tool, ROOT / "vulkan/shaders/SpirvBuild.java"], check=True)
    out.mkdir(parents=True, exist_ok=True)
    spirv = out / "spirv"
    if spirv.exists():
        shutil.rmtree(spirv)
    spirv.mkdir()
    said = subprocess.run([java / "java.exe", "--enable-native-access=ALL-UNNAMED", "-cp", f"{jars};{tool}", "SpirvBuild",
                    ROOT / "res/shaders", spirv, ROOT / "vulkan/shaders/programs.txt"], stdout=subprocess.PIPE, text=True, check=True).stdout
    done = re.search(r"(\d+) of (\d+) programs compile", said)
    if not done or done[1] != done[2]:
        raise SystemExit("Shaders do not compile for Vulkan:\n" + said)
    for f in spirv.glob("*.glsl"):  # only for reading
        f.unlink()
    shutil.copyfile(ROOT / "vulkan/shaders/pipelines.txt", spirv / "pipelines.txt")
    shutil.copyfile(ROOT / "core/target/release/hpcore.dll", out / "hpcore.dll")
    shutil.copyfile(ROOT / "vulkan/target/release/hpvulkan.dll", out / "hpvulkan.dll")
    print("Native parts:", sum(f.stat().st_size for f in out.rglob("*") if f.is_file()), "bytes", flush=True)


if __name__ == "__main__":
    native(Path(sys.argv[1]).resolve())
