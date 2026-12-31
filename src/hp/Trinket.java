package hp;

import engine.gfx.Fx;
import hp.Perk.Bonus;
import java.io.*;
import java.util.*;

/**
 * Small old things with a will of their own. Up to three are worn at once, each kind counts once.
 * Every one has quiet gifts (bonuses, like the ones of cards) and one thing that only it can do.
 */
public enum Trinket {
    VOW_RING(0, "Vow Ring", Rarity.VERY_RARE, "A blow that would kill you leaves half a heart instead. The ring then rests for five minutes.", "Two people promised to come back. One of them did.", Actor.Kind.LICH, "liches in their crypts", Bonus.HEALTH, 4),
    HOLLOW_CROWN(1, "Hollow Crown", Rarity.LEGENDARY, "The restless dead take you for their king and leave you alone, until you strike one of them.", "It fits every head that has nothing left to lose.", Actor.Kind.SEXTON, "pale sextons, between the graves", Bonus.MANA, 15),
    COMPASS(2, "Cartographer's Compass", Rarity.RARE, "Points to the nearest lair and says how far it is. New places teach you more.", "It never pointed north. Its owner never minded.", Actor.Kind.SALT, "saltbound captains, by their wrecks", Bonus.FINDS, .35),
    CHALICE(3, "Cinder Chalice", Rarity.VERY_RARE, "Every fourth blow sets your foe on fire. Flames hardly hurt you.", "Whatever is poured into it, embers come out.", Actor.Kind.WAX, "wax pilgrims in their chapel", Bonus.MELEE, .06),
    GRIMOIRE(4, "Moth Grimoire", Rarity.VERY_RARE, "Its pages glow in the dark around you, and spells grow stronger by moonlight.", "Opens by itself at dusk. Reads you, more than you read it.", Actor.Kind.MOON, "moon eaters in their glades", Bonus.MANA, 25, Bonus.SPELL, .10),
    SATCHEL(5, "Delver's Satchel", Rarity.RARE, "Ores and plants often give double, and things on the ground come to you from further away.", "Always one pocket more than you counted.", Actor.Kind.GUTTER, "gutterkin chiefs in their dens", Bonus.ORE, .30, Bonus.PLANT, .30, Bonus.REACH, 2.5),
    KEY(6, "Vault Key", Rarity.VERY_RARE, "Chests that nobody has opened yet hold one more treasure, and luck is on your side.", "Opens every lock but the one it was made for.", Actor.Kind.WIDOW, "iron widows in their vaults", Bonus.LUCK, .6),
    ROPE(7, "Ashen Rope", Rarity.RARE, "Climbing costs you next to nothing, and falls hurt half as much.", "Braided from what was left of a burnt bell tower.", Actor.Kind.DRAKE, "belfry drakes, high up", Bonus.CLIMB, .8, Bonus.FALL, .5),
    DRAUGHT(8, "Waking Draught", Rarity.RARE, "Poison, webs and sleep find no hold on you, and you mend faster.", "Do not open. Smelling it is quite enough.", Actor.Kind.HAG, "briar hags in the marsh", Bonus.REGEN, .4);

    public static final int WORN = 3; public static final Trinket[] ALL = values();
    public final int item; public final String title, text, tale, where; public final Rarity rarity; final Actor.Kind of; private final Object[] gifts;
    Trinket(int n, String title, Rarity rarity, String text, String tale, Actor.Kind of, String where, Object... gifts) { item = Items.TRINKET + n; this.title = title; this.rarity = rarity; this.text = text; this.tale = tale; this.of = of; this.where = where; this.gifts = gifts; }
    /** The quiet gifts in words. */
    public String gifts() { StringBuilder b = new StringBuilder(); for (int i = 0; i < gifts.length; i += 2) { double v = ((Number) gifts[i + 1]).doubleValue(); int p = (int) Math.round(v * 100); b.append(i > 0 ? ", " : "").append(switch ((Bonus) gifts[i]) { case HEALTH -> "+" + (int) (v / 2) + " hearts"; case MANA -> "+" + (int) v + " mana"; case FINDS -> p + "% more from discoveries"; case MELEE -> "+" + p + "% melee damage"; case SPELL -> "+" + p + "% spell power"; case ORE -> p + "% chance of double ore"; case PLANT -> p + "% chance of double plants"; case REACH -> "longer pull on things"; case LUCK -> "more luck"; case CLIMB -> p + "% easier climbing"; case FALL -> p + "% softer falls"; case REGEN -> p + "% faster healing"; default -> "+" + p + "%"; }); } return b.toString(); }
    public static Trinket of(int item) { return item >= Items.TRINKET && item < Items.TRINKET + ALL.length ? ALL[item - Items.TRINKET] : null; }
    /** What a great one leaves behind besides everything else. Its masters in their lairs always have it. */
    static Trinket left(Actor a) { if (a instanceof Mob m && (m.kin != null || m.called())) return null; for (Trinket t : ALL) if (t.of == a.kind) return a instanceof Mob m && m.lord() || a.rnd.nextInt(100) < 25 ? t : null; return null; }
    static Trinket any(Random r, Rarity q) { ArrayList<Trinket> l = new ArrayList<>(); for (Trinket t : ALL) if (t.rarity == q) l.add(t); return l.isEmpty() ? null : l.get(r.nextInt(l.size())); }

    /** The three places of the hero, and what the things in them do. */
    public static final class Set {
        public final Items.Stack[] s = new Items.Stack[WORN]; private final Player p; private final double[] sum = new double[Bonus.values().length]; private int blows; private double vow, say, seek; private double[] lair; private boolean told;
        Set(Player p) { this.p = p; }
        public boolean has(Trinket t) { for (Items.Stack q : s) if (q != null && q.id == t.item) return true; return false; }
        double of(Bonus b) { return sum[b.ordinal()]; }
        /** Seconds until the vow holds again. */ public double vow() { return Math.max(0, vow); }
        /** Something was put on or taken off. */
        public void changed() { Arrays.fill(sum, 0); for (Trinket t : ALL) if (has(t)) for (int i = 0; i < t.gifts.length; i += 2) sum[((Bonus) t.gifts[i]).ordinal()] += ((Number) t.gifts[i + 1]).doubleValue(); lair = null; seek = 0; p.limits(); }
        /** Puts one on from a slot of the bag; the place of the oldest is taken when all three are full. */
        public boolean wear(Bag b, int i) {
            Items.Stack q = b.s[i]; Trinket t = q == null ? null : Trinket.of(q.id); if (t == null) return false; if (has(t)) { p.g.toast("You wear one already"); return false; } int k = 0; while (k < WORN && s[k] != null) k++; Items.Stack old = null; if (k == WORN) { k = 0; old = s[0]; }
            s[k] = q; b.s[i] = old; b.changes++; put(t); return true;
        }
        void put(Trinket t) { changed(); p.a.feel(engine.anim.Face.Feel.PROUD, 2); p.g.sound.ui("goal", .45, 1.4); p.g.toast(t.title + ": " + t.text); p.g.goal("trinket"); for (int i = 0; i < 26; i++) { double q = i * .7; p.g.fx.add(Fx.STAR, p.a.m.x() + Math.cos(q) * .5, p.a.m.y() + .3 + i * .06, p.a.m.z() + Math.sin(q) * .5, 0, .6, 0, .13, .9, t.rarity.argb(), 4, 0, .3); } }
        /** The hero would die now. */
        boolean saves() {
            if (!has(VOW_RING) || vow > 0) return false; Game g = p.g; Actor a = p.a; vow = 300; told = false; a.hp(1); a.poison(a.burning(a.bleeding(a.frozen(0)))); a.hurtBy(0); g.later(0, () -> { p.perks.shock(a.m.x(), a.m.y() + 1, a.m.z(), 4.5, 4, 9, 3, null, 0xffffe0a0); for (int i = 0; i < 60; i++) g.fx.add(Fx.STAR, a.m.x(), a.m.y() + 1, a.m.z(), a.rnd.nextGaussian() * 3, a.rnd.nextGaussian() * 3, a.rnd.nextGaussian() * 3, .16, 1, 0xffffe6b0, 6, 0, 1); });
            g.sound.ui("bell", .8, 1.6); g.slow(.35, .9); g.hud.banner("The vow holds", "The ring rests for five minutes"); return true;
        }
        /** The hero hit somebody. */
        void hit(Mob o, boolean melee) { if (!melee || !has(CHALICE) || ++blows % 4 != 0) return; o.burning(Math.max(o.burning(), 4)); Game g = p.g; double[] e = o.mid(); g.fx.burst(Fx.SPARK, 26, e[0], e[1], e[2], .3, 3.5, .13, .8, 0xffff8a38, 6, 3); g.sound.at("spell_fire", e[0], e[1], e[2], .5, 1.4); }
        /** Share of the harm of fire that is felt. */ double fire() { return has(CHALICE) ? .3 : 1; }
        /** The dead bow. */ boolean king(Actor o) { return has(HOLLOW_CROWN) && dead(o.kind) && !(o instanceof Mob m && (m.last() == p.a || m.role() == Dungeon.BOSS)); }
        static boolean dead(Actor.Kind k) { return switch (k) { case BONELING, WRAITH, LICH, SEXTON, SALT -> true; default -> false; }; }
        void update(double dt) {
            Actor a = p.a; Game g = p.g; vow -= dt; if (vow <= 0 && !told) { told = true; if (vow > -1 && has(VOW_RING)) g.toast("The vow ring is awake again"); }
            if (has(DRAUGHT)) { a.poison(0); a.webbed(0); }
            if (has(GRIMOIRE) && !a.dead()) { boolean night = g.sky.day < .3; double dark = night ? 1 : 1 - g.world.light(a.m.x(), a.m.y() + 1.5, a.m.z())[0]; sum[Bonus.SPELL.ordinal()] = night ? .25 : .10; if (dark > .4) { g.light(a.m.x(), a.m.y() + 2.3, a.m.z(), .55 * dark, .62 * dark, 1.0 * dark, 11); if (a.rnd.nextDouble() < dt * 2) g.fx.add(Fx.STAR, a.m.x() + a.rnd.nextGaussian() * .6, a.m.y() + 1 + a.rnd.nextDouble() * 1.4, a.m.z() + a.rnd.nextGaussian() * .6, 0, .2, 0, .09, 2, 0xffb8c4ff, 3, 0, .3); } }
            if (has(COMPASS) && (seek -= dt) < 0) { seek = 2; lair = g.lairNear(a.m.x(), a.m.z()); }
        }
        /** Where the compass points: x, z, or null. */ public double[] points() { return has(COMPASS) ? lair : null; }
        void write(DataOutput o) throws IOException { for (Items.Stack q : s) Bag.write(o, q); o.writeDouble(Math.max(0, vow)); }
        void read(DataInput i) throws IOException { for (int k = 0; k < WORN; k++) s[k] = Bag.read(i); vow = i.readDouble(); told = vow <= 0; changed(); }
    }
}
