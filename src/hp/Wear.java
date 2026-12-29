package hp;

import java.util.*;

/** A piece of clothing or armor: where it is worn, what it is made of, its rarity and its colour. */
public final class Wear {
    /** Place on the body with its share of a full suit's protection. */
    public enum Slot { HEAD("Head", .20, 2), CHEST("Chest", .40, 5), LEGS("Legs", .22, 3), FEET("Feet", .10, 2), CLOAK("Cloak", .08, 3), SHIELD("Shield", .12, 4); public final String label; public final double share; public final int parts; Slot(String l, double s, int p) { label = l; share = s; parts = p; } public static Slot at(int i) { return values()[Math.floorMod(i, 6)]; } }
    /** Cloth hangs, leather is stitched, plate is hammered: each line has its own cut. */
    public enum Line { CLOTH, LEATHER, PLATE }
    public final Slot slot; public final int made; public final Rarity rarity; public final Boon boon; public int used; /** Cloth colour, or -1 for the material's own. */ public int dye = -1; public String name; /** Levels of the enchantments on it, by number. */ public final byte[] charms = new byte[Charm.LIST.length];
    /** Extra effect of rare and better pieces. Saved by number: add new ones at the end. */
    public enum Boon { NONE("", ""), HEARTY("Hearty", "One more heart"), TIRELESS("Tireless", "More stamina"), ARCANE("Arcane", "More magic power"), SWIFT("Swift", "Run a little faster"), FEATHER("Featherfall", "Falls hurt far less"), THORNS("Thorned", "Attackers hurt themselves"), WARD("Warding", "Magic hurts less"), MENDING("Mending", "Mends itself"), VITAL("Vital", "You heal twice as fast"), LUCKY("Lucky", "Better finds"); public final String title, about; Boon(String t, String a) { title = t; about = a; } public static Boon at(int i) { Boon[] v = values(); return i < 0 || i >= v.length ? NONE : v[i]; } }
    public Wear(Slot s, int made, Rarity r, Boon b) { slot = s; this.made = Math.max(0, Math.min(Materials.GUARDS.length - 1, made)); rarity = r; boon = b; name = title(); }
    public Materials.Guard guard() { return Materials.GUARDS[made]; }
    public Line line() { int m = guard().mat(); return m == engine.anim.Sculpt.CLOTH ? Line.CLOTH : m == engine.anim.Sculpt.LEATHER || made == 3 ? Line.LEATHER : Line.PLATE; }
    private static final String[][] NAMES = {{"Hood", "Tunic", "Trousers", "Shoes", "Cloak", "Targe"}, {"Cap", "Jerkin", "Leggings", "Boots", "Mantle", "Buckler"}, {"Helm", "Cuirass", "Greaves", "Sabatons", "Warcloak", "Shield"}};
    private String title() { String b = guard().name() + " " + NAMES[line().ordinal()][slot.ordinal()]; return rarity == Rarity.LEGENDARY ? LEGEND[Math.floorMod(made * 7 + slot.ordinal() * 3 + boon.ordinal(), LEGEND.length)] + " " + NAMES[line().ordinal()][slot.ordinal()] : boon == Boon.NONE ? b : boon.title + " " + b; }
    private static final String[] LEGEND = {"Dawnwarden's", "Stormcrown", "Starwoven", "Wyrmguard", "Moonlit King's", "Ashen Saint's", "Tidecaller's", "Everwinter", "Sunforged", "Last Queen's", "Skybound", "Hollow Lord's"};
    /** Share of harm kept out by this piece. */ public double armor() { return guard().armor() * slot.share * rarity.might; }
    public int uses() { return (int) ((90 + 900 * guard().armor() * 2.2) * rarity.lasts); }
    public int color() { return dye >= 0 ? dye : guard().color(); }
    /** Light inside precious pieces, by their extra effect. */ public int glow() { return switch (boon) { case HEARTY -> 0xff5a5a; case TIRELESS -> 0x7af06a; case ARCANE -> 0x5aa8ff; case SWIFT -> 0x6af0ff; case FEATHER -> 0xf0f8ff; case THORNS -> 0xff5ab0; case WARD -> 0xb07aff; case MENDING -> 0xb0f05a; case VITAL -> 0xff9ac0; case LUCKY -> 0xffd25a; default -> rarity.color; }; } /** Colour of seams and fittings. */ public int trim() { return Gear.TRIM[rarity.ordinal()]; }
    public String key() { return "w" + slot.ordinal() + "/" + made + "/" + rarity.ordinal() + "/" + dye + "/" + boon.ordinal(); }
    /** Its name without anything special about it, such as Iron Helm. */ public String common() { return dye < 0 && rarity == Rarity.COMMON && boon == Boon.NONE ? name : new Wear(slot, made, Rarity.COMMON, Boon.NONE).name; }
    public Wear copy() { Wear w = new Wear(slot, made, rarity, boon); w.used = used; w.dye = dye; w.name = name; return Charm.keep(this, w); }
    /** A freshly made piece whose quality depends on luck. */
    public static Wear make(Slot s, int made, Rarity r, Random q) { return new Wear(s, made, r, r.ordinal() < 2 ? Boon.NONE : Boon.values()[1 + q.nextInt(Boon.values().length - 1)]); }
}
