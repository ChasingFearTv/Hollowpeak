package engine.anim;

/**
 * Living hands: four fingers of three bones each and a thumb of three on every hand of a Biped. A hand has a shape (eight numbers, see Shape), given by the channels of Motion or by
 * what it holds; every finger follows it on a spring of its own, a little later than its neighbour, bends back when the hand sweeps through the air and is never quite still.
 * The rest pose is an open hand along the arm with its fingers spread, palm towards the body and thumb forward.
 */
public final class Fingers {
    /** Bend of the index, middle, ring and little finger (0 straight, 1 closed), how far they are spread (0 side by side, 1 as in the rest pose), how far the thumb lies across the palm, how far it is bent, and where the fingers bend: above 0 more at the knuckles, below 0 more at the tips. */
    public static final int N = 8;
    private static final java.util.Map<String, double[]> SHAPES = new java.util.HashMap<>();
    public static final double[] RELAX = shape("relax", .20, .26, .31, .36, .40, .22, .25, 0), OPEN = shape("open", .02, .01, .03, .07, 1.05, 0, .04, 0), SPLAY = shape("splay", -.07, -.07, -.05, -.02, 1.55, -.10, 0, 0), FLAT = shape("flat", .02, .02, .02, .03, .10, .05, .05, 0), FIST = shape("fist", 1, 1, 1, 1, 0, 1, 1, 0), GRIP = shape("grip", .88, .90, .91, .92, .05, .88, .80, 0),
        TRIGGER = shape("trigger", .44, .90, .92, .93, .10, .80, .70, -.15), POINT = shape("point", -.02, .90, .97, 1, .20, .92, .85, 0), LOOSE = shape("loose", .56, .62, .67, .72, .15, .62, .55, 0), CUP = shape("cup", .27, .27, .29, .32, .15, .30, .25, 0), CLAW = shape("claw", .44, .44, .46, .48, .95, .15, .40, -.70), PINCH = shape("pinch", .52, .54, .40, .34, .35, .62, .45, .15), HOLD = shape("hold", .38, .38, .40, .43, .75, .45, .35, -.15), CHIN = shape("chin", .42, .58, .72, .80, .15, .30, .20, .15), THUMB = shape("thumb", 1, 1, 1, 1, 0, -.20, 0, 0);
    private static double[] shape(String n, double... v) { SHAPES.put(n, v); return v; }
    /** A shape by its name, as clips call it. */ public static double[] shape(String n) { double[] s = SHAPES.get(n); if (s == null) throw new IllegalArgumentException("no hand shape " + n); return s; }

    /** A hand closed around a handle, half of whose width is thick (for a hand of size 1). */ public static double[] around(double[] shape, double thick) { double more = Math.max(0, thick - Pose.THIN); if (more < .001) return shape; double[] s = shape.clone(); for (int i = 0; i < 4; i++) if (s[i] > .6) s[i] -= more * 19; s[5] -= more * 9; s[6] -= more * 16; return s; }

    // ------------------------------------------------------------ the skeleton
    public static final int THUMB_AT = 4; private static final String[] NAMES = {"index", "middle", "ring", "little", "thumb"}, JOINTS = {"A", "B", "C"};
    /** Metres for a hand of size 1: how far the knuckle is from the wrist, how far towards the thumb, how far towards the palm, the turn away from straight, and the lengths of the three bones. */
    private static final double[][] PLACE = {{.0835, .0272, .0005, .105, .0335, .0235, .0200}, {.0870, .0090, -.0015, .025, .0365, .0260, .0212}, {.0835, -.0092, -.0005, -.060, .0340, .0245, .0205}, {.0765, -.0265, .0025, -.155, .0275, .0190, .0180}, {.0200, .0215, .0060, 0, .0400, .0300, .0245}};
    /** Radii at the four ends of the three bones. */
    private static final double[][] THICK = {{.0094, .0084, .0077, .0066}, {.0096, .0086, .0079, .0067}, {.0093, .0083, .0076, .0065}, {.0084, .0074, .0067, .0058}, {.0138, .0104, .0094, .0076}};
    /** Directions of the thumb's bones (along the fingers, towards the thumb, towards the palm): stretched out, laid beside the hand, and closed over the fingers. */
    private static final double[][][] THUMB_WAY = {{{.64, .70, .32}, {.80, .58, .15}, {.90, .42, .05}}, {{.80, .52, .30}, {.95, .28, .12}, {.99, .12, .06}}, {{.60, .36, .71}, {.55, -.52, .65}, {.22, -.95, .20}}};

    /** Point of the rest pose from its place in the hand: along the fingers, towards the thumb, towards the palm. */
    private static double[] at(Biped b, int s, double d, double z, double n) { double k = b.hand; return new double[]{s * (b.shoulder + b.arm * .5 + (.5 * d - .866 * n) * k), b.leg + b.torso - b.arm * .866 + (-.866 * d - .5 * n) * k, z * k}; }
    private static double[] way(int f, int j) { if (f == THUMB_AT) { double[] t = THUMB_WAY[0][j]; double l = Math.sqrt(t[0] * t[0] + t[1] * t[1] + t[2] * t[2]); return new double[]{t[0] / l, t[1] / l, t[2] / l}; } double a = PLACE[f][3]; return new double[]{Math.cos(a), Math.sin(a), 0}; }
    /** Place in the hand (along, towards the thumb, towards the palm) where a bone of a finger begins; 3 is the tip. */
    private static double[] joint(int f, int j) { double[] p = PLACE[f], o = {p[0], p[1], p[2]}; for (int i = 0; i < j; i++) { double[] w = way(f, i); for (int k = 0; k < 3; k++) o[k] += w[k] * p[4 + i]; } return o; }
    static void bones(Rig r, Biped b) {
        r.hand = b.hand; r.digits = true; for (int s = 1; s >= -1; s -= 2) { String n = s > 0 ? "L" : "R"; for (int f = 0; f < 5; f++) for (int j = 0; j < 3; j++) { double[] p = joint(f, j), q = joint(f, j + 1), a = at(b, s, p[0], p[1], p[2]), e = at(b, s, q[0], q[1], q[2]); r.bone(NAMES[f] + JOINTS[j] + n, j == 0 ? "hand" + n : NAMES[f] + JOINTS[j - 1] + n, a[0], a[1], a[2], e[0], e[1], e[2], THICK[f][j] * b.hand).digit(f + 1, j); } }
    }

    // ------------------------------------------------------------ the sculpture
    /** Adds both hands to the current surface, puff times as thick as bare ones (1 is skin, more is a glove). nail is the colour of the finger nails, or -1, wrist how thick the arm is where it ends: the hand grows out of it without a seam. */
    public static void sculpt(Sculpt s, Biped b, double puff, int col, int nail, double wrist) {
        double k = b.hand, g = puff * k, more = (puff - 1) * .022 * k; double[] v = at(b, 1, -.052, 0, 0), w = at(b, 1, -.004, 0, 0), h = at(b, 1, .028, 0, .001), c = at(b, 1, .053, .0005, .0005), m = at(b, 1, .040, -.022, .006);
        s.cone("handL", v[0], v[1], v[2], w[0], w[1], w[2], wrist - .0024 * k, wrist - .0010 * k, col, .001 * k).mirror().cone("handL", w[0], w[1], w[2], h[0], h[1], h[2], wrist - .0010 * k, .0205 * g, col, .004 * k).mirror().box("handL", c[0], c[1], c[2], .0118 * g, .0350 * k + more, .0345 * k + more, .0112 * g, col, .018 * k).turn(0, 0, Math.PI / 6).mirror().ball("handL", m[0], m[1], m[2], .0125 * g, .030 * k + more, .0125 * g, col, .012 * k).turn(0, 0, Math.PI / 6).mirror();
        for (int f = 0; f < 5; f++) { String n = NAMES[f]; for (int j = 0; j < 3; j++) { double[] p = joint(f, j), q = joint(f, j + 1), u = way(f, j); if (j == 0 && f < THUMB_AT) p[0] -= .008; if (j == 2) for (int i = 0; i < 3; i++) q[i] -= u[i] * THICK[f][3]; double[] a = at(b, 1, p[0], p[1], p[2]), e = at(b, 1, q[0], q[1], q[2]); s.cone(n + JOINTS[j] + "L", a[0], a[1], a[2], e[0], e[1], e[2], THICK[f][j] * g, THICK[f][j + 1] * g, col, (j == 0 ? f == THUMB_AT ? .016 : .007 : .0035) * k).mirror(); } }
        if (nail >= 0) for (int f = 0; f < 5; f++) { double[] q = joint(f, 3), u = way(f, 2); double r = THICK[f][3], back = f == THUMB_AT ? .35 : 0; double[] o = at(b, 1, q[0] - u[0] * r * 1.15, q[1] - u[1] * r * 1.15 + back * r * .75, q[2] - u[2] * r * 1.15 - r * (.80 - back * .2)); s.ball(NAMES[f] + "CL", o[0], o[1], o[2], r * .32 * g, r * 1.02 * k, r * .72 * k, nail, .001).turn(0, 0, Math.PI / 6).mirror(); }
    }

    // ------------------------------------------------------------ the movement
    private final double[][] now = {RELAX.clone(), RELAX.clone()}, vel = new double[2][N], last = new double[2][3], sweep = new double[2][2]; private boolean fresh = true; private double t = Math.random() * 90;
    /** Something in the hand (right, left) decides over its shape; null leaves it to the channels. */ public final double[][] held = new double[2][];
    public void reset() { fresh = true; }
    /** How bent the fingers of a hand are at the moment, for tests. */ public double bend(int side) { double s = 0; for (int i = 0; i < 4; i++) s += now[side][i]; return s / 4; }
    private double[] state, turns;
    private boolean moved(Pose p, double[] c, double dt, double size) {
        Solver o = Solver.core; if (o == null) return false; if (state == null) { state = new double[45]; turns = new double[120]; } double[] v = state, a = new double[37]; int[] h = {p.rig.id("handR"), p.rig.id("handL")}; a[0] = dt; a[1] = size; System.arraycopy(p.wp[p.rig.id("chest")], 0, a, 2, 3);
        for (int s = 0; s < 2; s++) { double[] d = held[s]; a[5 + s] = d == null ? 0 : 1; System.arraycopy(d == null ? c : d, d != null ? 0 : s == 0 ? Motion.HR : Motion.HL, a, 7 + s * N, N); System.arraycopy(p.wq[h[s]], 0, a, 23 + s * 4, 4); System.arraycopy(p.wp[h[s]], 0, a, 31 + s * 3, 3); System.arraycopy(now[s], 0, v, s * N, N); System.arraycopy(vel[s], 0, v, 16 + s * N, N); System.arraycopy(last[s], 0, v, 32 + s * 3, 3); System.arraycopy(sweep[s], 0, v, 38 + s * 2, 2); } v[42] = t; v[43] = fresh ? 1 : 0;
        if (!o.hands(v, a, turns)) return false; t = v[42]; fresh = false; for (int s = 0; s < 2; s++) { System.arraycopy(v, s * N, now[s], 0, N); System.arraycopy(v, 16 + s * N, vel[s], 0, N); System.arraycopy(v, 32 + s * 3, last[s], 0, 3); System.arraycopy(v, 38 + s * 2, sweep[s], 0, 2); int b = p.rig.id(s == 0 ? "indexAR" : "indexAL"); for (int i = 0; i < 15; i++) p.q[b + i] = Solver.four(turns, (s * 15 + i) * 4); } return true;
    }
    /** Moves the fingers on and writes them into the pose: call before Pose.solve, with the channels that went into Motion.solve. */
    public void update(Pose p, double[] c, double dt, double size) {
        if (!p.rig.digits || moved(p, c, dt, size)) return; dt = Math.min(dt, .05); t += dt; int chest = p.rig.id("chest");
        for (int s = 0; s < 2; s++) {
            int h = p.rig.id(s == 0 ? "handR" : "handL"), at = s == 0 ? Motion.HR : Motion.HL; double[] v = vel[s], o = now[s], hold = held[s]; double sd = s == 0 ? -1 : 1;
            /* how the hand sweeps through the air, as seen from the body: towards the thumb and towards the palm */
            if (dt > 1e-5) { double[] q = p.wq[h], w = p.wp[h], b = p.wp[chest], tip = Q.rot(q, .06 * sd * size, -.104 * size, 0), x = {w[0] + tip[0] - b[0], w[1] + tip[1] - b[1], w[2] + tip[2] - b[2]}, thumb = Q.rot(q, 0, 0, 1), palm = Q.rot(q, -.866 * sd, -.5, 0); double a = 0, e = 0; for (int i = 0; i < 3; i++) { double d = fresh ? 0 : (x[i] - last[s][i]) / dt / size; a += d * thumb[i]; e += d * palm[i]; last[s][i] = x[i]; } if (Math.abs(a) + Math.abs(e) > 14) a = e = 0; double k = 1 - Math.exp(-dt * 26); sweep[s][0] += (a - sweep[s][0]) * k; sweep[s][1] += (e - sweep[s][1]) * k; }
            double tight = 0; for (int i = 0; i < 4; i++) tight += (hold == null ? c[at + i] : hold[i]) / 4; double free = Math.max(0, 1 - tight * 1.15) * (hold == null ? 1 : .15), air = Math.max(-.30, Math.min(.30, -sweep[s][1] * .11)) * free;
            for (int i = 0; i < N; i++) {
                double want = hold == null ? c[at + i] : hold[i]; if (i < 4) want += air * (.8 + .12 * i) + free * (.040 * Math.sin(t * .83 + i * .75 + s * 2) + .026 * Math.sin(t * 2.17 + i * 1.3 + s) + .018 * Math.sin(t * .31 + i * 2.1)); else if (i == 4) want += free * (.05 * Math.sin(t * .57 + s) + Math.min(.25, Math.abs(sweep[s][1]) * .05)); else if (i < 7) want += free * .05 * Math.sin(t * .69 + i + s * 3);
                double f = i < 4 ? 19 - i * 2.1 : i == 4 ? 13 : 17, damp = .62; if (fresh) { o[i] = want; v[i] = 0; continue; } int n = Math.max(1, (int) Math.ceil(dt * 120)); double z = dt / n; for (int m = 0; m < n; m++) { v[i] = (v[i] + f * f * (want - o[i]) * z) / (1 + 2 * damp * f * z + f * f * z * z); o[i] += v[i] * z; }
                if (i < 4 && o[i] > 1.04) { o[i] = 1.04; v[i] = 0; }
            }
            write(p, s, o, Math.max(-.16, Math.min(.16, -sweep[s][0] * .055)) * free);
        }
        fresh = false;
    }
    /** Bends the fingers of one hand (0 right, 1 left) into a shape at once. */ public static void set(Pose p, int side, double[] shape) { if (p.rig.digits) write(p, side, shape, 0); }
    private static void write(Pose p, int s, double[] o, double lean) {
        String n = s == 0 ? "R" : "L"; double sd = s == 0 ? -1 : 1; double[] palm = {-.866 * sd, -.5, 0};
        for (int f = 0; f < 4; f++) {
            double a = PLACE[f][3], c = o[f], kn = o[7], up = c * (1 + kn) * 1.55, mid = Math.max(0, c) * (1 - kn * .45) * 1.74, end = Math.max(0, c) * (1 - kn * .55) * 1.10; if (c < 0) up = c * 1.55;
            double shut = Math.max(0, Math.min(1, c)), aside = a * (o[4] * (1 - .8 * shut) - 1) + lean * (.8 + .1 * f) * (1 - shut); /* a turn around the palm's own direction leads towards the thumb on the left hand and away from it on the right */
            double[] side = Q.axis(palm[0], palm[1], palm[2], aside * sd), bend = Q.rot(Q.axis(palm[0], palm[1], palm[2], a * sd), 0, 0, 1);
            int i = p.rig.id(NAMES[f] + "A" + n); p.q[i] = Q.mul(Q.axis(0, 0, 1, -up * sd), side); p.q[i + 1] = Q.axis(bend[0], bend[1], bend[2], -mid * sd); p.q[i + 2] = Q.axis(bend[0], bend[1], bend[2], -end * sd);
        }
        int i = p.rig.id("thumbA" + n); double[] was = Q.id(); double in = Math.max(-.2, Math.min(1, o[5])), cu = Math.max(0, Math.min(1, o[6])), out = Math.max(0, Math.min(1.3, o[4]));
        for (int j = 0; j < 3; j++) { double k = j == 0 ? in : j == 1 ? .5 * in + .5 * cu : cu * .8 + .2 * in; double[] w = new double[3]; for (int m = 0; m < 3; m++) { double open = THUMB_WAY[1][j][m] + (THUMB_WAY[0][j][m] - THUMB_WAY[1][j][m]) * out; w[m] = open + (THUMB_WAY[2][j][m] - open) * k; } double[] r = way(THUMB_AT, j), from = turn(r, sd), to = turn(w, sd), g = Q.between(from[0], from[1], from[2], to[0], to[1], to[2]); p.q[i + j] = Q.mul(Q.inv(was), g); was = g; }
    }
    private static double[] turn(double[] w, double sd) { return new double[]{sd * (.5 * w[0] - .866 * w[2]), -.866 * w[0] - .5 * w[2], w[1]}; }
}
