package hp;

/** Every spell with its rarity, cost and rest. Taught by a spell book; reading another copy makes it stronger. Saved by number: add new ones at the end. */
public enum Spell {
    BOLT("Spark Bolt", Rarity.COMMON, 5, .35, 0x8fd8ff, "A quick bolt that bends towards enemies."),
    WISP("Lantern Wisp", Rarity.COMMON, 8, 2, 0xffe08a, "A light that follows you for two minutes."),
    FIREBALL("Fireball", Rarity.UNCOMMON, 14, 1.2, 0xff7a30, "Bursts into flames where it lands."),
    MEND("Mend", Rarity.UNCOMMON, 18, 8, 0x7af08a, "Heals you over a few seconds."),
    STONESKIN("Stoneskin", Rarity.UNCOMMON, 16, 16, 0xc8b89a, "Halves the harm you take for a while."),
    FROSTRING("Frost Ring", Rarity.RARE, 20, 6, 0xa8e4ff, "A ring of ice that freezes everything around you."),
    GALE("Gale Leap", Rarity.RARE, 14, 3, 0xc8ffe8, "Wind throws you high up and pushes enemies away."),
    CHAIN("Chain Lightning", Rarity.VERY_RARE, 24, 3, 0xb8a0ff, "Jumps from one enemy to the next."),
    BLINK("Blink", Rarity.VERY_RARE, 12, 1.5, 0xe08aff, "Steps through space to where you look."),
    STARFALL("Starfall", Rarity.LEGENDARY, 46, 14, 0xffc860, "Calls burning stars down on a wide place."),
    STILLNESS("Stillness", Rarity.LEGENDARY, 40, 24, 0xfff0c0, "Time almost stops for everyone but you."),
    ICE_LANCE("Ice Lance", Rarity.UNCOMMON,11,1.5,0x9eefff,"A shard of ice that freezes its target."),
    TEMPEST("Tempest",Rarity.VERY_RARE,30,9,0xc8baff,"Shocks nearby enemies and interrupts their attacks."),
    PURIFY("Purify",Rarity.RARE,18,12,0x8affbb,"Clears poison, bleeding, fire and webs.");
    public final String title, about; public final Rarity rarity; public final double mana, rest; public final int color;
    Spell(String t, Rarity r, double m, double c, int col, String a) { title = t; rarity = r; mana = m; rest = c; color = col; about = a; }
    /** Item number of the book that teaches it. */ public int book() { return Items.BOOK0 + ordinal(); }
    public static Spell of(int item) { int i = item - Items.BOOK0; return i >= 0 && i < values().length ? values()[i] : null; }
}
