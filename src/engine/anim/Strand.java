package engine.anim;

/**
 * One chain of bones that hangs: a lock of hair, a ponytail, a cape. It is a rope with weight, not a spring. Every joint falls, is held by the one above it at a length
 * that never changes, is slowed by the air and lies on the head, the shoulders and the back. Left alone it hangs exactly the way it was sculpted: gravity pulls every piece
 * along its own resting direction, which turns with the way the head looks but stays upright when the head nods or tilts. Used by Soft.
 */
final class Strand {
    private static final int STEPS = 240, TURNS = 5;
    private final Rig rig; private final int n, up; private final int[] id; private final double[][] rest, at, was; private final double[] len, below, grip; private final double drag; private final boolean behind;
    /** What it lies on: capsules on bones, x y z of both ends, radius. */ private final int[] cb; private final double[][] ca; /** How near every joint may come to each of them; never farther than it is at rest. */ private final double[][] clear;
    private final double[] root = new double[3]; private double[][] cp, cq; private boolean fresh = true; /** Room for a cape between the back and the hair that falls over it, in metres. */ double pad; private final boolean middle; private double t = Math.random() * 60;

    Strand(Rig r, int first) {
        rig = r; int k = 1; for (int b = first; (b = next(r, b)) >= 0; ) k++; n = k; id = new int[n]; id[0] = first; for (int i = 1; i < n; i++) id[i] = next(r, id[i - 1]); Rig.Bone f = r.get(first); up = f.parent; drag = f.drag; behind = f.hang >= 1; middle = !behind && Math.abs(f.x) < .02;
        rest = new double[n][3]; at = new double[n][3]; was = new double[n][3]; len = new double[n]; below = new double[n + 1]; grip = new double[n];
        for (int i = 0; i < n; i++) { Rig.Bone b = r.get(id[i]); double x = b.tx - b.x, y = b.ty - b.y, z = b.tz - b.z; len[i] = Math.sqrt(x * x + y * y + z * z); rest[i][0] = x / len[i]; rest[i][1] = y / len[i]; rest[i][2] = z / len[i]; grip[i] = behind ? .25 : .60 * Math.pow(.38, i); }
        for (int i = n - 1; i >= 0; i--) below[i] = below[i + 1] + len[i];
        java.util.ArrayList<Integer> bones = new java.util.ArrayList<>(); java.util.ArrayList<double[]> caps = new java.util.ArrayList<>(); int hd = r.find("head"), ch = r.find("chest"), al = r.find("armL"), ar = r.find("armR"), sp = r.find("spine");
        if (hd >= 0) { Rig.Bone b = r.get(hd); double h = b.ty - b.y; bones.add(hd); caps.add(new double[]{b.x, b.y + h * .52, b.z, b.x, b.y + h * .60, b.z, h * .43}); }
        if (ch >= 0 && al >= 0 && ar >= 0) { Rig.Bone c = r.get(ch), a = r.get(al), b = r.get(ar); double w = Math.abs(a.x - b.x) / 2, y = (a.y + b.y) / 2; bones.add(ch); caps.add(new double[]{a.x * .85, a.y, a.z, b.x * .85, b.y, b.z, w * .42}); bones.add(ch); caps.add(new double[]{-w * .30, y - w * .8, 0, w * .30, y - w * .8, 0, w * .66}); }
        if (behind) { if (sp >= 0) { Rig.Bone b = r.get(sp); bones.add(sp); caps.add(new double[]{b.x, b.y, b.z, b.tx, b.ty, b.tz, .10}); } for (String l : new String[]{"legL", "legR"}) if (r.find(l) >= 0) { Rig.Bone b = r.get(r.id(l)); bones.add(b.id); caps.add(new double[]{b.x, b.y, b.z, b.tx, b.ty, b.tz, .11}); } }
        cb = new int[bones.size()]; ca = caps.toArray(new double[0][]); clear = new double[cb.length][n]; cp = new double[cb.length][6]; cq = new double[cb.length][6];
        for (int c = 0; c < cb.length; c++) { cb[c] = bones.get(c); for (int i = 0; i < n; i++) { Rig.Bone b = r.get(id[i]); double[] o = new double[4]; near(ca[c], b.tx, b.ty, b.tz, o); clear[c][i] = Math.min(ca[c][6], o[3] - .001); } }
    }
    private static int next(Rig r, int b) { for (Rig.Bone c : r.bones) if (c.parent == b && c.hang > 0) return c.id; return -1; }
    int[] ids() { return id; } void reset() { fresh = true; }
    /** The nearest place of a capsule's middle line: the way from there (unit) and the distance. */
    private static void near(double[] c, double x, double y, double z, double[] o) { double ex = c[3] - c[0], ey = c[4] - c[1], ez = c[5] - c[2], l = ex * ex + ey * ey + ez * ez, k = l < 1e-12 ? 0 : Math.max(0, Math.min(1, ((x - c[0]) * ex + (y - c[1]) * ey + (z - c[2]) * ez) / l)); o[0] = x - c[0] - ex * k; o[1] = y - c[1] - ey * k; o[2] = z - c[2] - ez * k; o[3] = Math.sqrt(o[0] * o[0] + o[1] * o[1] + o[2] * o[2]); double q = Math.max(1e-9, o[3]); o[0] /= q; o[1] /= q; o[2] /= q; }

    void update(Pose p, double s, double dt, double wx, double wz) {
        double[] q = p.wq[up], h = new double[3]; Rig.Bone f = rig.get(id[0]), a = rig.get(up); double[] o = Q.rot(q, (f.x - a.x) * s, (f.y - a.y) * s, (f.z - a.z) * s); for (int k = 0; k < 3; k++) h[k] = p.wp[up][k] + o[k];
        /* only the turn around the vertical: hair hangs down whichever way the head nods */
        double yl = Math.sqrt(q[1] * q[1] + q[3] * q[3]); double[] turn = yl < .05 ? q : new double[]{0, q[1] / yl, 0, q[3] / yl}; double[][] e = new double[n][];
        for (int i = 0; i < n; i++) { double[] u = Q.rot(turn, rest[i][0], rest[i][1], rest[i][2]), v = Q.rot(q, rest[i][0], rest[i][1], rest[i][2]); double g = grip[i], x = u[0] + (v[0] - u[0]) * g, y = u[1] + (v[1] - u[1]) * g, z = u[2] + (v[2] - u[2]) * g, l = Math.max(1e-6, Math.sqrt(x * x + y * y + z * z)); e[i] = new double[]{x / l, y / l, z / l}; }
        for (int c = 0; c < cb.length; c++) { Rig.Bone b = rig.get(cb[c]); for (int m = 0; m < 2; m++) { double[] w = Q.rot(p.wq[cb[c]], (ca[c][m * 3] - b.x) * s, (ca[c][m * 3 + 1] - b.y) * s, (ca[c][m * 3 + 2] - b.z) * s); for (int k = 0; k < 3; k++) cq[c][m * 3 + k] = p.wp[cb[c]][k] + w[k]; } }
        double far = Math.abs(h[0] - root[0]) + Math.abs(h[1] - root[1]) + Math.abs(h[2] - root[2]);
        if (fresh || !(far < 1.5 * s + 60 * dt) || at[0][0] != at[0][0]) { for (int i = 0; i < n; i++) for (int k = 0; k < 3; k++) at[i][k] = was[i][k] = (i == 0 ? h[k] : at[i - 1][k]) + e[i][k] * len[i] * s; System.arraycopy(h, 0, root, 0, 3); for (int c = 0; c < cb.length; c++) cp[c] = cq[c].clone(); fresh = false; }
        else if (dt > 1e-5) {
            int m = Math.max(1, Math.min(10, (int) Math.ceil(dt * STEPS))); double z = dt / m, vx = (h[0] - root[0]) / dt, vy = (h[1] - root[1]) / dt, vz = (h[2] - root[2]) / dt; double[] r = new double[3], cap = new double[6], w = new double[4]; t += dt; double gust = .75 + .45 * Math.sin(t * 1.3) + .30 * Math.sin(t * 3.1 + 1) + .15 * Math.sin(t * 7.3);
            for (int j = 1; j <= m; j++) {
                double k = (double) j / m; for (int i = 0; i < 3; i++) r[i] = root[i] + (h[i] - root[i]) * k;
                for (int i = 0; i < n; i++) {
                    double[] x = at[i], y = was[i]; double thin = drag * (.8 + .5 * i / n), stay = 1 / (1 + thin * z), lose = 1 / (1 + (behind ? 1.8 : 2.7) * z), air = behind ? .8 : .30; double[] v = {(x[0] - y[0]) / z, (x[1] - y[1]) / z, (x[2] - y[2]) / z}, b = {vx, vy, vz};
                    for (int d = 0; d < 3; d++) { double pull = 9.81 * (below[i] * e[i][d] - (i + 1 < n ? below[i + 1] * e[i + 1][d] : 0)) / len[i]; v[d] = b[d] + (v[d] - b[d]) * lose; /* hairs rub against each other */ v[d] = (v[d] + (pull + (d == 0 ? wx : d == 2 ? wz : 0) * gust * air) * z) * stay; }
                    /* nothing whips around faster than hair can */ double fast = Math.sqrt((v[0] - vx) * (v[0] - vx) + (v[1] - vy) * (v[1] - vy) + (v[2] - vz) * (v[2] - vz)), most = 7 * s; for (int d = 0; d < 3; d++) { if (fast > most) v[d] = b[d] + (v[d] - b[d]) * most / fast; y[d] = x[d]; x[d] += v[d] * z; }
                }
                for (int g = 0; g < TURNS; g++) {
                    for (int i = 0; i < n; i++) tie(i == 0 ? r : at[i - 1], at[i], len[i] * s, i == 0 ? 0 : .5, false);
                    for (int i = 1; i < n; i++) tie(i == 1 ? r : at[i - 2], at[i], (len[i] + len[i - 1]) * s * .90, i == 1 ? 0 : .4, true);
                    for (int c = 0; c < cb.length; c++) { for (int d = 0; d < 6; d++) cap[d] = cp[c][d] + (cq[c][d] - cp[c][d]) * k; for (int i = 0; i < n; i++) { double[] x = at[i]; near(cap, x[0], x[1], x[2], w); double in = (clear[c][i] + (middle && c > 0 ? pad : 0)) * s - w[3]; if (in > 0) for (int d = 0; d < 3; d++) { x[d] += w[d] * in; if (g == TURNS - 1) was[i][d] += (x[d] - b(vx, vy, vz, d) * z - was[i][d]) * .10; } } }
                    if (behind) { double[] bk = Q.rot(p.wq[up], 0, 0, -1); for (int i = 0; i < n; i++) { double[] x = at[i]; double in = (.25 * len[i]) * s * .2 - (x[0] - r[0]) * bk[0] - (x[1] - r[1]) * bk[1] - (x[2] - r[2]) * bk[2]; if (in > 0) for (int d = 0; d < 3; d++) x[d] += bk[d] * in; } }
                }
                for (int i = 0; i < n; i++) { bend(i == 0 ? r : at[i - 1], at[i], e[i], i == 0 ? .42 : .20); tie(i == 0 ? r : at[i - 1], at[i], len[i] * s, 0, false); } /* never longer than it is */
            }
            System.arraycopy(h, 0, root, 0, 3); for (int c = 0; c < cb.length; c++) System.arraycopy(cq[c], 0, cp[c], 0, 6);
        }
        double[] j = h; for (int i = 0; i < n; i++) { double[] d = Q.rot(q, rest[i][0], rest[i][1], rest[i][2]); p.wp[id[i]][0] = j[0]; p.wp[id[i]][1] = j[1]; p.wp[id[i]][2] = j[2]; p.wq[id[i]] = Q.mul(Q.between(d[0], d[1], d[2], at[i][0] - j[0], at[i][1] - j[1], at[i][2] - j[2]), q); j = at[i]; }
    }
    /** A lock never stands up: it keeps within a cone around the way it hangs; least is the cosine of half its width. */
    private static void bend(double[] a, double[] b, double[] e, double least) { double x = b[0] - a[0], y = b[1] - a[1], z = b[2] - a[2], l = Math.sqrt(x * x + y * y + z * z), in = x * e[0] + y * e[1] + z * e[2]; if (l < 1e-9 || in >= least * l) return; double sx = x - e[0] * in, sy = y - e[1] * in, sz = z - e[2] * in, q = Math.max(1e-9, Math.sqrt(sx * sx + sy * sy + sz * sz)), k = l * Math.sqrt(1 - least * least) / q; b[0] = a[0] + e[0] * least * l + sx * k; b[1] = a[1] + e[1] * least * l + sy * k; b[2] = a[2] + e[2] * least * l + sz * k; }
    private static double b(double x, double y, double z, int d) { return d == 0 ? x : d == 1 ? y : z; }
    /** Brings b to this distance from a (or only at least this far away); share is how much of the way a goes. */
    private static void tie(double[] a, double[] b, double l, double share, boolean atLeast) { double x = b[0] - a[0], y = b[1] - a[1], z = b[2] - a[2], d = Math.sqrt(x * x + y * y + z * z); if (d < 1e-9 || atLeast && d >= l) return; double k = (d - l) / d; if (share > 0) { a[0] += x * k * share; a[1] += y * k * share; a[2] += z * k * share; } b[0] -= x * k * (1 - share); b[1] -= y * k * (1 - share); b[2] -= z * k * (1 - share); }
}
