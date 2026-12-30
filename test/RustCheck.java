package hp;
import engine.gfx.MeshData; import java.util.*;

/** Everything the Rust library does has to equal the Java it replaces, bit for bit: worlds of every generator, and every number a voxel can have. Run with -Dhp.core=<library>, and "blocks", "smooth" or "voxels" for one part: they can run at the same time. */
public class RustCheck {
    private static int bad; private static void same(String what, boolean ok) { if (!ok && bad++ < 20) System.out.println("DIFFERENT " + what); }
    private static boolean equal(MeshData a, MeshData b) { return a == b || a != null && b != null && Arrays.equals(a.v, b.v) && Arrays.equals(a.i, b.i) && Arrays.equals(a.g, b.g) && Arrays.equals(a.l, b.l) && Arrays.equals(a.light, b.light) && a.nv == b.nv && a.nSolid == b.nSolid && a.nCut == b.nCut && a.nWater == b.nWater && a.ng == b.ng && a.nl == b.nl && a.dark == b.dark && a.y0 == b.y0 && a.y1 == b.y1 && a.glass == b.glass && a.wetGlass == b.wetGlass && equal(a.deep, b.deep); }
    private static double ms(long t) { return (System.nanoTime() - t) / 1e6; }
    public static void main(String[] a) {
        if (!Core.THERE) throw new AssertionError("no Rust library at " + System.getProperty("hp.core")); int chunks = 0, meshes = 0; double[] t = new double[4];
        String part = a.length == 0 ? "" : a[0]; for (boolean cubic : new boolean[]{false, true}) { if (part.equals("") || part.equals("voxels")) meshes += everything(cubic, t); if (!part.equals("") && !part.equals(cubic ? "blocks" : "smooth")) continue; Blocks.look(cubic);
            for (Gen.Generation made : Gen.Generation.values()) for (Lands lands : Lands.values()) { int seed = 1337 - 911 * lands.ordinal() + made.ordinal(); Gen.Shared s = new Gen.Shared(seed, lands, made); Gen g = new Gen(s); Mesher m = new Mesher(new Gen(s)); double[] sp = g.findSpawn(); int sx = Math.floorDiv((int) sp[0], 32), sz = Math.floorDiv((int) sp[1], 32);
                for (int[] at : new int[][]{{sx, sz}, {-92, 148}, {107, -69}}) { Chunk[] ck = new Chunk[9];
                    for (int k = 0; k < 9; k++) { int x = at[0] + k % 3 - 1, z = at[1] + k / 3 - 1; Chunk c = new Chunk(x, z), d = new Chunk(x, z); boolean first = (chunks & 1) == 0; for (int q = 0; q < 2; q++) { Core.on = first == (q == 0); long n = System.nanoTime(); g.generate(Core.on ? c : d); t[Core.on ? 0 : 1] += ms(n); }
                        ck[k] = c; chunks++; String w = made + " " + lands + " " + cubic + " chunk " + x + " " + z; same(w + " blocks", Arrays.equals(c.t(), d.t())); same(w + " density", Arrays.equals(c.d(), d.d())); same(w + " land", Arrays.equals(c.bio, d.bio) && Arrays.equals(c.tint, d.tint) && Arrays.equals(c.map, d.map) && Arrays.equals(c.level, d.level)); }
                    for (int r = 0; r < 4; r++) both(made + " " + lands + " " + cubic + " mesh at " + at[0] + " " + at[1], m, ck, r < 2, t); meshes += 4; } }
            }
        System.out.printf("%s: %d chunks and %d meshes, %d different. A chunk: Rust %.2f ms, Java %.2f. A mesh: Rust %.2f ms, Java %.2f%n", part, chunks, meshes, bad, t[0] / Math.max(1, chunks), t[1] / Math.max(1, chunks), t[2] / meshes, t[3] / meshes); if (bad > 0) System.exit(1);
    }
    /** Asks Rust itself, because Mesher would quietly do in Java what Rust refuses. */ private static Core.Builder rust;
    private static void both(String what, Mesher m, Chunk[] ck, boolean deep, double[] t) {
        if (rust == null) rust = new Core.Builder();         MeshData[] o = new MeshData[2]; for (int q = 0; q < 2; q++) { Core.on = q == 0; long n = System.nanoTime(); o[q] = q == 0 ? rust.mesh(ck, m.N, deep) : m.mesh(ck, deep); t[2 + q] += ms(n); } if (o[0] == null) what += " (refused, " + o[1].nv + " vertices)"; same(what + (deep ? " deep" : " shallow"), o[0] != null && equal(o[0], o[1]));
    }
    /** The voxel, or air where no world can hold it: materials that do not exist, and natural ground with a shape. */
    private static int real(int v) { return Blocks.lib(v) ? Blocks.FACE[Blocks.what(v)] != null ? v : 0 : v != Blocks.MOWN && Blocks.KV[v] == Blocks.K_SMOOTH && v > 255 ? 0 : v; }
    /** Every number a voxel can have, first each on its own, then thrown together: all shapes, plants, furnishings and materials, on ground, in water and in the dark. */
    private static int everything(boolean cubic, double[] t) {
        Mesher m = new Mesher(new Gen(new Gen.Shared(77, Lands.WILD, Gen.Generation.values()[Gen.Generation.values().length - 1]))); int n = 0; Random rn = new Random(5);
        for (int round = 0; round < 32; round++) { Chunk[] ck = new Chunk[9]; for (int k = 0; k < 9; k++) { Chunk c = ck[k] = new Chunk(-40 + k % 3, 55 + k / 3); short[] b = c.t(); byte[] d = c.d(); Arrays.fill(d, (byte) -128); rn.nextBytes(c.tint); for (int i = 0; i < 1024; i++) { c.bio[i] = (byte) (rn.nextInt(8) == 0 ? 7 : 3); if (round % 3 == 2 && rn.nextInt(3) > 0) { c.level[i] = (short) (64 * 114 + rn.nextInt(400)); c.flowX[i] = (byte) rn.nextInt(256); c.flowZ[i] = (byte) rn.nextInt(256); c.foam[i] = (byte) rn.nextInt(256); } }
                for (int z = 0; z < 32; z++) for (int x = 0; x < 32; x++) for (int y = 0; y < 511; y++) { int i = y + 512 * (x + 32 * z), v = 0;
                    if (round < 16) { if (y > 70) break; if ((x & z & y & 1) == 1) v = real(x / 2 + z / 2 * 16 + (y / 2 % 16 + round * 16) * 256); else if (y % 24 == 22 || y % 6 == 4 && (x + z) % 5 == 0) v = 3; } // each in the open
                    else { int p = rn.nextInt(16); v = p < 6 ? 0 : p < 8 ? new int[]{1, 2, 3, 4, 5, 12, 18, 126}[rn.nextInt(8)] : p == 8 ? 30 : p == 9 ? rn.nextInt(6) == 0 ? 31 : 40 + rn.nextInt(10) : p == 10 ? 32 + rn.nextInt(7) : real(rn.nextInt(65536)); if (y > (round == 31 ? 110 : 12 + 8 * (round % 4)) + (x * 7 + z * 3) % 24) v = 0; }
                    if (v == 0) continue; b[i] = (short) v; if (Blocks.KV[v] == Blocks.K_SMOOTH) d[i] = (byte) (1 + rn.nextInt(127)); } if (round % 2 == 1) c.falls = new float[]{c.cx * 32 + 14.5f, c.cz * 32 + 9.25f, .6f, .8f, 3.5f, 180, 120, 1, c.cx * 32 + 31.5f, c.cz * 32 + 20, 1, 0, 2, 90.5f, 88, 0}; }
            for (int q = 0; q < 2; q++) { both("everything " + round + " " + cubic, m, ck, q == 0, t); n++; } }
        return n;
    }
}
