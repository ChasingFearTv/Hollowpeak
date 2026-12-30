package hp;
import java.util.*;
import static hp.Blocks.*;
/** Lists floating isles and checks them: ./run-test.sh hp.IsleTest seed */
public class IsleTest {
    public static void main(String[] a) {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337; Gen.Shared sh = new Gen.Shared(seed); Gen g = new Gen(sh); long t0 = System.nanoTime(); List<Isles.Isle> l = g.isles.near(0, 0, 3000); int[] kinds = new int[4]; int brooks = 0, pools = 0, winds = 0, trees = 0; double[] size = new double[l.size()]; int k = 0;
        for (Isles.Isle s : l) { kinds[s.kind]++; if (s.brook) brooks++; if (s.brook && s.poolR > 0) pools++; if (s.ug > 0) winds++; trees += s.trees.size(); size[k++] = s.R; } Arrays.sort(size);
        System.out.printf("%d isles within 3 km in %.0f ms: plain %d, crag %d, split %d, ruin %d; %d brooks (%d with their own pool), %d with rising wind, %d trees; radius %.0f / %.0f / %.0f%n", l.size(), (System.nanoTime() - t0) / 1e6, kinds[0], kinds[1], kinds[2], kinds[3], brooks, pools, winds, trees, size[0], size[k / 2], size[k - 1]);
        l.sort((p, q) -> Double.compare(q.R, p.R)); for (int i = 0; i < 12; i++) { Isles.Isle s = l.get(i); System.out.printf("  %d,%d,%d R%.0f kind %d %s%s%s", (int) s.x, (int) s.y, (int) s.z, s.R, s.kind, Gen.BIOMES[s.bio], s.brook ? String.format(" brook at %.0f,%.0f to %.0f", s.lx, s.lz, s.land) : "", i % 2 == 1 ? "\n" : " |"); }
        // chunks through the ten largest: solid share, water that hangs over air away from the lip, time
        long t1 = System.nanoTime(); int[] r = new int[4]; List<int[]> cs = new ArrayList<>(); for (int i = 0; i < Math.min(16, l.size()); i++) { Isles.Isle s = l.get(i); int n = (int) (s.R / 32) + 1; for (int x = -n; x <= n; x++) for (int z = -n; z <= n; z++) cs.add(new int[]{((int) s.x >> 5) + x, ((int) s.z >> 5) + z}); } ThreadLocal<Gen> tl = ThreadLocal.withInitial(() -> new Gen(sh));
        int[] sum = cs.parallelStream().map(c -> { Chunk ck = new Chunk(c[0], c[1]); Gen q = tl.get(); q.generate(ck); int[] o = new int[4]; for (int i = 0; i < CS * CS; i++) { int lv = ck.level[i]; for (int y = SEA + 40; y < H - 2; y++) { int t = ck.T[i * H + y] & 255; if (t == SKYSILVER) o[0]++; if (t == WATER && (ck.T[i * H + y - 1] & 255) == AIR && lv > 0) o[1]++; if (smooth(ck.T[i * H + y]) && ck.D[i * H + y] <= 0) o[2]++; } } return o; }).reduce(new int[4], (p, q) -> { int[] sum4=new int[4]; for (int i=0;i<4;i++) sum4[i]=p[i]+q[i]; return sum4; });
        System.out.printf("%d chunks in %.0f ms; skysilver %d, water over air %d, solid without density %d%n", cs.size(), (System.nanoTime() - t1) / 1e6, sum[0], sum[1], sum[2]);
        if(sum[1]!=0 || sum[2]!=0) throw new AssertionError("Unsupported water or missing natural density");
    }
}
