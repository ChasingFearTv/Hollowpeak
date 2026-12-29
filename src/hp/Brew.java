package hp;

import static hp.Blocks.*;
import static hp.Items.*;
import static hp.Perk.Bonus.*;

import java.util.Locale;

/**
 * Potions for the cauldron. Every one is made from things that share its nature, so a curious cook can find it without a recipe:
 * the hint says what kind of things to look for. A brew fills two bottles. Saved by name.
 */
public enum Brew {
    HEALING("Healing Draught", 0xff5a6a, 0, null, 0, "Gives back 14 health over a few seconds", "What bees and bushes make, stirred until it blushes.", BERRIES, 4, HONEY, 1),
    STARWATER("Starwater", 0x6aa8ff, 0, null, 0, "Gives back 45 magic power", "A flower that opens at midnight and a fruit that glows by itself.", MOONBLOOM, 1, GLOWFRUIT, 1),
    OXBLOOD("Ox Blood", 0xc8342a, 180, MELEE, .30, "Blows hit {30} % harder", "Something red from the hunt, something red from the meadow.", MEAT, 1, FL_RED, 2),
    BARKSKIN("Barkskin Brew", 0x8a7a4a, 180, HARM, .25, "Harm is {25} % smaller", "What bends in the forest shade, and what does not bend at all.", FERN, 3, BONES, 1),
    HAREFOOT("Harefoot", 0xf0d050, 180, SPEED, .18, "You run {18} % faster", "Light as a hen, bright as noon.", FEATHER, 2, FL_YELLOW, 2),
    OWL("Owl Eyes", 0x9ae06a, 420, null, 0, "Light surrounds you in the dark", "A lamp that grows in caves and a root that is good for the eyes.", GLOWCAP, 2, Props.CARROT, 2),
    OTTER("Otter Oil", 0x4ac0c8, 300, SWIM, .80, "You swim {80} % faster and hold your breath longer", "Three things that never saw dry land.", FISH, 1, REED, 2, LILY, 1),
    CLIFFMILK("Cliff Milk", 0xf0ece0, 300, CLIMB, .45, "Climbing costs {45} % less stamina", "The purple of the high moor and the crown of one who walks there.", HEATHER, 2, ANTLER, 1),
    FOX("Lucky Fox", 0xff9a3a, 420, LUCK, 2, "Rarer finds everywhere", "Old sunlight turned to stone, and three pieces of sky.", AMBER_GEM, 1, FL_BLUE, 3),
    GRAVEMIST("Grave Mist", 0xa8a0c8, 25, null, 0, "Nobody can see you until you strike", "What is left of us, what grows on it, and the flower of the dead hour.", BONES, 2, SHROOM, 1, MOONBLOOM, 1),
    DELVER("Delver's Fire", 0xff7a2a, 300, DIG, .50, "You dig {50} % faster", "Breakfast for a miner: grain, something sweet, and a pinch of the seam.", Props.WHEAT, 2, HONEY, 1, COALS, 2),
    CLEARHEAD("Clear Head", 0xd8f0ff, 420, LEARN, .50, "You gain {50} % more experience", "White for quiet, blue for far away, honey for patience.", FL_WHITE, 2, FL_BLUE, 1, HONEY, 1);

    public static final Brew[] ALL = values();
    /** Bottles from one pot. */ public static final int BOTTLES = 2;
    public final String title, about, hint; public final int color; /** Seconds it lasts, 0 for those that work at once. */ public final double lasts;
    public final Perk.Bonus bonus; public final double strength; /** Item and amount for every ingredient. */ public final int[][] in;

    Brew(String title, int color, double lasts, Perk.Bonus bonus, double strength, String about, String hint, int... in) {
        this.title = title; this.color = color; this.lasts = lasts; this.bonus = bonus; this.strength = strength; this.hint = hint; this.about = about.replaceAll("[{}]", "");
        this.in = new int[in.length / 2][]; for (int i = 0; i < this.in.length; i++) this.in[i] = new int[]{in[i * 2], in[i * 2 + 1]};
    }
    public int item() { return BREW0 + ordinal(); }
    public static Brew of(int item) { return item >= BREW0 && item < BREW0 + ALL.length ? ALL[item - BREW0] : null; }
    /** "3 minutes", "25 seconds" or "at once". */
    public String time() { return lasts == 0 ? "at once" : lasts < 60 ? (int) lasts + " seconds" : String.format(Locale.ROOT, "%.0f minutes", lasts / 60); }
    /** Does exactly this lie in the pot (at least the right amounts and nothing else)? */
    public boolean fits(Stack[] pot) {
        int kinds = 0; for (Stack s : pot) if (s != null) { kinds++; boolean ok = false; for (int[] q : in) ok |= Items.fits(q[0], s.id) && s.n >= q[1]; if (!ok) return false; }
        return kinds == in.length;
    }
    /** The same things, but too few of them. */
    public boolean nearly(Stack[] pot) {
        int kinds = 0; for (Stack s : pot) if (s != null) { kinds++; boolean ok = false; for (int[] q : in) ok |= Items.fits(q[0], s.id); if (!ok) return false; }
        return kinds == in.length;
    }
}
