package hp;

import java.util.*;

/**
 * What stands on the shelves of villages, towers and temples. Every shelf holds one book and always the same one.
 * What the books say is true in this world: how foes think, where metals hide, how brews and enchantments work. Saved by name.
 */
public enum Book {
    // ------------------------------------------------------------ the world
    GEMS("The Gem That Is Money", "Orla Penrose, counting-house keeper",
        "People ask who decided that a stone should buy bread. Nobody did. The gems grow in the rock everywhere, a few here, a few there, and they do not rust, rot or burn.\nGreen ones lie close to the grass. Blue and red ones like company and depth. The purple sit where no lamp has been, and a golden one buys a house.\nMonsters collect them for the shine. Look at the colour that falls from one and you know how long it has been collecting."),
    ISLES("Why the Isles Do Not Fall", "Brother Emmet of the high hospice",
        "I have asked the isles myself, lying on my back in the grass below. They did not answer, but I noticed three things.\nThe rock up there is pale and weighs a third of what it should. Water runs off the edge and never seems to run out. And where the grass below bends upward on a still day, the wind goes up like smoke in a chimney.\nA person with a glider and more courage than I have could ride it."),
    BONES_("What the Dead Want", "Written by a gravedigger, unsigned",
        "They are not angry. That is the first mistake people make.\nThe ones that walk at night walk because something was taken out of their house: a cup, a bell, a crown, it does not matter what. They look for it in our cellars because they cannot tell our cellars from theirs.\nI brought one its own ring back once, all the way down. It sat down on the steps, put the ring on, and that was the end of forty years of trouble."),
    GRUKS("Manners Among Gruks", "Tamsin Vole, travelling merchant",
        "A gruk does not steal. A gruk collects. In their mind the road is theirs, the bridge is theirs, and you are late with the rent.\nSo I pay. I walk up with open hands, put down what their chief likes best, and look at my boots while he counts. In eleven years I have lost two hats and no blood.\nThe ones who draw a sword first pay more."),
    GLOBS("On Slime", "Doctor Hedda Quill",
        "I kept a glob in a tub for a year. It ate leaves, soap and one of my shoes. It was never wicked, only thirsty.\nThey were clear once, like spring water. Then the light went out of the wells they come from. Put a shining stone back into such a well and watch: the green goes out of them from the bottom up.\nCopper hurts them more than iron. The shoe was iron-tipped."),
    PACKS("The Hungry Months", "Old Corvin, hunter",
        "Count the deer before you count the wolves. When the herd is fat you will not see a grey back all winter. When the herd is gone they come to the fence, and they do not come for fun.\nThrow meat. Walk away slowly. They remember a face for longer than most people do.\nIf you must fight, put your back to a rock. They always send one behind you."),
    GOLEMS("Who Built the Golems", "From the papers of a wall-builder",
        "We did. It is in none of the songs, but it is in the bills. So much for clay, so much for a warm stone to put in the chest.\nThey were made to carry blocks for the first walls. When the walls were done, nobody went back down to tell them.\nThey are not guarding anything. They are waiting for the foreman. A hammer opens the plates best, may we be forgiven."),
    FIRST_WALL("The First Wall", "Reader for the village schools, page nine",
        "A hundred masons raised the first wall of the first town. It took them a summer. On the last evening they put their hands into the wet mortar, all hundred, side by side.\nThe town is gone and the wall is a hill now. But masons still press one palm into the last stone when nobody is looking, and some say that when a house is about to fall on a child, there are suddenly more hands holding it up than there are people."),
    LAST_HOUR("The Hour That Was Left Over", "A bedtime story",
        "When the days were made, they were cut from one long piece, and at the end an hour was left. It did not fit anywhere.\nIt could have been thrown away. Instead it was let go. It has been walking ever since, very quietly, and wherever it stops, everything stops with it: the rain, the clock, the wolf in the air.\nIf you ever have time for one more breath than you should have had, say thank you."),
    STARS("Where They Come Down", "Ilse Thorn, stargazer",
        "A falling star is a stone with a long journey behind it. It hits hard, burns the grass in a ring, and then it lies there and hums.\nThe metal inside is the heaviest I have ever lifted and the best I have ever seen worked. You will not scratch it with anything less than diamond.\nLook for round holes in flat land. The land itself does not make round holes."),
    DEEP_METALS("Four Metals Nobody Sells", "Aldous Fenn, miner, before his cough",
        "Emberite sits where it is hot, near the burning rock. Froststeel sits where snow has not melted since my grandmother. Moonsilver is in the dark of the deep, and it only looks like tin until midnight. Skysilver is not below us at all.\nBring a diamond pick or go home.\nNightglass is not a metal, it is a bad temper. Sharp enough to shave with, and it breaks if you say the wrong word."),
    WEATHER("Things My Knee Knows", "Collected by a fisher",
        "Cloud like fish scales: tomorrow is wet. Cloud like a wall: it is wet already, you just have not noticed.\nFog lies in valleys in the morning because it is lazy. Walk up and you are out of it.\nStay out of open water in a storm, and off the ridge. Trees are not shelter, trees are invitations."),
    STATES("A Short Book of Long Quarrels", "Schoolmaster Pell",
        "There are many flags in the world and all of them claim the same hill.\nThe borders you see on a map were mostly drawn by rivers, and the rivers have moved since. Ask in any village and they will tell you their lord is the sensible one.\nWhat matters is this. Your good name does not travel as fast as you do, but it does travel. Hurt a town and the next one will have heard of a stranger. Help it, and they will have heard of a friend."),
    CLAY_FACES("Fired Twice", "Wen Marrable, dollmaker",
        "People here have round faces, so I make round faces. White slip, fired. Red for the cheeks, fired again. The mouth last, because the mouth decides.\nA doll with a closed mouth is keeping a secret. A doll with an open one has just told it.\nI never paint fear. There is enough of that about for nothing."),
    HOUSES("How to Build on a Slope", "Garrick Moss, carpenter",
        "Do not fight the hill. Set the floor to the highest corner and let the wall go down to meet the ground on the other side, all the way, no gaps. A house with air under it is a table.\nRoof first in your head, walls second, door last. Put the door where you would come home from.\nAnd leave one window toward the thing you like looking at."),
    // ------------------------------------------------------------ brews
    KITCHEN_WAR("The Butcher's Cup", "A camp cook", "Before a hard day I give them this: one piece of raw meat, two poppies, water, a quarter of an hour. It tastes of coins.\nThey call it Ox Blood, though there never was an ox. They swing harder and complain less. Do not give it to children or to accountants.", Brew.OXBLOOD),
    FOREST_CUP("What the Oak Drinks", "Mother Sedge, herbalist", "Three fronds of fern, one bone, slowly. Stir against the sun.\nThe skin does not turn to bark, whatever they tell you. It only forgets to be soft for a while. I have seen a woman walk out of a bramble hedge laughing.", Brew.BARKSKIN),
    RUNNERS("The Post Must Arrive", "Regulations for messengers, appendix", "Item one: a messenger who is caught by wolves has not delivered.\nItem two: two feathers and two sunblooms in hot water make the drink called Harefoot. It is to be taken at the last house, not at the first.\nItem three: running indoors remains forbidden.", Brew.HAREFOOT),
    LAMPLESS("Without a Lamp", "A tomb robber's notebook", "Lamps give you away. Better: two glowcaps, two carrots, boil until the water looks back at you.\nFor some minutes the dark is only a kind of grey. The bones do not know why you do not stumble. I have retired on this recipe and I am leaving it here because my conscience is bad.", Brew.OWL),
    PEARLS("Songs of the Pearl Women", "Written down on the coast", "Fish for the breath, reed for the throat, lily for the lightness.\nOne fish, two reeds, one lily, and down we go. Otter Oil, our mothers called it. We come up when the song is over, and it is a long song.", Brew.OTTER),
    GOATS("In Praise of Goats", "A shepherd with time on her hands", "The goat does not climb because it is strong. It climbs because nobody told it about falling.\nTwo sprigs of heather and an antler, ground fine, in warm milk if you have it. After that you will not have heard about falling either, for a while.", Brew.CLIFFMILK),
    GAMBLER("The Fox and the Amber", "A card player, name scratched out", "I do not cheat. I drink. One amber, three skybells, and wait until the stone lets go of its colour.\nLuck is a fox. It does not come when called. But it likes to sit near warm things.", Brew.FOX),
    QUIET_EXIT("How to Leave a Party", "A thief, probably", "Two bones, a mushroom, one moonbloom picked at the proper hour. You will have half a minute in which you were never here.\nDo not hit anybody. The moment your hand means harm, the mist is gone and everyone turns round at once. Ask me how I know.", Brew.GRAVEMIST),
    // ------------------------------------------------------------ enchantments
    RED_THREAD("The Red Thread", "Magistra Yole", "There is a thread from every wound back to the hand that made it. Most hands let go of it.\nLay a ruby on the blade and say so, and the blade will hold on. What leaves the other comes home to you. A little. It is always only a little, and it is never free.", Power.LEECH),
    BIG_THINGS("On Bringing Down Large Things", "Bardolph the Short", "Hit the knee. If there is no knee, hit what holds the rest up.\nThe rune for this wants a golem's warm heart beside it, for a large thing knows best where a large thing breaks.", Power.GIANT),
    THUNDER_BOOK("Lightning Is Lonely", "Magistra Yole", "Lightning never wants the one it strikes. It wants to go on, to the next and to the next, until it finds the ground.\nBind it with a sapphire, which is cold and patient, and let it go a little at a time. Stand apart from your friends.", Power.THUNDER),
    WIND_BOOK("The Edge Beyond the Edge", "Sword-dancer Ghis", "A good cut does not end where the steel ends. Swing until you hear the air tear. Then swing as if the air were the blade.\nFor those who cannot spare twenty years there is the rune. It asks for feathers, a good many.", Power.WIND),
    SUN_BOOK("Noon, Kept", "The lamp-keepers of the mountain hospice", "Hold luminite to the steel from sunrise to sunset and do not let a shadow cross it. Whoever carries it afterwards carries a piece of noon.\nThings that live in the dark have never met noon. Be kind and introduce them slowly.", Power.SUN),
    HEARTH("Sewing for Soldiers", "A mother of four", "A stitch over the heart, a stitch over the heart, a stitch over the heart. It is the only part they never check.\nUse red thread and a ruby, small, on the inside. It will give them one beat more than they came with.", Wear.Boon.HEARTY),
    SOFT_LANDING("Falling, a Beginner's Guide", "Glider-maker, third floor", "Everybody can fall. Landing is the trade.\nTen feathers sewn into the hem and the right word on each of them. You will still feel foolish, but you will feel it standing up.", Wear.Boon.FEATHER),
    HEDGE("The Hedge Knight", "A ballad, abridged", "He had no shield, he had no horse, he had a coat of briar. And every hand that struck at him went home and sat by the fire.\nThe weaver who made it used fangs for the thorns. She said they remember what they are for.", Wear.Boon.THORNS),
    MENDER("Cloth That Minds Itself", "Tailors' guild, not for sale", "Ancient wood keeps growing for a hundred years after it is cut. A splinter of it, woven in, and the cloth picks up the habit.\nTell the customer it was expensive work. It was, once.", Wear.Boon.MENDING);

    public static final Book[] ALL = values();
    public final String title, author, text; /** What it teaches, or null. */ public final Brew brew; public final Power power; public final Wear.Boon boon;
    Book(String t, String a, String x) { this(t, a, x, null, null, null); }
    Book(String t, String a, String x, Brew b) { this(t, a, x, b, null, null); }
    Book(String t, String a, String x, Power p) { this(t, a, x, null, p, null); }
    Book(String t, String a, String x, Wear.Boon b) { this(t, a, x, null, null, b); }
    Book(String t, String a, String x, Brew b, Power p, Wear.Boon w) { title = t; author = a; text = x; brew = b; power = p; boon = w; }

    /** The book on this shelf. Shelves that belong together hold different ones. */
    public static Book on(int seed, int x, int y, int z) {
        long h = (x * 0x9E3779B97F4A7C15L) ^ (z * 0xC2B2AE3D27D4EB4FL) ^ y * 0x165667B19E3779F9L ^ seed * 31L; h ^= h >>> 31; h *= 0xBF58476D1CE4E5B9L; h ^= h >>> 29; return ALL[(int) Math.floorMod(h, ALL.length)];
    }
    /** What it teaches in a few words, or null. */
    public String teaches() { return brew != null ? "Recipe: " + brew.title : power != null ? "Enchantment: " + power.title : boon != null ? "Enchantment: " + boon.title : null; }
}
