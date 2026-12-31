package hp;

import java.util.*;

/** Time per chunk of the old and the new world on the same coordinates, one thread: RealmBench seeds(1,42) half x:z ... Alone, please. */
public final class RealmBench {
    public static void main(String[] a) {
        Gen.Generation[] kinds = {Gen.Generation.WILDS, Gen.Generation.REALMS}; long[][] all = new long[2][0];
        for (String s : a[0].split(",")) for (int k = 2; k < a.length; k++) { String[] p = a[k].split(":"); int cx = Integer.parseInt(p[0]) >> 5, cz = Integer.parseInt(p[1]) >> 5, half = Integer.parseInt(a[1]);
            for (int i = 0; i < 2; i++) { Gen g = new Gen(new Gen.Shared(Integer.parseInt(s), Lands.WILD, kinds[i])); long[] t = new long[(2 * half + 1) * (2 * half + 1)]; int n = 0;
                for (int j = -half; j <= half; j++) for (int l = -half; l <= half; l++) { long b = System.nanoTime(); g.generate(new Chunk(cx + j, cz + l)); t[n++] = System.nanoTime() - b; }
                EcologyBench.report(s + " " + a[k] + " " + kinds[i], t.clone()); long[] o = Arrays.copyOf(all[i], all[i].length + n); System.arraycopy(t, 0, o, all[i].length, n); all[i] = o; } }
        for (int i = 0; i < 2; i++) { int late = 0; for (long v : all[i]) if (v > 500_000_000L) late++; EcologyBench.report("all " + kinds[i] + " (" + late + " over half a second)", all[i]); }
    }
}
