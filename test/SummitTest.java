package hp;

/** Looks for the summits that have something on top: SummitTest [seed] [cells across]. */
public class SummitTest {
    public static void main(String[] a) {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337, n = a.length > 1 ? Integer.parseInt(a[1]) : 8;
        java.util.Arrays.stream(Lands.values()).parallel().forEach(l -> { Gen g = new Gen(new Gen.Shared(seed, l)); int[] k = new int[3]; double hi = 0, slow = 0; int all = 0; String first = ""; for (int j = -n / 2; j < n / 2; j++) for (int i = -n / 2; i < n / 2; i++) { long t = System.nanoTime(); Summit.Site s = Summit.find(g, i, j); if (s == null) { slow = Math.max(slow, (System.nanoTime() - t) / 1e6); continue; } new Summit(g, s, new Gen.Feature()); slow = Math.max(slow, (System.nanoTime() - t) / 1e6); all++; k[s.type.ordinal()]++; hi = Math.max(hi, s.y); if (all <= 4) first += "  " + s.name + " " + s.type + " " + s.x + " " + s.y + " " + s.z; } double km = n * Summit.CELL / 1000.0; System.out.printf("%s: %d summits on %.0f x %.0f km (%d lairs, %d forges, %d sages), highest %.0f, slowest %.0f ms%s%n", l.title, all, km, km, k[0], k[1], k[2], hi, slow, first); });
    }
    private static java.util.List<Summit> all(Game g, double x, double z, double r) { Gen q = g.world.gen(); int C = Summit.CELL, i0 = (int) Math.floor((x - r) / C), i1 = (int) Math.floor((x + r) / C), j0 = (int) Math.floor((z - r) / C), j1 = (int) Math.floor((z + r) / C), w = i1 - i0 + 1; return java.util.stream.IntStream.range(0, w * (j1 - j0 + 1)).parallel().mapToObj(k -> q.feature(7, i0 + k % w, j0 + k / w)).filter(java.util.Objects::nonNull).map(f -> f.summit).toList(); }
    public static Summit find(Game g, int kind, double x, double z) { Summit b = null; double best = 1e18; for (double r = 2500; b == null && r < 30000; r *= 2) for (Summit s : all(g, x, z, r)) { double d = Math.hypot(s.site.x - x, s.site.z - z); if (s.site.type.ordinal() == kind && d < best) { best = d; b = s; } } return b; }
    public static String prompt(Game g, int[] p) { return g.heights.use(p[0], p[1], p[2]); }
    public static boolean use(Game g, int[] p) { return g.heights.used(p[0], p[1], p[2]); }
}
