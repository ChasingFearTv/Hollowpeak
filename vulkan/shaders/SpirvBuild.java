import java.nio.*; import java.nio.file.*; import java.util.*; import java.util.regex.*;
import org.lwjgl.system.*; import static org.lwjgl.util.shaderc.Shaderc.*;
/** Compiles the game's own GLSL programs to SPIR-V. The sources stay as they are; only what Vulkan spells differently is rewritten here.
 *  Everything lives in one descriptor set: frame data at 0, the program's loose uniforms at 1, storage buffer n at 10 + n, storage image n at 30 + n, sampler n at 40 + n.
 *  Arguments: folder with the shaders, folder for the results, list of programs. */
public class SpirvBuild {
    static Path dir; static final Pattern LOOSE = Pattern.compile("(?<![)\\w] )(?<![)\\w])uniform\\s+(int|uint|bool|float|vec[234]|ivec[234]|uvec[234]|mat[34])\\s+([^;]+);");
    static final Pattern LAYOUT = Pattern.compile("layout\\s*\\(([^)]*binding\\s*=\\s*\\d+[^)]*)\\)\\s*((?:readonly |writeonly |coherent |restrict )*)(uniform|buffer)\\s+((?:readonly |writeonly )*)(\\w+)");
    static void include(String f, StringBuilder b, Set<String> seen) throws Exception { if (!seen.add(f)) return; for (String l : Files.readAllLines(dir.resolve(f))) { String t = l.trim(); if (t.startsWith("#include")) include(t.substring(t.indexOf('"') + 1, t.lastIndexOf('"')), b, seen); else b.append(l).append('\n'); } }
    static String noComments(String s) { return s.replaceAll("(?s)/\\*.*?\\*/", " ").replaceAll("//[^\n]*", ""); }
    public static void main(String[] a) throws Exception {
        dir = Path.of(a[0]); Path out = Path.of(a[1]); Files.createDirectories(out); int bad = 0, n = 0; StringBuilder man = new StringBuilder(); long c = shaderc_compiler_initialize();
        for (String line : Files.readAllLines(Path.of(a[2]))) { if (line.isBlank()) continue; String[] p = line.split("\\|", -1); String defs = p[0].trim(); String[] files = p[1].trim().split("\\s+"); n++; boolean ok = true;
            LinkedHashMap<String, String> loose = new LinkedHashMap<>(); String[] src = new String[files.length];
            for (int i = 0; i < files.length; i++) { StringBuilder b = new StringBuilder(); include(files[i], b, new HashSet<>()); String s = noComments(b.toString()); Matcher m = LOOSE.matcher(s); StringBuilder r = new StringBuilder();
                while (m.find()) { for (String v : m.group(2).split(",")) { v = v.trim(); String t = m.group(1) + " " + v; String nm = v.replaceAll("\\[.*", ""); String old = loose.put(nm, t); if (old != null && !old.equals(t)) throw new Exception("uniform " + nm + " differs"); } m.appendReplacement(r, ""); } m.appendTail(r); src[i] = r.toString(); }
            StringBuilder blk = new StringBuilder(); if (!loose.isEmpty()) { blk.append("layout(std140, set = 0, binding = 1) uniform Loose_ { "); for (String t : loose.values()) blk.append(t).append("; "); blk.append("};\n"); }
            String name = files[0].replaceAll("\\..*", "") + (files.length > 1 ? "+" + files[1].replaceAll("\\..*", "") : "") + (defs.isEmpty() ? "" : "." + defs.replace(' ', '_'));
            for (int i = 0; i < files.length; i++) { String s = src[i], ext = files[i].substring(files[i].lastIndexOf('.') + 1); int kind = ext.equals("vert") ? shaderc_vertex_shader : ext.equals("frag") ? shaderc_fragment_shader : shaderc_compute_shader;
                Matcher m = LAYOUT.matcher(s); StringBuilder r = new StringBuilder(); while (m.find()) { String t = m.group(5); int base = m.group(3).equals("buffer") ? 10 : t.matches("[iu]?image.*") ? 30 : t.matches("[iu]?sampler.*") ? 40 : 0; Matcher b = Pattern.compile("binding\\s*=\\s*(\\d+)").matcher(m.group(1)); b.find(); String q = b.replaceFirst("binding = " + (base + Integer.parseInt(b.group(1)))); m.appendReplacement(r, Matcher.quoteReplacement("layout(set = 0, " + q + ") " + m.group(2) + m.group(3) + " " + m.group(4) + t)); } m.appendTail(r);
                s = r.toString().replaceAll("\\bgl_VertexID\\b", "gl_VertexIndex").replaceAll("\\bgl_InstanceID\\b", "(gl_InstanceIndex - gl_BaseInstance)");
                StringBuilder h = new StringBuilder("#version 460 core\n#define VULKAN_BACKEND 1\n"); for (String d : defs.split(" ")) if (!d.isBlank()) h.append("#define ").append(d.replace('=', ' ')).append('\n');
                // hidden body parts are moved to "not a number": without this mode a Vulkan compiler may assume that never happens, and shows them
                if (s.contains("0x7fc00000") || s.contains("isnan")) h.append("#extension GL_EXT_spirv_intrinsics : require\nspirv_execution_mode(extensions = [\"SPV_KHR_float_controls\"], capabilities = [4466], 4461, 32);\n"); // SignedZeroInfNanPreserve
                s = h.append(blk).append(s).toString(); Files.writeString(out.resolve(name + "." + ext + ".glsl"), s);
                long o = shaderc_compile_options_initialize(); shaderc_compile_options_set_target_env(o, shaderc_target_env_vulkan, shaderc_env_version_vulkan_1_3); shaderc_compile_options_set_auto_map_locations(o, true); shaderc_compile_options_set_optimization_level(o, shaderc_optimization_level_performance); shaderc_compile_options_set_generate_debug_info(o);
                ByteBuffer sb = MemoryUtil.memUTF8(s, false); long res = shaderc_compile_into_spv(c, sb, kind, MemoryUtil.memUTF8(name), MemoryUtil.memUTF8("main"), o);
                if (shaderc_result_get_compilation_status(res) != 0) { ok = false; System.out.println("FAIL " + name + "." + ext + "\n" + shaderc_result_get_error_message(res).lines().limit(8).reduce("", (x, y) -> x + "    " + y + "\n")); }
                else { ByteBuffer sp = shaderc_result_get_bytes(res); byte[] by = new byte[sp.remaining()]; sp.get(by); Files.write(out.resolve(name + "." + ext + ".spv"), by); } shaderc_result_release(res); }
            man.append(defs).append('|').append(String.join(" ", files)).append('|').append(name).append('|').append(String.join(";", loose.values())).append('\n'); if (ok) System.out.println("ok   " + name + "  loose: " + loose.size()); else bad++; }
        Files.writeString(out.resolve("programs.txt"), man); System.out.println((n - bad) + " of " + n + " programs compile for Vulkan");
    }
}
