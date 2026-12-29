package hp;

import static engine.anim.Sculpt.*;

import engine.anim.*;

/**
 * The body underneath everything else: skin with muscles, and underwear that never comes off. Drawn up once in the measures of the hero and fitted to other
 * bodies by moving joints, hips, waist, chest and shoulders to where they have them. The hero has a body from Tripo (res/bodies, see own); what is drawn up here says which part of it is what. Sizes of single muscles are not sculpted here, they come from the flesh bones (see Person.shape).
 */
final class Bare {
    static final String[] UNDERWEAR = {"Shorts and vest", "Trunks", "Long johns", "Linen wraps", "Bathing suit"};
    static final int[] COLORS = {0xe8e0cc, 0x4a5a70, 0x8a3038, 0x2f7a6a, 0x3a3440, 0xc89a48, 0x7a5a8a, 0xd88a8a};
    private static final int W = 0xffffff, DIM = 0xc8c8c8;

    private final Dress.Fit f; private final Biped b; private final Sculpt s; private final Rig rig; private final double sh, arm; private final boolean man;
    private Bare(Dress.Fit f, boolean female) { this.f = f; b = f.b(); rig = b.rig(); s = new Sculpt(rig); sh = b.leg + b.torso; arm = b.arm; man = !female; }
    private Cast.Model done() { Cast.Model m = new Cast.Model(); m.rig = rig; m.s = s; m.height = 1.74; return m; }

    // ------------------------------------------------------------ from the hero's measures to those of this body
    private static final double[] Y = {-.1, .02, .085, .4815, .90, .985, 1.13, 1.285, 1.385, 1.48, 1.8};
    private double[] ys, ws, ds;
    private void measure() {
        Dress.Fit h = Dress.HERO; double foot = f.k(), t = f.th() / h.th(), c = f.ca() / h.ca();
        ys = new double[]{-.1, .02, .085, b.leg * .535, b.leg, f.hy(), f.wy(), f.cy(), sh, sh + b.neck, sh + b.neck + .32};
        ws = new double[]{foot, foot, f.an() / h.an(), f.kn() / h.kn(), t, f.hx() / h.hx(), f.wx() / h.wx(), f.cx() / h.cx(), b.shoulder / .165, 1, 1};
        ds = new double[]{foot, foot, f.an() / h.an(), f.kn() / h.kn(), t, f.hz() / h.hz(), f.wz() / h.wz(), f.cz() / h.cz(), f.cz() / h.cz(), 1, 1};
    }
    private static double at(double[] v, double y) { int i = 0; while (i < Y.length - 2 && y > Y[i + 1]) i++; double t = (y - Y[i]) / (Y[i + 1] - Y[i]); return v[i] + (v[i + 1] - v[i]) * t; }
    /** Where a point of the hero lies on this body, and how much wider, higher and deeper things are there. */
    private double[] map(double x, double y, double z, boolean limb) {
        if (ys == null) measure(); double w = at(ws, y), d = at(ds, y), X;
        if (limb) { double c = .085 + .010 * Math.max(0, Math.min(1, (.90 - y) / .42)), m = b.hipW + (c - .085); X = m + (Math.abs(x) - c) * w; } else X = Math.abs(x) * w;
        double u = (at(ys, y + .02) - at(ys, y - .02)) / .04; return new double[]{X * Math.signum(x), at(ys, y), z * d, w, u, d};
    }
    private static boolean limb(String n) { return n.startsWith("leg") || n.startsWith("shin") || n.startsWith("foot"); }
    private Bare ball(String n, double x, double y, double z, double rx, double ry, double rz, double k) { double[] p = map(x, y, z, limb(n)); s.ball(n, p[0], p[1], p[2], rx * p[3], ry * p[4], rz * p[5], W, k); return this; }
    private Bare cone(String n, double x, double y, double z, double X, double Yy, double Z, double r0, double r1, double k) { double[] p = map(x, y, z, limb(n)), q = map(X, Yy, Z, limb(n)); s.cone(n, p[0], p[1], p[2], q[0], q[1], q[2], r0 * (p[3] + p[5]) / 2, r1 * (q[3] + q[5]) / 2, W, k); return this; }
    private Bare both() { s.mirror(); return this; }
    /** Turns the last volume. */ private Bare turn(double x, double y, double z) { s.turn(x, y, z); return this; }
    /** Something along the arm: t runs from the shoulder (0) over the elbow (1) to the wrist (2), out points away from the body, z forward. */
    private Bare limb(double t0, double o0, double z0, double t1, double o1, double z1, double r0, double r1, double k) {
        double g = t0 < 1 ? f.ua() / .043 : f.fa() / .037, a = arm / 2; String n = t0 < 1 ? "armL" : "foreL";
        s.cone(n, b.shoulder + a * t0 * .5 + o0 * g * .866, sh - a * t0 * .866 + o0 * g * .5, z0 * g, b.shoulder + a * t1 * .5 + o1 * g * .866, sh - a * t1 * .866 + o1 * g * .5, z1 * g, r0 * g, r1 * g, W, k).mirror(); return this;
    }

    /** The bare skin of a hero as a volume, for clothes that have to follow its bones. */ static Sculpt.Group skin(Dress.Fit f, boolean man) { Bare k = new Bare(f, !man); k.s.group(.01, SKIN).blend(.033).sides(); k.skin(0, .085, true); k.own(0); return k.s.current(); }
    /** Lays the surface of the finished body, g metres further out, over what was drawn up last. Neck and wrists stay as they are, head and hands grow out of them. */
    private void own(double g) { own(g, false); }
    /** trunk: without the arms, for what has no sleeves. */
    private void own(double g, boolean trunk) {
        Body o = f == Dress.HERO ? Body.of(man ? "man" : "woman") : null; if (g > 0) { Bare k = new Bare(f, !man); k.s.group(.01, SKIN).blend(.033).sides(); k.skin(0, .085, true); k.own(0); s.like(k.s.current()); } if (o == null) return; double ex = arm * .5, ey = -arm * .866;
        s.given(o, g, (x, y, z) -> { double t = ((Math.abs(x) - b.shoulder) * ex + (y - sh) * ey) / (arm * arm), n = 1 - ease(1.478, 1.492, y) * (1 - ease(.085, .125, Math.abs(x))); return trunk ? n * (1 - ease(.130, .157, Math.abs(x)) * ease(1.16, 1.24, y)) : Math.min(n, 1 - ease(.80, .95, t) * ease(.20, .26, Math.abs(x))); });
    }
    private static double ease(double a, double b, double v) { double t = Math.max(0, Math.min(1, (v - a) / (b - a))); return t * t * (3 - 2 * t); }

    // ------------------------------------------------------------ skin
    /** The bare body. Skin takes tint 1, the smallest underwear, which is always there, tint 2. head: with head and hands, for whoever has none yet. */
    static Cast.Model body(Dress.Fit fit, boolean female, int ears, boolean head) {
        Bare d = new Bare(fit, female); Sculpt s = d.s; boolean man = d.man, hero = fit == Dress.HERO; s.stump = 0xb83a44; double cell = hero ? .0058 : .0088;
        if (head) { Dress.head(s, ears, 1, 1, 0, man); s.group(.0036, SKIN).blend(.012); Fingers.sculpt(s, d.b, 1, W, 0xffd4cc, .0238); s.every(1, 8); }
        /* one skin from the shoulders to the toes; under it the same body once more with all of its muscles */
        s.group(cell, SKIN).blend(.033).sides(); d.skin(0, .085, true); if (hero) s.cone("chest", 0, 1.40, -.014, 0, 1.480, -.026, .044, .032, W, .02).tint(1).throat(1.425, .080); d.own(0); s.fine(); d.torsoMuscles(); d.armMuscles(); d.foreMuscles(); d.thighMuscles(); d.shinMuscles();
        s.group(cell, CLOTH).blend(.033).sides(); d.brief(.0045); s.every(2, 1);
        if (!man) { s.group(cell, CLOTH).blend(.035); d.band(.0060, 1.232, 1.352); s.every(2, 1); }
        Cast.Model m = d.done(); m.set = head ? 1 : 0; return m;
    }
    /** The whole body, g thicker than it is, down to a height; every part in its own zone, in tint 1. */
    private void skin(double g, double low, boolean feet) { int n = s.count(); trunk(g); s.every(1, 1, n); n = s.count(); arms(g); s.every(1, 2, n); n = s.count(); fores(g); s.every(1, 3, n); n = s.count(); thighs(g); s.every(1, 4, n); if (low < .5) { n = s.count(); shins(g, low); s.every(1, 5, n); } if (feet) { n = s.count(); feet(); s.every(1, 6, n); } }
    /** Chest, waist and hips, g thicker than the skin. */
    private void trunk(double g) {
        ball("chest", 0, 1.285, 0, .126 + g, .112 + g, .083 + g, .04); cone("chest", .05, 1.372, -.006, .140, 1.368, -.002, .038 + g, .043 + g, .05).both();
        cone("chest", .020, 1.445, -.018, .105, 1.396, -.012, (man ? .024 : .015) + g, (man ? .028 : .018) + g, .04).both(); if (man) ball("chest", .054, 1.300, .036, .058 + g, .048 + g, .042 + g, .04).both();
        ball("spine", 0, 1.13, 0, .098 + g, .115 + g, .071 + g, .07); ball("hips", 0, .985, -.002, .112 + g, .080 + g, .078 + g, .07); ball("hips", .054, .945, -.030, .058 + g, .064 + g, .052 + g, .03).both();
    }
    private void arms(double g) { limb(0, 0, 0, 1, 0, 0, .0420 + g, .0335 + g, .03); limb(.03, .006, 0, .26, .005, 0, .0480 + g, .0420 + g, .05); limb(.40, 0, .007, .68, 0, .006, .0375 + g, .0350 + g, .03); limb(.34, 0, -.008, .64, 0, -.007, .0390 + g, .0345 + g, .03); }
    private void fores(double g) { limb(1, 0, 0, 1.98, 0, 0, .0335 + g, .0235 + g, .03); limb(1.14, .004, .003, 1.44, .002, .002, .0365 + g, .0300 + g, .04); }
    private void thighs(double g) { cone("legL", .080, .915, -.004, .094, .50, .010, .070 + g, .0420 + g, .05).both(); cone("legL", .090, .82, .010, .096, .62, .014, .061 + g, .0480 + g, .05).both(); cone("legL", .086, .80, -.016, .093, .60, -.006, .052 + g, .0410 + g, .05).both(); }
    private void shins(double g, double low) { ball("shinL", .094, .492, .016, .0405 + g, .046, .0400 + g, .05).both(); cone("shinL", .095, .47, .008, .100, .10, -.022, .0400 + g, .0280 + g, .04).both(); ball("shinL", .098, .372, -.018, .0440 + g, .088 + g, .0400 + g, .05).both(); }
    private void feet() { cone("footL", .100, .062, -.030, .104, .034, .078, .034, .028, .02).both(); ball("footL", .106, .028, .092, .036, .024, .034, .02).both(); for (int i = 0; i < 5; i++) { double x = .083 + i * .0125, z = .120 - i * i * .0016, r = i == 0 ? .0118 : .0088 - i * .0004; ball("footL", x, .017, z, r, r * .9, r * 1.35, .006).both(); } ball("footL", .101, .045, -.045, .029, .032, .026, .02).both(); s.box("footL", 0, -.03, 0, 1, .034, 1, .002, W, 0).hole(); }

    // ------------------------------------------------------------ muscles: only the light on them is drawn, as strongly as the body is trained
    private void torsoMuscles() {
        if (man) { ball("chest", .060, 1.306, .044, .062, .047, .039, .009).turn(0, 0, -.22).both(); ball("chest", .094, 1.330, .030, .044, .034, .038, .012).both(); }
        cone("chest", .014, 1.392, .058, .135, 1.398, .020, .0085, .0075, .006).both();
        for (int i = 0; i < 3; i++) ball(i == 0 ? "chest" : "spine", .0285, 1.192 - i * .052, .050 + (i == 0 ? .005 : .001), .0310, .0290, .0250, .010).both();
        ball("spine", .026, 1.026, .046, .028, .050, .029, .010).both(); ball("spine", .076, 1.105, .024, .030, .074, .046, .012).turn(0, 0, .18).both();
        for (int i = 0; i < 3; i++) cone("chest", .112 - i * .004, 1.250 - i * .030, .008, .088 - i * .002, 1.232 - i * .030, .046, .0140, .0120, .010).both();
        ball("chest", .084, 1.222, -.040, .050, .104, .046, .008).turn(0, 0, .16).both(); ball("chest", .046, 1.338, -.062, .050, .056, .028, .007).both(); ball("chest", .082, 1.302, -.058, .034, .044, .028, .006).both();
        cone("spine", .025, 1.200, -.056, .023, 1.020, -.056, .024, .023, .004).both(); ball("hips", .056, .945, -.040, .056, .060, .050, .006).both(); cone("hips", .108, 1.010, .020, .070, .930, .062, .012, .010, .005).both();
    }
    private void armMuscles() {
        limb(.02, .010, .020, .40, .006, .012, .036, .016, .005); limb(.02, .016, -.002, .46, .010, .0, .040, .014, .005); limb(.02, .010, -.022, .40, .006, -.014, .036, .016, .010);
        limb(.36, -.004, .017, .84, -.002, .014, .0265, .020, .005); limb(.30, .010, -.018, .74, .009, -.016, .0235, .017, .005); limb(.36, -.010, -.018, .76, -.008, -.015, .0215, .016, .005);
    }
    private void foreMuscles() { limb(1.0, .012, .016, 1.50, .006, .012, .0205, .013, .004); limb(1.04, -.010, .012, 1.56, -.006, .008, .0215, .013, .004); limb(1.06, .008, -.014, 1.60, .004, -.009, .0225, .012, .004); }
    private void thighMuscles() {
        cone("legL", .086, .860, .034, .094, .600, .034, .034, .026, .006).both(); cone("legL", .118, .800, .014, .114, .570, .018, .036, .024, .006).both(); cone("legL", .064, .700, .024, .076, .555, .026, .026, .024, .006).both();
        cone("legL", .076, .820, -.032, .082, .560, -.022, .034, .020, .006).both(); cone("legL", .106, .810, -.032, .108, .560, -.020, .034, .020, .006).both(); cone("legL", .048, .860, .004, .070, .660, .004, .036, .022, .008).both(); ball("legL", .094, .508, .044, .022, .026, .014, .006).both();
    }
    private void shinMuscles() { ball("shinL", .080, .378, -.030, .025, .076, .028, .005).both(); ball("shinL", .113, .388, -.028, .024, .070, .026, .005).both(); cone("shinL", .093, .450, .038, .099, .170, .008, .012, .009, .006).both(); cone("shinL", .118, .420, .012, .108, .200, -.004, .020, .012, .005).both(); cone("shinL", .099, .260, -.034, .100, .105, -.046, .012, .009, .006).both(); ball("shinL", .094, .490, .040, .021, .024, .016, .006).both(); }

    // ------------------------------------------------------------ underwear
    /** The smallest there is: it belongs to the body and cannot be taken off. */
    private void brief(double g) {
        ball("hips", 0, .985, -.002, .112 + g, .080 + g, .078 + g, .06); ball("hips", .054, .945, -.030, .058 + g, .064 + g, .052 + g, .03).both(); cone("legL", .080, .915, -.004, .083, .835, .0, .069 + g, .066 + g, .05).both(); cone("hips", 0, .915, 0, 0, .86, 0, .055, .040, .05); own(g);
        cut(1.030, true); cut(.845, false);
    }
    /** A band around the chest from y0 to y1, held by two straps. */
    private void band(double g, double y0, double y1) {
        ball("chest", 0, 1.285, 0, .126 + g, .112 + g, .083 + g, .04); cone("chest", .05, 1.372, -.006, .140, 1.366, -.002, .038 + g, .042 + g, .05).both(); ball("spine", 0, 1.13, 0, .098 + g, .115 + g, .071 + g, .07); own(g, true); cut(y0, false);
        /* neck and arms stay free, straps are left over the shoulders */
        double[] n = map(0, y1 + .060, .0, false); s.ball("chest", 0, n[1], .02 * n[5], .075 * n[3], .099 * n[4], .18 * n[5], W, 0).hole(); sleeves(.60); if(f==Dress.HERO) cut(1.418,true);
    }
    /** Cuts everything above (or below) a height. */
    private void cut(double y, boolean above) { double Yy = map(0, y, 0, false)[1]; s.box("hips", 0, Yy + (above ? 1 : -1), 0, 2, 1, 2, .001, W, 0).hole(); }
    private void sleeves(double w) { if (f == Dress.HERO) { /* one clean cut from the strap down to the armpit */ s.box("chest", .132 + .15, 1.292 + .25, 0, .15, .25, .30, .012, W, 0).hole().mirror(); /* and a rounder bite under the arm, so no flap stays there */ s.cone("chest", .196, 1.350, -.005, .300, 1.130, -.005, .070, .064, W, 0).hole().mirror(); return; } double x = b.shoulder * 1.02; double wide = f == Dress.HERO ? .078 : .068; s.ball("chest", x + .052, sh - .010, 0, wide * f.k(), .100, .14, W, 0).hole().mirror(); }
    /** Trims everything between two heights of the hero. */ private void trim(double y0, double y1) { s.band(map(0, y0, 0, false)[1], map(0, y1, 0, false)[1], 2); }
    /** Legs of cloth down to a height, wider at the hem by some. */
    private void trousers(double g, double low, double wide, double top, int mat, double cell) {
        s.group(cell, mat).blend(.033).sides(); ball("hips", 0, .985, -.002, .112 + g, .080 + g, .078 + g, .06); ball("spine", 0, 1.13, 0, .098 + g, .115 + g, .071 + g, .07); ball("hips", .054, .945, -.030, .058 + g, .064 + g, .052 + g, .03).both(); cone("hips", 0, .930, .012, 0, .855, .008, .062 + g * .5, .050, .05); s.every(1, 1); int n = s.count();
        double end = Math.max(low - .02, .50), t = (.915 - end) / .415; cone("legL", .080, .915, -.004, .080 + t * .014, end, -.004 + t * .014, .070 + g, .070 - t * .028 + g + wide, .05).both(); cone("legL", .090, .82, .010, .090 + (.82 - Math.max(end, .62)) * .03, Math.max(end, .62), .012, .061 + g, .048 + (Math.max(end, .62) - .62) * .065 + g + wide, .05).both(); cone("legL", .086, .80, -.016, .090, Math.max(end, .60), -.010, .052 + g, .041 + (Math.max(end, .60) - .60) * .055 + g + wide, .05).both(); s.every(1, 4, n); own(g);
        cut(top, true); cut(low, false); above = s.current();
    }
    private Sculpt.Group above;
    private double face(double y, double x) { return probe(above, x, y, 0, 0, 0, 1, .4); }
    /** A shirt without sleeves; deep is how low its neck reaches. */
    private void vest(double g, double low, double deep, int mat, double cell) { s.group(cell, mat).blend(.033).sides(); trunk(g); own(g, true); cut(low, false); double[] n = map(0, 1.470, 0, false); s.ball("chest", 0, n[1] + .01, .018 * n[5], .069 * n[3], (1.470 - deep) * n[4], .14 * n[5], W, 0).hole(); sleeves(.6); if(f==Dress.HERO) cut(1.429,true); s.every(1, 1); above = s.current(); }

    /** One of five kinds of underwear. Cloth in tint 1, seams and stripes in tint 2. */
    static Cast.Model underwear(Dress.Fit fit, boolean female, int style) {
        Bare d = new Bare(fit, female); Sculpt s = d.s; s.stump = -1; double c = fit == Dress.HERO ? .0058 : .0090, thin = c * .62;
        switch (style) {
            case 0 -> { d.vest(.0100, 1.000, 1.345, CLOTH, c); d.trousers(.0120, .690, .006, 1.045, CLOTH, c); d.trim(1.026, 1.060); d.trim(.680, .701); double x = .014, y = d.map(0, 1.024, 0, false)[1], z = d.face(y, x) + .003; s.group(thin, CLOTH).cone("hips", x, y, z, x + .010, y - .045, z + .006, .0032, .0028, W, .002).tint(2).zone(1).mirror(); }
            case 1 -> { d.trousers(.0080, .800, .001, 1.035, CLOTH, c); d.trim(1.010, 1.060); d.trim(.790, .809); if (female) { s.group(fit == Dress.HERO ? .0042 : c, CLOTH).blend(.033).sides(); d.band(.0090, 1.215, 1.356); s.every(1, 1); d.trim(1.205, 1.232); } }
            case 2 -> { s.group(c, KNIT).blend(.033).sides(); d.skin(.0100, .150, false); d.own(.0100); double[] n = d.map(0, 1.470, 0, false); s.ball("chest", 0, n[1] + .03, .010 * n[5], .056 * n[3], .078 * n[4], .10 * n[5], W, 0).hole(); d.cut(.150, false); d.trim(1.016, 1.040); d.trim(.140, .168); s.ball("foreL", d.b.shoulder + d.arm * .5, d.sh - d.arm * .866, 0, .046 * d.f.k(), .046 * d.f.k(), .046 * d.f.k(), W, 0).hole().mirror(); d.above = s.current();
                s.group(thin, BONE); for (int i = 0; i < 4; i++) { double y = d.map(0, 1.352 - i * .034, 0, false)[1]; s.ball("chest", 0, y, d.face(y, 0) + .001, .0068, .0068, .0042, W, .001).tint(2).zone(1); } }
            case 3 -> { d.trousers(.0080, .800, .001, 1.030, CLOTH, c); s.group(c, CLOTH).blend(.05); /* a cloth wound around the hips, one end hanging over the other */
                d.ball("hips", 0, .985, -.002, .126, .092, .094, .06); d.ball("spine", 0, 1.13, 0, .112, .118, .084, .07); d.ball("hips", .054, .945, -.034, .072, .070, .064, .04).both(); d.cone("legL", .080, .915, -.004, .092, .640, .004, .088, .098, .10).both(); s.every(1, 4); int m = s.count(); d.cone("hips", 0, .92, 0, 0, .64, 0, .086, .104, .10); s.every(1, 4, m); d.cut(.655, false); d.cut(1.045, true); d.trim(1.032, 1.060); d.trim(1.000, 1.014); d.trim(.645, .668); d.above = s.current();
                double x = d.map(.052, 0, 0, false)[0], y = d.map(0, 1.018, 0, false)[1], z = d.face(y, x) + .008; s.group(thin, CLOTH).ball("hips", x, y, z, .018, .015, .013, W, .004).tint(2).zone(1).sheet("legL", x, y, z - .002, x + .020, y - .150, z + .016, .012, .020, .0045, .003, W, .003).tint(2).zone(1).sheet("legL", x + .006, y, z - .004, x + .046, y - .115, z + .008, .011, .018, .0045, .003, W, .003).tint(2).zone(1);
                if (female) { s.group(c, CLOTH).blend(.033).sides(); d.band(.0095, 1.205, 1.340); s.every(1, 1); d.trim(1.216, 1.228); d.trim(1.244, 1.256); d.trim(1.272, 1.284); }
                else { s.group(thin, CLOTH); d.limb(1.52, 0, 0, 1.86, 0, 0, .0335, .0290, .004); s.every(2, 3); } }
            default -> { d.vest(.0100, 1.000, 1.375, CLOTH, c); for (int i = 0; i < 6; i++) d.trim(1.316 - i * .058, 1.340 - i * .058); Sculpt.Group v = s.current(); d.trousers(.0105, .660, .003, 1.045, CLOTH, c); for (int i = 0; i < 7; i++) d.trim(1.026 - i * .058, 1.050 - i * .058); d.above = v; s.group(thin, METAL); for (int i = 0; i < 3; i++) { double y = d.map(0, 1.362 - i * .029, 0, false)[1]; s.ball("chest", 0, y, d.face(y, 0) + .001, .0060, .0060, .0040, 0xe0b050, .001).zone(1); } }
        }
        return d.done();
    }
}
