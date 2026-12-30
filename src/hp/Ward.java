package hp;

import static hp.Blocks.*;
import static hp.Blueprint.sh;

import java.util.*;

/**
 * The defences of a town: a fence, a palisade or a real wall with a walkway, towers and gatehouses. How strong they are
 * depends on what lives nearby. The line runs around every house and street, follows the ground, and opens at the
 * gates, where the roads leave. Fields may lie outside.
 */
final class Ward {
    /** An opening for a road. side is the way out (0 -x, 1 +x, 2 -z, 3 +z); bars are the cells that close it at night. */
    static final class Gate { int x, y, z, side; final ArrayList<int[]> bars = new ArrayList<>(); }
    /** 0 a fence, 1 a palisade or low wall, 2 a wall that can be walked on. */
    final int level; final ArrayList<Gate> gates = new ArrayList<>(); /** Where guards stand: x, y, z, side they look to. */ final ArrayList<int[]> posts = new ArrayList<>(); /** The way of the patrol along the inside. */ final ArrayList<double[]> ring = new ArrayList<>();

    private static final int DIRS = 72; private record P(double x, double z, boolean gate) { }
    private final Town t; private final Gen.Feature f; private final Houses draw; private final Random r; private final Houses.Style s; private final double[] need = new double[DIRS]; private final double cx, cz; private ArrayList<P> line = new ArrayList<>(); private final HashSet<Long> cells = new HashSet<>();

    /** One that build/ward.rs has planned. */
    Ward(Town t, int level, Core.Numbers n) {
        this.t = t; this.level = level; f = null; draw = null; r = null; s = t.site.style; cx = t.site.x + .5; cz = t.site.z + .5;
        for (int k = n.i(); k > 0; k--) { Gate g = new Gate(); g.x = n.i(); g.y = n.i(); g.z = n.i(); g.side = n.i(); for (int i = n.i(); i > 0; i--) g.bars.add(n.i(4)); gates.add(g); } for (int k = n.i(); k > 0; k--) ring.add(n.d(3));
    }
    /** build/ward.rs does the same: change both. */
    Ward(Town t, Gen.Feature f, Houses draw, Random r, int level) { this.t = t; this.f = f; this.draw = draw; this.r = r; this.level = level; s = t.site.style; cx = t.site.x + .5; cz = t.site.z + .5; }

    // ------------------------------------------------------------ the line
    private void include(double x, double z, double margin) { double d = Math.hypot(x - cx, z - cz), a = Math.atan2(z - cz, x - cx), w = Math.atan2(margin * 1.2, Math.max(d, 4)) + .05; for (int i = 0; i < DIRS; i++) if (Math.abs(turn(i * 2 * Math.PI / DIRS - a)) < w) need[i] = Math.max(need[i], d + margin); }
    private void include(int x0, int z0, int x1, int z1, double m) { for (int i = 0; i <= 2; i++) for (int k = 0; k <= 2; k++) include(x0 + (x1 + 1 - x0) * i / 2.0, z0 + (z1 + 1 - z0) * k / 2.0, m); }
    private static double turn(double a) { return a - 2 * Math.PI * Math.round(a / (2 * Math.PI)); }
    private static final int[][] D = {{-1, 0}, {1, 0}, {0, -1}, {0, 1}};
    private int half() { return level == 2 ? 7 : level == 1 ? 5 : 3; }

    /** Finds the line; roads are the main streets, the end of each is a wish for a gate. */
    boolean plan(List<ArrayList<double[]>> roads, List<double[]> ways, List<int[]> fields) {
        double m = level == 2 ? 7.5 : 5; for (Town.Lot l : t.lots) include(l.x0, l.z0, l.x1, l.z1, m); for (double[] p : ways) include(p[0], p[1], 5); ArrayList<int[]> in = new ArrayList<>(); int n = 8 + 2 * t.site.size; double a0 = r.nextDouble() * Math.PI * 2 / n;
        for (int go = 0; go < 9; go++) {
            double[] R = new double[n]; double step = 2 * Math.PI / n; for (int i = 0; i < n; i++) { double a = a0 + i * step; for (int k = 0; k < DIRS; k++) { double w = Math.abs(turn(k * 2 * Math.PI / DIRS - a)); if (w < step * .75) R[i] = Math.max(R[i], need[k] / StrictMath.cos(Math.min(w, step * .5)) * (w > step * .5 ? .96 : 1)); } }
            for (int k = 0; k < 2; k++) for (int i = 0; i < n; i++) R[i] = Math.max(R[i], .80 * Math.max(R[(i + 1) % n], R[(i + n - 1) % n])); double max = t.site.radius + 27; ArrayList<P> v = new ArrayList<>(); for (int i = 0; i < n; i++) { double q = Math.min(R[i], max); v.add(new P(cx + StrictMath.cos(a0 + i * step) * q, cz + StrictMath.sin(a0 + i * step) * q, false)); }
            line = v; gates.clear(); int want = level == 0 && t.site.size == 0 ? 2 : 2 + t.site.size; for (var o : roads) if (gates.size() < want) { double[] e = o.get(o.size() - 1); gate(Math.atan2(e[1] - cz, e[0] - cx)); } for (int k = 0; k < 24 && gates.isEmpty(); k++) gate(k * .2618); if (gates.isEmpty()) return false;
            /* the line must not cut through a house; a field it would cut is taken in */
            boolean again = false; for (Town.Lot l : t.lots) if (hits(l.x0, l.z0, l.x1, l.z1, level == 2 ? 3 : 1.6)) { include(l.x0, l.z0, l.x1, l.z1, m + 3 + go * 2); again = true; } for (int[] q : fields) if (!in.contains(q) && hits(q[0], q[1], q[2], q[3], level == 2 ? 3 : 1.6)) { include(q[0], q[1], q[2], q[3], m); in.add(q); again = true; } else if (in.contains(q) && hits(q[0], q[1], q[2], q[3], 1.2)) { include(q[0], q[1], q[2], q[3], m + 3 + go * 2); again = true; }
            if (!again) return true;
        }
        return true;
    }
    private boolean hits(int x0, int z0, int x1, int z1, double m) { for (int i = 0; i < line.size(); i++) { P a = line.get(i), b = line.get((i + 1) % line.size()); double l = Math.hypot(b.x - a.x, b.z - a.z); for (double d = 0; d < l; d += 1) { double x = a.x + (b.x - a.x) * d / l, z = a.z + (b.z - a.z) * d / l; if (x > x0 - m && x < x1 + 1 + m && z > z0 - m && z < z1 + 1 + m) return true; } } return false; }
    /** Opens the line where a direction crosses it, if the ground there is good enough. */
    private void gate(double want) {
        for (double off : new double[]{0, .09, -.09, .18, -.18, .28, -.28}) {
            double a = want + off, ux = StrictMath.cos(a), uz = StrictMath.sin(a), d = 0; for (int i = 0; i < line.size(); i++) { P p = line.get(i), q = line.get((i + 1) % line.size()); double ex = q.x - p.x, ez = q.z - p.z, det = ux * ez - uz * ex; if (Math.abs(det) < 1e-6) continue; double k = ((p.x - cx) * ez - (p.z - cz) * ex) / det, w = ((p.x - cx) * uz - (p.z - cz) * ux) / det; if (k > 0 && w >= 0 && w <= 1) { if (p.gate) d = -1; else if (d == 0) d = k; } } if (d <= 0) continue;
            boolean near = false; for (Gate g : gates) near |= Math.abs(turn(Math.atan2(g.z + .5 - cz, g.x + .5 - cx) - a)) < .85; if (near) continue;
            int side = Math.abs(ux) > Math.abs(uz) ? ux > 0 ? 1 : 0 : uz > 0 ? 3 : 2, h = half(), x = (int) Math.floor(cx + ux * d), z = (int) Math.floor(cz + uz * d), px = side < 2 ? 0 : 1, pz = side < 2 ? 1 : 0; double lo = 1e9, hi = -1e9; boolean wet = false; for (int i = -1; i <= 1; i++) for (int k = -1; k <= 2; k++) { double[] q = t.at(x + px * i * h + D[side][0] * k * 3, z + pz * i * h + D[side][1] * k * 3); lo = Math.min(lo, q[0]); hi = Math.max(hi, q[0]); wet |= q[0] < SEA + 1.2 || q[1] < 4; } if (wet || hi - lo > (level == 2 ? 3.6 : 2.8)) continue;
            Gate g = new Gate(); g.x = x; g.z = z; g.side = side; g.y = (int) Math.floor((lo + hi) / 2 * .4 + t.h(x, z) * .6 - .5) + 1; gates.add(g);
            /* a straight piece across the road takes the place of the corners around it */
            double R = d, w = StrictMath.asin(Math.min(.95, (h + 5) / R)); ArrayList<P> v = new ArrayList<>(); double ax = x + .5 - px * h, az = z + .5 - pz * h, bx = x + .5 + px * h, bz = z + .5 + pz * h; boolean swap = turn(Math.atan2(az - cz, ax - cx) - Math.atan2(bz - cz, bx - cx)) > 0; if (swap) { double q = ax; ax = bx; bx = q; q = az; az = bz; bz = q; }
            for (P p : line) if (p.gate || isEnd(p) || Math.abs(turn(Math.atan2(p.z - cz, p.x - cx) - a)) > w) v.add(p); v.add(new P(ax, az, true)); v.add(new P(bx, bz, false)); ends.add(new double[]{bx, bz}); v.sort((p, q) -> Double.compare(turn(Math.atan2(p.z - cz, p.x - cx)), turn(Math.atan2(q.z - cz, q.x - cx)))); line = v; return;
        }
    }
    private final ArrayList<double[]> ends = new ArrayList<>(); private boolean isEnd(P p) { for (double[] e : ends) if (e[0] == p.x && e[1] == p.z) return true; return false; }

    // ------------------------------------------------------------ building it
    /** Gatehouses first, so that lamps and trees keep away; returns the way out of each gate. */
    List<double[]> gatehouses() {
        ArrayList<double[]> out = new ArrayList<>(); for (Gate g : gates) {
            int turns = new int[]{1, 3, 2, 0}[g.side]; Houses.Plan p = draw.gate(level).turned(turns); Town.Lot l = new Town.Lot(); l.p = p; l.x = g.x; l.y = g.y; l.z = g.z; l.x0 = g.x + p.x0; l.x1 = g.x + p.x1; l.z0 = g.z + p.z0; l.z1 = g.z + p.z1; t.lots.add(l); for (int[] q : p.bars) g.bars.add(new int[]{g.x + q[0], g.y + q[1], g.z + q[2], q[3]});
            int dx = D[g.side][0], dz = D[g.side][1], off = 3, front = level == 2 ? 4 : 2; for (int k = 0; k < 2; k++) { int o = k == 0 ? off : -off, x = g.x + dx * front + dz * o, z = g.z + dz * front + dx * o; posts.add(k == 0 ? gates.indexOf(g) : posts.size(), new int[]{x, t.floor(x, z), z, g.side}); } out.add(new double[]{g.x + .5 - dx * 4, g.z + .5 - dz * 4, g.x + .5 + dx * 22, g.z + .5 + dz * 22});
        }
        return out;
    }
    boolean on(int x, int z) { return cells.contains(Settle.key(x, z)); }
    private int stone(int a, int b, int x, int y, int z) { double q = t.gen().N.hash(x * 31 + y * 7, z * 17 + y, 811); return q < .80 ? a : b; }

    void build() {
        int n = line.size(); double[] from = new double[n + 1]; for (int i = 0; i < n; i++) { P a = line.get(i), b = line.get((i + 1) % n); from[i + 1] = from[i] + Math.hypot(b.x - a.x, b.z - a.z); } int len = (int) Math.ceil(from[n]) + 1, high = level == 2 ? 5 : level == 1 ? 3 : 1;
        int[] top = new int[len], ground = new int[len]; for (int k = 0, i = 0; k < len; k++) { while (i < n - 1 && from[i + 1] < k) i++; P a = line.get(i), b = line.get((i + 1) % n); double u = Math.min(1, (k - from[i]) / Math.max(1e-6, from[i + 1] - from[i])); ground[k] = t.floor(a.x + (b.x - a.x) * u, a.z + (b.z - a.z) * u); } for (int k = 0; k < len; k++) { int m = 0; for (int j = -2; j <= 2; j++) m = Math.max(m, ground[Math.floorMod(k + j, len)]); top[k] = m + high; }
        if (level > 0) for (int q = 0; q < 2; q++) { for (int k = 0; k < len * 2; k++) top[k % len] = Math.max(top[k % len], top[Math.floorMod(k - 1, len)] - 1); for (int k = len * 2; k > 0; k--) top[k % len] = Math.max(top[k % len], top[(k + 1) % len] - 1); }
        int[] id = switch (s.town()) { case "stone town" -> new int[]{BR_SLATE, BR_STONE}; case "oasis town" -> new int[]{BR_SAND, BR_CLAY}; case "garden town" -> new int[]{PLASTER, PLASTER}; case "reed village", "elder grove" -> new int[]{BR_MOSSY, COBBLE}; case "camp" -> new int[]{BR_CLAY, BR_SAND}; case "timber hold" -> new int[]{COBBLE, BR_SLATE}; default -> new int[]{BR_STONE, COBBLE}; };
        boolean garden = s == Houses.BLOSSOM, masonry = level == 2 || garden || s == Houses.HILL || s == Houses.DESERT, reeds = s == Houses.FEN; int log = s == Houses.PINE ? LOG_PINE : s == Houses.GROVE ? LOG_BIRCH : reeds ? LOG_PALM : LOG_OAK; double wide = level == 2 && !garden ? 1.75 : .72, reach = level == 2 && !garden ? 2.75 : garden ? 1.5 : level == 1 && !masonry && !reeds ? 2.3 : .72; HashSet<Integer> lit = new HashSet<>();
        int x0 = 1 << 30, x1 = -x0, z0 = x0, z1 = -x0; for (P p : line) { x0 = Math.min(x0, (int) p.x); x1 = Math.max(x1, (int) p.x); z0 = Math.min(z0, (int) p.z); z1 = Math.max(z1, (int) p.z); } HashMap<Long, int[]> body = new HashMap<>(); ArrayList<int[]> skin = new ArrayList<>();
        for (int z = z0 - 4; z <= z1 + 4; z++) for (int x = x0 - 4; x <= x1 + 4; x++) {
            double best = 1e9, at = 0; int seg = 0; double X = x + .5, Z = z + .5; for (int i = 0; i < n; i++) { P a = line.get(i), b = line.get((i + 1) % n); double ex = b.x - a.x, ez = b.z - a.z, l = ex * ex + ez * ez, u = l < 1e-6 ? 0 : Math.max(0, Math.min(1, ((X - a.x) * ex + (Z - a.z) * ez) / l)), d = Math.hypot(a.x + ex * u - X, a.z + ez * u - Z); if (d < best) { best = d; at = from[i] + u * Math.sqrt(l); seg = i; } }
            if (best > reach || line.get(seg).gate) continue; P a = line.get(seg), b = line.get((seg + 1) % n); double ex = b.x - a.x, ez = b.z - a.z; boolean out = (ex * (Z - a.z) - ez * (X - a.x)) * (ex * (cz - a.z) - ez * (cx - a.x)) < 0; int k = (int) at % len, T = top[k], gy = t.floor(X, Z); double[] c = t.at(x, z); if (c[0] < SEA + .8 || c[1] < 1) continue; int axis = Math.abs(ez) > Math.abs(ex) ? 0 : 2, side = axis + ((axis == 0 ? (cx - X) : (cz - Z)) > 0 == out ? 0 : 1); /* side the outer or inner face looks to */
            if (best > wide && !masonry) { /* sharp things before the palisade, so that whoever comes at night has to come to the gate */ if (out && best > 1.5 && k % 13 > 7 && k > 4 && k < len - 5) f.add(x, gy, z, Props.at(Props.SPIKES, side), 0); continue; }
            if (best > wide) { if (garden) { f.add(x, T, z, sh(ROOF_TEAL, S_SLAB), 0); continue; } if (out && k % 11 < 2 && k > 2 && k < len - 3) { for (int y = gy - 2; y < T - 2; y++) f.add(x, y, z, stone(id[0], id[1], x, y, z), 0); f.add(x, T - 2, z, sh(id[0], S_SLOPE + (side ^ 1)), 0); body.put(Settle.key(x, z), new int[]{gy, T - 2}); cells.add(Settle.key(x, z)); } else skin.add(new int[]{x, z, gy, T, k, out ? 1 : 0}); continue; }
            cells.add(Settle.key(x, z)); body.put(Settle.key(x, z), new int[]{gy, T});
            if (masonry) {
                for (int y = gy - 2; y < T; y++) f.add(x, y, z, garden ? y < gy + 1 ? BR_STONE : PLASTER : y < gy + 1 ? stone(id[1], id[0], x, y, z) : stone(id[0], id[1], x, y, z), 0);
                if (garden) { f.add(x, T, z, ROOF_TEAL, 0); f.add(x, T + 1, z, sh(ROOF_TEAL, S_SLAB), 0); }
                else if (level == 2) { if (out && best > .75) { f.add(x, T, z, id[0], 0); if (k / 2 % 2 == 0) f.add(x, T + 1, z, id[0], 0); } else { f.add(x, T, z, AIR, 0); f.add(x, T + 1, z, AIR, 0); } }
                else if (s == Houses.DESERT && level == 1) { if (k / 2 % 2 == 0) f.add(x, T, z, id[0], 0); else f.add(x, T, z, sh(id[1], S_SLAB), 0); } else f.add(x, T, z, sh(id[1], S_SLAB), 0);
            } else {
                boolean post = k % 7 == 0; for (int y = gy - 2; y < gy; y++) f.add(x, y, z, COBBLE, 0); if (level == 0 && !reeds) { f.add(x, gy, z, sh(log, S_FENCE), 0); if (k % 14 == 7 && lit.add(k / 14)) f.add(x, gy + 1, z, LANTERN, 0); continue; }
                int h = T + (level > 0 && t.gen().N.hash(x, z, 812) < .3 ? 1 : 0); for (int y = gy; y < h; y++) f.add(x, y, z, post && reeds ? sh(log, S_PILLAR) : reeds ? Props.at(Props.REEDWALL, 3) : Props.at(Props.PALISADE, 3), 0); if (!reeds) f.add(x, h, z, Props.at(Props.PALISADE_TOP, 3), 0);
            }
        }
        // lamps on the inside, ivy on the old stones
        for (int[] q : skin) for (int d = 0; d < 4; d++) { int[] w = body.get(Settle.key(q[0] - D[d][0], q[1] - D[d][1])); if (w == null || body.containsKey(Settle.key(q[0], q[1]))) continue; int k = q[4]; if (q[5] == 0 && k % 13 == 6 && lit.add(k / 13)) f.add(q[0], q[2] + 2, q[1], Props.at(Props.WALL_LAMP, d), 0); else if (s != Houses.DESERT && s != Houses.STEPPE) { double v = t.gen().N.n2(q[0] * .11 + 40, q[1] * .11), h = (v - (s == Houses.GROVE || s == Houses.FEN ? -.05 : .22)) * 9; for (int y = q[2]; y < Math.min(q[2] + h, w[1]); y++) f.add(q[0], y, q[1], Props.at(Props.IVY, d), 0); } break; }
        // towers and the patrol's way
        for (int i = 0; i < n; i++) {
            P p = line.get(i); double l = from[i + 1] - from[i]; if (!p.gate) for (double d = 0; d < l; d += 13) { P b = line.get((i + 1) % n); double x = p.x + (b.x - p.x) * d / l, z = p.z + (b.z - p.z) * d / l, q = Math.hypot(x - cx, z - cz), in = level == 2 ? 6 : 4; x += (cx - x) / q * in; z += (cz - z) / q * in; if (!t.overlaps((int) Math.floor(x), (int) Math.floor(z), (int) Math.floor(x), (int) Math.floor(z), 0) && t.at((int) Math.floor(x), (int) Math.floor(z))[0] > SEA + 1) ring.add(new double[]{x, t.h(x, z), z}); }
            boolean near = p.gate || isEnd(p); for (Gate g : gates) near |= Math.hypot(g.x - p.x, g.z - p.z) < 14; if (near || level == 0 || level == 1 && i % 2 == 1) continue; int x = (int) Math.floor(p.x), z = (int) Math.floor(p.z), gy = t.floor(x, z); if (t.at(x, z)[0] < SEA + 1.5 || t.at(x, z)[1] < 4 || t.overlaps(x - 3, z - 3, x + 3, z + 3, 0)) continue;
            Houses.Plan o = draw.turret(level, Math.max(4, top[(int) from[i] % len] - gy)); int in = Math.abs(cx - x) > Math.abs(cz - z) ? cx > x ? 3 : 1 : cz > z ? 0 : 2; o = o.turned(in); Town.Lot q = new Town.Lot(); q.p = o; q.x = x; q.y = gy; q.z = z; q.x0 = x - 3; q.x1 = x + 3; q.z0 = z - 3; q.z1 = z + 3; t.lots.add(q); late.add(q);
        }
        for (long k : cells) f.busy((int) (k >> 32) - 3, (int) k - 3, (int) (k >> 32) + 3, (int) k + 3);
    }
    /** Towers, which are stamped over the wall. */ final ArrayList<Town.Lot> late = new ArrayList<>();
}
