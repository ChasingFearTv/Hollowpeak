package engine.gfx;
import java.lang.foreign.*; import java.lang.invoke.*; import java.nio.*; import java.nio.file.*; import java.util.*;
import static java.lang.foreign.ValueLayout.*;

/** The Rust library that draws with Vulkan (see the vulkan folder). Only Gl and Window use this. */
final class Vk {
    private Vk() { }
    private static final Linker LINK = Linker.nativeLinker(); private static final SymbolLookup LIB = SymbolLookup.libraryLookup(Path.of(System.getProperty("engine.vulkan", "hpvulkan.dll")).toAbsolutePath(), Arena.global());
    private static MethodHandle fn(String n, MemoryLayout r, MemoryLayout... a) { return LINK.downcallHandle(LIB.find(n).orElseThrow(() -> new UnsatisfiedLinkError(n)), r == null ? FunctionDescriptor.ofVoid(a) : FunctionDescriptor.of(r, a)); }
    /** May read Java arrays in place. The library copies them before it returns. */ private static MethodHandle heap(String n, MemoryLayout r, MemoryLayout... a) { return LINK.downcallHandle(LIB.find(n).orElseThrow(() -> new UnsatisfiedLinkError(n)), r == null ? FunctionDescriptor.ofVoid(a) : FunctionDescriptor.of(r, a), Linker.Option.critical(true)); }
    private static final OfInt I = JAVA_INT; private static final OfLong L = JAVA_LONG; private static final OfFloat F = JAVA_FLOAT; private static final AddressLayout P = ADDRESS;
    static final MethodHandle START = fn("vk_start", I, L, I, I, P, P, I), STOP = fn("vk_stop", null), ABOUT = fn("vk_about", null, I, P, I), NUMBER = fn("vk_number", L, I), SWAP = fn("vk_swap", null), VSYNC = fn("vk_vsync", null, I), HIDE = fn("vk_hide", null), UNIT = fn("vk_unit", I, I), TEXTURE_SIZE = fn("vk_texture_size", I, I, I), FINISH = fn("vk_finish", null), BARRIER = fn("vk_barrier", null),
        PROGRAM = fn("vk_program", I, P, I), USE = fn("vk_use", null, I), UNIFORM = heap("vk_uniform", null, I, I, I, P),
        BUFFER = fn("vk_buffer", I), BUFFER_STORAGE = heap("vk_buffer_storage", I, I, L, P, I), BUFFER_MAP = fn("vk_buffer_map", L, I), BUFFER_PUT = heap("vk_buffer_put", null, I, L, L, P), BUFFER_COPY = fn("vk_buffer_copy", null, I, I, L, L, L), BUFFER_CLEAR = fn("vk_buffer_clear", null, I, L, L), BUFFER_DELETE = fn("vk_buffer_delete", null, I), BIND_BUFFER = fn("vk_bind_buffer", null, I, I, I, L, L),
        TEXTURE = fn("vk_texture", I, I), TEXTURE_STORAGE = fn("vk_texture_storage", null, I, I, I, I, I, I, I), TEXTURE_PARAM = fn("vk_texture_param", null, I, I, F), TEXTURE_PUT = heap("vk_texture_put", null, I, I, I, I, I, I, I, I, I, I, I, P), TEXTURE_CLEAR = heap("vk_texture_clear", null, I, I, I, I, P), TEXTURE_MIPS = fn("vk_texture_mips", null, I), TEXTURE_COPY = fn("vk_texture_copy", null, I, I, I, I), TEXTURE_READ = fn("vk_texture_read", null, I, P), TEXTURE_DELETE = fn("vk_texture_delete", null, I), BIND_TEXTURE = fn("vk_bind_texture", null, I, I), BIND_IMAGE = fn("vk_bind_image", null, I, I, I),
        TARGET = fn("vk_target", I), TARGET_PART = fn("vk_target_part", null, I, I, I, I), TARGET_DELETE = fn("vk_target_delete", null, I), BIND_TARGET = fn("vk_bind_target", null, I), CLEAR = fn("vk_clear", null, I, I, F, F, F, F, F), RESOLVE = fn("vk_resolve", null, I, I), VIEWPORT = fn("vk_viewport", null, I, I, I, I), ENABLE = fn("vk_enable", null, I, I), DEPTH = fn("vk_depth", null, I, I), OFFSET = fn("vk_offset", null, F, F), BLEND = fn("vk_blend", null, I, I, I, I),
        DISPATCH = fn("vk_dispatch", null, I, I, I), DRAW = fn("vk_draw", null, I, I), DRAW_MANY = fn("vk_draw_many", null, I, L, L, I, I), FENCE = fn("vk_fence", L), WAIT = fn("vk_wait", I, L, I, L), STAMP = fn("vk_stamp", null, I), STAMP_READY = fn("vk_stamp_ready", I, I), STAMP_VALUE = fn("vk_stamp_value", L, I);
    static final MemorySegment NONE = MemorySegment.NULL;
    static RuntimeException bad(Throwable t) { if (t instanceof Error e) throw e; return t instanceof RuntimeException r ? r : new RuntimeException(t); }
    static MemorySegment of(ByteBuffer b) { return b == null ? NONE : MemorySegment.ofBuffer(b); }

    static Path spirv() { return Path.of(System.getProperty("engine.spirv", "spirv")).toAbsolutePath(); }
    static void start(long hwnd, int w, int h) { try (Arena a = Arena.ofConfined()) { MemorySegment why = a.allocate(1024); if ((int) START.invokeExact(hwnd, w, h, a.allocateFrom(spirv().toString()), why, 1024) != 0) throw new RuntimeException("Vulkan could not be started: " + why.getString(0)); names(); } catch (Throwable t) { throw bad(t); } }
    static String about(int what) { try (Arena a = Arena.ofConfined()) { MemorySegment s = a.allocate(512); ABOUT.invokeExact(what, s, 512); return s.getString(0); } catch (Throwable t) { throw bad(t); } }

    // ---- programs: which compiled shaders belong to a request, and where each loose uniform lives (std140)
    private record Known(String name, Map<String, Integer> at) { } private static final Map<String, Known> KNOWN = new HashMap<>(); private static final List<Map<String, Integer>> LOC = new ArrayList<>();
    private static void names() throws java.io.IOException {
        for (String l : Files.readAllLines(spirv().resolve("programs.txt"))) { String[] p = l.split("\\|", -1); Map<String, Integer> m = new HashMap<>(); int o = 0;
            for (String u : p[3].split(";")) { if (u.isBlank()) continue; String[] w = u.trim().split("\\s+", 2); String n = w[1].replaceAll("\\s", ""); int many = 0; if (n.endsWith("]")) { many = Integer.parseInt(n.substring(n.indexOf('[') + 1, n.length() - 1)); n = n.substring(0, n.indexOf('[')); }
                int size = switch (w[0]) { case "int", "uint", "bool", "float" -> 4; case "vec2", "ivec2", "uvec2" -> 8; case "vec3", "ivec3", "uvec3" -> 12; case "vec4", "ivec4", "uvec4" -> 16; default -> throw new IllegalStateException(u); }, al = many > 0 ? 16 : size == 12 ? 16 : size;
                o = (o + al - 1) / al * al; m.put(n, o); for (int i = 0; i < many; i++) m.put(n + "[" + i + "]", o + i * 16); o += many > 0 ? many * 16 : size; }
            if (o > 1024) throw new IllegalStateException(p[2] + " has too many uniforms"); KNOWN.put(p[0] + "|" + p[1], new Known(p[2], m)); }
    }
    static int program(String defs, String[] files) { Known k = KNOWN.get(defs + "|" + String.join(" ", files)); if (k == null) { engine.core.Log.error("no compiled shaders for " + String.join("+", files) + " [" + defs + "]", null); return 0; }
        try (Arena a = Arena.ofConfined()) { int id = (int) PROGRAM.invokeExact(a.allocateFrom(k.name), files.length == 1 ? 1 : 0); while (LOC.size() <= id) LOC.add(null); LOC.set(id, k.at); return id; } catch (Throwable t) { throw bad(t); } }
    static int at(int p, String n) { Map<String, Integer> m = p < LOC.size() ? LOC.get(p) : null; return m == null ? -1 : m.getOrDefault(n, -1); }
}
