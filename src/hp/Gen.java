package hp;
import static hp.Blocks.*;
import static hp.Noise.*;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/** World generation: Minecraft-style layers (climate, continents, erosion, peaks, caves, ores, features) over a smooth density field. */
public final class Gen {
    public static final String[] BIOMES = {"Verdant Meadow", "Whisperwood", "Amber Woods", "Blossom Vale", "Sunscar Desert", "Golden Steppe", "Mistfern Jungle", "Frostfell", "Pinewatch", "Skyreach Peaks", "Azure Coast", "Deep Hollow", "Caverns", "Sky Isle", "Mirefen Marsh", "Heatherfell Moor", "Elderwood", "Painted Badlands", "Shimmercap Glade", "Sunpetal Fields",
        "Ruins of Caldris","Gloam Barrows","Dawnspire Gardens","March of the Keep","Glassroot Basin",
        "Cinder March","Moonlit Sanctuary","Briar Court","Ivory Reach","Frostveil Steps","Saffron Bazaar"};
    /** Climate of each biome: temperature, humidity, variety, ground colour r g b, tree density, how much variety counts. */
    private static final double[][] BIO = {
        {.05, -.12, -.12, 122, 156, 78, .09, .6}, {.0, .42, -.30, 92, 138, 74, .8, .6}, {-.22, .06, .50, 198, 150, 78, .62, .6}, {.20, .36, .46, 132, 170, 106, .42, .6}, {.86, -.52, -.20, 206, 180, 96, .05, .25},
        {.46, -.10, -.32, 194, 170, 96, .10, .3}, {.62, .56, .0, 78, 140, 68, .95, .1}, {-.82, -.20, .0, 150, 176, 136, .06, .1}, {-.50, .36, -.16, 84, 144, 92, .7, .25},
        {.26, .68, -.52, 116, 128, 74, .24, .6}, {-.40, -.26, .12, 134, 136, 88, .05, .4}, {-.14, .66, .12, 84, 126, 70, .62, .5}, {.62, -.44, .56, 176, 140, 92, .04, .5}, {.08, .62, .86, 92, 150, 122, .10, .7}, {.18, -.32, .52, 138, 166, 84, .06, .6},
        {.10,-.04,.24,133,134,93,.025,.75}, {-.31,.22,-.54,70,65,89,.17,.48},
        {.35,.12,.1,186,208,115,.16,.6}, {-.22,-.09,-.09,99,153,85,.12,.65},
        {-.38,.54,.49,78,170,162,.06,.6}, {.53,-.34,.08,146,83,61,.04,.45},
        {.03,.28,-.76,100,129,179,.23,.5}, {.43,.55,-.35,97,80,99,.57,.55},
        {.46,-.05,.58,199,182,142,.04,.6}, {-.68,.18,.39,167,195,204,.09,.4},
        {.72,.07,-.2,199,151,77,.07,.4}};
    /** Biome number of each climate row (later additions continue after the fixed special biomes). */
    private static final int[] ID = {0, 1, 2, 3, 4, 5, 6, 7, 8, 14, 15, 16, 17, 18, 19, 20,21,22,23,24,25,26,27,28,29,30};
    public static final int MARSH = 14, MOOR = 15, ELDER = 16, BADLANDS = 17, GLADE = 18, FIELDS = 19;
    /** Shape of the land in each climate: height above the coast, then the size of broad, middle and small swells in metres, share of highland terraces. */
    private static final double[][] SHAPE = {
        {2, 5, 1.6, .35, .06}, {5, 8, 3, .5, .10}, {9, 10, 3.6, .55, .25}, {4, 7, 2.4, .4, .10}, {4, 4, .6, .2, 0},
        {4, 4.5, 1.1, .3, .04}, {8, 12, 5, .7, .25}, {5, 5, 1.4, .4, .05}, {14, 14, 4.4, .6, .5},
        {-6.3, .9, .9, .55, 0}, {27, 12, 3.6, .6, .9}, {10, 9, 3.4, .6, .12}, {9, 4, 1.8, .5, 0}, {1, 5, 2.2, .45, .1}, {4, 7, 1.0, .25, 0},
        {5,4,1,.28,.15},{10,8,3,.5,.52},{3,5,1,.22,.08},{7,7,2,.35,.32},
        {1,5,1,.38,0},{16,12,5,.66,.64},{4,6,2,.4,.04},{9,7,2,.55,.17},
        {13,8,2,.45,.37},{19,9,2,.5,.7},{6,4,1,.28,.08}};
    /** Leaf colour seen from far away. */
    static int leaf(Col o) { if(o.habitat!=null) return Ecology.leaf(Ecology.species(o,.4,false)); return o.mm > .3 ? L_PINE : switch (o.surfaceBio) { case 2 -> L_AUTUMN; case 3 -> L_CHERRY; case 7, 8, MOOR -> L_PINE; case 5 -> L_ACACIA; case 6 -> L_JUNGLE; case MARSH -> L_WILLOW; case ELDER -> L_ELDER; default -> L_OAK; }; }

    public static final class Col { /** Water level (-1 = dry), level above a fall, distance to the water's edge, current in m/s, white water 0 to 1, then level and half width of the nearest fresh water. */ public double near, ww, scar, wl = -1, fall, edge = 99, fx, fz, foam; public double h, mm, T, Hu, V, wd, land, river, A, s, sx, sz, tree, r, g, b; public int bio, surfaceBio; boolean hollow;
        Ecology.Profile habitat; double moisture, patch, bank, exposure; }
    public static final class Tree { int x, y, z, seed; String t; boolean snowy;
        int height, reach, lean, slot;
        double rank, crown, pack=.66; }
    interface Put { void put(int x, int y, int z, int v); /** Adds rounded ground material; d is its density, positive inside. */ default void dens(int x, int y, int z, int v, double d) { if (d > 0) put(x, y, z, v); } }

    /** World data shared by every generator thread. */
    int spacing() { return S.frontier?570:900; }
    /** How far the ground of a town may reach beyond the cell its middle lies in. */ int townReach() { return S.wilds ? 215 : 120; }
    /** One immutable generation per world. All terrain, feature and LOD caches belong to it. */
    public enum Generation { CLASSIC, FRONTIER, ECOLOGY, WILDS, REALMS, /** REALMS with regions 2.5 to 4 times as wide. */ VAST; /** What a new world gets. REALMS and VAST are made by Rust alone, see core/src/realm. */ static Generation newest() { return Core.on ? VAST : WILDS; } }
    public static final class Shared {
        public final Generation generation;
        final boolean frontier, ecology, wilds, realms, vast; /** For surveys of the land alone: no towns, sites or dungeons are planned. */ boolean bare;
        final Noise n; final ConcurrentHashMap<Long, Object> chasms = new ConcurrentHashMap<>(), isles = new ConcurrentHashMap<>(), feats = new ConcurrentHashMap<>(), sites = new ConcurrentHashMap<>(), deeps = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, double[]> craters = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, List<Tree>> trees = new ConcurrentHashMap<>(), candidates = new ConcurrentHashMap<>();
        // A town or dungeon can own megabytes of cells. Keep a small working set and
        // let abandoned plans go after long journeys. Actors keep their live plan alive.
        private final Feature[] recent=new Feature[128];
        private int cursor;
        synchronized void remember(Feature plan) { recent[cursor++ & (recent.length-1)]=plan; }
        final Rivers.Data rivers = new Rivers.Data(); public final int seed; /** The kind of world, see Lands. */ public final Lands style; public final Planet planet; /** Chunks somebody had changed before there were lairs, which keep away from them. */ Set<Long> old = Set.of(); /** The same from before the lizard folk came. */ Set<Long> older = Set.of(); /** Has to be told before anybody asks for buildings. */ void past(Set<Long> a, Set<Long> b) { synchronized (this) { old = a; older = b; core = null; } } public Shared(int seed) { this(seed, Lands.WILD); } public Shared(int seed, Lands style) { this(seed,style,Generation.WILDS); }
        public Shared(int seed,Lands style,Generation generation) {
            this.generation=Objects.requireNonNull(generation);
            frontier=generation!=Generation.CLASSIC;
            vast=generation==Generation.VAST;
            realms=vast || generation==Generation.REALMS;
            wilds=realms || generation==Generation.WILDS;
            ecology=wilds || generation==Generation.ECOLOGY;
            this.seed = seed; this.style = style; n = new Noise(seed); planet = new Planet(n);
            double[] a = new double[15 + BIO.length * 14 + 31 * 4 + 8]; int k = 0; for (double v : new double[]{frontier ? 1 : 0, wilds ? 1 : 0, ecology ? 1 : 0, style.t0, style.t1, style.h0, style.h1, style.v0, style.v1, style.ranges, style.tall, style.swell, style.trees, style.wet, BIO.length}) a[k++] = v;
            for (double[] r : BIO) for (double v : r) a[k++] = v; for (double[] r : SHAPE) for (double v : r) a[k++] = v; for (int v : ID) a[k++] = v; for (int i = 0; i < 31; i++) { double[] r = Ecology.woods(i); if (r != null) { a[k] = 1; System.arraycopy(r, 0, a, k + 1, 3); } k += 4; } a[k] = style.isles; a[k + 1] = seed; a[k + 2] = style.ruins; a[k + 3] = style.giants; a[k + 4] = style.spires; a[k + 5] = style.villages; a[k + 6] = realms ? 1 : 0; a[k + 7] = vast ? 1 : 0; numbers = a; }
        /** What land.rs has to know about this kind of world, in the order in which it reads it. */ private final double[] numbers; private volatile java.lang.foreign.MemorySegment core;
        /** The same world in Rust. */ java.lang.foreign.MemorySegment core() { var c = core; if (c == null) synchronized (this) { c = core; if (c == null) { c = Core.world(this, numbers); if (bare || !old.isEmpty() || !older.isEmpty()) Core.before(c, old, older, bare); core = c; } } return c; }
    }
    private static final Object NONE_ = new Object();
    public final Shared S; public final Noise N; public final Rivers rivers; public final Isles isles; final Craters craters = new Craters(this);
    private final double[] w = new double[BIO.length]; private final Col tC = new Col(), tC2 = new Col(); final Col cC = new Col();
    private final Col[] cols = new Col[34 * 34];
    public Gen(Shared s) { S = s; N = s.n; rivers = new Rivers(this, s.rivers); isles = new Isles(this); for (int i = 0; i < cols.length; i++) cols[i] = new Col(); }

    // ------------------------------------------------------------ climate and height
    /** The finished land at a point, with rivers and lakes worked in. */
    public Col column(double x, double z, Col o) { if (Core.on && inRust(x, z, o, true)) return o; landInJava(x, z, o); return waterInJava(x, z, o); }
    /** The land as it would be without any fresh water. */
    Col land(double x, double z, Col o) { return Core.on && inRust(x, z, o, false) ? o : landInJava(x, z, o); }
    /** Works rivers, lakes and their banks into the land. */
    private Col waterInJava(double x, double z, Col o) { if (o.land > .02) rivers.shape(x, z, o); else dry(o); if(S.ecology) Ecology.banks(o,S.wilds); return o; }
    /** Each thread's places and answers. */ static final ThreadLocal<Core.Room> ROOM = ThreadLocal.withInitial(Core.Room::new);
    private boolean inRust(double x, double z, Col o, boolean water) { Core.Room r = ROOM.get(); if (r.places.length < 2) r.places = new double[2]; r.places[0] = x; r.places[1] = z; if (!r.columns(S, 1, water)) return false; read(o, r.found, 0, water); return true; }
    /** Where the places for columns go, x and z of each. */
    static double[] places(int n) { Core.Room r = ROOM.get(); if (r.places.length < n * 2) r.places = new double[n * 2]; return r.places; }
    /** column() for the first n of the places, or land() when there should be no water. */
    void columns(int n, Col[] o, boolean water) {
        Core.Room r = ROOM.get(); if (Core.on && r.columns(S, n, water)) { for (int i = 0; i < n; i++) read(o[i], r.found, i * Core.COLUMN, water); return; }
        double[] p = java.util.Arrays.copyOf(r.places, n * 2); for (int i = 0; i < n; i++) { landInJava(p[i * 2], p[i * 2 + 1], o[i]); if (water) waterInJava(p[i * 2], p[i * 2 + 1], o[i]); }
    }
    /** One column from Rust, see Col.numbers in world.rs. */
    private void read(Col c, double[] f, int k, boolean water) {
        c.h = f[k]; c.mm = f[k + 1]; c.T = f[k + 2]; c.Hu = f[k + 3]; c.V = f[k + 4]; c.wd = f[k + 5]; c.land = f[k + 6]; c.r = f[k + 7]; c.g = f[k + 8]; c.b = f[k + 9]; c.bio = (int) f[k + 10]; c.surfaceBio = (int) f[k + 11]; int h = (int) f[k + 12]; c.habitat = h < 0 ? null : Ecology.of(h);
        if (h >= 0) { c.moisture = f[k + 13]; c.patch = f[k + 14]; c.bank = f[k + 15]; c.exposure = f[k + 16]; } c.tree = f[k + 17]; c.river = f[k + 18]; if (water) { c.wl = f[k + 19]; c.fall = f[k + 20]; c.edge = f[k + 21]; c.fx = f[k + 22]; c.fz = f[k + 23]; c.foam = f[k + 24]; c.near = f[k + 25]; c.ww = f[k + 26]; c.scar = f[k + 27]; }
    }
    static void dry(Col o) { o.scar = 0; o.wl = -1; o.edge = 99; o.fall = o.fx = o.fz = o.foam = o.near = o.ww = 0; }
    /** A mountain ridge with a slightly rounded crest. */ private static double crest(double n, double round) { return 1 - Math.sqrt(n * n + round) + Math.sqrt(round) * .5; }
    /** The land as it would be without any fresh water. land.rs does the same: change both. */
    Col landInJava(double x, double z, Col o) {
        Noise N = this.N; double wx = x + 38 * N.n2(x * .0041 + 3.1, z * .0041), wz = z + 38 * N.n2(x * .0041, z * .0041 + 9.7);
        double c = S.planet.coast(x, z, wx, wz); Lands L = S.style;
        // mountains stand in long ranges with foothills; most of the land lies between them
        double land = ss(-.10, .12, c), rg = 1 - Math.abs(N.n2(wx * .00023 + 300, wz * .00023 - 120) + .10 * N.n2(wx * .0016, wz * .0016 + 77)), where = ss(-.06, .24, N.n2(x * .00036 + 71, z * .00036 + 23)) * ss(.02, .28, c), wide = rg + .07 * N.n2(wx * .0011 - 55, wz * .0011 + 8), mm = ss(.40 + L.ranges * .8, .97 + L.ranges * .2, wide) * where, foot = ss(.22 + L.ranges * .8, .66 + L.ranges * .5, wide) * where;
        double climate=S.frontier?2.15:1, bx=x, bz=z; if (S.vast) { bx = .322 * x + 92 * N.n2(x * .00012 + 520, z * .00012 - 310); bz = .322 * z + 92 * N.n2(x * .00012 - 730, z * .00012 + 640); } /* broad() of land.rs */
        double T = clamp((N.n2(bx * .00056 * climate + 100, bz * .00056 * climate) * .88 + N.n2(bx * .0036, bz * .0036 + 50) * .09) * 1.22, -1, 1), Hu = clamp((N.n2(bx * .00064 * climate - 60, bz * .00064 * climate + 210) * .88 + N.n2(bx * .004 + 31, bz * .004) * .09) * 1.22 + .10, -1, 1);
        double V = clamp((N.n2(bx * .00078 * climate + 410, bz * .00078 * climate + 77) * .88 + N.n2(bx * .0044 + 5, bz * .0044 + 8) * .09) * 1.4, -1, 1);
        T = clamp(L.t0 + (T + .38 * StrictMath.sin(z * 1.047e-4)) * L.t1, -1, 1); Hu = clamp(L.h0 + Hu * L.h1, -1, 1); V = clamp(L.v0 + V * L.v1, -1, 1); /* colder towards the north (-z), hotter towards the south */
        double sw = 0, best = -1, r = 0, g = 0, b = 0, tr = 0, lift = 0, a1 = 0, a2 = 0, a3 = 0, hi = 0, second = -1; int bi = 0, other = 0;
        for (int i = 0; i < (S.frontier?BIO.length:15); i++) {
            double[] q = BIO[i], f = SHAPE[i]; double dt = T - q[0], dh = Hu - q[1], dv = V - q[2], e = StrictMath.exp(-17 * (dt * dt + dh * dh * .85 + dv * dv * q[7])) + 1e-9;
            w[i] = e; sw += e; if (e > best) { second=best; other=bi; best=e; bi=i; } else if(e>second){second=e; other=i;} r += q[3] * e; g += q[4] * e; b += q[5] * e; tr += q[6] * e; lift += f[0] * e; a1 += f[1] * e; a2 += f[2] * e; a3 += f[3] * e; hi += f[4] * e;
        }
        // Mix the two closest climates in continuous patches. The sign depends on
        // their fixed IDs so the pattern continues when the two trade places.
        o.surfaceBio=ID[bi];
        double gap=(best-second)/(best+second);
        if(gap<.64){
            double patch=.53*N.n2(x*.046+113,z*.046-61)+.26*N.n2(x*.151-32,z*.151+17)
                +.16*N.n2(x*.44+47,z*.44);
            if((bi<other?patch:-patch)>gap)o.surfaceBio=ID[other];
        }
        bi = ID[bi]; r /= sw; g /= sw; b /= sw; tr /= sw; lift /= sw; a1 /= sw; a2 /= sw; a3 /= sw; hi /= sw; a1 *= L.swell; a2 *= L.swell; tr *= L.trees; double wb = w[12] / sw, dune = w[4] / sw, wd = wb + dune, marsh = w[9] / sw;
        double swell = (N.n2(wx * .0023, wz * .0023) * 1.7 * a1 + N.n2(wx * .0095, wz * .0095 + 40) * 1.25 * a2 + N.n2(x * .042, z * .042) * 1.4 * a3 + N.n2(x * .11, z * .11 + 9) * .22) * ss(0, .3, c);
        double h = SEA + 7 + lift * ss(.02, .34, c) + swell + 6 * ss(.2, .8, c) * (1 - marsh) + foot * (7 + 9 * N.n2(wx * .0056 + 21, wz * .0056));
        if (mm > 0) {
            /* a broad body with long main ridges; side ridges run down from them and fade out towards the blunt summits */
            double ux = x + 64 * N.n2(x * .0017 + 17, z * .0017) + 7 * N.n2(x * .0075, z * .0075 + 51), uz = z + 64 * N.n2(x * .0017, z * .0017 - 29) + 7 * N.n2(x * .0075 + 51, z * .0075);
            double a = crest(N.n2(ux * .0011 + 11, uz * .0011), .022), d = crest(N.n2(ux * .0031, uz * .0031 + 5), .036), e = crest(N.n2(ux * .0096 + 60, uz * .0096), .040), k = N.n2(ux * .026 + 7, uz * .026 - 3); a *= a; d *= d;
            double tall = .46 + .70 * ss(-.35, .30, N.n2(x * .00041 - 90, z * .00041 + 140)), top = ss(.50, .90, a), saddle = N.n2(wx * .0023 + 33, wz * .0023 - 71); // some ranges are giants, others only rocky hills
            double v = .15 + a * (.54 + .20 * saddle) + d * (.09 + .15 * a) * (1 - .55 * top) + e * (.045 + .04 * a) * (1 - .90 * top) + k * .014 * (1 - .8 * top); if (v > .56) v = .56 + .36 * (1 - StrictMath.exp((.56 - v) / .36));
            double sh = N.n2(ux * .0047 - 13, uz * .0047 + 88); h += mm * (18 + 400 * L.tall * tall * v + (ss(.02, .22, sh) * 26 + ss(.30, .50, sh) * 24) * tall * (1 - top * .8)); /* shoulders with cliffs below them */
        }
        double p = N.n2(wx * .0038 - 40, wz * .0038 + 12), pm = ss(-.2, .15, N.n2(x * .0016 + 9, z * .0016 - 31));
        h += (ss(.10, .21, p) * 13 + ss(.38, .48, p) * 13) * pm * land * (1 - mm * .95) * Math.max(hi, foot * .45);
        if (wd > .02) { double du = 1 - Math.abs(N.n2(wx * .014, wz * .009)), q = N.n2(wx * .0055 + 70, wz * .0055); h += (du * du * 9 * dune + (ss(.02, .09, q) * 24 + ss(.24, .30, q) * 20 + ss(.42, .47, q) * 14) * wb) * land; }
        double river = 0; h = lerp(c > -.1 ? SEA - 7 : SEA - 7 - 22 * ss(-.1, -.6, c) - 30 * ss(-.5, -1.3, c) + (5 * N.n2(x * .006, z * .006 + 33) + 2 * N.n2(x * .03, z * .03)) * ss(-.1, -.5, c), h, land);
        if (marsh > .25) { double low = SEA + 1.1 + 2.7 * N.n2(x * .021 + 61, z * .021) + 1.3 * N.n2(x * .057, z * .057 - 44); h = lerp(h, Math.min(h, low), ss(.25, .65, marsh) * land * (1 - foot) * .92); } /* wetland: pools between low banks */
        if(S.wilds) {
            double glass=w[19]/sw, frost=w[24]/sw, level=land*(1-foot)*(1-mm);
            if(glass>.28) h=Ecology.basin(N,x,z,h,ss(.28,.68,glass)*level);
            if(frost>.28) h=Ecology.benches(N,x,z,h,ss(.28,.62,frost)*land*(1-mm));
        }
        if (h > 440) h = 440 + (h - 440) * .30;
        double al = mm * .7; r = lerp(r, 112, al); g = lerp(g, 156, al); b = lerp(b, 80, al);
        double pt = N.n2(x * .021, z * .021) * .07 + N.n2(x * .006 + 9, z * .006) * .08; r *= 1 + pt * 1.2; g *= 1 + pt * .5; b *= 1 - pt;
        o.h = h; o.mm = mm; o.T = T; o.Hu = Hu; o.V = V; o.bio = bi; o.wd = wd; o.land = land; o.river = river; o.r = clamp(r, 0, 255); o.g = clamp(g, 0, 255); o.b = clamp(b, 0, 255);
        settle(o, N.n2(x * .013 + 88, z * .013), pt, tr); return o;
    }
    /** Habitat and woods, from the numbers of land(). */
    private void settle(Col o, double field, double pt, double tr) {
        Lands L = S.style; if(S.ecology) {
            int row=o.surfaceBio<9 ? o.surfaceBio : o.surfaceBio-5;
            Ecology.climate(o,field,pt,BIO[row][6]*L.trees,tr,L.trees,S.wilds);
        } else {
            o.habitat=null;
            o.tree = tr * ss(-.35, .3, field) * 1.25;
        }
    }
    double over(double x, double y, double z) { return N.n3(x * .023, y * .031, z * .023) * .84 + N.n3(x * .062, y * .075, z * .062) * .13; }
    /** Craggy detail of rock faces in metres: upright cracked columns broken by ledges. */
    double crag(double x, double y, double z) {
        double a = Math.abs(N.n3(x * .105, y * .022, z * .105)), b = Math.abs(N.n3(x * .21 + 40, y * .060, z * .21)), w = N.n3(x * .019, y * .013, z * .019 + 70), ly = (y + 9 * w) * (.135 + .02 * w), f = ly - Math.floor(ly), on = ss(-.12, .30, N.n3(x * .027 + 140, y * .031, z * .027));
        return (.30 - Math.min(a, .42)) * 3.4 + (.20 - Math.min(b, .32)) * 1.5 + (ss(0, .22, f) - f) * 1.5 * on; /* ledges only here and there */
    }

    // ------------------------------------------------------------ great chasms that open into a glowing hollow
    static final int CHC = 520;
    double[] chasm(int gx, int gz) {
        Object o = S.chasms.computeIfAbsent(Chunk.key(gx, gz), k -> {
            Gen g = new Gen(S, true); if (N.hash(gx, gz, 91) < .5) for (int t = 0; t < 6; t++) {
                double x = Math.floor((gx + .15 + .7 * N.hash(gx, gz, 92 + t * 3)) * CHC), z = Math.floor((gz + .15 + .7 * N.hash(gx, gz, 93 + t * 3)) * CHC); if (x * x + z * z < 8100) continue;
                Col c = g.column(x, z, g.cC); if (c.h > SEA + 9 && c.mm < .4 && c.edge > 52) return new double[]{x, z, 8 + 4 * N.hash(gx, gz, 94), c.h};
            } return NONE_; });
        return o == NONE_ ? null : (double[]) o;
    }
    private Gen(Shared s, boolean light) { S = s; N = s.n; rivers = new Rivers(this, s.rivers); isles = new Isles(this); }
    public List<double[]> chasmsNear(double x, double z, double rad) {
        ArrayList<double[]> out = new ArrayList<>(2);
        for (int i = (int) Math.floor((x - rad) / CHC); i <= Math.floor((x + rad) / CHC); i++) for (int j = (int) Math.floor((z - rad) / CHC); j <= Math.floor((z + rad) / CHC); j++) { double[] q = chasm(i, j); if (q != null && Math.hypot(q[0] - x, q[1] - z) < rad) out.add(q); }
        return out;
    }
    double chasmD(double x, double y, double z, double[] c) {
        double dx = x - c[0], dz = z - c[1], dd = Math.sqrt(dx * dx + dz * dz); if (dd > 64) return 99;
        double wob = N.n3(x * .06, y * .05, z * .06) * 2.6, d = 99; if (y > 54) d = dd - (c[2] + wob + ss(SEA + 5, SEA + 34, y) * 3);
        double ey = (y - 64) / (y > 64 ? 22 : 17), er = dd / 46, e = Math.sqrt(er * er + ey * ey); return Math.min(d, (e - 1) * 14 + wob * 1.6);
    }
    // ------------------------------------------------------------ caves: big chambers plus winding tunnels
    double caveAtt(Col o, double x, double z, double y) { double dep = o.h - y; if (o.edge < 9) return ss(7, 17, dep); if (o.h > SEA + 9 && (o.mm > .3 || N.n2(x * .008 + 500, z * .008) > .12)) return 1; return o.h < SEA + 5 ? ss(7, 17, dep) : ss(3, 12, dep); }
    /** rock is 1 in the heart of a mountain: chambers go as high there as the rock does. halls widens whole regions into connected systems. */ static double caveCombine(double t1, double t2, double cv, double y, double dep, double att, double rock, double halls) {
        double r = Math.sqrt(t1 * t1 + t2 * t2), dc = (r - .125 * att * ss(3, 8, y)) * 21 + (1 - att) * 8, thr = .40 + (1 - ss(6, 22, y)) * .5 + ss(SEA - 6, SEA + 60, y) * (.32 - .26 * rock * ss(14, 34, dep)) - halls * ss(20, 40, dep) + (1 - ss(7, 20, dep)) * 1.2; return Math.min(dc, (thr - cv) * 24);
    }
    double caveD(Col o, double x, double y, double z) { return caveCombine(N.n3(x * .0155, y * .023, z * .0155), N.n3(x * .0155 + 200, y * .023, z * .0155), N.n3(x * .011, y * .019, z * .011 + 90) * .75 + N.n3(x * .03, y * .038, z * .03) * .3, y, o.h - y, caveAtt(o, x, z, y), ss(.25, .5, o.mm), halls(x, z)); }
    /** Here and there the chambers under the land run together into one great system. */ double halls(double x, double z) { return .11 * ss(.12, .45, N.n2(x * .0031 + 90, z * .0031 - 40)); }

    /** How deep in the snow a place lies, for land seen from afar: 0 forty metres below the snow line or lower, one half at the line, 1 far above it or in lands that are always white. */
    double white(Col o, double y, double x, double z) { if(S.ecology) return Ecology.snow(o,y,N.n2(x*.09,z*.09),S.wilds); if (o.scar > .5 || y < SEA + 2 || o.surfaceBio == 4 || o.surfaceBio == BADLANDS && y < SEA + 172 + o.T * 62) return 0; if (o.surfaceBio == 7 || o.surfaceBio==29) return 1; return Noise.clamp(.5 + (y - (SEA + 172 + o.T * 62 + N.n2(x * .09, z * .09) * 12)) / 80, 0, 1); }
    boolean seaIce(Col o,double x,double z) {
        if(!S.ecology) return o.T<-.62 && o.bio==7;
        if(o.T>-.49 || o.wl>=0) return false;
        double shelf=.075*N.n2(x*.037-61,z*.037)+.032*N.n2(x*.146,z*.146+13);
        return o.T+shelf<-.62 && (o.surfaceBio==7 || o.surfaceBio==29);
    }
    boolean snowTree(Col o,double x,double z) {
        if(S.ecology) return white(o,o.h,x,z)>.52;
        return o.bio==7 || o.bio==29 || cover(o,1,o.h,x,z)==SNOW;
    }
    int cover(Col o, double ny, double y, double x, double z) {
        double nn = N.n2(x * .09, z * .09), snow = SEA + 172 + o.T * 62 + nn * 12;
        if(S.ecology) return Ecology.surface(o,ny,y,nn,S.wilds);
        if (o.scar > .5) return nn > .1 ? SLATE : STONE; if (ny < .56 + nn * .06) return (y > snow && ny > .4) ? SNOW : (o.wd + nn * .10 + N.n2(x * .021 + 40, z * .021) * .16 > .3 ? REDROCK : STONE);
        if (o.edge < .8 && y > SEA - .5) return o.foam > .5 || o.mm > .15 ? STONE : nn > .3 ? CLAY : nn < -.3 && o.wd < .2 ? STONE : SAND;
        if (y < SEA - 1) return o.surfaceBio == MARSH ? nn > .1 ? CLAY : DIRT : nn > .35 ? CLAY : SAND; if (y < SEA + 1.6 && (o.land < .98 || o.wd > .2)) return SAND; if (o.surfaceBio == 4) return SAND; if (o.surfaceBio == BADLANDS) { double q = N.n2(x * .019 + 7, z * .019); return q > .16 ? REDROCK : q > -.10 ? SAND : GRASS; } if (y > snow) return SNOW; if ((o.surfaceBio == ELDER || o.surfaceBio == GLADE) && o.mm < .45 && N.n2(x * .05, z * .05 + 9) > .30) return MOSS; if(o.surfaceBio==25 && nn>-.12) return REDROCK; if(o.surfaceBio==30 && nn>.03) return SAND; if(o.surfaceBio==29) return SNOW; if (o.surfaceBio == MOOR && nn > .34) return STONE;
        if (o.surfaceBio == 7 || (o.surfaceBio == 8 && N.n2(x * .03, z * .03) + nn * .3 > .28)) return SNOW; return GRASS;
    }

    // ------------------------------------------------------------ trees
    public List<Tree> treesFor(int cx, int cz) { // 16-block cells
        if(!S.ecology) return candidates(cx,cz);
        long key=Chunk.key(cx,cz);
        var done=S.trees.get(key);
        if(done!=null) return done;
        // Compare against raw neighbours, never recursively against their survivors.
        // Eviction or a concurrent rebuild cannot change a candidate's priority.
        var local=candidates(cx,cz);
        var winners=new ArrayList<Tree>(local.size());
        for(Tree t:local) {
            boolean win=true;
            int halo=Grove.halo(t);
            int left=Math.floorDiv(t.x-halo,16), right=Math.floorDiv(t.x+halo,16);
            int top=Math.floorDiv(t.z-halo,16), bottom=Math.floorDiv(t.z+halo,16);
            search: for(int j=top;j<=bottom;j++) for(int i=left;i<=right;i++)
                for(Tree q:i==cx && j==cz ? local : candidates(i,j))
                    if(Grove.beats(q,t)) { win=false; break search; }
            if(win) winners.add(t);
        }
        done=List.copyOf(winners);
        if(S.trees.size()>48000) S.trees.clear();
        S.trees.put(key,done);
        return done;
    }
    private List<Tree> candidates(int cx,int cz) {
        var cache=S.ecology ? S.candidates : S.trees;
        long key = Chunk.key(cx, cz); List<Tree> out = cache.get(key); if (out != null) return out;
        out = new ArrayList<>(6); int X0 = cx * 16, Z0 = cz * 16;
        // Cells that are already wooded get up to eight more places, numbered below zero.
        next: for (int turn = 0; turn < (S.wilds ? 18 : 10); turn++) {
            if (turn == 10 && out.size() < 4) break; int k = turn < 10 ? turn : 9 - turn;
            int x = X0 + (int) (N.hash(cx, cz, 300 + k) * 16), z = Z0 + (int) (N.hash(cx, cz, 330 + k) * 16); column(S.ecology?x+.5:x, S.ecology?z+.5:z, tC); double h = tC.h; if (h < SEA + 1.1 || tC.edge < 1.6) continue;
            double roll = N.hash(cx, cz, 360 + k), prob = tC.tree; boolean beach = h < SEA + 2.6 && tC.land < .98; if (!S.ecology && tC.mm > .25) prob = h > SEA + 180 ? 0 : (tC.wd < .3 ? .34 : .07) * (1 - ss(SEA + 100, SEA + 180, h)); if (!S.ecology && beach) prob = tC.T > -.1 ? .16 : 0; if (roll > prob) continue;
            double s = Math.hypot(column(x + 2, z, tC2).h - h, column(x, z + 2, tC2).h - h) / 2; if (s > .75) continue; if(!S.ecology) for (Tree q : out) if (Math.abs(q.x - x) + Math.abs(q.z - z) < (q.t.equals("giant") || q.t.equals("shroom") ? 8 : 4)) continue next;
            double A = tC.mm * 5.5 + clamp(s - .7, 0, 1.2) * 4; int y = (int) Math.floor(h); if (A > .5) { y = (int) Math.floor(h + A * .8); while (y > SEA && h - (y + .5) + A * over(x + .5, y + .5, z + .5) <= 0) y--; } else if (h - y < .5) y--;
            if (caveD(tC, x + .5, y - .5, z + .5) < 2.5 || isles.inPool(x, z) || craters.near(x, z, 1) != null) continue; for (double[] c : chasmsNear(x, z, 20)) if (Math.hypot(c[0] - x, c[1] - z) < c[2] + 6) continue next;
            if (!doorsNear(x, z, 17).isEmpty()) continue;
            if(!S.ecology) for (Feature f : featuresNear(x, z, 26, false)) if (f.taken(x, z)) continue next;
            double r = N.hash(x, z, 17); Tree t = new Tree(); t.x = x; t.y = y; t.z = z; t.seed = (int) (r * 1e6) + k;
            t.t = S.ecology ? Ecology.species(tC,r,S.wilds) : beach ? "palm" : tC.mm > .25 && tC.wd < .3 ? "pine" : switch (tC.surfaceBio) { case 0 -> r < .7 ? "oak" : "birch"; case 1 -> r < .62 ? "oak" : "birch"; case 2 -> r < .85 ? "autumn" : "birch"; case 3 -> r < .78 ? "cherry" : "birch"; case 4 -> "cactus"; case 5 -> "acacia"; case 6 -> r < .3 ? "jungle" : r < .8 ? "joak" : "palm"; case MARSH -> r < .82 ? "willow" : "birch"; case ELDER -> r < .52 ? "giant" : r < .8 ? "joak" : "oak"; case BADLANDS -> r < .6 ? "cactus" : "acacia"; case GLADE -> r < .8 ? "shroom" : "birch"; case FIELDS -> r < .5 ? "birch" : r < .85 ? "oak" : "cherry"; default -> "pine"; };
            t.snowy=snowTree(tC,x,z);
            if(S.ecology) {
                Grove.size(t,tC.surfaceBio,tC.exposure,N,k,S.wilds);
                if(reserved(t)) continue;
            }
            out.add(t);
        }
        // boulders and bushes between the trees
        for (int k = 0; k < 4; k++) {
            int x = X0 + (int) (N.hash(cx, cz, 400 + k) * 16), z = Z0 + (int) (N.hash(cx, cz, 420 + k) * 16); column(S.ecology?x+.5:x, S.ecology?z+.5:z, tC); double h = tC.h; if (h < SEA + 1.5 || tC.edge < (k < 2 ? .3 : 1)) continue; boolean stone = k < 2; double roll = N.hash(cx, cz, 440 + k);
            double prob = stone ? (switch (tC.bio) { case MOOR -> .42; case 7, 8, 0, BADLANDS -> .20; case ELDER, 2 -> .15; case 4, MARSH, FIELDS -> .05; default -> .11; }) + tC.mm * .3 : tC.bio == 4 || tC.bio == 7 || tC.mm > .4 ? 0 : tC.bio == BADLANDS ? .04 : .10 + tC.tree * .34;
            if(S.ecology && !stone) prob=switch(tC.surfaceBio) {
                case 4,7,25,29 -> 0;
                case 27 -> .55;
                case 20,24,26 -> .16;
                case 28,30 -> .038;
                default -> prob;
            };
            if(S.wilds && !stone && prob>0) prob+=.5*tC.tree*Math.max(0,.8-tC.tree); // scrub along the edges of the woods
            if (roll > prob) continue; double s = Math.hypot(column(x + 2, z, tC2).h - h, column(x, z + 2, tC2).h - h) / 2; if (s > .6) continue;
            boolean bad = caveD(tC, x + .5, h - 1.5, z + .5) < 2.5; if(!S.ecology) for (Tree q : out) if (Math.abs(q.x - x) + Math.abs(q.z - z) < (stone ? 5 : 3)) bad = true; for (double[] c : chasmsNear(x, z, 20)) if (Math.hypot(c[0] - x, c[1] - z) < c[2] + 6) bad = true; if (bad) continue; if (!doorsNear(x, z, 17).isEmpty()) continue;
            if(!S.ecology) for (Feature f : featuresNear(x, z, 26, false)) if (f.taken(x, z)) bad = true;
            if (bad) continue;
            Tree t = new Tree(); t.x = x; t.y = (int) Math.floor(h - .5); t.z = z; t.seed = (int) (N.hash(x, z, 23) * 1e6) + k; t.t = stone ? tC.wd > .3 ? "redrock" : tC.bio == ELDER || tC.bio == MARSH ? "mossrock" : "rock" : switch (tC.bio) { case 2 -> "bush_autumn"; case 3 -> "bush_cherry"; case 5, BADLANDS -> "bush_acacia"; case 6, ELDER -> "bush_jungle"; case MARSH -> "bush_willow"; default -> "bush_oak"; };
            if(S.ecology) {
                if(stone) t.t=tC.habitat.stone()==REDROCK ? "redrock" : tC.moisture>.62 ? "mossrock" : "rock";
                else t.t=switch(Ecology.leaf(Ecology.species(tC,.38,S.wilds))) {
                    case L_CHERRY -> "bush_cherry";
                    case L_AUTUMN -> "bush_autumn";
                    case L_WILLOW -> "bush_willow";
                    case L_JUNGLE,L_ELDER -> "bush_jungle";
                    case L_ACACIA -> "bush_acacia";
                    default -> "bush_oak";
                };
                Grove.size(t,tC.surfaceBio,tC.exposure,N,10+k,S.wilds);
                if(reserved(t) || isles.inPool(x,z) || craters.near(x,z,t.reach)!=null) continue;
            }
            out.add(t);
        }
        if(S.ecology) out=List.copyOf(out);
        if(cache.size()>(S.ecology ? 48000 : 60000)) cache.clear();
        cache.put(key,out);
        return out;
    }
    private boolean reserved(Tree t) {
        return Frontier.reserved(this,t.x,t.z,t.reach) || built(t.x,t.z,t.reach);
    }
    /** Does a building or a town keep a tree of this reach away? */
    private boolean built(int x,int z,int r) {
        for(Feature f:featuresNear(x,z,r+12,false)) {
            if(f.town==null) {
                if(f.keepClear>0 && Math.hypot(x-f.x,z-f.z)<f.keepClear+r) return true;
                if(x+r>=f.minX && x-r<=f.maxX && z+r>=f.minZ && z-r<=f.maxZ) return true;
            } else {
                for(int i=(x-r)>>1;i<=(x+r)>>1;i++)
                    for(int j=(z-r)>>1;j<=(z+r)>>1;j++)
                        if(f.busy.contains(Settle.key(i,j))) return true;
            }
        }
        return false;
    }
    static void blob(Put p, Rng R, double cx, double cy, double cz, double rx, double ry, int id) {
        int a = (int) Math.ceil(rx), b = (int) Math.ceil(ry), X = (int) Math.round(cx), Y = (int) Math.round(cy), Z = (int) Math.round(cz); double ox = cx - X, oz = cz - Z;
        for (int y = -b; y <= b; y++) for (int z = -a; z <= a; z++) for (int x = -a; x <= a; x++) { double px = x + ox, pz = z + oz; if ((px * px + pz * pz) / (rx * rx) + y * y / (ry * ry) < 1 - R.next() * .22) p.put(X + x, Y + y, Z + z, id); }
    }
    static int[] branch(Put p, int x, int y, int z, double dx, double dz, int n, int id) { int[] e = {x, y, z}; for (int i = 1; i <= n; i++) { e = new int[]{x + (int) Math.round(dx * i), y + i, z + (int) Math.round(dz * i)}; p.put(e[0], e[1], e[2], id); } return e; }
    static void growTree(Tree t, Put p) {
        if(t.height>0) { Grove.grow(t,p); return; }
        Rng R = new Rng(t.seed * 7919 + 13); int X = t.x, Y = t.y + 1, Z = t.z;
        switch (t.t) {
            case "rock", "mossrock", "redrock" -> { // a few leaning, angular lumps half sunk into the soil
                int id = t.t.equals("rock") ? STONE : t.t.equals("redrock") ? REDROCK : MOSS, n = 1 + R.next(3); double big = 1.1 + R.next() * R.next() * 2.6;
                double[][] b = new double[n][]; for (int i = 0; i < n; i++) { double a = R.next() * 6.28, q = i == 0 ? 0 : big * (.7 + R.next() * .5), k = i == 0 ? 1 : .45 + R.next() * .3; b[i] = new double[]{X + .5 + StrictMath.cos(a) * q, Y + big * (.12 + R.next() * .3) * k, Z + .5 + StrictMath.sin(a) * q, big * k * (.8 + R.next() * .5), big * k * (.75 + R.next() * .5), big * k * (.8 + R.next() * .5), R.next() * 3, R.next() * 6}; }
                int a = (int) Math.ceil(big * 2.6), up = (int) Math.ceil(big * 1.9); for (int y = -up; y <= up; y++) for (int z = -a; z <= a; z++) for (int x = -a; x <= a; x++) { double d = -9; for (double[] q : b) { double dx = X + x + .5 - q[0], dy = Y + y + .5 - q[1], dz = Z + z + .5 - q[2], c = StrictMath.cos(q[6]), s = StrictMath.sin(q[6]), px = (dx * c - dz * s) / q[3], pz = (dx * s + dz * c) / q[5], py = (dy + px * .3) / q[4], m = Math.max(Math.abs(px), Math.max(Math.abs(py), Math.abs(pz))), e = Math.sqrt(px * px + py * py + pz * pz); d = Math.max(d, (1 - (m * .45 + e * .62)) * Math.min(q[3], q[4])); } if (d > -1) p.dens(X + x, Y + y, Z + z, id, d); } }
            case "bush_oak", "bush_autumn", "bush_cherry", "bush_acacia", "bush_jungle", "bush_willow" -> { int leaf = switch (t.t) { case "bush_autumn" -> L_AUTUMN; case "bush_cherry" -> L_CHERRY; case "bush_acacia" -> L_ACACIA; case "bush_jungle" -> L_JUNGLE; case "bush_willow" -> L_WILLOW; default -> L_OAK; }; blob(p, R, X, Y, Z, 1.3 + R.next() * .7, 1.1, leaf); if (R.next() < .5) blob(p, R, X + 1 + R.next(2), Y - .3, Z + R.next(3) - 1, 1.1 + R.next() * .4, 1, leaf); if (R.next() < .25) p.put(X, Y + 1, Z + 1, BERRY); }
            case "willow" -> { int h = 5 + R.next(3); double a = R.next() * 6.28; for (int i = -1; i <= h; i++) p.put(X, Y + i, Z, T_OAK); blob(p, R, X, Y + h + 1, Z, 3.6, 1.7, L_WILLOW); for (int i = 0; i < 3; i++, a += 2.1) { int[] e = branch(p, X, Y + h - 2, Z, StrictMath.cos(a), StrictMath.sin(a), 2, T_OAK); blob(p, R, e[0], e[1] + 1, e[2], 2.5, 1.3, L_WILLOW); } for (int i = 0; i < 22; i++, a += .2856) { double q = 2.7 + R.next() * 1.9; int x = X + (int) Math.round(StrictMath.cos(a) * q), z = Z + (int) Math.round(StrictMath.sin(a) * q), n = 2 + R.next(4); for (int y = 0; y < n; y++) p.put(x, Y + h + 1 - y, z, L_WILLOW); } }
            case "giant" -> { // towering old tree with buttress roots
                int h = 24 + R.next(11); double a = R.next() * 6.28; for (int i = -2; i <= h; i++) for (int z = -1; z <= 1; z++) for (int x = -1; x <= 1; x++) if (x == 0 && z == 0 || i < h * .72 && Math.abs(x) + Math.abs(z) < 2 || i < 5) p.put(X + x, Y + i, Z + z, T_JUNGLE);
                for (int i = 0; i < 5; i++, a += 1.257) for (int k = 1; k <= 4; k++) for (int y = -2; y <= 4 - k; y++) p.put(X + (int) Math.round(StrictMath.cos(a) * (k + .8)), Y + y, Z + (int) Math.round(StrictMath.sin(a) * (k + .8)), T_JUNGLE);
                blob(p, R, X, Y + h + 1, Z, 4.6, 2.6, L_ELDER); for (int i = 0; i < 7; i++, a += 2.4) { int[] e = branch(p, X, Y + (int) (h * .52) + i * (h / 16 + 1), Z, StrictMath.cos(a) * 1.2, StrictMath.sin(a) * 1.2, 4, T_JUNGLE); blob(p, R, e[0], e[1] + 1, e[2], 3.9 - i * .12, 1.8, L_ELDER); } }
            case "shroom" -> { // giant mushroom with a rounded cap
                double h = 5 + R.next() * 9, w = 2.6 + h * .26 + R.next(), th = .7 + h * .045, lx = (R.next() - .5) * 2.4, lz = (R.next() - .5) * 2.4; int a = (int) Math.ceil(w) + 3;
                for (int y = -2; y <= h + w; y++) for (int z = -a; z <= a; z++) for (int x = -a; x <= a; x++) { double f = clamp((y + .5) / h, 0, 1), cx = lx * f * f, cz = lz * f * f, q = Math.hypot(x - cx, z - cz), stem = y + .5 > h + .4 ? -9 : th * (1.25 - .45 * f + .7 * StrictMath.exp(-Math.max(0, y) * .9)) - q; double u = (y + .5 - h) / (w * .62), e = Math.sqrt(q * q / (w * w) + u * u), cap = Math.min((1 - e) * w * .62, y + .5 - h + .9 - q * q / (w * w) * .9), d = Math.max(stem, cap); if (d > -1) p.dens(X + x, Y + y, Z + z, cap > stem ? CAPFLESH : STEMFLESH, d); } }
            case "oak", "autumn", "joak" -> {
                int h = 4 + R.next(3) + (t.t.equals("joak") ? 2 : 0), leaf = t.t.equals("oak") ? L_OAK : t.t.equals("autumn") ? L_AUTUMN : L_JUNGLE; blob(p, R, X, Y + h + 1, Z, 2.6 + R.next() * .7, 2.1, leaf); int n = 2 + R.next(2); double a = R.next() * 6.28;
                for (int i = 0; i < n; i++, a += 6.28 / n + R.next() * .7) { int[] e = branch(p, X, Y + h - 2 + (i & 1), Z, StrictMath.cos(a) * .95, StrictMath.sin(a) * .95, 2, T_OAK); blob(p, R, e[0], e[1] + 1, e[2], 1.9 + R.next() * .6, 1.6, leaf); }
                for (int i = 0; i <= h; i++) p.put(X, Y + i, Z, T_OAK); }
            case "birch" -> { int h = 7 + R.next(3); blob(p, R, X, Y + h - 1, Z, 1.9, 3.1, L_BIRCH); blob(p, R, X + (R.next() < .5 ? 1 : -1), Y + h - 3, Z + (R.next() < .5 ? 1 : -1), 1.6, 1.4, L_BIRCH); for (int i = 0; i <= h; i++) p.put(X, Y + i, Z, T_BIRCH); }
            case "pine" -> {
                int h = 9 + R.next(7), b0 = 2 + R.next(2);
                for (int y = b0; y <= h + 1; y++) { double f = (y - b0) / (double) (h + 1 - b0), saw = Math.floorMod(h - y, 3) / 3.0, r = lerp(3.1, .7, f) * (.62 + .5 * saw); int a = (int) Math.ceil(r); for (int z = -a; z <= a; z++) for (int x = -a; x <= a; x++) if (x * x + z * z < r * r + .3) p.put(X + x, Y + y, Z + z, L_PINE); }
                p.put(X, Y + h + 2, Z, L_PINE); for (int i = 0; i <= h; i++) p.put(X, Y + i, Z, T_PINE); }
            case "cherry" -> {
                int h = 3 + R.next(2); double a = R.next() * 6.28; for (int i = 0; i < 3; i++, a += 2.1 + R.next() * .4) { int[] e = branch(p, X, Y + h - 1, Z, StrictMath.cos(a), StrictMath.sin(a), 2 + (i & 1), T_CHERRY); blob(p, R, e[0], e[1] + 1, e[2], 2.7 + R.next() * .6, 1.5, L_CHERRY); }
                blob(p, R, X, Y + h + 3, Z, 2.8, 1.6, L_CHERRY); for (int i = 0; i <= h + 1; i++) p.put(X, Y + i, Z, T_CHERRY); }
            case "acacia" -> {
                int h = 4 + R.next(2); double a = R.next() * 6.28; for (int i = 0; i <= h; i++) p.put(X, Y + i, Z, T_OAK); int[] e = branch(p, X, Y + h, Z, StrictMath.cos(a), StrictMath.sin(a), 2, T_OAK); blob(p, R, e[0], e[1] + 1, e[2], 3.6, 1.05, L_ACACIA);
                e = branch(p, X, Y + h - 2, Z, -StrictMath.cos(a), -StrictMath.sin(a), 2, T_OAK); blob(p, R, e[0], e[1] + 1, e[2], 2.4, 1, L_ACACIA); }
            case "jungle" -> {
                int h = 13 + R.next(7); blob(p, R, X + .4, Y + h + 1, Z + .4, 4.6, 2.1, L_JUNGLE); double a = R.next() * 6.28; for (int i = 0; i < 3; i++, a += 2.1) { int[] e = branch(p, X, Y + h - 6 + i * 2, Z, StrictMath.cos(a), StrictMath.sin(a), 3, T_JUNGLE); blob(p, R, e[0], e[1] + 1, e[2], 2.7, 1.5, L_JUNGLE); }
                for (int i = -1; i <= h; i++) { p.put(X, Y + i, Z, T_JUNGLE); p.put(X + 1, Y + i, Z, T_JUNGLE); p.put(X, Y + i, Z + 1, T_JUNGLE); p.put(X + 1, Y + i, Z + 1, T_JUNGLE); } }
            case "palm" -> { int h = 6 + R.next(3), x = X, z = Z; double a = R.next() * 6.28, k = 1 + R.next() * 1.6; for (int i = 0; i <= h; i++) { double f = i / (double) h; x = X + (int) Math.round(StrictMath.cos(a) * k * f * f); z = Z + (int) Math.round(StrictMath.sin(a) * k * f * f); p.put(x, Y + i, z, T_PALM); } p.put(x, Y + h + 1, z, PALMTOP); }
            case "cactus" -> { int h = 2 + R.next(3); for (int i = 0; i < h; i++) p.put(X, Y + i, Z, CACTUS); if (h > 2) { int d = R.next() < .5 ? 1 : -1; boolean ax = R.next() < .5; for (int i = 1; i < 3; i++) p.put(ax ? X + d : X, Y + i, ax ? Z : Z + d, CACTUS); } }
        }
    }

    // ------------------------------------------------------------ large features: villages, ruins, ancient trees, crystal spires
    static final class Feature { int x, y, z; double keepClear; final ArrayList<int[]> cells = new ArrayList<>(); /* x,y,z,voxel,density(0 = plain block) */ final ArrayList<int[]> npcs = new ArrayList<>(); /** Soil shaped up to the houses: x, z, base height, distance * 100. */ final HashMap<Long, int[]> soil = new HashMap<>(); final HashSet<Long> foot = new HashSet<>(); int minX = 1 << 30, maxX = -(1 << 30), minZ = 1 << 30, maxZ = -(1 << 30);
        Town town; Dungeon dungeon; Summit summit; Place place; Ruin ruin; Trail trail; /** Voxels laid over the land, or null. */ Dungeon.Vol vol; /** Ground colour and small things that stand on the natural ground: x, y, z, soil (0 keeps it), voxel, voxel above. */ final HashMap<Long, int[]> paint = new HashMap<>(); final HashSet<Long> busy = new HashSet<>();
        void grow(int X, int Z) { minX = Math.min(minX, X); maxX = Math.max(maxX, X); minZ = Math.min(minZ, Z); maxZ = Math.max(maxZ, Z); }
        void paint(int X, int Y, int Z, int soil, int v, int up) { int[] o = paint.get(Settle.key(X, Z)); if (o != null && (soil == PATH && (o[3] == TILTH || o[4] != 0) || soil == 0 && o[3] != 0)) return; paint.put(Settle.key(X, Z), new int[]{X, Y, Z, soil, v, up}); grow(X, Z); }
        void busy(int x0, int z0, int x1, int z1) { for (int z = z0 >> 1; z <= z1 >> 1; z++) for (int x = x0 >> 1; x <= x1 >> 1; x++) busy.add(Settle.key(x, z)); }
        /** Nothing may grow here. */ boolean taken(int X, int Z) { return town != null ? busy.contains(Settle.key(X >> 1, Z >> 1)) : keepClear > 0 && Math.hypot(x - X, z - Z) < keepClear; }
        void stamp(Gen g, Blueprint b, int X, int Y, int Z) { g.stamp(this, b, X, Y, Z, 0); }
        /** The parts every plan has, from Rust: Plan.numbers in build/plan.rs. */ static Feature read(Core.Numbers n, short[] v, byte[] r) {
            Feature f = new Feature(); f.x = n.i(); f.y = n.i(); f.z = n.i(); f.keepClear = n.d(); f.minX = n.i(); f.maxX = n.i(); f.minZ = n.i(); f.maxZ = n.i(); for (int k = n.i(); k > 0; k--) f.cells.add(n.i(5)); for (int k = n.i(); k > 0; k--) f.npcs.add(n.i(Chunk.FOLK)); for (int k = n.i(); k > 0; k--) { int[] c = n.i(4); f.soil.put(Settle.key(c[0], c[1]), c); }
            for (int k = n.i(); k > 0; k--) f.foot.add(Settle.key(n.i(), n.i())); for (int k = n.i(); k > 0; k--) { int[] c = n.i(6); f.paint.put(Settle.key(c[0], c[2]), c); } for (int k = n.i(); k > 0; k--) f.busy.add(Settle.key(n.i(), n.i())); boolean box = n.i() != 0; int[] b = n.i(6); if (box) f.vol = new Dungeon.Vol(b, v, r); return f; }
        void add(int X, int Y, int Z, int v, int d) { if (Y < 2 || Y > H - 3) return; cells.add(new int[]{X, Y, Z, v, d}); minX = Math.min(minX, X); maxX = Math.max(maxX, X); minZ = Math.min(minZ, Z); maxZ = Math.max(maxZ, Z); } }
    static final int[] FC = {900, 170, 210, 240, 900, Dungeon.CELL, Dungeon.CAVES, Summit.CELL, Place.CELL, Lair.CELL, Deepwell.CELL, 820, 1180, 1060, 570, 1060}; // cell size per feature type: 11 and 12 are the dungeons and shelters of realms, 13 its ruined settlements, 14 its trails and 15 the roads to the ruins
    /** The plan of a deep place, by its kind. */ private static int plan(int kind) { return kind < 3 ? 4 + kind : 8 + kind; }
    /** Distance to the nearest river or lake. */ double dry(double x, double z) { return column(x, z, cC).edge; }
    int groundY(double x, double z) { return (int) Math.floor(column(x, z, cC).h - .5); }

    /** Nothing big stands here. */ boolean clear(double x, double z, double rad) { return featuresNear(x, z, rad, false).isEmpty() && doorsNear(x, z, rad + 20).isEmpty(); }
    List<Feature> featuresNear(double x, double z, double rad, boolean deep) { if(S.bare) return new ArrayList<>();
        ArrayList<Feature> out = null;
        if (deep) for (Dungeon.Site s : deepNear(x, z, rad + deepReach())) { Feature f = deepFeature(s); if (f != null && x + rad >= f.minX && x - rad <= f.maxX && z + rad >= f.minZ && z - rad <= f.maxZ) { if (out == null) out = new ArrayList<>(2); out.add(f); } }
        for (int t = 0; t < (S.realms ? 14 : 11); t = t == 3 ? 7 : t == 10 ? 13 : t + 1) { int C = t==0?spacing():FC[t]; double q = rad + (t == 13 ? Ruin.REACH : t == 10 ? Deepwell.FAR : t == 0 ? townReach() : t >= 8 ? 36 : t == 7 ? 26 : 20); for (int i = (int) Math.floor((x - q) / C); i <= Math.floor((x + q) / C); i++) for (int j = (int) Math.floor((z - q) / C); j <= Math.floor((z + q) / C); j++) { if (t == 0) { Town.Site s = site(i, j); if (s == null || Math.hypot(Math.max(0, Math.abs(s.x - x) - rad), Math.max(0, Math.abs(s.z - z) - rad)) > s.radius + 34) continue; } Feature f = feature(t, i, j); if (f != null && x + rad >= f.minX && x - rad <= f.maxX && z + rad >= f.minZ && z - rad <= f.maxZ) { if (out == null) out = new ArrayList<>(2); out.add(f); } } }
        return out == null ? List.of() : out;
    }
    /** What stands in a cell, planned by Rust where it can be. */
    Feature made(int t, int gx, int gz) {
        Core.Plan p = Core.on ? Core.plan(S, t, gx, gz) : null; if (p == null) return S.realms ? null : buildFeature(t, gx, gz); if (p == Core.Plan.NONE) return null; Feature f = Feature.read(p.n(), p.v(), p.r());
        switch (t) { case 0 -> new Town(this, site(gx, gz), f, p.n()); case 4, 5, 6 -> new Dungeon(this, deep(t - 4, gx, gz), f, p.n()); case 11, 12 -> new Dungeon(this, deep(t - 8, gx, gz), f, p.n()); case 13 -> f.ruin = new Ruin(p.n()); case 14, 15 -> f.trail = new Trail(p.n()); case 7 -> new Summit(this, f, p.n()); case 8, 9, 10 -> new Place(this, f, p.n()); default -> { } } return f;
    }
    /** Plans a landmark once, however many threads ask for it at the same time. */
    Feature feature(int t, int gx, int gz) {
        long k=Chunk.key(gx*16+t,gz);
        for(;;) {
            Object value=S.feats.get(k);
            if(value==NONE_) return null;
            if(value instanceof java.lang.ref.WeakReference<?> ref) {
                if(ref.get() instanceof Feature plan) return plan;
                S.feats.remove(k,ref);
                continue;
            }
            if(value==null) {
                var pending=new java.util.concurrent.FutureTask<Feature>(() -> new Gen(S,true).made(t,gx,gz));
                if(S.feats.putIfAbsent(k,pending)!=null) continue;
                pending.run();
                value=pending;
            }
            try {
                Feature result=(Feature)((java.util.concurrent.FutureTask<?>)value).get();
                if(result==null) S.feats.replace(k,value,NONE_);
                else if(S.ecology && S.feats.replace(k,value,new java.lang.ref.WeakReference<>(result)))
                    S.remember(result);
                if(S.ecology && S.feats.size()>8192 && (S.feats.size()&1023)==0)
                    S.feats.values().removeIf(v->v==NONE_ || v instanceof java.lang.ref.WeakReference<?> r && r.refersTo(null));
                return result;
            } catch(InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new IllegalStateException(e);
            } catch(java.util.concurrent.ExecutionException e) {
                throw new IllegalStateException("landmark "+t+" "+gx+" "+gz,e.getCause());
            }
        }
    }
    /** The dungeon site of a cell, or null: kind 0 is the lair of that cell's town, 1 a place nobody lives near, 2 one that is entered from a cave, 3 and 4 a dungeon and a shelter of realms. */
    public Dungeon.Site deep(int kind, int gx, int gz) { long k = Chunk.key(gx * 8 + kind, gz); Object o = S.deeps.get(k); if (o == null) { Gen g = new Gen(S, true); Dungeon.Site s; Core.Numbers q = Core.on ? Core.site(S, kind < 3 ? kind : kind + 2, gx, gz) : null; if (q != null) s = q == Core.Numbers.NONE ? null : Dungeon.read(q, kind == 2, kind == 0 ? site(gx, gz) : null); else if (S.realms) s = null; else if (kind == 0) { Town.Site t = site(gx, gz); s = t == null ? null : Dungeon.lair(g, t, gx, gz); } else s = kind == 1 ? Dungeon.wild(g, gx, gz) : Dungeon.cave(g, gx, gz); if (s != null) s.cell = new int[]{plan(kind), gx, gz};
            // Publish only after the cell key used by deepFeature has been assigned.
            S.deeps.put(k, o = s == null ? NONE_ : s); } return o == NONE_ ? null : (Dungeon.Site) o; }
    /** How far a dungeon may reach from its door in this kind of world. */ int deepReach() { return S.realms ? Dungeon.DEPTH : Dungeon.REACH; }
    /** Dungeons whose entrance lies within rad. */
    public List<Dungeon.Site> deepNear(double x, double z, double rad) { return deepNear(x, z, rad, 3); }
    /** The same, but only those with a door under the open sky. */ List<Dungeon.Site> doorsNear(double x, double z, double rad) { return deepNear(x, z, rad, 2); }
    private static final int[][] KINDS = {{0, 1}, {0, 1, 2}, {0, 1, 3, 4}, {0, 1, 2, 3, 4}};
    /** Signposts within rad. */ public List<Trail.Post> postsNear(double x, double z, double rad) { ArrayList<Trail.Post> l = new ArrayList<>(2); if (!S.realms) return l; for (int t = 14; t < 16; t++) { int C = FC[t], a = (int) Math.floor(x / C), b = (int) Math.floor(z / C); for (int i = a - Trail.BACK; i <= a + Trail.ON; i++) for (int j = b - Trail.BACK; j <= b + Trail.ON; j++) { Feature f = feature(t, i, j); if (f != null) for (Trail.Post p : f.trail.posts) if (Math.hypot(p.x() - x, p.z() - z) < rad) l.add(p); } } return l; }
    /** Ruined settlements within rad. */ public List<Ruin> ruinsNear(double x, double z, double rad) { ArrayList<Ruin> l = new ArrayList<>(1); if (!S.realms) return l; int C = FC[13]; for (int i = (int) Math.floor((x - rad) / C); i <= Math.floor((x + rad) / C); i++) for (int j = (int) Math.floor((z - rad) / C); j <= Math.floor((z + rad) / C); j++) { Feature f = feature(13, i, j); if (f != null && Math.hypot(f.x - x, f.z - z) < rad) l.add(f.ruin); } return l; }
    private List<Dungeon.Site> deepNear(double x, double z, double rad, int kinds) { ArrayList<Dungeon.Site> l = new ArrayList<>(2); for (int k : KINDS[(S.realms ? 2 : 0) + (kinds == 3 ? 1 : 0)]) { int C = k==0?spacing():FC[plan(k)]; double q = rad + (k == 0 ? 360 : 0); for (int i = (int) Math.floor((x - q) / C); i <= Math.floor((x + q) / C); i++) for (int j = (int) Math.floor((z - q) / C); j <= Math.floor((z + q) / C); j++) { Dungeon.Site s = deep(k, i, j); if (s != null && Math.hypot(s.x - x, s.z - z) < rad) l.add(s); } } return l; }
    private Feature deepFeature(Dungeon.Site s) { return feature(s.cell[0], s.cell[1], s.cell[2]); }
    /** The full plan of a dungeon; the first call works it out. */ public Dungeon dungeon(Dungeon.Site s) { Feature f = deepFeature(s); return f == null ? null : f.dungeon; }
    /** The village of a grid cell, or null. Quick: only the place and the name are worked out. */
    public Town.Site site(int gx, int gz) { long k = Chunk.key(gx, gz); Object o = S.sites.get(k); if (o == null) { Core.Numbers q = Core.on ? Core.site(S, 3, gx, gz) : null; Town.Site s = q == null ? S.realms ? null : Town.place(new Gen(S, true), gx, gz) : q == Core.Numbers.NONE ? null : Town.read(this, q); S.sites.put(k, o = s == null ? NONE_ : s); } return o == NONE_ ? null : (Town.Site) o; }
    /** The village around a place, or null. */
    public Town townAt(double x, double z, double margin) { for (int i = (int) Math.floor((x - townReach()) / spacing()); i <= Math.floor((x + townReach()) / spacing()); i++) for (int j = (int) Math.floor((z - townReach()) / spacing()); j <= Math.floor((z + townReach()) / spacing()); j++) { Town.Site s = site(i, j); if (s != null && Math.hypot(s.x - x, s.z - z) < s.radius + margin) { Feature f = feature(0, i, j); if (f != null) return f.town; } } return null; }
    /** Buildings that stand alone in the land, within rad. */
    public List<Place> placesNear(double x, double z, double rad) { return placesNear(8, x, z, rad); }
    /** Homes of great creatures within rad. */ public List<Place> lairsNear(double x, double z, double rad) { return placesNear(9, x, z, rad); }
    /** Both. */ public List<Place> standing(double x, double z, double rad) { List<Place> l = placesNear(8, x, z, rad); l.addAll(placesNear(9, x, z, rad)); return l; }
    /** Villages of the lizard folk whose cavern or arch lies within rad. */ public List<Place> wellsNear(double x, double z, double rad) { ArrayList<Place> l = new ArrayList<>(1); int C = FC[10]; double q = rad + Deepwell.FAR; for (int i = (int) Math.floor((x - q) / C); i <= Math.floor((x + q) / C); i++) for (int j = (int) Math.floor((z - q) / C); j <= Math.floor((z + q) / C); j++) { Feature f = feature(10, i, j); if (f != null && (Math.hypot(f.x - x, f.z - z) < rad || Math.hypot(f.place.site.x - x, f.place.site.z - z) < rad)) l.add(f.place); } return l; }
    /** The one this point lies in, or null. */ public Place wellAt(double x, double y, double z) { for (Place p : wellsNear(x, z, 40)) if (p.deep(x, y, z)) return p; return null; }
    private List<Place> placesNear(int t, double x, double z, double rad) { ArrayList<Place> l = new ArrayList<>(2); int C = t==0?spacing():FC[t]; for (int i = (int) Math.floor((x - rad) / C); i <= Math.floor((x + rad) / C); i++) for (int j = (int) Math.floor((z - rad) / C); j <= Math.floor((z + rad) / C); j++) { Feature f = feature(t, i, j); if (f != null && Math.hypot(f.x - x, f.z - z) < rad) l.add(f.place); } return l; }
    /** Summits with something on top, by their place, within rad. */
    public List<Summit> summitsNear(double x, double z, double rad) { ArrayList<Summit> l = new ArrayList<>(2); int C = FC[7]; for (int i = (int) Math.floor((x - rad) / C); i <= Math.floor((x + rad) / C); i++) for (int j = (int) Math.floor((z - rad) / C); j <= Math.floor((z + rad) / C); j++) { Feature f = feature(7, i, j); if (f != null && Math.hypot(f.x - x, f.z - z) < rad) l.add(f.summit); } return l; }
    boolean nearSite(double x, double z, double margin) { for (int i = (int) Math.floor((x - townReach() - 10) / spacing()); i <= Math.floor((x + townReach() + 10) / spacing()); i++) for (int j = (int) Math.floor((z - townReach() - 10) / spacing()); j <= Math.floor((z + townReach() + 10) / spacing()); j++) { Town.Site s = site(i, j); if (s != null && Math.hypot(s.x - x, s.z - z) < s.radius + margin) return true; } return false; }

    /** May a landmark stand here? */ private boolean vacant(int x, int z) { return !nearSite(x, z, 24) && doorsNear(x, z, 34).isEmpty() && standing(x, z, 46).isEmpty() && wellsNear(x, z, 30).isEmpty(); }
    /** build/ in Rust does the same: change both. */
    Feature buildFeature(int t, int gx, int gz) {
        if (t == 0) { Town.Site q = site(gx, gz); if (q == null) return null; Feature f = new Feature(); new Town(this, q, f); return f; }
        if (t == 7) { Summit.Site q = Summit.find(this, gx, gz); if (q == null) return null; Feature f = new Feature(); new Summit(this, q, f); return f; }
        if (t == 8) { Place.Site q = Place.find(this, gx, gz); if (q == null) return null; Feature f = new Feature(); new Place(this, q, f); return f; }
        if (t == 10) { Place.Site q = Deepwell.find(this, gx, gz); if (q == null) return null; Feature f = new Feature(); new Place(this, q, f); return f; }
        if (t == 9) { Place.Site q = Lair.find(this, gx, gz); if (q == null) return null; Feature f = new Feature(); new Place(this, q, f); return f; }
        if (t > 3) { Dungeon.Site q = deep(t - 4, gx, gz); if (q == null) return null; Feature f = new Feature(); new Dungeon(this, q, f); return f; }
        int C = t==0?spacing():FC[t]; Col c = new Col(); Rng R = new Rng((int) (long) (N.hash(gx, gz, 700 + t) * 4e9));
        for (int tr = 0; tr < 3; tr++) {
            int x = (int) Math.floor((gx + .12 + .76 * R.next()) * C), z = (int) Math.floor((gz + .12 + .76 * R.next()) * C); column(x, z, c); if (c.h < SEA + 3 || c.edge < 12 || !vacant(x, z)) continue; double h = c.h; int bio = c.bio; double mm = c.mm, wd = c.wd;
            boolean ch = false; for (double[] q : chasmsNear(x, z, 70)) if (Math.hypot(q[0] - x, q[1] - z) < q[2] + 22) ch = true; if (ch) continue;
            double rg = 0; int q = 5; for (int i = 0; i < 8; i++) { double a = i * .7854; double hh = column(x + StrictMath.cos(a) * q, z + StrictMath.sin(a) * q, c).h; if (hh < SEA + 1.5) rg = 99; rg = Math.max(rg, Math.abs(hh - h)); }
            Feature f = new Feature(); f.x = x; f.y = (int) Math.floor(h - .5); f.z = z;
            if (t == 1) { if (rg > 3.5 || mm > .5 || R.next() > S.style.ruins) continue; ruin(f, R, wd > .4); return f; }
            if (t == 2) { if (rg > 3.5 || mm > .1 || !(bio == 1 || bio == 3 || bio == 6 || (bio == 0 || bio == ELDER || bio == FIELDS) && R.next() < S.style.giants)) continue; ancient(f, R, bio); return f; }
            if (rg > 6 || !(bio == 2 || bio == 7 || bio == 8 || mm > .2 || R.next() < .25 + S.style.spires)) continue; spire(f, R); return f;
        }
        return null;
    }
    void stamp(Feature f, Blueprint b, int x, int y, int z, int turns) {
        b = b.rotated(turns); if (S.wilds) Dressing.dress(this, f, b, x, z); HashMap<Long, Integer> low = new HashMap<>(); HashSet<Long> foot = new HashSet<>();
        for (int[] c : b.cells) { f.add(x + c[0], y + c[1], z + c[2], c[3], 0); if (c[3] != AIR && !Props.hangs(c[3] & 255) && KIND[c[3] & 255] != K_PLANT) low.merge(Settle.key(x + c[0], z + c[2]), c[1], Math::min); }
        for (var e : low.entrySet()) if (e.getValue() <= 0) foot.add(e.getKey()); f.foot.addAll(foot);
        for (long k : foot) {
            int cx = (int) (k >> 32), cz = (int) k, bottom = y + low.get(k); double deep = 1e9;
            for (int dz = -1; dz <= 1; dz++) for (int dx = -1; dx <= 1; dx++) { double h = column(cx + dx + .5, cz + dz + .5, cC).h; deep = Math.min(deep, foot.contains(Settle.key(cx + dx, cz + dz)) ? dx == 0 && dz == 0 ? h : 1e9 : Settle.target(h, y, dx != 0 && dz != 0 ? .7 : .5, Settle.Reach.HOUSE)); }
            for (int yy = bottom - 1; yy + 1 > deep - .6 && yy > y - 12; yy--) f.add(cx, yy, cz, COBBLE, 0);
            for (int dz = -6; dz <= 6; dz++) for (int dx = -6; dx <= 6; dx++) { long q = Settle.key(cx + dx, cz + dz); if (foot.contains(q)) continue; int d = (int) (100 * Math.hypot(Math.max(0, Math.abs(dx) - .5), Math.max(0, Math.abs(dz) - .5))); int[] o = f.soil.get(q); if (o == null || d < o[3]) { f.soil.put(q, new int[]{cx + dx, cz + dz, y, d}); f.minX = Math.min(f.minX, cx + dx); f.maxX = Math.max(f.maxX, cx + dx); f.minZ = Math.min(f.minZ, cz + dz); f.maxZ = Math.max(f.maxZ, cz + dz); } }
        }
    }
    private void ruin(Feature f, Rng R, boolean desert) {
        f.keepClear = 9; int br = desert ? BR_SAND : R.next() < .5 ? BR_MOSSY : MARBLE, k = R.next(3), y0 = f.y + 1;
        if (k == 0) { // broken ring of pillars around a rune
            int n = 8; for (int i = 0; i < n; i++) { int x = f.x + (int) Math.round(StrictMath.cos(i * 6.2832 / n) * 6.4), z = f.z + (int) Math.round(StrictMath.sin(i * 6.2832 / n) * 6.4), g = groundY(x + .5, z + .5), h = 2 + R.next(5); f.add(x, g, z, br, 0); for (int y = 1; y <= h; y++) f.add(x, g + y, z, Blueprint.sh(br, S_PILLAR), 0); if (h > 4) f.add(x, g + h + 1, z, br, 0); }
            for (int z = -2; z <= 2; z++) for (int x = -2; x <= 2; x++) { f.add(f.x + x, y0 - 1, f.z + z, Math.abs(x) + Math.abs(z) < 2 ? RUNESTONE : br, 0); f.add(f.x + x, y0 - 2, f.z + z, br, 0); }
            f.add(f.x, y0, f.z, CHEST, 0); f.add(f.x, y0 + 0, f.z + 1, MOONBLOOM, 0);
        } else if (k == 1) { // great arch
            boolean ax = R.next() < .5; for (int i = -5; i <= 5; i++) for (int y = 0; y < 12; y++) for (int w = 0; w < 2; w++) { double d = Math.hypot(i, Math.max(0, y - 5)); if (d < 3.7 || d > 5.7 || R.next() < .1 + (i > 2 && y > 6 ? .55 : 0)) continue; f.add(ax ? f.x + i : f.x + w, y0 + y - 1, ax ? f.z + w : f.z + i, y == 10 || (Math.abs(i) == 5 && y == 5) ? RUNESTONE : br, 0); }
            f.add(f.x + 1, y0, f.z + 1, MOONBLOOM, 0);
        } else { // ruined tower
            for (int y = 0; y < 11; y++) for (int z = -3; z <= 3; z++) for (int x = -3; x <= 3; x++) { int d = x * x + z * z; if (d >= 12 || d < 7 || z == 3 && Math.abs(x) < 1 && y < 3) continue; double top = 5 + 5 * N.n2(x * .4 + f.x, z * .4) + 2; if (y < top && R.next() > .08) f.add(f.x + x, y0 - 1 + y, f.z + z, y == 4 && (x + z & 3) == 0 ? RUNESTONE : br, 0); }
            f.add(f.x, y0, f.z, CHEST, 0); f.add(f.x + 1, y0, f.z, GLOWCAP, 0);
        }
    }
    private void ancient(Feature f, Rng R, int bio) {
        f.keepClear = 12; int h = 24 + R.next(12); double lean = R.next() * 6.28, rr = 2.3 + R.next(); int base = f.y;
        for (int y = -4; y <= h; y++) { // smooth trunk with flared roots
            double t = Math.max(0, y) / (double) h, cx = f.x + .5 + StrictMath.cos(lean) * t * t * 4, cz = f.z + .5 + StrictMath.sin(lean) * t * t * 4; int q = 8;
            for (int z = -q; z <= q; z++) for (int x = -q; x <= q; x++) { double px = f.x + x + .5 - cx, pz = f.z + z + .5 - cz, a = Math.atan2(pz, px), r = rr * (1 - t * .5) + StrictMath.exp(-Math.max(0, y + 1) * .42) * (2.4 + 1.9 * StrictMath.cos(a * 5 + lean)), d = r - Math.hypot(px, pz); if (d > -1) f.add(f.x + x, base + y, f.z + z, ANCIENTWOOD, (int) Math.round(clamp(d, -.99, 1) * 127) | 1); }
        }
        int ex = f.x + (int) Math.round(StrictMath.cos(lean) * 4), ez = f.z + (int) Math.round(StrictMath.sin(lean) * 4), leaf = bio == 3 ? L_CHERRY : L_ANCIENT; Put p = (x, y, z, v) -> f.add(x, y, z, v, 0);
        blob(p, R, ex, base + h + 2, ez, 7.2, 3.4, leaf); int n = 6; double a = R.next() * 6;
        for (int i = 0; i < n; i++, a += 6.283 / n) { int by = base + h - 9 + R.next(7), len = 6 + R.next(3); int px = f.x, pz = f.z, py = by; double tt = (by - base) / (double) h; double ox = f.x + StrictMath.cos(lean) * tt * tt * 4, oz = f.z + StrictMath.sin(lean) * tt * tt * 4; for (int k = 1; k <= len; k++) { px = (int) Math.round(ox + StrictMath.cos(a) * k); pz = (int) Math.round(oz + StrictMath.sin(a) * k); py = by + k * 2 / 3; if (k > 1) f.add(px, py, pz, T_JUNGLE, 0); } blob(p, R, px, py + 1, pz, 4.4, 2.2, leaf); for (int g = 0; g < 2; g++) f.add(px + R.next(5) - 2, py - 2, pz + R.next(5) - 2, GLOWFRUIT, 0); }
    }
    private void spire(Feature f, Rng R) {
        f.keepClear = 8; int id = R.next() < .5 ? CRYSTAL_CYAN : CRYSTAL_PINK, n = 5 + R.next(4);
        for (int i = 0; i < n; i++) {
            double a = i == 0 ? 0 : R.next() * 6.283, tilt = i == 0 ? .1 : .3 + R.next() * .45, len = i == 0 ? 13 + R.next() * 8 : 4 + R.next() * 6, rad = i == 0 ? 2 + R.next() * .7 : .9 + R.next() * .7, dx = StrictMath.cos(a) * StrictMath.sin(tilt), dy = StrictMath.cos(tilt), dz = StrictMath.sin(a) * StrictMath.sin(tilt), ox = f.x + .5 + StrictMath.cos(a) * (i == 0 ? 0 : 2.4), oz = f.z + .5 + StrictMath.sin(a) * (i == 0 ? 0 : 2.4), oy = f.y - 1; int e = (int) Math.ceil(len * StrictMath.sin(tilt) + rad + 2);
            for (int y = -2; y <= len + 2; y++) for (int z = -e; z <= e; z++) for (int x = -e; x <= e; x++) {
                double px = f.x + x + .5 - ox, py = f.y + y + .5 - oy, pz = f.z + z + .5 - oz, t = px * dx + py * dy + pz * dz, qx = px - dx * t, qy = py - dy * t, qz = pz - dz * t; double ang = Math.atan2(qz, qx), r = Math.sqrt(qx * qx + qy * qy + qz * qz), hex = StrictMath.cos(((ang % 1.0472) + 1.0472) % 1.0472 - .5236);
                double d = Math.min(rad * Math.min(1, (len - t) / (len * .38)) - r * hex, t + 3) * .9; if (d > -1) f.add(f.x + x, f.y + y, f.z + z, id, (int) Math.round(clamp(d, -.99, 1) * 127) | 1);
            }
        }
    }

    // ------------------------------------------------------------ chunk generation
    private static final int LN = CS / 4 + 1, LY = H / 4 + 2;
    private final double[][] lat = new double[4][];
    private Core.Filler filler;
    public void generate(Chunk ck) {
        if (Core.on) { if (filler == null) filler = new Core.Filler(); if (filler.fill(S, ck)) { ck.state = Chunk.READY; return; } }
        inJava(ck);
    }
    /** chunk.rs does the same: change both. */
    /** The same without Rust. */ void inJava(Chunk ck) { inJava(ck, featuresNear(ck.cx * CS + CS / 2.0, ck.cz * CS + CS / 2.0, CS / 2.0 + 1, true)); }
    private void inJava(Chunk ck, List<Feature> built) {
        if (lat[0] == null) for (int i = 0; i < 4; i++) lat[i] = new double[LN * LN * LY];
        short[] T = ck.T; byte[] D = ck.D; Arrays.fill(D, (byte) -127); int X0 = ck.cx * CS, Z0 = ck.cz * CS, W = CS + 2; double mh = 0; Noise N = this.N;
        double[] at = places(W * W); for (int j = 0; j < W; j++) for (int i = 0; i < W; i++) { int k = (i + j * W) * 2; at[k] = X0 + i - 1 + .5; at[k + 1] = Z0 + j - 1 + .5; } columns(W * W, cols, true);
        List<Isles.Isle> isl = isles.near(X0 + CS / 2.0, Z0 + CS / 2.0, CS); for (Isles.Isle s : isl) if (s.brook && s.poolR > 0) for (int j = 0; j < W; j++) for (int i = 0; i < W; i++) isles.pool(s, X0 + i - .5, Z0 + j - .5, cols[i + j * W]);
        double[] star = craters.near(X0 + CS / 2.0, Z0 + CS / 2.0, CS * .75); if (star != null) for (int j = 0; j < W; j++) for (int i = 0; i < W; i++) craters.shape(star, X0 + i - .5, Z0 + j - .5, cols[i + j * W]);
        boolean[] bank = null; /* where two waters of different height would touch, the higher one gets a bank */
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int k = x + 1 + (z + 1) * W; Col o = cols[k]; if (o.wl < SEA || o.fall > 0) continue; for (int q = 0; q < 4; q++) { Col n = cols[k + (q == 0 ? 1 : q == 1 ? -1 : q == 2 ? W : -W)]; if (n.wl >= 0 && n.fall == 0 && o.wl - n.wl > .85) { if (bank == null) bank = new boolean[W * W]; bank[k] = true; } } }
        if (bank != null) for (int k = 0; k < bank.length; k++) if (bank[k]) { Col o = cols[k]; o.h = o.wl + .35; o.wl = -1; o.fx = o.fz = o.foam = 0; o.edge = .5; }
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int k = x + 1 + (z + 1) * W; Col o = cols[k]; if (o.wl >= 0) continue; for (int q = 0; q < 4; q++) { Col n = cols[k + (q == 0 ? 1 : q == 1 ? -1 : q == 2 ? W : -W)]; if (n.wl < 0 || n.fall != 0) continue; o.edge = Math.min(o.edge, 1); /* banks stay free of crags and caves */ if (o.h < n.wl + .06) o.h = o.h < n.wl - .05 ? n.wl + .3 : n.wl + .08; if (CUBIC) o.h = Math.max(o.h, Math.ceil(n.wl) - .45); } }
        int[] hold = CUBIC ? new int[CS * CS] : null; /* up to here a column has to hold the water next to it, so no cave may open there */
        if (CUBIC) { for (Col o : cols) if (o.wl >= 0 && o.fall == 0) o.h = Math.min(o.h, Math.ceil(o.wl) - .55); /* at least one block of water */
            for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) for (int q = 0; q < 4; q++) { Col n = cols[x + 1 + (z + 1) * W + (q == 0 ? 1 : q == 1 ? -1 : q == 2 ? W : -W)]; if (n.wl >= SEA && n.fall == 0) hold[x + z * CS] = Math.max(hold[x + z * CS], (int) Math.ceil(n.wl)); } }
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int k = x + 1 + (z + 1) * W; Col o = cols[k]; o.sx = (cols[k + 1].h - cols[k - 1].h) * .5; o.sz = (cols[k + W].h - cols[k - W].h) * .5; o.s = Math.sqrt(o.sx * o.sx + o.sz * o.sz); o.A = (o.mm * 5.5 + clamp(o.s - .7, 0, 1.2) * 4) * ss(2, 16, o.edge); mh = Math.max(Math.max(mh, o.h + o.A), Math.max(o.wl, o.fall)); }
        List<double[]> chs = chasmsNear(X0 + CS / 2.0, Z0 + CS / 2.0, 92);
        int yG = Math.min(H - 6, Math.max(SEA + 1, (int) Math.ceil(mh + 2))), ny = Math.min(LY, (yG >> 2) + 3), yTop = yG; for (Isles.Isle s : isl) yTop = Math.max(yTop, Math.min(H - 6, s.hi)); Isles.Isle[] of = new Isles.Isle[H]; double[] upA = new double[H], inA = new double[H];
        boolean rust = Core.on; double[] rc = rust ? new double[6] : null, rch = rust ? new double[chs.size() * 3] : null; if (rust) { for (int i = 0; i < chs.size(); i++) System.arraycopy(chs.get(i), 0, rch, i * 3, 3); Core.lattice(N, X0, Z0, ny, lat); }
        else for (int lz = 0; lz < LN; lz++) for (int lx = 0; lx < LN; lx++) { double x = X0 + lx * 4, z = Z0 + lz * 4; int b = (lx + lz * LN) * LY; for (int k = 0; k < ny; k++) { double y = k * 4; lat[0][b + k] = y > SEA - 24 ? over(x, y, z) : 0; lat[1][b + k] = N.n3(x * .0155, y * .023, z * .0155); lat[2][b + k] = N.n3(x * .0155 + 200, y * .023, z * .0155); lat[3][b + k] = N.n3(x * .011, y * .019, z * .011 + 90) * .75 + N.n3(x * .03, y * .038, z * .03) * .3; } }
        double[] raw = new double[H + 2]; byte[] ext = new byte[H + 2]; boolean[] sky = new boolean[H + 2]; double[][] F = new double[4][LY]; int[] walls = new int[8192]; int wn = 0;
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) {
            Col o = cols[x + 1 + (z + 1) * W]; int wx = X0 + x, wz = Z0 + z, ci = x + z * CS, base = ci * H; double px = wx + .5, pz = wz + .5;
            ck.tint[ci * 3] = (byte) (int) o.r; ck.tint[ci * 3 + 1] = (byte) (int) o.g; ck.tint[ci * 3 + 2] = (byte) (int) o.b; ck.bio[ci] = (byte) (o.mm > .45 ? 9 : (o.land < .5 || (o.h < SEA + 2 && o.land < .97)) ? 10 : o.bio);
            double u = ((x & 3) + .5) / 4, v = ((z & 3) + .5) / 4, w0 = (1 - u) * (1 - v), w1 = u * (1 - v), w2 = (1 - u) * v, w3 = u * v; int b0 = ((x >> 2) + (z >> 2) * LN) * LY, b1 = b0 + LY, b2 = b0 + LN * LY, b3 = b2 + LY;
            if (!rust) for (int q = 0; q < 4; q++) { double[] A = lat[q], f = F[q]; for (int k = 0; k < ny; k++) f[k] = A[b0 + k] * w0 + A[b1 + k] * w1 + A[b2 + k] * w2 + A[b3 + k] * w3; }
            double inv = o.edge <= 1 ? 1 : 1 / Math.sqrt(1 + Math.min(36, o.s * o.s)), rough = Math.min(1, clamp(o.s - .60, 0, 1) * 1.3 + o.mm * .25 * ss(.35, .7, o.s)) * ss(1.5, 7, o.edge); Arrays.fill(raw, -5); Arrays.fill(ext, (byte) 1); Arrays.fill(sky, false); boolean open = o.edge > 9 && caveAtt(o, wx, wz, o.h) == 1, tight = o.edge < 9 || o.h < SEA + 5, inH = false; for (double[] c : chs) if (Math.hypot(c[0] - wx, c[1] - wz) < 44) inH = true; o.hollow=inH; double heart = ss(.25, .5, o.mm), halls = halls(px, pz);
            if (rust) { rc[0] = o.h; rc[1] = o.A; rc[2] = inv; rc[3] = rough; rc[4] = heart; rc[5] = halls; Core.column(N, lat, rc, rch, chs.size(), wx, wz, ny, yG, (open ? 1 : 0) | (tight ? 2 : 0), hold == null ? -1 : hold[ci], raw, ext); }
            else for (int y = 0; y <= yG; y++) {
                double yc = y + .5, t = ((y & 3) + .5) / 4; int k = y >> 2; double d = (o.h - yc + o.A * (F[0][k] + (F[0][k + 1] - F[0][k]) * t)) * inv;
                if (rough > .05 && d > -3 && d < 3) d += crag(wx, yc, wz) * rough; ext[y] = (byte) (d <= 0 ? 1 : 0);
                if (d > 0) { double dep = o.h - yc, att = open ? 1 : tight ? ss(7, 17, dep) : ss(3, 12, dep); d = Math.min(d, caveCombine(F[1][k] + (F[1][k + 1] - F[1][k]) * t, F[2][k] + (F[2][k + 1] - F[2][k]) * t, F[3][k] + (F[3][k + 1] - F[3][k]) * t, yc, dep, att, heart, halls)); }
                for (double[] c : chs) d = Math.min(d, chasmD(px, yc, pz, c)); if (y < 3 || hold != null && y < hold[ci] && y >= hold[ci] - 4 && yc < o.h) d = Math.max(d, 1); raw[y] = d;
            }
            for (Isles.Isle s : isl) { if (isles.column(s, px, pz, true) == 0) continue; for (int y = Math.max(3, s.lo); y <= Math.min(yTop, s.hi); y++) { double d = isles.at(s, px, y + .5, pz, true); if (d > raw[y]) { raw[y] = d; if (d > 0) { sky[y] = true; ext[y] = 0; of[y] = s; upA[y] = isles.topAt - y - .5; inA[y] = isles.deepAt; } } } }
            int wet = o.wl < 0 ? 0 : (int) Math.ceil(Math.max(o.wl, o.fall - .3)); ck.water(ci, o);
            int depth = 99, cv = STONE; boolean topDone = false; double nS = N.n2(wx * .05, wz * .05);
            for (int y = yTop; y >= 0; y--) {
                int i = base + y; double d = raw[y];
                if (d <= 0) {
                    D[i] = (byte) Math.min(-1, Math.round(clamp(d, -1, 1) * 127));
                    if (ext[y] != 0 && y < wet) T[i] = WATER; else if (ext[y] != 0 && y < SEA) { if (y == SEA - 1 && seaIce(o,px,pz)) { T[i] = ICE; D[i] = 60; } else T[i] = WATER; } else if (ext[y] == 0 && y <= 13 && y <= yG) T[i] = (short) (N.n2(wx * .006 + 40, wz * .006) > .05 ? LAVA : WATER);
                    depth = -1; continue;
                }
                D[i] = (byte) Math.max(1, Math.round(clamp(d, -1, 1) * 127)); depth = depth == 99 ? 0 : depth + 1; if (y < 2) { T[i] = BEDROCK; continue; }
                double nyv = clamp((raw[y - 1] - raw[y + 1]) * .5, 0, 1); int id;
                if (sky[y]) { T[i] = (short) isles.rock(of[y], wx, y, wz, depth, nyv, upA[y], inA[y]); if (depth == 0 && !topDone) { topDone = true; mapPix(ck, ci, new int[]{(int) o.r, (int) o.g, (int) o.b}, 1.15); } continue; }
                boolean near = o.h - y < 7 + o.A * 1.2 && !(inH && y < 92);
                if (depth == 0) {
                    if (near) cv = cover(o, nyv, y + .5, wx, wz);
                    else { double m = N.n3(wx * .045, y * .05, wz * .045); cv = y < 56 + nS * 10 ? SLATE : STONE; if (nyv > .55 && m > (inH ? -.05 : .32)) cv = MOSS; if (o.wd > .4 && y > 86) cv = REDROCK; if (wn < walls.length) walls[wn++] = i; }
                    T[i] = (short) cv; if (!topDone) { topDone = true; boolean uw = y < SEA - 1; if (uw) { double k = 1 - (SEA - y) * .022; mapPix(ck, ci, new int[]{58, 150, 178}, k); } else mapPix(ck, ci, cv == GRASS ? new int[]{(int) o.r, (int) o.g, (int) o.b} : MAT[cv], clamp(1 - (o.sx + o.sz) * .16, .55, 1.3) * (.74 + y / 480.0)); }
                } else {
                    id = y < 54 + nS * 10 ? SLATE : STONE; if(S.ecology && near && depth<=6) id=Ecology.layer(o,cv,y,depth,nS); else if (near && depth <= 3) id = cv == GRASS ? (o.s > .8 ? STONE : DIRT) : cv == SNOW ? (depth == 1 ? SNOW : o.s > .7 || o.mm > .3 ? STONE : DIRT) : cv; else if (o.wd > .4 && y > 86) id = REDROCK; T[i] = (short) id; if (raw[y - 1] <= 0 && !near && wn < walls.length) walls[wn++] = i;
                }
            }
        }
        Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5) * 4294967296.0));
        vein(T, R, 50, COAL, 44, 380, 1.3); vein(T, R, 34, COPPER, 32, 260, 1.2); vein(T, R, 36, IRON, 10, 280, 1.1); vein(T, R, 15, GOLD, 6, 86, 1); vein(T, R, 7, AMBER, 44, 210, .9); vein(T, R, 6, RUBY, 6, 74, .9); vein(T, R, 6, SAPPHIRE, 6, 74, .9); vein(T, R, 7, DIAMOND, 4, 42, .9); vein(T, R, 13, PESO_ORE, 50, 340, .9); vein(T, R, 7, PESO_DEEP, 5, 66, .9); Col mid = cols[17 + 17 * W];
        if (mid.wd > .3) vein(T, R, 26, EMBERITE, 60, 250, 1); if (mid.T < -.34) vein(T, R, 34, FROSTSTEEL, SEA + 40, 460, 1); if (mid.bio == GLADE || !chs.isEmpty()) vein(T, R, 26, MOONSILVER, 24, SEA + 16, 1); if (mh > 330) vein(T, R, 14, STARMETAL, 330, 478, 1);
        if (wn > 12) for (int k = 0, n = (int) Math.min(80, 6 + wn * .018); k < n; k++) { // extra ore along cave walls, so exploring pays off
            int i = walls[R.next(wn)], c = i / H, y = i - c * H; double r = R.next();
            int id = y < 30 && r < .16 ? NIGHTGLASS : y < 40 && r > .90 ? EMBERITE : y < 64 ? (r < .2 ? LUMINITE : r < .4 ? IRON : r < .52 ? GOLD : r < .62 ? RUBY : r < .72 ? SAPPHIRE : r < .8 ? DIAMOND : r < .87 ? COAL : r < .94 ? PESO_DEEP : AMBER) : (r < .34 ? COAL : r < .58 ? COPPER : r < .78 ? IRON : r < .86 ? PESO_ORE : r < .94 ? LUMINITE : AMBER); ore(T, R, c % CS, y, c / CS, id, .9 + R.next() * .5);
        }
        if(S.frontier) Frontier.dress(this,ck,X0,Z0,cols);
        features(ck, built);
        if(S.ecology) shade(ck,X0,Z0);
        plants(ck, X0, Z0, W, yTop, !chs.isEmpty());
        Put put = new Put() {
            public void put(int x, int y, int z, int v) { x -= X0; z -= Z0; if (x < 0 || z < 0 || x >= CS || z >= CS || y < 1 || y >= H - 2) return; int i = y + H * (x + CS * z), k = KIND[T[i] & 255]; if (k == K_AIR || k == K_PLANT || (k == K_LEAF && KIND[v & 255] != K_LEAF)) T[i] = (short) v; }
            public void dens(int x, int y, int z, int v, double d) { x -= X0; z -= Z0; if (x < 0 || z < 0 || x >= CS || z >= CS || y < 3 || y >= H - 2) return; int i = y + H * (x + CS * z), k = KIND[T[i] & 255], q = (int) Math.round(clamp(d, -1, 1) * 127); if (k == K_AIR || k == K_PLANT || k == K_LEAF) { if (d > 0) { T[i] = (short) v; D[i] = (byte) Math.max(1, q); } else if (k != K_LEAF && q > D[i]) D[i] = (byte) Math.min(-1, q); } else if (k == K_SMOOTH && T[i] > 0 && d > 0) { if (T[i] == GRASS || T[i] == SNOW || T[i] == DIRT || T[i] == SAND) T[i] = (short) v; if (q > D[i]) D[i] = (byte) q; } }
        };
        for (int dz = -1; dz <= 2; dz++) for (int dx = -1; dx <= 2; dx++) for (Tree t : treesFor(ck.cx * 2 + dx, ck.cz * 2 + dz))
            if(!S.ecology || t.x+t.reach>=X0 && t.x-t.reach<X0+CS && t.z+t.reach>=Z0 && t.z-t.reach<Z0+CS)
                growTree(t, put);
        isles.dress(ck, isl, X0, Z0, put); if (star != null) craters.dress(star, put);
        /* structures and caves may have opened a bank: whole blocks close it again, or water would stand there with a bare side */
        if (hold != null) for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int ci = x + z * CS, b = ci * H; if (ck.level[ci] != 0) continue;
            for (int q = 0; q < 4; q++) { Col n = cols[x + 1 + (z + 1) * W + (q == 0 ? 1 : q == 1 ? -1 : q == 2 ? W : -W)]; if (n.wl < SEA || n.fall != 0) continue; int y = (int) Math.ceil(n.wl) - 1, low = y; while (low > 3 && low > y - 6 && KIND[T[b + low] & 255] == K_AIR) low--; if (low == y) continue; int m = T[b + low] & 0xffff, id = m == GRASS ? DIRT : smooth(m) ? m : STONE; for (int k = low + 1; k <= y; k++) { T[b + k] = (short) id; D[b + k] = 127; } } }
        ck.falls = Isles.falls(rivers.fallsNear(X0, Z0), isl, X0, Z0); ck.state = Chunk.READY;
    }
    private static void mapPix(Chunk ck, int ci, int[] c, double sh) { for (int q = 0; q < 3; q++) ck.map[ci * 3 + q] = (byte) (int) clamp(c[q] * sh, 0, 255); }
    private void ore(short[] T, Rng R, int x, int y, int z, int id, double r) {
        int a = (int) Math.ceil(r); for (int dz = -a; dz <= a; dz++) for (int dx = -a; dx <= a; dx++) for (int dy = -a; dy <= a; dy++) { int X = x + dx, Y = y + dy, Z = z + dz; if (X < 0 || Z < 0 || X >= CS || Z >= CS || Y < 3 || Y > H - 8 || dx * dx + dy * dy + dz * dz > r * r * (.6 + R.next() * .6)) continue; int i = Y + H * (X + CS * Z), t = T[i]; if (t == STONE || t == SLATE || t == REDROCK || t == MOSS) T[i] = (short) id; }
    }
    private void vein(short[] T, Rng R, double n, int id, int y0, int y1, double r) { int c = (int) (n + R.next()); for (int i = 0; i < c; i++) ore(T, R, R.next(CS), y0 + (int) (R.next() * (y1 - y0)), R.next(CS), id, r + R.next() * .6); }

    private void features(Chunk ck, List<Feature> built) {
        ArrayList<int[]> np = new ArrayList<>(); int X0 = ck.cx * CS, Z0 = ck.cz * CS;
        for (Feature f : built) {
            if (!f.soil.isEmpty()) {
                Settle.Land land = new Settle.Land() { public int get(int x, int y, int z) { return y < 0 ? BEDROCK : y >= H ? AIR : ck.T[y + H * (x - X0 + CS * (z - Z0))] & 0xffff; } public int raw(int x, int y, int z) { return y < 0 || y >= H ? 0 : ck.D[y + H * (x - X0 + CS * (z - Z0))]; } public boolean blocks() { return false; } /* the plan is made with exact heights */ };
                ArrayList<int[]> l = new ArrayList<>(); for (int[] c : f.soil.values()) { if (c[0] < X0 || c[1] < Z0 || c[0] >= X0 + CS || c[1] >= Z0 + CS || f.foot.contains(Settle.key(c[0], c[1]))) continue; double h = Settle.surface(land, c[0], c[2], c[1]); if (h == h) Settle.column(land, c[0], c[1], c[2], Settle.target(h, c[2], c[3] / 100.0, Settle.Reach.HOUSE), l); }
                for (int[] c : l) { int i = c[1] + H * (c[0] - X0 + CS * (c[2] - Z0)); ck.T[i] = (short) c[3]; ck.D[i] = (byte) c[4]; }
            }
            if (!f.paint.isEmpty()) for (int[] c : f.paint.values()) {
                int x = c[0] - X0, z = c[2] - Z0; if (x < 0 || z < 0 || x >= CS || z >= CS) continue; int b = H * (x + CS * z), y = Math.min(H - 4, c[1] + 5); while (y > c[1] - 7 && KIND[ck.T[b + y] & 255] != K_SMOOTH) y--; if (y <= c[1] - 7 || ck.T[b + y] < 0) continue;
                if (c[3] != 0) { ck.T[b + y] = (short) c[3]; if (KIND[ck.T[b + y - 1] & 255] == K_SMOOTH) ck.T[b + y - 1] = (short) c[3]; } int up = KIND[ck.T[b + y + 1] & 255]; if (c[4] != 0 && (up == K_AIR || up == K_PLANT)) { ck.T[b + y + 1] = (short) c[4]; if (c[5] != 0) ck.T[b + y + 2] = (short) c[5]; }
            }
            for (int[] c : f.cells) {
                int x = c[0] - X0, z = c[2] - Z0; if (x < 0 || z < 0 || x >= CS || z >= CS) continue; int i = c[1] + H * (x + CS * z), v = c[3], old = ck.T[i];
                if (c[4] != 0) { if (c[4] > ck.D[i]) { ck.D[i] = (byte) c[4]; if (c[4] > 0) ck.T[i] = (short) v; } continue; }
                int k = KIND[v & 255]; if ((k == K_LEAF || k == K_PLANT || k == K_TRUNK || Props.hangs(v & 255)) && KIND[old & 255] != K_AIR && KIND[old & 255] != K_LEAF && KIND[old & 255] != K_PLANT) continue;
                if (smooth(old)) ck.D[i] = -128; ck.T[i] = (short) v;
            }
            if (f.vol != null) f.vol.lay(ck, X0, Z0);
            for (int[] n : f.npcs) if (n[0] >= X0 && n[0] < X0 + CS && n[2] >= Z0 && n[2] < Z0 + CS) np.add(n);
        }
        if (!np.isEmpty()) { ck.npcs = new int[np.size() * Chunk.FOLK]; for (int i = 0; i < np.size(); i++) System.arraycopy(np.get(i), 0, ck.npcs, i * Chunk.FOLK, Chunk.FOLK); }
    }
    private float[] shade;
    private void shade(Chunk ck,int x0,int z0) {
        if(shade==null) shade=new float[CS*CS];
        else Arrays.fill(shade,0);
        for(int j=-1;j<=2;j++) for(int i=-1;i<=2;i++)
            for(Tree t:treesFor(ck.cx*2+i,ck.cz*2+j)) {
                if(t.crown<=0) continue;
                int x=t.x-x0,z=t.z-z0,r=(int)Math.ceil(t.crown+1);
                double scale=1/((t.crown+1)*(t.crown+1));
                for(int b=Math.max(0,z-r);b<=Math.min(CS-1,z+r);b++)
                    for(int a=Math.max(0,x-r);a<=Math.min(CS-1,x+r);a++) {
                        float cover=(float)(1-((a-x)*(a-x)+(b-z)*(b-z))*scale);
                        shade[a+b*CS]=Math.max(shade[a+b*CS],cover);
                    }
            }
    }
    private void plants(Chunk ck, int X0, int Z0, int W, int yTop, boolean ch) {
        short[] T = ck.T;
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) {
            Col o = cols[x + 1 + (z + 1) * W]; int wx = X0 + x, wz = Z0 + z, base = (x + z * CS) * H;
            for (int y = Math.min(yTop, H - 8); y > 3; y--) {
                int i = base + y, t = T[i]; if (KIND[t & 255] != K_SMOOTH || t < 0) continue; boolean isle = y > o.h + o.A + 12;
                if (T[i + 1] == AIR && y >= SEA - 1) {
                    if(S.ecology) {
                        if((isle || Math.abs(o.h-y)<3+o.A && o.s<.91 && o.scar<.3) && T[i+2]==AIR) {
                            double patch=N.n2(wx*.069+20,wz*.069)+.32*o.patch;
                            T[i+1]=(short)Ecology.ground(o,t,shade[x+CS*z],patch,N.hash(wx,wz,41+y),N.hash(wx,wz,47+y),isle);
                        }
                    } else if (t == GRASS) {
                        double r = N.hash(wx, wz, 41 + y), fl = N.n2(wx * .035 + 20, wz * .035), k = N.n2(wx * .02 + 70, wz * .02 - 9), pick = N.hash(wx, wz, 47 + y); int p = 0, b = isle ? 0 : o.surfaceBio;
                        double tg = switch (b) { case 5 -> .20; case 6 -> .16; case MARSH -> .22; case MOOR, FIELDS -> .06; default -> .085; }, bloom = isle ? .16 : switch (b) { case FIELDS -> fl > -.30 ? .27 : .06; case MOOR -> fl > -.12 ? .34 : .05; case 0, 3 -> fl > .16 ? .20 : .012; case 7, BADLANDS -> .008; default -> fl > .24 ? .13 : .008; }, fern = switch (b) { case ELDER -> .17; case 6, MARSH -> .10; case 1, 8, GLADE -> .055; default -> 0; };
                        if (r < tg) p = TALLGRASS; else if ((r -= tg) < bloom) p = b == MOOR ? pick < .9 ? HEATHER : FL_WHITE : b == FIELDS && k > .22 ? HEATHER : b == 2 ? pick < .8 ? FL_RED : FL_YELLOW : pick < .14 ? FL_WHITE : k > .3 ? FL_BLUE : k > 0 ? FL_YELLOW : k > -.3 ? FL_WHITE : FL_RED;
                        else if ((r -= bloom) < fern) p = FERN; else if ((r -= fern) < .006) p = BERRY; else if ((r -= .006) < (b == GLADE ? .05 : b == 1 || b == 2 || b == 8 || b == ELDER ? .010 : 0)) p = MUSHROOM; else if (r < (b == GLADE ? .09 : isle || b == 3 ? .018 : b == ELDER ? .014 : 0)) p = MOONBLOOM; else if (r < (b == GLADE ? .13 : 0)) p = GLOWCAP; else if ((o.h < SEA + 1.4 || o.edge < 2.2 && o.wl < 0) && r < (b == MARSH ? .42 : .30)) p = REED;
                        if (p != 0) T[i + 1] = (short) p;
                    } else if ((t == SAND || t == REDROCK) && y > SEA) { if (N.hash(wx, wz, 43) < (o.bio == BADLANDS ? .02 : .008)) T[i + 1] = DEADBUSH; } else if (t == SAND && y >= SEA - 1 && o.T < .5 && N.hash(wx, wz, 44) < .03) T[i + 1] = REED;
                }
                if ((!S.ecology || o.foam<.04 && o.fall==0 && o.fx*o.fx+o.fz*o.fz<.12) && T[i + 1] == WATER && T[i + 2] == AIR && (y >= SEA - 4 && y < SEA && o.edge > 3 || o.wl > 0 && o.fx * o.fx + o.fz * o.fz < .3 && o.wl > y + 1) && o.land > .98 && o.T > -.3 && N.hash(wx, wz, 45) < (o.bio == MARSH ? .16 : .06)) T[i + 2] = LILY;
                if (o.h - y > 7 + o.A) {
                    boolean deep = ch && y < 44;
                    if(S.ecology) {
                        if(t==STONE || t==SLATE || t==MOSS || t==REDROCK)
                            Ecology.cavern(T,i,y,o.hollow && y<55,N,wx,wz);
                        continue;
                    }
                    if (T[i + 1] == AIR && T[i + 2] == AIR) { double r = N.hash(wx * 3 + y, wz, 51), m = N.n3(wx * .05, y * .05, wz * .05); if (deep && r < .012 && T[i + 4] == AIR && T[i + 5] == AIR) T[i + 1] = BIGGLOW; else if (r < (deep ? .07 : m > .15 ? .035 : .006)) T[i + 1] = GLOWCAP; else if (r > .965) T[i + 1] = STALAG; else if (deep && r > .93) T[i + 1] = FERN; }
                    if (T[i - 1] == AIR && T[i - 2] == AIR && N.hash(wx, wz * 3 + y, 52) < .035) T[i - 1] = STALAC;
                }
            }
        }
    }

    // ------------------------------------------------------------ start position: open country with a long view, near a village when possible
    public double[] findSpawn() { if (Core.on) { double[] p = Core.spawn(S); if (p != null) return p; }
        Col o = new Col(), q = new Col(); double[] best = {0, 0, column(0, 0, o).h, 0}; double bs = -1e9; int looked = 0;
        for (int r = 0; r < 2200 && !(bs > 5.2 && r > 300); r += 60) for (int k = 0, n = Math.max(1, r / 40); k < n; k++) {
            double a = k / (double) n * 6.2832 + r, x = Math.round(StrictMath.cos(a) * r), z = Math.round(StrictMath.sin(a) * r); column(x, z, o); if (o.h < SEA + 4 || o.h > SEA + 40 || o.mm > .01 || o.edge < 6 || !(o.bio == 0 || o.bio == 3 || o.bio == FIELDS || o.bio == 1 && o.tree < .3 || S.style == Lands.NORTH && (o.bio == 8 || o.bio == MOOR || o.bio == 7))) continue; double h = o.h; int bio = o.bio;
            if (Math.abs(column(x + 3, z, q).h - h) + Math.abs(column(x, z + 3, q).h - h) > 1.8) continue; int seen = 1 << bio, open = 0; double view = -1, by = 0;
            for (int j = 0; j < 12; j++) { double b = j / 12.0 * 6.2832, near = 0, far = 0; for (int d = 90; d <= 330; d += 80) near = Math.max(near, (column(x + StrictMath.cos(b) * d, z + StrictMath.sin(b) * d, q).h - h) / d); seen |= 1 << q.bio; for (int d = 700; d <= 1900; d += 400) { column(x + StrictMath.cos(b) * d, z + StrictMath.sin(b) * d, q); if (q.land > .9) seen |= 1 << q.bio; far = Math.max(far, q.h - h); } if (near < .07) open++; double v = Math.min(far, 110) / 110 - near * 5; if (v > view) { view = v; by = b; } }
            double sc = -r * .0006 + (bio == 0 || bio == FIELDS ? .3 : 0) + open * .16 + Integer.bitCount(seen) * .30 + view * 1.2; Town.Site vl = site((int) Math.floor(x / spacing()), (int) Math.floor(z / spacing())); if (vl != null) { double d = Math.hypot(vl.x - x, vl.z - z); if (d < vl.radius + 25) sc -= 2; else sc += 1.3 * Math.max(0, 1 - d / 420); }
            boolean bad = !chasmsNear(x, z, 30).isEmpty(); bad |= !doorsNear(x, z, 30).isEmpty(); for (Feature f : featuresNear(x, z, 8, false)) if (f.keepClear > 0 || f.town != null) bad = true; if (bad) continue; if (sc > bs) { bs = sc; best = new double[]{x, z, h, by}; }
        }
        return best;
    }
    /** How rich a chest is at a place: 0 in a village house, 1 to 2 in ruins, up to 5 in the deepest dungeon. */
    double lootLevel(int x, int y, int z) { for (Dungeon.Site s : deepNear(x, z, deepReach())) { Dungeon d = dungeon(s); if (d != null && d.holds(x, y, z)) return Math.min(5, 1.3 + s.might * 2.6 + (d.vault != null && d.vault[0] == x && d.vault[1] == y && d.vault[2] == z ? .9 : 0)); } for (Summit s : summitsNear(x, z, 30)) if (Math.abs(y - s.site.y) < 14) return 5; for (Place s : standing(x, z, 32)) if (Math.abs(x - s.site.x) < s.site.type.reach && Math.abs(z - s.site.z) < s.site.type.reach && y > s.top - 4) return s.level; double ground = land(x, z, new Col()).h, deep = ground - y; return deep > 9 ? Math.min(5, 1.4 + deep / 45) : y > 330 ? 3.2 : nearSite(x, z, 10) ? 0 : 1; }
}
