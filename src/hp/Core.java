package hp;
import java.lang.foreign.*; import java.lang.invoke.*; import java.nio.file.*;
import static java.lang.foreign.ValueLayout.*;

/** The game's systems in Rust (see the core folder). Each replaces a piece of Java that stays beside it, gives exactly the same result
 * and is used whenever the library cannot be. -Dhp.core names the library, -Dhp.core=off plays without it. */
final class Core {
    private Core() { }
    private static final int VERSION = 17; private static MethodHandle plan, planTake, planFree, chunk, chunkFree, fill, blocks, rest, far, world, worldFree, before, site, spawn, columns, falls, noise, free, lattice, column, rules, rulesFree, mesher, mesherFree, cover, tile, start, mesh, sizes, take, turn;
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
            world = l.downcallHandle(lib.find("hp_world").orElseThrow(), FunctionDescriptor.of(P, P, P, I, P)); before = l.downcallHandle(lib.find("hp_world_before").orElseThrow(), FunctionDescriptor.ofVoid(P, P, I, I, I), in); worldFree = l.downcallHandle(lib.find("hp_world_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            columns = l.downcallHandle(lib.find("hp_columns").orElseThrow(), FunctionDescriptor.of(I, P, P, I, I, P)); falls = l.downcallHandle(lib.find("hp_falls").orElseThrow(), FunctionDescriptor.of(I, P, I, I, P, I));
            far = l.downcallHandle(lib.find("hp_far").orElseThrow(), FunctionDescriptor.of(I, P, P, P, I, I, I, I, I)); mesh = l.downcallHandle(lib.find("hp_mesh").orElseThrow(), FunctionDescriptor.of(I, P, P, P, I, I, I, I));
            spawn = l.downcallHandle(lib.find("hp_spawn").orElseThrow(), FunctionDescriptor.of(I, P, I, P)); turn = l.downcallHandle(lib.find("hp_turn").orElseThrow(), FunctionDescriptor.of(I, P, I, I, I, P, I, I, P, I)); site = l.downcallHandle(lib.find("hp_site").orElseThrow(), FunctionDescriptor.of(I, P, I, I, I, P)); plan = l.downcallHandle(lib.find("hp_plan").orElseThrow(), FunctionDescriptor.of(P, P, I, I, I, P)); planTake = l.downcallHandle(lib.find("hp_plan_take").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P), in); planFree = l.downcallHandle(lib.find("hp_plan_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            chunk = l.downcallHandle(lib.find("hp_chunk").orElseThrow(), FunctionDescriptor.of(P)); chunkFree = l.downcallHandle(lib.find("hp_chunk_free").orElseThrow(), FunctionDescriptor.ofVoid(P));
            fill = l.downcallHandle(lib.find("hp_chunk_fill").orElseThrow(), FunctionDescriptor.of(I, P, P, P, I, I, I, P));
            blocks = l.downcallHandle(lib.find("hp_chunk_blocks").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P), in); rest = l.downcallHandle(lib.find("hp_chunk_columns").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, P, P), in);
            sizes = l.downcallHandle(lib.find("hp_mesh_sizes").orElseThrow(), FunctionDescriptor.ofVoid(P, P), in); take = l.downcallHandle(lib.find("hp_mesh_take").orElseThrow(), FunctionDescriptor.ofVoid(P, P, P, P, P, P, P, P), in);
            records(lib, l); Stream.link(lib, l, in); engine.anim.Solver.core = new Bones(lib, l, in); on = true; return true;
        } catch (Throwable t) { engine.core.Log.error("the Rust library cannot be used: playing with Java", t); return false; }
    }
    /** From here on Rust hands out the records of creatures. */
    private static void records(SymbolLookup lib, Linker l) throws Throwable {
        same(lib, l, "hp_creature_slots", engine.phys.Body.SLOTS); same(lib, l, "hp_thing_slots", engine.phys.Body.THING); engine.phys.Body.maker = maker(lib, l, "hp_creature"); engine.phys.Body.things = maker(lib, l, "hp_thing");
        Actor.Kind[] all = Actor.Kind.values(); byte[] names = String.join(" ", java.util.Arrays.stream(all).map(Enum::name).toList()).getBytes(java.nio.charset.StandardCharsets.UTF_8); double[] d = new double[9 * all.length]; int i = 0;
        for (Actor.Kind k : all) for (double v : new double[]{k.walk, k.run, Wilds.reach(k), Wilds.chase(k), Wilds.wary(k, 6), Wilds.wary(k, 3), Wilds.wary(k, 0), Mob.side(k), (k.hunter() ? 1 : 0) + (k.prey() ? 2 : 0) + (k.proud() ? 4 : 0) + (k.large() ? 8 : 0)}) d[i++] = v;
        if ((int) l.downcallHandle(lib.find("hp_kinds").orElseThrow(), FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS, JAVA_INT), Linker.Option.critical(true)).invokeExact(MemorySegment.ofArray(names), names.length, of(d), all.length) != 1) throw new IllegalStateException("Rust knows other kinds of creatures");
        if ((int) l.downcallHandle(lib.find("hp_scene_size").orElseThrow(), FunctionDescriptor.of(JAVA_INT)).invokeExact() != Minds.SIZE * 100 + Minds.BLOW) throw new IllegalStateException("Rust and Java do not agree on what a scene is");
        String[] f = {"hp_go", "hp_swum", "hp_mind", "hp_roam", "hp_duel", "hp_wound", "hp_strike", "hp_ails"}; MethodHandle[] think = new MethodHandle[f.length]; for (int k = 0; k < f.length; k++) think[k] = l.downcallHandle(lib.find(f[k]).orElseThrow(), FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG)); go = think[GO]; swum = think[SWUM]; mind = think[MIND]; roam = think[ROAM]; duel = think[DUEL]; wound = think[WOUND]; hit = think[HIT]; ails = think[AILS];
        sees = l.downcallHandle(lib.find("hp_sees").orElseThrow(), FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, JAVA_DOUBLE)); items = l.downcallHandle(lib.find("hp_items").orElseThrow(), FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_INT, JAVA_INT, JAVA_DOUBLE)); thinks = true;
    }
    /** What Rust can do for one creature, see Minds. */ static final int GO = 0, SWUM = 1, MIND = 2, ROAM = 3, DUEL = 4, WOUND = 5, HIT = 6, AILS = 7; private static MethodHandle go, swum, mind, roam, duel, wound, hit, ails, sees, items; private static boolean thinks; static boolean thinks() { return thinks; }
    private static void same(SymbolLookup lib, Linker l, String name, String java) throws Throwable { MemorySegment n = (MemorySegment) l.downcallHandle(lib.find(name).orElseThrow(), FunctionDescriptor.of(ADDRESS)).invokeExact(); String s = n.reinterpret(1 << 16).getString(0); if (!s.equals(java)) throw new IllegalStateException("Rust and Java do not agree on their records: " + s); }
    private static engine.phys.Body.Maker maker(SymbolLookup lib, Linker l, String name) {
        var make = l.downcallHandle(lib.find(name).orElseThrow(), FunctionDescriptor.of(JAVA_LONG)); var gone = l.downcallHandle(lib.find(name + "_gone").orElseThrow(), FunctionDescriptor.ofVoid(JAVA_LONG));
        return new engine.phys.Body.Maker() { public long make() { try { return (long) make.invokeExact(); } catch (Throwable t) { throw bad(t); } } public void give(long at) { try { gone.invokeExact(at); } catch (Throwable t) { throw bad(t); } } };
    }
    /** Runs this when nobody holds the owner any more. */ static void give(Object owner, Runnable r) { DONE.register(owner, r); }
    static RuntimeException bad(Throwable t) { return t instanceof RuntimeException r ? r : new RuntimeException(t); }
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
    /** How many numbers a column of land has, in the order of Gen.read. */ static final int COLUMN = 28;
    /** A world as Rust keeps it, given back when nobody holds the owner any more. */
    static MemorySegment world(Gen.Shared owner, double[] style) {
        try (Arena a = Arena.ofConfined()) { var s = (MemorySegment) world.invokeExact(owner.n.core(), a.allocateFrom(JAVA_DOUBLE, style), style.length, a.allocateFrom(JAVA_BYTE, facts())); if (s.address() == 0) throw new IllegalStateException("the Rust library refuses this kind of world"); DONE.register(owner, () -> { try { worldFree.invokeExact(s); } catch (Throwable t) { throw bad(t); } }); return s; } catch (Throwable t) { throw bad(t); }
    }
    /** Chunks somebody had changed before there were lairs and before the lizard folk came, which buildings keep away from. bare: nothing is built at all. */
    static void before(MemorySegment w, java.util.Set<Long> old, java.util.Set<Long> older, boolean bare) {
        int[] l = new int[2 * (old.size() + older.size())]; int n = 0; for (var s : java.util.List.of(old, older)) for (long k : s) { l[n++] = (int) (k >> 32); l[n++] = (int) k; }
        try { before.invokeExact(w, MemorySegment.ofArray(l), old.size(), older.size(), bare ? 1 : 0); } catch (Throwable t) { throw bad(t); }
    }
    /** What build/facts.rs has to know about blocks. */
    static byte[] facts() { byte[] b = new byte[4 * 256 + 128 + 65536 + 8192 + 64]; for (int i = 0; i < 256; i++) { b[i] = Blocks.KIND[i]; b[256 + i] = (byte) (Blocks.SOLID[i] ? 1 : 0); b[512 + i] = (byte) (Props.hangs(i) ? 1 : 0); b[768 + i] = (byte) (Props.is(i) ? 1 : 0); } for (int i = 0; i < 128; i++) b[1024 + i] = (byte) (Blocks.PANE[i] ? 1 : 0); for (int i = 0; i < 65536; i++) { b[1152 + i] = (byte) Blocks.shape(i); if (Blocks.FOP[i]) b[66688 + (i >> 3)] |= (byte) (1 << (i & 7)); } for (Den q : Den.values()) b[74880 + q.ordinal()] = (byte) (q.ready() ? 1 : 0); return b; }
    /** A list of numbers from Rust, read from the front. */
    static final class Numbers { static final Numbers NONE = new Numbers(new double[0]); private final double[] a; private int at; Numbers(double[] a) { this.a = a; } double d() { return a[at++]; } int i() { return (int) a[at++]; } int[] i(int n) { int[] o = new int[n]; for (int k = 0; k < n; k++) o[k] = i(); return o; } double[] d(int n) { at += n; return java.util.Arrays.copyOfRange(a, at - n, at); } /** A place and the side it looks to, or null. */ int[] mark() { boolean there = i() != 0; int[] p = i(4); return there ? p : null; } String text() { char[] c = new char[i()]; for (int k = 0; k < c.length; k++) c[k] = (char) i(); return new String(c); } double[] seat() { boolean there = i() != 0; double[] p = d(4); return there ? p : null; } /** A place, or null. */ int[] place() { boolean there = i() != 0; int[] p = i(3); return there ? p : null; } boolean done() { return at == a.length; } }
    /** What a plan is made from: its numbers and its box of voxels. */ record Plan(Numbers n, short[] v, byte[] r) { static final Plan NONE = new Plan(null, null, null); }
    /** Where a dungeon lies, by the kinds 0 to 2 of Gen.deep, a town for 3, a ruined one for 4, and the deep places of realms, kinds 3 and 4, for 5 and 6. Numbers.NONE when there is none, null when Java has to work it out. */
    static Numbers site(Gen.Shared s, int kind, int gx, int gz) {
        try (Arena a = Arena.ofConfined()) { var o = a.allocate(JAVA_DOUBLE, 11); int n = (int) site.invokeExact(s.core(), kind, gx, gz, o); if (n < 0) { engine.core.Log.info("site " + kind + " " + gx + " " + gz + " is found with Java"); return null; } return n == 0 ? Numbers.NONE : new Numbers(o.toArray(JAVA_DOUBLE)); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); }
    }
    /** Gen.findSpawn, or null when Java has to look. */
    static double[] spawn(Gen.Shared s) { try (Arena a = Arena.ofConfined()) { var o = a.allocate(JAVA_DOUBLE, 4); if ((int) spawn.invokeExact(s.core(), s.style == Lands.NORTH ? 1 : 0, o) != 1) { engine.core.Log.info("the start is found with Java"); return null; } return o.toArray(JAVA_DOUBLE); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); } }
    /** What stands in a cell of a world, by the kinds of Gen.FC: NONE when there is nothing, null when Java has to work it out. */
    static Plan plan(Gen.Shared s, int t, int gx, int gz) {
        try (Arena a = Arena.ofConfined()) { var size = a.allocate(JAVA_INT, 2); var at = (MemorySegment) plan.invokeExact(s.core(), t, gx, gz, size); int n = size.getAtIndex(JAVA_INT, 0); if (n < 0) { engine.core.Log.info("landmark " + t + " " + gx + " " + gz + " is planned with Java"); return null; } if (n == 0) return Plan.NONE;
            double[] d = new double[n]; short[] v = new short[size.getAtIndex(JAVA_INT, 1)]; byte[] r = new byte[v.length]; try { planTake.invokeExact(at, of(d), MemorySegment.ofArray(v), of(r)); } finally { planFree.invokeExact(at); } return new Plan(new Numbers(d), v, r); } catch (Throwable t2) { throw bad(t2); } finally { java.lang.ref.Reference.reachabilityFence(s); }
    }
    /** What using something (act, or -1 for nothing) does to the puzzle of a deep place of realms, see Vault::turn. An empty state is how it stands at first. Null when there is none. */
    static Numbers turn(Gen.Shared s, int[] cell, byte[] state, int act) {
        try (Arena a = Arena.ofConfined()) {
            var q = a.allocate(Math.max(1, state.length)); MemorySegment.copy(state, 0, q, JAVA_BYTE, 0, state.length);
            for (int room = 1 << 14; ; ) { var o = a.allocate(JAVA_DOUBLE, room); int n = (int) turn.invokeExact(s.core(), cell[0], cell[1], cell[2], q, state.length, act, o, room); if (n < 0) return null; if (n <= room) { double[] d = new double[n]; MemorySegment.copy(o, JAVA_DOUBLE, 0, d, 0, n); return new Numbers(d); } room = n; }
        } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); }
    }
    /** One thread's chunk while it is being filled. */
    static final class Filler {
        private final MemorySegment at; Filler() { try { var a = at = (MemorySegment) chunk.invokeExact(); DONE.register(this, () -> { try { chunkFree.invokeExact(a); } catch (Throwable t) { throw bad(t); } }); } catch (Throwable t) { throw bad(t); } }
        private final MemorySegment counts = Arena.ofAuto().allocate(JAVA_INT, 2);
        /** Fills a chunk with everything. False when Java has to do it. */
        boolean fill(Gen.Shared s, Chunk c) {
            Rules r = rules(); try {
                if ((int) fill.invokeExact(at, s.core(), r.at, c.cx, c.cz, Blocks.CUBIC ? 1 : 0, counts) != 1) return refused(c); float[] f = new float[counts.getAtIndex(JAVA_INT, 0) * Chunk.FALL]; int[] who = new int[counts.getAtIndex(JAVA_INT, 1) * Chunk.FOLK];
                blocks.invokeExact(at, MemorySegment.ofArray(c.T), of(c.D), of(who)); rest.invokeExact(at, of(c.tint), of(c.map), of(c.bio), MemorySegment.ofArray(c.level), of(c.flowX), of(c.flowZ), of(c.foam), MemorySegment.ofArray(f)); c.falls = f; if (who.length > 0) c.npcs = who; return true;
            } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(this); java.lang.ref.Reference.reachabilityFence(r); java.lang.ref.Reference.reachabilityFence(s); }
        }
        private static boolean refused(Chunk c) { engine.core.Log.info("chunk " + c.cx + " " + c.cz + " is filled with Java"); java.util.Arrays.fill(c.T, (short) 0); return false; }
    }
    /** One thread's room for asking about places. The calls may take long, so they work on memory of their own and nobody waits for them. */
    static final class Room {
        double[] places = {}, found = {}; private MemorySegment at = MemorySegment.NULL;
        /** Fills found for the first n of the places (x and z). False when Java has to do it. */
        boolean columns(Gen.Shared s, int n, boolean water) {
            long to = n * 16L, size = to + n * COLUMN * 8L; if (at.byteSize() < size) at = Arena.ofAuto().allocate(size + size / 4, 64); if (found.length < n * COLUMN) found = new double[n * COLUMN];
            MemorySegment.copy(places, 0, at, JAVA_DOUBLE, 0, n * 2); try { if ((int) columns.invokeExact(s.core(), at, n, water ? 1 : 0, at.asSlice(to)) != 1) { engine.core.Log.info("land at " + places[0] + " " + places[1] + " is worked out with Java"); return false; } } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); }
            MemorySegment.copy(at, JAVA_DOUBLE, to, found, 0, n * COLUMN); return true;
        }
        /** Chunk.falls without those of the isles, or null when Java has to do it. */
        float[] falls(Gen.Shared s, int x0, int z0) {
            for (int most = 16; ; ) { if (at.byteSize() < most * 32L) at = Arena.ofAuto().allocate(most * 32L, 64); int n; try { n = (int) falls.invokeExact(s.core(), x0, z0, at, most); } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(s); }
                if (n < 0) return null; if (n > most) { most = n; continue; } float[] f = new float[n * Chunk.FALL]; MemorySegment.copy(at, JAVA_FLOAT, 0, f, 0, f.length); return f; }
        }
    }
    private static MemorySegment of(int[] a) { return MemorySegment.ofArray(a); }
    private static MemorySegment of(byte[] a) { return MemorySegment.ofArray(a); }

    // ------------------------------------------------------------ meshes
    /** What blocks look like, as Rust keeps it. */ record Rules(MemorySegment at, int stamp) { }
    private static volatile Rules now;
    /** The tables of Blocks, Shapes, Props and Library in Rust. Models and pictures change them while the game starts, so they are handed over again whenever they differ. */
    static Rules rules() {
        int s = stamp(); Rules r = now; if (r != null && r.stamp == s) return r;
        synchronized (Core.class) { s = stamp(); r = now; if (r != null && r.stamp == s) return r;
            double[] n = numbers(); byte[] v = new byte[4 * 65536]; System.arraycopy(Blocks.KV, 0, v, 0, 65536); System.arraycopy(Blocks.solid(), 0, v, 65536, 65536); System.arraycopy(Blocks.full(), 0, v, 2 * 65536, 65536); for (int q = 0; q < 65536; q++) v[3 * 65536 + q] = (byte) Blocks.shape(q);
            try { var at = (MemorySegment) rules.invokeExact(of(v), of(n), n.length); if (at.address() == 0) throw new IllegalStateException("the Rust library refuses the rules"); r = new Rules(at, s); DONE.register(r, () -> { try { rulesFree.invokeExact(at); } catch (Throwable t) { throw bad(t); } }); return now = r; } catch (Throwable t) { throw bad(t); } }
    }
    /** Changes with everything in the tables that is not fixed. */
    private static int stamp() {
        int h = System.identityHashCode(Blocks.solid()) * 31 + System.identityHashCode(Blocks.full()); h = h * 31 + java.util.Arrays.deepHashCode(Blocks.FACE); h = h * 31 + java.util.Arrays.deepHashCode(Blocks.MAT); h = h * 31 + java.util.Arrays.hashCode(Blocks.SEE); h = h * 31 + java.util.Arrays.hashCode(Blocks.TINT); h = h * 31 + java.util.Arrays.hashCode(Blocks.BODY);
        h = h * 31 + java.util.Arrays.hashCode(Blocks.EMW); h = h * 31 + java.util.Arrays.hashCode(Blocks.EMC); h = h * 31 + java.util.Arrays.hashCode(Furniture.OWN); return (h * 31 + java.util.Arrays.hashCode(Furniture.MASS)) * 31 + Library.layers * 2 + (Blocks.CUBIC ? 1 : 0);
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
        for (int i = 0; i < 5; i++) { double a = (i + .5) * turn / 5; o.p(Math.cos(a), Math.sin(a)); } for (int j = 0; j <= 4; j++) { double a = j * Math.PI / 2 / 4; o.p(Math.cos(a), Math.sin(a)); }
        for (int i = 0; i < 256; i++) o.p(Props.is(i) ? 1 : 0); var kinds = new java.util.LinkedHashMap<java.util.List<Float>, Integer>(); double[] which = new double[65536]; for (int v = 0; v < 65536; v++) { var l = new java.util.ArrayList<Float>(); for (float[] b : Blocks.boxes(v)) for (float x : b) l.add(x); Integer k = kinds.putIfAbsent(l, kinds.size()); which[v] = k == null ? kinds.size() - 1 : k; }
        o.p(kinds.size()); for (var l : kinds.keySet()) { o.p(l.size() / 6); for (float x : l) o.p(x); } for (double w : which) o.p(w); return java.util.Arrays.copyOf(o.a, o.n);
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
                return taken(true);
            } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(this); java.lang.ref.Reference.reachabilityFence(r); java.lang.ref.Reference.reachabilityFence(n); }
        }
        /** A tile of distant land, or null when Java has to do it. See Mesher.lod. */
        engine.gfx.MeshData far(Gen g, int x0, int z0, int step, int n, boolean trees) {
            Rules r = rules(); try {
                if ((int) far.invokeExact(at, g.S.core(), r.at, x0, z0, step, n, trees ? 1 : 0) == 1) return taken(false); engine.core.Log.info("far land at " + x0 + " " + z0 + " is built with Java"); return null;
            } catch (Throwable t) { throw bad(t); } finally { java.lang.ref.Reference.reachabilityFence(this); java.lang.ref.Reference.reachabilityFence(r); java.lang.ref.Reference.reachabilityFence(g); }
        }
        /** The mesh that Rust has just finished. */
        private engine.gfx.MeshData taken(boolean light) throws Throwable {
                int[] s = size; sizes.invokeExact(at, of(s)); var m = new engine.gfx.MeshData(); m.v = new int[s[0]]; m.i = new int[s[1]]; m.g = new int[s[4]]; m.l = new int[s[5]]; if (light) m.light = new short[Blocks.VOX]; var d = new engine.gfx.MeshData(); d.v = new int[s[2]]; d.i = new int[s[3]];
                MemorySegment glow = light ? MemorySegment.ofArray(m.light) : MemorySegment.NULL; take.invokeExact(at, of(m.v), of(m.i), of(d.v), of(d.i), of(m.g), of(m.l), glow); float ys = engine.gfx.MeshWriter.YS;
                m.nv = s[0] / 7; m.nSolid = s[6]; m.nCut = s[7]; m.nWater = s[8]; m.glass = s[9]; m.wetGlass = s[10]; m.ng = s[4] / 4; m.nl = s[5] / 5; m.y0 = s[11] / ys; m.y1 = s[12] / ys; if (s[15] >= 0) m.y1 = Math.max(m.y1, s[15] / ys + 1.5f); m.y0 = Math.min(m.y0, m.y1); m.y1 += 1;
                if (d.v.length > 0) { d.nv = s[2] / 7; d.nSolid = s[3]; d.dark = true; d.g = d.l = new int[0]; d.y0 = s[13] / ys; d.y1 = s[14] / ys + 1; m.deep = d; } return m;
        }
    }

    // ------------------------------------------------------------ the world around the player
    private static final MemorySegment ALL = MemorySegment.NULL.reinterpret(Long.MAX_VALUE);
    static int word(long at) { return ALL.get(JAVA_SHORT_UNALIGNED, at) & 0xffff; }
    static int octet(long at) { return ALL.get(JAVA_BYTE, at); }
    static java.nio.ByteBuffer bytes(long at, long n) { return MemorySegment.ofAddress(at).reinterpret(n).asByteBuffer().order(java.nio.ByteOrder.nativeOrder()); }
    private static java.nio.IntBuffer ints(long at, long n) { return n == 0 ? java.nio.IntBuffer.allocate(0) : bytes(at, n * 4).asIntBuffer(); }

    /** The chunks around the player as Rust makes and keeps them, see stream.rs. Only the main thread may use it, get apart. */
    static final class Stream {
        private static MethodHandle make, free, close, look, open, get, cells, land, give, set, group, update, plan, taken, events, next, ask, list, again, counts, save, load, move, limp, ray, route;
        private static void link(SymbolLookup lib, Linker l, Linker.Option in) {
            AddressLayout P = ADDRESS; OfInt I = JAVA_INT; OfDouble D = JAVA_DOUBLE; var quick = Linker.Option.critical(false);
            java.util.function.BiFunction<String, FunctionDescriptor, MethodHandle> f = (n, d) -> l.downcallHandle(lib.find("hp_stream" + n).orElseThrow(), d);
            make = f.apply("", FunctionDescriptor.of(P, I)); free = f.apply("_free", FunctionDescriptor.ofVoid(P)); close = f.apply("_close", FunctionDescriptor.ofVoid(P)); look = f.apply("_look", FunctionDescriptor.ofVoid(P, P, I)); open = f.apply("_open", FunctionDescriptor.ofVoid(P, P)); get = f.apply("_get", FunctionDescriptor.of(I, P, I, I, I));
            cells = l.downcallHandle(lib.find("hp_stream_cells").orElseThrow(), FunctionDescriptor.of(I, P, I, I, P), in); land = l.downcallHandle(lib.find("hp_stream_land").orElseThrow(), FunctionDescriptor.of(I, P, I, I, P, P, P, P, P, P, P, P, P), in); give = l.downcallHandle(lib.find("hp_stream_give").orElseThrow(), FunctionDescriptor.ofVoid(P, I, I, P, P, P, P, P, P, P, P, P, P, I, P, I), in);
            set = f.apply("_set", FunctionDescriptor.of(I, P, I, I, I, I, I)); group = f.apply("_group", FunctionDescriptor.of(I, P, I)); update = f.apply("_update", FunctionDescriptor.of(I, P, D, D, I)); plan = f.apply("_plan", FunctionDescriptor.of(I, P, D, D, I, I)); taken = f.apply("_taken", FunctionDescriptor.of(I, P, I, I));
            events = l.downcallHandle(lib.find("hp_stream_events").orElseThrow(), FunctionDescriptor.ofVoid(P, P, I), in); next = l.downcallHandle(lib.find("hp_stream_next").orElseThrow(), FunctionDescriptor.of(I, P, P), in); ask = f.apply("_ask", FunctionDescriptor.of(I, P, I)); list = l.downcallHandle(lib.find("hp_stream_list").orElseThrow(), FunctionDescriptor.ofVoid(P, P), in);
            move = l.downcallHandle(lib.find("hp_move").orElseThrow(), FunctionDescriptor.of(I, P, JAVA_LONG, D, D, D), in); limp = l.downcallHandle(lib.find("hp_limp").orElseThrow(), FunctionDescriptor.of(I, P, P, I, P, I, I, P), in); ray = l.downcallHandle(lib.find("hp_ray").orElseThrow(), FunctionDescriptor.of(I, P, D, D, D, D, D, D, D, I, P), in); route = l.downcallHandle(lib.find("hp_route").orElseThrow(), FunctionDescriptor.of(I, P, P, P, I, P, I), in);
            again = f.apply("_again", FunctionDescriptor.ofVoid(P)); counts = l.downcallHandle(lib.find("hp_stream_counts").orElseThrow(), FunctionDescriptor.ofVoid(P, P, I), in); save = f.apply("_save", FunctionDescriptor.of(I, P, P, I, I, P)); load = f.apply("_load", FunctionDescriptor.of(I, P, P, I, I, P));
        }
        private final MemorySegment at; private Rules shown; private boolean cubic, opened; private final long[] four = new long[4], mesh = new long[23]; private final int[] five = new int[5];
        Stream(int threads) { try { var a = at = (MemorySegment) make.invokeExact(threads); DONE.register(this, () -> { try { free.invokeExact(a); } catch (Throwable t) { throw bad(t); } }); } catch (Throwable t) { throw bad(t); } }
        private void hold() { java.lang.ref.Reference.reachabilityFence(this); }
        /** Before anything is made: which world it is, and what blocks look like now. */
        void ready(Gen.Shared s) {
            Rules r = rules(); try { if (r != shown || cubic != Blocks.CUBIC) { look.invokeExact(at, r.at, Blocks.CUBIC ? 1 : 0); shown = r; cubic = Blocks.CUBIC; } if (!opened) { open.invokeExact(at, s.core()); opened = true; } } catch (Throwable t) { throw bad(t); } finally { hold(); java.lang.ref.Reference.reachabilityFence(r); java.lang.ref.Reference.reachabilityFence(s); }
        }
        void close() { try { close.invokeExact(at); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Any thread: voxel | density << 16, or -1 where there is no chunk. */
        int get(int x, int y, int z) { try { return (int) get.invokeExact(at, x, y, z); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        // any thread; what blocks look like has to be known, see ready
        /** Moves a body, see creature.rs. */ boolean move(long m, double dt, double gravity, double terminal) { try { return (int) move.invokeExact(at, m, dt, gravity, terminal) == 1; } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        boolean limp(double[] joints, double[] rods, int steps, double[] out) { try { return (int) limp.invokeExact(at, MemorySegment.ofArray(joints), joints.length / 7, MemorySegment.ofArray(rods), rods.length / 4, steps, MemorySegment.ofArray(out)) == 1; } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** One of the things Rust does for a creature, see Minds: 0 when Java has to do it. */
        int think(int what, long who, long scene) { try { return switch (what) { case GO -> (int) go.invokeExact(at, who, scene); case SWUM -> (int) swum.invokeExact(at, who, scene); case MIND -> (int) mind.invokeExact(at, who, scene); case ROAM -> (int) roam.invokeExact(at, who, scene); case DUEL -> (int) duel.invokeExact(at, who, scene); case WOUND -> (int) wound.invokeExact(at, who, scene); case HIT -> (int) hit.invokeExact(at, who, scene); default -> (int) ails.invokeExact(at, who, scene); }; } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        int sees(long who, long whom, double r) { try { return (int) sees.invokeExact(at, who, whom, r); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** See items.rs. */ int items(long scene, int from, int phase, double reach) { try { return (int) items.invokeExact(at, scene, from, phase, reach); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** 1 when it hits, 0 when not, -1 when Java has to look. */ int ray(double ox, double oy, double oz, double dx, double dy, double dz, double max, boolean plants, double[] out) { try { return (int) ray.invokeExact(at, ox, oy, oz, dx, dy, dz, max, plants ? 1 : 0, MemorySegment.ofArray(out)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** x y z of each cell of a way; empty when there is none, null when Java has to look. */
        double[] route(double[] ends, int[] gates) { double[] o = new double[3 * 16384]; try { int n = (int) route.invokeExact(at, MemorySegment.ofArray(ends), of(gates), gates.length / 3, MemorySegment.ofArray(o), o.length / 3); return n < 0 ? null : java.util.Arrays.copyOf(o, n * 3); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Asks where the cells of a chunk are. False when it is gone. */
        boolean cells(Chunk c) { try { if ((int) cells.invokeExact(at, c.cx, c.cz, MemorySegment.ofArray(four)) != 1) return false; c.tAt = four[0]; c.dAt = four[1]; c.lightAt = four[2]; return true; } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Everything about a new chunk but its cells. */
        Chunk chunk(int cx, int cz) {
            Chunk c = new Chunk(cx, cz, this); float[] f = new float[64 * Chunk.FALL]; int[] n = new int[1]; try {
                int people = (int) land.invokeExact(at, cx, cz, of(c.tint), of(c.map), of(c.bio), MemorySegment.ofArray(c.level), of(c.flowX), of(c.flowZ), of(c.foam), MemorySegment.ofArray(f), of(n)); if (people < 0) return null;
                if (n[0] > 0) c.falls = java.util.Arrays.copyOf(f, n[0] * Chunk.FALL); c.npcs = list(people); c.state = Chunk.READY; return c;
            } catch (Throwable t) { throw bad(t); } finally { hold(); }
        }
        /** Hands in a chunk that Java had to make. */
        void give(Chunk c) { try { give.invokeExact(at, c.cx, c.cz, MemorySegment.ofArray(c.T), of(c.D), of(c.tint), of(c.map), of(c.bio), MemorySegment.ofArray(c.level), of(c.flowX), of(c.flowZ), of(c.foam), MemorySegment.ofArray(c.falls), c.falls.length / Chunk.FALL, of(c.npcs), c.npcs.length / Chunk.FOLK); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        private int[] list(int n) throws Throwable { int[] l = new int[n]; if (n > 0) list.invokeExact(at, of(l)); return l; }
        // each of these gives the events that are waiting, or null
        private int[] waiting(int n) throws Throwable { if (n == 0) return null; int[] e = new int[n]; events.invokeExact(at, of(e), n); return e; }
        int[] set(int x, int y, int z, int v, int density) { try { return waiting((int) set.invokeExact(at, x, y, z, v, density)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        int[] group(boolean on) { try { return waiting((int) group.invokeExact(at, on ? 1 : 0)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        int[] update(double x, double z, int view) { try { return waiting((int) update.invokeExact(at, x, z, view)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        int[] plan(double x, double z, int far, int horizon) { try { return waiting((int) plan.invokeExact(at, x, z, far, horizon)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        int[] taken(int id, int low) { try { return waiting((int) taken.invokeExact(at, id, low)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** The next mesh: level of detail and where it is. It lasts until taken is called. */ record Next(int lod, int x, int z, engine.gfx.MeshData m) { }
        Next next() {
            try { int kind = (int) next.invokeExact(at, MemorySegment.ofArray(mesh)); if (kind == 0) return null; long[] o = mesh; var m = part(o, 2, 10, 12, 19); m.nSolid = (int) o[14]; m.nCut = (int) o[15]; m.nWater = (int) o[16]; m.glass = (int) o[17]; m.wetGlass = (int) o[18];
                if (o[7] > 0) { var d = m.deep = part(o, 6, -1, -1, 21); d.nSolid = (int) o[9]; d.dark = true; } return new Next(kind - 1, (int) o[0], (int) o[1], m); } catch (Throwable t) { throw bad(t); } finally { hold(); }
        }
        private static engine.gfx.MeshData part(long[] o, int v, int g, int l, int y) {
            var m = new engine.gfx.MeshData(); m.raw = new java.nio.IntBuffer[]{ints(o[v], o[v + 1]), ints(o[v + 2], o[v + 3]), g < 0 ? ints(0, 0) : ints(o[g], o[g + 1]), l < 0 ? ints(0, 0) : ints(o[l], o[l + 1])}; m.nv = m.raw[0].capacity() / 7; m.ng = m.raw[2].capacity() / 4; m.nl = m.raw[3].capacity() / 5; m.y0 = Float.intBitsToFloat((int) o[y]); m.y1 = Float.intBitsToFloat((int) o[y + 1]); return m;
        }
        private int[] ask(int what) { try { return list((int) ask.invokeExact(at, what)); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Of the chunk that was taken last. */ int[] lights() { return ask(0); } int[] pieces() { int[] p = ask(1); return p.length == 0 ? null : p; }
        java.util.Set<Long> changed() { int[] l = ask(3); var s = new java.util.HashSet<Long>(); for (int i = 0; i < l.length; i += 2) s.add(Chunk.key(l[i], l[i + 1])); return s; }
        java.util.Map<Long, java.util.HashMap<Integer, Integer>> changes() { int[] l = ask(2); var m = new java.util.HashMap<Long, java.util.HashMap<Integer, Integer>>(); for (int i = 0; i < l.length; ) { var e = new java.util.HashMap<Integer, Integer>(); m.put(Chunk.key(l[i], l[i + 1]), e); int n = l[i + 2]; i += 3; for (; n > 0; n--, i += 2) e.put(l[i], l[i + 1]); } return m; }
        void again() { try { again.invokeExact(at); } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Meshed chunks, all chunks, and when asked for all: 1 when nothing is left to do, packed chunks, their mean size. */
        int[] counts(boolean all) { try { counts.invokeExact(at, of(five), all ? 1 : 0); return five; } catch (Throwable t) { throw bad(t); } finally { hold(); } }
        /** Whether blocks of the material library are among the changes. */
        boolean save(Path f, int seed) throws java.io.IOException { return file(save, f, seed) != 0; } void load(Path f, int seed) throws java.io.IOException { file(load, f, seed); }
        private int file(MethodHandle h, Path f, int seed) throws java.io.IOException {
            String why; try (Arena a = Arena.ofConfined()) { byte[] p = f.toAbsolutePath().toString().getBytes(java.nio.charset.StandardCharsets.UTF_8); var n = a.allocate(JAVA_INT); int r = (int) h.invokeExact(at, a.allocateFrom(JAVA_BYTE, p), p.length, seed, n); if (r >= 0) return r; int[] c = list(n.get(JAVA_INT, 0)); byte[] b = new byte[c.length]; for (int i = 0; i < b.length; i++) b[i] = (byte) c[i]; why = new String(b, java.nio.charset.StandardCharsets.UTF_8); } catch (Throwable t) { throw bad(t); } finally { hold(); }
            throw new java.io.IOException(why);
        }
    }
}
