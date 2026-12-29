import engine.anim.*;
import engine.core.Jobs;
import hp.*;
import java.util.*;

/** Ragdoll check without a window: every creature is dropped on flat ground, hit, and cut apart. Fails when a body stretches, sinks, explodes or never comes to rest. */
public class Limp {
    static final Ragdoll.Ground FLAT = new Ragdoll.Ground() {
        public double push(double x, double y, double z, double r, double[] n) { n[0] = 0; n[1] = 1; n[2] = 0; return Math.max(0, r - y); }
        public boolean water(double x, double y, double z) { return false; }
    };
    public static void main(String[] a) {
        Cast c = new Cast(new Jobs()); int bad = 0;
        for (String name : new String[]{"hero", "folk0", "gruk", "boneling", "golem", "wolf", "sheep", "boar", "deer", "hen", "glob", "ogre", "troll", "bull", "gargoyle", "wraith", "mimic", "weaver", "skitter", "queen", "dragon"}) {
            Cast.Model m = c.get(name); int cases = 0; double worst = 0, rest = 0, low = 9;
            ArrayList<Integer> masks = new ArrayList<>(); masks.add(m.rig.allParts()); for (int p = 1; p < 31; p++) if ((m.rig.allParts() >> p & 1) != 0 && m.rig.cut(p) != null) masks.add(m.rig.subtree(p));
            for (int mask : masks) for (int k = 0; k < 4; k++) {
                Pose p = new Pose(m.rig); if (m.quad != null) m.quad.pose(p, new Quad.State(), 0); else if (m.rig.find("handL") >= 0) Motion.solve(p, Motion.rest(), 0, null, null); p.solve(0, .02, 0, Q.axis(0, 1, 0, k * 1.4), m.scale);
                Ragdoll r = new Ragdoll(p, m.scale, mask, new double[]{0, 0, 0}, null); r.hit(0, m.height * .7, 0, k * 3.0 - 4, 2 + k, 3 - k * 2, .5); double t = 0, peak = 0; while (t < 9 && r.quiet < 1.5) { r.update(1 / 90.0, FLAT); r.apply(p); t += 1 / 90.0; if (t > .5) peak = Math.max(peak, r.strain()); if (!r.sane()) break; }
                cases++; worst = Math.max(worst, peak); rest = Math.max(rest, t); low = Math.min(low, r.lowest()); if (!r.sane() || peak > .35 || r.lowest() < -.08) { bad++; System.out.printf("  %s mask %x try %d: strain %.2f lowest %.2f sane %b%n", name, mask, k, peak, r.lowest(), r.sane()); }
            }
            System.out.printf("%-9s %2d bodies, worst stretch %.0f%%, at rest after at most %.1f s, lowest point %.2f%n", name, cases, worst * 100, rest, low);
        }
        System.out.println(bad == 0 ? "ragdolls ok" : bad + " bad bodies"); System.exit(bad == 0 ? 0 : 1);
    }
}
