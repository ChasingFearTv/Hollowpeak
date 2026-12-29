package engine.anim;
import java.util.*;
/** Follows the upper arm through every recorded move and tells where it rolls suddenly, how far the biceps swings, and whether a big muscle still sits on its bone. */
public final class ArmTest {
    /** Turn of q around the axis a, in radians. */ static double roll(double[] q, double[] a) { return 2 * Math.atan2(q[0] * a[0] + q[1] * a[1] + q[2] * a[2], q[3]); }
    static double wrap(double a) { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a; }
    public static void main(String[] x) throws Exception {
        hp.ArmBody.run((rig, girth, shape, joint) -> {
            Pose p = new Pose(rig); p.girth = girth; p.shape = shape; p.joint = joint; Flesh fl = new Flesh(rig); double[] ax = {.5, -.866, 0}, ar = {-.5, -.866, 0}; int bad = 0; double leg = 0; String who = ""; boolean tell = Boolean.getBoolean("tell"); List<String> out = new ArrayList<>();
            String[] f = new java.io.File("res/moves").list(); Arrays.sort(f);
            for (String n0 : f) { String n = n0.replace(".bin", ""); Motion.Clip c = Moves.of(n); if (c == null) continue; double[] ch = new double[Motion.N], last = null, last2 = null, lastL = null, lastR = null; double most = 0, at = 0, sway = 0; fl.reset();
                for (double t = 0; t < c.length; t += 1 / 60.0) { c.at(t, ch); Motion.solve(p, ch, .3, null, null); p.solve(0, 0, 0, Q.id(), 1); fl.update(p, 1, 1 / 60.0); int l = rig.id("armL"), r = rig.id("armR"); double[] a = p.q[l].clone(), b = p.q[r].clone();
                    if (last != null) { double d = Math.max(Math.abs(wrap(roll(Q.mul(Q.inv(last), a), ax))), Math.abs(wrap(roll(Q.mul(Q.inv(last2), b), ar)))); if (d > most) { most = d; at = t; } if (tell && n.equals(System.getProperty("move")) && d > .2) System.out.printf("   %.3f s: roll %.0f, hyaw %.2f cyaw %.2f hpit %.2f, er %.2f el %.2f, r %.2f %.2f %.2f, l %.2f %.2f %.2f, open %.1f %.1f%n", t, Math.toDegrees(d), ch[Motion.HYAW], ch[Motion.CYAW], ch[Motion.HPIT], ch[Motion.ER], ch[Motion.EL], ch[Motion.RX], ch[Motion.RY], ch[Motion.RZ], ch[Motion.LX], ch[Motion.LY], ch[Motion.LZ], ch[Motion.GR], ch[Motion.GL]); } last = a; last2 = b;
                    int g = rig.id("legL"), h = rig.id("legR"); double[] lg = p.q[g].clone(), rg = p.q[h].clone(), dn = {0, -1, 0}; if (lastL != null) { double d = Math.max(Math.abs(wrap(roll(Q.mul(Q.inv(lastL), lg), dn))), Math.abs(wrap(roll(Q.mul(Q.inv(lastR), rg), dn)))); if (d > leg) { leg = d; who = n; } } lastL = lg; lastR = rg;
                    for (String m : new String[]{"bicepsL", "bicepsR"}) { double[] w = p.sway[rig.id(m)]; sway = Math.max(sway, Math.sqrt(w[0] * w[0] + w[1] * w[1] + w[2] * w[2])); } }
                out.add(String.format("%-10s roll %5.0f deg in one frame at %.2f s, swing %.1f mm", n, Math.toDegrees(most), at, sway * 1000)); if (Math.toDegrees(most) > 12) bad++; }
            out.sort((a, b) -> Double.compare(Double.parseDouble(b.substring(16, 21).trim()), Double.parseDouble(a.substring(16, 21).trim()))); for (int i = 0; i < 8; i++) System.out.println("  " + out.get(i)); System.out.println("  " + bad + " of " + out.size() + " moves roll more than 12 degrees in a frame; thighs at most " + Math.round(Math.toDegrees(leg)) + " (" + who + ")");
            /* a point on the elbow as the upper arm carries it and as the forearm does */
            Motion.solve(p, Motion.rest(), .3, null, null); p.solve(0, 0, 0, Q.id(), 1); float[] m = p.matrices(0, 0, 0, 1); int a = rig.id("armL"), e = rig.id("foreL"), bi = rig.id("bicepsL"); Rig.Bone E = rig.get(e); double[] u = put(m, a, E.x, E.y, E.z), v = put(m, e, E.x, E.y, E.z); System.out.printf("  elbow of the upper arm is %.1f mm beside the elbow of the forearm%n", 1000 * Math.sqrt(sq(u[0] - v[0]) + sq(u[1] - v[1]) + sq(u[2] - v[2])));
            Rig.Bone A = rig.get(a), B = rig.get(bi); double dx = B.tx - B.x, dy = B.ty - B.y, l = Math.hypot(dx, dy); double[] c0 = put(m, bi, B.x, B.y, B.z), c1 = put(m, bi, B.tx, B.ty, B.tz), j = put(m, a, A.x, A.y, A.z); double wx = u[0] - j[0], wy = u[1] - j[1], wz = u[2] - j[2], wl = Math.sqrt(wx * wx + wy * wy + wz * wz), gx = v[0] - j[0], gy = v[1] - j[1], gz = v[2] - j[2], gl = Math.sqrt(gx * gx + gy * gy + gz * gz); double cx = c1[0] - c0[0], cy = c1[1] - c0[1], cz = c1[2] - c0[2], cl = Math.sqrt(cx * cx + cy * cy + cz * cz); System.out.printf("  biceps lies %.1f degrees across the arm bone%n", Math.toDegrees(Math.acos(Math.min(1, (cx * gx + cy * gy + cz * gz) / cl / gl))));
        });
    }
    static double sq(double v) { return v * v; }
    static double[] put(float[] m, int i, double x, double y, double z) { double[] o = new double[3]; for (int k = 0; k < 3; k++) o[k] = m[i * 12 + k * 4] * x + m[i * 12 + k * 4 + 1] * y + m[i * 12 + k * 4 + 2] * z + m[i * 12 + k * 4 + 3]; return o; }
    public interface Body { void go(Rig r, double[][] g, double[][] s, double[][] j); }
}
