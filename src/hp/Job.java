package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import engine.anim.Gesture;
import java.util.*;

/**
 * What people do for a living. The job decides the building they work in, the sign over its door, their clothes and tool,
 * how they move at work, what they say, and what they sell and buy (see Shop).
 */
public enum Job {
    // the main hall
    ELDER("Elder", -1, 0, 260, "circlet", null, Gesture.READ, "Every road in %s ends at my table, sooner or later.", "Keep the peace here and %s keeps a bed for you.", "I was born in the house by the well. I mean to die there too, but not today."),
    GUARD("Guard", -1, 0, 30, "", Type.SPEAR, Gesture.NOD, "Eyes open, blade dry. That's the whole job.", "The %s sleeps because we don't.", "Saw lights on the ridge last night. Bones, most likely."),
    SCRIBE("Scribe", -1, 0, 90, "cap", null, Gesture.READ, "Write it down or it never happened.", "The roll of %s goes back nine generations.", "Maps, paper, ink. Mind your fingers."),
    // the backbone of every village
    SMITH("Smith", 0, 0, 170, "bandana", Type.MACE, Gesture.HAMMER, "Copper bends, iron holds, diamond bites.", "Bring me metal and I'll make it worth your while.", "Hear that ring? That's a good blade being born."),
    FARMER("Farmer", 15, 0, 60, "straw", Type.SCYTHE, Gesture.HOE, "The soil of %s is kind this season.", "Rain on Monday, pumpkins by the moon.", "The scarecrow does half the work and none of the talking."),
    ENCHANTER("Enchanter", 2, 0, 220, "wizard", Type.STAFF, Gesture.READ, "Don't touch the crystal. It touches back.", "Magic is only patience with better light.", "Every rune is a question. The blade is the answer."),
    INNKEEPER("Innkeeper", 10, 0, 130, "", null, Gesture.STIR, "Sit down before you fall down, wanderer.", "The stew is hot and the gossip is hotter.", "Best beds in %s. Only beds, too."),
    MERCHANT("Merchant", 15, 0, 420, "turban", null, Gesture.POINT, "From the far coast to your hands. Look closely!", "I sell what I find, and I find strange things.", "Today's treasure won't be here tomorrow."),
    // useful trades
    BAKER("Baker", 1, 1, 80, "chef", null, Gesture.KNEAD, "Smell that? Up before the birds for that.", "Eat something. You look like a boneling.", "Bread first, then heroics."),
    MILLER("Miller", 15, 1, 70, "bandana", null, Gesture.STIR, "The wind works, I only sweep up after it.", "Wool, thatch, wings. What will it be?", "Jump from the peak with my glider. You'll thank me."),
    TAILOR("Tailor", 3, 1, 130, "", null, Gesture.WEAVE, "That collar. No. Let me help you.", "Silk remembers, wool forgives.", "Everyone in %s wears my stitches."),
    CARPENTER("Carpenter", 15, 1, 90, "cap", Type.AXE, Gesture.HAMMER, "Measure twice, curse once.", "A good chair outlives a bad king.", "That beam up there? Mine."),
    MASON("Mason", 15, 1, 100, "bandana", Type.HAMMER, Gesture.HAMMER, "A good roof makes a good home.", "Stone is honest. It tells you where it wants to break.", "Press [build] and raise a wall. See how easy it is?"),
    HERBALIST("Herbalist", 6, 1, 90, "hood", null, Gesture.STIR, "Glowcaps grow where water sleeps.", "A tonic a day keeps the grave away.", "Moonbloom at midnight, never at noon."),
    HUNTER("Hunter", 15, 1, 80, "hood", Type.SPEAR, Gesture.INSPECT, "Wolves hunt in packs. So should you.", "Aim for the head. Works on nearly everything.", "The deer know me by name by now."),
    GUNSMITH("Gunsmith", 15, 1, 160, "goggles", Type.PISTOL, Gesture.HAMMER, "Loud, isn't it? That's the point.", "Keep your powder dry and your ears covered.", "A clean barrel never lies."),
    JEWELLER("Jeweller", 15, 1, 300, "goggles", null, Gesture.INSPECT, "Hold it to the light. There. You see?", "Purple gems buy houses. Golden ones buy silence.", "I cut the stone in the elder's ring."),
    FISHER("Fisher", 12, 1, 60, "straw", null, Gesture.KNEAD, "The big one is still down there.", "Rivers give, if you sit still long enough.", "Smell? What smell?"),
    MINER("Miner", 15, 1, 110, "goggles", Type.PICK, Gesture.HAMMER, "Green gems up high, purple ones where it's dark.", "If the rock hums, run.", "Down there it's always the same time."),
    // the beautiful trades
    FLORIST("Florist", 13, 2, 60, "flowers", null, Gesture.WEAVE, "Blue for sorrow, red for courage, yellow for breakfast.", "Every window in %s should have a flower.", "Talk to them. They grow better. People too."),
    PAINTER("Painter", 4, 2, 80, "beret", null, Gesture.PAINT, "Don't move. No, really, the light is perfect.", "I have painted that mountain forty times. It keeps winning.", "Blue is the most expensive way to be sad."),
    POTTER("Potter", 5, 2, 70, "bandana", null, Gesture.SHAPE, "Clay has a memory. Be gentle.", "Turn, press, breathe. Turn, press, breathe.", "The crooked ones are my favourites."),
    BARD("Bard", 7, 2, 50, "feather", null, Gesture.PLAY, "Do something heroic, I'm out of verses.", "This one is about %s. It's short.", "They laughed in the last town. Mostly at the right time."),
    BEEKEEPER("Beekeeper", 8, 2, 60, "veil", null, Gesture.INSPECT, "Move slowly. They hate drama.", "Forty thousand daughters and not one writes.", "Honey never spoils. I do."),
    STARGAZER("Stargazer", 9, 2, 90, "wizard", null, Gesture.INSPECT, "One of them fell last week. Did you hear it?", "The sky over %s is older than the word for it.", "Come back at night. The day is dull."),
    CANDLEMAKER("Candlemaker", 11, 2, 60, "cap", null, Gesture.STIR, "One for the table, one for the dead.", "Beeswax, never tallow. We have standards.", "The dark is only a room without me in it."),
    DOLLMAKER("Dollmaker", 14, 2, 80, "flowers", null, Gesture.PAINT, "Each one gets a name before it gets a face.", "Fired twice, painted three times, loved forever.", "This one looks like you. I made it before you came."),
    // people without a trade
    CHILD("Child", -1, 3, 1, "", null, Gesture.GIGGLE, "Are you a real hero? Prove it!", "You're it!", "I found a frog. It's a secret. The frog, I mean."),
    VILLAGER("Villager", -1, 3, 12, "", null, Gesture.WAVE, "Lovely day in %s, isn't it?", "My cousin moved to the coast. Never writes.", "Have you seen a hen? Brown. Answers to nothing."),
    // the lizard folk of Deepwell and their five trades, see Lizard. New trades go to the end: worlds remember people by their number
    HEWER("Basalt Mason", -1, 4, 190, "", Type.HAMMER, Gesture.HAMMER, "Your houses argue with the hill. Ours asked it first.", "Black stone keeps the warmth. Pale stone keeps the count.", "Strike once, listen twice. The rock tells you the rest."),
    TENDER("Glowcap Tender", -1, 4, 110, "", null, Gesture.STIR, "The small ones light the way. The big ones light the mood.", "You carry fire in your hand? How tiring. Ours grows.", "Never pick the blue one that hums. It is counting."),
    KEEPER("Cistern Keeper", -1, 4, 150, "", Type.SPEAR, Gesture.INSPECT, "All of %s drinks from one bowl. So we do not spit.", "The water was here first. We only gave it a shape.", "You smell of rain. Tell me what it is like."),
    KILNER("Ember Potter", -1, 4, 140, "", null, Gesture.SHAPE, "A pot is a promise that something will be kept.", "Sit by the kiln. Cold blood, warm company.", "If it cracks, it was not finished talking."),
    ECHO("Echo Elder", -1, 4, 260, "", Type.STAFF, Gesture.READ, "I remember it for all of us. That is why I walk slowly.", "Sing down the well, and %s answers. It takes a week.", "Your kind writes things down. Ours says them until the stone knows them."),
    /** The ruler of a big town, who lives in a manor of their own. */
    RULER("Ruler", -1, 0, 640, "circlet", null, Gesture.READ, "They think I decide things. Mostly I listen, and then I sign.", "%s was here before me and will be here after me. I only hold the door.", "A fine house is a cold house until somebody knocks. Come in.", "I know every name in %s. That is the whole secret.");

    /** Emblem on the sign, -1 for none; kind of trade: 0 found everywhere, 1 useful, 2 decorative, 3 no trade, 4 the lizard folk's own; pesoGems they carry. */
    public final String title; public final int sign, kind, wealth; public final String hat; final Type tool; final Gesture craft; private final String[] lines;
    Job(String t, int s, int k, int w, String h, Type tl, Gesture g, String... l) { title = t; sign = s; kind = k; wealth = w; hat = h; tool = tl; craft = g; lines = l; }

    /** Which kind of lizard does this, 0 to 4, or -1 for the trades of humans. */ public int scaly() { return kind == 4 ? ordinal() - HEWER.ordinal() : -1; }
    public boolean trades() { return kind != 3 && this != GUARD && this != ELDER && this != RULER; }
    public static Job of(int i) { Job[] v = values(); return i < 0 || i >= v.length ? VILLAGER : v[i]; }
    public static List<Job> of(int kind, Random r) { ArrayList<Job> l = new ArrayList<>(); for (Job j : values()) if (j.kind == kind) l.add(j); Collections.shuffle(l, r); return l; }

    /** Something this person says; place is the name of the village. */
    public String line(int n, boolean night, String place) {
        String[] dark = {"Late to be walking about, wanderer.", "The bones walk at night. Keep your lamp lit.", "Mind the dark. I'm off to bed."};
        String s = night && kind < 4 && this != GUARD && this != STARGAZER ? dark[Math.floorMod(n, 3)] : lines[Math.floorMod(n, lines.length)];
        return s.replace("%s", place);
    }

    /** Colours of the working clothes: cloth and trim. The people of the hall wear the colours of their state. */
    int[] cloth(Random r, int a, int b) {
        int[][] own = switch (this) {
            case ELDER, GUARD, SCRIBE, RULER -> new int[][]{{a, b}};
            case SMITH, GUNSMITH, MINER -> new int[][]{{0x4a4038, 0x8a5a34}, {0x5a4a44, 0xa8603a}, {0x3f4650, 0x9a7044}};
            case FARMER, MILLER -> new int[][]{{0x7a8f4a, 0xe8d090}, {0x9a7a3a, 0xf0e0b8}, {0x5f7f9a, 0xe0c070}};
            case ENCHANTER, STARGAZER -> new int[][]{{0x4a2f7e, 0xe8c050}, {0x23407e, 0xbfd8ff}, {0x2c5f66, 0xf0d080}};
            case BAKER -> new int[][]{{0xf2ead8, 0xc8593a}, {0xf0e4cc, 0x5f8f9a}};
            case HERBALIST, HUNTER -> new int[][]{{0x3f6a44, 0xc8a860}, {0x5a6a3a, 0x8a5a34}};
            case MERCHANT, JEWELLER -> new int[][]{{0x8a2440, 0xf0c050}, {0x1f6a70, 0xf0c050}, {0x5a2a6e, 0xf0d890}};
            case FLORIST, DOLLMAKER -> new int[][]{{0xe08aa4, 0xfff0e0}, {0x9ac07a, 0xf8c8d8}, {0xf0b880, 0xfff4e0}};
            case PAINTER, POTTER -> new int[][]{{0x3f5f8a, 0xf0e0c0}, {0xa8603a, 0xf0d8b0}, {0x6a8f8a, 0xf0a860}};
            case BARD -> new int[][]{{0xc83a3a, 0xf0c850}, {0x2f7a4a, 0xf0c850}};
            case HEWER, TENDER, KEEPER, KILNER, ECHO -> new int[][]{{0xffffff, 0xffffff}};
            case BEEKEEPER, CANDLEMAKER -> new int[][]{{0xe8c870, 0x7a5a30}, {0xf0e6d0, 0xd8a040}};
            default -> new int[][]{{0x4a7a5a, 0xd8b060}, {0x8a4a3a, 0xe8d8b8}, {0x3f5f8a, 0xd8b060}, {0x9a7a3a, 0xa84a38}, {0x6a4a7a, 0xe8d8b8}, {0x4a7f86, 0xd8b060}, {0xa8603a, 0xe8d8b8}};
        };
        return own[r.nextInt(own.length)];
    }
}
