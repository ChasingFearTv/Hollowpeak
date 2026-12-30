package hp;

import static hp.Blocks.*;

import hp.Noise.Rng;
import java.util.*;

/**
 * What waits on the highest mountains, those that reach the roof of the world. Nobody gets up there by accident, so whoever is there
 * has a reason: a dragon that sleeps where no army can follow, a forge that needed the light of the stars, or a sage who wanted quiet.
 * Only the very top of a mountain counts, and each of them holds something that is worth the climb.
 */
public final class Summit {
    static final int CELL = 1400;
    /** A mountain has to be this high. The land is pressed together above 440 m, so little is higher than 470. */
    static final double HIGH = 385;
    public enum Type {
        LAIR("Dragon's hoard", "A dragon sleeps on everything it ever took"), FORGE("Star forge", "Where metal from the sky was made into blades"), SAGE("Hermitage", "Somebody lives up here, and has put the kettle on");
        public final String label, about; Type(String l, String a) { label = l; about = a; }
    }
    public static final class Site { public int x, y, z, seed; public Type type; public String name; public long key; }

    public final Site site; final Dungeon.Vol vol; /** Height of the level place on top. */ public final int top;
    /** The great chest, the altar of the forge or the seat of the sage, and an old page: x, y, z. */ public int[] chest, altar, book; public double[] bed;
    /** Where watchers stand: x, y, z and the way they look. */ public final ArrayList<double[]> posts = new ArrayList<>(); public String page = "";
    private final Gen g; private final Rng r; private final Gen.Col c = new Gen.Col(); private final int R0; private double[] T; private int W, X0, Z0;

    // ------------------------------------------------------------ where
    /** The highest place of a grid cell if it is high enough, or null. */
    static Site find(Gen g, int gx, int gz) {
        Gen.Col c = new Gen.Col(); int n = 25, st = CELL / n; double[][] best = new double[6][]; int have = 0;
        for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) {
            double x = gx * CELL + (i + .5) * st, z = gz * CELL + (j + .5) * st, h = g.land(x, z, c).h; if (h < HIGH - 170) continue; int at = -1;
            for (int k = 0; k < have; k++) if (Math.hypot(best[k][0] - x, best[k][1] - z) < 130) { at = k; break; }
            if (at >= 0) { if (h > best[at][2]) best[at] = new double[]{x, z, h}; continue; } double[] q = {x, z, h}; for (int k = 0; k < 6; k++) if (k >= have) { best[have++] = q; break; } else if (best[k][2] < q[2]) { double[] o = best[k]; best[k] = q; q = o; }
        }
        double[] top = null; for (int k = 0; k < have; k++) {
            double[] p = best[k]; double h = g.column(p[0], p[1], c).h; for (double s = 24; s >= 1; s = h > (h = step(g, p, s, h, c)) - 1e-9 ? s / 2 : s) { }
            if (Math.floorDiv((int) Math.floor(p[0]), CELL) != gx || Math.floorDiv((int) Math.floor(p[1]), CELL) != gz || h < HIGH || top != null && top[2] >= h) continue; top = new double[]{p[0], p[1], h};
        }
        if (top == null) return null; int x = (int) Math.floor(top[0]), z = (int) Math.floor(top[1]); if (g.column(x, z, c).edge < 26) return null;
        for (double[] q : g.chasmsNear(x, z, 60)) if (Math.hypot(q[0] - x, q[1] - z) < q[2] + 40) return null;
        Site s = new Site(); s.x = x; s.z = z; s.key = Chunk.key(x, z); s.seed = (int) (long) (g.N.hash(gx, gz, 760) * 4e9); Rng r = new Rng(s.seed); double k = r.next(); s.type = k < .46 ? Type.LAIR : k < .74 ? Type.FORGE : Type.SAGE; s.name = "Mount " + Town.FIRST[r.next(Town.FIRST.length)];
        double sum = 0; int m = 0; for (int j = -10; j <= 10; j += 2) for (int i = -10; i <= 10; i += 2) if (i * i + j * j <= 100) { sum += g.column(x + i + .5, z + j + .5, c).h; m++; } s.y = (int) Math.floor(sum / m) - 1; return s;
    }
    /** One step uphill. */
    private static double step(Gen g, double[] p, double s, double h, Gen.Col c) { double bx = p[0], bz = p[1], b = h; for (int i = 0; i < 8; i++) { double x = p[0] + StrictMath.cos(i * .7854) * s, z = p[1] + StrictMath.sin(i * .7854) * s, v = g.column(x, z, c).h; if (v > b + 1e-6) { b = v; bx = x; bz = z; } } p[0] = bx; p[1] = bz; return b; }

    // ------------------------------------------------------------ the plan
    // Preserve identity while this site is in play, even if its weak cache entry ages out.
    private final Gen.Feature owner;
    private static String words(int smith) { String who = Mob.NAMES[smith]; return who + ", smith: A star came down on this mountain. I followed the light up, and it took me eleven years to learn how to hit it.\nThe blade is done. I am too old to carry it down. I have asked the four at the corners to wait with it, and stone is patient.\nIf you bring three pieces of star metal for the fire, the watchers will let you pass, for then you have paid what I paid. If you take without giving, they will ask you why."; }
    /** The same summit as Rust planned it: Summit.numbers in build/summit.rs. */
    Summit(Gen g, Gen.Feature f, Core.Numbers n) {
        owner = f; this.g = g; f.summit = this; vol = f.vol; r = null; Site s = site = new Site(); s.x = n.i(); s.y = n.i(); s.z = n.i(); s.seed = n.i(); s.type = Type.values()[n.i()]; s.name = "Mount " + Town.FIRST[n.i()]; s.key = Chunk.key(s.x, s.z); top = s.y + 1; R0 = s.type == Type.LAIR ? 13 : 12; int who = n.i(); if (s.type == Type.FORGE) page = words(who);
        chest = n.place(); altar = n.place(); book = n.place(); boolean there = n.i() != 0; double[] q = n.d(3); if (there) bed = q; for (int k = n.i(); k > 0; k--) posts.add(n.d(4));
    }
    Summit(Gen g, Site s, Gen.Feature f) {
        owner=f;
        this.g = g; site = s; r = new Rng(s.seed * 17 + 3); top = s.y + 1; R0 = s.type == Type.LAIR ? 13 : 12; int R = R0 + 11; f.x = s.x; f.y = s.y; f.z = s.z; f.keepClear = R0 + 4; f.summit = this;
        vol = f.vol = new Dungeon.Vol(s.x - R, top - 22, s.z - R, s.x + R, top + 26, s.z + R); f.grow(s.x - R, s.z - R); f.grow(s.x + R, s.z + R); shape(R);
        switch (s.type) { case LAIR -> lair(); case FORGE -> forge(); case SAGE -> sage(); }
        T = null;
    }
    private double target(int x, int z) { int i = x - X0, j = z - Z0; return i < 0 || j < 0 || i >= W || j >= W ? top : T[i + j * W]; }
    /** Levels the top and lets it run out into the mountain, with the mountain's own roughness coming back towards the edge. */
    private void shape(int R) {
        W = R * 2 + 3; X0 = site.x - R - 1; Z0 = site.z - R - 1; T = new double[W * W]; double[] nat = new double[W * W], amp = new double[W * W]; Noise N = g.N;
        for (int j = 0; j < W; j++) for (int i = 0; i < W; i++) {
            double x = X0 + i + .5, z = Z0 + j + .5, d = Math.hypot(x - site.x - .5, z - site.z - .5), h = g.column(x, z, c).h, k = Noise.ss(R0 - 1, R0 + 9.5, d + 1.4 * N.n2(x * .1, z * .1)); nat[i + j * W] = h; amp[i + j * W] = c.mm * 5.5 * k;
            double t = top + .25 * N.n2(x * .15, z * .15) + (h - top) * k; if (site.type == Type.LAIR && d < 7) { double q = 1 - d / 6.4; if (q > 0) t += Math.min(1.9, q * 3.4) + .16 * N.n2(x * .5, z * .5); } T[i + j * W] = t;
        }
        for (int j = 1; j < W - 1; j++) for (int i = 1; i < W - 1; i++) {
            int k = i + j * W, x = X0 + i, z = Z0 + j; double sx = (T[k + 1] - T[k - 1]) * .5, sz = (T[k + W] - T[k - W]) * .5, s2 = sx * sx + sz * sz, inv = 1 / Math.sqrt(1 + Math.min(36, s2)), t = T[k], d = Math.hypot(x - site.x, z - site.z); if (d > R0 + 10.4) continue; double sl = Math.sqrt(s2), A = amp[k] + Math.min(1.2, Math.max(0, sl - .7)) * 4 * Noise.ss(R0, R0 + 9.5, d); g.column(x + .5, z + .5, c);
            int lo = (int) Math.max(vol.y0, Math.min(nat[k] - 7, t - 6)), hi = (int) Math.min(vol.y0 + vol.h - 1, Math.max(nat[k] + 7, t + 4)); double up = -1; int depth = 0;
            for (int y = hi; y >= lo; y--) {
                double v = (t - y - .5 + A * g.over(x + .5, y + .5, z + .5)) * inv; if (v <= 0) { vol.rock(x, y, z, AIR, v); up = v; depth = 0; continue; }
                int id = STONE; if (site.type == Type.LAIR && d < 6.2 && y >= top - 1) id = HOARD; else if (depth < 3) { int cov = g.cover(c, inv, y + .5, x, z); double n = N.n2(x * .17 + 40, z * .17); id = d < R0 + 1.5 ? switch (site.type) { case LAIR -> n > .15 ? SLATE : n < -.25 ? DIRT : STONE; case SAGE -> depth == 0 ? GRASS : DIRT; default -> n > .2 ? SLATE : STONE; } : depth < (cov == SNOW ? 2 : 1) ? cov : STONE; }
                vol.rock(x, y, z, id, v); depth++;
            }
        }
    }
    private int floor(int x, int z) { return (int) Math.floor(target(x, z) + .5); }
    private void set(int x, int y, int z, int v) { vol.set(site.x + x, y, site.z + z, v); }
    /** Something that stands on the natural ground. */ private int[] put(int x, int z, int v) { int y = floor(site.x + x, site.z + z); set(x, y, z, v); return new int[]{site.x + x, y, site.z + z}; }
    /** A tapering rod of round stone. */
    private void rod(double x, double y, double z, double dx, double dy, double dz, double len, double r0, double r1, int id) {
        double l = Math.sqrt(dx * dx + dy * dy + dz * dz); dx /= l; dy /= l; dz /= l; double e = Math.max(r0, r1) + 1.3; int x0 = (int) Math.floor(Math.min(x, x + dx * len) - e), x1 = (int) Math.ceil(Math.max(x, x + dx * len) + e), y0 = (int) Math.floor(Math.min(y, y + dy * len) - e), y1 = (int) Math.ceil(Math.max(y, y + dy * len) + e), z0 = (int) Math.floor(Math.min(z, z + dz * len) - e), z1 = (int) Math.ceil(Math.max(z, z + dz * len) + e);
        for (int k = z0; k <= z1; k++) for (int i = x0; i <= x1; i++) for (int j = y0; j <= y1; j++) {
            double px = i + .5 - x, py = j + .5 - y, pz = k + .5 - z, t = Math.max(0, Math.min(len, px * dx + py * dy + pz * dz)), qx = px - dx * t, qy = py - dy * t, qz = pz - dz * t, d = r0 + (r1 - r0) * t / len - Math.sqrt(qx * qx + qy * qy + qz * qz) + .22 * g.N.n3(i * .4, j * .4, k * .4);
            if (d <= -.9) continue; int q = vol.at(i, j, k); if (q < 0) continue; int was = vol.v[q] & 0xffff; if (was == Dungeon.NONE ? d <= 0 : vol.r[q] == 0 || d * 127 <= vol.r[q]) continue; vol.rock(i, j, k, d > 0 ? id : AIR, d);
        }
    }

    // ------------------------------------------------------------ a dragon's bed
    private void lair() {
        double gap = r.next() * 6.283; for (int i = 0; i < 15; i++) { double a = i * .4189 + r.next() * .2, off = Math.abs(Math.IEEEremainder(a - gap, 6.283)); if (off < .52 || Math.abs(off - 2.7) < .24) continue; double d = R0 - .5 + r.next() * 2, x = site.x + .5 + StrictMath.cos(a) * d, z = site.z + .5 + StrictMath.sin(a) * d; rod(x, target((int) x, (int) z) - 2, z, StrictMath.cos(a) * .45, 1, StrictMath.sin(a) * .45, 6 + r.next() * 6, 1.7 + r.next() * .6, .35, r.next() < .4 ? SLATE : STONE); }
        bed = new double[]{site.x + .5, target(site.x, site.z) + .1, site.z + .5}; int[] all = {Props.BONEPILE, Props.BONEPILE, Props.VASES, Props.RACK, Props.BONEPILE, Props.CRATE, Props.GOODS, Props.STATUE, Props.BARREL, Props.BONEPILE, Props.HARP, Props.SACKS};
        for (int i = 0; i < all.length; i++) { double a = i * .5236 + r.next() * .3, d = i % 3 == 0 ? 6.5 : 7.6 + r.next() * 3; put((int) Math.round(StrictMath.cos(a) * d), (int) Math.round(StrictMath.sin(a) * d), Props.at(all[i], r.next(4), r.next(16))); }
        double a = gap + Math.PI; chest = put((int) Math.round(StrictMath.cos(a) * 5), (int) Math.round(StrictMath.sin(a) * 5), CHEST); put((int) Math.round(StrictMath.cos(a + .5) * 5), (int) Math.round(StrictMath.sin(a + .5) * 5), CHEST); put((int) Math.round(StrictMath.cos(a - .5) * 5.4), (int) Math.round(StrictMath.sin(a - .5) * 5.4), M_GOLD); put((int) Math.round(StrictMath.cos(a - .9) * 5), (int) Math.round(StrictMath.sin(a - .9) * 5), CHEST);
    }

    // ------------------------------------------------------------ the star forge
    private void forge() {
        for (int z = -8; z <= 8; z++) for (int x = -8; x <= 8; x++) { double d = Math.hypot(x, z); if (d > 8.3) continue; int id = d < 1.6 ? RUNESTONE : d > 7.2 ? BR_SLATE : d > 3.6 && d < 4.6 ? BR_SLATE : (x == 0 || z == 0 || Math.abs(x) == Math.abs(z)) && d > 4 ? RUNESTONE : MARBLE; for (int y = 1; y <= 3; y++) set(x, top - y, z, y == 1 ? id : COBBLE); for (int y = 0; y < 5; y++) set(x, top + y, z, AIR); }
        for (int i = 0; i < 8; i++) { double a = i * .7854 + .3927; int x = (int) Math.round(StrictMath.cos(a) * 7.6), z = (int) Math.round(StrictMath.sin(a) * 7.6), h = i % 2 == 0 ? 7 : 3 + r.next(3); set(x, top, z, BR_SLATE); for (int y = 1; y < h; y++) set(x, top + y, z, Blueprint.sh(BR_SLATE, S_PILLAR)); if (h == 7) { set(x, top + 7, z, M_COPPER); set(x, top + 8, z, LAMP); } }
        for (int z = -1; z <= 1; z++) for (int x = -1; x <= 1; x++) set(x, top, z, x == 0 && z == 0 ? RUNESTONE : Blueprint.sh(BR_SLATE, S_SLAB)); set(0, top + 1, 0, Props.at(Props.ALTAR, 3)); altar = new int[]{site.x, top + 1, site.z};
        set(4, top, 0, Props.at(Props.ANVIL, 0)); set(4, top, 2, Props.at(Props.GRINDSTONE, 0)); set(-4, top, -2, FURNACE); set(-4, top, -1, Props.at(Props.BRAZIER, 1)); set(-4, top, 1, Props.at(Props.LECTERN, 1)); book = new int[]{site.x - 4, top, site.z + 1}; set(0, top, -5, CHEST); chest = new int[]{site.x, top, site.z - 5}; set(1, top, -5, Props.at(Props.CRATE, 3)); set(3, top, -4, Props.at(Props.RACK, 3));
        for (int i = 0; i < 4; i++) { int x = i < 2 ? -5 : 5, z = i % 2 == 0 ? -3 : 3; if (i == 0) z = -4; set(x, top, z, BR_SLATE); posts.add(new double[]{site.x + x + .5, top + 1, site.z + z + .5, Math.atan2(-x, -z)}); }
        for (int i = 0; i < 6; i++) { double a = i * 1.05 + r.next() * .5, d = R0 + r.next() * 2, x = site.x + .5 + StrictMath.cos(a) * d, z = site.z + .5 + StrictMath.sin(a) * d; rod(x, target((int) x, (int) z) - 1.4, z, StrictMath.cos(a) * .3, 1, StrictMath.sin(a) * .3, 2.4 + r.next() * 2.4, 1.3, .5, i % 2 == 0 ? STARMETAL : SLATE); }
        page = words(r.next(Mob.NAMES.length));
    }

    // ------------------------------------------------------------ the garden of the sage
    private void sage() {
        // a pavilion with a floor of cherry wood and a roof whose corners point at the sky
        int bz = -4; for (int z = -3; z <= 3; z++) for (int x = -4; x <= 4; x++) { set(x, top - 1, bz + z, COBBLE); set(x, top - 2, bz + z, COBBLE); for (int y = 0; y < 5; y++) set(x, top + y, bz + z, AIR); set(x, top, bz + z, Math.abs(x) == 4 || Math.abs(z) == 3 ? Blueprint.sh(BR_STONE, S_SLAB) : Blueprint.sh(P_CHERRY, S_SLAB)); }
        for (int s = -1; s <= 1; s += 2) for (int z = -2; z <= 2; z += 4) for (int y = 0; y < 4; y++) set(s * 3, top + y, bz + z, y == 0 ? BR_STONE : Blueprint.sh(LOG_CHERRY, S_PILLAR));
        for (int x = -2; x <= 2; x++) for (int y = 0; y < 4; y++) set(x, top + y, bz - 2, y == 0 ? BR_STONE : y < 3 && Math.abs(x) == 1 ? Blueprint.sh(GLASS, S_PANEL_X) : y == 3 ? LOG_CHERRY : PLASTER);
        for (int s = -1; s <= 1; s += 2) for (int z = -1; z <= 1; z++) { set(s * 3, top + 3, bz + z, LOG_CHERRY); if (z == 0) set(s * 3, top + 2, bz, Props.at(Props.BANNER, s > 0 ? 0 : 1, 6)); } for (int x = -2; x <= 2; x++) set(x, top + 3, bz + 2, LOG_CHERRY);
        Blueprint b = new Blueprint("roof"); Blueprint.hip(b, -4, 4, -3, 3, 0, ROOF_TEAL, true); for (int[] q : b.cells) set(q[0], top + 4 + q[1], bz + q[2], q[3]);
        set(0, top + 1, bz - 1, Props.at(Props.RUG, 3, 6)); set(-2, top + 1, bz, Props.at(Props.TABLE, 1)); set(-2, top + 1, bz - 1, SHELF); set(2, top + 1, bz - 1, CHEST); chest = new int[]{site.x + 2, top + 1, site.z + bz - 1}; set(2, top + 2, bz + 2, LANTERN); set(-2, top + 2, bz + 2, LANTERN); for (int s = -1; s <= 1; s += 2) set(s * 2, top + 1, bz + 2, AIR); set(-2, top + 2, bz + 2, AIR); set(2, top + 2, bz + 2, AIR);
        // a place to sit at the edge, a bell for the wind, a path between stones
        altar = new int[]{site.x, top, site.z + 8}; set(0, top, 8, Props.at(Props.RUG, 3, 1)); set(-5, top, 3, Props.at(Props.BELL, 1)); set(4, top, 4, Props.at(Props.CAULDRON, 3)); set(5, top, 5, Props.at(Props.LOGPILE, 0)); set(-5, top, 6, Props.at(Props.LAMPPOST, 3)); set(5, top, 1, Props.at(Props.LAMPPOST, 3));
        for (int z = 0; z <= 7; z++) set((z & 2) == 0 ? 0 : 1, top - 1, z, COBBLE);
        posts.add(new double[]{site.x + .5, top + .1, site.z + 8.5, 0});
        // a cherry tree that has no business blooming at this height
        int tx = -8, tz = -1, ty = floor(site.x + tx, site.z + tz); for (int y = -1; y < 5; y++) set(tx + (y > 2 ? 1 : 0), ty + y, tz, T_CHERRY); for (int y = 3; y <= 7; y++) for (int z = -3; z <= 3; z++) for (int x = -3; x <= 3; x++) { double d = Math.sqrt(x * x + z * z + (y - 5) * (y - 5) * 2.2); int i = vol.at(site.x + tx + 1 + x, ty + y, site.z + tz + z); if (d < 3.3 + .5 * g.N.n3(x * .5, y * .5, z * .5) && i >= 0 && (vol.v[i] == AIR || (vol.v[i] & 0xffff) == Dungeon.NONE)) set(tx + 1 + x, ty + y, tz + z, L_CHERRY); }
        int[] grow = {MOONBLOOM, FL_BLUE, FL_WHITE, FERN, FL_RED, HEATHER, TALLGRASS, TALLGRASS, FL_WHITE}; for (int i = 0; i < 90; i++) { double a = r.next() * 6.283, d = 2 + r.next() * (R0 - 2); int x = (int) Math.round(StrictMath.cos(a) * d), z = (int) Math.round(StrictMath.sin(a) * d), y = floor(site.x + x, site.z + z); if (Math.abs(x) < 6 && z < 1 && z > -9 || Math.abs(x) < 2) continue; int q = vol.at(site.x + x, y, site.z + z), u = vol.at(site.x + x, y - 1, site.z + z); if (q < 0 || u < 0 || vol.v[q] != AIR || vol.v[u] != GRASS) continue; set(x, y, z, grow[r.next(grow.length)]); }
        for (int s = -1; s <= 1; s += 2) for (int y = 0; y < 5; y++) set(s * 4, top + y, 8, y == 4 ? Props.at(Props.PENNANT, 3, s < 0 ? 1 : 3) : Blueprint.sh(LOG_CHERRY, S_FENCE));
    }
}
