package hp;

import static hp.Blocks.*;

import java.util.*;

/** Looks for villages around the start in every kind of world and checks that each one is complete. TownTest [seed] [villages per world]. */
public class TownTest {
    private static final Job[] MUST = {Job.ELDER, Job.SMITH, Job.FARMER, Job.ENCHANTER, Job.MERCHANT};

    public static void main(String[] a) {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337, want = a.length > 1 ? Integer.parseInt(a[1]) : 14; int only = Integer.getInteger("style", -1), bad = Arrays.stream(Lands.values()).filter(l -> only < 0 || l.ordinal() == only).parallel().mapToInt(l -> world(seed, l, want)).sum(); System.out.println(bad + " villages incomplete"); System.exit(bad > 0 ? 1 : 0);
    }

    /** Marks the lair of a town as read or as beaten. */ public static void flags(Game g, Town.Site q, boolean read) { Dungeon.Site s = g.world.gen().deep(0, Math.floorDiv(q.x, g.world.main.spacing()), Math.floorDiv(q.z, g.world.main.spacing())); g.delve.deed(s).flags |= read ? Delve.READ : Delve.WON; }
    /** A leaf is found, or a place is put right in peace. */ public static void leaf(Game g, boolean peace) { if (peace) g.leaves.peace(); else g.leaves.leaf(); }

    /** Tries the way from every bed of a loaded village to the place of work and to the square: {found, tried}. */
    /** The record of the first one with this job in a settlement: bed, work, job. */
    public static int[] lives(Game g, Town.Site q, Job j) {
        for (int[] n : g.world.main.feature(0, Math.floorDiv(q.x, g.world.main.spacing()), Math.floorDiv(q.z, g.world.main.spacing())).npcs) if (Job.of(n[7]) == j) return n; return null;
    }
    public static int[] ways(Game g, Town.Site q) {
        Gen.Feature f = g.world.main.feature(0, Math.floorDiv(q.x, g.world.main.spacing()), Math.floorDiv(q.z, g.world.main.spacing())); double[] square = f.town.spots.get(0); int bad = 0, n = 0; long t0 = System.nanoTime(), cells = 0;
        for (int[] p : f.npcs) {
            double[] bed = {p[0] + .5, p[1], p[2] + .5}, work = p[4] < 0 ? null : new double[]{p[3] + .5, p[4], p[5] + .5};
            for (double[] to : new double[][]{work, square}) {
                if (to == null || !g.world.ready(to[0], to[2]) || !g.world.ready(bed[0], bed[2])) continue; double y = g.world.floor(bed[0], bed[1] + 1.2, bed[2]); Route r = new Route(g.world, bed[0], y, bed[2], to); while (!r.done) cells += r.step(100000); n++;
                if (r.way == null) { bad++; System.out.printf("        no way for %s from bed %.0f %.0f %.0f (floor %.1f) to %s %.0f %.0f %.0f, %s%n", Job.of(p[7]), bed[0], bed[1], bed[2], y, to == square ? "the square" : "work", to[0], to[1], to[2], r.note()); }
            }
        }
        System.out.printf("        %d cells searched, %.2f ms per 1000%n", cells, (System.nanoTime() - t0) / 1e3 / Math.max(1, cells)); return new int[]{n - bad, n};
    }

    /** The next big town, with lizard folk or without: its place, or null. */
    public static Town.Site big(Game g, double x, double z, boolean mixed) { Gen q = g.world.main; Town.Site b = null; double bd = 1e18; for (int i = -5; i < 5; i++) for (int j = -5; j < 5; j++) { Town.Site s = q.site(i, j); if (s == null || s.size < 2) continue; double d = Math.hypot(s.x - x, s.z - z); if (d < bd && q.townAt(s.x, s.z, 5).mixed == mixed) { bd = d; b = s; } } return b; }
    /** The manor: where its door is and which way it looks (dx, dz). */
    public static double[] manor(Town t) { for (Town.Lot l : t.lots) if (l.p.job == Job.RULER) { int[] w = l.p.work; double k = Math.hypot(w[0], w[2]); return new double[]{l.x + .5, l.y, l.z + .5, Math.round(-w[0] / k), Math.round(-w[2] / k)}; } return null; }
    public static String state(Game g, Town t) { return Court.state(g, t); }
    public static List<int[]> missing(Game g, Town t) { return g.missing(t); }
    /** What is talked about here today. */
    public static Set<String> talk(Game g, Mob m) { Set<String> s = new LinkedHashSet<>(); for (int i = 0; i < 300; i++) { String q = g.gossip.tell(m, null, i % 7); if (q != null) s.add(q); } return s; }
    public static String told(Game g, Mob m, int k) { return g.gossip.told(m, k); }

    public static Bag chest(Game g, int[] p) { return g.chest(p[0], p[1], p[2]); }
    /** The gates of the town around the hero: x, y, z, side, shut or not. */
    public static int[][] gates(Game g) { Town t = g.watch.town(); if (t == null || t.ward == null) return new int[0][]; int[][] r = new int[t.ward.gates.size()][]; for (int i = 0; i < r.length; i++) { Ward.Gate o = t.ward.gates.get(i); boolean shut = false; for (int[] b : o.bars) shut |= g.world.get(b[0], b[1], b[2]) == b[3]; r[i] = new int[]{o.x, o.y, o.z, o.side, shut ? 1 : 0, o.bars.get(0)[0], o.bars.get(0)[1], o.bars.get(0)[2], t.ward.level}; } return r; }
    public static int[] raidGate(Game g) { Ward.Gate o = g.watch.at; return o == null ? null : new int[]{o.x, o.y, o.z, o.side}; }
    /** Raiders and guards in a few words. */
    public static String raid(Game g) { StringBuilder s = new StringBuilder(); int folk = 0; for (Mob m : g.mobs) if (m.life != null) { folk++; if (m.life.job == Job.GUARD) s.append(String.format(" G(%.0f %.0f %.0f d%d%s%s)", m.m.x(), m.m.y(), m.m.z(), m.life.duty(), m.target() != null ? "!" : "", m.dead() ? "x" : "")); } else if (m.march != null) s.append(String.format(" %s(%.0f %.0f %.0f hp%.0f%s%s)", m.kind, m.m.x(), m.m.y(), m.m.z(), m.hp(), m.target() != null ? "!" : "", m.dead() ? "x" : "")); return folk + " people;" + s; }
    public static boolean knock(Game g, int[] o) { return g.watch.knock(o[5], o[6], o[7]); }
    /** Is a house enclosed? Walks outwards from its door over open ground and must not get away except through a gate. */
    private static boolean inside(Town v, Town.Lot q) {
        ArrayDeque<int[]> d = new ArrayDeque<>(); HashSet<Long> seen = new HashSet<>(); d.add(new int[]{q.x, q.z}); seen.add(Settle.key(q.x, q.z)); while (!d.isEmpty()) { int[] c = d.poll(); if (Math.hypot(c[0] - v.site.x, c[1] - v.site.z) > v.site.radius + 45) return false; for (int k = 0; k < 4; k++) { int x = c[0] + (k == 0 ? 1 : k == 1 ? -1 : 0), z = c[1] + (k == 2 ? 1 : k == 3 ? -1 : 0); if (v.ward.on(x, z) || !seen.add(Settle.key(x, z)) || v.at(x, z)[0] < SEA + .8 || v.at(x, z)[1] < 1) continue; boolean gate = false; for (Ward.Gate g : v.ward.gates) gate |= Math.abs(x - g.x) < 8 && Math.abs(z - g.z) < 8 && (g.side < 2 ? x == g.x : z == g.z); if (!gate) d.add(new int[]{x, z}); } } return true;
    }
    /** Builds sample houses of one style on a platform in the air, for pictures. Returns the names. */
    public static String gallery(Game g, int style, int cx, int y, int cz, String[] jobs, int seed) {
        Houses.Style[] all = {Houses.VALE, Houses.HILL, Houses.PINE, Houses.DESERT, Houses.BLOSSOM, Houses.FEN, Houses.STEPPE, Houses.GROVE}; Houses d = new Houses(all[style], new Random(seed), 0xc8393a, 0xe8b43c); World w = g.world; StringBuilder out = new StringBuilder(all[style].town()); w.begin();
        for (int x = -48; x <= 48; x++) for (int z = -24; z <= 26; z++) if (w.ready(cx + x, cz + z)) { w.set(cx + x, y, cz + z, GRASS, 60); w.set(cx + x, y - 1, cz + z, DIRT, 100); w.set(cx + x, y + 1, cz + z, AIR, -60); }
        int x = cx - 44, row = 0; for (String j : jobs) { Houses.Plan p = d.build(Job.valueOf(j)); int width = p.x1 - p.x0 + 4; if (x + width > cx + 46) { x = cx - 44; row++; } if (row > 1) break; for (int[] c : p.b.cells) { int X = x - p.x0 + c[0], Z = cz + 14 - row * 24 + c[2], Y = y + 1 + c[1]; if (w.ready(X, Z)) w.set(X, Y, Z, c[3], KIND[c[3] & 255] == K_AIR ? -60 : 0); } out.append(", ").append(j); x += width; }
        w.end(); return out.toString();
    }

    private static int world(int seed, Lands lands, int want) {
        Gen g = new Gen(new Gen.Shared(seed, lands)); int bad = 0, houses = 0, folk = 0, cells = 0; ArrayList<Town.Site> l = new ArrayList<>(); long t0 = System.nanoTime(); double worst = 0;
        int q0 = Integer.getInteger("reach", 5); for (int i = -q0; i < q0; i++) for (int j = -q0; j < q0; j++) { cells++; Town.Site s = g.site(i, j); if (s != null) l.add(s); }
        if (Boolean.getBoolean("slow")) System.out.println(lands + " sites " + (System.nanoTime() - t0) / 1e9 + " s for " + cells + " cells");
        double each = (System.nanoTime() - t0) / 1e6 / cells; l.sort(Comparator.comparingDouble(s -> Math.hypot(s.x, s.z))); int found = l.size(); if (found > want) l.subList(want, found).clear();
        int[] walls = new int[4], used = new int[256], in = new int[256]; int gates = 0, guards = 0; EnumMap<Job, Integer> jobs = new EnumMap<>(Job.class); TreeMap<String, Integer> kinds = new TreeMap<>(); StringBuilder out = new StringBuilder(); int n = 0;
        for (Town.Site s : l) {
            long t = System.nanoTime(); Town v = g.townAt(s.x, s.z, 5); worst = Math.max(worst, (System.nanoTime() - t) / 1e6); EnumSet<Job> has = EnumSet.noneOf(Job.class); for (Town.Lot q : v.lots) { houses++; has.add(q.p.job); }
            Gen.Feature f = g.feature(0, Math.floorDiv(s.x, g.spacing()), Math.floorDiv(s.z, g.spacing())); for (int[] p : f.npcs) { folk++; jobs.merge(Job.of(p[7]), 1, Integer::sum); } kinds.merge(s.style.town() + " " + s.size, 1, Integer::sum); boolean[] here = new boolean[256]; for (int[] c : f.cells) { used[c[3] & 255]++; here[c[3] & 255] = true; } for (int[] c : f.paint.values()) for (int e = 4; e < 6; e++) { used[c[e] & 255]++; here[c[e] & 255] = true; } for (int e = 0; e < 256; e++) if (here[e]) in[e]++;
            if (n++ < 4) out.append(String.format("    %s (%s, size %d, biome %d, %d buildings, %d people) at %d %d%n", s.name, s.style.town(), s.size, s.bio, v.lots.size() - 1, f.npcs.size(), s.x, s.z));
            if (v.ward == null || v.ward.gates.isEmpty()) { bad++; walls[3]++; out.append(String.format("    NO WALL: %s, %s size %d at %d %d%n", s.name, s.style.town(), s.size, s.x, s.z)); } else { walls[v.ward.level]++; gates += v.ward.gates.size(); for (Town.Lot q : v.lots) if (q.p.beds.size() > 0 && !inside(v, q)) { bad++; out.append(String.format("    OUTSIDE THE WALL: %s of %s at %d %d%n", q.p.b.name, s.name, q.x, q.z)); } }
            if (s.size == 2 && !has.contains(Job.RULER)) { bad++; out.append(String.format("    NO MANOR: %s, %s at %d %d%n", s.name, s.style.town(), s.x, s.z)); } if (v.mixed) kinds.merge("mixed", 1, Integer::sum); for (int[] p : f.npcs) if (p[8] >> 20 > 0) kinds.merge("lizards", 1, Integer::sum);
            for (Job j : MUST) if (!has.contains(j)) { bad++; out.append(String.format("    LACKS %s: %s, %s size %d at %d %d%n", j, s.name, s.style.town(), s.size, s.x, s.z)); }
        }
        if (Boolean.getBoolean("pieces")) { StringBuilder q = new StringBuilder("PIECES " + lands + " " + n + "|"); for (int e = 1; e < 256; e++) if (Furniture.exact(e)) q.append(Items.DEF[e].name()).append(':').append(used[e]).append(':').append(in[e]).append('|'); System.out.println(q); }
        System.out.printf("%s: %d of %d cells have a village (%.1f ms each), %.1f houses, %.1f people, slowest plan %.0f ms%n    fences %d, palisades %d, walls %d, none %d; %d gates%n%s    %s%n    %s%n", lands, found, cells, each, houses / (double) n, folk / (double) n, worst, walls[0], walls[1], walls[2], walls[3], gates, out, kinds, jobs); return bad;
    }
}
