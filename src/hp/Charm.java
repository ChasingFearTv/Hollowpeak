package hp;

import hp.Items.Tool;
import java.util.*;

/**
 * The twenty enchantments of the Enchanter. Each has levels, and every level is paid for with Enchantment Points, which the hero earns by doing things.
 * Any weapon, tool, garment or piece of armor can carry any number of them. They are apart from the inborn powers of rare things (Power, Wear.Boon).
 * Saved by name: the order may change, names may not.
 */
public enum Charm {
    SHARPNESS("Sharpness", On.ARMS, 5, 20, 8, "{} % more damage with every hit", 0xffd0d8e8),
    SMITE("Smite", On.ARMS, 4, 18, 15, "{} % more damage to bonelings and wraiths", 0xffffe8a0),
    BANE("Beastbane", On.ARMS, 4, 18, 15, "{} % more damage to animals and crawling things", 0xffb8d878),
    KEEN("Keen Edge", On.ARMS, 3, 30, 7, "{} % chance that a hit does double damage", 0xffff9a6a),
    FLAME("Flame", On.ARMS, 3, 30, 25, "{} % chance to set the target on fire", 0xffff7a30),
    FROST("Frostbite", On.ARMS, 3, 30, 25, "{} % chance to freeze the target slow", 0xff9adcff),
    VENOM("Venom", On.ARMS, 3, 28, 25, "{} % chance to poison the target", 0xffa0e050),
    SHOVE("Knockback", On.ARMS, 3, 15, 35, "Hits push {} % harder", 0xffd8c0a0),
    HASTE("Swift Strikes", On.MELEE, 3, 32, 7, "Swings {} % faster", 0xff7af0e0),
    DIG("Efficiency", On.DIGGERS, 5, 18, 25, "Digs and chops {} % faster", 0xfff0c860),
    PROSPECT("Prospecting", On.DIGGERS, 3, 40, 15, "{} % chance that ore gives twice as much", 0xffffd25a),
    STURDY("Sturdiness", On.ALL, 3, 22, 25, "Wears out {} % slower", 0xffa8b0b8),
    GUARD("Protection", On.WORN, 4, 20, 3, "{} % less harm from every blow", 0xff8ab0e8),
    FIREWARD("Fire Ward", On.WORN, 3, 18, 12, "{} % less harm from fire, and flames die sooner", 0xffff8a5a),
    SPELLWARD("Spell Ward", On.WORN, 3, 22, 10, "{} % less harm from magic", 0xffc08aff),
    RENEWAL("Second Wind", On.CHEST, 3, 40, 1, "Below a third of your health, wounds close at speed {}", 0xffff8aa8),
    MAGNET("Magnetism", On.LEGS, 3, 20, 2, "Things on the ground come to you from {} m farther", 0xffe86a6a),
    LEAP("Leaping", On.FEET, 3, 24, 20, "Jump {} % higher, and falls hurt that much less", 0xffb0f0b0),
    GILLS("Deep Breath", On.HEAD, 3, 18, 100, "Hold your breath {} % longer", 0xff5ab8e8),
    OWL("Night Eyes", On.HEAD, 2, 35, 1, "A soft light in the dark that only you carry, strength {}", 0xffd8f0a8);

    /** What an enchantment can go on. */
    public enum On { ARMS("Weapons and tools"), MELEE("Weapons and tools you swing"), DIGGERS("Pickaxes, axes, shovels, hammers"), ALL("Everything"), WORN("Armor and clothes"), HEAD("Head"), CHEST("Chest"), LEGS("Legs"), FEET("Feet"); public final String label; On(String l) { label = l; } }
    public static final Charm[] LIST = values(); public static final String[] ROMAN = {"", "I", "II", "III", "IV", "V"};
    public final String title, about; public final On on; public final int top, base, color; /** How much one level brings. */ public final double step;
    Charm(String t, On o, int top, int base, double step, String about, int color) { title = t; on = o; this.top = top; this.base = base; this.step = step; this.about = about; this.color = color; }
    /** What it does at a level. */ public String text(int l) { return about.replace("{}", String.valueOf((int) Math.round(step * l))); }
    /** Enchantment Points for going from the level before to this one: every level asks for much more, and clever heads need less. */
    public int cost(int level, int[] skills) { return (int) Math.round(base * Math.pow(level, 1.55) * Math.max(.6, 1 - (skills[Skill.INTELLIGENCE.ordinal()] - 10) * .03)); }

    public boolean fits(Tool t) { return switch (on) { case ARMS, ALL -> true; case MELEE -> !t.type.gun(); case DIGGERS -> t.type.digs() || t.type == Items.Type.GREATAXE; default -> false; }; }
    public boolean fits(Wear w) { return switch (on) { case WORN, ALL -> true; case HEAD -> w.slot == Wear.Slot.HEAD; case CHEST -> w.slot == Wear.Slot.CHEST; case LEGS -> w.slot == Wear.Slot.LEGS; case FEET -> w.slot == Wear.Slot.FEET; default -> false; }; }
    public boolean fits(Items.Stack s) { return s.tool != null ? fits(s.tool) : s.wear != null && fits(s.wear); }
    public static byte[] of(Items.Stack s) { return s.tool != null ? s.tool.charms : s.wear != null ? s.wear.charms : new byte[LIST.length]; }
    /** Share of blows, of ten thousand things, at this level: 0 to 1. */ double part(int l) { return step * l / 100; }

    /** Raises an enchantment on a thing to a level. */
    public static void put(Items.Stack s, Charm c, int l) { if (s.tool != null) put(s.tool, c, l); else if (s.wear != null) s.wear.charms[c.ordinal()] = (byte) l; }
    static void put(Tool t, Charm c, int l) { if (c == HASTE) t.weapon.speed *= (1 + c.part(l)) / (1 + c.part(t.charms[c.ordinal()])); t.charms[c.ordinal()] = (byte) l; }
    /** What was enchanted stays so when a thing is copied, upgraded or given a power. */
    static Tool keep(Tool from, Tool to) { for (Charm c : LIST) put(to, c, from.charms[c.ordinal()]); return to; }
    static Wear keep(Wear from, Wear to) { System.arraycopy(from.charms, 0, to.charms, 0, LIST.length); return to; }

    /** Names of what a thing carries, with levels, or an empty text. */
    public static String list(byte[] l) { StringBuilder s = new StringBuilder(); for (Charm c : LIST) if (l[c.ordinal()] > 0) s.append(s.isEmpty() ? "" : ", ").append(c.title).append(' ').append(ROMAN[l[c.ordinal()]]); return s.toString(); }

    // Saved behind the name of the thing, so that worlds from before there were enchantments still open.
    private static final char MARK = '\u0001';
    static String pack(String name, byte[] l) { StringBuilder s = new StringBuilder(name); for (Charm c : LIST) if (l[c.ordinal()] > 0) s.append(MARK).append(c.name()).append(' ').append(l[c.ordinal()]); return s.toString(); }
    /** The plain name; what follows it goes into the given levels. */
    static String unpack(String s, byte[] to) { String[] q = s.split(String.valueOf(MARK)); for (int i = 1; i < q.length; i++) for (Charm c : LIST) if (q[i].startsWith(c.name() + " ")) to[c.ordinal()] = (byte) Math.max(0, Math.min(c.top, Integer.parseInt(q[i].substring(c.name().length() + 1)))); return q[0]; }

    // ------------------------------------------------------------ at work
    /** Factor on the damage of a blow. */
    static double blow(Tool t, Actor to, Random r) {
        double k = 1 + SHARPNESS.part(t.charm(SHARPNESS)); if (to.kind == Actor.Kind.BONELING || to.kind == Actor.Kind.WRAITH) k += SMITE.part(t.charm(SMITE));
        if (beast(to.kind)) k += BANE.part(t.charm(BANE)); if (r.nextDouble() < KEEN.part(t.charm(KEEN))) k *= 2; return k;
    }
    private static boolean beast(Actor.Kind k) { return switch (k) { case SHEEP, BOAR, HEN, WOLF, DEER, COW, PIG, RABBIT, GATOR, HORSE, DONKEY, CAMEL, BEAR, CAT, WEAVER, SKITTER, QUEEN -> true; default -> false; }; }
    /** What a hit leaves behind. */
    static void mark(Tool t, Actor to, Random r) {
        if (r.nextDouble() < FLAME.part(t.charm(FLAME)) && to.m.wet() <= .3) to.burning(Math.max(to.burning(), 1.5 + t.charm(FLAME))); if (r.nextDouble() < FROST.part(t.charm(FROST))) to.frozen(Math.max(to.frozen(), 1.5 + t.charm(FROST)));
        if (r.nextDouble() < VENOM.part(t.charm(VENOM)) && to.kind != Actor.Kind.GOLEM && to.kind != Actor.Kind.BONELING && to.kind != Actor.Kind.GARGOYLE) to.poison(Math.max(to.poison(), 2 + 2 * t.charm(VENOM)));
    }
}
