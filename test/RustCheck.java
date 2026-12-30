package hp;
import engine.gfx.MeshData; import java.util.*;

/** Everything the Rust library does has to equal the Java it replaces, bit for bit: worlds of every generator, and every number a voxel can have. Run with -Dhp.core=<library>, and "blocks", "smooth", "voxels", "land" or "rivers" for one part, "blocks" and "smooth" also with the generators to look at ("blocks 01"): they can run at the same time. */
public class RustCheck {
    private static int bad; private static void same(String what, boolean ok) { if (!ok && bad++ < 20) System.out.println("DIFFERENT " + what); }
    private static boolean equal(MeshData a, MeshData b) { return a == b || a != null && b != null && Arrays.equals(a.v, b.v) && Arrays.equals(a.i, b.i) && Arrays.equals(a.g, b.g) && Arrays.equals(a.l, b.l) && Arrays.equals(a.light, b.light) && a.nv == b.nv && a.nSolid == b.nSolid && a.nCut == b.nCut && a.nWater == b.nWater && a.ng == b.ng && a.nl == b.nl && a.dark == b.dark && a.y0 == b.y0 && a.y1 == b.y1 && a.glass == b.glass && a.wetGlass == b.wetGlass && equal(a.deep, b.deep); }
    private static double ms(long t) { return (System.nanoTime() - t) / 1e6; }
    public static void main(String[] a) {
        if (!Core.THERE) throw new AssertionError("no Rust library at " + System.getProperty("hp.core")); int chunks = 0, meshes = 0; double[] t = new double[4];
        String part = a.length == 0 ? "" : a[0]; if (part.equals("") || part.equals("land")) land(); if (part.equals("") || part.equals("rivers")) rivers(); for (boolean cubic : new boolean[]{false, true}) { if (part.equals("") || part.equals("voxels")) meshes += everything(cubic, t); if (!part.equals("") && !part.equals(cubic ? "blocks" : "smooth")) continue; Blocks.look(cubic);
            for (Gen.Generation made : Gen.Generation.values()) for (Lands lands : Lands.values()) { if (a.length > 1 && !a[1].contains("" + made.ordinal())) continue; int seed = 1337 - 911 * lands.ordinal() + made.ordinal(); Gen.Shared s = new Gen.Shared(seed, lands, made); Gen g = new Gen(s); Mesher m = new Mesher(new Gen(s)); double[] sp = g.findSpawn(); int sx = Math.floorDiv((int) sp[0], 32), sz = Math.floorDiv((int) sp[1], 32);
                for (int[] at : new int[][]{{sx, sz}, {-92, 148}, {107, -69}}) { Chunk[] ck = new Chunk[9];
                    for (int k = 0; k < 9; k++) { int x = at[0] + k % 3 - 1, z = at[1] + k / 3 - 1; Chunk c = new Chunk(x, z), d = new Chunk(x, z); boolean first = (chunks & 1) == 0; for (int q = 0; q < 2; q++) { Core.on = first == (q == 0); long n = System.nanoTime(); g.generate(Core.on ? c : d); t[Core.on ? 0 : 1] += ms(n); }
                        ck[k] = c; chunks++; String w = made + " " + lands + " " + cubic + " chunk " + x + " " + z; same(w + " blocks", Arrays.equals(c.t(), d.t())); same(w + " density", Arrays.equals(c.d(), d.d())); same(w + " land", Arrays.equals(c.bio, d.bio) && Arrays.equals(c.tint, d.tint) && Arrays.equals(c.map, d.map) && Arrays.equals(c.level, d.level)); same(w + " water", Arrays.equals(c.flowX, d.flowX) && Arrays.equals(c.flowZ, d.flowZ) && Arrays.equals(c.foam, d.foam) && Arrays.equals(c.falls, d.falls)); same(w + " people", Arrays.equals(c.npcs, d.npcs)); }
                    for (int r = 0; r < 4; r++) both(made + " " + lands + " " + cubic + " mesh at " + at[0] + " " + at[1], m, ck, r < 2, t); meshes += 4; } }
            }
        System.out.printf("%s: %d chunks and %d meshes, %d different. A chunk: Rust %.2f ms, Java %.2f. A mesh: Rust %.2f ms, Java %.2f%n", part, chunks, meshes, bad, t[0] / Math.max(1, chunks), t[1] / Math.max(1, chunks), t[2] / meshes, t[3] / meshes); if (bad > 0) System.exit(1);
    }
    /** Every number of the land at many places, river heights and tiles of the far land, for all generators and kinds of world. */
    private static void land() {
        long places = 0; int tiles = 0; double[] t = new double[4]; Random rn = new Random(11);
        for (Gen.Generation made : Gen.Generation.values()) for (Lands lands : Lands.values()) { Gen.Shared s = new Gen.Shared(4321 + 77 * lands.ordinal(), lands, made); Gen g = new Gen(s); int n = 4096; Gen.Col[][] o = new Gen.Col[2][n]; for (Gen.Col[] c : o) for (int i = 0; i < n; i++) c[i] = new Gen.Col();
            for (int r = 0; r < 40; r++) { double[] p = Gen.places(n); double far = r < 8 ? 0 : r < 30 ? 60000 : 3000000, size = r % 4 == 0 ? 40 : r % 4 == 1 ? 1600 : r % 4 == 2 ? 5000 : 30000, x = (rn.nextDouble() - .5) * far, z = (rn.nextDouble() - .5) * far; for (int i = 0; i < n; i++) { p[i * 2] = x + rn.nextDouble() * size; p[i * 2 + 1] = z + rn.nextDouble() * size; } double[] kept = p.clone();
                for (int q = 0; q < 2; q++) { Core.on = q == 0; long at = System.nanoTime(); g.columns(n, o[q], false); t[q] += ms(at); } places += n; int i = 0; while (i < n && alike(o[0][i], o[1][i])) i++; same(made + " " + lands + " land in round " + r + " at " + (i < n ? kept[i * 2] + " " + kept[i * 2 + 1] : ""), i == n); }
            int[][] at = {{64, -4096, 4096}, {16, 1024, -2048}, {16, -5120, -9216}, {4, -256, 512}, {4, 2048, -8192}}; for (int[] l : at) { MeshData[] m = new MeshData[2]; for (int q = 0; q < 2; q++) { Core.on = q == 0; Mesher w = new Mesher(new Gen(new Gen.Shared(s.seed, lands, made))); long b = System.nanoTime(); m[q] = w.lod(l[1], l[2], l[0], 64, l[0] == 4); t[2 + q] += ms(b); } tiles++; same(made + " " + lands + " far tile " + l[0], equal(m[0], m[1])); } }
        System.out.printf("land: %d places and %d far tiles. 1000 places: Rust %.2f ms, Java %.2f. A tile: Rust %.1f ms, Java %.1f%n", places, tiles, t[0] / places * 1000, t[1] / places * 1000, t[2] / tiles, t[3] / tiles);
    }
    /** Finished columns with rivers, lakes and banks, and the waterfalls: around places far apart, dense enough to walk along whole rivers. */
    private static void rivers() {
        long places = 0, wet = 0, fallen = 0; double[] t = new double[2]; Random rn = new Random(23); int n = 4096; Gen.Col[][] o = new Gen.Col[2][n]; for (Gen.Col[] c : o) for (int i = 0; i < n; i++) c[i] = new Gen.Col();
        for (Gen.Generation made : Gen.Generation.values()) for (Lands lands : Lands.values()) { Gen.Shared s = new Gen.Shared(1337 + 77 * lands.ordinal(), lands, made); Gen g = new Gen(s);
            for (int r = 0; r < 6; r++) { double far = r < 3 ? 6000 : 90000, x = (rn.nextDouble() - .5) * far, z = (rn.nextDouble() - .5) * far, size = r % 3 == 2 ? 3000 : 1200; double[] p = Gen.places(n); for (int i = 0; i < n; i++) { p[i * 2] = x + rn.nextDouble() * size; p[i * 2 + 1] = z + rn.nextDouble() * size; } double[] kept = p.clone();
                for (int q = 0; q < 2; q++) { Core.on = q == 0; long at = System.nanoTime(); g.columns(n, o[q], true); t[q] += ms(at); } places += n; int i = 0; while (i < n && alike(o[0][i], o[1][i]) && watered(o[0][i], o[1][i])) i++; same(made + " " + lands + " water in round " + r + " at " + (i < n ? kept[i * 2] + " " + kept[i * 2 + 1] : ""), i == n); for (Gen.Col c : o[1]) if (c.wl >= 0) wet++;
                Gen.Col one = new Gen.Col(); Core.on = true; for (int k = 0; k < 64; k++) { g.column(kept[k * 2], kept[k * 2 + 1], one); same(made + " " + lands + " a single place", alike(one, o[1][k]) && watered(one, o[1][k])); }
                for (int cx = 0; cx < size / 32; cx++) for (int cz = 0; cz < size / 32; cz++) { int X0 = ((int) x / 32 + cx) * 32, Z0 = ((int) z / 32 + cz) * 32; Core.on = true; float[] a = g.rivers.fallsNear(X0, Z0); Core.on = false; float[] b = g.rivers.fallsNear(X0, Z0); fallen += b.length / Chunk.FALL; same(made + " " + lands + " falls at " + X0 + " " + Z0, Arrays.equals(a, b)); } } }
        System.out.printf("rivers: %d places, %d of them in fresh water, %d falls. Rust %.0f ms, Java %.0f%n", places, wet, fallen, t[0], t[1]);
    }
    private static boolean watered(Gen.Col a, Gen.Col b) { double[] p = {a.wl, a.fall, a.edge, a.fx, a.fz, a.foam, a.near, a.ww, a.scar}, q = {b.wl, b.fall, b.edge, b.fx, b.fz, b.foam, b.near, b.ww, b.scar}; return Arrays.equals(p, q); }
    private static boolean alike(Gen.Col a, Gen.Col b) { double[] p = {a.h, a.mm, a.T, a.Hu, a.V, a.wd, a.land, a.r, a.g, a.b, a.tree, a.patch, a.moisture, a.exposure, a.bio, a.surfaceBio, a.bank, a.river}, q = {b.h, b.mm, b.T, b.Hu, b.V, b.wd, b.land, b.r, b.g, b.b, b.tree, b.patch, b.moisture, b.exposure, b.bio, b.surfaceBio, b.bank, b.river}; return Arrays.equals(p, q) && a.habitat == b.habitat; }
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
