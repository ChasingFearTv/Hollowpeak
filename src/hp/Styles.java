package hp;

import engine.anim.*;
import java.util.*;

/** The hairstyles and beards of everybody: how the hair is parted, combed, cut and tied. The hair itself is grown by engine.anim.Hair, root by root. */
final class Styles {
    /** Angle around the head (0 front, 180 back) and height of the hairline: forehead, temple, the point before the ear, above the ear, behind it, nape. */
    private static final double[] LINE = {0, 1.6655, 22, 1.6680, 42, 1.6700, 56, 1.6500, 66, 1.6180, 76, 1.5820, 83, 1.5900, 92, 1.6160, 104, 1.6060, 118, 1.5680, 138, 1.5320, 180, 1.5150};
    private static final String[] BONES = {"head", "hairA", "hairB", "hairC", "hairD", "lockAL", "lockBL", "lockCL", "lockAR", "lockBR", "lockCR"}; private static final int CROWN = 7, LOCKS = 9, FRINGE = 10, GOLD = 0xe0a83c, RED = 0xc42a34, JADE = 0x4fb08a;
    private final Sculpt s; private final Hair h; private final Sculpt.Group skull;
    private final boolean man;
    private Styles(Sculpt s, boolean man) {
        this.s = s; this.man = man; Sculpt k = new Sculpt(Cast.HERO.rig()); Dress.skull(k, 1.10, -.162, man); skull = k.current(); h = new Hair(s, skull, LINE, BONES, Styles::weigh, 5); if (man) { Sculpt w = new Sculpt(Cast.HERO.rig()); Dress.skull(w, 1.10, -.162, false); h.made = w.current(); }
        h.zone = r -> r.in > .060 ? CROWN : r.angle < 1.05 ? FRINGE : LOCKS;
    }
    /** Long hair hangs on bones of its own: down the back, and on each side of the neck. What grows in the middle of the face (beards) stays with the head. */
    private static void weigh(double x, double y, double z, double[] w) {
        double back = ss(-.055, -.105, z), side = (1 - back) * ss(.046, .066, Math.abs(x)); w[1] = ss(1.524, 1.445, y) * back; w[2] = ss(1.460, 1.385, y) * back; w[3] = ss(1.406, 1.340, y) * back; w[4] = ss(1.335, 1.265, y) * back;
        int l = x > 0 ? 5 : 8; for (int i = 5; i < 11; i++) w[i] = 0; w[l] = ss(1.544, 1.443, y) * side; w[l + 1] = ss(1.453, 1.389, y) * side; w[l + 2] = ss(1.397, 1.322, y) * side; w[0] = 1 - w[1] - w[l]; for (int i = 1; i < 4; i++) w[i] = Math.max(0, w[i] - w[i + 1]); w[l] -= w[l + 1]; w[l + 1] -= w[l + 2];
    }
    private static double ss(double a, double b, double v) { return Noise.ss(a, b, v); }
    /** The dark ground below the hair. It ends well behind the hairline, so only single hairs reach the edge. */
    private void under(double thick, double behind) { shell(Sculpt.HAIR, thick, behind, 0x8a8a8a); scalp(); s.group(.0056, Sculpt.HAIR); }
    /** Skin darkened by the hair that grows from it; it fades out towards the hairline. */
    private void scalp() { shell(Sculpt.STUBBLE, .0029, .0004, 0xffffff); }
    /** Follows the head exactly, in two parts: what a hat covers and what it does not. */
    private void shell(int mat, double by, double behind, int col) { Sculpt k = new Sculpt(Cast.HERO.rig()); Dress.skull(k, 1, 0, man); Sculpt.Group real = k.current(); s.group(.0048, mat).limit((x, y, z) -> Math.max(behind, .045) - h.in(x, y, z)).over("head", real, by * 1.1, 0, 1.612, 0, .106, .124, .150, col, 0).tint(1).zone(7); s.group(.0048, mat).limit((x, y, z) -> Math.max(behind - h.in(x, y, z), h.in(x, y, z) - .083)).over("head", real, by * 1.1 - .00075, 0, 1.612, 0, .106, .124, .150, col, 0).tint(1).zone(9); }

    // ---- ways to comb. Ears stand in the way of falling hair: it goes in front of them or behind.
    private static void ears(double[] p, Hair.Root r, double[] o) { double ax = Math.abs(p[0]); if (ax > .070 && p[1] > 1.545 && p[1] < 1.66) { double d = p[2] + .004, k = ss(.034, .012, Math.abs(d)) * ss(1.66, 1.63, p[1]); o[2] += (r.z > .012 ? 1 : -1) * 2.2 * k; o[0] += Math.signum(p[0]) * .3 * k; } }
    /** Falls to both sides of a parting at x0, a little towards the back. */
    private static Hair.Comb parted(double x0, double back) { return parted(x0, back, false); }
    private static Hair.Comb parted(double x0, double back, boolean tuck) { return (p, n, r, gone, o) -> { double sd = r.x + .006 * Math.sin(r.z * 90) < x0 ? -1 : 1, up = ss(.45, .95, n[1]); o[0] = sd * (.9 * up + .22 * ss(1.60, 1.66, p[1])); o[1] = -1; o[2] = -back * (p[1] > 1.56 ? 1 : .3); if (p[1] < 1.52) { o[0] = -Math.signum(p[0]) * .10; o[2] = p[2] < .02 ? -.10 : .05; } if (p[2] > .030 && p[1] > 1.52) { double ax = Math.abs(p[0]), q = ss(.088, .076, ax) * ss(1.700, 1.672, p[1]); o[0] += (sd * (2.3 - 15 * ax) - o[0]) * q; o[1] += (-.30 - 13 * ax - o[1]) * q; o[2] += (-.25 - o[2]) * q; } if (tuck) { double e = ss(1.560, 1.590, p[1]) * ss(1.668, 1.640, p[1]) * ss(-.050, -.020, p[2]); o[2] -= 3.2 * e; o[1] *= 1 - .45 * e; if (p[1] < 1.56) { o[2] -= .5 * ss(-.03, .03, p[2]); } } else ears(p, r, o); }; }
    /** Drawn together at one place; ends there. */
    private static Hair.Comb tied(double x, double y, double z) { return (p, n, r, gone, o) -> { double sx = x == 0 ? 0 : r.side * x, a = sx - p[0], b = y - p[1], c = z - p[2], l = Math.sqrt(a * a + b * b + c * c); if (l < .014) return; o[0] = a / l; o[1] = b / l + .25 * ss(.03, .0, r.in) * ss(1.2, .6, r.angle); o[2] = c / l; if (r.angle > 1.1 && r.angle < 1.9 && p[1] < 1.63 && gone < .03) o[1] += .5; }; }
    /** From the crown in all directions, the way short hair lies. */
    private static Hair.Comb whorl(double side) { return (p, n, r, gone, o) -> { double x = p[0] - .012, z = p[2] + .055, l = Math.sqrt(x * x + z * z) + 1e-6, up = ss(.3, .95, n[1]); o[0] = x / l * up + side * up * .8 + z / l * up * .35; o[1] = -.9; o[2] = z / l * up - x / l * up * .35; ears(p, r, o); }; }
    /** Straight to the back and down the neck. */
    private static Hair.Comb back() { return (p, n, r, gone, o) -> { double b = ss(-.02, -.09, p[2]); o[0] = p[0] * 1.5 * (1 - b); o[1] = -.10 - b; o[2] = -1 + b * .8; if (r.angle > .9 && r.angle < 1.7) o[1] += .25 * ss(.05, .0, gone); }; }
    private static boolean front(Hair.Root r, double deep) { return r.angle < .98 && r.in < deep + .012 * r.a && r.z > .02; }
    /** A fringe that falls over the forehead to the side and always ends above the eyes. */
    private void fringe(int n, int locks, double deep, double side, double end, double clump) {
        h.count = n; h.locks = locks; h.width = .0056; h.base = .0045; h.depth = .012; h.bend = .020; h.lift = .9; h.clump = clump; h.wave = 0; h.where = r -> front(r, deep) ? 1 : 0; h.zone = r -> FRINGE; h.length = r -> .125 - .15 * Math.max(0, .02 - r.in);
        h.comb = (p, n1, r, gone, o) -> { double low = end + .010 * Math.sin(r.x * 95 + 1) + .006 * r.b + .30 * Math.abs(p[0]) * (side == 0 ? .25 : .10) - (Math.abs(p[0]) > .062 ? .05 : 0); if (p[1] < low && p[2] > .03) return; o[0] = side * (.55 + .4 * ss(1.66, 1.63, p[1])) + p[0] * 5; o[1] = -1; o[2] = .85 * ss(1.655, 1.70, p[1]) + .10; }; h.cover();
    }
    private void plain() { h.width = .0062; h.base = .0035; h.depth = .011; h.bend = .016; h.lift = .35; h.clump = .55; h.wave = 0; h.curl = 0; h.stray = .06; h.where = r -> 1; h.zone = r -> r.in > .060 ? CROWN : r.angle < 1.05 ? FRINGE : LOCKS; }
    private static double[] c(double x, double y, double z, double r) { return new double[]{x, y, z, r}; }
    private static double[][] flip(double[][] a) { double[][] o = new double[a.length][]; for (int i = 0; i < a.length; i++) { o[i] = a[i].clone(); o[i][0] = -o[i][0]; } return o; }
    private void both(double[][] a, double n, double wide, double twist, int zone, boolean shape) { h.rope(a, n, wide, twist, .3, zone, shape); h.rope(flip(a), n, wide, -twist, .3, zone, shape); }
    /** Two locks that frame the face, in front of the ears. */
    private void sides(double low, double r) { both(new double[][]{c(.060, 1.672, .050, r * .5), c(.079, 1.630, .048, r), c(.084, 1.575, .046, r * .95), c(.085, 1.548, .049, r * .81), c(.081, (low + 1.548) / 2, .054, r * .55), c(.077, low, .052, 0)}, 4.8, .0031, .16, LOCKS, false); }
    private void tie(double x, double y, double z, double r, double tilt, int col) { s.group(.0034, Sculpt.CLOTH).ring("head", x, y, z, r, .0052, 1, col, .001).turn(tilt, 0, 0).tint(2).zone(9); }

    /** Where a beard grows: from the sideburns along the jaw to the chin, below the lips. deep: how far around from the middle (in degrees). */
    private static double jaw(double x, double y, double z, double deep) {
        double a = Math.toDegrees(Math.atan2(Math.abs(x), z + .005)); double[] L = {0, 1.5305, 10, 1.5335, 20, 1.5440, 36, 1.5530, 50, 1.5700, 62, 1.6020, 80, 1.6260}; int i = 0; while (i + 4 < L.length && a > L[i + 2]) i += 2; double t = Math.max(0, Math.min(1, (a - L[i]) / (L[i + 2] - L[i])));
        return Math.min(Math.min(L[i + 1] + (L[i + 3] - L[i + 1]) * t - y - .0012 * Math.sin(a * .9 + x * 40), (deep - a) * .0015), y - 1.488 - .026 * ss(20, 75, a));
    }
    /** Between the nose and the upper lip, running out past the corners of the mouth. */
    private static double lip(double x, double y, double z) { double ax = Math.abs(x), low = 1.5470 - 5.5 * ax * ax * (ax > .015 ? 1.6 : 1), up = 1.5605 - 7 * ax * ax; return z < .04 ? -1 : Math.min(Math.min(y - low, up - y), Math.min(.030 - ax, ax - .0006)); }
    static Cast.Model beard(int n, boolean man) {
        Dress d = new Dress(Dress.HERO); Sculpt s = d.s; s.about(0, 1.48, 0, 1.10, 0, -.014, 0); Styles t = new Styles(s, man); Hair h = t.h; h.zone = r -> LOCKS; s.group(.0056, Sculpt.HAIR);
        if (n != 5) { h.region = Styles::lip; t.shell(Sculpt.STUBBLE, .0017, .0004, 0xffffff); s.group(.0056, Sculpt.HAIR); h.count = n == 2 ? 200 : 330; h.locks = 16; h.width = .0034; h.base = .0030; h.low = .0016; h.depth = .10; h.bend = .012; h.lift = .5; h.clump = n == 1 ? .55 : .35; h.stray = .03; h.length = r -> n == 2 ? .010 : .013 + (n == 1 ? .55 : .30) * Math.abs(r.x); h.comb = (p, m, r, gone, o) -> { o[0] = r.side; o[1] = -.75 + (n == 1 && Math.abs(p[0]) > .030 ? 1.6 : 0); o[2] = Math.abs(p[0]) > .024 ? -.4 : 0; }; h.cover(); }
        if (n >= 2) {
            double deep = n == 5 ? 15 : 77; h.region = (x, y, z) -> jaw(x, y, z, deep); t.shell(Sculpt.STUBBLE, .0017, .0004, 0xffffff); if (n == 3 || n == 4) t.shell(Sculpt.HAIR, .0030, .006, 0x8a8a8a); s.group(.0056, Sculpt.HAIR);
            h.count = n == 2 ? 2600 : n == 5 ? 260 : 1500; h.locks = n == 2 ? 200 : n == 5 ? 14 : 80; h.width = n == 2 ? .0023 : .0050; h.base = .0026; h.low = .0016; h.depth = n == 2 ? .010 : .060; h.bend = .018; h.lift = n == 2 ? .5 : .9; h.clump = n == 2 ? .3 : .55; h.stray = .05; h.wave = n == 3 ? .0022 : 0; h.waves = .035;
            h.length = r -> { double front = ss(1.25, .15, r.angle); return n == 2 ? .008 + .006 * front : n == 5 ? .032 + .010 * r.b : (n == 3 ? .024 + .066 * front * (.8 + .4 * r.b) : .020 + .030 * front); };
            h.comb = n == 4 ? (p, m, r, gone, o) -> { double a = -p[0], b = 1.470 - p[1], c = .082 - p[2], l = Math.sqrt(a * a + b * b + c * c) + 1e-6; if (l < .012) return; o[0] = a / l; o[1] = b / l - .8; o[2] = c / l; } : (p, m, r, gone, o) -> { double under = ss(1.512, 1.492, p[1]); o[0] = -p[0] * (n == 2 ? 2 : 6); o[1] = -1; o[2] = r.angle > .5 ? .5 : .10 * under; }; h.cover();
            if (n == 5) h.rope(new double[][]{c(0, 1.502, .076, .010), c(0, 1.486, .083, .012), c(0, 1.466, .087, .008), c(.001, 1.446, .088, 0)}, 4, .0040, .1, .4, LOCKS, true);
            if (n == 3) h.rope(new double[][]{c(0, 1.505, .064, .020), c(0, 1.482, .076, .026), c(0, 1.450, .084, .019), c(.003, 1.412, .085, 0)}, 3.4, .0052, .06, .5, LOCKS, true);
            if (n == 4) { h.rope(new double[][]{c(0, 1.505, .064, .018), c(0, 1.484, .078, .020), c(0, 1.466, .084, .013)}, 3, .0046, .05, .2, LOCKS, true); h.braid(new double[][]{c(0, 1.472, .083, .014), c(0, 1.440, .088, .017), c(0, 1.400, .092, .015), c(0, 1.372, .093, .010)}, 3, 3.4, .0044, LOCKS).rope(new double[][]{c(0, 1.372, .093, .008), c(0, 1.356, .094, .009), c(0, 1.330, .094, 0)}, 4, .0040, .1, .5, LOCKS, true); s.group(.0034, Sculpt.METAL).ring("head", 0, 1.371, .093, .0088, .0040, 1, 0xd8a848, .001).tint(2).zone(LOCKS).ring("head", 0, 1.468, .084, .0120, .0036, 1, 0xd8a848, .001).tint(2).zone(LOCKS); }
        }
        s.about(0, 0, 0, 1, 0, 0, 0); return d.done(1.74);
    }

    static Cast.Model hair(int n, boolean man) {
        Dress d = new Dress(Dress.HERO); Sculpt s = d.s; s.about(0, 1.48, 0, 1.10, 0, -.014, 0); Styles t = new Styles(s, man); Hair h = t.h; Hair.Comb flow = whorl(0);
        switch (n) {
            case 0 -> { t.under(.0012, .009); h.length = r -> .24; h.comb = flow = tied(0, 1.640, -.118); h.where = r -> front(r, .020) ? 0 : 1; h.count = 2100; h.clump = .30; h.cover(); t.fringe(420, 15, .040, .75, 1.626, .72); t.sides(1.500, .0125); t.tie(0, 1.636, -.124, .0155, 1.15, 0xc89a48); h.rope(new double[][]{c(0, 1.640, -.110, .013), c(0, 1.640, -.140, .018), c(0, 1.590, -.178, .029), c(.004, 1.500, -.190, .030), c(0, 1.410, -.186, .019), c(.006, 1.335, -.176, 0)}, 4.5, .0062, .3, .5, LOCKS, true); }
            case 1 -> { t.under(.0012, .008); h.length = r -> .030 + .034 * ss(.02, .11, r.in); h.comb = flow = whorl(.25); h.where = r -> front(r, .018) ? 0 : 1; h.count = 1500; h.locks = 170; h.clump = .62; h.lift = .55; h.depth = .015; h.cover(); t.fringe(300, 17, .034, .45, 1.640, .78); }
            case 2 -> { t.under(.0012, .009); h.length = r -> .36 - .04 * r.b - (r.angle < 1.1 ? .05 : 0); h.comb = flow = parted(.016, .38, true); h.count = 2500; h.locks = 130; h.width = .0074; h.clump = .42; h.wave = .0045; h.waves = .115; h.base = .0045; h.depth = .014; h.cover(); h.wave = 0; t.sides(1.445, .0105); }
            case 3 -> { t.under(.0012, .009); h.length = r -> .20; h.comb = flow = tied(.082, 1.545, -.012); h.count = 2300; h.clump = .30; h.cover(); for (int e = -1; e <= 1; e += 2) h.braid(new double[][]{c(e * .078, 1.560, -.014, .018), c(e * .092, 1.500, .012, .021), c(e * .098, 1.420, .050, .020), c(e * .094, 1.345, .072, .015)}, 4, 3.6, .0050, LOCKS).rope(new double[][]{c(e * .094, 1.345, .072, .010), c(e * .094, 1.325, .076, .012), c(e * .094, 1.290, .078, 0)}, 4, .0045, .2, .6, LOCKS, true); s.group(.0034, Sculpt.CLOTH); for (int e = -1; e <= 1; e += 2) s.ring("head", e * .094, 1.343, .072, .0110, .0046, 1, 0xffffff, .001).tint(2).zone(9); }
            case 4 -> { t.under(.0012, .009); h.length = r -> .20; h.comb = flow = tied(0, 1.712, -.050); h.count = 2300; h.clump = .22; h.cover(); t.knot(0, 1.722, -.054, .032, 1); t.sides(1.530, .0072); }
            case 5 -> { t.under(.0012, .008); h.count = 1500; h.locks = 58; h.clump = .93; h.lift = 1.3; h.bend = .050; h.depth = .020; h.stray = .03; h.length = r -> .070 + .055 * ss(.02, .10, r.in); h.where = r -> front(r, .022) ? 0 : 1; h.comb = (p, m, r, gone, o) -> { double q = Math.max(0, r.in - .02) * 7; o[0] = m[0] * .9; o[1] = .55 * q * (r.angle < 2 ? 1 : .4) - .35 * (1 - q) - gone * 3; o[2] = m[2] * .4 - .95; }; flow = whorl(0); h.cover(); t.fringe(380, 11, .040, .30, 1.624, .92); }
            case 6 -> { t.under(.0012, .009); h.length = r -> .30; Hair.Comb a = parted(-.020, .10); flow = a; h.comb = (p, m, r, gone, o) -> { if (p[1] < 1.492 + .006 * r.b) return; a.at(p, m, r, gone, o); if (p[1] < 1.535) { o[0] = -Math.signum(p[0]) * .8; o[2] = p[2] < 0 ? .5 : -.2; } }; h.count = 1900; h.locks = 85; h.clump = .30; h.depth = .019; h.base = .006; h.width = .0070; h.cover(); }
            case 7 -> { t.under(.0012, .008); h.length = r -> .115 + .03 * r.b; h.comb = flow = back(); h.count = 1700; h.locks = 85; h.clump = .42; h.lift = 1.0; h.bend = .026; h.depth = .013; h.cover(); }
            case 8 -> { t.under(.0060, .012); h.length = r -> .060 + .045 * r.b; h.comb = flow = whorl(0); h.count = 1700; h.locks = 200; h.clump = .72; h.wave = .0085; h.waves = .034; h.curl = 1; h.base = .010; h.depth = .024; h.lift = 1.4; h.bend = .035; h.width = .0050; h.cover(); }
            case 9 -> { t.under(.0012, .009); h.length = r -> .24; h.comb = flow = tied(0, 1.600, -.112); h.where = r -> front(r, .018) ? 0 : 1; h.count = 2100; h.clump = .28; h.cover(); t.fringe(330, 13, .036, -.70, 1.632, .70); t.sides(1.520, .0095); h.braid(new double[][]{c(0, 1.612, -.112, .022), c(0, 1.555, -.158, .030), c(0, 1.440, -.182, .030), c(0, 1.320, -.184, .026), c(0, 1.215, -.180, .018)}, 6, 3.6, .0058, LOCKS).rope(new double[][]{c(0, 1.215, -.180, .012), c(0, 1.190, -.180, .016), c(0, 1.135, -.176, 0)}, 4, .0050, .2, .7, LOCKS, true); s.group(.0036, Sculpt.CLOTH).ring("hairD", 0, 1.213, -.180, .0150, .0056, 1, 0xffffff, .001).tint(2).zone(9); }
            case 10 -> { h.count = 700; h.locks = 26; h.where = r -> Math.abs(r.x) < .023 && r.in > .002 ? 1 : 0; h.length = r -> .085 + .030 * ss(1.2, .3, Math.abs(r.angle - 1.2)) ; h.clump = .80; h.lift = 3; h.bend = .09; h.depth = .004; h.width = .0066; h.comb = (p, m, r, gone, o) -> { o[0] = -p[0] * 9; o[1] = r.y - 1.60 > 0 ? 1 : .1; o[2] = -.55 - gone * 5; }; h.cover(); t.plain(); h.where = r -> Math.abs(r.x) < .021 ? 0 : 1; flow = whorl(0); t.stubble(900, .009, flow); }
            case 11 -> { flow = whorl(0); t.stubble(1100, .008, flow); }
            case 12 -> { t.under(.0012, .009); h.length = r -> .20; h.comb = flow = tied(.052, 1.694, -.036); h.count = 2300; h.clump = .22; h.cover(); t.fringe(240, 9, .020, 0, 1.636, .75); for (int e = -1; e <= 1; e += 2) { double x = e * .052; double[][] ring = new double[11][]; for (int i = 0; i < 11; i++) { double a = -1.9 + i * .628; ring[i] = c(x + e * (.010 + .010 * Math.sin(a)), 1.734 + Math.sin(a) * .036, -.038 + Math.cos(a) * .034, .0135); } h.tuft = .06; h.rope(ring, 4, .0048, .5, .1, CROWN, true); h.tuft = .15; }
                t.sides(1.470, .0085); s.group(.0036, Sculpt.CLOTH); for (int e = -1; e <= 1; e += 2) s.ring("head", e * .054, 1.699, -.037, .0180, .0062, 1, RED, .002).turn(0, 0, -e * .6).zone(7).ball("head", e * .070, 1.698, -.014, .013, .010, .006, RED, .003).zone(7).sheet("head", e * .074, 1.693, -.010, e * .114, 1.590, .004, .006, .009, .0022, .003, RED, .002).zone(7).ball("head", e * .070, 1.698, -.007, .0052, .0052, .0052, GOLD, .001).mat(Sculpt.METAL).zone(7); }
            case 13 -> { t.under(.0012, .009); h.length = r -> .20; h.comb = flow = tied(0, 1.708, -.056); h.count = 2900; h.width = .0049; h.locks = 185; h.clump = .35; h.stray = .028; h.cover(); t.knot(0, 1.722, -.058, .042, 1); t.knot(.008, 1.768, -.056, .023, .8); t.sides(1.535, .0043);
                s.group(.0034, Sculpt.METAL).ring("head", 0, 1.712, -.056, .036, .0042, 1, GOLD, .001).zone(7).cone("head", -.090, 1.742, -.050, .094, 1.760, -.056, .0030, .0030, GOLD, .001).zone(7).ball("head", -.094, 1.742, -.050, .0088, .0088, .0088, RED, .001).mat(Sculpt.GLOSS).zone(7).ball("head", .098, 1.761, -.056, .0088, .0088, .0088, RED, .001).mat(Sculpt.GLOSS).zone(7); for (int i = 0; i < 6; i++) s.ball("head", -.094, 1.726 - i * .0125, -.048, .0040, .0048, .0040, i % 2 == 0 ? GOLD : JADE, .001).mat(i % 2 == 0 ? Sculpt.METAL : Sculpt.GLOSS).zone(7); Dress.flower(s, .058, 1.716, .034, .7, .75, .55, .021, 0xf2a0b0, GOLD); Dress.flower(s, .078, 1.694, .016, .9, .5, .3, .014, 0xf8d0d8, GOLD); }
            /* smooth and straight, cut level over the brows and beside the cheeks */
            case 15 -> { t.under(.0012, .009); h.length = r -> .42 - (r.angle < 1.1 ? .05 : 0); h.comb = flow = parted(0, .34, true); h.count = 2700; h.locks = 170; h.width = .0070; h.clump = .30; h.base = .0045; h.depth = .012; h.stray = .02; h.cover(); t.fringe(560, 46, .036, 0, 1.622, .30); t.sides(1.492, .0125); }
            /* one side long, the other shaved */
            case 16 -> { t.scalp(); h.where = r -> r.x < .034 ? 1 : 0; h.length = r -> .30 - .03 * r.b; h.comb = flow = parted(.036, .22, true); h.count = 2100; h.locks = 110; h.width = .0074; h.clump = .46; h.wave = .0040; h.waves = .12; h.base = .0050; h.depth = .016; h.lift = .6; h.cover(); h.where = r -> r.x >= .030 ? 1 : 0; h.count = 900; h.length = r -> .007; h.lift = .4; h.depth = .006; h.wave = 0; h.comb = whorl(0); h.cover(); h.where = r -> 1; }
            /* modelled in Tripo */
            case 17 -> { t.under(.0012, .009); flow = parted(0, .30); h.laid("long"); }
            case 18 -> { t.under(.0012, .008); flow = whorl(.25); h.laid("short"); }
            case 19 -> { t.under(.0012, .009); flow = back(); h.laid("braid"); }
            case 20 -> { t.under(.0012, .009); flow = whorl(.5); h.laid("emo"); }
            case 21 -> { t.scalp(); flow = whorl(0); h.laid("mullet"); h.where = r -> r.angle > .70 && r.angle < 2.0 && r.in < .075 ? 1 : 0; h.count = 1500; h.length = r -> .007; h.lift = .4; h.depth = .006; h.comb = flow; h.cover(); h.where = r -> 1; }
            case 22 -> {
                t.under(.0014, .010); h.comb = flow = parted(-.019, .41, true);
                h.length = r -> .345 - .064 * r.b - (r.angle < 1.16 ? .066 : 0);
                h.count = 3150; h.locks = 104; h.width = .0062; h.clump = .57;
                h.wave = .009; h.waves = .106; h.base = .005; h.depth = .017;
                h.stray = .035; h.lift = .54; h.cover(); h.wave = 0; t.fringe(540,31,.051,.93,1.637,.58); t.sides(1.420,.006);
            }
            case 23 -> {
                t.under(.0013,.008); h.comb = flow = whorl(.67);
                h.length = r -> .026 + .098 * ss(.025,.132,r.in);
                h.count = 2650; h.locks = 150; h.width = .0056; h.clump = .53;
                h.wave = .003; h.waves = .080; h.depth = .017; h.lift = .70;
                h.stray = .034; h.cover(); h.wave = 0; t.fringe(410,21,.046,.82,1.630,.68);
            }
            default -> { t.under(.0012, .009); Hair.Comb fall = parted(0, .30), up = tied(0, 1.676, -.088); flow = fall; h.length = r -> r.in > .058 || r.angle < 1.0 ? .16 : .42 - .03 * r.b; h.comb = flow = (p, m, r, gone, o) -> { if (r.in > .058 || r.angle < 1.0) up.at(p, m, r, gone, o); else fall.at(p, m, r, gone, o); }; h.count = 2300; h.locks = 80; h.width = .0072; h.clump = .34; h.wave = .0030; h.waves = .15; h.depth = .010; h.cover(); t.knot(0, 1.682, -.092, .027, 1); h.rope(new double[][]{c(0, 1.672, -.104, .018), c(0, 1.610, -.128, .034), c(0, 1.500, -.160, .040), c(0, 1.350, -.170, .036), c(0, 1.200, -.166, 0)}, 3.2, .0072, .1, .4, LOCKS, true); t.sides(1.360, .0100);
                s.group(.0034, Sculpt.METAL); for (int i = -3; i <= 3; i++) { double a = i * .30; s.cone("head", Math.sin(a) * .066, 1.722 - Math.abs(i) * .003, -.030 - Math.cos(a) * .008, Math.sin(a) * .086, 1.760 - Math.abs(i) * .009, -.034, .0040, .0022, GOLD, .003).zone(7).ball("head", Math.sin(a) * .086, 1.762 - Math.abs(i) * .009, -.034, .0052, .0052, .0052, i % 2 == 0 ? JADE : GOLD, .001).mat(i % 2 == 0 ? Sculpt.GLOSS : Sculpt.METAL).zone(7); } for (int e = -1; e <= 1; e += 2) { Dress.flower(s, e * .080, 1.690, .026, e * .85, .45, .4, .018, 0xfff0f0, GOLD); for (int i = 0; i < 5; i++) s.ball("head", e * (.088 + i * .0012), 1.668 - i * .0125, .028, .0034, .0040, .0034, i % 2 == 0 ? JADE : GOLD, .001).mat(i % 2 == 0 ? Sculpt.GLOSS : Sculpt.METAL).zone(7); } }
        }
        if (n != 10 && n != 11 && n != 16 && n != 21) { t.plain(); h.comb = flow; h.width = .0036; h.stray = .025; h.edge(910, .024, .019); }
        s.about(0, 0, 0, 1, 0, 0, 0); return d.done(1.74);
    }
    /** Hair wound into a knot around the place where it is tied. */
    private void knot(double x, double y, double z, double r, double flat) { double[][] w = new double[26][]; for (int i = 0; i < 26; i++) { double t = i / 25.0, a = t * 6.283 * 2.6, R = r * (.66 - .46 * t); w[i] = c(x + Math.cos(a) * R, y - r * .30 * flat + r * 1.05 * flat * t, z + Math.sin(a) * R, r * (.50 - .14 * t)); } h.tuft = .05; h.rope(w, 3.6, .0050, 1.2, .1, CROWN, true); h.tuft = .15; }
    private void stubble(int n, double len, Hair.Comb c) {
        // A single cap keeps the stubble fade at the hairline only. Two caps
        // faded into the skin along their internal seam on the shaved style.
        Sculpt k=new Sculpt(Cast.HERO.rig()); Dress.skull(k,1,0,man);
        s.group(.0046,Sculpt.STUBBLE).limit((x,y,z)->.0004-h.in(x,y,z))
            .over("head",k.current(),.0035,0,1.612,0,.106,.124,.150,0xffffff,0).tint(1).zone(7);
        h.comb = c; Hair.Of all = h.where; h.zone = r -> r.in > .06 ? CROWN : LOCKS; h.edge(n, len, 9); h.where = all; }
}
