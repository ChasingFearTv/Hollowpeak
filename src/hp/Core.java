package hp;
import java.lang.foreign.*; import java.lang.invoke.*; import java.nio.file.*;
import static java.lang.foreign.ValueLayout.*;

/** The game's systems in Rust (see the core folder). Each replaces a piece of Java that stays beside it, gives exactly the same result
 * and is used whenever the library cannot be. -Dhp.core names the library, -Dhp.core=off plays without it. */
final class Core {
    private Core() { }
    private static final int VERSION = 6; private static MethodHandle land, noise, free, lattice, column, rules, rulesFree, mesher, mesherFree, cover, tile, start, mesh, sizes, take;
    /** Tests turn this off to compare with Java. */ static volatile boolean on; static final boolean THERE = load();
    private static final java.lang.ref.Cleaner DONE = java.lang.ref.Cleaner.create();
    private static boolean load() {
        String at = System.getProperty("hp.core", "hpcore.dll"); Path p = Path.of(at).toAbsolutePath(); if (at.equals("off") || !Files.isRegularFile(p)) return false;
        try {
            var lib = SymbolLookup.libraryLookup(p, Arena.global()); var l = Linker.nativeLinker(); int v = (int) l.downcallHandle(lib.find("hp_version").orElseThrow(), FunctionDescriptor.of(JAVA_INT)).invokeExact();
            if (v != VERSION) { engine.core.Log.info("the Rust library is version " + v + ", not " + VERSION + ": playing with Java"); return false; }
            // these read and write Java's arrays in place
            var in = Linker.Option.critical(true); AddressLayout P = ADDRESS; OfInt I = JAVA_INT;
            noise = l.downcallHandle(lib.find("hp_noise").orElseThrow(), FunctionDescriptor.of(P, P, P, P, P, I), in); free = l.downcallHandle(lib.find("hp_noise_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            lattice = l.downcallHandle(lib.find("hp_lattice").orElseThrow(), FunctionDescriptor.ofVoid(P, I, I, I, P, P, P, P), in);
            column = l.downcallHandle(lib.find("hp_column").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, I, I, I, I, I, I, I, P, P), in);
            rules = l.downcallHandle(lib.find("hp_rules").orElseThrow(), FunctionDescriptor.of(P, P, P, I), in); rulesFree = l.downcallHandle(lib.find("hp_rules_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            mesher = l.downcallHandle(lib.find("hp_mesher").orElseThrow(), FunctionDescriptor.of(P)); mesherFree = l.downcallHandle(lib.find("hp_mesher_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            cover = l.downcallHandle(lib.find("hp_mesh_cover").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P), in); tile = l.downcallHandle(lib.find("hp_mesh_tile").orElseThrow(), FunctionDescriptor.of(I, P, I, P, P, P, P, P, P, P), in); start = l.downcallHandle(lib.find("hp_mesh_start").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, I), in);
            // the long one: no access to Java's arrays, so nobody waits for it
            land = l.downcallHandle(lib.find("hp_land").orElseThrow(), FunctionDescriptor.of(I, P, P, I, P, P, P, I, P));
            mesh = l.downcallHandle(lib.find("hp_mesh").orElseThrow(), FunctionDescriptor.of(I, P, P, P, I, I, I, I));
            sizes = l.downcallHandle(lib.find("hp_mesh_sizes").orElseThrow(), FunctionDescriptor.ofVoid(P, P), in); take = l.downcallHandle(lib.find("hp_mesh_take").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, P), in);
            on = true; return true;
        } catch (Throwable t) { engine.core.Log.error("the Rust library cannot be used: playing with Java", t); return false; }
    }
    private static RuntimeException bad(Throwable t) { return t instanceof RuntimeException r ? r : new RuntimeException(t); }
    private static MemorySegment of(double[] a) { return MemorySegment.ofArray(a); }

    /** The noise of a world as Rust keeps it, given back when nobody holds the owner any more. */
    static MemorySegment noise(Noise owner, int[] p, double[] gx, double[] gy, int[] g3, int mix) {
        try { var s = (MemorySegment) noise.invokeExact(MemorySegment.ofArray(p), of(gx), of(gy), MemorySegment.ofArray(g3), mix); DONE.register(owner, () -> { try { free.invokeExact(s); } catch (Throwable t) { throw bad(t); } }); return s; } catch (Throwable t) { throw bad(t); }
    }
    static void lattice(Noise n, int x0, int z0, int ny, double[][] lat) { try { lattice.invokeExact(n.core(), x0, z0, ny, of(lat[0]), of(lat[1]), of(lat[2]), of(lat[3])); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(n); } }
    /** col: height, overhang, steepness, roughness, heart of the mountain, halls. mode: 1 caves reach the open, 2 they keep away from it. chasms: three numbers each. */
    static void column(Noise n, double[][] lat, double[] col, double[] chasms, int count, int x, int z, int ny, int yG, int mode, int hold, double[] raw, byte[] open) {
        try { column.invokeExact(n.core(), of(lat[0]), of(lat[1]), of(lat[2]), of(lat[3]), of(col), of(chasms), count, x, z, ny, yG, mode, hold, of(raw), MemorySegment.ofArray(open)); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(n); }
    }
    /** Numbers for each place that goes into Gen.lands, and for each that comes out. */ static final int LAND_IN = 3, LAND_OUT = 15;
    /** Works out the land at many places at once, for one thread at a time. */
    static final class Survey {
        private MemorySegment at = MemorySegment.NULL; private final int[] cells = new int[8];
        /** p: x, z and the sine of the climate for each place. False when Java has to do it. */
        boolean land(Gen.Shared s, double[] p, int n, double[] out) {
            double x0 = p[0], x1 = x0, z0 = p[1], z1 = z0; for (int i = 1; i < n; i++) { double x = p[i * LAND_IN], z = p[i * LAND_IN + 1]; x0 = Math.min(x0, x); x1 = Math.max(x1, x); z0 = Math.min(z0, z); z1 = Math.max(z1, z); }
            double[] kind = s.numbers, planet = s.planet.cells(x0, z0, x1, z1, cells); long a = 64, b = a + kind.length * 8L, c = b + planet.length * 8L, d = c + n * LAND_IN * 8L, size = d + n * LAND_OUT * 8L; if (at.byteSize() < size) at = Arena.ofAuto().allocate(size + size / 4, 64);
            MemorySegment.copy(cells, 0, at, JAVA_INT, 0, 8); MemorySegment.copy(kind, 0, at, JAVA_DOUBLE, a, kind.length); MemorySegment.copy(planet, 0, at, JAVA_DOUBLE, b, planet.length); MemorySegment.copy(p, 0, at, JAVA_DOUBLE, c, n * LAND_IN);
            try { if ((int) land.invokeExact(s.n.core(), at.asSlice(a), kind.length, at, at.asSlice(b), at.asSlice(c), n, at.asSlice(d)) != 1) return false; } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); }
            MemorySegment.copy(at, JAVA_DOUBLE, d, out, 0, n * LAND_OUT); return true;
        }
    }
    private static MemorySegment of(int[] a) { return MemorySegment.ofArray(a); }
    private static MemorySegment of(byte[] a) { return MemorySegment.ofArray(a); }

    // ------------------------------------------------------------ meshes
    /** What blocks look like, as Rust keeps it. */ private record Rules(MemorySegment at, int stamp) { }
    private static volatile Rules now;
    /** The tables of Blocks, Shapes, Props and Library in Rust. Models and pictures change them while the game starts, so they are handed over again whenever they differ. */
    private static Rules rules() {
        int s = stamp(); Rules r = now; if (r != null && r.stamp == s) return r;
        synchronized (Core.class) { s = stamp(); r = now; if (r != null && r.stamp == s) return r;
            double[] n = numbers(); byte[] v = new byte[4 * 65536]; System.arraycopy(Blocks.KV, 0, v, 0, 65536); System.arraycopy(Blocks.solid(), 0, v, 65536, 65536); System.arraycopy(Blocks.full(), 0, v, 2 * 65536, 65536); for (int q = 0; q < 65536; q++) v[3 * 65536 + q] = (byte) Blocks.shape(q);
            try { var at = (MemorySegment) rules.invokeExact(of(v), of(n), n.length); if (at.address() == 0) throw new IllegalStateException("the Rust library refuses the rules"); r = new Rules(at, s); DONE.register(r, () -> { try { rulesFree.invokeExact(at); } catch (Throwable t) { throw bad(t); } }); return now = r; } catch (Throwable t) { throw bad(t); } }
    }
    /** Changes with everything in the tables that is not fixed. */
    private static int stamp() {
        int h = System.identityHashCode(Blocks.solid()) * 31 + System.identityHashCode(Blocks.full()); h = h * 31 + java.util.Arrays.deepHashCode(Blocks.FACE); h = h * 31 + java.util.Arrays.deepHashCode(Blocks.MAT); h = h * 31 + java.util.Arrays.hashCode(Blocks.SEE); h = h * 31 + java.util.Arrays.hashCode(Blocks.TINT); h = h * 31 + java.util.Arrays.hashCode(Blocks.BODY);
        h = h * 31 + java.util.Arrays.hashCode(Blocks.EMW); h = h * 31 + java.util.Arrays.hashCode(Blocks.EMC); h = h * 31 + java.util.Arrays.hashCode(Furniture.OWN); return (h * 31 + java.util.Arrays.hashCode(Furniture.MASS)) * 31 + Library.layers;
    }
    /** In the order in which rules.rs reads them. */
    private static double[] numbers() {
        var o = new Object() { double[] a = new double[1 << 16]; int n; void p(double... v) { if (n + v.length > a.length) a = java.util.Arrays.copyOf(a, a.length * 2); System.arraycopy(v, 0, a, n, v.length); n += v.length; } }; int ids = Blocks.IDS;
        for (int i = 0; i < ids; i++) { int[] f = Blocks.FACE[i]; if (f == null) o.p(0, 0, 0, 0, 0); else o.p(1, f[0], f[1], f[2], f[3]); } for (int i = 0; i < ids; i++) { int[] m = Blocks.MAT[i]; if (m == null) o.p(0, 0, 0); else o.p(m[0], m[1], m[2]); }
        for (float g : Blocks.GLOW) o.p(g); for (float[] c : Blocks.CRYSTAL) if (c == null) o.p(0, 0, 0, 0, 0); else o.p(1, c[0], c[1], c[2], c[3]); for (byte[] a : new byte[][]{Blocks.ATT, Blocks.EMW, Blocks.EMC}) for (byte b : a) o.p(b);
        for (int c : Blocks.LEAFC) o.p(c); for (boolean b : Furniture.OWN) o.p(b ? 1 : 0); for (boolean b : Furniture.MASS) o.p(b ? 1 : 0); for (int i = 0; i < 256; i++) o.p(Props.hangs(i) ? 1 : 0); for (int i = 0; i < 256; i++) o.p(Props.top(i));
        for (int i = 0; i < 256; i++) if (Blocks.KV[i] == Blocks.K_SMOOTH) { int[] m = Blocks.MAT[i]; float[] s = Blocks.SURF[i]; o.p(m[0], m[1], m[2], s[0], s[1], s[2], s[3], Blocks.GLOW[i]); } else o.p(new double[8]);
        for (byte b : Mesher.RULES) o.p(b); for (byte b : Blocks.SEE) o.p(b); for (float b : Blocks.BODY) o.p(b); for (int c : Blocks.TINT) o.p(c); for (int m = 0; m < Blocks.LIBS; m++) o.p(m < Library.PICTURED && Library.layers > 0 ? 1 : 0);
        for (float[][] s : Blocks.SHAPES) { o.p(s.length); for (float[] b : s) for (float x : b) o.p(x); }
        for (Shapes.Face[] s : Shapes.FACES) { o.p(s == null ? 0 : s.length); if (s != null) for (Shapes.Face f : s) { o.p(f.side(), f.lay(), f.p().length); for (int k = 0; k < f.p().length; k++) { o.p(f.p()[k]); o.p(f.n()[k]); o.p(f.t()[k]); } } }
        for (int i = 0; i < 256 + 16; i++) { Props.Prop q = i < 256 ? i == Props.SIGN ? null : Props.of(i) : Props.of(Props.SIGN | i - 256 << 10); o.p(q == null ? -1 : q.parts.size()); if (q != null) for (Props.Part a : q.parts) { o.p(a.kind(), a.n(), a.tex(), a.col(), a.glow(), a.dye(), a.p().length); o.p(a.p()); } }
        for (int c : Props.DYE) o.p(c); double turn = Math.PI * 2; for (int n = 1; n <= 32; n++) for (int i = 0; i <= n; i++) { double a = i * turn / n; o.p(Math.cos(a), Math.sin(a)); } // sine and cosine may differ by a bit between Java and Rust
        for (int i = 0; i < 5; i++) { double a = (i + .5) * turn / 5; o.p(Math.cos(a), Math.sin(a)); } for (int j = 0; j <= 4; j++) { double a = j * Math.PI / 2 / 4; o.p(Math.cos(a), Math.sin(a)); } return java.util.Arrays.copyOf(o.a, o.n);
    }
    /** Builds meshes for one thread at a time, see Mesher.mesh. Its memory goes when nobody holds it any more. */
    static final class Builder {
        private final MemorySegment at; private final int[] size = new int[16];
        Builder() { try { var a = at = (MemorySegment) mesher.invokeExact(); DONE.register(this, () -> { try { mesherFree.invokeExact(a); } catch (Throwable t) { throw bad(t); } }); } catch (Throwable t) { throw bad(t); } }
        /** The mesh of ck[4], or null when Java has to do it. */
        engine.gfx.MeshData mesh(Chunk[] ck, Noise n, boolean deep) {
            Chunk me = ck[4]; Rules r = rules(); try {
                float[] f = me.falls; start.invokeExact(at, of(me.bio), MemorySegment.ofArray(f), f.length); short[][] b = new short[9][]; for (int k = 0; k < 9; k++) { b[k] = ck[k].t(); cover.invokeExact(at, MemorySegment.ofArray(b[k]), MemorySegment.ofArray(ck[k].level)); }
                for (int k = 0; k < 9; k++) { Chunk c = ck[k]; if ((int) tile.invokeExact(at, k, MemorySegment.ofArray(b[k]), of(c.d()), of(c.tint), MemorySegment.ofArray(c.level), of(c.flowX), of(c.flowZ), of(c.foam)) != 1) return null; }
                if ((int) mesh.invokeExact(at, r.at, n.core(), me.cx, me.cz, Blocks.CUBIC ? 1 : 0, deep ? 1 : 0) != 1) return null;
                int[] s = size; sizes.invokeExact(at, of(s)); var m = new engine.gfx.MeshData(); m.v = new int[s[0]]; m.i = new int[s[1]]; m.g = new int[s[4]]; m.l = new int[s[5]]; m.light = new short[Blocks.VOX]; var d = new engine.gfx.MeshData(); d.v = new int[s[2]]; d.i = new int[s[3]];
                take.invokeExact(at, of(m.v), of(m.i), of(d.v), of(d.i), of(m.g), of(m.l), MemorySegment.ofArray(m.light)); float ys = engine.gfx.MeshWriter.YS;
                m.nv = s[0] / 7; m.nSolid = s[6]; m.nCut = s[7]; m.nWater = s[8]; m.glass = s[9]; m.wetGlass = s[10]; m.ng = s[4] / 4; m.nl = s[5] / 5; m.y0 = s[11] / ys; m.y1 = s[12] / ys; if (s[15] >= 0) m.y1 = Math.max(m.y1, s[15] / ys + 1.5f); m.y0 = Math.min(m.y0, m.y1); m.y1 += 1;
                if (d.v.length > 0) { d.nv = s[2] / 7; d.nSolid = s[3]; d.dark = true; d.g = d.l = new int[0]; d.y0 = s[13] / ys; d.y1 = s[14] / ys + 1; m.deep = d; } return m;
            } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(this); java.lang.ref.Reference.reachabilityFence(r); java.lang.ref.Reference.reachabilityFence(n); }
        }
    }
}
