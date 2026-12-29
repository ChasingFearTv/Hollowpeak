package hp;

import static hp.Items.*;
import static hp.Perk.Bonus.*;
import static hp.Rarity.*;

import java.util.EnumMap;
import java.util.Locale;

/**
 * The cards a hero can pick from at every level. Copies of a card stack in one slot, up to its limit.
 * Numbers in curly brackets count once per copy; bonuses are added up by Perks, everything else a card does is written there too.
 */
public enum Perk {
    // blades and fists
    SHARP("Sharp Edge", COMMON, Way.BLADES, 5, FANG, "Melee damage +{7} %", MELEE, .07),
    HEAVY_HAND("Heavy Hand", COMMON, Way.BLADES, 5, IRON_BAR, "Heavy attacks hurt {14} % more", HEAVY, .14),
    IRON_GRIP("Iron Grip", COMMON, Way.BLADES, 4, HIDE, "Tools and weapons last {20} % longer", LASTS, .20),
    WRISTS("Quick Wrists", UNCOMMON, Way.BLADES, 4, FEATHER, "Attacks are {5} % faster", TEMPO, .05),
    DEEP_CUTS("Deep Cuts", UNCOMMON, Way.BLADES, 3, RUBY_GEM, "Blades make foes bleed for {2} seconds"),
    BONEBREAKER("Bonebreaker", UNCOMMON, Way.BLADES, 3, BONES, "Blunt weapons stun {12} % of those they hit"),
    COUNTER("Counterblow", UNCOMMON, Way.BLADES, 3, COPPER_BAR, "After a parry your next blow hurts {60} % more"),
    KNUCKLES("Bare Knuckles", UNCOMMON, Way.BLADES, 5, MEAT, "Bare hands hurt {60} % more"),
    FALLING("Falling Blade", UNCOMMON, Way.BLADES, 3, FEATHER, "Attacks from the air hurt {30} % more"),
    FIRST_BLOW("First Strike", UNCOMMON, Way.BLADES, 3, AMBER_GEM, "Foes who are still unhurt take {25} % more"),
    DUELIST("Duelist", RARE, Way.BLADES, 3, GOLD_BAR, "{18} % more damage while only one foe fights you"),
    WHIRLWIND("Whirlwind", RARE, Way.BLADES, 3, FROST_BAR, "Every seventh blow also hits everyone around you for {60} %"),
    CLEAVER("Cleaver", RARE, Way.BLADES, 2, IRON_BAR, "Blows cut limbs {60} % more often"),
    FROST_EDGE("Frost Edge", RARE, Way.BLADES, 3, SAPPHIRE_GEM, "{10} % of your blows freeze for two seconds"),
    EMBER_EDGE("Ember Edge", RARE, Way.BLADES, 3, RUBY_GEM, "{12} % of your blows set a foe on fire"),
    BLOOD_FEAST("Blood Feast", VERY_RARE, Way.BLADES, 3, RUBY_GEM, "Melee blows give back {3} % of their damage as health"),
    BERSERKER("Berserker", VERY_RARE, Way.BLADES, 3, FANG, "Below a third of your health you deal {30} % more damage"),
    STORM_EDGE("Storm Edge", VERY_RARE, Way.BLADES, 3, LUMINITE_GEM, "{8} % of your blows let lightning jump between three foes"),
    MERCY("Mercy Stroke", VERY_RARE, Way.BLADES, 3, DIAMOND_GEM, "Common foes below {8} % health fall at once"),

    // guns
    STEADY("Steady Hand", COMMON, Way.GUNS, 5, SHOT, "Gun damage +{7} %", GUN, .07),
    SAVER("Careful Shot", COMMON, Way.GUNS, 4, SHOT, "{10} % of your shots cost no ammunition"),
    LOADER("Quick Loader", UNCOMMON, Way.GUNS, 4, SHELLS, "You reload {15} % faster", RELOAD, .15),
    HAWK("Hawk Eye", UNCOMMON, Way.GUNS, 3, FEATHER, "Hits on the head hurt {25} % more"),
    CLOSE("Close Quarters", UNCOMMON, Way.GUNS, 3, SHELLS, "Guns hurt {18} % more within eight metres"),
    LONG_SHOT("Long Shot", UNCOMMON, Way.GUNS, 3, AMBER_GEM, "Guns hurt {22} % more beyond 25 metres"),
    BUCKSHOT("Buckshot", RARE, Way.GUNS, 3, SHELLS, "Scatterguns fire {2} more pellets"),
    SLINGER("Gunslinger", RARE, Way.GUNS, 1, HIDE, "You aim as well running as standing"),
    MARKED("Marked", RARE, Way.GUNS, 3, RUBY_GEM, "Who you shoot takes {8} % more from everything for six seconds"),
    RICOCHET("Ricochet", VERY_RARE, Way.GUNS, 2, GOLD_BAR, "{35} % of your bullets jump on to a second foe"),
    BLAST("Powder Keg", LEGENDARY, Way.GUNS, 2, COALS, "Every eighth bullet bursts for {12} damage around it"),

    // magic
    BRIGHT("Bright Mind", COMMON, Way.MAGIC, 5, SAPPHIRE_GEM, "Spells are {7} % stronger", SPELL, .07),
    WELL("Deep Well", COMMON, Way.MAGIC, 5, LUMINITE_GEM, "Magic power +{10}", MANA, 10),
    CLEAR_WATER("Clear Water", UNCOMMON, Way.MAGIC, 4, SAPPHIRE_GEM, "Magic power returns {12} % faster", CLEAR, .12),
    CHANT("Quick Chant", UNCOMMON, Way.MAGIC, 4, FEATHER, "Spells rest {8} % shorter", REST, .08),
    MAGE_SKIN("Mage Skin", UNCOMMON, Way.MAGIC, 3, HIDE, "{10} % of any harm is taken from your magic power instead"),
    ECHO("Echo", RARE, Way.MAGIC, 3, AMBER_GEM, "{10} % of your spells are cast a second time for free"),
    THIEF("Spell Thief", RARE, Way.MAGIC, 3, JELLY, "Every fallen foe gives {6} magic power"),
    RUNIC("Runic Blade", RARE, Way.MAGIC, 3, FROST_BAR, "After a spell your next blow hurts {35} % more"),
    BLOOD_MAGIC("Blood Magic", VERY_RARE, Way.MAGIC, 1, RUBY_GEM, "When magic power runs out, spells take health instead"),
    STORM_CALL("Storm Caller", VERY_RARE, Way.MAGIC, 2, LUMINITE_GEM, "Every fifth spell strikes the nearest foe with lightning for {14}"),
    OVERFLOW("Overflow", LEGENDARY, Way.MAGIC, 1, DIAMOND_GEM, "With full magic power a spell is 50 % stronger"),

    // body
    TOUGH("Tough Skin", COMMON, Way.BODY, 5, HIDE, "All harm is {4} % smaller", HARM, .04),
    BIG_HEART("Big Heart", COMMON, Way.BODY, 5, RUBY_GEM, "Health +{4}", HEALTH, 4),
    LONG_BREATH("Long Breath", COMMON, Way.BODY, 5, FEATHER, "Stamina +{10}", STAMINA, 10),
    EATER("Good Eater", COMMON, Way.BODY, 3, ROAST, "Food heals {15} % more", FOODS, .15),
    BOOTS("Thick Boots", COMMON, Way.BODY, 3, HIDE, "Falls hurt {25} % less", FALL, .25),
    WARM("Warm Blood", COMMON, Way.BODY, 3, COALS, "Fire and frost hurt {20} % less"),
    MENDER("Mender", UNCOMMON, Way.BODY, 3, BERRIES, "Wounds close {30} % faster", REGEN, .30),
    THORNY("Thorny", UNCOMMON, Way.BODY, 3, FANG, "Whoever strikes you takes {15} % of it back"),
    ADRENALINE("Adrenaline", UNCOMMON, Way.BODY, 3, MEAT, "After a blow you run {12} % faster for four seconds"),
    VICTOR("Victor's Breath", UNCOMMON, Way.BODY, 3, BERRIES, "Every fallen foe gives back {1.5} health"),
    BULWARK("Bulwark", RARE, Way.BODY, 2, IRON_BAR, "Guarding costs {30} % less stamina"),
    SECOND_WIND("Second Wind", RARE, Way.BODY, 1, FEATHER, "When you are out of breath, half of it returns at once, every 40 seconds"),
    LAST_STAND("Last Stand", VERY_RARE, Way.BODY, 2, GOLD_BAR, "Below a third of your health all harm is {22} % smaller"),
    PHOENIX("Phoenix", LEGENDARY, Way.BODY, 1, RUBY_GEM, "Once a day you rise from death in a burst of flames"),

    // wandering
    FEET("Light Feet", COMMON, Way.ROAM, 5, FEATHER, "You walk and run {3} % faster", SPEED, .03),
    RUNNER("Long Runner", COMMON, Way.ROAM, 4, HIDE, "Running costs {20} % less stamina", SPRINT, .20),
    GOAT("Mountain Goat", COMMON, Way.ROAM, 3, BONES, "Climbing costs {20} % less stamina", CLIMB, .20),
    DOLPHIN("Dolphin", COMMON, Way.ROAM, 3, SAPPHIRE_GEM, "You swim {18} % faster and hold your breath longer", SWIM, .18),
    SAILOR("Sailor", COMMON, Way.ROAM, 3, BOAT, "Boats go {15} % faster", BOAT_SPEED, .15),
    PATHFINDER("Pathfinder", COMMON, Way.ROAM, 3, AMBER_GEM, "Discoveries give {40} % more experience", FINDS, .40),
    SPRING("Spring Heels", UNCOMMON, Way.ROAM, 3, JELLY, "You jump {12} % higher", JUMP, .12),
    WIND_RIDER("Wind Rider", UNCOMMON, Way.ROAM, 3, GLIDER, "Gliding costs {22} % less stamina", GLIDE, .22),
    SLIPPERY("Slippery", UNCOMMON, Way.ROAM, 3, JELLY, "Dodging costs {15} % less stamina", DODGE, .15),
    CAT_EYES("Cat Eyes", UNCOMMON, Way.ROAM, 1, AMBER_GEM, "In the dark a faint light surrounds you"),
    PERFECT("Perfect Step", RARE, Way.ROAM, 3, FEATHER, "After a perfect dodge you deal {40} % more damage for three seconds"),
    NOSE("Treasure Nose", RARE, Way.ROAM, 1, GOLD_BAR, "Chests nearby show on the small map"),
    AIR_STEP("Air Step", VERY_RARE, Way.ROAM, 1, FEATHER, "You can jump once more in the air"),
    COMET("Comet", VERY_RARE, Way.ROAM, 2, RUBY_GEM, "Landing from high up strikes everything around you for {10}"),
    ORE_SENSE("Ore Sense", VERY_RARE, Way.ROAM, 1, DIAMOND_GEM, "Ores nearby shimmer through the rock"),

    // craft and land
    BACK("Strong Back", COMMON, Way.WORK, 5, RAW_IRON, "You dig {10} % faster", DIG, .10),
    WOODCUTTER("Woodcutter", COMMON, Way.WORK, 3, STICK, "You chop {25} % faster", CHOP, .25),
    GARDENER("Gardener", COMMON, Way.WORK, 3, BERRIES, "{20} % of plants give twice as much", PLANT, .20),
    MASON("Mason", COMMON, Way.WORK, 3, STICK, "Quick building costs {8} % less", BUILD, .08),
    COOK("Cook", COMMON, Way.WORK, 3, ROAST, "{20} % of what leaves the furnace comes twice", OVEN, .20),
    PROSPECTOR("Prospector", UNCOMMON, Way.WORK, 4, RAW_GOLD, "{15} % of ores give one more", ORE, .15),
    LUCKY_DIG("Lucky Dig", UNCOMMON, Way.WORK, 3, PESO, "{1} % of plain stone hides a pesoGem"),
    DEEP_MINER("Deep Miner", UNCOMMON, Way.WORK, 3, RAW_COPPER, "Below ground you dig {15} % faster and take {4} % less harm"),
    GEM_EYES("Gem Eyes", RARE, Way.WORK, 2, PESO, "pesoGem ore gives {60} % more"),
    SMITH("Master Smith", RARE, Way.WORK, 3, IRON_BAR, "What you forge turns out better", FORGE, .5),

    // the five skills
    STRONG_ARM("Strong Arm", COMMON, Way.SKILL, 5, IRON_BAR, "Strength +{1}", 1, 0, 0, 0, 0),
    NIMBLE("Nimble Fingers", COMMON, Way.SKILL, 5, FEATHER, "Dexterity +{1}", 0, 1, 0, 0, 0),
    STURDY("Sturdy Bones", COMMON, Way.SKILL, 5, BONES, "Constitution +{1}", 0, 0, 1, 0, 0),
    KEEN("Keen Mind", COMMON, Way.SKILL, 5, SAPPHIRE_GEM, "Intelligence +{1}", 0, 0, 0, 1, 0),
    CHARM("Warm Smile", COMMON, Way.SKILL, 5, BERRIES, "Charisma +{1}", 0, 0, 0, 0, 1),
    TITAN("Titan's Blood", RARE, Way.SKILL, 3, RUBY_GEM, "Strength +{2}, constitution +{1}", 2, 0, 1, 0, 0),
    DANCER("Dancer's Grace", RARE, Way.SKILL, 3, FEATHER, "Dexterity +{2}, charisma +{1}", 0, 2, 0, 0, 1),
    OLD_SOUL("Old Soul", RARE, Way.SKILL, 3, AMBER_GEM, "Intelligence +{2}, constitution +{1}", 0, 0, 1, 2, 0),
    LEADER("Born Leader", VERY_RARE, Way.SKILL, 2, GOLD_BAR, "Charisma +{3}, strength +{2}", 2, 0, 0, 0, 3),
    WAR_MAGE("War Mage", VERY_RARE, Way.SKILL, 2, LUMINITE_GEM, "Intelligence +{3}, dexterity +{2}", 0, 2, 0, 3, 0),
    LEGEND("Stuff of Legend", LEGENDARY, Way.SKILL, 2, DIAMOND_GEM, "All five skills +{2}", 2, 2, 2, 2, 2),

    // people and luck
    TONGUE("Silver Tongue", COMMON, Way.PEOPLE, 4, PESO, "Prices are {3} % better", PRICE, .03),
    MAGNET("Long Fingers", COMMON, Way.PEOPLE, 3, STICK, "You pick things up from {1.5} metres farther", REACH, 1.5),
    FRIEND("Friend of Towns", COMMON, Way.PEOPLE, 3, BERRIES, "People trust you {25} % faster", TRUST, .25),
    STORYTELLER("Storyteller", COMMON, Way.PEOPLE, 4, AMBER_GEM, "All experience +{5} %", LEARN, .05),
    LUCKY_STAR("Lucky Star", UNCOMMON, Way.PEOPLE, 4, DIAMOND_GEM, "Rare things turn up more often", LUCK, .25),
    CUTPURSE("Cutpurse", UNCOMMON, Way.PEOPLE, 4, PESO, "Foes carry {20} % more pesoGems", PURSE, .20),
    HUNTER("Treasure Hunter", RARE, Way.PEOPLE, 2, GOLD_BAR, "New chests hold {1} more thing"),
    COLLECTOR("Collector", VERY_RARE, Way.PEOPLE, 1, LUMINITE_GEM, "Every different card you own adds 1 % damage"),

    // shadow
    SOFT("Soft Steps", COMMON, Way.SHADOW, 4, HIDE, "Foes notice you {10} % later", QUIET, .10),
    AMBUSH("Ambush", UNCOMMON, Way.SHADOW, 3, FANG, "Foes who have not seen you take {45} % more"),
    MOONBORN("Moonborn", RARE, Way.SHADOW, 2, LUMINITE_GEM, "At night you deal {12} % more damage and run a little faster"),
    SUNBORN("Sunborn", RARE, Way.SHADOW, 2, AMBER_GEM, "Under the open sun wounds and magic return {30} % faster"),
    VEIL("Shadow Veil", VERY_RARE, Way.SHADOW, 2, BONES, "After a kill the others lose sight of you for {2} seconds"),

    // companions
    GLOBLING("Little Glob", COMMON, Way.PET, 2, JELLY, "A small glob follows you and brings what lies around"),
    HEN("Lucky Hen", COMMON, Way.PET, 2, EGG, "A hen follows you and scratches up something useful now and then"),
    MOTH("Lantern Moth", COMMON, Way.PET, 1, LUMINITE_GEM, "A glowing moth flies along and lights your way"),
    WOLF("Young Wolf", UNCOMMON, Way.PET, 3, FANG, "A wolf fights at your side, stronger with every copy"),
    TUSKER("Tusker", RARE, Way.PET, 3, MEAT, "A boar charges your foes and knocks them over"),
    FAWN("Moon Fawn", RARE, Way.PET, 2, BERRIES, "A pale fawn heals {1} health every five seconds while nobody fights"),
    PEBBLE("Pebble", LEGENDARY, Way.PET, 2, BONES, "A small golem walks with you and does not like your enemies"),

    // abilities, used with X
    WAR_CRY("War Cry", UNCOMMON, Way.ART, 3, FANG, "[Ability]: foes flinch, and you deal {20} % more damage for eight seconds"),
    SMOKE("Smoke", UNCOMMON, Way.ART, 2, COALS, "[Ability]: vanish in smoke, foes lose you for {4} seconds"),
    DASH("Shadow Dash", RARE, Way.ART, 3, FEATHER, "[Ability]: rush eight metres ahead through every foe for {9} damage"),
    SLAM("Earthbreaker", VERY_RARE, Way.ART, 3, IRON_BAR, "[Ability]: strike the ground, {14} damage all around, and foes fly"),
    SPRINGWELL("Healing Spring", VERY_RARE, Way.ART, 2, SAPPHIRE_GEM, "[Ability]: a spring that heals {1} health a second for ten seconds"),
    BLADE_STORM("Storm of Blades", LEGENDARY, Way.ART, 2, DIAMOND_GEM, "[Ability]: eight ghost blades hunt your foes for {9} damage each"),

    // guardian spirits
    STAG("The Ashen Stag", RARE, Way.SPIRIT, 2, BONES, "Every six seconds of battle a ghost stag charges through your foes for {8}"),
    VEILED("Sister Veil", VERY_RARE, Way.SPIRIT, 2, LUMINITE_GEM, "A veiled spirit catches one blow for you every {-3+15} seconds"),
    MARROW("Old Marrow", VERY_RARE, Way.SPIRIT, 2, SHOT, "A dead marksman over your shoulder shoots whom you fight for {5}"),
    ANVIL("Kolvar of the Anvil", LEGENDARY, Way.SPIRIT, 2, IRON_BAR, "A giant smith rises behind you and brings his hammer down for {18}"),
    HANDS("The Hundred Hands", LEGENDARY, Way.SPIRIT, 2, RUBY_GEM, "Every blow you land is followed by a storm of ghost fists, {6} in all"),
    QUIET_HOUR("The Quiet Hour", LEGENDARY, Way.SPIRIT, 1, SAPPHIRE_GEM, "After a perfect dodge a spirit holds the world still for three seconds"),
    FLETCHER("Bowyer",UNCOMMON,Way.ROAM,3,BOW,"Arrows deal {18} % more damage"),
    ANTIDOTE("Thornblood",RARE,Way.BODY,2,VENOMFANG,"Poison lasts {30} % less time"),
    MORPH("Polymorph",LEGENDARY,Way.ART,1,DRAGONHEART,"[Ability] Take a monster form for 24 seconds. Scroll to change. Attack to strike and Use for its power.");

    /** What a card is about. */
    public enum Way {
        BLADES("Blades", 0xffe8835a), GUNS("Guns", 0xffd8b06a), MAGIC("Magic", 0xff6ab0ff), BODY("Body", 0xfff0626c), ROAM("Wandering", 0xff8ed46a), WORK("Craft and land", 0xffc89a6a),
        SKILL("Skill", 0xffffe08a), PEOPLE("People and luck", 0xfff2c14e), SHADOW("Shadow and light", 0xffa78bfa), PET("Companion", 0xff7ad8b0), ART("Ability", 0xffff9ec4), SPIRIT("Guardian spirit", 0xff9ae4ff);
        public final String title; public final int color; Way(String t, int c) { title = t; color = c; }
    }
    /** Plain numbers a card can raise. */
    public enum Bonus { MELEE, HEAVY, TEMPO, LASTS, GUN, RELOAD, SPELL, MANA, CLEAR, REST, HARM, HEALTH, STAMINA, FOODS, FALL, REGEN, SPEED, SPRINT, CLIMB, SWIM, BOAT_SPEED, FINDS, JUMP, GLIDE, DODGE, DIG, CHOP, PLANT, BUILD, OVEN, ORE, FORGE, PRICE, REACH, TRUST, LEARN, LUCK, PURSE, QUIET }

    /** Places for cards at the highest level, see Perks.places. */ public static final int SLOTS = 30; public static final Perk[] ALL = values();
    public final String title, text; public final Rarity rarity; public final Way way; /** How many copies count. */ public final int most; /** The item shown on the card. */ public final int icon; final Bonus bonus; final double each;
    /** What one copy adds to each of the five skills. */ private final int[] adds;
    Perk(String title, Rarity rarity, Way way, int most, int icon, String text) { this(title, rarity, way, most, icon, text, null, 0); }
    Perk(String title, Rarity rarity, Way way, int most, int icon, String text, int... adds) { this(title, rarity, way, most, icon, text, null, 0, adds); }
    Perk(String title, Rarity rarity, Way way, int most, int icon, String text, Bonus bonus, double each) { this(title, rarity, way, most, icon, text, bonus, each, null); }
    Perk(String title, Rarity rarity, Way way, int most, int icon, String text, Bonus bonus, double each, int[] adds) {
        this.title = title; this.rarity = rarity; this.way = way; this.most = most; this.icon = icon; this.text = text; this.bonus = bonus; this.each = each;
        // whoever masters a rare trick has learned something from it: such cards also raise the skill they need
        if (adds == null) { adds = new int[5]; int s = rarity.ordinal() < RARE.ordinal() ? -1 : switch (way) { case BLADES, WORK -> 0; case GUNS, ROAM, SHADOW -> 1; case BODY -> 2; case MAGIC -> 3; case PEOPLE, PET -> 4; default -> -1; }; if (s >= 0) adds[s] = 1; } this.adds = adds;
    }
    /** What one copy adds to a skill. */ public int adds(int skill) { return adds[skill]; }
    /** The skills this card raises, in words, or nothing. */
    public String raises(int copies) { StringBuilder b = new StringBuilder(); for (int i = 0; i < 5; i++) if (adds[i] > 0) b.append(b.isEmpty() ? "" : ", ").append(Skill.ALL[i].title).append(" +").append(adds[i] * copies); return b.toString(); }

    // the thing shown on each card: weapon type, head, gem; piece of clothing, material; or simply an item
    private static final EnumMap<Perk, Stack> THINGS = new EnumMap<>(Perk.class);
    private static void arm(Perk p, Type t, int head, int gem) { THINGS.put(p, new Stack(new Tool(t, head, 1, gem, p.rarity, Power.NONE, Power.NONE))); }
    private static void wear(Perk p, Wear.Slot s, int made) { THINGS.put(p, new Stack(new Wear(s, made, p.rarity, Wear.Boon.NONE))); }
    private static void item(Perk p, int id, int n) { THINGS.put(p, new Stack(id, n)); }
    static {
        arm(SHARP, Type.SWORD, 3, 0); arm(HEAVY_HAND, Type.GREATAXE, 3, 0); arm(IRON_GRIP, Type.MACE, 3, 0); arm(WRISTS, Type.DAGGERS, 3, 0); arm(DEEP_CUTS, Type.SCYTHE, 6, 2); arm(BONEBREAKER, Type.HAMMER, 1, 0); arm(COUNTER, Type.RAPIER, 2, 0); arm(FALLING, Type.SPEAR, 12, 0); arm(FIRST_BLOW, Type.SPEAR, 3, 1); arm(DUELIST, Type.RAPIER, 4, 0);
        arm(WHIRLWIND, Type.GREATSWORD, 12, 0); arm(CLEAVER, Type.AXE, 3, 0); arm(FROST_EDGE, Type.SWORD, 10, 3); arm(EMBER_EDGE, Type.SWORD, 9, 2); arm(BLOOD_FEAST, Type.SCYTHE, 8, 2); arm(BERSERKER, Type.GREATAXE, 9, 2); arm(STORM_EDGE, Type.SPEAR, 2, 4); arm(MERCY, Type.GREATSWORD, 5, 5);
        arm(STEADY, Type.PISTOL, 3, 0); arm(HAWK, Type.RIFLE, 3, 1); arm(CLOSE, Type.SCATTER, 2, 0); arm(LONG_SHOT, Type.RIFLE, 2, 0); arm(BUCKSHOT, Type.SCATTER, 3, 0); arm(SLINGER, Type.PISTOL, 4, 0); arm(MARKED, Type.RIFLE, 8, 2); arm(RICOCHET, Type.PISTOL, 12, 5); item(BLAST, POWDER, 1);
        item(BRIGHT, Spell.WISP.book(), 1); item(CHANT, Spell.BLINK.book(), 1); item(MAGE_SKIN, Spell.STONESKIN.book(), 1); item(ECHO, Spell.CHAIN.book(), 1); arm(RUNIC, Type.STAFF, 11, 3); item(BLOOD_MAGIC, Spell.FIREBALL.book(), 1); item(STORM_CALL, Spell.STARFALL.book(), 1); item(OVERFLOW, STAR_BAR, 1); item(CLEAR_WATER, TONIC, 1);
        wear(TOUGH, Wear.Slot.CHEST, 2); wear(BOOTS, Wear.Slot.FEET, 2); item(WARM, EMBER_BAR, 1); item(MENDER, TONIC, 1); wear(BULWARK, Wear.Slot.HEAD, 5); wear(LAST_STAND, Wear.Slot.CHEST, 5); item(PHOENIX, RAW_EMBER, 1); item(BIG_HEART, RUBY_GEM, 1);
        wear(FEET, Wear.Slot.FEET, 0); wear(RUNNER, Wear.Slot.FEET, 1); item(GOAT, ANTLER, 1); item(DOLPHIN, FISH, 1); item(PATHFINDER, Blocks.LANTERN, 1); wear(PERFECT, Wear.Slot.CLOAK, 1); item(NOSE, Blocks.CHEST, 1); item(COMET, RAW_STAR, 1); item(ORE_SENSE, Blocks.DIAMOND, 1);
        arm(BACK, Type.PICK, 3, 0); arm(WOODCUTTER, Type.AXE, 2, 0); arm(DEEP_MINER, Type.PICK, 8, 0); item(MASON, Blocks.BR_STONE, 1); item(COOK, STEW, 1); item(GEM_EYES, PESO, 300); item(LUCKY_DIG, PESO, 12); arm(SMITH, Type.HAMMER, 3, 0); item(TONGUE, PESO, 60); item(CUTPURSE, PESO, 120); item(HUNTER, Blocks.CHEST, 1); item(FRIEND, PIE, 1); item(STORYTELLER, Blocks.SHELF, 1); item(COLLECTOR, RAW_STAR, 1);
        arm(STRONG_ARM, Type.MACE, 3, 0); arm(NIMBLE, Type.DAGGERS, 2, 0); wear(STURDY, Wear.Slot.CHEST, 1); item(KEEN, Blocks.SHELF, 1); wear(CHARM, Wear.Slot.HEAD, 0); wear(TITAN, Wear.Slot.CHEST, 5); wear(DANCER, Wear.Slot.FEET, 1); item(OLD_SOUL, Spell.WISP.book(), 1); wear(LEADER, Wear.Slot.CLOAK, 1); arm(WAR_MAGE, Type.STAFF, 11, 4); item(LEGEND, STAR_BAR, 1);
        wear(SOFT, Wear.Slot.FEET, 2); arm(AMBUSH, Type.DAGGERS, 8, 0); item(MOONBORN, MOON_BAR, 1); item(SUNBORN, AMBER_GEM, 1); wear(VEIL, Wear.Slot.CLOAK, 0); item(MOTH, Blocks.LANTERN, 1);
        arm(WAR_CRY, Type.GREATAXE, 2, 0); item(SMOKE, POWDER, 1); arm(DASH, Type.DAGGERS, 11, 4); arm(SLAM, Type.HAMMER, 13, 0); arm(BLADE_STORM, Type.GREATSWORD, 11, 5);
    }
    /** What the picture of the card shows. */ public Stack thing() { return THINGS.getOrDefault(this, new Stack(icon, 1)); }

    /** The text for a number of copies: {7} counts per copy, {-3+15} starts at 15 and changes by -3 for every copy. */
    public String says(int copies) {
        StringBuilder b = new StringBuilder(); int i = 0;
        while (true) {
            int a = text.indexOf('{', i), e = a < 0 ? -1 : text.indexOf('}', a); if (a < 0) return b.append(text, i, text.length()).toString();
            String s = text.substring(a + 1, e); int p = s.indexOf('+', 1); double v = p < 0 ? Double.parseDouble(s) * copies : Double.parseDouble(s.substring(0, p)) * copies + Double.parseDouble(s.substring(p + 1));
            b.append(text, i, a).append(v == Math.rint(v) ? String.valueOf((long) v) : String.format(Locale.ROOT, "%.1f", v)); i = e + 1;
        }
    }
}
