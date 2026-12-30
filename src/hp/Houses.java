package hp;

import static hp.Blocks.*;
import static hp.Blueprint.sh;

import java.util.*;

/**
 * Draws furnished buildings: homes, workshops for every trade and four kinds of main halls, in the building style of a
 * region. The origin is the ground cell in front of the door; a building extends towards -z. Two buildings are never
 * quite the same: size, storeys, roof, windows, porch and furniture vary.
 */
public final class Houses {
    enum Roof { GABLE, HIP, FLAT, PAGODA, CONE, DOME }

    /** What the people of a region build with. Lists are chosen from at random. */
    record Style(String town, int[] posts, int[] walls, int[] bases, int[] floors, int[] roofs, Roof[] shapes, Roof hall, double round) { }

    static final Style CAMP=new Style("stone camp",new int[]{LOG_OAK,COBBLE},new int[]{DIRT,COBBLE,LOG_OAK},new int[]{STONE},new int[]{PATH},new int[]{THATCH},new Roof[]{Roof.GABLE},Roof.GABLE,0);
    static final Style COURT=new Style("high court",new int[]{MARBLE},new int[]{PLASTER,BR_STONE},new int[]{BR_SLATE},new int[]{P_BIRCH},new int[]{ROOF_BLUE,ROOF_TEAL},new Roof[]{Roof.HIP,Roof.DOME},Roof.DOME,.2);
    static final Style VALE = new Style("market town", new int[]{LOG_OAK, LOG_OAK, LOG_BIRCH}, new int[]{PLASTER, TIMBER, PLASTER}, new int[]{COBBLE, BR_STONE}, new int[]{P_OAK, P_BIRCH}, new int[]{ROOF_RED, ROOF_BLUE, THATCH, ROOF_TEAL}, new Roof[]{Roof.GABLE, Roof.GABLE, Roof.HIP}, Roof.GABLE, .08);
    static final Style HILL = new Style("stone town", new int[]{BR_SLATE, BR_STONE}, new int[]{BR_STONE, COBBLE, BR_STONE, BR_MOSSY}, new int[]{BR_SLATE, COBBLE}, new int[]{P_OAK, P_PINE}, new int[]{ROOF_BLUE, ROOF_BLUE, THATCH}, new Roof[]{Roof.GABLE, Roof.HIP, Roof.GABLE}, Roof.HIP, .18);
    static final Style PINE = new Style("timber hold", new int[]{LOG_PINE}, new int[]{P_PINE, LOG_PINE, TIMBER}, new int[]{COBBLE, BR_SLATE}, new int[]{P_PINE}, new int[]{THATCH, ROOF_BLUE, THATCH}, new Roof[]{Roof.GABLE}, Roof.GABLE, 0);
    static final Style DESERT = new Style("oasis town", new int[]{BR_SAND, BR_CLAY}, new int[]{BR_SAND, PLASTER, BR_SAND}, new int[]{BR_CLAY, BR_SAND}, new int[]{BR_CLAY, P_PALM}, new int[]{BR_SAND, ROOF_TEAL}, new Roof[]{Roof.FLAT, Roof.FLAT, Roof.DOME}, Roof.DOME, .12);
    static final Style BLOSSOM = new Style("garden town", new int[]{LOG_CHERRY}, new int[]{PLASTER, P_CHERRY, PLASTER}, new int[]{MARBLE, BR_STONE}, new int[]{P_CHERRY, P_BIRCH}, new int[]{ROOF_TEAL, ROOF_RED, ROOF_BLUE}, new Roof[]{Roof.PAGODA, Roof.PAGODA, Roof.HIP}, Roof.PAGODA, .05);
    static final Style FEN = new Style("reed village", new int[]{LOG_PALM, LOG_BIRCH}, new int[]{P_PALM, TIMBER, P_BIRCH}, new int[]{COBBLE, BR_MOSSY}, new int[]{P_PALM, P_BIRCH}, new int[]{THATCH}, new Roof[]{Roof.HIP, Roof.GABLE}, Roof.GABLE, .40);
    static final Style STEPPE = new Style("camp", new int[]{LOG_OAK, LOG_PALM}, new int[]{WOOL, PLASTER, TIMBER}, new int[]{BR_CLAY, COBBLE}, new int[]{P_OAK}, new int[]{THATCH, WOOL_RED, WOOL_GOLD}, new Roof[]{Roof.GABLE, Roof.HIP}, Roof.GABLE, .65);
    static final Style GROVE = new Style("elder grove", new int[]{ANCIENTWOOD | PLACED, LOG_BIRCH}, new int[]{P_BIRCH, BR_MOSSY, PLASTER}, new int[]{BR_MOSSY, COBBLE}, new int[]{P_BIRCH}, new int[]{ROOF_TEAL, THATCH}, new Roof[]{Roof.HIP, Roof.PAGODA}, Roof.PAGODA, .55);
    /** In the order of STYLES in build/houses.rs. */ static final Style[] ALL = {CAMP, COURT, VALE, HILL, PINE, DESERT, BLOSSOM, FEN, STEPPE, GROVE};

    static Style style(int bio, boolean high) {
        return switch (bio) { case 3, Gen.GLADE -> BLOSSOM; case 4, Gen.BADLANDS -> DESERT; case 5 -> STEPPE; case 6, 10, Gen.MARSH -> FEN; case 7, 8 -> PINE; case Gen.MOOR, 9 -> HILL; case Gen.ELDER, 1 -> GROVE; default -> high ? HILL : VALE; };
    }

    /** A finished building: its blocks, who lives there, where the keeper works (x, y, z, side they face) and the beds. */
    static final class Plan {
        Blueprint b; Job job; int[] work; final ArrayList<int[]> beds = new ArrayList<>(); final ArrayList<Job> folk = new ArrayList<>(); /** Where the guards of the house stand: x, y, z, side. */ final ArrayList<int[]> posts = new ArrayList<>(); /** Tops of chimneys. */ final ArrayList<int[]> smoke = new ArrayList<>(); /** Cells that shut a gate: x, y, z, voxel. */ final ArrayList<int[]> bars = new ArrayList<>(); int x0, x1, z0, z1 = 1;
        Plan turned(int turns) {
            Plan p = new Plan(); p.b = b.rotated(turns); p.job = job; p.folk.addAll(folk); p.work = work == null ? null : turn(work, turns); for (int[] q : beds) p.beds.add(turn(q, turns)); for (int[] q : posts) p.posts.add(turn(q, turns)); for (int[] q : smoke) p.smoke.add(turn(q, turns)); for (int[] q : bars) { int[] w = turn(new int[]{q[0], q[1], q[2], 0}, turns); p.bars.add(new int[]{w[0], w[1], w[2], Blueprint.rotV(q[3], turns)}); }
            int[] a = turn(new int[]{x0, 0, z0, 0}, turns), c = turn(new int[]{x1, 0, z1, 0}, turns); p.x0 = Math.min(a[0], c[0]); p.x1 = Math.max(a[0], c[0]); p.z0 = Math.min(a[2], c[2]); p.z1 = Math.max(a[2], c[2]); return p;
        }
        private static int[] turn(int[] m, int turns) { int x = m[0], z = m[2], s = m[3]; for (int t = 0; t < (turns & 3); t++) { int n = -z; z = x; x = n; s = SIDE[s]; } return new int[]{x, m[1], z, s}; }
    }
    private static final int[] SIDE = {2, 3, 1, 0};

    private final Style s; private final Random r; private final int dyeA, dyeB, wool; private Blueprint b; private Plan p; private int post, wall, base, floor, roof, trim; /** Does the roof come down over the door? */ private boolean eave;
    /** a and b are the colours of the state. */
    Houses(Style s, Random r, int a, int b) { this.s = s; this.r = r; dyeA = Props.dye(a); dyeB = Props.dye(b); wool = dyeA == 1 || dyeA == 13 || dyeA == 7 ? WOOL_RED : dyeA == 3 || dyeA == 0 ? WOOL_GOLD : WOOL_BLUE; }

    // ------------------------------------------------------------ roofs for others who draw
    static void cone(Blueprint b, int cx, int cz, double q, int y, double step, int id, int tip) { Houses h = new Houses(VALE, new Random(1), 0, 0); h.b = b; h.cone(cx, cz, q, y, step, id, tip); }
    static void cover(Blueprint b, Roof f, int x0, int x1, int z0, int z1, int y, int roof, int trim, int wall) { Houses h = new Houses(VALE, new Random(x0 * 31L + z0), 0, 0); h.b = b; h.roof = roof; h.trim = h.post = trim; h.wall = wall; h.floor = P_OAK; h.cover(x0, x1, z0, z1, y, f, wall); }
    private int any(int[] a) { return a[r.nextInt(a.length)]; }
    /** Chooses between plain and pretty furniture without touching the plan of the house. */ private Random own = new Random(1); private int plans;
    private int one(String... l) { return Home.id(l[own.nextInt(l.length)]); }
    /** Every home is furnished a little differently: some have what the workshops of Hearthvale make. */
    private int alt(int id) {
        if (own.nextInt(10) < 3) return id; return switch (id) { case CHEST -> one("Honeycomb Hutch", "Pantry Cupboard", "Orchard Sideboard", "Lavender Press"); case FURNACE -> one("Rosehip Range", "Rosehip Range", "Inglenook Hearth"); case SHELF -> own.nextInt(3) > 0 ? id : one("Book Nook", "Clover Desk"); case Props.CHAIR -> one("Quilted Rocker", "Pumpkin Chair", "Braided Footstool"); case Props.BARREL -> one("Butter Churn", "Mouse Pantry", "Slipper Bench"); case Props.VASES -> one("Rosewood Vanity", "Cottage Clock", "Mossy Washstand"); case Props.TABLE -> one("Round Tea Table", "Bakers Island"); case Props.CRATE -> own.nextBoolean() ? id : one("Mouse Pantry", "Cat Hearth Basket"); default -> id; };
    }
    private static boolean wide(int id) { if (!Home.is(id)) return false; double[] q = Home.box(Home.OF[id]); return q[3] - q[0] > 1.12; }
    private void begin(Job job, String name) { own = new Random(job.ordinal() * 7919L + dyeA * 131L + dyeB * 17L + plans++ * 104729L); b = new Blueprint(name); p = new Plan(); p.b = b; p.job = job; post = any(s.posts); wall = any(s.walls); base = any(s.bases); floor = any(s.floors); roof = any(s.roofs); if (wall == post) post = LOG_OAK; trim = s == HILL ? P_PINE : s == DESERT ? BR_CLAY : s == FEN ? LOG_PALM : s == GROVE ? LOG_BIRCH : s == BLOSSOM ? LOG_CHERRY : s == PINE ? LOG_PINE : LOG_OAK; }

    /** Draws the building a trade needs. */
    Plan build(Job job) {
        return switch (job) {
            case ELDER -> hall(); case RULER -> manor(); case SMITH -> smithy(); case ENCHANTER -> spire(); case MILLER -> windmill(); case INNKEEPER -> inn(); case MERCHANT -> stall(Job.MERCHANT, true); case STARGAZER -> observatory(); case GUARD -> watch(); case FARMER -> barn();
            default -> r.nextDouble() < s.round ? round(job, 4, Roof.CONE) : house(job);
        };
    }

    /** A weathercock on the ridge: always for those who live by the weather, now and then for others. */
    private void vane() {
        boolean must = switch (p.job) { case FARMER, FISHER, MILLER, HUNTER, BEEKEEPER, ELDER -> true; default -> false; }; if (!must && own.nextInt(6) > 0) return; int[] best = null; double least = 1e9; int top = -9;
        for (int[] c : b.cells) if (KIND[c[3] & 255] == K_CUBE) top = Math.max(top, c[1]); if (top < 4) return;
        for (int[] c : b.cells) { if (c[1] != top || KIND[c[3] & 255] != K_CUBE || (c[3] & 255) == CRYSTAL_CYAN || KIND[b.get(c[0], top + 1, c[2]) & 255] != K_AIR) continue; double d = Math.hypot(c[0] - (p.x0 + p.x1) / 2.0, c[2] - (p.z0 + p.z1) / 2.0); if (d < least) { least = d; best = c; } }
        if (best == null || (b.get(best[0], top, best[2]) >> 8 & 127) == S_FENCE) return; for (int[] c : b.cells) if (c[1] >= top && (c[3] & 255) >= Props.VANE && (c[3] & 255) <= Props.PENNANT && Math.abs(c[0] - best[0]) + Math.abs(c[2] - best[2]) < 3) return; b.set(best[0], top + 1, best[2], Props.at(Props.VANE, own.nextInt(4)));
    }

    // ------------------------------------------------------------ homes and shops
    private Plan house(Job job) {
        begin(job, job.title); int w = 7 + 2 * r.nextInt(job == Job.VILLAGER ? 2 : 3), d = 7 + 2 * r.nextInt(2), floors = r.nextInt(5) < (s == PINE || s == STEPPE || s == FEN ? 1 : 3) ? 2 : 1; Roof f = s.shapes[r.nextInt(s.shapes.length)]; shell(w, d, floors, f); int x1 = w / 2;
        if (floors == 2) stairs(x1 - 1, -d + 1); room(-x1 + 1, x1 - 1, -d + 1, -2, 0, trade(job), floors == 2 ? x1 - 1 : 99); boolean porch = floors == 1 && (f == Roof.GABLE || f == Roof.HIP) && r.nextInt(5) < 3; front(job, x1, porch); if (porch) porch(); if (floors == 2 && f == Roof.GABLE && r.nextInt(5) < 3) balcony(); yard(job, x1, d); if (f == Roof.GABLE || f == Roof.HIP) shed(x1, d); beds(job, -x1 + 1, x1 - 1, -d + 1, job.kind == 3 ? 2 : 1); return done(x1 + 1, d + 1);
    }
    private Plan done(int half, int deep) { p.x0 = -half; p.x1 = half; p.z0 = -deep; p.b.set(0, -1, 0, base); dress(); vane(); return p; }

    /** Walls with posts and windows, floors and a roof. */
    private void shell(int w, int d, int floors, Roof f) {
        int x1 = w / 2, x0 = -x1, z0 = -d, z1 = -1; b.fill(x0, -1, z0, x1, -1, z1, base); b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, floor); int up = any(s.walls);
        for (int k = 0; k < floors; k++) {
            int y = k * 4, front = k == 1 && f != Roof.FLAT && f != Roof.DOME ? z1 + 1 : z1; if (k > 0) { b.fill(x0, y - 1, z0, x1, y - 1, front, base == MARBLE ? MARBLE : post); b.fill(x0 + 1, y - 1, z0 + 1, x1 - 1, y - 1, front - 1, floor); if (front > z1) for (int x = x0; x <= x1; x += Math.max(2, x1)) if (Math.abs(x) > 1) b.set(x, y - 2, front, Props.at(Props.CORBEL, 3)); }
            Blueprint.walls(b, x0, x1, z0, front, y, y + 2, post, k == 0 ? base : 0, k == 0 ? wall : up);
            for (int x = x0 + 1; x < x1; x++) { if (Math.abs(x) % 2 != 0 || Math.abs(x) < 2 && k == 0) continue; pane(x, y + 1, front, true); if (r.nextInt(4) > 0) pane(x, y + 1, z0, true); } for (int z = z0 + 2; z < front; z += 2) { pane(x0, y + 1, z, false); pane(x1, y + 1, z, false); }
            if (k == 0 && w >= 9) for (int x : new int[]{-1, 1}) b.set(x, 0, z1, post).set(x, 1, z1, post).set(x, 2, z1, post);
        }
        b.fill(-1, 0, 0, 1, 2, 1, AIR); Blueprint.door(b, 0, 0, z1, 3); int y = floors * 4 - 1, front = floors == 2 && f != Roof.FLAT && f != Roof.DOME ? 0 : z1; cover(x0, x1, z0, front, y, f, up);
        // a chimney on the side of the hearth
        if (f != Roof.FLAT && f != Roof.DOME) { int top = y + (f == Roof.GABLE ? Math.min(x1, d / 2) + 1 : 3), cz = z0 + 2 + r.nextInt(2); int st = base == MARBLE ? BR_STONE : base, wide = floors * 4 - 2; for (int q = 0; q <= top; q++) b.set(x0 - 1, q, cz, q > wide + 1 && q < top ? BR_CLAY : st); /* a broad hearth that narrows on the way up */ for (int q = 0; q < wide; q++) b.set(x0 - 1, q, cz + 1, st); b.set(x0 - 1, wide, cz + 1, sh(st, S_SLOPE + 2)); b.set(x0 - 1, top + 1, cz, Props.at(Props.CHIMNEYPOT, 3)); p.smoke.add(new int[]{x0 - 1, top + 1, cz, 3}); }
    }
    private void pane(int x, int y, int z, boolean alongX) { b.set(x, y, z, sh(GLASS, alongX ? S_PANEL_X : S_PANEL_Z)); }

    // ------------------------------------------------------------ roofs; y is the first layer above the walls
    private void cover(int x0, int x1, int z0, int z1, int y, Roof f, int end) {
        eave = true; switch (f) {
            case GABLE -> { boolean alongX = x1 - x0 > z1 - z0 || (x1 - x0 == z1 - z0 && r.nextBoolean()); if ((alongX ? z1 - z0 : x1 - x0) % 2 != 0) alongX = !alongX; if ((alongX ? z1 - z0 : x1 - x0) % 2 != 0) hip(x0, x1, z0, z1, y, 1, 99); else { eave = alongX; gable(x0, x1, z0, z1, y, alongX, end); dormers(x0, x1, z0, z1, y, alongX, end); } }
            case HIP, CONE -> hip(x0, x1, z0, z1, y, 1, 99); case PAGODA -> { eaves(x0, x1, z0, z1, y); hip(x0, x1, z0, z1, y, 1, 99); }
            case FLAT -> flat(x0, x1, z0, z1, y); case DOME -> { flat(x0, x1, z0, z1, y); int q = Math.min(x1 - x0, z1 - z0) / 2 - 1; dome(0, (z0 + z1) / 2, q, y + 1, ROOF_TEAL); }
        }
    }
    private void gable(int x0, int x1, int z0, int z1, int y, boolean alongX, int end) {
        int lo = alongX ? x0 : z0, hi = alongX ? x1 : z1, a = alongX ? z0 : x0, e = alongX ? z1 : x1, half = (e - a) / 2, up = alongX ? 2 : 0;
        for (int k = -1; k <= half; k++) for (int u = lo - 1; u <= hi + 1; u++) {
            /* dark boards along the edge, crossed at the ridge */ boolean rim = u < lo || u > hi; int t = rim ? trim : roof; if (k == half) put(alongX, u, y + k, a + half, rim ? Props.at(Props.FINIAL, alongX ? 1 : 3) : sh(roof, S_SLAB)); else { put(alongX, u, y + k, a + k, sh(t, S_SLOPE + up)); put(alongX, u, y + k, e - k, sh(t, S_SLOPE + up + 1)); }
            if (k >= 0 && u >= lo && u <= hi) for (int v = a + k + 1; v < e - k; v++) put(alongX, u, y + k, v, u == lo || u == hi ? v == a + half && k == 1 && half > 2 ? sh(GLASS, alongX ? S_PANEL_Z : S_PANEL_X) : end : AIR);
        }
    }
    /** Small windows with roofs of their own, set into the slopes of a gable roof. */
    private void dormers(int x0, int x1, int z0, int z1, int y, boolean alongX, int end) {
        int lo = alongX ? x0 : z0, hi = alongX ? x1 : z1, a = alongX ? z0 : x0, e = alongX ? z1 : x1; if ((e - a) / 2 < 3 || hi - lo < 6 || r.nextInt(4) == 0) return; int mid = (lo + hi) / 2; int[] at = hi - lo >= 10 ? new int[]{mid - 3, mid + 3} : new int[]{mid};
        for (int c : at) { dormer(alongX, c, y, e, 1, end); if (r.nextBoolean()) dormer(alongX, c, y, a, -1, end); }
    }
    private void dormer(boolean alongX, int c, int y, int e, int way, int end) {
        int f = alongX ? 0 : 2, face = e - way; put(alongX, c - 1, y + 1, face, end); put(alongX, c + 1, y + 1, face, end); put(alongX, c, y + 1, face, sh(GLASS, alongX ? S_PANEL_X : S_PANEL_Z)); put(alongX, c, y + 2, face, end);
        for (int k = 0; k < 2; k++) { int v = e - k * way, t = k == 0 ? trim : roof; put(alongX, c - 1, y + 2, v, sh(t, S_SLOPE + f)); put(alongX, c + 1, y + 2, v, sh(t, S_SLOPE + f + 1)); put(alongX, c, y + 3, v, sh(t, S_SLAB)); } put(alongX, c, y + 3, e - 2 * way, sh(roof, S_SLAB));
    }
    private void put(boolean alongX, int u, int y, int v, int voxel) { if (alongX) b.set(u, y, v, voxel); else b.set(v, y, u, voxel); }
    /** Four slopes that meet in a ridge or a point, or stop after some rings. */
    private void hip(int x0, int x1, int z0, int z1, int y, int over, int rings) {
        for (int k = -over; k < rings; k++) {
            int a = x0 + k, e = x1 - k, c = z0 + k, g = z1 - k, yy = y + k; if (a > e || c > g) break;
            if (a == e || c == g) { for (int z = c; z <= g; z++) for (int x = a; x <= e; x++) b.set(x, yy, z, sh(roof, S_SLAB)); break; }
            for (int x = a; x <= e; x++) { b.set(x, yy, c, sh(roof, x == a ? S_CORNER : x == e ? S_CORNER + 1 : S_SLOPE + 2)); b.set(x, yy, g, sh(roof, x == a ? S_CORNER + 3 : x == e ? S_CORNER + 2 : S_SLOPE + 3)); }
            for (int z = c + 1; z < g; z++) { b.set(a, yy, z, sh(roof, S_SLOPE)); b.set(e, yy, z, sh(roof, S_SLOPE + 1)); if (k >= 0) for (int x = a + 1; x < e; x++) b.set(x, yy, z, AIR); }
        }
    }
    /** The wide, upturned lower edge of a pagoda roof. */
    private void eaves(int x0, int x1, int z0, int z1, int y) {
        for (int x = x0 - 2; x <= x1 + 2; x++) for (int z = z0 - 2; z <= z1 + 2; z++) { boolean ex = x == x0 - 2 || x == x1 + 2, ez = z == z0 - 2 || z == z1 + 2; if (!ex && !ez) continue; b.set(x, y - 1, z, sh(roof, S_SLAB)); if (ex && ez) { b.set(x, y - 1, z, sh(trim, S_SLAB_TOP)); b.set(x, y, z, sh(roof, S_SLAB)); } }
    }
    private void flat(int x0, int x1, int z0, int z1, int y) {
        int rim = roof == ROOF_TEAL ? BR_SAND : wall; b.fill(x0, y, z0, x1, y, z1, rim); b.fill(x0 + 1, y, z0 + 1, x1 - 1, y, z1 - 1, floor); for (int x = x0; x <= x1; x++) for (int z = z0; z <= z1; z++) if (x == x0 || x == x1 || z == z0 || z == z1) b.set(x, y + 1, z, (x == x0 || x == x1) && (z == z0 || z == z1) ? post : (x + z & 1) == 0 ? sh(rim, S_SLAB) : sh(rim, S_SLAB));
        for (int x = x0 + 1; x < x1; x += 2) b.set(x, y - 1, z1 + 1, sh(P_PALM, S_SLAB_TOP));
    }
    private void dome(int cx, int cz, int q, int y, int id) {
        double o = (q + .35) * (q + .35), i = (q - .95) * (q - .95); ArrayList<int[]> l = new ArrayList<>();
        for (int dy = 0; dy <= q; dy++) for (int dz = -q; dz <= q; dz++) for (int dx = -q; dx <= q; dx++) { double d = dx * dx + dz * dz + dy * dy * 1.02; if (d >= o) continue; if (d < i) b.set(cx + dx, y + dy, cz + dz, AIR); else { b.set(cx + dx, y + dy, cz + dz, id); l.add(new int[]{cx + dx, y + dy, cz + dz}); } }
        bevel(l, id); b.set(cx, y + q + 1, cz, sh(M_GOLD, S_PILLAR));
    }
    /** A pointed round roof; steep ones are for wizards. */
    private void cone(int cx, int cz, double q, int y, double step, int id, int tip) {
        ArrayList<int[]> l = new ArrayList<>(); int k = 0; for (double a = q + 1.3; a > .3; a -= step, k++) { int n = (int) Math.ceil(a); for (int dz = -n; dz <= n; dz++) for (int dx = -n; dx <= n; dx++) { double d = Math.hypot(dx, dz); if (d >= a) continue; if (d < a - Math.max(1.5, step + .6)) { if (k > 0) b.set(cx + dx, y - 1 + k, cz + dz, AIR); } else if (k > 0 || d > q + .3) { b.set(cx + dx, y - 1 + k, cz + dz, id); l.add(new int[]{cx + dx, y - 1 + k, cz + dz}); } } }
        bevel(l, id); if (tip != 0) b.set(cx, y - 1 + k, cz, tip);
    }
    private boolean open(int x, int y, int z) { return b.get(x, y, z) == AIR; }
    /** Cuts the steps of a stepped roof into slopes. */
    private void bevel(List<int[]> l, int id) {
        ArrayList<int[]> c = new ArrayList<>(); for (int[] q : l) { int x = q[0], y = q[1], z = q[2]; if (!open(x, y + 1, z)) continue; boolean w = open(x - 1, y, z), e = open(x + 1, y, z), n = open(x, y, z - 1), o = open(x, y, z + 1); int m = (w ? 1 : 0) + (e ? 1 : 0) + (n ? 1 : 0) + (o ? 1 : 0); int f = m == 1 ? w ? S_SLOPE : e ? S_SLOPE + 1 : n ? S_SLOPE + 2 : S_SLOPE + 3 : m == 2 && w != e ? w ? n ? S_CORNER : S_CORNER + 3 : n ? S_CORNER + 1 : S_CORNER + 2 : m == 0 ? S_CUBE : S_SLAB; c.add(new int[]{x, y, z, sh(id, f)}); } for (int[] q : c) b.set(q[0], q[1], q[2], q[3]);
    }

    // ------------------------------------------------------------ inside
    /** What stands in a workshop; the first thing is the one the keeper works at. */
    private int[] trade(Job j) {
        return switch (j) {
            case BAKER -> new int[]{Props.BREAD, FURNACE, Props.SACKS, Home.id("Bakers Island"), Home.id("Butter Churn")}; case TAILOR -> new int[]{Props.LOOM, Props.DUMMY, Home.id("Spindle Wheel"), Props.DUMMY, Home.id("Lavender Press")}; case CARPENTER -> new int[]{BENCH, Props.LOGPILE, Props.TABLE, Props.CHAIR, Props.CRATE};
            case MASON -> new int[]{Props.GRINDSTONE, Props.CRATE, Props.VASES, BENCH, Props.BARREL}; case HERBALIST -> new int[]{Props.CAULDRON, Home.id("Herbalists Table"), Props.SHRUB, Props.BOTTLES, Props.TABLE}; case HUNTER -> new int[]{Props.RACK, Home.id("Tanners Frame"), Props.TABLE, CHEST, Home.id("Fletchers Rack")};
            case GUNSMITH -> new int[]{BENCH, Props.RACK, Props.ANVIL, Props.RACK, Props.BARREL}; case JEWELLER -> new int[]{Props.TABLE, CHEST, SHELF, Props.CANDLES, CHEST}; case FISHER -> new int[]{Props.BARREL, Props.FISHRACK, Props.SACKS, Props.TABLE, Props.CRATE}; case MINER -> new int[]{Props.GRINDSTONE, Props.CRATE, Props.BARREL, Props.CRATE, FURNACE};
            case FLORIST -> new int[]{Props.TABLE, Props.SHRUB, Props.FLOWERBOX, Props.SHRUB, Props.VASES}; case PAINTER -> new int[]{Props.EASEL, Props.EASEL, SHELF, Props.TABLE, Props.EASEL}; case POTTER -> new int[]{Props.WHEEL, Props.VASES, FURNACE, Props.VASES, Props.TABLE}; case BARD -> new int[]{Props.HARP, Props.LECTERN, SHELF, Props.CHAIR, Props.BARREL};
            case BEEKEEPER -> new int[]{Props.TABLE, Props.BARREL, Props.CANDLES, Props.CRATE, SHELF}; case CANDLEMAKER -> new int[]{Props.CAULDRON, Props.CANDLES, Props.TABLE, Props.CANDLES, Props.BARREL}; case DOLLMAKER -> new int[]{Props.TABLE, Props.DOLLS, Props.WHEEL, Props.DOLLS, FURNACE}; case SCRIBE -> new int[]{Props.LECTERN, SHELF, Home.id("Clover Desk"), SHELF, Home.id("Book Nook")};
            default -> new int[]{Props.TABLE, FURNACE, Props.CHAIR, SHELF, Props.BARREL, Props.VASES};
        };
    }
    private int dye() { return r.nextInt(3) == 0 ? dyeB : r.nextInt(3) == 0 ? new int[]{0, 1, 2, 4, 6, 8}[r.nextInt(6)] : dyeA; }
    /** One thing against a wall, looking to the given side. Tables get something on top, shelves go up the wall. */
    private void thing(int id, int x, int y, int z, int side) {
        id = alt(id);
        if (!Props.is(id)) { b.set(x, y, z, id); if (id == SHELF) b.set(x, y + 1, z, r.nextInt(3) == 0 ? LANTERN : SHELF); return; } b.set(x, y, z, Props.at(id, side, dye()));
        if (id == Props.TABLE || id == Props.CRATE || id == Props.BARREL && r.nextInt(3) == 0) { int k = r.nextInt(5); if (k < 2) b.set(x, y + 1, z, Props.at(Props.CANDLES, side)); else if (k == 2) b.set(x, y + 1, z, Props.at(Props.VASES, side, dye())); else if (k == 3) b.set(x, y + 1, z, LANTERN); }
    }
    /** Next to something that is wider than its place there is no room. */
    private boolean tight(int[] q, int y) { for (int s = -1; s <= 1; s += 2) if (wide(b.get(q[0] + (q[2] > 1 ? s : 0), y, q[1] + (q[2] > 1 ? 0 : s)) & 255)) return true; return false; }
    /** Furnishes a room along its walls. The bed corner and the way in stay free. x and z are the inner cells; skipX is a column taken by the stairs. */
    private void room(int x0, int x1, int z0, int z1, int y, int[] l, int skipX) {
        int cx = 0; if (l.length > 0) { thing(l[0], cx, y, z0, 3); p.work = new int[]{cx, y, z0 + 1, 2}; }
        ArrayList<int[]> at = new ArrayList<>(); for (int k = 1; k <= x1; k++) { if (cx + k <= x1) at.add(new int[]{cx + k, z0, 3}); if (cx - k > x0) at.add(new int[]{cx - k, z0, 3}); } for (int z = z0 + 1; z <= z1; z++) { if (x1 != skipX) at.add(new int[]{x1, z, 0}); if (z > z0 + 1) at.add(new int[]{x0, z, 1}); }
        at.removeIf(q -> skipX != 99 && q[0] == skipX || b.get(q[0], y, q[1]) != AIR); int n = 1; for (int i = 0; i < at.size() && n < l.length; i++) { if (at.size() - i > l.length - n && r.nextInt(3) == 0) continue; int[] q = at.get(i); if (tight(q, y)) continue; thing(l[n++], q[0], y, q[1], q[2]); }
        if (z1 - z0 >= 4 && x1 - x0 >= 4) b.set(cx, y, z1 - 1, Props.at(Props.RUG, 3, dye())); if (b.get(x0, y, z1) == AIR) b.set(x0, y, z1, sh(post < 80 || post >= 90 ? LOG_OAK : post, S_FENCE)).set(x0, y + 1, z1, LANTERN);
    }
    private void beds(Job j, int x0, int x1, int z0, int n) { for (int i = 0; i < n; i++) { int z = z0 + i * 2, x = x0; if (b.get(x, 0, z) != AIR && b.get(x, 0, z) != BED) b.set(x, 1, z, AIR); b.set(x, 0, z, BED); p.beds.add(new int[]{x + 1, 0, z, 1}); if (b.get(x + 1, 0, z) != AIR) b.set(x + 1, 0, z, AIR).set(x + 1, 1, z, AIR); p.folk.add(i == 0 ? j : j == Job.VILLAGER && r.nextBoolean() ? Job.CHILD : Job.VILLAGER); } }
    /** A ladder to the upper floor, which is a small bedroom with a view. */
    private void stairs(int x, int z) { for (int y = 0; y <= 3; y++) b.set(x, y, z, LADDER | 2 << 8); b.set(x, 4, z, AIR); int o = -x; b.set(o, 4, z, BED).set(o + 1, 4, z, Props.at(Props.VASES, 3, dye())).set(o, 4, z + 2, CHEST).set(0, 4, z, SHELF).set(0, 4, -3, Props.at(Props.RUG, 3, dye())).set(x, 4, -2, Props.at(Props.TABLE, 0)).set(x, 5, -2, LANTERN).set(o, 4, -2, Props.at(Props.SHRUB, 1, dye())); }

    // ------------------------------------------------------------ outside
    /** Sign, lantern, flower boxes and sometimes an awning. */
    private void front(Job job, int x1) { front(job, x1, false); }
    /** A little roof on two posts over the door. */
    private void porch() {
        for (int x : new int[]{-2, 2}) for (int y = 0; y < 2; y++) b.set(x, y, 1, sh(trim == P_PINE || trim == BR_CLAY ? LOG_OAK : trim, S_PILLAR));
        for (int z = 0; z <= 2; z++) for (int m = 0; m < 2; m++) { int t = z == 2 ? trim : roof; boolean v = eave && z == 0; b.set(m == 0 ? -2 : 2, 2, z, sh(t, v ? S_VALLEY + 3 - m : S_SLOPE + m)).set(m == 0 ? -1 : 1, 3, z, sh(t, S_SLOPE + m)).set(m == 0 ? -1 : 1, 2, z, z == 1 ? sh(trim, S_SLAB_TOP) : AIR); }
        for (int z = 0; z <= 2; z++) b.set(0, 4, z, z == 2 ? Props.at(Props.FINIAL, 3) : sh(roof, S_SLAB)).set(0, 3, z, z == 1 ? wall : AIR).set(0, 2, z, z == 1 ? sh(trim, S_SLAB_TOP) : AIR);
        if (eave) b.set(-1, 3, -1, sh(roof, S_VALLEY + 3)).set(1, 3, -1, sh(roof, S_VALLEY + 2)).set(0, 4, -1, sh(roof, S_SLAB)); for (int x = -2; x <= 2; x++) for (int z = 0; z <= 1; z++) b.set(x, -1, z, base);
    }
    /** A door on the upper floor that opens onto a small balcony. */
    private void balcony() { if (b.get(0, 5, 0) == AIR) return; Blueprint.door(b, 0, 4, 0, 3); for (int x = -2; x <= 2; x++) b.set(x, 3, 1, sh(floor, S_SLAB_TOP)).set(x, 4, 1, Props.at(Props.RAILING, 3)); for (int x : new int[]{-2, 2}) b.set(x, 2, 0, Props.at(Props.CORBEL, 3)); }
    /** Firewood, tools and barrels under a lean-to beside the house. */
    private void shed(int x1, int d) {
        if (r.nextInt(5) < 2 || d < 7) return; int z0 = -d + 1, z1 = z0 + 4; int[] k = {Props.LOGPILE, Props.LOGPILE, Props.BARREL, Props.CRATE, Props.HAY, Props.SACKS, Props.TROUGH}; for (int z = z0; z <= z1; z++) { boolean e = z == z0 || z == z1; b.set(x1 + 1, 2, z, sh(e ? trim : roof, S_SLOPE + 1)).set(x1 + 2, 1, z, sh(e ? trim : roof, S_SLOPE + 1)); if (e) b.set(x1 + 2, 0, z, sh(LOG_OAK, S_FENCE)); if (b.get(x1 + 1, 0, z) == AIR && r.nextInt(4) > 0) b.set(x1 + 1, 0, z, Props.at(k[r.nextInt(k.length)], 1)); }
        /* a mat of reeds keeps the rain off, and nobody ever sweeps up there */ if (s == FEN || s == STEPPE || s == GROVE || s == DESERT || own.nextInt(3) == 0) for (int z = z0 + 1; z < z0 + 3; z++) if (b.get(x1 + 2, 0, z) == AIR) b.set(x1 + 2, 0, z, Props.at(Props.REEDWALL, 1)); if (own.nextInt(3) == 0 && b.get(x1 + 1, 1, z0 + 1) == AIR) b.set(x1 + 1, 1, z0 + 1, Props.at(Props.WEB, 1));
    }

    // ------------------------------------------------------------ the finishing touches
    private boolean beam(int v) { int id = v & 255; return id == post || id == trim; }
    /** Goes over the outside of a finished building: shutters and flower boxes, timber framing, ivy, plants along the walls, patched stone. */
    private void dress() {
        boolean frame = s != DESERT && s != HILL; int shut = r.nextInt(3) == 0 ? dyeB : dyeA, mood = r.nextInt(4); ArrayList<int[]> all = new ArrayList<>(b.cells), low = new ArrayList<>();
        for (int[] c : all) if (c[1] == 0 && KIND[c[3] & 255] == K_CUBE && (c[3] >> 8 & 127) == S_CUBE) for (int d = 0; d < 4; d++) if (d != 3 && !b.has(c[0] + (d == 0 ? -1 : d == 1 ? 1 : 0), 0, c[2] + (d == 2 ? -1 : 0))) low.add(new int[]{c[0], c[2], d});
        int ivy = low.isEmpty() ? 0 : s == DESERT ? 0 : s == GROVE || s == FEN ? 2 + r.nextInt(2) : r.nextInt(3); for (int i = 0; i < ivy; i++) { int[] q = low.get(r.nextInt(low.size())); int d = q[2], n = 1 + r.nextInt(2), top = 2 + r.nextInt(5); for (int w = -n; w <= n; w++) { int x = q[0] + (d > 1 ? w : 0), z = q[1] + (d < 2 ? w : 0), ox = x + (d == 0 ? -1 : d == 1 ? 1 : 0), oz = z + (d == 2 ? -1 : 0); for (int y = 0; y <= top - Math.abs(w) - r.nextInt(2); y++) { int v = b.get(x, y, z); if (b.has(ox, y, oz) || KIND[v & 255] != K_CUBE || (v >> 8 & 127) != S_CUBE || (v & 255) == GLASS) break; b.set(ox, y, oz, Props.at(Props.IVY, d)); } } }
        if (s != DESERT) for (int[] q : low) { int d = q[2], ox = q[0] + (d == 0 ? -1 : d == 1 ? 1 : 0), oz = q[1] + (d == 2 ? -1 : 0); if (r.nextInt(3) == 0 && !b.has(ox, 0, oz)) b.set(ox, 0, oz, new int[]{FERN, FERN, FL_RED, FL_WHITE, FL_BLUE, FL_YELLOW}[r.nextInt(6)]); }
        for (int[] c : all) {
            int x = c[0], y = c[1], z = c[2], v = c[3], id = v & 255, form = v >> 8 & 127; if (y < 0) continue; if (y < 1 && id == base && form == S_CUBE && r.nextInt(4) == 0) b.set(x, y, z, base == COBBLE ? BR_STONE : base == BR_STONE ? r.nextBoolean() ? BR_MOSSY : COBBLE : base == BR_SLATE ? BR_STONE : base == BR_MOSSY ? COBBLE : base);
            boolean pane = id == GLASS && (form == S_PANEL_X || form == S_PANEL_Z), plain = frame && form == S_CUBE && (id == PLASTER || id == WOOL && s == STEPPE); if (!pane && !plain) continue;
            for (int d = 0; d < 4; d++) {
                int ox = x + (d == 0 ? -1 : d == 1 ? 1 : 0), oz = z + (d == 2 ? -1 : d == 3 ? 1 : 0); if (b.has(ox, y, oz)) continue;
                if (pane) { if (form == S_PANEL_X == d > 1 && s != DESERT && !(s == HILL && mood == 0)) b.set(ox, y, oz, Props.at(y > 3 && mood != 1 || mood == 2 ? Props.WINDOWBOX : Props.SHUTTERS, d, y > 3 && mood != 1 || mood == 2 ? new int[]{1, 3, 8, 10}[r.nextInt(4)] : shut)); continue; }
                int tx = d == 3 ? 1 : d == 2 ? -1 : 0, tz = d == 0 ? 1 : d == 1 ? -1 : 0, l = b.get(x - tx, y, z - tz), q = b.get(x + tx, y, z + tz); boolean glass = (l & 255) == GLASS || (q & 255) == GLASS; int row = y & 3;
                int o = y < 3 ? !glass && row > 0 && (x + z & 1) == 0 ? Props.STUD : 0 : row == 0 ? Props.BRACE : beam(l) ? Props.BRACE_R : beam(q) ? Props.BRACE_L : !glass && (x + z & 1) == 0 ? Props.STUD : 0; if (o != 0) b.set(ox, y, oz, Props.at(o, d));
            }
        }
    }
    private void front(Job job, int x1, boolean porch) {
        if (job.sign >= 0) { if (porch) b.set(2, 1, 2, Props.at(Props.SIGN, 3, job.sign)); else if (KIND[b.get(2, 2, 0) & 255] == K_AIR) b.set(2, 2, 0, Props.at(Props.SIGN, 3, job.sign)); else b.set(x1, 1, 0, Props.at(Props.SIGN, 3, job.sign)); } b.set(-2, 0, 0, sh(LOG_OAK, S_FENCE)).set(-2, 1, 0, own.nextInt(s == PINE || s == STEPPE || s == GROVE || s == FEN ? 2 : 4) == 0 ? TORCH : LANTERN); int k = r.nextInt(3);
        for (int x : new int[]{-x1 + 1, x1 - 1}) if (Math.abs(x) >= 2 && b.get(x, 0, 0) == AIR) b.set(x, 0, 0, k == 0 ? Props.at(Props.BARREL, 3) : Props.at(k == 1 ? Props.SHRUB : Props.FLOWERBOX, 3, dye()));
        if (!porch && job.kind < 3 && r.nextInt(3) == 0) for (int x = -1; x <= 1; x++) b.set(x, 2, 0, sh((x & 1) == 0 ? WOOL : wool, S_SLOPE + 3));
    }
    /** The trade spills out beside the house. */
    private void yard(Job job, int x1, int d) {
        int x = x1 + 2, z = -d / 2; int[] l = switch (job) { case CARPENTER -> new int[]{Props.LOGPILE, Props.LOGPILE, Props.CRATE}; case FISHER -> new int[]{Props.FISHRACK, Props.FISHRACK, Props.BARREL}; case BEEKEEPER -> new int[]{Props.HIVE, Props.HIVE, Props.HIVE}; case MASON -> new int[]{Props.CRATE, Props.GRINDSTONE, Props.VASES}; case MINER -> new int[]{Props.CRATE, Props.BARREL, Props.LOGPILE}; case POTTER -> new int[]{Props.VASES, Props.VASES, Props.VASES}; case FLORIST -> new int[]{Props.FLOWERBOX, Props.FLOWERBOX, Props.FLOWERBOX}; case HUNTER -> new int[]{Props.FISHRACK, Props.LOGPILE, Props.BONEPILE}; case BAKER -> new int[]{Props.SACKS, Props.LOGPILE}; default -> r.nextInt(3) == 0 ? new int[]{Props.LOGPILE} : new int[0]; };
        for (int i = 0; i < l.length; i++) b.set(x1 + 1, 0, z - 1 + i, Props.at(l[i], 1, dye()));
        int gz = z + l.length + 1; if (own.nextInt(10) < 6 && gz < 0 && b.get(x1 + 1, 0, gz) == AIR && b.get(x1 + 1, 0, gz - 1) == AIR) b.set(x1 + 1, 0, gz, Props.at(job == Job.BEEKEEPER ? Home.id("Bee Bath") : job == Job.FISHER ? Home.id("Otter Dock") : job == Job.FARMER ? one("Duck House", "Berry Barrow", "Apple Arbor") : one("Berry Barrow", "Bee Bath", "Pigeon Loft", "Garden Swing", "Duck House", "Apple Arbor", "Moonflower Lantern"), 1));
    }

    // ------------------------------------------------------------ round houses, towers
    private static boolean in(int x, int z, int q) { return x * x + z * z < (q + .45) * (q + .45); }
    private void drum(int q, int cz, int y0, int y1, int id, int ground) {
        for (int y = y0; y <= y1; y++) for (int z = -q; z <= q; z++) for (int x = -q; x <= q; x++) { if (!in(x, z, q)) continue; boolean edge = !in(x - 1, z, q) || !in(x + 1, z, q) || !in(x, z - 1, q) || !in(x, z + 1, q); b.set(x, y, cz + z, edge ? y == y0 && ground != 0 ? ground : id : AIR); }
    }
    private void disc(int q, int cz, int y, int rim, int id) { for (int z = -q; z <= q; z++) for (int x = -q; x <= q; x++) if (in(x, z, q)) { boolean edge = !in(x - 1, z, q) || !in(x + 1, z, q) || !in(x, z - 1, q) || !in(x, z + 1, q); b.set(x, y, cz + z, edge ? rim : id); } }
    private Plan round(Job job, int q, Roof f) {
        begin(job, job.title); int cz = -q - 1; disc(q, cz, -1, base, floor); drum(q, cz, 0, 2, wall, base); cone(0, cz, q, 3, s == STEPPE ? 1.6 : 1, roof, s == STEPPE ? sh(LOG_OAK, S_FENCE) : sh(roof, S_PILLAR)); Blueprint.door(b, 0, 0, -1, 3); pane(-q, 1, cz, false); pane(q, 1, cz, false); pane(0, 1, cz - q, true);
        int[] l = trade(job); int k = q - 1; thing(l[0], 0, 0, cz - k, 3); p.work = new int[]{0, 0, cz - k + 1, 2}; if (l.length > 1) thing(l[1], k, 0, cz, 0); if (l.length > 2) thing(l[2], k, 0, cz + 1, 0); if (l.length > 3) thing(l[3], 2, 0, cz - k + 1, 3); b.set(0, 0, cz + 1, Props.at(Props.RUG, 3, dye())); b.set(-2, 0, cz + 2, sh(LOG_OAK, S_FENCE)).set(-2, 1, cz + 2, LANTERN);
        beds(job, -k, k, cz, 1); front(job, q); return done(q + 1, 2 * q + 2);
    }
    /** The enchanter's tower: study, library and a room full of light under a steep roof. */
    private Plan spire() {
        begin(Job.ENCHANTER, "Enchanter's Tower"); int q = 4, cz = -5, top = 14 + r.nextInt(3); int stone = s == DESERT ? BR_SAND : s == BLOSSOM ? MARBLE : BR_SLATE; roof = r.nextBoolean() ? ROOF_BLUE : ROOF_TEAL; disc(q, cz, -1, stone, floor); drum(q, cz, 0, top - 1, stone, BR_STONE);
        for (int y = 5; y < top - 2; y += 5) { disc(q, cz, y, RUNESTONE, floor); for (int[] a : new int[][]{{-q, 0}, {q, 0}, {0, -q}}) { pane(a[0], y + 2, cz + a[1], a[0] == 0); pane(a[0], y + 3, cz + a[1], a[0] == 0); } pane(0, y + 2, cz + q, true); } disc(q, cz, top, RUNESTONE, RUNESTONE);
        cone(0, cz, q, top + 1, .62, roof, CRYSTAL_CYAN | PLACED); for (int y = 0; y < top; y++) { b.set(0, y, cz - q, stone); b.set(0, y, cz - q + 1, y <= (top - 3) / 5 * 5 ? LADDER | 2 << 8 : AIR); } Blueprint.door(b, 0, 0, -1, 3); pane(-q, 2, cz, false); pane(q, 2, cz, false);
        b.set(2, 0, cz - 1, Props.at(Props.ALTAR, 0)); p.work = new int[]{1, 0, cz - 1, 1}; b.set(3, 0, cz + 1, Props.at(Props.BOTTLES, 0)).set(-2, 0, cz + 2, Props.at(Props.CAULDRON, 1)).set(2, 0, cz + 2, Props.at(Props.CANDLES, 0)).set(0, 0, cz + 1, Props.at(Props.RUG, 3, 5));
        for (int y = 6; y < top - 2; y += 5) b.set(3, y, cz, SHELF).set(3, y + 1, cz, SHELF).set(3, y, cz + 1, SHELF).set(-3, y, cz, SHELF).set(-3, y + 1, cz, SHELF).set(-3, y, cz - 1, SHELF).set(0, y, cz + 2, Props.at(Props.LECTERN, 2, 5)).set(2, y, cz + 2, Props.at(Props.CANDLES, 0)).set(-2, y, cz + 2, y > 6 ? CRYSTAL_PINK | PLACED : Props.at(Props.TELESCOPE, 3));
        beds(Job.ENCHANTER, -3, 3, cz - 1, 1); b.set(2, 2, 0, Props.at(Props.SIGN, 3, 2)).set(-2, 0, 0, CRYSTAL_CYAN | PLACED); return done(q + 1, 2 * q + 2);
    }
    private Plan observatory() {
        begin(Job.STARGAZER, "Observatory"); int q = 4, cz = -5; roof = ROOF_BLUE; disc(q, cz, -1, base, floor); drum(q, cz, 0, 7, BR_STONE, base); disc(q, cz, 4, post, floor); disc(q, cz, 8, BR_STONE, P_OAK); drum(q, cz, 9, 9, sh(BR_STONE, S_SLAB), 0);
        for (int y = 0; y <= 8; y++) b.set(0, y, cz - q + 1, LADDER | 2 << 8); Blueprint.door(b, 0, 0, -1, 3); for (int y : new int[]{1, 6}) { pane(-q, y, cz, false); pane(q, y, cz, false); } pane(0, 6, cz + q, true); b.set(0, 9, cz, Props.at(Props.TELESCOPE, 3)).set(2, 9, cz + 1, Props.at(Props.CANDLES, 3)).set(-2, 9, cz + 1, Props.at(Props.CHAIR, 1, 2));
        b.set(2, 0, cz - 1, Props.at(Props.MAPTABLE, 0)); p.work = new int[]{1, 0, cz - 1, 1}; b.set(3, 0, cz + 1, SHELF).set(3, 1, cz + 1, LANTERN).set(0, 0, cz + 1, Props.at(Props.RUG, 3, 2)).set(3, 5, cz, SHELF).set(-3, 5, cz, SHELF).set(-3, 6, cz, SHELF).set(0, 5, cz + 2, Props.at(Props.LECTERN, 2, 2)).set(2, 5, cz + 2, LANTERN);
        beds(Job.STARGAZER, -3, 3, cz - 1, 1); front(Job.STARGAZER, q); return done(q + 1, 2 * q + 2);
    }
    private Plan windmill() {
        begin(Job.MILLER, "Windmill"); int cz = -5; disc(4, cz, -1, base, floor); drum(4, cz, 0, 3, base, 0); disc(4, cz, 4, post, floor); drum(3, cz, 4, 9, PLASTER, post); disc(3, cz, 4, post, floor); roof = s == DESERT ? ROOF_TEAL : THATCH; cone(0, cz, 3, 10, .9, roof, 0); Blueprint.door(b, 0, 0, -1, 3); for (int y : new int[]{2, 6}) { pane(y > 4 ? -3 : -4, y, cz, false); pane(y > 4 ? 3 : 4, y, cz, false); }
        b.set(0, 8, cz + 4, LOG_OAK).set(0, 8, cz + 5, sh(M_COPPER, S_PILLAR)); for (int k = 1; k <= 5; k++) { int c = k % 3 == 0 ? sh(WOOL_RED, S_PANEL_X) : sh(WOOL, S_PANEL_X); b.set(k, 8, cz + 5, sh(P_OAK, S_PANEL_X)).set(-k, 8, cz + 5, sh(P_OAK, S_PANEL_X)).set(0, 8 + k, cz + 5, sh(P_OAK, S_PANEL_X)).set(0, 8 - k, cz + 5, sh(P_OAK, S_PANEL_X)); if (k > 1) b.set(k, 9, cz + 5, c).set(-k, 7, cz + 5, c).set(-1, 8 + k, cz + 5, c).set(1, 8 - k, cz + 5, c); }
        b.set(0, 0, cz, Props.at(Props.GRINDSTONE, 3)); p.work = new int[]{0, 0, cz + 1, 2}; b.set(3, 0, cz, Props.at(Props.SACKS, 0)).set(3, 0, cz + 1, Props.at(Props.SACKS, 0)).set(2, 0, cz - 2, Props.at(Props.BARREL, 0)).set(0, 0, cz - 3, Props.at(Props.HAY, 3)).set(-2, 0, cz + 2, sh(LOG_OAK, S_FENCE)).set(-2, 1, cz + 2, LANTERN); beds(Job.MILLER, -3, 3, cz - 1, 1); b.set(3, 0, 0, Props.at(Props.SACKS, 3)).set(-3, 0, 0, Props.at(Props.HAY, 3)); p = done(6, 10); return p;
    }
    private Plan watch() { p = new Plan(); p.job = Job.GUARD; b = p.b = Blueprint.tower().rotated(0); base = BR_STONE; b.set(-2, 0, -4, BED).set(-2, 0, -5, Props.at(Props.RACK, 1)).set(2, 0, -3, Props.at(Props.BARREL, 0)).set(2, 7, -3, Props.at(Props.CHAIR, 0, dyeA)).set(2, 3, 0, Props.at(Props.BANNER, 3, dyeA)).set(-2, 3, 0, Props.at(Props.BANNER, 3, dyeA)); p.beds.add(new int[]{-1, 0, -4, 1}); p.folk.add(Job.GUARD); p.work = new int[]{2, 0, 2, 3}; return done(4, 8); }

    // ------------------------------------------------------------ trades with a building of their own
    /** An open forge under a roof on posts with the smith's home behind it. */
    private Plan smithy() {
        begin(Job.SMITH, "Smithy"); if (roof == THATCH) roof = ROOF_BLUE; int x1 = 5, x0 = -5, z0 = -11, mid = -6; b.fill(x0, -1, z0, x1, -1, -1, COBBLE); b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, mid - 1, floor); Blueprint.walls(b, x0, x1, z0, mid, 0, 2, post, base, wall); b.fill(x0, 0, mid + 1, x1, 2, -1, AIR);
        for (int x : new int[]{x0, x1}) for (int y = 0; y < 3; y++) b.set(x, y, -1, sh(post, S_PILLAR)); Blueprint.door(b, -2, 0, mid, 3); pane(1, 1, mid, true); pane(x0, 1, -9, false); pane(x1, 1, -9, false); pane(0, 1, z0, true); cover(x0, x1, z0, -1, 3, s == DESERT ? Roof.FLAT : s == BLOSSOM ? Roof.PAGODA : Roof.GABLE, wall);
        // the forge: a stone hearth with a tall chimney
        for (int y = 0; y < 3; y++) b.set(4, y, -5, BR_STONE).set(5, y, -5, BR_STONE).set(5, y, -4, BR_STONE).set(5, y, -3, BR_STONE); b.set(4, 0, -4, FURNACE).set(4, 1, -4, FURNACE); for (int y = 0; y < 12; y++) b.set(6, y, -4, BR_STONE); b.set(6, 12, -4, Props.at(Props.BRAZIER, 3));
        /* chains on a beam over the forge, for whatever is too hot or too heavy to hold */ for (int x = x0 + 1; x < x1; x++) if (b.get(x, 3, -4) == AIR) b.set(x, 3, -4, sh(post < 80 || post > 89 ? LOG_OAK : post, S_SLAB_TOP)); for (int x : new int[]{-3, 0, 3}) b.set(x, 2, -4, Props.at(Props.CHAIN, 3));
        b.set(1, 0, -3, Props.at(Props.ANVIL, 3)); p.work = new int[]{1, 0, -4, 3}; b.set(3, 0, -2, Props.at(Props.TROUGH, 0)).set(-3, 0, -5, Props.at(Props.RACK, 3)).set(-4, 0, -5, Props.at(Props.RACK, 3)).set(-4, 0, -3, Props.at(Props.GRINDSTONE, 1)).set(-4, 0, -2, Props.at(Props.CRATE, 1)).set(-4, 1, -2, LANTERN).set(5, 0, -2, Props.at(Props.LOGPILE, 1));
        b.set(3, 0, -9, Props.at(Props.TABLE, 0)).set(3, 1, -9, LANTERN).set(3, 0, -8, Props.at(Props.CHAIR, 2, dyeA)).set(1, 0, -10, CHEST).set(-1, 0, -10, SHELF).set(0, 0, -8, Props.at(Props.RUG, 3, dyeA)); beds(Job.SMITH, -4, 4, -10, 1); b.set(0, 2, 0, Props.at(Props.SIGN, 3, 0)); return done(7, 12);
    }
    private Plan barn() {
        begin(Job.FARMER, "Farm"); if (s == VALE) { wall = WOOL_RED; wall = P_OAK; roof = r.nextBoolean() ? ROOF_RED : THATCH; } int w = 11, d = 9; shell(w, d, 1, s == DESERT ? Roof.FLAT : Roof.GABLE); room(-4, 4, -8, -2, 0, new int[]{Props.TABLE, FURNACE, Props.SACKS, Props.BARREL, Props.CHAIR, SHELF}, 99); beds(Job.FARMER, -4, 4, -8, 2); front(Job.FARMER, 5); b.set(4, 0, 0, Props.at(Props.HAY, 3)).set(3, 0, 0, Props.at(Props.HAY, 3)).set(4, 1, 0, Props.at(Props.HAY, 3)).set(-5, 0, 0, Props.at(Props.TROUGH, 3)); return done(6, 10);
    }
    private Plan inn() {
        begin(Job.INNKEEPER, "Inn"); int w = 13, d = 11, x1 = 6; Roof f = s.shapes[0]; shell(w, d, 2, f); // a bar across the back, tables in front
        for (int x = -2; x <= 3; x++) b.set(x, 0, -8, x == 0 ? Props.at(Props.BREAD, 3) : Props.at(Props.TABLE, 3)); b.set(2, 1, -8, Props.at(Props.CANDLES, 3)).set(-2, 1, -8, Props.at(Props.VASES, 3, dyeA)); for (int x = 0; x <= 4; x++) b.set(x, 0, -10, x == 2 ? Props.at(Props.BOTTLES, 3) : Props.at(Props.BARREL, 3)).set(x, 1, -10, x == 2 ? AIR : x == 0 ? LANTERN : Props.at(Props.BARREL, 3)); p.work = new int[]{1, 0, -9, 3};
        for (int[] t : new int[][]{{-4, -3}, {4, -3}, {4, -5}, {-4, -6}}) { b.set(t[0], 0, t[1], Props.at(Props.TABLE, 3)).set(t[0], 1, t[1], r.nextBoolean() ? LANTERN : Props.at(Props.CANDLES, 3)); b.set(t[0] - 1, 0, t[1], Props.at(Props.CHAIR, 1, dyeA)).set(t[0] + 1, 0, t[1], Props.at(Props.CHAIR, 0, dyeA)); } b.set(0, 0, -4, Props.at(Props.RUG, 3, dyeA)).set(0, 0, -3, Props.at(Props.RUG, 3, dyeA)).set(5, 0, -8, FURNACE).set(5, 1, -8, FURNACE);
        for (int y = 0; y <= 3; y++) b.set(-5, y, -9, LADDER | 2 << 8).set(-5, y, -10, wall); b.set(-5, 4, -9, AIR); for (int x = -3; x <= 3; x += 2) b.set(x, 4, -10, BED).set(x + 1, 4, -10, CHEST).set(x, 4, -8, Props.at(Props.RUG, 3, dye())); b.set(5, 4, -2, LANTERN).set(-5, 4, -2, LANTERN).set(5, 4, -6, SHELF).set(5, 5, -6, SHELF);
        b.set(-3, 0, -10, BED); p.beds.add(new int[]{-3, 0, -9, 3}); p.folk.add(Job.INNKEEPER); b.set(-1, 0, -10, AIR); front(Job.INNKEEPER, 6); b.set(4, 0, 0, Props.at(Props.BARREL, 3)).set(5, 0, 0, Props.at(Props.BARREL, 3)).set(5, 1, 0, Props.at(Props.BARREL, 3)); return done(7, 12);
    }
    /** A market stall under a striped awning; a tent for a travelling merchant stands behind the counter. */
    Plan stall(Job job, boolean tent) {
        begin(job, "Market Stall"); int a = tent ? wool : new int[]{WOOL_RED, WOOL_BLUE, WOOL_GOLD}[r.nextInt(3)], d = tent ? 5 : 3; b.fill(-2, 0, -d, 2, 2, -1, AIR); b.fill(-2, -1, -d, 2, -1, -1, P_OAK); for (int x : new int[]{-2, 2}) for (int z : new int[]{-1, -d}) for (int y = 0; y < 2; y++) b.set(x, y, z, sh(LOG_OAK, S_FENCE)); for (int x = -2; x <= 2; x++) { int c = (x & 1) == 0 ? a : WOOL; b.set(x, 2, -1, sh(c, S_SLOPE + 3)); for (int z = -2; z > -d; z--) b.set(x, 3, z, sh(c, S_SLAB)); b.set(x, 2, -d, sh(c, S_SLOPE + 2)); }
        b.set(-1, 0, -1, Props.at(Props.GOODS, 3, dye())).set(1, 0, -1, Props.at(Props.GOODS, 3, dye())).set(0, 0, -1, Props.at(Props.GOODS, 3, r.nextInt(16))); if (tent) { for (int z = -4; z <= -3; z++) b.set(-2, 0, z, sh(a, S_PANEL_Z)).set(-2, 1, z, sh(a, S_PANEL_Z)); for (int x = -1; x <= 1; x++) b.set(x, 0, -5, sh(a, S_PANEL_X)).set(x, 1, -5, sh(a, S_PANEL_X)); b.set(-1, 0, -4, BED).set(1, 0, -4, CHEST).set(1, 0, -3, LANTERN); p.beds.add(new int[]{0, 0, -4, 3}); p.folk.add(job); } p.work = new int[]{0, 0, -2, 3}; b.set(2, 2, 0, Props.at(Props.SIGN, 3, job.sign < 0 ? 15 : job.sign)); return done(3, d);
    }

    // ------------------------------------------------------------ gates, towers and the guards' quarters
    /** What a town's walls are made of. */ private void masonry() { wall = s == HILL ? BR_SLATE : s == DESERT ? BR_SAND : s == BLOSSOM ? PLASTER : s == FEN || s == GROVE ? BR_MOSSY : s == STEPPE ? BR_CLAY : s == PINE ? COBBLE : BR_STONE; base = s == BLOSSOM ? BR_STONE : s == HILL ? BR_STONE : s == DESERT ? BR_CLAY : COBBLE; roof = s == DESERT || s == BLOSSOM || s == GROVE ? ROOF_TEAL : s == HILL ? ROOF_BLUE : s == VALE ? ROOF_RED : THATCH; }
    /** A gate; the road runs along z and leaves towards +z. The origin is the middle of the passage. */
    Plan gate(int level) {
        begin(Job.GUARD, "Gate"); masonry(); if (level == 2) {
            b.fill(-7, -1, -2, 7, -1, 2, base); for (int m : new int[]{-1, 1}) { int a = m < 0 ? -7 : 3, e = a + 4; for (int y = 0; y <= 8; y++) for (int z = -2; z <= 2; z++) for (int x = a; x <= e; x++) { boolean rim = x == a || x == e || z == -2 || z == 2; b.set(x, y, z, rim ? y == 0 ? base : wall : y == 4 ? floor : y == 8 ? floor : AIR); } int c = a + 2; Blueprint.door(b, c, 0, -2, 2); for (int y = 0; y <= 8; y++) b.set(c + m, y, 1, LADDER | 2 << 8); for (int y = 5; y < 7; y++) b.set(m < 0 ? a : e, y, 0, AIR).set(m < 0 ? e : a, y, 0, AIR); pane(c, 6, 2, true); pane(c, 6, -2, true); pane(c, 2, 2, true);
                if (s == DESERT) { crown(a, e, -2, 2, 9); dome(c, 0, 1, 9, ROOF_TEAL); } else if (s == HILL || s == VALE) crown(a, e, -2, 2, 9); else { b.fill(a, 9, -2, e, 9, 2, AIR); for (int x : new int[]{a, e}) for (int z : new int[]{-2, 2}) b.set(x, 9, z, sh(post, S_PILLAR)).set(x, 10, z, sh(post, S_PILLAR)); hip(a, e, -2, 2, 11, 1, 99); } b.set(c, s == HILL || s == VALE ? 9 : 14, 0, Props.at(Props.PENNANT, 1, dyeA | 0)); b.set(c, 4, 3, Props.at(Props.BANNER, 3, dyeA)).set(c - m, 1, 3, Props.at(Props.WALL_LAMP, 3)); }
            for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) { for (int y = 0; y < 4; y++) b.set(x, y, z, AIR); b.set(x, 4, z, Math.abs(z) == 2 ? wall : floor); if (Math.abs(z) == 2) { b.set(x, 5, z, wall); if (z == 2 && (x & 1) == 0) b.set(x, 6, z, wall); else b.set(x, 6, z, AIR); } else b.set(x, 5, z, AIR).set(x, 6, z, AIR); } for (int z = -2; z <= 2; z += 4) b.set(-2, 3, z, sh(wall, S_STAIR_TOP + 0)).set(2, 3, z, sh(wall, S_STAIR_TOP + 1));
            for (int x = -2; x <= 2; x++) { b.set(x, 3, 1, Props.at(Props.BARS, 3)); for (int y = 0; y < 3; y++) p.bars.add(new int[]{x, y, 1, Props.at(Props.BARS, 3)}); } b.set(-2, 2, -1, Props.at(Props.WALL_LAMP, 1)).set(2, 2, -1, Props.at(Props.WALL_LAMP, 0)); for (int x : new int[]{-2, 2}) for (int y = 2; y < 4; y++) b.set(x, y, 0, Props.at(Props.CHAIN, 3)); p.x0 = -7; p.x1 = 7; p.z0 = -3; p.z1 = 3;
        } else if (level == 1) {
            boolean stone = s == HILL || s == DESERT || s == BLOSSOM; int leg = stone ? wall : post < 80 || post > 89 ? LOG_OAK : post; b.fill(-5, -1, -1, 5, -1, 1, base); for (int m : new int[]{-1, 1}) for (int y = 0; y < 5; y++) for (int x = 3; x <= 5; x++) for (int z = -1; z <= 1; z++) b.set(m * x, y, z, stone ? y == 0 ? base : wall : x == 4 && z == 0 || y == 0 ? y == 0 ? base : P_OAK : (x == 4) ? P_OAK : z == 0 ? P_OAK : leg);
            for (int x = -2; x <= 2; x++) for (int z = -1; z <= 1; z++) { for (int y = 0; y < 4; y++) b.set(x, y, z, AIR); b.set(x, 4, z, floor); } for (int x = -5; x <= 5; x++) for (int z = -1; z <= 1; z++) { boolean rim = Math.abs(x) == 5 || z != 0; b.set(x, 5, z, rim ? sh(LOG_OAK, S_FENCE) : AIR).set(x, 6, z, AIR); if (z != 0 && Math.abs(x) < 3) b.set(x, 3, z, sh(leg, S_SLAB_TOP)); }
            for (int x : new int[]{-5, 5}) for (int z : new int[]{-1, 1}) b.set(x, 5, z, sh(stone ? LOG_OAK : leg, S_PILLAR)).set(x, 6, z, sh(stone ? LOG_OAK : leg, S_PILLAR)); gable(-5, 5, -1, 1, 7, true, 0); for (int x = -4; x <= 4; x++) b.set(x, 7, 0, AIR); b.set(4, 5, 0, LADDER | 1 << 8); for (int m : new int[]{-1, 1}) b.set(m * 4, 2, 2, Props.at(Props.BANNER, 3, dyeA)).set(m * 3, 3, 2, Props.at(Props.WALL_LAMP, 3)).set(m * 3, 2, -2, Props.at(Props.WALL_LAMP, 2));
            for (int y = 0; y < 5; y++) b.set(4, y, -2, LADDER | 2 << 8); b.set(4, 5, -1, AIR).set(4, 5, 0, AIR); for (int x = -2; x <= 2; x++) for (int y = 0; y < 3; y++) p.bars.add(new int[]{x, y, 0, sh(P_OAK, S_PANEL_X)}); p.x0 = -5; p.x1 = 5; p.z0 = -2; p.z1 = 2;
        } else {
            int leg = s == HILL || s == DESERT || s == BLOSSOM ? wall : LOG_OAK; for (int m : new int[]{-1, 1}) { b.set(3 * m, -1, 0, base).set(2 * m, -1, 0, base); for (int y = 0; y < 3; y++) b.set(2 * m, y, 0, leg); b.set(3 * m, 0, 0, leg == LOG_OAK ? sh(leg, S_FENCE) : leg).set(2 * m, 1, 1, Props.at(Props.WALL_LAMP, 3)); } for (int x = -3; x <= 3; x++) b.set(x, 3, 0, sh(s == BLOSSOM ? ROOF_TEAL : trim, S_SLAB)); for (int x = -1; x <= 1; x++) { b.set(x, -1, 0, base); for (int y = 0; y < 3; y++) b.set(x, y, 0, AIR); p.bars.add(new int[]{x, 0, 0, sh(LOG_OAK, S_FENCE)}); } p.x0 = -3; p.x1 = 3; p.z0 = p.z1 = 0;
        } return p;
    }
    private void crown(int x0, int x1, int z0, int z1, int y) { for (int x = x0; x <= x1; x++) for (int z = z0; z <= z1; z++) { boolean e = x == x0 || x == x1 || z == z0 || z == z1; b.set(x, y, z, e ? wall : AIR); b.set(x, y + 1, z, e && (x + z & 1) == 0 ? wall : AIR); } }
    /** A tower at a corner of the wall, with the door towards -z; h is the height of the walkway. */
    Plan turret(int level, int h) {
        begin(Job.GUARD, "Watchtower"); masonry(); if (level == 2) {
            disc(2, 0, -1, base, base); drum(2, 0, 0, h + 3, wall, base); disc(2, 0, h - 1, wall, floor); disc(2, 0, h + 3, wall, floor); Blueprint.door(b, 0, 0, -2, 2); for (int y = 0; y <= h + 3; y++) b.set(-1, y, 1, LADDER | 2 << 8); for (int[] q : new int[][]{{-2, 0}, {2, 0}, {0, -2}}) b.set(q[0], h, q[1], AIR).set(q[0], h + 1, q[1], AIR); pane(0, h + 1, 2, true); for (int y = 2; y < h - 1; y += 3) pane(0, y, 2, true); b.set(1, 1, 1, AIR).set(1, h, 1, LANTERN).set(1, 0, 1, Props.at(Props.BARREL, 0));
            if (r.nextBoolean()) cone(0, 0, 2, h + 4, .8, roof, Props.at(Props.PENNANT, 1, dyeA)); else { for (int z = -2; z <= 2; z++) for (int x = -2; x <= 2; x++) if (in(x, z, 2) && (!in(x - 1, z, 2) || !in(x + 1, z, 2) || !in(x, z - 1, 2) || !in(x, z + 1, 2))) b.set(x, h + 4, z, (x + z & 1) == 0 ? wall : sh(wall, S_SLAB)); b.set(0, h + 4, 0, Props.at(Props.PENNANT, 1, dyeB)); }
        } else {
            int leg = LOG_OAK, y1 = h + 1; if (post >= 80 && post <= 89) leg = post; for (int x : new int[]{-1, 1}) for (int z : new int[]{-1, 1}) { b.set(x, -1, z, base); for (int y = 0; y < y1 + 3; y++) b.set(x, y, z, sh(leg, S_PILLAR)); } for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) { b.set(x, y1, z, floor); if (x != 0 && z != 0) continue; for (int y = 0; y < y1; y++) b.set(x, y, z, AIR); b.set(x, y1 + 1, z, x == 0 && z == 0 ? AIR : sh(leg, S_FENCE)).set(x, y1 + 2, z, AIR); } for (int y = 0; y <= y1; y++) b.set(0, y, 0, LADDER | 3 << 8); for (int y = 0; y <= y1; y++) b.set(0, y, 1, sh(leg, y % 2 == 0 ? S_SLAB_TOP : S_SLAB)); hip(-1, 1, -1, 1, y1 + 3, 1, 99); b.set(0, y1 + 1, 0, AIR); b.set(1, y1, -2, Props.at(Props.WALL_LAMP, 2));
        } p.x0 = p.z0 = -3; p.x1 = p.z1 = 3; return p;
    }
    /** Where the guards sleep: rows of beds, weapon racks and a yard with straw men to fight. */
    Plan barracks(int n) {
        begin(Job.GUARD, "Barracks"); int half = n / 2, d = 9, w = Math.max(9, half * 4 + 1), x1 = w / 2; shell(w, d, 1, s == DESERT ? Roof.FLAT : Roof.GABLE); for (int i = 0; i < n; i++) { int x = -x1 + 1 + i % half * 4, z = i < half ? -d + 1 : -3; if (Math.abs(x) < 1 && z == -3) x++; b.set(x, 0, z, BED).set(x + 1, 0, z, AIR).set(x + 1, 1, z, AIR); p.beds.add(new int[]{x + 1, 0, z, 1}); p.folk.add(Job.GUARD); if (x + 2 < x1 && b.get(x + 2, 0, z) == AIR && z != -3) b.set(x + 2, 0, z, r.nextBoolean() ? CHEST : Props.at(Props.RACK, 3)); }
        b.set(0, 0, -5, Props.at(Props.TABLE, 3)).set(0, 1, -5, LANTERN).set(-1, 0, -5, Props.at(Props.CHAIR, 1, dyeA)).set(1, 0, -5, Props.at(Props.CHAIR, 0, dyeA)); front(Job.GUARD, x1); b.set(x1, 1, 0, Props.at(Props.BANNER, 3, dyeA)).set(-x1, 1, 0, Props.at(Props.BANNER, 3, dyeA)); for (int z = -6; z <= -2; z += 2) b.set(x1 + 1, 0, z, Props.at(z == -4 ? Props.RACK : Props.DUMMY, 1, 11)); return done(x1 + 1, d + 1);
    }

    // ------------------------------------------------------------ main halls
    /** The seat of the village: elder, scribe and guards live here. Every region has its own kind. */
    private Plan hall() {
        begin(Job.ELDER, "Main Hall"); int w = 15, d = 17, x1 = 7, h = 5; Roof f = s.hall; if (f == Roof.GABLE && roof == THATCH && s == VALE) roof = ROOF_RED; if (s == STEPPE) { wall = TIMBER; roof = WOOL_RED; } int x0 = -x1, z0 = -d, z1 = -1; b.fill(x0, -1, z0, x1, -1, z1, base); b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, base == MARBLE ? MARBLE : floor);
        Blueprint.walls(b, x0, x1, z0, z1, 0, h - 1, post, base, wall); for (int z = z0 + 4; z < z1; z += 4) for (int x : new int[]{x0, x1}) for (int y = 0; y < h; y++) b.set(x, y, z, post); for (int x : new int[]{-3, 3}) for (int y = 0; y < h; y++) b.set(x, y, z1, post).set(x, y, z0, post); for (int z = z0 + 2; z < z1 - 1; z += 4) for (int x : new int[]{x0, x1}) { pane(x, 2, z, false); pane(x, 3, z, false); } for (int x : new int[]{-5, 5}) { pane(x, 2, z1, true); pane(x, 3, z1, true); pane(x, 2, z0, true); }
        switch (f) {
            case GABLE -> { gable(x0, x1, z0, z1, h, false, wall); for (int x : new int[]{-1, 0, 1}) for (int y = h + 1; y < h + 4 - Math.abs(x); y++) pane(x, y, z1, true); for (int z = z0 + 4; z < z1; z += 4) for (int x = x0 + 1; x < x1; x++) b.set(x, h, z, sh(post, S_SLAB_TOP)); }
            case PAGODA -> { eaves(x0, x1, z0, z1, h); hip(x0, x1, z0, z1, h, 1, 3); int a = x0 + 3, c = z0 + 3, g = z1 - 3; for (int y = h + 2; y < h + 5; y++) for (int z = c; z <= g; z++) for (int x = a; x <= -a; x++) { boolean ex = x == a || x == -a, ez = z == c || z == g; b.set(x, y, z, ex && ez ? post : ex || ez ? y == h + 3 && (x + z & 1) == 0 ? sh(GLASS, ex ? S_PANEL_Z : S_PANEL_X) : wall : AIR); } eaves(a, -a, c, g, h + 5); hip(a, -a, c, g, h + 5, 1, 99); }
            case HIP -> { flat(x0, x1, z0, z1, h); for (int cx : new int[]{x0, x1}) for (int cz : new int[]{z0, z1}) { for (int y = -1; y < h + 4; y++) for (int z = -1; z <= 1; z++) for (int x = -1; x <= 1; x++) b.set(cx + x, y, cz + z, x == 0 && z == 0 && y > h ? AIR : BR_STONE); hip(cx - 1, cx + 1, cz - 1, cz + 1, h + 4, 1, 99); pane(cx, h + 2, cz + (cz == z1 ? 1 : -1), true); } int a = -4, c = -13, g = -5; for (int y = h + 1; y < h + 4; y++) for (int z = c; z <= g; z++) for (int x = a; x <= -a; x++) { boolean ex = x == a || x == -a, ez = z == c || z == g; b.set(x, y, z, ex || ez ? y == h + 2 && (x + z) % 2 == 0 && !(ex && ez) ? sh(GLASS, ex ? S_PANEL_Z : S_PANEL_X) : BR_STONE : AIR); } hip(a, -a, c, g, h + 4, 1, 99); b.fill(a + 1, h, c + 1, -a - 1, h, g - 1, AIR); }
            default -> { flat(x0, x1, z0, z1, h); int cz = (z0 + z1) / 2; disc(6, cz, h, BR_SAND, AIR); drum(6, cz, h + 1, h + 2, wall, 0); for (int[] a : new int[][]{{-6, 0}, {6, 0}, {0, -6}, {0, 6}}) pane(a[0], h + 1, cz + a[1], a[0] == 0); dome(0, cz, 6, h + 3, ROOF_TEAL); for (int cx : new int[]{x0, x1}) for (int z : new int[]{z0, z1}) { for (int y = 0; y < h + 3; y++) b.set(cx, y, z, post); dome(cx, z, 1, h + 3, ROOF_TEAL); } }
        }
        // porch, banners and lamps
        b.fill(-3, 0, 0, 3, h - 1, 3, AIR); b.fill(-3, -1, 0, 3, -1, 3, base); for (int x : new int[]{-3, 3}) for (int y = 0; y < 4; y++) b.set(x, y, 3, sh(base == MARBLE || s == DESERT ? MARBLE : post, S_PILLAR)); for (int x = -4; x <= 4; x++) for (int z = 0; z <= 4; z++) b.set(x, 4, z, sh(z == 4 || Math.abs(x) == 4 ? roof : floor, S_SLAB)); Blueprint.door(b, 0, 0, z1, 3); for (int x : new int[]{-1, 1}) b.set(x, 1, z1, sh(GLASS, S_PANEL_X)).set(x, 0, z1, post); for (int x : new int[]{-5, 5}) b.set(x, 1, 0, Props.at(Props.BANNER, 3, dyeA)); for (int x : new int[]{-2, 2}) b.set(x, 0, 3, Props.at(Props.BRAZIER, 3));
        // inside: a red carpet to the high seat, long tables, a map table, and chambers at the back
        for (int z = -2; z >= z0 + 3; z--) b.set(0, 0, z, Props.at(Props.RUG, 3, dyeA)); b.set(0, 0, z0 + 1, Props.at(Props.THRONE, 3, dyeA)); p.work = new int[]{0, 0, z0 + 2, 3}; for (int x : new int[]{-2, 2}) b.set(x, 0, z0 + 1, Props.at(Props.BRAZIER, 3)).set(x, 2, z0 + 1, Props.at(Props.BANNER, 3, x < 0 ? dyeA : dyeB));
        for (int x : new int[]{-4, 4}) for (int z = -9; z <= -4; z++) { b.set(x, 0, z, Props.at(Props.TABLE, 3)); b.set(x - 1, 0, z, Props.at(Props.CHAIR, 1, dyeA)).set(x + 1, 0, z, Props.at(Props.CHAIR, 0, dyeA)); if (z % 2 == 0) b.set(x, 1, z, z == -6 ? Props.at(Props.CANDLES, 3) : LANTERN); } b.set(-6, 0, -2, Props.at(Props.LECTERN, 3, dyeB)).set(6, 0, -2, Props.at(Props.MAPTABLE, 3)).set(-6, 2, -8, Props.at(Props.BANNER, 1, dyeB)).set(6, 2, -8, Props.at(Props.BANNER, 0, dyeB));
        int q = z0 + 5; for (int x = 3; x <= 6; x++) for (int y = 0; y < 3; y++) if (x != 4 || y > 1) b.set(x, y, q, y == 2 ? sh(post, S_CUBE) : wall).set(-x, y, q, y == 2 ? post : wall); for (int z = z0 + 1; z < q; z++) for (int y = 0; y < 3; y++) b.set(3, y, z, wall).set(-3, y, z, wall);
        for (int x : new int[]{-6, 6}) { b.set(x, 0, z0 + 1, BED).set(x, 0, z0 + 3, BED); int o = x < 0 ? 1 : -1; p.beds.add(new int[]{x + o, 0, z0 + 1, x < 0 ? 1 : 0}); p.beds.add(new int[]{x + o, 0, z0 + 3, x < 0 ? 1 : 0}); b.set(x + 2 * o, 0, z0 + 1, x < 0 ? SHELF : CHEST).set(x + 2 * o, 1, z0 + 1, LANTERN); } p.folk.addAll(List.of(Job.ELDER, Job.SCRIBE, Job.GUARD, Job.GUARD)); p.z1 = 4; return done(9, 18);
    }

    /** Where the ruler of a big town lives: two tall floors between two towers, a terrace on pillars, a great room with a stair, chambers, a library and a study. */
    private Plan manor() {
        begin(Job.RULER, "Manor"); if (roof == THATCH) roof = s == PINE ? ROOF_BLUE : s == FEN || s == GROVE ? ROOF_TEAL : s == STEPPE ? WOOL_RED : ROOF_RED; if (wall == WOOL || wall == LOG_PINE) wall = s == PINE ? P_PINE : PLASTER; base = s == DESERT ? BR_SAND : s == PINE || s == STEPPE ? BR_STONE : s == HILL ? BR_SLATE : MARBLE;
        Roof f = s == DESERT ? Roof.FLAT : s == BLOSSOM || s == GROVE ? Roof.PAGODA : s == HILL ? Roof.HIP : Roof.GABLE; int x1 = 8, z0 = -13, fz = f == Roof.FLAT ? -1 : 0; shell(17, 13, 2, f);
        // two towers at the front corners, with a lamp behind their slits
        int t = s == DESERT ? BR_SAND : s == PINE || s == FEN ? COBBLE : BR_STONE; for (int c : new int[]{-x1, x1}) { for (int y = -1; y < 9; y++) for (int z = -2; z <= 0; z++) for (int x = c - 1; x <= c + 1; x++) b.set(x, y, z, y == 3 || y == 8 ? base : t); for (int y : new int[]{1, 5}) { b.set(c, y, -1, LANTERN); pane(c, y, 0, true); b.set(c + (c < 0 ? -1 : 1), y, -1, sh(GLASS, S_PANEL_Z)); } if (f == Roof.FLAT) { b.fill(c - 1, 9, -2, c + 1, 9, 0, base); dome(c, -1, 1, 10, ROOF_TEAL); } else hip(c - 1, c + 1, -2, 0, 9, 1, 99); }
        // the terrace on pillars, with a door from the floor above
        b.fill(-3, -1, 0, 3, -1, 3, base); for (int x : new int[]{-3, 3}) for (int y = 0; y < 3; y++) b.set(x, y, 3, sh(base == BR_SLATE ? BR_STONE : base, S_PILLAR)); for (int z = fz + 1; z <= 3; z++) for (int x = -3; x <= 3; x++) { boolean e = z == 3 || Math.abs(x) == 3; b.set(x, 3, z, sh(e ? base : floor, S_SLAB_TOP)); b.set(x, 4, z, e ? sh(LOG_OAK, S_FENCE) : AIR); } for (int x : new int[]{-3, 3}) b.set(x, 5, 3, LANTERN); Blueprint.door(b, 0, 4, fz, 3); for (int x : new int[]{-2, 2}) b.set(x, 4, 2, Props.at(Props.SHRUB, 3, dye()));
        // hedges, flowers and banners along the front
        for (int o : new int[]{-1, 1}) { for (int x = 4; x <= 8; x++) for (int z = 1; z <= 3; z++) b.set(o * x, -1, z, GRASS); int leaf = s == BLOSSOM ? L_CHERRY : s == PINE ? L_PINE : L_OAK; if (s != DESERT) for (int x = 4; x <= 8; x++) b.set(o * x, 0, 3, leaf); for (int x = 4; x <= 7; x++) b.set(o * x, 0, 1, new int[]{FL_RED, FL_WHITE, FL_YELLOW, FL_BLUE}[(x + (o > 0 ? 1 : 0)) & 3]); b.set(o * 5, 1, 0, Props.at(Props.BANNER, 3, o < 0 ? dyeA : dyeB)); b.set(o * 3, 0, 1, Props.at(Props.BRAZIER, 3)); p.posts.add(new int[]{o * 2, 0, 3, 3}); }
        // the great room: a carpet to the high seat between two walls of chambers
        b.fill(-2, -1, z0 + 1, 2, -1, -2, base == BR_SLATE ? BR_STONE : base); for (int z = -2; z >= z0 + 3; z--) b.set(0, 0, z, Props.at(Props.RUG, 3, dyeA)); b.set(0, 0, z0 + 1, Props.at(Props.THRONE, 3, dyeA)); p.work = new int[]{0, 0, z0 + 2, 3}; for (int x : new int[]{-2, 2}) b.set(x, 0, z0 + 1, Props.at(Props.BRAZIER, 3)).set(x, 2, z0 + 1, Props.at(Props.BANNER, 3, x < 0 ? dyeA : dyeB));
        for (int o : new int[]{-1, 1}) { for (int y = 0; y < 3; y++) { for (int z = z0 + 1; z <= -8; z++) b.set(o * 3, y, z, z == -8 ? post : wall); for (int x = 4; x <= 7; x++) if (x != 5 || y > 1) b.set(o * x, y, -8, y == 2 ? post : wall); } b.set(o * 2, 1, -8, AIR); }
        for (int o : new int[]{-1, 1}) { b.set(o * 7, 0, -12, BED).set(o * 7, 0, -10, BED); p.beds.add(new int[]{o * 6, 0, -12, o < 0 ? 1 : 0}); p.beds.add(new int[]{o * 6, 0, -10, o < 0 ? 1 : 0}); b.set(o * 4, 0, -12, o < 0 ? SHELF : CHEST).set(o * 4, 1, -12, LANTERN); if (o < 0) b.set(-5, 0, -12, CHEST); else b.set(4, 0, -10, Props.at(Props.RACK, 1)); } p.folk.addAll(List.of(Job.RULER, Job.VILLAGER, Job.GUARD, Job.GUARD));
        // a long table on one side, a stair and books on the other
        for (int z = -6; z <= -3; z++) { b.set(5, 0, z, Props.at(Props.TABLE, 3)).set(4, 0, z, Props.at(Props.CHAIR, 1, dyeA)).set(6, 0, z, Props.at(Props.CHAIR, 0, dyeA)); b.set(5, 1, z, z == -3 ? Props.at(Props.VASES, 3, dyeB) : z == -5 ? Props.at(Props.CANDLES, 3) : z == -6 ? LANTERN : Props.at(Props.BREAD, 3)); }
        for (int k = 0; k < 4; k++) { b.set(-7, k, -3 - k, sh(floor, S_STAIR + 3)); for (int y = 0; y < k; y++) b.set(-7, y, -3 - k, floor); if (k == 1 || k == 2) b.set(-7, 3, -3 - k, AIR); if (k < 3) b.set(-6, 4, -3 - k, sh(LOG_OAK, S_FENCE)); } b.set(-7, 4, -2, sh(LOG_OAK, S_FENCE)); b.set(-6, 0, -7, SHELF).set(-6, 1, -7, SHELF).set(-4, 0, -7, SHELF).set(-4, 1, -7, LANTERN).set(-4, 0, -3, Props.at(Props.MAPTABLE, 3));
        // upstairs: a study, a harp and what the town has saved
        for (int x = -2; x <= 2; x++) for (int z = -7; z <= -5; z++) b.set(x, 4, z, Props.at(Props.RUG, 3, dyeB)); b.set(0, 4, -12, SHELF).set(0, 5, -12, SHELF).set(-2, 4, -12, SHELF).set(-2, 5, -12, LANTERN).set(2, 4, -12, SHELF).set(2, 5, -12, SHELF).set(0, 4, -9, Props.at(Props.TABLE, 3)).set(0, 5, -9, Props.at(Props.CANDLES, 3)).set(0, 4, -10, Props.at(Props.CHAIR, 3, dyeA)).set(6, 4, -12, CHEST).set(4, 4, -12, CHEST).set(7, 4, -9, Props.at(Props.HARP, 0)).set(-7, 4, -12, Props.at(Props.VASES, 1, dyeA)).set(-6, 4, -10, Props.at(Props.LECTERN, 1, dyeB)).set(6, 4, -4, Props.at(Props.TABLE, 0)).set(6, 5, -4, LANTERN).set(5, 4, -4, Props.at(Props.CHAIR, 1, dyeB)).set(4, 4, -2, Props.at(Props.SHRUB, 3, dye()));
        p.z1 = 4; return done(10, 14);
    }

    // ------------------------------------------------------------ the middle of the village
    /** What stands on the village square: a well, a fountain, the founder's statue, a bell or a garden. */
    Plan centre(int kind) {
        begin(Job.VILLAGER, "Square"); int q = 5; for (int z = -q; z <= q; z++) for (int x = -q; x <= q; x++) if (in(x, z, q)) { b.set(x, -1, z, (x * x + z * z) > 17 && (x * x + z * z) < 24 ? base == COBBLE ? BR_STONE : COBBLE : base); for (int y = 0; y < 4; y++) b.set(x, y, z, AIR); }
        switch (kind) {
            case 0 -> { b.fill(-1, 0, -1, 1, 0, 1, BR_STONE); b.set(0, 0, 0, WATER).set(0, -1, 0, WATER).set(0, -2, 0, BR_STONE); for (int x : new int[]{-1, 1}) for (int y = 1; y < 3; y++) b.set(x, y, 0, sh(LOG_OAK, S_FENCE)); hip(-1, 1, -1, 1, 3, 0, 9); b.set(0, 3, 0, sh(LOG_OAK, S_SLAB_TOP)); for (int y = 1; y < 3; y++) b.set(0, y, 0, Props.at(Props.CHAIN, 3)); }
            case 1 -> { for (int z = -3; z <= 3; z++) for (int x = -3; x <= 3; x++) if (in(x, z, 3)) { boolean e = !in(x - 1, z, 3) || !in(x + 1, z, 3) || !in(x, z - 1, 3) || !in(x, z + 1, 3); b.set(x, 0, z, e ? sh(MARBLE, S_SLAB) : WATER).set(x, -1, z, MARBLE); } b.set(0, 0, 0, MARBLE).set(0, 1, 0, sh(MARBLE, S_PILLAR)).set(0, 2, 0, MARBLE).set(0, 3, 0, CRYSTAL_CYAN | PLACED); }
            case 2 -> { b.set(0, 0, 0, Props.at(Props.STATUE, 3, dyeA)); for (int[] a : new int[][]{{-3, 0, 1}, {3, 0, 0}, {0, -3, 2}, {0, 3, 3}}) b.set(a[0], 0, a[1], Props.at(Props.FLOWERBOX, a[2], dyeA)); }
            case 3 -> { b.fill(-1, 0, -1, 1, 0, 1, sh(base, S_SLAB)); b.set(0, 0, 0, base).set(0, 1, 0, Props.at(Props.BELL, 3)); for (int x : new int[]{-1, 1}) b.set(x, 0, 0, base); }
            default -> { for (int[] a : new int[][]{{-3, -3}, {3, -3}, {-3, 3}, {3, 3}}) { b.set(a[0], 0, a[1], MARBLE).set(a[0], 1, a[1], Props.at(Props.SHRUB, 3, dye())); } for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) if (x != 0 || z != 0) b.set(x, 0, z, Props.at(Props.FLOWERBOX, x == -1 ? 0 : x == 1 ? 1 : z < 0 ? 2 : 3, dye())); b.set(0, 0, 0, MARBLE).set(0, 1, 0, Props.at(Props.BRAZIER, 3)); }
        }
        int k = 0; for (int[] a : new int[][]{{-4, -2, 1}, {4, 2, 0}, {-2, 4, 2}, {2, -4, 3}}) b.set(a[0], 0, a[1], k++ % 2 == 0 ? Props.at(Props.LAMPPOST, a[2]) : Props.at(Props.CHAIR, a[2] ^ 1, dyeA)); p.x0 = p.z0 = -q; p.x1 = p.z1 = q; return p;
    }
}
