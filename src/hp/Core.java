package hp;
import java.lang.foreign.*; import java.lang.invoke.*; import java.nio.file.*;
import static java.lang.foreign.ValueLayout.*;

/** The game's systems in Rust (see the core folder). Each replaces a piece of Java that stays beside it, gives exactly the same result
 * and is used whenever the library cannot be. -Dhp.core names the library, -Dhp.core=off plays without it. */
final class Core {
    private Core() { }
    private static final int VERSION = 3; private static MethodHandle noise, free, lattice, column, light, cube, plan, finish, surface, ground, pack;
    /** Tests turn this off to compare with Java. */ static volatile boolean on; static final boolean THERE = load();
    private static final java.lang.ref.Cleaner DONE = java.lang.ref.Cleaner.create();
    private static boolean load() {
        String at = System.getProperty("hp.core", "hpcore.dll"); Path p = Path.of(at).toAbsolutePath(); if (at.equals("off") || !Files.isRegularFile(p)) return false;
        try {
            var lib = SymbolLookup.libraryLookup(p, Arena.global()); var l = Linker.nativeLinker(); int v = (int) l.downcallHandle(lib.find("hp_version").orElseThrow(), FunctionDescriptor.of(JAVA_INT)).invokeExact();
            if (v != VERSION) { engine.core.Log.info("the Rust library is version " + v + ", not " + VERSION + ": playing with Java"); return false; }
            // these read and write Java's arrays in place
            var in = Linker.Option.critical(true); AddressLayout P = ADDRESS; OfInt I = JAVA_INT;
            noise = l.downcallHandle(lib.find("hp_noise").orElseThrow(), FunctionDescriptor.of(P, P, P, P, P), in); free = l.downcallHandle(lib.find("hp_noise_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            lattice = l.downcallHandle(lib.find("hp_lattice").orElseThrow(), FunctionDescriptor.ofVoid(P, I, I, I, P, P, P, P), in);
            column = l.downcallHandle(lib.find("hp_column").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, I, I, I, I, I, I, I, P, P), in);
            light = l.downcallHandle(lib.find("hp_light").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, P, P, P), in);
            cube = l.downcallHandle(lib.find("mesh_cube").orElseThrow(), FunctionDescriptor.of(I, I, I, I, I, JAVA_DOUBLE, I, I, P, P, P, P, P, P, P, P, P, P, P, P, P), in);
            plan = l.downcallHandle(lib.find("hp_finish_plan").orElseThrow(), FunctionDescriptor.of(I, I, P, I, P, I, P, I, P, I, P, P), in); finish = l.downcallHandle(lib.find("hp_finish").orElseThrow(), FunctionDescriptor.of(I, I, P, I, P, I, P, I, P, I, P, P, P, P, P, P), in);
            surface = l.downcallHandle(lib.find("hp_surface").orElseThrow(), FunctionDescriptor.of(I, P, P, P, P, I, P, P, P, I), in); pack = l.downcallHandle(lib.find("hp_pack_light").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P), in);
            ground = l.downcallHandle(lib.find("mesh_ground").orElseThrow(), FunctionDescriptor.ofVoid(I, P, P, P, P, P, P, P, P, P, P, P, P, P, P, P, P, P, P), in);
            engine.gfx.MeshWriter.finisher = Core::finish; on = true; return true;
        } catch (Throwable t) { engine.core.Log.error("the Rust library cannot be used: playing with Java", t); return false; }
    }
    private static RuntimeException bad(Throwable t) { return t instanceof RuntimeException r ? r : new RuntimeException(t); }
    private static MemorySegment of(double[] a) { return MemorySegment.ofArray(a); }

    /** The noise of a world as Rust keeps it, given back when nobody holds the owner any more. */
    static MemorySegment noise(Noise owner, int[] p, double[] gx, double[] gy, int[] g3) {
        try { var s = (MemorySegment) noise.invokeExact(MemorySegment.ofArray(p), of(gx), of(gy), MemorySegment.ofArray(g3)); DONE.register(owner, () -> { try { free.invokeExact(s); } catch (Throwable t) { throw bad(t); } }); return s; } catch (Throwable t) { throw bad(t); }
    }
    static void lattice(Noise n, int x0, int z0, int ny, double[][] lat) { try { lattice.invokeExact(n.core(), x0, z0, ny, of(lat[0]), of(lat[1]), of(lat[2]), of(lat[3])); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(n); } }
    /** col: height, overhang, steepness, roughness, heart of the mountain, halls. mode: 1 caves reach the open, 2 they keep away from it. chasms: three numbers each. */
    static void column(Noise n, double[][] lat, double[] col, double[] chasms, int count, int x, int z, int ny, int yG, int mode, int hold, double[] raw, byte[] open) {
        try { column.invokeExact(n.core(), of(lat[0]), of(lat[1]), of(lat[2]), of(lat[3]), of(col), of(chasms), count, x, z, ny, yG, mode, hold, of(raw), MemorySegment.ofArray(open)); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(n); }
    }
    private static MemorySegment of(int[] a) { return MemorySegment.ofArray(a); }
    private static MemorySegment of(byte[] a) { return MemorySegment.ofArray(a); }
    /** The corners of smooth ground: cell and position with normal of each. Returns how many, or -1 if at is too short. Fills the density window ed. */
    static int surface(short[] r, byte[] rd, int yMax, float[] ed, int[] ids, double[] at) {
        try { return (int) surface.invokeExact(MemorySegment.ofArray(r), of(rd), of(Blocks.KV), of(Blocks.full()), yMax, MemorySegment.ofArray(ed), of(ids), MemorySegment.ofArray(at), ids.length); } catch (Throwable t) { throw bad(t); }
    }
    /** Turns those corners into vertices and faces at the start of the lists. size: indices, then corners that grow grass. */
    static void ground(int n, short[] r, byte[] sky, byte[] warm, byte[] cool, byte[] tints, float[] mat, float[] ed, int[] ids, double[] at, int[] vi, int[] v, float[] vf, int[] index, int[] grass, int[] size) {
        try { ground.invokeExact(n, MemorySegment.ofArray(r), of(Blocks.KV), of(Blocks.full()), of(Blocks.solid()), of(sky), of(warm), of(cool), of(tints), MemorySegment.ofArray(mat), MemorySegment.ofArray(ed), of(ids), MemorySegment.ofArray(at), of(vi), of(v), MemorySegment.ofArray(vf), of(index), of(grass), of(size)); } catch (Throwable t) { throw bad(t); }
    }
    static void pack(short[] r, byte[] sky, byte[] warm, byte[] cool, int[] top, short[] out) {
        try { pack.invokeExact(MemorySegment.ofArray(r), of(Blocks.solid()), of(sky), of(warm), of(cool), of(top), MemorySegment.ofArray(out)); } catch (Throwable t) { throw bad(t); }
    }
    /** Faces of one whole block, written behind the vertices and indices there are. Returns the faces, and 256 * 4 if its top grows grass. flags: 1 blocks of ground hide others, 2 leave out what lies in the dark. */
    static int cube(int i, int id, int seed, int col, double em, int flags, int base, int[] layers, short[] r, byte[] sky, byte[] warm, byte[] cool, int[] v, float[] at, int[] index, int from, int[] grass, int patch) {
        try { return (int) cube.invokeExact(i, id, seed, col, em, flags, base, MemorySegment.ofArray(layers), MemorySegment.ofArray(Mesher.RULES), MemorySegment.ofArray(r), MemorySegment.ofArray(Blocks.KV), MemorySegment.ofArray(Blocks.full()), MemorySegment.ofArray(Blocks.solid()), MemorySegment.ofArray(sky), MemorySegment.ofArray(warm), MemorySegment.ofArray(cool),
            MemorySegment.ofArray(v).asSlice(base * 28L), MemorySegment.ofArray(at).asSlice(base * 24L), MemorySegment.ofArray(index).asSlice(from * 4L), MemorySegment.ofArray(grass).asSlice(patch * 4L)); } catch (Throwable t) { throw bad(t); }
    }
    /** The lit part of a mesh with the dark one as its deep, without grass, leaves and heights. Null: Java has to do it. */
    private static engine.gfx.MeshData finish(boolean shallow, int[] v, int vn, int[] s, int sn, int[] c, int cn, int[] w, int wn) {
        if (!on) return null; int[] maps = new int[vn / 7 * 2], k = new int[4]; var V = MemorySegment.ofArray(v); var A = MemorySegment.ofArray(s); var B = MemorySegment.ofArray(c); var C = MemorySegment.ofArray(w); var M = MemorySegment.ofArray(maps); var K = MemorySegment.ofArray(k);
        try {
            if ((int) plan.invokeExact(shallow ? 1 : 0, V, vn, A, sn, B, cn, C, wn, M, K) != 1) return null; engine.gfx.MeshData m = new engine.gfx.MeshData(), d = new engine.gfx.MeshData(); m.v = new int[k[0] * 7]; m.i = new int[k[1] + cn + wn]; d.v = new int[k[2] * 7]; d.i = new int[k[3]];
            if ((int) finish.invokeExact(shallow ? 1 : 0, V, vn, A, sn, B, cn, C, wn, M, K, MemorySegment.ofArray(m.v), MemorySegment.ofArray(m.i), MemorySegment.ofArray(d.v), MemorySegment.ofArray(d.i)) != 1) return null;
            m.nv = k[0]; m.nSolid = k[1]; m.nCut = cn; m.nWater = wn; if (k[2] > 0) { d.nv = k[2]; d.nSolid = k[3]; d.dark = true; d.g = d.l = new int[0]; m.deep = d; } return m;
        } catch (Throwable t) { throw bad(t); }
    }
    static void light(short[] blocks, byte[] sky, byte[] warm, byte[] cool, int[] top, int[] low) {
        try { light.invokeExact(MemorySegment.ofArray(blocks), MemorySegment.ofArray(Blocks.solid()), MemorySegment.ofArray(Blocks.ATT), MemorySegment.ofArray(Blocks.EMW), MemorySegment.ofArray(Blocks.EMC), MemorySegment.ofArray(sky), MemorySegment.ofArray(warm), MemorySegment.ofArray(cool), MemorySegment.ofArray(top), MemorySegment.ofArray(low)); } catch (Throwable t) { throw bad(t); }
    }
}
