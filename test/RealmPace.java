import engine.core.*;
import engine.gfx.*;
import hp.*;
import java.nio.file.*;
import java.util.*;

/**
 * Real frame times on one route: over land that is new, back over land that is known, and standing in the last place.
 * Run it alone, and with the older build too: -Dw=2560 -Dh=1440 -Dseed=1 -Droute=x:z,x:z,... RealmPace
 */
public class RealmPace {
    static Game g; static Window w;
    static double[] pct(ArrayList<Double> t) { double[] s = t.stream().mapToDouble(d -> d).sorted().toArray(); double sum = 0; for (double v : s) sum += v; int n = s.length; return new double[]{1000 * n / sum, s[n / 2], s[(int) (n * .95)], s[(int) (n * .99)], s[n - 1], Arrays.stream(s).filter(v -> v > 33).count(), Arrays.stream(s).filter(v -> v > 100).count()}; }
    static void say(String what, ArrayList<Double> t, int folk) { double[] p = pct(t); Runtime r = Runtime.getRuntime(); long own = ((com.sun.management.OperatingSystemMXBean) java.lang.management.ManagementFactory.getOperatingSystemMXBean()).getCommittedVirtualMemorySize(); System.out.printf(Locale.ROOT, "PACE %s: %.0f fps, middle %.1f, p95 %.1f, p99 %.1f, slowest %.0f ms, %.0f frames over 33 ms, %.0f over 100 ms, most creatures %d, process %.1f GB, objects %.1f GB%n", what, p[0], p[1], p[2], p[3], p[4], p[5], p[6], folk, own / 1e9, (r.totalMemory() - r.freeMemory()) / 1e9); System.out.flush(); }
    static double y = -1;
    static void run(double[][] way, String what) {
        ArrayList<Double> t = new ArrayList<>(); int most = 0; double speed = Double.parseDouble(System.getProperty("speed", "14")), last = 1 / 120.0, bare = 0, all = 0;
        for (int i = 0; i + 1 < way.length; i++) { double dx = way[i + 1][0] - way[i][0], dz = way[i + 1][1] - way[i][1], l = Math.hypot(dx, dz), at = 0; g.player.yaw = Math.atan2(dx, -dz); g.player.pitch = -.12;
            while (at < l) { double x = way[i][0] + dx * at / l, z = way[i][1] + dz * at / l, f = g.world.ready(x, z) ? g.world.floor(x, 320, z) : -1; all++; if (f < 0) bare++; else y = y < 0 ? f + 3 : y + (f + 3 - y) * Math.min(1, last * 5); Actor a = g.player.a; a.m.x(x); a.m.z(z); if (y > 0) a.m.y(y); a.m.vx(a.m.vy(a.m.vz(0))); a.m.fell(0); long n = System.nanoTime(); g.frame(Math.min(.05, last)); w.swap(); w.poll(); double ms = (System.nanoTime() - n) / 1e6; t.add(ms); last = ms / 1000; at += speed * Math.min(.25, last); most = Math.max(most, g.mobs.size()); } }
        say(what, t, most); if (bare > 0) System.out.printf("        ground not there yet in %.1f%% of the frames%n", 100 * bare / all);
    }
    public static void main(String[] a) throws Exception {
        System.setProperty("hp.script", "true"); Path home = Path.of(System.getProperty("home", "test-home/pace" + ProcessHandle.current().pid()));
        w = Play.w = new Window("pace", Integer.getInteger("w", 2560), Integer.getInteger("h", 1440), false, true, false); w.vsync(false); Quality q = new Quality(); q.preset(Integer.getInteger("preset", 2)); q.rt(1); q.dynamic = false; g = Play.g = new Game(w, q, home, false);
        long t0 = System.nanoTime(); g.open("pace", Integer.getInteger("seed", 1), Lands.of(0), false, false); while (g.state != Game.PLAY && System.nanoTime() - t0 < 90e9) Play.step(1); System.out.printf("PACE world open after %.1f s, start %.0f %.0f%n", (System.nanoTime() - t0) / 1e9, g.player.a.m.x(), g.player.a.m.z()); g.opt.levelUps = false; g.opt.difficulty = 0; g.road.quiet = true; g.time = .42;
        String[] s = System.getProperty("route").split(","); double[][] way = new double[s.length][]; for (int i = 0; i < s.length; i++) { String[] k = s[i].split(":"); way[i] = new double[]{Double.parseDouble(k[0]), Double.parseDouble(k[1])}; }
        Play.step(300); run(way, "cold route"); g.time = .42; ArrayList<Double> t = new ArrayList<>(); int most = 0; g.time = .45; for (int i = 0; i < 6000 && !g.world.settled(); i++) Play.step(1); double[] e = way[way.length - 1]; Actor p = g.player.a; p.m.x(e[0]); p.m.z(e[1]); p.m.y(g.world.floor(e[0], 320, e[1]) + .1); g.player.pitch = 0; Play.step(600);
        double last = 1 / 120.0; for (double at = 0; at < 20; at += last) { g.player.yaw += last * .5; long n = System.nanoTime(); g.frame(Math.min(.05, last)); w.swap(); w.poll(); double ms = (System.nanoTime() - n) / 1e6; t.add(ms); last = ms / 1000; most = Math.max(most, g.mobs.size()); } say("in the last place", t, most);
        double[][] back = new double[way.length][]; for (int i = 0; i < way.length; i++) back[i] = way[way.length - 1 - i]; y = -1; run(back, "warm route back"); System.out.println("PACE errors " + Log.errors); g.close(); w.destroy(); System.exit(0);
    }
}
