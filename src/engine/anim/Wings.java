package engine.anim;

/**
 * A pair of bat-like wings for any skeleton: three bones on each side, the skin between the fingers,
 * and the way they fold, spread, beat and glide. Add them to the rig, sculpt them, then call pose() every frame.
 */
public final class Wings {
    /** Where the left wing grows out of the body, and how far it reaches from there. */
    private final double x, y, z, span;
    /** 0 folded, 1 spread. */
    public double open;
    /** How far folded wings hang down: 0 lies along the back of an animal, 1 behind the shoulders of somebody who stands upright. */
    public double hang;
    /** Which of a creature's own colours the arms and the skin take, 0 for none. */
    public int boneTint, skinTint;
    /** How the three bones of the left wing turn when folded, for wings that do not close the usual way; or null. */
    public double[][] perch;
    private double phase, beat;

    public Wings(double x, double y, double z, double span) { this.x = x; this.y = y; this.z = z; this.span = span; }
    /** The same wings for another body, with a movement of its own. */
    public Wings copy() { Wings w = new Wings(x, y, z, span); w.hang = hang; w.perch = perch; return w; }

    /** Points of the left wing: elbow, wrist, tip, two finger ends and the place where the skin meets the back. */
    private double[] at(double a, double b, double c) { return new double[]{x + a * span, y + b * span, z + c * span}; }
    private double[] elbow() { return at(.24, .10, -.08); }
    private double[] wrist() { return at(.52, .12, .06); }
    private double[] tip() { return at(1.0, .0, -.20); }

    public void bones(Rig r, String parent) {
        double[] e = elbow(), w = wrist(), t = tip(); double k = span;
        for (int s = 1; s >= -1; s -= 2) {
            String n = s > 0 ? "L" : "R";
            r.bone("wingA" + n, parent, s * x, y, z, s * e[0], e[1], e[2], .030 * k).cut(.045 * k);
            r.bone("wingB" + n, "wingA" + n, s * e[0], e[1], e[2], s * w[0], w[1], w[2], .025 * k);
            r.bone("wingC" + n, "wingB" + n, s * w[0], w[1], w[2], s * t[0], t[1], t[2], .020 * k);
        }
    }
    /** Arms and fingers of the wings with skin between them. thick is half the thickness of the skin, r the arm at the shoulder. */
    public void sculpt(Sculpt s, double cell, double r, double thick, int bone, int skin, int skinMaterial) {
        double[] e = elbow(), w = wrist(), t = tip(), f = at(.80, -.02, -.52), g = at(.46, -.03, -.60), h = at(.14, -.04, -.52);
        s.group(cell, skinMaterial).blend(cell * 3);
        skin(s, "wingCL", w, t, f, .16, thick, skin); skin(s, "wingCL", w, f, g, .20, thick, skin);
        s.fin("wingBL", e[0], e[1], e[2], w[0], w[1], w[2], g[0], g[1], g[2], thick, skin, 0).tint(skinTint).mirror();
        skin(s, "wingBL", e, g, h, .22, thick, skin);
        s.fin("wingAL", x, y, z, e[0], e[1], e[2], h[0], h[1], h[2], thick, skin, 0).tint(skinTint).mirror();
        skin(s, "wingAL", new double[]{x, y, z}, h, new double[]{x * .8, y - .02 * span, z - .34 * span}, .12, thick, skin);
        s.group(cell, Sculpt.SKIN).blend(cell * 3);
        s.cone("wingAL", x, y, z, e[0], e[1], e[2], r, r * .72, bone, r * .4).tint(boneTint).mirror();
        s.cone("wingBL", e[0], e[1], e[2], w[0], w[1], w[2], r * .72, r * .52, bone, r * .4).tint(boneTint).mirror();
        s.cone("wingCL", w[0], w[1], w[2], t[0], t[1], t[2], r * .50, r * .18, bone, r * .3).tint(boneTint).mirror();
        s.cone("wingCL", w[0], w[1], w[2], f[0], f[1], f[2], r * .40, r * .16, bone, r * .3).tint(boneTint).mirror();
        s.cone("wingBL", w[0], w[1], w[2], g[0], g[1], g[2], r * .40, r * .16, bone, r * .3).tint(boneTint).mirror();
        s.cone("wingBL", w[0], w[1], w[2], w[0] + .01 * span, w[1] + .07 * span, w[2] + .05 * span, r * .34, r * .06, 0xe8dcc0, r * .1).mat(Sculpt.BONE).mirror();
    }

    /** Skin between two fingers a and b that meet at o, with an edge that swings inwards. */
    private void skin(Sculpt s, String bone, double[] o, double[] a, double[] b, double deep, double thick, int col) {
        double[] m = new double[3]; for (int i = 0; i < 3; i++) { double c = (a[i] + b[i]) / 2; m[i] = c + (o[i] - c) * deep; }
        s.fin(bone, o[0], o[1], o[2], a[0], a[1], a[2], m[0], m[1], m[2], thick, col, 0).tint(skinTint).mirror();
        s.fin(bone, o[0], o[1], o[2], m[0], m[1], m[2], b[0], b[1], b[2], thick, col, 0).tint(skinTint).mirror();
    }

    /** want 0 to 1 spreads the wings, power 0 to 1 is how hard they beat (0 glides). */
    public void pose(Pose p, double want, double power, double dt) {
        open += (want - open) * Math.min(1, dt * 4); beat += (power - beat) * Math.min(1, dt * 3); phase += dt * (5.2 + 2.2 * beat);
        double shut = 1 - open, a = Math.sin(phase), late = Math.sin(phase - .8), last = Math.sin(phase - 1.4), rest = Math.sin(phase * .24) * .03;
        double lift = open * (.10 + (a * .62 + .12) * beat) + rest, back = 1 - hang;
        if (perch != null) { double flap = open * open; turn(p, "wingA", Q.lerp(perch[0], Q.axis(0, 0, 1, .10 + (a * .62 + .12) * beat), flap)); turn(p, "wingB", Q.lerp(perch[1], Q.euler(0, 0, late * .42 * beat), flap)); turn(p, "wingC", Q.lerp(perch[2], Q.euler(0, 0, last * .50 * beat), flap)); return; }
        turn(p, "wingA", Q.mul(Q.euler(-hang * shut * 1.35, 0, 0), Q.mul(Q.axis(0, 0, 1, lift + shut * (.95 * back + .10 * hang)), Q.axis(0, 1, 0, shut * (1.28 * back + 1.05 * hang) - open * beat * Math.cos(phase) * .12))));
        turn(p, "wingB", 0, -shut * (.40 * back + 2.15 * hang), open * late * .42 * beat - shut * .10);
        turn(p, "wingC", 0, shut * (.62 * back + 2.35 * hang), open * last * .50 * beat);
        if (back > .5) { /* the skin of folded wings closes like an umbrella */
            if (p.stretch == null) { p.stretch = new double[p.q.length][]; for (int i = 0; i < p.stretch.length; i++) p.stretch[i] = new double[]{1, 1, 1}; }
            for (String n : new String[]{"wingAL", "wingAR", "wingBL", "wingBR", "wingCL", "wingCR"}) { double[] s = p.stretch[p.rig.id(n)]; s[2] = 1 - .62 * shut; s[1] = 1 + .3 * shut; }
        }
    }
    private static void turn(Pose p, String n, double x, double y, double z) { turn(p, n, Q.euler(x, y, z)); }
    private static void turn(Pose p, String n, double[] q) { int l = p.rig.find(n + "L"), r = p.rig.find(n + "R"); if (l < 0) return; p.q[l] = q; p.q[r] = new double[]{q[0], -q[1], -q[2], q[3]}; }
}
