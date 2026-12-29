package hp;

import java.util.*;

/** Where does the time go when new land is made? GenProf seed style chunks x z: one thread works, another looks at it. */
public class GenProf {
    public static void main(String[] a) throws Exception {
        int seed = Integer.parseInt(a[0]), style = Integer.parseInt(a[1]), n = Integer.parseInt(a[2]), x0 = Integer.parseInt(a[3]) >> 5, z0 = Integer.parseInt(a[4]) >> 5; Gen g = new Gen(new Gen.Shared(seed, Lands.of(style))); boolean[] done = {false}; double[] slow = {0};
        Thread t = new Thread(() -> { int w = (int) Math.sqrt(n); for (int k = 0; k < n; k++) { long s = System.nanoTime(); Chunk c = new Chunk(x0 + k % w, z0 + k / w); g.generate(c); double ms = (System.nanoTime() - s) / 1e6; if (ms > 150) System.out.printf("  chunk %d: %.0f ms%n", k, ms); slow[0] = Math.max(slow[0], ms); } done[0] = true; }, "gen");
        HashMap<String, Integer> self = new HashMap<>(), all = new HashMap<>(); long s = System.nanoTime(); t.start(); int c = 0; while (!done[0]) { Thread.sleep(4); StackTraceElement[] e = t.getStackTrace(); if (e.length == 0) continue; c++; HashSet<String> seen = new HashSet<>(); for (int i = 0; i < e.length; i++) { String m = e[i].getClassName().replace("hp.", "") + "." + e[i].getMethodName(); if (i == 0) self.merge(m, 1, Integer::sum); if (seen.add(m)) all.merge(m, 1, Integer::sum); } }
        System.out.printf("%d chunks in %.1f s, slowest %.0f ms%n", n, (System.nanoTime() - s) / 1e9, slow[0]); int C = c; for (var m : List.of(all, self)) { System.out.println(m == all ? "within:" : "itself:"); m.entrySet().stream().sorted((p, q) -> q.getValue() - p.getValue()).limit(22).forEach(e -> System.out.printf("  %5.1f%% %s%n", 100.0 * e.getValue() / C, e.getKey())); }
    }
}
