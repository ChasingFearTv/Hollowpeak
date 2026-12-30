package hp;

import static hp.Blocks.*;
import static hp.Noise.*;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Drainage of the land. Springs rise in the hills, and from there water always takes the lowest way down over a coarse grid of
 * land heights. Where a hollow has no way out it fills to a lake; steep stretches break into waterfalls. Because the way
 * onwards depends only on the place itself, rivers that meet flow on together, and the water level never rises downstream.
 * rivers.rs does the same and is what the game uses when it is there: change both.
 */
public final class Rivers {
    /** Distance between points of the height grid. */ static final double STEP = 24;
    /** One possible spring per square of this size. */ static final int SPRINGS = 440;
    /** A river ends at the latest this far from its spring. */ static final int REACH = 3400;
    /** Land is looked up in squares of this size; each lists the water near it. */ static final int TILE = 128;
    private static final int MARGIN = 56, BLOCK = 64;
    /** Surface of the sea, a little below the top of its uppermost voxel. */ public static final double SEALEVEL = SEA - .12;

    /** A straight piece of river (or a round lake when lake is set). */
    static final class Seg {
        float x0, z0, x1, z1, l0, l1, w, slope; /** Water level above the fall this piece starts with, or 0. */ float up; float depth; long edge; float size; boolean lake; int river; /** Direction of the current. */ float dx, dz; /** Set below a tall fall: the cliff it drops from. */ Seg cliff; /** Steepness of the valley sides. */ float side = .52f;
    }
    /** The way from one resting point of the water to the next lower one. */
    private static final class Edge { long to; int[] cells; int flooded; boolean end; }

    private final Gen gen; private final Noise N; private final Data D;
    /** Shared by all generator threads. */
    static final class Data {
        final ConcurrentHashMap<Long, float[]> heights = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, Edge> edges = new ConcurrentHashMap<>();
        final ConcurrentHashMap<Long, List<Seg>> rivers = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, Seg[]> tiles = new ConcurrentHashMap<>();
    }
    Rivers(Gen gen, Data d) { this.gen = gen; N = gen.N; D = d; }

    // ------------------------------------------------------------ height grid
    private final Gen.Col hc = new Gen.Col();
    private double px(int i, int j) { return (i + (N.hash(i, j, 801) - .5) * .7) * STEP; }
    private double pz(int i, int j) { return (j + (N.hash(i, j, 802) - .5) * .7) * STEP; }
    private float[] lastBlock; private long lastKey = Long.MIN_VALUE;
    private double height(int i, int j) {
        int bi = Math.floorDiv(i, BLOCK), bj = Math.floorDiv(j, BLOCK); long k = Chunk.key(bi, bj); float[] b = lastBlock;
        if (k != lastKey || b == null) {
            b = D.heights.get(k);
            if (b == null) { b = new float[BLOCK * BLOCK]; for (int q = 0; q < b.length; q++) { int x = bi * BLOCK + q % BLOCK, z = bj * BLOCK + q / BLOCK; gen.landInJava(px(x, z), pz(x, z), hc); b[q] = (float) hc.h; } D.heights.put(k, b); }
            lastBlock = b; lastKey = k;
        }
        return b[i - bi * BLOCK + (j - bj * BLOCK) * BLOCK];
    }

    // ------------------------------------------------------------ the way down
    /** Floods outwards from a grid point, lowest ground first, until lower ground is found. */
    private Edge next(int i, int j) {
        long from = Chunk.key(i, j); Edge known = D.edges.get(from); if (known != null) return known;
        double h0 = height(i, j); HashMap<Long, Long> parent = new HashMap<>(); PriorityQueue<double[]> open = new PriorityQueue<>((a, b) -> a[0] != b[0] ? Double.compare(a[0], b[0]) : a[1] != b[1] ? Double.compare(a[1], b[1]) : Double.compare(a[2], b[2]));
        open.add(new double[]{h0, i, j}); parent.put(from, from); Edge e = new Edge(); long goal = from; int popped = 0;
        while (!open.isEmpty() && popped < 420) {
            double[] c = open.poll(); int x = (int) c[1], z = (int) c[2]; if (c[0] < h0 - .04) { goal = Chunk.key(x, z); break; } if (c[0] > h0 + 11) break; popped++;
            for (int dz = -1; dz <= 1; dz++) for (int dx = -1; dx <= 1; dx++) { if (dx == 0 && dz == 0) continue; long k = Chunk.key(x + dx, z + dz); if (parent.containsKey(k)) continue; parent.put(k, Chunk.key(x, z)); open.add(new double[]{height(x + dx, z + dz), x + dx, z + dz}); }
        }
        e.flooded = popped - 1; e.to = goal; e.end = goal == from;
        if (!e.end) { ArrayList<Long> way = new ArrayList<>(); for (long k = goal; k != from; k = parent.get(k)) way.add(k); e.cells = new int[way.size() * 2]; for (int q = 0; q < way.size(); q++) { long k = way.get(way.size() - 1 - q); e.cells[q * 2] = (int) (k >> 32); e.cells[q * 2 + 1] = (int) k; } }
        D.edges.put(from, e); return e;
    }

    // ------------------------------------------------------------ one river from spring to mouth
    /** The river that rises in a spring square; empty when that square has no spring. */
    private List<Seg> river(int gx, int gz) {
        long key = Chunk.key(gx, gz); List<Seg> known = D.rivers.get(key); return known != null ? known : D.rivers.computeIfAbsent(key, k -> trace(gx, gz)); }
    private List<Seg> trace(int gx, int gz) {
        ArrayList<Seg> out = new ArrayList<>(); int id = gx * 7919 ^ gz * 104729;
        double tx = 0, tz = 0, th = 0; for (int q = 0; q < 14; q++) { double x = (gx + N.hash(gx * 16 + q, gz, 815)) * SPRINGS, z = (gz + N.hash(gx, gz * 16 + q, 816)) * SPRINGS; gen.landInJava(x, z, hc); if (hc.mm > .3 && hc.h > SEA + 60 && hc.h < SEA + 260 && hc.h > th) { th = hc.h; tx = x; tz = z; } } // melt water high in the mountains
        spring: for (int t = th > 0 ? -1 : 0; t < 3; t++) {
            double x = t < 0 ? tx : (gx + N.hash(gx, gz, 810 + t)) * SPRINGS, z = t < 0 ? tz : (gz + N.hash(gx, gz, 820 + t)) * SPRINGS; int i = (int) Math.round(x / STEP), j = (int) Math.round(z / STEP); gen.landInJava(px(i, j), pz(i, j), hc);
            if (hc.h < SEA + 9 || hc.land < .98 || hc.h > SEA + 280) continue; double wet = gen.S.style.wet * (hc.wd > .4 ? .10 : hc.bio == 7 ? .30 : hc.bio == 5 ? .34 : .74); if (t >= 0 && N.hash(gx, gz, 830 + t) > wet) break;
            // resting points and the ways between them
            ArrayList<double[]> pts = new ArrayList<>(), lakes = new ArrayList<>(); ArrayList<Long> ids = new ArrayList<>(); ArrayList<Double> level = new ArrayList<>(); int ci = i, cj = j; double sx = px(i, j), sz = pz(i, j), run = 0; pts.add(new double[]{sx, sz, 0}); boolean done = false;
            while (!done) {
                double h = height(ci, cj), lv = h - 1.15; int n = ids.size(); ids.add(Chunk.key(ci, cj)); if (h < SEA + 1.3) { level.add(SEALEVEL); break; } level.add(Math.max(SEALEVEL, lv)); Edge e = next(ci, cj);
                if (e.flooded > 14 || e.end) lakes.add(new double[]{px(ci, cj), pz(ci, cj), Math.min(68, 9 + Math.sqrt(e.flooded + 1) * STEP * .36), Math.max(SEALEVEL, lv), n});
                if (e.end) break; double[] p = pts.get(pts.size() - 1); double len = 0, x0 = p[0], z0 = p[1]; int m = e.cells.length / 2; for (int q = 0; q < m; q++) { double a = px(e.cells[q * 2], e.cells[q * 2 + 1]), b = pz(e.cells[q * 2], e.cells[q * 2 + 1]); len += Math.hypot(a - x0, b - z0); x0 = a; z0 = b; }
                double s = 0; x0 = p[0]; z0 = p[1]; for (int q = 0; q < m; q++) {
                    int a = e.cells[q * 2], b = e.cells[q * 2 + 1]; double x1 = px(a, b), z1 = pz(a, b), l = Math.hypot(x1 - x0, z1 - z0), bend = (N.hash(a, b, 805) - .5) * .42; pts.add(new double[]{(x0 + x1) / 2 - (z1 - z0) * bend, (z0 + z1) / 2 + (x1 - x0) * bend, n + (s + l * .5) / len}); s += l; pts.add(new double[]{x1, z1, n + s / len}); x0 = x1; z0 = z1;
                }
                run += len; ci = (int) (e.to >> 32); cj = (int) e.to; if (Math.hypot(px(ci, cj) - sx, pz(ci, cj) - sz) > REACH - 200) { double l2 = Math.max(SEALEVEL, height(ci, cj) - 1.15); lakes.add(new double[]{px(ci, cj), pz(ci, cj), 34, l2, n + 1}); ids.add(e.to); level.add(l2); done = true; }
            }
            if (pts.size() < 5 || run < 110) continue spring;
            for (int q = 0; q < 2; q++) { ArrayList<double[]> f = new ArrayList<>(); f.add(pts.get(0)); for (int k = 0; k + 1 < pts.size(); k++) { double[] a = pts.get(k), b = pts.get(k + 1); f.add(new double[]{a[0] * .75 + b[0] * .25, a[1] * .75 + b[1] * .25, a[2] * .75 + b[2] * .25}); f.add(new double[]{a[0] * .25 + b[0] * .75, a[1] * .25 + b[1] * .75, a[2] * .25 + b[2] * .75}); } f.add(pts.get(pts.size() - 1)); pts = f; }
            // lengths of the stretches decide where the water glides and where it falls
            double[] len = new double[level.size()]; for (int k = 0; k + 1 < pts.size(); k++) { double[] a = pts.get(k), b = pts.get(k + 1); len[Math.min(len.length - 1, (int) ((a[2] + b[2]) / 2))] += Math.hypot(b[0] - a[0], b[1] - a[1]); }
            // where the land drops a lot over a short way, the river has cut back into the slope: one tall fall into a gorge
            int nodes = level.size(); double[] great = new double[nodes], wide = new double[nodes], along = new double[nodes]; for (int k = 1; k < nodes; k++) along[k] = along[k - 1] + len[k - 1];
            for (int k = 1; k + 1 < nodes; k++) { long c = ids.get(k); int ch = (int) (c ^ c >>> 32) * 17 + (int) c; if (N.hash(ch, 3, 814) > .8) continue; double reachOut = 90 + 150 * N.hash(ch, 4, 814) + (level.get(k) > SEA + 55 ? 110 : 0); int e = k; while (e + 1 < nodes && along[e + 1] - along[k] <= reachOut) e++; if (e == k) continue; double D = level.get(k) - level.get(e); if (D > 118) { while (e > k + 1 && level.get(k) - level.get(e) > 118) e--; D = level.get(k) - level.get(e); } if (D < 16 || (level.get(k) - level.get(k + 1)) / Math.max(1, len[k]) < .10) continue;
                double lo = level.get(e); great[k] = D; double w = Math.min(clamp(D * .15 * (.55 + .8 * N.hash(ch, 5, 814)), 1.6, 8.5), 345 / D); for (int q = k + 1; q < e; q++) level.set(q, lo); for (int q = 0; q < nodes; q++) wide[q] = Math.max(wide[q], q <= k ? w * ss(-170, -25, along[q] - along[k]) : w * .92); k = e - 1; }
            double gone = 0; Seg cliff = null; double cliffAt = 0; for (int k = 0; k + 1 < pts.size(); k++) {
                double[] a = pts.get(k), b = pts.get(k + 1); int st = Math.min(ids.size() - 1, (int) ((a[2] + b[2]) / 2)); double la = level.get(st), lb = level.get(Math.min(level.size() - 1, st + 1)), drop = la - lb, L = Math.max(1, len[st]); long ek = ids.get(st); int eh = (int) (ek ^ ek >>> 32) * 31 + (int) ek; double most = 4.5 + 13 * StrictMath.pow(N.hash(eh, 0, 811), 1.6); int falls = great[st] > 0 ? 1 : drop > 2 && drop / L > .16 ? (int) Math.ceil(drop / most) : 0; double u0 = a[2] - st, u1 = b[2] - st, l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l < 1e-6) continue;
                double w = Math.max(wide[st] + (wide[Math.min(nodes - 1, st + 1)] - wide[st]) * clamp((u0 + u1) / 2, 0, 1), 1.0 + 6.8 * ss(0, 1700, gone) + .5 * (N.hash(eh, 1, 812) - .5)) * (falls > 0 ? .82 : 1); ArrayList<Double> cuts = new ArrayList<>(); cuts.add(u0); for (int q = 0; q < falls; q++) { double c = great[st] > 0 ? clamp(5 / L, .12, .5) : (q + .10) / falls; if (c > u0 && c <= u1) cuts.add(c); } cuts.add(u1);
                for (int q = 0; q + 1 < cuts.size(); q++) {
                    double c0 = cuts.get(q), c1 = cuts.get(q + 1), f0 = (c0 - u0) / (u1 - u0), f1 = (c1 - u0) / (u1 - u0); Seg g = new Seg(); g.x0 = (float) (a[0] + (b[0] - a[0]) * f0); g.z0 = (float) (a[1] + (b[1] - a[1]) * f0); g.x1 = (float) (a[0] + (b[0] - a[0]) * f1); g.z1 = (float) (a[1] + (b[1] - a[1]) * f1); g.w = (float) w; g.dx = (float) ((b[0] - a[0]) / l); g.dz = (float) ((b[1] - a[1]) / l); g.edge = ek; g.size = (float) gone; g.river = id;
                    if (falls > 0) { double mid = (c0 + c1) / 2; int step = great[st] > 0 ? mid > clamp(5 / L, .12, .5) ? 1 : 0 : (int) Math.floor(mid * falls + .90); g.l0 = g.l1 = (float) (la - drop * step / falls); if (q > 0) g.up = (float) (la - drop * (step - 1) / falls); g.slope = .02f; } else { g.l0 = (float) (la - drop * clamp(c0, 0, 1)); g.l1 = (float) (la - drop * clamp(c1, 0, 1)); g.slope = (float) (drop / L); }
                    g.depth = (float) (.55 + .36 * w); if (g.up > 0 && g.up - g.l0 > 13) { cliff = g; cliffAt = gone; } if (cliff != null) { if (gone - cliffAt < 260 && cliff.up - g.l0 > 2) { g.cliff = cliff; g.side = (float) (.52 + .75 * ss(12, 45, cliff.up - g.l0) * (1 - ss(120, 260, gone - cliffAt))); g.depth += g == cliff ? 1.5f : 0; } else cliff = null; } out.add(g);
                }
                gone += l;
            }
            for (double[] k : lakes) { for (Seg g : out) { double d = Math.min(Math.hypot(g.x0 - k[0], g.z0 - k[1]), Math.hypot(g.x1 - k[0], g.z1 - k[1])); if (d < k[2] * .96 && g.l1 > k[3] && g.l1 < k[3] + 4) { g.l0 = Math.min(g.l0, (float) k[3]); g.l1 = (float) k[3]; g.up = 0; g.slope = .004f; } } Seg g = new Seg(); g.lake = true; g.x0 = g.x1 = (float) k[0]; g.z0 = g.z1 = (float) k[1]; g.w = (float) k[2]; g.l0 = g.l1 = (float) k[3]; g.depth = (float) (2.2 + k[2] * .07); g.edge = ids.get((int) k[4]) ^ 0x5555555555L; g.size = 1e6f; g.river = id; out.add(g); }
            float now = 1e9f; for (Seg g : out) { if (g.lake) continue; float t0 = Math.min(now, g.up > 0 ? g.up : g.l0); if (g.up > 0) { g.up = t0; g.l0 = Math.min(g.l0, t0); if (g.up - g.l0 < .9f) { g.up = 0; } } else g.l0 = t0; g.l1 = Math.min(g.l1, g.l0); now = g.l1; } // the level only ever goes down
            for (Seg k : out) if (k.lake) { float lo = k.l0, d0 = 1e9f; for (Seg g : out) if (!g.lake) { float d = (float) Math.hypot(g.x1 - k.x0, g.z1 - k.z0); if (d < d0) { d0 = d; lo = g.l1; } } if (d0 < k.w) k.l0 = k.l1 = Math.min(k.l0, lo); }
            Seg s = new Seg(); s.lake = true; s.x0 = s.x1 = pts.isEmpty() ? 0 : (float) pts.get(0)[0]; s.z0 = s.z1 = (float) pts.get(0)[1]; s.w = 2.6f; s.l0 = s.l1 = level.get(0).floatValue(); s.depth = 1.1f; s.edge = ids.get(0) ^ 0x3333333333L; s.size = 1e5f; s.river = id; out.add(s); break;
        }
        return out;
    }
    /** All rivers that rise near a place. For tests and the map. */
    List<List<Seg>> riversNear(double x, double z, double r) { ArrayList<List<Seg>> o = new ArrayList<>(); for (int j = (int) Math.floor((z - r) / SPRINGS); j <= Math.floor((z + r) / SPRINGS); j++) for (int i = (int) Math.floor((x - r) / SPRINGS); i <= Math.floor((x + r) / SPRINGS); i++) { List<Seg> s = river(i, j); if (!s.isEmpty()) o.add(s); } return o; }

    // ------------------------------------------------------------ water near a place
    private long tileKey = Long.MIN_VALUE; private Seg[] tile;
    Seg[] near(double x, double z) {
        int tx = (int) Math.floor(x / TILE), tz = (int) Math.floor(z / TILE); long k = Chunk.key(tx, tz); if (k == tileKey) return tile; Seg[] t = D.tiles.get(k);
        if (t == null) {
            double x0 = tx * TILE - MARGIN, z0 = tz * TILE - MARGIN, x1 = x0 + TILE + 2 * MARGIN, z1 = z0 + TILE + 2 * MARGIN, mx = (x0 + x1) / 2, mz = (z0 + z1) / 2; ArrayList<Seg> all = new ArrayList<>(); HashMap<Long, Seg> best = new HashMap<>();
            for (int j = (int) Math.floor((z0 - REACH) / SPRINGS); j <= Math.floor((z1 + REACH) / SPRINGS); j++) for (int i = (int) Math.floor((x0 - REACH) / SPRINGS); i <= Math.floor((x1 + REACH) / SPRINGS); i++) for (Seg s : river(i, j)) { double r = s.w; if (Math.max(s.x0, s.x1) + r < x0 || Math.min(s.x0, s.x1) - r > x1 || Math.max(s.z0, s.z1) + r < z0 || Math.min(s.z0, s.z1) - r > z1) continue; all.add(s); }
            for (Seg s : all) { Seg b = best.get(s.edge); if (b == null || s.size > b.size || s.size == b.size && s.river > b.river) best.put(s.edge, s); } // where rivers share a bed, the biggest one shapes it
            HashMap<Long, Integer> owner = new HashMap<>(); for (var e : best.entrySet()) owner.put(e.getKey(), e.getValue().river); all.removeIf(s -> owner.get(s.edge) != s.river); all.sort((a, b) -> a.edge != b.edge ? Long.compare(a.edge, b.edge) : a.size != b.size ? Float.compare(a.size, b.size) : Float.compare(a.x0, b.x0)); joins(all); t = all.toArray(new Seg[0]);
            if (D.tiles.size() > 40000) D.tiles.clear(); D.tiles.put(k, t);
        }
        tileKey = k; tile = t; return t;
    }

    /** A side stream that arrives high above the river it joins gets a fall of its own. */
    private static void joins(ArrayList<Seg> all) {
        ArrayList<Seg> more = new ArrayList<>(); HashMap<Integer, Seg> end = new HashMap<>(); for (Seg s : all) { if (s.lake) continue; Seg e = end.get(s.river); if (e == null || s.size > e.size) end.put(s.river, s); }
        for (Seg s : end.values()) { Seg to = null; double best = 12; for (Seg o : all) { if (o.lake || o.river == s.river) continue; double d = Math.hypot(o.x0 - s.x1, o.z0 - s.z1); if (d < best) { best = d; to = o; } } if (to == null || s.l1 - to.l0 < .85 || s.l1 - to.l0 > 90) continue; Seg g = new Seg(); g.x0 = s.x1; g.z0 = s.z1; g.dx = s.dx; g.dz = s.dz; double l = Math.max(3, best); g.x1 = (float) (g.x0 + s.dx * l); g.z1 = (float) (g.z0 + s.dz * l); g.w = s.w; g.up = s.l1; g.l0 = g.l1 = to.l0; g.depth = s.depth + 1; g.edge = s.edge ^ 0x77; g.size = s.size + 1; g.river = s.river; g.slope = .02f; g.side = to.side; if (g.up - g.l0 > 13) g.cliff = g; more.add(g); }
        all.addAll(more);
    }
    float[] fallsNear(int X0, int Z0) {
        if (Core.on) { float[] f = Gen.ROOM.get().falls(gen.S, X0, Z0); if (f != null) return f; }
        ArrayList<Seg> o = new ArrayList<>(); for (Seg s : near(X0 + CS / 2.0, Z0 + CS / 2.0)) if (s.up > 0 && s.x0 > X0 - 14 && s.z0 > Z0 - 14 && s.x0 < X0 + CS + 14 && s.z0 < Z0 + CS + 14) o.add(s);
        float[] f = new float[o.size() * Chunk.FALL]; int k = 0; for (Seg s : o) { f[k++] = s.x0; f[k++] = s.z0; f[k++] = s.dx; f[k++] = s.dz; f[k++] = s.w; f[k++] = s.up; f[k++] = s.l0; k++; } return f;
    }

    /** Shapes a column of land around nearby water: bed, banks and valley sides, and fills in the water level and current. */
    void shape(double x, double z, Gen.Col o) {
        Gen.dry(o); Seg[] t = near(x, z); if (t.length == 0) return;
        double h = o.h, e0 = 99, le = 0, inside = 1e9, bed = 0, roof = 1e9, out = 99, lout = 0; Seg in = null; double inAlong = 0, inD = 0;
        double gorge = ss(.08, .45, o.mm);
        for (Seg s : t) {
            double dx = s.x1 - s.x0, dz = s.z1 - s.z0, L2 = dx * dx + dz * dz, u = L2 < 1e-9 ? 0 : clamp(((x - s.x0) * dx + (z - s.z0) * dz) / L2, 0, 1), qx = x - s.x0 - dx * u, qz = z - s.z0 - dz * u, d = Math.sqrt(qx * qx + qz * qz), w = s.w; if (d > w + MARGIN) continue;
            if (s.lake) { double a = Math.atan2(qz, qx); w *= 1 + .20 * StrictMath.sin(a * 2 + s.x0) + .12 * StrictMath.sin(a * 3 + s.z0 * .7) + .10 * N.n2(x * .05, z * .05); } else w *= 1 + .22 * N.n2(x * .06 + 31, z * .06);
            double e = d - w, lv = s.l0 + (s.l1 - s.l0) * u;
            if (e < 0) { double q = d / w, b = lv - s.depth * Math.sqrt(Math.max(0, 1 - q * q)) - .22; if (lv < inside - .01 || lv < inside + .01 && b < bed) { if (lv < inside - .01) bed = b; else bed = Math.min(bed, b); inside = lv; in = s; inAlong = u * Math.sqrt(L2); inD = q; } }
            else { double slope = s.lake ? .30 : s.side, r = lv + .45 + e * slope + e * e * .022; if (e > 9) r += (e - 9) * (e - 9) * .085 * gorge; /* mountain valleys close towards their rim instead of ending in a sheer wall */ if (s.cliff != null) { double back = (s.cliff.x0 - x) * s.cliff.dx + (s.cliff.z0 - z) * s.cliff.dz; if (back > -.6) r += (back + .6) * 7; } if (r < roof) roof = r; if (e < out) { out = e; lout = lv; } }
            if (e < e0) { e0 = e; le = lv; o.near = lv; o.ww = s.lake ? 99 : s.w; }
        }
        o.edge = Math.max(0, e0);
        if (in != null) {
            double sp = in.lake ? 0 : Math.min(3.4, .45 + in.slope * 16 + in.w * .05); o.h = Math.max(4, bed); o.wl = inside; o.fx = in.dx * sp; o.fz = in.dz * sp; o.foam = in.lake ? 0 : ss(.035, .15, in.slope) * .75; o.river = 1;
            for (Seg s : t) if (s.up > 0) { double d = Math.hypot(x - s.x0, z - s.z0); if (d < s.w + 5.5 && Math.abs(s.l0 - inside) < 1.2) { o.foam = Math.max(o.foam, 1 - d / (s.w + 5.5)); o.h = Math.min(o.h, inside - s.depth * .5 - 1.3 * (1 - d / (s.w + 5.5))); } }
            for (Seg s : t) if (s.up > 0 && Math.abs(s.l0 - inside) < .7) { double qx = x - s.x0, qz = z - s.z0, along = qx * s.dx + qz * s.dz, across = qz * s.dx - qx * s.dz; if (along < 0 || along > 1.5 || Math.abs(across) > s.w * .97) continue; o.fall = s.up; o.foam = 1; o.fx = s.dx * 2.6; o.fz = s.dz * 2.6; }
        } else if (e0 < 50) {
            double k = 2.2, a = Math.max(0, k - Math.abs(h - roof)) / k; h = Math.min(h, roof) - a * a * k * .25; double rim = out < 3 ? lout + .30 + Math.min(out, 1) * .3 : lout + .6 - (out - 3) * .55; o.h = Math.max(h, rim); if (e0 < 1.2) o.river = Math.max(o.river, .5);
        }
    }
}
