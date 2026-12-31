package hp;

import static hp.Blocks.*;

import engine.gfx.Fx;
import java.io.*;
import java.util.*;

/** What the hero does to the old places of the world: who is still down there, which bars stand open, what was read, and how it all ended. */
public final class Delve {
    static final int SEEN = 1, HEARD = 2, READ = 4, WON = 8, PEACE = 16, RELIC = 32, OPEN = 64, /** The puzzle of a deep place of realms is solved. */ SOLVED = 128;
    /** The memory of one dungeon. fallen has a bit for everybody who lived there. */
    static final class Deed { int x, z, flags, day, foe; long fallen; String name = "", about = ""; /** How the puzzle stands. Empty until somebody touches it. */ byte[] state = {}; /** Cells that have still to change: x, y, z, voxel, and three it may be now. Null until it was looked after. */ ArrayDeque<int[]> due; boolean is(int f) { return (flags & f) != 0; } }
    /** A page the hero keeps. */
    public static final class Note { public final String title, text; public final int day; Note(String t, String x, int d) { title = t; text = x; day = d; } }

    private final Game g; private final HashMap<Long, Deed> deeds = new HashMap<>(); public final ArrayList<Note> notes = new ArrayList<>(); private double t, spikeT, beastT;
    /** The dungeon whose rooms the hero is in, or null. */ public Dungeon inside; private Dungeon near;
    Delve(Game g) { this.g = g; }
    void clear() { deeds.clear(); notes.clear(); inside = near = null; }

    Deed deed(Dungeon.Site s) { return deeds.computeIfAbsent(s.key, k -> { Deed d = new Deed(); d.x = s.x; d.z = s.z; d.name = s.name; d.about = s.about(); d.foe = s.foe.ordinal(); return d; }); }
    /** Places the hero has seen or heard of, for the map. */ Collection<Deed> known() { ArrayList<Deed> l = new ArrayList<>(); for (Deed d : deeds.values()) if (d.is(SEEN | HEARD)) l.add(d); return l; }
    /** The place behind a town's trouble, or null. */ Dungeon.Site lair(Town t) { int C = g.world.main.spacing(); return t == null ? null : g.world.gen().deep(0, Math.floorDiv(t.site.x, C), Math.floorDiv(t.site.z, C)); }
    /** Has the hero ended the trouble of this town, one way or the other? */ public boolean tamed(Town t) { Dungeon.Site s = lair(t); Deed d = s == null ? null : deeds.get(s.key); return d != null && d.is(WON | PEACE); }
    boolean peaceful(Dungeon d) { Deed q = deeds.get(d.site.key); return q != null && q.is(PEACE); }
    public boolean won(Dungeon d) { return deed(d.site).is(WON); }
    /** The dungeon around a place, or null. */ Dungeon at(double x, double y, double z) { for (Dungeon.Site s : g.world.gen().deepNear(x, z, g.world.gen().deepReach())) { Dungeon d = g.world.gen().dungeon(s); if (d != null && d.holds(x, y, z)) return d; } return null; }
    boolean holds(double x, double y, double z) { return near != null && near.holds(x, y, z); }

    // ------------------------------------------------------------ every moment
    void update(double dt) {
        spikes(dt); t -= dt; if (t > 0) return; t = .35; Actor a = g.player.a; inside = near = null; double best = 1e9;
        for (Dungeon.Site s : g.world.gen().deepNear(a.m.x(), a.m.z(), g.world.gen().deepReach() + 27)) {
            if (!g.world.ready(s.x, s.z)) continue; Dungeon d = g.world.gen().dungeon(s); if (d == null) continue; Deed q = deed(s); double far = Math.hypot(a.m.x() - s.x, a.m.z() - s.z); if (far < best) { best = far; near = d; } boolean in = d.holds(a.m.x(), a.m.y() + .5, a.m.z()); if (in) inside = d;
            if (!q.is(SEEN) && (in || Math.hypot(a.m.x() - d.door[0], a.m.z() - d.door[2]) < 15 && Math.abs(a.m.y() - d.door[1]) < 12)) { q.flags |= SEEN; g.hud.banner(s.name, s.about()); g.sound.ui("goal", .35, .7); g.goal("dungeon"); g.player.growth.find(Growth.PLACE); }
            if (s.deep && !q.is(SEEN) && far < 60 && Math.abs(a.m.y() - d.door[1]) < 40 && a.m.y() < g.world.gen().groundY(a.m.x(), a.m.z()) - 8 && g.rnd.nextInt(26) == 0) g.sound.at(s.type == Dungeon.Type.HIVE ? "chitter" : "cave", d.door[0], d.door[1] + 1, d.door[2], 1.6, .7);
            wake(d, q); gates(d, q); mend(d, q);
        }
        if (inside != null) near = inside;
    }
    /** Dwellers appear while the hero is still some rooms away. */
    private void wake(Dungeon d, Deed q) {
        if (g.peaceful) return; Actor a = g.player.a; next: for (Dungeon.Dweller w : d.dwellers) {
            if ((q.fallen >> w.id & 1) != 0) continue; double dx = w.x - a.m.x(), dz = w.z - a.m.z(), dy = w.y - a.m.y(); if (dx * dx + dz * dz > 46 * 46 || Math.abs(dy) > 24 || !g.world.ready(w.x, w.z)) continue;
            for (Mob m : g.mobs) if (m.den!=null && m.den.site.key==d.site.key && m.spot == w.id && !m.dead()) { if(m.role()==Dungeon.BOSS) Places.recall(m); continue next; }
            if(!g.canRise(w.kind)){g.nightWatch(d.site.key,Math.hypot(dx,dz));continue;}
            Mob m = Mob.of(g, w.kind, w.x, w.y + .05, w.z); m.settle(d, w);
            if(w.kind==Actor.Kind.BONELING)m.emerging(1);
            if (w.role == Dungeon.PLAIN && !w.out && w.id % 5 < 3) { Kin.One o = Kin.pick(w.kind, new Random(w.id * 7919L + (long) w.x)); if (o != null) { m.kin(o); m.max(m.hp(m.max() * (1 + w.might * .6))); } } g.mobs.add(m); }
    }
    private void gates(Dungeon d, Deed q) {
        for (Dungeon.Lock o : d.locks) { if ((q.fallen & o.need) != o.need && !q.is(PEACE)) continue; World w = g.world; int[] b = o.bars.get(0); if (!w.ready(b[0], b[2])) continue; boolean shut = false; for (int[] p : o.bars) shut |= (w.get(p[0], p[1], p[2]) & 255) == Props.BARS; if (!shut) continue;
            w.begin(); for (int[] p : o.bars) if ((w.get(p[0], p[1], p[2]) & 255) == Props.BARS) w.set(p[0], p[1], p[2], AIR, 0); w.end(); g.sound.at("gate", b[0], b[1], b[2], 1, .8); g.toast(o.word); }
    }
    // ------------------------------------------------------------ the puzzles of realms
    /** Lets the rooms look the way the puzzle stands, as far as they are loaded. What the hero dug away or built stays. */
    private void mend(Dungeon d, Deed q) {
        if (!d.site.type.vault()) return;
        if (q.due == null) { q.due = new ArrayDeque<>(); if (q.state.length > 0) { Core.Numbers n = Core.turn(g.world.gen().S, d.site.cell, q.state, -1); if (n != null) turned(q, n); } }
        if (q.due.isEmpty()) return; World w = g.world; w.begin();
        for (int k = q.due.size(); k > 0; k--) { int[] c = q.due.poll(); if (!w.ready(c[0], c[2])) { q.due.add(c); continue; } int v = w.get(c[0], c[1], c[2]); if (v != c[3] && (v == c[4] || v == c[5] || v == c[6]) && !((c[3] & 255) == Props.BARS && v == AIR)) w.set(c[0], c[1], c[2], c[3], 0); }
        w.end();
    }
    /** Takes over what Core.turn says: whether this was the solution just now, whether it did any good, and the words. */
    private Object[] turned(Deed q, Core.Numbers n) {
        boolean done = n.i() != 0, news = n.i() != 0, good = n.i() != 0; byte[] s = new byte[n.i()]; for (int k = 0; k < s.length; k++) s[k] = (byte) n.i(); q.state = s; if (done) q.flags |= SOLVED; String word = n.text(); q.due.clear(); for (int k = n.i(); k > 0; k--) q.due.add(n.i(7)); return new Object[]{news, good, word};
    }
    private static Dungeon.Act act(Dungeon d, int x, int y, int z) { if (d != null) for (Dungeon.Act a : d.acts) if (same(a.at(), x, y, z)) return a; return null; }
    /** Is this part of a puzzle, or does it carry one? Such things cannot be broken, or nobody could ever solve it. */
    public boolean fast(int x, int y, int z) { return act(near, x, y, z) != null || act(near, x, y + 1, z) != null; }
    private void turn(Dungeon d, Deed q, int act) {
        if (q.due == null) mend(d, q); Core.Numbers n = Core.turn(g.world.gen().S, d.site.cell, q.state, act); if (n == null) return; Object[] o = turned(q, n); mend(d, q); int[] p = d.acts.get(act).at(); boolean news = (boolean) o[0], good = (boolean) o[1]; String word = (String) o[2];
        g.toast(word); g.sound.at(news ? "gate" : g.world.id(p[0], p[1], p[2]) == Props.BELL ? "bell" : good ? "clink" : "click", p[0] + .5, p[1] + .5, p[2] + .5, 1, good ? 1 : .8); if (!news) return;
        q.day = q.day == 0 ? g.day : q.day; g.sound.ui("won", .7, 1); g.hud.banner(d.site.name + " opens", word); g.player.growth.gain(Growth.quiet(d.site.might)); note(d.site.name, word + ". What was kept here can be reached now.");
    }

    /** Spikes hurt everyone who does not walk with care. */
    private void spikes(double dt) {
        if ((beastT -= dt) < 0) { beastT = .9; if (inside == null) for (Mob m : g.mobs) if (!m.dead() && m.life == null && g.hostile(m, g.player.a) && m.m.ground() && g.world.id((int) Math.floor(m.m.x()), (int) Math.floor(m.m.y() + .1), (int) Math.floor(m.m.z())) == Props.SPIKES) { Actor.Blow b = new Actor.Blow(); b.why = "SPIKES"; b.damage = 3; b.lift = 3; b.dx = Math.sin(m.yaw()); b.dz = Math.cos(m.yaw()); b.push = 2; m.take(b); } }
        spikeT -= dt; Actor a = g.player.a; if (a.dead() || spikeT > 0 || g.creative || g.player.crouch || g.world.id((int) Math.floor(a.m.x()), (int) Math.floor(a.m.y() + .1), (int) Math.floor(a.m.z())) != Props.SPIKES) return;
        spikeT = .9; Actor.Blow b = new Actor.Blow(); b.why = "SPIKES"; b.damage = 3; b.lift = 4; b.dx = -Math.sin(a.yaw()); b.dz = -Math.cos(a.yaw()); b.push = 2; a.take(b); if (g.hints > 0) g.toast("Crouch to step between spikes");
    }

    // ------------------------------------------------------------ those who fall
    /** Somebody of a dungeon was killed. */
    void fallen(Mob m, Actor by) {
        Dungeon d = m.den; Deed q = deed(d.site); q.fallen |= 1L << m.spot;
        if (q.is(PEACE) && by == g.player.a) { q.flags &= ~PEACE; g.toast("The peace with " + d.site.name + " is broken"); for (Mob o : g.mobs) if (o.den == d && !o.dead()) o.target(by); if (d.site.town != null) g.renown(d.site.town, -4); }
        if (m.role() == Dungeon.WARDEN && d.gift == Items.RELIC && !q.is(RELIC | PEACE)) { q.flags |= RELIC; g.player.bag.add(new Items.Stack(Items.RELIC, 1)); g.hud.got(new Items.Stack(Items.RELIC, 1)); g.toast("The warden carried " + d.giftWord + ". Something in here misses it"); }
        if (m.role() != Dungeon.BOSS || q.is(WON)) return; q.flags |= WON; q.day = g.day; Random r = new Random(d.site.seed); g.pay((int) (10 + d.site.might * 30), m.m.x(), m.m.y() + 1, m.m.z()); g.drop(Loot.prize(r, Loot.treasure(r,d.site.might), 1.6 + d.site.might * 2.6), m.m.x(), m.m.y() + 1, m.m.z(), 0, 4, 0);
        for (Mob o : g.mobs) if (o.den == d && o != m && !o.dead()) { o.target(null); o.routed(true); double dx = o.m.x() - m.m.x(), dz = o.m.z() - m.m.z(), l = Math.hypot(dx, dz) + .1; o.march = new double[]{o.m.x() + dx / l * 12, o.m.z() + dz / l * 12}; }
        ended(d, q, m.name + " has fallen");
    }
    private void ended(Dungeon d, Deed q, String how) {
        String town = d.site.town == null ? null : d.site.town.name; g.hud.banner(d.site.name + " is quiet", how); g.sound.ui("won", .8, 1); if (d.site.town != null) { g.renown(d.site.town, q.is(PEACE) ? 9 : 7); g.later(4.5, () -> g.toast(town + " will sleep better tonight")); } g.goal(q.is(PEACE) ? "peace" : "keeper"); if (q.is(PEACE)) g.leaves.peace(); g.player.growth.gain(Growth.quiet(d.site.might)); g.player.a.act(engine.anim.Gesture.CHEER);
        note(d.site.name, q.is(PEACE) ? "Peace was made here. " + how + "." : how + ". " + (town == null ? "Nobody walks these rooms any more." : "Nobody will come from here to trouble " + town + " again."));
    }

    // ------------------------------------------------------------ things that can be used
    /** What a right click does here, or null. */
    String use(int x, int y, int z) {
        if (near == null) return null; Deed q = deed(near.site); Dungeon.Act w = act(near, x, y, z); if (w != null) return w.word(); if (near.book != null && same(near.book, x, y, z)) return "read the old pages"; if (near.heart != null && same(near.heart, x, y, z)) return q.is(PEACE) ? "stand still for a moment" : q.is(WON) ? null : q.is(READ) || q.is(RELIC) ? "give " + near.giftWord : "look at it closely"; return null;
    }
    private static boolean same(int[] p, int x, int y, int z) { return p[0] == x && p[1] == y && p[2] == z; }
    boolean used(int x, int y, int z) {
        if (use(x, y, z) == null) return false; Dungeon d = near; Deed q = deed(d.site); for (int k = 0; k < d.acts.size(); k++) if (same(d.acts.get(k).at(), x, y, z)) { turn(d, q, k); return true; } if (same(d.book, x, y, z)) { if (!q.is(READ)) { g.player.growth.find(Growth.PAGES); g.leaves.leaf(); } q.flags |= READ; String s = String.join("\n", d.pages); note(d.site.name, s); g.menu.read(d.site.name, s); g.goal("read"); return true; }
        if (q.is(PEACE)) { g.toast("All is quiet"); return true; } if (!q.is(READ) && !q.is(RELIC)) { g.toast("It waits for something. Perhaps somebody wrote down what"); return true; } boolean relic = d.gift == Items.RELIC;
        if (relic && !q.is(RELIC)) { g.toast("The warden of this place carries " + d.giftWord); return true; } if (g.player.bag.count(d.gift) < d.gifts) { g.toast("You need " + d.giftWord); return true; }
        g.player.bag.take(d.gift, d.gifts); q.flags |= PEACE; q.day = g.day; for (Mob o : g.mobs) if (o.den == d) { o.target(null); o.last(null); } for (int i = 0; i < 40; i++) g.fx.add(Fx.STAR, x + .5 + g.rnd.nextGaussian() * .5, y + 1 + g.rnd.nextDouble(), z + .5 + g.rnd.nextGaussian() * .5, g.rnd.nextGaussian() * .6, 1.4 + g.rnd.nextDouble(), g.rnd.nextGaussian() * .6, .16, 1.6, 0xffffe8a0, 5, -.3, .6); g.sound.at("spell_soft", x, y, z, 1, .8);
        ended(d, q, switch (d.site.foe) { case WOLF -> "The pack eats. " + d.keeper() + " looks at you and lies down"; case GRUK -> d.keeper() + " takes the toll and gives a word"; case SKITTER -> "The workers carry the honey down. " + d.keeper() + " lowers her head, and the hive hums"; case GLOB -> "The light runs into the water and the slime runs clear"; default -> "The " + d.relic + " is back, and the dead lie down"; }); return true;
    }

    // ------------------------------------------------------------ what people say and what is written
    /** A villager speaks of the lair, which puts it on the map; or of its end. */
    /** The same, but only as far as it is known already. */ String word(Town t, int k) { Dungeon.Site s = lair(t); return s == null || !deed(s).is(HEARD | SEEN | PEACE | WON) ? null : rumor(t, k); }
    String rumor(Town t, int k) {
        Dungeon.Site s = lair(t); if (s == null) return null; Deed q = deed(s); String way = Watch.of(t.lair);
        if (q.is(PEACE)) return new String[]{"They keep the peace, all of them, up at " + s.name + ". I would not have believed it.", "You gave them what they wanted? And nobody ever thought to ask before.", "My little one waves at them now. They wave back."}[Math.floorMod(k, 3)];
        if (q.is(WON)) return new String[]{"No more raids since you went to " + s.name + ". The guards are getting fat.", "We drink to you on every quiet night. That is every night now.", "I walked to the " + way + " yesterday, all alone. First time in my life."}[Math.floorMod(k, 3)];
        if (!q.is(HEARD | SEEN)) g.toast(s.name + " is on your map now"); q.flags |= HEARD; return new String[]{"They come from " + s.name + ", the old " + s.type.label + " in the " + way + ". Let me show you on the map.", "Somebody ought to go to " + s.name + " in the " + way + " and end this. With a sword or without.", "There are old pages in " + s.name + ", they say. Whoever reads them would know why all this began."}[Math.floorMod(k, 3)];
    }
    void note(String title, String text) { for (Note n : notes) if (n.title.equals(title) && n.text.equals(text)) return; notes.add(new Note(title, text, g.day)); }

    void write(DataOutputStream o) throws IOException {
        o.writeInt(deeds.size()); for (var e : deeds.entrySet()) { Deed d = e.getValue(); o.writeLong(e.getKey()); o.writeInt(d.x); o.writeInt(d.z); o.writeInt(d.flags); o.writeInt(d.day); o.writeInt(d.foe); o.writeLong(d.fallen); o.writeUTF(d.name); o.writeUTF(d.about); if (g.world.shared.realms) { o.writeInt(d.state.length); o.write(d.state); } }
        o.writeInt(notes.size()); for (Note n : notes) { o.writeUTF(n.title); o.writeUTF(n.text); o.writeInt(n.day); }
    }
    void read(DataInputStream i) throws IOException {
        clear(); int n = i.readInt(); for (int k = 0; k < n; k++) { long key = i.readLong(); Deed d = new Deed(); d.x = i.readInt(); d.z = i.readInt(); d.flags = i.readInt(); d.day = i.readInt(); d.foe = i.readInt(); d.fallen = i.readLong(); d.name = i.readUTF(); d.about = i.readUTF(); if (g.world.shared.realms) { int l = i.readInt(); if (l < 0 || l > 64) throw new IOException("a puzzle of " + l + " parts"); d.state = i.readNBytes(l); if (d.state.length != l) throw new EOFException(); } deeds.put(key, d); }
        n = i.readInt(); for (int k = 0; k < n; k++) notes.add(new Note(i.readUTF(), i.readUTF(), i.readInt()));
    }
}
