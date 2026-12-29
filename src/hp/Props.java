package hp;

import static hp.Blocks.*;

import java.util.*;

/**
 * Furnishings: anvils, looms, stalls, banners, coffins and everything else that is more than a cube. Each one is a list of
 * simple parts inside a cell (some reach beyond it) that looks towards +z. A voxel's shape bits hold the side it faces
 * (0 -x, 1 +x, 2 -z, 3 +z) and one of 16 dyes. The same parts are used for the world, for icons and for collisions.
 */
public final class Props {
    public static final int FIRST = 128, ANVIL = 128, BARREL = 129, CRATE = 130, TABLE = 131, CHAIR = 132, CAULDRON = 133, ALTAR = 134, LOOM = 135, EASEL = 136, WHEEL = 137, VASES = 138, HAY = 139, SIGN = 140, BANNER = 141,
        FLOWERBOX = 142, RACK = 143, GOODS = 144, SCARECROW = 145, GRINDSTONE = 146, HIVE = 147, THRONE = 148, RUG = 149, CANDLES = 150, LECTERN = 151, TELESCOPE = 152, FISHRACK = 153, DOLLS = 154, SACKS = 155, LOGPILE = 156,
        BREAD = 157, DUMMY = 158, SHRUB = 159, LAMPPOST = 160, TROUGH = 161, STATUE = 162, BELL = 163, BRAZIER = 164, COFFIN = 165, WEB = 166, BONEPILE = 167, CHAIN = 168, BARS = 169, SPIKES = 170, HARP = 171, MAPTABLE = 172, BOTTLES = 173, LAST = 173;
    /** Crops, drawn as plants. */
    public static final int WHEAT = 176, CABBAGE = 177, PUMPKIN = 178, CARROT = 179, GRAPES = 180, CROPS = 180;

    /** Things that hang on walls or stand on roofs: window dressing, timber framing, ivy, railings; and what town walls are made of. */
    public static final int FIRST2 = 181, SHUTTERS = 181, WINDOWBOX = 182, BRACE = 183, BRACE_L = 184, BRACE_R = 185, STUD = 186, IVY = 187, CORBEL = 188, RAILING = 189, FINIAL = 190, VANE = 191, CHIMNEYPOT = 192, PENNANT = 193, PALISADE = 194, PALISADE_TOP = 195, REEDWALL = 196, WALL_LAMP = 197, LAST2 = 197;

    /** What hangs from the sign of each trade. */ static final int[] SHOWN = {ANVIL, BREAD, ALTAR, DUMMY, EASEL, WHEEL, BOTTLES, HARP, HIVE, TELESCOPE, BARREL, CANDLES, FISHRACK, SHRUB, DOLLS, CRATE};
    public static final int[] DYE = {0xf0e6d0, 0xc8393a, 0x2f62b4, 0xe8b43c, 0x3f8f4e, 0x6f3f9e, 0x2b8f92, 0xd8772c, 0xee9ab4, 0x34343f, 0xfafafa, 0x7a5236, 0x8cc8ea, 0x8a2f4a, 0x7f8f3a, 0x8f959f};
    public static final String[] DYES = {"cream", "red", "blue", "golden", "green", "purple", "teal", "orange", "pink", "black", "white", "brown", "sky blue", "wine red", "olive", "grey"};

    /** How high one sits on a thing, or 0 if nobody sits on it. */ public static double seat(int id) { return id == CHAIR ? .53 : id == THRONE ? .54 : Home.seat(id); }
    static final int BOX = 0, ROD = 1, BALL = 2, GEM = 3;
    /** kind, then x0 y0 z0 x1 y1 z1 and two radii for rods; sides of a rod; texture layer, colour, glow; dye: 1 takes the block's dye, 2 a darker shade of it. */
    record Part(int kind, double[] p, int n, int tex, int col, double glow, int dye) { }

    /** One kind of furnishing. */
    static final class Prop { final ArrayList<Part> parts = new ArrayList<>(); float[][] solid; private int tex, col = 0xffffff, dye; private double glow;
        private Prop c(int c) { col = c; tex = 0; glow = 0; dye = 0; return this; } private Prop t(int t, int c) { col = c; tex = t; glow = 0; dye = 0; return this; } private Prop d(int k) { dye = k; return this; } private Prop g(double g) { glow = g; return this; }
        private Prop box(double... p) { parts.add(new Part(BOX, p, 0, tex, col, glow, dye)); return this; }
        /** A box by its middle and half sizes. */ private Prop mid(double x, double y, double z, double a, double b, double c) { return box(x - a, y - b, z - c, x + a, y + b, z + c); }
        private Prop rod(int n, double x0, double y0, double z0, double x1, double y1, double z1, double r0, double r1) { parts.add(new Part(ROD, new double[]{x0, y0, z0, x1, y1, z1, r0, r1}, n, tex, col, glow, dye)); return this; }
        private Prop up(int n, double x, double z, double... yr) { for (int i = 0; i + 3 < yr.length; i += 2) if (yr[i + 2] > yr[i]) rod(n, x, yr[i], z, x, yr[i + 2], z, yr[i + 1], yr[i + 3]); return this; }
        private Prop ball(double x, double y, double z, double r, double h) { parts.add(new Part(BALL, new double[]{x, y, z, r, h}, 0, 0, col, glow, dye)); return this; }
        private Prop gem(double x, double y, double z, double dx, double dy, double dz, double len, double r) { parts.add(new Part(GEM, new double[]{x, y, z, dx, dy, dz, len, r}, 0, 0, col, glow, dye)); return this; }
        /** Two or four copies of a leg-like box at both sides. */ private Prop legs(double a, double b, double r, double y0, double y1) { for (int i = 0; i < 4; i++) { double x = i < 2 ? a : 1 - a, z = i % 2 == 0 ? b : 1 - b; mid(x, (y0 + y1) / 2, z, r, (y1 - y0) / 2, r); } return this; }
        private Prop solid(double... b) { solid = new float[b.length / 6][6]; for (int i = 0; i < b.length; i++) solid[i / 6][i % 6] = (float) b[i]; return this; }
        /** Copies all parts of another prop, smaller and moved. */ private Prop with(Prop o, double x, double y, double z, double k) { for (Part q : o.parts) { double[] p = q.p.clone(); if (q.kind == BOX) for (int i = 0; i < 6; i++) p[i] = (p[i] - (i % 3 == 1 ? 0 : .5)) * k + (i % 3 == 0 ? x : i % 3 == 1 ? y : z); else { for (int i = 0; i < 3; i++) p[i] = (p[i] - (i == 1 ? 0 : .5)) * k + (i == 0 ? x : i == 1 ? y : z); if (q.kind == ROD) { for (int i = 3; i < 6; i++) p[i] = (p[i] - (i == 4 ? 0 : .5)) * k + (i == 3 ? x : i == 4 ? y : z); p[6] *= k; p[7] *= k; } else if (q.kind == BALL) { p[3] *= k; p[4] *= k; } else { p[6] *= k; p[7] *= k; } } parts.add(new Part(q.kind, p, q.n, q.tex, q.col, q.glow, q.dye)); } return this; } }

    private static final Prop[] ALL = new Prop[256]; private static final Prop[] EMBLEM = new Prop[16];
    private static final int WOOD = 0xb0804e, DARK = 0x6a4830, IRON = 0x5c6070, STEEL = 0xaab2be, GOLDEN = 0xe8b848, STRAW = 0xe0bc62, PALE = 0xe8d8b4, CLAYC = 0xc0714e;

    private static Prop p(int id) { return ALL[id] = new Prop(); }
    private static Prop oak(Prop p) { return p.t(X_P_OAK, 0xffffff); }

    // Shared by the placed station and its inventory mesh.
    private static void workbench(Prop q) {
        final int iron=0x43434a, brass=0xbb8544, walnut=0x794329;
        oak(q).box(.012,.835,.012,.988,.947,.988).legs(.135,.115,.063,.02,.835)
              .box(.09,.145,.117,.91,.205,.883);
        q.t(X_P_PINE,0xd4bfa9).box(.112,.635,.108,.888,.836,.892);
        q.c(iron).legs(.135,.115,.068,.002,.072).legs(.135,.115,.067,.565,.61);
        for (int side : new int[]{-1,1}) {
            double x=.5+.401*side, a=.5+.451*side, b=.5+.424*side;
            q.t(X_P_OAK,0xeacda7).mid(x,.699,.5,.039,.118,.41);
            q.t(X_BENCH_SIDE,0xffffff).mid(.5,.734,b,.294,.093,.045);
            q.c(iron).mid(.5,.61,b,.376,.026,.039);
            for(double u:new double[]{.135,.865}) {
                q.c(iron).mid(u,.903,.5+.476*side,.036,.058,.016);
                q.c(brass).mid(u,.9,.5+.494*side,.014,.014,.005);
            }
            // Mallet on one end, forged hammer on the other.
            q.c(walnut).rod(8,a,.276,.29,a,.705,.29,.032,.023);
            q.c(brass).mid(a,.307,.29,.033,.014,.033).mid(a,.611,.29,.037,.024,.036);
            q.c(side<0?0xaf7641:iron).mid(a,.706,.29,.043,.059,.111);
            q.c(side<0?0x614330:STEEL).mid(a,.706,.179,.046,.062,.018);
            // Socket chisels held by a brass loop.
            for(int j=0;j<2;j++) {
                double z=.53+j*.155, y=.295+j*.058;
                q.c(j==0?0xad532b:0xb2682d).rod(7,a,.593,z,a,.798-j*.04,z,.027,.038);
                q.c(brass).mid(a,.59,z,.039,.026,.038);
                q.c(iron).mid(a,(.572+y)/2,z,.016,(.572-y)/2,.021);
                q.c(STEEL).mid(a,y,z,.013,.043,.038-j*.009);
            }
            q.c(iron).mid(.5+.425*side,.586,.51,.019,.027,.317);
            double u=side<0?.33:.67;
            for(int j:new int[]{-1,1}) {
                q.c(brass).mid(u+j*.052,.594,a,.017,.017,.038);
                q.c(iron).rod(6,u+j*.046,.626,a,u-j*.066,.269,a,.016,.02);
                q.c(STEEL).rod(6,u+j*.046,.626,a,u+j*.016,.658,a,.016,.012);
            }
            q.c(brass).mid(u,.483,a,.026,.024,.023);
        }
        // Tied stock on the shelf.
        for(int j=0;j<3;j++) q.t(X_P_BIRCH,0xe0c09c).mid(.49,.226+j*.043,.34,.34-j*.038,.021,.094);
        q.c(0x553627).mid(.38,.271,.34,.017,.07,.1);
        // Plan, curled edge, weights, rule and pencil.
        q.c(0xefe3bb).box(.185,.947,.136,.827,.954,.829);
        q.t(X_BENCH_TOP,0xffffff).box(.137,.954,.18,.791,.961,.86);
        q.c(0xe4d5ae).rod(9,.158,.974,.176,.158,.974,.865,.024,.024);
        for(double z:new double[]{.21,.83}) q.c(brass).up(8,.76,z,.961,.018,.976,.018);
        q.c(0xc18a41).box(.836,.948,.08,.907,.97,.735);
        for(int j=0;j<12;j++) q.c(0x503726).mid(.848,.971,.113+j*.052,j%3==0?.013:.007,.002,.003);
        q.c(0x842a20).rod(6,.303,.966,.093,.656,.966,.107,.013,.013);
        q.c(PALE).rod(6,.656,.966,.107,.69,.966,.108,.013,.002);
    }

    static {
        workbench(p(BENCH));
        double S = .5;
        p(ANVIL).t(X_LOGTOP, 0xffffff).c(DARK).up(9, S, S, 0, .30, .34, .27).c(IRON).mid(S, .40, S, .24, .06, .15).mid(S, .52, S, .13, .08, .09).mid(S, .68, S, .30, .09, .13).c(0x8a90a0).mid(S, .772, S, .30, .008, .13).c(IRON).rod(7, .80, .69, S, 1.06, .74, S, .09, .012).c(0xff9a40).g(.9).mid(.40, .795, S, .10, .016, .035).solid(.16, 0, .30, .86, .78, .70);
        p(BARREL).c(0x9a6c40).up(12, S, S, 0, .30, .22, .38, .50, .41, .78, .38, 1.0, .30).c(0x55402e).up(12, S, S, .985, .26, .995, .26).c(IRON).up(12, S, S, .16, .372, .24, .390).up(12, S, S, .74, .394, .82, .375).solid(.12, 0, .12, .88, 1, .88);
        oak(p(CRATE)).box(.08, .04, .08, .92, .80, .92).c(DARK); { Prop q = ALL[CRATE]; for (int i = 0; i < 4; i++) { double x = i < 2 ? .09 : .91, z = i % 2 == 0 ? .09 : .91; q.mid(x, .42, z, .055, .42, .055); } for (double y : new double[]{.07, .78}) q.box(.04, y, .035, .96, y + .09, .085).box(.04, y, .915, .96, y + .09, .965).box(.035, y, .04, .085, y + .09, .96).box(.915, y, .04, .965, y + .09, .96); q.solid(.05, 0, .05, .95, .86, .95); }
        oak(p(TABLE)).box(0, .76, 0, 1, .86, 1).c(DARK).legs(.12, .12, .055, 0, .76).solid(0, .70, 0, 1, .86, 1, .06, 0, .06, .2, .7, .2, .8, 0, .8, .94, .7, .94);
        oak(p(CHAIR)).box(.20, .42, .20, .80, .49, .80).c(DARK).legs(.25, .25, .04, 0, .43).mid(.25, .78, .25, .035, .32, .035).mid(.75, .78, .25, .035, .32, .035).c(WOOD).box(.22, .66, .225, .78, .78, .265).box(.22, .90, .225, .78, 1.05, .265).c(0xffffff).d(1).box(.24, .49, .26, .76, .53, .78).solid(.2, 0, .2, .8, .5, .8, .2, .5, .2, .8, 1.05, .3);
        p(CAULDRON).c(0x3c3e4a).up(14, S, S, .16, .20, .24, .36, .50, .42, .74, .37, .80, .41, .84, .41).c(0x7ae08a).g(.65).up(14, S, S, .775, .36, .79, .355).c(0xb8ffb0).g(.8).ball(.40, .78, .44, .05, .04).ball(.60, .78, .58, .07, .05).ball(.55, .78, .36, .035, .03).c(IRON).rod(5, .22, 0, .30, .26, .26, .34, .035, .045).rod(5, .78, 0, .30, .74, .26, .34, .035, .045).rod(5, .5, 0, .82, .5, .26, .76, .035, .045).c(0xff8a30).g(1).ball(.42, .01, .46, .10, .10).ball(.60, .01, .52, .08, .08).solid(.10, 0, .10, .90, .84, .90);
        p(ALTAR).t(X_BR_SLATE, 0xb8b4d8).box(.10, 0, .10, .90, .14, .90).box(.24, .14, .24, .76, .62, .76).t(X_RUNE, 0xffffff).g(.5).box(.08, .62, .08, .92, .78, .92).c(0x4a2a78).box(.30, .781, .02, .70, .80, .98).box(.30, .46, .005, .70, .79, .03).c(GOLDEN).box(.30, .44, .004, .70, .47, .034).c(0xf4ead0).box(.32, .80, .34, .495, .85, .68).box(.505, .80, .34, .68, .85, .68).c(0x7a2f3a).box(.30, .795, .32, .70, .812, .70).c(0x9a7aff).g(1).gem(.5, 1.10, .5, 0, 1, 0, .26, .085).gem(.5, 1.14, .5, 0, -1, 0, .20, .085).c(0x7af0ff).g(1).gem(.16, .98, .22, 0, 1, 0, .12, .035).gem(.86, 1.06, .26, 0, 1, 0, .12, .035).gem(.80, .94, .84, 0, 1, 0, .12, .035).solid(.08, 0, .08, .92, .80, .92);
        oak(p(LOOM)).box(.06, 0, .30, .16, 1.30, .42).box(.84, 0, .30, .94, 1.30, .42).box(.06, .30, .42, .16, .40, .95).box(.84, .30, .42, .94, .40, .95).box(.06, 0, .85, .16, .40, .95).box(.84, 0, .85, .94, .40, .95).c(DARK).rod(8, .02, 1.22, .36, .98, 1.22, .36, .055, .055).rod(8, .04, .42, .90, .96, .42, .90, .05, .05).c(0xffffff).d(1).box(.20, .44, .44, .80, .46, .90).box(.20, .45, .40, .80, .80, .425).c(0xf4ecd8); { Prop q = ALL[LOOM]; for (int i = 0; i < 13; i++) q.box(.21 + i * .046, .80, .405, .222 + i * .046, 1.20, .415); q.c(0xffffff).d(2).box(.20, .56, .398, .80, .60, .428).box(.20, .68, .398, .80, .71, .428).solid(.04, 0, .28, .96, 1.3, .95); }
        p(EASEL).c(WOOD).rod(5, .22, 0, .66, .42, 1.42, .40, .025, .02).rod(5, .78, 0, .66, .58, 1.42, .40, .025, .02).rod(5, .5, 0, .10, .5, 1.36, .38, .025, .02).box(.18, .50, .53, .82, .55, .63).c(DARK).box(.20, .56, .45, .80, 1.20, .48).c(0xfaf4e4).box(.23, .59, .478, .77, 1.17, .492).c(0x8cc8ea).box(.24, .88, .49, .76, 1.16, .496).c(0xffffff).d(1).box(.24, .72, .49, .76, .88, .497).c(0x5f9a4a).box(.24, .60, .49, .76, .74, .498).c(0xf2c04a).ball(.62, 1.02, .47, .055, .055).c(0x7a5236).box(.36, .66, .49, .385, .84, .501).c(0x3f7a44).ball(.372, .82, .455, .075, .10).c(0xb08050).box(.60, .555, .56, .80, .575, .70).c(0xc8393a).ball(.66, .57, .62, .022, .015).c(0x2f62b4).ball(.71, .57, .66, .022, .015).c(0xe8b43c).ball(.75, .57, .61, .022, .015).solid(.18, 0, .30, .82, 1.3, .62);
        p(WHEEL).c(DARK).up(12, S, S, .02, .36, .12, .36).c(WOOD).up(8, S, S, .12, .06, .52, .06).c(0x8a8078).up(14, S, S, .52, .25, .57, .25).c(CLAYC).up(12, S, S, .57, .10, .62, .15, .74, .19, .84, .13, .90, .11, .96, .15).c(0x7a4030).up(12, S, S, .955, .11, .958, .11).c(WOOD).box(.08, .40, .02, .92, .46, .20).legs(.14, .10, .03, 0, .42).c(PALE).ball(.24, .46, .11, .07, .09).solid(.10, 0, .02, .90, .92, .90);
        p(VASES).c(0xffffff).d(1).up(12, .34, .36, 0, .10, .10, .20, .34, .24, .56, .14, .66, .10, .76, .15).c(0x33241e).up(12, .34, .36, .755, .11, .758, .11).c(GOLDEN).up(12, .34, .36, .34, .243, .39, .232).c(CLAYC).up(10, .72, .40, 0, .09, .08, .15, .24, .17, .40, .09, .46, .12).c(0xf4e8d0).up(10, .72, .40, .20, .172, .26, .172).c(0xffffff).d(2).up(10, .54, .74, 0, .10, .12, .17, .24, .16, .34, .08, .50, .06, .54, .10).c(0xffffff).up(10, .54, .74, .13, .173, .17, .176).solid(.10, 0, .12, .90, .60, .92);
        p(HAY).t(X_THATCH, 0xffffff).box(0, 0, .04, 1, .86, .96).c(0xa8743c).box(.24, -.004, .03, .30, .868, .97).box(.70, -.004, .03, .76, .868, .97).solid(0, 0, .04, 1, .86, .96);
        p(FLOWERBOX).c(DARK).box(.02, 0, .30, .98, .26, .70).c(WOOD).box(0, .22, .27, 1, .29, .73).c(0x4e3626).box(.05, .27, .33, .95, .30, .67); { Prop q = ALL[FLOWERBOX]; Random r = new Random(4); for (int i = 0; i < 13; i++) { double x = .10 + i * .066, z = .40 + r.nextDouble() * .2, h = .40 + r.nextDouble() * .14; q.c(0x4c8f3e).rod(4, x, .28, z, x, h, z, .014, .010).ball(x, .30, z, .055, .06); if (i % 3 == 0) q.c(0xffffff).d(1); else q.c(i % 3 == 1 ? 0xfaf0e0 : 0xf2c04a); q.ball(x, h - .01, z, .050, .045); } q.solid(0, 0, .28, 1, .29, .72); }
        oak(p(RACK)).box(.02, 0, .04, .98, .08, .34).box(.02, .30, .04, .98, .37, .16).box(.02, .96, .04, .98, 1.03, .16).c(DARK).box(.02, 0, .02, .09, 1.12, .12).box(.91, 0, .02, .98, 1.12, .12).c(STEEL).box(.22, .30, .19, .28, 1.12, .205).c(GOLDEN).box(.16, .28, .175, .34, .31, .22).c(DARK).box(.235, .10, .18, .265, .28, .215).rod(6, .50, .08, .20, .50, 1.22, .20, .02, .02).c(STEEL).gem(.50, 1.18, .20, 0, 1, 0, .22, .045).c(DARK).rod(6, .74, .08, .20, .74, 1.05, .20, .02, .02).c(STEEL).box(.74, .84, .185, .90, 1.06, .215).box(.70, .92, .185, .74, 1.00, .215).solid(0, 0, 0, 1, 1.1, .36);
        for (int k = 0; k < 1; k++) { Prop q = oak(p(GOODS)).box(.03, .10, .06, .97, .36, .94).c(DARK).box(0, .30, .03, 1, .38, .07).box(0, .30, .93, 1, .38, .97).box(0, .30, .03, .04, .38, .97).box(.96, .30, .03, 1, .38, .97).box(.48, .30, .03, .52, .38, .97).legs(.10, .12, .05, 0, .12); Random r = new Random(8); for (int i = 0; i < 9; i++) { q.c(0xffffff).d(i % 4 == 3 ? 2 : 1).ball(.15 + i % 3 * .13, .34 + r.nextDouble() * .03, .20 + i / 3 * .29, .085, .095); q.c(i % 3 == 0 ? 0xe8b43c : i % 3 == 1 ? 0xd8772c : 0x8fae48).ball(.64 + i % 3 * .12, .34 + r.nextDouble() * .03, .20 + i / 3 * .29, .080, .085); } q.solid(0, 0, .03, 1, .40, .97); }
        p(SCARECROW).c(DARK).rod(6, .5, 0, .5, .5, 1.55, .5, .035, .03).rod(6, -.02, 1.18, .5, 1.02, 1.18, .5, .028, .028).c(0xffffff).d(1).up(8, S, S, .66, .22, .90, .17, 1.24, .15, 1.30, .07).rod(7, .10, 1.18, .5, .40, 1.20, .5, .075, .09).rod(7, .90, 1.18, .5, .60, 1.20, .5, .075, .09).c(STRAW).ball(.06, 1.16, .5, .07, .06).ball(.94, 1.16, .5, .07, .06).up(8, S, S, .56, .17, .68, .20).c(0xe8d0a0).up(10, S, S, 1.30, .08, 1.38, .15, 1.50, .16, 1.60, .10).c(0x2e2420).mid(.44, 1.47, .655, .018, .024, .012).mid(.56, 1.47, .655, .018, .024, .012).box(.42, 1.385, .640, .58, 1.40, .655).c(0xd8a848).up(12, S, S, 1.58, .30, 1.605, .30).up(10, S, S, 1.60, .16, 1.78, .06).solid(.42, 0, .42, .58, 1.6, .58);
        p(GRINDSTONE).c(DARK).rod(6, .24, 0, .20, .24, .62, .5, .04, .035).rod(6, .24, 0, .80, .24, .62, .5, .04, .035).rod(6, .76, 0, .20, .76, .62, .5, .04, .035).rod(6, .76, 0, .80, .76, .62, .5, .04, .035).c(0xa8a49c).rod(16, .40, .60, .5, .60, .60, .5, .31, .31).c(0x8c887f).rod(16, .60, .60, .5, .605, .60, .5, .31, .12).rod(16, .40, .60, .5, .395, .60, .5, .31, .12).c(IRON).rod(6, .14, .60, .5, .86, .60, .5, .03, .03).rod(5, .86, .60, .5, .86, .42, .5, .022, .022).rod(5, .86, .42, .5, .98, .42, .5, .022, .022).solid(.2, 0, .18, .8, .9, .82);
        p(HIVE).c(DARK).legs(.24, .24, .045, 0, .22).c(WOOD).box(.12, .20, .12, .88, .26, .88).c(0xdcae50).up(12, S, S, .26, .32, .38, .36, .52, .35, .66, .29, .80, .18, .90, .04).c(0xb88a3a).up(12, S, S, .36, .366, .39, .368).up(12, S, S, .50, .358, .53, .356).up(12, S, S, .64, .306, .67, .294).c(0x3a2a18).ball(.5, .34, .83, .06, .07).c(0xf2c04a).ball(.36, .72, .88, .018, .015).ball(.70, .92, .74, .018, .015).ball(.58, .58, .95, .018, .015).solid(.12, 0, .12, .88, .86, .88);
        p(THRONE).t(X_MARBLE, 0xffffff).box(0, 0, .02, 1, .12, 1).box(.10, .12, .10, .90, .46, .86).box(.10, .46, .10, .22, .80, .80).box(.78, .46, .10, .90, .80, .80).box(.10, .46, .06, .90, 1.70, .20).c(0xffffff).d(1).box(.22, .46, .20, .78, .54, .84).box(.22, .54, .20, .78, 1.50, .235).c(GOLDEN).box(.08, .79, .08, .24, .85, .84).box(.76, .79, .08, .92, .85, .84).box(.08, 1.66, .04, .92, 1.74, .22).gem(.12, 1.72, .13, 0, 1, 0, .28, .06).gem(.88, 1.72, .13, 0, 1, 0, .28, .06).gem(.5, 1.74, .13, 0, 1, 0, .42, .08).c(0xffffff).d(1).g(.3).gem(.5, 1.60, .22, 0, 0, 1, .06, .07).solid(.06, 0, .06, .94, .5, .9, .06, .5, .06, .94, 1.7, .22);
        p(RUG).c(0xffffff).d(1).box(0, 0, 0, 1, .035, 1).c(GOLDEN).box(.10, .034, 0, .15, .040, 1).box(.85, .034, 0, .90, .040, 1).c(0xffffff).d(2).box(.34, .034, .34, .66, .041, .66).c(PALE).box(.42, .040, .42, .58, .045, .58).solid();
        p(CANDLES).c(GOLDEN).up(10, S, S, 0, .20, .04, .20).c(0xf6ecd4).up(8, .5, .5, .04, .055, .40, .050).up(8, .34, .56, .04, .05, .26, .045).up(8, .62, .40, .04, .05, .19, .045).up(8, .60, .62, .04, .04, .30, .036).c(0xffd070).g(1).gem(.5, .43, .5, 0, 1, 0, .12, .028).gem(.34, .29, .56, 0, 1, 0, .12, .026).gem(.62, .22, .40, 0, 1, 0, .11, .026).gem(.60, .33, .62, 0, 1, 0, .11, .024).solid();
        oak(p(LECTERN)).box(.28, 0, .28, .72, .08, .72).box(.42, .08, .42, .58, .80, .58).box(.14, .78, .22, .86, .86, .74).c(0xffffff).d(1).box(.18, .86, .26, .82, .88, .70).c(0xf6ecd4).box(.21, .88, .28, .49, .92, .68).box(.51, .88, .28, .79, .92, .68).c(0x5a4a3a); { Prop q = ALL[LECTERN]; for (int i = 0; i < 5; i++) q.box(.25, .919, .33 + i * .06, .45, .923, .345 + i * .06).box(.55, .919, .33 + i * .06, .72 + i % 2 * .03, .923, .345 + i * .06); q.solid(.16, 0, .24, .84, .9, .74); }
        p(TELESCOPE).c(DARK).rod(6, .5, .74, .5, .18, 0, .24, .025, .03).rod(6, .5, .74, .5, .82, 0, .24, .025, .03).rod(6, .5, .74, .5, .5, 0, .86, .025, .03).c(GOLDEN).ball(.5, .72, .5, .07, .09).rod(12, .5, .70, .20, .5, 1.02, .58, .055, .075).rod(12, .5, 1.02, .58, .5, 1.36, .98, .095, .105).c(0x2f62b4).rod(12, .5, 1.03, .59, .5, 1.10, .67, .10, .102).c(0xbfe8ff).g(.35).rod(12, .5, 1.36, .98, .5, 1.362, .982, .092, .092).solid(.3, 0, .3, .7, 1.1, .7);
        p(FISHRACK).c(DARK).rod(6, .06, 0, .5, .06, 1.30, .5, .04, .035).rod(6, .94, 0, .5, .94, 1.30, .5, .04, .035).rod(6, 0, 1.24, .5, 1, 1.24, .5, .03, .03).rod(6, 0, .84, .5, 1, .84, .5, .025, .025); { Prop q = ALL[FISHRACK]; for (int i = 0; i < 4; i++) { double x = .20 + i * .2, y = i % 2 == 0 ? 1.20 : 1.18; q.c(i % 2 == 0 ? 0x8fb4c8 : 0xd89a6a).rod(6, x, y, .5, x, y - .12, .5, .012, .055).rod(6, x, y - .12, .5, x, y - .30, .5, .055, .018).box(x - .05, y - .37, .49, x + .05, y - .29, .51); } q.c(PALE).box(.10, .42, .44, .90, .82, .56).solid(0, 0, .42, 1, 1.3, .58); }
        oak(p(DOLLS)).box(.02, 0, .05, .98, .07, .50).box(.02, .52, .05, .98, .58, .46).box(.02, 1.02, .05, .98, 1.08, .46).box(.02, 0, .03, .08, 1.12, .50).box(.92, 0, .03, .98, 1.12, .50).c(DARK).box(.06, .06, .03, .94, 1.04, .06); { Prop q = ALL[DOLLS]; int[] rb = {0xc8393a, 0x2f62b4, 0x3f8f4e, 0x6f3f9e, 0xe8b43c, 0xee9ab4}, hr = {0x2a2024, 0x6a3a22, 0xe0b860, 0x2a2024, 0xa8442a, 0x3a2a3a}; for (int i = 0; i < 6; i++) { double x = .22 + i % 3 * .28, y = i < 3 ? .58 : .07, z = .28; q.c(rb[i]).up(8, x, z, y, .085, y + .10, .070, y + .19, .035).c(0xf8e4d4).ball(x, y + .20, z, .062, .10).c(hr[i]).ball(x, y + .235, z - .012, .068, .085).ball(x - .055, y + .27, z - .01, .028, .035).ball(x + .055, y + .27, z - .01, .028, .035).c(0xc8393a).mid(x, y + .213, z + .063, .009, .004, .004).c(0x201820).mid(x - .024, y + .235, z + .059, .007, .008, .004).mid(x + .024, y + .235, z + .059, .007, .008, .004); } q.solid(0, 0, 0, 1, 1.1, .5); }
        p(SACKS).c(0xcdb184).up(9, .34, .40, 0, .22, .10, .27, .34, .24, .48, .10, .54, .07, .60, .11).up(9, .70, .56, 0, .20, .10, .25, .28, .22, .40, .09, .46, .07, .51, .10).c(0x8a5a30).up(9, .34, .40, .49, .098, .53, .080).up(9, .70, .56, .405, .092, .445, .076).c(0xf4ecd8).ball(.46, 0, .80, .15, .10).solid(.08, 0, .10, .94, .5, .86);
        p(LOGPILE).c(DARK).box(.02, 0, .06, .07, .70, .12).box(.93, 0, .06, .98, .70, .12).box(.02, 0, .88, .07, .70, .94).box(.93, 0, .88, .98, .70, .94); { Prop q = ALL[LOGPILE]; for (int j = 0; j < 3; j++) for (int i = 0; i < 4 - j % 2; i++) q.c(j + i & 1) .c((i + j) % 2 == 0 ? 0x8a6240 : 0x74503a).rod(8, .18 + i * .215 + j % 2 * .107, .11 + j * .19, .02, .18 + i * .215 + j % 2 * .107, .11 + j * .19, .98, .105, .105).c(0xe0b878).rod(8, .18 + i * .215 + j % 2 * .107, .11 + j * .19, .98, .18 + i * .215 + j % 2 * .107, .11 + j * .19, .984, .092, .088); q.solid(0, 0, .02, 1, .62, .98); }
        oak(p(BREAD)).box(0, .74, 0, 1, .84, 1).c(DARK).box(.04, 0, .06, .96, .74, .14).box(.04, 0, .86, .96, .74, .94).box(.04, 0, .06, .10, .74, .94).box(.90, 0, .06, .96, .74, .94).c(0xf4ecd8).box(.10, .84, .06, .90, .85, .94).c(0xd8954a).ball(.28, .84, .30, .16, .14).ball(.70, .84, .28, .14, .13).c(0xc67f3a).rod(8, .18, .90, .68, .50, .90, .74, .06, .065).rod(8, .50, .90, .74, .82, .90, .68, .065, .05).c(0xf0c070).ball(.28, .955, .30, .06, .03).c(0xb0344a).ball(.60, .84, .50, .09, .07).c(0xe8b060).ball(.60, .84, .50, .11, .045).solid(0, 0, 0, 1, .86, 1);
        p(DUMMY).c(DARK).rod(6, .5, 0, .5, .5, .72, .5, .035, .035).rod(6, .24, .02, .5, .76, .02, .5, .03, .03).rod(6, .5, .02, .24, .5, .02, .76, .03, .03).c(0xffffff).d(1).up(12, S, S, .56, .27, .72, .23, .92, .15, 1.12, .20, 1.28, .19, 1.36, .08).c(GOLDEN).up(12, S, S, .90, .158, .95, .156).up(12, S, S, .56, .274, .60, .264).c(0xe8d8b8).up(8, S, S, 1.34, .06, 1.44, .06).c(DARK).ball(.5, 1.44, .5, .07, .07).c(0xffffff).d(2).up(8, S, S, 1.22, .197, 1.27, .194).solid(.3, 0, .3, .7, 1.4, .7);
        p(SHRUB).c(CLAYC).up(12, S, S, 0, .20, .06, .23, .34, .29, .40, .32, .44, .32).c(0x4e3626).up(12, S, S, .425, .28, .43, .28).c(DARK).rod(6, .5, .42, .5, .5, .74, .5, .035, .03).c(0x4c8a3c).ball(.5, .64, .5, .30, .26).ball(.5, .98, .5, .21, .20).c(0xffffff).d(1).ball(.66, .78, .68, .045, .04).ball(.34, .74, .70, .045, .04).ball(.52, 1.06, .68, .04, .036).ball(.76, .74, .44, .045, .04).ball(.40, .88, .32, .04, .036).solid(.2, 0, .2, .8, 1.0, .8);
        p(LAMPPOST).c(IRON).up(10, S, S, 0, .16, .10, .14, .16, .07, 2.30, .045).up(8, S, S, 1.0, .075, 1.06, .075).rod(6, .5, 2.20, .5, .5, 2.30, .92, .032, .026).rod(6, .5, 1.92, .5, .5, 2.26, .80, .02, .02).rod(5, .5, 2.30, .86, .5, 2.20, .86, .012, .012).box(.38, 2.16, .74, .62, 2.20, .98).box(.36, 1.80, .72, .64, 1.84, 1.0).c(0xffd27a).g(1).box(.40, 1.84, .76, .60, 2.16, .96).c(IRON).box(.385, 1.84, .745, .405, 2.16, .765).box(.595, 1.84, .745, .615, 2.16, .765).box(.385, 1.84, .955, .405, 2.16, .975).box(.595, 1.84, .955, .615, 2.16, .975).up(6, .5, .86, 2.20, .13, 2.30, .02).c(GOLDEN).ball(.5, 2.29, .5, .06, .09).solid(.4, 0, .4, .6, 2.3, .6);
        oak(p(TROUGH)).box(0, .10, .22, 1, .20, .78).box(0, .20, .18, 1, .50, .26).box(0, .20, .74, 1, .50, .82).box(0, .10, .18, .06, .50, .82).box(.94, .10, .18, 1, .50, .82).c(DARK).legs(.10, .26, .05, 0, .12).c(0x6ab8dc).g(.05).box(.06, .38, .26, .94, .40, .74).solid(0, 0, .18, 1, .5, .82);
        p(STATUE).t(X_MARBLE, 0xffffff).box(-.35, 0, -.35, 1.35, .30, 1.35).box(-.15, .30, -.15, 1.15, 1.05, 1.15).box(-.25, 1.05, -.25, 1.25, 1.20, 1.25).c(0xcfd4d0).rod(9, .34, 1.20, .52, .38, 2.00, .50, .17, .20).rod(9, .68, 1.20, .46, .62, 2.00, .50, .17, .20).up(12, S, S, 1.90, .40, 2.20, .30, 2.70, .36, 2.92, .24, 3.00, .10).ball(.5, 2.98, .5, .23, .40).rod(8, .82, 2.76, .5, 1.02, 2.30, .72, .12, .09).rod(8, 1.02, 2.30, .72, .74, 2.24, .98, .09, .08).rod(8, .18, 2.76, .5, .02, 3.20, .62, .12, .09).rod(8, .02, 3.20, .62, .04, 3.66, .60, .09, .07).c(0xb8c0bc).rod(5, .72, 1.26, 1.02, .72, 2.44, .98, .03, .06).box(.52, 2.34, .94, .92, 2.42, 1.02).c(0xc2c8c4).rod(10, .5, 2.80, .30, .5, 1.40, .06, .28, .44).c(0xffe08a).g(.9).gem(.04, 3.66, .60, 0, 1, 0, .42, .12).c(GOLDEN).box(.20, .50, 1.15, .80, .84, 1.17).c(DARK).box(.27, .72, 1.168, .73, .75, 1.176).box(.27, .64, 1.168, .73, .67, 1.176).box(.32, .56, 1.168, .68, .59, 1.176).solid(-.15, 0, -.15, 1.15, 1.2, 1.15, .1, 1.2, .1, .9, 3.2, .9);
        p(BELL).c(DARK).box(-.12, 0, .40, .02, 1.70, .60).box(.98, 0, .40, 1.12, 1.70, .60).box(-.20, 1.62, .42, 1.20, 1.78, .58).c(GOLDEN).up(14, S, S, .82, .33, .90, .30, 1.14, .23, 1.36, .19, 1.46, .08, 1.62, .03).c(0xb88a30).up(14, S, S, .80, .30, .82, .335).c(IRON).ball(.5, .72, .5, .07, .08).rod(5, .5, .80, .5, .5, 1.0, .5, .02, .02).solid(-.12, 0, .38, .04, 1.7, .62, .96, 0, .38, 1.12, 1.7, .62, .2, .8, .2, .8, 1.5, .8);
        p(BRAZIER).c(IRON).rod(6, .22, 0, .22, .36, .52, .36, .035, .035).rod(6, .78, 0, .22, .64, .52, .36, .035, .035).rod(6, .22, 0, .78, .36, .52, .64, .035, .035).rod(6, .78, 0, .78, .64, .52, .64, .035, .035).up(10, S, S, .50, .18, .56, .28, .74, .36, .78, .36).c(0x2a2228).up(10, S, S, .74, .32, .745, .32).c(0xff7a28).g(1).gem(.5, .76, .5, 0, 1, 0, .52, .16).c(0xffb040).g(1).gem(.38, .74, .44, -.15, 1, -.1, .34, .10).gem(.62, .74, .56, .15, 1, .1, .36, .10).gem(.56, .74, .36, .05, 1, -.2, .28, .09).c(0xffe890).g(1).gem(.5, .76, .54, 0, 1, 0, .26, .08).solid(.16, 0, .16, .84, .78, .84);
        p(COFFIN).t(X_BR_SLATE, 0xd0ccd8).box(.04, 0, -.86, .96, .16, .96).box(.10, .16, -.78, .90, .56, .88).t(X_MARBLE, 0xb8b4bc).box(.04, .56, -.86, .96, .70, .96).c(0x8a869a).box(.42, .70, -.60, .58, .76, .70).box(.24, .70, .20, .76, .76, .36).c(0x9adcf0).g(.5).gem(.5, .74, .28, 0, 1, 0, .06, .06).solid(.04, 0, 0, .96, .70, .96);
        p(BONEPILE).c(0xe6dcc4).ball(.46, .02, .50, .20, .24).c(0x2a2228).ball(.40, .13, .66, .045, .05).ball(.54, .13, .66, .045, .05).c(0xdccfb0).rod(6, .10, .05, .24, .86, .08, .40, .035, .03).rod(6, .20, .04, .84, .88, .06, .70, .035, .03).rod(6, .72, .04, .18, .84, .10, .86, .03, .035).rod(6, .16, .05, .40, .30, .30, .20, .03, .02).ball(.84, .04, .40, .055, .07).ball(.12, .02, .24, .05, .07).solid();
        p(CHAIN).c(IRON); { Prop q = ALL[CHAIN]; for (int i = 0; i < 6; i++) { double y = i / 6.0; if (i % 2 == 0) q.box(.42, y, .485, .455, y + .20, .515).box(.545, y, .485, .58, y + .20, .515).box(.42, y, .485, .58, y + .03, .515).box(.42, y + .17, .485, .58, y + .20, .515); else q.box(.485, y, .42, .515, y + .20, .455).box(.485, y, .545, .515, y + .20, .58).box(.485, y, .42, .515, y + .03, .58).box(.485, y + .17, .42, .515, y + .20, .58); } q.solid(); }
        p(BARS).c(IRON); { Prop q = ALL[BARS]; for (int i = 0; i < 5; i++) q.rod(6, .1 + i * .2, 0, .5, .1 + i * .2, 1, .5, .035, .035); q.box(0, .16, .46, 1, .23, .54).box(0, .80, .46, 1, .87, .54).solid(0, 0, .42, 1, 1, .58); }
        p(SPIKES).t(X_BR_SLATE, 0xffffff).box(0, 0, 0, 1, .05, 1).c(STEEL); { Prop q = ALL[SPIKES]; for (int i = 0; i < 9; i++) q.gem(.18 + i % 3 * .32, .02, .18 + i / 3 * .32, 0, 1, 0, .52, .055); q.solid(); }
        p(HARP).c(WOOD).rod(8, .30, .04, .5, .24, .90, .5, .06, .08).rod(8, .24, .90, .5, .74, 1.34, .5, .05, .035).rod(8, .28, .06, .5, .80, 1.30, .5, .07, .035).c(DARK).box(.18, 0, .34, .54, .08, .66).c(0xfff0c0); { Prop q = ALL[HARP]; for (int i = 0; i < 7; i++) { double k = (i + 1) / 8.0; q.rod(3, .28 + .52 * k, .06 + 1.24 * k, .5, .25 + .46 * k, .92 + .40 * k, .5, .006, .006); } q.c(GOLDEN).ball(.74, 1.32, .5, .05, .06).c(DARK).rod(7, .72, 0, .74, .72, .40, .74, .16, .16).c(0xffffff).d(1).rod(9, .72, .40, .74, .72, .45, .74, .19, .19).solid(.16, 0, .3, .9, 1.2, .9); }
        oak(p(MAPTABLE)).box(-.02, .76, -.02, 1.02, .86, 1.02).c(DARK).legs(.12, .12, .06, 0, .76).c(0xecd8a8).box(.08, .86, .12, .92, .868, .88).c(0x6a9a5a).box(.20, .867, .22, .50, .872, .50).box(.40, .867, .44, .66, .872, .70).c(0x5a92c0).box(.60, .867, .18, .84, .872, .38).box(.14, .867, .64, .34, .872, .82).c(0xc8393a).gem(.46, .87, .46, 0, 1, 0, .16, .022).gem(.72, .87, .60, 0, 1, 0, .16, .022).c(GOLDEN).up(8, .84, .80, .86, .07, .90, .07).c(PALE).rod(7, .10, .90, .06, .60, .90, .04, .03, .03).solid(0, 0, 0, 1, .86, 1);
        oak(p(BOTTLES)).box(.02, 0, .05, .98, .07, .46).box(.02, .50, .05, .98, .56, .44).box(.02, 1.00, .05, .98, 1.06, .44).box(.02, 0, .03, .08, 1.10, .46).box(.92, 0, .03, .98, 1.10, .46).c(DARK).box(.06, .06, .03, .94, 1.02, .055); { Prop q = ALL[BOTTLES]; int[] bc = {0x5ad0a0, 0xe05a6a, 0x5a8af0, 0xf0b040, 0xb06af0, 0x8ad85a}; for (int i = 0; i < 6; i++) { double x = .22 + i % 3 * .28, y = i < 3 ? .56 : .07; q.c(bc[i]).g(.35).up(8, x, .26, y, .06, y + .05, .095, y + .16, .085, y + .22, .035, y + .30, .032).c(WOOD).up(6, x, .26, y + .29, .036, y + .34, .040); } q.solid(0, 0, 0, 1, 1.1, .46); }
        p(WEB).c(0xe8ecf0); { Prop q = ALL[WEB]; for (int i = 0; i < 6; i++) { double a = i * Math.PI / 6 + .2, x = Math.cos(a) * .62, y = Math.sin(a) * .62; q.rod(3, .5 - x, .5 - y, .5 - x * .4, .5 + x, .5 + y, .5 + x * .4, .006, .006); } for (int k = 1; k < 4; k++) for (int i = 0; i < 12; i++) { double a = i * Math.PI / 6 + .2, b = a + Math.PI / 6, r = k * .16; q.rod(3, .5 + Math.cos(a) * r, .5 + Math.sin(a) * r, .5 + Math.cos(a) * r * .4, .5 + Math.cos(b) * r, .5 + Math.sin(b) * r, .5 + Math.cos(b) * r * .4, .004, .004); } q.solid(); }
        // hanging signs: the emblem is a small carving of the trade's own tool
        for (int i = 0; i < 16; i++) { Prop q = EMBLEM[i] = new Prop(); q.c(IRON).box(.46, .92, -.02, .54, 1.02, .10).rod(6, .5, .97, 0, .5, .97, .96, .025, .02).rod(4, .5, .97, .26, .5, .84, .26, .010, .010).rod(4, .5, .97, .84, .5, .84, .84, .010, .010).c(DARK).box(.465, .22, .16, .535, .85, .94).c(PALE).box(.455, .27, .21, .545, .80, .89); }
        int[] show = SHOWN; for (int i = 0; i < 16; i++) { double k = switch (show[i]) { case EASEL, LOOM, HARP, DUMMY, TELESCOPE, FISHRACK -> .30; case CANDLES -> .72; default -> .40; }; for (int side = 0; side < 2; side++) EMBLEM[i].with(ALL[show[i]], side == 0 ? .60 : .40, .34, .55, k); EMBLEM[i].solid(); }
        ALL[SIGN] = EMBLEM[0];
        p(BANNER).c(GOLDEN).rod(6, .02, 1.94, .10, .98, 1.94, .10, .03, .03).ball(.02, 1.92, .10, .045, .045).ball(.98, 1.92, .10, .045, .045).c(0xffffff).d(1).box(.10, .52, .085, .90, 1.93, .115).box(.10, .34, .085, .36, .52, .115).box(.64, .34, .085, .90, .52, .115).box(.36, .44, .085, .64, .52, .115).c(GOLDEN).box(.10, 1.80, .080, .90, 1.85, .120).box(.10, .50, .080, .36, .53, .120).box(.64, .50, .080, .90, .53, .120).box(.13, .52, .080, .16, 1.80, .120).box(.84, .52, .080, .87, 1.80, .120).gem(.5, 1.20, .10, 0, 0, 1, .035, .17).gem(.5, 1.20, .10, 0, 0, -1, .035, .17).c(0xffffff).d(2).gem(.5, 1.20, .12, 0, 0, 1, .035, .09).solid();
    }

    static {
        double S = .5; Random r = new Random(5);
        // window dressing; the wall is at z = 0
        p(SHUTTERS).c(DARK).box(-.03, -.07, 0, 1.03, .03, .13).box(-.05, .97, 0, 1.05, 1.07, .10).box(.47, .03, 0, .53, .97, .03); { Prop q = ALL[SHUTTERS]; for (double x : new double[]{-.35, 1.03}) { q.c(0xffffff).d(1).box(x, .03, 0, x + .32, .97, .045); q.c(0xffffff).d(2); for (int i = 0; i < 6; i++) q.box(x + .05, .12 + i * .135, .045, x + .27, .19 + i * .135, .062); } q.solid(); }
        p(WINDOWBOX).c(DARK).box(-.05, .97, 0, 1.05, 1.07, .10).box(-.06, .03, 0, .02, .97, .05).box(.98, .03, 0, 1.06, .97, .05).box(.47, .03, 0, .53, .97, .03).c(WOOD).box(-.04, -.24, 0, 1.04, .0, .27).c(DARK).box(-.06, -.05, 0, 1.06, .02, .29).box(.08, -.36, 0, .16, -.24, .20).box(.84, -.36, 0, .92, -.24, .20); { Prop q = ALL[WINDOWBOX]; for (int i = 0; i < 6; i++) q.c(i % 2 == 0 ? 0x5a9c46 : 0x74b456).ball(.06 + i * .176, .03 + r.nextDouble() * .04, .15, .12, .10); for (int i = 0; i < 8; i++) { q.c(0xffffff).d(i % 3 == 2 ? 0 : 1).gem(.03 + i * .134, .13 + r.nextDouble() * .09, .17 + r.nextDouble() * .08, 0, .5, 1, .05, .062); } for (int i = 0; i < 5; i++) q.c(0x4f8f3e).gem(.10 + i * .2, -.02, .29, 0, -1, .25, .16 + r.nextDouble() * .1, .05); q.solid(); }
        // timber framing
        p(BRACE).c(DARK).box(0, -.05, 0, 1, .06, .07).box(0, .93, 0, 1, 1.02, .07).rod(4, .02, .04, .02, .98, .95, .02, .066, .066).rod(4, .98, .04, .02, .02, .95, .02, .066, .066).solid();
        p(BRACE_L).c(DARK).rod(4, 0, .02, .02, 1, .98, .02, .070, .070).solid(); p(BRACE_R).c(DARK).rod(4, 1, .02, .02, 0, .98, .02, .070, .070).solid(); p(STUD).c(DARK).box(.42, 0, 0, .58, 1, .07).solid();
        p(IVY).c(0x5a4430).rod(4, .35, 0, .02, .55, 1, .02, .018, .014).rod(4, .6, .1, .02, .25, .8, .02, .012, .010); { Prop q = ALL[IVY]; int[] g = {0x4f8f3e, 0x6aa84c, 0x3f7a36, 0x86bc58}; for (int i = 0; i < 30; i++) q.c(g[r.nextInt(4)]).gem(r.nextDouble(), (i + r.nextDouble()) / 30, .03 + r.nextDouble() * .07, r.nextGaussian() * .3, -.35, 1, .045, .085 + r.nextDouble() * .055); q.solid(); }
        p(CORBEL).c(DARK).box(.40, .82, 0, .60, 1, 1.02).box(.41, .02, 0, .59, .84, .12).rod(4, .5, .10, .08, .5, .86, .86, .075, .075).ball(.5, .82, .97, .07, .07).solid();
        p(RAILING).c(DARK).box(-.01, .86, .84, 1.01, .96, .99).box(0, .08, .88, 1, .15, .95).box(-.05, 0, .84, .07, 1.04, .98); { Prop q = ALL[RAILING]; for (int i = 0; i < 4; i++) q.c(WOOD).up(6, .22 + i * .2, .915, .15, .026, .40, .045, .55, .022, .86, .03); q.solid(0, 0, .84, 1, 1, .99); }
        // on the roof
        p(FINIAL).c(DARK).rod(5, -.12, -.18, S, .74, .80, S, .065, .045).rod(5, 1.12, -.18, S, .26, .80, S, .065, .045).ball(.76, .84, S, .075, .075).ball(.24, .84, S, .075, .075).c(GOLDEN).ball(S, .36, S, .07, .07).solid();
        p(VANE).c(IRON).up(6, S, S, -.5, .035, 1.05, .022).rod(5, .5, .55, .12, .5, .55, .88, .018, .018).rod(5, .12, .55, .5, .88, .55, .5, .018, .018).c(GOLDEN).rod(5, .10, .92, S, .90, .92, S, .02, .02).gem(.88, .92, S, 1, 0, 0, .16, .07).box(.06, .85, .49, .20, 1.0, .51).box(.38, .96, .485, .60, 1.16, .515).box(.54, 1.10, .485, .70, 1.28, .515).gem(.70, 1.18, S, 1, 0, 0, .09, .035).c(0xc8393a).box(.56, 1.27, .487, .66, 1.34, .513).c(GOLDEN).box(.28, 1.02, .485, .42, 1.26, .515).solid();
        p(CHIMNEYPOT).c(CLAYC).up(10, S, S, 0, .27, .08, .23, .50, .18, .56, .23, .66, .23).c(0x2c2624).up(10, S, S, .655, .17, .665, .17).solid(.25, 0, .25, .75, .66, .75);
        p(PENNANT).c(DARK).up(7, S, S, -.5, .055, 2.70, .032).c(GOLDEN).ball(S, 2.74, S, .07, .08); { Prop q = ALL[PENNANT]; for (int i = 0; i < 6; i++) { double h = .34 * (1 - i / 6.5), z = .5 + Math.sin(i * 1.1) * .05; q.c(0xffffff).d(1).box(.53 + i * .2, 2.28 - h, z - .012, .735 + i * .2, 2.28 + h, z + .012); q.c(0xffffff).d(2).box(.53 + i * .2, 2.28 - h * .28, z - .02, .735 + i * .2, 2.28 + h * .28, z + .02); } q.solid(.42, 0, .42, .58, 1, .58); }
        // walls of logs and reeds: they look the same from every side, so a wall can run in any direction
        p(PALISADE).t(X_BARK_PINE, 0xffffff).rod(9, S, 0, S, S, 1, S, .52, .52).solid(0, 0, 0, 1, 1, 1);
        p(PALISADE_TOP).t(X_BARK_PINE, 0xffffff).rod(9, S, 0, S, S, .36, S, .52, .50).c(0xd8b07a).rod(9, S, .36, S, S, 1.02, S, .50, .02).c(DARK).up(9, S, S, .10, .545, .22, .545).solid(0, 0, 0, 1, .8, 1);
        p(REEDWALL).c(STRAW); { Prop q = ALL[REEDWALL]; for (int i = 0; i < 9; i++) { double a = i * .698, b = i == 8 ? 0 : .30; q.c(i % 3 == 0 ? 0xd0a850 : i % 3 == 1 ? 0xe4c470 : 0xc09a48).rod(5, .5 + Math.cos(a) * b, 0, .5 + Math.sin(a) * b, .5 + Math.cos(a) * b * 1.15, 1.02 + r.nextDouble() * .16, .5 + Math.sin(a) * b * 1.15, .17, .13); } q.c(DARK).up(9, S, S, .22, .49, .30, .49).up(9, S, S, .72, .50, .80, .50).solid(0, 0, 0, 1, 1, 1); }
        p(WALL_LAMP).c(IRON).box(.42, .55, 0, .58, .95, .05).rod(5, .5, .88, .04, .5, .88, .42, .025, .025).rod(5, .5, .62, .04, .5, .86, .30, .02, .02).box(.36, .72, .28, .64, .77, .56).box(.36, .32, .28, .64, .36, .56).c(0xffce6e).g(1).box(.40, .36, .32, .60, .72, .52).solid();
    }

    static { for (int i : new int[]{Den.PLAIN, Den.BRIGHT, Den.CLOTH, Den.MORE}) p(i).c(0x4a4a54).box(.2, 0, .2, .8, .6, .8); }
    static { for (Home.Piece h : Home.ALL) p(h.id()).t(X_P_OAK, h.vale() ? 0xe8d0b0 : 0x8a7a88).box(Home.box(h)).solid(Home.solid(h)); }

    /** Hangs on something: stays where it is when the block below it goes, and needs no footing. */
    public static boolean hangs(int id) { return id == SIGN || id == BANNER || id == CHAIN || id == WEB || id >= SHUTTERS && id <= CORBEL || id == WALL_LAMP; }
    /** How high the top of a table-like thing is, or 0. */ static double top(int id) { return id == TABLE || id == MAPTABLE || id == CRATE ? .86 : 0; }
    public static boolean is(int id) { return id >= FIRST && id < 256 && ALL[id] != null; }
    public static boolean crop(int id) { return id >= WHEAT && id <= CROPS; }
    static Prop of(int v) { int id = v & 255; return id == SIGN ? EMBLEM[v >> 10 & 15] : ALL[id]; }
    /** The voxel of a furnishing that looks towards a side (0 -x, 1 +x, 2 -z, 3 +z) in one of the dyes; for signs the dye picks the emblem. */
    public static int at(int id, int side, int dye) { return id | (side & 3 | (dye & 15) << 2) << 8; }
    public static int at(int id, int side) { return at(id, side, 0); }
    static int side(int v) { return v >> 8 & 3; }
    static int color(Part q, int v) { if (q.dye == 0) return q.col; int c = DYE[v >> 10 & 15]; return q.dye == 1 ? c : shade(c, .62); }
    static int shade(int c, double k) { return (int) ((c >> 16 & 255) * k) << 16 | (int) ((c >> 8 & 255) * k) << 8 | (int) ((c & 255) * k); }
    /** The dye closest to a colour. */ public static int dye(int c) { int best = 0; double bd = 1e9; for (int i = 0; i < 16; i++) { double r = (DYE[i] >> 16 & 255) - (c >> 16 & 255), g = (DYE[i] >> 8 & 255) - (c >> 8 & 255), b = (DYE[i] & 255) - (c & 255), d = r * r * .8 + g * g * 1.3 + b * b * .7; if (d < bd) { bd = d; best = i; } } return best; }

    private static final int[] TURNS = {1, 3, 2, 0};
    /** Turns a point of the cell from "looks to +z" to the given side. */
    static int turns(int side) { return TURNS[side]; }
    static void turn(int side, double[] p, int i) { for (int t = TURNS[side]; t > 0; t--) { double x = p[i] - .5, z = p[i + 2] - .5; p[i] = .5 - z; p[i + 2] = .5 + x; } }
    static void turnDir(int side, double[] p, int i) { for (int t = TURNS[side]; t > 0; t--) { double x = p[i], z = p[i + 2]; p[i] = -z; p[i + 2] = x; } }
    private static final float[][][] SOLIDS = new float[1024][][];
    /** Collision boxes, already turned. */
    static float[][] boxes(int v) {
        int k = (v & 255) << 2 | side(v); float[][] b = SOLIDS[k]; if (b != null) return b; Prop q = of(v); if (q == null || q.solid == null) return NONE; b = new float[q.solid.length][];
        for (int i = 0; i < b.length; i++) { double[] p = new double[6]; for (int j = 0; j < 6; j++) p[j] = q.solid[i][j]; turn(side(v), p, 0); turn(side(v), p, 3); b[i] = new float[]{(float) Math.min(p[0], p[3]), (float) p[1], (float) Math.min(p[2], p[5]), (float) Math.max(p[0], p[3]), (float) p[4], (float) Math.max(p[2], p[5])}; }
        return SOLIDS[k] = b;
    }
}
