"""Compiles the game's own GLSL programs to SPIR-V for Vulkan, with Google's shaderc and without Java.

    python tools/shaders.py [folder for the results, default vulkan/spirv]

The sources in res/shaders stay as they are; only what Vulkan spells differently is rewritten here. Everything lives in one descriptor set:
frame data at 0, the program's loose uniforms at 1, storage buffer n at 10 + n, storage image n at 30 + n, sampler n at 40 + n.
shaderc.dll comes out of LWJGL's archive, from the Gradle cache or from Maven Central, and only with the known checksum.
"""
import ctypes
import hashlib
from pathlib import Path
import re
import shutil
import sys
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parent.parent
JAR = "lwjgl-shaderc-3.4.3-natives-windows.jar"
WANT = "e8e631d007b36edf1440cb4d42654a9b5c03bcb91b9c333c6a81ec6a3911f8bc"
LOOSE = re.compile(r"(?<![)\w] )(?<![)\w])uniform\s+(int|uint|bool|float|vec[234]|ivec[234]|uvec[234]|mat[34])\s+([^;]+);", re.A)
LAYOUT = re.compile(r"layout\s*\(([^)]*binding\s*=\s*\d+[^)]*)\)\s*((?:readonly |writeonly |coherent |restrict )*)(uniform|buffer)\s+((?:readonly |writeonly )*)(\w+)", re.A)
KINDS = {"vert": 0, "frag": 1, "comp": 2}


def compiler():
    """The shaderc library."""
    tool = ROOT / "vulkan/target/tool"
    near = list((Path.home() / ".gradle/caches/modules-2/files-2.1/org.lwjgl/lwjgl-shaderc/3.4.3").glob("*/" + JAR)) + [tool / JAR]
    good = [f for f in near if f.is_file() and hashlib.sha256(f.read_bytes()).hexdigest() == WANT]
    tool.mkdir(parents=True, exist_ok=True)
    if not good:
        print("Fetching", JAR, flush=True)
        with urllib.request.urlopen("https://repo1.maven.org/maven2/org/lwjgl/lwjgl-shaderc/3.4.3/" + JAR, timeout=120) as r:
            data = r.read()
        if hashlib.sha256(data).hexdigest() != WANT:
            raise SystemExit("Wrong checksum: " + JAR)
        (tool / JAR).write_bytes(data)
        good = [tool / JAR]
    with zipfile.ZipFile(good[0]) as z:
        data = z.read("windows/x64/org/lwjgl/shaderc/shaderc.dll")
    dll = tool / "shaderc.dll"
    if not dll.is_file() or dll.read_bytes() != data:
        dll.write_bytes(data)
    return ctypes.CDLL(str(dll))


def include(folder, file, seen):
    if file in seen:
        return ""
    seen.add(file)
    out = []
    for line in (folder / file).read_text(encoding="utf8").splitlines():
        t = line.strip()
        out.append(include(folder, t[t.index('"') + 1:t.rindex('"')], seen) if t.startswith("#include") else line + "\n")
    return "".join(out)


def place(m):
    kind, access, name = m[3], m[4], m[5]
    base = 10 if kind == "buffer" else 30 if re.match(r"[iu]?image", name) else 40 if re.match(r"[iu]?sampler", name) else 0
    at = re.sub(r"binding\s*=\s*(\d+)", lambda b: f"binding = {base + int(b[1])}", m[1])
    return f"layout(set = 0, {at}) {m[2]}{kind} {access}{name}"


def build(source, out, programs):
    lib = compiler()
    p, s = ctypes.c_void_p, ctypes.c_char_p
    for name, back, args in [
            ("shaderc_compiler_initialize", p, []), ("shaderc_compile_options_initialize", p, []),
            ("shaderc_compile_options_set_target_env", None, [p, ctypes.c_int, ctypes.c_uint32]),
            ("shaderc_compile_options_set_auto_map_locations", None, [p, ctypes.c_bool]),
            ("shaderc_compile_options_set_optimization_level", None, [p, ctypes.c_int]),
            ("shaderc_compile_options_set_generate_debug_info", None, [p]), ("shaderc_compile_options_release", None, [p]),
            ("shaderc_compile_into_spv", p, [p, s, ctypes.c_size_t, ctypes.c_int, s, s, p]),
            ("shaderc_result_get_compilation_status", ctypes.c_int, [p]), ("shaderc_result_get_error_message", s, [p]),
            ("shaderc_result_get_length", ctypes.c_size_t, [p]), ("shaderc_result_get_bytes", p, [p]), ("shaderc_result_release", None, [p])]:
        f = getattr(lib, name)
        f.restype, f.argtypes = back, args
    c = lib.shaderc_compiler_initialize()
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    listed, bad, n = [], 0, 0
    for line in programs.read_text(encoding="utf8").splitlines():
        if not line.strip():
            continue
        defs, files = [q.strip() for q in line.split("|")[:2]]
        files, n = files.split(), n + 1
        loose, src = {}, []

        def take(m):
            for v in m[2].split(","):
                v = v.strip()
                name, t = re.sub(r"\[.*", "", v), f"{m[1]} {v}"
                if loose.setdefault(name, t) != t:
                    raise SystemExit(f"uniform {name} differs")
            return ""
        for f in files:
            text = include(source, f, set())
            text = re.sub(r"//[^\n]*", "", re.sub(r"/\*.*?\*/", " ", text, flags=re.S))
            src.append(LOOSE.sub(take, text))
        block = "layout(std140, set = 0, binding = 1) uniform Loose_ { " + "".join(t + "; " for t in loose.values()) + "};\n" if loose else ""
        name = "+".join(f.split(".")[0] for f in files) + ("." + defs.replace(" ", "_") if defs else "")
        for f, text in zip(files, src):
            ext = f.rsplit(".", 1)[1]
            text = LAYOUT.sub(place, text)
            text = re.sub(r"\bgl_VertexID\b", "gl_VertexIndex", text)
            text = re.sub(r"\bgl_InstanceID\b", "(gl_InstanceIndex - gl_BaseInstance)", text)
            head = "#version 460 core\n#define VULKAN_BACKEND 1\n" + "".join(f"#define {d.replace('=', ' ')}\n" for d in defs.split())
            # hidden body parts are moved to "not a number": without this mode (SignedZeroInfNanPreserve) a Vulkan compiler may assume
            # that never happens, and shows them
            if "0x7fc00000" in text or "isnan" in text:
                head += ('#extension GL_EXT_spirv_intrinsics : require\nspirv_execution_mode(extensions = ["SPV_KHR_float_controls"], '
                         "capabilities = [4466], 4461, 32);\n")
            code = (head + block + text).encode("utf8")
            o = lib.shaderc_compile_options_initialize()
            lib.shaderc_compile_options_set_target_env(o, 0, 1 << 22 | 3 << 12)  # Vulkan 1.3
            lib.shaderc_compile_options_set_auto_map_locations(o, True)
            lib.shaderc_compile_options_set_optimization_level(o, 2)  # performance
            lib.shaderc_compile_options_set_generate_debug_info(o)
            r = lib.shaderc_compile_into_spv(c, code, len(code), KINDS[ext], name.encode(), b"main", o)
            if lib.shaderc_result_get_compilation_status(r):
                bad += 1
                print(f"FAIL {name}.{ext}\n" + lib.shaderc_result_get_error_message(r).decode("utf8", "replace")[:1500])
            else:
                (out / f"{name}.{ext}.spv").write_bytes(ctypes.string_at(lib.shaderc_result_get_bytes(r), lib.shaderc_result_get_length(r)))
            lib.shaderc_result_release(r)
            lib.shaderc_compile_options_release(o)
        listed.append(f"{defs}|{' '.join(files)}|{name}|{';'.join(loose.values())}\n")
    (out / "programs.txt").write_text("".join(listed), encoding="utf8", newline="\n")
    shutil.copyfile(ROOT / "vulkan/shaders/pipelines.txt", out / "pipelines.txt")
    if bad:
        raise SystemExit(f"{bad} shaders do not compile for Vulkan")
    print(n, "programs compiled for Vulkan", flush=True)


if __name__ == "__main__":
    build(ROOT / "res/shaders", Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "vulkan/spirv").resolve(), ROOT / "vulkan/shaders/programs.txt")
