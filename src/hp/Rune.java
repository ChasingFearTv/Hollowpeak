package hp;

import static hp.Items.*;

import hp.Items.Stack;
import java.util.Locale;

/**
 * Binding a learned power at the Enchanter. Weapons and tools carry powers, clothes and armor carry boons. The hero learns them from books and people,
 * or by unravelling a thing that has one, which destroys it. Common things are too plain to hold magic.
 */
public final class Rune {
    private Rune() { }
    /** What the altar wants beside pesoGems: item and amount. */
    public static int[] needs(Power p) {
        return switch (p) { case LEECH -> n(RUBY_GEM, 2); case GIANT -> n(CORE, 1); case ECHO -> n(AMBER_GEM, 4); case THUNDER -> n(SAPPHIRE_GEM, 2); case WIND -> n(FEATHER, 16); case QUICK -> n(SKY_BAR, 1); case FORTUNE -> n(DIAMOND_GEM, 2); case LASTING -> n(STAR_BAR, 1); case SUN -> n(LUMINITE_GEM, 4); case SPELL -> n(MOON_BAR, 1); default -> n(PESO, 0); };
    }
    public static int[] needs(Wear.Boon b) {
        return switch (b) { case HEARTY -> n(RUBY_GEM, 1); case TIRELESS -> n(AMBER_GEM, 3); case ARCANE -> n(MOON_BAR, 1); case SWIFT -> n(SKY_BAR, 1); case FEATHER -> n(Items.FEATHER, 10); case THORNS -> n(FANG, 6); case WARD -> n(NIGHTSHARD, 2); case MENDING -> n(Blocks.ANCIENTWOOD, 4); case VITAL -> n(HONEY, 8); case LUCKY -> n(DIAMOND_GEM, 1); default -> n(PESO, 0); };
    }
    private static int[] n(int item, int n) { return new int[]{item, n}; }
    /** Clever heads waste less: pesoGems for a piece of this rarity. */
    public static int price(Rarity r, int[] skills) { return (int) Math.round(new double[]{60, 60, 110, 180, 300}[r.ordinal()] * Math.max(.5, 1 - (skills[Skill.INTELLIGENCE.ordinal()] - 10) * .04)); }

    /** Why this power cannot go on this tool, or null when it can. */
    public static String no(Tool t, Power p) {
        if (t.rarity == Rarity.COMMON) return "Common things cannot hold magic"; if (t.has(p)) return "It is already " + p.title.toLowerCase(Locale.ROOT); if (t.type.gun() && (p == Power.WIND || p == Power.SPELL)) return "Not for guns"; if (p == Power.WIND && t.type == Type.DAGGERS) return "Too short for this"; return null;
    }
    public static String no(Wear w, Wear.Boon b) { return w.rarity == Rarity.COMMON ? "Common things cannot hold magic" : w.boon == b ? "It is already " + b.title.toLowerCase(Locale.ROOT) : null; }

    /** The same tool with another power. A legend keeps its name and its second power. */
    public static Stack enchant(Tool t, Power p) { Tool o = new Tool(t.type, t.head, t.handle, t.gem, t.rarity, p, t.power2); o.used = t.used; o.weapon.style = t.weapon.style; if (t.weapon.gun != null) o.weapon.gun.loaded = Math.min(t.weapon.gun.loaded, o.weapon.gun.magazine); if (t.rarity == Rarity.LEGENDARY) o.name = t.name; return new Stack(Charm.keep(t, o)); }
    public static Stack enchant(Wear w, Wear.Boon b) { Wear o = new Wear(w.slot, w.made, w.rarity, b); o.used = w.used; o.dye = w.dye; if (w.rarity == Rarity.LEGENDARY) o.name = w.name; return new Stack(Charm.keep(w, o)); }
}
