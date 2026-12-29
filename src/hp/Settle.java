package hp;

import static hp.Blocks.*;

import java.util.*;

/**
 * Makes buildings sit flush with the ground, smooth or made of blocks. The soil next to a building is raised or lowered to meet its base and
 * eases back into the natural slope a few blocks out. Where the land falls away too far for that, foundations go down
 * until they are buried. Used by quick building, single blocks and generated villages.
 */
public final class Settle {
    /** Voxel access, so the same code works on the live world and on a chunk that is still being generated. */
    public interface Land {
        int get(int x, int y, int z);
        int raw(int x, int y, int z);
        /** Does the ground end at whole blocks? */ default boolean blocks() { return CUBIC; }
    }

    /** How far the ground may be reshaped. fill and cut are the heights up to which gaps are closed completely. */
    public enum Reach {
        BLOCK(2, .9, 0), WALL(3, 1.1, 0), HOUSE(6, 2.2, 2.4);
        final int r; final double fill, cut;
        Reach(int r, double fill, double cut) { this.r = r; this.fill = fill; this.cut = cut; }
    }

    /** The soil laps this far up the base so no line of light shows through. */
    static final double LAP = .05;
    private static final int DOWN = 14, UP = 9;

    private Settle() { }

    public static long key(int x, int z) { return (long) x << 32 | z & 0xffffffffL; }

    /** Height of the smooth ground surface of a column near height y, or NaN when there is none (water, blocks, a hole). */
    public static double surface(Land w, int x, int y, int z) {
        int q = y + UP;
        if (smooth(w.get(x, q, z))) return Double.NaN;
        while (q > y - DOWN && q > 1) {
            int v = w.get(x, q - 1, z);
            if (smooth(v)) {
                if (w.blocks()) return q;
                double in = Math.max(1, w.raw(x, q - 1, z)), out = Math.min(-1, Math.max(-127, w.raw(x, q, z)));
                return q - .5 + in / (in - out);
            }
            int k = kind(v);
            if (k != K_AIR && k != K_PLANT && k != K_LEAF) return Double.NaN;
            q--;
        }
        return Double.NaN;
    }

    private static double ease(double a, double b, double x) { double t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); }

    /** The height a column should have at distance d from a building whose base is at height base. */
    static double target(double h, double base, double d, Reach reach) {
        double t = base + LAP, u = Math.max(0, d - 1);
        double low = t - (reach == Reach.HOUSE ? .10 * u + .16 * u * u : .35 * u + .45 * u * u), high = t + .12 * u + .20 * u * u;
        if (h < low) { double f = low - h; return h + f * (1 - ease(reach.fill, reach.fill * 1.9, f)); }
        if (reach.cut > 0 && h > high) { double f = h - high; return h - f * (1 - ease(reach.cut, reach.cut * 1.9, f)); }
        return h;
    }

    private static double distance(Set<Long> foot, int x, int z, int r) {
        double best = 99;
        for (int dz = -r; dz <= r; dz++) for (int dx = -r; dx <= r; dx++) {
            double a = Math.max(0, Math.abs(dx) - .5), b = Math.max(0, Math.abs(dz) - .5), d = Math.hypot(a, b);
            if (d < best && foot.contains(key(x + dx, z + dz))) best = d;
        }
        return best;
    }

    /** New surface height for every column around the footprint (footprint columns are left out). */
    public static Map<Long, Double> heights(Land w, Set<Long> foot, int base, Reach reach) {
        HashMap<Long, Double> out = new HashMap<>();
        for (long k : foot) {
            int x = (int) (k >> 32), z = (int) k;
            for (int dz = -reach.r; dz <= reach.r; dz++) for (int dx = -reach.r; dx <= reach.r; dx++) {
                long q = key(x + dx, z + dz);
                if (foot.contains(q) || out.containsKey(q)) continue;
                double h = surface(w, x + dx, base, z + dz);
                out.put(q, Double.isNaN(h) || w.blocks() && reach != Reach.HOUSE ? h : target(h, base, distance(foot, x + dx, z + dz, reach.r), reach));
            }
        }
        return out;
    }

    /** Voxel changes {x, y, z, voxel, density} that bring one column to height h. */
    public static void column(Land w, int x, int z, int base, double h, List<int[]> out) {
        double old = surface(w, x, base, z);
        if (Double.isNaN(h) || Double.isNaN(old) || Math.abs(h - old) < .02) return;
        int y0 = (int) Math.floor(Math.min(h, old)) - 1, y1 = (int) Math.floor(Math.max(h, old)) + 1, top = (int) Math.floor(old - .5);
        for (int y = y0; y <= y1; y++) { int k = kind(w.get(x, y, z)); if (k != K_SMOOTH && k != K_AIR && k != K_PLANT) return; }
        int skin = w.get(x, top, z), soil = w.get(x, top - 1, z);
        if (!smooth(skin)) return;
        if (!smooth(soil)) soil = skin;
        int crest = (int) Math.floor(h - .5);
        for (int y = y0; y <= y1; y++) {
            int d = (int) Math.round(Math.max(-1, Math.min(1, h - y - .5)) * 110), was = w.get(x, y, z);
            boolean in = y <= crest;
            if (d == 0) d = in ? 1 : -1;
            int v = !in ? smooth(was) ? AIR : was : y == crest ? skin : smooth(was) && y < top ? was : soil;
            if (!in && kind(was) == K_PLANT && y != crest + 1) v = AIR;
            out.add(new int[]{x, y, z, v, d});
        }
    }

    /** How many foundation blocks a column needs below base so that its foot is buried on every side. */
    public static int depth(Land w, Set<Long> foot, Map<Long, Double> around, int x, int z, int base, int limit) {
        if (kind(w.get(x, base - 1, z)) == K_CUBE) return 0;
        double low = smooth(w.get(x, base - 1, z)) ? base : surface(w, x, base, z);
        if (Double.isNaN(low)) low = below(w, x, base, z);
        for (int dz = -1; dz <= 1; dz++) for (int dx = -1; dx <= 1; dx++) {
            long q = key(x + dx, z + dz);
            if (foot.contains(q)) continue;
            Double h = around.get(q);
            if (h == null) continue;
            low = Math.min(low, h.isNaN() ? below(w, x + dx, base, z + dz) : h);
        }
        int n = 0;
        while (n < limit && low < base - n - .03) n++;
        return n >= limit && low < base - limit - 1 ? 0 : n;
    }

    /** First solid voxel at or under base when a column has no plain ground surface (under water, beside blocks). */
    private static double below(Land w, int x, int base, int z) {
        int q = base;
        while (q > base - DOWN && q > 1) { int k = kind(w.get(x, q - 1, z)); if (k == K_SMOOTH || k == K_CUBE) return q; q--; }
        return base - DOWN;
    }
}
