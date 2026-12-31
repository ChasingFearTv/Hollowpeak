package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.combat.*;
import engine.gfx.Fx;
import java.util.*;

/**
 * The great monsters. Each one lives by a rule that can be learned: ogres can be fed, trolls turn to stone in the sun and
 * mend unless they burn, a minotaur can be lured into a wall, gargoyles are statues by day, wraiths fear light, a mimic is
 * a chest until it is opened, a spider's silk is torn by a dodge, a hive answers for each of its own, and a dragon sleeps
 * on its hoard until somebody is too loud or too greedy, and can be bought off with gold.
 */
public final class Fiend extends Mob {
    /** What a dragon breathes, by the land it lives in. */
    public enum Breath {
        EMBER(0xb24a30, 0xecc08a, 0xffff8a38, 2, "Cindermaw", "Old Ashenwing", "Scoria", "Emberthroat"), FROST(0xc4dcec, 0xf6faff, 0xffa8e4ff, 3, "Rimewing", "Hoarfang", "Mother Winter", "Glaive of the North"),
        STORM(0x4e5c90, 0xc4bce4, 0xffc8b0ff, 0, "Thunderjaw", "Galescale", "Stormcrown", "The Rolling Dark"), MIRE(0x4e7c40, 0xd4cc88, 0xffa8e050, 0, "Verdigrin", "Mosstooth", "Bitterbreath", "Old Fen");
        public final int scales, belly, fire, gem; final String[] names;
        Breath(int s, int b, int f, int g, String... n) { scales = s; belly = b; fire = f; gem = g; names = n; }
        static Breath of(double warmth, int biome, Random r) { return biome == Gen.MARSH || biome == 6 ? MIRE : warmth < -.35 ? FROST : warmth > .35 ? EMBER : r.nextInt(5) < 2 ? EMBER : r.nextBoolean() ? STORM : FROST; }
    }
    public static boolean is(Kind k) { return k.ordinal() >= Kind.OGRE.ordinal() && k != Kind.PAL; }

    /** Turned to stone: trolls in the sun, gargoyles by day. */ public boolean stone; /** Never turns to stone. */ public boolean hardy; /** Stands guard as a statue, day and night, until somebody gives it a reason. */ boolean watcher; /** Somebody's own shadow: does not fear the light. */ boolean shadow; private boolean raging;
    /** Asleep: dragons on their hoard, ogres by day. */ public boolean asleep;
    /** In the air, and how high it wants to be. */ public boolean aloft; private double cruise;
    /** A dragon's hoard, x, y and z of its bed, or null. */ public double[] bed;
    public Breath breath = Breath.EMBER; double skyCool = 14; private double fire = -1, fireCool = 5, sky = -1, scorch, roar, blowT, roll;
    private double calmFor, mendT, charge = -1, chargeCool = 3, cx, cz, spit = .5, brood = 5, warmT; private boolean bitten; private int skin1, skin2; private double grey;
    private final List<double[]> gifts = new ArrayList<>(); private int given;

    public Fiend(Game g, Kind k, double x, double y, double z) {
        super(g, k, x, y, z); int bio = g.world.biome(x, z); boolean snow = bio == 7 || bio == 9;
        switch (k) {
            case OGRE -> { scale(1.18 + rnd.nextDouble() * .16); size(1.5); tintA = pick(snow ? new int[]{0xc8c4b4, 0xb0b0ac} : new int[]{0xb49a68, 0xa88a5c, 0x9a9a68}); hold(new Items.Tool(Items.Type.HAMMER, rnd.nextInt(4) == 0 ? 14 : 0, 0, 0)); f.tempo = .66; }
            case TROLL -> { scale(1.12 + rnd.nextDouble() * .16); size(1.4); tintA = pick(snow ? new int[]{0xa8bcc4, 0x94a8b4} : new int[]{0x6e8c80, 0x7c8a5c, 0x5e7c84}); f.tempo = .86; }
            case BULL -> { scale(1.12 + rnd.nextDouble() * .08); size(1.3); int[][] c = {{0x8a5c3c, 0x3a2620}, {0x5c4038, 0x241a18}, {0xb8a48c, 0x5a4a40}}; int[] q = c[rnd.nextInt(3)]; tintA = q[0]; tintB = q[1]; hold(new Items.Tool(Items.Type.GREATAXE, 3, 3, 0)); f.tempo = .84; }
            case GARGOYLE -> { scale(1.0 + rnd.nextDouble() * .10); size(1.0); tintA = pick(0x9498a0, 0x8a8478, 0x7e8890); skyCool = 1 + rnd.nextDouble() * 3; }
            case WRAITH -> { scale(1.06 + rnd.nextDouble() * .08); tintA = pick(0x343850, 0x3c3044, 0x2c4048); tintB = 0x24283a; hold(new Items.Tool(rnd.nextInt(3) == 0 ? Items.Type.SCYTHE : Items.Type.GREATSWORD, 11, 7, 0)); f.tempo = .80; vis(.88); }
            case WEAVER -> { scale(.95 + rnd.nextDouble() * .35); int[][] c = snow ? new int[][]{{0xd8dce0, 0x7c94a8}} : bio == 6 || bio == Gen.MARSH ? new int[][]{{0x4a5c34, 0xe0c040}} : new int[][]{{0x4a3c38, 0xc84a30}, {0x3a3444, 0xb890e0}, {0x7a5c40, 0xe8d8a8}}; int[] q = c[rnd.nextInt(c.length)]; tintA = q[0]; tintB = q[1]; }
            case SKITTER, QUEEN -> { scale(k == Kind.QUEEN ? 1.25 : .95 + rnd.nextDouble() * .25); tintA = pick(0xc07a2c, 0xa8642c); tintB = 0xe8b850; }
            case DRAGON -> { scale(1.38); hue(Breath.of(g.warmth(x, z), bio, rnd)); role(Dungeon.BOSS); if (might() < 1) might(1.4); }
            case HOUND, LYNX -> scale(.94 + rnd.nextDouble() * .16);
            case BARROW -> { scale(1.0 + rnd.nextDouble() * .14); asleep = g.sky.day > .5; }
            case COLOSSUS -> { size(1.7); f.tempo = .58; f.weapon.thickness = .30; asleep = true; }
            case HAG -> { size(1.15); chargeCool = .8; f.tempo = .84; }
            case SEXTON -> { size(1.15); hold(new Items.Tool(rnd.nextInt(3) == 0 ? Items.Type.SCYTHE : Items.Type.SHOVEL, 2, 1, 0)); f.tempo = .8; }
            case GUTTER -> { scale(.94 + rnd.nextDouble() * .14); hold(rnd.nextInt(3) == 0 ? null : new Items.Tool(Items.Type.DAGGERS, rnd.nextInt(3), 0, 0)); f.tempo = 1.1; }
            case WAX -> { size(1.1); f.tempo = .66; }
            case SALT -> { size(1.2); f.tempo = .7; chargeCool = 1; }
            case DRAKE -> { size(1.15); skyCool = 1 + rnd.nextDouble() * 3; book = new Spell[]{Spell.FIREBALL}; }
            case MANTICORE -> { scale(.95 + rnd.nextDouble() * .12); skyCool = 2 + rnd.nextDouble() * 3; }
            case WIDOW, TOAD, BASILISK -> { scale(.94 + rnd.nextDouble() * .16); chargeCool = 1; }
            case HYDRA -> { if (might() < 1) might(1); }
            case MOON -> { scale(.95 + rnd.nextDouble() * .2); aloft = true; cruise = y + 1.5; chargeCool = 2; }
            case TOLLKEEPER -> { size(1.35); chargeCool = 1.2; hold(new Items.Tool(Items.Type.MACE, 2, 1, 0)); f.tempo = .74; }
            case LICH -> { size(1.2); hold(new Items.Tool(Items.Type.STAFF, 6, 3, 0)); f.tempo = .8; chant(); }
            default -> { }
        }
        if (f != null) { f.weapon.damage = k.dmg; f.maxStamina = f.stamina = 1000; } double gr = Kin.great(g.cast, k)*(.84+rnd.nextDouble()*.33); scale(scale() * gr); size(size() * gr); m.w(Kin.fits(k.w, k.w * scale(), .85)); m.h(Kin.fits(k.h, k.h * scale(), 2.75)); skin1 = tintA; skin2 = tintB;
        if (model.crawl != null || k == Kind.MIMIC) { c = new Crawler.State(); c.seed = rnd.nextDouble() * 50; } if (model.wings != null) wings = model.wings.copy();
    }
    /** What a lich knows by heart. */ private void chant() { book = new Spell[]{Spell.BOLT, Spell.CHAIN, Spell.BLINK, Spell.BOLT}; }
    private int pick(int... v) { return v[rnd.nextInt(v.length)]; }
    void hue(Breath b) { breath = b; tintA = skin1 = b.scales; tintB = skin2 = b.belly; name = b.names[rnd.nextInt(b.names.length)]; }
    @Override void settle(Dungeon d, Dungeon.Dweller w) {
        super.settle(d, w); skin1 = tintA; skin2 = tintB;
        if (kind == Kind.QUEEN) { max(hp(kind.hp * (1 + might() * .8))); scale(1.25 + might() * .1); m.w(kind.w * scale()); m.h(kind.h * scale()); }
        if (kind == Kind.LICH) { max(hp(kind.hp * (1.2 + might() * .9))); scale((1.04 + might() * .04) * Kin.great(g.cast, kind)); m.w(Kin.fits(kind.w, kind.w * scale(), .85)); m.h(Kin.fits(kind.h, kind.h * scale(), 2.75)); hold(Loot.weapon(rnd, Items.Type.STAFF, Rarity.at(2 + (might() > 1.4 ? 1 : 0)), 1 + might() * 2)); if (book.length < 2) chant(); }
        if (f != null) f.weapon.damage = kind.dmg * (1 + might() * .35);
    }
    /** Lies down on a hoard. */
    public void nest(double x, double y, double z, double strength) { bed = new double[]{x, y, z}; hx(x); hy(y); hz(z); asleep = true; might(strength); max(hp(kind.hp * (.8 + strength * .35))); }

    // ------------------------------------------------------------ light and dark
    /** Does the sun shine on it? */
    private boolean sunlit() { return g.sky.day > .45 && g.world.light(m.x(), m.y() + m.h() * .7, m.z())[0] > .72; }
    /** Brightness of lamps, torches and fire around it, 0 to 1. */
    private double lamps() { double[] l = g.world.light(m.x(), m.y() + 1, m.z()); double v = Math.max(l[1], l[2] * .8); if (dist(g.player.a) < 7 && g.player.lit()) v = Math.max(v, .8); return v; }

    @Override double weak(Blow b) {
        double k = super.weak(b); boolean fireB = b.gem == 2 || b.tool != null && Items.HEADS[b.tool.head].trait() == Materials.Trait.EMBER || b.tool != null && b.tool.head == Tree.CINDER, ice = b.gem == 3 || b.tool != null && Items.HEADS[b.tool.head].trait() == Materials.Trait.FROST || b.tool != null && b.tool.head == Tree.WINTER;
        switch (kind) {
            case TROLL -> { if (stone) k *= b.tool != null && b.tool.type == Items.Type.PICK ? 1.5 : .12; else if (fireB) k *= 1.5; }
            case GARGOYLE -> { if (stone) k *= b.tool != null && Materials.hit(b.tool.type) == Materials.Hit.BLUNT ? 1 : .4; }
            case WRAITH -> {
                boolean silver = b.tool != null && (Items.HEADS[b.tool.head].trait() == Materials.Trait.MOON || b.tool.head == 4 || Tree.last(b.tool.head)); double lit = lamps(); if (!b.magic && b.gem == 0 && !silver) { k *= .35; if (b.by == g.player.a && g.done.add("wraith")) g.toast("Plain steel passes through it. Use magic, a gem, gold or moonsilver, and fight beside a light"); }
                if (lit > .45) k *= 1.6;
            }
            case HOUND -> { if (b.tool != null && Materials.hit(b.tool.type) == Materials.Hit.BLUNT) k *= 1.35; }
            case LYNX -> { if (fireB) k *= 1.6; else if (ice) k *= .2; }
            case COLOSSUS -> { if (asleep) k *= 1.6; if (fireB || b.tool != null && b.tool.type == Items.Type.AXE) k *= 1.5; else if (b.tool != null && Materials.hit(b.tool.type) != Materials.Hit.CUT) k *= .7; }
            case SEXTON -> { if (b.tool != null && Materials.hit(b.tool.type) == Materials.Hit.BLUNT) k *= 1.35; }
            case HAG -> { if (fireB) k *= 1.6; }
            case WIDOW, BASILISK -> { if (b.tool != null) k *= Materials.hit(b.tool.type) == Materials.Hit.BLUNT ? 1.5 : .6; }
            case SALT -> { if (fireB) k *= 1.3; else if (ice) k *= .6; }
            case TOAD, HYDRA -> { if (fireB) k *= 1.4; }
            case DRAKE -> { if (fireB) k *= .2; else if (ice) k *= 1.6; if (aloft && b.bullet) k *= 1.4; }
            case MOON -> { if (fireB) k *= 1.8; if (asleep) k *= 1.6; }
            case WAX -> { if (fireB) k *= 1.7; else if (ice) k *= 1.3; else if (b.tool != null && Materials.hit(b.tool.type) != Materials.Hit.CUT) k *= .6; }
            case LICH -> { if (b.magic && b.gem == 0) k *= .55; if (lamps() > .55) k *= 1.3; }
            case SKITTER, QUEEN, MIMIC, WEAVER -> { if (fireB) k *= 1.4; }
            case DRAGON -> { if (breath == Breath.EMBER && fireB || breath == Breath.FROST && ice) k *= .15; if (breath == Breath.EMBER && ice || breath == Breath.FROST && fireB) k *= 1.45; if (asleep) k *= 2.2; }
            default -> { if (asleep) k *= 1.8; }
        }
        return k;
    }
    @Override public void provoked(Actor by) { if (tame != null) { super.provoked(by); return; } if (asleep) wake(); calmFor = 0; if (stone && kind == Kind.GARGOYLE) stone = false; if (!stone) super.provoked(by); if (kind == Kind.SKITTER || kind == Kind.QUEEN) for (Mob o : g.mobs) if ((o.kind == Kind.SKITTER || o.kind == Kind.QUEEN) && o.target() == null && o.dist(this) < 26) o.target(by); }
    /** Falls out of whatever it was doing. */ void settleDown() { if (aloft) land(); aloft = false; fire = sky = charge = -1; roar = 0; asleep = false; }
    /** Belongs to somebody now: no hoard, no post, no fear of daylight. */ void gentle() { settleDown(); stone = watcher = shadow = false; hardy = true; bed = null; calmFor = 0; peak = null; }
    @Override void asleepNow(boolean on) { asleep = on; if (!on && kind == Kind.MOON) aloft = true; }
    int coat(int i) { return i == 0 ? skin1 : skin2; } void coat(int a, int b) { tintA = skin1 = a; tintB = skin2 = b; } void like(Fiend b) { breath = b.breath; coat(b.skin1, b.skin2); }
    @Override public Mob kin(Kin.One o) { super.kin(o); asleep = false; skin1 = skin2 = 0xffffff; c = model.crawl == null ? null : new Crawler.State(); wings = model.wings == null ? null : model.wings.copy(); return this; }
    /** Opens its eyes. */
    public void wake() {
        if (!asleep) return; asleep = false; target(g.player.a); last(g.player.a); if (kind != Kind.DRAGON) { g.noticed(this); if (kind == Kind.COLOSSUS) { roar = 1.4; g.shake(.5); g.fx.burst(Fx.CHUNK, 40, m.x(), m.y() + 1, m.z(), 1, 4, .09, 1, 0xff6a5438, 0, 10); g.sound.at("crumble", m.x(), m.y() + 1, m.z(), 1, .7); } return; }
        roar = 1.7; g.sound.at("dragon", m.x(), m.y() + 2, m.z(), 1, 1); g.shake(.8); g.hud.banner(name, "The master of this mountain is awake"); fireCool = 3; skyCool = 11;
    }
    /** Leaves everybody alone for a while. */ void calm(double sec) { calmFor = sec; target(last(null)); }
    /** A watcher has seen enough. */ void rouse() { watcher = false; stone = false; calmFor = 0; target(last(g.player.a)); hardy = true; g.fx.burst(Fx.CHUNK, 24, m.x(), m.y() + m.h() * .6, m.z(), m.w(), 3, .07, .8, 0xff9a968e, 0, 10); g.sound.at("crumble", m.x(), m.y() + 1, m.z(), .8, 1.1); }
    /** Neither stone nor at peace, see foe. */ boolean hostile() { return !stone && calmFor <= 0; }
    @Override public boolean foe() { return tame == null && kind.foe() && !stone && calmFor <= 0 && (kind != Kind.WAX || last() != null || target() != null); }
    /** What it does to whom it has hit. */
    void harmed(Actor o, double d) {
        switch (kind) {
            case HAG -> o.venom(this,4);
            case SEXTON -> { hp(Math.min(max(), hp() + d * 2)); g.fx.add(Fx.STAR, o.m.x(), o.m.y() + 1, o.m.z(), (m.x() - o.m.x()) * 1.5, .5, (m.z() - o.m.z()) * 1.5, .2, .7, 0xff9ae0c0, 5, 0, 0); }
            case WAX, DRAKE -> o.burning(Math.max(o.burning(), 2));
            case TOAD, HYDRA -> o.venom(this,4);
            case MANTICORE -> { if (q.kind == 2) o.venom(this,7); }
            case WIDOW -> o.bleeding(Math.max(o.bleeding(), 4));
            case SALT -> o.frozen(Math.max(o.frozen(), 1));
            case GUTTER -> { if (o != g.player.a || stolen > 0) return; int n = Math.min(g.player.bag.count(Items.PESO), 4 + rnd.nextInt(18)); if (n <= 0) return; g.player.bag.take(Items.PESO, n); purse = purse() + n; stolen = n; flee(14); tx(m.x() * 2 - o.m.x()); tz(m.z() * 2 - o.m.z()); target(null); g.toast("The gutterkin has " + n + " of your pesoGems, and runs"); g.sound.at("coin", m.x(), m.y() + 1, m.z(), .9, 1.3); }
            default -> { }
        }
    }
    private int stolen;
    /** Something grabs whoever still stands there a moment later. */
    private void snare(Actor o, double wait, int color, double hurts) {
        double x = o.m.x(), y = o.m.y(), z = o.m.z(); g.sound.at("creak", x, y, z, .8, .8); for (int i = 0; i < 26; i++) { double a = i * .2417; g.fx.add(Fx.CHUNK, x + Math.sin(a) * 1.1, y + .05, z + Math.cos(a) * 1.1, 0, 1.2 + rnd.nextDouble(), 0, .06, wait, color, 0, 5, .5); }
        g.later(wait, () -> { if (dead() || stun() > 0 || o==g.player.a && !canAttackHero()) return; g.sound.at("crumble", x, y, z, .7, 1.4); for (int i = 0; i < 24; i++) { double a = rnd.nextDouble() * 6.283, l = Math.sqrt(rnd.nextDouble()) * 1.1; g.fx.add(Fx.CHUNK, x + Math.sin(a) * l, y + .1, z + Math.cos(a) * l, 0, 3 + rnd.nextDouble() * 3, 0, .08, .8, color, 0, 10, .5); } if (Math.hypot(o.m.x() - x, o.m.z() - z) < 1.3 && Math.abs(o.m.y() - y) < 1 && !o.dead() && (o.f == null || o.f.safe <= 0)) { Blow b = new Blow(); b.by = this; b.magic = true; b.damage = hurts * force(); b.dy = .5; b.push = 0; o.take(b); o.webbed(Math.max(o.webbed(), 1.2)); } });
    }

    // ------------------------------------------------------------ what it thinks a few times a second
    @Override void mind() {
        Actor p = g.player.a;
        if (kind == Kind.TROLL || kind == Kind.GARGOYLE) {
            boolean still = kind == Kind.TROLL ? sunlit() : (watcher || g.sky.day > .45 && den == null) && last() == null;
            if (hardy) still = false; if (still && !stone) { stone = true; target(null); last(null); g.sound.at("rock", m.x(), m.y() + 1, m.z(), .9, 1.2); g.fx.burst(Fx.PUFF, 12, m.x(), m.y() + m.h() * .5, m.z(), m.w(), .8, .5, .9, 0x90a8a49c, 0, 0); if (kind == Kind.TROLL && dist(p) < 40 && g.done.add("trollstone")) g.toast("Sunlight turns trolls to stone. It will wake when the sun is gone"); }
            else if (!still && stone) { stone = false; g.fx.burst(Fx.CHUNK, 24, m.x(), m.y() + m.h() * .6, m.z(), m.w(), 3, .07, .8, 0xff9a968e, 0, 10); g.sound.at("crumble", m.x(), m.y() + 1, m.z(), .8, 1.2); }
            if (stone) { target(null); return; }
        }
        if (calmFor > 0) { target(null); return; }
        if (kind == Kind.OGRE || kind == Kind.DRAGON) { if (gift(p)) return; }
        if (wish() > 0 && paid(p)) return;
        if (kind == Kind.COLOSSUS) { if (asleep) { target(last(null)); if (dist(p) < 14 && g.done.add("colossus")) g.toast("Something enormous sleeps among the roots. It wakes when a tree falls"); return; } if (target() == null && last() == null && age() > 40 && hurtBy() > 40) { asleep = true; hp(max()); return; } }
        if (kind == Kind.BARROW && last() == null && target() == null && den == null) { asleep = g.sky.day > .5; if (asleep) { if (!g.peaceful && !p.dead() && !g.player.crouch && dist(p) < (Math.hypot(p.m.vx(), p.m.vz()) > 5 ? 8 : 3.5)) wake(); return; } }
        if (kind == Kind.OGRE && last() == null && target() == null && (asleep || g.sky.day > .5) && den == null) {
            asleep = g.sky.day > .4; if (asleep) { boolean loud = !g.player.crouch && dist(p) < (Math.hypot(p.m.vx(), p.m.vz()) > 5 ? 9 : 4.5); if (loud && !g.peaceful && !p.dead()) wake(); return; }
        }
        if (kind == Kind.DRAGON && asleep) {
            double d = dist(p), v = Math.hypot(p.m.vx(), p.m.vz()); boolean loud = !p.dead() && !g.peaceful && !g.player.perks.hidden() && (d < (g.player.crouch ? 2.6 : v > 5 ? 17 : v > 1 ? 9 : 4)); if (loud) roll += .3; else roll = Math.max(0, roll - .1);
            if (d < 34 && g.done.add("dragon")) g.toast("It is asleep. Walk softly, or bring gold: dragons can be bought"); if (roll > (g.player.crouch ? 2.4 : 1.1)) wake(); return;
        }
        if (kind == Kind.MOON) { boolean day = g.sky.day > .5 && den == null && last() == null && target() == null; if (day != asleep) { asleep = day; aloft = !day; if (!day && m.ground()) m.vy(3); } if (asleep) return; }
        if (kind == Kind.WRAITH && !shadow && (sunlit() || g.sky.day > .5 && den == null && g.world.light(m.x(), m.y() + 1, m.z())[0] > .5)) { warmT += .4; if (warmT > 4) { fade(); return; } }
        if (kind == Kind.DRAGON && target() != null && (target().dead() || Math.hypot(target().m.x() - hx(), target().m.z() - hz()) > 95)) { target(null); last(null); }
        super.mind();
        if (kind == Kind.DRAGON && target() == null && !aloft && bed != null && Math.hypot(m.x() - hx(), m.z() - hz()) < 2.5) { asleep = true; roll = 0; hp(max()); }
    }
    /** A tree has fallen near a sleeper of the woods. */ public void felled() { if (kind == Kind.COLOSSUS && asleep && !g.peaceful) { wake(); g.toast("The forest noticed. Something gets up between the roots"); } }
    /** What buys peace with it, and how many: a grave hound wants a bone, a tollkeeper its toll. 0 for nothing. */
    private int wish() { return switch (kind) { case HOUND -> Items.BONES; case TOLLKEEPER -> Items.PESO; case HAG -> Items.SHROOM; case GUTTER -> Items.BREAD; case WIDOW -> Items.IRON_BAR; case SALT -> Items.STEW; case TOAD -> Items.CHITIN; default -> 0; }; }
    private boolean paid(Actor p) {
        int want = wish(), many = kind == Kind.TOLLKEEPER ? 10 : kind == Kind.HAG ? 3 : 1;
        for (Game.Drop d : g.drops) {
            if (d.s.id != want || d.s.n < many) continue; double q = Math.hypot(d.x() - m.x(), d.z() - m.z()) + Math.abs(d.y() - m.y()); if (q > 12) continue; target(null); last(null); goal(q); pause(0); tx(d.x()); tz(d.z()); if (q > 1.4 + m.w()) return true;
            if (want == Items.PESO || (d.s.n -= many) <= 0) g.drops.remove(d); g.sound.at(want == Items.PESO ? "coin" : "eat", m.x(), m.y() + .6, m.z(), .9, .8); if (kind == Kind.TOLLKEEPER) g.sound.at("bell", m.x(), m.y() + 2, m.z(), .7, 1.2);
            calmFor = 600; g.fx.burst(Fx.STAR, 12, m.x(), m.y() + m.h() * .8, m.z(), .3, 1.2, .14, .8, 0xffffe0a0, 4, 0); if (dist(p) < 30) { g.toast(switch (kind) { case HOUND -> "The hound takes the bone and lies down. Somebody taught it that, long ago"; case HAG -> "The hag sniffs at the mushrooms, and hands you something in return"; case GUTTER -> stolen > 0 ? "The gutterkin gives back what it took, more or less" : "The gutterkin eats, and looks away while you pass"; case WIDOW -> "The widow turns the bar over, and works it into a leg. It has what it came for"; case SALT -> "The sailor holds the bowl in both hands, and sits down facing the sea"; case TOAD -> "The toad swallows, blinks, and is content with the world"; default -> "The tollkeeper counts, and steps aside. The road is open"; }); g.player.growth.gain(kind == Kind.TOLLKEEPER ? 25 : 12); }
            if (kind == Kind.HAG) g.drop(new Items.Stack(Brew.ALL[rnd.nextInt(Brew.ALL.length)].item(), 1), m.x() + Math.sin(yaw()), m.y() + 1, m.z() + Math.cos(yaw()), 0, 2, 0); if (kind == Kind.GUTTER && stolen > 0) { g.drop(new Items.Stack(Items.PESO, Math.max(1, stolen * 3 / 4)), m.x(), m.y() + 1, m.z(), 0, 2, 0); purse = Math.max(0, purse() - stolen); stolen = 0; } return true;
        }
        return false;
    }
    /** Calls the dead of this place out of the ground. */
    private void raise(int most) { if(g.sky.day>=.3)return; int n = 0; for (Mob o : g.mobs) if (o.kind == Kind.BONELING && !o.dead() && o.dist(this) < 26) n++; for (int i = 0; i < 2 && n < most; i++, n++) { double a = yaw() + (i - .5) * 2.2, x = m.x() + Math.sin(a) * 2.4, z = m.z() + Math.cos(a) * 2.4, y = g.world.floor(x, m.y() + 1.5, z); if (y < 0 || Math.abs(y - m.y()) > 3) continue; Mob s = new Mob(g, Kind.BONELING, x, y + .05, z); if (!s.m.free(x, y + .3, z)) continue; s.emerging(1);s.target(target()); s.called(true); g.mobs.add(s); g.fx.burst(Fx.CHUNK, 18, x, y + .2, z, .25, 3, .07, .8, 0xff6a5a48, 0, 9); g.fx.burst(Fx.STAR, 12, x, y + .8, z, .3, 1.4, .16, .8, 0xffb89aff, 4, 0); } }
    /** Goes up like smoke, and leaves nothing. */
    private void fade() { for (int i = 0; i < 30; i++) g.fx.add(Fx.STAR, m.x() + rnd.nextGaussian() * .4, m.y() + rnd.nextDouble() * 1.8, m.z() + rnd.nextGaussian() * .4, 0, 1.4, 0, .16, 1.2, 0xff9adcff, 4, -.4, 1); g.sound.at("wraith", m.x(), m.y() + 1, m.z(), .6, 1.5); m.y(-500); dead(true); dieAge(rest() + 3); }
    /** Ogres take meat, dragons take gold. */
    private boolean gift(Actor p) {
        Game.Drop best = null; double b = 13;
        for (Game.Drop d : g.drops) { int id = d.s.id; boolean want = kind == Kind.OGRE ? Meat.raw(id) || Meat.roasted(id) || id == Items.STEW || id == Items.PIE : id == Items.PESO && d.s.n >= 20 || id == Items.GOLD_BAR || id == Items.DIAMOND_GEM || id == Items.RUBY_GEM || id == M_GOLD || id == M_DIAMOND; if (!want) continue; double q = Math.hypot(d.x() - m.x(), d.z() - m.z()) + Math.abs(d.y() - m.y()); if (q < b) { b = q; best = d; } }
        if (best == null) return false; if (kind == Kind.OGRE) { asleep = false; target(null); last(null); goal(b); pause(0); tx(best.x()); tz(best.z()); if (b > 1.5 + m.w()) return true; g.sound.at("eat", m.x(), m.y() + 1.5, m.z(), 1, .5); if (--best.s.n <= 0) g.drops.remove(best); if (++given >= 2) { calmFor = 420; given = 0; if (dist(p) < 30) { g.toast("The ogre pats its belly. It has nothing against you any more"); g.player.growth.gain(12); } } return true; }
        if (aloft || fire >= 0) return false; int id = best.s.id; given += id == Items.PESO ? best.s.n : id == M_DIAMOND ? 900 : id == Items.DIAMOND_GEM ? 150 * best.s.n : id == M_GOLD ? 400 : id == Items.GOLD_BAR ? 60 * best.s.n : 70 * best.s.n; g.drops.remove(best); g.fx.burst(Fx.STAR, 18, best.x(), best.y() + .3, best.z(), .3, 2, .2, .7, 0xffffe08a, 5, 0); g.sound.at("coin", best.x(), best.y(), best.z(), .8, .7);
        if (given < 500) { if (dist(p) < 30) g.toast(name + " looks at the gold, and waits for more (" + given + " of 500)"); return true; }
        given = 0; calmFor = 1200; target(null); last(null); asleep = false; if (dist(p) < 40) { g.toast(name + " accepts your tribute and lays a scale before you"); g.drop(new Items.Stack(Items.DRAGONSCALE, 2 + rnd.nextInt(3)), m.x() + Math.sin(yaw()) * 2, m.y() + 1, m.z() + Math.cos(yaw()) * 2, 0, 3, 0); g.sound.at("dragon", m.x(), m.y() + 2, m.z(), .6, .8); g.goal("tribute"); g.player.growth.gain(120); } return true;
    }

    @Override public void update(double dt) {
        if (dead()) return; calmFor -= dt; fireCool -= dt; skyCool -= dt; chargeCool -= dt; spit -= dt; brood -= dt; roar -= dt; c(dt);
        if (kind == Kind.TROLL && !stone && burning() <= 0) { mendT -= dt; if (mendT <= 0) { mendT = .5; if (hp() < max() && hurtBy() > 1) { hp(Math.min(max(), hp() + max() * .025)); g.fx.add(Fx.STAR, m.x() + rnd.nextGaussian() * m.w(), m.y() + rnd.nextDouble() * m.h(), m.z() + rnd.nextGaussian() * m.w(), 0, .8, 0, .12, .8, 0xff8af070, 3, -.3, 1); } } } else mendT = 4;
        if (kind == Kind.SALT && m.wet() > .5 && hp() < max() && hurtBy() > 2) hp(Math.min(max(), hp() + max() * .03 * dt));
        if (kind == Kind.HYDRA) heads(dt); if (kind == Kind.BASILISK) stare(dt); if (tongue > 0) lash(dt);
        if (kind == Kind.MOON && g.sky.day < .5) { g.light(m.x(), m.y() + .6 * m.h(), m.z(), .35, .5, .45, 6); if (rnd.nextDouble() < dt * 5) g.fx.add(Fx.STAR, m.x() + rnd.nextGaussian() * .5, m.y() + rnd.nextDouble() * m.h(), m.z() + rnd.nextGaussian() * .5, 0, -.25, 0, .07, 1.4, 0xffc8f0d8, 4, 0, .5); if (hp() < max() && target() == null) hp(Math.min(max(), hp() + max() * .01 * dt)); }
        if (kind == Kind.WAX) { double y = m.y() + m.h() * .97; g.light(m.x(), y, m.z(), 2.6, 1.7, .7, 11); if (rnd.nextDouble() < dt * 20) g.fx.add(Fx.SPARK, m.x() + rnd.nextGaussian() * .02, y, m.z() + rnd.nextGaussian() * .02, 0, .5, 0, .06, .3, 0xffffb050, 6, -1, 0); if (burning() > 0 && rnd.nextDouble() < dt * 10) g.fx.add(Fx.CHUNK, m.x() + rnd.nextGaussian() * .2, m.y() + 1, m.z() + rnd.nextGaussian() * .2, 0, 0, 0, .05, .6, 0xfff0d890, 0, 8, 0); }
        if (kind == Kind.WRAITH && rnd.nextDouble() < dt * 12) g.fx.add(g.fx.or("Shadow", Fx.PUFF), m.x() + rnd.nextGaussian() * .3, m.y() + .15 + rnd.nextDouble() * .3, m.z() + rnd.nextGaussian() * .3, 0, .15, 0, .35, 1.2, 0x50404a70, 0, -.05, 0);
        grey += ((stone ? 1 : 0) - grey) * Math.min(1, dt * 3); tintA = mix(skin1, 0x9a9a94, grey) | (grey > .3 ? 0xfd000000 : 0); tintB = mix(skin2, 0x8a8a86, grey) | (grey > .3 ? 0xfd000000 : 0);
        if (asleep) { if (rnd.nextDouble() < dt * .7) g.fx.add(g.fx.or("Sleep", Fx.PUFF), m.x() + Math.sin(yaw()) * m.w() * 1.6, m.y() + .4, m.z() + Math.cos(yaw()) * m.w() * 1.6, 0, .4, 0, .25, 1.4, 0x60e0e0e0, 0, -.1, 0); }
        super.update(dt);
        if (kind == Kind.DRAGON) { flames(dt); }
        if (kind == Kind.QUEEN && target() != null && !dead()) lay();
    }
    private void c(double dt) { if (c == null) return; if (c.attack >= 0) { c.attack += dt; if (c.attack > .95) c.attack = -1; } if (c.hurt >= 0) { c.hurt += dt; if (c.hurt > .35) c.hurt = -1; } if (hurtBy() < dt * 1.5) c.hurt = 0; double want = target() != null && dist(target()) < 7 && c.attack < 0 && cool() > .4 ? 1 : 0; c.rear += ((kind == Kind.WEAVER || kind == Kind.WIDOW ? want * .8 : want * .3) - c.rear) * Math.min(1, dt * 5); if (target() != null) { double a = wrap(yawTo(target().m.x(), target().m.z()) - yaw()); c.look += (Math.max(-1, Math.min(1, a)) - c.look) * Math.min(1, dt * 6); } }
    private static int mix(int a, int b, double t) { int r = 0; for (int s = 0; s < 24; s += 8) r |= (int) ((a >> s & 255) * (1 - t) + (b >> s & 255) * t) << s; return r; }

    // ------------------------------------------------------------ where it goes
    @Override double[] intent(double dt, double run) {
        double[] still = {0, 0, Double.NaN}; if (stone || asleep || roar > 0) { if (roar > 0 && target() != null) still[2] = yawTo(target().m.x(), target().m.z()); return still; }
        if (target() == null && kind == Kind.DRAGON) { if (aloft && sky < 0) { cruise = floor() ; if (m.y() - floor() < .6) land(); } if (bed != null) { double dx = hx() - m.x(), dz = hz() - m.z(), d = Math.hypot(dx, dz); if (d < 1.5) return still; return new double[]{dx / d * kind.walk * 2, dz / d * kind.walk * 2, Double.NaN}; } return still; }
        return super.intent(dt, run);
    }
    private double floor() { double f = g.world.floor(m.x(), m.y() + 1, m.z()); return f < 0 ? m.y() : f; }
    private void land() { aloft = false; sky = -1; skyCool = 13 + rnd.nextDouble() * 8; g.shake(.5 * Math.max(0, 1 - dist(g.player.a) / 40)); g.sound.at("bigswing", m.x(), m.y(), m.z(), 1, .5); g.fx.burst(Fx.PUFF, 22, m.x(), m.y() + .2, m.z(), 1.4, 4, .7, .9, 0x90d8ccb0, 0, -.2); }

    @Override double[] fight(double dt, double run) {
        Actor o = target(); double dx = o.m.x() - m.x(), dz = o.m.z() - m.z(), d = Math.hypot(dx, dz) + 1e-6, ux = dx / d, uz = dz / d, face = Math.atan2(dx, dz), gap = d - o.m.w() - m.w(); double[] r = {0, 0, face};
        switch (kind) {
            case BULL -> { if (rush(dt, r, o, d, ux, uz, gap, run)) return r; }
            case WRAITH -> { if (gap < 2.2 && o == g.player.a && rnd.nextDouble() < dt * 1.2) { g.player.mana = Math.max(0, g.player.mana - 4); g.fx.add(Fx.STAR, o.m.x(), o.m.y() + 1, o.m.z(), -ux * 2, .5, -uz * 2, .16, .7, 0xff70a8ff, 5, 0, 0); } if (lamps() > .55) run *= .6; }
            case BARROW -> { if (rush(dt, r, o, d, ux, uz, gap, run)) return r; }
            case COLOSSUS -> { if (chargeCool < 0 && gap < 5 && f.attack == null && stun() <= 0) { chargeCool = 7 + rnd.nextDouble() * 3; f.press(2); g.sound.at("creak", m.x(), m.y() + 2, m.z(), 1, .5); g.later(.75, () -> { if (dead() || stun() > 0) return; g.shake(.7); g.sound.at("crumble", m.x(), m.y(), m.z(), 1, .6); for (int i = 0; i < 40; i++) { double a = i * .157, l = 1.5 + rnd.nextDouble() * 4; g.fx.add(Fx.CHUNK, m.x() + Math.sin(a) * l, m.y() + .1, m.z() + Math.cos(a) * l, 0, 3 + rnd.nextDouble() * 3, 0, .10, .9, 0xff6a5438, 0, 10, .5); } if (target() != null && dist(target()) < 6.2 && target().m.y() - m.y() < 1.2 && (target().f == null || target().f.safe <= 0)) { double l = Math.hypot(target().m.x() - m.x(), target().m.z() - m.z()) + 1e-6; bump(target(), (target().m.x() - m.x()) / l, (target().m.z() - m.z()) / l, 4); target().webbed(Math.max(target().webbed(), 1.1)); } }); return r; } }
            case GUTTER -> { if (gap < .8 && o == g.player.a && stolen == 0 && stun() <= 0 && rnd.nextDouble() < dt * .7) harmed(o, 0); }
            case HAG -> { if (chargeCool < 0 && gap > .4 && gap < 13 && stun() <= 0 && f.attack == null && sees(o, 16)) { chargeCool = 5 + rnd.nextDouble() * 4; f.play("cast", Style.CASTUP, Motion.ALL, 1); snare(o, .8, 0xff4a6a30, 3); return r; } }
            case SEXTON -> { if (chargeCool < 0 && gap > 1 && gap < 9 && stun() <= 0 && f.attack == null && sees(o, 14)) { chargeCool = 8 + rnd.nextDouble() * 4; f.press(2); snare(o, .7, 0xff5a4a3a, 2); return r; } }
            case TOLLKEEPER -> { if (chargeCool < 0 && gap < 14 && f.attack == null && stun() <= 0) { chargeCool = 16 + rnd.nextDouble() * 6; g.sound.at("bell", m.x(), m.y() + 2, m.z(), 1, .7); g.shake(.2); for (int i = 0; i < 28; i++) { double a = i * .2244; g.fx.add(Fx.STAR, m.x(), m.y() + m.h() * .9, m.z(), Math.sin(a) * 6, 0, Math.cos(a) * 6, .2, .8, 0xffffb860, 4, 0, 0); } if (o == g.player.a && g.done.add("toll")) g.toast("It asks for a toll. Throw down 10 pesoGems, or fight"); raise(3); } }
            case LICH -> { if (brood < 0 && hp() < max() * .8) { brood = 15 + rnd.nextDouble() * 6; f.play("cast", Style.CASTUP, Motion.ALL, 1); g.sound.at("wraith", m.x(), m.y() + 1.5, m.z(), 1, .6); g.later(.6, () -> { if (!dead()) raise(4); }); return r; } double w = d < 5 ? -run * .8 : d > 12 ? run * .8 : 0, st = d < 14 ? kind.walk * side() : 0; if (gap > 1.6) { double[] c = super.fight(dt, run); if (d < 14) { c[0] = ux * w + uz * st; c[1] = uz * w - ux * st; } return c; } }
            case GARGOYLE, DRAKE, MANTICORE -> { return swoop(dt, r, o, d, ux, uz, gap, run); }
            case SALT -> { if (chargeCool < 0 && gap > 2.2 && gap < 9 && stun() <= 0 && f.attack == null && sees(o, 12)) { chargeCool = 6 + rnd.nextDouble() * 4; f.press(2); g.sound.at("clang", m.x(), m.y() + 1, m.z(), .8, .6); reel(o, .55, 0xff8a9a98, 1.0); return r; } }
            case TOAD -> { if (tongue > 0) return r; if (chargeCool < 0 && gap > 1.4 && gap < 7.5 && m.ground() && stun() <= 0 && sees(o, 10)) { chargeCool = 5 + rnd.nextDouble() * 3; q.kind = 0; q.attack = 0; g.sound.at("blob", m.x(), m.y() + .6, m.z(), 1, .5); reel(o, .30, 0xffd86a7a, .8); return r; } if (m.ground() && gap > 3 && cool() > -.5 && rnd.nextDouble() < dt * 2.5) { m.vy(5.6); m.vx(ux * run * 1.3); m.vz(uz * run * 1.3); m.ground(false); } }
            case HYDRA -> { bites(dt, o, ux, uz, face, gap); }
            case MOON -> { return flutter(dt, r, o, d, ux, uz, gap, run); }
            case WEAVER, WIDOW, SKITTER, QUEEN, MIMIC -> { return crawl(dt, r, o, d, ux, uz, face, gap, run); }
            case DRAGON -> { return rage(dt, r, o, d, ux, uz, face, gap, run); }
            default -> { }
        }
        return super.fight(dt, run);
    }
    /** A minotaur lowers its head and runs in a straight line. If it hits a wall, it needs a moment. */
    private boolean rush(double dt, double[] r, Actor o, double d, double ux, double uz, double gap, double run) {
        if (charge < 0) { if (chargeCool > 0 || gap < 4 || gap > 17 || f != null && f.attack != null || q != null && q.attack >= 0 || stun() > 0 || !sees(o, 20)) return false; charge = 0; bitten = false; g.sound.at(kind == Kind.BARROW ? "boar" : "bull", m.x(), m.y() + 1.6, m.z(), 1, .8); return true; }
        charge += dt; if (charge < .75) { cx = ux; cz = uz; if (rnd.nextDouble() < dt * 14) g.fx.burst(Fx.PUFF, 2, m.x() - ux * .3, m.y() + .1, m.z() - uz * .3, .1, 1, .3, .5, 0x90c8b898, 0, 0); return true; }
        r[0] = cx * run * 1.75; r[1] = cz * run * 1.75; r[2] = Math.atan2(cx, cz); if (!bitten && gap < .55 && Math.abs(o.m.y() - m.y()) < 1.8) { bitten = true; bump(o, cx, cz, 11); }
        if (rnd.nextDouble() < dt * 20) g.fx.burst(Fx.PUFF, 1, m.x(), m.y() + .1, m.z(), .2, .8, .35, .5, 0x80c8b898, 0, 0);
        boolean hit = charge > .95 && m.wall() && Math.hypot(m.vx(), m.vz()) < run * .7; if (hit) { stagger(2.6); g.shake(.5); g.sound.at("crumble", m.x(), m.y() + 1, m.z(), 1, 1); g.fx.burst(Fx.CHUNK, 26, m.x() + cx, m.y() + 1.4, m.z() + cz, .4, 4, .08, .8, 0xff9a968e, 0, 10); if (dist(g.player.a) < 20) g.hud.word("It is stunned"); }
        if (hit || charge > 2.6 || bitten && charge > 1.6) { charge = -1; chargeCool = 5 + rnd.nextDouble() * 3; } return true;
    }
    /** Gargoyles drop on people from the air, strike, and climb again. */
    private double[] swoop(double dt, double[] r, Actor o, double d, double ux, double uz, double gap, double run) {
        if (!aloft && skyCool < 0 && (gap > 3 || skyCool < -3) && (f != null ? f.attack == null : q.attack < 0)) { aloft = true; sky = 2.2 + rnd.nextDouble() * 1.6; m.vy(6); g.sound.at("flap", m.x(), m.y() + 1, m.z(), .8, 1); }
        if (aloft) { sky -= dt; if (sky > 0) { cruise = o.m.y() + 5.5; double k = gap > 5 ? run * 1.1 : run * .5; r[0] = (ux + uz * .8 * side()) * k; r[1] = (uz - ux * .8 * side()) * k; return r; } cruise = o.m.y() + .4; r[0] = ux * run * 1.7; r[1] = uz * run * 1.7; if (gap < 1 && Math.abs(m.y() - o.m.y()) < 1.8) { aloft = false; skyCool = 5 + rnd.nextDouble() * 5; bump(o, ux, uz, 6); } else if (sky < -2.5) { aloft = false; skyCool = 4; } return r; }
        return super.fight(dt, run);
    }
    // ------------------------------------------------------------ chains, tongues, looks, heads and dust
    private double tongue; private Actor caught; private int ropeColor;
    /** Something long shoots out and pulls whoever does not step aside. */
    private void reel(Actor o, double wait, int color, double wide) {
        g.later(wait, () -> { if (dead() || stun() > 0 || o.dead() || !o.reachableFrom(this)) return; double x = Math.sin(yaw()), z = Math.cos(yaw()), dx = o.m.x() - m.x(), dz = o.m.z() - m.z(), on = dx * x + dz * z, off = Math.abs(dx * z - dz * x); ropeColor = color; tongue = .45; caught = null; g.sound.at("whip", m.x(), m.y() + 1, m.z(), .8, .9); if (on < 0 || on > 10 || off > wide || Math.abs(o.m.y() - m.y()) > 2.5) return; if (o.f != null && o.f.safe > 0) { g.dodged(o, this); return; } caught = o; bump(o, -x, -z, 0); if (kind == Kind.TOAD) o.webbed(Math.max(o.webbed(), .5)); });
    }
    private void lash(double dt) {
        tongue -= dt; double y = m.y() + m.h() * .7, far = caught != null ? Math.hypot(caught.m.x() - m.x(), caught.m.z() - m.z()) : 6 * Math.sin(Math.max(0, tongue) / .45 * Math.PI), a = caught != null ? yawTo(caught.m.x(), caught.m.z()) : yaw(), ty = caught != null ? caught.m.y() + 1 : y;
        for (int i = 1; i < 14; i++) { double k = i / 13.0; g.fx.add(Fx.CHUNK, m.x() + Math.sin(a) * far * k, y + (ty - y) * k, m.z() + Math.cos(a) * far * k, 0, 0, 0, .07, .06, ropeColor, 0, 0, 0); }
        if (caught != null) { if (far < 1 + m.w() + caught.m.w() || caught.dead()) { caught = null; return; } double k = Math.min(1, dt * 9); caught.m.vx(caught.m.vx() + (-Math.sin(a) * 9 - caught.m.vx()) * k); caught.m.vz(caught.m.vz() + (-Math.cos(a) * 9 - caught.m.vz()) * k); }
    }
    private double gaze;
    /** Whoever looks a basilisk in the eye grows stiff; its own reflection does the same to it. */
    private void stare(double dt) {
        Actor p = g.player.a; if (target() != p || !canAttackHero() || asleep || p.dead() || stun() > 0 || dist(p) > 13 || Math.cos(wrap(yawTo(p.m.x(), p.m.z()) - yaw())) < .7 || !sees(p, 13)) { gaze = Math.max(0, gaze - dt); return; }
        double[] e = {m.x(), m.y() + m.h() * .75, m.z()}; boolean shield = p.f.guard && p.f.shield && Math.cos(wrap(p.yawTo(m.x(), m.z()) - p.yaw())) > .5; if (shield) { gaze += dt * 1.2; if (gaze > 1) { gaze = -4; stagger(3.2); g.fx.burst(Fx.STAR, 20, e[0], e[1], e[2], .3, 2, .14, .8, 0xffa8ffe0, 5, 0); g.hud.word("It sees itself"); } return; }
        double a = g.player.yaw, c = Math.cos(wrap(Math.atan2(m.x() - p.m.x(), p.m.z() - m.z()) - a)); boolean met = c > .90; gaze = met ? gaze + dt : Math.max(Math.min(gaze, 0), gaze - dt * 1.5); if (gaze > .3 && g.done.add("basilisk")) g.toast("Do not look into its eyes. Turn away, or raise a shield");
        if (gaze > .2 && rnd.nextDouble() < dt * 16) { double k = rnd.nextDouble(); g.fx.add(Fx.STAR, e[0] + (p.m.x() - e[0]) * k, e[1] + (p.m.y() + 1.5 - e[1]) * k, e[2] + (p.m.z() - e[2]) * k, 0, .1, 0, .09, .5, 0xff9affc8, 5, 0, 0); }
        if (gaze > 1.9) { gaze = -2.5; p.webbed(Math.max(p.webbed(), 2.4)); g.sound.at("rock", p.m.x(), p.m.y() + 1, p.m.z(), 1, .7); g.fx.burst(Fx.CHUNK, 24, p.m.x(), p.m.y() + 1, p.m.z(), .4, 1.5, .06, .8, 0xffb8c0b8, 0, 8); g.hud.word("You cannot move"); }
    }
    private final double[] headCool = {1, 1.6}, gone = new double[2];
    private int flank(int i) { int b = model.rig.find(i == 0 ? "sideL" : "sideR"); for (Rig.Cut c : model.rig.cuts) if (c.bone == b) return c.part; return -1; }
    /** How many of its heads are still on. */ public int heads() { int n = 1; for (int i = 0; i < 2; i++) if (flank(i) >= 0 && (mask() >> flank(i) & 1) != 0) n++; return n; }
    /** The heads at the sides bite on their own. */
    private void bites(double dt, Actor o, double ux, double uz, double face, double gap) {
        for (int i = 0; i < 2; i++) { headCool[i] -= dt; int p = flank(i); if (p < 0 || (mask() >> p & 1) == 0 || headCool[i] > 0 || gap > 1.9 || stun() > 0 || Math.cos(wrap(face - yaw())) < .1) continue; headCool[i] = 2.2 + rnd.nextDouble() * 1.8; int k = i; snap[i] = .5; g.sound.at("hiss", m.x(), m.y() + 1.6, m.z(), .8, 1.1); g.later(.22, () -> { if (!dead() && stun() <= 0 && !o.dead() && dist(o) - m.w() - o.m.w() < 2.1 && (mask() >> flank(k) & 1) != 0) bump(o, ux, uz, 3); }); }
    }
    final double[] snap = new double[2];
    /** Loses a head with every third of its life, and grows it again unless the wound burns. */
    private void heads(double dt) {
        for (int i = 0; i < 2; i++) { snap[i] -= dt; int p = flank(i); if (p < 0) continue; boolean on = (mask() >> p & 1) != 0;
            if (on && hp() < max() * (i == 0 ? .66 : .36) && hurtBy() < .5 && g.opt.dismember) { if (sever(p, null) != null) { gone[i] = 11; g.sound.at("dragon", m.x(), m.y() + 2, m.z(), .8, 1.4); if (dist(g.player.a) < 24) g.hud.word("One head less"); } }
            else if (!on) { if (burning() > 0) gone[i] = 1e9; if (gone[i] < 1e8 && (gone[i] -= dt) < 0) { mask(mask() | model.rig.subtree(p)); cuts(cuts() & ~(1 << p)); hp(Math.min(max(), hp() + max() * .16)); g.fx.burst(Fx.STAR, 24, m.x(), m.y() + m.h(), m.z(), .5, 2, .16, .9, 0xffff6a7a, 5, 0); g.sound.at("blob", m.x(), m.y() + 1.5, m.z(), 1, .5); if (dist(g.player.a) < 30) { g.hud.word("The head has grown back"); if (g.done.add("hydra")) g.toast("Its heads grow back. Fire closes the wound"); } } } }
    }
    /** Circles above people, lets dust rain on them, and drops down now and then. */
    private double[] flutter(double dt, double[] r, Actor o, double d, double ux, double uz, double gap, double run) {
        aloft = true; if (dive > 0) { dive -= dt; cruise = o.m.y() + .5; r[0] = ux * run * 1.5; r[1] = uz * run * 1.5; if (gap < .5 && Math.abs(m.y() - o.m.y()) < 1.7) { dive = 0; bump(o, ux, uz, 4); } return r; }
        cruise = o.m.y() + 2.7 + Math.sin(age() * 2.1) * .4; if (rnd.nextDouble() < dt * .3) side(-side()); double k = gap > 4 ? 1 : gap < 2.5 ? -.6 : 0; r[0] = (ux * k + uz * side()) * run * .8; r[1] = (uz * k - ux * side()) * run * .8;
        if (chargeCool < 0 && d < 7) { chargeCool = 6 + rnd.nextDouble() * 4; double x = o.m.x(), y = o.m.y(), z = o.m.z(); for (int i = 0; i < 70; i++) { double a = rnd.nextDouble() * 6.283, l = Math.sqrt(rnd.nextDouble()) * 2.6; g.fx.add(Fx.STAR, x + Math.sin(a) * l, y + 2.6 + rnd.nextDouble(), z + Math.cos(a) * l, 0, -.8, 0, .11, 2.6, 0xffd8c8ff, 4, 0, .3); } g.sound.at("clink", x, y + 2, z, .5, .6); g.later(1.1, () -> dust(o, x, y, z)); g.later(1.9, () -> dust(o, x, y, z)); }
        else if (cool() < 0 && gap < 5) { cool(3 + rnd.nextDouble() * 2); dive = 1.3; } return r;
    }
    private double dive; private void dust(Actor o, double x, double y, double z) { if (dead() || o.dead() || o==g.player.a && !canAttackHero() || Math.hypot(o.m.x() - x, o.m.z() - z) > 2.6 || Math.abs(o.m.y() - y) > 2.5) return; o.webbed(Math.max(o.webbed(), 1)); if (o == g.player.a) { g.player.mana = Math.max(0, g.player.mana - 10); if (g.done.add("dust")) g.toast("The dust makes you drowsy. Get out of it"); } }
    /** Everything with many legs, and the mimic. */
    private double[] crawl(double dt, double[] r, Actor o, double d, double ux, double uz, double face, double gap, double run) {
        double reach = (kind == Kind.QUEEN ? 1.5 : kind == Kind.WEAVER ? 1.1 : kind == Kind.WIDOW ? 1.4 : .8) * scale();
        if (c.attack >= 0) {
            if (c.kind == 1) { if (c.attack > .34 && !bitten) { bitten = true; web(o, d); } return r; }
            if (c.attack > .28 && c.attack < .40 && !bitten && gap < reach && Math.abs(o.m.y() - m.y()) < 1.6 && Math.cos(wrap(face - yaw())) > .4) { bitten = true; bump(o, ux, uz, kind == Kind.QUEEN ? 8 : 4); if (kind == Kind.WEAVER && o.f != null && o.f.safe <= 0) o.venom(this,5); if (kind == Kind.MIMIC && o == g.player.a) o.webbed(Math.max(o.webbed(), .8)); }
            double k = c.attack > .16 && c.attack < .40 ? run * 1.1 : 0; r[0] = Math.sin(yaw()) * k; r[1] = Math.cos(yaw()) * k; return r;
        }
        if ((kind == Kind.WEAVER || kind == Kind.WIDOW) && spit < 0 && gap > 3 && gap < 15 && sees(o, 18)) { spit = 6 + rnd.nextDouble() * 4; c.kind = 1; c.attack = 0; bitten = false; g.sound.at("hiss", m.x(), m.y() + .6, m.z(), .9, .9); return r; }
        if (cool() < 0 && gap < reach + .4) { c.kind = 0; c.attack = 0; bitten = false; cool((kind == Kind.SKITTER ? .9 : 1.2) + rnd.nextDouble() * 1.1); g.sound.at(voice(false), m.x(), m.y() + .6, m.z(), .9, 1.1); return r; }
        double want = cool() < .3 ? 0 : kind == Kind.SKITTER ? .8 : 2.2, sp = gap > want + .6 ? run : gap < want - .5 ? -kind.walk * 1.8 : 0, st = cool() > .3 && gap < 5 ? kind.walk * 1.8 * side() : 0; if (rnd.nextDouble() < dt * .6) side(-side()); r[0] = ux * sp + uz * st; r[1] = uz * sp - ux * st; return r;
    }
    private void web(Actor o, double d) { double y = m.y() + m.h() * .8, vy = (o.m.y() + .9 - y) / (d / 17) + 9.8 * d / 34; double[] u = {(o.m.x() - m.x()) / d, (o.m.z() - m.z()) / d}; g.web(this, m.x() + u[0] * .6, y, m.z() + u[1] * .6, u[0] * 17, vy, u[1] * 17); }
    /** A queen calls new workers out of her eggs while she is in danger. */
    private void lay() { if (brood > 0) return; brood = (hp() < max() * .5 ? 6 : 9) + rnd.nextDouble() * 3; int n = 0; for (Mob o : g.mobs) if (o.kind == Kind.SKITTER && !o.dead() && o.dist(this) < 30) n++; if (n > 7) return; g.sound.at("chitter", m.x(), m.y() + 1, m.z(), 1, .6); for (int i = 0; i < 2; i++) { double a = yaw() + Math.PI + (i - .5) * 1.4, x = m.x() + Math.sin(a) * 2.6, z = m.z() + Math.cos(a) * 2.6, y = g.world.floor(x, m.y() + 1.5, z); if (y < 0 || Math.abs(y - m.y()) > 3) continue; Fiend s = new Fiend(g, Kind.SKITTER, x, y + .1, z); if (!s.m.free(x, y + .3, z)) continue; s.target(target()); s.young = true; g.mobs.add(s); g.fx.burst(Fx.CHUNK, 16, x, y + .4, z, .2, 3, .07, .7, 0xfff0e0b8, 0, 9); g.sound.at("blob", x, y, z, .9, .7); } }
    /** Hatched in a fight: carries nothing, and is worth nothing. */ public boolean young;

    // ------------------------------------------------------------ the dragon
    private double[] rage(double dt, double[] r, Actor o, double d, double ux, double uz, double face, double gap, double run) {
        boolean furious = hp() < max() * .45; if (furious && !raging) { raging = true; g.hud.word(name + " is furious"); g.sound.at("dragon", m.x(), m.y() + 2, m.z(), 1, .85); skyCool = 0; }
        if (aloft) {
            sky -= dt; if (sky > 0) {
                cruise = Math.max(o.m.y(), floor()) + 11; double k = Math.max(-1, Math.min(1, (d - 15) / 8)); r[0] = (ux * k + uz * side()) * run * 1.15; r[1] = (uz * k - ux * side()) * run * 1.15; double v = Math.hypot(r[0], r[1]); r[2] = fire >= 0 ? face : v > .5 ? Math.atan2(r[0], r[1]) * 1 : face; if (fire < 0 && fireCool < 0 && d < 26) { fire = 0; fireCool = 3.4; } return r;
            }
            cruise = floor(); r[0] = ux * run * .4; r[1] = uz * run * .4; if (m.y() - floor() < .7 || m.ground()) { land(); if (gap < 5) { g.magic.around(this, m.x(), m.y() + .5, m.z(), 6, 7 * force(), 9, Spell.GALE); } } return r;
        }
        if (skyCool < 0 && fire < 0 && q.attack < 0 && g.world.light(m.x(), m.y() + 3, m.z())[0] > .6) { aloft = true; sky = furious ? 13 : 9; m.vy(7); m.ground(false); side(rnd.nextBoolean() ? 1 : -1); g.sound.at("flap", m.x(), m.y() + 2, m.z(), 1, .6); g.fx.burst(Fx.PUFF, 26, m.x(), m.y() + .2, m.z(), 1.6, 6, .6, .8, 0x90d8ccb0, 0, -.2); if (gap < 4) g.magic.around(this, m.x(), m.y() + .5, m.z(), 5, 2, 8, Spell.GALE); return r; }
        if (fire >= 0) return r;
        if (q.attack >= 0) { double at = Wild.lands(q.kind); boolean tail = q.kind == Wild.TAIL; if (tail) q.spin = 0; if (q.attack > at && q.attack < at + .12 && !bitten && gap < (q.kind == 2 ? 2.4 : 2.9) && Math.abs(o.m.y() - m.y()) < 3 && (tail || Math.cos(wrap(face - yaw())) > .3)) { bitten = true; bump(o, ux, uz, q.kind == 2 || tail ? 10 : 6); Wild.struck(this, o, q.kind, ux, uz); } double k = q.attack > .16 && q.attack < .40 ? run * .7 : 0; r[0] = Math.sin(yaw()) * k; r[1] = Math.cos(yaw()) * k; return r; }
        if (fireCool < 0 && gap > 1.5 && gap < 15 && Math.cos(wrap(face - yaw())) > .7) { fire = 0; fireCool = (furious ? 4 : 6.5) + rnd.nextDouble() * 3; return r; }
        if (cool() < 0 && gap < 3.2 && Math.cos(wrap(face - yaw())) < .3) { q.kind = Wild.TAIL; q.attack = 0; bitten = false; cool(1.6 + rnd.nextDouble()); return r; } if (cool() < 0 && gap < 2.6 && Math.cos(wrap(face - yaw())) > .5) { q.kind = rnd.nextInt(3) == 0 ? 2 : 0; q.attack = 0; bitten = false; cool((furious ? 1.0 : 1.5) + rnd.nextDouble()); g.sound.at("growl", m.x(), m.y() + 2, m.z(), 1, .5); return r; }
        double want = cool() < .5 ? 1.2 : 4, sp = gap > want + 1 ? run * .62 : gap < want - 1.5 ? -kind.walk : 0; r[0] = ux * sp; r[1] = uz * sp; return r;
    }
    /** From the jaws, in the direction of the head. */
    private double[] mouth() { int h = model.rig.id("head"); double[] p = pose.tip(h, model.scale * scale()), b = pose.wp[h]; double x = p[0] - b[0], y = p[1] - b[1], z = p[2] - b[2], l = Math.sqrt(x * x + y * y + z * z) + 1e-6; return new double[]{p[0], p[1], p[2], x / l, y / l, z / l}; }
    /** How wide the jaws stand open, 0 to 1. */ public double gape() { return roar > 0 ? Math.min(1, roar * 2) : fire >= 0 ? Math.min(1, fire * 1.6) : kind == Kind.DRAGON && q.attack > .1 && q.attack < .3 ? 1 : 0; }
    void morphPull(Actor victim) {
        caught=victim; tongue=.45; ropeColor=kind==Kind.TOAD?0xffd86a7a:0xff8a9a98;
    }
    void morphTick(double dt) {
        if(tongue>0) lash(dt);
        if(kind==Kind.HYDRA) for(int i=0;i<snap.length;i++) snap[i]-=dt;
    }
    void breatheAsHero(double dt,double[] at) {
        double[] a=mouth();
        double x=at[0]-a[0], y=at[1]-a[1], z=at[2]-a[2];
        double d=Math.sqrt(x*x+y*y+z*z)+1e-6;
        fire=1;
        stream(dt,a,x/d,y/d,z/d,g.player.a);
    }
    void closeJaws(){fire=-1; scorch=0;}
    private void flames(double dt) {
        if (fire < 0) return; double before = fire; fire += dt; Actor o = target(); if (o == null || stun() > 0 || fire > 2.5) { fire = -1; return; } double[] a = mouth();
        if (fire < .75) { if (before == 0 || before < .02) g.sound.at("fire", a[0], a[1], a[2], 1, .5); g.light(a[0], a[1], a[2], (breath.fire >> 16 & 255) / 60.0 * fire, (breath.fire >> 8 & 255) / 60.0 * fire, (breath.fire & 255) / 60.0 * fire, 12); for (int i = 0; i < 2; i++) g.fx.add(Fx.SPARK, a[0] + rnd.nextGaussian() * .5, a[1] + rnd.nextGaussian() * .5, a[2] + rnd.nextGaussian() * .5, 0, 0, 0, .14, .3, breath.fire, 6, 0, 0); return; }
        if (before < .75) g.sound.at("breath", a[0], a[1], a[2], 1, 1); double[] e = o.mid(); double x = e[0] - a[0], y = e[1] - a[1], z = e[2] - a[2], l = Math.sqrt(x * x + y * y + z * z) + 1e-6; x /= l; y /= l; z /= l;
        if (scorch == 0 || before < .75) { cx = x; cz = z; dirY = y; } double k = Math.min(1, dt * 1.7); cx += (x - cx) * k; dirY += (y - dirY) * k; cz += (z - cz) * k; double n = Math.sqrt(cx * cx + dirY * dirY + cz * cz); double fx = cx / n, fy = dirY / n, fz = cz / n; /* the stream follows slowly, so that running sideways helps */
        stream(dt,a,fx,fy,fz,this);
    }
    private void stream(double dt,double[] a,double fx,double fy,double fz,Actor owner) {
        for (int i = 0; i < 11; i++) { double s = 13 + rnd.nextDouble() * 7; g.fx.add(breath == Breath.FROST ? g.fx.or("Frost", Fx.STAR) : breath == Breath.STORM ? Fx.STAR : breath == Breath.MIRE ? g.fx.or("Poison", Fx.SPARK) : breath == Breath.EMBER ? g.fx.or("Dragon Breath", Fx.SPARK) : Fx.SPARK, a[0], a[1], a[2], fx * s + rnd.nextGaussian() * 1.8, fy * s + rnd.nextGaussian() * 1.4, fz * s + rnd.nextGaussian() * 1.8, .45 + rnd.nextDouble() * .65, .75, i % 3 == 0 ? 0xffffffff & (breath.fire | 0x404040) : breath.fire, 6, breath == Breath.EMBER ? -2 : 1, 1.1); } if (rnd.nextInt(3) == 0) g.fx.add(Fx.PUFF, a[0] + fx * 5, a[1] + fy * 5, a[2] + fz * 5, fx * 6, 1, fz * 6, 1.1, 1.0, breath == Breath.MIRE ? 0x807aa040 : 0x70484038, 0, -.6, 1);
        g.light(a[0] + fx * 4, a[1] + fy * 4, a[2] + fz * 4, (breath.fire >> 16 & 255) / 40.0, (breath.fire >> 8 & 255) / 40.0, (breath.fire & 255) / 40.0, 20);
        scorch -= dt; if (scorch > 0) return; scorch = .22; ArrayList<Actor> all = new ArrayList<>(g.mobs); all.add(g.player.a);
        for (Actor t : all) { if (t == owner || t.dead() || !g.hostile(owner,t) || owner!=this && !t.foe()) continue; double[] q = t.mid(); double px = q[0] - a[0], py = q[1] - a[1], pz = q[2] - a[2], far = Math.sqrt(px * px + py * py + pz * pz) + 1e-6; if (far > 17 || (px * fx + py * fy + pz * fz) / far < Math.cos(.24 + .5 / far) || g.space.ray(a[0], a[1], a[2], px / far, py / far, pz / far, Math.max(.1, far - .6), false) != null) continue; if (t.f != null && t.f.safe > 0) { g.dodged(t, this); continue; }
            Blow b = new Blow(); b.by = owner; b.magic = true; b.damage = owner==this?2.3*force():4.0; b.dx = fx; b.dz = fz; b.push = 1.6; b.gem = breath.gem; t.take(b); if (breath == Breath.STORM) t.stun(Math.max(t.stun(), .25)); if (breath == Breath.MIRE) t.venom(owner,5); }
    }
    private double dirY;

    // ------------------------------------------------------------ moving
    @Override void go(double dt, double wx, double wz, double face) {
        if (stone) { m.vx(m.vz(0)); physics(dt, 22); return; }
        if (!aloft) { if (kind == Kind.WRAITH) { double was = m.vy(); super.go(dt, wx, wz, face); if (!m.ground() && m.vy() < -2.5) m.vy(-2.5); return; } if ((kind == Kind.WEAVER || kind == Kind.WIDOW || kind == Kind.SKITTER) && m.wall() && Math.hypot(wx, wz) > .3) { m.vy(Math.max(m.vy(), 3.6)); m.ground(false); m.fell(0); } /* eight legs hold on to everything */ super.go(dt, wx, wz, face); return; }
        if (kind == Kind.MOON && target() == null) cruise = floor() + 1.6 + Math.sin(age() * .7) * .5; steer(wx, wz, kind == Kind.DRAGON ? 1.4 : 2.6, dt); double up = Math.max(-7, Math.min(6, (cruise - m.y()) * 1.1)); m.vy(m.vy() + (up - m.vy()) * Math.min(1, dt * 2.2)); m.ground(false); double t = Double.isNaN(face) ? Math.atan2(wx, wz) : face; if (Math.hypot(wx, wz) > .2 || !Double.isNaN(face)) turnTo(t, dt * 2.6); m.fell(0); physics(dt, 0); m.fell(0);
    }
    /** How wide the wings are open, and how hard they beat. */
    double[] wingbeat() { if (kind == Kind.DRAGON) return aloft ? new double[]{1, m.vy() < -2 ? .15 : .95} : asleep ? new double[]{0, 0} : roar > 0 ? new double[]{1, .4} : fire >= 0 ? new double[]{.55, .1} : target() != null ? new double[]{.22, 0} : new double[]{.05, 0}; return aloft ? new double[]{1, m.vy() < -2 ? .2 : 1} : new double[]{stone ? .18 : target() != null ? .35 : .1, 0}; }

    // ------------------------------------------------------------ moving parts that no walk or blow takes care of
    void limbs(double dt) {
        if (kind == Kind.MOON) {
            pose.clear(); double t = age(), beat = asleep || m.ground() && !aloft ? 0 : 1, w = Math.sin(t * 9) * beat, low = Math.sin(t * 9 - .7) * beat, v = Math.min(1, Math.hypot(m.vx(), m.vz()) / 4); pose.root[1] = -w * .06; pose.set("hips", beat > 0 ? .45 + v * .35 : 1.35, 0, Math.sin(t * 1.3) * .05); pose.set("head", beat > 0 ? -.35 - v * .2 : -.9, 0, 0); if (beat == 0) pose.root[1] -= m.h() * .34;
            double br = Math.sin(t * .9) * .05 * (1 - beat); for (int i = 0; i < 2; i++) { double s = i == 0 ? 1 : -1; String n = i == 0 ? "L" : "R"; pose.set("flap" + n, 0, s * (w * .85 - .15 * beat + br), 0); pose.set("low" + n, 0, s * (low * .60 - .10 * beat + br), s * .1 * low); } return;
        }
        if (kind == Kind.HYDRA) {
            double t = age() + skin1 % 7; for (int i = 0; i < 2; i++) { double s = i == 0 ? 1 : -1, k = snap[i] > 0 ? Math.sin((.5 - snap[i]) / .5 * Math.PI) : 0; String n = i == 0 ? "L" : "R"; pose.set("side" + n, Math.sin(t * .9 + i * 2) * .08 + k * .55, Math.sin(t * .6 + i * 1.7) * .16 - s * k * .4, Math.sin(t * .75 + i) * .06); pose.set("snout" + n, Math.sin(t * .8 + i * 2 - .8) * .12 + k * .2, Math.sin(t * .5 + i * 3) * .3 - s * .15, 0); }
            double v = Math.min(1, Math.hypot(m.vx(), m.vz()) / 4), a = Math.sin(t * (1.1 + v * 3)) * .16; pose.set("tailA", 0, a, 0); pose.set("tailB", 0, Math.sin(t * (1.1 + v * 3) - .9) * .22, 0);
        }
        if (kind == Kind.MANTICORE) { double t = age(), k = q.attack >= 0 && q.kind == 2 ? Math.sin(Math.min(1, q.attack / .75) * Math.PI) : 0; pose.set("tailA", Math.sin(t * 1.1) * .06 + k * .35, Math.sin(t * .8) * .18 * (1 - k), 0); pose.set("tailB", Math.sin(t * 1.1 - .8) * .08 + k * .5, Math.sin(t * .8 - .8) * .22 * (1 - k), 0); }
        if (wings != null) { double[] w = wingbeat(); wings.pose(pose, w[0], w[1], dt); if (aloft && kind == Kind.DRAGON && (beatT -= dt) < 0 && w[1] > .5) { beatT = .82; if (dist(g.player.a) < 90) g.sound.at("flap", m.x(), m.y() + 2, m.z(), 1, .7); } }
        if (kind == Kind.DRAGON) {
            q.rest += ((asleep ? 1 : 0) - q.rest) * Math.min(1, dt * 1.8); jaw += (gape() - jaw) * Math.min(1, dt * 9); double t = age() + skin1 % 7, v = Math.min(1, Math.hypot(m.vx(), m.vz()) / 4), low = q.rest;
            pose.set("jaw", jaw * .62 + Math.sin(t * 1.1) * .02, 0, 0); double s = q.attack >= 0 && q.kind == 2 ? 2 : 1, a = Math.sin(t * (1.1 + v * 3)) * (.16 + v * .10) * s * (1 - low * .6) + low * .55, b = Math.sin(t * (1.1 + v * 3) - .9) * (.22 + v * .12) * s * (1 - low * .6) + low * .75;
            pose.set("tailA", -.08 + Math.sin(t * .9) * .03 + low * .10, a, 0); pose.set("tailB", .04 + Math.sin(t * .9 - .8) * .05, b, 0); pose.set("tailC", .08 + Math.sin(t * .9 - 1.6) * .07, b * 1.25, 0);
            if (aloft) { pose.set("tailA", .16, a * .5, 0); }
        }
        if (kind == Kind.MIMIC) {
            pose.clear(); double t = c.time += dt, open = target() == null ? .10 + .06 * Math.sin(t * 1.6) : .55 + .25 * Math.sin(t * 9), bite = 0, z0 = 0; if (c.attack >= 0) { double a = c.attack; bite = a < .22 ? a / .22 : a < .34 ? 1 - (a - .22) / .12 * 1.5 : Math.max(-.5, -.5 + (a - .34) * 1.2); open = Math.max(.02, .5 + bite * .9); z0 = a < .22 ? -.10 * a / .22 : a < .36 ? -.10 + (a - .22) / .14 * .55 : Math.max(0, .45 * (1 - (a - .36) / .4)); }
            double air = m.ground() ? 0 : 1, sq = wantHop(); pose.root[1] = -sq * .10 + Math.abs(Math.sin(t * 1.6)) * .01; pose.root[2] = z0; pose.set("hips", -m.vy() * .03 - Math.max(0, bite) * .25 + sq * .12, 0, Math.sin(t * 1.3) * .03); pose.set("lid", -open, 0, 0); double w = Math.sin(t * 3.1), out = target() == null ? .2 : 1;
            pose.set("tongueA", .1 - out * .15 + w * .12, Math.sin(t * 2.2) * .35 * out, 0); pose.set("tongueB", .3 * w + (1 - out) * .9, Math.sin(t * 2.2 - .7) * .5 * out, 0); pose.set("tongueC", .4 * Math.sin(t * 3.1 - .8), Math.sin(t * 2.2 - 1.4) * .7 * out, 0);
            for (int i = 0; i < 4; i++) { String n = (i < 2 ? "fore" : "hind") + (i % 2 == 0 ? "L" : "R"); double sd = i % 2 == 0 ? 1 : -1; pose.set(n, (i < 2 ? -1 : 1) * (air * .7 - sq * .5), 0, sd * (sq * .4 - air * .2)); }
        }
    }
    private double jaw, beatT;

    // ------------------------------------------------------------ chests that are not chests
    /** What a mimic has swallowed. */ private Bag belly;
    private static boolean pretender(Game g, int x, int y, int z) {
        int v = g.world.get(x, y, z); if ((v & 255) != CHEST || (v & PLACED) != 0 || g.peaceful || g.chests.containsKey(Game.key(x, y, z))) return false;
        long h = (Game.key(x, y, z) * 0x9E3779B97F4A7C15L ^ g.seed * 0x632BE59BD9B4E019L); h ^= h >>> 31; h *= 0x94D049BB133111EBL; if (Math.floorMod(h >>> 24, 100) >= 13 || g.world.main.lootLevel(x, y, z) < 1.2) return false;
        Dungeon d = g.delve.at(x + .5, y + .5, z + .5); return d == null || d.vault == null || d.vault[0] != x || d.vault[1] != y || d.vault[2] != z;
    }
    /** Somebody touches a chest. True when it was something else. */
    static boolean trap(Game g, int x, int y, int z) {
        if (!pretender(g, x, y, z)) return false; Bag b = new Bag(27); Loot.chest(g, b, x, y, z); g.world.begin(); g.world.set(x, y, z, AIR, 0); g.world.end(); Fiend f = new Fiend(g, Kind.MIMIC, x + .5, y + .02, z + .5); f.belly = b; f.might(Math.max(0, g.world.main.lootLevel(x, y, z) / 4 - .3)); f.max(f.hp(f.kind.hp * (1 + f.might() * .7))); f.yaw(f.yawTo(g.player.a.m.x(), g.player.a.m.z())); f.target(f.last(g.player.a)); f.cool(.1); g.mobs.add(f);
        g.sound.at("creak", x + .5, y + .5, z + .5, 1, .8); g.shake(.3); g.hud.word("It is a mimic"); g.fx.burst(Fx.PUFF, 10, x + .5, y + .4, z + .5, .4, 1.4, .4, .6, 0x90c8b898, 0, 0); return true;
    }
    /** Once in a while a false chest breathes, for those who look. */
    static void breathe(Game g) { Actor a = g.player.a; if (g.rnd.nextInt(5) > 0) return; int X = (int) Math.floor(a.m.x()), Y = (int) Math.floor(a.m.y()), Z = (int) Math.floor(a.m.z()); if (a.m.y() > 300) return; for (int y = Y - 2; y <= Y + 3; y++) for (int z = Z - 7; z <= Z + 7; z++) for (int x = X - 7; x <= X + 7; x++) if (g.world.id(x, y, z) == CHEST && pretender(g, x, y, z)) { for (int i = 0; i < 4; i++) g.fx.add(Fx.PUFF, x + .5 + g.rnd.nextGaussian() * .15, y + .55, z + .5 + g.rnd.nextGaussian() * .15, 0, .25, 0, .16, 1.1, 0x70d8e0c0, 0, -.1, 0); g.sound.at("creak", x + .5, y + .5, z + .5, .12, .55); } }
    @Override public void die(Blow b) { super.die(b); if (peak != null) { if (shadow) g.heights.beaten(this); else g.heights.fallen(this, b.by); } if (belly != null) for (Items.Stack s : belly.s) if (s != null) g.drop(s, m.x(), m.y() + .5, m.z(), rnd.nextGaussian(), 4, rnd.nextGaussian()); belly = null; }
}
