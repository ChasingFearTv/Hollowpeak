package hp;

import static hp.Blocks.*;

import java.util.*;

/** What is known about every block, plant and creature: its name, the tool it needs, what it gives and where it is found. Used by the label under the sky and by the guide. */
public final class Facts {
    private Facts() { }

    /** How things are sorted in the guide. */
    public static final String[] GROUPS = {"All", "Land", "Ores", "Metals and gems", "Plants", "From creatures", "Food", "Building", "Furniture", "Other"};
    private static final Map<Integer, String> NAMES = new HashMap<>();
    static {
        Object[] n = {GRASS, "Turf", PATH, "Trodden Path", TILTH, "Ploughed Field", BEDROCK, "World Root", COAL, "Coal Ore", COPPER, "Copper Ore", IRON, "Iron Ore", GOLD, "Gold Ore", RUBY, "Ruby Ore", SAPPHIRE, "Sapphire Ore",
            DIAMOND, "Diamond Ore", LUMINITE, "Luminite Ore", AMBER, "Amber Ore", NIGHTGLASS, "Nightglass", EMBERITE, "Emberite Ore", FROSTSTEEL, "Froststeel Ore", MOONSILVER, "Moonsilver Ore", SKYSILVER, "Skysilver Ore", STARMETAL, "Starmetal Ore",
            PESO_ORE, "pesoGem Ore", PESO_DEEP, "Deep pesoGem Ore", WATER, "Water", LAVA, "Lava", T_OAK, "Oak Tree", T_BIRCH, "Birch Tree", T_PINE, "Pine Tree", T_PALM, "Palm Tree", T_CHERRY, "Cherry Tree", T_JUNGLE, "Jungle Tree",
            L_OAK, "Oak Leaves", L_BIRCH, "Birch Leaves", L_PINE, "Pine Needles", L_AUTUMN, "Amber Leaves", L_CHERRY, "Cherry Blossom", L_JUNGLE, "Jungle Leaves", L_ACACIA, "Steppe Leaves", L_ANCIENT, "Ancient Leaves", L_WILLOW, "Willow Leaves", L_ELDER, "Elder Leaves",
            TALLGRASS, "Tall Grass", MUSHROOM, "Mushroom", BERRY, "Berry Bush", DEADBUSH, "Dry Bush", PALMTOP, "Palm Crown", STALAG, "Dripstone", STALAC, "Dripstone", BIGGLOW, "Giant Glowcap"};
        for (int i = 0; i < n.length; i += 2) NAMES.put((Integer) n[i], (String) n[i + 1]);
    }
    /** Name of a voxel in the world, never null. */
    public static String name(int v) {
        if (Den.is(v & 255)) return Den.of(v).name;
        int id = what(v); String s = NAMES.get(id); if (s != null) return s; return Items.DEF[id] != null ? Items.DEF[id].name() : "Something odd";
    }

    // ------------------------------------------------------------ tools
    private static final String[] TOOL = {"Bare hands", "Pickaxe", "Axe", "Shovel"}, LEAST = {"", "", "stone", "copper", "iron", "diamond"};
    public static boolean plant(int id) { int k = KIND[id]; return k == K_PLANT || k == K_LEAF; }
    /** The tool in words, such as "Pickaxe, iron or better". */
    public static String tool(int id) {
        if (id == BEDROCK) return "Nothing breaks it"; int t = Items.toolFor(id), least = Items.tier(id); if (t == 0 || plant(id)) return "Bare hands"; if (least >= 2) return TOOL[t] + ", " + LEAST[Math.min(5, least)] + " or better";
        return t == 1 ? "Any pickaxe" : TOOL[t] + ", or bare hands with patience";
    }
    /** Short form for the label: what to take in hand. */
    static String brief(int id) { if (id == BEDROCK) return "unbreakable"; int t = Items.toolFor(id), least = Items.tier(id); return t == 0 || plant(id) ? "by hand" : least >= 2 ? cap(LEAST[Math.min(5, least)]) + " " + low(TOOL[t]) : TOOL[t]; }
    /** Whether what is in hand gets the drop: 2 right tool, 1 works but slowly, 0 gives nothing. */
    static int suits(int id, Items.Tool t) {
        if (id == BEDROCK) return 0; int want = Items.toolFor(id), least = Items.tier(id); if (want == 0 || plant(id)) return 2; boolean right = t != null && (want == 1 ? t.type == Items.Type.PICK || t.type == Items.Type.HAMMER : want == 2 ? t.type == Items.Type.AXE || t.type == Items.Type.GREATAXE : t.type == Items.Type.SHOVEL);
        if (least > 0 && (!right || t.tier() < least)) return 0; return right ? 2 : 1;
    }

    // ------------------------------------------------------------ what it gives
    private static final Map<Integer, String> GIVES = new HashMap<>(); private static final Map<Integer, int[]> GIVEN = new HashMap<>();
    /** Everything that can fall out of a voxel. */
    public static int[] given(int v) {
        return GIVEN.computeIfAbsent(lib(v) ? what(v) : v & 0x80ff, k -> { Random r = new Random(5); TreeSet<Integer> s = new TreeSet<>(); for (int i = 0; i < 60; i++) { int[][] d = Items.drops(v, r, 0); if (d != null) for (int[] q : d) if (q[1] > 0 && q[0] > 0) s.add(q[0]); } return s.stream().mapToInt(i -> i).toArray(); });
    }
    public static String gives(int v) {
        return GIVES.computeIfAbsent(lib(v) ? what(v) : v & 0x80ff, k -> { StringBuilder b = new StringBuilder(); for (int i : given(v)) { if (Items.DEF[i] == null) continue; if (b.length() > 0) b.append(", "); b.append(Items.DEF[i].name()); } return b.toString(); });
    }

    // ------------------------------------------------------------ where it is found
    /** Where a thing comes from, or null when it is made. */
    public static String where(int id) {
        if (Trinket.of(id) != null) return "Kept by " + Trinket.of(id).where + ". Vaults and peddlers have one now and then"; String s = switch (id) {
            case DIRT, GRASS -> "Everywhere under meadows and woods"; case STONE, Blocks.COBBLE -> "Rock anywhere. Broken stone becomes cobble; smelt cobble to get smooth stone back"; case SAND -> "Beaches, deserts, river banks"; case SNOW -> "Frostfell, Pinewatch and high peaks"; case REDROCK -> "Sunscar Desert and the Painted Badlands";
            case CLAY -> "Beds of lakes and rivers, marshes"; case SLATE -> "Dark rock deep underground"; case MOSS -> "Wet rock in woods, jungle and old places"; case ICE -> "Frozen lakes and ice caves"; case SKYSTONE -> "Floating isles"; case COMB -> "Walls of hives, in deep caves and dry lands"; case HOARD -> "Under dragons, on the highest peaks"; case ANCIENTWOOD -> "The giant ancient trees, and roots under floating isles";
            case CAPFLESH, STEMFLESH -> "Giant mushrooms of the Shimmercap Glade"; case CRYSTAL_CYAN, CRYSTAL_PINK -> "Crystal caves and lonely spires in the open land"; case CACTUS -> "Sunscar Desert"; case HEATHER -> "Heatherfell Moor"; case REED -> "Shallow water"; case LILY -> "Still water in the Mirefen Marsh";
            case Props.WHEAT, Props.PUMPKIN, Props.CABBAGE, Props.CARROT, Props.GRAPES, TILTH, PATH -> "Fields, gardens and roads of villages. Farmers sell what they grow";
            case MOONBLOOM -> "Opens at night in the Elderwood and the Glade"; case GLOWFRUIT, GLOWCAP -> "Caves and dark woods, where water sleeps"; case FERN -> "Jungle and deep woods"; case FL_RED, FL_YELLOW, FL_BLUE, FL_WHITE -> "Meadows and flower fields"; case SAPLING -> "Falls from leaves. Plant it and wait";
            case LOG_OAK, LOG_BIRCH, LOG_PINE, LOG_PALM, LOG_CHERRY -> "Fell the tree: chop its trunk"; case Items.COALS -> "Black ore in hills and caves, or burn logs in a furnace"; case Items.RAW_COPPER -> "Orange ore in hills and upper caves"; case Items.RAW_IRON -> "Pale brown ore at any depth"; case Items.RAW_GOLD -> "Yellow ore, deeper than the sea floor";
            case Items.RUBY_GEM, Items.SAPPHIRE_GEM -> "Deep rock, near lava"; case Items.DIAMOND_GEM -> "The deepest rock, and golems"; case Items.LUMINITE_GEM -> "Glowing veins in caverns, and golems"; case Items.AMBER_GEM -> "Upper rock and hills"; case Items.RAW_EMBER -> "Painted Badlands, deserts, beside lava"; case Items.RAW_FROST -> "High in cold mountains";
            case Items.RAW_MOON -> "Under the Shimmercap Glade and in glowing caverns"; case Items.RAW_SKY -> "Floating isles"; case Items.RAW_STAR -> "Near the very top of the highest peaks"; case Items.NIGHTSHARD -> "Black-violet glass beside lava, deep down"; case Items.PESO -> "Green ore in hills, purple ore in the deep, purses of monsters and people, chests";
            case Items.BONES -> "Bonelings, who walk at night and in crypts"; case Items.HIDE -> "Deer, boars, cows, horses, wolves, bears and big cats"; case Items.FEATHER, Items.EGG -> "Hens"; case Items.MEAT -> "Gruks carry some around"; case Items.JELLY -> "Globs"; case Items.FANG -> "Wolves, bears, big cats, alligators and boars"; case Items.ANTLER -> "Deer"; case Items.CORE -> "Golems"; case WOOL -> "Sheep and camels";
            case Items.BERRIES -> "Berry bushes"; case Items.SHROOM -> "Mushrooms in shade, and Gruks"; case Items.FIBER -> "Tall grass and cobwebs"; case Items.ROYALJELLY -> "Queens of hives, deep under hills and mountains"; case Items.DRAGONHEART -> "Dragons, on the highest peaks"; case Items.MINOHORN -> "Minotaurs, in deep caves and in the dry lands"; case Items.HONEY -> "Beehives and farmers"; case Items.APPLE -> "Falls from the leaves of oaks and cherry trees"; case Items.BUTTER -> "Churned from wheat on a farm. Farmers and innkeepers sell it"; case Items.FISH -> "Bought from fishers"; case Items.RELIC -> "The heart of an old place. It belongs to somebody";
            default -> null;
        };
        if (s == null && Props.is(id)) s = switch (id) {
            case Props.WEB, Props.BONEPILE, Props.SPIKES, Props.COFFIN -> "Crypts, mines and other old places";
            case Props.STATUE, Props.BELL, Props.THRONE -> "Stands in a town's square or main hall and belongs to everybody there"; default -> made(id) ? null : "Made by people who learned the craft. Ask in the workshops of a town";
        };
        if (s == null && Meat.of(id) != null) s = Meat.raw(id) ? Meat.of(id).from : null;
        if (s == null) { Materials.Source m = Materials.source(id); if (m != null) s = m.where(); } return s;
    }

    private static boolean made(int id) { for (Items.Recipe r : Items.RECIPES) if (r.out() == id) return true; return false; }

    // ------------------------------------------------------------ the list for the guide
    /** Everything that can be carried, by group; tools, garments, spell books and potions have pages of their own. */
    public static int group(int id) {
        if (id >= Items.BREW0 && id < Meat.MEAT0 || id == Items.TOOL || id == Items.WEAR || id == Items.RELIC) return -1; if (Items.FOOD[id] != null) return 6;
        return switch (id) {
            case Items.RAW_COPPER, Items.RAW_IRON, Items.RAW_GOLD, Items.RAW_EMBER, Items.RAW_FROST, Items.RAW_MOON, Items.RAW_SKY, Items.RAW_STAR, Items.COALS -> 2; case Items.COPPER_BAR, Items.IRON_BAR, Items.GOLD_BAR, Items.EMBER_BAR, Items.FROST_BAR, Items.MOON_BAR, Items.SKY_BAR, Items.STAR_BAR, Items.NIGHTSHARD, Items.RUBY_GEM, Items.SAPPHIRE_GEM, Items.DIAMOND_GEM, Items.LUMINITE_GEM, Items.AMBER_GEM, Items.PESO -> 3;
            case Items.BONES, Items.HIDE, Items.FEATHER, Items.JELLY, Items.FANG, Items.ANTLER, Items.CORE, WOOL, Items.OGREBONE, Items.SINEW, Items.MIMICWOOD, Items.SILK, Items.VENOMFANG, Items.CHITIN, Items.WRAITHCLOTH, Items.DRAGONSCALE, Items.DRAGONTOOTH, Items.DRAGONHEART, Items.MINOHORN, Items.LIVINGSTONE, Items.SHADEHEART, Items.WINTERHEART, Items.CINDERHEART -> 5; case GRASS, DIRT, STONE, SAND, SNOW, REDROCK, CLAY, SLATE, MOSS, ICE, SKYSTONE, CRYSTAL_CYAN, CRYSTAL_PINK -> 1; case ANCIENTWOOD, CAPFLESH, STEMFLESH, CACTUS, LOG_OAK, LOG_BIRCH, LOG_PINE, LOG_PALM, LOG_CHERRY, Items.FIBER -> 4;
            case BENCH, FURNACE, CHEST, BED, SHELF, DOOR, LADDER, TORCH, LANTERN, LAMP -> 8; default -> block(id) ? KIND[id] == K_PLANT ? 4 : Props.is(id) ? 8 : 7 : Spell.of(id) != null ? -1 : 9;
        };
    }
    private static int[] all; public static int[] all() { if (all == null) { ArrayList<Integer> l = new ArrayList<>(); for (int g = 1; g < GROUPS.length; g++) for (int i = 1; i < Items.COUNT; i++) if (Items.DEF[i] != null && !Items.DEF[i].name().isEmpty() && group(i) == g) l.add(i); all = l.stream().mapToInt(i -> i).toArray(); } return all; }

    // ------------------------------------------------------------ creatures
    public static boolean swims(Actor.Kind k) { return Swim.swims(k); }
    /** For the guide: how it lives, and what works against it. */
    public static String[] beast(Actor.Kind k) {
        return switch (k) {
            case SHEEP -> new String[]{"Sheep", "Grazes in flocks. When one takes fright, the whole flock runs with it. Wolves live on them.", "Take some and leave some: where the sheep are gone, wolves look for other food."};
            case BOAR -> new String[]{"Boar", "Roots about in woods. Minds its own business until somebody hits it, then it charges.", "Step aside with [dodge] and strike its flank."};
            case DEER -> new String[]{"Deer", "Shy and very fast. It hears running feet from fourteen metres, walking feet from eight.", "Crouch with [crouch] to get close, or use a rifle."};
            case HEN -> new String[]{"Hen", "Pecks around farms and meadows and runs from every wolf.", "Gives feathers, and sometimes an egg."};
            case WOLF -> new String[]{"Wolf", "Hunts deer, sheep, rabbits and hens in woods and cold lands, and goes for you only when hungry. If one attacks, the others join in.", "Drop raw meat: a fed wolf leaves you alone for minutes. In a fight, keep your back to a wall."};
            case COW -> new String[]{"Cow", "Grazes in meadows and around villages, slowly and all day long. Runs from everything that growls.", "Beef heals more than most meat. A furnace turns it into steak."};
            case PIG -> new String[]{"Pig", "Roots in the ground around farms, woods and marshes, and now and then digs up a mushroom.", "Stay near a pig for a while and pick up what it finds."};
            case RABBIT -> new String[]{"Rabbit", "Small, quick, and never runs straight. White in the snow, brown everywhere else. Everybody hunts it.", "Crouch with [crouch] to get close, or use a rifle."};
            case DONKEY -> new String[]{"Donkey", "Stubborn and brave. It does not run from wolves, it kicks them, and the flock around it is safer for that.", "Leave it alone. Its hooves hurt you as much as a wolf."};
            case HORSE -> new String[]{"Horse", "Lives in herds on the steppe and in the fields. The whole herd bolts when somebody comes running.", "Walk up and [Use] to ride. Match three balance cues to tame it. Feed fruit or vegetables to heal. [Lock] then [Use] near a second tame adult to breed. Foals grow up after a day of play."};
            case CAMEL -> new String[]{"Camel", "Crosses deserts that nobody else likes. Calm, until somebody hits it. It does not forget.", "Its hair makes wool as good as a sheep's."};
            case GATOR -> new String[]{"Alligator", "Lies still at the water in marshes and jungles and waits until something comes close. Bites hard, but does not go far from the bank.", "Look before you walk along the water. Step away and it gives up. A fed one stays where it is."};
            case BEAR -> new String[]{"Bear", "Lives alone in deep woods and mountains. It does not hunt you: it warns you first, standing up and roaring. Whoever stays has been told.", "Walk away when it stands up. Or drop meat, fish or honey, and it forgets about you."};
            case CAT -> new String[]{"Sabercat", "Follows quietly, low in the grass, and leaps when you look the other way. Comes in the colour of its land: tawny, white or black.", "Look at it: it stops when it is seen. Badly hurt, it gives up and runs."};
            case GLOB -> new String[]{"Glob", "A hungry jelly that moves by leaps. Swallows heavy blows, but not blades.", "Cut it. Copper sparks stun it, froststeel stops it."};
            case GRUK -> new String[]{"Gruk", "Small, green and greedy. They camp out in the open by day, raid villages by night, and some throw stones from afar.", "Take the stone throwers first. The rest run when their raid fails."};
            case BONELING -> new String[]{"Boneling", "The dead of old wars, still at their posts. They wake at night and in crypts, and lift their blade when they see your blow coming.", "Crush them: points slip between the ribs. Gold and moonsilver scatter them. Some would rather be laid to rest than beaten."};
            case GOLEM -> new String[]{"Golem", "Built to guard places whose builders are long gone. Slow, patient, enormous.", "Hammer, mace or pickaxe. Dodge the slow swing with [dodge], then strike."};
            case OGRE -> new String[]{"Ogre", "As tall as a door frame and always hungry. It sleeps by day in woods, on moors and in the hills, and walks at night with a club made of somebody it knew.", "Two pieces of meat, and it has nothing against you for minutes. Asleep it can be passed on tiptoe. Its blow is slow: dodge, then strike."};
            case TROLL -> new String[]{"Troll", "Lives in cold lands and caves. Its wounds close while you watch, and sunlight turns it to stone until dusk.", "Fire stops the mending. Lead it into the morning sun, and a pickaxe breaks what a sword could not."};
            case BULL -> new String[]{"Minotaur", "Walks in circles because its people were built for mazes. Lowers its head, scrapes the ground, and runs in a straight line.", "Stand in front of a wall and step aside: it stuns itself. The horn it leaves makes smaller foes run."};
            case MIMIC -> new String[]{"Mimic", "Looks like a chest in a deep place and waits, for years if it must. It eats pesoGems, and people who love them.", "A real chest does not breathe. Axes are good against it, and what it swallowed is yours."};
            case WEAVER -> new String[]{"Weaver", "A spider as big as a pony. Throws silk from afar and bites whoever sticks in it. The bite is poisonous.", "A dodge with [dodge] tears the web. It fears fire. Its silk makes light clothes and gliders."};
            case SKITTER -> new String[]{"Skitter", "Works for its hive and never for itself. Alone it is nothing; it is never alone.", "Hit one, and every other one nearby knows. Fight them in a narrow tunnel."};
            case QUEEN -> new String[]{"Hive Queen", "Lies in the deepest chamber of a hive and has not seen the sky since her youth. Calls new workers out of their eggs when she is in danger.", "Go for her, not for the workers. Fire helps. Royal jelly heals everything."};
            case WRAITH -> new String[]{"Wraith", "Somebody who was forgotten. Walks at night on moors, in marshes and old woods, and drinks magic from whoever comes near.", "Plain steel passes through. Use magic, a gem, gold or moonsilver, and stand by a light: it fades in the sun."};
            case GARGOYLE -> new String[]{"Gargoyle", "Sits on castles and old towers as a statue all day long. At night it remembers what it was put there for.", "By day a hammer may settle the matter early. By night watch the sky: it drops on you and climbs again."};
            case HOUND -> new String[]{"Crypt Hound", "Buried with its master, collar and all, and still on guard. Runs in twos and threes over moors at night, and in crypts.", "Drop a bone in front of it: it remembers. A mace does the rest."};
            case LYNX -> new String[]{"Rime Lynx", "Hunts alone in the snow lands, with ice in its mane. Creeps closer while you look the other way, and its bite freezes.", "Look at it, and keep fire at hand. Frost does nothing to it."};
            case BARROW -> new String[]{"Barrow Boar", "Slept on a burial mound for so long that the mound came along. It carries the stones, and what was laid under them. Rests by day on the moors.", "It charges in a straight line: step aside in front of a wall. Crouch past it while it sleeps."};
            case COLOSSUS -> new String[]{"Root Colossus", "The oldest thing in the old woods. It sleeps standing among the trees and harms nobody, until one of them falls near it.", "Fell no tree around it, or bring an axe and fire. When it lifts both arms, get away from the ground around it."};
            case TOLLKEEPER -> new String[]{"Tollkeeper", "Kept the bell at a bridge that is gone. Walks the roads at night, asks everybody for the toll, and rings for the dead when nobody pays.", "Ten pesoGems on the ground, and it lets you pass."};
            case LICH -> new String[]{"Vesper Lich", "Read one page further than anybody should. Holds the deepest rooms of crypts and towers, throws spells from afar and calls the dead to stand between you.", "Get close, bring light, and do not count on magic."};
            case WIDOW -> new String[]{"Iron Widow", "Clockwork that a locksmith built to guard a vault, long before anybody remembers which one. It still spins, only its thread is wire now.", "Blades slide off. Use a hammer, or lay down an iron bar: it stops to mend itself with it and forgets you."};
            case SALT -> new String[]{"Saltbound", "A sailor who went down with the ship and came back up the beach. The anchor is still tied to the wrist, and it throws it.", "Stay out of its line when it swings the chain. It mends in water, so fight it on dry sand. A warm stew reminds it who it was."};
            case TOAD -> new String[]{"Mire Toad", "Older than the marsh, and big enough to carry a garden on its back. Swallows whatever its tongue brings home.", "Hop aside when it opens its mouth. It loves beetles: a piece of chitin keeps it busy."};
            case BASILISK -> new String[]{"Glass Basilisk", "Grew among crystals until it was one. Whoever holds its gaze slowly turns as stiff as the statues around its den.", "Look away, or raise a shield: it cannot bear its own reflection. Hammers and maces crack it."};
            case DRAKE -> new String[]{"Belfry Drake", "A small cousin of the dragons that nests in towers and old steeples. It rings the bells by accident, and is ashamed of it.", "Shoot it while it hangs in the air. Frost makes it land. It does not mind fire at all."};
            case MANTICORE -> new String[]{"Cave Manticore", "The face of a lion, the wings of a bat, and at the other end something nobody should have to look at twice.", "Its tail strikes over its head, so stay at its side. The poison is worse than the claws."};
            case HYDRA -> new String[]{"Catacomb Hydra", "Three heads that do not agree about anything except you. Cut one off and it grows back, a little angrier.", "Fire closes the wound: set it alight and what is lost stays lost."};
            case MOON -> new String[]{"Moon Eater", "A moth that drinks moonlight, and sleeps through the day with its wings spread. The dust from them makes people drowsy.", "Get out of the dust cloud. It burns easily, and by day it hardly wakes."};
            case PAL -> new String[]{"Companions", "Kettle sprites, loaf cats, brook otters and a dozen more. They live around villages, gardens and quiet water, and bring small gifts to whoever they like.", "They hurt nobody. Something from a kitchen is all it takes."};
            case HAG -> new String[]{"Briar Hag", "Lives in old woods and marshes, wears what falls from the trees, and knows what every mushroom is good for. Roots do what she says, and her nails are poisonous.", "Three mushrooms on the ground buy a potion. Otherwise fire, and never stand still when the ground stirs."};
            case SEXTON -> new String[]{"Pale Sexton", "Dug graves until one was left over. Keeps digging on moors at night, and holds the door to the deepest room of every crypt. Each blow it lands mends it.", "Do not let it hit you. Crush it, and step off the ground that moves."};
            case GUTTER -> new String[]{"Gutterkin", "Rat folk from mines and cellars. They do not want to hurt anybody, they want pesoGems: one hit, a hand in your pocket, and gone.", "Catch the one who runs and everything comes back. A piece of bread makes friends."};
            case WAX -> new String[]{"Wax Pilgrim", "Walks through caves and sunken temples with its own light, on the way to somewhere it has forgotten. Harms nobody who does not harm it.", "Let it walk ahead: it lights the way. In a fight it burns what it touches, and fire melts it."};
            case DRAGON -> new String[]{"Dragon", "Sleeps on its hoard on the highest peaks. Every land has its own: fire in the hot, frost in the cold, storm and poison in between.", "Walk softly, or crouch, and it sleeps on. Lay five hundred pesoGems before it, and it leaves you in peace. In a fight run sideways from its breath and strike when it lands."};
            default -> new String[]{"People", "Everybody in a village has a name, an age and a job, and remembers what you did.", "Hurt one, and the guards come."};
        };
    }
    /** One line about an animal, for the sign that names what is in sight. */
    static String mood(Mob m, boolean crouch) {
        if (m.kin != null && m.target() == null) return m.kin.about(); if (m.fed() > 0) return "Has eaten. Leaves you alone";
        return switch (m.kind) {
            case PAL -> m.kin == null ? "Peaceful" : m.kin.about();
            case DEER, RABBIT -> crouch ? "Has not noticed you" : "Shy: crouch to get close";
            case BOAR, DONKEY, CAMEL -> "Leave it alone, or be ready";
            case HORSE -> "Walk up and [Use] to ride. Balance through three bucks.";
            default -> "Peaceful";
        };
    }
    static String pretty(Actor.Kind k) { return beast(k)[0]; }
    static String cap(String s) { return s.isEmpty() ? s : Character.toUpperCase(s.charAt(0)) + s.substring(1); }
    static String low(String s) { return s.isEmpty() ? s : Character.toLowerCase(s.charAt(0)) + s.substring(1); }
}
