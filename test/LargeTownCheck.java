package hp;

import java.awt.*;
import java.awt.image.BufferedImage;
import java.nio.file.*;
import java.util.*;
import java.util.List;

/** Plans large towns and checks them: enough buildings, none overlapping, every door on a road, walls with gates, room to the neighbours, same plan twice.
 * Arguments: towns per world kind (default 2), seeds. Draws each plan into the folder named by -Dplans. */
public final class LargeTownCheck {
    static int bad;
    static void ok(boolean fine, String what) { if (!fine) { bad++; System.out.println("    FAIL " + what); } }

    public static void main(String[] a) throws Exception {
        int want = a.length > 0 ? Integer.parseInt(a[0]) : 2; int[] seeds = a.length > 1 ? Arrays.stream(a).skip(1).mapToInt(Integer::parseInt).toArray() : new int[]{1337};
        var jobs = new ArrayList<java.util.concurrent.Callable<String>>(); for (int seed : seeds) for (Lands l : Lands.values()) jobs.add(() -> world(seed, l, want));
        try (var pool = java.util.concurrent.Executors.newFixedThreadPool(Integer.getInteger("hp.threads", 5))) { for (var f : pool.invokeAll(jobs)) System.out.print(f.get()); }
        System.out.println(bad + " problems"); System.exit(bad > 0 ? 1 : 0);
    }
    private static Gen.Feature plan(Gen g, Town.Site s) { return g.feature(0, Math.floorDiv(s.x, g.spacing()), Math.floorDiv(s.z, g.spacing())); }

    private static String world(int seed, Lands lands, int want) throws Exception {
        Gen g = new Gen(new Gen.Shared(seed, lands)); var out = new StringBuilder(); var l = new ArrayList<Town.Site>(); int cells = 0, blocks = 0;
        for (int i = -12; i < 12; i++) for (int j = -12; j < 12; j++) if (Town.largeCell(g, i, j)) { cells++; Town.Site s = g.site(i, j); if (s != null && s.size == Town.LARGE) { blocks++; l.add(s); } }
        l.sort(Comparator.comparingDouble(s -> Math.hypot(s.x, s.z))); out.append(String.format("seed %d, %s: %d of %d chosen cells hold a large town, the nearest %.0f m from the origin%n", seed, lands, blocks, cells, l.isEmpty() ? -1 : Math.hypot(l.get(0).x, l.get(0).z)));
        for (Town.Site s : l.subList(0, Math.min(want, l.size()))) synchronized (LargeTownCheck.class) {
            long t = System.nanoTime(); Gen.Feature f = plan(g, s); Town v = f.town; double ms = (System.nanoTime() - t) / 1e6; int houses = v.lots.size() - 1, far = 0, over = 0; String who = s.name + " (" + s.style.town() + ")";
            for (int i = 1; i < v.lots.size(); i++) { Town.Lot p = v.lots.get(i); for (int k = i + 1; k < v.lots.size(); k++) { Town.Lot q = v.lots.get(k); if (p.x0 < q.x1 && p.x1 > q.x0 && p.z0 < q.z1 && p.z1 > q.z0) over++; } boolean path = false; for (int x = p.x0 - 2; x <= p.x1 + 2; x++) for (int z = p.z0 - 2; z <= p.z1 + 2; z++) { int[] c = Math.max(Math.abs(x - p.x), Math.abs(z - p.z)) > 3 && x >= p.x0 && x <= p.x1 && z >= p.z0 && z <= p.z1 ? null : f.paint.get(Settle.key(x, z)); path |= c != null && c[3] != 0; } if (!path && !p.p.beds.isEmpty()) { far++; double road = 1e9; for (int[] c : f.paint.values()) if (c[3] == Blocks.PATH) road = Math.min(road, Math.hypot(c[0] - p.x, c[2] - p.z)); System.out.printf("    %s %s at %d %d (plot %d %d to %d %d): nearest way %.1f m%n", who, p.p.job, p.x, p.z, p.x0, p.z0, p.x1, p.z1, road); } }
            double reach = 0; for (long k : f.foot) reach = Math.max(reach, Math.max(Math.abs((int) (k >> 32) - s.x), Math.abs((int) k - s.z))); double next = 1e9; int gx = Math.floorDiv(s.x, g.spacing()), gz = Math.floorDiv(s.z, g.spacing()); for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++) if (i != 0 || j != 0) { Town.Site q = g.site(gx + i, gz + j); if (q != null) next = Math.min(next, Math.hypot(q.x - s.x, q.z - s.z) - q.radius - s.radius); }
            out.append(String.format("  %s at %d %d, biome %d: %d buildings, %d people, %d gates, reach %.0f, next town %.0f m away, planned in %.0f ms, %d cells%n", who, s.x, s.z, s.bio, houses, f.npcs.size(), v.ward == null ? 0 : v.ward.gates.size(), reach, next, ms, f.cells.size()));
            ok(houses >= 70, who + " has only " + houses + " buildings"); ok(over == 0, who + ": " + over + " overlapping plots"); ok(far == 0, who + ": " + far + " doors without a way"); ok(v.ward != null && v.ward.gates.size() >= 2, who + " lacks walls or gates"); ok(reach < g.townReach(), who + " reaches " + reach); ok(next > 0, who + " touches its neighbour");
            Gen again = new Gen(new Gen.Shared(seed, lands)); Gen.Feature f2 = plan(again, again.site(gx, gz)); long h1 = 0, h2 = 0; for (int[] c : f.cells) h1 += Arrays.hashCode(c) * 31L; for (int[] c : f2.cells) h2 += Arrays.hashCode(c) * 31L; ok(h1 == h2 && f.npcs.size() == f2.npcs.size(), who + " differs when planned again");
            if (System.getProperty("plans") != null) draw(g, s, v, f, Path.of(System.getProperty("plans"), lands + "_" + s.name + ".png"));
        }
        return out.toString();
    }
    private static void draw(Gen g, Town.Site s, Town v, Gen.Feature f, Path to) throws Exception {
        int R = 215, k = 2; BufferedImage b = new BufferedImage(2 * R * k, 2 * R * k, BufferedImage.TYPE_INT_RGB); Graphics2D q = b.createGraphics(); var c = new Gen.Col();
        for (int x = -R; x < R; x += 2) for (int z = -R; z < R; z += 2) { g.column(s.x + x, s.z + z, c); boolean wet = c.wl >= 0 || c.h < Blocks.SEA; int d = (int) Math.max(-40, Math.min(60, (c.h - s.y) * 4)); q.setColor(wet ? new Color(60, 110, 170) : new Color(110 + d, 140 + d, 90 + d)); q.fillRect((x + R) * k, (z + R) * k, 2 * k, 2 * k); }
        for (int[] p : f.paint.values()) if (p[3] != 0) { q.setColor(p[3] == Blocks.TILTH ? new Color(120, 84, 40) : new Color(214, 190, 140)); q.fillRect((p[0] - s.x + R) * k, (p[2] - s.z + R) * k, k, k); }
        q.setColor(new Color(60, 60, 66)); for (long p : f.foot) q.fillRect(((int) (p >> 32) - s.x + R) * k, ((int) p - s.z + R) * k, k, k);
        for (Town.Lot l : v.lots) { q.setColor(l.p.job == Job.VILLAGER ? new Color(190, 70, 50) : l.p.job == Job.GUARD ? new Color(70, 70, 200) : l.p.job == Job.RULER || l.p.job == Job.ELDER ? new Color(240, 200, 40) : new Color(150, 60, 170)); q.fillRect((l.x0 + 1 - s.x + R) * k, (l.z0 + 1 - s.z + R) * k, (l.x1 - l.x0 - 1) * k, (l.z1 - l.z0 - 1) * k); }
        Files.createDirectories(to.getParent()); javax.imageio.ImageIO.write(b, "png", to.toFile());
    }
}
