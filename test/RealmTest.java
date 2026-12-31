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
    public static void put(Game g, int[] p, int v) { g.world.set(p[0], p[1], p[2], v, 0); }
    public static void door(Game g, int x, int y, int z) { g.harvest.door(x, y, z); }
    public static long dwellers(Game g, Dungeon d) { return g.mobs.stream().filter(m -> m.den == d && !m.dead()).count(); }
}
