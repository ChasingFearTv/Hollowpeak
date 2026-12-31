package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import java.io.*;
import java.nio.file.*;
import java.util.*;

/**
 * What makes a house a home: cupboards, stoves, easy chairs, beds and garden things from Hearthvale, and the dark furniture of the old
 * places. All of it is blocks with a model of their own and all of it does something: it holds things, cooks, brews, seats somebody,
 * gives something once a day or makes one thing into another. The more different pieces stand around a bed, the longer a night's rest lasts.
 */
public final class Home {
    /** What [use] does. */
    enum How { STORE, COOK, BREW, RUNE, CRAFT, SIT, SLEEP, READ, NOTES, LOOKS, CLOCK, GIVE, TURN, BATHE, BLESS, WISH, PRAY, SHOW }
    /** give: item, amount and, for things that turn one into another, what they want and how many. seat: how high one sits. back: stands at the wall. deed: what the prompt says. */
    record Piece(int id, String name, How how, double h, double w, double d, boolean back, int light, Rarity step, double seat, String about, String deed, int[] give, int[] in, boolean vale) { }
    static final Piece[] OF = new Piece[256]; static final List<Piece> ALL = new ArrayList<>();
    private static final int[] IDS = new int[60]; static { for (int i = 0; i < 58; i++) IDS[i] = 198 + i; IDS[58] = 174; IDS[59] = 175; }
    private static final Rarity C = Rarity.COMMON, U = Rarity.UNCOMMON, R = Rarity.RARE, V = Rarity.VERY_RARE; private static boolean vale = true;
    private static void a(String n, How how, double h, double w, double d, boolean back, int light, Rarity step, double seat, String about, String deed, int[] give, int... in) { int id = IDS[ALL.size()]; Piece p = new Piece(id, n, how, h, w, d, back, light, step, seat, about, deed, give, in, vale); OF[id] = p; ALL.add(p); }
    private static void hold(String n, double h, double w, double d, Rarity s, String about, int... in) { a(n, How.STORE, h, w, d, true, 0, s, 0, about, "look inside", null, in); }
    private static void sit(String n, double h, double w, double d, double seat, Rarity s, String about, int... in) { a(n, How.SIT, h, w, d, false, 0, s, seat, about, "sit down", null, in); }
    private static void daily(String n, double h, double w, double d, Rarity s, String about, String deed, int[] give, int... in) { a(n, How.GIVE, h, w, d, false, 0, s, 0, about + " Once a day.", deed, give, in); }
    private static int[] g(int... v) { return v; }

    static {
        // ---- Hearthvale: the order is part of every saved world, new pieces go to the end
        hold("Honeycomb Hutch", 1.75, 0.75, 0.45, U, "Holds as much as a chest, and the good plates.", ANYPLANK, 8, HONEY, 1, CLAY, 2);
        a("Rosehip Range", How.COOK, 1.50, 0.76, 0.66, true, 9, U, 0, "Cooks and smelts like a furnace, and the kettle is always on.", "smelt and cook", null, IRON_BAR, 4, ANYSTONE, 4, FL_RED, 2);
        hold("Pantry Cupboard", 1.70, 0.76, 0.48, C, "Holds as much as a chest. Hearts in the doors keep the jam from getting lonely.", ANYPLANK, 8, BERRIES, 1);
        a("Butter Churn", How.TURN, 1.05, 0.51, 0.61, false, 0, C, 0, "Turns wheat and an egg into butter. Butter heals, and big animals love it.", "churn", g(BUTTER, 2, Props.WHEAT, 2, EGG, 1), ANYPLANK, 4, STICK, 1);
        a("Bakers Island", How.TURN, .98, 1.08, 0.75, false, 0, C, 0, "Two sheaves of wheat become a loaf of bread, no oven needed.", "knead", g(BREAD, 1, Props.WHEAT, 2), ANYPLANK, 6, CLAY, 2);
        a("Inglenook Hearth", How.COOK, 1.75, 0.94, 0.66, true, 14, R, 0, "An open fire to cook on. Whoever stays near it heals twice as fast.", "smelt and cook", null, ANYSTONE, 12, ANYLOG, 2, COALS, 4);
        sit("Quilted Rocker", 1.20, 0.74, 1.01, .50, U, "Rocks a little when you sit down.", ANYPLANK, 4, WOOL_RED, 2, WOOL, 1);
        a("Round Tea Table", How.GIVE, 1.00, 1.02, 0.99, false, 0, C, 0, "There is always tea in the pot. Heals and refreshes. Once a day.", "drink tea", g(TONIC, 0), ANYPLANK, 3, CLAY, 3);
        a("Book Nook", How.SIT, 1.90, 0.96, 0.33, true, 0, R, .52, "A seat between books. Resting here brings your magic back quickly.", "sit down with a book", null, ANYPLANK, 8, SHELF, 1, WOOL, 2);
        sit("Willow Loveseat", .98, 1.42, 1.05, .46, U, "Room for two, or for one and a cat.", STICK, 12, WOOL, 3, FL_YELLOW, 2);
        sit("Braided Footstool", 0.50, 1.25, 1.24, .44, C, "For tired feet, or for somebody small.", FIBER, 6, WOOL, 1);
        a("Meadow Bed", How.SLEEP, 1.25, 1.26, 1.75, false, 0, U, 0, "Sleep through the night and wake up here, well rested.", "sleep", null, ANYPLANK, 5, WOOL, 4, FL_WHITE, 3);
        a("Pine Cradle", How.SHOW, 0.90, 0.77, 1.43, false, 0, C, 0, "Every family has one. It creaks the same song in every house.", null, null, P_PINE, 4, WOOL, 1);
        a("Rosewood Vanity", How.LOOKS, 1.50, 0.63, 0.56, true, 0, U, 0, "A mirror, a brush and all the time in the world: change your hair, your face and everything else.", "change your looks", null, P_CHERRY, 5, GLASS, 1, FL_RED, 1);
        hold("Lavender Press", 1.75, 0.63, 0.68, U, "Holds as much as a chest. Linen, wool and a bunch of lavender against the moths.", ANYPLANK, 8, FL_BLUE, 2);
        a("Cottage Clock", How.CLOCK, 1.95, 0.41, 0.23, true, 0, U, 0, "Tells the time and how long it is until dark.", "see what time it is", null, ANYPLANK, 4, COPPER_BAR, 2, GLASS, 1);
        sit("Slipper Bench", 0.72, 1.28, 0.86, .46, C, "Muddy boots stay here.", ANYPLANK, 4, WOOL, 1);
        a("Clover Desk", How.NOTES, 1.30, 0.91, 0.59, true, 0, C, 0, "Your notes, quests, books and recipes, all in one drawer.", "read your notes", null, ANYPLANK, 5, FEATHER, 1);
        a("Spindle Wheel", How.TURN, 1.20, 0.93, 0.48, false, 0, C, 0, "Spins four plant fibres into wool.", "spin", g(WOOL, 1, FIBER, 4), ANYPLANK, 4, STICK, 2);
        a("Herbalists Table", How.BREW, 1.45, 0.88, 0.55, false, 0, U, 0, "Brews potions like a cauldron, only tidier.", "brew potions", null, ANYPLANK, 5, CLAY, 2, FERN, 2);
        daily("Apple Arbor", 2.10, 0.98, 0.38, U, "Apples grow over the bench under it.", "pick apples", g(APPLE, 3), ANYPLANK, 4, SAPLING, 2);
        a("Wishing Well", How.WISH, 1.95, 0.63, 0.81, false, 0, R, 0, "Throw in a pesoGem and make a wish. Some come true.", "make a wish (1 pesoGem)", null, ANYSTONE, 10, ANYPLANK, 4);
        sit("Garden Swing", 1.95, 1.05, 0.61, .56, U, "Hung under roses. It squeaks when the wind is in the east.", ANYPLANK, 6, FIBER, 6, FL_RED, 2);
        daily("Bee Bath", 0.95, 0.89, 0.90, U, "Bees come to drink and leave honey as thanks.", "take the honey", g(HONEY, 1), ANYSTONE, 4, FL_YELLOW, 2);
        daily("Berry Barrow", 0.95, 1.47, 0.78, C, "A wheelbarrow full of soil and berry bushes.", "pick berries", g(BERRIES, 4), ANYPLANK, 4, BERRIES, 4);
        a("Moonflower Lantern", How.SHOW, 1.05, 0.74, 0.47, false, 14, U, 0, "A flower that never closes. Monsters do not like its light.", null, null, MOONBLOOM, 1, IRON_BAR, 1, STICK, 2);
        daily("Pigeon Loft", 2.10, 0.46, 0.42, U, "Pigeons bring news, and lose feathers over it.", "gather feathers", g(FEATHER, 3), ANYPLANK, 7, Props.WHEAT, 2);
        a("Cat Hearth Basket", How.SHOW, 0.62, 1.64, 1.64, false, 0, C, 0, "Pets who sleep near it heal quickly.", null, null, FIBER, 6, WOOL_RED, 1);
        daily("Duck House", 1.15, 0.87, 1.34, C, "Somebody lays eggs in there.", "collect eggs", g(EGG, 2), ANYPLANK, 6, Props.WHEAT, 1);
        hold("Mouse Pantry", 1.25, 1.08, 1.14, C, "Holds as much as a chest. Everything is labelled, very small.", ANYPLANK, 6, Props.WHEAT, 1);
        daily("Shepherds Rest", 1.45, 1.08, 0.82, U, "Hang up the crook. There is always some wool left on the fence.", "gather wool", g(WOOL, 2), ANYPLANK, 6, WOOL, 2);
        daily("Otter Dock", 1.15, 1.02, 1.12, U, "If otters like you, they share.", "see what they left", g(FISH, 2), ANYPLANK, 5, REED, 3);
        sit("Pumpkin Chair", 1.15, 0.98, 0.94, .46, U, "Grown, not built.", Props.PUMPKIN, 2, WOOL, 1);
        a("Mossy Washstand", How.BATHE, 1.40, 0.75, 0.53, true, 0, C, 0, "Cold water and a clean towel. Puts out fire and washes off frost and poison.", "wash", null, MOSS, 2, ANYPLANK, 3, CLAY, 1);
        hold("Orchard Sideboard", 1.20, 0.94, 0.56, C, "Holds as much as a chest. It smells of apples.", ANYPLANK, 7, APPLE, 1);
        a("Copper Soaking Tub", How.BATHE, 0.95, 1.63, 1.18, false, 0, R, 0, "A hot bath: heals you completely and gives all stamina and magic back.", "take a bath", null, COPPER_BAR, 6, COALS, 2);
        a("Sunbeam Screen", How.SHOW, 1.60, 0.94, 0.23, false, 0, U, 0, "Three sunflowers on linen. Behind it, anybody has a room of their own.", null, null, ANYPLANK, 4, WOOL, 2, FL_YELLOW, 2);
        sit("Porridge Bench", 1.00, 1.45, 0.58, .46, C, "Three bowls. One of them is just right.", ANYPLANK, 5, CLAY, 1);

        // ---- the old places
        vale = false;
        hold("Apothecary Drawers", 1.75, 0.79, 0.42, U, "Holds as much as a chest, in forty drawers without labels.", ANYPLANK, 8, SHROOM, 2);
        a("Raven Bureau", How.NOTES, 1.45, 0.88, 0.69, true, 0, U, 0, "Your notes, quests, books and recipes. The raven reads along.", "read your notes", null, ANYPLANK, 6, FEATHER, 3);
        hold("Vesper Wardrobe", 1.90, 0.72, 0.43, R, "Holds as much as a chest. Do not count the coats at night.", ANYPLANK, 9, WOOL, 3);
        sit("Mourning Settee", 1.10, 1.13, 0.72, .50, R, "Velvet the colour of old wine.", ANYPLANK, 5, WOOL_RED, 3, IRON_BAR, 1);
        a("Pilgrim Cot", How.SLEEP, .82, 1.18, 2.56, false, 0, C, 0, "Hard and narrow, but it folds up and it is a bed: sleep through the night and wake up here.", "sleep", null, STICK, 6, HIDE, 1, WOOL, 2);
        a("Vigil Kneeler", How.PRAY, 1.05, 0.82, 1.04, false, 0, U, 0, "Kneel, and your magic power is whole again. Once a day.", "kneel", null, ANYPLANK, 4, WOOL_RED, 1);
        a("Stillroom Bench", How.BREW, 1.60, 0.88, 0.40, true, 3, U, 0, "Brews potions like a cauldron.", "brew potions", null, ANYPLANK, 5, GLASS, 3, COPPER_BAR, 1);
        a("Iron Cookstove", How.COOK, 1.55, 0.79, 0.51, true, 9, U, 0, "Cooks and smelts like a furnace.", "smelt and cook", null, IRON_BAR, 7);
        hold("Tithe Coffer", .72, 1.44, 1.58, R, "Holds as much as a chest. Everybody gave a tenth, nobody saw where it went.", IRON_BAR, 4, ANYPLANK, 6, GOLD_BAR, 1);
        a("Bone Altar", How.RUNE, 1.00, 1.87, 1.11, false, 0, V, 0, "Enchants weapons, tools and armor like an Enchanter.", "enchant weapons, tools and armor", null, BONES, 12, MARBLE, 4, WOOL_RED, 2);
        a("Saint Reliquary", How.BLESS, 1.50, 0.54, 0.53, false, 6, V, 0, "The hand of somebody who never closed a door. Luck for seven minutes. Once a day.", "ask for a blessing", null, GOLD_BAR, 4, GLASS, 2, BONES, 1);
        a("Ossuary Urn", How.STORE, 1.05, 0.86, 0.65, false, 0, U, 0, "Holds as much as a chest. Ask before you look.", "look inside", null, CLAY, 6, BONES, 2);
        a("Crypt Mirror", How.LOOKS, 1.85, 0.60, 0.58, false, 0, R, 0, "It shows you as you could be: change your looks.", "change your looks", null, GLASS, 3, IRON_BAR, 3, BONES, 2);
        a("Fletchers Rack", How.TURN, 1.35, 0.92, 0.55, true, 0, C, 0, "Two sticks, a feather and a coal make twelve shots.", "make shots", g(SHOT, 12, STICK, 2, FEATHER, 1, COALS, 1), ANYPLANK, 5, FEATHER, 2);
        a("Tanners Frame", How.TURN, 1.50, 0.95, 0.51, false, 0, C, 0, "Three wool and a bone, stretched and rubbed, become a hide.", "tan", g(HIDE, 1, WOOL, 3, BONES, 1), ANYLOG, 2, FIBER, 4);
        a("Tavern Tap", How.GIVE, 1.10, 0.68, 0.83, false, 0, U, 0, "A mug of the dark one: heals, and you see things a little warmer. Once a day.", "draw a mug", g(TONIC, 0), ANYPLANK, 5, IRON_BAR, 2, Props.WHEAT, 3);
    }
    /** An item of the world that is a piece of furniture from here. */ static boolean is(int id) { return id > 0 && id < 256 && OF[id] != null; }
    public static int id(String name) { for (Piece p : ALL) if (p.name.equals(name)) return p.id; throw new IllegalArgumentException(name); }
    static double seat(int id) { return is(id) ? OF[id].seat : 0; }
    /** The plain block it works like: a hutch is a chest, a range is a furnace. */
    static int as(int id) { return !is(id) ? id : switch (OF[id].how) { case STORE -> CHEST; case COOK -> FURNACE; case BREW -> Props.CAULDRON; case RUNE -> Props.ALTAR; case SIT -> Props.CHAIR; case SLEEP -> BED; default -> id; }; }
    /** The parts for Props: a block of the right size, which the model takes the place of. */
    static double[] box(Piece p) { double w = p.h * p.w, d = p.h * p.d, z = p.how == How.SLEEP ? .02 : p.back ? .02 : .5 - d / 2; return new double[]{.5 - w / 2, 0, z, .5 + w / 2, p.h, z + d}; }
    static double[] solid(Piece p) { double[] b = box(p); double q = p.how == How.SLEEP ? .55 : p.how == How.SIT ? Math.max(.3, p.seat - .02) : p.h, x0 = Math.max(0, b[0] + .04), x1 = Math.min(1, b[3] - .04), z0 = Math.max(0, b[2] + .04), z1 = Math.min(1, b[5] - .04); return p.how == How.SIT && p.h > .8 ? new double[]{x0, 0, z0, x1, q, z1, x0, q, z0, x1, p.h, Math.min(z0 + .16, z1)} : new double[]{x0, 0, z0, x1, q, z1}; }
    static String word(int id) { return is(id) ? OF[id].deed : null; }

    // ------------------------------------------------------------ using them
    private final Game g; /** The day somebody last used what gives something once a day. */ private final Map<Long, Integer> used = new HashMap<>(); private double beat;
    Home(Game g) { this.g = g; }
    private boolean first(int x, int y, int z) { return used.getOrDefault(Game.key(x, y, z), -1) != g.day; }
    /** Is there something to take today? */ boolean ready(int x, int y, int z) { return first(x, y, z); }
    boolean use(int id, int x, int y, int z) {
        if (!is(id)) return false; Piece p = OF[id]; Player q = g.player; Actor a = q.a; double X = x + .5, Y = y + .8, Z = z + .5; boolean once = p.how == How.GIVE || p.how == How.BLESS || p.how == How.PRAY || p.how == How.WISH; if (once && !first(x, y, z)) { g.toast(p.how == How.WISH ? "One wish a day, says the well" : p.how == How.GIVE ? "Nothing left today. Come back tomorrow" : "You have been here today. Come back tomorrow"); return true; }
        switch (p.how) {
            case GIVE -> { mark(x, y, z); if (p.give[1] == 0) { a.hp(Math.min(a.max(), a.hp() + 8)); a.f.stamina = a.f.maxStamina; g.sound.at("drink", X, Y, Z, .7, 1); g.toast(p.vale ? "Warm and sweet. You feel better" : "Dark and strong. You feel better"); } else { give(p.give[0], p.give[1], X, Y, Z); g.sound.at("pickup", X, Y, Z, .7, 1); } }
            case TURN -> { int n = p.give.length / 2; for (int i = 1; i < n; i++) if (!g.creative && q.bag.count(p.give[i * 2]) < p.give[i * 2 + 1]) { g.toast("You need " + needs(p)); return true; } if (!g.creative) for (int i = 1; i < n; i++) q.bag.take(p.give[i * 2], p.give[i * 2 + 1]); give(p.give[0], p.give[1], X, Y, Z); g.sound.at("step_wood", X, Y, Z, .8, .8 + g.rnd.nextDouble() * .3); g.fx.burst(engine.gfx.Fx.PUFF, 5, X, Y + .2, Z, .3, .5, .12, .5, 0x70e8dcc0, 0, 0); }
            case NOTES -> g.menu.journal.show(2); case LOOKS -> g.menu.maker.change();
            case CLOCK -> { double h = g.time * 24, dark = (.78 - g.time + 1) % 1 * 20; int m = (int) (h * 60) % 60; boolean night = g.time > .78 || g.time < .22; g.toast(String.format(Locale.ROOT, "%d:%02d on day %d. %s", (int) h, m, g.day, night ? "It is night" : "Dark in about " + Math.max(1, Math.round(dark)) + (Math.round(dark) <= 1 ? " minute" : " minutes"))); g.sound.at("bell", X, Y, Z, .25, 1.5); }
            case BATHE -> { a.burning(a.frozen(a.poison(0))); boolean tub = p.step == Rarity.RARE; if (tub) { a.hp(a.max()); q.mana = q.maxMana(); } a.f.stamina = a.f.maxStamina; g.sound.at("splash", X, Y, Z, .6, 1.2); g.fx.burst(engine.gfx.Fx.PUFF, tub ? 14 : 6, X, Y + .2, Z, .4, .9, .16, .9, 0x60ffffff, 0, 0); g.toast(tub ? "You feel like new" : "Fresh and clean"); }
            case PRAY -> { mark(x, y, z); q.mana = q.maxMana(); shine(X, Y, Z, 0xffc0a0ff); g.toast("Your magic power is whole again"); }
            case BLESS -> { mark(x, y, z); q.lore.drink(Brew.FOX); shine(X, Y + .4, Z, 0xffffe0a0); g.toast("Luck is with you for a while"); }
            case WISH -> { if (!g.creative && !q.bag.take(PESO, 1)) { g.toast("The well wants a pesoGem"); return true; } mark(x, y, z); g.sound.at("splash", X, Y, Z, .5, 1.5); shine(X, Y + .3, Z, 0xffa0e8ff); int k = g.rnd.nextInt(6); switch (k) { case 0 -> { q.lore.drink(Brew.FOX); g.toast("The water smiles: luck is with you"); } case 1 -> { give(PESO, 5 + g.rnd.nextInt(20), X, Y + .4, Z); g.toast("It gives back more than you threw"); } case 2 -> { a.hp(a.max()); q.mana = q.maxMana(); g.toast("You feel whole again"); } case 3 -> { give(new int[]{RUBY_GEM, SAPPHIRE_GEM, AMBER_GEM, LUMINITE_GEM}[g.rnd.nextInt(4)], 1, X, Y + .4, Z); g.toast("Something glitters on the rim"); } default -> g.toast("A splash, and rings on the water. Maybe tomorrow"); } }
            default -> { return false; } }
        return true;
    }
    private void mark(int x, int y, int z) { used.put(Game.key(x, y, z), g.day); }
    private void shine(double x, double y, double z, int c) { g.fx.burst(engine.gfx.Fx.SPARK, 24, x, y, z, .4, 1.4, .05, 1.1, c, 5, -.2); g.sound.at("bell", x, y, z, .4, 1.3); }
    private void give(int id, int n, double x, double y, double z) { Items.Stack s = new Items.Stack(id, n); int left = g.player.bag.add(s); if (left > 0) { s.n = left; Actor a = g.player.a; g.drop(s, (x + a.m.x()) / 2, y + .3, (z + a.m.z()) / 2, 0, 2, 0); } g.hud.toast("+" + n + " " + DEF[id].name()); }
    static String needs(Piece p) { StringBuilder b = new StringBuilder(); for (int i = 1; i < p.give.length / 2; i++) b.append(i == 1 ? "" : " and ").append(p.give[i * 2 + 1]).append(' ').append(Items.want(p.give[i * 2])); return b.toString(); }

    /** How many different pieces of furniture stand near: 1 for a bare room, up to 2 for a real home. */
    double cosy(int x, int y, int z) { BitSet s = new BitSet(); for (int X = x - 7; X <= x + 7; X++) for (int Z = z - 7; Z <= z + 7; Z++) for (int Y = y - 2; Y <= y + 4; Y++) { int id = g.world.get(X, Y, Z) & 255; if (is(id) || Props.is(id) && !Props.crop(id)) s.set(id); } return 1 + Math.min(10, s.cardinality()) / 10.; }
    private int near(String... names) { Actor a = g.player.a; int x = (int) Math.floor(a.m.x()), y = (int) Math.floor(a.m.y() + .1), z = (int) Math.floor(a.m.z()); for (int X = x - 4; X <= x + 4; X++) for (int Z = z - 4; Z <= z + 4; Z++) for (int Y = y - 1; Y <= y + 1; Y++) { int id = g.world.get(X, Y, Z) & 255; if (is(id)) for (String n : names) if (OF[id].name.equals(n)) return id; } return 0; }
    /** Twice a second: hearths warm, books inspire, baskets mend pets. */
    void update(double dt) {
        if ((beat -= dt) > 0) return; beat = .5; Player q = g.player; Actor a = q.a; if (a.dead()) return;
        if (a.hp() < a.max() && a.hurtBy() > 4 && near("Inglenook Hearth") != 0) a.hp(Math.min(a.max(), a.hp() + .25));
        if (a.sitting() && is(g.world.get((int) a.seat[5], (int) a.seat[6], (int) a.seat[7]) & 255) && OF[g.world.get((int) a.seat[5], (int) a.seat[6], (int) a.seat[7]) & 255].name.equals("Book Nook")) q.mana = Math.min(q.maxMana(), q.mana + 2);
        if (near("Cat Hearth Basket") != 0) for (Mob m : g.mobs) if (Tame.own(m) && !m.dead() && m.hp() < m.max() && m.dist(a) < 9) m.hp(Math.min(m.max(), m.hp() + .5));
    }

    // ------------------------------------------------------------ saving
    void clear() { used.clear(); }
    void save(Path dir) throws IOException { Path t = dir.resolve("home.tmp"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(t)))) { o.writeInt(0x48504831); int n = 0; for (int d : used.values()) if (d == g.day) n++; o.writeInt(n); for (var e : used.entrySet()) if (e.getValue() == g.day) { o.writeLong(e.getKey()); o.writeInt(e.getValue()); } } Files.move(t, dir.resolve("home.dat"), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE); }
    void load(Path dir) { used.clear(); Path f = dir.resolve("home.dat"); if (!Files.isRegularFile(f)) return; try (DataInputStream i = new DataInputStream(new BufferedInputStream(Files.newInputStream(f)))) { if (i.readInt() != 0x48504831) throw new IOException("not a list of household things"); for (int n = i.readInt(); n > 0; n--) used.put(i.readLong(), i.readInt()); } catch (IOException e) { engine.core.Log.error("could not read what was used at home", e); } }
}
