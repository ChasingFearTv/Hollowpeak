package hp;

import static engine.anim.Sculpt.*;

import engine.anim.*;
import hp.Cast.Model;

/**
 * The bodies of farm animals, riding animals and big predators, all with the four-legged skeleton of the engine (Quad).
 * y points up, z forward; b is the height of the back bone, f half the length, hx and hz the place of the head.
 * Tint slot 1 is the coat, slot 2 the mane, belly or patches: see Wilds.coat.
 */
final class Herd {
    private Herd() { }
    private static final int W = 0xffffff, DARK = 0x1a1216;

    /** Four legs in the colour of the coat; low is the tint slot of the lower half. */
    private static void legs(Sculpt s, Quad q, double r0, double r1, double r2, int low, int foot, boolean paw) {
        double f = q.len / 2, m = q.leg * .52, w = q.width;
        s.cone("foreL", w * .92, q.leg + q.depth * .2, f - .02, w, m, f - .01, r0, r1, W, .03).tint(1).mirror();
        s.cone("foreloL", w, m, f - .01, w, q.hoof, f - .03, r1, r2, W, .02).tint(low).mirror();
        s.ball("hindL", w * .85, q.leg + q.depth * .1, -f + .02, r0 * 1.15, q.depth * 1.15, r0 * 1.7, W, .05).tint(1).mirror();
        s.cone("hindL", w, q.leg * .85, -f + .01, w, m, -f - .05, r0 * .95, r1, W, .03).tint(1).mirror();
        s.cone("hindloL", w, m, -f - .05, w, q.hoof, -f, r1, r2, W, .02).tint(low).mirror();
        for (int k = 0; k < 2; k++) {
            String n = k == 0 ? "foreftL" : "hindftL";
            double z = k == 0 ? f - .03 : -f;
            if (paw) {
                s.ball(n, w, q.hoof * .5, z + .018, r2 * 1.35, q.hoof * .6, r2 * 1.8, W, .015).tint(low).mirror();
                if (foot != 0) for (int c = -1; c <= 1; c++) s.cone(n, w + c * r2 * .7, q.hoof * .45, z + r2 * 1.5, w + c * r2 * .8, .008, z + r2 * 2.5, r2 * .24, .003, foot, .002).mat(BONE).mirror();
            } else s.cone(n, w, q.hoof, z, w, .014, z + .018, r2 * .98, r2 * 1.25, foot, .004).mat(BONE).mirror();
        }
    }
    private static Model done(Rig r, Sculpt s, Quad q, double height) { Model m = Cast.model(r, s, height); m.quad = q; return m; }
    private static void eyes(Sculpt s, double cell, double x, double y, double z, double r) { s.group(cell, GLOSS).ball("head", x, y, z, r * .8, r, r, DARK, .001).mirror(); }

    static Model cow() {
        Quad q = new Quad(); q.len = .92; q.leg = .60; q.depth = .23; q.width = .165; q.neckUp = .10; q.neckOut = .26; q.headLen = .30; q.headDrop = .12; q.tail = .30; q.tailUp = -1.4; q.hoof = .08;
        Rig r = q.rig("cow"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0120, FUR).blend(.05);
        s.ball("chest", 0, b, .22, .235, .27, .30, W, .06).tint(1).ball("hips", 0, b, -.22, .24, .27, .30, W, .06).tint(1).ball("hips", 0, b - .09, 0, .225, .21, .36, W, .08).tint(1);
        s.cone("neck", 0, b + .04, f - .05, 0, hx - .02, hz - .04, .170, .120, W, .06).tint(1).cone("neck", 0, b - .10, f + .06, 0, hx - .10, hz - .02, .075, .050, W, .05).tint(1);
        s.ball("head", 0, hx, hz + .03, .105, .108, .120, W, .04).tint(1).cone("head", 0, hx - .03, hz + .09, 0, hx - .10, hz + .25, .085, .070, W, .04).tint(1);
        s.cone("head", .09, hx + .04, hz - .01, .245, hx + .015, hz - .04, .040, .014, W, .02).tint(1).mirror();
        /* patches lie a little proud of the coat, different on each side */
        double[][] spots = {{.17, .06, .16, .085, .15, .17}, {-.17, .10, .30, .09, .13, .13}, {-.18, -.02, -.20, .085, .17, .17}, {.17, .08, -.30, .09, .14, .14}, {.02, .22, -.05, .13, .07, .14}};
        for (double[] p : spots) s.ball(p[2] > 0 ? "chest" : "hips", p[0], b + p[1], p[2], p[3], p[4], p[5], W, .006).tint(2);
        s.ball("head", .064, hx + .03, hz + .055, .058, .072, .082, W, .006).tint(2);
        legs(s, q, .082, .050, .042, 1, 0x3a302c, false);
        s.cone("tailA", 0, b + .09, -f - .10, 0, b - .33, -f - .26, .026, .018, W, .02).tint(1).cone("tailB", 0, b - .33, -f - .26, 0, b - .58, -f - .36, .018, .016, W, .01).tint(1).ball("tailB", 0, b - .62, -f - .38, .036, .085, .036, W, .01).tint(2);
        s.group(.0075, SKIN).ball("head", 0, hx - .115, hz + .295, .076, .056, .046, 0xe8a8a0, .01).ball("head", .032, hx - .105, hz + .338, .013, .015, .012, 0xe8a8a0, 0).hole().ball("head", -.032, hx - .105, hz + .338, .013, .015, .012, 0xe8a8a0, 0).hole();
        s.ball("hips", 0, b - .285, -.21, .095, .062, .105, 0xf0b4a8, .02);
        for (int i = 0; i < 2; i++) s.cone("hips", .045, b - .33, -.16 - i * .09, .047, b - .385, -.16 - i * .09, .014, .010, 0xe89c94, .006).mirror();
        s.group(.0065, BONE).cone("head", .062, hx + .085, hz, .135, hx + .140, hz + .005, .026, .020, 0xe8dcc0, .008).mirror().cone("head", .135, hx + .140, hz + .005, .140, hx + .215, hz + .055, .020, .005, 0xd8c8a4, .008).mirror();
        eyes(s, .0060, .098, hx + .028, hz + .082, .019);
        return done(r, s, q, 1.35);
    }

    static Model pig() {
        Quad q = new Quad(); q.len = .50; q.leg = .26; q.depth = .15; q.width = .105; q.neckUp = .02; q.neckOut = .15; q.headLen = .20; q.headDrop = .04; q.tail = .10; q.tailUp = .3; q.hoof = .045;
        Rig r = q.rig("pig"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0095, SKIN).blend(.045);
        s.ball("chest", 0, b + .01, .10, .165, .172, .20, W, .05).tint(1).ball("hips", 0, b + .015, -.12, .172, .178, .20, W, .05).tint(1).ball("hips", 0, b - .045, 0, .155, .140, .22, W, .06).tint(1);
        s.ball("neck", 0, hx + .01, hz - .10, .137, .142, .125, W, .05).tint(1).ball("head", 0, hx + .02, hz + .01, .116, .116, .115, W, .04).tint(1).cone("head", 0, hx - .010, hz + .07, 0, hx - .030, hz + .160, .067, .056, W, .03).tint(1);
        s.ball("hips", .11, b + .10, -.14, .085, .085, .105, W, .005).tint(2).ball("chest", -.12, b + .07, .08, .070, .095, .080, W, .005).tint(2);
        legs(s, q, .062, .044, .036, 1, 0x4a3634, false);
        s.group(.0065, SKIN).cone("head", .062, hx + .100, hz - .015, .100, hx + .165, hz + .010, .046, .034, W, .02).tint(1).mirror().cone("head", .100, hx + .165, hz + .010, .112, hx + .120, hz + .075, .034, .007, W, .02).tint(1).mirror();
        s.ball("head", 0, hx - .032, hz + .176, .060, .052, .022, 0xe08c80, .008).ball("head", .021, hx - .030, hz + .197, .010, .015, .010, 0xe08c80, 0).hole().ball("head", -.021, hx - .030, hz + .197, .010, .015, .010, 0xe08c80, 0).hole();
        s.ring("tailA", 0, b + .085, -f - .105, .030, .012, 1, W, .004).tint(1).turn(.3, 0, Math.PI / 2).cone("tailB", 0, b + .115, -f - .110, .018, b + .130, -f - .145, .012, .006, W, .006).tint(1);
        eyes(s, .0050, .086, hx + .052, hz + .078, .013);
        return done(r, s, q, .65);
    }

    static Model rabbit() {
        Quad q = new Quad(); q.len = .17; q.leg = .12; q.depth = .065; q.width = .045; q.neckUp = .055; q.neckOut = .045; q.headLen = .08; q.headDrop = .015; q.tail = .04; q.tailUp = .3; q.hoof = .02; q.stride = 2.2;
        Rig r = q.rig("rabbit"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0056, FUR).blend(.02);
        s.ball("hips", 0, b + .010, -.055, .075, .082, .092, W, .03).tint(1).ball("chest", 0, b, .045, .058, .066, .075, W, .03).tint(1).ball("chest", 0, b - .030, .070, .042, .046, .050, W, .012).tint(2);
        s.cone("neck", 0, b + .02, f - .02, 0, hx - .01, hz - .005, .050, .040, W, .02).tint(1).ball("head", 0, hx, hz + .015, .047, .047, .057, W, .015).tint(1).ball("head", 0, hx - .015, hz + .058, .029, .024, .026, W, .008).tint(2);
        s.cone("head", .020, hx + .035, hz - .005, .030, hx + .095, hz - .020, .015, .021, W, .008).tint(1).mirror().cone("head", .030, hx + .095, hz - .020, .036, hx + .165, hz - .042, .021, .008, W, .006).tint(1).mirror();
        s.ball("tailA", 0, b + .045, -f - .062, .029, .029, .027, W, .006).tint(2).ball("hindL", .052, b - .030, -.052, .031, .056, .063, W, .015).tint(1).mirror();
        legs(s, q, .021, .015, .0135, 1, 0, true);
        s.group(.0040, SKIN).cone("head", .029, hx + .060, hz + .002, .035, hx + .145, hz - .022, .008, .006, 0xf0a8a0, .002).mirror().ball("head", 0, hx - .006, hz + .083, .009, .006, .006, 0xe88c8c, .002);
        eyes(s, .0036, .039, hx + .012, hz + .032, .011);
        return done(r, s, q, .38);
    }

    static Model gator() {
        Quad q = new Quad(); q.len = .95; q.leg = .17; q.depth = .10; q.width = .215; q.neckUp = 0; q.neckOut = .16; q.headLen = .46; q.headDrop = 0; q.tail = 1.0; q.tailUp = -.10; q.hoof = .03; q.stride = 2;
        Rig r = q.rig("alligator"); Sculpt s = new Sculpt(r); int c = 0x5a6c3e, d = 0x3e4c2e, l = 0xccc48e;
        double b = q.leg + q.depth, f = q.len / 2, hx = b, hz = f + q.neckOut;
        s.group(.0125, LEATHER).blend(.05);
        s.ball("chest", 0, b, .25, .215, .125, .31, c, .06).ball("hips", 0, b, -.27, .205, .120, .33, c, .06).ball("hips", 0, b - .055, 0, .180, .080, .50, l, .03);
        s.cone("neck", 0, b, f - .06, 0, hx, hz, .155, .130, c, .06).cone("neck", 0, b - .045, f, 0, hx - .045, hz + .03, .110, .095, l, .03);
        s.ball("head", 0, hx + .010, hz + .045, .138, .080, .130, c, .04).ball("head", 0, hx, hz + .25, .094, .048, .245, c, .04).ball("head", 0, hx + .022, hz + .455, .052, .036, .046, c, .02).ball("head", 0, hx - .058, hz + .205, .084, .028, .255, l, .012);
        s.ball("head", .072, hx + .078, hz + .028, .036, .036, .046, c, .015).mirror();
        s.cone("tailA", 0, b, -f - .05, 0, b - .035, -f - .56, .130, .086, c, .06).cone("tailB", 0, b - .035, -f - .56, 0, .115, -f - 1.06, .086, .018, c, .04);
        q.width = .215;
        double w = q.width, m = q.leg * .52;
        for (int k = 0; k < 2; k++) {
            String n = k == 0 ? "fore" : "hind"; double z = k == 0 ? f - .02 : -f + .02, e = k == 0 ? f - .01 : -f - .05;
            s.cone(n + "L", w * .80, q.leg + .03, z, w + .02, m, e, .074, .054, c, .03).mirror().cone(n + "loL", w + .02, m, e, w + .02, .035, z, .054, .042, c, .02).mirror();
            s.ball(n + "ftL", w + .025, .020, z + .035, .062, .022, .078, d, .012).mirror();
            for (int i = -1; i <= 1; i++) s.cone(n + "ftL", w + .025 + i * .032, .018, z + .095, w + .025 + i * .040, .008, z + .135, .011, .003, 0x2a261e, .003).mat(BONE).mirror();
        }
        s.group(.0080, LEATHER);
        for (int i = 0; i < 17; i++) { /* plates along the back, a double row that joins on the tail */
            double z = f - .06 - i * .115, t = i / 16.0, x = i < 9 ? .055 : .030 * (1 - (i - 9) / 8.0), y = z > -f ? b + .105 : b + .105 - (-f - z) * .20; String n = z > 0 ? "chest" : z > -f - .05 ? "hips" : z > -f - .55 ? "tailA" : "tailB";
            s.cone(n, x, y - .01, z, x * 1.1, y + .055 - t * .018, z - .030, .034 - t * .012, .005, d, .008).mirror();
        }
        s.group(.0055, BONE);
        for (int i = 0; i < 8; i++) { double z = .10 + i * .047, x = .091 * Math.sqrt(Math.max(0, 1 - Math.pow((z - .25) / .245, 2))); s.cone("head", x, hx - .022, hz + z, x + .004, hx - .070, hz + z + .004, .0095, .002, 0xf4ecd4, .002).mirror(); }
        s.group(.0050, GLOSS).ball("head", .088, hx + .088, hz + .050, .017, .020, .021, 0xf0c838, .001).glow(.30).mirror().ball("head", .102, hx + .089, hz + .056, .006, .015, .006, DARK, .001).mirror();
        return done(r, s, q, .50);
    }

    static Model horse() { return equine(false); }
    static Model donkey() { return equine(true); }
    private static Model equine(boolean small) {
        Quad q = new Quad(); double k = small ? .74 : 1;
        q.len = .92 * k; q.leg = .84 * k; q.depth = .19 * k; q.width = .125 * k; q.neckUp = (small ? .40 : .46) * k; q.neckOut = .34 * k; q.headLen = .36 * k; q.headDrop = .20 * k; q.tail = .30 * k; q.tailUp = -1.25; q.hoof = .085 * k;
        Rig r = q.rig(small ? "donkey" : "horse"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0118 * (small ? .85 : 1), FUR).blend(.05 * k);
        s.ball("chest", 0, b - .01 * k, f - .16 * k, .188 * k, .238 * k, .25 * k, W, .06).tint(1).cone("hips", 0, b, .15 * k, 0, b, -.22 * k, .205 * k, .205 * k, W, .08).tint(1).ball("hips", 0, b + .02 * k, -f + .10 * k, .198 * k, .228 * k, .24 * k, W, .06).tint(1);
        s.cone("neck", 0, b + .06 * k, f - .06 * k, 0, b + .28 * k, f + .17 * k, .168 * k, .116 * k, W, .06).tint(1).cone("neck", 0, b + .28 * k, f + .17 * k, 0, hx - .03 * k, hz - .03 * k, .116 * k, .086 * k, W, .05).tint(1);
        s.ball("head", 0, hx, hz + .01 * k, .080 * k, .094 * k, .097 * k, W, .04).tint(1).cone("head", 0, hx - .01 * k, hz + .05 * k, 0, hx - .155 * k, hz + .25 * k, .076 * k, .053 * k, W, .03).tint(1);
        if (small) s.ball("head", 0, hx - .172 * k, hz + .272 * k, .057 * k, .052 * k, .062 * k, 0xe8e0d4, .008).ball("hips", 0, b - .10 * k, 0, .165 * k, .128 * k, .30 * k, 0xd8d0c4, .02);
        else s.ball("head", 0, hx - .172 * k, hz + .272 * k, .055 * k, .050 * k, .060 * k, W, .012).tint(2);
        double ear = small ? .215 : .105; /* a donkey is mostly ears */
        s.cone("head", .040 * k, hx + .075 * k, hz - .02 * k, (small ? .068 : .050) * k, hx + (.075 + ear * .55) * k, hz - .024 * k, .026 * k, (small ? .036 : .026) * k, W, .01).tint(1).mirror().cone("head", (small ? .068 : .050) * k, hx + (.075 + ear * .55) * k, hz - .024 * k, (small ? .092 : .054) * k, hx + (.075 + ear * 1.15) * k, hz - .012 * k, (small ? .036 : .026) * k, .006, W, .01).tint(1).mirror();
        legs(s, q, .078 * k, .046 * k, .036 * k, small ? 1 : 2, 0x2e2624, false);
        s.group(.0085, HAIR).blend(.03);
        for (int i = 0; i < 11; i++) { /* the mane: upright on a donkey, falling to one side on a horse */
            double t = i / 10.0, y = hx + .085 * k + (b + .20 * k - hx - .085 * k) * t, z = hz - .035 * k + (f - .06 * k - hz + .035 * k) * t; String n = i == 0 ? "head" : i < 9 ? "neck" : "chest";
            if (small) s.cone(n, 0, y - .02, z, 0, y + .055 * k, z - .022 * k, .026 * k, .008, W, .015).tint(2);
            else s.cone(n, 0, y, z, .060, y - .045, z - .012, .034, .028, W, .015).tint(2).cone(n, .060, y - .045, z - .012, .108 + .02 * t, y - .19, z - .022, .028, .006, W, .012).tint(2);
        }
        if (!small) s.cone("head", 0, hx + .085, hz + .02, .012, hx - .045, hz + .125, .030, .006, W, .012).tint(2);
        double y0 = b + .076 * k, z0 = -f - .114 * k, y1 = y0 - .375 * k, z1 = z0 - .15 * k, y2 = y1 - .375 * k, z2 = z1 - .15 * k;
        if (small) s.cone("tailA", 0, y0, z0 + .02, 0, y1, z1, .020, .014, W, .01).tint(1).cone("tailB", 0, y1, z1, 0, y1 - .12, z1 - .04, .014, .034, W, .01).tint(2).cone("tailB", 0, y1 - .12, z1 - .04, 0, y2 + .02, z2, .034, .008, W, .01).tint(2);
        else s.cone("tailA", 0, y0, z0 + .03, 0, y1, z1, .040, .076, W, .02).tint(2).cone("tailB", 0, y1, z1, 0, y2 - .04, z2, .076, .014, W, .02).tint(2);
        eyes(s, .0055, .070 * k, hx + .012 * k, hz + .070 * k, .019 * k);
        s.group(.0055, SKIN).ball("head", .026 * k, hx - .165 * k, hz + .326 * k, .010 * k, .013 * k, .008 * k, 0x2a2020, .002).mirror();
        return done(r, s, q, small ? 1.25 : 1.70);
    }

    static Model camel() {
        Quad q = new Quad(); q.len = .86; q.leg = 1.02; q.depth = .20; q.width = .125; q.neckUp = .42; q.neckOut = .52; q.headLen = .30; q.headDrop = .06; q.tail = .24; q.tailUp = -1.3; q.hoof = .07;
        Rig r = q.rig("camel"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0125, FUR).blend(.05);
        s.ball("chest", 0, b, f - .14, .192, .235, .24, W, .06).tint(1).cone("hips", 0, b + .01, .14, 0, b + .02, -.20, .205, .195, W, .08).tint(1).ball("hips", 0, b + .01, -f + .10, .178, .205, .22, W, .06).tint(1);
        s.ball("hips", 0, b + .17, -.02, .165, .215, .250, W, .10).tint(1).ball("hips", 0, b + .275, -.045, .105, .125, .150, W, .07).tint(1); for (int i = 0; i < 5; i++) s.cone("hips", 0, b + .385 - Math.abs(i - 2) * .022, .045 - i * .045, 0, b + .425 - Math.abs(i - 2) * .030, .030 - i * .055, .040, .012, W, .03).tint(2); /* a round hump with a tuft along its top */
        s.cone("neck", 0, b - .03, f - .03, 0, b - .05, f + .19, .130, .098, W, .07).tint(1).cone("neck", 0, b - .05, f + .19, 0, b + .17, f + .40, .098, .084, W, .06).tint(1).cone("neck", 0, b + .17, f + .40, 0, hx - .02, hz - .02, .084, .070, W, .05).tint(1);
        for (int i = 0; i < 4; i++) s.cone("neck", 0, b - .13 + i * .035, f + .10 + i * .075, 0, b - .20 + i * .040, f + .12 + i * .080, .050, .010, W, .02).tint(2); /* the beard under the neck */
        s.ball("head", 0, hx, hz + .02, .072, .074, .088, W, .03).tint(1).cone("head", 0, hx - .010, hz + .07, 0, hx - .045, hz + .240, .058, .048, W, .03).tint(1).ball("head", 0, hx - .052, hz + .265, .048, .040, .042, W, .02).tint(1).ball("head", 0, hx - .092, hz + .245, .036, .022, .040, W, .01).tint(1);
        s.cone("head", .055, hx + .050, hz - .02, .092, hx + .090, hz - .045, .024, .008, W, .01).tint(1).mirror().ball("head", 0, hx + .070, hz - .01, .042, .030, .050, W, .015).tint(2);
        legs(s, q, .088, .060, .044, 1, 0, true);
        s.ball("foreloL", q.width, q.leg * .52, f + .010, .056, .050, .050, W, .015).tint(2).mirror();
        s.cone("tailA", 0, b + .06, -f - .10, 0, b - .24, -f - .24, .022, .015, W, .01).tint(1).cone("tailB", 0, b - .24, -f - .24, 0, b - .50, -f - .34, .015, .030, W, .01).tint(2);
        eyes(s, .0055, .063, hx + .020, hz + .062, .018);
        s.group(.0055, FUR).ball("head", .064, hx + .036, hz + .060, .018, .010, .024, W, .003).tint(2).mirror(); /* sleepy lids with long lashes */
        s.group(.0050, SKIN).cone("head", .016, hx - .036, hz + .305, .030, hx - .028, hz + .292, .006, .005, 0x2a2020, .002).mirror();
        return done(r, s, q, 1.75);
    }

    static Model bear() {
        Quad q = new Quad(); q.len = .84; q.leg = .50; q.depth = .26; q.width = .175; q.neckUp = .06; q.neckOut = .26; q.headLen = .28; q.headDrop = .08; q.tail = .08; q.tailUp = 0; q.hoof = .075;
        Rig r = q.rig("bear"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0130, FUR).blend(.06);
        s.ball("chest", 0, b + .02, .20, .262, .295, .30, W, .08).tint(1).ball("chest", 0, b + .21, .20, .165, .115, .19, W, .10).tint(1).ball("hips", 0, b - .01, -.20, .268, .285, .31, W, .08).tint(1).ball("hips", 0, b - .08, 0, .245, .235, .34, W, .08).tint(1);
        s.cone("neck", 0, b + .06, f - .08, 0, hx, hz - .06, .215, .165, W, .08).tint(1).ball("head", 0, hx + .01, hz + .02, .148, .138, .140, W, .05).tint(1).ball("head", .085, hx - .045, hz + .03, .070, .075, .080, W, .04).tint(1).mirror();
        s.cone("head", 0, hx - .025, hz + .11, 0, hx - .052, hz + .235, .080, .060, W, .02).tint(2).ball("head", .092, hx + .135, hz - .02, .048, .050, .026, W, .015).tint(1).mirror().ball("head", .092, hx + .132, hz + .002, .028, .030, .014, W, .004).tint(2).mirror();
        s.ball("hips", 0, b + .10, -f - .075, .060, .060, .055, W, .03).tint(1).ball("chest", 0, b - .10, f + .10, .120, .110, .080, W, .02).tint(2);
        legs(s, q, .118, .092, .080, 1, 0x2a2420, true);
        s.group(.0060, GLOSS).ball("head", 0, hx - .022, hz + .288, .034, .025, .022, 0x1c181c, .004).ball("head", .066, hx + .040, hz + .132, .013, .015, .012, DARK, .001).mirror();
        s.group(.0055, BONE).cone("head", .030, hx - .080, hz + .245, .032, hx - .112, hz + .250, .009, .002, 0xf4ecd8, .002).mirror();
        return done(r, s, q, 1.15);
    }

    /** A big cat with fangs that show: lean, low, long tail. */
    static Model cat() {
        Quad q = new Quad(); q.len = .82; q.leg = .54; q.depth = .14; q.width = .110; q.neckUp = .14; q.neckOut = .20; q.headLen = .22; q.headDrop = .06; q.tail = .66; q.tailUp = -.30; q.hoof = .065;
        Rig r = q.rig("mountain cat"); Sculpt s = new Sculpt(r);
        double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut;
        s.group(.0105, FUR).blend(.05);
        s.ball("chest", 0, b, f - .12, .148, .188, .22, W, .06).tint(1).cone("hips", 0, b + .015, .10, 0, b + .02, -.20, .140, .128, W, .08).tint(1).ball("hips", 0, b + .02, -f + .08, .138, .165, .19, W, .06).tint(1).ball("chest", 0, b - .105, f - .10, .090, .080, .17, 0xf0e4d0, .02);
        s.cone("neck", 0, b + .04, f - .05, 0, hx - .02, hz - .03, .138, .102, W, .06).tint(1).ball("head", 0, hx, hz + .02, .100, .094, .100, W, .03).tint(1).ball("head", .034, hx - .042, hz + .112, .042, .036, .050, 0xf4ead8, .015).mirror().cone("head", 0, hx + .005, hz + .085, 0, hx - .018, hz + .150, .036, .026, W, .015).tint(1);
        s.cone("head", .062, hx + .070, hz - .005, .082, hx + .130, hz - .020, .040, .014, W, .012).tint(1).mirror().cone("head", .074, hx - .055, hz, .100, hx - .120, hz - .03, .044, .010, 0xf0e4d0, .02).mirror();
        double y0 = b + .056, z0 = -f - .084; s.cone("tailA", 0, y0, z0 + .03, 0, y0 - .20, z0 - .33, .040, .034, W, .02).tint(1).cone("tailB", 0, y0 - .20, z0 - .33, 0, y0 - .37, z0 - .62, .034, .032, W, .02).tint(1).ball("tailB", 0, y0 - .395, z0 - .66, .038, .040, .052, W, .01).tint(2);
        for (int i = 0; i < 7; i++) { /* stripes over the back, running down both sides */
            double z = f - .10 - i * .125; String n = z > 0 ? "chest" : "hips"; double top = b + (i == 0 ? .185 : i > 4 ? .180 : .155), side = i == 0 || i > 4 ? .138 : .130;
            s.cone(n, 0, top, z, side * .80, b + .085, z - .020, .013, .015, W, .003).tint(2).mirror().cone(n, side * .80, b + .085, z - .020, side + .008, b - .02, z - .005, .015, .003, W, .003).tint(2).mirror();
        }
        legs(s, q, .078, .052, .043, 1, 0xe8dcc0, true);
        s.group(.0048, GLOSS).ball("head", 0, hx - .008, hz + .172, .018, .013, .011, 0x3a2224, .003).ball("head", .050, hx + .022, hz + .098, .015, .014, .012, 0xf4d040, .001).glow(.35).mirror().ball("head", .054, hx + .022, hz + .107, .005, .011, .005, DARK, .001).mirror();
        s.group(.0048, BONE).cone("head", .034, hx - .050, hz + .140, .040, hx - .165, hz + .128, .014, .002, 0xf8f0dc, .003).mirror();
        return done(r, s, q, .95);
    }
}
