package hp;

import static engine.anim.Sculpt.*;

import engine.anim.*;
import java.util.Arrays;
import hp.Cast.Model;

/**
 * The bodies of the great monsters: ogre, troll, minotaur, gargoyle, wraith, mimic, giant spider, hive insects and
 * their queen, and the dragon. y points up, z forward. Tint slot 1 is the colour of skin or scales, slot 2 the belly.
 */
final class Beasts {
    private Beasts() { }
    private static final int W = 0xffffff, BONEC = 0xe8dcc0, DARK = 0x1a1216;
    static final Biped OGRE = new Biped(), TROLL = new Biped(), BULL = new Biped(), STONER = new Biped(), SHADE = new Biped(), ROOTED = new Biped(), TOLLER = new Biped(), LICH = new Biped(), HAGGARD = new Biped(), SEXTON = new Biped(), GUTTER = new Biped(), WAX = new Biped(), SALT = new Biped(), DRAKE = new Biped(); static { OGRE.hand = 2.9; TROLL.hand = 2.45; BULL.hand = 2.05; STONER.hand = 1.65; SHADE.hand = 1; }
    static {
        set(OGRE, .74, .95, .40, 1.12, .04, .34, .20, .30);
        set(TROLL, .86, .84, .33, 1.34, .08, .34, .16, .30);
        set(BULL, .92, .80, .34, 1.00, .06, .36, .15, .16);
        set(STONER, .74, .66, .24, .84, .06, .28, .13, .20);
        set(SHADE, .86, .52, .19, .66, .09, .25, .09, .14); SHADE.cape = true;
        OGRE.flesh(.43, .31, .42, .36, .30, .20, .15, .17, .13); TROLL.flesh(.34, .27, .24, .25, .21, .14, .11, .105, .082); BULL.flesh(.35, .24, .185, .235, .19, .155, .10, .125, .095);
    }
    private static void set(Biped b, double leg, double torso, double shoulder, double arm, double neck, double head, double hip, double foot) {
        b.leg = leg; b.torso = torso; b.shoulder = shoulder; b.arm = arm; b.neck = neck; b.head = head; b.hipW = hip; b.foot = foot; b.cape = b.tail = false;
    }
    /** Both legs down to the ankle: r0 at the hip, r1 at the knee, r2 above the foot. */
    private static void legs(Sculpt s, Biped b, double r0, double r1, double r2, int col, int tint, double k) {
        double x = b.hipW, kn = b.leg * .535;
        s.cone("legL", x, b.leg - .02, 0, x + .01, kn, .012, r0, r1, col, k).tint(tint).mirror();
        s.cone("shinL", x + .01, kn, .012, x + .015, .10, -.02, r1, r2, col, k).tint(tint).mirror();
    }
    /** Both arms: r0 at the shoulder, r1 at the elbow, r2 at the wrist. */
    private static void arms(Sculpt s, Biped b, double r0, double r1, double r2, int col, int tint, double k) {
        double x = b.shoulder, y = b.leg + b.torso, a = b.arm;
        s.cone("armL", x, y, 0, x + a * .25, y - a * .433, 0, r0, r1, col, k).tint(tint).mirror();
        s.cone("foreL", x + a * .25, y - a * .433, 0, x + a * .475, y - a * .823, 0, r1, r2, col, k).tint(tint).mirror();
    }

    // ------------------------------------------------------------ those who walk on two legs
    static Model ogre() {
        Biped b = OGRE; Rig r = b.rig(); Sculpt s = new Sculpt(r); s.stump = 0xb0484a;
        double h = b.leg, sh = h + b.torso; int belly = 0xf4e2bc, lea = 0x5e3f2c;
        s.group(.0165, SKIN).blend(.06);
        s.ball("chest", 0, sh - .17, -.03, .43, .33, .31, W, .10).tint(1).ball("armL", .43, sh - .01, 0, .19, .17, .19, W, .08).tint(1).mirror();
        s.ball("spine", 0, h + .36, .09, .43, .39, .38, belly, .14).tint(1).ball("spine", 0, h + .30, .46, .035, .035, .02, 0xc8b48c, 0).tint(1).hole();
        s.ball("hips", 0, h + .06, .02, .36, .22, .30, W, .10).tint(1).cone("chest", 0, sh - .02, -.08, 0, sh + .12, .02, .25, .18, W, .08).tint(1);
        s.ball("chest", .17, sh - .20, .22, .17, .13, .11, W, .06).tint(1).mirror();
        arms(s, b, .165, .125, .082, W, 1, .06); s.group(.0090, SKIN).blend(.02); Fingers.sculpt(s, b, 1, W, 0x8a7a58, .082); s.every(1, 0);
        legs(s, b, .19, .135, .110, W, 1, .06); s.ball("footL", b.hipW + .02, .065, .085, .125, .065, .20, W, .04).tint(1).mirror();
        s.group(.0115, SKIN);
        s.ball("head", 0, sh + .235, .08, .175, .175, .175, W, .05).tint(1).ball("head", 0, sh + .135, .165, .160, .095, .135, W, .06).tint(1);
        s.box("head", 0, sh + .290, .205, .135, .026, .045, .022, W, .03).tint(1).turn(.15, 0, 0).ball("head", 0, sh + .215, .268, .055, .048, .050, 0xe8b8a0, .03).tint(1);
        s.cone("head", .15, sh + .22, .05, .29, sh + .27, .0, .050, .014, W, .03).tint(1).mirror().ball("head", 0, sh + .115, .285, .085, .016, .020, 0x5a2a2a, .01);
        s.ball("head", .10, sh + .36, .02, .022, .018, .022, 0xc8a878, .01).tint(1).ball("chest", -.26, sh - .06, .20, .03, .025, .02, 0xc8a878, .01).tint(1);
        s.group(.0085, BONE).cone("head", .070, sh + .110, .270, .088, sh + .235, .302, .020, .004, BONEC, .004).mirror().cone("head", .135, sh + .30, .10, .17, sh + .385, .115, .026, .005, BONEC, .006).mirror();
        for (int i = -1; i <= 1; i++) s.cone("footL", b.hipW + .02 + i * .062, .055, .25, b.hipW + .02 + i * .066, .03, .305, .026, .012, 0x4a3a2c, .006).mirror();
        s.group(.0070, GLOSS).ball("head", .064, sh + .255, .232, .022, .019, .016, 0xffd040, .002).mirror().ball("head", .062, sh + .254, .246, .008, .012, .005, DARK, .001).mirror();
        s.group(.0150, HAIR).ball("head", 0, sh + .395, -.02, .06, .05, .07, 0x3a2620, .02).cone("head", 0, sh + .42, -.04, 0, sh + .55, -.15, .045, .012, 0x3a2620, .02);
        s.group(.0150, LEATHER).ring("hips", 0, h + .16, .03, .375, .042, .92, lea, .006).ring("chest", 0, sh - .20, -.01, .42, .030, .80, lea, .006).turn(0, 0, -.72);
        s.group(.0170, FUR).cone("hips", 0, h + .14, .24, 0, h - .22, .27, .20, .15, 0x7a5a3a, .04).cone("hips", 0, h + .14, -.20, 0, h - .20, -.24, .22, .17, 0x7a5a3a, .04).cone("hips", .28, h + .12, .02, .31, h - .10, .02, .13, .10, 0x7a5a3a, .04).mirror().ball("armL", .47, sh + .07, -.02, .21, .10, .21, 0x6a4c34, .03).turn(0, 0, -.45).mirror();
        s.group(.0110, BONE).ball("hips", 0, h + .15, .425, .062, .070, .048, BONEC, .01).ball("hips", .024, h + .16, .468, .016, .018, .014, BONEC, 0).hole().ball("hips", -.024, h + .16, .468, .016, .018, .014, BONEC, 0).hole();
        for (int i = -3; i <= 3; i++) s.cone("chest", i * .062, sh - .015 - Math.abs(i) * -.012, .235 - Math.abs(i) * .012, i * .066, sh - .115 + Math.abs(i) * .014, .285 - Math.abs(i) * .012, .018, .005, BONEC, .003);
        return Cast.model(r, s, 2.1);
    }

    static Model troll() {
        Biped b = TROLL; Rig r = b.rig(); Sculpt s = new Sculpt(r); s.stump = 0x4a7a5a;
        double h = b.leg, sh = h + b.torso; int moss = 0x6a8a3a, belly = 0xd8e8d0;
        s.group(.0155, SKIN).blend(.06);
        s.ball("chest", 0, sh - .15, -.05, .34, .29, .27, W, .10).tint(1).ball("chest", 0, sh - .02, -.16, .26, .20, .18, W, .08).tint(1).ball("spine", 0, h + .30, .03, .25, .28, .23, belly, .12).tint(1).ball("hips", 0, h + .05, 0, .25, .18, .21, W, .10).tint(1);
        s.cone("chest", 0, sh - .02, -.08, 0, sh + .13, .10, .16, .115, W, .07).tint(1).ball("armL", .34, sh, 0, .13, .12, .13, W, .06).tint(1).mirror();
        arms(s, b, .105, .082, .069, W, 1, .05); s.group(.0080, SKIN).blend(.02); Fingers.sculpt(s, b, 1, W, 0x3e4a44, .069); s.every(1, 0);
        legs(s, b, .13, .090, .070, W, 1, .05); s.ball("footL", b.hipW + .02, .055, .10, .095, .055, .21, W, .04).tint(1).mirror();
        s.group(.0105, SKIN).blend(.03);
        s.ball("head", 0, sh + .24, .08, .130, .155, .145, W, .05).tint(1).ball("head", 0, sh + .125, .155, .115, .075, .110, W, .05).tint(1).box("head", 0, sh + .285, .180, .110, .022, .040, .018, W, .03).tint(1).turn(.2, 0, 0);
        s.cone("head", 0, sh + .25, .19, 0, sh + .16, .345, .038, .056, W, .03).tint(1).cone("head", 0, sh + .16, .345, 0, sh + .115, .355, .054, .032, W, .02).tint(1);
        s.cone("head", .12, sh + .22, .05, .33, sh + .30, -.05, .042, .010, W, .03).tint(1).mirror().ball("head", 0, sh + .095, .262, .075, .013, .016, 0x2a3a34, .01);
        s.group(.0075, BONE).cone("head", .055, sh + .085, .240, .062, sh + .165, .262, .014, .004, 0xd8d0a0, .004).mirror();
        for (int f = -1; f <= 1; f++) s.cone("footL", b.hipW + .02 + f * .05, .045, .28, b.hipW + .02 + f * .055, .02, .335, .020, .006, 0x3a4438, .006).mirror();
        s.group(.0065, GLOW).ball("head", .056, sh + .250, .200, .017, .015, .013, 0xffb03a, .002).glow(.9).mirror();
        s.group(.0140, HAIR).ball("chest", 0, sh + .02, -.26, .25, .20, .12, moss, .05).ball("head", 0, sh + .345, -.01, .125, .075, .135, moss, .03).cone("head", 0, sh + .33, -.10, 0, sh + .10, -.20, .10, .05, moss, .04).ball("armL", .37, sh + .07, -.03, .13, .06, .13, moss, .03).turn(0, 0, -.4).mirror();
        s.group(.0140, STONE).ball("chest", .17, sh + .10, -.27, .085, .075, .070, 0x7c7f7c, .02).ball("chest", -.12, sh - .10, -.33, .095, .085, .065, 0x72766f, .02).ball("armL", .43, sh + .05, .05, .055, .045, .055, 0x7c7f7c, .02).mirror();
        s.group(.0085, SKIN).ball("chest", -.05, sh + .20, -.24, .012, .05, .012, 0xf0e4cc, .01).ball("chest", -.05, sh + .255, -.24, .045, .022, .045, 0xd0503c, .01).ball("chest", .03, sh + .16, -.30, .010, .04, .010, 0xf0e4cc, .01).ball("chest", .03, sh + .205, -.30, .034, .018, .034, 0xd0503c, .01);
        s.group(.0140, CLOTH).ring("hips", 0, h + .10, .01, .225, .026, .88, 0x5a4a34, .006).mat(LEATHER).cone("hips", 0, h + .08, .15, 0, h - .26, .18, .11, .08, 0x4e4636, .03).cone("hips", 0, h + .08, -.14, 0, h - .24, -.17, .12, .09, 0x4e4636, .03);
        return Cast.model(r, s, 2.05);
    }

    static Model bull() {
        Biped b = BULL; Rig r = b.rig(); Sculpt s = new Sculpt(r); double h = b.leg, sh = h + b.torso;
        s.group(.0150, FUR).blend(.05);
        s.ball("chest", 0, sh - .15, -.01, .35, .27, .24, W, .09).tint(1).ball("chest", .15, sh - .14, .14, .16, .12, .10, W, .06).tint(1).mirror().ball("spine", 0, h + .28, .0, .235, .25, .185, W, .10).tint(1).ball("hips", 0, h + .05, 0, .235, .17, .19, W, .08).tint(1);
        s.ball("armL", .35, sh, 0, .15, .14, .15, W, .06).tint(1).mirror(); arms(s, b, .125, .095, .057, W, 1, .05); s.group(.0068, SKIN).blend(.02); Fingers.sculpt(s, b, 1, W, 0x3a2c24, .057); s.every(1, 0);
        s.cone("legL", b.hipW, h - .02, 0, b.hipW + .02, h * .55, .05, .155, .110, W, .06).tint(1).mirror().cone("shinL", b.hipW + .02, h * .55, .05, b.hipW + .015, h * .26, -.06, .100, .058, W, .05).tint(1).mirror().cone("shinL", b.hipW + .015, h * .26, -.06, b.hipW + .015, .12, -.01, .058, .062, W, .03).tint(1).mirror();
        s.group(.0140, HAIR).ball("chest", 0, sh + .05, -.10, .22, .17, .17, W, .06).tint(2).ball("head", 0, sh + .30, .0, .11, .10, .12, W, .04).tint(2).cone("chest", 0, sh - .02, .14, 0, sh - .24, .20, .10, .03, W, .04).tint(2).cone("shinL", b.hipW + .015, .20, -.03, b.hipW + .015, .09, .0, .075, .095, W, .03).tint(2).mirror();
        s.group(.0105, FUR).blend(.03);
        s.ball("head", 0, sh + .20, .08, .135, .135, .150, W, .05).tint(1).cone("head", 0, sh + .175, .14, 0, sh + .105, .300, .105, .080, W, .04).tint(1).cone("head", .13, sh + .235, .02, .29, sh + .20, -.03, .042, .018, W, .02).tint(1).mirror();
        s.group(.0085, SKIN).ball("head", 0, sh + .100, .345, .078, .058, .045, 0xc88a7c, .02).ball("head", .034, sh + .108, .386, .015, .015, .012, 0xc88a7c, 0).hole().ball("head", -.034, sh + .108, .386, .015, .015, .012, 0xc88a7c, 0).hole();
        s.group(.0095, BONE).cone("head", .105, sh + .285, .02, .270, sh + .335, .03, .046, .038, 0xdccba4, .01).mirror().cone("head", .270, sh + .335, .03, .375, sh + .455, .09, .038, .022, 0xd0bc92, .01).mirror().cone("head", .375, sh + .455, .09, .365, sh + .580, .155, .022, .005, 0x4a3a2c, .01).mirror();
        s.cone("footL", b.hipW + .015, .13, .0, b.hipW + .02, .02, .035, .072, .092, 0x2c2220, .006).mirror();
        s.group(.0060, GLOSS).ball("head", .092, sh + .225, .190, .017, .018, .015, 0xff5a30, .001).mirror(); s.group(.0060, METAL).ring("head", 0, sh + .070, .385, .034, .007, 1, 0xe0b04a, .001).turn(1.35, 0, 0);
        s.group(.0120, LEATHER).ring("hips", 0, h + .12, .0, .235, .034, .84, 0x5a3826, .005).ball("hips", 0, h + .12, .205, .055, .050, .020, 0xd8a848, .004).mat(METAL).ring("foreL", .34 + b.arm * .44, sh - b.arm * .75, 0, .082, .034, 1, 0x5a3826, .005).turn(0, 0, Math.PI / 6).mirror();
        s.group(.0125, CLOTH).cone("hips", 0, h + .10, .13, 0, h - .30, .17, .10, .09, 0x8a2c26, .03).cone("hips", 0, h + .10, -.12, 0, h - .30, -.16, .12, .10, 0x8a2c26, .03).cone("hips", .17, h + .10, 0, .19, h - .08, 0, .10, .08, 0x5a3826, .03).mat(LEATHER).mirror();
        s.group(.0120, METAL).ball("armR", -.40, sh + .06, 0, .155, .10, .155, 0x8c8478, .02).turn(0, 0, .45).cone("armR", -.42, sh + .14, 0, -.46, sh + .26, 0, .030, .004, 0xb8b0a0, .006);
        return Cast.model(r, s, 2.05);
    }

    static Model gargoyle() {
        if (Models.size("gargoyle") != null) { /* the one from art/models crouches on all fours, the way it sits on roofs */
            Quad q = new Quad(); q.tail = .2; q.hoof = .07; Rig r = q.rig("gargoyle"); Wings w = new Wings(.17, 1.08, -.22, 2.2); w.bones(r, "chest"); r.place(Models.joints("gargoyle")); w.perch = new double[][]{{-.4591, -.5487, .3703, .5924}, {-.114, .7652, .1086, .6242}, {.0076, .4415, .0091, .8972}}; Model m = Cast.model(r, new Sculpt(r), 1.75); m.quad = q; m.wings = w; return m;
        }
        Biped b = STONER; Rig r = b.rig(); double h = b.leg, sh = h + b.torso; Wings w = new Wings(.10, sh - .06, -.13, 1.35); w.bones(r, "chest"); Sculpt s = new Sculpt(r); s.stump = 0x9a968e;
        s.group(.0130, STONE).blend(.04);
        s.ball("chest", 0, sh - .12, 0, .235, .20, .17, W, .06).tint(1).ball("spine", 0, h + .22, .0, .165, .19, .135, W, .08).tint(1).ball("hips", 0, h + .04, 0, .170, .13, .145, W, .06).tint(1).ball("armL", .24, sh, 0, .10, .095, .10, W, .04).tint(1).mirror();
        arms(s, b, .080, .062, .046, W, 1, .03); s.group(.0056, SKIN).blend(.02); Fingers.sculpt(s, b, 1, W, 0x5a5c64, .046); s.every(1, 0);
        s.cone("legL", b.hipW, h - .02, 0, b.hipW + .02, h * .55, .06, .100, .072, W, .04).tint(1).mirror().cone("shinL", b.hipW + .02, h * .55, .06, b.hipW + .015, .22, -.07, .068, .046, W, .03).tint(1).mirror().cone("shinL", b.hipW + .015, .22, -.07, b.hipW + .015, .07, .0, .046, .050, W, .03).tint(1).mirror().ball("footL", b.hipW + .015, .045, .06, .062, .042, .105, W, .03).tint(1).mirror();
        s.group(.0095, STONE).blend(.03).cone("chest", 0, sh, -.02, 0, sh + .09, .04, .085, .075, W, .04).tint(1).ball("head", 0, sh + .17, .05, .105, .105, .115, W, .03).tint(1).cone("head", 0, sh + .135, .11, 0, sh + .10, .205, .075, .055, W, .03).tint(1).box("head", 0, sh + .205, .135, .085, .016, .030, .012, W, .015).tint(1).turn(.3, 0, 0).cone("head", .09, sh + .18, .02, .215, sh + .24, -.05, .032, .006, W, .02).tint(1).mirror();
        s.cone("head", .055, sh + .245, .02, .095, sh + .36, -.04, .030, .018, 0x5c5e66, .01).mirror().cone("head", .095, sh + .36, -.04, .075, sh + .46, -.10, .018, .004, 0x5c5e66, .01).mirror().cone("head", .036, sh + .080, .200, .040, sh + .135, .218, .010, .003, 0xd0ccc0, .003).mirror();
        for (int i = -1; i <= 1; i++) s.cone("footL", b.hipW + .015 + i * .034, .035, .15, b.hipW + .015 + i * .038, .012, .20, .016, .004, 0x4a4c54, .004).mirror();
        for (int i = 0; i < 4; i++) s.cone(i < 2 ? "chest" : "spine", 0, sh + .02 - i * .13, -.145, 0, sh + .05 - i * .13, -.215, .030, .005, 0x5c5e66, .01);
        s.cone("hips", 0, h + .02, -.12, 0, h - .16, -.34, .050, .034, W, .03).tint(1).cone("hips", 0, h - .16, -.34, .04, h - .14, -.58, .034, .016, W, .02).tint(1).cone("hips", .04, h - .14, -.58, .05, h - .06, -.70, .040, .004, 0x5c5e66, .01);
        s.group(.0060, GLOW).ball("head", .042, sh + .180, .152, .016, .013, .012, 0xffb040, .001).glow(1).mirror();
        w.sculpt(s, .0125, .038, .0105, 0x8a8c94, 0x767a86, STONE);
        Model m = Cast.model(r, s, 1.72); w.hang = 1; m.wings = w; return m;
    }

    static Model wraith() {
        Biped b = SHADE; Rig r = b.rig(); Sculpt s = new Sculpt(r); s.stump = 0x203040; double h = b.leg, sh = h + b.torso, nk = sh + b.neck;
        s.group(.0105, CLOTH).blend(.06);
        s.ball("chest", 0, sh - .10, 0, .195, .17, .135, W, .06).tint(1).ball("spine", 0, h + .20, 0, .165, .20, .125, W, .08).tint(1).cone("hips", 0, h + .06, 0, 0, h * .42, -.01, .165, .215, W, .06).tint(1).cone("hips", 0, h * .42, -.01, 0, .12, -.05, .215, .245, W, .06).tint(1).box("hips", 0, -.02, 0, .5, .11, .5, .002, W, 0).hole();
        for (int i = 0; i < 9; i++) { double a = i * .698, x = Math.sin(a) * .215, z = Math.cos(a) * .19 - .04; s.cone("hips", x * .96, .22, z * .96, x * 1.18, .015 + (i % 3) * .035, z * 1.18, .060, .008, W, .04).tint(1); }
        s.cone("armL", b.shoulder, sh, 0, b.shoulder + b.arm * .25, sh - b.arm * .433, 0, .085, .078, W, .05).tint(1).mirror().cone("foreL", b.shoulder + b.arm * .25, sh - b.arm * .433, 0, b.shoulder + b.arm * .46, sh - b.arm * .80, 0, .074, .125, W, .04).tint(1).mirror().ball("foreL", b.shoulder + b.arm * .49, sh - b.arm * .86, 0, .100, .055, .100, W, 0).hole().ball("foreR", -b.shoulder - b.arm * .49, sh - b.arm * .86, 0, .100, .055, .100, W, 0).hole();
        s.ball("head", 0, nk + .14, -.02, .148, .165, .160, W, .04).tint(1).cone("head", 0, nk + .25, -.08, 0, nk + .30, -.24, .080, .012, W, .06).tint(1).cone("chest", 0, sh - .02, -.02, 0, nk + .04, -.01, .165, .125, W, .06).tint(1).ball("head", 0, nk + .115, .125, .098, .130, .120, W, 0).hole();
        s.group(.0095, GLOSS).ball("head", 0, nk + .12, .035, .088, .108, .070, 0x06070c, .01);
        s.group(.0060, GLOW).ball("head", .036, nk + .135, .100, .017, .012, .010, 0x9adcff, .001).glow(1).turn(0, 0, .25).mirror().ball("chest", 0, sh - .06, .130, .028, .034, .014, 0x9adcff, .001).glow(.7);
        s.group(.0038, BONE).blend(.010); Fingers.sculpt(s, b, .86, 0x9a98a4, -1, .019);
        s.group(.0100, METAL).ring("hips", 0, h + .10, 0, .168, .013, .80, 0x6c7484, .003).cone("hips", .06, h + .09, .13, .09, h - .20, .17, .013, .011, 0x6c7484, .003).ring("chest", 0, sh + .015, -.01, .145, .014, .82, 0x6c7484, .003);
        s.group(.0095, CLOTH).blend(.05).sheet("capeA", 0, sh + .02, -.09, 0, sh - .22, -.165, .15, .19, .012, .006, W, .02).tint(2).sheet("capeB", 0, sh - .22, -.165, 0, sh - .46, -.19, .19, .21, .012, .010, W, .02).tint(2).sheet("capeC", -.09, sh - .46, -.19, -.12, sh - .72, -.21, .09, .02, .011, .008, W, .02).tint(2).sheet("capeC", .09, sh - .46, -.19, .13, sh - .66, -.21, .09, .02, .011, .008, W, .02).tint(2);
        return Cast.model(r, s, 1.75);
    }

    // ------------------------------------------------------------ the hungry chest
    static Model mimic() {
        Rig r = new Rig();
        r.bone("hips", null, 0, .36, 0, 0, .55, 0, .34).trunk("hips").bone("lid", "hips", 0, .70, -.38, 0, .86, .36, .26).cut(.20);
        r.bone("tongueA", "hips", 0, .58, .06, 0, .64, .42, .06).bone("tongueB", "tongueA", 0, .64, .42, 0, .50, .72, .05).bone("tongueC", "tongueB", 0, .50, .72, 0, .40, 1.0, .04);
        for (int i = 0; i < 2; i++) for (int k = 1; k >= -1; k -= 2) r.bone((i == 0 ? "fore" : "hind") + (k > 0 ? "L" : "R"), "hips", k * .30, .26, i == 0 ? .26 : -.26, k * .36, .02, i == 0 ? .34 : -.32, .06).cut(.06);
        r.place(Models.joints("mimic")); Sculpt s = new Sculpt(r); s.stump = 0x8a3a4a; int wood = 0x9a6a3c, iron = 0x7c7468, flesh = 0xc8485c;
        s.group(.0125, WOOD).box("hips", 0, .46, 0, .44, .235, .40, .03, wood, .01).box("hips", 0, .62, .02, .36, .20, .32, .05, 0x3a1420, 0).hole().box("lid", 0, .83, 0, .45, .125, .41, .085, wood, .01).box("lid", 0, .72, .02, .37, .070, .33, .05, 0x3a1420, 0).hole();
        s.group(.0110, METAL); for (int k = -1; k <= 1; k++) s.box("hips", k * .30, .455, 0, .035, .245, .415, .012, iron, .004).box("hips", k * .30, .62, .02, .06, .20, .32, .01, iron, 0).hole().box("lid", k * .30, .835, 0, .035, .135, .425, .090, iron, .004).box("lid", k * .30, .72, .02, .06, .075, .33, .01, iron, 0).hole();
        s.box("hips", 0, .60, .41, .075, .065, .028, .015, 0xd8a848, .004).ball("hips", 0, .60, .44, .018, .026, .02, DARK, 0).hole();
        s.group(.0100, SKIN).box("hips", 0, .33, .02, .37, .05, .33, .03, flesh, .02).cone("tongueA", 0, .50, .06, 0, .66, .42, .095, .085, 0xe0647a, .03).cone("tongueB", 0, .66, .42, 0, .50, .72, .085, .065, 0xe0647a, .03).cone("tongueC", 0, .50, .72, 0, .42, 1.0, .065, .030, 0xe0647a, .03);
        s.group(.0085, BONE); for (int i = -3; i <= 3; i++) { double x = i * .115, l = i % 2 == 0 ? .135 : .095; s.cone("hips", x, .68, .375, x, .68 + l, .385, .032, .004, 0xf4ead0, .004).cone("lid", x + .055, .735, .385, x + .055, .735 - l, .395, .032, .004, 0xf4ead0, .004); }
        for (int i = -2; i <= 2; i++) for (int k = 0; k < 2; k++) s.cone("hips", .41, .68, i * .13, .41, .68 + .10, i * .13, .028, .004, 0xf4ead0, .004).mirror();
        s.group(.0085, GLOW).ball("lid", .20, .80, .405, .055, .042, .022, 0xffd23a, .004).glow(.8).mirror().ball("lid", .20, .80, .424, .012, .034, .010, DARK, .002).mat(GLOSS).glow(0).mirror();
        for (int i = 0; i < 2; i++) { String n = i == 0 ? "foreL" : "hindL"; double z = i == 0 ? .26 : -.26, e = i == 0 ? .34 : -.32; s.group(.0095, SKIN).cone(n, .30, .30, z, .38, .15, (z + e) / 2, .080, .055, 0x8a4a5a, .03).mirror().cone(n, .38, .15, (z + e) / 2, .36, .04, e, .055, .050, 0x8a4a5a, .03).mirror(); s.group(.0075, BONE); for (int c = -1; c <= 1; c++) s.cone(n, .36 + c * .032, .035, e + .02, .36 + c * .044, .012, e + .085, .018, .004, 0xe8dcc0, .004).mirror(); }
        return Cast.model(r, s, 1.0);
    }

    // ------------------------------------------------------------ many legs
    /** Three or four pairs of thin legs with a thicker thigh, and feet like thorns. */
    private static void manylegs(Sculpt s, Crawler c, double r0, double r1, double r2, int mat, int tint, int tip) {
        for (int i = 0; i < c.pairs; i++) {
            double[] h = c.hip(i), k = c.kneeAt(i), f = c.foot(i);
            s.cone("leg" + i + "L", h[0], h[1], h[2], k[0], k[1], k[2], r0, r1, W, r1).mat(mat).tint(tint).mirror();
            s.ball("low" + i + "L", k[0], k[1], k[2], r1 * 1.25, r1 * 1.15, r1 * 1.25, W, r1).mat(mat).tint(tint).mirror();
            double mx = k[0] + (f[0] - k[0]) * .72, my = k[1] + (f[1] - k[1]) * .72, mz = k[2] + (f[2] - k[2]) * .72;
            s.cone("low" + i + "L", k[0], k[1], k[2], mx, my, mz, r1, r2, W, r1).mat(mat).tint(tint).mirror().cone("low" + i + "L", mx, my, mz, f[0], .005, f[2], r2, .004, tip, .004).mat(BONE).mirror();
        }
    }
    static Model weaver() {
        Crawler c = new Crawler(); c.pairs = 4; c.high = .46; c.len = .46; c.width = .15; c.reach = .98; c.knee = .40; c.fan = .74; c.head = .24; c.belly = .66; c.bellyUp = .16; c.neck = -.02;
        Rig r = c.rig("weaver"); Sculpt s = new Sculpt(r); s.stump = 0x9aa83a; double b = c.high, f = c.len / 2;
        s.group(.0130, FUR).blend(.04).ball("hips", 0, b, 0, .20, .15, .26, W, .05).tint(1).ball("belly", 0, b + .14, -f - .36, .31, .28, .40, W, .06).tint(1).cone("hips", 0, b + .02, -f + .04, 0, b + .06, -f - .06, .09, .10, W, .04).tint(1);
        s.ball("belly", 0, b + .30, -f - .34, .075, .16, .21, W, .01).tint(2).ball("belly", .12, b + .28, -f - .52, .045, .12, .07, W, .01).tint(2).mirror().ball("belly", .13, b + .30, -f - .20, .045, .12, .07, W, .01).tint(2).mirror().ball("belly", 0, b + .06, -f - .75, .060, .055, .060, W, .04).tint(1);
        s.group(.0100, FUR).ball("head", 0, b + .01, f + .09, .135, .115, .125, W, .04).tint(1);
        s.group(.0080, SKIN).ball("jawL", .055, b - .055, f + .19, .045, .060, .050, W, .02).tint(1).mirror(); s.group(.0070, BONE).cone("jawL", .052, b - .09, f + .215, .035, b - .20, f + .225, .024, .004, 0x2a1c20, .006).mirror();
        double[][] eyes = {{.040, .055, .195, .030}, {.092, .062, .165, .020}, {.050, .105, .160, .017}, {.105, .105, .115, .015}}; s.group(.0060, GLOSS); for (double[] e : eyes) s.ball("head", e[0], b + e[1], f + e[2], e[3], e[3], e[3], 0x7a1420, .001).glow(.35).mirror();
        s.group(.0105, FUR); manylegs(s, c, .052, .036, .024, FUR, 1, DARK);
        Model m = Cast.model(r, s, 1.0); m.crawl = c; return m;
    }
    static Model skitter() {
        Crawler c = new Crawler(); c.pairs = 3; c.high = .27; c.len = .28; c.width = .085; c.reach = .46; c.knee = .19; c.fan = .36; c.head = .17; c.belly = .40; c.bellyUp = .10;
        Rig r = c.rig("skitter"); Sculpt s = new Sculpt(r); s.stump = 0xd8b04a; double b = c.high, f = c.len / 2;
        s.group(.0085, LEATHER).blend(.025).ball("hips", 0, b, 0, .105, .090, .160, W, .02).tint(1).ball("hips", 0, b + .055, -.01, .085, .060, .130, 0xd0c8c0, .01).tint(1);
        for (int i = 0; i < 4; i++) s.ball("belly", 0, b + .035 + i * .022, -f - .08 - i * .085, .120 - i * .018, .110 - i * .016, .070, i % 2 == 0 ? W : 0x9a8878, .012).tint(i % 2 == 0 ? 1 : 2); s.cone("belly", 0, b + .10, -f - .40, 0, b + .07, -f - .50, .026, .004, DARK, .01);
        s.ball("head", 0, b + .005, f + .07, .085, .070, .090, W, .02).tint(1); s.group(.0065, BONE).cone("jawL", .042, b - .02, f + .135, .062, b - .03, f + .205, .018, .013, 0x3a2620, .006).mirror().cone("jawL", .062, b - .03, f + .205, .016, b - .035, f + .265, .013, .004, 0x3a2620, .006).mirror();
        s.group(.0060, GLOSS).ball("head", .058, b + .030, f + .100, .030, .028, .036, 0x2a1840, .001).mirror(); s.group(.0055, LEATHER).cone("head", .025, b + .055, f + .115, .060, b + .185, f + .175, .009, .006, 0x4a3428, .003).mirror().cone("head", .060, b + .185, f + .175, .090, b + .175, f + .285, .006, .004, 0x4a3428, .003).mirror();
        s.group(.0080, LEATHER); manylegs(s, c, .030, .021, .014, LEATHER, 1, 0x3a2620);
        Model m = Cast.model(r, s, .7); m.crawl = c; return m;
    }
    static Model queen() {
        Crawler c = new Crawler(); c.pairs = 3; c.high = .74; c.len = .70; c.width = .22; c.reach = 1.20; c.knee = .52; c.fan = .92; c.head = .36; c.belly = 1.50; c.bellyUp = .20; c.neck = .10;
        Rig r = c.rig("queen"); Sculpt s = new Sculpt(r); s.stump = 0xd8b04a; double b = c.high, f = c.len / 2;
        s.group(.0190, LEATHER).blend(.05).ball("hips", 0, b, .02, .27, .23, .40, W, .04).tint(1).ball("hips", 0, b + .15, .02, .22, .14, .33, 0xe0d4c4, .02).tint(1);
        for (int i = 0; i < 6; i++) { double u = i / 5.0, R = .30 + .17 * Math.sin(.5 + u * 2.3); s.ball("belly", 0, b + .06 + Math.sin(u * 2.4) * .16, -f - .14 - i * .245, R, R * .92, .185, i % 2 == 0 ? 0xf4e6c8 : 0xe0c890, .05).mat(SKIN).tint(i % 2 == 0 ? 0 : 2); s.ball("belly", 0, b + .06 + Math.sin(u * 2.4) * .16 + R * .70, -f - .14 - i * .245, R * .62, R * .36, .135, W, .02).tint(1); }
        s.group(.0130, LEATHER).ball("head", 0, b + .11, f + .14, .175, .150, .195, W, .04).tint(1).cone("hips", 0, b + .04, f - .06, 0, b + .10, f + .06, .16, .13, W, .05).tint(1);
        s.group(.0095, BONE); double[][] crown = {{0, .22, .10, .34}, {.09, .20, .08, .30}, {.155, .15, .04, .22}}; for (double[] k : crown) { s.cone("head", k[0], b + k[1], f + k[2], k[0] * 1.8, b + k[1] + k[3], f + k[2] - .12, .034, .005, 0xf0c050, .01).mat(METAL); if (k[0] > 0) s.mirror(); }
        s.cone("jawL", .09, b + .03, f + .29, .165, b + .0, f + .45, .040, .030, 0x3a2620, .01).mirror().cone("jawL", .165, b + .0, f + .45, .035, b - .02, f + .62, .030, .006, 0x3a2620, .01).mirror();
        s.group(.0080, GLOSS).ball("head", .125, b + .155, f + .22, .060, .055, .080, 0x5a1a50, .001).glow(.25).mirror(); s.group(.0085, LEATHER).cone("head", .05, b + .22, f + .24, .16, b + .50, f + .38, .016, .011, 0x4a3428, .004).mirror().cone("head", .16, b + .50, f + .38, .24, b + .46, f + .64, .011, .006, 0x4a3428, .004).mirror();
        s.group(.0150, LEATHER); manylegs(s, c, .075, .052, .034, LEATHER, 1, 0x3a2620);
        Model m = Cast.model(r, s, 1.5); m.crawl = c; return m;
    }

    // ------------------------------------------------------------ the dragon
    static Model dragon() {
        Quad q = new Quad(); q.len = 1.40; q.leg = .82; q.depth = .34; q.width = .31; q.neckUp = .78; q.neckOut = .70; q.headLen = .50; q.headDrop = .06; q.tail = 2.1; q.tailUp = -.13; q.hoof = .10; q.stride = .9;
        Rig r = q.rig("dragon"); r.get(r.id("tailA")).soft = false; r.get(r.id("tailB")).soft = false; double b = q.leg + q.depth, f = q.len / 2, hx = b + q.neckUp, hz = f + q.neckOut, ty = b + q.depth * .4, tz = -f - q.depth * .6, dy = q.tail * q.tailUp;
        r.bone("tailC", "tailB", 0, ty + dy * 2, tz - q.tail, 0, ty + dy * 2.2, tz - q.tail * 1.55, .05); r.bone("jaw", "head", 0, hx - .06, hz + .02, 0, hx - .12, hz + .46, .05);
        Wings w = new Wings(.20, b + .30, f * .42, 3.1); w.bones(r, "chest"); r.place(Models.joints("dragon"));
        Sculpt s = new Sculpt(r); s.stump = 0x9a3038;
        s.group(.0270, LEATHER).blend(.09);
        s.ball("chest", 0, b + .02, .34, .37, .43, .52, W, .12).tint(1).ball("hips", 0, b - .03, -.38, .34, .37, .52, W, .12).tint(1).ball("hips", 0, b - .20, -.02, .28, .26, .66, W, .06).tint(2).ball("chest", 0, b - .10, .62, .25, .34, .26, W, .08).tint(2);
        double[][] n = {{b + .10, f - .06, .30}, {b + .36, f + .26, .215}, {b + .60, f + .42, .170}, {hx - .02, hz - .10, .150}};
        for (int i = 0; i < 3; i++) s.cone("neck", 0, n[i][0], n[i][1], 0, n[i + 1][0], n[i + 1][1], n[i][2], n[i + 1][2], W, .08).tint(1);
        for (int i = 0; i < 3; i++) { double ox = .075; s.cone("neck", 0, n[i][0] - ox, n[i][1] + ox, 0, n[i + 1][0] - ox * .7, n[i + 1][1] + ox * .7, n[i][2] * .72, n[i + 1][2] * .72, W, .02).tint(2); }
        s.cone("tailA", 0, ty - .06, tz + .30, 0, ty + dy, tz - q.tail * .5, .27, .160, W, .10).tint(1).cone("tailB", 0, ty + dy, tz - q.tail * .5, 0, ty + dy * 2, tz - q.tail, .160, .085, W, .06).tint(1).cone("tailC", 0, ty + dy * 2, tz - q.tail, 0, ty + dy * 2.2, tz - q.tail * 1.5, .085, .030, W, .04).tint(1);
        for (int k = 0; k < 2; k++) { boolean fr = k == 0; double m = q.leg * .52, wd = q.width; if (fr) s.ball("foreL", wd * .85, q.leg + .10, f - .04, .15, .28, .20, W, .07).tint(1).mirror().cone("foreL", wd, q.leg, f - .02, wd, m, f - .01, .135, .092, W, .06).tint(1).mirror().cone("foreloL", wd, m, f - .01, wd, q.hoof, f - .03, .092, .070, W, .05).tint(1).mirror(); else s.ball("hindL", wd * .82, q.leg + .02, -f + .04, .17, .34, .29, W, .08).tint(1).mirror().cone("hindL", wd, q.leg * .85, -f + .01, wd, m, -f - .05, .150, .095, W, .06).tint(1).mirror().cone("hindloL", wd, m, -f - .05, wd, q.hoof, -f, .092, .072, W, .05).tint(1).mirror(); s.ball(fr ? "foreftL" : "hindftL", wd, .06, (fr ? f - .03 : -f) + .06, .115, .062, .165, W, .04).tint(1).mirror(); }
        s.group(.0170, LEATHER).blend(.05).ball("head", 0, hx + .02, hz + .05, .165, .150, .215, W, .06).tint(1).cone("head", 0, hx + .005, hz + .15, 0, hx - .035, hz + .47, .115, .082, W, .05).tint(1).ball("head", 0, hx + .005, hz + .505, .080, .058, .060, W, .04).tint(1).cone("head", .085, hx + .115, hz + .01, .070, hx + .070, hz + .28, .050, .026, W, .03).tint(1).mirror().ball("head", .040, hx + .045, hz + .535, .026, .022, .026, W, .015).tint(1).mirror();
        s.cone("jaw", 0, hx - .085, hz + .06, 0, hx - .115, hz + .45, .088, .056, W, .04).tint(2);
        s.group(.0120, SKIN).cone("jaw", 0, hx - .065, hz + .12, 0, hx - .080, hz + .40, .045, .028, 0xb83a48, .02);
        s.group(.0120, BONE); int horn = 0x4a3c38, tooth = 0xf0e6cc;
        s.cone("head", .095, hx + .110, hz - .02, .155, hx + .230, hz - .24, .055, .038, horn, .02).mirror().cone("head", .155, hx + .230, hz - .24, .170, hx + .270, hz - .50, .038, .007, horn, .02).mirror().cone("head", .150, hx - .01, hz - .02, .240, hx - .03, hz - .20, .036, .005, horn, .02).mirror().cone("head", .140, hx - .08, hz + .02, .200, hx - .14, hz - .12, .028, .004, horn, .02).mirror().cone("head", 0, hx + .050, hz + .47, 0, hx + .125, hz + .45, .022, .004, horn, .01);
        for (int i = 0; i < 5; i++) { double z = hz + .22 + i * .062, u = .062 + (4 - i) * .008; s.cone("head", u, hx - .055, z, u, hx - .115, z + .012, .016, .003, tooth, .003).mirror(); if (i < 4) s.cone("jaw", u * .9, hx - .085, z + .02, u * .92, hx - .035, z + .025, .014, .003, tooth, .003).mirror(); }
        for (int i = 0; i < 22; i++) { double u = i / 21.0; String bn; double y, z; if (u < .30) { double v = u / .30 * 2.999; int k = (int) v; v -= k; bn = "neck"; y = n[3 - k][0] + (n[2 - k][0] - n[3 - k][0]) * v; z = n[3 - k][1] + (n[2 - k][1] - n[3 - k][1]) * v; double R = n[3 - k][2] + (n[2 - k][2] - n[3 - k][2]) * v; y += R * .80; z -= R * .55; } else if (u < .58) { double v = (u - .30) / .28; bn = v < .5 ? "chest" : "hips"; y = b + .40 - v * .08; z = f * .62 - v * 1.45; } else { double v = (u - .58) / .42 * 1.45, k = Math.min(2, v * 2); bn = v < .5 ? "tailA" : v < 1 ? "tailB" : "tailC"; y = ty + dy * Math.min(k, 2.1) + .235 - v * .155; z = tz + .12 - q.tail * v; } double g = (.10 + .12 * Math.sin(Math.min(1, u * 1.6) * Math.PI * .8)) * (u > .85 ? .7 : 1); s.cone(bn, 0, y - .04, z, 0, y + g, z - .10 - g * .35, .046, .006, horn, .01); }
        for (int k = 0; k < 2; k++) for (int c = -1; c <= 1; c++) { double z = k == 0 ? f - .03 : -f; s.cone(k == 0 ? "foreftL" : "hindftL", q.width + c * .068, .06, z + .19, q.width + c * .080, .012, z + .30, .030, .005, horn, .006).mirror(); }
        s.group(.0150, LEATHER).fin("tailC", 0, ty + dy * 2.18, tz - q.tail * 1.36, .20, ty + dy * 2.2, tz - q.tail * 1.52, 0, ty + dy * 2.25, tz - q.tail * 1.72, .013, W, .01).tint(1).mirror();
        s.group(.0090, GLOW).ball("head", .128, hx + .058, hz + .150, .022, .028, .034, 0xffc030, .001).glow(1).mirror().ball("head", .146, hx + .058, hz + .156, .006, .026, .008, DARK, .001).mat(GLOSS).glow(0).mirror();
        w.boneTint = 1; w.skinTint = 2; w.skinTint = 1; w.sculpt(s, .0240, .085, .0165, W, 0xc8b4b0, SKIN); s.group(.03, LEATHER);
        Model m = Cast.model(r, s, 2.2); m.quad = q; m.wings = w; return m;
    }

    /** Creatures that only exist as models in art/models: this is the plain shape shown when the file is missing. */
    static Model beast(String name, double height) {
        Quad q = new Quad(); q.len = .8; q.leg = .55; q.depth = .2; q.width = .15; q.neckUp = .12; q.neckOut = .2; q.headLen = .26; q.headDrop = .06; q.tail = .4; q.tailUp = -.2; q.hoof = .07; Rig r = q.rig(name); Sculpt s = new Sculpt(r); double b = q.leg + q.depth;
        s.group(.02, FUR).ball("chest", 0, b, q.len * .3, q.width + .06, q.depth, .3, 0x6a6058, .1).ball("hips", 0, b, -q.len * .3, q.width + .05, q.depth, .3, 0x6a6058, .1).ball("head", 0, b + q.neckUp, q.len / 2 + q.neckOut + .1, .13, .13, .2, 0x6a6058, .05).cone("foreL", q.width, b, q.len / 2, q.width, .05, q.len / 2, .08, .05, 0x5a5048, .03).mirror().cone("hindL", q.width, b, -q.len / 2, q.width, .05, -q.len / 2, .08, .05, 0x5a5048, .03).mirror();
        Model m = Cast.model(r, s, height); m.quad = q; return m;
    }
    /** The iron widow: longer legs than a weaver, and a body like a lantern. */
    static Model widow() {
        Crawler c = new Crawler(); c.pairs = 4; c.high = .84; c.len = .21; c.width = .195; c.reach = .735; c.knee = .5; c.fan = .645; c.head = .2; c.belly = .5; Rig r = c.rig("iron widow"); Sculpt s = new Sculpt(r); s.group(.02, METAL).ball("hips", 0, c.high, 0, .2, .2, .2, 0x4a4e58, .05); manylegs(s, c, .04, .03, .02, METAL, 0, 0x2c3038); Model m = Cast.model(r, s, 1.6); m.crawl = c; return m;
    }
    /** A walker on two legs with wings. */
    static Model flier(Biped b, double height) { Rig r = b.rig(); Wings w = new Wings(.13, 1.386, -.08, 2.4); w.bones(r, "chest"); r.place(Models.joints("belfry drake")); w.hang = 1; w.perch = new double[][]{{-.7066, -.1973, .0275, .679}, {.1285, -.3543, .0474, .925}, {.1184, .8075, .0346, .5769}}; Sculpt s = new Sculpt(r); s.group(.03, LEATHER).ball("chest", 0, b.leg + b.torso - .1, 0, b.shoulder, .3, .2, 0x7a4038, .1).ball("head", 0, b.leg + b.torso + b.neck + b.head / 2, 0, b.head * .4, b.head / 2, b.head * .5, 0x7a4038, .02); Model m = Cast.model(r, s, height); m.wings = w; return m; }
    static Model manticore() { Quad q = new Quad(); q.tail = .9; q.tailUp = .4; q.hoof = .07; Rig r = q.rig("cave manticore"); r.get(r.id("tailA")).soft = false; r.get(r.id("tailB")).soft = false; Wings w = new Wings(.17, 1.07, .2, 2.1); w.bones(r, "chest"); r.place(Models.joints("cave manticore")); w.perch = new double[][]{{-.4353, -.7555, .189, .4517}, {-.02, .3391, .1342, .9309}, {.2853, .7606, -.018, .5829}}; Sculpt s = new Sculpt(r); s.group(.03, FUR).ball("chest", 0, q.leg + q.depth, .3, .25, .3, .4, 0x8a4a34, .1); Model m = Cast.model(r, s, 2.0); m.quad = q; m.wings = w; return m; }
    /** Three heads: the middle one is the usual neck and head, the others grow beside it. */
    static Model hydra() { Quad q = new Quad(); q.tail = 1.3; q.hoof = .07; q.width = .5; Rig r = q.rig("catacomb hydra"); r.get(r.id("tailA")).soft = false; r.get(r.id("tailB")).soft = false; for (int i = 1; i >= -1; i -= 2) { String n = i > 0 ? "L" : "R"; r.bone("side" + n, "chest", i * .3, 1.1, .7, i * .7, 1.9, .5, .12).cut(.16).bone("snout" + n, "side" + n, i * .7, 1.9, .5, i * 1.1, 1.7, .6, .09); } r.place(Models.joints("catacomb hydra")); Sculpt s = new Sculpt(r); s.group(.03, LEATHER).ball("chest", 0, q.leg + q.depth, .3, .4, .4, .5, 0x4a6a5a, .1); Model m = Cast.model(r, s, 2.45); m.quad = q; return m; }
    /** A moth: a body, a head and four wings. */
    static Model moth(String name, double height) { Rig r = new Rig(); r.bone("hips", null, 0, height * .55, 0, 0, height * .2, 0, .10).bone("head", "hips", 0, height * .66, 0, 0, height * .8, 0, .08); for (int i = 1; i >= -1; i -= 2) { String n = i > 0 ? "L" : "R"; r.bone("flap" + n, "hips", i * .08, height * .66, 0, i * height * .48, height * .84, 0, .04).cut(.05).bone("low" + n, "hips", i * .1, height * .52, 0, i * height * .38, height * .3, 0, .04).cut(.05); } r.place(Models.joints(name)); Sculpt s = new Sculpt(r); s.group(.02, FUR).ball("hips", 0, height * .45, 0, .12, .3, .12, 0xb8a8c8, .05); return Cast.model(r, s, height); }
    /** Small relatives and companions: everything about them comes from their model. */
    private static Wings wings(String n) { var j = Models.joints(n); double[] a = j.get("wingAL"), c = j.get("wingCL"); Wings w = new Wings(a[0], a[1], a[2], Math.hypot(c[3] - a[0], c[4] - a[1])); double[] p = j.get("perchA"), q = j.get("perchB"), r = j.get("perchC"); if (p != null) w.perch = new double[][]{Arrays.copyOf(p, 4), Arrays.copyOf(q, 4), Arrays.copyOf(r, 4)}; return w; }
    private static Rig stiff(Rig r) { r.get(r.id("tailA")).soft = false; r.get(r.id("tailB")).soft = false; return r; }
    static Model flier(String n, Biped b, double height) { Rig r = b.rig(); Wings w = wings(n); w.bones(r, "chest"); r.place(Models.joints(n)); w.hang = 1; Sculpt s = new Sculpt(r); s.group(.03, LEATHER).ball("chest", 0, b.leg + b.torso * .8, 0, b.shoulder, b.torso * .5, .1, 0x7a4038, .1); Model m = Cast.model(r, s, height); m.wings = w; return m; }
    /** Two legs and small wings, like a hen. */ static Model bird(String n, double height) { Rig r = Cast.henRig().place(Models.joints(n)); Sculpt s = new Sculpt(r); s.group(.02, FUR).ball("hips", 0, height * .5, 0, height * .2, height * .2, height * .25, 0xc8a878, .05); return Cast.model(r, s, height); }
    static Model winged(String n, double height) { Quad q = new Quad(); q.hoof = .07; Rig r = stiff(q.rig(n)); Wings w = wings(n); w.bones(r, "chest"); r.place(Models.joints(n)); Sculpt s = new Sculpt(r); s.group(.03, FUR).ball("chest", 0, q.leg + q.depth, 0, .1, .1, .2, 0x8a4a34, .1); Model m = Cast.model(r, s, height); m.quad = q; m.wings = w; return m; }
    static Model heads(String n, double height) { Quad q = new Quad(); q.hoof = .07; Rig r = stiff(q.rig(n)); var j = Models.joints(n); for (int i = 1; i >= -1; i -= 2) { String k = i > 0 ? "L" : "R"; if (j.containsKey("side" + k)) r.bone("side" + k, "chest", i * .1, .4, .3, i * .2, .7, .2, .06).cut(.08).bone("snout" + k, "side" + k, i * .2, .7, .2, i * .3, .6, .3, .05); } r.place(j); Sculpt s = new Sculpt(r); s.group(.03, LEATHER).ball("chest", 0, q.leg + q.depth, 0, .1, .1, .2, 0x4a6a5a, .1); Model m = Cast.model(r, s, height); m.quad = q; return m; }
    static Model crawler(String n, double height) { Crawler c = new Crawler(); c.pairs = 0; var j = Models.joints(n); while (j.containsKey("leg" + c.pairs + "L")) c.pairs++; double k = height / 1.6; c.high = .84 * k; c.knee = .5 * k; c.head = .2 * k; c.belly = .5 * k; Rig r = c.rig(n); Sculpt s = new Sculpt(r); s.group(.02, METAL).ball("hips", 0, c.high, 0, .1 * k, .1 * k, .1 * k, 0x4a4e58, .05); Model m = Cast.model(r, s, height); m.crawl = c; return m; }
    static Model walker(Biped b, double height) {
        Rig r = b.rig(); Sculpt s = new Sculpt(r); double sh = b.leg + b.torso; s.group(.03, CLOTH).ball("chest", 0, sh - .15, 0, b.shoulder, .3, .2, 0x5a5048, .1).ball("hips", 0, b.leg, 0, b.shoulder * .8, .25, .18, 0x5a5048, .1).ball("head", 0, sh + b.neck + b.head / 2, 0, b.head * .4, b.head / 2, b.head * .4, 0x8a8078, .02);
        return Cast.model(r, s, height);
    }
}
