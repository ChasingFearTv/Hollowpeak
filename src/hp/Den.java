package hp;

import engine.gfx.Bodies;

/**
 * Furniture, flags, carpets and pictures of the lizard folk. They have more things than there are block numbers left, so sixteen of them share
 * one number and the bits that hold a dye in other furniture say which one it is. All of them are models in their true size; as
 * long as one has no model yet, instead says what stands there.
 */
public enum Den {
    // plain things
    CHAIR("Splitback Chair", .95, 1.00, 1.36, 0, Props.CHAIR), BENCH("Longtail Bench", 2.20, .74, .60, 0, Props.CHAIR), BED("Warmstone Bed", 1.70, 2.72, .75, 0, 0), CHEST("Bead Chest", 1.20, .66, .88, 0, Props.CRATE), PARTITION("Reed Partition", 1.95, .38, 2.05, 0, Props.REEDWALL), BLOCK("Masons Block", 1.50, .92, 1.08, 0, Props.ANVIL), FOUNTAIN("Cistern Fountain", 1.50, 1.24, 1.92, 0, 0), SEAT("Echo Seat", 1.26, 1.05, 1.85, 0, Props.THRONE),
    LOOM("Mineral Loom", 1.78, .86, 1.85, 0, Props.LOOM), CHIMES("Cave Chimes", .68, .40, 1.08, 3, 0), VENT("Vent Crown", 1.15, 1.15, 1.20, 0, 0), RESERVOIR("Spring Reservoir", 2.40, 2.40, 1.10, 0, 0), PANTRY("Clay Pantry", 1.54, .70, 1.96, 0, Props.VASES), BEADS("Bead Exchange", 1.68, .80, 1.28, 0, Props.CRATE), STALL("Mushroom Stall", 2.30, 1.30, 2.28, 0, Props.BARREL), POOL("Resting Pool", 2.10, 2.50, .78, 0, 0),
    // things that shine
    TABLE("Hearth Table", 1.65, 1.65, .80, 0, Props.TABLE), KILN("Potters Kiln", 1.45, 1.48, 2.08, 0, 0), SCONCE("Glowcap Sconce", .46, .52, .76, 1, 0), LAMP("Caged Ember Lamp", .52, .52, .86, 3, 0), BEACON("Well Beacon", .72, .72, 1.42, 0, 0), BASIN("Heat Basin", 1.10, 1.10, .72, 0, Props.BRAZIER), NURSERY("Glowcap Nursery", 1.60, .86, 1.88, 0, Props.FLOWERBOX), ARCH("Memory Arch", 2.85, .95, 3.30, 0, 0),
    // woven and painted; 1 hangs on the wall behind it, 2 lies on the floor
    QUARRY_FLAG("Deepwell Quarry Banner", 1.76, .24, 2.31, 1, Props.BANNER), NURSERY_FLAG("Deepwell Nursery Banner", 1.76, .24, 2.31, 1, Props.BANNER), SPRING_FLAG("Deepwell Spring Banner", 1.76, .24, 2.31, 1, Props.BANNER), KILN_FLAG("Deepwell Kiln Banner", 1.76, .24, 2.31, 1, Props.BANNER), COUNCIL_FLAG("Deepwell Council Banner", 1.76, .24, 2.31, 1, Props.BANNER), COMMONS_FLAG("Deepwell Commons Banner", 1.76, .24, 2.31, 1, Props.BANNER),
    QUARRY_RUG("Deepwell Quarry Carpet", 0, 0, .025, 2, Props.RUG), NURSERY_RUG("Deepwell Nursery Carpet", 0, 0, .025, 2, Props.RUG), SPRING_RUG("Deepwell Spring Carpet", 0, 0, .025, 2, Props.RUG), KILN_RUG("Deepwell Kiln Carpet", 0, 0, .025, 2, Props.RUG), COUNCIL_RUG("Deepwell Council Carpet", 0, 0, .025, 2, Props.RUG), COMMONS_RUG("Deepwell Commons Carpet", 0, 0, .025, 2, Props.RUG),
    QUARRY_PIC("Deepwell Quarry Painting", 1.94, .20, 1.37, 1, 0), NURSERY_PIC("Deepwell Nursery Painting", 1.94, .20, 1.37, 1, 0), SPRING_PIC("Deepwell Spring Painting", 1.94, .20, 1.37, 1, 0), KILN_PIC("Deepwell Kiln Painting", 1.94, .20, 1.37, 1, 0), COUNCIL_PIC("Deepwell Council Painting", 1.94, .20, 1.37, 1, 0), COMMONS_PIC("Deepwell Commons Painting", 1.94, .20, 1.37, 1, 0);

    public final String name; /** Width, depth and height in metres; 0 for what the model says. */ final double w, d, h; /** 1 at the wall, 2 flat on the floor, 3 from the ceiling. */ final int how, instead; private Gear.Look look;
    Den(String n, double w, double d, double h, int how, int instead) { name = n; this.w = w; this.d = d; this.h = h; this.how = how; this.instead = instead; }

    /** Plain, shining, woven, and what is left of the woven. */ static final int PLAIN = 254, BRIGHT = 255, CLOTH = 174, MORE = 175; private static final int[] ID = {PLAIN, BRIGHT, CLOTH, MORE}, FROM = {0, 16, 24, 40};
    static boolean is(int id) { return id == PLAIN || id == BRIGHT || id == CLOTH || id == MORE; }
    private int page() { int o = ordinal(); return o < 16 ? 0 : o < 24 ? 1 : o < 40 ? 2 : 3; }
    /** The block of this piece, looking to a side (0 -x, 1 +x, 2 -z, 3 +z). */ public int voxel(int side) { int q = page(); return Props.at(ID[q], side, ordinal() - FROM[q]); }
    /** What a block of these numbers is. */ static Den of(int v) { int id = v & 255, k = v >> 10 & 15, o = (id == PLAIN ? 0 : id == BRIGHT ? 16 : id == CLOTH ? 24 : 40) + k; Den[] l = values(); return l[Math.min(o, l.length - 1)]; }
    /** It has its model. */ public boolean ready() { return look != null; } static Gear.Look look(int v) { return of(v).look; }
    static void prepare(Gear g) { for (Den q : values()) { q.look = null; Gear.Look l = g.den(q); if (l != null && l.far != null) q.look = l; } if (count() > 0) for (int id : ID) { Furniture.OWN[id] = true; Blocks.open(id); } }
    static int count() { int n = 0; for (Den q : values()) if (q.ready()) n++; return n; }

    private static final float[][][] SOLID = new float[256][][];
    /** Where one bumps into it, turned to its side; only as far as its own block and a little beyond. */
    static float[][] boxes(int v) {
        Den q = of(v); int side = v >> 8 & 3, k = q.ordinal() << 2 | side; float[][] b = SOLID[k]; if (b != null) return b; if (q.how > 0) return SOLID[k] = new float[0][];
        double W = Math.min(q.w, 2.9) / 2 - .04, D = Math.min(q.d, 2.9) / 2 - .04, H = q == CHAIR ? .5 : q == STALL ? 1 : Math.min(q.h, 2); boolean turn = side < 2; double X = turn ? D : W, Z = turn ? W : D; return SOLID[k] = q == ARCH ? new float[0][] : new float[][]{{(float) (.5 - X), 0, (float) (.5 - Z), (float) (.5 + X), (float) H, (float) (.5 + Z)}};
    }
}
