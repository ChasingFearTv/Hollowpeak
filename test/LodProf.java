package hp;
import java.util.*; import java.util.concurrent.*;
/** Times distant land tiles, single and in parallel, and samples where the time goes. */
public class LodProf { public static void main(String[] a) throws Exception {
  Gen.Shared sh = new Gen.Shared(1337); int X = Integer.parseInt(a[0]), Z = Integer.parseInt(a[1]); ThreadLocal<Mesher> tl = ThreadLocal.withInitial(() -> new Mesher(new Gen(sh)));
  for (int[] l : new int[][]{{64, 4096, 3}, {16, 1024, 5}, {4, 256, 5}}) { var ex = Executors.newFixedThreadPool(24); long t = System.nanoTime(); int n = 0; for (int j = -l[2]; j <= l[2]; j++) for (int i = -l[2]; i <= l[2]; i++) { int x = Math.floorDiv(X, l[1]) * l[1] + i * l[1], z = Math.floorDiv(Z, l[1]) * l[1] + j * l[1]; n++; ex.submit(() -> { try { tl.get().lod(x, z, l[0], 64, l[0] == 4); } catch (Throwable e) { e.printStackTrace(); } }); } ex.shutdown();
    HashMap<String, Integer> hot = new HashMap<>(); while (!ex.awaitTermination(60, TimeUnit.MILLISECONDS)) for (var e : Thread.getAllStackTraces().entrySet()) { var s = e.getValue(); if (s.length < 3 || !e.getKey().getName().startsWith("pool")) continue; String k = e.getKey().getState() + " "; int c = 0; for (var f : s) if (f.getClassName().startsWith("hp.") && c++ < 3) k += f.getMethodName() + ":" + f.getLineNumber() + " < "; hot.merge(k, 1, Integer::sum); }
    System.out.printf("step %d: %d tiles in %.2f s%n", l[0], n, (System.nanoTime() - t) / 1e9); hot.entrySet().stream().sorted((p, q) -> q.getValue() - p.getValue()).limit(7).forEach(e -> System.out.println("   " + e.getValue() + "  " + e.getKey())); }
} }
