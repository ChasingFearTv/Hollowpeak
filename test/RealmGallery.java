import engine.core.*;
import engine.gfx.*;
import hp.*;
import java.nio.file.*;
import java.util.*;

/**
 * The same pictures of the old and the new world. RealmGallery seed kind: finds the nearest settlement of a kind and writes where it looked from to
 * -Dviews. With -Dsame=true it reads that file instead, for a build that knows nothing of realms. -Dtag names the pictures in shots.
 */
public class RealmGallery extends BiomeGallery {
    public static void main(String[] a) throws Exception {
        System.setProperty("hp.script", "true"); System.setProperty("cubic", "true"); Path home = Path.of("test-home/gallery" + ProcessHandle.current().pid()), views = Path.of(System.getProperty("views", "views.txt")); Files.createDirectories(Path.of("shots"));
        w = new Window("Realm gallery", Integer.getInteger("w", 1600), Integer.getInteger("h", 900), false, true, false); w.vsync(false); Quality q = new Quality(); q.preset(Integer.getInteger("preset", 2)); q.rt(1); q.dynamic = false; q.renderScale = 100; g = new Game(w, q, home, false);
        open(Integer.parseInt(a[0]), Integer.getInteger("style", 0)); g.time = .4; LinkedHashMap<String, double[]> l;
        if (Boolean.getBoolean("same")) { l = new LinkedHashMap<>(); for (String s : Files.readAllLines(views)) { String[] k = s.split(" "); l.put(k[0], Arrays.stream(k).skip(1).mapToDouble(Double::parseDouble).toArray()); } }
        else { l = RealmTest.views(g, a[1], g.player.a.m.x(), g.player.a.m.z()); }
        List<String> out = new ArrayList<>(); String only = System.getProperty("only", ""); boolean first = true;
        for (var e : l.entrySet()) {
            double[] p = e.getValue(); if (!only.isEmpty() && !List.of(only.split(",")).contains(e.getKey())) continue; double x = p[0], z = p[2]; g.blind = true; long end = System.nanoTime() + 60_000_000_000L; boolean fixed = p[1] > 0;
            for (int i = 0; System.nanoTime() < end; i++) { stand(x, fixed ? p[1] : 230, z); g.world.update(x, z, 32 << 20); g.R.scene.endFrame(); Gl.glFlush(); if (i > 16 && g.world.ready(x, z) && g.world.settled()) break; w.poll(); java.util.concurrent.locks.LockSupport.parkNanos(3_000_000); } g.blind = false;
            double y = p[1]; double[] t = {p[3], p[4], p[5]}; if (y == 0) y = g.world.floor(x, 320, z) + 1.7; if (y < 0) { double[] c = RealmTest.corner(g, x, p[4], z); if (c == null) { System.out.println("no room for " + e.getKey()); continue; } x = c[0]; y = c[1] + 1.65; z = c[2]; t = new double[]{c[3], c[4], c[5]}; }
            if (fixed) y = Math.max(y, g.world.floor(x, 320, z) + 1.7); stand(x, y - 1.6, z); step(first ? 90 : 40); first = false; view(x, y, z, t[0], t[1], t[2], e.getKey()); out.add(e.getKey() + " " + x + " " + y + " " + z + " " + t[0] + " " + t[1] + " " + t[2]); System.out.printf(Locale.ROOT, "%s from %.1f %.1f %.1f%n", e.getKey(), x, y, z);
        }
        if (!Boolean.getBoolean("same")) Files.write(views, out); System.out.println("errors " + Log.errors); g.close(); w.destroy(); System.exit(Log.errors);
    }
}
