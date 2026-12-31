package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;

/**
 * Keeps the town the hero is in: shuts the gates at dusk, rings the bell when somebody turns violent, sends the guards
 * and lets everyone else run home. Some nights the town's old enemy comes to a gate and tries to break it.
 */
public final class Watch {
    private final Game g; private Town t; private double beat, puff, alarm, stay, thanks; private final double[] where = new double[3]; private boolean rung; private final HashMap<Ward.Gate, Double> shut = new HashMap<>(), ajar = new HashMap<>(); private final HashSet<Ward.Gate> broken = new HashSet<>();
    boolean raids(Mob m) { return !raid.isEmpty() && raid.contains(m); }
    /** Do these two raid a town together? */ boolean together(Mob a, Mob b) { return raid.contains(a) && raid.contains(b); }
    /** The attackers of tonight, and how many the hero has brought down. */ private final ArrayList<Mob> raid = new ArrayList<>(); private int raiders, felled; private boolean fled; private double[] aim; Ward.Gate at; private long raidDay = -1; private String side = "";
    Watch(Game g) { this.g = g; }
    void clear() { t = null; alarm = stay = 0; rung = false; shut.clear(); ajar.clear(); broken.clear(); raid.clear(); raidDay = -1; if (g.world != null) g.world.gates.clear(); }

    boolean alarmed(Town q) { return q != null && q == t && alarm > 0; } /** Where the trouble is. */ double[] trouble() { return where; } public boolean raided() { return !raid.isEmpty(); } /** For tests: raiders still standing. */ public int raiders() { int n = 0; for (Mob m : raid) if (!m.dead()) n++; return n; } public Town town() { return t; }
    static String of(double angle) { return new String[]{"east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"}[(int) Math.floorMod(Math.round(angle / (Math.PI / 4)), 8L)]; }
    private boolean night() { return g.time > .815 || g.time < .225; }

    /** Somebody was attacked in the open; the bell is rung if it happened in town. */
    void violence(Actor by) { if (t != null && t.ward != null && Math.abs(by.m.y() - t.site.y) < 26 && Math.hypot(by.m.x() - t.site.x, by.m.z() - t.site.z) < t.site.radius + 30) call(by.m.x(), by.m.y(), by.m.z(), 9); }
    private void call(double x, double y, double z, double sec) { where[0] = x; where[1] = y; where[2] = z; alarm = Math.max(alarm, sec); if (rung) return; rung = true; for (int i = 0; i < 6; i++) g.later(.1 + i * .75, () -> { if (t != null) g.sound.at("alarm_bell", t.site.x, t.site.y + 9, t.site.z, 2.6, 1); }); }

    void update(double dt) {
        smoke(dt); alarm -= dt; if (alarm < 0) rung = false; for (var e : ajar.entrySet()) e.setValue(e.getValue() - dt); bash(dt); if ((beat -= dt) > 0) return; beat = .4;
        Town q = g.world.gen().townAt(g.player.a.m.x(), g.player.a.m.z(), 34); if (q != t) { long keep = raidDay; clear(); raidDay = keep; t = q; if (t != null && t.ward != null) for (Ward.Gate o : t.ward.gates) for (int[] b : o.bars) g.world.gates.add(Game.key(b[0], b[1], b[2])); } if (t == null || t.ward == null) return; stay += .4;
        // who is a danger here?
        Mob worst = null; double near = 1e9; for (Mob m : g.mobs) if (!m.dead() && m.foe() && m.den == null && Math.abs(m.m.y() - t.site.y) < 26) { double d = Math.hypot(m.m.x() - t.site.x, m.m.z() - t.site.z); if (d < t.site.radius + 40 && d < near && (m.march != null || m.target() != null || d < t.site.radius)) { near = d; worst = m; } } if (worst != null) call(worst.m.x(), worst.m.y(), worst.m.z(), 5);
        for (Ward.Gate o : t.ward.gates) gate(o); raid();
    }

    // ------------------------------------------------------------ gates
    private boolean shut(Ward.Gate o) { for (int[] b : o.bars) if (g.world.get(b[0], b[1], b[2]) == b[3]) return true; return false; }
    private double[] local(Ward.Gate o, double x, double z) { double dx = x - o.x - .5, dz = z - o.z - .5; return o.side < 2 ? new double[]{dz, o.side == 1 ? dx : -dx} : new double[]{dx, o.side == 3 ? dz : -dz}; }
    private void gate(Ward.Gate o) {
        if (!g.world.ready(o.x - 8, o.z - 8) || !g.world.ready(o.x + 8, o.z + 8)) return; if (!night()) broken.remove(o); boolean close = !broken.contains(o) && (night() || alarm > 0) && ajar.getOrDefault(o, 0.0) <= 0, in = false, foe = false; double half = t.ward.level == 0 ? 1.6 : 2.6;
        for (Mob m : g.mobs) if (!m.dead() && Math.abs(m.m.y() - o.y) < 4) { double[] p = local(o, m.m.x(), m.m.z()); if (Math.abs(p[0]) > half + 4 || Math.abs(p[1]) > 7) continue; if (m.foe()) foe = true; else if (Math.abs(p[0]) < half - .2 && Math.abs(p[1]) < 2.6) in = true; } double[] p = local(o, g.player.a.m.x(), g.player.a.m.z()); boolean hero = Math.abs(p[0]) < half + .4 && Math.abs(p[1]) < 1.2; if (in && !foe) ajar.put(o, 2.0); if (in && !foe || hero) close = false;
        boolean is = shut(o); if (close != is) set(o, close, is ? "door" : "gate");
    }
    private void set(Ward.Gate o, boolean close, String sound) { World w = g.world; w.begin(); for (int[] b : o.bars) { int v = w.get(b[0], b[1], b[2]); if (close && (v & 255) == AIR) w.set(b[0], b[1], b[2], b[3], 0); else if (!close && v == b[3]) w.set(b[0], b[1], b[2], AIR, 0); } w.end(); g.sound.at(sound, o.x + .5, o.y + 1, o.z + .5, 1, t.ward.level == 2 ? .8 : 1.1); }
    /** Is this cell part of a town gate? */ Ward.Gate gate(int x, int y, int z) { if (t == null || t.ward == null || !g.world.gates.contains(Game.key(x, y, z))) return null; for (Ward.Gate o : t.ward.gates) for (int[] b : o.bars) if (b[0] == x && b[1] == y && b[2] == z) return o; return null; }
    /** The hero asks to be let through. */ boolean knock(int x, int y, int z) { Ward.Gate o = gate(x, y, z); if (o == null) return false; if (g.renown(t.site) <= Game.OUTLAW) { g.toast("The guards will not open for you"); return true; } ajar.put(o, 6.0); set(o, false, "gate"); return true; }

    // ------------------------------------------------------------ night raids
    private void raid() {
        if (raid.isEmpty()) {
            if (g.peaceful || raidDay == day() || stay < 25 || !(g.time > .85 && g.time < .985 || g.time < .12)) return; raidDay = day(); if (new Random(t.site.x * 31L + t.site.z * 17L + raidDay * 7919L).nextDouble() < .34) begin(); return;
        }
        boolean rout = !night() || raiders > 2 && raiders() * 3 <= raiders; if (rout && !fled) { fled = true; if (night()) g.hud.banner("They run!", t.many() + " do not like these odds"); } for (int i = raid.size() - 1; i >= 0; i--) { Mob m = raid.get(i); if (m.dead()) { if (m.last() == g.player.a) felled++; raid.remove(i); } else if (!g.mobs.contains(m)) { if (!m.routed()) raiders--; raid.remove(i); } else if (rout) { m.routed(true); double dx = m.m.x() - t.site.x, dz = m.m.z() - t.site.z, l = Math.hypot(dx, dz) + .1; m.target(null); m.march = new double[]{m.m.x() + dx / l * 40, m.m.z() + dz / l * 40}; if (m.dist(g.player.a) > 60 && l > t.site.radius || ++m.lost > 60) g.mobs.remove(m); } else if (at != null && (broken.contains(at) || !shut(at))) { double[] p = local(at, m.m.x(), m.m.z()); m.march = p[1] > 1 ? new double[]{at.x + .5, at.z + .5} : new double[]{t.site.x + .5, t.site.z + .5}; } }
        if (!raid.isEmpty()) return; if (raiders <= 0) return; String n = t.site.name; for (Mob m : g.mobs) if (m.life != null && !m.dead() && m.life.town == t) { m.feel(Face.Feel.GLAD, 6); if (m.dist(g.player.a) < 40) m.act(Gesture.CHEER); if (felled > 0) m.trust(m.trust() + 2); }
        if (felled > 0) { int pay = (18 + 14 * t.site.size) * (felled + 1) / 2 + 10; g.player.bag.add(new Items.Stack(Items.PESO, pay)); g.renown(t.site, 3); g.player.growth.gain(40 + 8 * felled); g.hud.banner(n + " stands", "The elder thanks you with " + Peso.say(pay)); g.sound.ui("goal", .5, 1); } else g.hud.banner(n + " stands", "The guards held the " + side + " gate"); aim = null; at = null;
    }
    private long day() { return g.time < .5 ? g.day - 1 : g.day; }
    /** The enemy gathers outside the gate that faces its home. For tests too. */
    public boolean begin() {
        if (t == null || t.ward == null || g.delve.tamed(t)) return false; if (raided()) return true; double best = -9; at = null; for (Ward.Gate o : t.ward.gates) { double a = Math.atan2(o.z - t.site.z, o.x - t.site.x), c = Math.cos(a - t.lair); if (c > best && g.world.ready(o.x, o.z)) { best = c; at = o; } } if (at == null) return false;
        int dx = at.side == 1 ? 1 : at.side == 0 ? -1 : 0, dz = at.side == 3 ? 1 : at.side == 2 ? -1 : 0, n = 3 + t.ward.level + Math.max(0, g.opt.difficulty - 1) + (t.foe == Actor.Kind.GLOB ? 2 : 0); raid.clear(); felled = 0; fled = false; for (int i = 0; i < n * 6 && raid.size() < n; i++) { double d = 30 - i * .3 + g.rnd.nextDouble() * 6, s = (g.rnd.nextDouble() - .5) * 18, x = at.x + .5 + dx * d + dz * s, z = at.z + .5 + dz * d + dx * s; if (!g.world.ready(x, z)) continue; double y = g.world.floor(x, H - 6, z); if (y < SEA + .5 || Math.abs(y - at.y) > 14) continue; Mob m = Mob.of(g, t.foe, x, y + .05, z); if (!m.m.free(x, y + .3, z)) continue; m.march = new double[]{at.x + .5 + dx * 1.2, at.z + .5 + dz * 1.2}; g.mobs.add(m); raid.add(m); }
        raiders = raid.size(); if (raiders == 0) return false; side = of(Math.atan2(at.z - t.site.z, at.x - t.site.x)); g.hud.banner("The bell of " + t.site.name + " rings", t.many() + " at the " + side + " gate"); call(at.x + dx * 12, at.y, at.z + dz * 12, 12); return true;
    }
    /** Attackers in front of a shut gate beat on it until it breaks. */
    private void bash(double dt) {
        if (at == null || raid.isEmpty() || broken.contains(at) || t == null || !shut(at)) return; int n = 0; for (Mob m : raid) { double[] p = local(at, m.m.x(), m.m.z()); if (!m.dead() && m.target() == null && Math.abs(p[0]) < 3.4 && p[1] > 0 && p[1] < 3.4) { n++; if (m.f != null && m.f.attack == null && g.rnd.nextDouble() < dt * .8) m.f.press(1); } } if (n == 0) return;
        double h = shut.getOrDefault(at, 0.0), k = h + dt * n; if ((int) (k / 1.4) != (int) (h / 1.4)) { double y = at.y + 1.2; g.sound.at(t.ward.level == 2 ? "clang" : "smash", at.x + .5, y, at.z + .5, 1.2, .7 + g.rnd.nextDouble() * .2); g.fx.burst(Fx.CHUNK, 8, at.x + .5, y, at.z + .5, .8, 2.4, .07, .6, t.ward.level == 2 ? 0xff9098a0 : 0xff8a6038, 0, 11); } shut.put(at, k);
        if (k > new double[]{10, 32, 64}[t.ward.level]) { broken.add(at); shut.remove(at); set(at, false, "crumble"); g.fx.burst(Fx.CHUNK, 40, at.x + .5, at.y + 1.4, at.z + .5, 1.6, 4, .11, 1.1, 0xff8a6038, 0, 11); g.hud.banner("The " + side + " gate is broken", "Stand with the guards"); }
    }

    /** Smoke rises from the chimneys while people are at home and cooking. */
    private void smoke(double dt) { if (t == null || g.blind || (puff -= dt) > 0) return; puff = .16; boolean busy = g.time > .24 && g.time < .34 || g.time > .46 && g.time < .56 || g.time > .68 && g.time < .93; int n = 0, k = 0; for (double[] c : t.smoke) { double d = Math.abs(c[0] - g.cam.x) + Math.abs(c[2] - g.cam.z); if (d > 170 || !busy && k++ % 3 != 0 || n++ > 13) continue; int q = 0xb0 + g.rnd.nextInt(40); g.fx.add(Fx.SMOKE, c[0] + g.rnd.nextGaussian() * .04, c[1], c[2] + g.rnd.nextGaussian() * .04, g.rnd.nextGaussian() * .10, 1.7 + g.rnd.nextDouble() * .4, g.rnd.nextGaussian() * .10, .62 + g.rnd.nextDouble() * .22, 19 + g.rnd.nextDouble() * 7, 0x8c000000 | q << 16 | q << 8 | q, 0, 0, 0); } }
}
