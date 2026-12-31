package hp;

import static hp.Blocks.*;

import engine.gfx.Fx;
import java.io.*;
import java.nio.file.*;
import java.util.*;

/**
 * Taming. Drowse Bread sends a creature to sleep; whoever then lays out what it loves to eat, one to five times,
 * has a friend for life. This is also what such a friend thinks: it follows, helps in a fight, brings home what it
 * finds, waits where it is told to, and comes back when it has been beaten.
 */
public final class Tame {
    /** What a kind loves: items that will do, the first is the one in the guide; how often, and why. */
    public record Love(int[] food, int times, String why) { }
    private static Love l(int times, String why, int... food) { return new Love(food, times, why); }
    public static Love love(Actor.Kind k) {
        return switch (k) {
            case SHEEP -> l(2, "It grazes all day, and dreams of a ripe field", Props.WHEAT, FERN); case COW -> l(3, "Nothing beats a field somebody else has planted", Props.WHEAT, Props.CABBAGE); case PIG -> l(2, "It digs for them all day", Items.SHROOM, Props.CARROT, Items.APPLE); case HEN -> l(1, "It scratches for grain from dawn to dusk", Props.WHEAT, Items.BREAD); case RABBIT -> l(1, "You know what rabbits like", Props.CARROT, Props.CABBAGE);
            case DEER -> l(2, "It stands on its hind legs for the low branches", Items.APPLE, Items.BERRIES); case HORSE -> l(3, "Windfalls, from the hand", Items.APPLE, Props.CARROT, Items.BERRIES, Props.CABBAGE, Props.PUMPKIN, GLOWFRUIT); case DONKEY -> l(2, "It walks further for one than for any stick", Props.CARROT, Items.APPLE); case CAMEL -> l(3, "It chews what grows in the dunes, thorns and all", CACTUS); case BOAR -> l(2, "It turns the forest over for them", Items.SHROOM, Items.BERRIES);
            case WOLF -> l(3, "It follows the deer through the snow", Meat.MEAT0 + 4, Meat.MEAT0); case BEAR -> l(4, "It climbs after it, bees or no bees", Items.HONEY, Items.FISH); case CAT -> l(3, "It hunts what grazes on the slopes", Meat.MEAT0 + 4, Meat.MEAT0 + 12); case GATOR -> l(3, "It waits in the water for the river to bring it", Items.FISH);
            case GLOB -> l(1, "It rolls through berry bushes and takes the lot along", Items.BERRIES); case GRUK -> l(2, "Camps smell of it from a mile away", Items.ROAST, Items.MEAT); case BONELING -> l(2, "Something to replace the parts it has lost", Items.BONES); case GOLEM -> l(4, "Its heart runs on them", Items.LUMINITE_GEM, Items.AMBER_GEM);
            case OGRE -> l(4, "Meat, and a great deal of it", Meat.MEAT0 + 8, Meat.MEAT0 + 18, Items.ROAST); case TROLL -> l(4, "Its secret weakness is butter", Items.BUTTER); case BULL -> l(4, "In the maze it remembers the fields", Props.WHEAT, Props.CABBAGE); case MIMIC -> l(3, "It has only ever wanted to be full of them", Items.PESO); case WEAVER -> l(3, "What usually ends in its web", Items.CHITIN, Items.FEATHER);
            case SKITTER -> l(1, "The hive lives on it", Items.HONEY); case QUEEN -> l(5, "Food for queens", Items.ROYALJELLY); case WRAITH -> l(3, "It gathers them on the graves it remembers", MOONBLOOM); case GARGOYLE -> l(3, "Rain and old stone, that is all it has ever tasted", Items.LIVINGSTONE, SLATE); case DRAGON -> l(5, "It has heaps of gold, and never enough beef", Meat.MEAT0 + 9, Meat.MEAT0 + 8);
            case HOUND -> l(2, "It guards a whole yard of them, and may not touch one", Items.BONES); case LYNX -> l(3, "It fishes through holes in the ice", Items.FISH); case BARROW -> l(4, "They grow in rings around old barrows", Items.SHROOM); case COLOSSUS -> l(5, "Young trees, to plant where it has slept", SAPLING); case TOLLKEEPER -> l(3, "It has asked for them for three hundred years", Items.PESO); case LICH -> l(5, "Light that somebody else has lost", Items.LUMINITE_GEM);
            case HAG -> l(3, "She knows forty kinds, and likes them all", Items.SHROOM); case SEXTON -> l(3, "Nobody has brought flowers for a long time", FL_WHITE, FL_RED); case GUTTER -> l(1, "It smells the bakery from the drain", Items.BREAD); case WAX -> l(2, "It was honeycomb once", COMB, Items.HONEY); case WIDOW -> l(3, "It eats what it is made of", Items.IRON_BAR); case SALT -> l(3, "Fish, the way the cook on board made it", Items.GRILLED_FISH, Items.FISH);
            case TOAD -> l(2, "Beetles, the bigger the better", Items.CHITIN, Items.JELLY); case BASILISK -> l(3, "It licks the crystals in its den until they shine", CRYSTAL_CYAN, CRYSTAL_PINK, GLASS); case DRAKE -> l(3, "It takes the eggs of the pigeons in its tower", Items.EGG, Items.FRIED_EGG); case MANTICORE -> l(4, "Goats, sheep, whatever slips on the rocks", Meat.MEAT0, Meat.MEAT0 + 4); case HYDRA -> l(5, "One for every head, and two for the quarrel", Items.FISH); case MOON -> l(2, "It sleeps among them, and drinks their light", MOONBLOOM, GLOWFRUIT);
            case PAL -> l(1, "Anything from a kitchen where somebody is kind", Items.PIE, Items.APPLE, Items.HONEY, Items.BREAD, Items.BERRIES); default -> null;
        };
    }
    /** Somebody who belongs to the hero, by a card or by kindness. */ public static boolean own(Actor a) { return a instanceof Pet || a instanceof Mob m && m.tame != null; }
    static Love love(Mob m) { return love(m.kind); }
    static int need(Mob m) { return m.kin != null && !m.kin.pal() ? Math.max(1, Math.min(love(m).times(), 1 + m.kin.tier() / 2)) : love(m).times(); }
    /** How many loaves it takes: the greatest want more than one. */ static int doses(Mob m) { return m.kin != null || m.max() < 90 ? 1 : m.max() < 200 ? 2 : 3; }
    static boolean can(Mob m) { return !m.dead() && m.tame == null && !(m instanceof Pet) && m.kind != Actor.Kind.FOLK && m.kind != Actor.Kind.HERO && love(m.kind) != null && !m.called(); }
    static String foods(Love l) { StringBuilder s = new StringBuilder(); for (int i = 0; i < l.food().length; i++) s.append(i == 0 ? "" : i == l.food().length - 1 ? " or " : ", ").append(Items.DEF[l.food()[i]].name()); return s.toString(); }
    /** For the guide. */ static String guide(Actor.Kind k) { Love l = love(k); return l == null ? null : l.why() + ". Asleep, it can be won with " + l.times() + " x " + foods(l) + "."; }

    // ------------------------------------------------------------ asleep
    /** A loaf of drowse bread reaches somebody. */
    static void dose(Game g, Mob m) {
        if (!can(m) || m.slumber() > 0) return; m.drowsy++; g.sound.at("eat", m.m.x(), m.m.y() + .5, m.m.z(), .8, .9); int n = doses(m); if (m.drowsy < n) { m.webbed(Math.max(m.webbed(), 2.5)); g.toast(m.title() + " yawns. " + (n - m.drowsy == 1 ? "One more loaf" : n - m.drowsy + " more loaves") + " will do it"); return; }
        m.drowsy = 0; m.slumber(75); m.fedBy(0); m.target(m.last(null)); m.stun(0); if (m instanceof Fiend f) f.settleDown(); g.goal("drowse"); Love l = love(m); g.toast(m.title() + " is asleep. Lay out what it loves: " + foods(l) + " (" + need(m) + ")"); g.sound.at("spell_soft", m.m.x(), m.m.y() + 1, m.m.z(), .6, .7);
    }
    /** Loaves on the ground tempt everybody who is awake. True while somebody is on the way to one. */
    static boolean tempted(Mob m) {
        if (!can(m) || m.slumber() > 0 || m.g.drops.isEmpty()) return false; Game.Drop best = null; double b = m.target() != null ? 7 : 11;
        for (Game.Drop d : m.g.drops) if (d.s.id == Items.DROWSE) { double q = Math.hypot(d.x() - m.m.x(), d.z() - m.m.z()) + Math.abs(d.y() - m.m.y()) * .5; if (q < b) { b = q; best = d; } }
        if (best == null) return false; if (b < 1.5 + m.m.w() || Math.hypot(best.x() - m.m.x(), best.z() - m.m.z()) < 1 + m.m.w() && m instanceof Fiend f && f.aloft) { if (--best.s.n <= 0) m.g.drops.remove(best); dose(m.g, m); return true; }
        m.target(null); m.goal(b); m.pause(0); m.tx(best.x()); m.tz(best.z()); return true;
    }
    /** What [use] does with this creature now, or null. */
    static String offer(Mob m, int held) {
        if (m.kind == Actor.Kind.FOLK) return null; if (m.tame != null) { Love l = love(m); for (int f : l.food()) if (f == held && m.hp() < m.max()) return "feed " + m.name; return m.g.player.crouch ? m.tame.stay ? "ask " + m.name + " to come along" : "ask " + m.name + " to wait here" : "pat " + m.name; }
        if (m.slumber() <= 0 || !can(m)) return null; for (int f : love(m).food()) if (f == held) return "feed " + m.title() + " (" + m.fedBy() + " of " + need(m) + ")"; return "it would like " + foods(love(m));
    }
    static void act(Mob m, int held) {
        if (m.kind == Actor.Kind.FOLK) return; Game g = m.g; Player p = g.player; boolean liked = false; if (held > 0) for (int f : love(m).food()) liked |= f == held;
        if (m.tame != null) { if (liked && m.hp() < m.max()) { p.spend(); m.hp(Math.min(m.max(), m.hp() + m.max() * .6)); g.sound.at("eat", m.m.x(), m.m.y() + .5, m.m.z(), .8, 1); hearts(m); } else if (p.crouch && m.horse == null) { m.tame.stay = !m.tame.stay; m.hx(m.m.x()); m.hy(m.m.y()); m.hz(m.m.z()); g.toast(m.name + (m.tame.stay ? " waits here" : " comes along")); if (!m.tame.stay) g.pets.spare(m); } else m.pat(); return; }
        if (m.slumber() <= 0) return; if (!liked) { g.toast("It turns away in its sleep. It would like " + foods(love(m))); return; }
        p.spend(); m.fedBy(m.fedBy() + 1); m.slumber(Math.max(m.slumber(), 40)); g.sound.at("eat", m.m.x(), m.m.y() + .5, m.m.z(), .9, .9); hearts(m); p.a.act(engine.anim.Gesture.NOD); if (m.fedBy() >= need(m)) g.pets.win(m); else g.toast(m.title() + " chews in its sleep. " + (need(m) - m.fedBy()) + " more");
    }
    static void hearts(Mob m) { for (int i = 0; i < 9; i++) m.g.fx.add(m.g.fx.or("Heart", Fx.STAR), m.m.x() + m.rnd.nextGaussian() * m.m.w() * .6, m.m.y() + m.m.h() + .1, m.m.z() + m.rnd.nextGaussian() * m.m.w() * .6, 0, .8, 0, .15, .9, 0xffff8ab0, 4, -.4, 1); }

    // ------------------------------------------------------------ a friend
    final Mob m; public boolean stay; private double lost, round, turn, strollT, sx, sz, job; private int tries;
    Tame(Mob m) { this.m = m; stay = m.horse != null; job = 40 + m.rnd.nextDouble() * 60; }
    private boolean fights() { return m.kind.dmg > 1 && (m.kin == null || !m.kin.pal()); }
    void mind() {
        Actor h = m.g.player.a; if (m.target() != null && (m.target().dead() || !(m.target() instanceof Mob o && o.fair()) || m.target().dist(h) > 26 || m.dist(h) > 30)) m.target(null);
        if (fights() && m.target() == null && !h.dead() && !stay) { double best = 17; for (Mob o : m.g.mobs) if (o != m && o.engaged() && o.dist(m) < best && o.dist(h) < 20) { best = o.dist(m); m.target(o); } }
        if (m.target() == null && m.hurtBy() > 5) { m.hp(Math.min(m.max(), m.hp() + m.max() * .012)); m.last(null); } m.asleepNow(false);
        if (stay && m.target() == null && m.last() instanceof Mob o && o.fair() && fights()) m.target(o);
    }
    double[] intent(double dt, double run) {
        Actor h = m.g.player.a; double d = m.dist(h), pace = Math.hypot(h.m.vx(), h.m.vz()); double[] still = {0, 0, Double.NaN}; if (m.kind == Actor.Kind.FOLK) { if (m.g.talking == m) { still[2] = m.yawTo(h.m.x(), h.m.z()); return still; } if (m.target() != null && m.tool == null) arm(m); else if (m.target() == null && m.tool != null && m.hurtBy() > 4) m.hold(null); } bring(dt, d); if (m.target() != null) return m.fight(dt, run);
        if (stay) { double e = Math.hypot(m.hx() - m.m.x(), m.hz() - m.m.z()); strollT -= dt; if (strollT < 0) { strollT = 4 + m.rnd.nextDouble() * 8; double a = m.rnd.nextDouble() * 6.283, r = 1 + m.rnd.nextDouble() * 4; sx = m.hx() + Math.sin(a) * r; sz = m.hz() + Math.cos(a) * r; } double q = Math.hypot(sx - m.m.x(), sz - m.m.z()); return e > 7 ? towards(m.hx(), m.hz(), m.kind.walk * 1.5, e, dt) : q > .6 && strollT > 2 ? towards(sx, sz, m.kind.walk, q, dt) : still; }
        lost = d > 14 || d > 5 && m.stuck() > .5 ? lost + dt : Math.max(0, lost - dt); if (d > 30 || lost > 3.5) { beside(); return still; }
        double near = 2.4 + m.m.w() * 1.5; if (d > near + 1.6 || pace > 1 && d > near) return towards(h.m.x(), h.m.z(), d > 7 ? Math.max(run, pace + 1.6) : Math.max(pace * 1.02, m.kind.walk * 1.5), d - near * .8, dt);
        strollT -= dt; if (strollT < 0) { strollT = 3 + m.rnd.nextDouble() * 6; double a = m.rnd.nextDouble() * 6.283, r = near + m.rnd.nextDouble() * 1.5; sx = h.m.x() + Math.sin(a) * r; sz = h.m.z() + Math.cos(a) * r; } double e = Math.hypot(sx - m.m.x(), sz - m.m.z()); if (e > .6 && strollT > 1.4 && e < 6) return towards(sx, sz, m.kind.walk, e, dt); m.pause(Math.max(m.pause(), .5)); still[2] = strollT < 1.4 ? m.yawTo(h.m.x(), h.m.z()) : Double.NaN; return still;
    }
    private static void arm(Mob m) { m.hold(new Items.Tool(m.lizard() >= 0 ? new Items.Type[]{Items.Type.HAMMER, Items.Type.DAGGERS, Items.Type.SPEAR, Items.Type.AXE, Items.Type.STAFF}[m.lizard()] : new Items.Type[]{Items.Type.SWORD, Items.Type.SPEAR, Items.Type.AXE, Items.Type.MACE}[(int) Math.floorMod(m.npcKey(), 4L)], 3, 1, 0)); }
    /** Would this person leave home for the hero? Null when they would, else what they say. */
    static String refuse(Mob m) { Job j = m.job(); if (j == Job.GUARD || j == Job.RULER || j == Job.ELDER) return "I am needed here. But I will tell people you asked."; return m.trust() < 2 && !m.g.creative ? "I go with people I know. Trade with me, or help me, and ask again." : null; }
    static boolean askable(Mob m) { return m.kind == Actor.Kind.FOLK && m.life != null && m.job() != Job.CHILD && m.trust() >= 0; }
    private double[] towards(double x, double z, double speed, double left, double dt) {
        double dx = x - m.m.x(), dz = z - m.m.z(), l = Math.hypot(dx, dz) + 1e-6, s = Math.min(speed, Math.max(.6, left * 3)); dx /= l; dz /= l; round -= dt;
        if (round > 0) { double c = Math.cos(turn), q = Math.sin(turn), o = dx; dx = dx * c - dz * q; dz = o * q + dz * c; } else if (m.stuck() > .4) { round = .6 + tries * .2; turn = (tries++ % 2 == 0 ? 1.25 : -1.25); m.stuck(0); if (tries > 5) { tries = 0; lost = 9; } } else if (round < -4) tries = 0;
        return new double[]{dx * s, dz * s, Double.NaN};
    }
    /** Appears next to the hero. */
    void beside() {
        Game g = m.g; Actor h = g.player.a; lost = 0; m.stuck(0); for (int i = 0; i < 24; i++) {
            double a = h.yaw() + Math.PI + m.rnd.nextGaussian() * (.5 + i * .1), r = 1.8 + m.m.w() + m.rnd.nextDouble() * 1.6 + i * .05, x = h.m.x() + Math.sin(a) * r, z = h.m.z() + Math.cos(a) * r, y = g.world.floor(x, h.m.y() + 1.9, z);
            if (Math.abs(y - h.m.y()) > 2.2 || !m.m.free(x, y + .06, z) || g.space.medium(x, y + .2, z) == 2) continue; m.m.x(x); m.m.y(y + .06); m.m.z(z); m.m.vx(m.m.vy(m.m.vz(0))); m.m.fell(0); m.yaw(m.yawTo(h.m.x(), h.m.z())); g.fx.burst(Fx.STAR, 16, x, y + m.m.h() * .5, z, .3, 1.4, .14, .7, 0xffffd0e4, 4, -.4); return;
        }
    }
    /** What it finds on the way, for the one who feeds it. */ private static int find(Mob m) { return m.kin != null && m.kin.pal() ? m.kin.gift() : switch (m.kind) { case SHEEP -> WOOL; case HEN -> Items.EGG; case COW -> Items.BUTTER; case PIG, HAG, TOAD, BARROW -> Items.SHROOM; case BEAR, SKITTER -> Items.HONEY; case GATOR, SALT -> Items.FISH; case WEAVER, MOON -> Items.SILK; case GLOB -> Items.JELLY; case GOLEM -> Items.RAW_IRON; case COLOSSUS -> Items.AMBER_GEM; case WAX -> Props.CANDLES; case GUTTER, MIMIC, TOLLKEEPER -> Items.PESO; case HOUND, BONELING, SEXTON -> Items.BONES; default -> 0; }; }
    private void bring(double dt, double d) { int id = find(m); job -= dt; if (id == 0 || job > 0 || d > 12 || m.g.fighting() || !m.m.ground()) return; job = 200 + m.rnd.nextDouble() * 160; m.g.drop(new Items.Stack(id, id == Items.PESO ? 2 + m.rnd.nextInt(6) : 1), m.m.x(), m.m.y() + .4, m.m.z(), 0, 2.6, 0); m.g.sound.at(m.voice(false), m.m.x(), m.m.y() + .5, m.m.z(), .7, 1.2); if (m.g.done.add("gift")) m.g.toast(m.name + " has found something for you"); }

    // ------------------------------------------------------------ all of them
    /** Everybody the hero has won over, whether near, waiting somewhere or on the way back. */
    public static final class All {
        private final Game g; public final List<Mob> list = new ArrayList<>(); private final Map<Mob, Double> away = new HashMap<>(); static final int WITH = 4; All(Game g) { this.g = g; } void clear() { list.clear(); away.clear(); }
        void win(Mob m) {
            m.slumber(0); m.tame = new Tame(m); if (m.place != null) { g.places.fallen(m); m.place = null; m.lord(false); } m.den = null; m.role(0); m.might(Math.min(m.might(), 1)); if (m.name == null || !(m.kind == Actor.Kind.DRAGON)) m.name = Mob.NAMES[m.rnd.nextInt(Mob.NAMES.length)]; if (m instanceof Fiend f) f.gentle(); m.hp(Math.max(m.hp(), m.max() * .6)); m.target(m.last(null)); if (m.horse != null) { m.hx(m.x()); m.hy(m.y()); m.hz(m.z()); } list.add(m); spare(m); hearts(m); g.sound.at(m.voice(false), m.m.x(), m.m.y() + m.m.h(), m.m.z(), .8, 1.2);
            g.hud.banner(m.name, "The " + Tame.kind(m).toLowerCase() + " is your friend now"); g.goal("tamed"); g.player.growth.gain(20 + (int) (m.max() * .4)); g.player.a.feel(engine.anim.Face.Feel.JOY, 3);
        }
        /** Somebody from a village leaves home and comes along. */
        public void join(Mob m) {
            g.lostFolk.put(m.npcKey(), Integer.MAX_VALUE); if (m.life != null) m.life.slot = null; m.stand(); m.life = null; m.tame = new Tame(m); m.max(Math.max(m.max(), 80)); m.hp(m.max()); m.target(m.last(null)); m.trust(Math.max(m.trust(), 5)); list.add(m); spare(m); hearts(m); m.act(engine.anim.Gesture.CHEER); g.hud.banner(m.name, "The " + m.job().title.toLowerCase() + " comes along with you"); g.goal("tamed"); g.player.growth.gain(40); g.choir.hurry();
        }
        /** And goes back to the old life. */ public void home(Mob m) { list.remove(m); g.lostFolk.remove(m.npcKey()); g.mobs.remove(m); g.fx.burst(Fx.STAR, 14, m.m.x(), m.m.y() + 1, m.m.z(), .3, 1.4, .14, .7, 0xffffd0e4, 4, -.4); g.toast(m.name + " goes home"); }
        /** Only so many can come along: the one who has walked longest waits. */ void spare(Mob m) { int n = 0; for (Mob o : list) if (!o.tame.stay) n++; if (n > WITH) for (Mob o : list) if (o != m && !o.tame.stay) { o.tame.stay = true; o.hx(o.m.x()); o.hy(o.m.y()); o.hz(o.m.z()); g.toast(o.name + " waits here: " + WITH + " can come along at a time"); break; } }
        void update(double dt) {
            for (Mob m : list) if (m.horse != null) m.horse.tick(m, dt);
            for (Mob m : list) { if (m.dead()) { if (m.dieAge() > 4 && !away.containsKey(m)) { away.put(m, 90.0); g.toast(m.name + " is hurt, and will come back when it has slept"); } } else if (!g.mobs.contains(m)) { if (!m.tame.stay || Math.hypot(m.m.x() - g.player.a.m.x(), m.m.z() - g.player.a.m.z()) < 90) { g.mobs.add(m); if (!m.tame.stay) m.tame.beside(); } } }
            for (var e : away.entrySet()) e.setValue(e.getValue() - dt); for (Mob m : new ArrayList<>(away.keySet())) if (away.get(m) < 0 && g.world.ready(g.player.a.m.x(), g.player.a.m.z())) { away.remove(m); g.mobs.remove(m); list.remove(m); Mob n = m.kind == Actor.Kind.FOLK ? person(m.trade, m.seed, m.npcKey(), m.name, m.max(), m.max() * .6, false, g.player.a.m.x(), g.player.a.m.y(), g.player.a.m.z()) : make(m.kind, m.kin, m.name, m.scale(), m.tintA, m.tintB, m.max(), m.max() * .6, false, g.player.a.m.x(), g.player.a.m.y(), g.player.a.m.z()); if (m.horse != null) { n.horse = m.horse; n.horse.busy = false; } if (n instanceof Fiend a && m instanceof Fiend b) a.like(b); list.add(n); g.mobs.add(n); if (n.horse == null) n.tame.beside(); else { n.m.x(n.hx(m.hx())); n.m.y(n.hy(m.hy())); n.m.z(n.hz(m.hz())); } g.toast(m.name + (n.horse==null?" has found its way back to you":" has returned to its resting place")); }
        }
        private Mob person(Job j, int seed, long key, String name, double max, double hp, boolean stay, double x, double y, double z) { Mob m = new Mob(g, Actor.Kind.FOLK, x, y, z); m.npcKey(key); m.folk(j, seed); m.name = name; m.max(max); m.hp(hp); m.trust(5); m.tame = new Tame(m); m.tame.stay = stay; g.lostFolk.put(key, Integer.MAX_VALUE); return m; }
        private Mob make(Actor.Kind k, Kin.One kin, String name, double scale, int a, int b, double max, double hp, boolean stay, double x, double y, double z) { Mob m = Mob.of(g, k, x, y, z); if (kin != null) { m.kin(kin); if (!kin.pal()) { double own = Kin.grown(g.cast, kin); scale = Math.max(own * .94, Math.min(own * 1.06, scale)); } } else if (m.horse == null && scale < m.scale() * .8) /* a pet from before its kind grew */ scale = m.scale(); m.name = name; m.scale(scale); m.m.w(Kin.fits(m.wide(), m.wide() * scale, .85)); m.m.h(Kin.fits(m.high(), m.high() * scale, 2.75)); m.max(max); m.hp(hp); m.tame = new Tame(m); m.tame.stay = m.horse != null || stay; if (m instanceof Fiend f) { f.gentle(); f.coat(a, b); } else { m.tintA = a; m.tintB = b; } return m; }
        void save(Path dir) throws IOException {
            Path t = dir.resolve("pets.tmp"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(t)))) { o.writeInt(0x48505031); o.writeInt(list.size()); for (Mob m : list) { o.writeInt(m.kind.ordinal()); o.writeUTF(m.kind == Actor.Kind.FOLK ? m.trade.name() + " " + m.seed + " " + m.npcKey() : m.kin == null ? "" : m.kin.name()); o.writeUTF(m.name); o.writeDouble(m.scale()); o.writeInt(m instanceof Fiend f ? f.coat(0) : m.tintA); o.writeInt(m instanceof Fiend f ? f.coat(1) : m.tintB); o.writeInt(m instanceof Fiend f ? f.breath.ordinal() : 0); o.writeDouble(m.max()); o.writeDouble(m.dead() ? m.max() * .5 : m.hp()); o.writeBoolean(m.tame.stay); double[] p = {m.m.x(), m.m.y(), m.m.z(), m.hx(), m.hy(), m.hz()}; for (double v : p) o.writeDouble(v); }
                Horse.save(list, o);
            }
            Files.move(t, dir.resolve("pets.dat"), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
        }
        void load(Path dir) {
            clear(); Path f = dir.resolve("pets.dat"); if (!Files.isRegularFile(f)) return; try (DataInputStream i = new DataInputStream(new BufferedInputStream(Files.newInputStream(f)))) {
                if (i.readInt() != 0x48505031) throw new IOException("not a list of pets"); for (int n = i.readInt(); n > 0; n--) { int k = i.readInt(); String kin = i.readUTF(), name = i.readUTF(); double scale = i.readDouble(); int a = i.readInt(), b = i.readInt(), br = i.readInt(); double max = i.readDouble(), hp = i.readDouble(); boolean stay = i.readBoolean(); double[] p = new double[6]; for (int q = 0; q < 6; q++) p[q] = i.readDouble(); if (k < 0 || k >= Actor.Kind.values().length) continue; String[] who = k == Actor.Kind.FOLK.ordinal() ? kin.split(" ") : null; Mob m = who != null ? person(Job.valueOf(who[0]), Integer.parseInt(who[1]), Long.parseLong(who[2]), name, max, hp, stay, p[0], p[1], p[2]) : make(Actor.Kind.values()[k], Kin.of(kin), name, scale, a, b, max, hp, stay, p[0], p[1], p[2]); m.hx(p[3]); m.hy(p[4]); m.hz(p[5]); if (m.horse != null && !stay) { m.hx(m.x()); m.hy(m.y()); m.hz(m.z()); } if (m instanceof Fiend z) z.breath = Fiend.Breath.values()[Math.floorMod(br, 4)]; list.add(m); }
                Horse.load(list, i);
            } catch (IOException e) { engine.core.Log.error("could not read the pets", e); }
        }
    }
    static String kind(Mob m) { if (m.horse != null && m.horse.young()) return "Foal"; return m.kind == Actor.Kind.FOLK ? m.job().title : m.kin != null ? m.kin.name() : Facts.pretty(m.kind); }
}
