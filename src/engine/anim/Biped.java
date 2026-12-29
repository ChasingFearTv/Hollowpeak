package engine.anim;
/** The standard two-legged skeleton. Any proportions work with every clip and fighting style. */
public final class Biped {
    /** Height of the knee as a share of the leg, and of the ankle. */ public double knee = .535, ankle = .085; public double leg = .90, hipW = .085, torso = .485, shoulder = .165, arm = .525, neck = .095, head = .24, foot = .15; /** Size of the hands, and whether they have fingers. */ public double hand = 1; public boolean cape = true, tail = true, fingers = true;
    /** Soft parts of the body, see flesh(). */ public boolean flesh;
    /** Thickness of the body, for its soft parts: half width and depth of the chest, depth of the belly, half width and depth of the hips; then radii of thigh, calf, upper arm and forearm. */
    public double chestX = .130, chestZ = .086, waistZ = .076, hipX = .114, hipZ = .085, thigh = .070, calf = .050, upper = .043, fore = .037;
    public Biped flesh(double cx, double cz, double wz, double hx, double hz, double th, double ca, double ua, double fa) { flesh = true; chestX = cx; chestZ = cz; waistZ = wz; hipX = hx; hipZ = hz; thigh = th; calf = ca; upper = ua; fore = fa; return this; }
    /** Muscles and soft parts, left and right. Their names are used by whoever shapes a body: breast, belly, lat, delt, biceps, triceps, forearm, butt, thigh, calf. */
    private void soft(Rig r) {
        double sh = leg + torso, a = arm / 2, k = torso / .485; r.bone("belly", "spine", 0, leg + torso * .44, waistZ * .55, 0, leg + torso * .40, waistZ * .60).flesh(chestX * .92, 3.4, .016 * k);
        for (int s = 1; s >= -1; s -= 2) { String n = s > 0 ? "L" : "R";
            r.bone("breast" + n, "chest", s * chestX * .41, sh - torso * .185, chestZ * .60, s * chestX * .43, sh - torso * .195, chestZ * .72).flesh(chestX * .66, 3.0, .019 * k);
            r.bone("lat" + n, "chest", s * chestX * .72, sh - torso * .24, -chestZ * .28, s * chestX * .52, sh - torso * .44, -chestZ * .28).flesh(chestX * .66, 6, .004 * k);
            double[] u = {.5 * s, -.866}, sx = {s * shoulder, sh}; r.bone("delt" + n, "arm" + n, sx[0] - u[0] * a * .02, sx[1] - u[1] * a * .02, 0, sx[0] + u[0] * a * .24, sx[1] + u[1] * a * .24, 0).flesh(upper * 1.75, 6.5, .004 * k);
            r.bone("biceps" + n, "arm" + n, sx[0] + u[0] * a * .42, sx[1] + u[1] * a * .42, upper * .55, sx[0] + u[0] * a * .72, sx[1] + u[1] * a * .72, upper * .55).flesh(upper * 1.35, 6, .005 * k).flexes("fore" + n, .16);
            r.bone("triceps" + n, "arm" + n, sx[0] + u[0] * a * .36, sx[1] + u[1] * a * .36, -upper * .55, sx[0] + u[0] * a * .70, sx[1] + u[1] * a * .70, -upper * .50).flesh(upper * 1.35, 5.4, .007 * k);
            r.bone("forearm" + n, "fore" + n, sx[0] + u[0] * a * 1.14, sx[1] + u[1] * a * 1.14, 0, sx[0] + u[0] * a * 1.42, sx[1] + u[1] * a * 1.42, 0).flesh(fore * 1.75, 7, .003 * k); }
        for (int s = 1; s >= -1; s -= 2) { String n = s > 0 ? "L" : "R"; double kx = hipW + .01, ky = leg * knee, L = leg - ky;
            r.bone("butt" + n, "hips", s * hipX * .50, leg + torso * .085, -hipZ * .62, s * hipX * .50, leg + torso * .06, -hipZ * .66).flesh(hipX * .76, 3.6, .013 * k);
            r.bone("thigh" + n, "leg" + n, s * hipW, leg - L * .16, 0, s * kx, leg - L * .60, .006).flesh(thigh * 1.40, 4.6, .009 * k).flexes("shin" + n, .03);
            r.bone("calf" + n, "shin" + n, s * kx, ky - L * .20, -calf * .42, s * kx, ky - L * .46, -calf * .46).flesh(calf * 1.35, 6, .005 * k).flexes("foot" + n, .07); }
    }
    /** Long hair: four pieces down the back and three on each side of the neck. */
    private void hair(Rig r, double nk) {
        double k = head / .24, d = torso / .485; double[][] b = {{nk + .120 * k, -.135}, {nk + .020 * k, -.180}, {nk - .080 * d, -.188}, {nk - .180 * d, -.186}, {nk - .300 * d, -.178}}; for (int i = 0; i < 4; i++) r.bone("hair" + "ABCD".charAt(i), i == 0 ? "head" : "hair" + "ABCD".charAt(i - 1), 0, b[i][0], b[i][1] * k, 0, b[i + 1][0], b[i + 1][1] * k, .03).hangs(.5, .85);
        double[][] c = {{.080, nk + .090 * k, .020}, {.090, nk - .010 * k, .034}, {.095, nk - .110 * d, .058}, {.094, nk - .220 * d, .066}}; for (int s = 1; s >= -1; s -= 2) for (int i = 0; i < 3; i++) { String n = s > 0 ? "L" : "R"; r.bone("lock" + "ABC".charAt(i) + n, i == 0 ? "head" : "lock" + "ABC".charAt(i - 1) + n, s * c[i][0] * k, c[i][1], c[i][2] * k, s * c[i + 1][0] * k, c[i + 1][1], c[i + 1][2] * k, .03).hangs(.5, 1.0); }
    }
    /** Bones with left and right variants end in L (at +x) and R. Severable parts: 1 head, 2/3 left arm, 4/5 right arm, 6/7 left leg, 8/9 right leg. */
    public Rig rig() {
        Rig r = new Rig(); double h = leg + .02, sp = h + .10, ch = leg + torso * .56, sh = leg + torso, nk = sh + neck, a = arm / 2; r.bone("hips", null, 0, h, 0, 0, sp, 0, .11).bone("spine", "hips", 0, sp, 0, 0, ch, 0, .11).bone("chest", "spine", 0, ch, 0, 0, nk, 0, .12).trunk("hips", "spine", "chest"); r.bone("head", "chest", 0, nk, 0, 0, nk + head, .01, .11).cut(.075);
        for (int s = 1; s >= -1; s -= 2) { String n = s > 0 ? "L" : "R"; double cx = .5, cy = .866; r.bone("arm" + n, "chest", s * shoulder, sh, 0, s * (shoulder + a * cx), sh - a * cy, 0, .055).cut(.075).bone("fore" + n, "arm" + n, s * (shoulder + a * cx), sh - a * cy, 0, s * (shoulder + 2 * a * cx), sh - 2 * a * cy, 0, .045).cut(.052).bone("hand" + n, "fore" + n, s * (shoulder + 2 * a * cx), sh - 2 * a * cy, 0, s * (shoulder + (2 * a + .09) * cx), sh - (2 * a + .09) * cy, 0, .04); }
        for (int s = 1; s >= -1; s -= 2) { String n = s > 0 ? "L" : "R"; r.bone("leg" + n, "hips", s * hipW, leg, 0, s * (hipW + .01), leg * knee, .012, .075).cut(.095).bone("shin" + n, "leg" + n, s * (hipW + .01), leg * knee, .012, s * (hipW + .015), ankle, -.02, .055).cut(.068).bone("foot" + n, "shin" + n, s * (hipW + .015), ankle, -.02, s * (hipW + .02), .035, foot - .02, .04); }
        if (cape) r.bone("capeA", "chest", 0, sh + .01, -.10, 0, sh - .24, -.16, .05).hangs(1, 1.9).bone("capeB", "capeA", 0, sh - .24, -.16, 0, sh - .48, -.19, .05).hangs(1, 1.9).bone("capeC", "capeB", 0, sh - .48, -.19, 0, sh - .70, -.21, .05).hangs(1, 1.9); if (tail) hair(r, nk); r.hand = hand; if (fingers) Fingers.bones(r, this); for (int s = 1; s >= -1; s -= 2) for (int i = 1; i < 3; i++) { String n = s > 0 ? "L" : "R"; Rig.Bone f = r.get(r.id("fore" + n)); r.bone((i == 1 ? "foreHalf" : "foreFull") + n, "fore" + n, f.x, f.y, f.z, f.tx, f.ty, f.tz, .04).twist(i * .5); }
        if (flesh) soft(r); return r;
    }
}
