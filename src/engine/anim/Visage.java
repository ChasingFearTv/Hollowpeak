package engine.anim;
import engine.core.Log; import engine.gfx.Gpu; import java.nio.*; import java.nio.file.*; import java.util.concurrent.ConcurrentHashMap; import java.util.zip.*;

/**
 * A living head somebody modelled elsewhere: its own mesh with free eyelids and lips, eyeballs, lashes, teeth and tongue (made by tools/face.py, moved and painted by res/shaders/visage.glsl).
 * It stands where the head of the hero is.
 */
public final class Visage {
    /** What a piece is. */ static final int SKIN = 0, EYE = 1, LASH = 2, MOUTH = 3; /** Numbers of one corner: place, normal, way of the upper lid, of the lower one, share of the jaw, red of the lips, way forward over the eyeball, and three more that depend on the piece. */ static final int N = 14;
    static final class Piece { int kind; float[] v; int[] t; }
    private static final ConcurrentHashMap<String, Visage> ALL = new ConcurrentHashMap<>();
    /** The full pieces, then those for people far away. */ final Piece[][] level = new Piece[2][]; /** The room it fills. */ public final Body solid; long sum;
    /** The head in res/bodies with this name. */ public static Visage of(String name) { return ALL.computeIfAbsent(name, n -> { try { return new Visage(n); } catch (Exception e) { Log.error("head " + n, e); throw new IllegalStateException(e); } }); }
    private Visage(String n) throws Exception {
        byte[] a = Files.readAllBytes(Gpu.res.resolve("bodies").resolve(n + ".mesh")); solid = Body.of(n); CRC32C c = new CRC32C(); c.update(a); sum = c.getValue(); ByteBuffer h = ByteBuffer.wrap(a); byte[] d = new byte[h.getInt()]; Inflater i = new Inflater(); i.setInput(a, 4, a.length - 4); int at = 0; while (at < d.length) { int k = i.inflate(d, at, d.length - at); if (k <= 0) throw new DataFormatException("cut short"); at += k; } i.end();
        ByteBuffer b = ByteBuffer.wrap(d); for (int l = 0; l < 2; l++) { level[l] = new Piece[b.getInt()]; for (int k = 0; k < level[l].length; k++) { Piece p = level[l][k] = new Piece(); p.kind = b.getInt(); p.v = new float[b.getInt() * N]; p.t = new int[b.getInt() * 3]; b.asFloatBuffer().get(p.v); b.position(b.position() + p.v.length * 4); b.asIntBuffer().get(p.t); b.position(b.position() + p.t.length * 4); } }
    }
}
