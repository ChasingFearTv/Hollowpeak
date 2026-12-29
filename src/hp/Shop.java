package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import hp.Items.Stack;
import java.util.*;

/**
 * What one villager sells and buys. The goods depend on the job and are rolled anew every other day, with a small chance
 * that something very precious lies on the counter. Each villager also has a purse: that is all they can pay you with.
 */
public final class Shop {
    public static final class Offer { public final Stack s; public final int price; public int left; /** The rare find of the day. */ public final boolean treasure; Offer(Stack s, int p, int l, boolean t) { this.s = s; price = p; left = l; treasure = t; } }

    public final Job job; public final int period; public final ArrayList<Offer> offers = new ArrayList<>(); public int purse; /** Cards this person would part with. */ public final ArrayList<Perk> deck = new ArrayList<>();

    public static int period(int day) { return day / 2; }
    /** The same villager on the same day always has the same goods. */
    public Shop(Job j, long who, int day, double luck) {
        job = j; period = period(day); Random r = new Random(who * 0x5DEECE66DL + period * 7919L ^ 0x2545F4914F6CDD1DL); r.nextInt(); purse = (int) (j.wealth * (.6 + r.nextDouble() * .9)); if (j.trades()) { stock(r, luck); deal(new Random(who * 0x9E3779B97F4A7C15L ^ period * 104729L), luck); }
    }

    // ------------------------------------------------------------ what things are worth, in pesoGems
    private static final double[] WORTH = new double[COUNT];
    private static void w(double v, int... ids) { for (int i : ids) WORTH[i] = v; }
    static {
        Arrays.fill(WORTH, 1); w(2, HIDE, WOOL, WOOL_RED, WOOL_BLUE, WOOL_GOLD, JELLY, MEAT, POWDER, MARBLE, GLASS, ROOF_TEAL, REED, LILY); w(3, RAW_COPPER, HIDE, TORCH, FRIED_EGG, DOOR); w(4, FANG, ROAST, GLOWCAP, HONEY, GRILLED_FISH, FISH, BREAD, Props.PUMPKIN); w(5, COPPER_BAR, RAW_IRON, STEW, LADDER, MOONBLOOM); w(7, ANTLER, PIE, GLOWFRUIT, LANTERN, RUNESTONE);
        w(9, IRON_BAR, CHEST, FURNACE, BENCH, SHELF, Props.BARREL, Props.CRATE, Props.CHAIR, Props.TABLE, Props.SACKS, Props.HAY, Props.LOGPILE, Props.CANDLES, Props.FLOWERBOX, Props.SHRUB); w(12, TONIC, RAW_GOLD, BED, Props.TROUGH, Props.SCARECROW, Props.GOODS, Props.BREAD, Props.SIGN, Props.VASES); w(18, AMBER_GEM, ANCIENTWOOD, GOLD_BAR, LAMP, Props.RUG, Props.BANNER, Props.HIVE, Props.GRINDSTONE, Props.CAULDRON, Props.FISHRACK, Props.DUMMY);
        for (Trinket t : Trinket.ALL) w(new int[]{60, 120, 260, 620, 1800}[t.rarity.ordinal()], t.item); for (Home.Piece h : Home.ALL) w(new int[]{14, 26, 60, 140, 400}[h.step().ordinal()], h.id()); w(3, BUTTER, APPLE); w(10, TEACUPS, DROWSE); w(16, QUILTS, MENDING); w(90, GRAVEBELL); w(28, LUMINITE_GEM, CRYSTAL_CYAN, CRYSTAL_PINK, Props.RACK, Props.WHEEL, Props.LECTERN, Props.LAMPPOST, Props.BRAZIER); w(40, RUBY_GEM, SAPPHIRE_GEM, RAW_EMBER, RAW_FROST, NIGHTSHARD, M_COPPER, Props.ANVIL, Props.LOOM, Props.EASEL, Props.HARP, Props.MAPTABLE, Props.BOTTLES); w(50, RAW_MOON, M_IRON, GLIDER, Props.DOLLS, Props.BELL); w(65, EMBER_BAR, FROST_BAR, RAW_SKY, BOAT, Props.TELESCOPE); w(75, MOON_BAR); w(90, SKY_BAR, M_GOLD, Props.STATUE); w(620, SHADEHEART, WINTERHEART, CINDERHEART); w(140, DIAMOND_GEM, CORE, Props.THRONE, Props.ALTAR); w(190, RAW_STAR); w(280, STAR_BAR); w(800, M_DIAMOND); for (Meat m : Meat.ALL) { w(1.5 + m.rawHearts, m.raw()); w(1.5 + m.roastHearts, m.roast()); } for (Brew b : Brew.ALL) w(b == Brew.GRAVEMIST || b == Brew.FOX ? 34 : 20, b.item()); w(.5, SHOT, SHELLS, STICK, DIRT, COBBLE, STONE, SAND, TILTH, PATH);
    }
    private static final double[] RARE = {1, 1.7, 3.2, 7, 17}, BOOK = {40, 90, 210, 600, 1700};
    public static double value(Stack s) {
        if (s == null) return 0; if (s.id == PESO) return 1;
        if (s.tool != null) { Tool t = s.tool; double b = 7 * Math.pow(1.85, Items.HEADS[t.head].tier()) + 3 * t.handle + (t.gem > 0 ? WORTH[GEMS[t.gem].item()] * .8 : 0); return b * RARE[t.rarity.ordinal()] * (t.type.gun() ? 1.6 : 1) * (1 - .6 * t.used / (double) Math.max(1, t.uses())); }
        if (s.wear != null) { Wear w = s.wear; double b = 5 + 260 * w.guard().armor() * w.slot.share + (w.made >= 9 ? 40 : w.made * 2); return b * RARE[w.rarity.ordinal()] * (1 - .6 * w.used / (double) Math.max(1, w.uses())); }
        Spell p = Spell.of(s.id); return p != null ? BOOK[p.rarity.ordinal()] : WORTH[s.id];
    }
    /** Price of an offer for a customer, k is how well they bargain (1 is the plain price). */ public int price(Offer o, double k) { return Math.max(1, (int) Math.round(o.price * k)); }
    /** What a customer pays for one. */ static int price(Stack s, double k) { return Math.max(1, (int) Math.ceil(value(s) * k)); }

    // ------------------------------------------------------------ cards
    private static final double[] CARD = {45, 100, 240, 650, 1800}; static double worth(Perk c) { return CARD[c.rarity.ordinal()]; }
    /** What kinds of cards this trade is about. */
    private static Set<Perk.Way> about(Job j) {
        return switch (j) {
            case SMITH -> EnumSet.of(Perk.Way.BLADES, Perk.Way.WORK); case GUNSMITH -> EnumSet.of(Perk.Way.GUNS); case MINER, CARPENTER, MASON, POTTER -> EnumSet.of(Perk.Way.WORK, Perk.Way.BODY); case ENCHANTER -> EnumSet.of(Perk.Way.MAGIC, Perk.Way.ART); case STARGAZER, CANDLEMAKER -> EnumSet.of(Perk.Way.SPIRIT, Perk.Way.SHADOW, Perk.Way.MAGIC); case SCRIBE -> EnumSet.of(Perk.Way.SKILL, Perk.Way.MAGIC);
            case HUNTER -> EnumSet.of(Perk.Way.GUNS, Perk.Way.SHADOW, Perk.Way.PET); case FARMER, BEEKEEPER -> EnumSet.of(Perk.Way.PET, Perk.Way.WORK); case FISHER -> EnumSet.of(Perk.Way.ROAM); case INNKEEPER, BAKER, HERBALIST, MILLER -> EnumSet.of(Perk.Way.BODY, Perk.Way.PEOPLE); case TAILOR -> EnumSet.of(Perk.Way.SHADOW, Perk.Way.ROAM); case MERCHANT -> EnumSet.allOf(Perk.Way.class); default -> EnumSet.of(Perk.Way.PEOPLE, Perk.Way.SKILL);
        };
    }
    /** Is the card about what this person does for a living? */ public boolean likes(Perk c) { return about(job).contains(c.way); }
    private void deal(Random r, double luck) {
        int n = job == Job.MERCHANT ? 5 + r.nextInt(2) : job == Job.ENCHANTER || job == Job.SCRIBE || job == Job.STARGAZER || job == Job.BARD ? 2 + r.nextInt(2) : 1 + r.nextInt(2); Set<Perk.Way> own = about(job);
        for (int t = 0; t < 200 && deck.size() < n; t++) { Rarity q = Rarity.roll(r, luck + (job == Job.MERCHANT ? .8 : 0)); boolean any = r.nextInt(4) == 0; ArrayList<Perk> l = new ArrayList<>(); for (Perk c : Perk.ALL) if (c.rarity == q && (any || own.contains(c.way)) && !deck.contains(c)) l.add(c); if (!l.isEmpty()) deck.add(l.get(r.nextInt(l.size()))); }
    }

    // ------------------------------------------------------------ goods
    private void add(Stack s, int left, double k) { for (Offer o : offers) if (o.s.id == s.id && o.s.name().equals(s.name())) return; offers.add(new Offer(s, Math.max(1, (int) Math.ceil(price(s, k) * Math.max(1, s.tool == null && s.wear == null ? s.n : 1) - 1e-9)), left, false)); }
    /** Adds some of the listed goods: id and bundle size in pairs. */
    /** Furniture from Hearthvale, or from the old places. */ private void homely(Random r, int many, boolean vale) { ArrayList<Integer> l = new ArrayList<>(); for (Home.Piece h : Home.ALL) if (h.vale() == vale) l.add(h.id()); Collections.shuffle(l, r); for (int i = 0; i < many; i++) add(new Stack(l.get(i), 1), 1, 1.2 + r.nextDouble() * .3); }
    private void some(Random r, int many, int... idN) { ArrayList<int[]> l = new ArrayList<>(); for (int i = 0; i < idN.length; i += 2) l.add(new int[]{idN[i], idN[i + 1]}); Collections.shuffle(l, r); for (int i = 0; i < Math.min(many, l.size()); i++) { int[] q = l.get(i); add(new Stack(q[0], q[1]), 1 + r.nextInt(q[1] > 1 ? 5 : 3), 1.15 + r.nextDouble() * .35); } }
    private void arms(Random r, int n, double luck, double level, Type... kinds) { for (int i = 0; i < n; i++) add(new Stack(Loot.weapon(r, kinds[r.nextInt(kinds.length)], Rarity.roll(r, luck), level)), 1, 1.2 + r.nextDouble() * .3); }
    private void clothes(Random r, int n, double luck, double level, boolean soft) { for (int i = 0; i < n; i++) { Wear w = null; for (int t = 0; t < 12 && (w == null || soft == (w.line() == Wear.Line.PLATE)); t++) w = Loot.wear(r, Rarity.roll(r, luck), level); add(new Stack(w), 1, 1.2 + r.nextDouble() * .3); } }
    private void books(Random r, int n, double luck) { for (int i = 0; i < n; i++) { Stack s = new Stack(Loot.spell(r, Rarity.roll(r, luck)).book(), 1); add(s, 1, 1.1 + r.nextDouble() * .3); } }

    private static final Type[] BLADES = {Type.SWORD, Type.SWORD, Type.AXE, Type.MACE, Type.SPEAR, Type.DAGGERS, Type.RAPIER, Type.GREATSWORD, Type.GREATAXE, Type.SCYTHE, Type.HAMMER, Type.HALBERD, Type.FLAIL}, TOOLS = {Type.PICK, Type.AXE, Type.SHOVEL, Type.HAMMER}, GUNS = {Type.PISTOL, Type.RIFLE, Type.SCATTER};
    private void stock(Random r, double luck) {
        double l = 1 + luck; switch (job) {
            case SMITH -> { arms(r, 2 + r.nextInt(2), l, 1.6, BLADES); arms(r, 1, l, 1.6, TOOLS); clothes(r, 1 + r.nextInt(2), l, 1.8, false); some(r, 2, COPPER_BAR, 4, IRON_BAR, 4, GOLD_BAR, 2, COALS, 12, Props.ANVIL, 1, Props.GRINDSTONE, 1, Props.RACK, 1, LANTERN, 2); }
            case FARMER -> some(r, 6, APPLE, 6, BUTTER, 3, Props.WHEAT, 6, Props.CABBAGE, 3, Props.PUMPKIN, 2, Props.CARROT, 5, Props.GRAPES, 5, EGG, 4, WOOL, 6, Props.HAY, 2, Props.SCARECROW, 1, BERRIES, 8, Props.TROUGH, 1, SAPLING, 2);
            case ENCHANTER -> { homely(r, 2, false); books(r, 3 + r.nextInt(2), l * .8); arms(r, 1 + r.nextInt(2), l + 2.2, 2.2, Type.STAFF, Type.STAFF, Type.SWORD, Type.DAGGERS, Type.SPEAR); some(r, 2, LUMINITE_GEM, 2, LAMP, 1, RUNESTONE, 6, CRYSTAL_CYAN, 1, CRYSTAL_PINK, 1, Props.ALTAR, 1, MOONBLOOM, 3, SAPPHIRE_GEM, 1); if (r.nextInt(7) == 0) some(r, 1, SHADEHEART, 1, WINTERHEART, 1, CINDERHEART, 1); }
            case SCRIBE -> { books(r, 1 + r.nextInt(2), l * .5); some(r, 3, SHELF, 2, Props.LECTERN, 1, Props.MAPTABLE, 1, Props.CANDLES, 2, FEATHER, 6, LANTERN, 1); }
            case INNKEEPER -> some(r, 6, STEW, 2, PIE, 1, ROAST, 3, BREAD, 3, HONEY, 2, GRILLED_FISH, 2, TONIC, 1, BED, 1, Props.BARREL, 1, Props.GRAPES, 6, Props.CHAIR, 2);
            case MERCHANT -> { for (int i = 0; i < 5; i++) add(Loot.prize(r, Rarity.at(1 + (r.nextInt(3) == 0 ? 1 : 0)), 2), 1, 1.4); some(r, 7, GLIDER, 1, BOAT, 1, SKY_BAR, 1, EMBER_BAR, 1, FROST_BAR, 1, MOON_BAR, 1, DIAMOND_GEM, 1, ANCIENTWOOD, 2, GLOWFRUIT, 4, MOONBLOOM, 3, NIGHTSHARD, 1, Props.RUG, 1, Props.TELESCOPE, 1, Props.HARP, 1); }
            case BAKER -> some(r, 5, BREAD, 3, PIE, 1, PIE, 2, FRIED_EGG, 3, HONEY, 1, BREAD, 6, Props.BREAD, 1, Props.SACKS, 1);
            case MILLER -> some(r, 5, Props.WHEAT, 8, Props.SACKS, 1, THATCH, 12, WOOL, 8, GLIDER, 1, Props.HAY, 2, BREAD, 2, REED, 8);
            case TAILOR -> { clothes(r, 3 + r.nextInt(2), l + .6, 1.6, true); some(r, 3, WOOL, 6, WOOL_RED, 4, WOOL_BLUE, 4, WOOL_GOLD, 4, Props.RUG, 1, Props.BANNER, 1, Props.DUMMY, 1, Props.LOOM, 1); }
            case CARPENTER -> { arms(r, 1, l, 1.4, Type.AXE); homely(r, 4, true); some(r, 6, P_OAK, 24, P_BIRCH, 24, P_CHERRY, 16, TIMBER, 16, Props.TABLE, 1, Props.CHAIR, 2, CHEST, 1, BED, 1, DOOR, 2, LADDER, 6, Props.BARREL, 1, Props.CRATE, 2, SHELF, 1, BOAT, 1); }
            case MASON -> { arms(r, 1, l, 1.4, Type.PICK, Type.HAMMER); some(r, 6, BR_STONE, 24, BR_CLAY, 24, BR_SLATE, 24, BR_SAND, 24, MARBLE, 16, ROOF_RED, 24, ROOF_BLUE, 24, ROOF_TEAL, 24, GLASS, 12, PLASTER, 24, Props.STATUE, 1, Props.THRONE, 1); }
            case HERBALIST -> { for (int i = 0; i < 2; i++) add(new Stack(Brew.ALL[r.nextInt(Brew.ALL.length)].item(), 1), 1 + r.nextInt(3), 1.2 + r.nextDouble() * .3); some(r, 6, TONIC, 1, TONIC, 3, SHROOM, 6, GLOWCAP, 3, MOONBLOOM, 2, JELLY, 4, BERRIES, 8, FERN, 6, HEATHER, 6, Props.CAULDRON, 1, Props.BOTTLES, 1, GLOWFRUIT, 2); }
            case HUNTER -> { arms(r, 2, l, 1.3, Type.SPEAR, Type.DAGGERS, Type.RIFLE); clothes(r, 1, l, .8, true); some(r, 3, HIDE, 5, FANG, 3, ANTLER, 2, ROAST, 3, SHELLS, 10, FEATHER, 6); }
            case GUNSMITH -> { arms(r, 2 + r.nextInt(2), l, 1.8, GUNS); some(r, 4, SHOT, 24, SHOT, 48, SHELLS, 12, POWDER, 8, IRON_BAR, 3, Props.RACK, 1); }
            case JEWELLER -> some(r, 6, AMBER_GEM, 1, RUBY_GEM, 1, SAPPHIRE_GEM, 1, LUMINITE_GEM, 1, DIAMOND_GEM, 1, GOLD_BAR, 2, MOON_BAR, 1, SKY_BAR, 1, CRYSTAL_PINK, 1, CRYSTAL_CYAN, 1);
            case FISHER -> some(r, 5, FISH, 3, GRILLED_FISH, 3, FISH, 6, REED, 8, LILY, 3, BOAT, 1, Props.FISHRACK, 1, Props.BARREL, 1);
            case MINER -> { arms(r, 2, l, 1.8, Type.PICK, Type.PICK, Type.HAMMER, Type.SHOVEL); some(r, 5, RAW_COPPER, 6, RAW_IRON, 6, RAW_GOLD, 3, COALS, 16, TORCH, 12, LANTERN, 2, RAW_EMBER, 1, RAW_FROST, 1, NIGHTSHARD, 1, AMBER_GEM, 1); }
            case FLORIST -> some(r, 7, FL_RED, 6, FL_YELLOW, 6, FL_BLUE, 6, FL_WHITE, 6, Props.FLOWERBOX, 2, Props.SHRUB, 1, SAPLING, 3, MOONBLOOM, 1, HEATHER, 6, LILY, 3);
            case PAINTER -> some(r, 5, Props.EASEL, 1, Props.EASEL, 2, Props.BANNER, 2, Props.RUG, 1, ROOF_TEAL, 16, PLASTER, 24, WOOL_BLUE, 6, WOOL_GOLD, 6);
            case POTTER -> some(r, 5, Props.VASES, 1, Props.VASES, 3, BR_CLAY, 24, Props.SHRUB, 1, Props.WHEEL, 1, CLAY, 12, ROOF_RED, 16, Props.FLOWERBOX, 1);
            case BARD -> { books(r, 1, l); some(r, 3, Props.HARP, 1, Props.BANNER, 1, Props.CANDLES, 2, FEATHER, 6, PIE, 1, TONIC, 1); }
            case BEEKEEPER -> some(r, 5, HONEY, 3, HONEY, 6, Props.HIVE, 1, Props.CANDLES, 2, FL_YELLOW, 6, BREAD, 2);
            case STARGAZER -> { homely(r, 1, false); books(r, 1 + r.nextInt(2), l + .4); some(r, 4, Props.TELESCOPE, 1, RAW_STAR, 1, Props.MAPTABLE, 1, LAMP, 1, LUMINITE_GEM, 1, MOON_BAR, 1, Props.LECTERN, 1); }
            case CANDLEMAKER -> some(r, 5, Props.CANDLES, 2, Props.CANDLES, 4, LANTERN, 2, TORCH, 12, HONEY, 1, LAMP, 1, Props.LAMPPOST, 1, Props.BRAZIER, 1);
            case DOLLMAKER -> some(r, 4, Props.DOLLS, 1, Props.VASES, 1, CLAY, 12, WOOL_RED, 4, Props.RUG, 1, Props.EASEL, 1, Props.CHAIR, 1);
            case HEWER -> { arms(r, 1, l, 1.8, Type.HAMMER, Type.PICK, Type.MACE); some(r, 5, BR_SLATE, 32, MARBLE, 24, SLATE, 32, M_COPPER, 2, LAMP, 2, LUMINITE, 2, RUBY_GEM, 1, Props.STATUE, 1); }
            case TENDER -> some(r, 6, GLOWCAP, 6, SHROOM, 8, MOONBLOOM, 3, GLOWFRUIT, 3, TONIC, 2, FERN, 8, Props.SHRUB, 1, CRYSTAL_CYAN, 1, JELLY, 4);
            case KEEPER -> some(r, 6, FISH, 4, GRILLED_FISH, 3, TONIC, 2, SAPPHIRE_GEM, 1, REED, 8, LILY, 4, Props.CAULDRON, 1, CRYSTAL_CYAN, 1, AMBER_GEM, 1);
            case KILNER -> some(r, 5, Props.VASES, 2, BR_CLAY, 32, CLAY, 16, LANTERN, 2, EMBER_BAR, 1, COALS, 16, Props.BRAZIER, 1, Props.CANDLES, 3);
            case ECHO -> { books(r, 1 + r.nextInt(2), l + .6); some(r, 4, RUNESTONE, 6, LUMINITE_GEM, 1, MOON_BAR, 1, AMBER_GEM, 2, NIGHTSHARD, 1, Props.LECTERN, 1); }
            default -> { }
        }
        // now and then something extraordinary: most likely with travelling merchants, but any counter may hold it
        double x = r.nextDouble(), k = (job == Job.MERCHANT ? 5 : job == Job.ENCHANTER || job == Job.JEWELLER || job == Job.SMITH ? 1.6 : 1) * (1 + luck * .25); Rarity q = x < .008 * k ? Rarity.LEGENDARY : x < .045 * k ? Rarity.VERY_RARE : x < .11 * k ? Rarity.RARE : null;
        if (q != null) { Stack s = Loot.prize(r, q, 1 + q.ordinal()); if (r.nextInt(6) == 0) s = new Stack(q == Rarity.LEGENDARY ? STAR_BAR : q == Rarity.VERY_RARE ? DIAMOND_GEM : LUMINITE_GEM, q == Rarity.RARE ? 3 : 2); offers.add(0, new Offer(s, Math.max(1, (int) (price(s, 1.1 + r.nextDouble() * .5) * (s.tool == null && s.wear == null ? s.n : 1))), 1, true)); }
    }

    // ------------------------------------------------------------ what they buy
    /** Share of its value this person pays for something, 0 when they have no use for it. */
    public double wants(Stack s) {
        if (s == null || s.id == PESO || !job.trades()) return 0; int id = s.id; boolean food = id < COUNT && FOOD[id] != null; double good = .55, any = .30;
        boolean liked = switch (job) {
            case SMITH -> s.tool != null || s.wear != null && s.wear.line() == Wear.Line.PLATE || id >= RAW_COPPER && id <= GOLD_BAR || id >= RAW_EMBER && id <= STAR_BAR || id == COALS; case GUNSMITH -> s.tool != null && s.tool.type.gun() || id == POWDER || id == CORE || id == IRON_BAR; case MINER -> s.tool != null && s.tool.type.digs() || id >= RAW_COPPER && id <= RAW_GOLD || id >= RAW_EMBER && id <= RAW_STAR || Meat.roasted(id) || id == BREAD || id == PIE;
            case ENCHANTER, STARGAZER -> Spell.of(id) != null || id == CORE || id >= LUMINITE_GEM && id <= AMBER_GEM || id == MOONBLOOM || id == CRYSTAL_CYAN || id == CRYSTAL_PINK || s.tool != null && s.tool.rarity.ordinal() >= 2 || id == RAW_STAR || id == STAR_BAR; case SCRIBE -> Spell.of(id) != null || id == FEATHER || id == HIDE || id == REED; case JEWELLER -> id >= RUBY_GEM && id <= AMBER_GEM || id == GOLD_BAR || id >= MOON_BAR && id <= STAR_BAR || id == NIGHTSHARD;
            case HEWER -> s.tool != null && s.tool.type.digs() || id >= RUBY_GEM && id <= AMBER_GEM || id == GOLD_BAR; case TENDER -> id == SHROOM || id == GLOWCAP || id == MOONBLOOM || id == FERN || id == HEATHER || id >= FL_RED && id <= FL_WHITE; case KEEPER -> id == FISH || id == REED || id == LILY || id == SAPPHIRE_GEM; case KILNER -> id == CLAY || id == COALS || id == RAW_EMBER || id == EMBER_BAR; case ECHO -> Spell.of(id) != null || id == FEATHER || id == NIGHTSHARD || id == MOONBLOOM;
            case TAILOR -> s.wear != null || id == HIDE || id >= WOOL && id <= WOOL_GOLD || id == FEATHER || id == FIBER; case HUNTER -> id == HIDE || id == FANG || id == ANTLER || Meat.raw(id) || id == BONES || id == FEATHER; case HERBALIST -> id == SHROOM || id == GLOWCAP || id == JELLY || id == BERRIES || id == MOONBLOOM || id == FERN || id == HEATHER || id == HONEY || id == GLOWFRUIT || Brew.of(id) != null;
            case INNKEEPER, BAKER -> food || id == Props.WHEAT || id == Props.PUMPKIN || id == HONEY || id == Props.GRAPES; case FARMER, MILLER -> id == Props.WHEAT || id == BONES || id == SAPLING || id == FIBER || id == EGG || id == WOOL || id == HIDE; case FISHER -> id == FISH || id == BREAD || id == REED || id == FIBER; case CARPENTER -> id >= P_OAK && id <= LOG_CHERRY || id == ANCIENTWOOD || id == STICK; case MASON -> id == COBBLE || id == STONE || id == SLATE || id == CLAY || id == MARBLE || id == SAND || id == SKYSTONE;
            case FLORIST, BEEKEEPER -> KIND[Math.min(id, 255)] == K_PLANT && id < 256; case POTTER, DOLLMAKER -> id == CLAY || id == FL_RED || id == FL_BLUE || id == WOOL || id == GOLD_BAR; case PAINTER -> id >= FL_RED && id <= FL_WHITE || id == SAPPHIRE_GEM || id == BERRIES; case CANDLEMAKER -> id == HONEY || id == FIBER || id == LUMINITE_GEM; case BARD -> Spell.of(id) != null || food; case MERCHANT -> true; default -> false; };
        return liked ? job == Job.MERCHANT ? .45 : good : s.tool != null || s.wear != null || Spell.of(id) != null || WORTH[Math.min(id, COUNT - 1)] >= 3 ? any : 0;
    }
    /** pesoGems paid for one piece of this stack, 0 when it is not wanted. */
    public double pays(Stack s, double favour) { return value(s) * wants(s) * favour; }

    // ------------------------------------------------------------ only what changed is saved
    /** Day count, purse, what is left of every offer, and the cards. */ int[] state() { int m = offers.size() + 2; int[] q = new int[m + deck.size() + 1]; q[0] = period; q[1] = purse; for (int k = 0; k < offers.size(); k++) q[k + 2] = offers.get(k).left; q[m] = deck.size(); for (int k = 0; k < deck.size(); k++) q[m + 1 + k] = deck.get(k).ordinal(); return q; }
    void restore(int[] r) { int m = offers.size() + 2; if (r == null || r[0] != period || r.length != m && (r.length < m + 1 || r.length != m + 1 + r[m])) return; if (r.length > m) { deck.clear(); for (int k = 0; k < r[m]; k++) if (r[m + 1 + k] < Perk.ALL.length) deck.add(Perk.ALL[r[m + 1 + k]]); } purse = r[1]; for (int k = 0; k < offers.size(); k++) offers.get(k).left = r[k + 2]; }
}
