package hp;

import java.util.*;

/** What the tests of realms need to see of the game. */
public final class RealmTest {
    /** The nearest dungeon of a type (its number), looked for among the deep places of realms. */
    public static Dungeon find(Game g, int type, double x, double z) {
        for (double r = 900; r < 9000; r *= 1.6) { Dungeon.Site b = null; double best = r; for (Dungeon.Site s : g.world.gen().deepNear(x, z, r)) if (s.type.ordinal() == type && Math.hypot(s.x - x, s.z - z) < best) { b = s; best = Math.hypot(s.x - x, s.z - z); } if (b != null) return g.world.gen().dungeon(b); }
        return null;
    }
    public static String home(Mob m) { return m.life == null ? "without a home" : (m.life.town != null ? "of " + m.life.town.site.name : m.life.place != null ? "of " + m.life.place.site.name : "of nowhere") + ", " + m.life.job; }
    public static String place(Game g) { return g.places.ruin == null ? "nothing" : g.places.ruin.name; }
    public static boolean charted(Game g, Ruin u) { for (Object[] p : g.places.ruins()) if ((int) p[0] == u.x && (int) p[1] == u.z) return true; return false; }
    public record Found(String id, String name, String about, double x, double y, double z, double far) { }
    public static Found nearest(Game g, String kind) { Finder.Site s = Finder.nearest(g.world.gen(), kind, g.player.a.m.x(), g.player.a.m.z()); return s == null ? null : new Found(s.id(), s.name(), s.about(), s.x(), s.y(), s.z(), s.far()); }
    public static double clock(Game g) { return g.playTime; }
    public static double[] heart(Town t) { return t.spots.get(0); }
    public static boolean reading(Game g) { return g.menu.screen == Menu.READ; }
    public static int[] answer(Dungeon d) { return d.answer; } public static List<int[]> stairs(Dungeon d) { return d.stairs; }
    public static byte[] state(Game g, Dungeon d) { return g.delve.deed(d.site).state.clone(); }
    public static boolean solved(Game g, Dungeon d) { return g.delve.deed(d.site).is(Delve.SOLVED); }
    public static int due(Game g, Dungeon d) { var q = g.delve.deed(d.site).due; return q == null ? -1 : q.size(); }
    /** A way as villagers find it, or null. */
    public static List<double[]> way(Game g, double x, double y, double z, double[] to) { Route r = new Route(g.world, x, y, z, to); r.run(); return r.way; }
    public static Bag chest(Game g, int[] p) { return g.chest(p[0], p[1], p[2]); }
    public static int gates(Game g, Dungeon d) { int n = 0; Dungeon.Vol v = d.vol; for (int z = v.z0; z < v.z0 + v.d; z++) for (int x = v.x0; x < v.x0 + v.w; x++) for (int y = v.y0; y < v.y0 + v.h; y++) { int q = v.get(x, y, z); if (q != Dungeon.NONE && (q & 255) == Props.BARS && g.world.ready(x, z) && (g.world.get(x, y, z) & 255) == Props.BARS) n++; } return n; }
    /** Who is around, by the place where they were born: name, work and home. */
    public static java.util.TreeMap<Long, String> people(Game g, double far) { var l = new java.util.TreeMap<Long, String>(); for (Mob m : g.mobs) if (m.kind == Actor.Kind.FOLK && m.life != null && m.life.town != null && Math.hypot(m.m.x() - g.player.a.m.x(), m.m.z() - g.player.a.m.z()) < far) l.put(m.npcKey(), m.name + " " + home(m)); return l; }
    /** Where to stand and look for pictures of the nearest settlement of a kind: name, eye, target. Eyes with y 0 stand on the ground. */
    public static LinkedHashMap<String, double[]> views(Game g, String kind, double x, double z) {
        var l = new LinkedHashMap<String, double[]>(); Finder.Site s = Finder.nearest(g.world.gen(), kind, x, z); if (s == null) return l; Town t = g.world.gen().townAt(s.x(), s.z(), 5); double cx = t.site.x + .5, cz = t.site.z + .5, cy = t.site.y; System.out.println(kind + " " + t.site.name + ", " + t.site.about() + " at " + t.site.x + " " + t.site.y + " " + t.site.z + ", " + t.realm.buildings() + " buildings, " + t.realm.rooms() + " rooms, " + t.folk().size() + " people");
        double R = t.site.radius; int side = 0; double low = 1e9; for (int k = 0; k < 12; k++) { double h = 0; for (double f = .9; f < 1.5; f += .2) { var c = new Gen.Col(); g.world.main.column(cx + Math.cos(k * Math.PI / 6) * R * f, cz + Math.sin(k * Math.PI / 6) * R * f, c); h = Math.max(h, c.h); } if (h < low) { low = h; side = k; } } l.put("skyline", new double[]{cx + Math.cos(side * Math.PI / 6) * R * 1.35, Math.max(cy + 30, low + 14), cz + Math.sin(side * Math.PI / 6) * R * 1.35, cx, cy + 4, cz}); l.put("above", new double[]{cx - R * .55, cy + 95, cz + R * .6, cx, cy, cz});
        if (t.ward != null && !t.ward.gates.isEmpty()) { Ward.Gate q = t.ward.gates.get(0); int dx = q.side == 1 ? 1 : q.side == 0 ? -1 : 0, dz = q.side == 3 ? 1 : q.side == 2 ? -1 : 0; l.put("gate", new double[]{q.x + dx * 19 + dz * 3 + .5, 0, q.z + dz * 19 + dx * 3 + .5, q.x + .5, q.y + 3.5, q.z + .5}); }
        double[] h = t.spots.isEmpty() ? new double[]{cx, cy, cz} : t.spots.get(0); l.put("market", new double[]{cx + t.plaza * .9, 0, cz + t.plaza * .9, cx - 6, cy + 2.6, cz - 6});
        Town.Lot far = null, craft = null; for (Town.Lot o : t.lots) { double d = Math.hypot(o.x - cx, o.z - cz); if (!o.p.beds.isEmpty() && o.p.job == Job.VILLAGER && d < R * .85 && (far == null || d > Math.hypot(far.x - cx, far.z - cz))) far = o; if (o.p.job == Job.SMITH && craft == null) craft = o; }
        if (far != null) { double mx = (far.x0 + far.x1) / 2.0 + .5, mz = (far.z0 + far.z1) / 2.0 + .5, ox = far.x + .5 - mx, oz = far.z + .5 - mz, n = Math.hypot(ox, oz) + .01; ox /= n; oz /= n; l.put("lane", new double[]{far.x + .5 + ox * 5 - oz * 9, 0, far.z + .5 + oz * 5 + ox * 9, far.x + .5 + oz * 3, far.y + 2.6, far.z + .5 - ox * 3}); }
        String[] in = {"smith", "baker", "innkeeper", "villager"}; for (String k : in) for (int[] q : t.folk()) { if (Job.of(q[7]) != Job.valueOf(k.toUpperCase())) continue; boolean home = k.equals("villager"); int[] p = home ? new int[]{q[0], q[1], q[2]} : new int[]{q[3], q[4], q[5]}; if (p[1] < 0) continue; l.put("in_" + k, new double[]{p[0] + .5, -1, p[2] + .5, p[0] + .5, p[1] + .8, p[2] + .5}); break; }
        return l;
    }
    /** A place in the same room from which most of it can be seen: x, y of the feet, z and the point to look at. */
    public static double[] corner(Game g, double x, double y, double z) {
        ArrayDeque<int[]> q = new ArrayDeque<>(); HashSet<Long> seen = new HashSet<>(); int Y = (int) Math.floor(y); int[] far = null; double best = -1, sx = 0, sz = 0; int n = 0; int[] s = null; for (int r = 0; r < 4 && s == null; r++) for (int i = -r; i <= r && s == null; i++) for (int k = -r; k <= r && s == null; k++) if (open(g, (int) Math.floor(x) + i, Y, (int) Math.floor(z) + k)) s = new int[]{(int) Math.floor(x) + i, (int) Math.floor(z) + k}; if (s == null) return null; q.add(s); seen.add(Settle.key(s[0], s[1]));
        while (!q.isEmpty() && n < 400) { int[] c = q.poll(); n++; sx += c[0] + .5; sz += c[1] + .5; double d = Math.hypot(c[0] - s[0], c[1] - s[1]); if (d > best) { best = d; far = c; } for (int[] o : new int[][]{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}) { int a = c[0] + o[0], b = c[1] + o[1]; if (open(g, a, Y, b) && roof(g, a, Y, b) && seen.add(Settle.key(a, b))) q.add(new int[]{a, b}); } }
        return new double[]{far[0] + .5, Y, far[1] + .5, sx / n + (sx / n - far[0] - .5) * .8, Y + .7, sz / n + (sz / n - far[1] - .5) * .8};
    }
    private static boolean roof(Game g, int x, int y, int z) { for (int i = 2; i < 9; i++) if (g.world.solidAt(x + .5, y + i + .5, z + .5)) return true; return false; }
    private static boolean open(Game g, int x, int y, int z) { return (g.world.get(x, y, z) & 255) != Blocks.DOOR && !g.world.solidAt(x + .5, y + .5, z + .5) && !g.world.solidAt(x + .5, y + 1.5, z + .5); }
    public static void put(Game g, int[] p, int v) { g.world.set(p[0], p[1], p[2], v, 0); }
    public static void door(Game g, int x, int y, int z) { g.harvest.door(x, y, z); }
    public static long dwellers(Game g, Dungeon d) { return g.mobs.stream().filter(m -> m.den == d && !m.dead()).count(); }
}
