package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import java.util.*;

/**
 * The upgrade tree: what a weapon, tool or piece of armor can be made into next, and which materials that takes. Wood becomes stone, iron, gold and
 * diamond; dark magic, ice and fire are where every branch ends. Side branches run through the rarer metals and what great monsters leave behind.
 * A piece keeps its handle, its gem, its quality, its powers and its name, and it comes back from the anvil as good as new.
 */
final class Tree {
    private Tree() { }
    /** The three last materials: weapon heads and armor. */ static final int SHADE = 17, WINTER = 18, CINDER = 19, G_WOOD = 23, G_STONE = 24, G_SHADE = 25, G_WINTER = 26, G_CINDER = 27;
    /** What follows on each weapon head. */
    private static final int[][] NEXT = {{1, 6, 7}, {2, 3}, {3}, {4, 9, 10, 12}, {5, 11}, {SHADE, WINTER, CINDER, 13}, {14, 15}, {11}, {SHADE}, {CINDER}, {WINTER}, {8, 13}, {13}, {SHADE, WINTER, CINDER}, {16}, {16}, {SHADE, WINTER, CINDER}, {}, {}, {}};
    /** What follows on each kind of armor. */
    private static final int[][] MORE = {{1, 2}, {18}, {3, 17}, {19}, {5}, {6, 9, 10, 12}, {13, 11}, {11}, {G_SHADE}, {G_CINDER}, {G_WINTER}, {8, 14}, {14}, {G_SHADE, G_WINTER, G_CINDER, 14}, {G_SHADE, G_WINTER, G_CINDER}, {16}, {20, G_WINTER, G_CINDER}, {19, 21}, {15}, {21}, {G_SHADE}, {G_SHADE, G_WINTER, G_CINDER}, {14}, {G_STONE, 7}, {4, 5, 22}, {}, {}, {}};
    /** Place of every material in the drawing: column (how far along) and row. */
    static final double[][] AT = {{0, 2.5}, {1, 2.5}, {2, 1.5}, {3, 2.5}, {4, 2.5}, {5, 2.5}, {1, 5}, {1, 0}, {5, 0}, {4, 5}, {4, 4}, {4, 0}, {4, 1.2}, {5, 1.2}, {2, 4}, {2, 5}, {5, 4.4}, {6, .6}, {6, 2.5}, {6, 4.4}};
    private static final double[][] PLATE = {null, null, null, null, {2, 1.3}, {3, 2.5}, {4, 2.5}, {1, 0}, {5, 0}, {4, 5}, {4, 4}, {4, 0}, {4, 1.2}, {5, 2.5}, {5, 1.2}, null, null, null, null, null, null, null, {2, 5}, {0, 2.5}, {1, 2.5}, {6, .6}, {6, 2.5}, {6, 4.4}};
    private static final double[][] CLOTH = {{0, 2.5}, {1, 1}, {1, 4}, {2, 3.4}, null, null, null, null, null, null, null, null, null, null, null, {3, 1}, {4, 1}, {2, 4.8}, {2, 1}, {3, 3.4}, {5, .6}, {5, 4.4}, null, null, null, {6, .6}, {6, 2.5}, {6, 4.4}};
    /** Drawing of the armor branch a material belongs to. */ static double[][] at(int made) { return PLATE[made] != null ? PLATE : CLOTH; }

    static int[] next(Tool t) { return NEXT[t.head]; } static int[] next(Wear w) { if (w.slot == Wear.Slot.SHIELD) { int[] n = MORE[w.made]; return Arrays.stream(n).filter(i -> Materials.GUARDS[i].mat() != engine.anim.Sculpt.CLOTH).toArray(); } return MORE[w.made]; }
    static int[] nextHead(int i) { return NEXT[i]; } static int[] nextGuard(int i) { return MORE[i]; }
    /** Is this one of the last three? */ static boolean last(int head) { return head >= SHADE; } static boolean lastGuard(int made) { return made >= G_SHADE; }

    /** What else a material asks for besides itself, whatever is being made. */
    private static int[] besides(int item) {
        return switch (item) {
            case COBBLE -> new int[]{FIBER, 2}; case COPPER_BAR -> new int[]{COALS, 1, HIDE, 1}; case IRON_BAR -> new int[]{COALS, 2, HIDE, 1}; case GOLD_BAR -> new int[]{COALS, 3, RUBY_GEM, 1}; case DIAMOND_GEM -> new int[]{GOLD_BAR, 2, LUMINITE_GEM, 1};
            case FANG -> new int[]{BONES, 2, FIBER, 2}; case ANCIENTWOOD -> new int[]{HONEY, 1, MOONBLOOM, 1}; case NIGHTSHARD -> new int[]{IRON_BAR, 2, SILK, 1}; case EMBER_BAR -> new int[]{COALS, 4, RUBY_GEM, 1}; case FROST_BAR -> new int[]{COALS, 4, SAPPHIRE_GEM, 1}; case MOON_BAR -> new int[]{MOONBLOOM, 2, LUMINITE_GEM, 1}; case SKY_BAR -> new int[]{FEATHER, 4, LUMINITE_GEM, 1};
            case STAR_BAR -> new int[]{DIAMOND_GEM, 1, LUMINITE_GEM, 2}; case OGREBONE -> new int[]{HIDE, 2, SINEW, 1}; case VENOMFANG -> new int[]{SILK, 1, HIDE, 1}; case DRAGONTOOTH, DRAGONSCALE -> new int[]{GOLD_BAR, 2, SINEW, 1};
            case SHADEHEART -> new int[]{NIGHTSHARD, 4, WRAITHCLOTH, 2, STAR_BAR, 1}; case WINTERHEART -> new int[]{FROST_BAR, 4, SAPPHIRE_GEM, 2, STAR_BAR, 1}; case CINDERHEART -> new int[]{EMBER_BAR, 4, RUBY_GEM, 2, STAR_BAR, 1};
            case WOOL -> new int[]{FIBER, 3}; case HIDE -> new int[]{FIBER, 3}; case BONES -> new int[]{SINEW, 1}; case SILK -> new int[]{WOOL, 2}; case MOONBLOOM -> new int[]{SILK, 2, SAPPHIRE_GEM, 1}; case LUMINITE_GEM -> new int[]{SILK, 3, GOLD_BAR, 1}; case CHITIN -> new int[]{SINEW, 1, HIDE, 1}; case WRAITHCLOTH -> new int[]{SILK, 2, MOON_BAR, 1}; case LIVINGSTONE -> new int[]{IRON_BAR, 2, SINEW, 1};
            default -> new int[]{FIBER, 2}; };
    }
    private static int[][] list(int item, int n, int[] more, int... own) {
        ArrayList<int[]> l = new ArrayList<>(); l.add(new int[]{item == COBBLE ? ANYSTONE : item == P_OAK ? ANYPLANK : item, n}); for (int[] q : new int[][]{more, own}) for (int i = 0; i < q.length; i += 2) { boolean in = false; for (int[] o : l) if (o[0] == q[i]) { o[1] += q[i + 1]; in = true; } if (!in) l.add(new int[]{q[i], q[i + 1]}); } return l.toArray(new int[0][]);
    }
    /** Price of the step: the core stays, so it takes less than forging anew. What the thing is for adds its own part. */
    static int[][] price(Tool t, int to) { int item = HEADS[to].item(); boolean two = t.type.kind.two; int n = last(to) ? two ? 2 : 1 : Math.max(1, t.type.heads - 1); return t.type.gun() ? list(item, n, besides(item), POWDER, 3) : t.type == Type.STAFF ? list(item, n, besides(item), LUMINITE_GEM, 1) : t.type == Type.FLAIL ? list(item, n, besides(item), IRON_BAR, 1) : list(item, n, besides(item)); }
    static int[][] price(Wear w, int to) { int item = Materials.GUARDS[to].item(); int n = lastGuard(to) ? w.slot == Wear.Slot.CHEST ? 2 : 1 : Math.max(1, w.slot.parts - 1); return w.slot == Wear.Slot.CLOAK ? list(item, n, besides(item), WOOL, 2) : list(item, n, besides(item)); }
    /** The same thing, one step further. */
    static Tool up(Tool t, int to) { Tool n = new Tool(t.type, to, t.handle, t.gem, t.rarity, t.power, t.power2); if (t.rarity == Rarity.LEGENDARY) n.name = t.name; n.weapon.style = t.weapon.style; if (n.weapon.gun != null && t.weapon.gun != null) n.weapon.gun.loaded = Math.min(n.weapon.gun.magazine, t.weapon.gun.loaded); return Charm.keep(t, n); }
    static Wear up(Wear w, int to) { Wear n = new Wear(w.slot, to, w.rarity, w.boon); n.dye = n.line() == Wear.Line.PLATE && w.slot != Wear.Slot.CLOAK ? -1 : w.dye; if (w.rarity == Rarity.LEGENDARY) n.name = w.name; return Charm.keep(w, n); }
    /** Everything that lies between this thing and a last tier, shortest way: for tests and the guide. */
    static List<Integer> way(boolean armor, int from) { ArrayDeque<List<Integer>> q = new ArrayDeque<>(); q.add(List.of(from)); HashSet<Integer> seen = new HashSet<>(); while (!q.isEmpty()) { List<Integer> l = q.poll(); int e = l.get(l.size() - 1); if (armor ? lastGuard(e) : last(e)) return l; if (!seen.add(e)) continue; for (int n : armor ? MORE[e] : NEXT[e]) { ArrayList<Integer> k = new ArrayList<>(l); k.add(n); q.add(k); } } return null; }
}
