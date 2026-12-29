package hp;

import static engine.anim.Sculpt.*;

import engine.anim.*;

/**
 * Plate armor made of the painted panels in res/gear (tools/art/suit.py cuts them out of pictures): every panel is bent around the body it is made for, with the inside dark and
 * a real edge, over a padded undergarment that Dress sews. Eight sets; metals without a set of their own wear the shape of a similar one in their own colour (tint 1).
 */
final class Suit {
    /** What is worn below the plates, and the colour of plain parts of a set: gloves, horns, small fittings. */
    private static final int[] UNDER = {0x4a5a30, 0x5c4634, 0x44454c, 0x6e2430, 0x8c8e9a, 0x231d30, 0x3a6a92, 0x34221e}, TONE = {0xa87848, 0xa8a8a0, 0xd0d4dc, 0xf0c468, 0xe4ecf6, 0x585468, 0xb4e2fa, 0x6a5a56};
    private interface At { /** Where a spot of the panel lies: u and v from 0 to 1 give x, y, z and the place in the panel. */ void at(double u, double v, double[] o); } private interface Pull { double[] at(double x, double y, double v); }
    private final Dress d; private final Dress.Fit f; private final Sculpt s; private final Biped b; private final String set; private final int k, q, tint; private final boolean own; private final double S, sh, nk, A, n;
    Suit(Dress d, Dress.Fit f, int kind, boolean own, int q) { this.d = d; this.f = f; s = d.s; b = f.b(); k = kind; set = Arms.SETS[kind]; this.own = own; tint = own ? 0 : 1; this.q = q; S = b.shoulder; sh = b.leg + b.torso; nk = sh + b.neck; A = b.arm; n = b.neck / .095; }
    static boolean ready() { return Relief.panel("iron_chest") != null; }
    private int tone() { return own ? TONE[k] : 0xffffff; }

    /** Bends a panel: the shape for the left side of the body, and its mirror image on the right. in is a place inside, so that the plate knows its outer side. */
    private double roomy = .014; /** Plates stay clear of the body they are made for. */ private void clear(double[] o) { if (d.hull == null) return; for (int i = 0; i < 3; i++) { double e = roomy - d.hull.at(o[0], o[1], o[2]), h = .004; if (e <= 0) return; double x = d.hull.at(o[0] + h, o[1], o[2]) - d.hull.at(o[0] - h, o[1], o[2]), y = d.hull.at(o[0], o[1] + h, o[2]) - d.hull.at(o[0], o[1] - h, o[2]), z = d.hull.at(o[0], o[1], o[2] + h) - d.hull.at(o[0], o[1], o[2] - h), l = Math.sqrt(x * x + y * y + z * z); if (l < 1e-6) return; o[0] += x / l * e; o[1] += y / l * e; o[2] += z / l * e; } }
    private void bend(String panel, int nu, int nv, double[] in, double thick, String[] bones, Pull w, boolean both, At a) {
        Relief.Panel p = Relief.panel(set + "_" + panel); if (p == null) return; double[][] g = new double[(nu + 1) * (nv + 1)][], ws = new double[g.length][]; double[] o = new double[5];
        for (int j = 0; j <= nv; j++) for (int i = 0; i <= nu; i++) { a.at(i / (double) nu, j / (double) nv, o); clear(o); g[i + j * (nu + 1)] = new double[]{o[0], o[1], o[2], p.u() + Math.max(0, Math.min(1, o[3])) * p.w(), p.v() + Math.max(0, Math.min(1, o[4])) * p.h()}; ws[i + j * (nu + 1)] = w.at(o[0], o[1], j / (double) nv); }
        s.patch(nu, nv, g, in, p.sheet(), tint, thick, bones, ws); if (!both) return; double[][] m = new double[g.length][]; for (int i = 0; i < m.length; i++) { m[i] = g[i].clone(); m[i][0] = -m[i][0]; }
        String[] other = new String[bones.length]; for (int i = 0; i < other.length; i++) { String e = bones[i]; other[i] = e.endsWith("L") ? e.substring(0, e.length() - 1) + "R" : e.endsWith("R") ? e.substring(0, e.length() - 1) + "L" : e; } s.patch(nu, nv, m, new double[]{-in[0], in[1], in[2]}, p.sheet(), tint, thick, other, ws);
    }
    /** A smooth line through rows of numbers; the first number of each row says where it lies. */
    private static double[] row(double[][] r, double v) {
        int i = 0; while (i < r.length - 2 && v > r[i + 1][0]) i++; double h = r[i + 1][0] - r[i][0], t = Math.max(0, Math.min(1, (v - r[i][0]) / h)); double[] o = new double[r[0].length]; for (int c = 1; c < o.length; c++) { double p = r[i][c], e = r[i + 1][c], s = (e - p) / h, a = i == 0 ? s : slope((p - r[i - 1][c]) / (r[i][0] - r[i - 1][0]), s), z = i == r.length - 2 ? s : slope(s, (r[i + 2][c] - e) / (r[i + 2][0] - r[i + 1][0])); double t2 = t * t, t3 = t2 * t; o[c] = p * (2 * t3 - 3 * t2 + 1) + a * h * (t3 - 2 * t2 + t) + e * (3 * t2 - 2 * t3) + z * h * (t3 - t2); } return o;
    }
    private static double slope(double a, double b) { return a * b <= 0 ? 0 : 2 * a * b / (a + b); }
    private static double ss(double a, double b, double v) { v = Math.max(0, Math.min(1, (v - a) / (b - a))); return v * v * (3 - 2 * v); }
    private static double pw(double v, double e) { return Math.signum(v) * Math.pow(Math.abs(v), e); }
    private static final double PI = Math.PI;
    private static Pull one(double... w) { return (x, y, v) -> w; }

    // ------------------------------------------------------------------ breast and back, shoulders, arms, skirt
    void chest() {
        int un = UNDER[k]; s.group(.0095, k == 0 || k == 3 || k == 5 ? CLOTH : k == 1 ? LEATHER : KNIT); int m = k == 0 || k == 3 || k == 5 ? CLOTH : k == 1 ? LEATHER : KNIT; d.under(un, m, q > 0);
        // breastplate and back
        double G = .020 * f.k(); double[][] r = {{0, sh + .044 * n, .070, .064, -.004}, {.07, sh + .024 * n, .084, .078, -.002}, {.16, sh - .004, S - .056, f.cz() + .004, 0}, {.28, sh - .042, S - .030, f.cz() + G * .9, .002}, {.46, f.cy() - .010, f.cx() + G + .004, f.cz() + G * 1.25, .004}, {.66, (f.cy() * .45 + f.wy() * .55), Math.max(f.wx() + G, f.cx() + G * .7) - .002, Math.max(f.wz(), f.cz() * .97) + G * 1.05, .004}, {.86, f.wy() - .004, f.wx() + G * .95, f.wz() + G * .95, .003}, {1, f.wy() - .050, f.wx() + G + .010, f.wz() + G + .008, .003}};
        double fold = f.wy() - .02, up = f.cy() - .02; Pull trunk = (x, y, v) -> { double c = ss(f.wy() - .01, f.cy() - .03, y), h = 1 - ss(f.hy(), f.wy() + .02, y); return new double[]{c, (1 - c) * (1 - h), (1 - c) * h}; }; String[] tb = {"chest", "spine", "hips"}; double[] mid = {0, f.cy(), 0};
        boolean whole = Relief.panel(set + "_chest").kind() == 'F'; if (whole) bend("chest", 32, 26, mid, .008, tb, trunk, false, (u, v, o) -> { double a = (u - .5) * PI * 1.02; torso(r, v, a, o); o[3] = u; o[4] = v; }); else bend("chest", 18, 26, mid, .008, tb, trunk, true, (u, v, o) -> { torso(r, v, u * PI * .51, o); o[3] = u; o[4] = v; });
        bend("back", 16, 22, mid, .008, tb, trunk, true, (u, v, o) -> { torso(r, v, PI - u * PI * .50, o); o[2] -= .002; o[3] = u; o[4] = v; });
        // collar, one ring of plate
        if (q > 0) bend("plate", 28, 4, new double[]{0, sh, 0}, .005, new String[]{"chest"}, one(1), false, (u, v, o) -> { double a = (u - .5) * 2 * PI, R = .073 - .008 * (1 - v) + .012 * v * v; o[0] = Math.sin(a) * R; o[1] = sh + (.070 - .050 * v) * n - .006 * Math.cos(a) * n; o[2] = Math.cos(a) * R * .94 - .004; o[3] = Math.abs(((u * 4) % 2) - 1); o[4] = v; });
        pads(); if (q > 0) { skirt(); arms(); }
        if (q >= 2) rondel(S - .052 * f.k(), sh - .044 * f.k(), f.cz() + G + .008, .55, .034 * f.k());
        if (q >= 3 || k >= 3 && q >= 1) shoulders();
        if (q >= 3) { s.group(.0050, GLOW).ball("chest", 0, sh - .012, f.cz() + G * .4 + .006, .013, .017, .009, 0xffffff, .003).tint(3).glow(1); s.group(.0052, METAL).ring("chest", 0, sh - .012, f.cz() + G * .4 + .003, .019, .0045, 1, 0xffffff, .002).tint(2).turn(PI / 2, 0, 0); }
    }
    private static void torso(double[][] r, double v, double a, double[] o) { double[] c = row(r, v); double sn = Math.sin(a), cs = Math.cos(a), keel = .010 * Math.exp(-a * a * 9) * ss(.18, .40, v) * (1 - ss(.70, .95, v)); o[0] = c[2] * pw(sn, .94); o[1] = c[1] - (v < .12 ? .010 * Math.max(0, cs) * (1 - v / .12) : 0); o[2] = c[4] + c[3] * pw(cs, .86) + keel; }
    /** Points around the upper arm: from the top of the shoulder over the outside and down the arm in overlapping plates. */
    private void pads() {
        double B = (f.ua() + .030 * f.k()) * (.98 + .035 * q), len = q == 0 ? .52 : 1; double[] in = {S, sh, 0};
        roomy = .020; bend("pad", 20, q == 0 ? 10 : 22, in, .006, new String[]{"armL", "chest"}, (x, y, v) -> { double c = .55 * (1 - ss(0, .42, v * len)); return new double[]{1 - c, c}; }, true, (u, v, o) -> {
            v *= len; double t = v < .5 ? 0 : (v - .5) * 2, ph = v < .5 ? 2.10 + (.60 - 2.10) * ss(0, 1, v * 2) * .75 + (.60 - 2.10) * v * 2 * .25 : .60 - .07 * t, th = (u - .5) * 2 * (1.15 + .72 * ss(0, .4, v)), saw = v < .5 ? .10 * ss(.30, .5, v) : .035 + .085 * ((t * 2.999) % 1), R = B * (1 + saw - .10 * t) * (v < .08 ? .93 + .07 * v / .08 : 1), at = t * .30 * A;
            double ox = Math.cos(ph), oy = Math.sin(ph), cx = S + .5 * at + .004, cy = sh - .866 * at - .002, c = Math.cos(th), z = Math.sin(th); o[0] = cx + ox * R * c; o[1] = cy + oy * R * c - (v < .5 ? .012 * z * z : 0); o[2] = R * 1.04 * z; o[3] = 1 - Math.abs(u - .5) * 2; o[4] = v; });
    }
    /** Once around the arm at t (0 shoulder, 1 wrist), a = 0 on the outside, forward for a above 0. */
    private void around(double t, double R, double a, double[] o) { double cx = S + .5 * A * t, cy = sh - .866 * A * t, c = Math.cos(a) * R; o[0] = cx + .866 * c; o[1] = cy + .5 * c; o[2] = Math.sin(a) * R; }
    private void arms() {
        double[] in = {S + .5 * A * .78, sh - .866 * A * .78, 0}, el = {S + .25 * A, sh - .433 * A, 0}, ha = {S + .5 * A * 1.08, sh - .866 * A * 1.08, 0}; double fa = f.fa(), wr = f.wr();
        bend("bracer", 24, 10, in, .005, new String[]{"foreL"}, one(1), true, (u, v, o) -> { double a = (u - .5) * 2 * PI, R = fa + .016 + (wr + .013 - fa - .016) * v + .011 * (1 - ss(0, .28, v)) + .006 * ss(.85, 1, v); around(.60 + .355 * v, R, a, o); o[3] = 1 - Math.abs(u - .5) * 2; o[4] = v; });
        if (q >= 2) {
            bend("elbow", 18, 10, el, .005, new String[]{"foreL", "armL"}, (x, y, v) -> new double[]{v, 1 - v}, true, (u, v, o) -> { double a = (u - .5) * 2 * 1.95, w = Math.sin(v * PI), R = fa + .010 + .024 * Math.pow(w, .7) * (.70 + .30 * Math.cos(a)); around(.5 + (v - .5) * .24, R, a, o); o[3] = 1 - Math.abs(u - .5) * 2; o[4] = v; });
            s.group(.0044, k == 0 || k == 1 ? LEATHER : METAL); int from = s.count(); double kf = 1.13 * b.hand; Fingers.sculpt(s, b, 1.22, k == 0 ? 0x5a4028 : k == 1 ? 0x5c4a38 : own ? Dress.mixed(TONE[k], 0x202028, .45) : 0x8c8f98, -1, .0285 * b.hand); s.every(k < 2 ? 0 : tint, 0, from);
            bend("hand", 14, 8, ha, .004, new String[]{"handL"}, one(1), true, (u, v, o) -> { double a = (u - .5) * 2 * 1.65, R = (.037 + .006 * Math.sin(v * PI) - .008 * v * v) * kf; around(.985 + .165 * v * kf, R, a, o); o[2] *= 1.12; o[3] = 1 - Math.abs(u - .5) * 2; o[4] = v; });
        }
    }
    private void skirt() {
        double G = .020 * f.k(), y0 = f.wy() - .042, hem = b.leg * (b == Cast.HERO ? .70 : .62), out = b.hipW + f.th(), sx = Math.max(f.hx() + G, out + .012); double[][] r = {{0, y0, f.wx() + G + .006, f.wz() + G + .004}, {.10, y0 - .035, Math.max(f.hx(), f.wx()) + G + .004, Math.max(f.hz(), f.wz()) + G + .002}, {.20, y0 - .062, sx + .004, Math.max(f.hz(), f.wz()) + G + .006}, {.55, y0 + (hem - y0) * .52, sx + .022, f.th() + .050}, {1, hem, sx + .044, f.th() + .072}};
        double[] in = {0, y0, 0}; Pull w = (x, y, v) -> { double l = ss(.12, 1, v) * .66, e = Math.max(-1, Math.min(1, x / .07)); return new double[]{1 - l, l * (.5 + .5 * e), l * (.5 - .5 * e)}; }; String[] bn = {"hips", "legL", "legR"};
        for (int side = 0; side < 2; side++) { boolean back = side == 1; bend("skirt", 16, 18, in, .006, bn, w, true, (u, v, o) -> { double a = back ? PI - u * PI * .5 : u * PI * .505; double[] c = row(r, v); double saw = v > .2 ? .006 * (((v - .2) * 5) % 1) : 0; o[0] = (c[2] + saw) * pw(Math.sin(a), .86); o[1] = c[1] + (v > .9 ? .010 * (v - .9) * 10 * Math.sin(a) : 0); o[2] = (c[3] + saw) * pw(Math.cos(a), .80) + .002; o[3] = back ? .34 + .66 * u : u; o[4] = v; }); }
    }
    /** A round disc in front of the armpit. */
    private void rondel(double x, double y, double z, double turn, double R) { double c = Math.cos(turn), e = Math.sin(turn); bend("disc", 20, 4, new double[]{x - e * .05, y, z - c * .05}, .004, new String[]{"chest"}, one(1), true, (u, v, o) -> { double a = u * 2 * PI, r = R * v, px = Math.cos(a) * r, h = .010 * (1 - v * v); o[0] = x + px * c + h * e; o[1] = y + Math.sin(a) * r; o[2] = z - px * e + h * c; o[3] = .5 + .5 * Math.cos(a) * v; o[4] = .5 - .5 * Math.sin(a) * v; }); }
    /** What stands on the shoulders: wings of the golden set, spikes, flames, icicles, branches. */
    private void shoulders() {
        double x = S + .040 * f.k(), y = sh + .058 * f.k(); int t = tone(), W = 0xffffff; switch (k) {
            case 0 -> { s.group(.0058, WOOD); for (int i = 0; i < 2; i++) limb("armL", 0x7a5836, x + .01 + i * .022, y - .010 - i * .022, -.012 - i * .02, .030 + .012 * i, .070 - .02 * i, -.030, .010, .002); s.group(.0060, CLOTH); for (int i = 0; i < 4; i++) s.ball("armL", x + .030 + .010 * i, y + .045 - .018 * i, -.030 - .006 * i, .014, .004, .009, 0x6c9040, .002).turn(.4 * i, .5, .6).mirror(); }
            case 1 -> { s.group(.0058, STONE); for (int i = 0; i < 3; i++) limb("armL", own ? 0x8c8c84 : W, x + i * .024, y - .004 - i * .020, -.004, .012 + .012 * i, .046 - .008 * i, -.006, .016, .003); }
            case 2 -> { }
            case 3 -> d.wing("armL", S + .070 * f.k(), sh + .034 * f.k(), -.012, .55, .10, 1.10, 5, .135 + .02 * q, .0125, METAL, own ? 0 : 2, TONE[3]);
            case 4 -> { s.group(.0056, GLOSS); for (int i = 0; i < 3; i++) limb("armL", own ? 0xe8f0fa : W, x - .008 + i * .028, y - .002 - i * .026, -.010 + .012 * (i % 2), .010 + .020 * i, .058 - .010 * i, -.012, .014, .002); }
            case 5 -> { for (int i = 0; i < 4; i++) { s.group(.0056, METAL); limb("armL", own ? 0x8a8698 : W, x - .016 + i * .026, y - .002 - i * i * .009, (i % 2 == 0 ? .022 : -.026), .010 + .020 * i, .054 - .008 * i, (i % 2 == 0 ? .012 : -.016), .013, .0018); } }
            case 6 -> { s.group(.0056, GLOSS); for (int i = 0; i < 5; i++) limb("armL", i % 2 == 0 ? 0xc8ecff : 0x8ccaf0, x - .020 + i * .021, y + .002 - i * i * .006, (i % 2 == 0 ? .016 : -.022), .004 + .018 * i, .075 - .010 * i - .012 * (i % 2), -.012, .012, .0014); }
            default -> { s.group(.0058, GLOW); for (int i = 0; i < 4; i++) { double h = .100 - .016 * i; flame("armL", x - .014 + i * .028, y - .006 - i * i * .008, -.008 + .014 * (i % 2), .014 + .016 * i, h); } }
        }
    }
    private void limb(String bone, int col, double x, double y, double z, double dx, double dy, double dz, double r0, double r1) { s.cone(bone, x - dx * .15, y - dy * .15, z - dz * .15, x + dx * .5, y + dy * .55, z + dz * .4, r0, (r0 + r1) * .5, col, r0 * .4).tint(tint).mirror().cone(bone, x + dx * .5, y + dy * .55, z + dz * .4, x + dx, y + dy, z + dz, (r0 + r1) * .5, r1, col, r0 * .4).tint(tint).mirror(); }
    /** A tongue of fire: yellow at the root, red at the tip. */
    private void flame(String bone, double x, double y, double z, double dx, double h) { double[][] p = {{0, -.012, .014}, {dx * .1 + .006, h * .30, .017}, {dx * .6 - .004, h * .66, .010}, {dx + .004, h, .0015}}; int[] c = {0xffd860, 0xffa030, 0xff6a1c}; for (int i = 0; i < 3; i++) s.cone(bone, x + p[i][0], y + p[i][1], z - i * .006, x + p[i + 1][0], y + p[i + 1][1], z - (i + 1) * .006, p[i][2], p[i + 1][2], c[i], .006).glow(.9 - .15 * i).mirror(); }

    // ------------------------------------------------------------------ legs and feet
    private double knee() { return b.leg * .535; }
    /** A spot in front of the leg (a = 0), a above 0 towards the outside; y from hip to ankle. */
    private void leg(double y, double R, double a, double[] o) { double ky = knee() + .02, x, z; if (y > ky) { double t = (b.leg + .005 - y) / (b.leg + .005 - ky); x = b.hipW - .003 + .013 * t; z = .012 * t; } else { double t = (ky - y) / (ky - .115); x = b.hipW + .010 + .004 * t; z = .012 - .030 * t; } o[0] = x + Math.sin(a) * R; o[1] = y; o[2] = z + Math.cos(a) * R; }
    /** Once around with half a panel or a whole one, whose picture runs back again behind the leg. */
    private double turn(String panel, double a) { double u = Math.abs(a) / (PI / 2); if (u > 1) u = 2 - u; return Relief.panel(set + "_" + panel).kind() == 'F' ? .5 + .5 * u * Math.signum(a) : u; }
    // Raised rolled edges and chased ribs on the front of the plate.
    private static double fluting(double angle,double v,double depth) {
        double edge=Math.min(v,1-v);
        double roll=Math.exp(-Math.pow((edge-.047)/.032,2));
        double crest=Math.pow(Math.max(0,Math.cos(angle)),3);
        return depth*(1.35*roll+crest*ss(.065,.18,edge)*(.45+.55*Math.cos(9*angle)));
    }
    void legs() {
        double ky = knee(), kn = f.kn(), th = f.th(); double[] in = {b.hipW + .01, ky, .01}, sn = {b.hipW + .012, ky * .55, 0};
        bend("knee", q>=2?32:16, q>=2?24:14, in, .006, new String[]{"shinL", "legL"}, (x, y, v) -> new double[]{ss(.2, .75, v), 1 - ss(.2, .75, v)}, true, (u, v, o) -> { double a = (u - .5) * 2 * 1.80, w = Math.sin(Math.min(1, v * 1.05) * PI), R = kn + .014 + .020 * Math.pow(Math.max(0, w), .8) * (.45 + .55 * Math.max(0, Math.cos(a))); leg(ky + .090 - .175 * v, R, a, o); o[3] = u; o[4] = v; }); if (q == 0) return;
        bend("greave", q>=2?40:24, q>=2?28:14, sn, .005, new String[]{"shinL"}, one(1), true, (u, v, o) -> { double a = (u - .5) * 2 * PI, y = ky - .056 + (.128 - ky + .056) * v, R = f.ca() + .024 + (f.an() + .022 - f.ca() - .024) * ss(.1, 1, v) + .008 * (1 - ss(0, .15, v)) + .007 * ss(.9, 1, v); if(q>=2) R+=fluting(a,v,.0034);
            leg(y, R, a, o); o[2] += Math.cos(a) > 0 ? .006 * Math.pow(Math.cos(a), 6) : -.006 * Math.sin(v * PI) * Math.abs(Math.cos(a)); o[3] = turn("greave", a); o[4] = v; });
        bend("thigh", q>=2?48:28, q>=2?24:10, new double[]{b.hipW, b.leg * .8, 0}, .005, new String[]{"legL"}, one(1), true, (u, v, o) -> { double a = (u - .5) * 2 * PI, y = b.leg * .87 - .020 * Math.max(0, -Math.cos((u - .5) * 2 * PI)) * (1 - v) + (ky + .072 - b.leg * .87) * v, R = th + .018 + (kn + .018 - th - .018) * v + .006 * ss(.85, 1, v); if(q>=2) R+=fluting(a,v,.003);
            leg(y, R, a, o); o[3] = turn("thigh", a); o[4] = v; });
        if (q >= 3 || k >= 5 && q >= 1) knees(); if (q >= 3) s.group(.0050, GLOW).ball("shinL", b.hipW + .010, ky + .016, .012 + kn + .034, .011, .015, .008, 0xffffff, .003).tint(3).glow(.9).mirror();
    }
    private void knees() { double ky = knee(), x = b.hipW + .012 + f.kn() + .020; switch (k) { case 3 -> d.wing("shinL", x - .004, ky + .020, .004, .6, .25, 1.15, 3, .075, .0085, METAL, own ? 0 : 2, TONE[3]); case 5 -> { s.group(.0052, METAL); limb("shinL", own ? 0x8a8698 : 0xffffff, x, ky + .02, .010, .030, .040, .0, .010, .0016); } case 6 -> { s.group(.0052, GLOSS); limb("shinL", 0xb4e2fa, x, ky + .02, .010, .022, .055, -.004, .010, .0014); limb("shinL", 0xe0f6ff, x, ky - .005, .006, .030, .030, -.004, .008, .0014); } case 7 -> { s.group(.0054, GLOW); flame("shinL", x - .002, ky + .010, .008, .016, .062); } default -> { } } }
    void feet() {
        boolean big = b == Cast.FOLK; double F = big ? 1.32 : 1, x = b.hipW + .015; double[][] r = {{0, .148, .046, .004}, {.18, .124, .048, .018}, {.42, .100, .051, .052}, {.70, .080, .050, .100}, {.90, .062, .042, .138}, {1, .022, .026, .158}}; int sole = k < 2 ? 0x3c2c20 : 0x2a2628; s.group(.0076, LEATHER).cone("shinL", x - .003, b.leg * .20, .002, x, .11, -.022, f.an() + .010, f.an() + .004, sole, .02).mirror().cone("footL", x, .062 * F, -.034, x + .003, .044 * F, .078 * F, .036 * F, .030 * F, sole, .03).mirror().cone("footL", x, .016, -.045 * F, x + .004, .014, .112 * F, .036 * F, .036 * F, sole, .008).mirror(); s.box("footL", x, -.03, .04, .12, .03, .26, .004, 0xffffff, 0).hole().mirror();
        bend("boot", 16, 14, new double[]{x, .02, .05}, .005, new String[]{"footL", "shinL"}, (px, y, v) -> { double e = .45 * (1 - ss(0, .3, v)); return new double[]{1 - e, e}; }, true, (u, v, o) -> { double a = (u - .5) * 2 * 1.60; double[] c = row(r, v); double cs = Math.max(0, Math.cos(a)), top = c[1] * (v < .25 ? 1 : F); o[0] = x + .003 + Math.sin(a) * (c[2] + .004) * F; o[1] = .012 + (top - .012) * Math.pow(cs, .62); o[2] = c[3] * F - .040 * F * (1 - cs) * (1 - v * .6); o[3] = u; o[4] = v; });
        if (q >= 3) { s.group(.0050, METAL); if (k == 3 || k == 4) d.wing("shinL", x + f.an() + .018, .130, -.030, 1.1, .35, 1.25, 3 + q - 3, .090, .0085, METAL, own ? 0 : 2, TONE[k]); else if (k == 7) { s.group(.0054, GLOW); flame("shinL", x + f.an() + .016, .118, -.026, .012, .060); } else if (k >= 5) { limb("shinL", tone(), x + f.an() + .012, .120, -.030, .034, .040, -.020, .009, .0014); } }
    }

    // ------------------------------------------------------------------ the helmet
    void head() {
        double Y1 = f.hdY() + f.hY() + .030 * f.k(), Y0 = f.hdY() - f.hY() * 1.10, yc = f.hdY() + .012, X = f.hX() + .020, Z = f.hZ() + .024, z = f.hdZ(); double[] in = {0, f.hdY(), z}; String[] hb = {"head"};
        At shell = (a, v, o) -> { double y = Y1 + (Y0 - Y1) * v, e = y > yc ? Math.sqrt(Math.max(0, 1 - Math.pow((y - yc) / (Y1 - yc), 2))) : 1, low = ss(0, 1, (yc - y) / (yc - Y0)), cs = Math.cos(a), sn = Math.sin(a), rx = X * (y > yc ? e : 1 - .13 * low), rz = Z * (y > yc ? e : 1), nose = cs > 0 ? .013 * Math.pow(cs, 10) * ss(.15, .45, v) * (1 - .3 * low) : .024 * Math.pow(-cs, 2) * ss(.72, 1, v); o[0] = rx * pw(sn, .96); o[1] = y - (cs > 0 ? .012 * Math.pow(cs, 4) * low : .014 * low * -cs); o[2] = z + pw(cs, .94) * (rz + nose) - (cs > 0 ? .010 * low * (1 - cs) : 0); };
        bend("helm", 22, 30, in, .007, hb, one(1), true, (u, w, o) -> { double v = .004 + .996 * (w * .55 + w * w * .45); shell.at(u * PI * .52, v, o); o[3] = u; o[4] = v; });
        bend("nape", 14, 24, in, .007, hb, one(1), true, (u, w, o) -> { double v = .004 + .996 * (w * .55 + w * w * .45); shell.at(PI - u * PI * .49, v, o); o[0] *= .996; o[3] = u; o[4] = v; });
        /* mail between helmet and collar, so that no bare neck shows */ double lo = sh + .030 * n, hi = f.hdY() - f.hY() * .62, bk = f.hdZ() * .5; bend("mail", 28, 8, new double[]{0, nk, bk}, .004, new String[]{"head", "chest"}, (x, y, v) -> { double c = ss(.15, .90, v); return new double[]{1 - c, c}; }, false, (u, v, o) -> { double a = (u - .5) * 2 * PI, R = (.078 - .018 * ss(0, .6, v)) * Math.max(1, f.hX() / .098 * .9); o[0] = Math.sin(a) * R; o[1] = hi + (lo - hi) * v; o[2] = Math.cos(a) * R * .96 + bk; o[3] = Math.abs(((u * 6) % 2) - 1); o[4] = .1 + .8 * v; });
        if (q >= 1) crest(Y1, yc, X, Z, z); if (q >= 3) s.group(.0048, GLOW).ball("head", 0, f.hdY() + f.hY() * .50, z + Z + .008, .011, .016, .008, 0xffffff, .002).tint(3).glow(1);
    }
    private void horn(int mat, int col, int tip, double glow, double... p) { /* x, y, z, radius of every joint */ s.group(.0062, mat); int c = p.length / 4 - 1; for (int i = 0; i < c; i++) { double t = i / (double) Math.max(1, c - 1); s.cone("head", p[i * 4], p[i * 4 + 1], p[i * 4 + 2], p[i * 4 + 4], p[i * 4 + 5], p[i * 4 + 6], p[i * 4 + 3], p[i * 4 + 7], Dress.mixed(col, tip, t), .008).tint(own ? 0 : 1); if (t > .55 && glow > 0) s.mat(GLOW).glow(glow * t); s.mirror(); } }
    private void crest(double top, double yc, double X, double Z, double z) {
        double m = f.k() * f.hX() / .098, g = .85 + .08 * q, x = X * .84, y = yc + (top - yc) * .42; switch (k) {
            case 0 -> { double[][] p = {{0, 0, 0, .050, .085, -.020, .013, .011}, {.050, .085, -.020, .105, .150, -.020, .011, .008}, {.105, .150, -.020, .110, .235, .000, .008, .002}, {.050, .085, -.020, .035, .165, .010, .008, .002}, {.105, .150, -.020, .175, .190, -.040, .007, .002}, {.078, .118, -.020, .130, .115, .020, .007, .002}}; s.group(.0056, WOOD); for (double[] a : p) s.cone("head", x * .86 + a[0] * m * g, y + a[1] * m * g, z + a[2] * m * g, x * .86 + a[3] * m * g, y + a[4] * m * g, z + a[5] * m * g, a[6] * m, a[7] * m, own ? 0x9a7448 : 0xffffff, .006).tint(tint).mirror(); }
            case 1 -> { horn(STONE, own ? 0x9c9c94 : 0xffffff, own ? 0xc4c0b0 : 0xffffff, 0, x * .92, y - .02, z + .050, .017 * m, x * 1.20, y + .005, z + .060, .014 * m, x * 1.28, y + .055 * g, z + .050, .009 * m, x * 1.16, y + .100 * g, z + .040, .002); }
            case 2 -> { if (q >= 2) plume(own ? 0x8a2430 : 0xffffff, top, z); }
            case 3 -> { s.group(.0052, METAL); d.wing("head", X + .004, y - .010, z + .010, .70, .75, 1.40, 4, .105 * m * g, .0115, METAL, own ? 0 : 2, TONE[3]); if (q >= 2) plume(own ? 0xa02436 : 0xffffff, top, z); if (q >= 3) crown(top, z, .040 * m); }
            case 4 -> { s.group(.0054, GLOSS); int c = own ? 0xf0f6ff : 0xffffff; for (int i = 0; i < 3; i++) s.cone("head", X * (.98 - .02 * i), y - .012 + .020 * i, z + .012 - .026 * i, X + .040 * m * g - .008 * i, y + (.060 + .022 * i) * m * g, z - .030 - .034 * i, .013 * m, .0016, c, .004).tint(tint).mirror(); s.cone("head", 0, top - .010, z + .02, 0, top + .040 * g, z - .012, .016 * m, .002, c, .006).tint(tint); }
            case 5 -> horn(METAL, own ? 0x4a4458 : 0xffffff, own ? 0x9a6ae0 : 0xffffff, own ? .75 : 0, x * .84, y, z + .020, .022 * m, x * 1.36, y + .012, z + .016, .020 * m, x * 1.86, y + .055 * g, z + .010, .016 * m, x * 1.92, y + .115 * g, z + .012, .010 * m, x * 1.66, y + .175 * g, z + .020, .002);
            case 6 -> { s.group(.0054, GLOSS); for (int i = 0; i < 7; i++) { double a = -1.35 + i * .45, h = (i == 3 ? .105 : i % 2 == 0 ? .070 : .048) * g; s.cone("head", Math.sin(a) * X * .74, y + .012, z + Math.cos(a) * Z * .74, Math.sin(a) * X * .96, y + .012 + h * m, z + Math.cos(a) * Z * .90, .012 * m, .0014, i % 2 == 0 ? 0xc8ecff : 0x8ccaf0, .004).tint(tint); if (q >= 3) s.glow(.25); } }
            default -> { horn(STONE, own ? 0x40302c : 0xffffff, own ? 0xff8a28 : 0xffffff, own ? 1 : 0, x * .84, y, z + .020, .022 * m, x * 1.40, y + .005, z + .016, .020 * m, x * 1.84, y + .055 * g, z + .010, .016 * m, x * 1.86, y + .125 * g, z + .010, .009 * m, x * 1.62, y + .185 * g, z + .016, .002); if (q >= 2) { s.group(.0056, GLOW); for (int i = 0; i < 4; i++) { double zz = z + .045 - i * .035; double h = (.050 + .012 * (i % 2)) * g; s.cone("head", 0, top - .020 - i * i * .003, zz, 0, top + h * .5, zz - .010, .015, .012, 0xffc850, .006).glow(.9).cone("head", 0, top + h * .5, zz - .010, 0, top + h, zz - .026, .012, .0016, 0xff7a20, .006).glow(.8); } } }
        }
    }
    private void plume(int col, double top, double z) { s.group(.0066, HAIR); for (int i = 0; i < 10; i++) { double t = i / 9.0, a = -.35 + t * 2.0, R = .118 * f.k(), y = top - .118 * f.k(); s.cone("head", 0, y + Math.cos(a) * R, z - Math.sin(a) * R, 0, y + Math.cos(a + .10) * (R + .055 - .012 * t), z - Math.sin(a + .16) * (R + .060), .015, .010, col, .010).tint(own ? 0 : 3).cone("head", 0, y + Math.cos(a + .10) * (R + .055 - .012 * t), z - Math.sin(a + .16) * (R + .060), 0, y + Math.cos(a + .42) * (R + .060 - .02 * t), z - Math.sin(a + .42) * (R + .080), .010, .002, col, .010).tint(own ? 0 : 3); } }
    private void crown(double top, double z, double R) { s.group(.0050, METAL).ring("head", 0, top - .006, z, R, .006, 1, tone(), .002).tint(own ? 0 : 2); for (int i = 0; i < 7; i++) { double a = i * 2 * PI / 7; s.cone("head", Math.sin(a) * R, top - .004, z + Math.cos(a) * R, Math.sin(a) * R * 1.18, top + .034, z + Math.cos(a) * R * 1.18, .0075, .003, tone(), .002).tint(own ? 0 : 2).ball("head", Math.sin(a) * R * 1.18, top + .036, z + Math.cos(a) * R * 1.18, .0052, .0052, .0052, 0xffffff, .001).mat(GLOW).tint(3).glow(.7); } }
}
