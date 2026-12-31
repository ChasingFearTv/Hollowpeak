package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;

/** What happens on the highest summits: who wakes up, who may take what, and what the hero has already seen. */
public final class Heights {
    private final Game g; private double t, sign; /** The summit the hero stands on, or null. */ public Summit here; private Summit near;
    Heights(Game g) { this.g = g; }
    private volatile List<Summit> close = List.of(); private volatile Runnable found; private volatile boolean busy; private double lookT;
    void clear() { here = near = null; close = List.of(); found = null; }

    private static String tag(Summit s, String what) { return what + ":" + s.site.x + ":" + s.site.z; }
    /** Is something about this summit settled? hoard, blade, gift, seen */ boolean is(Summit s, String what) { return g.done.contains(tag(s, what)); }
    private void mark(Summit s, String what) { g.done.add(tag(s, what)); }
    /** Summits the hero has stood on or heard of: x, z, type and name, for the map. */
    List<Object[]> known() { ArrayList<Object[]> l = new ArrayList<>(); for (String d : g.done) if (d.startsWith("peak:")) { String[] p = d.split(":"); l.add(new Object[]{Integer.parseInt(p[1]), Integer.parseInt(p[2]), Summit.Type.values()[Integer.parseInt(p[3])], p[4]}); } return l; }
    void learn(Summit s) { g.done.add("peak:" + s.site.x + ":" + s.site.z + ":" + s.site.type.ordinal() + ":" + s.site.name); }

    // ------------------------------------------------------------ every moment
    void update(double dt) {
        t -= dt; sign -= dt; lookT -= dt; Runnable news = found; if (news != null) { found = null; news.run(); } if (near != null) shine(near, dt); if (t > 0) return; t = .4; Actor a = g.player.a; here = near = null; double best = 1e9; World w = g.world;
        if (lookT <= 0 && !busy) { lookT = 2; busy = true; double x = a.m.x(), z = a.m.z(); w.jobs.submit(30, () -> { try { List<Summit> l = w.gen().summitsNear(x, z, 460); if (g.world == w) close = l; } finally { busy = false; } }); }
        for (Summit s : close) {
            double d = Math.hypot(s.site.x - a.m.x(), s.site.z - a.m.z()); if (d < best) { best = d; near = s; } if (d > 90 || !g.world.ready(s.site.x, s.site.z)) continue;
            if (d < 24 && Math.abs(a.m.y() - s.top) < 14) { here = s; if (!is(s, "seen")) { mark(s, "seen"); learn(s); g.hud.banner(s.site.name, s.site.type.about); g.sound.ui("goal", .5, .6); g.goal("summit"); g.player.growth.find(Growth.PLACE); g.player.growth.gain(60); } }
            people(s);
        }
    }
    private boolean there(Summit s, Actor.Kind k) { for (Mob m : g.mobs) if (m.peak == s && m.kind == k) return true; return false; }
    private void people(Summit s) {
        switch (s.site.type) {
            case LAIR -> { if (g.peaceful || is(s, "slain") || there(s, Actor.Kind.DRAGON)) return; Fiend f = new Fiend(g, Actor.Kind.DRAGON, s.bed[0], s.bed[1], s.bed[2]); Random r = new Random(s.site.seed); f.hue(Fiend.Breath.of(g.warmth(s.site.x, s.site.z), g.world.biome(s.site.x, s.site.z), r)); f.yaw(r.nextDouble() * 6.28); f.peak = s; f.nest(s.bed[0], s.bed[1], s.bed[2], 1.2 + Math.min(.8, Math.hypot(s.site.x, s.site.z) / 9000)); g.mobs.add(f); }
            case FORGE -> { if (g.peaceful || is(s, "blade") || there(s, Actor.Kind.GARGOYLE)) return; int i = 0; for (double[] p : s.posts) { Fiend f = new Fiend(g, Actor.Kind.GARGOYLE, p[0], p[1] + .05, p[2]); f.yaw(p[3]); f.peak = s; f.might(.9); f.max(f.hp(f.kind.hp * 1.5)); f.watcher = true; f.stone = true; f.name = new String[]{"The First Watcher", "The Second Watcher", "The Third Watcher", "The Last Watcher"}[i++ & 3]; g.mobs.add(f); } }
            case SAGE -> { if (there(s, Actor.Kind.FOLK)) return; double[] p = s.posts.get(0); Mob m = new Mob(g, Actor.Kind.FOLK, p[0], p[1], p[2]); m.folk(Job.STARGAZER, s.site.seed); m.peak = s; m.rooted(true); m.yaw(p[3]); m.name = Mob.NAMES[Math.floorMod(s.site.seed, Mob.NAMES.length)] + " of the " + s.site.name.substring(6) + " Garden"; g.mobs.add(m); }
        }
    }
    /** Signs that can be seen from the valleys: smoke over a dragon, sparks over the forge, petals over the garden. */
    private void shine(Summit s, double dt) {
        Actor a = g.player.a; double x = s.site.x + .5, z = s.site.z + .5, d = Math.hypot(x - a.m.x(), z - a.m.z()); Random r = g.rnd;
        if (s.site.type == Summit.Type.FORGE && !is(s, "blade") && s.altar != null && d < 60) { double y = s.altar[1] + 1.35 + .08 * Math.sin(g.clock * 1.7); g.show(blade(s), s.altar[0] + .5, y, s.altar[2] + .5); g.light(s.altar[0] + .5, y, s.altar[2] + .5, 1.2, .9, 2.4, 7); if (r.nextDouble() < dt * 9) g.fx.add(Fx.STAR, s.altar[0] + .5 + r.nextGaussian() * .3, y + r.nextGaussian() * .3, s.altar[2] + .5 + r.nextGaussian() * .3, 0, .5, 0, .10, 1, 0xffd0b8ff, 5, -.1, .6); }
        if (sign > 0) return; switch (s.site.type) {
            case LAIR -> { sign = .55; if (!is(s, "slain")) g.fx.add(Fx.SMOKE, x + r.nextGaussian(), s.top + 3, z + r.nextGaussian(), .4, 3.2, .3, d > 60 ? 2.6 : 1.6, 24, 0xc0707078, 0, 0, 0); }
            case FORGE -> { sign = .25; if (!is(s, "blade") && d > 40) g.fx.add(Fx.STAR, x + r.nextGaussian() * 2, s.top + 4 + r.nextDouble() * 30, z + r.nextGaussian() * 2, 0, 5, 0, 1.1, 3, 0xffc0a8ff, 6, -.1, .3); }
            case SAGE -> { sign = .5; double q = r.nextDouble() * 6.283; if (d < 90) g.fx.add(Fx.STAR, x + Math.cos(q) * 8, s.top + 5, z + Math.sin(q) * 8, .7, -.6, .4, .10, 5, 0xfff8b0d0, .6f, .02, .4); if (d < 60 && r.nextInt(24) == 0) g.sound.at("bell", x - 5, s.top + 1, z + 3, .5, 1.6); }
        }
    }
    private Items.Stack shown; private Summit shownOf;
    /** The blade of a star forge: always the same one, always legendary, and always worth the way. */
    Items.Stack blade(Summit s) { if (shownOf != s) { shownOf = s; Random r = new Random(s.site.seed * 31L + g.seed); Items.Type[] k = {Items.Type.SWORD, Items.Type.GREATSWORD, Items.Type.SPEAR, Items.Type.DAGGERS, Items.Type.GREATAXE, Items.Type.SCYTHE, Items.Type.STAFF, Items.Type.MACE}; shown = new Items.Stack(Items.Tool.make(k[r.nextInt(k.length)], 11, 5 + r.nextInt(4), 1 + r.nextInt(5), Rarity.LEGENDARY, r)); } return shown; }

    // ------------------------------------------------------------ things that can be used
    private static boolean same(int[] p, int x, int y, int z) { return p != null && p[0] == x && p[1] == y && p[2] == z; }
    String use(int x, int y, int z) {
        if (here == null || here.site.type != Summit.Type.FORGE) return null; if (same(here.book, x, y, z)) return "read the smith's page"; if (!same(here.altar, x, y, z) || is(here, "blade")) return null;
        return watched(here) ? "take " + blade(here).name() : g.player.bag.count(Items.RAW_STAR) >= 3 ? "give 3 star metal for " + blade(here).name() : "take " + blade(here).name();
    }
    /** Do the watchers still live? */ private boolean watched(Summit s) { for (Mob m : g.mobs) if (m.peak == s && m.kind == Actor.Kind.GARGOYLE && !m.dead()) return ((Fiend) m).last() != null; return false; }
    private double warned = -99;
    boolean used(int x, int y, int z) {
        if (use(x, y, z) == null) return false; Summit s = here; if (same(s.book, x, y, z)) { if (!is(s, "read")) { mark(s, "read"); g.player.growth.find(Growth.PAGES); } g.menu.read(s.site.name, s.page); return true; }
        boolean alive = false; for (Mob m : g.mobs) alive |= m.peak == s && m.kind == Actor.Kind.GARGOYLE && !m.dead(); if (alive && !watched(s) && g.player.bag.count(Items.RAW_STAR) >= 3) { g.player.bag.take(Items.RAW_STAR, 3); hand(s); g.toast("The fire takes the metal. The watchers close their eyes"); for (Mob m : g.mobs) if (m.peak == s && m instanceof Fiend f) { f.watcher = true; f.calm(4000); } return true; }
        if (alive && !watched(s) && g.clock - warned > 12) { warned = g.clock; g.toast("The four at the corners are watching. Bring 3 raw star metal, or take it and answer for it"); g.sound.at("rock", s.altar[0], s.altar[1], s.altar[2], .8, .7); return true; }
        hand(s); if (alive) { g.shake(.5); g.hud.banner("The watchers wake", "Four of them, and they have waited a long time"); for (Mob m : g.mobs) if (m.peak == s && m instanceof Fiend f && !f.dead()) f.rouse(); } return true;
    }
    private void hand(Summit s) { Items.Stack b = blade(s).copy(1); b.tool = blade(s).tool.copy(); mark(s, "blade"); if (g.player.bag.room(b)) { g.player.bag.add(b); g.hud.got(b); } else g.drop(b, g.player.a.m.x(), g.player.a.m.y() + 1, g.player.a.m.z(), 0, 2, 0); g.sound.ui("goal", .7, 1.2); g.hud.banner(b.name(), "Made of a fallen star"); g.goal("blade"); for (int i = 0; i < 50; i++) g.fx.add(Fx.STAR, s.altar[0] + .5, s.altar[1] + 1.2, s.altar[2] + .5, g.rnd.nextGaussian() * 2, 1 + g.rnd.nextDouble() * 3, g.rnd.nextGaussian() * 2, .18, 1.4, 0xffd8c0ff, 6, 1, .6); }
    /** Somebody who belongs to a summit fell. */
    void fallen(Mob m, Actor by) {
        if (m.kind != Actor.Kind.DRAGON || is(m.peak, "slain")) return; mark(m.peak, "slain"); if (by != g.player.a) return; g.hud.banner("The hoard is yours", m.name + " will not wake again"); g.player.growth.gain(200); g.goal("dragon");
        g.delve.note(m.peak.site.name, m.name + " slept here on the gold of many years. Not any more. People in the valleys will say that the smoke is gone, and somebody will ask who climbed up there.");
    }
    /** What the great chest of a summit holds on top of the rest: very rare at least, and often legendary. */
    static void hoard(Game g, Bag b, Random r, int x, int y, int z) {
        for (Summit s : g.world.gen().summitsNear(x, z, 30)) if (same(s.chest, x, y, z)) for (int k = 0, n = s.site.type == Summit.Type.LAIR ? 2 : 1; k < n; k++) { Rarity q = r.nextDouble() < .08 + Math.min(.08,g.luck() * .01) ? Rarity.LEGENDARY : Rarity.VERY_RARE; for (int i = 0; i < b.s.length; i++) if (b.s[i] == null) { b.s[i] = Loot.prize(r, q, 5); break; } }
    }

    // ------------------------------------------------------------ the sage
    /** Talks to somebody who lives on a summit. True when that is who it was. */
    boolean talk(Mob m) {
        if (m.peak == null || m.kind != Actor.Kind.FOLK) return false; Summit s = m.peak; m.act(Gesture.BOW); m.say(2); m.cry("folk", .9); Runnable none = null; List<Choice.Answer> l = new ArrayList<>();
        if (is(s, "gift")) { l.add(new Choice.Answer("Sit for a while", "Rest until your heart is quiet, and wake up well rested", null, TEAL, () -> rest(m))); l.add(new Choice.Answer("Go down again", "The kettle stays warm", null, GOLD, none)); g.menu.choice.ask(m, m.name, "You again. Good. The tea is the same as last time, and so is the view. Most things that matter are.", l); return true; }
        if (!is(s, "duel")) {
            l.add(new Choice.Answer("I am ready", "Your own shadow will stand up. It is as strong as you are", null, 0xffc0a0ff, () -> duel(m, s))); l.add(new Choice.Answer("Not yet", "Nobody up here is in a hurry", null, GOLD, none));
            g.menu.choice.ask(m, m.name, "You climbed all this way, so you want something. They all do. I have three gifts, and I give one of them to whoever has beaten the only thing that ever really stood in their way.\nShall I ask it to stand up?", l); return true;
        }
        Items.Tool held = g.player.tool(); Items.Type type = held == null || held.type.digs() ? Items.Type.SWORD : held.type; Items.Stack arm = new Items.Stack(Loot.weapon(new Random(s.site.seed * 7L + type.ordinal()), type, Rarity.LEGENDARY, 5));
        l.add(new Choice.Answer(arm.name(), "Legendary. It was left here by somebody who no longer needed it", arm, Rarity.LEGENDARY.argb(), () -> { give(s, m); if (g.player.bag.room(arm)) { g.player.bag.add(arm); g.hud.got(arm); } else g.drop(arm, m.m.x(), m.m.y() + 1, m.m.z(), 0, 2, 0); }));
        l.add(new Choice.Answer("What I know", "Two whole levels of experience", null, 0xffffd060, () -> { give(s, m); Growth q = g.player.growth; q.gain(Growth.need(q.level) + Growth.need(q.level + 1)); }));
        l.add(new Choice.Answer("What I see from here", "Every town, summit and old place within three kilometres, on your map", new Items.Stack(Props.TELESCOPE, 1), TEAL, () -> { give(s, m); survey(s.site.x, s.site.z, 3000); }));
        g.menu.choice.ask(m, m.name, "So. That was you, and you are still standing. Then you know something now that most people only suspect.\nChoose. I would not hurry.", l); return true;
    }
    private static final int TEAL = Hud.TEAL, GOLD = Hud.GOLD;
    private void give(Summit s, Mob m) { mark(s, "gift"); m.act(Gesture.NOD); m.feel(Face.Feel.GLAD, 4); g.sound.ui("goal", .6, 1); g.goal("sage"); }
    private void rest(Mob m) { g.player.rest(); g.toast("You are well rested for 30 minutes"); m.act(Gesture.NOD); }
    /** The hero's own shadow, with the same weapon. */
    private void duel(Mob m, Summit s) {
        Actor a = g.player.a; Fiend f = new Fiend(g, Actor.Kind.WRAITH, s.site.x + .5, s.top + .1, s.site.z + 2.5); f.name = a.person.name + "'s Shadow"; f.peak = s; f.shadow = true; f.scale(1.04); f.might(.4 + g.player.growth.level * .06); f.max(f.hp(a.max() * 2.2 + 40)); if (g.player.tool() != null) f.hold(g.player.tool().copy()); f.f.weapon.damage = Math.min(a.max() * .28, f.f.weapon.damage); f.target(f.last(a)); f.yaw(f.yawTo(a.m.x(), a.m.z())); g.mobs.add(f);
        g.hud.banner(f.name, "It knows everything you are going to do"); g.sound.at("wraith", f.m.x(), f.m.y() + 1, f.m.z(), 1, .7); g.fx.burst(Fx.PUFF, 30, f.m.x(), f.m.y() + .8, f.m.z(), .5, 1.4, .7, 1.4, 0xb0302848, 0, -.1); m.feel(Face.Feel.CALM, 6);
    }
    void beaten(Mob shadow) { if (shadow.peak == null) return; mark(shadow.peak, "duel"); g.hud.banner("It lies at your feet again", "Go and talk to the sage"); g.sound.ui("goal", .6, .9); }
    /** Writes everything around a place on the map. */
    void survey(double x, double z, double rad) {
        for (double i = -rad; i <= rad; i += Atlas.KNOWN) for (double j = -rad; j <= rad; j += Atlas.KNOWN) if (i * i + j * j <= rad * rad) g.known.add(Atlas.cell(x + i, z + j));
        World w = g.world; w.jobs.submit(20, () -> { List<Dungeon.Site> l = w.gen().deepNear(x, z, rad); List<Summit> m = w.gen().summitsNear(x, z, rad); found = () -> { int n = 0; for (Dungeon.Site s : l) if (!s.deep) { g.delve.deed(s).flags |= Delve.HEARD; n++; } for (Summit s : m) { learn(s); n++; } g.toast(n + " places are on your map now"); g.sound.ui("open", .6, .8); }; });
    }
}
