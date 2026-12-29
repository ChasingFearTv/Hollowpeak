package hp;

import static hp.Blocks.*;

import java.util.*;

/** Plans dungeons in every kind of world and walks through them: DungeonTest [seed] [cells across]. -Dstyle=0..4 picks one world. */
public class DungeonTest {
    public static void main(String[] a) {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337, n = a.length > 1 ? Integer.parseInt(a[1]) : 8, only = Integer.getInteger("style", -1);
        int bad = Arrays.stream(Lands.values()).filter(l -> only < 0 || l.ordinal() == only).parallel().mapToInt(l -> world(seed, l, n)).sum(); System.out.println(bad + " problems"); if (bad > 0) System.exit(1);
    }
    static int world(int seed, Lands land, int n) {
        Gen g = new Gen(new Gen.Shared(seed, land)); int towns = 0, lairs = 0, wild = 0, bad = 0, rooms = 0, people = 0; int[] types = new int[Dungeon.Type.values().length]; double slow = 0, all = 0; StringBuilder o = new StringBuilder(); ArrayList<Dungeon.Site> l = new ArrayList<>();
        for (int j = -n / 2; j < n / 2; j++) for (int i = -n / 2; i < n / 2; i++) { if (g.site(i, j) != null) { towns++; Dungeon.Site s = g.deep(0, i, j); if (s != null) { lairs++; l.add(s); } } Dungeon.Site s = g.deep(1, i, j); if (s != null) { wild++; l.add(s); } }
        int first = l.size(), span = n * Dungeon.CELL / Dungeon.CAVES; for (int j = -span / 2; j < span / 2; j++) for (int i = -span / 2; i < span / 2; i++) { Dungeon.Site s = g.deep(2, i, j); if (s != null) l.add(s); } int below = l.size() - first;
        int over = 0; for (int i = 0; i < l.size(); i++) for (int k = i + 1; k < l.size(); k++) if (Math.hypot(l.get(i).x - l.get(k).x, l.get(i).z - l.get(k).z) < 120) over++;
        for (Dungeon.Site s : l) { long t = System.nanoTime(); Dungeon d; try { d = new Dungeon(g, s, new Gen.Feature()); } catch (RuntimeException e) { bad++; o.append("    " + s.type + " " + s.x + " " + s.z + ": " + e + " " + e.getStackTrace()[0] + "\n"); continue; } double ms = (System.nanoTime() - t) / 1e6; slow = Math.max(slow, ms); all += ms; types[s.type.ordinal()]++; rooms += d.rooms.size(); people += d.dwellers.size(); String p = check(d); if (p != null) { bad++; o.append("    " + s.type + " at " + s.x + " " + s.z + ": " + p + "\n"); } }
        System.out.printf("%s: %d towns, %d with a lair, %d wild places, %d under caves, %.1f rooms and %.1f dwellers each, %s, %d too close, plan %.0f ms, slowest %.0f ms, %d problems%n%s", land.title, towns, lairs, wild, below, rooms / (double) l.size(), people / (double) l.size(), kinds(types), over, all / l.size(), slow, bad, o.length() > 700 ? o.substring(0, 700) + "...\n" : o); return bad;
    }
    private static String kinds(int[] n) { StringBuilder b = new StringBuilder(); for (Dungeon.Type t : Dungeon.Type.values()) b.append(b.length() > 0 ? " " : "").append(t.name().toLowerCase()).append(' ').append(n[t.ordinal()]); return b.toString(); }

    private static boolean near(HashSet<Long> s, int[] p) { for (int y = -1; y <= 1; y++) for (int z = -2; z <= 2; z++) for (int x = -2; x <= 2; x++) if (s.contains(Game.key(p[0] + x, p[1] + y, p[2] + z))) return true; return false; }
    /** What is wrong with it, or null. */
    static String check(Dungeon d) {
        int top = d.site.y + 1; if (d.start() == null) { StringBuilder b = new StringBuilder("no way in, top " + top + " first floor " + d.rooms.get(0).y + ":"); for (int y = top + 5; y > top - 14; y--) { int i = d.vol.at(d.site.x, y, d.site.z); b.append(" ").append(i < 0 ? "-" : (d.vol.v[i] & 0xffff) == Dungeon.NONE ? "n" : (d.vol.v[i] & 255) + "/" + d.vol.r[i]); } return b.toString(); } HashSet<Long> shut = d.walk(false), open = d.walk(true); if (d.heart == null || d.book == null) return "no heart"; if (!near(shut, d.heart)) return "heart out of reach"; if (!near(shut, d.book)) return "pages out of reach"; if (d.vault == null) return "no treasure"; if (!near(open, d.vault)) return "treasure out of reach";
        if (d.site.type != Dungeon.Type.DEN && near(shut, d.vault)) return "treasure is not locked"; int keepers = 0, n = 0; long ids = 0; for (Dungeon.Dweller w : d.dwellers) { if (w.role == Dungeon.BOSS) { keepers++; if (d.site.type != Dungeon.Type.DEN && near(shut, new int[]{(int) Math.floor(w.x), (int) w.y, (int) Math.floor(w.z)})) return "the keeper is not locked in"; } if ((ids >> w.id & 1) != 0) return "two with number " + w.id; ids |= 1L << w.id; if (w.out) continue; if (!near(open, new int[]{(int) Math.floor(w.x), (int) w.y, (int) Math.floor(w.z)})) n++; }
        if (keepers != 1) return keepers + " keepers"; if (n > 0) return n + " of " + d.dwellers.size() + " dwellers out of reach"; for (Dungeon.Room q : d.rooms) { boolean in = false; for (int y = 0; y < 3; y++) for (int z = -q.hz; z <= q.hz; z++) for (int x = -q.hx; x <= q.hx; x++) in |= open.contains(Game.key(q.x + x, q.y + y, q.z + z)); if (!in) return "room " + q.use + " out of reach"; } return null;
    }

    // ------------------------------------------------------------ helpers for the play test
    /** The nearest dungeon of a type. */
    public static Dungeon find(Game g, int type, double x, double z) { return find(g, type, x, z, Boolean.getBoolean("under")); }
    public static Dungeon find(Game g, int type, double x, double z, boolean under) { Dungeon.Site b = null; double best = 1e9; for (double r = 1000; b == null && r < 12000; r *= 2) for (Dungeon.Site s : g.world.gen().deepNear(x, z, r)) if (s.type.ordinal() == type && (!under || s.deep) && Math.hypot(s.x - x, s.z - z) < best) { best = Math.hypot(s.x - x, s.z - z); b = s; } return b == null ? null : g.world.gen().dungeon(b); }
    /** Middle, floor and half size of the room with a use, or null. */
    public static int[] room(Dungeon d, String use) { for (Dungeon.Room q : d.rooms) if (q.use.name().equals(use)) return new int[]{q.x, q.y, q.z, q.hx, q.hz}; return null; }
    public static int shut(Game g, Dungeon d) { int n = 0; for (Dungeon.Lock o : d.locks) { int[] b = o.bars.get(o.bars.size() / 2); if ((g.world.get(b[0], b[1], b[2]) & 255) == Props.BARS) n++; } return n; }
    public static String prompt(Game g, int[] p) { return g.delve.use(p[0], p[1], p[2]); }
    public static boolean use(Game g, int[] p) { return g.delve.used(p[0], p[1], p[2]); }
    public static boolean peace(Game g, Dungeon d) { return g.delve.peaceful(d); }
}
