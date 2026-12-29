package engine.anim;

import java.util.*;

/**
 * Grows hair the way it grows: every ribbon (a tuft of a few hairs, see Sculpt.ribbon) has its root on the scalp behind a hairline, leaves the skin in the direction it is
 * combed, bends under its own weight, slides over the head and the shoulders and lies on the hair that is rooted below it. Ribbons gather in locks around guide hairs.
 * On top of that come fine, short hairs along the hairline, so it fades out, and ropes: tails, braids, buns and loops of tied hair.
 * All places are in the space of the head as it is sculpted; Sculpt.about moves them with everything else.
 */
public final class Hair {
    /** A place on the scalp: where, its normal, metres behind the hairline, angle around the head (0 front, PI back, always positive), and numbers of its own from 0 to 1. */
    public static final class Root { public double x, y, z, nx, ny, nz, in, angle, side, a, b, c; }
    /** Which way the hair of this root wants to go at p, where the head has the normal n, after so many metres. Writes a direction of any length to out; a direction of zero ends the hair. */
    public interface Comb { void at(double[] p, double[] n, Root r, double gone, double[] out); }
    /** Any number that depends on the root. */ public interface Of { double at(Root r); }

    /** Ribbons and guide hairs on the whole scalp. */ public int count = 1500, locks = 90;
    /** Width of a ribbon, how deep the hair lies on the head, how much deeper where hair from above lies on it, metres it takes to turn into the combed direction, how steeply it leaves the skin. */
    public double width = .0062, base = .0035, depth = .011, bend = .016, lift = .35;
    /** Lowest height above the skin, so that hair stays above the dark ground below it. */ public double low = .0030;
    /** How strongly locks draw together towards their tips (0 to 1), size and length of waves, how round they are (0 flat waves, 1 curls), stray hairs. */
    public double clump = .55, wave = 0, waves = .07, curl = 0, stray = .06;
    public Of length = r -> .12; public Comb comb; /** Only roots with a value above 0 grow hair of this kind. */ public Of where = r -> 1; /** Zone of the ribbons, for hats. */ public Of zone = r -> 9;
    /** Bone weights of a place: pairs of bone and weight. */ public interface Weigh { void at(double x, double y, double z, double[] w); }

    private final Sculpt s; private final Sculpt.Group head; private final double[] line; private final Weigh weigh; private final String[] bones; private final Random r;
    /** head: the bare head the hair grows on. line: pairs of angle in degrees and height of the hairline from front to back. weigh fills one weight per name in bones. */
    public Hair(Sculpt s, Sculpt.Group head, double[] line, String[] bones, Weigh weigh, int seed) { this.s = s; this.head = head; this.line = line; this.bones = bones; this.weigh = weigh; r = new Random(seed); }

    /** Another area for hair than the scalp, for example a beard: metres from its edge, above 0 inside. */ public Sculpt.Limit region;
    /** Metres above (behind) the hairline, negative in the face and on the neck. */
    public double in(double x, double y, double z) {
        if (region != null) return region.at(x, y, z);
        double a = Math.toDegrees(Math.atan2(Math.abs(x), z + .005)); int i = 0; while (i + 4 < line.length && a > line[i + 2]) i += 2; double t = Math.max(0, Math.min(1, (a - line[i]) / (line[i + 2] - line[i]))); t = t * t * (3 - 2 * t);
        double ear = Math.abs(x) < .066 ? 9 : Math.sqrt(sq(y - 1.592) + sq(z + .004)) - .031; return Math.min(ear, y - line[i + 1] - (line[i + 3] - line[i + 1]) * t - .0022 * Math.sin(a * .55 + (x > 0 ? 1 : 2.6)) - .0012 * Math.sin(a * 1.7 + (x > 0 ? 0 : 4)));
    }
    private static final double CX = 0, CY = 1.618, CZ = -.004;
    /** A place on the skin in this direction from the middle of the head. */
    private double[] skin(double dx, double dy, double dz) { double a = .05, b = .16; for (int i = 0; i < 22; i++) { double m = (a + b) / 2; if (Sculpt.field(head, CX + dx * m, CY + dy * m, CZ + dz * m) < 0) a = m; else b = m; } return new double[]{CX + dx * a, CY + dy * a, CZ + dz * a}; }
    private Root root(double near) {
        for (int tries = 0; tries < 4000; tries++) {
            double y = r.nextDouble() * 1.9 - .9, a = r.nextDouble() * 2 * Math.PI, q = Math.sqrt(Math.max(0, 1 - y * y)); double[] p = skin(Math.sin(a) * q, y, Math.cos(a) * q); double in = in(p[0], p[1], p[2]); if (in < 0 || in > near) continue;
            if (in < .007 && r.nextDouble() > .30 + in * 100) continue; Root o = new Root(); o.x = p[0]; o.y = p[1]; o.z = p[2]; double[] n = Sculpt.grad(head, p[0], p[1], p[2], .012); o.nx = n[0]; o.ny = n[1]; o.nz = n[2]; o.in = in; o.angle = Math.atan2(Math.abs(p[0]), p[2] + .005); o.side = p[0] < 0 ? -1 : 1; o.a = r.nextDouble(); o.b = r.nextDouble(); o.c = r.nextDouble(); if (where.at(o) <= 0) continue; return o;
        }
        return null;
    }
    /** Shoulders and back, simple shapes that hair rests on. */
    private static double body(double x, double y, double z) { double t = Math.max(-.15, Math.min(.15, x)), a = Math.sqrt((x - t) * (x - t) + (y - 1.392) * (y - 1.392) + (z + .004) * (z + .004)) - .066, kx = x / .14, ky = (y - 1.27) / .18, kz = (z + .004) / .112, b = (Math.sqrt(kx * kx + ky * ky + kz * kz) - 1) * .11; return Math.min(a, b); }
    private double field(double x, double y, double z) { double a = Sculpt.field(head, x, y, z); return y > 1.50 ? a : Math.min(a, body(x, y, z)); }
    private double[] normal(double x, double y, double z) { double e = .006, a = field(x + e, y, z) - field(x - e, y, z), b = field(x, y + e, z) - field(x, y - e, z), c = field(x, y, z + e) - field(x, y, z - e), l = Math.sqrt(a * a + b * b + c * c) + 1e-12; return new double[]{a / l, b / l, c / l}; }
    /** One hair from its root to its tip: x, y, z and the normal of the head below it, a step apart. */
    private ArrayList<double[]> grow(Root o, double len, double layer) {
        ArrayList<double[]> w = new ArrayList<>(); double[] p = {o.x, o.y, o.z}, n = {o.nx, o.ny, o.nz}, d = new double[3], want = new double[3]; double step = Math.max(.0035, Math.min(.010, len / 12)), deep = base + depth * Math.min(1, o.in / .15) + layer; comb.at(p, n, o, 0, want); tangent(want, n); for (int k = 0; k < 3; k++) d[k] = want[k] + n[k] * lift; unit(d);
        for (double gone = 0; gone <= len && w.size() < 90; gone += step) {
            w.add(new double[]{p[0], p[1], p[2], n[0], n[1], n[2]}); want[0] = want[1] = want[2] = 0; comb.at(p, n, o, gone, want); if (want[0] == 0 && want[1] == 0 && want[2] == 0) break; unit(want); double k = Math.min(1, step / bend); for (int i = 0; i < 3; i++) d[i] += (want[i] - d[i]) * k; unit(d);
            for (int i = 0; i < 3; i++) p[i] += d[i] * step; double h = Math.max(low * Math.min(1, .35 + o.in / .012), deep * Math.min(1, (gone + step) / .028)), f = field(p[0], p[1], p[2]); double[] m = normal(p[0], p[1], p[2]); if (f < h) { double q = f < .0008 ? .0008 - f + (h - .0008) * .5 : (h - f) * .5; for (int i = 0; i < 3; i++) p[i] += m[i] * q; double in = d[0] * m[0] + d[1] * m[1] + d[2] * m[2]; if (in < 0) { for (int i = 0; i < 3; i++) d[i] -= m[i] * in; unit(d); } }
            for (int i = 0; i < 3; i++) n[i] = n[i] * .5 + m[i] * .5; unit(n);
        }
        return w;
    }
    private static void unit(double[] v) { double l = Math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]); if (l > 1e-9) for (int i = 0; i < 3; i++) v[i] /= l; }
    private static void tangent(double[] v, double[] n) { double k = v[0] * n[0] + v[1] * n[1] + v[2] * n[2]; for (int i = 0; i < 3; i++) v[i] -= n[i] * k; unit(v); }
    private static void at(List<double[]> w, double t, double[] o) { double q = t * (w.size() - 1); int a = Math.min(w.size() - 2, (int) q); q -= a; double[] A = w.get(a), B = w.get(a + 1); for (int i = 0; i < 6; i++) o[i] = A[i] + (B[i] - A[i]) * q; }

    /** Covers the scalp. */
    public Hair cover() {
        ArrayList<Root> gr = new ArrayList<>(); ArrayList<ArrayList<double[]>> gp = new ArrayList<>();
        for (int i = 0; i < locks; i++) { Root best = null; double far = -1; for (int k = 0; k < 7; k++) { Root q = root(9); if (q == null) return this; double m = 9; for (Root g : gr) m = Math.min(m, sq(g.x - q.x) + sq(g.y - q.y) + sq(g.z - q.z)); if (m > far) { far = m; best = q; } } ArrayList<double[]> w = grow(best, Math.max(.004, length.at(best)), 0); if (w.size() < 2) continue; gr.add(best); gp.add(w); }
        if (gr.isEmpty()) return this; double[] g = new double[6], p = new double[6];
        for (int i = 0; i < count; i++) {
            Root o = root(9); if (o == null) return this; int b = 0; double bd = 9; for (int k = 0; k < gr.size(); k++) { Root q = gr.get(k); double e = sq(q.x - o.x) + sq(q.y - o.y) + sq(q.z - o.z); if (e < bd) { bd = e; b = k; } }
            boolean loose = r.nextDouble() < stray; double layer = (r.nextDouble() - .35) * .0045, len = length.at(o) * (.86 + .28 * r.nextDouble()) * (loose ? .9 : 1); ArrayList<double[]> w = grow(o, len, layer + (loose ? .004 : 0)); if (w.size() < 2) continue; ArrayList<double[]> to = gp.get(b); Root q = gr.get(b); double real = (w.size() - 1) * Math.max(.0035, Math.min(.010, len / 12));
            int S = (int) Math.max(3, Math.min(11, real / (wave > 0 ? .009 : .014))); double[][] path = new double[S + 1][]; double ph = q.a * 6.28 + (r.nextDouble() - .5) * (1 - clump) * 3, pull = loose ? .1 : clump;
            for (int k = 0; k <= S; k++) { double t = (double) k / S, c = pull * Math.pow(t, 1.25); at(w, t, p); at(to, t, g); double[] v = new double[6]; for (int e = 0; e < 6; e++) v[e] = p[e] + (g[e] - p[e]) * c; path[k] = v; }
            if (wave > 0) for (int k = 1; k <= S; k++) { double[] v = path[k], u = path[k - 1]; double t = (double) k / S, run = t * real, tx = v[0] - u[0], ty = v[1] - u[1], tz = v[2] - u[2], ax = v[4] * tz - v[5] * ty, ay = v[5] * tx - v[3] * tz, az = v[3] * ty - v[4] * tx, l = Math.sqrt(ax * ax + ay * ay + az * az) + 1e-9, e = wave * Math.min(1, run / .03) * (.8 + .4 * o.b), si = Math.sin(run / waves * 6.283 + ph) * e / l, co = (Math.cos(run / waves * 6.283 + ph) * .5 + .5) * e * curl; v[0] += ax * si + v[3] * co; v[1] += ay * si + v[4] * co; v[2] += az * si + v[5] * co; }
            double shade = (.74 + .26 * Math.max(0, Math.min(1, (layer + .0016) / .0045))) * (.92 + .08 * o.c); emit(path, width * (.7 + .6 * o.b) * (loose ? .4 : 1), (o.c - .5) * .6, shade, (int) zone.at(o), 1, loose);
        }
        return this;
    }
    /** Fine short hairs that lie flat on the skin along the hairline and further in, so skin turns into hair without an edge. */
    public Hair edge(int n, double len, double near) {
        for (int i = 0; i < n; i++) { Root o = root(near); if (o == null) return this; double keep = depth, kb = base, kl = lift, ko = low; depth = 0; base = .0010; low = .0010; lift = .08; ArrayList<double[]> w = grow(o, len * (.6 + .8 * r.nextDouble()) * (.55 + .45 * Math.min(1, o.in / .012)), o.a * .001); depth = keep; base = kb; lift = kl; low = ko; if (w.size() < 2) continue; double[][] path = new double[4][]; for (int k = 0; k < 4; k++) at(w, k / 3.0, path[k] = new double[6]); emit(path, .0032 + .0026 * o.b, (o.c - .5) * .3, .84 + .12 * o.a, (int) zone.at(o), .55, false); }
        return this;
    }
    /**
     * A rope of tied hair: a tail, one strand of a braid, a coil. c holds places and radii (x, y, z, r) it runs through; the ribbons run along it, turn around it twist times and
     * come together where the radius ends. layers: how many of them lie on each other. shape: also puts a dark body into it, so nobody looks through.
     */
    public Hair rope(double[][] c, double layers, double wide, double twist, double fray, int zone, boolean shape) {
        int M = Math.max(8, (c.length - 1) * 7); double[][] q = new double[M + 1][]; for (int i = 0; i <= M; i++) q[i] = spline(c, (double) i / M); double[] u = {.31, .2, .93}; double[][] U = new double[M + 1][], V = new double[M + 1][]; double all = 0;
        for (int i = 0; i <= M; i++) { double[] a = q[Math.max(0, i - 1)], b = q[Math.min(M, i + 1)], t = {b[0] - a[0], b[1] - a[1], b[2] - a[2]}; unit(t); tangent(u, t); U[i] = u.clone(); V[i] = new double[]{t[1] * u[2] - t[2] * u[1], t[2] * u[0] - t[0] * u[2], t[0] * u[1] - t[1] * u[0]}; if (i > 0) all += Math.sqrt(sq(q[i][0] - q[i - 1][0]) + sq(q[i][1] - q[i - 1][1]) + sq(q[i][2] - q[i - 1][2])); }
        double skin = 0; for (int i = 1; i <= M; i++) skin += 5.7 * q[i][3] * all / M; int n = (int) (layers * skin / (wide * Math.min(tuft, all * .7) * .72)) + 6;
        if (shape) for (int i = 0; i + 1 < c.length; i++) { double[] w = new double[bones.length]; weigh.at(c[i][0], c[i][1], c[i][2], w); int b = 0; for (int k = 1; k < w.length; k++) if (w[k] > w[b]) b = k; for (int k = 0; k < 2; k++) { double[] A = spline(c, (i + k * .5) / (c.length - 1)), B = spline(c, (i + k * .5 + .5) / (c.length - 1)); s.cone(bones[b], A[0], A[1], A[2], B[0], B[1], B[2], Math.max(.001, A[3] * .80 - .001), Math.max(.001, B[3] * .80 - .001), 0x949494, .006).tint(1).zone(zone); } }
        for (int i = 0; i < n; i++) {
            double a = i * 2.39996 + r.nextDouble() * .5, rho = Math.sqrt(.55 + .5 * r.nextDouble()), span = Math.min(1, tuft * (.7 + .6 * r.nextDouble()) / all), from = Math.max(0, r.nextDouble() * (1 + span * .6) - span * .6), to = Math.min(1, from + span); if (from == 0 && to < .06) to = .06; if (to - from < span * .4) from = Math.max(0, to - span); int S = (int) Math.max(3, Math.min(11, (to - from) * all / (tuft < .1 ? .0095 : .015))); double[][] path = new double[S + 1][];
            for (int k = 0; k <= S; k++) { double t = from + (to - from) * k / S, m = t * M; int j = Math.min(M - 1, (int) m); double e = m - j, x = q[j][0] + (q[j + 1][0] - q[j][0]) * e, y = q[j][1] + (q[j + 1][1] - q[j][1]) * e, z = q[j][2] + (q[j + 1][2] - q[j][2]) * e, R = (q[j][3] + (q[j + 1][3] - q[j][3]) * e) * rho * (1 + fray * (r.nextDouble() - .5) * t), an = a + twist * 6.283 * t, ca = Math.cos(an), sa = Math.sin(an), nx = U[j][0] * ca + V[j][0] * sa, ny = U[j][1] * ca + V[j][1] * sa, nz = U[j][2] * ca + V[j][2] * sa; path[k] = new double[]{x + nx * R, y + ny * R, z + nz * R, nx, ny, nz}; }
            emit(path, wide * (.7 + .6 * r.nextDouble()), (r.nextDouble() - .5) * .5, (.72 + .28 * Math.max(0, (rho - .74) / .3)) * (.92 + .08 * r.nextDouble()), zone, 1, false);
        }
        return this;
    }
    /** Usual length of a ribbon in a rope: short where it winds. */ public double tuft = .15;
    /** A braid of three strands along c. turns: how often they cross. */
    public Hair braid(double[][] c, int turns, double layers, double wide, int zone) { double was = tuft; tuft = .046; int M = turns * 8; double L = 0; for (int i = 1; i < c.length; i++) L += Math.sqrt(sq(c[i][0] - c[i - 1][0]) + sq(c[i][1] - c[i - 1][1]) + sq(c[i][2] - c[i - 1][2])); for (int k = 0; k < 3; k++) { double[][] w = new double[M + 1][]; for (int i = 0; i <= M; i++) { double t = (double) i / M, a = t * turns * 6.283 + k * 2.0944; double[] p = spline(c, t), a0 = spline(c, Math.max(0, t - .02)), b0 = spline(c, Math.min(1, t + .02)), d = {b0[0] - a0[0], b0[1] - a0[1], b0[2] - a0[2]}, n0 = normal(p[0], p[1], p[2]); unit(d); tangent(n0, d); double sx = d[1] * n0[2] - d[2] * n0[1], sy = d[2] * n0[0] - d[0] * n0[2], sz = d[0] * n0[1] - d[1] * n0[0], u = Math.sin(a) * p[3] * .62, v = Math.sin(2 * a) * p[3] * .36; w[i] = new double[]{p[0] + sx * u + n0[0] * v, p[1] + sy * u + n0[1] * v, p[2] + sz * u + n0[2] * v, p[3] * .56}; } rope(w, layers, wide, 0, 0, zone, true); } tuft = was; return this; }
    private static double[] spline(double[][] c, double t) { double q = t * (c.length - 1); int i = Math.min(c.length - 2, (int) q); q -= i; double[] a = c[Math.max(0, i - 1)], b = c[i], d = c[i + 1], e = c[Math.min(c.length - 1, i + 2)], o = new double[4]; for (int k = 0; k < 4; k++) { double m = (d[k] - a[k]) * .5, n = (e[k] - b[k]) * .5; if (k == 3) o[k] = Math.max(0, b[k] + (d[k] - b[k]) * q); else o[k] = (2 * q * q * q - 3 * q * q + 1) * b[k] + (q * q * q - 2 * q * q + q) * m + (3 * q * q - 2 * q * q * q) * d[k] + (q * q * q - q * q) * n; } return o; }
    /**
     * Hair that somebody modelled (res/hair, made by tools/hair.py): ribbons along the ways of its locks and the dark ground below them. It hangs on the bones and hides under hats like hair that
     * has been grown here.
     */
    /** The head that hair was modelled for, if it is another one than this: it moves out where this head is larger. */ public Sculpt.Group made;
    private void fit(double[] p) { if (made == null) return; for (int i = 0; i < 3; i++) { double a = Sculpt.field(made, p[0], p[1], p[2]), e = (Math.min(a, .02) - Sculpt.field(head, p[0], p[1], p[2])) * Math.max(0, Math.min(1, (.09 - a) / .05)); if (e < 2e-4) return; double[] n = Sculpt.grad(head, p[0], p[1], p[2], .004); for (int k = 0; k < 3; k++) p[k] += n[k] * e; } }
    public Hair laid(String name) {
        java.nio.ByteBuffer b; try { byte[] a = java.nio.file.Files.readAllBytes(engine.gfx.Gpu.res.resolve("hair").resolve(name + ".bin")); b = java.nio.ByteBuffer.wrap(new byte[java.nio.ByteBuffer.wrap(a).getInt()]); var i = new java.util.zip.Inflater(); i.setInput(a, 4, a.length - 4); int n = 0; while (n < b.capacity()) { int k = i.inflate(b.array(), n, b.capacity() - n); if (k <= 0) throw new java.io.IOException("cut short"); n += k; } i.end(); } catch (Exception e) { engine.core.Log.error("hair " + name, e); return cover(); }
        for (int i = 0, n = b.getInt(); i < n; i++) { double[][] p = new double[b.getInt()][6]; double wide = b.getFloat(), shade = b.getFloat(); for (double[] q : p) { for (int k = 0; k < 6; k++) q[k] = b.getFloat(); fit(q); } emit(p, wide, (r.nextDouble() - .5) * .4, shade * (.93 + .07 * r.nextDouble()), zoneAt(p[0]), 1, false); }
        for (int far = 0; far < 2; far++) { double[][] p = new double[b.getInt()][6], w = new double[p.length][bones.length]; int[] t = new int[b.getInt() * 3], z = new int[p.length]; for (int i = 0; i < p.length; i++) { for (int k = 0; k < 6; k++) p[i][k] = b.getFloat(); fit(p[i]); weigh.at(p[i][0], p[i][1], p[i][2], w[i]); z[i] = zoneAt(p[i]); } for (int i = 0; i < t.length; i++) t[i] = b.getInt(); s.web(p, t, bones, w, .46, z, far == 1); }
        return this;
    }
    private int zoneAt(double[] p) { Root o = new Root(); o.x = p[0]; o.y = p[1]; o.z = p[2]; o.in = in(p[0], p[1], p[2]); o.angle = Math.atan2(Math.abs(p[0]), p[2] + .005); return (int) zone.at(o); }
    private static double sq(double v) { return v * v; }
    private void emit(double[][] path, double wide, double twist, double shade, int zone, double dense, boolean loose) { double[][] w = new double[path.length][bones.length]; for (int i = 0; i < path.length; i++) weigh.at(path[i][0], path[i][1], path[i][2], w[i]); s.ribbon(path, bones, w, wide, twist, r.nextInt(256) / 255.0, shade, zone, dense, loose ? .5 : r.nextDouble()); }
}
