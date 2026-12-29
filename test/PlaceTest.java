package hp;

import java.util.*;
import java.util.stream.*;

/** Plans the buildings that stand alone: PlaceTest [seed] [cells across]. */
public class PlaceTest {
    public static void main(String[] a) {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337, n = a.length > 1 ? Integer.parseInt(a[1]) : 12;
        for (Lands l : Lands.values()) {
            Gen g = new Gen(new Gen.Shared(seed, l)); List<String> bad = Collections.synchronizedList(new ArrayList<>()); double[] slow = {0, 0}; long t0 = System.nanoTime();
            List<Place> all = IntStream.range(0, n * n).parallel().mapToObj(k -> { long t = System.nanoTime(); Gen.Feature f = null; try { f = g.feature(Integer.getInteger("t", 8), k % n - n / 2, k / n - n / 2); } catch (RuntimeException e) { bad.add(e + " " + e.getStackTrace()[0]); } double ms = (System.nanoTime() - t) / 1e6; synchronized (slow) { slow[0] = Math.max(slow[0], ms); if (f != null) slow[1] = Math.max(slow[1], f.cells.size()); } return f == null ? null : f.place; }).filter(Objects::nonNull).toList();
            TreeMap<String, Integer> m = new TreeMap<>(); for (Place p : all) { m.merge(p.site.type.name().toLowerCase(), 1, Integer::sum); if (p.site.type != Place.Type.FARM && p.site.type != Place.Type.INN && p.chest == null) bad.add(p.site.type + " has no chest"); }
            System.out.printf("%s: %d places in %d cells %s, slowest %.0f ms, most blocks %.0f, %d problems %s%n", l.title, all.size(), n * n, m, slow[0], slow[1], bad.size(), bad.stream().limit(3).toList());
        }
    }
    public static Place find(Game g, int kind, double x, double z) { Gen q = g.world.gen(); boolean den = Place.Type.values()[kind].lord != null; int T = den ? 9 : 8, C = den ? Lair.CELL : Place.CELL; for (int r = 2; r < 40; r *= 2) { int R = r, cx = (int) Math.floor(x / C), cz = (int) Math.floor(z / C), w = 2 * r + 1; Place b = IntStream.range(0, w * w).parallel().mapToObj(k -> { Gen.Feature f = q.feature(T, cx - R + k % w, cz - R + k / w); return f == null ? null : f.place; }).filter(p -> p != null && p.site.type.ordinal() == kind).min(Comparator.comparingDouble(p -> Math.hypot(p.site.x - x, p.site.z - z))).orElse(null); if (b != null) return b; } return null; }
    private static int first = -1;
    /** Puts a place of a kind here, whatever the land is like. */
    public static Place stamp(Game g, int kind, int x, int y, int z, int seed) {
        Place.Site s = new Place.Site(); s.x = x; s.y = y - 1; s.z = z; s.seed = seed; s.type = Place.Type.values()[kind]; s.bio = s.type.bios.length == 0 ? 0 : s.type.bios[seed % s.type.bios.length]; s.key = seed; s.state = g.world.gen().S.planet.state(x, z, null); s.name = s.type.names[0].replace("%", "Test"); Gen.Feature f = new Gen.Feature(); Place p = new Place(g.world.gen(), s, f);
        World w = g.world; w.begin(); for (int c = -27; c <= 27; c++) for (int a = -27; a <= 27; a++) { for (int q = 0; q < (Math.max(Math.abs(a), Math.abs(c)) > 15 && first >= 0 ? 0 : 38); q++) if (w.get(x + a, y + q, z + c) != 0) w.set(x + a, y + q, z + c, 0, 0); for (int q = 1; q < 5 && Math.max(Math.abs(a), Math.abs(c)) < 18; q++) w.set(x + a, y - q, z + c, Blocks.GRASS, 0); } for (int[] c : f.cells) if (c[1] > y - 5) w.set(c[0], c[1], c[2], c[3], 0); w.end(); if (first < 0) first = seed; return p;
    }
    public static List<Mob> garrison(Game g, Place p) { g.places.held(p, true); return g.mobs.stream().filter(m -> m.place == p).toList(); }
    public static boolean use(Game g, int[] p) { return g.places.used(p[0], p[1], p[2]); }
    /** Item and number a lord wants. */ public static int[] wish(Place p) { return Places.wish(p); }
    /** Tries the ways of the lizard folk: from every bed to work and to the well, and from the arch down to the well. {found, tried} */
    public static int[] ways(Game g, Place p) {
        int bad = 0, n = 0; double[] well = p.spots.get(0), arch = {p.gate[0] + .5, p.gate[1], p.gate[2] + .5}; java.util.List<double[][]> l = new java.util.ArrayList<>(); l.add(new double[][]{arch, well}); l.add(new double[][]{well, arch}); for (double[] q : p.spots) l.add(new double[][]{well, q});
        for (int[] q : p.people()) { double[] bed = {q[0] + .5, q[1], q[2] + .5}; l.add(new double[][]{bed, well}); if (q[4] >= 0) { double[] w = {q[3] + .5, q[4], q[5] + .5}; l.add(new double[][]{bed, w}); l.add(new double[][]{w, bed}); } }
        for (double[][] w : l) { if (w[1] == well && w[0] == well) continue; n++; double y = g.world.floor(w[0][0], w[0][1] + 1.2, w[0][2]); Route r = new Route(g.world, w[0][0], y, w[0][2], w[1]); while (!r.done) r.step(100000); if (r.way == null) { bad++; double[] a = local(p, w[0]), b = local(p, w[1]); System.out.printf("        no way from %.0f %.0f %.0f (floor %.1f) to %.0f %.0f %.0f, %s%n", a[0], a[1], a[2], y - p.top, b[0], b[1], b[2], r.note()); } }
        return new int[]{n - bad, n};
    }
    /** A plan of what can be reached on foot from the well: the height of the floor (a = 10), '#' none. '?' marks a floor nobody gets to from there. */
    public static void plan(Game g, Place p) {
        double[] s = p.spots.get(0); Route r = new Route(g.world, s[0], s[1], s[2], s); java.util.HashMap<Long, Double> seen = new java.util.HashMap<>(); java.util.ArrayDeque<double[]> d = new java.util.ArrayDeque<>(); d.add(new double[]{s[0], g.world.floor(s[0], s[1] + 1.2, s[2]), s[2]});
        while (!d.isEmpty()) { double[] c = d.poll(); for (int k = 0; k < 4; k++) { double x = c[0] + (k == 0 ? 1 : k == 1 ? -1 : 0), z = c[2] + (k == 2 ? 1 : k == 3 ? -1 : 0); if (Math.hypot(x - p.site.x, z - p.site.z) > 90 || !g.world.ready(x, z)) continue; double h = r.stand(x, z, c[1]); if (h != h || h > p.top + 9) continue; long key = (long) Math.floor(x) * 100003 * 1000 + (long) Math.floor(z) * 1000 + Math.round(h * 2 - p.top * 2); if (seen.putIfAbsent(key, h) == null) d.add(new double[]{x, h, z}); } }
        java.util.HashMap<Long, Double> top = new java.util.HashMap<>(); for (var e : seen.entrySet()) { long q = Math.floorDiv(e.getKey(), 1000L); top.merge(e.getKey() - Math.floorMod(e.getKey(), 1000L) , e.getValue(), Math::max); }
        for (int z = -32; z <= 44; z++) { StringBuilder b = new StringBuilder(String.format("%4d ", z)); for (int x = -32; x <= 32; x++) { double X = x, Z = z; for (int t = 0; t < p.site.turns; t++) { double n = -Z; Z = X; X = n; } double wx = p.site.x + .5 + X, wz = p.site.z + .5 + Z; Double h = null; for (int lvl = 0; lvl < 90; lvl++) { Double v = seen.get((long) Math.floor(wx) * 100003 * 1000 + (long) Math.floor(wz) * 1000 + lvl); if (v != null) h = v; } if (h != null) { int v = (int) Math.round(h - p.top); b.append((char) (v < 10 ? '0' + Math.max(0, v) : 'a' + v - 10)); } else { double f = r.stand(wx, wz, p.top + 4.1); b.append(f == f ? '?' : '#'); } } System.out.println("        |" + b); }
    }
    /** What stands around somebody: block numbers of three layers, and how they move. */ public static void around(Game g, Mob m) { for (int z = -2; z <= 2; z++) { StringBuilder s = new StringBuilder("      "); for (int y = -1; y <= 2; y++) { for (int x = -2; x <= 2; x++) { int v = g.world.get((int) Math.floor(m.m.x) + x, (int) Math.floor(m.m.y + .1) + y, (int) Math.floor(m.m.z) + z); s.append(String.format("%4d/%-3d", v & 255, v >> 8 & 127)); } s.append(" |"); } System.out.println(s); } for (int i = 0; i < 3; i++) { double x = m.m.x, z = m.m.z; System.out.printf("       at %.2f %.3f %.2f speed %.2f %.2f %.2f wall %b stun %.1f mate %b chat %b%n", x, m.m.y, z, m.m.vx, m.m.vy, m.m.vz, m.m.wall, m.stun, m.mate != null, m.chatting()); for (Mob o : g.mobs) if (o != m && o.dist(m) < 1.2) System.out.printf("       near %s %.2f %.2f %.2f%n", o.name, o.m.x, o.m.y, o.m.z); for (int k = 0; k < 4; k++) g.frame(.05); } }
    /** Where somebody is trying to go. */ public static String way(Mob m, Place p) { try { var f = Folk.class.getDeclaredField("route"); f.setAccessible(true); Route r = (Route) f.get(m.life); if (r == null || r.way == null) return "no route"; StringBuilder s = new StringBuilder("wall " + m.m.wall + " ground " + m.m.ground + " step " + m.m.step + " w " + m.m.w + ", " + r.at + " of " + r.way.size() + ":"); for (int i = Math.max(0, r.at - 2); i < Math.min(r.way.size(), r.at + 5); i++) { double[] q = local(p, r.way.get(i)); s.append(String.format(" (%.0f %.2f %.0f)", q[0], q[1], q[2])); } return s.toString(); } catch (ReflectiveOperationException e) { return e.toString(); } }
    /** From the world into the plan of the village. */ public static double[] local(Place p, double[] q) { if (p == null) return new double[]{q[0] - .5, q[1], q[2] - .5}; double x = q[0] - p.site.x - .5, z = q[2] - p.site.z - .5; for (int t = 0; t < p.site.turns; t++) { double n = z; z = -x; x = n; } return new double[]{x, q[1] - p.top, z}; }
    public static boolean angry(Game g, Place p) { return g.places.angry(p); } public static String here(Game g) { return g.places.here == null ? "" : g.places.here.site.type.name(); }
    /** Which way the front looks. */ public static int[] front(Place p) { int x = 0, z = 1; for (int t = 0; t < p.site.turns; t++) { int n = -z; z = x; x = n; } return new int[]{x, z}; }
}
