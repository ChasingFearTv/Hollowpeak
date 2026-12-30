package hp;
import engine.gfx.MeshData; import java.util.*;

/** Everything the Rust library does has to equal the Java it replaces, bit for bit. Run with -Dhp.core=<library>, and "blocks" or "smooth" for one half. */
public class RustCheck {
    private static int bad; private static void same(String what, boolean ok) { if (!ok && bad++ < 20) System.out.println("DIFFERENT " + what); }
    private static boolean equal(MeshData a, MeshData b) { return a == b || a != null && b != null && Arrays.equals(a.v, b.v) && Arrays.equals(a.i, b.i) && Arrays.equals(a.g, b.g) && Arrays.equals(a.l, b.l) && Arrays.equals(a.light, b.light) && a.nv == b.nv && a.nSolid == b.nSolid && a.nCut == b.nCut && a.nWater == b.nWater && a.ng == b.ng && a.nl == b.nl && a.dark == b.dark && a.y0 == b.y0 && a.y1 == b.y1 && a.glass == b.glass && a.wetGlass == b.wetGlass && equal(a.deep, b.deep); }
    private static double ms(long t) { return (System.nanoTime() - t) / 1e6; }
    public static void main(String[] a) {
        if (!Core.THERE) throw new AssertionError("no Rust library at " + System.getProperty("hp.core")); int chunks = 0, lights = 0; double[] t = new double[6];
        for (boolean cubic : a.length == 0 ? new boolean[]{false, true} : new boolean[]{a[0].equals("blocks")}) { Blocks.look(cubic);
            for (Gen.Generation made : Gen.Generation.values()) for (Lands lands : Lands.values()) { int seed = 1337 - 911 * lands.ordinal() + made.ordinal(); Gen.Shared s = new Gen.Shared(seed, lands, made); Gen g = new Gen(s); Mesher m = new Mesher(new Gen(s)); double[] sp = g.findSpawn(); int sx = Math.floorDiv((int) sp[0], 32), sz = Math.floorDiv((int) sp[1], 32);
                for (int[] at : new int[][]{{sx, sz}, {-92, 148}, {107, -69}}) { Chunk[] ck = new Chunk[9];
                    for (int k = 0; k < 9; k++) { int x = at[0] + k % 3 - 1, z = at[1] + k / 3 - 1; Chunk c = new Chunk(x, z), d = new Chunk(x, z); boolean first = (chunks & 1) == 0; for (int q = 0; q < 2; q++) { Core.on = first == (q == 0); long n = System.nanoTime(); g.generate(Core.on ? c : d); t[Core.on ? 0 : 1] += ms(n); }
                        ck[k] = c; chunks++; String w = made + " " + lands + " " + cubic + " chunk " + x + " " + z; same(w + " blocks", Arrays.equals(c.t(), d.t())); same(w + " density", Arrays.equals(c.d(), d.d())); same(w + " land", Arrays.equals(c.bio, d.bio) && Arrays.equals(c.tint, d.tint) && Arrays.equals(c.map, d.map) && Arrays.equals(c.level, d.level)); }
                    byte[][][] l = new byte[2][][]; int[][][] h = new int[2][][]; m.mesh(ck, true); // fills the region
                    for (int r = 0; r < 3; r++) for (int q = 0; q < 2; q++) { Core.on = q == 0; long n = System.nanoTime(); m.light(); t[2 + q] += ms(n); lights++; l[q] = new byte[][]{m.sky.clone(), m.warm.clone(), m.cool.clone()}; h[q] = new int[][]{m.top.clone(), m.low.clone()}; }
                    for (int r = 0; r < 4; r++) { MeshData[] o = new MeshData[2]; for (int q = 0; q < 2; q++) { Core.on = q == 0; long n = System.nanoTime(); o[q] = m.mesh(ck, r < 2); t[4 + q] += ms(n); } same(made + " " + lands + " " + cubic + " mesh at " + at[0] + " " + at[1] + (r < 2 ? " deep" : " shallow"), equal(o[0], o[1])); }
                    same(made + " " + lands + " " + cubic + " light at " + at[0] + " " + at[1], Arrays.deepEquals(l[0], l[1]) && Arrays.deepEquals(h[0], h[1])); } } }
        System.out.printf("%d chunks and %d lit regions, %d different. A chunk: Rust %.2f ms, Java %.2f. Light: Rust %.2f ms, Java %.2f. A mesh: Rust %.2f ms, Java %.2f%n", chunks, lights / 2, bad, t[0] / chunks, t[1] / chunks, t[2] * 2 / lights, t[3] * 2 / lights, t[4] * 6 / lights / 4, t[5] * 6 / lights / 4); if (bad > 0) System.exit(1);
    }
}
