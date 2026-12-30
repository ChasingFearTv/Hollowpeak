package engine.anim;

/**
 * Bends skeletons and places them in the world with something faster than this package, if the game brings it (see hp.Bones). Everything goes over as plain lists of numbers.
 * The Java beside each call does the same and is used when there is none, or when it answers false: change both.
 */
public abstract class Solver {
    /** Null: this package does everything itself. */ public static volatile Solver core;
    /** Numbers per bone, see table. */ public static final int WIDE = 22;

    /** What the solver keeps of a skeleton, or null when it cannot use it. */ public abstract Object rig(double[] table, int[] ids, double hand);
    public abstract boolean bend(Object rig, double[] c, double[] with, double[] out);
    public abstract boolean quad(Object rig, double[] build, double[] state, double dt, double[] out);
    public abstract boolean crawl(Object rig, double[] build, double[] state, double dt, double[] out);
    public abstract boolean hands(double[] state, double[] asked, double[] out);
    public abstract boolean ease(Object rig, double[] q, double[] kept, double most);
    public abstract boolean place(Object rig, double[] q, double[] root, double[] where, double[] joint, double[] size, double[] had, double[] wq, double[] wp);
    public abstract boolean skin(Object rig, double[] wq, double[] wp, double[] eye, double[] size, double[] shape, double[] sway, float[] out);

    /** A movement: its times and key poses. */ public abstract Object clip(double[] t, double[] k);
    public abstract boolean at(Object clip, double x, double[] out);
    /** Six ways to stand, three to sit, walk, run, float and swim. */ public abstract Object gaits(Object[] clips);
    /** A fighting style: how many light, heavy, sprinting and airborne moves, their clips and five numbers of each. */ public abstract Object style(double[] ready, double[] guard, double speed, int[] many, Object[] clips, double[] numbers);
    public abstract boolean fight(Object gaits, Object style, Object attack, Object act, Object dodge, double[] fighter, double[] flow, double[] out, double dt);
    public abstract boolean travel(Object gaits, double[] travel, double[] stance, double[] out);

    /** Tails, hair and capes of one body; lies: the bones hair and capes lie on, see LIES. */ public abstract Object soft(Object rig, int[] lies, double t);
    public abstract boolean soft(Object soft, Object rig, double[] air, boolean fresh, double[] q, double[] wq, double[] wp, double[] had, double quick);
    /** The flesh of one body. */ public abstract Object flesh(Object rig);
    /** Gives how far the farthest part has moved. */ public abstract double flesh(Object flesh, Object rig, double[] how, double[] wq, double[] wp, double[] wide, double[] shape, double[] weight, double[] out);
    /** 1 when it hits, 0 when not, -1 when Java has to look. */ public abstract int hit(Object rig, double[] wq, double[] wp, double[] line, boolean sweep, int mask, double[] out);

    /** How many numbers Travel has. */ public static final int TRAVEL = 14;
    public static void put(Motion.Travel s, double[] o, int i) {
        o[i] = s.left; o[i + 1] = s.forward; o[i + 2] = s.turn; o[i + 3] = s.vy; o[i + 4] = s.phase; o[i + 5] = s.time; o[i + 6] = s.seed; o[i + 7] = s.crouch; o[i + 8] = s.landing; o[i + 9] = s.seat; o[i + 10] = s.seatY; o[i + 11] = s.air; o[i + 12] = s.ready;
        o[i + 13] = (s.steady ? 1 : 0) | (s.full ? 2 : 0) | (s.doze ? 4 : 0) | (s.ground ? 8 : 0) | (s.swim ? 16 : 0) | (s.climb ? 32 : 0) | (s.glide ? 64 : 0);
    }
    /** What a step changes. */ public static void get(Motion.Travel s, double[] o, int i) { s.phase = o[i + 4]; s.time = o[i + 5]; s.landing = o[i + 8]; s.air = o[i + 11]; s.ready = o[i + 12]; }
    private Object gaits; /** The movements that getting around is made of. */
    public final Object gaits() {
        if (gaits == null) { Object[] o = new Object[13]; int n = 0; for (String s : new String[]{"stand1", "stand2", "stand5", "stand3", "stand6", "stand4", "sit1", "sit2", "sit3", "walk", "run", "float", "swim"}) { Motion.Clip c = Moves.look(s); o[n++] = c == null ? null : of(c); } gaits = gaits(o); }
        return gaits;
    }
    public final Object of(Motion.Clip c) { if (c.core == null || c.coreOf != this) { c.core = c.handed(this); c.coreOf = this; } return c.core; }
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
            for (double v : new double[]{b.x, b.y, b.z, b.tx, b.ty, b.tz, b.parent, b.mid, b.twist, b.digit, (b.soft || b.hang > 0 || b.digit > 0 || b.rides() ? 1 : 0) + (b.flesh ? 2 : 0) + (b.soft ? 4 : 0), kind, n == null ? 0 : n[0], n == null ? 0 : n[1], b.part, b.r, b.hang, b.drag, b.pitch, b.most, b.tense, b.flex}) t[o++] = v;
        }
        return t;
    }
    /** The bones that a kind of body is moved by: two legs, four legs or many. */
    private static int[] ids(Rig r) {
        String[] n = {}; if (r.find("spine") >= 0 && r.find("armL") >= 0) n = PERSON; else if (r.find("hindL") >= 0) n = QUAD; else if (r.find("leg0L") >= 0) { int k = 0; while (r.find("leg" + k + "L") >= 0) k++; n = new String[5 + 6 * k]; System.arraycopy(CRAWLER, 0, n, 0, 5); for (int i = 0, o = 5; i < k; i++) for (String s : new String[]{"L", "R"}) for (String p : new String[]{"leg", "low", "tip"}) n[o++] = p + i + s; }
        int[] ids = new int[n.length]; for (int i = 0; i < n.length; i++) ids[i] = r.find(n[i]); return ids;
    }
    static final String[] PERSON = {"hips", "spine", "chest", "head", "armL", "foreL", "handL", "armR", "foreR", "handR", "legL", "shinL", "footL", "legR", "shinR", "footR"}, QUAD = {"hips", "chest", "neck", "head", "hindL", "hindloL", "hindftL", "hindR", "hindloR", "hindftR", "foreL", "foreloL", "foreftL", "foreR", "foreloR", "foreftR"}, LIES = {"head", "chest", "armL", "armR", "spine", "legL", "legR"}, CRAWLER = {"hips", "belly", "head", "jawL", "jawR"};
    static double[] four(double[] a, int o) { return new double[]{a[o], a[o + 1], a[o + 2], a[o + 3]}; }
    /** Writes the turns of these bones into a pose. */ static void give(Pose p, int n, double[] q) { int[] ids = p.rig.coreIds; for (int i = 0; i < n; i++) p.q[ids[i]] = four(q, i * 4); }
    static double[] flat(double[][] a, int wide, double[] into, double... none) { if (a == null) return null; if (into == null) into = new double[a.length * wide]; for (int i = 0; i < a.length; i++) System.arraycopy(a[i] == null ? none : a[i], 0, into, i * wide, wide); return into; }
}
