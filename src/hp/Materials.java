package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import engine.anim.Sculpt;
import java.util.*;

/** What weapons, tools and armor can be made of: how each material looks, where it is found, and what it is good and bad at. The forge, the fight, armor and the guide all read this one table. */
public final class Materials {
    /** How a weapon hurts, and what a body is made of. */
    public enum Hit { CUT("cuts"), BLUNT("crushes"), PIERCE("stabs"); public final String verb; Hit(String v) { verb = v; } }
    public enum Body { FLESH("Beasts and raiders"), JELLY("Jellies"), BONE("Bones"), STONE("Golems"); public final String label; Body(String l) { label = l; } }
    /** Damage by hit (rows) and body (columns). */
    private static final double[][] VS = {{1.10, 1.25, .90, .65}, {1, .60, 1.40, 1.35}, {1.10, .80, .60, .70}};
    /** What a material does beyond its numbers. */
    public enum Trait { NONE, BURNS, CHIPS, SPARKS, RUSTS, SOFT, BRITTLE, BLEEDS, MENDS, SHATTERS, EMBER, FROST, MOON, LIGHT, HEAVY, VENOM, SHADE, WINTER, CINDER }
    /** Head: item, name in the weapon's name, tier for mining, dig speed, damage, uses, colour, surface, swing speed, damage against each Body, trait, strength, weakness. */
    public record Head(int item, String name, int tier, double speed, double damage, int uses, int color, int mat, double swing, double[] vs, Trait trait, String good, String bad) { }
    public record Handle(int item, String name, double speed, double damage, double uses, int color, int mat, double push, Trait trait, String good, String bad) { }
    /** As armor: damage kept out by a full suit, weight (slows and tires), and how much of each kind of harm gets through (cut, crush, stab, fire, frost). */
    public record Guard(int item, String name, int color, int mat, double armor, double weight, double[] lets, String good, String bad) { }
    /** Where a material comes from: item, what it is, where to look, and the tool that gets it. */
    public record Source(int item, String where, String how) { }

    private static final int METAL = 11, WOODY = 13, STONY = 14, BONY = 15, GLASSY = Sculpt.GLOSS, HIDEY = Sculpt.LEATHER, WOVEN = Sculpt.CLOTH;
    private static double[] v(double... d) { return d; }
    /** Order matters: tools are saved by number, so new materials go to the end. */
    public static final Head[] HEADS = {
        new Head(P_OAK, "Wooden", 1, 2.2, 3, 90, 0xa9824e, WOODY, 1.10, v(1, 1, 1, .7), Trait.BURNS, "Light and grows everywhere", "Dents on stone, burns away in fire"),
        new Head(COBBLE, "Stone", 2, 3.6, 4, 180, 0x8f8c88, STONY, .92, v(1, .9, 1.2, 1), Trait.CHIPS, "Heavy: breaks bones", "Slow to swing"),
        new Head(COPPER_BAR, "Copper", 3, 5, 5, 320, 0xd98452, METAL, 1, v(1, 1.35, 1, .8), Trait.SPARKS, "Sparks stun jellies", "Soft: stone wears it down twice as fast"),
        new Head(IRON_BAR, "Iron", 4, 6.4, 6.5, 620, 0xb8c0cc, METAL, 1, v(1, 1, 1, 1.1), Trait.RUSTS, "Reliable against everything", "Rusts: wears twice as fast in water"),
        new Head(GOLD_BAR, "Golden", 4, 10, 7.4, 820, 0xf0bc48, METAL, 1.04, v(1, 1, 1.35, .7), Trait.SOFT, "Digs fastest, scatters walking bones", "Bends: triple wear on golems"),
        new Head(DIAMOND_GEM, "Diamond", 5, 9, 8.5, 1600, 0x86e4ec, METAL, 1, v(1, 1, 1, 1.3), Trait.BRITTLE, "Cuts golems and every rock", "Heavy blows chip it: triple wear"),
        new Head(FANG, "Bonefang", 2, 3, 5, 260, 0xf0e6d0, BONY, 1.14, v(1.3, 1, .8, .6), Trait.BLEEDS, "Quick, and wounds keep bleeding", "Snaps on bone and stone"),
        new Head(ANCIENTWOOD, "Heartwood", 3, 5.5, 6, 500, 0x86935a, WOODY, 1.08, v(1, 1, 1.15, .85), Trait.MENDS, "Alive: mends itself over time", "Burns away in fire"),
        new Head(NIGHTSHARD, "Nightglass", 4, 6, 10.5, 480, 0x4c3280, GLASSY, 1.06, v(1.25, 1.2, .9, .4), Trait.SHATTERS, "The sharpest edge there is", "Shatters: four times the wear on bone and stone"),
        new Head(EMBER_BAR, "Emberite", 4, 8, 7.5, 800, 0xff6a2a, METAL, 1, v(1.15, 1.2, 1, 1), Trait.EMBER, "Sets enemies on fire", "Goes cold in water and snow: a quarter weaker"),
        new Head(FROST_BAR, "Froststeel", 4, 7, 7.5, 950, 0x9fd8ff, METAL, 1, v(1.1, 1.35, 1, 1), Trait.FROST, "Freezes enemies to a crawl", "Softens in hot lands: a quarter weaker"),
        new Head(MOON_BAR, "Moonsilver", 4, 7.5, 7.8, 850, 0xcdb8ff, METAL, 1.05, v(1, 1.1, 1.5, .9), Trait.MOON, "A third stronger at night and in caves", "Weaker in daylight"),
        new Head(SKY_BAR, "Skysilver", 4, 9, 6.8, 900, 0xc2f4e0, METAL, 1.25, v(1.05, 1.1, 1, .75), Trait.LIGHT, "Feather-light: very fast, hardly tires you", "Barely pushes, glances off golems"),
        new Head(STAR_BAR, "Starmetal", 6, 10, 11.5, 2600, 0x6a52e0, METAL, .84, v(1.1, 1.1, 1.1, 1.5), Trait.HEAVY, "Strongest of all: smashes golems and guards", "So heavy that it swings slowly and tires you"),
        new Head(OGREBONE, "Ogrebone", 3, 4, 8, 520, 0xe0d2b0, BONY, .86, v(1, .8, 1.3, 1.15), Trait.HEAVY, "Enormous weight: breaks bones and guards", "Slow, and it tires you"),
        new Head(VENOMFANG, "Venomfang", 3, 3, 6, 420, 0x9cc05a, BONY, 1.16, v(1.15, .9, .7, .5), Trait.VENOM, "Quick, and poisons everything with blood", "Useless on stone and bone"),
        new Head(DRAGONTOOTH, "Dragontooth", 5, 8, 10.8, 1900, 0xf4ead2, BONY, 1.06, v(1.25, 1.1, 1.1, 1.05), Trait.BLEEDS, "Bites through everything, and wounds keep bleeding", "Somebody has to take it from a dragon"),
        new Head(SHADEHEART, "Shadeheart", 6, 11, 12.8, 3400, 0x4a3c78, METAL, 1.06, v(1.25, 1.15, 1.05, 1.3), Trait.SHADE, "Dark magic: drinks life with every blow, and strikes harder at night", "Walking bones have little life to give"),
        new Head(WINTERHEART, "Winterheart", 6, 10.5, 12.4, 3600, 0x86d4f4, METAL, 1.02, v(1.2, 1.45, 1.1, 1.05), Trait.WINTER, "Ice: freezes whatever it hits and everybody close by", "Golems hardly feel the cold"),
        new Head(CINDERHEART, "Cinderheart", 6, 12, 13.2, 3200, 0xff7a2c, METAL, 1, v(1.3, 1.2, 1.2, 1), Trait.CINDER, "Fire: sets enemies ablaze, and every third blow bursts into flames", "Dragons and other children of the fire only laugh")};
    public static final Handle[] HANDLES = {
        new Handle(STICK, "Stick", 1, 1, 1, 0x7a5638, WOODY, 1, Trait.NONE, "Costs next to nothing", "Nothing special"),
        new Handle(BONES, "Bone", 1.15, 1, .85, 0xdccfae, BONY, 1, Trait.NONE, "Quick in the hand", "Cracks early"),
        new Handle(COPPER_BAR, "Copper rod", 1.05, 1.08, 1.4, 0xb86a42, METAL, 1, Trait.NONE, "Sturdy", "Nothing special"),
        new Handle(IRON_BAR, "Iron rod", .94, 1.2, 1.9, 0x767e8c, METAL, 1.1, Trait.NONE, "Strong and lasting", "Heavy: slower"),
        new Handle(ANTLER, "Antler grip", 1, 1.12, .95, 0xb89a70, BONY, 1.35, Trait.NONE, "Firm grip: throws enemies back", "Wears a little sooner"),
        new Handle(ANCIENTWOOD, "Heartwood haft", 1.05, 1.05, 1.5, 0x6f7a48, WOODY, 1, Trait.MENDS, "Mends the whole weapon slowly", "Burns away in fire"),
        new Handle(SKY_BAR, "Skysilver rod", 1.22, .95, 1.3, 0xb2e6d2, METAL, .8, Trait.LIGHT, "Very light and quick", "Less weight behind each blow"),
        new Handle(MOON_BAR, "Moonsilver rod", 1.08, 1.12, 1.5, 0xb8a6ea, METAL, 1, Trait.NONE, "Good at everything", "Hard to come by"),
        new Handle(SINEW, "Sinew grip", 1.10, 1.08, 1.7, 0x7c8c6c, HIDEY, 1.05, Trait.MENDS, "Mends the whole weapon slowly", "Smells of troll"),
        new Handle(MIMICWOOD, "Mimicwood grip", 1.05, 1.10, 1.3, 0x8c5a34, WOODY, 1, Trait.NONE, "Smells out gems: foes drop half as many pesoGems again", "Now and then it chews")};
    /** Armor lines from cloth to starmetal; lets: cut, crush, stab, fire, frost. */
    public static final Guard[] GUARDS = {
        new Guard(FIBER, "Linen", 0xd8c8a0, WOVEN, .04, .0, v(1, 1, 1, 1.2, 1.1), "Weighs nothing", "Hardly protects, catches fire"),
        new Guard(WOOL, "Woollen", 0xe8e0d0, WOVEN, .07, .02, v(1, .9, 1, 1.25, .55), "Keeps the cold out", "Catches fire"),
        new Guard(HIDE, "Leather", 0x8a5c3a, HIDEY, .13, .05, v(.95, .95, 1.05, 1.05, .85), "Tough and quiet", "Arrows and fangs go through"),
        new Guard(BONES, "Bone", 0xdccfae, BONY, .16, .08, v(.8, 1.3, .8, .9, 1), "Turns blades and points", "Shatters under hammers"),
        new Guard(COPPER_BAR, "Copper", 0xd98452, METAL, .20, .12, v(.95, 1, 1, .95, 1.1), "Cheap plate", "Dents easily, cold in winter"),
        new Guard(IRON_BAR, "Iron", 0xb8c0cc, METAL, .28, .18, v(.9, 1, .95, 1, 1.1), "Solid all round", "Heavy, rusts in water"),
        new Guard(GOLD_BAR, "Golden", 0xf0bc48, METAL, .32, .20, v(1, 1.1, 1, .8, .8), "Turns magic, fire and frost aside", "Soft under hammers, and heavy"),
        new Guard(ANCIENTWOOD, "Heartwood", 0x86935a, WOODY, .22, .09, v(1, .8, .95, 1.35, .9), "Mends itself, swallows blows", "Burns"),
        new Guard(NIGHTSHARD, "Nightglass", 0x4c3280, GLASSY, .35, .12, v(.7, 1.45, .9, .8, 1), "Blades slide off", "Hammers shatter it"),
        new Guard(EMBER_BAR, "Emberite", 0xff6a2a, METAL, .30, .15, v(1, 1, 1, .15, 1.3), "Fire cannot hurt you, attackers get burned", "Cold bites"),
        new Guard(FROST_BAR, "Froststeel", 0x9fd8ff, METAL, .32, .16, v(.95, 1, .95, 1.35, .1), "Frost cannot hurt you", "Weak to fire"),
        new Guard(MOON_BAR, "Moonsilver", 0xcdb8ff, METAL, .34, .10, v(.95, 1, .95, .85, .85), "Light plate, heals you a little at night", "Rare"),
        new Guard(SKY_BAR, "Skysilver", 0xc2f4e0, METAL, .30, .02, v(1, 1.15, 1, 1, .9), "Weighs nothing, softens falls", "Hammers dent it"),
        new Guard(DIAMOND_GEM, "Diamond", 0x86e4ec, GLASSY, .36, .20, v(.8, 1.15, .75, .9, .9), "Nearly nothing cuts it", "Heavy, cracks under hammers"),
        new Guard(STAR_BAR, "Starmetal", 0x6a52e0, METAL, .44, .24, v(.9, .85, .9, .8, .8), "The best protection there is", "Very heavy"),
        new Guard(MOONBLOOM, "Moonweave", 0x8f86d8, WOVEN, .21, .0, v(1, 1, 1, 1.05, .8), "Light as air, magic comes back sooner", "Little help against steel"),
        new Guard(LUMINITE_GEM, "Lumisilk", 0xe6e2f4, WOVEN, .24, .0, v(.95, 1, 1, .7, .7), "Woven light: cloth that turns fire and frost", "Heavy blows still bruise"),
        new Guard(FANG, "Direhide", 0x54485a, HIDEY, .24, .06, v(.85, .95, 1, 1.05, .7), "Thick hide that hardly slows you", "Fire bites through it"),
        new Guard(SILK, "Silken", 0xe8e8f0, WOVEN, .19, .0, v(.85, 1.1, .8, 1.3, .9), "Points and blades catch in the threads", "Burns like paper"),
        new Guard(CHITIN, "Chitin", 0xb4702c, METAL, .27, .07, v(.85, 1.25, .85, 1.1, 1), "Light plate that turns blades and points", "Hammers crack it"),
        new Guard(WRAITHCLOTH, "Wraith", 0x4a5270, WOVEN, .28, .0, v(.9, .9, .9, 1, .6), "Foes hear you much later", "Not much between you and a hammer"),
        new Guard(DRAGONSCALE, "Dragonscale", 0xa84030, METAL, .40, .08, v(.8, .95, .85, .05, .6), "As good as starmetal, light, and fire cannot get through", "Dragons take it personally"),
        new Guard(LIVINGSTONE, "Living Stone", 0x9a9c98, STONY, .42, .26, v(.7, 1.05, .7, .6, .8), "Mends itself, and hardly notices blades", "Very heavy"),
        new Guard(P_OAK, "Wooden", 0xa9824e, WOODY, .11, .06, v(.95, .95, 1.05, 1.35, .9), "Carved in an afternoon, better than a shirt", "Burns, and points go through"),
        new Guard(COBBLE, "Stone", 0x8f8c88, STONY, .19, .22, v(.8, 1.1, .8, .9, .95), "Blades and points glance off", "Heavy, cracks under hammers"),
        new Guard(SHADEHEART, "Shadeheart", 0x4a3c78, METAL, .50, .10, v(.85, .9, .85, .7, .7), "Dark magic: blows give you back a little life, and foes hear you late", "Horses do not like it"),
        new Guard(WINTERHEART, "Winterheart", 0x86d4f4, METAL, .52, .12, v(.85, .95, .85, .8, .0), "Ice: frost cannot touch you, attackers freeze", "Fire bites a little deeper than elsewhere"),
        new Guard(CINDERHEART, "Cinderheart", 0xff7a2c, METAL, .52, .14, v(.85, .9, .9, .0, .8), "Fire: flames cannot touch you, attackers burn", "It is always warm in there")};
    public static final Source[] SOURCES = {
        new Source(P_OAK, "Any tree. Every kind of wood works", "Bare hands or an axe"), new Source(COBBLE, "Rock anywhere", "Any pickaxe"), new Source(COPPER_BAR, "Orange ore in hills and upper caves. Smelt it", "Stone pickaxe or better"), new Source(IRON_BAR, "Pale brown ore at any depth. Smelt it", "Stone pickaxe or better"), new Source(GOLD_BAR, "Yellow ore deep below the sea's level. Smelt it", "Copper pickaxe or better"), new Source(DIAMOND_GEM, "White-blue crystals near the bottom of the world", "Iron pickaxe or better"),
        new Source(FANG, "Wolves and boars", "Win the fight"), new Source(BONES, "Bone walkers, who come out at night", "Win the fight"), new Source(ANTLER, "Deer", "Hunt them"), new Source(HIDE, "Boars, deer and wolves", "Hunt them"), new Source(FIBER, "Tall grass", "Bare hands"), new Source(WOOL, "Sheep", "Hunt or trade"), new Source(ANCIENTWOOD, "The giant ancient trees, and roots under floating isles", "Any axe"),
        new Source(NIGHTSHARD, "Black-violet glass in the deepest caves, beside lava", "Iron pickaxe or better"), new Source(EMBER_BAR, "Glowing orange ore in the Painted Badlands, in deserts and beside lava. Smelt it", "Iron pickaxe or better"), new Source(FROST_BAR, "Pale blue ore high up in cold mountains. Smelt it", "Iron pickaxe or better"), new Source(MOON_BAR, "Lilac ore under the Shimmercap Glade and in glowing hollows. Smelt it", "Iron pickaxe or better"), new Source(SKY_BAR, "Mint-green ore on the undersides of floating isles. Smelt it", "Copper pickaxe or better"), new Source(STAR_BAR, "Violet ore in fresh craters where stars fell, and on the very highest peaks. Smelt it", "Diamond or starmetal pickaxe"),
        new Source(OGREBONE, "Ogres, who sleep by day in woods, on moors and in the hills", "Win the fight, or wake it gently with meat"), new Source(SINEW, "Trolls, in cold lands and caves. Sunlight turns them to stone", "Fire stops them from mending"), new Source(MIMICWOOD, "Mimics, who look like chests in deep places", "Look closely before you open one"), new Source(SILK, "Weavers, the great spiders of deep woods and caves", "Win the fight"), new Source(VENOMFANG, "Weavers, the great spiders of deep woods and caves", "Win the fight"),
        new Source(CHITIN, "Hives, deep under hills and mountains", "Win the fight"), new Source(WRAITHCLOTH, "Wraiths, at night on moors, in marshes and old woods", "Magic, gems, gold or moonsilver, beside a light"), new Source(DRAGONSCALE, "Dragons, on the highest peaks", "Win the fight, or bring five hundred pesoGems"), new Source(DRAGONTOOTH, "Dragons, on the highest peaks", "Win the fight"), new Source(LIVINGSTONE, "Gargoyles on castles and towers, and trolls", "Blunt weapons break them"),
        new Source(SHADEHEART, "Wraiths, at night on moors, in marshes and old woods, and the lords of old halls", "Win the fight. Some wraiths have none left"), new Source(WINTERHEART, "Now and then inside Froststeel ore, in trolls, and in frozen lords of old halls", "Iron pickaxe or better, or win the fight"), new Source(CINDERHEART, "Now and then inside Emberite ore, in dragons, and in burning lords of old halls", "Iron pickaxe or better, or win the fight")};
    public static Source source(int item) { for (Source s : SOURCES) if (s.item == item) return s; return null; }

    // ------------------------------------------------------------ in a fight
    public static Hit hit(Type t) { return t == null ? Hit.BLUNT : switch (t) { case HAMMER, MACE, STAFF, SHOVEL, FLAIL -> Hit.BLUNT; case RAPIER, SPEAR, PICK, PISTOL, RIFLE, SCATTER -> Hit.PIERCE; default -> Hit.CUT; }; }
    public static Body body(Actor.Kind k) { return switch (k) { case GLOB -> Body.JELLY; case BONELING -> Body.BONE; case GOLEM, GARGOYLE, WIDOW, BASILISK -> Body.STONE; default -> Body.FLESH; }; }
    /** Damage of a tool against a body, without regard to weather and place. */
    public static double versus(Tool t, Body b) { return t.type == Type.PICK && b == Body.STONE ? 1.6 * HEADS[t.head].vs[3] : VS[hit(t.type).ordinal()][b.ordinal()] * HEADS[t.head].vs[b.ordinal()]; }
    /** 1 when the surroundings do not matter; below when they weaken the material, above when they help it. */
    public static double mood(Tool t, boolean wet, double warmth, boolean dark) { return switch (HEADS[t.head].trait) { case EMBER -> wet || warmth < -.55 ? .75 : 1; case FROST -> warmth > .55 ? .75 : 1; case MOON -> dark ? 1.33 : .88; case SHADE -> dark ? 1.2 : 1; default -> 1; }; }
    /** How fast one use wears a tool down. body is null when digging. */
    public static int wear(Tool t, Body b, boolean rock, boolean heavy, boolean wet) { boolean hard = rock || b == Body.STONE; int n = switch (HEADS[t.head].trait) { case SPARKS -> hard && b != null ? 2 : 1; case RUSTS -> wet ? 2 : 1; case SOFT -> b == Body.STONE ? 3 : 1; case BRITTLE -> heavy ? 3 : 1; case BLEEDS -> hard || b == Body.BONE ? 3 : 1; case SHATTERS -> hard || b == Body.BONE ? 4 : 1; case BURNS -> hard ? 2 : 1; default -> 1; }; return n; }
    public static boolean burns(Tool t) { return HEADS[t.head].trait == Trait.BURNS || HEADS[t.head].trait == Trait.MENDS || HANDLES[t.handle].item == ANCIENTWOOD || HANDLES[t.handle].item == STICK && t.head == 0; }
    public static boolean mends(Tool t) { return HEADS[t.head].trait == Trait.MENDS || HANDLES[t.handle].trait == Trait.MENDS; }
    public static double effort(Tool t) { double e = HEADS[t.head].trait == Trait.LIGHT ? .55 : HEADS[t.head].trait == Trait.HEAVY ? 1.45 : 1; return HANDLES[t.handle].trait == Trait.LIGHT ? e * .8 : e; }
    public static double push(Tool t) { return HANDLES[t.handle].push * (HEADS[t.head].trait == Trait.LIGHT ? .6 : HEADS[t.head].trait == Trait.HEAVY ? 1.45 : 1); }
    /** Told to the player when blows barely hurt. */
    public static String advice(Body b) { return switch (b) { case STONE -> "Golems shrug this off. Crush them with a hammer or mace, or use a pickaxe"; case BONE -> "Points slip between the bones. Crush them, or use gold or moonsilver"; case JELLY -> "Jelly swallows heavy blows. Cut it, or use copper or froststeel"; default -> "This weapon is a poor match here"; }; }
    private static final Map<Integer, Integer> COLORS = new HashMap<>(); static { for (Head h : HEADS) COLORS.put(h.item, h.color); int[][] raw = {{RAW_COPPER, 0xd0764a}, {RAW_IRON, 0xc8a888}, {RAW_GOLD, 0xf0b840}, {RAW_EMBER, 0xff6a2a}, {RAW_FROST, 0xa8dcff}, {RAW_MOON, 0xcdb8ff}, {RAW_SKY, 0xb8f4dc}, {RAW_STAR, 0x7a60ff}}; for (int[] r : raw) COLORS.put(r[0], r[1]); }
    public static int color(int item) { return COLORS.getOrDefault(item, 0xb0b0b0); }
}
