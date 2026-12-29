package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import java.util.*;

/** The five steps of loot, from plain to legendary: their colours, how much stronger things get, and how often each turns up. */
public enum Rarity {
    COMMON("Common", 0xb8bcc0, 1, 1), UNCOMMON("Uncommon", 0x5fd068, 1.10, 1.2), RARE("Rare", 0x4a9cff, 1.22, 1.5), VERY_RARE("Very rare", 0xb46aff, 1.36, 2), LEGENDARY("Legendary", 0xffa030, 1.55, 3);
    public final String label; public final int color; /** Damage or protection, and how long it lasts. */ public final double might, lasts;
    Rarity(String l, int c, double m, double d) { label = l; color = c; might = m; lasts = d; }
    /** How strongly things of this step glow: nothing for common, everything for legendary. */ public float glow() { return new float[]{0, .30f, .50f, .74f, 1}[ordinal()]; } /** The same light for things in the world, see Bodies.aura. */ public int aura() { return engine.gfx.Bodies.aura(ordinal(), color); }
    public int argb() { return 0xff000000 | color; }
    public static Rarity at(int i) { return values()[Math.max(0, Math.min(4, i))]; }
    /** Luck 0 is everyday loot; each point makes good finds likelier. Chances at luck 0: 65, 26, 8, 0.95 and 0.05 percent. */
    public static Rarity roll(Random r, double luck) { double x = Math.pow(r.nextDouble(), 1 / (1 + Math.max(-.6, luck) * .75)), leg = .9995 - Math.min(.002, Math.max(0,luck) * .00012); return x > leg ? LEGENDARY : x > .99 ? VERY_RARE : x > .91 ? RARE : x > .65 ? UNCOMMON : COMMON; }
    /** How likely roll() is to give exactly this step. */
    public double chance(double luck) { double e = 1 + Math.max(-.6, luck) * .75; double[] t = {0, .65, .91, .99, .9995 - Math.min(.002, Math.max(0,luck) * .00012), 1}; return Math.pow(t[ordinal() + 1], e) - Math.pow(t[ordinal()], e); }
    private static final Rarity[] OF = new Rarity[COUNT];
    private static void set(Rarity q, int... ids) { for (int i : ids) OF[i] = q; }
    static {
        Arrays.fill(OF, COMMON);
        for (Home.Piece h : Home.ALL) OF[h.id()] = h.step(); for (Trinket t : Trinket.ALL) OF[t.item] = t.rarity; set(RARE, GRAVEBELL); set(UNCOMMON, DROWSE, MENDING, QUILTS, IRON_BAR, RAW_GOLD, GOLD_BAR, AMBER_GEM, HIDE, GLIDER, BOAT, POWDER, SHOT, SHELLS, TONIC, PIE, LANTERN, M_IRON, M_COPPER, CRYSTAL_CYAN, CRYSTAL_PINK, RUNESTONE, MARBLE, BED, ANTLER, GLOWCAP, ROOF_TEAL);
        set(RARE, RUBY_GEM, SAPPHIRE_GEM, LUMINITE_GEM, RAW_EMBER, EMBER_BAR, RAW_FROST, FROST_BAR, RAW_MOON, MOON_BAR, RAW_SKY, SKY_BAR, NIGHTSHARD, ANCIENTWOOD, LAMP, M_GOLD, MOONBLOOM); set(VERY_RARE, DIAMOND_GEM, CORE, M_DIAMOND); set(LEGENDARY, RAW_STAR, STAR_BAR, SHADEHEART, WINTERHEART, CINDERHEART);
    }
    /** Potions: those that work at once are common work, invisibility and luck are not. */ private static Rarity of(Brew b) { return switch (b) { case GRAVEMIST, FOX -> RARE; default -> UNCOMMON; }; }
    public static Rarity of(int id) { Brew b = Brew.of(id); if (b != null) return of(b); Spell s = Spell.of(id); return s != null ? s.rarity : id < 0 || id >= COUNT ? COMMON : OF[id]; }
    public static Rarity of(Items.Stack s) { return s == null ? COMMON : s.id == PESO ? at(Peso.step(s.n)) : s.tool != null ? s.tool.rarity : s.wear != null ? s.wear.rarity : of(s.id); }
}
