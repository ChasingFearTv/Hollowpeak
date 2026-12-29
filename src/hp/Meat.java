package hp;

/**
 * The meat of every animal, raw and roasted. Potions, quests, hunters and hungry predators take any of them where they ask for "raw meat" or
 * "roast meat" (see Items.fits). Eaten raw it heals a little, roasted a lot. Item ids: raw = MEAT0 + 2 * ordinal, roasted = one more. Append only.
 */
public enum Meat {
    MUTTON("Raw Mutton", "Roast Mutton", "Sheep", 1, 4, Cut.CHOP, 0xc8504c, 0x96542c),
    BOAR("Raw Boar Meat", "Boar Roast", "Boars", 1.5, 5, Cut.HAUNCH, 0xa83a3c, 0x7a3e22),
    VENISON("Raw Venison", "Roast Venison", "Deer", 1.5, 5, Cut.HAUNCH, 0x9c2c3a, 0x82421e),
    CHICKEN("Raw Chicken", "Roast Chicken", "Hens", 1, 3, Cut.LEG, 0xf0b8a0, 0xc8823a),
    BEEF("Raw Beef", "Steak", "Cows", 2, 6, Cut.STEAK, 0xc43a3e, 0x7c4426),
    PORK("Raw Pork", "Roast Pork", "Pigs", 1.5, 5, Cut.CHOP, 0xe88c86, 0xb87238),
    RABBIT("Raw Rabbit", "Roast Rabbit", "Rabbits", 1, 3, Cut.LONG_LEG, 0xe09a8c, 0xb06a30),
    GATOR("Raw Alligator", "Grilled Alligator", "Alligators, who lie at the water in marshes and jungles", 2, 7, Cut.TAIL, 0xf0c8b4, 0xd09450),
    DONKEY("Raw Donkey Meat", "Roast Donkey", "Donkeys", 1, 4, Cut.ROLL, 0xb04a44, 0x8c5230),
    HORSE("Raw Horse Meat", "Horse Steak", "Horses", 1.5, 5, Cut.STEAK, 0x9e2c34, 0x6c3a22),
    CAMEL("Raw Camel Meat", "Roast Camel", "Camels, in the desert and the badlands", 2, 6, Cut.ROLL, 0xbc5648, 0x9c6234),
    BEAR("Raw Bear Meat", "Bear Roast", "Bears, in deep woods and mountains", 2, 7, Cut.HAUNCH, 0x8c2830, 0x5c301c);

    /** What the piece looks like. */
    public enum Cut { HAUNCH, LEG, LONG_LEG, STEAK, CHOP, ROLL, TAIL }

    public static final int MEAT0 = 338, KINDS = 12;
    public static final Meat[] ALL = values();
    public final String raw, roast, from;
    /** Hearts it gives back. */ public final double rawHearts, roastHearts;
    public final Cut cut;
    public final int rawColor, roastColor;

    Meat(String raw, String roast, String from, double rawHearts, double roastHearts, Cut cut, int rawColor, int roastColor) {
        this.raw = raw; this.roast = roast; this.from = from; this.rawHearts = rawHearts; this.roastHearts = roastHearts;
        this.cut = cut; this.rawColor = rawColor; this.roastColor = roastColor;
    }
    public int raw() { return MEAT0 + ordinal() * 2; }
    public int roast() { return raw() + 1; }

    /** The animal an item comes from, or null when it is no meat or nobody knows. */
    public static Meat of(int item) { return item >= MEAT0 && item < MEAT0 + KINDS * 2 ? ALL[(item - MEAT0) / 2] : null; }
    public static boolean raw(int item) { return item == Items.MEAT || of(item) != null && (item - MEAT0) % 2 == 0; }
    public static boolean roasted(int item) { return item == Items.ROAST || of(item) != null && (item - MEAT0) % 2 == 1; }
    /** What fire makes of it; everything that is no raw meat stays as it is. */
    public static int cook(int item) { return item == Items.MEAT ? Items.ROAST : raw(item) ? item + 1 : item; }
}
