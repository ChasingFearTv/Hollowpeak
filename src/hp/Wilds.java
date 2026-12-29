package hp;

import static hp.Actor.Kind.*;

import java.util.Random;

/** Which animals and predators live where, in what numbers, how shy they are, and the colours of their coats. */
public final class Wilds {
    private Wilds() { }
    private static Actor.Kind one(Random r, Actor.Kind... k) { return k[r.nextInt(k.length)]; }

    /** An animal for this biome (numbers as in Gen.BIOMES); near villages it is a farm animal. */
    static Actor.Kind grazer(int biome, boolean farm, Random r) {
        if (farm) return switch (biome) {
            case 4, Gen.BADLANDS -> one(r, CAMEL, CAMEL, DONKEY, HEN);
            case 7, 9 -> one(r, SHEEP, SHEEP, COW, HEN, DONKEY);
            default -> one(r, COW, COW, PIG, PIG, SHEEP, HEN, HEN, HORSE, DONKEY);
        };
        return switch (biome) {
            case 1, 2, 8 -> one(r, DEER, DEER, BOAR, RABBIT);
            case 3 -> one(r, DEER, HEN, SHEEP, RABBIT);
            case 4 -> CAMEL;
            case 5 -> one(r, HORSE, HORSE, BOAR, SHEEP, DONKEY, COW);
            case 6 -> one(r, BOAR, HEN, PIG);
            case 7, 9 -> one(r, DEER, SHEEP, SHEEP, RABBIT);
            case 10 -> one(r, HEN, SHEEP, DONKEY);
            case Gen.MARSH -> one(r, PIG, DEER, HEN);
            case Gen.MOOR -> one(r, SHEEP, SHEEP, RABBIT, HORSE);
            case Gen.ELDER, Gen.GLADE -> one(r, DEER, RABBIT);
            case Gen.BADLANDS -> one(r, CAMEL, DONKEY);
            case Gen.FIELDS -> one(r, COW, COW, HORSE, SHEEP, HEN, RABBIT);
            default -> one(r, SHEEP, COW, HEN, RABBIT, HORSE, DEER, PIG, BOAR);
        };
    }
    /** What hunts here, day and night. Null where the land is tame. */
    static Actor.Kind hunter(int biome, Random r) {
        return switch (biome) {
            case 1, 2, 8 -> one(r, WOLF, WOLF, BEAR);
            case 5, Gen.BADLANDS -> CAT;
            case 6 -> one(r, CAT, GATOR);
            case Gen.MARSH -> GATOR;
            case 7 -> one(r, WOLF, WOLF, CAT, BEAR);
            case 9 -> one(r, BEAR, CAT, WOLF);
            case Gen.ELDER -> one(r, BEAR, WOLF);
            case Gen.MOOR -> WOLF;
            case 4 -> r.nextInt(3) == 0 ? CAT : null;
            case 0, Gen.FIELDS -> r.nextInt(4) == 0 ? WOLF : null;
            default -> null;
        };
    }
    /** The great monsters of the open land. Ogres sleep there by day; the others only come out at night. */
    static Actor.Kind fiend(int biome, boolean night, Random r) {
        return switch (biome) {
            case 20,21 -> night ? one(r,WRAITH,BARROW,WEAVER) : null;
            case 22,26 -> night ? one(r,MOON,LYNX) : null;
            case 23,28 -> night ? one(r,OGRE,GARGOYLE) : null;
            case 24,29 -> night ? one(r,TROLL,LYNX) : null;
            case 25,30 -> night ? one(r,HOUND,MANTICORE) : null;
            case 27 -> night ? one(r,WEAVER,WIDOW,HAG) : null;
            case 1, 2 -> night ? one(r, OGRE, WEAVER, WRAITH, COLOSSUS) : one(r, OGRE, OGRE, COLOSSUS);
            case 6 -> night ? one(r, WEAVER, WEAVER, TROLL, TOAD) : r.nextInt(4) == 0 ? TOAD : null;
            case 7, 9 -> night ? one(r, TROLL, TROLL, OGRE, LYNX, LYNX) : r.nextInt(3) == 0 ? one(r, OGRE, LYNX) : null;
            case 8 -> night ? one(r, TROLL, OGRE, WEAVER) : OGRE;
            case 5, Gen.BADLANDS -> r.nextInt(3) == 0 ? one(r, BULL, MANTICORE) : night ? one(r, OGRE, TROLL, MANTICORE) : null;
            case Gen.MOOR -> night ? one(r, WRAITH, HOUND, HOUND, BARROW, TOLLKEEPER, SEXTON, SEXTON) : one(r, OGRE, BARROW);
            case Gen.MARSH -> night ? one(r, WRAITH, TROLL, HOUND, HAG, TOAD, TOAD) : r.nextInt(3) == 0 ? one(r, HAG, TOAD) : null;
            case Gen.ELDER -> night ? one(r, WEAVER, WRAITH, COLOSSUS, HAG, MOON) : r.nextInt(3) == 0 ? one(r, WEAVER, COLOSSUS, HAG) : null;
            case Gen.GLADE -> night ? one(r, WRAITH, WEAVER, MOON, MOON) : r.nextInt(4) == 0 ? MOON : null;
            case 0, 3, 4, Gen.FIELDS -> night && r.nextInt(3) == 0 ? one(r, OGRE, WRAITH, HOUND, TOLLKEEPER, GUTTER, GUTTER) : null;
            default -> null;
        };
    }
    /** And those of caves, by height above the bottom of the world. */
    static Actor.Kind lurker(double y, Random r) { return y < 70 ? one(r, TROLL, WEAVER, BULL, WRAITH, WAX, GUTTER, BASILISK, WIDOW, MANTICORE) : one(r, WEAVER, WEAVER, TROLL, SKITTER, WAX, GUTTER, GUTTER, BASILISK); }
    /** Whose smaller relatives live here. water: at the edge of water. */
    static Actor.Kind small(int biome, boolean night, boolean water, Random r) {
        if (biome == 10) return one(r, SALT, SALT, SALT, BASILISK); if (water && r.nextBoolean()) return swamp(biome) ? one(r, TOAD, HYDRA) : one(r, TOAD, SALT, HYDRA);
        return switch (biome) {
            case 1, 2 -> night ? one(r, HAG, COLOSSUS, HOUND, WIDOW, MOON) : one(r, COLOSSUS, HAG, BARROW); case 3 -> night ? one(r, MOON, SEXTON) : one(r, COLOSSUS, TOLLKEEPER);
            case 4 -> one(r, MANTICORE, BASILISK); case 5 -> night ? one(r, MANTICORE, HOUND) : one(r, MANTICORE, BARROW, TOLLKEEPER); case 6 -> one(r, TOAD, HYDRA, COLOSSUS);
            case 7, 9 -> one(r, LYNX, LYNX, DRAKE); case 8 -> night ? one(r, LYNX, HOUND, HAG) : one(r, LYNX, BARROW, COLOSSUS);
            case Gen.MARSH -> one(r, TOAD, TOAD, HYDRA, HAG); case Gen.MOOR -> night ? one(r, HOUND, SEXTON, LICH) : one(r, BARROW, BARROW, TOLLKEEPER); case Gen.ELDER -> night ? one(r, HAG, MOON, LICH, COLOSSUS) : one(r, HAG, COLOSSUS);
            case Gen.GLADE -> one(r, MOON, MOON, TOAD, COLOSSUS); case Gen.BADLANDS -> one(r, MANTICORE, BASILISK, BARROW); default -> night ? one(r, SEXTON, HOUND, TOLLKEEPER, GUTTER) : one(r, TOLLKEEPER, BARROW);
        };
    }
    /** Whose smaller relatives live under the ground. */ static Actor.Kind smallBelow(Random r) { return one(r, WAX, GUTTER, GUTTER, WIDOW, BASILISK, LICH); }
    /** A companion that likes this place, by name. */
    static String companion(int biome, boolean farm, boolean water, Random r) {
        String[] l = farm ? new String[]{"Hearth Corgi", "Loaf Cat", "Kettle Sprite", "Flour Mouse", "Stitch Beetle", "Quilt Moth", water ? "Pond Duck" : "Woolly Lamb"} : water ? new String[]{"Brook Otter", "Rain Peeper", "Pond Duck", "Brook Otter"}
            : switch (biome) { case 1, 2, 8, Gen.ELDER -> new String[]{"Button Dormouse", "Acorn Warden", "Thimble Hedgehog", "Truffle Pig", "Bookmark Owl"}; case 4, Gen.BADLANDS, 9 -> new String[]{"Teacup Wyrm"}; case 7, Gen.MOOR -> new String[]{"Woolly Lamb", "Bookmark Owl", "Teacup Wyrm"}; case 6, Gen.MARSH -> new String[]{"Rain Peeper", "Dew Gecko"}; default -> new String[]{"Honey Puff", "Dew Gecko", "Woolly Lamb", "Thimble Hedgehog", "Stitch Beetle", "Quilt Moth"}; };
        return l[r.nextInt(l.length)];
    }
    /** Do alligators live here? */
    static boolean swamp(int biome) { return biome == 6 || biome == Gen.MARSH; }
    /** How many of the great monsters come together. */ static int pack(Actor.Kind k, Random r) { return k == HOUND || k == GUTTER ? 2 + r.nextInt(2) : 1; }
    /** How many of them come together. */
    static int herd(Actor.Kind k, Random r) {
        return switch (k) {
            case BEAR, CAT -> 1;
            case BOAR, DONKEY, GATOR -> 1 + r.nextInt(2);
            case HOUND, GUTTER -> 2 + r.nextInt(2);
            case HORSE, CAMEL, WOLF -> 2 + r.nextInt(3);
            default -> 1 + r.nextInt(4);
        };
    }

    /** Two colours for every coat: the fur, and the mane, belly or patches. */
    private static final int[][]
        COWS = {{0xf4ece0, 0x2e2a2c}, {0xf4ece0, 0x8a4c2c}, {0xb06c3c, 0xf0e0c8}, {0x6a4030, 0x4a2c22}, {0x3c3436, 0xf0e8dc}},
        PIGS = {{0xf4b4a4, 0xf4b4a4}, {0xf4b4a4, 0x5c4640}, {0xe8a090, 0xf8c8b8}, {0x9a7464, 0x5a4038}},
        HARES = {{0xa88458, 0xd8c09a}, {0x8c8078, 0xc8c0b8}, {0x6c4c38, 0xb08c6c}, {0xe0cca8, 0xf8f0e0}}, WHITE = {{0xf6f4f0, 0xffffff}},
        HORSES = {{0x8e4c28, 0x2a1c18}, {0x40302c, 0x1e1818}, {0xd8a45c, 0xf4e8cc}, {0xb4b0ae, 0x5c585c}, {0xf0ece4, 0xe0d8cc}, {0x74381f, 0x8e4a28}, {0x292432, 0x817c92}, {0xc2784f, 0xffddab}, {0x9c8b80, 0x3b2f28}, {0xe8c6a2, 0x824129}},
        DONKEYS = {{0x8e8884, 0x3a3434}, {0x6e5648, 0x2c2220}, {0xb0a498, 0x5a4e48}},
        CAMELS = {{0xd0a468, 0x966838}, {0xb48450, 0x76502c}, {0xe4cca0, 0xae8a5a}},
        BEARS = {{0x5e4030, 0x9a7450}, {0x443028, 0x7a5a40}, {0x7c5638, 0xb88c5c}}, SNOWBEARS = {{0xeeeae0, 0xfaf6ec}},
        CATS = {{0xc89450, 0x7a4a24}, {0xb88448, 0x5e3a20}}, SNOWCATS = {{0xe0dcd8, 0x6c6a74}}, PANTHERS = {{0x34303c, 0x1c1a24}, {0xd07c34, 0x2c2020}};
    static int[] coat(Actor.Kind k, int biome, Random r) {
        boolean snow = biome == 7 || biome == 9;
        int[][] c = switch (k) {
            case COW -> COWS;
            case PIG -> PIGS;
            case HORSE -> HORSES;
            case DONKEY -> DONKEYS;
            case CAMEL -> CAMELS;
            case RABBIT -> snow ? WHITE : HARES;
            case BEAR -> snow ? SNOWBEARS : BEARS;
            case CAT -> snow ? SNOWCATS : biome == 6 ? PANTHERS : CATS;
            default -> null;
        };
        if (k == HORSE) return new int[]{c[r.nextInt(c.length)][0], c[r.nextInt(c.length)][1]};
        return c == null ? null : c[r.nextInt(c.length)];
    }

    /** From how far an animal runs from somebody who moves this fast and does not crouch. */
    static double wary(Actor.Kind k, double speed) {
        return switch (k) {
            case DEER -> speed > 5 ? 14 : speed > 2 ? 8 : 4;
            case RABBIT -> speed > 5 ? 10 : speed > 2 ? 6 : 2.5;
            case HORSE -> speed > 5 ? 7 : 0;
            default -> 0;
        };
    }
    /** From how far a predator goes for people when it is hungry. */
    static double reach(Actor.Kind k) {
        return switch (k) { case GOLEM -> 13; case OGRE, BULL -> 18; case DRAGON -> 30; case WEAVER -> 14; case SKITTER, QUEEN, MIMIC -> 15; case WOLF -> 20; case GATOR -> 8; case BEAR -> 6; case CAT, LYNX -> 24; case BARROW -> 14; case TOLLKEEPER -> 16; case HOUND -> 18; default -> 22; };
    }
    /** How far it follows them. */
    static double chase(Actor.Kind k) { return switch (k) { case GATOR -> 13; case BEAR -> 22; case DRAGON -> 110; case WEAVER, QUEEN, MIMIC -> 26; default -> 38; }; }
}
