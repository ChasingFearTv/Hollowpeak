package hp;

import static hp.Blocks.*;
import static hp.Noise.*;

/** Places where a star came down: a scorched bowl with a lump of starmetal in the middle. */
final class Craters {
    private static final int CELL = 720; private static final double[] NONE = {};
    private final Gen g; private final Gen.Col c = new Gen.Col(); Craters(Gen g) { this.g = g; }
    private double[] cell(int gx, int gz) {
        long k = Chunk.key(gx, gz); double[] o = g.S.craters.get(k); if (o != null) return o; o = NONE; Noise N = g.N;
        if (N.hash(gx, gz, 501) < .62) for (int t = 0; t < 5; t++) { double r = 6 + 5 * N.hash(gx, gz, 502), x = (gx + .1 + .8 * N.hash(gx, gz, 503 + t * 2)) * CELL, z = (gz + .1 + .8 * N.hash(gx, gz, 504 + t * 2)) * CELL; if (Math.hypot(x, z) < 220) continue; g.column(x, z, c); if (c.h < SEA + 5 || c.mm > .3 || c.edge < r * 2 + 8) continue; double h = c.h, lo = h, hi = h; for (int i = 0; i < 8; i++) { g.column(x + StrictMath.cos(i * .785) * r * 1.4, z + StrictMath.sin(i * .785) * r * 1.4, c); lo = Math.min(lo, c.h); hi = Math.max(hi, c.h); } if (hi - lo > 3.2 || !g.clear(x, z, r * 2 + 6) || g.isles.inPool(x, z)) continue; o = new double[]{x, z, r, h}; break; }
        g.S.craters.put(k, o); return o;
    }
    /** The crater whose rim reaches a point, or null. */
    double[] near(double x, double z, double rad) { for (int i = (int) Math.floor((x - rad - 24) / CELL); i <= Math.floor((x + rad + 24) / CELL); i++) for (int j = (int) Math.floor((z - rad - 24) / CELL); j <= Math.floor((z + rad + 24) / CELL); j++) { double[] q = cell(i, j); if (q.length > 0 && Math.hypot(q[0] - x, q[1] - z) < rad + q[2] * 1.8) return q; } return null; }
    void shape(double[] q, double x, double z, Gen.Col o) { double d = Math.hypot(x - q[0], z - q[1]) / (q[2] * (1 + .12 * g.N.n2(x * .2, z * .2))); if (d > 1.8 || o.wl >= 0) return; double e = 1 - d * d; o.scar = 1 - ss(.75, 1.7, d + .2 * g.N.n2(x * .35, z * .35)); o.h += d < 1 ? -q[2] * .36 * e + 1.1 * ss(.7, 1, d) : 1.1 * (1 - ss(1, 1.75, d)); }
    void dress(double[] q, Gen.Put p) { double y = q[3] - q[2] * .36 + .3, r = 1.2 + q[2] * .09; for (int i = -3; i <= 3; i++) for (int j = -2; j <= 3; j++) for (int k = -3; k <= 3; k++) { int X = (int) Math.floor(q[0]) + i, Y = (int) Math.floor(y) + j, Z = (int) Math.floor(q[1]) + k; double d = r + .35 * g.N.n3(X * .9, Y * .9, Z * .9) - Math.sqrt(StrictMath.pow(X + .5 - q[0], 2) + StrictMath.pow(Y + .5 - y, 2) + StrictMath.pow(Z + .5 - q[1], 2)); if (d > -.9) p.dens(X, Y, Z, STARMETAL, d); } }
}
