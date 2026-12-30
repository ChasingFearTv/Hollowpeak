package hp;
import static hp.Blocks.*;
import java.util.Arrays;

/** One 32x256x32 column of the world. Voxels are written by a generator thread, then only by the main thread. */
public final class Chunk {
    public static final int EMPTY = 0, GENERATING = 1, READY = 2;
    public final int cx, cz;
    /* The generator writes these two directly; everyone else asks t() and d(), because chunks far from the hero are kept packed. */
    volatile short[] T;   // voxel: id | shape << 8 | PLACED
    volatile byte[] D;     // density of the smooth ground, >0 inside, -128 = dug out by the player
    private volatile short[] light;        // sky << 12 | warm << 8 | cool << 4 | open
    private volatile byte[] cold; /** Is somebody packing it right now (main thread)? */ boolean packing; /** Somebody looked into it lately. */ boolean used;
    /** Who keeps the cells when Rust does, and where they are at the moment, see Core.Stream.cells. Main thread only. */ Core.Stream home; long tAt, dAt, lightAt;
    /** One voxel, its density and its light; light is -1 as long as there is none. Main thread only. */
    int cell(int i) { return home == null ? t()[i] & 0xffff : tAt != 0 || home.cells(this) ? Core.word(tAt + 2L * i) : BEDROCK | PLACED; }
    int dens(int i) { return home == null ? d()[i] : dAt != 0 || home.cells(this) ? Core.octet(dAt + i) : 0; }
    int lit(int i) { if (home == null) { short[] l = light(); return l == null ? -1 : l[i] & 0xffff; } return (tAt != 0 || home.cells(this)) && lightAt != 0 ? Core.word(lightAt + 2L * i) : -1; }
    /** Is its light known? */ boolean bright() { return home == null ? light() != null : (tAt != 0 || home.cells(this)) && lightAt != 0; }
    public short[] t() { if (home != null) { short[] a = new short[VOX]; for (int i = 0; i < VOX; i++) a[i] = (short) cell(i); return a; } for (;;) { short[] v = T; if (v != null) return v; warm(); } }
    public byte[] d() { if (home != null) { byte[] a = new byte[VOX]; for (int i = 0; i < VOX; i++) a[i] = (byte) dens(i); return a; } for (;;) { byte[] v = D; if (v != null) return v; warm(); } }
    /** Light of every cell, or null before the chunk was meshed. */ public short[] light() { if (cold != null) warm(); return light; }
    void light(short[] l) { warm(); light = l; } public boolean cold() { return cold != null; } public int coldSize() { byte[] c = cold; return c == null ? 0 : c.length; }
    /** Unpacks the cells again; any thread may ask. */
    synchronized void warm() {
        byte[] c = cold; if (c == null) return; short[] t = new short[VOX], l = c[0] == 0 ? null : new short[VOX]; byte[] d = new byte[VOX]; int[] p = {1}; shorts(c, p, t); for (int i = 0; i < VOX; ) { int n = length(c, p); Arrays.fill(d, i, i += n, c[p[0]++]); } if (l != null) shorts(c, p, l); light = l; D = d; T = t; cold = null;
    }
    private static void shorts(byte[] c, int[] p, short[] o) { for (int i = 0; i < VOX; ) { int n = length(c, p), v = c[p[0]] & 255 | c[p[0] + 1] << 8; p[0] += 2; Arrays.fill(o, i, i += n, (short) v); } }
    private static int length(byte[] c, int[] p) { int n = 0, s = 0, b; do { b = c[p[0]++]; n |= (b & 127) << s; s += 7; } while (b < 0); return n; }
    /** The cells as runs of equal values, about a tenth of the size. */
    byte[] pack() {
        short[] t = T, l = light; byte[] d = D; if (t == null || d == null) return null; byte[] o = new byte[1 << 18]; int n = 1; o[0] = (byte) (l == null ? 0 : 1);
        for (int k = 0; k < (l == null ? 2 : 3); k++) for (int i = 0; i < VOX; ) { int j = i + 1, v; if (k == 1) { v = d[i]; while (j < VOX && d[j] == v) j++; } else { short[] a = k == 0 ? t : l; v = a[i]; while (j < VOX && a[j] == v) j++; } if (n + 8 > o.length) o = Arrays.copyOf(o, o.length * 2); int r = j - i; while (r > 127) { o[n++] = (byte) (r | 128); r >>>= 7; } o[n++] = (byte) r; o[n++] = (byte) v; if (k != 1) o[n++] = (byte) (v >> 8); i = j; }
        return Arrays.copyOf(o, n);
    }
    synchronized void cool(byte[] c) { cold = c; T = null; D = null; light = null; }
    public final byte[] tint = new byte[CS * CS * 3], bio = new byte[CS * CS], map = new byte[CS * CS * 3];
    public volatile int state = EMPTY;
    /** Furniture drawn as models, see Furniture.find. */ volatile int[] fixed;
    // meshing bookkeeping (main thread)
    public int version, meshedVersion = -1, jobVersion = -1, obj = -1, /** The part in the dark, or -1. */ deepObj = -1; /** Whether the mesh on the graphics card, and the one being built, come with the dark part. */ public boolean deep, jobDeep; public boolean visited;
    /** Numbers per person: bed (x, y, z), work (x, y, z; y -1 for none), side they face at work, job, seed of their looks. */ public static final int FOLK = 9; public int[] npcs = new int[0], lights = {};
    /** Fresh water per column: surface height * 64 (0 = none), current along x and z (32 = 1 m/s), white water (0 to 255). */
    public final short[] level = new short[CS * CS]; public final byte[] flowX = new byte[CS * CS], flowZ = new byte[CS * CS], foam = new byte[CS * CS];
    /** Waterfalls that touch this chunk, FALL numbers each: middle of the lip x and z, direction x and z, half width, water level above and below, 1 when it falls free from an isle. */ public float[] falls = {}; public static final int FALL = 8;
    void water(int i, Gen.Col o) { if (o.wl < 0) { level[i] = 0; return; } level[i] = (short) Math.round(o.wl * 64); flowX[i] = (byte) Math.round(Noise.clamp(o.fx, -3.9, 3.9) * 32); flowZ[i] = (byte) Math.round(Noise.clamp(o.fz, -3.9, 3.9) * 32); foam[i] = (byte) Math.round(Noise.clamp(o.foam, 0, 1) * 255); }
    /** Level of the open water in a column, sea included; 0 when it is dry. */
    float surface(int i) { return level[i] > 0 ? level[i] / 64f : (cell(i * H + SEA - 1) & 255) == WATER && (cell(i * H + SEA) & 255) != WATER ? SEA - .12f : 0; }
    public Chunk(int cx, int cz) { this.cx = cx; this.cz = cz; T = new short[VOX]; D = new byte[VOX]; }
    /** One whose cells stay in Rust. */ Chunk(int cx, int cz, Core.Stream home) { this.cx = cx; this.cz = cz; this.home = home; }
    public static int idx(int x, int y, int z) { return y + H * (x + CS * z); }
    public static long key(int cx, int cz) { return (long) cx << 32 | cz & 0xffffffffL; }
}
