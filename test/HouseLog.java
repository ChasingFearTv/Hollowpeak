package hp;
import java.io.*; import java.util.*;

/** Draws houses, gates and towers in every style with Java and writes a number for each into a file, after the facts about blocks. The test in core/src/build/houses.rs reads it (HP_HOUSES) and draws the same with Rust. */
public class HouseLog {
    private static long h; private static void mix(int v) { h = (h ^ v) * 1099511628211L; } private static void mix(List<int[]> l) { mix(l.size()); for (int[] q : l) for (int v : q) mix(v); }
    static void main(String[] a) throws Exception {
        Houses.Style[] styles = {Houses.CAMP, Houses.COURT, Houses.VALE, Houses.HILL, Houses.PINE, Houses.DESERT, Houses.BLOSSOM, Houses.FEN, Houses.STEPPE, Houses.GROVE}; Job[] jobs = Job.values(); int n = 0;
        try (var o = new DataOutputStream(new BufferedOutputStream(new FileOutputStream(a[0])))) { byte[] f = Core.facts(); o.write(f);
            for (int s = 0; s < styles.length; s++) for (int kind = 0; kind < 6; kind++) for (int arg = 0; arg < new int[]{jobs.length, 3, 3, 9, 5, 2}[kind]; arg++) for (int seed = 0; seed < 24; seed++) {
                int ca = seed * 0x3f1d57 & 0xffffff, cb = seed * 0x91c2a3 & 0xffffff; Houses w = new Houses(styles[s], new Random(seed * 977L + arg), ca, cb); h = 1469598103934665603L;
                for (int k = 0; k < 2; k++) { Houses.Plan p = switch (kind) { case 0 -> w.build(jobs[arg]); case 1 -> w.gate(arg); case 2 -> w.turret(arg, 4 + seed % 4); case 3 -> w.barracks(arg + 2); case 4 -> w.centre(arg); default -> w.stall(jobs[seed % jobs.length], arg > 0); }; p = p.turned(seed); mix(p.b.cells); mix(p.beds); mix(p.posts); mix(p.smoke); mix(p.bars); for (Job j : p.folk) mix(j.ordinal()); if (p.work != null) for (int v : p.work) mix(v); mix(p.job.ordinal()); mix(p.x0); mix(p.x1); mix(p.z0); mix(p.z1); }
                o.writeByte(s); o.writeByte(kind); o.writeByte(arg); o.writeByte(seed); o.writeLong(h); n++; } }
        System.out.println(n + " houses written");
    }
}
