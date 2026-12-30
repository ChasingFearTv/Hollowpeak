package hp;

import static hp.Blocks.*;

import java.util.*;

/**
 * Finds a walkable way between two places: around walls, through doors, up steps, over the smooth ground, on the road
 * where there is one. The search is done in small portions so that it never holds up a frame.
 */
final class Route implements Runnable {
    private static final int MAX = 16000, SPAN = 250;
    /** The cells to walk through, each {x, floor height, z}; null until found. */ ArrayList<double[]> way; volatile boolean done; int at;
    private final World w; private final int sx, sz, tx, tz; private final double ty; private final HashMap<Integer, Integer> seen = new HashMap<>(); private int n;
    private double[] y = new double[512], cost = new double[512]; private int[] cx = new int[512], cz = new int[512], from = new int[512]; private boolean[] shut = new boolean[512]; private final PriorityQueue<long[]> open = new PriorityQueue<>((a, b) -> Long.compare(a[0], b[0])); private int best; private double near = 1e9;

    Route(World w, double x, double y0, double z, double[] to) { this.w = w; sx = (int) Math.floor(x); sz = (int) Math.floor(z); tx = (int) Math.floor(to[0]); tz = (int) Math.floor(to[2]); ty = to[1]; if (Math.abs(tx - sx) >= SPAN || Math.abs(tz - sz) >= SPAN) { done = true; return; } add(sx, sz, y0, 0, -1); }

    private double left(int x, int z) { double a = Math.abs(x - tx), b = Math.abs(z - tz); return (Math.max(a, b) + .41 * Math.min(a, b)) * 1.06; }
    private void add(int x, int z, double h, double c, int f) {
        int k = (x - sx + SPAN) | (z - sz + SPAN) << 9 | ((int) Math.floor(h + .3) & 511) << 18; Integer o = seen.get(k); if (o != null) { if (shut[o] || cost[o] <= c) return; cost[o] = c; from[o] = f; y[o] = h; open.add(new long[]{(long) ((c + left(x, z)) * 1000), o}); return; }
        if (n == y.length) { int m = n * 2; y = Arrays.copyOf(y, m); cost = Arrays.copyOf(cost, m); cx = Arrays.copyOf(cx, m); cz = Arrays.copyOf(cz, m); from = Arrays.copyOf(from, m); shut = Arrays.copyOf(shut, m); }
        y[n] = h; cost[n] = c; cx[n] = x; cz[n] = z; from[n] = f; seen.put(k, n); open.add(new long[]{(long) ((c + left(x, z)) * 1000), n}); double d = left(x, z) + Math.abs(h - ty) * .5; if (d < near) { near = d; best = n; } n++;
    }
    private boolean solid(double x, double y, double z) { return w.solidAt(x, y, z) && (w.gates.isEmpty() || !w.gates.contains(Game.key((int) Math.floor(x), (int) Math.floor(y), (int) Math.floor(z)))); }
    /** Floor height one can step onto from height fy, or NaN. */
    double stand(double x, double z, double fy) {
        if (solid(x, fy + 1.05, z)) return Double.NaN; double h = Double.NaN; for (double q = fy + .8; q > fy - 1.4; q -= .25) if (solid(x, q, z)) { double a = q, b = q + .25; for (int i = 0; i < 3; i++) { double m = (a + b) / 2; if (solid(x, m, z)) a = m; else b = m; } h = b; break; }
        if (h != h || solid(x, h + .45, z) || solid(x, h + 1.0, z) || solid(x, h + 1.5, z)) return Double.NaN; if (w.id((int) Math.floor(x), (int) Math.floor(h + .1), (int) Math.floor(z)) == Props.SPIKES) return Double.NaN; int on = w.id((int) Math.floor(x), (int) Math.floor(h - .06), (int) Math.floor(z)); if (Props.is(on & 255) && h - Math.floor(h - .06) > .2) return Double.NaN; int v = w.get((int) Math.floor(x), (int) Math.floor(h - .06), (int) Math.floor(z)); if ((v >> 8 & 127) == S_FENCE && KIND[v & 255] == K_CUBE) return Double.NaN; /* nobody climbs over furniture or fences */ return KIND[w.id((int) Math.floor(x), (int) Math.floor(h + .2), (int) Math.floor(z))] == K_FLUID ? Double.NaN : h;
    }
    /** Searches to the end; the world may change meanwhile, which at worst spoils this way. */ @Override public void run() { try { if (!done && w.S != null && n == 1 && rust()) return; while (!done) step(MAX); } catch (RuntimeException e) { way = null; done = true; } }
    /** The whole search in Rust; route.rs does the same: change both. */
    private boolean rust() { int[] g = new int[3 * w.gates.size() + 48]; int k = 0; for (long c : w.gates) { if (k == g.length) break; int[] p = Game.at(c); g[k++] = p[0]; g[k++] = p[1]; g[k++] = p[2]; } double[] o = w.S.route(new double[]{sx + .5, y[0], sz + .5, tx + .5, ty, tz + .5}, Arrays.copyOf(g, k)); if (o == null) return false; if (o.length > 0) { ArrayList<double[]> l = new ArrayList<>(); for (int i = 0; i < o.length; i += 3) l.add(new double[]{o[i], o[i + 1], o[i + 2]}); way = l; } done = true; return true; }
    /** Looks at some more cells; returns how many. */
    int step(int budget) {
        int used = 0; double[] h = new double[4]; while (!done && used < budget) {
            long[] t = open.poll(); if (t == null || n > MAX) { finish(best, near < 2.5); break; } int i = (int) t[1]; if (shut[i]) continue; shut[i] = true; used++; if (cx[i] == tx && cz[i] == tz && Math.abs(y[i] - ty) < 1.6) { finish(i, true); break; }
            for (int k = 0; k < 4; k++) { int x = cx[i] + (k == 0 ? 1 : k == 1 ? -1 : 0), z = cz[i] + (k == 2 ? 1 : k == 3 ? -1 : 0); h[k] = Math.abs(x - sx) >= SPAN || Math.abs(z - sz) >= SPAN || !w.ready(x + .5, z + .5) ? Double.NaN : stand(x + .5, z + .5, y[i]); if (h[k] == h[k]) add(x, z, h[k], cost[i] + price(x, z, h[k], y[i]) + (h[k] - y[i] > .8 && solid((cx[i] + x) * .5 + .5 + (x - cx[i]) * .1, y[i] + .75, (cz[i] + z) * .5 + .5 + (z - cz[i]) * .1) ? 3 : 0) /* a jump, where steps lead up as well */, i); }
            for (int k = 0; k < 4; k++) { int a = k & 1, b = 2 + (k >> 1); if (h[a] != h[a] || h[b] != h[b]) continue; int x = cx[i] + (a == 0 ? 1 : -1), z = cz[i] + (b == 2 ? 1 : -1); double q = stand(x + .5, z + .5, y[i]); if (q == q) add(x, z, q, cost[i] + 1.41 * price(x, z, q, y[i]), i); }
        } return used;
    }
    /** For tests: why a search ended. */ String note() { return n + " cells seen, nearest was " + (cx[best] + .5) + " " + Math.round(y[best] * 10) / 10d + " " + (cz[best] + .5); }
    private double price(int x, int z, double h, double from) { int v = w.id(x, (int) Math.floor(h - .3), z); return (v == PATH || v >= P_OAK && v <= PLASTER ? .7 : v == TILTH ? 2 : 1.1) + Math.abs(h - from) * 1.4; }
    private void finish(int i, boolean ok) { if (ok) { ArrayList<double[]> w = new ArrayList<>(); for (int k = i; k >= 0; k = from[k]) w.add(new double[]{cx[k] + .5, y[k], cz[k] + .5}); Collections.reverse(w); way = w; } open.clear(); seen.clear(); done = true; }
}
