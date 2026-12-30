package engine.gfx;
import static engine.gfx.Gl.*;
import engine.core.Log; import java.io.*; import java.nio.*; import java.nio.file.*; import java.util.*;

/** Thin OpenGL 4.6 helpers: shader programs with #include and live reload, textures, framebuffers and pass timing. */
public final class Gpu {
    public static Path res = Path.of(System.getProperty("engine.res", "res"));
    // ---- programs
    public static final class Prog {
        final String defs; final String[] files; int id; final HashMap<String, Integer> loc = new HashMap<>(); long stamp;
        Prog(String d, String[] f) { defs = d; files = f; build(true); }
        void build(boolean must) {
            if (VULKAN) { if (id == 0) id = Gl.program(defs, files); if (id == 0 && must && !lenient) throw new RuntimeException("shader failed: " + String.join("+", files)); return; }
            int p = glCreateProgram(); boolean ok = true; List<Integer> sh = new ArrayList<>(); long st = 0;
            for (String f : files) { int type = f.endsWith(".vert") ? GL_VERTEX_SHADER : f.endsWith(".frag") ? GL_FRAGMENT_SHADER : GL_COMPUTE_SHADER, s = glCreateShader(type); ArrayList<String> names = new ArrayList<>(); long[] t = {0}; StringBuilder b = new StringBuilder("#version 460 core\n"); for (String d : defs.split(" ")) if (!d.isBlank()) b.append("#define ").append(d.replace('=', ' ')).append('\n'); include(f, b, new HashSet<>(), names, t); st = Math.max(st, t[0]);
                glShaderSource(s, b); glCompileShader(s); if (glGetShaderi(s, GL_COMPILE_STATUS) == 0) { ok = false; Log.error("shader " + f + " [" + defs + "] files " + names + "\n" + glGetShaderInfoLog(s), null); } glAttachShader(p, s); sh.add(s); }
            if (ok) { glLinkProgram(p); if (glGetProgrami(p, GL_LINK_STATUS) == 0) { ok = false; Log.error("link " + String.join("+", files) + " [" + defs + "]\n" + glGetProgramInfoLog(p), null); } } for (int s : sh) glDeleteShader(s); stamp = st;
            if (ok) { if (id != 0) glDeleteProgram(id); id = p; loc.clear(); } else { glDeleteProgram(p); if (must && !lenient) throw new RuntimeException("shader failed: " + String.join("+", files)); }
        }
        int at(String n) { return loc.computeIfAbsent(n, k -> glGetUniformLocation(id, k)); }
        public Prog use() { glUseProgram(id); return this; }
        public Prog i(String n, int v) { glProgramUniform1i(id, at(n), v); return this; }
        public Prog f(String n, double... v) { int l = at(n); if (v.length == 1) glProgramUniform1f(id, l, (float) v[0]); else if (v.length == 2) glProgramUniform2f(id, l, (float) v[0], (float) v[1]); else if (v.length == 3) glProgramUniform3f(id, l, (float) v[0], (float) v[1], (float) v[2]); else glProgramUniform4f(id, l, (float) v[0], (float) v[1], (float) v[2], (float) v[3]); return this; }
        public Prog fv4(String n, float[] v) { glProgramUniform4fv(id, at(n), v); return this; }
    }
    /** Report every broken shader instead of stopping at the first (used by the shader check). */ public static boolean lenient;
    private static final ArrayList<Prog> PROGS = new ArrayList<>();
    public static Prog prog(String defs, String... files) { Prog p = new Prog(defs, files); PROGS.add(p); return p; }
    /** Recompiles every program; a broken edit keeps the old version running. */
    public static void reload() { for (Prog p : PROGS) p.build(false); }
    private static void include(String f, StringBuilder b, Set<String> seen, List<String> names, long[] stamp) {
        if (!seen.add(f)) return; int n = names.size(); names.add(n + "=" + f); Path p = res.resolve("shaders").resolve(f);
        try { stamp[0] = Math.max(stamp[0], Files.getLastModifiedTime(p).toMillis()); b.append("#line 1 ").append(n).append('\n'); int ln = 0; for (String l : Files.readAllLines(p)) { ln++; String t = l.trim(); if (t.startsWith("#include")) { include(t.substring(t.indexOf('"') + 1, t.lastIndexOf('"')), b, seen, names, stamp); b.append("#line ").append(ln + 1).append(' ').append(n).append('\n'); } else b.append(l).append('\n'); } } catch (IOException e) { throw new RuntimeException("missing shader file " + p.toAbsolutePath(), e); }
    }
    // ---- objects
    public static int tex(int fmt, int w, int h, int levels, int filter, int wrap) { int t = glCreateTextures(GL_TEXTURE_2D); glTextureStorage2D(t, levels, fmt, w, h); param(t, filter, wrap, levels); return t; }
    /** Reads a PNG as RGBA; free it with memFree. */
    public static ByteBuffer picture(Path p) throws java.io.IOException { byte[] a = Files.readAllBytes(p); ByteBuffer in = org.lwjgl.system.MemoryUtil.memAlloc(a.length); in.put(a).flip(); int[] w = new int[1], h = new int[1], c = new int[1]; ByteBuffer o = org.lwjgl.stb.STBImage.stbi_load_from_memory(in, w, h, c, 4); org.lwjgl.system.MemoryUtil.memFree(in); if (o == null) throw new java.io.IOException(p + ": " + org.lwjgl.stb.STBImage.stbi_failure_reason()); return o; }
    public static int tex3(int target, int fmt, int w, int h, int d, int levels, int filter, int wrap) { int t = glCreateTextures(target); glTextureStorage3D(t, levels, fmt, w, h, d); param(t, filter, wrap, levels); return t; }
    static void param(int t, int filter, int wrap, int levels) { glTextureParameteri(t, GL_TEXTURE_MIN_FILTER, levels > 1 ? (filter == GL_LINEAR ? GL_LINEAR_MIPMAP_LINEAR : GL_NEAREST_MIPMAP_NEAREST) : filter); glTextureParameteri(t, GL_TEXTURE_MAG_FILTER, filter); glTextureParameteri(t, GL_TEXTURE_WRAP_S, wrap); glTextureParameteri(t, GL_TEXTURE_WRAP_T, wrap); glTextureParameteri(t, GL_TEXTURE_WRAP_R, wrap); }
    public static int fbo(int depth, int... col) { int f = glCreateFramebuffers(); int[] at = new int[col.length]; for (int i = 0; i < col.length; i++) { glNamedFramebufferTexture(f, GL_COLOR_ATTACHMENT0 + i, col[i], 0); at[i] = GL_COLOR_ATTACHMENT0 + i; } if (depth != 0) glNamedFramebufferTexture(f, GL_DEPTH_ATTACHMENT, depth, 0); if (col.length > 0) glNamedFramebufferDrawBuffers(f, at); else { glNamedFramebufferDrawBuffer(f, GL_NONE); glNamedFramebufferReadBuffer(f, GL_NONE); } int s = glCheckNamedFramebufferStatus(f, GL_FRAMEBUFFER); if (s != GL_FRAMEBUFFER_COMPLETE) throw new RuntimeException("framebuffer incomplete 0x" + Integer.toHexString(s)); return f; }
    public static int buffer(long bytes) { int b = glCreateBuffers(); glNamedBufferStorage(b, bytes, GL_DYNAMIC_STORAGE_BIT); return b; }
    /** Memory only the GPU touches, always in video memory. Fill it with put(). */
    public static int local(long bytes) { int b = glCreateBuffers(); glNamedBufferStorage(b, bytes, 0); return b; }
    public static void put(int buf, long at, int[] d) { if (d.length == 0) return; int t = glCreateBuffers(); glNamedBufferStorage(t, d, 0); glCopyNamedBufferSubData(t, buf, 0, at, d.length * 4L); glDeleteBuffers(t); }
    public static void dispatch(int w, int h) { glDispatchCompute((w + 7) / 8, (h + 7) / 8, 1); }

    /** Buffer rewritten every frame. Three persistently mapped copies, so the CPU never waits for the GPU. */
    public static final class Stream {
        public final int id; private final ByteBuffer map; private final long size; private final int pad; private int k; private static final int SLOTS = 6; private final long[] fence = new long[SLOTS];
        public Stream(long bytes) { pad = Math.max(glGetInteger(GL_SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT), 256); size = (bytes + pad - 1) / pad * pad; id = glCreateBuffers(); int fl = GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT; glNamedBufferStorage(id, size * SLOTS, fl); map = glMapNamedBufferRange(id, 0, size * SLOTS, fl); if(map==null)throw new IllegalStateException("Cannot allocate graphics upload buffer. Try Safe Mode."); }
        /** The next part to write to. Everything drawn from the part before must have been sent by now; a part the graphics card still reads is waited for, or pictures would show each other's things. */
        public ByteBuffer next() { if (fence[k] != 0) glDeleteSync(fence[k]); fence[k] = glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0); k = (k + 1) % SLOTS; if (fence[k] != 0) { while (glClientWaitSync(fence[k], GL_SYNC_FLUSH_COMMANDS_BIT, 100_000_000L) == GL_TIMEOUT_EXPIRED) { } glDeleteSync(fence[k]); fence[k] = 0; } ByteBuffer b = map.duplicate().order(ByteOrder.nativeOrder()); b.position((int) (k * size)).limit((int) ((k + 1) * size)); return b.slice().order(ByteOrder.nativeOrder()); }
        public void bind(int slot) { glBindBufferRange(GL_SHADER_STORAGE_BUFFER, slot, id, k * size, size); }
        public long offset() { return k * size; }
        public long capacity() { return size; }
    }

    // ---- GPU timing per pass
    private static final LinkedHashMap<String, int[]> Q = new LinkedHashMap<>(); private static final LinkedHashMap<String, Double> MS = new LinkedHashMap<>(); private static int tick; public static boolean timing = true; private static String open;
    public static void time(String n) { if (!timing) return; if (open != null) glQueryCounter(Q.get(open)[(tick & 3) * 2 + 1], GL_TIMESTAMP); open = n; if (n == null) return; int[] q = Q.computeIfAbsent(n, k -> { int[] a = new int[8]; glCreateQueries(GL_TIMESTAMP, a); for (int x : a) glQueryCounter(x, GL_TIMESTAMP); return a; }); glQueryCounter(q[(tick & 3) * 2], GL_TIMESTAMP); }
    public static void endFrame() { if (!timing) return; time(null); tick++; for (var e : Q.entrySet()) { int[] q = e.getValue(); int k = (tick & 3) * 2; if (glGetQueryObjecti(q[k + 1], GL_QUERY_RESULT_AVAILABLE) != 0) { double v = Math.max(0, (glGetQueryObjecti64(q[k + 1], GL_QUERY_RESULT) - glGetQueryObjecti64(q[k], GL_QUERY_RESULT)) / 1e6); MS.merge(e.getKey(), v, (a, b) -> a * .9 + b * .1); } } }
    public static Map<String, Double> timings() { return MS; }
}
