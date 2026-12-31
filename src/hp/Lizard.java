package hp;

import static engine.anim.Sculpt.*;

import engine.anim.*;
import java.util.*;

/**
 * The lizard folk of Deepwell: five kinds, seven feet tall, a little taller than the tallest human. They walk upright and carry a long heavy
 * tail.
 */
public final class Lizard {
    /** Seven feet. */ public static final double TALL = 2.134;
    public static final String[] NAMES = {"Basalt Mason", "Glowcap Tender", "Cistern Keeper", "Ember Potter", "Echo Elder"};
    static final Biped[] BODY = new Biped[5];
    static { for (int i = 0; i < 5; i++) { Biped b = BODY[i] = new Biped(); b.leg = 1.067; b.torso = .65; b.neck = .13; b.head = .28; b.shoulder = .29; b.arm = .65; b.hipW = .155; b.foot = .27; b.hand = 1.6; b.knee = .5; b.ankle = .17; b.cape = b.tail = false; Models.measure(NAMES[i], b); } }
    private Lizard() { }

    static String key(int i) { return "lizard" + i; }
    /** The bones; the skin comes from art/models, where tools/lizards.sh has put it. */
    static Cast.Model body(int i) {
        Biped b = BODY[i]; Rig r = b.rig(); r.place(Models.joints(NAMES[i])); double sh = b.leg + b.torso, top = sh + b.neck + b.head; Sculpt s = new Sculpt(r); s.stump = 0xa04a52;
        s.group(.03, LEATHER).ball("chest", 0, sh - .15, 0, .2, .3, .15, 0x5a5048, .1).ball("head", 0, top - .15, .05, .1, .15, .15, 0x5a5048, .02).cone("hips", 0, b.leg + .1, 0, 0, b.leg - .1, 0, .15, .16, 0x5a5048, .02); return Cast.model(r, s, TALL);
    }
    private static final String[] CALLED = {"Sskarn", "Ithka", "Orrusk", "Tessik", "Vash", "Quillu", "Rhazz", "Nimsa", "Korrith", "Ossel", "Zekka", "Marruk", "Ishaal", "Threnn", "Uzzo", "Sessaly", "Drask", "Yllith", "Hakku", "Pirrsa"};
    /** Their own names; a human who lives among them keeps theirs. */ static String name(int seed, int n, boolean scaly, String human) { return scaly ? CALLED[Math.floorMod(seed * 7 + n * 3, CALLED.length)] : human; }
    /** The long tail swings against the hips, faster when they walk, and never lies still for long. Under low lintels they bow their heads. */
    static void live(Mob a, double dt) {
        Rig r = a.model.rig; if (a.pose == null || a.dead()) return; boolean low = a.g.world.solidAt(a.m.x(), a.m.y() + 2.12, a.m.z()) || a.g.world.solidAt(a.m.x() + Math.sin(a.yaw()) * .35, a.m.y() + 2.12, a.m.z() + Math.cos(a.yaw()) * .35); a.bow(a.bow() + ((low ? 1 : 0) - a.bow()) * Math.min(1, dt * 7));
        if (a.bow() > .01) { int s = r.find("spine"), h = r.find("head"); if (s >= 0) a.pose.q[s] = Q.mul(a.pose.q[s], Q.euler(.42 * a.bow(), 0, 0)); if (h >= 0) a.pose.q[h] = Q.mul(a.pose.q[h], Q.euler(-.20 * a.bow(), 0, 0)); }
        // the tail: swings against the steps, sinks to rest, lashes when they are angry, and flies out straight when they whirl
        double go = Math.min(1, Math.hypot(a.m.vx(), a.m.vz()) / 1.5), ph = a.f.travel.phase * 6.2832, t = a.age() + a.phase(), angry = a.target() != null ? 1 : 0, w = a.f.playing("whip") ? Math.sin(Math.min(1, a.f.playTime() / .66) * Math.PI) : 0;
        for (int i = 0; i < 4; i++) { int k = r.find("tail" + (i + 1)); if (k < 0) continue; double lag = i * .75, y = Math.sin(ph - lag) * .11 * go + Math.sin(t * (.9 + angry * 1.8) - lag) * (.05 + .05 * angry + i * .025) * (1 - go * .5), x = Math.sin(t * .6 - lag) * .02 + go * .05 + angry * (i == 0 ? .10 : .03); a.pose.q[k] = Q.euler(x * (1 - w) + w * (i == 0 ? .42 : .10), y * (1 - w) - w * (i == 0 ? .10 : .24), 0); }
    }
    /** How far round they are in a blow with the tail. */ static double whirl(Mob a) { if (a.f == null || !a.f.playing("whip")) return 0; double u = Math.max(0, Math.min(1, (a.f.playTime() - .16) / .42)); return 6.2832 * u * u * (3 - 2 * u); }
}
