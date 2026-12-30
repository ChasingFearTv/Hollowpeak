package engine.anim;
import java.util.*;

/** A skeleton in its rest pose. Every bone points from its joint to its tip and starts unrotated, so a pose is just one rotation per bone. */
public final class Rig {
    /** What the solver keeps of this skeleton, see Solver.of. */ Object core; Solver coreOf; int coreSize; /** The bones ids are of, in the order of the solver. */ int[] coreIds;
    public static final class Bone { public final String name; public final int id, parent; public double x, y, z, tx, ty, tz; public int part; /** Radius used when the bone collides as a ragdoll. */ public double r; public boolean soft; /** The bone at whose joint this one turns half as far, see halves(), or 0. */ public int mid; /** See hangs(). */ public double hang, drag; /** A soft part of the body around the line from its joint to its tip, see flesh(). */ public boolean flesh; /** How far its pull reaches, how fast it swings (times a second), how far it may swing, the joint that tenses it (-1 none) and how much it swells then. */ public double reach, pitch, most, tense; public int flex = -1; /** A bone of a finger (see Fingers): 1 to 4 from the index on, 5 the thumb, and which joint of it, from 0. */ public int digit, knuckle; /** Turns with the bone behind its parent, this share of it, around the parent's length: see twist(). */ public double twist; /** Neither felt by blows nor by a falling body, it only follows its parent. */ public boolean rides() { return mid > 0 || flesh || digit > 0 || twist > 0; } Bone(String n, int i, int p, double[] v) { name = n; id = i; parent = p; x = v[0]; y = v[1]; z = v[2]; tx = v[3]; ty = v[4]; tz = v[5]; r = v.length > 6 ? v[6] : .06; } }
    public final ArrayList<Bone> bones = new ArrayList<>(); private final HashMap<String, Integer> names = new HashMap<>();
    /** Body parts that can come off: part number, the bone whose joint is the cut, and the parent part. Part 0 is the core. */
    public static final class Cut { public final int part, bone, parentPart; public final double r; Cut(int p, int b, int pp, double r) { part = p; bone = b; parentPart = pp; this.r = r; } } public final ArrayList<Cut> cuts = new ArrayList<>();
    /** Bones that move together as a stiff trunk when the body goes limp. */
    public final ArrayList<Integer> trunk = new ArrayList<>();
    public Rig bone(String name, String parent, double... v) { int p = parent == null ? -1 : id(parent), i = bones.size(); Bone b = new Bone(name, i, p, v); if (p >= 0) b.part = bones.get(p).part; bones.add(b); names.put(name, i); return this; }
    /** Size of the hands, 1 for a person 1.72 m tall, and whether they have fingers. */ public double hand = 1; public boolean digits;
    Rig digit(int f, int k) { Bone b = bones.get(bones.size() - 1); b.digit = f; b.knuckle = k; return this; }
    /** Makes the last bone, which starts where its parent does, carry the skin along the parent and share the turning of the hand: a wrist turns along the whole forearm, not in one place. */ Rig twist(double share) { bones.get(bones.size() - 1).twist = share; return this; }
    /**
     * Joints between the joints: at every knee, elbow, neck and tail a small bone that turns half as far as the joint itself carries the skin around the bend, so that it bows instead of folding in one line.
     * Returns for every bone the one at its joint, or -1. Call it after all other bones.
     */
    int[] halves() { int n = bones.size(); int[] at = new int[n]; for (int i = 0; i < n; i++) { Bone b = bones.get(i); at[i] = -1; if (b.parent < 0 || b.rides() || b.hang > 0 || b.name.equals("jaw") || b.name.startsWith("jaw") || b.name.equals("lid")) continue; at[i] = bones.size(); bone("half:" + b.name, bones.get(b.parent).name, b.x, b.y, b.z, b.x, b.y + .01, b.z, .01); Bone h = bones.get(at[i]); h.mid = i; h.part = bones.get(b.parent).part; } return at; }
    /** Swings on its parent like a tail. */ public Rig soft() { bones.get(bones.size() - 1).soft = true; return this; } /** Hangs from its parent by its weight, like hair (hang below 1) or a cape (1, stays behind the back); drag: how much the air slows it. See Strand. */ public Rig hangs(double hang, double drag) { Bone b = bones.get(bones.size() - 1); b.soft = true; b.hang = hang; b.drag = drag; return this; } public Rig trunk(String... n) { for (String s : n) trunk.add(id(s)); return this; }
    /**
     * Makes the last bone a piece of flesh: muscle, belly or anything else that has a size of its own and swings a little (see Flesh). It turns with its parent and
     * takes over the skin and the clothes within reach. Add flesh after all other bones.
     */
    public Rig flesh(double reach, double pitch, double most) { Bone b = bones.get(bones.size() - 1); b.flesh = true; b.reach = reach; b.pitch = pitch; b.most = most; return this; }
    /** The last piece of flesh swells while this joint is bent. */ public Rig flexes(String joint, double much) { Bone b = bones.get(bones.size() - 1); b.flex = id(joint); b.tense = much; return this; }
    /** Makes the last bone, and everything later attached to it, a part that can be severed. r is the thickness at the joint. */
    public Rig cut(double r) { Bone b = bones.get(bones.size() - 1); int part = cuts.size() + 1; cuts.add(new Cut(part, b.id, bones.get(b.parent).part, r)); b.part = part; return this; }
    /** Moves joints and tips to where a model has them (six numbers for each bone named). Before the rig is used. */ public Rig place(Map<String, double[]> at) { core = null; for (var e : at.entrySet()) { int i = find(e.getKey()); if (i < 0) continue; Bone b = bones.get(i); double[] v = e.getValue(); b.x = v[0]; b.y = v[1]; b.z = v[2]; b.tx = v[3]; b.ty = v[4]; b.tz = v[5]; } return this; }
    public int id(String n) { Integer i = names.get(n); if (i == null) throw new IllegalArgumentException("no bone " + n); return i; } public int find(String n) { return names.getOrDefault(n, -1); } public int size() { return bones.size(); } public Bone get(int i) { return bones.get(i); }
    public Cut cut(int part) { return part <= 0 || part > cuts.size() ? null : cuts.get(part - 1); }
    /** Bit mask of a part and all parts hanging from it. */
    public int subtree(int part) { int m = 1 << part; for (Cut c : cuts) if ((m >> c.parentPart & 1) != 0) m |= 1 << c.part; return m; }
    public int allParts() { return (1 << cuts.size() + 1) - 1; }
}
