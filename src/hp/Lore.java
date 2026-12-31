package hp;

import engine.gfx.Fx;
import java.io.*;
import java.util.*;

/** What the hero has learned from books, people and trying things out: brews, enchantments, and the books themselves. Also the potions that work right now. */
public final class Lore {
    private final Game g;
    private final EnumSet<Brew> brews = EnumSet.of(Brew.HEALING); private final EnumSet<Power> powers = EnumSet.noneOf(Power.class); private final EnumSet<Wear.Boon> boons = EnumSet.noneOf(Wear.Boon.class);
    /** Books that were read, in that order. */ public final LinkedHashSet<Book> books = new LinkedHashSet<>();
    private final double[] left = new double[Brew.ALL.length]; private double mend;
    /** Things learned since the journal was last open, for the little star at its tab. */ public int fresh;
    Lore(Game g) { this.g = g; }

    public boolean knows(Brew b) { return brews.contains(b); }
    public boolean knows(Power p) { return powers.contains(p); }
    public boolean knows(Wear.Boon b) { return boons.contains(b); }
    public int brews() { return brews.size(); }
    public int runes() { return powers.size() + boons.size(); }

    // ------------------------------------------------------------ learning
    public boolean learn(Brew b) { return brews.add(b) && news("New recipe: " + b.title); }
    public boolean learn(Power p) { return p != Power.NONE && powers.add(p) && news("New enchantment: " + p.title); }
    public boolean learn(Wear.Boon b) { return b != Wear.Boon.NONE && boons.add(b) && news("New enchantment: " + b.title); }
    private boolean news(String s) { fresh++; g.toast(s); g.sound.ui("goal", .4, 1.15); g.player.growth.find(Growth.PAGES); return true; }
    /** Opens a book, and learns what it teaches the first time. */
    public void read(Book b) {
        boolean first = books.add(b); g.menu.read(b.title, b.text + "\n" + b.author); if (!first) return; fresh++;
        if (b.brew != null && learn(b.brew) || b.power != null && learn(b.power) || b.boon != null && learn(b.boon)) return; g.player.growth.find(Growth.PAGES / 2);
    }

    /** What a herbalist or an enchanter would teach next, or null. */
    Object lesson(Mob m) {
        ArrayList<Object> l = new ArrayList<>(); if (m.job() == Job.HERBALIST) { for (Brew b : Brew.ALL) if (!knows(b)) l.add(b); } else { for (Power p : Power.values()) if (p != Power.NONE && !knows(p)) l.add(p); for (Wear.Boon b : Wear.Boon.values()) if (b != Wear.Boon.NONE && !knows(b)) l.add(b); }
        return l.isEmpty() ? null : l.get((int) Math.floorMod(m.npcKey() * 31 + 7, (long) l.size()));
    }

    // ------------------------------------------------------------ potions at work
    /** Seconds a potion still works. */ public double left(Brew b) { return left[b.ordinal()]; }
    public boolean on(Brew b) { return left[b.ordinal()] > 0; }
    public double of(Perk.Bonus q) { double v = rested > 0 ? RESTED.getOrDefault(q, 0.0) : 0; for (Brew b : Brew.ALL) if (b.bonus == q && on(b)) v += b.strength; return v; }
    /** Seconds a night in a bed still helps: real time, not the clock of the world. */ public double rested; public static final double REST = 30 * 60;
    private static final Map<Perk.Bonus, Double> RESTED = Map.of(Perk.Bonus.MELEE, .15, Perk.Bonus.GUN, .15, Perk.Bonus.SPELL, .15, Perk.Bonus.HARM, .10, Perk.Bonus.SPEED, .08, Perk.Bonus.DIG, .20, Perk.Bonus.LEARN, .20);
    public static final String RESTED_TEXT = "15 % more damage, 10 % less harm, faster feet and digging, 20 % more experience, and wounds close by themselves";
    public void rest() { rested = REST; g.player.limits(); }
    public void drink(Brew b) {
        Player p = g.player; Actor a = p.a; if (b == Brew.HEALING) { mend += 14; g.later(1.2, () -> g.voices.remark("heal")); } if (b == Brew.STARWATER) p.mana = Math.min(p.maxMana(), p.mana + 45); if (b == Brew.GRAVEMIST) p.perks.vanish(b.lasts); if (b.lasts > 0) left[b.ordinal()] = b.lasts;
        for (int i = 0; i < 26; i++) g.fx.add(Fx.STAR, a.m.x() + g.rnd.nextGaussian() * .3, a.m.y() + .3 + g.rnd.nextDouble() * 1.4, a.m.z() + g.rnd.nextGaussian() * .3, 0, 1 + g.rnd.nextDouble(), 0, .13, 1, 0xff000000 | b.color, 5, -.5, .8);
        g.sound.ui("spell_soft", .5, 1.5); g.toast(b.title + ": " + b.about.substring(0, 1).toLowerCase() + b.about.substring(1)); p.limits();
    }
    void update(double dt) {
        Actor a = g.player.a; if (a.dead()) { Arrays.fill(left, 0); mend = 0; return; }
        if (rested > 0) { a.hp(Math.min(a.max(), a.hp() + dt * .25)); if ((rested -= dt) <= 0) { rested = 0; g.toast("You are no longer well rested. A night in a bed helps"); g.player.limits(); } }
        if (mend > 0) { double v = Math.min(mend, dt * 4); mend -= v; a.hp(Math.min(a.max(), a.hp() + v)); }
        for (Brew b : Brew.ALL) { int i = b.ordinal(); if (left[i] <= 0) continue; if (b == Brew.GRAVEMIST && !g.player.perks.hidden()) left[i] = 0; if ((left[i] -= dt) <= 0) { left[i] = 0; g.toast(b.title + " wears off"); g.player.limits(); } }
        if (on(Brew.OWL) && (g.sky.day < .3 || g.world.light(a.m.x(), a.m.y() + 1, a.m.z())[0] < .35)) g.light(a.m.x(), a.m.y() + 1.9, a.m.z(), .62, .74, .56, 16);
    }
    /** For tests and new worlds. */ public void forget() { brews.clear(); brews.add(Brew.HEALING); powers.clear(); boons.clear(); books.clear(); Arrays.fill(left, 0); mend = 0; fresh = 0; rested = 0; }

    void write(DataOutput o) throws IOException {
        o.writeInt(brews.size()); for (Brew b : brews) o.writeUTF(b.name()); o.writeInt(powers.size()); for (Power b : powers) o.writeUTF(b.name()); o.writeInt(boons.size()); for (Wear.Boon b : boons) o.writeUTF(b.name()); o.writeInt(books.size()); for (Book b : books) o.writeUTF(b.name());
        for (double v : left) o.writeDouble(v); o.writeInt(fresh); o.writeDouble(rested);
    }
    void read(DataInput i) throws IOException {
        forget(); int n = i.readInt(); for (int k = 0; k < n; k++) one(Brew.class, i.readUTF(), brews); n = i.readInt(); for (int k = 0; k < n; k++) one(Power.class, i.readUTF(), powers); n = i.readInt(); for (int k = 0; k < n; k++) one(Wear.Boon.class, i.readUTF(), boons); n = i.readInt(); for (int k = 0; k < n; k++) one(Book.class, i.readUTF(), books);
        for (int k = 0; k < left.length; k++) left[k] = i.readDouble(); fresh = i.readInt(); rested = i.readDouble();
    }
    private static <E extends Enum<E>> void one(Class<E> c, String s, Collection<E> to) { try { to.add(Enum.valueOf(c, s)); } catch (IllegalArgumentException e) { /* no longer part of the game */ } }
}
