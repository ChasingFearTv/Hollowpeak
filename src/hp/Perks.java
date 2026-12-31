package hp;

import static hp.Perk.*;

import engine.anim.*;
import engine.combat.Style;
import engine.gfx.Fx;
import java.io.*;
import java.util.*;

/** The cards the hero owns and everything they do. Plain bonuses are summed up; special effects are called from fights, kills, dodges and so on. */
public final class Perks {
    private final Game g; private final Random rnd = new Random();
    /** Copies of every card. */ public final int[] n = new int[Perk.ALL.length]; /** The cards the hero carries, in the order they were found, at most places() of them. */ public final ArrayList<Perk> slots = new ArrayList<>();
    /** Cards put aside: they do nothing until there is a place for them again. */ public final ArrayList<Perk> box = new ArrayList<>(); private final int[] spare = new int[Perk.ALL.length], raised = new int[5];
    /** How many different cards can be carried at a level. */ public static int places(int level) { return level >= 50 ? 30 : level >= 35 ? 25 : level >= 25 ? 20 : level >= 15 ? 15 : 10; }
    /** The level that opens a place. */ public static int opens(int place) { for (int l = 1; l <= Growth.MAX; l++) if (places(l) > place) return l; return Growth.MAX; }
    public int places() { return g.creative ? Perk.SLOTS : places(g.player.growth.level); }
    /** Copies the hero owns, carried or put aside. */ public int all(Perk p) { return n(p) + spare[p.ordinal()]; }
    /** What the cards add to a skill. */ public int raised(int skill) { return raised[skill]; }
    private final double[] sum = new double[Bonus.values().length]; private Perk[] offer;

    /** The ability used with X and the seconds each one still rests; the guardian who stands by the hero. */ public Perk art, guardian; public final double[] rest = new double[Perk.ALL.length];
    private int blows, bullets, spells, risen = -9; private double counter, runic, perfect, cry, fast, windRest, hide, dash, spring; private double dashX, dashZ; private final double[] well = new double[3]; private final Set<Mob> dashed = new HashSet<>();
    private final ArrayList<double[]> blades = new ArrayList<>(); private final ArrayList<Mob> prey = new ArrayList<>();
    private final EnumMap<Perk, Pet> pets = new EnumMap<>(Perk.class); private final EnumMap<Perk, Double> away = new EnumMap<>(Perk.class); public final Spirit spirit; /** Potions at work count like cards. */ Lore lore;
    /** Ores and chests the hero can sense. */ public final ArrayList<double[]> ores = new ArrayList<>(), chests = new ArrayList<>(); private final ArrayList<double[]> found = new ArrayList<>(); private int slice; private double senseT;
    public Perks(Game g) { this.g = g; spirit = new Spirit(g, this); }

    public int n(Perk p) { return n[p.ordinal()]; }
    public boolean has(Perk p) { return n[p.ordinal()] > 0; }
    /** Cards and potions together. */ public double of(Bonus b) { return sum[b.ordinal()] + (lore == null ? 0 : lore.of(b)) + (g.player == null ? 0 : g.player.trinkets.of(b)); }
    /** Factor for something the bonus makes smaller, never below a fifth. */ public double less(Bonus b) { return Math.max(.2, 1 - of(b)); }
    private boolean roll(double percent) { return rnd.nextDouble() * 100 < percent; }
    private Actor me() { return g.player.a; }

    // ------------------------------------------------------------ choosing
    private static final double[] ODDS = {42, 28, 17, 9, 4}; /** Cards for the five skills turn up more often than others, so that every hero can go on learning. */ private static final double LEARN = 2.6;
    /** The three cards of this level-up. They stay the same until one is taken. */
    public Perk[] offer() {
        if (offer != null) return offer; ArrayList<Perk> pool = new ArrayList<>(); for (Perk p : Perk.ALL) if (all(p) < p.most) pool.add(p); boolean full = slots.size() >= places();
        ArrayList<Perk> out = new ArrayList<>(); double luck = Math.max(0, g.player.luck());
        while (out.size() < 3 && !pool.isEmpty()) {
            double all = 0; double[] w = new double[pool.size()]; int[] many = new int[5]; for (Perk p : pool) many[p.rarity.ordinal()]++;
            for (int i = 0; i < w.length; i++) { Perk p = pool.get(i); int r = p.rarity.ordinal(); w[i] = ODDS[r] * (1 + luck * .18 * r) / many[r] * (has(p) ? full ? 3 : 1.5 : 1) * (p.way == Way.SKILL ? LEARN : 1); for (Perk q : out) if (q.way == p.way) w[i] *= .35; all += w[i]; }
            double k = rnd.nextDouble() * all; int i = 0; while (i < w.length - 1 && (k -= w[i]) > 0) i++; out.add(pool.remove(i));
        }
        return offer = out.toArray(new Perk[0]);
    }
    /** Lays every card down again. */ public void forget() { clear(); Arrays.fill(n, 0); Arrays.fill(spare, 0); slots.clear(); box.clear(); art = guardian = null; offer = null; Arrays.fill(rest, 0); away.clear(); blades.clear(); lines.clear(); hide = dash = spring = 0; count(); g.player.limits(); }
    /** Takes a card. */
    public void take(Perk p) { offer = null; give(p); }
    /** Equip or rank up a Creative card. Existing stored stacks come first. */
    boolean catalogue(Perk p,boolean remove){
        if(!g.creative)return false;
        if(remove){
            if(all(p)==0)return false;
            lose(p);
        } else {
            if(!has(p)&&slots.size()>=places()){g.toast("Remove a card first");return false;}
            if(spare[p.ordinal()]>0)return raise(p);
            if(all(p)>=p.most){g.toast("Already at maximum rank");return false;}
            give(p);
        }
        return true;
    }
    public void give(Perk p) {
        if (all(p) >= p.most) return; if (!has(p) && (spare[p.ordinal()] > 0 || slots.size() >= places())) { if (spare[p.ordinal()]++ == 0) box.add(p); return; } if (!has(p)) slots.add(p); n[p.ordinal()]++; if (p.way == Way.ART && art == null) art = p; if (p.way == Way.SPIRIT) { guardian = p; spirit.greet(); }
        if (p == HUNTER || p.way == Way.PET) away.remove(p); count(); g.player.limits();
    }
    /** Puts a card aside with all its copies. */
    public void lay(Perk p) { if (!has(p)) return; spare[p.ordinal()] = n(p); if (!box.contains(p)) box.add(p); gone(p); }
    private void gone(Perk p) { n[p.ordinal()] = 0; slots.remove(p); Pet q = pets.remove(p); if (q != null) send(q); if (art == p) { art = null; art = next(Way.ART, null); } if (guardian == p) { guardian = null; guardian = next(Way.SPIRIT, null); } count(); g.player.limits(); }
    /** Carries a card again that was put aside. */
    public boolean raise(Perk p) { int k = spare[p.ordinal()]; if (k == 0 || slots.size() >= places()) return false; spare[p.ordinal()] = 0; box.remove(p); for (int i = 0; i < k; i++) give(p); return true; }
    /** One copy goes to somebody else. */
    public void lose(Perk p) { int i = p.ordinal(); if (spare[i] > 0) { if (--spare[i] == 0) box.remove(p); } else if (n[i] > 1) { n[i]--; count(); g.player.limits(); } else if (n[i] == 1) gone(p); }
    private void count() { Arrays.fill(sum, 0); Arrays.fill(raised, 0); for (Perk p : slots) { if (p.bonus != null) sum[p.bonus.ordinal()] += p.each * n(p); for (int i = 0; i < 5; i++) raised[i] += p.adds(i) * n(p); } }
    /** Calls one guardian by name. */ void pick(Perk p) { if (guardian == p) return; guardian = p; spirit.greet(); }
    private Perk next(Way w, Perk now) { ArrayList<Perk> l = new ArrayList<>(); for (Perk p : slots) if (p.way == w) l.add(p); return l.isEmpty() ? null : l.get((l.indexOf(now) + 1) % l.size()); }
    /** Another ability or guardian. */ void swap(boolean ghost) { Perk p = next(ghost ? Way.SPIRIT : Way.ART, ghost ? guardian : art); if (p == null) return; if (ghost) { guardian = p; spirit.greet(); } else art = p; g.toast(p.title); g.sound.ui("cloth", .4, 1.3); }

    // ------------------------------------------------------------ fighting
    private boolean night() { return g.sky.day < .3; }
    private boolean below() { return me().m.y() < 60 && g.world.light(me().m.x(), me().m.y() + 1, me().m.z())[0] < .2; }
    private boolean weak() { return me().hp() < me().max() / 3; }
    /** Nobody can see the hero. */ public boolean hidden() { return hide > 0; }

    /** Factor for a blow of the hero, a spell or a helper before it lands. */
    double deal(Mob o, Actor.Blow b) {
        double k = 0; if (o.marked() > 0) k += .08 * n(MARKED); if (b.aid) return 1 + k; boolean gun = b.bullet, melee = !gun && !b.magic; double d = o.dist(me());
        if (melee) {
            k += of(Bonus.MELEE); if (b.heavy) k += of(Bonus.HEAVY); if (b.tool == null) k += .6 * n(KNUCKLES); if (!me().m.ground()) k += .3 * n(FALLING);
            if (!b.echo) { if (counter > 0) { k += .6 * n(COUNTER); counter = 0; } if (runic > 0) { k += .35 * n(RUNIC); runic = 0; } if (has(CLEAVER)) b.sever *= 1 + .6 * n(CLEAVER); }
        }
        if (gun) { k += of(Bonus.GUN); if (d < 8) k += .18 * n(CLOSE); if (d > 25) k += .22 * n(LONG_SHOT); if (b.at != null && b.at.part == 1) k += .25 * n(HAWK); }
        if (o.hp() >= o.max() * .999) k += .25 * n(FIRST_BLOW); if (o.target() == null) k += .45 * n(AMBUSH); if (weak()) k += .3 * n(BERSERKER); if (perfect > 0) k += .4 * n(PERFECT); if (cry > 0) k += .2 * n(WAR_CRY); if (night()) k += .12 * n(MOONBORN); if (has(COLLECTOR)) k += .01 * slots.size();
        if (has(DUELIST)) { int q = 0; for (Mob f : g.mobs) if (!f.dead() && f.target() == me() && f != o) q++; if (q == 0) k += .18 * n(DUELIST); }
        return 1 + k;
    }
    /** What follows a blow that did d damage. */
    void dealt(Mob o, Actor.Blow b, double d) {
        if (b.aid || b.echo || d <= 0) return; Actor a = me(); boolean gun = b.bullet, melee = !gun && !b.magic; double mx = o.m.x(), my = o.m.y() + o.m.h() * .6, mz = o.m.z();
        if (melee) {
            blows++; if (has(BLOOD_FEAST)) heal(d * .03 * n(BLOOD_FEAST)); Materials.Hit hit = b.tool == null ? null : Materials.hit(b.tool.type);
            if (has(DEEP_CUTS) && hit == Materials.Hit.CUT && o.kind != Actor.Kind.GOLEM && o.kind != Actor.Kind.BONELING) o.bleeding(Math.max(o.bleeding(), 2 * n(DEEP_CUTS)));
            if (hit == Materials.Hit.BLUNT && o.kind != Actor.Kind.GOLEM && roll(12 * n(BONEBREAKER))) o.stagger(.9);
            if (roll(10 * n(FROST_EDGE))) { o.frozen(Math.max(o.frozen(), 2)); g.fx.burst(Fx.STAR, 10, mx, my, mz, .3, 1.5, .14, .6, 0xff9ad8ff, 4, 0); } if (roll(12 * n(EMBER_EDGE))) o.burning(Math.max(o.burning(), 3));
            if (roll(8 * n(STORM_EDGE))) { HashSet<Actor> done = new HashSet<>(); done.add(o); Mob q = closest(mx, my, mz, 8, o); if (q != null) g.magic.chain(a, q, new double[]{mx, my, mz}, 3, d * .6, done); }
            if (has(WHIRLWIND) && blows % 7 == 0) { shock(a.m.x(), a.m.y() + .9, a.m.z(), 3.3, d * .6 * n(WHIRLWIND), 4, 1.5, o, 0xffcfe8ff); g.sound.at("bigswing", a.m.x(), a.m.y() + 1, a.m.z(), .8, 1.3); }
            spirit.follow(o);
        }
        if (gun) {
            bullets++; if (has(MARKED)) o.marked(6);
            if (roll(35 * n(RICOCHET))) { Mob q = closest(mx, my, mz, 12, o); if (q != null) { double[] e = q.mid(); line(mx, my, mz, e[0], e[1], e[2], 0xffffe6a0, .02, .10); Actor.Blow c = new Actor.Blow(); c.by = a; c.damage = b.damage * .7; c.dx = e[0] - mx; c.dz = e[2] - mz; double l = Math.hypot(c.dx, c.dz) + 1e-6; c.dx /= l; c.dz /= l; c.push = 1; c.bullet = c.echo = true; c.tool = b.tool; g.sound.at("ricochet", mx, my, mz, .7, 1.1); g.later(.05, () -> { if (!q.dead()) q.take(c); }); } }
            if (has(BLAST) && bullets % 8 == 0) { shock(mx, my, mz, 3.2, 12 * n(BLAST), 6, 3, null, 0xffff9a48); g.fx.upright("Explosion", mx, my + .5, mz, 2.2, .75, 0xffffffff, 5); g.fx.burst(Fx.SPARK, 40, mx, my, mz, .3, 7, .13, .6, 0xffff8a38, 6, 6); g.fx.burst(Fx.PUFF, 10, mx, my, mz, .5, 2.4, .7, .8, 0x90503828, 0, -.8); g.sound.at("spell_boom", mx, my, mz, .9, 1.2); }
        }
        if (has(MERCY) && o.hp() > 0 && o.role() == Dungeon.PLAIN && o.kind != Actor.Kind.GOLEM && o.hp() < o.max() * .08 * n(MERCY)) o.hp(0);
    }
    /** Hurts every foe around a point. */
    void shock(double x, double y, double z, double r, double damage, double push, double lift, Mob not, int color) {
        g.fx.add(Fx.RING, x, y - .5, z, 0, 0, 0, r * .8, .5, color, 3, 0, 0);
        for (Mob o : new ArrayList<>(g.mobs)) { if (o == not || !o.fair() || !g.hostile(me(), o)) continue; double dx = o.m.x() - x, dy = o.m.y() + o.m.h() * .5 - y, dz = o.m.z() - z, d = Math.sqrt(dx * dx + dy * dy + dz * dz) - o.m.w(); if (d < r) hurt(o, damage * (1 - .4 * Math.max(0, d) / r), dx, dz, push, lift, 0); }
    }
    /** A blow of a helper: a spirit, a wave, a ghost blade. */
    void hurt(Mob o, double damage, double dx, double dz, double push, double lift, int gem) { double l = Math.hypot(dx, dz) + 1e-6; Actor.Blow b = new Actor.Blow(); b.by = me(); b.damage = damage; b.dx = dx / l; b.dz = dz / l; b.dy = .2; b.push = push; b.lift = lift; b.gem = gem; b.magic = b.aid = true; b.sever = push > 5 ? .8 : .2; o.take(b); g.hud.target = o; g.hud.targetT = 5; }
    /** The nearest foe a helper may strike, other than one. */
    Mob closest(double x, double y, double z, double r, Mob not) { Mob b = null; for (Mob o : g.mobs) { if (o == not || !o.fair() || !g.hostile(me(), o)) continue; double d = Math.sqrt(Actor.sq(o.m.x() - x) + Actor.sq(o.m.y() + o.m.h() * .5 - y) + Actor.sq(o.m.z() - z)); if (d < r) { r = d; b = o; } } return b; }

    /** Share of any harm that the hero feels. */
    double felt(Actor.Blow b) {
        double k = less(Bonus.HARM); if (b.gem == 2 || b.gem == 3) k *= Math.max(.2, 1 - .2 * n(WARM)); if (weak()) k *= 1 - .22 * n(LAST_STAND); if (has(DEEP_MINER) && below()) k *= 1 - .04 * n(DEEP_MINER);
        if (has(MAGE_SKIN) && b.damage > 0) { double q = Math.min(g.player.mana, b.damage * k * .1 * n(MAGE_SKIN)); g.player.mana -= q; k -= q / b.damage; } return k;
    }
    /** The veiled spirit steps in front of a blow. */ boolean caught(Actor.Blow b) { return b.by != null && b.by != me() && spirit.shield(b); }
    /** The hero was struck. */
    void struck(Actor.Blow b, double d) { if (d <= 0 || b.by == null || b.by == me()) return; if (has(ADRENALINE)) fast = 4; if (has(THORNY) && !b.bullet && !b.magic && b.by instanceof Mob o && !o.dead()) { double back = Math.max(.5, d * .15 * n(THORNY)); g.later(.05, () -> { if (!o.dead()) hurt(o, back, -b.dx, -b.dz, 1.2, 0, 0); }); } }
    /** True when the hero gets up again instead of dying. */
    public boolean rise() {
        if (!has(PHOENIX) || risen == g.day) return false; risen = g.day; Actor a = me(); a.hp(a.max() * .5); a.burning(a.bleeding(a.frozen(0))); g.later(0, () -> { shock(a.m.x(), a.m.y() + 1, a.m.z(), 6, 20, 8, 4, null, 0x90ff8a38); for (int i = 0; i < 90; i++) { double q = rnd.nextDouble() * 6.283, r = rnd.nextDouble() * 1.6; g.fx.add(Fx.SPARK, a.m.x() + Math.cos(q) * r, a.m.y() + .2, a.m.z() + Math.sin(q) * r, Math.cos(q) * 2, 3 + rnd.nextDouble() * 5, Math.sin(q) * 2, .18, 1.2, i % 3 == 0 ? 0xffffe08a : 0xffff7a30, 7, -1, 1); } });
        g.sound.at("spell_fire", a.m.x(), a.m.y() + 1, a.m.z(), 1, .7); g.slow(.3, 1); g.hud.banner("You rise from the ashes", "The phoenix sleeps until tomorrow"); a.act(Gesture.CHEER); return true;
    }
    void killed(Mob m) { if (!m.foe()) return; heal(1.5 * n(VICTOR)); Player p = g.player; p.mana = Math.min(p.maxMana(), p.mana + 6 * n(THIEF)); if (has(VEIL)) vanish(2 * n(VEIL)); }
    void vanish(double t) { hide = Math.max(hide, t); for (Mob o : g.mobs) if (o.target() == me() && o.role() != Dungeon.BOSS) o.target(null); }
    void parried() { if (has(COUNTER)) counter = 5; }
    public void dodged() { if (has(PERFECT)) perfect = 3; spirit.hush(); }
    void landed(double v) { if (v > 10 && has(COMET)) { Actor a = me(); shock(a.m.x(), a.m.y() + .5, a.m.z(), 4.5, 10 * n(COMET) * Math.min(2, v / 14), 6, 3, null, 0xffffc070); g.sound.at("spell_boom", a.m.x(), a.m.y(), a.m.z(), .6, 1.3); } }
    /** After every spell. */
    void casted(Spell s, double[] at, double power) {
        spells++; if (has(RUNIC)) runic = 6; if (roll(10 * n(ECHO))) g.later(.35, () -> { g.magic.cast(s, me(), at, power); g.hud.word("Echo"); });
        if (has(STORM_CALL) && spells % 5 == 0) { Actor a = me(); Mob o = closest(a.m.x(), a.m.y() + 1, a.m.z(), 26, null); if (o != null) g.later(.4, () -> { g.magic.strike(o.m.x(), o.m.y() + o.m.h() * .6, o.m.z()); hurt(o, 14 * n(STORM_CALL), rnd.nextGaussian(), rnd.nextGaussian(), 3, 3, 0); g.sound.at("spell_thunder", o.m.x(), o.m.y(), o.m.z(), 1, .8); }); }
    }
    void heal(double v) { if (v > 0 && !me().dead()) me().hp(Math.min(me().max(), me().hp() + v)); }

    // ------------------------------------------------------------ getting around
    double feet() { return 1 + of(Bonus.SPEED) + (fast > 0 ? .12 * n(ADRENALINE) : 0) + (has(MOONBORN) && night() ? .03 * n(MOONBORN) : 0); }
    double dig(int tool) { return 1 + of(Bonus.DIG) + (tool == 2 ? of(Bonus.CHOP) : 0) + (has(DEEP_MINER) && below() ? .15 * n(DEEP_MINER) : 0); }
    /** How much of a stack more comes out of a voxel. */
    int more(int v, int id) { boolean natural = (v & Blocks.PLACED) == 0; int b = v & 255; if (!natural) return 0; if ((b == Blocks.PESO_ORE || b == Blocks.PESO_DEEP) && roll(60 * n(GEM_EYES))) return 1; if (Growth.ore(b) > 0 && roll(100 * of(Bonus.ORE))) return 1; if (Blocks.KIND[b] == Blocks.K_PLANT && roll(100 * of(Bonus.PLANT))) return 1; return 0; }
    boolean luckyStone(int v) { int b = v & 255; return (v & Blocks.PLACED) == 0 && (b == Blocks.STONE || b == Blocks.SLATE) && roll(n(LUCKY_DIG)); }

    // ------------------------------------------------------------ abilities
    /** Uses the chosen ability. */
    void use() {
        Perk p = art; Actor a = me(); if (p == null) { g.toast("You have no ability yet. Some cards bring one"); return; } int i = p.ordinal(), k = n[i]; if (rest[i] > 0 || a.stun() > 0 || a.dead()) { g.sound.ui("empty", .4, .9); return; }
        double fx = Math.sin(g.player.yaw), fz = -Math.cos(g.player.yaw); rest[i] = resting(p); double x = a.m.x(), y = a.m.y(), z = a.m.z();
        switch (p) {
            case MORPH -> g.player.morph.start();
            case WAR_CRY -> { cry = 8; a.act(Gesture.CHEER); g.sound.at("bell", x, y + 1, z, .5, 1.6); g.sound.at("growl", x, y + 1, z, .9, .7); g.fx.add(Fx.RING, x, y + 1, z, 0, 0, 0, 5, .6, 0xffffb060, 3, 0, 0); for (Mob o : g.mobs) if (o.foe() && !o.dead() && o.dist(a) < 12) { o.stagger(.9); o.feel(Face.Feel.FEAR, 1.5); } g.shake(.3); }
            case SMOKE -> { vanish(4 * k); for (int q = 0; q < 46; q++) g.fx.add(Fx.PUFF, x + rnd.nextGaussian() * .7, y + rnd.nextDouble() * 1.8, z + rnd.nextGaussian() * .7, rnd.nextGaussian() * .9, .3, rnd.nextGaussian() * .9, .9, 1.8, 0xc0605868, 0, -.2, 1); g.sound.at("cloth", x, y + 1, z, 1, .6); }
            case DASH -> { dash = .20; dashX = fx; dashZ = fz; dashed.clear(); a.yaw(Math.atan2(fx, fz)); a.f.safe = Math.max(a.f.safe, .3); g.sound.at("bigswing", x, y + 1, z, 1, 1.5); }
            case SLAM -> { a.f.play("cast", Style.CASTUP, Motion.UPPER, 1.6); g.later(.28, () -> { double cx = a.m.x() + Math.sin(a.yaw()), cz = a.m.z() + Math.cos(a.yaw()); shock(cx, a.m.y() + .5, cz, 5.2, 14 * k, 7, 5, null, 0xffe0b080); g.fx.burst(Fx.CHUNK, 40, cx, a.m.y() + .2, cz, 1.2, 6, .14, 1, 0xff8a7a68, 0, 12); g.fx.burst(Fx.PUFF, 18, cx, a.m.y() + .2, cz, 1.4, 2.6, .9, 1.1, 0x90b0a088, 0, 0); g.sound.at("smash", cx, a.m.y(), cz, 1, .6); g.sound.at("spell_boom", cx, a.m.y(), cz, .7, .9); g.shake(.8); }); }
            case SPRINGWELL -> { spring = 10; well[0] = x; well[1] = g.world.floor(x, y + 1, z); well[2] = z; g.sound.at("spell_soft", x, y, z, 1, .8); g.sound.at("splash", x, y, z, .5, 1.3); }
            case BLADE_STORM -> { for (int q = 0; q < 8; q++) blades.add(new double[]{x, y + 1.6, z, q * .7854, 6, .3 + q * .09, 9 * k}); g.sound.at("clang", x, y + 1, z, .8, 1.5); g.sound.at("spell_frost", x, y + 1, z, .6, 1.2); }
            default -> { }
        }
    }
    public static double resting(Perk p) { return switch (p) { case MORPH -> 55; case WAR_CRY -> 25; case SMOKE -> 30; case DASH -> 5; case SLAM -> 14; case SPRINGWELL -> 40; case BLADE_STORM -> 32; default -> 0; }; }

    // ------------------------------------------------------------ every moment
    void update(double dt) {
        Actor a = me(); if (a.dead()) return; Player p = g.player; for (int i = 0; i < rest.length; i++) rest[i] = Math.max(0, rest[i] - dt); counter -= dt; runic -= dt; perfect -= dt; cry -= dt; fast -= dt; hide -= dt; windRest -= dt;
        if (hide > 0) { a.vis(a.vis() + (.30 - a.vis()) * Math.min(1, dt * 8)); if (a.f.attack != null) hide = 0; } else if (a.vis() < 1) a.vis(Math.min(1, a.vis() + dt * 3));
        if (has(SECOND_WIND) && windRest <= 0 && a.f.stamina < 3) { a.f.stamina = a.f.maxStamina * .5; a.f.tired = 0; windRest = 40; g.hud.word("Second wind"); g.fx.burst(Fx.STAR, 14, a.m.x(), a.m.y() + 1, a.m.z(), .4, 1.2, .13, .7, 0xffb8f8a0, 4, -1); g.sound.ui("spell_soft", .4, 1.4); }
        if (has(SUNBORN) && !night()) { double sun = g.world.light(a.m.x(), a.m.y() + 1.5, a.m.z())[0]; if (sun > .8) { p.mana = Math.min(p.maxMana(), p.mana + dt * n(SUNBORN)); if (a.hurtBy() > 7) heal(dt * .10 * n(SUNBORN)); } }
        if (has(CAT_EYES) && g.world.light(a.m.x(), a.m.y() + 1, a.m.z())[0] < .35 || has(CAT_EYES) && night()) g.light(a.m.x(), a.m.y() + 1.9, a.m.z(), .50, .56, .72, 13);
        mothOn -= dt; for (int i = lines.size() - 1; i >= 0; i--) if ((lines.get(i)[8] -= dt) <= 0) lines.remove(i); if (dash > 0) dashing(a, dt); if (spring > 0) springing(a, dt); blades(dt); companions(dt); moth(dt); spirit.update(dt); sense(dt);
    }
    private void dashing(Actor a, double dt) {
        dash -= dt; a.m.vx(dashX * 41); a.m.vz(dashZ * 41); if (dash <= 0) { a.m.vx(dashX * 6); a.m.vz(dashZ * 6); } for (int i = 0; i < 5; i++) g.fx.add(Fx.STAR, a.m.x() + rnd.nextGaussian() * .25, a.m.y() + .3 + rnd.nextDouble() * 1.3, a.m.z() + rnd.nextGaussian() * .25, 0, 0, 0, .20, .5, 0xffa78bfa, 4, 0, 0);
        for (Mob o : new ArrayList<>(g.mobs)) if (o.fair() && g.hostile(a, o) && o.dist(a) < 1.7 + o.m.w() && dashed.add(o)) { hurt(o, 9 * n(DASH), dashZ, -dashX, 5, 2, 0); g.sound.at("slice", o.m.x(), o.m.y() + 1, o.m.z(), .9, 1.2); }
    }
    private void springing(Actor a, double dt) {
        spring -= dt; double x = well[0], y = well[1], z = well[2]; g.light(x, y + .6, z, .5, 1.1, 1.0, 8); if (rnd.nextDouble() < dt * 40) { double q = rnd.nextDouble() * 6.283, r = Math.sqrt(rnd.nextDouble()) * 3.2; g.fx.add(Fx.STAR, x + Math.cos(q) * r, y + .1, z + Math.sin(q) * r, 0, .9, 0, .13, 1.1, 0xff8af8d8, 4, -.3, 1); } if (rnd.nextDouble() < dt * 2.5) g.fx.add(Fx.RING, x, y + .08, z, 0, 0, 0, 2.6, .9, 0xff8af8d8, 2, 0, 0);
        double v = dt * n(SPRINGWELL); if (Math.hypot(a.m.x() - x, a.m.z() - z) < 3.4 && Math.abs(a.m.y() - y) < 2.5) heal(v); for (Mob o : g.mobs) if (!o.dead() && !o.foe() && Math.hypot(o.m.x() - x, o.m.z() - z) < 3.4) o.hp(Math.min(o.max(), o.hp() + v));
    }
    /** Ghost blades: they circle for a moment, then each one hunts a foe. */
    private void blades(double dt) {
        Actor a = me(); for (int i = blades.size() - 1; i >= 0; i--) {
            double[] b = blades.get(i); b[4] -= dt; b[5] -= dt; if (b[4] <= 0) { blades.remove(i); continue; } Mob o = b[5] > 0 ? null : closest(b[0], b[1], b[2], 24, null); double tx, ty, tz, s;
            if (o == null) { b[3] += dt * 3.4; tx = a.m.x() + Math.cos(b[3]) * 1.5; ty = a.m.y() + 1.7 + Math.sin(b[3] * 2) * .15; tz = a.m.z() + Math.sin(b[3]) * 1.5; s = 9; } else { double[] e = o.mid(); tx = e[0]; ty = e[1]; tz = e[2]; s = 21; }
            double dx = tx - b[0], dy = ty - b[1], dz = tz - b[2], l = Math.sqrt(dx * dx + dy * dy + dz * dz) + 1e-6, k = Math.min(1, s * dt / l); b[0] += dx * k; b[1] += dy * k; b[2] += dz * k; g.fx.add(Fx.STAR, b[0], b[1], b[2], 0, 0, 0, .12, .3, 0xff9ae4ff, 5, 0, 0);
            if (o != null && l < .6 + o.m.w()) { hurt(o, b[6], dx, dz, 2.5, 1, 0); g.fx.burst(Fx.STAR, 12, b[0], b[1], b[2], .1, 3, .16, .4, 0xffc8f0ff, 6, 0); g.sound.at("slice", b[0], b[1], b[2], .9, 1.3); blades.remove(i); }
        }
    }
    private double mothX, mothY, mothZ, mothOn; private final ArrayList<double[]> lines = new ArrayList<>();
    /** A thin line of light that fades within t seconds. */ void line(double x0, double y0, double z0, double x1, double y1, double z1, int color, double wide, double t) { lines.add(new double[]{x0, y0, z0, x1, y1, z1, color, wide, t, t}); }
    private void moth(double dt) {
        if (!has(MOTH) || !(night() || g.world.light(me().m.x(), me().m.y() + 1, me().m.z())[0] < .5)) return; Actor a = me(); double t = g.clock * 1.3, tx = a.m.x() + Math.sin(t) * .9, ty = a.m.y() + 2.1 + Math.sin(t * 2.3) * .2, tz = a.m.z() + Math.cos(t * .8) * .9; if (Math.abs(tx - mothX) + Math.abs(tz - mothZ) > 20) { mothX = tx; mothY = ty; mothZ = tz; } double k = Math.min(1, dt * 2.6); mothX += (tx - mothX) * k; mothY += (ty - mothY) * k; mothZ += (tz - mothZ) * k;
        mothOn = .1; g.light(mothX, mothY, mothZ, 1.7, 1.35, .75, 14); if (rnd.nextDouble() < dt * 6) g.fx.add(Fx.STAR, mothX, mothY, mothZ, 0, -.2, 0, .06, .9, 0xffffe0a0, 4, .2, 1);
    }
    /** Calls the animals that belong to the hero, and lets them rest after they fell. */
    private void companions(double dt) {
        boolean room = g.player.boat == null && !g.fly && !g.player.gliding;
        for (Perk p : slots) {
            if (p.way != Way.PET || p == MOTH) continue; Pet q = pets.get(p); if (q != null && (q.dead() && q.dieAge() > 4 || !g.mobs.contains(q))) { if (q.dead()) { away.put(p, 75.0); g.toast(p.title + " needs some rest and will come back"); } pets.remove(p); send(q); q = null; }
            double w = away.getOrDefault(p, 0.0) - dt; away.put(p, w); if (q == null && w <= 0 && room && me().m.ground() && g.world.ready(me().m.x(), me().m.z())) { q = new Pet(g, p, n(p)); q.beside(); pets.put(p, q); g.mobs.add(q); } else if (q != null) { q.grow(n(p)); if (!room) { send(q); pets.remove(p); away.put(p, .5); } }
        }
    }
    public Pet pet(Perk p) { return pets.get(p); }

    /** Looks for ores around the hero, and for chests a slice at a time. */
    private void sense(double dt) {
        Actor a = me(); int cx = (int) Math.floor(a.m.x()), cy = (int) Math.floor(a.m.y() + 1), cz = (int) Math.floor(a.m.z());
        if (has(ORE_SENSE) && (senseT -= dt) < 0) { senseT = .7; ores.clear(); for (int y = -8; y <= 8; y++) for (int z = -9; z <= 9; z++) for (int x = -9; x <= 9; x++) { if (x * x + y * y + z * z > 81) continue; int v = g.world.get(cx + x, cy + y, cz + z); if (Growth.ore(v & 255) > 0 && ores.size() < 40) ores.add(new double[]{cx + x + .5, cy + y + .5, cz + z + .5, Harvest.color(v & 255)}); } }
        if (has(NOSE)) { int x = slice - 40; for (int z = -40; z <= 40; z++) for (int y = -14; y <= 14; y++) if ((g.world.get(cx + x, cy + y, cz + z) & 255) == Blocks.CHEST) found.add(new double[]{cx + x + .5, cz + z + .5}); if (++slice > 80) { slice = 0; chests.clear(); chests.addAll(found); found.clear(); } }
    }

    // ------------------------------------------------------------ pictures and saving
    /** The icon of a card: a fitting thing, or the animal or spirit itself. */
    public int picture(Perk p) {
        if (p.way != Way.PET && p.way != Way.SPIRIT || p == MOTH) return g.gear.icon(p.thing()); Actor[] who = new Actor[1];
        return g.gear.picture("card " + p.name(), () -> { if (who[0] == null) { who[0] = p.way == Way.PET ? new Pet(g, p, 1) : spirit.make(p); who[0].yaw(.62 - .5); } Actor a = who[0]; if (a.person == null) return true; return Figure.ready(g.cast, a.fit(), a.person, a.worn); }, () -> {
            Actor a = who[0]; boolean man = a.person != null || p == MARROW; a.m.vx(a.m.vz(0)); a.m.ground(true); if (a.f != null) a.f.ready = 5; for (int i = 0; i < 24; i++) a.animate(.04); double[] lo = {1e9, 1e9, 1e9}, hi = {-1e9, -1e9, -1e9}; double sc = a.model.scale * a.scale();
            for (int i = 0; i < a.model.rig.size(); i++) { if (man && !a.model.rig.get(i).name.matches("head|chest|spine")) continue; for (double[] q : new double[][]{a.pose.wp[i], a.pose.tip(i, sc)}) for (int j = 0; j < 3; j++) { lo[j] = Math.min(lo[j], q[j]); hi[j] = Math.max(hi[j], q[j]); } }
            double tall = hi[1] - lo[1], wide = Math.hypot(hi[0] - lo[0], hi[2] - lo[2]), k = man ? .98 / tall : 1.12 / Math.max(tall * 1.12, wide * .92); a.miniature(new double[]{(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2 + (man ? tall * .06 : 0), (lo[2] + hi[2]) / 2}, k, Q.axis(-Math.cos(.62), 0, Math.sin(.62), .42));
        });
    }
    void draw() {
        spirit.draw(); for (double[] l : lines) { double k = l[8] / l[9]; g.beam(l[0], l[1], l[2], l[3], l[4], l[5], l[7], (int) l[6] & 0xffffff | (int) (220 * Math.max(0, k)) << 24, 5); }
        if (mothOn > 0) { double t = g.clock * 1.3, f = Math.abs(Math.sin(g.clock * 17)); for (int s = -1; s <= 1; s += 2) g.fx.flash(mothX + Math.cos(t) * s * .06 * f, mothY + .04 * f, mothZ - Math.sin(t) * s * .06 * f, .15, 0xd0ffe0a0, 4); g.fx.flash(mothX, mothY, mothZ, .5, 0x40ffd080, 2); }
        if (blades.isEmpty()) return; Gear.Look l = g.gear.tool(BLADE);
        for (double[] b : blades) g.gear.draw(l, b[0] - g.cam.x, b[1] - g.cam.y, b[2] - g.cam.z, Q.euler(0, -b[3], Math.PI / 2), .8, 0, -1, .8f);
    }
    private static final Items.Tool BLADE = new Items.Tool(Items.Type.SWORD, 3, 3, 0);
    /** Lets an animal leave; nobody goes on fighting it. */ private void send(Pet q) { g.mobs.remove(q); for (Mob o : g.mobs) if (o.target() == q) o.target(null); }
    void clear() { for (Pet p : pets.values()) send(p); pets.clear(); }

    public void write(DataOutput o) throws IOException { o.writeInt(slots.size() + box.size()); for (Perk p : slots) { o.writeUTF(p.name()); o.writeInt(n(p)); } for (Perk p : box) { o.writeUTF("-" + p.name()); o.writeInt(spare[p.ordinal()]); } o.writeUTF(art == null ? "" : art.name()); o.writeUTF(guardian == null ? "" : guardian.name()); o.writeInt(risen); o.writeInt(offer == null ? 0 : offer.length); if (offer != null) for (Perk p : offer) o.writeUTF(p.name()); }
    public void read(DataInput i) throws IOException { int k = i.readInt(); while (k-- > 0) { String s = i.readUTF(); boolean off = s.startsWith("-"); Perk p = named(off ? s.substring(1) : s); int c = i.readInt(); if (p != null && off) { box.add(p); spare[p.ordinal()] = Math.min(c, p.most); } else if (p != null) { slots.add(p); n[p.ordinal()] = Math.min(c, p.most); } } art = named(i.readUTF()); guardian = named(i.readUTF()); risen = i.readInt(); k = i.readInt(); ArrayList<Perk> l = new ArrayList<>(); while (k-- > 0) { Perk p = named(i.readUTF()); if (p != null) l.add(p); } if (!l.isEmpty()) offer = l.toArray(new Perk[0]); count(); }
    private static Perk named(String s) { for (Perk p : Perk.ALL) if (p.name().equals(s)) return p; return null; }
}
