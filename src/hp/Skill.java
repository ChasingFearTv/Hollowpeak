package hp;

import java.util.Locale;

/**
 * The five skills of the hero. Everything a skill changes is worked out here, so the numbers on the screens are the numbers the game uses.
 * 10 is ordinary. Skills say how well the hero does things; how much health, stamina and magic there is comes from level-ups alone (see Growth).
 */
public enum Skill {
    STRENGTH("Strength", "Heavy blows, quick digging, armor that feels light", 0xffe8835a),
    DEXTERITY("Dexterity", "Quick hands, light feet and a steady aim", 0xff8ed46a),
    CONSTITUTION("Constitution", "Takes a beating and gets back up", 0xfff0626c),
    INTELLIGENCE("Intelligence", "Strong spells and a mind that clears quickly", 0xff6ab0ff),
    CHARISMA("Charisma", "Good prices, lucky finds and quick friends", 0xfff2c14e);

    /** Where every skill starts, how high a new hero may go in one, and the points a new hero can spend. */
    public static final int LOW = 8, HIGH = 16, POINTS = 15;
    public static final Skill[] ALL = values();
    public final String title, about; public final int color;
    Skill(String title, String about, int color) { this.title = title; this.about = about; this.color = color; }

    private static double by(int value, double step) { return Math.max(.1, 1 + (value - 10) * step); }
    private int in(int[] skills) { return skills[ordinal()]; }

    // strength
    public static double melee(int[] s) { return by(STRENGTH.in(s), .05); }
    public static double dig(int[] s) { return by(STRENGTH.in(s), .04); }
    /** How heavy armor feels. */ public static double weight(int[] s) { return Math.max(.2, 1 - (STRENGTH.in(s) - 10) * .05); }
    // dexterity
    public static double shot(int[] s) { return by(DEXTERITY.in(s), .05); }
    public static double hands(int[] s) { return Math.min(1.6, by(DEXTERITY.in(s), .02)); }
    public static double feet(int[] s) { return Math.min(1.3, by(DEXTERITY.in(s), .01)); }
    // constitution
    /** Share of any harm that is felt. */ public static double hurt(int[] s) { return 1 / by(CONSTITUTION.in(s), .04); }
    public static double breath(int[] s) { return by(CONSTITUTION.in(s), .04); }
    public static double food(int[] s) { return by(CONSTITUTION.in(s), .05); }
    // intelligence
    public static double spell(int[] s) { return by(INTELLIGENCE.in(s), .05); }
    public static double clear(int[] s) { return by(INTELLIGENCE.in(s), .06); }
    /** How long spells rest. */ public static double rest(int[] s) { return 1 / by(INTELLIGENCE.in(s), .03); }
    // charisma
    public static double price(int[] s) { return Math.max(.6, 1 - (CHARISMA.in(s) - 10) * .012); }
    public static double luck(int[] s) { return (CHARISMA.in(s) - 10) * .12; }
    public static double trust(int[] s) { return by(CHARISMA.in(s), .08); }

    /** What a value of this skill means, in plain numbers. */
    public String[] effects(int value) {
        int[] s = {10, 10, 10, 10, 10}; s[ordinal()] = value;
        return switch (this) {
            case STRENGTH -> new String[]{say("Melee damage", melee(s)), say("Digging", dig(s)), say("Armor weight", weight(s))};
            case DEXTERITY -> new String[]{say("Gun damage", shot(s)), say("Attack speed", hands(s)), say("Running", feet(s))};
            case CONSTITUTION -> new String[]{say("Harm taken", hurt(s)), say("Stamina returns", breath(s)), say("Food heals", food(s))};
            case INTELLIGENCE -> new String[]{say("Spell power", spell(s)), say("Mana returns", clear(s)), say("Spell rest", rest(s))};
            case CHARISMA -> new String[]{say("Shop prices", price(s)), say("Rare finds", rare(luck(s)) / rare(0)), say("Trust grows", trust(s))};
        };
    }
    private static double rare(double luck) { double t = 0; for (Rarity r : Rarity.values()) if (r.ordinal() >= 2) t += r.chance(luck); return t; }
    private static String say(String what, double factor) { long p = Math.round((factor - 1) * 100); return p == 0 ? what + " as usual" : String.format(Locale.ROOT, "%s %s%d %%", what, p > 0 ? "+" : "\u2212", Math.abs(p)); }
}
