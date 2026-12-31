package hp;

import engine.anim.*;
import engine.gfx.Fx;
import java.io.*;
import java.util.*;

/**
 * Places the hero wants to find again: marks set on the map, and the tombstone that stands where the hero fell and keeps
 * everything that was in the bag. The hero can travel to any of them in a cloud of glitter.
 */
public final class Marks {
    public static final int[] COLORS = {0xffff8a30, 0xff4fd0e0, 0xff8ad84a, 0xffff6a9a, 0xffb48aff, 0xffffd84a}; public static final String[] SHADES = {"Amber", "Teal", "Leaf", "Rose", "Violet", "Gold"};
    public static class Mark { public String name = ""; public double x, y, z; public int color; /** Set standing there, so the height is exact, for example in a cave. */ public boolean exact; int argb() { return COLORS[Math.floorMod(color, COLORS.length)]; } }
    public static final class Grave extends Mark { /** The bag, then what was worn. */ public final Bag bag = new Bag(36 + Wear.Slot.values().length + Trinket.WORN); int day; public String how = ""; public double yaw; double age; /** What a robber kept, or null, and the name they go by. */ public Items.Stack kept; String thief = ""; boolean haunted; @Override int argb() { return 0xffb9c8ff; } }
    public final List<Mark> own = new ArrayList<>(); public final List<Grave> graves = new ArrayList<>(); private final Game g; private Actor killer; private boolean buried; private double[] safe; private double mote;
    Marks(Game g) { this.g = g; }
    void clear() { own.clear(); graves.clear(); trip = null; buried = laid = false; safe = null; killer = null; }

    /** Everything of the hero's own, for the little map. */ List<Mark> pins() { if (graves.isEmpty()) return own; List<Mark> l = new ArrayList<>(own); l.addAll(graves); return l; }

    // ------------------------------------------------------------ marks on the map
    /** Marks a place. exact: y is a floor to stand on; otherwise the ground is looked for on arrival. */
    public Mark add(String name, double x, double y, double z, boolean exact) { Mark m = new Mark(); m.name = name; m.x = x; m.y = y; m.z = z; m.exact = exact; m.color = own.size() % COLORS.length; own.add(m); g.sound.ui("goal", .4, 1.4); return m; }
    /** Marks the spot where the hero stands. */
    public Mark here() { Actor a = g.player.a; for (Mark m : own) if (Math.hypot(m.x - a.m.x(), m.z - a.m.z()) < 3 && Math.abs(m.y - a.m.y()) < 4) { g.toast(m.name + " is marked already"); return m; } Mark m = add(title(a.m.x(), a.m.y(), a.m.z()), a.m.x(), a.m.y(), a.m.z(), true); g.toast("Marked: " + m.name + ". Press M to see it, or to travel back here"); g.goal("mark"); for (int i = 0; i < 26; i++) glitter(a.m.x(), a.m.y() + .1, a.m.z(), .7, m.argb()); return m; }
    /** A name for a place, after what is there. */
    String title(double x, double y, double z) {
        String s = null; Town t = g.world.main.townAt(x, z, 20); if (g.places.here != null) s = g.places.here.site.name; else if (g.places.ruin != null) s = g.places.ruin.name; else if (t != null) s = t.site.name; else if (g.delve.holds(x, y + 1, z)) s = "Dungeon"; else if (y < g.world.main.column(x, z, new Gen.Col()).h - 8) s = "Cave, " + (int) Math.max(1, Blocks.SEA + 8 - y) + " m down"; else { int b = g.world.biome(x, z); if (b < 0) b = g.world.main.column(x, z, new Gen.Col()).bio; /* too far away to be loaded */ s = Gen.BIOMES[b]; } int n = 1; String q = s; while (taken(q)) q = s + " " + ++n; return q;
    }
    private boolean taken(String s) { for (Mark m : own) if (m.name.equals(s)) return true; return false; }

    // ------------------------------------------------------------ falling, and coming back for one's things
    void fell(Actor by) { killer = by; buried = false; }
    void update(double dt) {
        Actor a = g.player.a; if (!a.dead()) { buried = false; if (a.m.ground() && g.space.medium(a.m.x(), a.m.y() + .2, a.m.z()) == 0) safe = new double[]{a.m.x(), a.m.y(), a.m.z()}; } else if (!buried && a.dieAge() > 1.2) { buried = true; bury(); }
        for (int i = graves.size() - 1; i >= 0; i--) { Grave q = graves.get(i); q.age += dt; double d = Math.hypot(q.x - a.m.x(), q.z - a.m.z()); if (a.dead() || q.age < 2.5) continue; if (q.kept != null && !q.haunted && d < 46 && Math.abs(q.y - a.m.y()) < 20 && g.world.ready(q.x, q.z)) { q.haunted = true; g.road.loiter(q); } if (d < 1.5 && Math.abs(q.y - a.m.y()) < 2.2) open(q); }
        mote -= dt; if (mote < 0) { mote = .16; for (Grave q : graves) if (Math.hypot(q.x - a.m.x(), q.z - a.m.z()) < 50) g.fx.add(Fx.STAR, q.x + g.rnd.nextGaussian() * .4, q.y + .2 + g.rnd.nextDouble() * .8, q.z + g.rnd.nextGaussian() * .4, 0, .35, 0, .05, 2.2, 0xffc8d8ff, 4, -.05, .3); } journey(dt);
    }
    private boolean laid; /** The hero lies there and everything they had is in the grave: the body only still looks dressed. */ boolean laid() { return laid; }
    /** Waking up with nothing: no clothes, nothing in the hand. */ void woke() { Actor a = g.player.a; if (laid) { Arrays.fill(a.worn, null); g.player.limits(); } laid = false; }
    private void bury() {
        if (g.creative) return; Player p = g.player; Actor a = p.a; boolean any = false; g.menu.drop(); /* what the cursor, the pot or the enchanter still held */ for (Items.Stack s : p.bag.s) any |= s != null; for (Wear w : a.worn) any |= w != null; for (Items.Stack s : p.trinkets.s) any |= s != null; if (!any) return; Grave q = new Grave(); double y = g.world.floor(a.m.x(), a.m.y() + 1.4, a.m.z()); boolean bad = y < 0 || a.m.y() - y > 5 || g.space.medium(a.m.x(), a.m.y() + .3, a.m.z()) == 2 || g.space.medium(a.m.x(), y + .3, a.m.z()) == 2; double[] at = bad && safe != null ? safe : new double[]{a.m.x(), y < 0 ? a.m.y() : y, a.m.z()};
        for (int i = 0; i < 8; i++) for (Grave o : graves) if (Math.hypot(o.x - at[0], o.z - at[2]) < 1.2 && Math.abs(o.y - at[1]) < 2) at = new double[]{at[0] + 1.3, at[1], at[2] + .4}; q.x = at[0]; q.y = at[1]; q.z = at[2]; q.exact = true; q.day = g.day; q.yaw = a.yaw(); q.name = "Your tombstone"; String who = killer == null ? null : killer instanceof Mob k && k.name != null ? k.name : "a " + Facts.pretty(killer.kind).toLowerCase(); q.how = who == null ? "Fell here" : "Fell to " + who;
        for (int i = 0; i < 36; i++) { q.bag.s[i] = p.bag.s[i]; p.bag.s[i] = null; } for (int i = 0; i < a.worn.length; i++) if (a.worn[i] != null) q.bag.s[36 + i] = new Items.Stack(a.worn[i]); for (int i = 0; i < Trinket.WORN; i++) { q.bag.s[36 + a.worn.length + i] = p.trinkets.s[i]; p.trinkets.s[i] = null; } p.trinkets.changed(); laid = true; p.bag.changes++;
        if (killer instanceof Mob m && m.road != null && m.road.part == Road.Part.ROBBER) { int best = -1; double v = 24; for (int i = 0; i < 36; i++) if (q.bag.s[i] != null) { double w = Shop.value(q.bag.s[i]) * q.bag.s[i].n; if (w > v) { v = w; best = i; } } if (best >= 0) { q.kept = q.bag.s[best]; q.bag.s[best] = null; q.thief = m.name; } }
        graves.add(q); g.sound.at("break", q.x, q.y, q.z, .8, .5); for (int i = 0; i < 24; i++) glitter(q.x, q.y, q.z, .6, 0xffc8d8ff); killer = null; g.save();
    }
    /** Everything goes back to where it was in the bag; what does not fit any more stays. */
    private void open(Grave q) {
        Bag b = g.player.bag; int n = 0; for (int i = 0; i < 36; i++) if (q.bag.s[i] != null && b.s[i] == null) { b.s[i] = q.bag.s[i]; q.bag.s[i] = null; n++; } boolean left = false; Actor me = g.player.a; for (int i = 0; i < me.worn.length; i++) if (q.bag.s[36 + i] != null && me.worn[i] == null) { me.worn[i] = q.bag.s[36 + i].wear; q.bag.s[36 + i] = null; n++; g.player.dressed(); } Trinket.Set tr = g.player.trinkets; for (int i = 0; i < Trinket.WORN; i++) { Items.Stack t = q.bag.s[36 + me.worn.length + i]; if (t != null && tr.s[i] == null && !tr.has(Trinket.of(t.id))) { tr.s[i] = t; q.bag.s[36 + me.worn.length + i] = null; n++; tr.changed(); } } for (int i = 0; i < q.bag.s.length; i++) if (q.bag.s[i] != null) { int over = b.add(q.bag.s[i]); if (over <= 0) { q.bag.s[i] = null; n++; } else { q.bag.s[i].n = over; left = true; } }
        if (left) { if (n > 0 || q.age > 1e4) g.toast("Your bag is full. The rest stays here"); q.age = 2; return; } graves.remove(q); g.sound.ui("goal", .7, 1); g.hud.word("Everything is yours again"); g.player.a.feel(Face.Feel.GLAD, 3); g.goal("grave"); for (int i = 0; i < 60; i++) glitter(q.x, q.y, q.z, .8, i % 3 == 0 ? 0xffffffff : 0xffb9c8ff); g.fx.burst(Fx.CHUNK, 14, q.x, q.y + .5, q.z, .3, 2.4, .08, 1, 0xff9aa0a8, 0, 9); if (q.kept != null) g.toast(q.thief + " still has your " + q.kept.name());
    }
    /** The headstone. */
    static void stone(Shape s) {
        s.paint(Sculpt.STONE, 0x7d858c).box(0, .06, .10, .46, .06, .34).paint(Sculpt.STONE, 0xa4adb4).box(0, .48, 0, .33, .38, .085); for (int i = 0; i < 22; i++) { double t = (i + .5) / 22, h = .33 * Math.sin(Math.acos(t)); s.box(0, .86 + t * .33, 0, h, .33 / 44 + .001, .085); }
        s.paint(Sculpt.STONE, 0x8b949c).box(0, .30, .09, .26, .012, .008).box(0, .24, .09, .20, .012, .008).box(0, .18, .09, .23, .012, .008); s.paint(Sculpt.GLOW, 0xa8c4ff).glow(.7); double[][] star = new double[4][]; for (int k = 0; k < 4; k++) { double a = k * Math.PI / 2; s.bar(4, 0, .74, .088, .030, Math.sin(a) * .17, .74 + Math.cos(a) * .17, .088, .004); } s.glow(0);
        s.paint(Sculpt.HAIR, 0x5c8a45); for (int i = 0; i < 11; i++) { double x = -.42 + i * .084; s.bar(4, x, .10, .40, .012, x + .03 * Math.sin(i * 2.3), .24 + .06 * Math.sin(i * 1.7), .42, .002); } s.paint(Sculpt.CLOTH, 0xf4f0ff).gem(-.24, .24, .36, .05).gem(-.12, .20, .40, .04).paint(Sculpt.CLOTH, 0xffd45a).gem(-.24, .27, .38, .02);
    }
    void draw() { for (Grave q : graves) { double x = q.x - g.cam.x, y = q.y - g.cam.y, z = q.z - g.cam.z; if (x * x + y * y + z * z > 200 * 200) continue; double up = Math.min(1, q.age * 1.6); g.gear.hold(g.gear.grave(), x, y - (1 - up) * (1 - up) * 1.1, z, Q.axis(0, 1, 0, q.yaw), 1.15, 0); g.light(q.x, q.y + 1, q.z, .35, .5, .95, 7); } }

    // ------------------------------------------------------------ travelling in a cloud of glitter
    private static final class Trip { Mark to; double t; int step; double[] at; }
    private Trip trip; /** On the way right now: nothing can happen to the hero, and no key does anything. */ public boolean away() { return trip != null; } boolean unseen() { return trip != null && (trip.step == 0 ? trip.t > 1.05 : trip.step == 1 || trip.t < .25); }
    /** Why the hero cannot leave now, or null. */
    public String held() { Actor a = g.player.a; if (a.dead() || trip != null) return "Not now"; for (Mob m : g.mobs) if (m.foe() && !m.dead() && m.target() == a && m.dist(a) < 30) return "Not while somebody is after you"; return a.m.ground() || g.player.boat != null || g.fly || a.m.wet() > .3 ? null : "Stand on something first"; }
    /** Sets off. Returns false, with a word about why, when the hero has to stay. */
    public boolean go(Mark m) { String s = held(); if (s != null) { g.toast(s); return false; } trip = new Trip(); trip.to = m; g.player.boat = null; g.player.a.act(Gesture.CHEER); g.sound.ui("glitter", .5, 1.25); g.goal("travel"); return true; }
    public boolean go(String name, double x, double y, double z, boolean exact) { Mark m = new Mark(); m.name = name; m.x = x; m.y = y; m.z = z; m.exact = exact; m.color = 1; return go(m); }
    private void glitter(double x, double y, double z, double r, int c) { double a = g.rnd.nextDouble() * 6.283, q = r * Math.sqrt(g.rnd.nextDouble()); g.fx.add(g.rnd.nextInt(3) == 0 ? Fx.SPARK : Fx.STAR, x + Math.sin(a) * q, y + g.rnd.nextDouble() * 1.7, z + Math.cos(a) * q, Math.sin(a) * .5, .5 + g.rnd.nextDouble() * 1.4, Math.cos(a) * .5, .05 + g.rnd.nextDouble() * .07, .8 + g.rnd.nextDouble() * 1.1, c, 6, .35, .6); }
    private void journey(double dt) {
        Trip t = trip; if (t == null) return; t.t += dt; Actor a = g.player.a; int c = t.to.argb(); a.m.vx(a.m.vz(0));
        if (t.step == 0) { /* two bands of light wind up around the hero */
            for (int k = 0; k < 2; k++) { double w = t.t * 9 + k * Math.PI, h = 1.9 * (t.t * 1.4 % 1), r = .75 - .25 * t.t; g.fx.add(Fx.STAR, a.m.x() + Math.sin(w) * r, a.m.y() + h, a.m.z() + Math.cos(w) * r, 0, .25, 0, .10, .8, k == 0 ? c : 0xffffffff, 7, 0, .4); } if (t.t > .5) for (int i = 0; i < 3; i++) glitter(a.m.x(), a.m.y(), a.m.z(), .45, i == 0 ? 0xffffffff : c); g.light(a.m.x(), a.m.y() + 1, a.m.z(), 1.2 * t.t, 1.3 * t.t, 1.8 * t.t, 10);
            if (t.t > 1.05 && t.at == null) { t.at = new double[]{a.m.x(), a.m.y(), a.m.z()}; for (int i = 0; i < 70; i++) glitter(a.m.x(), a.m.y(), a.m.z(), .5, i % 3 == 0 ? 0xffffffff : c); g.fx.upright("Teleport", a.m.x(), a.m.y() + 1.1, a.m.z(), 1.4, .8, c, 5); g.sound.at("glitter", a.m.x(), a.m.y(), a.m.z(), 1, 1.2); } if (t.t > 1.6) { t.step = 1; t.t = 0; a.m.x(t.to.x); a.m.z(t.to.z); a.m.y(t.to.exact ? t.to.y + .06 : Math.max(g.world.main.column(t.to.x, t.to.z, new Gen.Col()).h, Blocks.SEA) + 2); a.m.vy(0); a.m.fell(0); g.cam.x = a.m.x(); g.cam.y = a.m.y() + 2; g.cam.z = a.m.z(); g.pets(a); g.R.cut(); }
        } else if (t.step == 1) { /* waits in the light until the land is there */
            a.m.vy(0); a.m.fell(0); boolean ready = true; for (int i = -1; i <= 1; i++) for (int k = -1; k <= 1; k++) ready &= g.world.ready(t.to.x + i * 24, t.to.z + k * 24); a.m.y(t.to.exact ? t.to.y + .06 : a.m.y()); if (!ready && t.t < 20 || t.t < .35) return;
            double y = t.to.exact ? t.to.y : g.world.floor(t.to.x, Blocks.H - 6, t.to.z); if (t.to.exact) { double f = g.world.floor(t.to.x, t.to.y + 1.2, t.to.z); if (f >= 0 && Math.abs(f - t.to.y) < 6) y = f; for (int i = 0; i < 40 && (g.world.solidAt(t.to.x, y + .4, t.to.z) || g.world.solidAt(t.to.x, y + 1.4, t.to.z)); i++) y++; } a.m.y(Math.max(y, 1) + .06); g.cam.y = a.m.y() + 2; g.R.cut(); t.step = 2; t.t = 0; g.sound.at("glitter", a.m.x(), a.m.y(), a.m.z(), 1, .9);
        } else { a.m.fell(0); int n = t.t < .35 ? 9 : t.t < .9 ? 2 : 0; for (int i = 0; i < n; i++) glitter(a.m.x(), a.m.y(), a.m.z(), .4 + t.t * 1.6, i % 3 == 0 ? 0xffffffff : c); g.light(a.m.x(), a.m.y() + 1, a.m.z(), 1.6 * (1.2 - t.t), 1.7 * (1.2 - t.t), 2.2 * (1.2 - t.t), 11); if (t.t > 1.2) { trip = null; g.toast(t.to.name); } }
    }
    /** How white the picture is, from 0 to 1. */ float veil() { Trip t = trip; return t == null ? 0 : (float) (t.step == 0 ? Math.max(0, (t.t - 1.1) / .5) : t.step == 1 ? 1 : Math.max(0, 1 - t.t / .7)); }

    // ------------------------------------------------------------ on the screen
    /** Signs in the world for the goal, tombstones and marks that are not too far away. */
    void signs(Hud h) {
        Actor a = g.player.a; if (g.mark != null) { Gen.Col c = goalCol; if (goalX != g.mark[0] || goalZ != g.mark[1]) { goalX = g.mark[0]; goalZ = g.mark[1]; g.world.main.column(goalX, goalZ, c); } sign(h, goalX, Math.max(c.h, Blocks.SEA) + 3, goalZ, "Goal", 0xffff8a30, true); } for (Mark m : own) if (Math.hypot(m.x - a.m.x(), m.z - a.m.z()) < 900) sign(h, m.x, m.y + 2.4, m.z, m.name, m.argb(), false); for (Grave q : graves) sign(h, q.x, q.y + 2, q.z, q.name, q.argb(), true);
    }
    private final Gen.Col goalCol = new Gen.Col(); private double goalX = 1e18, goalZ;
    private void sign(Hud h, double x, double y, double z, String name, int c, boolean always) {
        double d = Math.sqrt(Actor.sq(x - g.player.a.m.x()) + Actor.sq(z - g.player.a.m.z()) + Actor.sq(y - g.player.a.m.y())); if (d < 5) return; float[] s = h.project(x, y, z); float W = h.w(), H = h.high(), px = s[0], py = s[1]; boolean out = s[2] < .3 || px < 60 || py < 60 || px > W - 60 || py > H - 60; if (out && !always) return;
        if (out) { double w = Actor.wrap(Math.atan2(x - g.cam.x, -(z - g.cam.z)) - g.cam.yaw); px = (float) (W / 2 + Math.max(-1, Math.min(1, w / 1.2)) * (W / 2 - 70)); py = Math.max(130, Math.min(H - 190, s[2] < .3 ? H * .5f : py)); } float mid = (float) Math.min(1, Math.hypot(px - W / 2, py - H / 2) / 130), k = d > 200 ? .8f : 1; h.sign(px, py, 9 * k, c, .35f + .6f * mid); boolean near = Math.hypot(px - W / 2, py - H / 2) < 170; h.small((near ? name + "  " : "") + Hud.far(d), px, py + 26, near ? .95f : .7f);
    }

    // ------------------------------------------------------------ keeping it
    void write(DataOutputStream o) throws IOException {
        o.writeInt(own.size()); for (Mark m : own) put(o, m); o.writeInt(graves.size()); for (Grave q : graves) { put(o, q); o.writeInt(q.day); o.writeUTF(q.how); o.writeDouble(q.yaw); q.bag.write(o); o.writeUTF(q.thief); Bag k = new Bag(1); k.s[0] = q.kept; k.write(o); }
    }
    void read(DataInputStream i) throws IOException {
        clear(); int n = i.readInt(); for (int k = 0; k < n; k++) own.add(get(i, new Mark())); n = i.readInt(); for (int k = 0; k < n; k++) { Grave q = get(i, new Grave()); q.day = i.readInt(); q.how = i.readUTF(); q.yaw = i.readDouble(); q.bag.readInto(i); q.thief = i.readUTF(); Bag b = new Bag(1); b.readInto(i); q.kept = b.s[0]; q.age = 9; graves.add(q); }
    }
    private static void put(DataOutputStream o, Mark m) throws IOException { o.writeUTF(m.name); o.writeDouble(m.x); o.writeDouble(m.y); o.writeDouble(m.z); o.writeInt(m.color); o.writeBoolean(m.exact); }
    private static <T extends Mark> T get(DataInputStream i, T m) throws IOException { m.name = i.readUTF(); m.x = i.readDouble(); m.y = i.readDouble(); m.z = i.readDouble(); m.color = i.readInt(); m.exact = i.readBoolean(); return m; }
}
