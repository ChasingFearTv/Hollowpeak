package hp;
import java.lang.foreign.*; import java.lang.invoke.*; import java.nio.file.*;
import static java.lang.foreign.ValueLayout.*;

/** The game's systems in Rust (see the core folder). Each replaces a piece of Java that stays beside it, gives exactly the same result
 * and is used whenever the library cannot be. -Dhp.core names the library, -Dhp.core=off plays without it. */
final class Core {
    private Core() { }
    private static final int VERSION = 1; private static MethodHandle noise, free, lattice, column, light;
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
            light = l.downcallHandle(lib.find("hp_light").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, P, P, P), in); on = true; return true;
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
    static void light(short[] blocks, byte[] sky, byte[] warm, byte[] cool, int[] top, int[] low) {
        try { light.invokeExact(MemorySegment.ofArray(blocks), MemorySegment.ofArray(Blocks.solid()), MemorySegment.ofArray(Blocks.ATT), MemorySegment.ofArray(Blocks.EMW), MemorySegment.ofArray(Blocks.EMC), MemorySegment.ofArray(sky), MemorySegment.ofArray(warm), MemorySegment.ofArray(cool), MemorySegment.ofArray(top), MemorySegment.ofArray(low)); } catch (Throwable t) { throw bad(t); }
    }
}
