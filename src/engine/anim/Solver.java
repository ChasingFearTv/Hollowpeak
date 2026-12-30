package engine.anim;

/**
 * Bends skeletons and places them in the world with something faster than this package, if the game brings it (see hp.Bones). Everything goes over as plain lists of numbers.
 * The Java beside each call does the same and is used when there is none, or when it answers false: change both.
 */
public abstract class Solver {
    /** Null: this package does everything itself. */ public static volatile Solver core;
    /** Numbers per bone, see table. */ static final int WIDE = 14;

    /** What the solver keeps of a skeleton, or null when it cannot use it. */ protected abstract Object rig(double[] table, int[] ids, double hand);
    protected abstract boolean bend(Object rig, double[] c, double[] with, double[] out);
    protected abstract boolean quad(Object rig, double[] build, double[] state, double dt, double[] out);
    protected abstract boolean crawl(Object rig, double[] build, double[] state, double dt, double[] out);
    protected abstract boolean hands(double[] state, double[] asked, double[] out);
    protected abstract boolean ease(Object rig, double[] q, double[] kept, double most);
    protected abstract boolean place(Object rig, double[] q, double[] root, double[] where, double[] joint, double[] size, double[] had, double[] wq, double[] wp);
    protected abstract boolean skin(Object rig, double[] wq, double[] wp, double[] eye, double[] size, double[] shape, double[] sway, float[] out);

    /** The skeleton as the solver knows it, handed over when it is first needed. */
    final Object of(Rig r) {
        if (r.core == null || r.coreOf != this || r.coreSize != r.size()) { Object o = rig(table(r), ids(r), r.hand); r.core = o == null ? NONE : o; r.coreOf = this; r.coreSize = r.size(); r.coreIds = ids(r); }
        return r.core == NONE ? null : r.core;
    }
    private static final Object NONE = new Object();
    private static double[] table(Rig r) {
        double[] t = new double[r.size() * WIDE]; int o = 0;
        for (Rig.Bone b : r.bones) {
            double[] n = Pose.lean(r, b); int kind = b.name.startsWith("arm") ? 1 : b.name.startsWith("leg") ? 2 : b.name.startsWith("hind") ? 3 : 0;
            for (double v : new double[]{b.x, b.y, b.z, b.tx, b.ty, b.tz, b.parent, b.mid, b.twist, b.digit, (b.soft || b.hang > 0 || b.digit > 0 || b.rides() ? 1 : 0) + (b.flesh ? 2 : 0), kind, n == null ? 0 : n[0], n == null ? 0 : n[1]}) t[o++] = v;
        }
        return t;
    }
    /** The bones that a kind of body is moved by: two legs, four legs or many. */
    private static int[] ids(Rig r) {
        String[] n = {}; if (r.find("spine") >= 0 && r.find("armL") >= 0) n = PERSON; else if (r.find("hindL") >= 0) n = QUAD; else if (r.find("leg0L") >= 0) { int k = 0; while (r.find("leg" + k + "L") >= 0) k++; n = new String[5 + 6 * k]; System.arraycopy(CRAWLER, 0, n, 0, 5); for (int i = 0, o = 5; i < k; i++) for (String s : new String[]{"L", "R"}) for (String p : new String[]{"leg", "low", "tip"}) n[o++] = p + i + s; }
        int[] ids = new int[n.length]; for (int i = 0; i < n.length; i++) ids[i] = r.find(n[i]); return ids;
    }
    static final String[] PERSON = {"hips", "spine", "chest", "head", "armL", "foreL", "handL", "armR", "foreR", "handR", "legL", "shinL", "footL", "legR", "shinR", "footR"}, QUAD = {"hips", "chest", "neck", "head", "hindL", "hindloL", "hindftL", "hindR", "hindloR", "hindftR", "foreL", "foreloL", "foreftL", "foreR", "foreloR", "foreftR"}, CRAWLER = {"hips", "belly", "head", "jawL", "jawR"};
    static double[] four(double[] a, int o) { return new double[]{a[o], a[o + 1], a[o + 2], a[o + 3]}; }
    /** Writes the turns of these bones into a pose. */ static void give(Pose p, int n, double[] q) { int[] ids = p.rig.coreIds; for (int i = 0; i < n; i++) p.q[ids[i]] = four(q, i * 4); }
    static double[] flat(double[][] a, int wide, double[] into, double... none) { if (a == null) return null; if (into == null) into = new double[a.length * wide]; for (int i = 0; i < a.length; i++) System.arraycopy(a[i] == null ? none : a[i], 0, into, i * wide, wide); return into; }
}
