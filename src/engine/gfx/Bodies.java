package engine.gfx;
import static engine.gfx.Gl.*;
import java.nio.*; import java.util.*;

/** Skinned meshes: characters, creatures, tools, dropped items. Each draw() adds one instance for this frame. */
public final class Bodies {
    public static final int VERT = 9; public static final class Mesh { int base, first, count; public int bones; public float radius = 1.5f; /** A simpler mesh on the same bones that may cast the shadow of this one from further away. */ public Mesh lite; /** How far it reaches from HEART in its rest pose. */ private float reach; public int[] v, i; public Mesh(int[] v, int[] i, int bones) { this.v = v; this.i = i; this.bones = bones; } boolean ready; }
    private int verts, index, nv, ni, maxV = 3_000_000, maxI = 9_000_000; private final Gpu.Stream inst = new Gpu.Stream(160 * 8192), bone = new Gpu.Stream(48L * 160000), cmd = new Gpu.Stream(20 * 8192 * PASSES); private ByteBuffer ib, bb; private int n, nb; private final ArrayList<Mesh> order = new ArrayList<>(); private final ArrayList<float[]> spheres = new ArrayList<>();
    /** Every pass draws only what it can see: 0 is the picture, 1 to 3 are the shadow maps. */ private static final int PASSES = 4; private static final float HEART = .9f; private final int[] from = new int[PASSES], many = new int[PASSES]; private final float[] at = new float[4 * 8192];
    public Bodies() { verts = Gpu.local(maxV * 36L); index = Gpu.local(maxI * 4L); ib = inst.next(); bb = bone.next(); }
    /** Added to everything drawn from now on: things only the shadows see, or that cast none. */ public int pass; public static final int NO_SHADOW = 1 << 16, ONLY_SHADOW = 1 << 17;
    /** Shape of the head of everything drawn from now on (sixty numbers of six bits, see head.glsl) and 1 + the face set it is measured in, 0 for none. */ public final int[] head = new int[12]; public int headSet;
    private boolean full; private static int grown(int b, long used, long size) { int n = Gpu.local(size); glCopyNamedBufferSubData(b, n, 0, 0, used); glDeleteBuffers(b); return n; }
    private boolean upload(Mesh m) { if (m.ready) return true; if (nv + m.v.length / VERT > maxV || ni + m.i.length > maxI) { int v = Math.max(maxV, Math.min(24_000_000, Math.max(maxV * 3 / 2, nv + m.v.length / VERT))), i = Math.max(maxI, Math.min(72_000_000, Math.max(maxI * 3 / 2, ni + m.i.length))); if (nv + m.v.length / VERT > v || ni + m.i.length > i) { if (!full) engine.core.Log.error("skinned mesh memory is full", null); full = true; return false; } verts = grown(verts, nv * 36L, v * 36L); index = grown(index, ni * 4L, i * 4L); maxV = v; maxI = i; } float far = 0; for (int i = 0; i < m.v.length; i += VERT) { float a = Float.intBitsToFloat(m.v[i]), b = Float.intBitsToFloat(m.v[i + 1]) - HEART, c = Float.intBitsToFloat(m.v[i + 2]); far = Math.max(far, a * a + b * b + c * c); } m.reach = (float) Math.sqrt(far); m.base = nv; m.first = ni; m.count = m.i.length; Gpu.put(verts, nv * 36L, m.v); Gpu.put(index, ni * 4L, m.i); nv += m.v.length / VERT; ni += m.i.length; m.v = m.i = null; m.ready = true; return true; }
    /** Bones hold 12 floats each (3 rows of a 3x4 matrix) taking rest-pose positions to camera-relative ones. fx: hurt flash, dissolve, extra glow, fixed light or -1. */
    public boolean draw(Mesh m, float[] bones, int mask, int cuts, int face, int tintA, int tintB, float hurt, float dissolve, float glow, float light) { return draw(m, bones, mask, cuts, face, null, tintA, tintB, 0, hurt, dissolve, glow, light, 0, 0); }
    /** Also with a third tint, a bit mask of zones to leave out (see Sculpt.zone), and marks: patterns painted on skin in the third colour. face is 0 for things without a face, otherwise 1 + the face set in Renderer.faceRects; look then holds four numbers of expression (Face.pack) and four of appearance (Face.look). */
    public boolean draw(Mesh m, float[] bones, int mask, int cuts, int face, int[] look, int tintA, int tintB, int tintC, float hurt, float dissolve, float glow, float light, int hide, int marks) {
        if (n >= 8192 || nb + m.bones > 160000 || !upload(m)) return false; bb.asFloatBuffer().put(bones, 0, m.bones * 12); bb.position(bb.position() + m.bones * 48); for (int k = 0; k < 3; k++) at[n * 4 + k] = bones[k * 4 + 1] * HEART + bones[k * 4 + 3]; at[n * 4 + 3] = (float) Math.sqrt(bones[0] * bones[0] + bones[4] * bones[4] + bones[8] * bones[8]) * m.reach * 1.5f + .25f; ib.putInt(nb).putInt(mask).putInt(cuts).putInt(look == null ? 0 : face); tint(tintA); tint(tintB); ib.putFloat(hurt).putFloat(dissolve).putFloat(glow).putFloat(light); ib.putInt(m.base).putInt(marks).putInt(tintC).putInt(hide | pass | headSet << 18); for (int i = 0; i < 8; i++) ib.putInt(look == null ? 0 : look[i]); for (int i = 0; i < 12; i++) ib.putInt(headSet == 0 ? 0 : head[i]); order.add(m); nb += m.bones; n++; return true;
    }
    /** Light along the edges of precious things for the marks of draw(): strength 0 to 4 and its colour. */ public static int aura(int strength, int rgb) { return strength <= 0 ? 0 : Math.min(4, strength) << 8 | (rgb >> 17 & 127) << 25 | (rgb >> 9 & 127) << 18 | (rgb >> 1 & 127) << 11; }
    private void tint(int c) { ib.putFloat((c >> 16 & 255) / 255f).putFloat((c >> 8 & 255) / 255f).putFloat((c & 255) / 255f).putFloat(c >>> 24 == 0xfe ? 2 : 1); /* 2: a painted thing only leans towards this colour */ }
    void prepare() { prepare(null, null); }
    /** Lists what every pass draws. view: from camera-relative places to the screen; shade: to the square 0 to 1 of each shadow map. */
    void prepare(float[] view, float[][] shade) {
        ByteBuffer c = cmd.next(); Mesh[] all = order.toArray(new Mesh[0]); int total = 0; for (int p = 0; p < PASSES; p++) { from[p] = total; if (p > 0 && shade == null) { many[p] = 0; continue; }
            for (int i = 0; i < n; i++) { Mesh m = all[i]; float x = at[i * 4], y = at[i * 4 + 1], z = at[i * 4 + 2], r = at[i * 4 + 3];
                if (p == 0) { if (view != null && hidden(view, x, y, z, r)) continue; }
                else { float[] s = shade[p - 1]; float e = (float) Math.sqrt(s[0] * s[0] + s[4] * s[4] + s[8] * s[8]) * r, u = s[0] * x + s[4] * y + s[8] * z + s[12], v = s[1] * x + s[5] * y + s[9] * z + s[13]; if (u < -e || u > 1 + e || v < -e || v > 1 + e || p > 1 && e < .0016f) continue; if (m.lite != null && (p > 1 || x * x + y * y + z * z > 49) && upload(m.lite)) m = m.lite; }
                c.putInt(m.count).putInt(1).putInt(m.first).putInt(m.base).putInt(i); total++; } many[p] = total - from[p]; }
    }
    /** Whether a ball lies wholly beside, above, below or behind what the camera sees. */
    private static boolean hidden(float[] m, float x, float y, float z, float r) { for (int k = 0; k < 4; k++) { int a = k >> 1; float s = (k & 1) == 0 ? 1 : -1, A = m[3] + s * m[a], B = m[7] + s * m[4 + a], C = m[11] + s * m[8 + a], D = m[15] + s * m[12 + a]; if (A * x + B * y + C * z + D < -r * (float) Math.sqrt(A * A + B * B + C * C)) return true; } return false; }
    void render() { render(0); }
    void render(int pass) { if (many[pass] == 0) return; inst.bind(10); bone.bind(11); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 12, verts); glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, index); glBindBuffer(GL_DRAW_INDIRECT_BUFFER, cmd.id); glMultiDrawElementsIndirect(GL_TRIANGLES, GL_UNSIGNED_INT, cmd.offset() + from[pass] * 20L, many[pass], 0); }
    void endFrame() { n = nb = pass = headSet = 0; order.clear(); ib = inst.next(); bb = bone.next(); }
    /** Starts a separate small batch, for example the item icons. */
    void flushAs(Runnable r) { prepare(); r.run(); endFrame(); glFinish(); }
}
