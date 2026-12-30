package hp;

/**
 * Block ids, texture layers, shapes and per-block properties.
 * A voxel is a short: id | shape << 8 | PLACED. Natural ground (ids 1-29) has a density value next to it. The world shows it as
 * full blocks (CUBIC) or as a smooth surface; the same material with the PLACED bit set is always a crisp building block.
 */
public final class Blocks {
    public static final int CS = 32, /** Bits of the height: 1 << HB is H. */ HB = 9, H = 1 << HB, SEA = 114, VOX = CS * CS * H;

    // terrain
    public static final int MOWN=1 | 127<<8;
    public static final int AIR = 0, GRASS = 1, DIRT = 2, STONE = 3, SAND = 4, SNOW = 5, REDROCK = 6, CLAY = 7, SLATE = 8, MOSS = 9, ICE = 10, SKYSTONE = 11,
        COAL = 12, COPPER = 13, IRON = 14, GOLD = 15, RUBY = 16, SAPPHIRE = 17, DIAMOND = 18, LUMINITE = 19, AMBER = 20, BEDROCK = 21, CRYSTAL_CYAN = 22, CRYSTAL_PINK = 23, ANCIENTWOOD = 24, CAPFLESH = 25, STEMFLESH = 26, /** Trodden earth of village roads. */ PATH = 27, /** Ploughed field. */ TILTH = 28, /** Wax of the great hives. */ COMB = 29,
        WATER = 30, LAVA = 31,
        // natural trunks (chopping one fells the tree)
        T_OAK = 32, T_BIRCH = 33, T_PINE = 34, T_PALM = 35, T_CHERRY = 36, T_JUNGLE = 37, CACTUS = 38, /** Coins, cups and stones a dragon sleeps on. Smooth ground, although it stands among the trunks. */ HOARD = 39,
        L_OAK = 40, L_BIRCH = 41, L_PINE = 42, L_AUTUMN = 43, L_CHERRY = 44, L_JUNGLE = 45, L_ACACIA = 46, L_ANCIENT = 47, L_WILLOW = 48, L_ELDER = 49,
        TALLGRASS = 50, FL_RED = 51, FL_YELLOW = 52, FL_BLUE = 53, FL_WHITE = 54, MUSHROOM = 55, GLOWCAP = 56, BERRY = 57, REED = 58, FERN = 59, DEADBUSH = 60,
        PALMTOP = 61, STALAG = 62, STALAC = 63, SAPLING = 64, LILY = 65, BIGGLOW = 66, GLOWFRUIT = 67, MOONBLOOM = 68, HEATHER = 69,
        TORCH = 75, LANTERN = 76, DOOR = 77, LADDER = 78,
        // building materials
        P_OAK = 80, P_BIRCH = 81, P_PINE = 82, P_PALM = 83, P_CHERRY = 84, LOG_OAK = 85, LOG_BIRCH = 86, LOG_PINE = 87, LOG_PALM = 88, LOG_CHERRY = 89,
        BR_STONE = 90, BR_CLAY = 91, BR_SAND = 92, BR_MOSSY = 93, BR_SLATE = 94, MARBLE = 95, RUNESTONE = 96, PLASTER = 97, TIMBER = 98, GLASS = 99,
        ROOF_RED = 100, ROOF_BLUE = 101, ROOF_TEAL = 102, THATCH = 103, WOOL = 104, WOOL_RED = 105, WOOL_BLUE = 106, WOOL_GOLD = 107,
        BENCH = 108, FURNACE = 109, CHEST = 110, BED = 111, LAMP = 112, SHELF = 113, M_IRON = 114, M_GOLD = 115, M_DIAMOND = 116, M_COPPER = 117, COBBLE = 118, OBSIDIAN = 119,
        // rare ores
        NIGHTGLASS = 120, EMBERITE = 121, FROSTSTEEL = 122, MOONSILVER = 123, SKYSILVER = 124, STARMETAL = 125,
        // money grows in the rock: green gems near the surface, purple ones in the deep
        PESO_ORE = 126, PESO_DEEP = 127;

    // texture array layers, painted by Textures.java
    public static final int X_NONE = 0, X_DIRT = 1, X_STONE = 2, X_SAND = 3, X_SNOW = 4, X_REDROCK = 5, X_CLAY = 6, X_SLATE = 7, X_MOSS = 8, X_ICE = 9, X_SKYSTONE = 10,
        X_TURF_TOP = 11, X_TURF_SIDE = 12, X_SNOW_SIDE = 13, X_BEDROCK = 14, X_CRYSTAL = 15, X_ORE = 16, X_LEAFCUBE = 17,
        X_BARK_OAK = 18, X_BARK_BIRCH = 19, X_BARK_PINE = 20, X_BARK_PALM = 21, X_BARK_CHERRY = 22, X_BARK_ANCIENT = 23, X_LOGTOP = 24, X_CACTUS = 25,
        X_P_OAK = 26, X_P_BIRCH = 27, X_P_PINE = 28, X_P_PALM = 29, X_P_CHERRY = 30, X_BR_STONE = 31, X_BR_CLAY = 32, X_BR_SAND = 33, X_BR_MOSSY = 34, X_BR_SLATE = 35,
        X_MARBLE = 36, X_RUNE = 37, X_PLASTER = 38, X_TIMBER = 39, X_ROOF = 40, X_THATCH = 41, X_WOOL = 42, X_BENCH_TOP = 43, X_BENCH_SIDE = 44, X_FURN_FRONT = 45, X_FURN_SIDE = 46,
        X_CHEST_SIDE = 47, X_CHEST_TOP = 48, X_BED_TOP = 49, X_BED_SIDE = 50, X_LAMP = 51, X_SHELF = 52, X_METAL = 53, X_COBBLE = 54, X_MOSS_SIDE = 55, X_COMB = 56, X_COINS = 57,
        // cut-out layers (alpha = opacity)
        X_GLASS = 60, X_LEAF = 61, X_NEEDLE = 62, X_BLOSSOM = 63, X_TALLGRASS = 64, X_FL_RED = 65, X_FL_YELLOW = 66, X_FL_BLUE = 67, X_FL_WHITE = 68, X_REED = 69, X_FERN = 70, X_DEADBUSH = 71,
        X_FROND = 72, X_SAPLING = 73, X_LILY = 74, X_DOOR_LO = 75, X_DOOR_HI = 76, X_LADDER = 77, X_MOONBLOOM = 78, X_HEATHER = 79, /** Foliage that fills a whole block, with gaps to see through. */ X_LEAFB = 80, X_NEEDLEB = 81, X_BLOSSOMB = 82, /** Trodden road, ploughed field, the cap and the stem of giant mushrooms, dark rock around rare ores. */ X_PATH = 83, X_TILTH = 84, X_CAP = 85, X_STEM = 86, X_DEEPORE = 87, LAYERS = 88;

    // shapes (high byte of the voxel)
    public static final int S_CUBE = 0, S_SLAB = 1, S_SLAB_TOP = 2, S_STAIR = 3 /* +x -x +z -z: direction of the tall side */, S_SLOPE = 7, S_PILLAR = 11, S_PANEL_X = 12, S_PANEL_Z = 13, S_FENCE = 14, S_STAIR_TOP = 15, /** Hips of a roof: high at one corner (+x+z, -x+z, -x-z, +x-z). */ S_CORNER = 19, /** Valleys of a roof: low at the corner opposite to that one. */ S_VALLEY = 23,
        /** More shapes, see Shapes. Families of four: tall or solid side +x -x +z -z. */ S_SLOPE_TOP = 27, S_SIDE = 31, S_LEDGE = 35, S_LEDGE_TOP = 39, S_BOARD = 43, S_RAMP = 47, S_RAMP_HIGH = 51, S_ARCH = 55, /** In a corner: +x+z, -x+z, -x-z, +x-z. */ S_OUTER = 59, S_OUTER_TOP = 63, S_INNER = 67, S_INNER_TOP = 71, S_QUARTER = 75, S_BIT = 79, S_BIT_TOP = 83, S_WEDGE = 87,
        S_BOARD_FLOOR = 91, S_BOARD_TOP = 92, /** Upright, along x, along z. */ S_POLE = 93, S_ROUND = 96, /** Across x, across z. */ S_FRAME = 99, S_LATTICE = 101, S_LOW = 103, S_POINT = 105, S_DOME = 106, S_BALL = 107, S_END = 108, S_COUNT = 27;

    // the material library: three block numbers, bits 8 to 14 say which material, the highest bit which of two forms
    public static final int LIB = 79, LIB_X = 252, LIB_Z = 253, /** Its materials as items and in the tables below. */ LIB0 = 512, LIBS = 128, IDS = LIB0 + LIBS;
    /** How a library material lets light through: 0 not at all, else one of the kinds below. Only how it looks: what it is to walk on and to break stays with KIND, SOLID and the item. */
    public static final byte[] SEE = new byte[LIBS]; public static final int CLEAR = 1, STAINED = 2, FROSTED = 3, FROZEN = 4, JEWEL = 5, GRATE = 6, WINDOW = 7;
    /** Share of light its body holds back, and the colour it gives to the rest. */ public static final float[] BODY = new float[LIBS]; public static final int[] TINT = new int[LIBS];
    /** Comes as panes where others have stairs. */ public static final boolean[] PANE = new boolean[LIBS];
    /** Is this voxel made of a material of the library? */ public static boolean lib(int v) { int i = v & 255; return i == LIB || i == LIB_X || i == LIB_Z; }
    /** The block or material a voxel is made of: its item, and its place in the tables. */ public static int what(int v) { return lib(v) ? LIB0 + (v >> 8 & 127) : v & 255; }
    /** Does this number stand for a block, and not for a thing in the bag? */ public static boolean block(int id) { return id < 256 || id >= LIB0 && id < IDS; }
    /** Lets light through a material of the library from now on. */
    static void clear(int m, int see, boolean pane, double body, int tint) {
        SEE[m] = (byte) see; PANE[m] = pane; BODY[m] = (float) body; TINT[m] = tint; OPQ[LIB0 + m] = false; for (int id : new int[]{LIB, LIB_X, LIB_Z}) for (int hi = 0; hi <= PLACED; hi += PLACED) LOP[id | m << 8 | hi] = FOP[id | m << 8 | hi] = false; solid = full = null;
    }
    /** The voxel of a library material in a shape. It exists as a block, a slab and stairs; whatever else is asked for becomes the nearest of them. */
    public static int form(int id, int s) {
        int m = id - LIB0 << 8, d = s >= S_STAIR && s < S_SLOPE + 4 ? s - S_STAIR & 3 : s >= S_STAIR_TOP && s < S_CORNER ? s - S_STAIR_TOP : -1;
        if (PANE[id - LIB0]) return s == S_PANEL_X ? LIB_X | m : s == S_PANEL_Z ? LIB_Z | m : LIB | m | (s == S_SLAB || s == S_SLAB_TOP ? PLACED : 0);
        return d >= 0 ? (d < 2 ? LIB_X : LIB_Z) | m | ((d & 1) != 0 ? PLACED : 0) : LIB | m | (s == S_SLAB || s == S_SLAB_TOP ? PLACED : 0);
    }

    // kinds
    public static final int PLACED = 0x8000;
    public static final byte K_AIR = 0, K_SMOOTH = 1, K_FLUID = 2, K_TRUNK = 3, K_LEAF = 4, K_PLANT = 5, K_CUBE = 6, K_FIX = 7;
    public static final byte[] KIND = new byte[IDS];
    public static final boolean[] SOLID = new boolean[IDS]; // collides
    public static final boolean[] OPQ = new boolean[IDS];   // full cube hides neighbours and blocks light
    public static final byte[] ATT = new byte[IDS], EMW = new byte[IDS], EMC = new byte[IDS];
    public static final int[][] FACE = new int[IDS][];      // {top, side, bottom, rgb tint}
    public static final int[][] MAT = new int[IDS][];       // average colour, used by far terrain, the map and particles
    public static final float[][] CRYSTAL = new float[IDS][]; // crystal rgb + glow
    public static final int[] LEAFC = new int[256];
    public static final float[] GLOW = new float[IDS];

    static void range(int a, int b, int k, boolean solid, boolean opq) { for (int i = a; i <= b; i++) { KIND[i] = (byte) k; SOLID[i] = solid; OPQ[i] = opq; } }
    static void face(int id, int t, int s, int b, int tint, int avg) { FACE[id] = new int[]{t, s, b, tint}; MAT[id] = new int[]{avg >> 16 & 255, avg >> 8 & 255, avg & 255}; }
    static void face(int id, int x, int avg) { face(id, x, x, x, 0xffffff, avg); }

    static {
        range(1, 29, K_SMOOTH, true, true); range(30, 31, K_FLUID, false, false); ATT[WATER] = 1;
        range(32, 38, K_TRUNK, true, false); range(HOARD, HOARD, K_SMOOTH, true, true); range(40, 49, K_LEAF, false, false); for (int i = 40; i < 50; i++) ATT[i] = 1;
        range(50, 74, K_PLANT, false, false); range(75, 76, K_FIX, false, false); range(77, 78, K_FIX, true, false); SOLID[LADDER] = false;
        range(80, 119, K_CUBE, true, true); range(NIGHTGLASS, PESO_DEEP, K_SMOOTH, true, true); range(LIB, LIB, K_CUBE, true, true); range(LIB_X, LIB_Z, K_CUBE, true, true); range(LIB0, IDS - 1, K_CUBE, true, true); OPQ[GLASS] = OPQ[BENCH] = OPQ[BED] = OPQ[CHEST] = false;
        range(Props.FIRST, Props.LAST, K_FIX, true, false); range(Props.WHEAT, Props.CROPS, K_PLANT, false, false); for (int i = Props.FIRST; i <= Props.LAST; i++) face(i, X_P_OAK, 0x9a7048); for (int i : new int[]{Props.ANVIL, Props.CAULDRON, Props.LAMPPOST, Props.BRAZIER, Props.CHAIN, Props.BARS, Props.SPIKES}) face(i, X_METAL, 0x6a6e7c); for (int i : new int[]{Props.ALTAR, Props.COFFIN, Props.STATUE, Props.THRONE}) face(i, X_MARBLE, 0xb8b4bc);
        range(Props.FIRST2, Props.LAST2, K_FIX, true, false); for (int i = Props.FIRST2; i <= Props.LAST2; i++) face(i, X_P_OAK, i == Props.IVY ? 0x5a9c46 : i == Props.REEDWALL ? 0xd8b45c : 0x7a5a40); EMW[Props.WALL_LAMP] = 14; for (Home.Piece h : Home.ALL) { range(h.id(), h.id(), K_FIX, true, false); face(h.id(), X_P_OAK, h.vale() ? 0xa87c4c : 0x5a4a4a); EMW[h.id()] = (byte) h.light(); } face(PATH, X_PATH, X_DIRT, X_DIRT, 0xffffff, 0xb89a72); face(TILTH, X_TILTH, X_DIRT, X_DIRT, 0xffffff, 0x6e4c34); for (int i : new int[]{Den.PLAIN, Den.BRIGHT, Den.CLOTH, Den.MORE}) { range(i, i, K_FIX, true, false); face(i, X_P_OAK, i == Den.CLOTH ? 0x8a5a3a : 0x4a4a54); } EMW[Den.BRIGHT] = 12; EMW[Props.LAMPPOST] = 15; EMW[Props.BRAZIER] = 15; EMW[Props.CANDLES] = 13; EMW[Props.CAULDRON] = 6; EMC[Props.ALTAR] = 11;
        EMW[LAVA] = 14; EMW[TORCH] = 14; EMW[LANTERN] = 15; EMW[AMBER] = 5; EMW[RUBY] = 4; EMW[GLOWFRUIT] = 13;
        EMC[LUMINITE] = 9; EMC[GLOWCAP] = 8; EMC[BIGGLOW] = 13; EMC[LAMP] = 15; EMC[DIAMOND] = 4; EMC[SAPPHIRE] = 4; EMC[RUNESTONE] = 9; EMC[CRYSTAL_CYAN] = 11; EMC[CRYSTAL_PINK] = 11; EMC[MOONBLOOM] = 7;
        GLOW[LAMP] = 1; GLOW[RUNESTONE] = .5f; GLOW[CRYSTAL_CYAN] = .45f; GLOW[CRYSTAL_PINK] = .45f;

        face(GRASS, X_TURF_TOP, X_TURF_SIDE, X_DIRT, 0xffffff, 0x6fa03e); face(DIRT, X_DIRT, 0x8e6644); face(STONE, X_STONE, 0x9a968e); face(SAND, X_SAND, 0xecd096);
        face(SNOW, X_SNOW, X_SNOW_SIDE, X_DIRT, 0xffffff, 0xecf3fc); face(REDROCK, X_REDROCK, 0xcc764c); face(CLAY, X_CLAY, 0xb29e92); face(SLATE, X_SLATE, 0x5e6377);
        face(MOSS, X_MOSS, X_MOSS_SIDE, X_STONE, 0xffffff, 0x628a48); face(ICE, X_ICE, 0xb2def0); face(SKYSTONE, X_SKYSTONE, 0xd8cfae); face(BEDROCK, X_BEDROCK, 0x302e3a);
        int[] ores = {COAL, COPPER, IRON, GOLD, RUBY, SAPPHIRE, DIAMOND, LUMINITE, AMBER, FROSTSTEEL, MOONSILVER, SKYSILVER, PESO_ORE}; for (int o : ores) face(o, X_ORE, 0x8f8b86); face(NIGHTGLASS, X_DEEPORE, X_DEEPORE, X_DEEPORE, 0x8c7cb0, 0x3a3548); face(EMBERITE, X_DEEPORE, X_DEEPORE, X_DEEPORE, 0xe89478, 0x5a4640); face(STARMETAL, X_DEEPORE, X_DEEPORE, X_DEEPORE, 0xb8b4e0, 0x55506a); face(PESO_DEEP, X_DEEPORE, 0x58526a);
        face(COMB, X_COMB, 0xd99a3a); face(HOARD, X_COINS, 0xf0c048); EMW[COMB] = 7; EMW[HOARD] = 3;
        face(CRYSTAL_CYAN, X_CRYSTAL, X_CRYSTAL, X_CRYSTAL, 0x7af4ff, 0x7af4ff); face(CRYSTAL_PINK, X_CRYSTAL, X_CRYSTAL, X_CRYSTAL, 0xf49aff, 0xf49aff);
        int[] tr = {X_BARK_OAK, X_BARK_BIRCH, X_BARK_PINE, X_BARK_PALM, X_BARK_CHERRY, X_BARK_OAK, X_CACTUS}, tc = {0x7a5638, 0xe4ddcc, 0x6a4a36, 0xa8845a, 0x5e4048, 0x7a5638, 0x5a9a48};
        face(ANCIENTWOOD, X_LOGTOP, X_BARK_ANCIENT, X_LOGTOP, 0xffffff, 0x7c6a62); face(CAPFLESH, X_CAP, 0xb2486a); face(STEMFLESH, X_STEM, 0xdcd0c0); GLOW[CAPFLESH] = .10f; EMC[CAPFLESH] = 5;
        for (int i = 0; i < 7; i++) face(T_OAK + i, i == 6 ? X_CACTUS : X_LOGTOP, tr[i], i == 6 ? X_CACTUS : X_LOGTOP, 0xffffff, tc[i]);
        int[] pc = {0xc29254, 0xe6cf9c, 0x9c6e44, 0xd8a868, 0xdc8f86};
        for (int i = 0; i < 5; i++) { face(P_OAK + i, X_P_OAK + i, pc[i]); face(LOG_OAK + i, X_LOGTOP, X_BARK_OAK + i, X_LOGTOP, 0xffffff, tc[i]); }
        face(BR_STONE, X_BR_STONE, 0xa29e98); face(BR_CLAY, X_BR_CLAY, 0xb8604a); face(BR_SAND, X_BR_SAND, 0xe0c088); face(BR_MOSSY, X_BR_MOSSY, 0x8a9670); face(BR_SLATE, X_BR_SLATE, 0x5c6278);
        face(MARBLE, X_MARBLE, 0xf0ebe0); face(RUNESTONE, X_RUNE, 0x6e84a0); face(PLASTER, X_PLASTER, 0xf0e2c4); face(TIMBER, X_P_OAK, X_TIMBER, X_P_OAK, 0xffffff, 0xd8c29a); face(GLASS, X_GLASS, 0xcfeaf4);
        face(ROOF_RED, X_ROOF, X_ROOF, X_P_OAK, 0xd8604c, 0xc8584a); face(ROOF_BLUE, X_ROOF, X_ROOF, X_P_OAK, 0x4f7fd0, 0x4a74bc); face(ROOF_TEAL, X_ROOF, X_ROOF, X_P_OAK, 0x3fae9c, 0x3a9c8c);
        face(THATCH, X_THATCH, 0xd8b45c); face(WOOL, X_WOOL, X_WOOL, X_WOOL, 0xf6f0e2, 0xf0eadc); face(WOOL_RED, X_WOOL, X_WOOL, X_WOOL, 0xd6463e, 0xd6463e);
        face(WOOL_BLUE, X_WOOL, X_WOOL, X_WOOL, 0x4076ce, 0x4076ce); face(WOOL_GOLD, X_WOOL, X_WOOL, X_WOOL, 0xf0ba46, 0xf0ba46);
        face(BENCH, X_BENCH_TOP, X_BENCH_SIDE, X_P_OAK, 0xffffff, 0xb88850); face(FURNACE, X_FURN_SIDE, X_FURN_FRONT, X_FURN_SIDE, 0xffffff, 0x8a8680);
        face(CHEST, X_CHEST_TOP, X_CHEST_SIDE, X_CHEST_TOP, 0xffffff, 0xb07838); face(BED, X_BED_TOP, X_BED_SIDE, X_P_OAK, 0xffffff, 0xc85a50); face(LAMP, X_LAMP, 0x9ef4ee);
        face(SHELF, X_P_OAK, X_SHELF, X_P_OAK, 0xffffff, 0x9a6a44); face(M_IRON, X_METAL, X_METAL, X_METAL, 0xd6dae2, 0xd6dae2); face(M_GOLD, X_METAL, X_METAL, X_METAL, 0xffd050, 0xffd050);
        face(M_DIAMOND, X_METAL, X_METAL, X_METAL, 0x96f0f6, 0x96f0f6); face(M_COPPER, X_METAL, X_METAL, X_METAL, 0xe88a58, 0xe88a58); face(COBBLE, X_COBBLE, 0x928e88); face(OBSIDIAN, X_SLATE, 0x352942);

        CRYSTAL[COAL] = new float[]{44, 42, 52, 0}; CRYSTAL[COPPER] = new float[]{240, 128, 70, .03f}; CRYSTAL[IRON] = new float[]{232, 206, 180, .03f}; CRYSTAL[GOLD] = new float[]{255, 206, 60, .12f};
        CRYSTAL[RUBY] = new float[]{255, 52, 72, .4f}; CRYSTAL[SAPPHIRE] = new float[]{66, 132, 255, .4f}; CRYSTAL[DIAMOND] = new float[]{176, 250, 255, .45f}; CRYSTAL[LUMINITE] = new float[]{80, 255, 214, .85f}; CRYSTAL[AMBER] = new float[]{255, 166, 40, .45f};
        CRYSTAL[NIGHTGLASS] = new float[]{64, 40, 96, .10f}; CRYSTAL[EMBERITE] = new float[]{255, 104, 32, .75f}; CRYSTAL[FROSTSTEEL] = new float[]{150, 214, 255, .35f}; CRYSTAL[MOONSILVER] = new float[]{206, 184, 255, .45f}; CRYSTAL[SKYSILVER] = new float[]{190, 255, 226, .35f}; CRYSTAL[STARMETAL] = new float[]{122, 96, 255, .60f}; CRYSTAL[PESO_ORE] = new float[]{95, 226, 112, .45f}; CRYSTAL[PESO_DEEP] = new float[]{186, 112, 255, .70f};
        EMW[EMBERITE] = 8; EMC[FROSTSTEEL] = 4; EMC[MOONSILVER] = 6; EMC[SKYSILVER] = 5; EMC[STARMETAL] = 7; EMC[PESO_ORE] = 4; EMC[PESO_DEEP] = 7;
        LEAFC[L_OAK] = 0x5ea23a; LEAFC[L_BIRCH] = 0x93ad50; LEAFC[L_PINE] = 0x357a52; LEAFC[L_AUTUMN] = 0xe87a2c; LEAFC[L_CHERRY] = 0xf8a6c6; LEAFC[L_JUNGLE] = 0x3a9430; LEAFC[L_ACACIA] = 0x90a83e; LEAFC[L_ANCIENT] = 0x3cc0a8; LEAFC[L_WILLOW] = 0x8e9e48; LEAFC[L_ELDER] = 0x47763c;
        for (int i = 40; i < 50; i++) MAT[i] = new int[]{LEAFC[i] >> 16 & 255, LEAFC[i] >> 8 & 255, LEAFC[i] & 255};
        MAT[WATER] = new int[]{70, 170, 210}; MAT[LAVA] = new int[]{255, 130, 40};
    }

    /** Property tables indexed by the whole voxel (& 0xffff), for the hot meshing loops. */
    public static final boolean[] LOP = new boolean[65536], FOP = new boolean[65536]; public static final byte[] KV = new byte[65536];
    static { for (int v = 0; v < 65536; v++) { int id = v & 255, s = v==MOWN?0:shape(v); LOP[v] = OPQ[what(v)] && Shapes.SHUT[s]; FOP[v] = OPQ[what(v)] && s == 0; KV[v] = (byte) (KIND[id] == K_SMOOTH && (v & PLACED) != 0 ? K_CUBE : KIND[id]); } }

    /** Is natural ground made of blocks? Otherwise it is one smooth surface. Change it with look(). */
    public static boolean CUBIC;
    /** Chooses how natural ground and trees look and feel. Everything meshed before has to be built again. */
    public static void look(boolean blocks) {
        CUBIC = blocks; for (int i = T_OAK; i <= CACTUS; i++) OPQ[i] = blocks;
        for (int v = 0; v < 65536; v++) { int id = v & 255, s = v==MOWN?0:shape(v); LOP[v] = OPQ[what(v)] && Shapes.SHUT[s]; FOP[v] = OPQ[what(v)] && s == 0; } solid = full = null;
    }

    /** From now on one sees past this block, because something of another shape stands there. */
    static void open(int id) { OPQ[id] = false; for (int s = 0; s < 256; s++) LOP[id | s << 8] = FOP[id | s << 8] = false; solid = full = null; }
    private static volatile byte[] solid;
    private static volatile byte[] full; /** FOP as bytes, for Rust. */ static byte[] full() { byte[] a = full; if (a == null) { a = new byte[65536]; for (int v = 0; v < 65536; v++) a[v] = (byte) (FOP[v] ? 1 : 0); full = a; } return a; }
    /** LOP as bytes, for Rust. */ static byte[] solid() { byte[] a = solid; if (a == null) { a = new byte[65536]; for (int v = 0; v < 65536; v++) a[v] = (byte) (LOP[v] ? 1 : 0); solid = a; } return a; }
    /** Slabs, stairs and slopes made of an opaque material still block light, so roofs keep rooms dark. */
    public static boolean lightOpaque(int v) { return OPQ[what(v)] && Shapes.SHUT[shape(v)]; }
    public static boolean fullOpaque(int v) { return OPQ[what(v)] && shape(v) == 0; }
    public static int kind(int v) { int k = KIND[v & 255]; return k == K_SMOOTH && (v & PLACED) != 0 ? K_CUBE : k; }
    public static boolean smooth(int v) { return KIND[v & 255] == K_SMOOTH && (v & PLACED) == 0; }
    public static int shape(int v) { int i = v & 255; return i == LIB ? (v & PLACED) != 0 ? S_SLAB : S_CUBE : i == LIB_X || i == LIB_Z ? PANE[v >> 8 & 127] ? i == LIB_X ? S_PANEL_X : S_PANEL_Z : S_STAIR + (i == LIB_X ? 0 : 2) + ((v & PLACED) != 0 ? 1 : 0) : v >> 8 & 127; }
    /** Smooth ground surface weights: grass, rock, soft (sand, snow, soil), bark. */
    public static final float[][] SURF = new float[256][];
    static {
        float[] rock = {0, 1, 0, 0}, soft = {0, 0, 1, 0};
        java.util.Arrays.fill(SURF, rock);
        SURF[GRASS] = new float[]{1, 0, 0, 0}; SURF[DIRT] = new float[]{0, .15f, .85f, 0}; SURF[SAND] = SURF[SNOW] = soft; SURF[CLAY] = new float[]{0, .2f, .8f, 0}; SURF[PATH] = new float[]{0, .42f, .58f, 0}; SURF[TILTH] = new float[]{0, .05f, .95f, 0};
        SURF[COMB] = new float[]{0, .3f, .3f, 0}; SURF[HOARD] = new float[]{0, .6f, .2f, 0}; SURF[MOSS] = new float[]{.6f, .3f, .1f, 0}; SURF[ICE] = new float[]{0, .25f, .3f, 0}; SURF[ANCIENTWOOD] = new float[]{0, 0, 0, 1}; SURF[CAPFLESH] = SURF[STEMFLESH] = new float[]{0, .1f, .5f, 0};
    }

    static final float[][] FULL = {{0, 0, 0, 1, 1, 1}}, NONE = {};
    static final float[][][] SHAPES = new float[S_COUNT][][];
    static {
        SHAPES[0] = FULL; SHAPES[S_SLAB] = new float[][]{{0, 0, 0, 1, .5f, 1}}; SHAPES[S_SLAB_TOP] = new float[][]{{0, .5f, 0, 1, 1, 1}};
        for (int d = 0; d < 4; d++) {
            float[] hi = d == 0 ? new float[]{.5f, .5f, 0, 1, 1, 1} : d == 1 ? new float[]{0, .5f, 0, .5f, 1, 1} : d == 2 ? new float[]{0, .5f, .5f, 1, 1, 1} : new float[]{0, .5f, 0, 1, 1, .5f};
            SHAPES[S_STAIR + d] = new float[][]{{0, 0, 0, 1, .5f, 1}, hi};
            float[] lo = hi.clone(); lo[1] = 0; lo[4] = .5f; SHAPES[S_STAIR_TOP + d] = new float[][]{{0, .5f, 0, 1, 1, 1}, lo};
            float[][] st = new float[4][]; // slopes collide as four shallow steps
            for (int k = 0; k < 4; k++) { float a = k * .25f, h = (k + 1) * .25f; st[k] = d == 0 ? new float[]{a, 0, 0, a + .25f, h, 1} : d == 1 ? new float[]{.75f - a, 0, 0, 1 - a, h, 1} : d == 2 ? new float[]{0, 0, a, 1, h, a + .25f} : new float[]{0, 0, .75f - a, 1, h, 1 - a}; }
            SHAPES[S_SLOPE + d] = st;
        }
        for (int d = 0; d < 4; d++) { boolean px = d == 0 || d == 3, pz = d < 2; float[][] c = new float[4][], w = new float[8][];
            for (int k = 0; k < 4; k++) { float a = k * .25f, h = a + .25f; c[k] = new float[]{px ? a : 0, 0, pz ? a : 0, px ? 1 : 1 - a, h, pz ? 1 : 1 - a}; w[k] = new float[]{px ? a : .75f - a, 0, 0, px ? a + .25f : 1 - a, h, 1}; w[k + 4] = new float[]{0, 0, pz ? a : .75f - a, 1, h, pz ? a + .25f : 1 - a}; }
            SHAPES[S_CORNER + d] = c; SHAPES[S_VALLEY + d] = w; }
        SHAPES[S_PILLAR] = new float[][]{{.22f, 0, .22f, .78f, 1, .78f}}; SHAPES[S_PANEL_X] = new float[][]{{0, 0, .42f, 1, 1, .58f}}; SHAPES[S_PANEL_Z] = new float[][]{{.42f, 0, 0, .58f, 1, 1}};
        SHAPES[S_FENCE] = new float[][]{{.36f, 0, .36f, .64f, 1.3f, .64f}};
    }
    /** Collision boxes for a voxel, in block-local coordinates. */
    public static float[][] boxes(int v) {
        int id = v & 255; if (!SOLID[id] || !CUBIC && smooth(v)) return NONE; int s = shape(v); if (lib(v)) return SHAPES[s];
        if (KIND[id] == K_TRUNK) return CUBIC ? FULL : TRUNKB;
        if (id == GLASS && s >= 122) return DOORB[new int[]{2,3,1,0}[Openings.facing(s,0)]];
        if (id == DOOR) { int d = s & 3; if ((s & 4) != 0) d ^= 2; return DOORB[d]; }
        if (id == BED) return BEDB; if (id == CHEST) return CHESTB; if (id >= Props.FIRST) return Den.is(id) ? Den.boxes(v) : Props.boxes(v);
        return s < S_COUNT ? SHAPES[s] : s < S_END ? Shapes.BOX[s] : FULL;
    }
    // door meta: bits 0-1 side it sits on (0:-x 1:+x 2:-z 3:+z), bit 2 open, bit 3 upper half
    static final float[][][] DOORB = {{{0, 0, 0, .16f, 1, 1}}, {{.84f, 0, 0, 1, 1, 1}}, {{0, 0, 0, 1, 1, .16f}}, {{0, 0, .84f, 1, 1, 1}}};
    static final float[][] TRUNKB = {{.16f, 0, .16f, .84f, 1, .84f}}, BEDB = {{0, 0, 0, 1, .55f, 1}}, CHESTB = {{.06f, 0, .06f, .94f, .86f, .94f}};
    static { look(!"false".equals(System.getProperty("cubic"))); }
    private Blocks() {}
}
