package hp;
import static hp.Blocks.*;
import engine.core.*; import engine.gfx.*; import java.io.*; import java.nio.file.*; import java.util.*; import java.util.concurrent.*; import java.util.zip.*;

/** Streams chunks around the camera, applies edits, and answers questions about blocks, ground and light. */
public final class World implements Settle.Land {
    public final Gen.Shared shared; public final Jobs jobs; private final Renderer R; private final ConcurrentHashMap<Long, Chunk> chunks = new ConcurrentHashMap<>(); /** The generator of each thread. A thread keeps only the one of the latest world, so closed worlds can be forgotten. */ private static final ThreadLocal<Gen> OWN = new ThreadLocal<>(); private Gen own() { Gen o = OWN.get(); if (o == null || o.S != shared) OWN.set(o = new Gen(shared)); return o; } public final Gen main; private volatile boolean closed;
    private record Done(Chunk c, MeshData m, int version, int[] lights, int group, boolean deep) { } private record Tile(long key, MeshData m, int lod, int x, int z) { }
    private final ConcurrentLinkedQueue<Done> done = new ConcurrentLinkedQueue<>(); private final ConcurrentLinkedQueue<Tile> tiles = new ConcurrentLinkedQueue<>(); private final ArrayDeque<Done> wait = new ArrayDeque<>(); private final ArrayDeque<Tile> tileWait = new ArrayDeque<>(); private final HashMap<Long, Integer> tileObj = new HashMap<>(); private int[][] order = {}; private int view; private int meshing, generating; private final java.util.concurrent.atomic.AtomicInteger inGen = new java.util.concurrent.atomic.AtomicInteger(), inMesh = new java.util.concurrent.atomic.AtomicInteger();
    private final HashMap<Integer, int[]> groups = new HashMap<>(); private int groupNo; private final HashMap<Integer, ArrayList<Done>> held = new HashMap<>(); private final ConcurrentHashMap<Long, HashMap<Integer, Integer>> edits = new ConcurrentHashMap<>(); public int loaded, meshed; private int scx = 1 << 30, scz;
    /** Rust makes and keeps the chunks, or null when all of this happens here: stream.rs does the same, change both. */ final Core.Stream S; private final Thread home = Thread.currentThread();
    public World(int seed, Renderer r, Jobs j) { this(seed, Lands.WILD, r, j); } public World(int seed, Lands style, Renderer r, Jobs j) { this(seed,style,r,j,Gen.Generation.WILDS); }
    World(int seed, Lands style, Renderer r, Jobs j, Gen.Generation generation) { shared = new Gen.Shared(seed, style, generation); R = r; jobs = j; main = new Gen(shared); S = Core.on ? new Core.Stream(j.threads) : null; if (r != null) { r.vox.palette(palette()); r.blocky = CUBIC; } }
    static int[] palette() { int[] p = new int[2 * (256 + LIBS)]; for (int at = 0; at < 256 + LIBS; at++) { int i = at < 256 ? at : LIB0 + at - 256, k = KIND[i], t = k == K_SMOOTH ? CUBIC ? 2 : 1 : k == K_CUBE ? 2 : k == K_LEAF ? 3 : k == K_TRUNK ? 2 : 0; if (i == GLASS) t = 0; int[] m = MAT[i]; int c = m == null ? 0x808080 : m[0] | m[1] << 8 | m[2] << 16; if (i == GRASS) c = 0x6f | 0x9c << 8 | 0x3c << 16; int e = 0, lv = Math.max(EMW[i], EMC[i]); if (lv > 0) { e = EMW[i] >= EMC[i] ? 0xff | 0xb0 << 8 | 0x5a << 16 : 0x7a | 0xee << 8 | 0xff << 16; if (i == CRYSTAL_PINK) e = 0xf0 | 0x80 << 8 | 0xff << 16; if (i == MOONSILVER) e = 0xc0 | 0xa0 << 8 | 0xff << 16; if (i == STARMETAL) e = 0x90 | 0x70 << 8 | 0xff << 16; if (i == RUBY) e = 0xff | 0x40 << 8 | 0x50 << 16; if (i == LAVA) e = 0xff | 0x78 << 8 | 0x20 << 16; if (t == 0) t = 4; if (CRYSTAL[i] != null) lv = lv / 2; } p[at * 2] = c & 0xffffff | t << 24 | (i < 256 ? Grounds.of(i) << 27 : 0); p[at * 2 + 1] = e | lv << 24; if (at >= 256 && SEE[at - 256] > 0) { int s = SEE[at - 256], q = TINT[at - 256]; p[at * 2] = c & 0xffffff | (s == GRATE ? 2 : 0) << 24 | (PANE[at - 256] ? 1 << 27 : 0) | s << 28; if (lv == 0) p[at * 2 + 1] = q >> 16 & 255 | q & 0xff00 | (q & 255) << 16; } } return p; }
    private static final boolean[] LISTED = new boolean[256]; static { Library.ready(); LISTED[LIB] = LISTED[LIB_X] = LISTED[LIB_Z] = true; for (int i : new int[]{TORCH, LANTERN, LAMP, GLOWFRUIT, BIGGLOW, GLOWCAP, RUNESTONE, CRYSTAL_CYAN, CRYSTAL_PINK, MOONBLOOM, LUMINITE, EMBERITE, STARMETAL}) LISTED[i] = true; }

    /** This thread's own generator. */ public Gen gen() { return own(); }
    // ---- queries
    public Chunk chunk(int cx, int cz) { return chunks.get(Chunk.key(cx, cz)); } private Chunk last; private Chunk at(int x, int z) { if (S != null && Thread.currentThread() != home) return chunk(x >> 5, z >> 5); int cx = x >> 5, cz = z >> 5; Chunk c = last; if (c != null && c.cx == cx && c.cz == cz && c.state == Chunk.READY) return c; c = chunk(cx, cz); if (c == null || c.state != Chunk.READY) return null; last = c; c.used = true; if (S != null) c.tAt = c.dAt = c.lightAt = 0; /* asks anew, which says that it is used */ return c; }
    /** Voxel | density << 16, or -1 where there is no chunk. y lies in the world. Any thread. */
    private int both(int x, int y, int z) { if (S != null && Thread.currentThread() != home) return S.get(x, y, z); Chunk c = at(x, z); if (c == null) return -1; int i = Chunk.idx(x & 31, y, z & 31); return c.cell(i) | (c.dens(i) & 255) << 16; }
    /** Level of the natural water in a column, 0 when it is dry. */
    public float level(int x, int z) { Chunk c = at(x, z); if (c == null) return 0; int i = (x & 31) + (z & 31) * CS; if (c.level[i] <= 0 && S != null && Thread.currentThread() != home) return id(x, SEA - 1, z) == WATER && id(x, SEA, z) != WATER ? SEA - .12f : 0; return c.surface(i); }
    /** Current at a point: along x and z in m/s; the third value is 1 inside a waterfall. */
    public void current(int x, int z, double y, double[] out) {
        out[0] = out[1] = out[2] = 0; Chunk c = at(x, z); if (c == null) return; int i = (x & 31) + (z & 31) * CS; if (c.level[i] <= 0) return; out[0] = c.flowX[i] / 32.0; out[1] = c.flowZ[i] / 32.0;
        float[] f = c.falls; for (int k = 0; k < f.length; k += Chunk.FALL) { double qx = x + .5 - f[k], qz = z + .5 - f[k + 1], a = qx * f[k + 2] + qz * f[k + 3], s = qz * f[k + 2] - qx * f[k + 3]; if (a > -.4 && a < 1.9 && Math.abs(s) < f[k + 4] && y > f[k + 6] + .2 && y < f[k + 5]) out[2] = 1; }
    }
    /** Cells of town gates, which people pass even when they are shut. */ public final Set<Long> gates = java.util.concurrent.ConcurrentHashMap.newKeySet();
    public boolean ready(double x, double z) { return at((int) Math.floor(x), (int) Math.floor(z)) != null; } public int get(int x, int y, int z) { if (y < 0) return BEDROCK; if (y >= H) return AIR; if (S != null && Thread.currentThread() != home) { int q = S.get(x, y, z); return q < 0 ? BEDROCK | PLACED : q & 0xffff; } Chunk c = at(x, z); return c == null ? BEDROCK | PLACED : c.cell(Chunk.idx(x & 31, y, z & 31)); } public int id(int x, int y, int z) { return get(x, y, z) & 255; } /** Stored density, used to undo edits exactly. */ public int raw(int x, int y, int z) { if (y < 0 || y >= H) return 0; int q = both(x, y, z); return q < 0 ? 0 : (byte) (q >> 16); }
    private float den(int x, int y, int z) { if (y < 0) return 127; if (y >= H) return -127; int q = both(x, y, z); if (q < 0) return -1; int d = (byte) (q >> 16); if (KV[q & 0xffff] == K_SMOOTH) return d < 1 ? 1 : d; return d < -127 ? -127 : d > -1 ? -1 : d; }
    /** Smooth ground density at a point: positive inside the ground. */
    public double density(double x, double y, double z) { if (CUBIC) return -1; x -= .5; y -= .5; z -= .5; int ix = (int) Math.floor(x), iy = (int) Math.floor(y), iz = (int) Math.floor(z); double fx = x - ix, fy = y - iy, fz = z - iz, r = 0; for (int k = 0; k < 8; k++) { double w = ((k & 1) != 0 ? fx : 1 - fx) * ((k & 2) != 0 ? fy : 1 - fy) * ((k & 4) != 0 ? fz : 1 - fz); if (w > 0) r += w * den(ix + (k & 1), iy + (k >> 1 & 1), iz + (k >> 2)); } return r; }
    public double[] normal(double x, double y, double z) { if (CUBIC) return new double[]{0, 1, 0}; double e = .35, a = density(x - e, y, z) - density(x + e, y, z), b = density(x, y - e, z) - density(x, y + e, z), c = density(x, y, z - e) - density(x, y, z + e), l = Math.sqrt(a * a + b * b + c * c); return l < 1e-6 ? new double[]{0, 1, 0} : new double[]{a / l, b / l, c / l}; }
    /** Is this point inside something solid (ground or block)? */
    public boolean solidAt(double x, double y, double z) { int ix = (int) Math.floor(x), iy = (int) Math.floor(y), iz = (int) Math.floor(z), v = get(ix, iy, iz); for (float[] b : boxes(v)) if (x - ix >= b[0] && x - ix <= b[3] && y - iy >= b[1] && y - iy <= b[4] && z - iz >= b[2] && z - iz <= b[5]) return true; return density(x, y, z) > 0; }
    /** Height of the first solid surface at or below y, or -1. */
    public double floor(double x, double y, double z) { int ix = (int) Math.floor(x), iz = (int) Math.floor(z); for (double q = y; q > 0; q -= .25) if (solidAt(x, q, z)) { double a = q, b = q + .25; for (int k = 0; k < 6; k++) { double m = (a + b) / 2; if (solidAt(x, m, z)) a = m; else b = m; } return b; } return -1; }
    /** Sky, warm and cool light, 0 to 1. */
    public double[] light(double x, double y, double z) { int ix = (int) Math.floor(x), iy = (int) Math.floor(y), iz = (int) Math.floor(z); Chunk c = at(ix, iz); if (c == null || iy >= H || !c.bright()) return new double[]{1, 0, 0}; if (iy < 0) return new double[3]; int l = c.lit(Chunk.idx(ix & 31, iy, iz & 31)); return new double[]{(l >> 12) / 15.0, (l >> 8 & 15) / 15.0, (l >> 4 & 15) / 15.0}; }
    public int biome(double x, double z) { Chunk c = at((int) Math.floor(x), (int) Math.floor(z)); return c == null ? -1 : c.bio[((int) Math.floor(x) & 31) + ((int) Math.floor(z) & 31) * CS]; }

    // ---- edits
    private final ArrayList<int[]> pending = new ArrayList<>(); private int depth; public void begin() { if (S != null) heed(S.group(true)); else depth++; } public void end() { if (S != null) heed(S.group(false)); else if (--depth == 0) flush(); }
    /** density: 0 keeps the natural value, -128 marks dug-out space. */
    public void set(int x, int y, int z, int v, int density) { if (S != null) { heed(S.set(x, y, z, v, density)); return; } if (y < 1 || y >= H) return; Chunk c = at(x, z); if (c == null) return; int i = Chunk.idx(x & 31, y, z & 31); short[] ct = c.t(); byte[] cd = c.d(); ct[i] = (short) v; if (density != 0) cd[i] = (byte) density; edits.computeIfAbsent(Chunk.key(c.cx, c.cz), k -> new HashMap<>()); var e = edits.get(Chunk.key(c.cx, c.cz)); synchronized (e) { e.put(i, v & 0xffff | (cd[i] & 255) << 16); } pending.add(new int[]{x, z});
        if ((v & 255) == WATER || (v & 255) == LAVA) {
            begin();
            for (int[] d : FACES) {
                int a=x+d[0], b=y+d[1], f=z+d[2];
                if ((v & 255) == WATER && id(a,b,f)==LAVA) set(a,b,f,OBSIDIAN,0);
                if ((v & 255) == LAVA && id(a,b,f)==WATER) { set(x,y,z,OBSIDIAN,0); break; }
            }
            end();
        }
        if (depth == 0) flush(); }
    private void flush() { if (pending.isEmpty()) return; TreeSet<Long> cs = new TreeSet<>(); for (int[] p : pending) for (int cz = p[1] - 16 >> 5; cz <= p[1] + 16 >> 5; cz++) for (int cx = p[0] - 16 >> 5; cx <= p[0] + 16 >> 5; cx++) cs.add(Chunk.key(cx, cz)); HashSet<Long> direct = new HashSet<>(); for (int[] p : pending) direct.add(Chunk.key(p[0] >> 5, p[1] >> 5)); pending.clear(); int g = ++groupNo, n = 0; for (long k : cs) { Chunk c = chunks.get(k); if (c == null || c.state != Chunk.READY) continue; c.version++; if (c.obj < 0) continue; if (mesh(c, 0, g)) n++; } if (n > 0) groups.put(g, new int[]{n}); for (long k : direct) { Chunk c = chunks.get(k); if (c != null && R != null && R.vox.has(c.cx, c.cz)) R.vox.upload(c.cx, c.cz, c.t(), CUBIC ? null : c.d(), null); } }

    // ---- streaming
    private void order(int v) { view = v; ArrayList<int[]> l = new ArrayList<>(); for (int z = -v - 1; z <= v + 1; z++) for (int x = -v - 1; x <= v + 1; x++) if (x * x + z * z <= (v + 1.5) * (v + 1.5)) l.add(new int[]{x, z, x * x + z * z}); l.sort(Comparator.comparingInt(a -> a[2])); order = l.toArray(new int[0][]); }
    private void generate(Chunk c, int prio) { c.state = Chunk.GENERATING; inGen.incrementAndGet(); jobs.submit(prio, () -> { try { if (closed) return; own().generate(c); var e = edits.get(Chunk.key(c.cx, c.cz)); if (e != null) synchronized (e) { for (var q : e.entrySet()) { c.T[q.getKey()] = (short) (int) q.getValue(); c.D[q.getKey()] = (byte) (q.getValue() >> 16); } } cool(c); c.state = Chunk.READY; borders.add(c); } finally { inGen.decrementAndGet(); } }, this); }
    private boolean mesh(Chunk c, int prio, int group) {
        Chunk[] n = new Chunk[9]; for (int k = 0; k < 9; k++) { n[k] = chunk(c.cx - 1 + k % 3, c.cz - 1 + k / 3); if (n[k] == null || n[k].state != Chunk.READY) return false; } int v = c.version; boolean deep = Math.hypot(c.cx - ccx, c.cz - ccz) <= DEEP + 1; c.jobVersion = v; c.jobDeep = deep; inMesh.incrementAndGet();
        jobs.submit(prio, () -> { MeshData m = null; int[] li = {}; try { if (closed) return; Mesher me = mesher(); try { m = me.mesh(n, deep); } finally { free(me); } c.fixed = Furniture.find(n); short[] ct = c.t(); int[] a = new int[4 * 96]; int cn = 0, seen = 0; for (int i = 0; i < VOX && cn < 96; i++) { int id = ct[i] & 255; if (id > 15 && LISTED[id] && lib(id) && EMW[id = what(ct[i])] + EMC[id] == 0) continue; if (id > 15 && (id >= LIB0 || LISTED[id]) && (id != GLOWCAP && id != MOONBLOOM && id != LUMINITE || (seen++ % 3) == 0)) { int y = i & H - 1, x = i >> HB & 31, z = i >> HB + 5, lv = Math.max(EMW[id], EMC[id]), col = EMW[id] >= EMC[id] ? 0xff | 0xa8 << 8 | 0x54 << 16 : id == CRYSTAL_PINK ? 0xf0 | 0x80 << 8 | 0xff << 16 : 0x74 | 0xec << 8 | 0xff << 16; a[cn * 4] = c.cx * CS + x; a[cn * 4 + 1] = id == BIGGLOW ? y + 2 : y; a[cn * 4 + 2] = c.cz * CS + z; a[cn * 4 + 3] = col | lv << 24; cn++; } } li = Arrays.copyOf(a, cn * 4); } finally { inMesh.decrementAndGet(); done.add(new Done(c, m, v, li, group, deep)); } }, this); return true;
    }
    private void bit(int x, int z, int b, boolean on) { int i = (x & 63) + (z & 63) * 64; byte o = R.mask[i]; R.mask[i] = (byte) (on ? o | b : o & ~b); if (o != R.mask[i]) R.maskDirty = true; }
    /** Up to this distance in chunks, the parts of the ground that no daylight reaches are kept on the graphics card. */ private static final int DEEP = 6; private int ccx, ccz;
    private void dropDeep(Chunk c) { if (c.deepObj >= 0) R.scene.remove(c.deepObj); c.deepObj = -1; c.deep = c.jobDeep = false; }
    private boolean apply(Done d) {
        Chunk c = d.c; if (d.m == null || chunks.get(Chunk.key(c.cx, c.cz)) != c) return true; if (d.version < c.meshedVersion) return true;
        // A distant mesh contains opaque plugs across dark passages. Replace it in full
        // when approaching, otherwise the plugs survive in front of the detailed interior.
        if (d.version == c.meshedVersion && c.obj >= 0 && (!d.deep || c.deep)) return true;
        int id = R.scene.add(d.m, c.cx * CS, 0, c.cz * CS, 1024, 0), low = -1; if (id < 0) return false; if (d.m.deep != null && (low = R.scene.force(d.m.deep, c.cx * CS, 0, c.cz * CS, 1024, 0)) < 0) { R.scene.remove(id); return false; }
        if (c.deepObj >= 0) R.scene.remove(c.deepObj); c.deepObj = low; c.deep = d.deep; if (c.obj >= 0) R.scene.remove(c.obj); else { bit(c.cx, c.cz, 1, true); meshed++; } c.obj = id; c.meshedVersion = d.version; c.light(d.m.light); c.lights = d.lights; if (R.vox.has(c.cx, c.cz)) { R.vox.light(c.cx, c.cz, c.light()); R.vox.setLights(c.cx, c.cz, c.lights); } return true;
    }
    // ---- memory: builders are shared, and chunks nobody is near are packed
    private final java.util.concurrent.Semaphore builders = new java.util.concurrent.Semaphore(18); private final ConcurrentLinkedDeque<Mesher> idle = new ConcurrentLinkedDeque<>(); private int calm;
    private Mesher mesher() { builders.acquireUninterruptibly(); Mesher m = idle.pollFirst(); return m != null ? m : new Mesher(new Gen(shared)); } private void free(Mesher m) { if (!closed) idle.addFirst(m); builders.release(); }
    private record Cold(Chunk c, byte[] z, int version) { } private final ConcurrentLinkedQueue<Cold> packed = new ConcurrentLinkedQueue<>(); private int beat; private static final int WARM = 4, COLD = 6;
    private boolean finished(int cx, int cz, int px, int pz) { int dx = cx - px, dz = cz - pz; if (dx * dx + dz * dz > view * view) return true; Chunk c = chunk(cx, cz); return c != null && c.meshedVersion == c.version; }
    private void thrift(int px, int pz) {
        Cold q; while ((q = packed.poll()) != null) { q.c.packing = false; if (q.z != null && q.c.version == q.version && chunks.get(Chunk.key(q.c.cx, q.c.cz)) == q.c && Math.max(Math.abs(q.c.cx - px), Math.abs(q.c.cz - pz)) > WARM) q.c.cool(q.z); }
        if (jobs.pending() == 0 && inMesh.get() == 0) { if (++calm == 600) while (idle.size() > 3) idle.pollLast(); } else calm = 0; if (++beat % 12 != 0) return; int room = 48;
        for (Chunk c : chunks.values()) { if (c.state != Chunk.READY || c.packing) continue; int d = Math.max(Math.abs(c.cx - px), Math.abs(c.cz - pz)); if (d <= WARM) { if (c.cold()) { c.packing = true; jobs.submit(4, () -> { c.warm(); packed.add(new Cold(c, null, 0)); }, this); } continue; } if (c.used) { c.used = false; continue; } if (d <= COLD || c.cold() || room <= 0) continue; boolean all = true; for (int k = 0; k < 9 && all; k++) all = finished(c.cx - 1 + k % 3, c.cz - 1 + k / 3, px, pz); if (!all) continue; room--; c.packing = true; int v = c.version; jobs.submit(6, () -> packed.add(new Cold(c, c.pack(), v)), this); }
    }
    /** For tests: how many chunks are packed, and their mean size in bytes. */ public long[] packing() { if (S != null) { int[] q = S.counts(true); return new long[]{q[3], q[1], q[4]}; } long n = 0, s = 0; for (Chunk c : chunks.values()) if (c.cold()) { n++; s += c.coldSize(); } return new long[]{n, chunks.size(), n == 0 ? 0 : s / n}; }
    /** Runs once per frame on the main thread. */
    private static final int[][] FACES = {{1,0,0},{-1,0,0},{0,0,1},{0,0,-1},{0,1,0},{0,-1,0}};
    private final Queue<Chunk> borders = new ConcurrentLinkedQueue<>();
    // The generator owns this array until READY. Other chunks are touched only on the main thread.
    private static void cool(Chunk c) {
        short[] t = c.T;
        for (int i=0;i<t.length;i++) if ((t[i]&255)==LAVA) {
            int x=i>>HB&31, y=i&(H-1), z=i>>(HB+5);
            if (x>0 && (t[i-H]&255)==WATER || x<31 && (t[i+H]&255)==WATER ||
                z>0 && (t[i-H*32]&255)==WATER || z<31 && (t[i+H*32]&255)==WATER ||
                y>0 && (t[i-1]&255)==WATER || y<H-1 && (t[i+1]&255)==WATER) t[i]=OBSIDIAN;
        }
    }
    private void coolBorders() {
        for (Chunk c; (c=borders.poll())!=null;) {
            if (chunk(c.cx,c.cz)!=c) continue;
            for (int f=0;f<4;f++) {
                int dx=FACES[f][0], dz=FACES[f][2];
                Chunk n=chunk(c.cx+dx,c.cz+dz);
                if (n==null || n.state!=Chunk.READY) continue;
                short[] a=c.t(), b=n.t();
                for (int s=0;s<32;s++) {
                    int x=dx==0?s:dx>0?31:0,z=dz==0?s:dz>0?31:0;
                    int u=Chunk.idx(x,0,z), v=Chunk.idx((x+dx)&31,0,(z+dz)&31);
                    for(int y=1;y<H;y++) {
                        int A=a[u+y]&255,B=b[v+y]&255;
                        if(A==LAVA && B==WATER) set(32*c.cx+x,y,32*c.cz+z,OBSIDIAN,0);
                        if(B==LAVA && A==WATER) set(32*c.cx+x+dx,y,32*c.cz+z+dz,OBSIDIAN,0);
                    }
                }
            }
        }
    }
    /** Does what Rust asks for, see event in stream.rs. */
    private void heed(int[] e) {
        if (e != null) for (int i = 0; i < e.length; ) { int what = e[i++]; if (what == 1) { R.scene.remove(e[i++]); continue; } int cx = e[i++], cz = e[i++]; Chunk c = chunk(cx, cz);
            switch (what) {
                case 2 -> bit(cx, cz, e[i++], e[i++] != 0);
                case 3 -> { if (c != null) c.tAt = c.dAt = c.lightAt = 0; R.vox.dropLights(cx, cz); chunks.remove(Chunk.key(cx, cz)); if (last == c) last = null; }
                case 4 -> { if (c != null) c.tAt = c.dAt = c.lightAt = 0; }
                case 5 -> { if (c != null && R.vox.has(cx, cz) && S.cells(c)) R.vox.upload(cx, cz, Core.bytes(c.tAt, VOX * 2L), CUBIC ? null : Core.bytes(c.dAt, VOX), null); }
                case 6 -> { Chunk n = S.chunk(cx, cz); if (n != null) chunks.put(Chunk.key(cx, cz), n); }
                case 7 -> { Log.info("chunk " + cx + " " + cz + " is filled with Java"); jobs.submit(5, () -> { Chunk n = new Chunk(cx, cz); own().inJava(n); later.add(n); }, this); }
                default -> Log.error((what == 8 ? "the mesh of chunk " : "the far land at ") + cx + " " + cz + " could not be built", null);
            }
        }
    }
    /** For tests without a renderer: takes over the chunks that Rust has now. */ void known(double x, double z, int r) { chunks.clear(); last = null; int cx = (int) Math.floor(x) >> 5, cz = (int) Math.floor(z) >> 5; for (int a = cx - r; a <= cx + r; a++) for (int b = cz - r; b <= cz + r; b++) { Chunk c = S.chunk(a, b); if (c != null) chunks.put(Chunk.key(a, b), c); } }
    /** Chunks that Java had to make, on their way back. */ private final Queue<Chunk> later = new ConcurrentLinkedQueue<>();
    /** The same as below when Rust keeps the chunks: it says what to do, and this hands meshes to the renderer. */
    private void stream(double x, double z, long uploadBytes) {
        S.ready(shared); for (Chunk c; (c = later.poll()) != null; ) S.give(c); if (view != R.q.viewChunks) order(R.q.viewChunks); int cx = (int) Math.floor(x) >> 5, cz = (int) Math.floor(z) >> 5; ccx = cx; ccz = cz; R.scene.beginFrame(uploadBytes); heed(S.update(x, z, view));
        for (Core.Stream.Next n; (n = S.next()) != null; ) {
            int lod = n.lod(), size = lod == 0 ? CS : 64 << 2 * lod, X = n.x() * size, Z = n.z() * size, scale = lod == 0 ? 1024 : lod == 1 ? 240 : lod == 2 ? 60 : 15, id = R.scene.add(n.m(), X, 0, Z, scale, lod), low = -1; if (id >= 0 && n.m().deep != null && (low = R.scene.force(n.m().deep, X, 0, Z, scale, lod)) < 0) { R.scene.remove(id); id = -1; }
            heed(S.taken(id, low)); if (id < 0) break; if (lod > 0) continue; Chunk c = chunk(n.x(), n.z()); if (c == null) continue; c.obj = id; c.lights = S.lights(); c.fixed = S.pieces(); if (R.vox.has(c.cx, c.cz) && S.cells(c)) { R.vox.light(c.cx, c.cz, Core.bytes(c.lightAt, VOX * 2L)); R.vox.setLights(c.cx, c.cz, c.lights); }
        }
        heed(S.plan(x, z, R.q.farTiles, R.q.horizon)); int up = 0;
        for (int[] o : order) { if (o[2] > 50) break; if (o[0] < -4 || o[0] > 3 || o[1] < -4 || o[1] > 3) continue; Chunk c = chunk(cx + o[0], cz + o[1]); if (c != null && c.obj >= 0 && !R.vox.has(c.cx, c.cz) && S.cells(c) && c.lightAt != 0) { R.vox.upload(c.cx, c.cz, Core.bytes(c.tAt, VOX * 2L), CUBIC ? null : Core.bytes(c.dAt, VOX), Core.bytes(c.lightAt, VOX * 2L)); R.vox.setLights(c.cx, c.cz, c.lights); if (++up >= (o[2] <= 2 ? 3 : 1)) break; } }
        int[] n = S.counts(false); meshed = n[0]; loaded = n[1];
    }
    public void update(double x, double z, long uploadBytes) {
        if (S != null) { stream(x, z, uploadBytes); return; }
        coolBorders();
        if (view != R.q.viewChunks) order(R.q.viewChunks); int cx = (int) Math.floor(x) >> 5, cz = (int) Math.floor(z) >> 5; ccx = cx; ccz = cz; R.scene.beginFrame(uploadBytes); loaded = chunks.size(); thrift(cx, cz);
        // edits first, whole groups at once so no seam ever shows
        Done d; while ((d = done.poll()) != null) { if (d.group > 0) held.computeIfAbsent(d.group, k -> new ArrayList<>()).add(d); else wait.add(d); } for (var it = held.entrySet().iterator(); it.hasNext(); ) { var e = it.next(); int[] want = groups.get(e.getKey()); if (want == null || e.getValue().size() < want[0]) continue; boolean ok = true; for (var i = e.getValue().iterator(); i.hasNext(); ) { if (apply(i.next())) i.remove(); else { ok = false; break; } } if (ok) { groups.remove(e.getKey()); it.remove(); } else want[0] = e.getValue().size(); }
        while (!wait.isEmpty() && apply(wait.peek())) wait.poll(); Tile t; while ((t = tiles.poll()) != null) tileWait.add(t); while (!tileWait.isEmpty()) { t = tileWait.peek(); if (!tileObj.containsKey(t.key)) { tileWait.poll(); continue; } int id = R.scene.add(t.m, t.x, 0, t.z, t.lod == 1 ? 240 : t.lod == 2 ? 60 : 15, t.lod); if (id < 0) break; tileObj.put(t.key, id); if (t.lod == 1) bit(t.x >> 8, t.z >> 8, 2, true); if (t.lod == 2) bit(t.x >> 10, t.z >> 10, 4, true); tileWait.poll(); }
        int back = wait.size() + done.size(), limG = back > 60 ? 0 : jobs.threads * 4, limM = Math.max(0, jobs.threads * 3 - back); for (int[] o : order) { int a = cx + o[0], b = cz + o[1]; long k = Chunk.key(a, b); Chunk c = chunks.get(k); if (c == null) { if (inGen.get() >= limG) break; c = new Chunk(a, b); chunks.put(k, c); generate(c, 10 + o[2]); } else if (c.state == Chunk.READY && o[2] <= view * view && (c.jobVersion != c.version || !c.jobDeep && o[2] <= DEEP * DEEP) && inMesh.get() < limM) mesh(c, 8 + o[2], 0); }
        int up = 0; for (int[] o : order) { if (o[2] > 50) break; if (o[0] < -4 || o[0] > 3 || o[1] < -4 || o[1] > 3) continue; Chunk c = chunk(cx + o[0], cz + o[1]); if (c != null && c.obj >= 0 && c.light() != null && !R.vox.has(c.cx, c.cz)) { R.vox.upload(c.cx, c.cz, c.t(), CUBIC ? null : c.d(), c.light()); R.vox.setLights(c.cx, c.cz, c.lights); if (++up >= (o[2] <= 2 ? 3 : 1)) break; } }
        if (cx != scx || cz != scz) { scx = cx; scz = cz; int keep = (view + 3) * (view + 3); for (Chunk c : chunks.values()) { int dx = c.cx - cx, dz = c.cz - cz; if (dx * dx + dz * dz > (DEEP + 2) * (DEEP + 2)) dropDeep(c); if (dx * dx + dz * dz > keep && c.state != Chunk.GENERATING) { if (c.obj >= 0) { R.scene.remove(c.obj); c.obj = -1; bit(c.cx, c.cz, 1, false); meshed--; } R.vox.dropLights(c.cx, c.cz); chunks.remove(Chunk.key(c.cx, c.cz)); if (last == c) last = null; } } far(x, z); } pump();
    }
    /** Far land is built bit by bit, never more than the graphics card can take over soon. */
    private record Far(int prio, long key, Runnable r) { } private final ArrayList<Far> todo = new ArrayList<>(); private final java.util.concurrent.atomic.AtomicInteger flying = new java.util.concurrent.atomic.AtomicInteger();
    private void pump() { int n = 0; while (n < todo.size() && flying.get() + tiles.size() + tileWait.size() < 40) { Far f = todo.get(n++); if (!tileObj.containsKey(f.key)) continue; flying.incrementAndGet(); jobs.submit(f.prio, f.r, this); } if (n > 0) todo.subList(0, n).clear(); }
    private void far(double x, double z) {
        HashSet<Long> want = new HashSet<>(); int fr = R.q.farTiles; for (int lod = 1; lod <= 3; lod++) { int size = lod == 1 ? 256 : lod == 2 ? 1024 : 4096, r = lod == 1 ? 5 : lod == 2 ? fr : R.q.horizon, tx = (int) Math.floor(x / size), tz = (int) Math.floor(z / size); for (int dz = -r; dz <= r; dz++) for (int dx = -r; dx <= r; dx++) { if (dx * dx + dz * dz > (r + .5) * (r + .5)) continue; int X = (tx + dx) * size, Z = (tz + dz) * size, L = lod; long k = (long) lod << 60 | (long) (tx + dx & 0x3fffff) << 24 | tz + dz & 0xffffff; want.add(k); if (tileObj.containsKey(k)) continue; tileObj.put(k, -1); todo.add(new Far(40 + (dx * dx + dz * dz) * (lod == 1 ? 4 : lod == 2 ? 10 : 20), k, () -> { try { if (closed) return; Mesher me = mesher(); try { tiles.add(new Tile(k, me.lod(X, Z, L == 1 ? 4 : L == 2 ? 16 : 64, 64, L == 1), L, X, Z)); } finally { free(me); } } finally { flying.decrementAndGet(); } })); } } todo.sort(Comparator.comparingInt(Far::prio)); /* the nearest first */
        for (var it = tileObj.entrySet().iterator(); it.hasNext(); ) { var e = it.next(); if (want.contains(e.getKey())) continue; int id = e.getValue(); if (id >= 0) R.scene.remove(id); if (e.getKey() >>> 60 < 3) { int tx = (int) (e.getKey() << 18 >> 42), tz = (int) (e.getKey() << 40 >> 40); bit(tx, tz, e.getKey() >>> 60 == 1 ? 2 : 4, false); } it.remove(); }
    }
    /** The renderer's geometry memory was rebuilt (view distance changed): queue everything again. */
    public void remeshAll() { Arrays.fill(R.mask, (byte) 0); R.maskDirty = true; meshed = 0; if (S != null) S.again(); for (Chunk c : chunks.values()) { c.obj = c.deepObj = -1; c.deep = c.jobDeep = false; c.jobVersion = -1; c.meshedVersion = -1; } tileObj.clear(); todo.clear(); wait.clear(); tileWait.clear(); held.clear(); groups.clear(); scx = 1 << 30; }
    /** Shows the ground as blocks or as a smooth surface. Call it before the renderer's scene is made anew and everything is meshed again. */
    public void look(boolean blocks) { Blocks.look(blocks); R.vox.palette(palette()); R.blocky = blocks; for (Chunk c : chunks.values()) R.vox.forget(c.cx, c.cz); }
    public boolean settled() { if (S != null) return S.counts(true)[2] != 0 && later.isEmpty() && jobs.pending() == 0; return inGen.get() == 0 && inMesh.get() == 0 && done.isEmpty() && wait.isEmpty() && tileWait.isEmpty() && tiles.isEmpty() && todo.isEmpty() && flying.get() == 0 && jobs.pending() == 0 && meshed > 0; } public Collection<Chunk> all() { return chunks.values(); }
    /** Stops all work for this world and lets go of everything big, even if somebody still knows the world. */ public void close() { closed = true; if (S != null) S.close(); jobs.drop(this); chunks.clear(); idle.clear(); if (OWN.get() != null && OWN.get().S == shared) OWN.remove(); jobs.each(OWN::remove); }

    /** What differs from the generated world, by chunk and cell: voxel | density << 16. */ Map<Long, HashMap<Integer, Integer>> edits() { if (S != null) return S.changes(); var m = new HashMap<Long, HashMap<Integer, Integer>>(); edits.forEach((k, e) -> m.put(k, new HashMap<>(e))); return m; } /** Chunks somebody has changed. */ Set<Long> edited() { return S != null ? S.changed() : edits.keySet(); }

    // ---- saving: only what differs from the generated world
    /** Blocks of the material library were among the edits last saved. */ boolean library;
    public void save(Path f) throws IOException { if (S != null) { library = S.save(f, shared.seed); return; } library = false; Path t = f.resolveSibling(f.getFileName() + ".tmp"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(new GZIPOutputStream(Files.newOutputStream(t))))) { o.writeInt(0x48504b31); o.writeInt(shared.seed); o.writeInt(edits.size()); for (var e : edits.entrySet()) synchronized (e.getValue()) { o.writeLong(e.getKey()); o.writeInt(e.getValue().size()); for (var q : e.getValue().entrySet()) { o.writeInt(q.getKey()); o.writeInt(q.getValue()); library |= lib(q.getValue()); } } } Files.move(t, f, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE); }
    public void load(Path f) throws IOException { if (S != null) { S.load(f, shared.seed); return; } try (DataInputStream i = new DataInputStream(new BufferedInputStream(new GZIPInputStream(Files.newInputStream(f))))) { if (i.readInt() != 0x48504b31) throw new IOException("not a Hollowpeak world"); if(i.readInt()!=shared.seed) throw new IOException("Mismatched terrain and player seeds"); int n = i.readInt(); for (int k = 0; k < n; k++) { long key = i.readLong(); int m = i.readInt(); HashMap<Integer, Integer> e = new HashMap<>(m * 2); for (int q = 0; q < m; q++) e.put(i.readInt(), i.readInt()); edits.put(key, e); } } }
}
