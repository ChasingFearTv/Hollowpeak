package hp;

import static hp.Blocks.*;
import static hp.Noise.*;

import engine.gfx.Fx;
import java.util.*;

/** Floating islands: pieces torn out of the land, with broken rock layers, hanging spires, loose rubble, ponds that spill over the rim, and rising wind that carries a glider up. */
public final class Isles {
    static final int CELL = 340; static final double FAR = 120; static final int PLAIN = 0, CRAG = 1, SPLIT = 2, RUIN = 3;
    /** One rock mass: middle, radius, depth, how far its top lies below the turf (or its own height when loose), and how pointed it is. */
    static final class Lobe { double x, z, r, deep, top, pow; boolean loose; }
    public static final class Isle {
        public double x, y, z, R; double reach, deep, peakH, tx, tz, px, pz, ca, sa; int lo, hi, kind, bio, seed; Lobe[] lobes; final double[] rim = new double[48]; final ArrayList<Gen.Tree> trees = new ArrayList<>();
        /** The brook: lip, direction, half width, level, spring pond, and where it lands. */ boolean brook; double lx, lz, dx, dz, w, level, sx, sz, sr, land; /** Pool dug for it on dry ground. */ double poolX, poolZ, poolR, poolL;
        /** Rising wind: place and height of the ground (0 = none). */ public double ux, uz, ug;
    }
    static final double WIND = 5.5;
    private final Gen g; private final Noise N; private final Gen.Col c = new Gen.Col();
    // the column being looked at
    private final Lobe[] act = new Lobe[40]; private final double[] rel = new double[40]; private int n; private double surf, small; /** After at(): surface height above the point, and how deep the point lies in its rock mass (0 to 1). */ double topAt, deepAt; double wet;
    Isles(Gen g) { this.g = g; N = g.N; }

    // ------------------------------------------------------------ placing
    public List<Isle> near(double x, double z, double rad) {
        ArrayList<Isle> out = new ArrayList<>(2); double q = rad + FAR;
        for (int i = (int) Math.floor((x - q) / CELL); i <= Math.floor((x + q) / CELL); i++) for (int j = (int) Math.floor((z - q) / CELL); j <= Math.floor((z + q) / CELL); j++) { Isle s = cell(i, j); if (s != null && Math.hypot(s.x - x, s.z - z) < rad + s.reach) out.add(s); }
        return out;
    }
    /** Isles whose middle lies in a square. */
    List<Isle> in(int x0, int z0, int size) { ArrayList<Isle> out = new ArrayList<>(); for (int i = Math.floorDiv(x0, CELL); i <= Math.floorDiv(x0 + size, CELL); i++) for (int j = Math.floorDiv(z0, CELL); j <= Math.floorDiv(z0 + size, CELL); j++) { Isle s = cell(i, j); if (s != null && s.x >= x0 && s.z >= z0 && s.x < x0 + size && s.z < z0 + size) out.add(s); } return out; }
    private static final Object NONE = new Object();
    private Isle cell(int gx, int gz) { long k = Chunk.key(gx, gz); Object o = g.S.isles.get(k); if (o == null) { Isle s = build(gx, gz); o = s == null ? NONE : s; Object old = g.S.isles.putIfAbsent(k, o); if (old != null) o = old; } return o == NONE ? null : (Isle) o; }

    private Lobe lobe(double x, double z, double r, double deep, double top, double pow, boolean loose) { Lobe l = new Lobe(); l.x = x; l.z = z; l.r = r; l.deep = deep; l.top = top; l.pow = pow; l.loose = loose; return l; }
    private Isle build(int gx, int gz) {
        if (N.hash(gx, gz, 191) > g.S.style.isles) return null; Rng r = new Rng((int) (N.hash(gx, gz, 192) * 2147483647.0)); Isle s = new Isle(); s.R = 9 + 46 * StrictMath.pow(r.next(), 2.2); s.x = (gx + .2 + .6 * r.next()) * CELL; s.z = (gz + .2 + .6 * r.next()) * CELL; s.seed = r.next(9000); double R = s.R, k = r.next();
        if (Math.hypot(s.x, s.z) < 60 + R) return null; s.kind = R < 14 || k < .34 ? PLAIN : k < .60 ? CRAG : k < .80 ? SPLIT : RUIN; double D = s.deep = R * (.85 + .65 * r.next()) * (R < 14 ? 1.45 : 1); ArrayList<Lobe> l = new ArrayList<>(); l.add(lobe(s.x, s.z, R * .80, D, 0, .62, false));
        for (int i = 2 + r.next(4), a0 = r.next(360), m = i; i > 0; i--) { double a = a0 * .01745 + i * 6.283 / m + (r.next() - .5) * .9, q = R * (.42 + .34 * r.next()); l.add(lobe(s.x + StrictMath.cos(a) * q, s.z + StrictMath.sin(a) * q, R * (.30 + .28 * r.next()), D * (.34 + .52 * r.next()), 0, .55 + .5 * r.next(), false)); }
        for (int i = 3 + (int) (R / 9); i > 0; i--) { double a = r.next() * 6.283, q = R * .58 * Math.sqrt(r.next()), e = q / R; l.add(lobe(s.x + StrictMath.cos(a) * q, s.z + StrictMath.sin(a) * q, Math.max(2.2, R * (.11 + .15 * r.next())), D * (1.02 - .5 * e) * (.72 + .46 * r.next()), -D * .16, 1.05, false)); } // hanging spires
        for (int i = 3 + r.next(5) + (int) (R / 14); i > 0; i--) { double a = r.next() * 6.283, q = R * (1.12 + .62 * r.next()) + 2, e = 1.4 + (R * .11 + 1) * r.next() * r.next() * 1.7; l.add(lobe(s.x + StrictMath.cos(a) * q, s.z + StrictMath.sin(a) * q, e, e * (1.3 + 1.1 * r.next()), (r.next() * 1.15 - .85) * D * .7, .8, true)); } // rubble that broke off
        s.lobes = l.toArray(new Lobe[0]); double deepest = 0; for (Lobe q : s.lobes) { s.reach = Math.max(s.reach, Math.hypot(q.x - s.x, q.z - s.z) + q.r * 1.45 + 2); deepest = Math.max(deepest, q.loose ? q.deep - q.top : q.deep - q.top); }
        double mh = SEA; for (int i = 0; i < 19; i++) { double a = i * 2.4, q = s.reach * Math.sqrt(i / 18.0); g.column(s.x + StrictMath.cos(a) * q, s.z + StrictMath.sin(a) * q, c); mh = Math.max(mh, c.h + c.mm * 9); if (i == 0) s.bio = c.mm > .45 ? 8 : c.bio; }
        s.y = Math.floor(Math.max(SEA + 58 + 130 * StrictMath.pow(r.next(), 1.4), mh + deepest + 15)); s.lo = (int) (s.y - deepest - 6); double peak = s.kind == CRAG ? R * (.62 + .4 * r.next()) : 0; s.hi = (int) (s.y + peak * 1.2 + 9); if (s.hi > H - 34) return null; for (Lobe q : s.lobes) if (q.loose) q.top += s.y;
        double a = r.next() * 6.283; s.ca = StrictMath.cos(a); s.sa = StrictMath.sin(a); double t = (r.next() - .5) * .16; s.tx = -s.sa * t; s.tz = s.ca * t; s.px = s.x + s.ca * R * .26; s.pz = s.z + s.sa * R * .26; s.peakH = peak;
        rim(s); if (s.kind != CRAG && R > 13 || R > 24) brook(s, r); wind(s, r); if (s.brook) rim(s); plant(s, r); return s;
    }
    private void rim(Isle s) { for (int i = 0; i < 48; i++) { double a = i * 6.28318 / 48, x = StrictMath.cos(a), z = StrictMath.sin(a), q = s.R * 1.35; for (; q > 1; q -= .5) { if (column(s, s.x + x * q, s.z + z * q, false) == 0) continue; if (at(s, s.x + x * q, surf - 1.7, s.z + z * q, false) > 0) break; } s.rim[i] = q; } }
    private void brook(Isle s, Rng r) {
        if (r.next() > .72) return; int a0 = r.next(48); double bestD = 9; for (int i = 0; i < 24; i++) {
            int k = (a0 + i * 2) % 48; double a = k * 6.28318 / 48, dx = StrictMath.cos(a), dz = StrictMath.sin(a), lx = s.x + dx * s.rim[k], lz = s.z + dz * s.rim[k], back = Math.min(15, s.rim[k] * .62); if (s.kind == CRAG && dx * s.ca + dz * s.sa > -.2) continue; boolean ok = true; for (double q = -back - 5; q < 2 && ok; q += 2.5) { g.column(lx + dx * q, lz + dz * q, c); ok = c.wl < 0 && c.h > SEA + 1 && c.edge > 3; } if (!ok) continue;
            double drop = s.y - SEA, X = lx + dx * (1.5 + drop * .012), Z = lz + dz * (1.5 + drop * .012); g.column(X, Z, c); double land = c.wl >= 0 ? c.wl : c.h < SEA - 1 ? SEA - .12 : 0, pr = 0, pl = 0, d = 0;
            if (land == 0) { if (c.mm > .3 || c.edge < 16 || c.h < SEA + 3) continue; pr = 4.2 + s.R * .07; double lo = c.h, hi = c.h; for (int q = 0; q < 14; q++) { g.column(X + StrictMath.cos(q * .449) * pr * 1.25, Z + StrictMath.sin(q * .449) * pr * 1.25, c); lo = Math.min(lo, c.h); hi = Math.max(hi, c.h); } d = hi - lo; pl = Math.floor(lo) + .5 > lo - .05 ? lo - .2 : lo - .1; if (d > 2.6 || d >= bestD || !g.clear(X, Z, 20)) continue; }
            bestD = d; s.brook = true; s.lx = lx; s.lz = lz; s.dx = dx; s.dz = dz; s.w = .85 + s.R * .020; s.level = s.y + .6; s.sx = lx - dx * back; s.sz = lz - dz * back; s.sr = 2.4 + s.R * .065; s.land = land == 0 ? pl : land; s.poolX = X; s.poolZ = Z; s.poolR = pr; s.poolL = pl; if (d < .8) break;
        }
    }
    private void wind(Isle s, Rng r) { int a0 = r.next(48); for (int i = 0; i < 48; i++) { int k = (a0 + i * 7) % 48; double a = k * 6.28318 / 48, q = s.rim[k] + WIND + 2.5, X = s.x + StrictMath.cos(a) * q, Z = s.z + StrictMath.sin(a) * q; if (s.brook && Math.hypot(X - s.poolX, Z - s.poolZ) < 14) continue; boolean free = true; for (Lobe l : s.lobes) if (l.loose && Math.hypot(l.x - X, l.z - Z) < l.r * 1.4 + WIND) free = false; g.column(X, Z, c); if (!free || c.h < SEA + 2 || c.edge < 9 || c.mm > .5) continue; double h = c.h; g.column(X + 3, Z, c); double e = Math.abs(c.h - h); g.column(X, Z + 3, c); if (Math.max(e, Math.abs(c.h - h)) > 2.4) continue; s.ux = X; s.uz = Z; s.ug = h; return; } }
    private void plant(Isle s, Rng r) {
        g.column(s.x, s.z, c); double thick = clamp(c.tree, .08, .9); int want = (int) (s.R * s.R * .030 * (.25 + thick)) + 1; for (int i = 0; i < want * 2 && s.trees.size() < want; i++) {
            double a = r.next() * 6.283, q = Math.sqrt(r.next()) * .93; int k = (int) (a / 6.28318 * 48) % 48; int x = (int) Math.floor(s.x + StrictMath.cos(a) * q * s.rim[k]), z = (int) Math.floor(s.z + StrictMath.sin(a) * q * s.rim[k]); if (column(s, x + .5, z + .5, false) == 0) continue; double h = surf; if (wet < 1.6 || s.kind == RUIN && Math.hypot(x - s.x, z - s.z) < 9) continue; column(s, x + 1.5, z + .5, false); double e = Math.abs(surf - h); column(s, x + .5, z + 1.5, false); e = Math.max(e, Math.abs(surf - h)); if (e > .85) continue; int y = ground(s, x, z); if (y < 0) continue; boolean close = false; for (Gen.Tree t : s.trees) close |= Math.abs(t.x - x) + Math.abs(t.z - z) < 5; if (close) continue;
            double p = r.next(); Gen.Tree t = new Gen.Tree(); t.x = x; t.y = y; t.z = z; t.seed = r.next(1000000); t.t = switch (s.bio) { case 0, Gen.FIELDS -> p < .6 ? "oak" : "birch"; case 1 -> p < .6 ? "oak" : "birch"; case 2 -> p < .85 ? "autumn" : "birch"; case 3 -> "cherry"; case 4, Gen.BADLANDS -> p < .5 ? "acacia" : "cactus"; case 5 -> "acacia"; case 6 -> p < .5 ? "jungle" : "joak"; case Gen.MARSH -> "willow"; case Gen.ELDER -> p < .7 ? "joak" : "oak"; case Gen.GLADE -> p < .75 ? "shroom" : "birch"; default -> "pine"; };
            if(g.S.ecology) {
                boolean cold=s.bio==7 || s.bio==29 || y>SEA+200;
                t.t=cold ? "pine" : Ecology.of(s.bio).pick(p);
                if(t.t==null || t.t.equals("giant") || t.t.equals("willow")) t.t=Ecology.of(13).pick(p);
                if(q>.8 || s.kind==RUIN && Math.hypot(x-s.x,z-s.z)<14) continue;
                Grove.size(t,13,.5+.45*q,N,0,g.S.wilds);
                t.snowy=cold;
            }
            s.trees.add(t);
        }
    }
    /** Highest solid voxel of an isle in a column, or -1. */
    int ground(Isle s, int x, int z) { if (column(s, x + .5, z + .5, true) == 0) return -1; int y = (int) surf + 2; for (int k = 0; k < 8; k++, y--) if (at(s, x + .5, y + .5, z + .5, true) > 0) return y; return -1; }

    // ------------------------------------------------------------ shape
    private double hill(Isle s, double x, double z) {
        double h = s.y + 2.1 * N.n2(x * .034 + s.seed, z * .034) + .7 * N.n2(x * .11, z * .11 + s.seed) + s.tx * (x - s.x) + s.tz * (z - s.z);
        if (s.peakH > 0) { double p = 1 - Math.hypot(x - s.px, z - s.pz) / (s.R * .62) + .22 * N.n2(x * .06 + 9, z * .06 + s.seed); if (p > 0) { double e = 1 - Math.abs(N.n2(x * .085 + s.seed, z * .085)); h += s.peakH * StrictMath.pow(Math.min(1, p), 1.35) * (.55 + .6 * e * e); } }
        if (s.kind == SPLIT) h -= ss(-.5, .5, side(s, x, z)) * (1.6 + s.R * .085); wet = 99;
        if (s.brook) { double ax = x - s.lx, az = z - s.lz, along = ax * s.dx + az * s.dz, off = -ax * s.dz + az * s.dx, len = Math.hypot(s.sx - s.lx, s.sz - s.lz); double chan = along < -len || along > 5 ? 99 : Math.abs(off - .9 * StrictMath.sin((along + len) * .42) * ss(0, 4, -along) * ss(0, 4, along + len)) - s.w, pond = Math.hypot(x - s.sx, z - s.sz) / (1 + .22 * N.n2(x * .16, z * .16 + s.seed)) - s.sr; wet = Math.min(chan, pond); double k = 1 - ss(1.2, 8, wet); h = lerp(h, s.level + .32, k); if (wet < 0) h = s.level - Math.min(1.5, .35 - wet * .75); }
        return h;
    }
    private double side(Isle s, double x, double z) { double dx = x - s.x, dz = z - s.z; return dx * s.ca + dz * s.sa + s.R * .10 + 2.6 * N.n2(x * .07, z * .07 + s.seed) + 1.1 * N.n2(x * .2 + s.seed, z * .2); }
    private double cut;
    /** Looks up everything about a column of an isle; returns how many rock masses can be met there. */
    int column(Isle s, double x, double z, boolean loose) {
        n = 0; double ex = x - s.x, ez = z - s.z; if (ex * ex + ez * ez > s.reach * s.reach) return 0; boolean first = true; double big = 0;
        for (Lobe l : s.lobes) { if (l.loose && !loose || n == act.length) continue; double dx = x - l.x, dz = z - l.z, q = dx * dx + dz * dz, m = l.r * 1.42 + 1.5; if (q > m * m) continue; if (first) { first = false; big = N.n2(x * .052 + s.seed, z * .052) * .26; small = N.n2(x * .17, z * .17 + s.seed) * .11; surf = hill(s, x, z); cut = s.kind == SPLIT ? side(s, x, z) : 99; } act[n] = l; rel[n++] = Math.sqrt(q) / l.r * (1 + (l.loose ? small * 2.2 : big + small)); }
        return n;
    }
    /** Density at a height of the current column, positive inside. rough adds cracks and ledges. */
    double at(Isle s, double x, double y, double z, boolean rough) {
        double best = -9; boolean loose = false; for (int i = 0; i < n; i++) {
            Lobe l = act[i]; double up = (l.loose ? l.top + small * 6 : surf + l.top) - y, t = up / l.deep; if (up < -4 || t > 1.2) continue; double tt = clamp(t, 0, 1), prof = l.pow == 1.05 ? 1 - tt : StrictMath.pow(1 - tt, l.pow), notch = up > 1.4 && up < 6.2 ? 1 - Math.abs(up - 3.8) / 2.4 : 0; // the soil under the turf has crumbled away
            double lat = (prof - rel[i]) * l.r * .84 - Math.max(0, notch) * Math.min(1.5, l.r * .10) - Math.max(0, t - 1) * l.deep * .5, d = Math.min(lat, up); if (d > best) { best = d; topAt = l.loose ? l.top + small * 6 : surf; deepAt = t; loose = l.loose; } }
        if (!loose && cut < 98) { double up = topAt - y, gap = Math.abs(cut) - Math.max(.0, 1.7 + s.R * .025 - up * .045); if (gap < best) best = gap; }
        if (rough && best > -3.4 && best < 3.4) { double up = topAt - y; if (up > .7) best = Math.min(best + g.crag(x, y, z) * (loose ? .45 : Math.min(1.25, .5 + s.R / 34)) * ss(.7, 4.5, up), Math.max(best, up)); }
        return best;
    }
    /** What an isle is made of. depth counts solid voxels below the open air, up is how far the turf lies above, t the depth within the rock mass. */
    int rock(Isle s, double x, double y, double z, int depth, double ny, double up, double t) {
        boolean dry = s.bio == 4 || s.bio == Gen.BADLANDS || s.bio == 5, cold = s.bio == 7 || g.S.ecology && s.bio==29; double soil = 2.3 + 1.3 * N.n2(x * .12, z * .12 + s.seed);
        if(g.S.ecology && depth==0 && !dry && !cold && up<2 && y<SEA+186 && ny>.62 && wet>1 && wet<3.6) return MOSS;
        if (depth == 0 && up < 3 && ny > .42) return s.brook && wet < .9 ? N.n2(x * .3, z * .3) > 0 ? STONE : SAND : cold || y > SEA + 200 + 12 * N.n2(x * .08, z * .08) ? SNOW : s.bio == 4 ? SAND : s.bio == Gen.BADLANDS && N.n2(x * .06, z * .06) > .05 ? REDROCK : ny < .6 ? STONE : GRASS;
        if (up < soil && (s.kind != CRAG || ny > .5 || y < s.y + 3)) return s.bio == 4 ? SAND : DIRT; if (depth == 0 && ny > .55 && t < .6 && N.n2(x * .13 + 5, z * .13) > -.15) return dry ? REDROCK : MOSS;
        if (t > .28 && depth < 2 && t < 1.1 && N.n3(x * .23, y * .23, z * .23 + s.seed) > .66) return SKYSILVER;
        double q = (y + 2.6 * N.n2(x * .037, z * .037 + s.seed) + .7 * N.n2(x * .15, z * .15)) * .27; int b = (int) Math.floor(q); double h = N.hash(b, s.seed, 7); if (t > .72) return h < .55 ? SLATE : SKYSTONE; return dry ? h < .46 ? REDROCK : h < .66 ? CLAY : h < .84 ? STONE : SLATE : h < .44 ? STONE : h < .66 ? SLATE : h < .80 ? SKYSTONE : h < .90 ? CLAY : STONE;
    }

    // ------------------------------------------------------------ into the chunk
    /** Digs the pool a brook falls into, on otherwise dry land. */
    void pool(Isle s, double x, double z, Gen.Col o) {
        if (!s.brook || s.poolR == 0 || o.wl >= 0) return; double d = Math.hypot(x - s.poolX, z - s.poolZ) / (s.poolR * (1 + .2 * N.n2(x * .19, z * .19))); if (d > 2.4) return; double L = s.poolL;
        if (d < 1) { o.h = L - .35 - 2.4 * (1 - d * d); o.wl = o.near = L; o.edge = 0; o.fx = o.fz = 0; o.foam = clamp(1.1 - Math.hypot(x - s.poolX, z - s.poolZ) / 3.4, 0, 1); } else { double k = ss(1, 2.4, d); o.h = lerp(Math.max(L + .22, Math.min(o.h, L + .8)), o.h, k); o.edge = Math.min(o.edge, (d - 1) * s.poolR); }
    }
    boolean inPool(double x, double z) { for (Isle s : near(x, z, 4)) if (s.brook && s.poolR > 0 && Math.hypot(x - s.poolX, z - s.poolZ) < s.poolR * 1.4 + 1 || s.ug > 0 && Math.hypot(x - s.ux, z - s.uz) < WIND) return true; return false; }
    /** Water, roots, vines, crystals, ruins and trees. */
    void dress(Chunk ck, List<Isle> list, int X0, int Z0, Gen.Put p) {
        for (Isle s : list) {
            if (s.brook) for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) {
                double px = X0 + x + .5, pz = Z0 + z + .5; if (Math.abs(px - s.sx) + Math.abs(pz - s.sz) > 48 || column(s, px, pz, false) == 0 || wet >= .25) continue; int i = x + z * CS, b = i * H, top = (int) Math.ceil(s.level) - 1, y = top; while (y > top - 4 && KIND[ck.T[b + y] & 255] != K_SMOOTH) y--; if (y == top || y == top - 4) continue; for (int q = y + 1; q <= top; q++) { ck.T[b + q] = WATER; ck.D[b + q] = -128; } for (int q = top + 1; q < top + 3; q++) if (KIND[ck.T[b + q] & 255] == K_PLANT) ck.T[b + q] = AIR;
                double near = ss(12, 0, Math.hypot(px - s.lx, pz - s.lz)), v = .35 + 1.5 * near; ck.level[i] = (short) Math.round(s.level * 64); ck.flowX[i] = (byte) (s.dx * v * 32); ck.flowZ[i] = (byte) (s.dz * v * 32); ck.foam[i] = (byte) (int) (255 * clamp(near * 1.3 - .55, 0, .8));
            }
            Rng r = new Rng(s.seed * 31 + 5); boolean dry = s.bio == 4 || s.bio == Gen.BADLANDS || s.bio == 7; int leaf = s.bio == 6 || s.bio == Gen.ELDER ? L_JUNGLE : s.bio == 3 ? L_CHERRY : s.bio == 2 ? L_AUTUMN : L_WILLOW;
            for (int i = (int) (s.R * (dry ? .5 : 1.1)) + 3; i > 0; i--) { // roots
                double a = r.next() * 6.283, q = s.rim[(int) (a / 6.28318 * 48) % 48] - .9, len = 3 + r.next() * (3 + s.R * .16), out = .9 + r.next() * 1.5, th = .75 + r.next() * .35, sw = r.next() * 6, cx = StrictMath.cos(a), cz = StrictMath.sin(a), x = s.x + cx * q, z = s.z + cz * q; if (!close(x, z, X0, Z0, 8)) continue; if (column(s, x, z, false) == 0) continue; double y = surf - 1.3; for (double t = 0; t <= 1; t += .45 / len) { double o = out * StrictMath.sin(Math.min(1, t * 2.4) * 1.57), px = x + cx * o + StrictMath.cos(sw + t * 5) * t * .9, pz = z + cz * o + StrictMath.sin(sw + t * 5) * t * .9, py = y - len * StrictMath.pow(t, 1.3), rr = th * (1 - t * .55); ball(p, px, py, pz, rr, ANCIENTWOOD); }
            }
            if (!dry) for (int i = (int) (s.R * 2.6) + 4; i > 0; i--) { double a = r.next() * 6.283, q = s.rim[(int) (a / 6.28318 * 48) % 48] + .4 + r.next() * .9; int len = 2 + r.next(5 + (int) (s.R * .25)), x = (int) Math.floor(s.x + StrictMath.cos(a) * q), z = (int) Math.floor(s.z + StrictMath.sin(a) * q); if (!close(x, z, X0, Z0, 1) || column(s, x + .5, z + .5, false) == 0) continue; int y = (int) (surf - .4); for (int k = 0; k < len; k++) p.put(x, y - k, z, leaf); }
            for (Lobe l : s.lobes) if (!l.loose && l.pow == 1.05 && close(l.x, l.z, X0, Z0, 8) && N.hash((int) l.x, (int) l.z, 3) < .5) { double y = s.y + l.top - l.deep; int id = N.hash((int) l.x, (int) l.z, 4) < .6 ? CRYSTAL_CYAN : CRYSTAL_PINK; for (double t = 0; t < 1; t += .1) ball(p, l.x, y + 2.6 - t * 4.6, l.z, 1.35 * (1 - t) + .25, id); }
            if (s.kind == RUIN && close(s.x, s.z, X0, Z0, 9)) { int m = 7; for (int i = 0; i < m; i++) { int x = (int) Math.round(s.x + StrictMath.cos(i * 6.283 / m) * 5.4), z = (int) Math.round(s.z + StrictMath.sin(i * 6.283 / m) * 5.4), y = ground(s, x, z), h = 2 + r.next(5); if (y < 0) continue; p.put(x, y + 1, z, BR_MOSSY); for (int k = 2; k <= h; k++) p.put(x, y + k, z, Blueprint.sh(MARBLE, S_PILLAR)); if (h > 4) p.put(x, y + h + 1, z, MARBLE); } int y = ground(s, (int) s.x, (int) s.z); if (y > 0) { p.put((int) s.x, y + 1, (int) s.z, CHEST); p.put((int) s.x + 1, y + 1, (int) s.z, MOONBLOOM); } }
            for (Gen.Tree t : s.trees) if (close(t.x, t.z, X0, Z0, g.S.ecology ? t.reach : 10)) Gen.growTree(t, p);
        }
    }
    private static boolean close(double x, double z, int X0, int Z0, double m) { return x > X0 - m && z > Z0 - m && x < X0 + CS + m && z < Z0 + CS + m; }
    private static void ball(Gen.Put p, double x, double y, double z, double r, int id) { int a = (int) Math.ceil(r + .6), X = (int) Math.floor(x), Y = (int) Math.floor(y), Z = (int) Math.floor(z); for (int i = -a; i <= a; i++) for (int j = -a; j <= a; j++) for (int k = -a; k <= a; k++) { double dx = X + i + .5 - x, dy = Y + j + .5 - y, dz = Z + k + .5 - z, d = r - Math.sqrt(dx * dx + dy * dy + dz * dz); if (d > -.9) p.dens(X + i, Y + j, Z + k, id, d); } }
    /** Adds the brooks that leave their isle near a chunk to its waterfalls. */
    static float[] falls(float[] f, List<Isle> list, int X0, int Z0) { for (Isle s : list) if (s.brook && close(s.lx, s.lz, X0, Z0, 14)) { f = Arrays.copyOf(f, f.length + Chunk.FALL); float[] q = {(float) s.lx, (float) s.lz, (float) s.dx, (float) s.dz, (float) s.w, (float) s.level, (float) s.land, 1}; System.arraycopy(q, 0, f, f.length - Chunk.FALL, Chunk.FALL); } return f; }
    private double puff;
    /** Shows the rising winds near the hero: leaves and pale streaks that circle upward. */
    void gusts(Game g, double dt) {
        puff -= dt; if (puff > 0) return; puff = .05; Actor a = g.player.a; for (Isle s : near(a.m.x(), a.m.z(), 90)) {
            if (s.ug <= 0 || Math.hypot(a.m.x() - s.ux, a.m.z() - s.uz) > 90) continue; double q = Math.random() * Math.PI * 2, r = WIND * (.25 + .6 * Math.sqrt(Math.random())), low = Math.max(s.ug, a.m.y() - 25), y = low + Math.random() * Math.max(2, Math.min(s.y, a.m.y() + 40) - low), x = s.ux + Math.sin(q) * r, z = s.uz + Math.cos(q) * r, tx = Math.cos(q) * 1.6, tz = -Math.sin(q) * 1.6;
            g.fx.add(Fx.PUFF, x, y, z, tx, 7 + Math.random() * 3, tz, .7 + Math.random() * .8, 1.8, 0x58f0faff, .35, 0, 0); if (Math.random() < .5) g.fx.add(Fx.SPARK, x, y, z, tx, 9, tz, .10, 1.4, 0xffe8fbff, .8, 0, 0); if (Math.random() < .6) g.fx.add(Fx.LEAF, x, y, z, tx, 6 + Math.random() * 3, tz, .26, 2.4, Math.random() < .5 ? 0xffa8d060 : 0xffe8c860, 0, 0, 0);
            if (Math.hypot(a.m.x() - s.ux, a.m.z() - s.uz) < 30 && a.m.y() < s.y - 8 && g.done.add("hint:wind")) g.toast("Warm air rises here. Open your glider in it and let it carry you up to the isle");
        }
    }
    /** Pale ribbons that wind upward where the air rises, like the ones a kite would follow. Draw phase. */
    void streaks(Game g) {
        Actor a = g.player.a; for (Isle s : near(a.m.x(), a.m.z(), 120)) {
            double far = Math.hypot(a.m.x() - s.ux, a.m.z() - s.uz); if (s.ug <= 0 || far > 120) continue; double low = Math.max(s.ug, a.m.y() - 30), high = Math.min(s.y + 10, a.m.y() + 60); if (high < low + 8) continue;
            for (int k = 0; k < 7; k++) { double t = g.clock * .16 + k / 7.0, life = t - Math.floor(t), y0 = low + life * (high - low - 7), turn = k * 2.4 + Math.floor(t) * 1.7, r = WIND * (.35 + .5 * ((k * 5 % 7) / 7.0)); int al = (int) (150 * Math.min(1, Math.min(life, 1 - life) * 6) * Math.min(1, (120 - far) / 30)); if (al < 4) continue; List<double[]> pts = new ArrayList<>(); for (int i = 0; i <= 12; i++) { double v = i / 12.0, y = y0 + v * 7, q = turn + y * .32, w = .07 * Math.sin(v * Math.PI) + .005, x = s.ux + Math.sin(q) * r, z = s.uz + Math.cos(q) * r, n = Math.cos(q), m = -Math.sin(q); pts.add(new double[]{x - n * w, y - w, z - m * w, x + n * w, y + w, z + m * w, .5}); } g.fx.ribbon(pts, al << 24 | 0xf0fbff, .9); }
        }
    }
    /** Speed of the rising wind at a place, 0 outside. */
    public double lift(double x, double y, double z) { for (Isle s : near(x, z, 8)) { if (s.ug <= 0 || y < s.ug - 2 || y > s.y + 16) continue; double d = Math.hypot(x - s.ux, z - s.uz); if (d < WIND) return 10.5 * ss(WIND, WIND * .6, d) * ss(s.y + 16, s.y + 9, y); } return 0; }
}
