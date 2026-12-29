package engine.anim;
import engine.core.Log; import engine.gfx.*; import java.nio.*; import java.nio.charset.StandardCharsets; import java.nio.file.*; import java.util.*; import java.util.concurrent.*;

/** Solid things made from pictures (see tools/art): their shapes come from gear.bin, their surfaces from the picture sheets next to it. Everything lies along +z with the hand at the origin; what was left in the picture faces -y, its front +x. */
public final class Relief {
    /** One thing. v: eight numbers per corner (x, y, z, its normal, place in the sheet); zone: 1 head, 0 haft, +2 the hollow back of a shield. */
    public static final class Piece { public String name; public int sheet, corners; public float[] v; byte[] zone; int[] tri; public final float[] min = {9, 9, 9}, max = {-9, -9, -9}; /** Mean brightness of head and haft where they take another colour. */ public float head, haft; /** Where a jewel fits: along the thing and how far out. */ public float gemZ, gemX; }
    /** A flat picture to bend around a body (tools/art/suit.py): its sheet and place there. kind: F the whole width, R or L from the middle to the side, O from the front edge to the outside, D round. mean is its brightness. */
    public record Panel(String name, char kind, int sheet, double u, double v, double w, double h, float mean) { }
    private static final Map<String, Panel> PANELS = new HashMap<>(); public static Panel panel(String name) { return PANELS.get(name); }
    private static final Map<String, Piece> ALL = new HashMap<>(); private static Path dir; private static int sheets; private static List<Future<ByteBuffer>> pictures;
    /** Reads the shapes and starts reading the pictures; upload() then waits for them. */
    public static synchronized void load(Path d) {
        if (dir != null) return; dir = d; Path f = d.resolve("gear.bin"); if (!Files.exists(f)) return;
        try { ByteBuffer b = ByteBuffer.wrap(Files.readAllBytes(f)).order(ByteOrder.LITTLE_ENDIAN); sheets = b.getInt(); int n = b.getInt(); for (int i = 0; i < n; i++) { Piece p = new Piece(); byte[] s = new byte[b.getInt()]; b.get(s); p.name = new String(s, StandardCharsets.UTF_8); p.sheet = b.getInt(); p.corners = b.getInt(); int t = b.getInt(); p.head = b.getFloat(); p.haft = b.getFloat(); p.gemZ = b.getFloat(); p.gemX = b.getFloat(); p.v = new float[p.corners * 8]; b.asFloatBuffer().get(p.v); b.position(b.position() + p.v.length * 4); p.zone = new byte[p.corners]; b.get(p.zone); p.tri = new int[t]; b.asIntBuffer().get(p.tri); b.position(b.position() + t * 4); for (int k = 0; k < p.v.length; k++) if (k % 8 < 3) { p.min[k % 8] = Math.min(p.min[k % 8], p.v[k]); p.max[k % 8] = Math.max(p.max[k % 8], p.v[k]); } ALL.put(p.name, p); }
            Path l = d.resolve("suit.txt"); if (Files.exists(l)) for (String s : Files.readAllLines(l)) { String[] q = s.trim().split(" "); if (q.length < 8) continue; Panel p = new Panel(q[0], q[1].charAt(0), Integer.parseInt(q[2]), Double.parseDouble(q[3]), Double.parseDouble(q[4]), Double.parseDouble(q[5]), Double.parseDouble(q[6]), Float.parseFloat(q[7])); PANELS.put(q[0], p); sheets = Math.max(sheets, p.sheet() + 1); }
            pictures = new ArrayList<>(); for (int i = 0; i < sheets * 2; i++) { Path q = d.resolve("gear" + i / 2 + (i % 2 == 0 ? "" : "m") + ".png"); FutureTask<ByteBuffer> t = new FutureTask<>(() -> Gpu.picture(q)); Thread.ofPlatform().daemon().name("pictures").start(t); pictures.add(t); } }
        catch (Exception e) { Log.error("gear.bin", e); ALL.clear(); sheets = 0; }
    }
    /** Hands the sheets over to the graphics card. */
    public static void upload(Renderer r) { if (pictures == null) return; try { List<ByteBuffer> more = Models.load(Pictures.dir.resolve("models"), sheets); ByteBuffer[] b = new ByteBuffer[sheets * 2 + more.size()]; for (int i = 0; i < b.length; i++) b[i] = i < sheets * 2 ? pictures.get(i).get() : more.get(i - sheets * 2); r.sheets(b, b.length / 2, sheets); pictures = null; } catch (Exception e) { Log.error("gear pictures", e); ALL.clear(); } }
    public static Piece get(String name) { return ALL.get(name); } public static Set<String> names() { return ALL.keySet(); }
    /** How a mesh may be bent on its way: the first three numbers are the place. */ public interface Warp { void at(double[] p); }
    /** A mesh of the piece, with whatever the shape s holds added to it (may be null); head parts take the first tint of a draw, hafts the second, white leaves the picture as it is. */
    public static Bodies.Mesh mesh(Piece p, Shape s, Warp w) {
        int[] a = new int[p.corners * 9]; double[] q = new double[6]; for (int i = 0; i < p.corners; i++) { int o = i * 9, f = i * 8; for (int k = 0; k < 6; k++) q[k] = p.v[f + k]; if (w != null) w.at(q); for (int k = 0; k < 3; k++) a[o + k] = Float.floatToRawIntBits((float) q[k]); a[o + 3] = Sculpt.oct(q[3], q[4], q[5]); int z = p.zone[i]; a[o + 4] = 0xffffff | ((z & 2) != 0 ? 255 << 24 : 0); a[o + 6] = 255; a[o + 7] = Sculpt.PAINTED << 16 | p.sheet << 24 | ((z & 1) != 0 ? 1 : 2) << 10; a[o + 8] = Math.round(p.v[f + 6] * 16384) & 0xffff | (Math.round(p.v[f + 7] * 16384) & 0xffff) << 16; }
        Bodies.Mesh m = new Bodies.Mesh(a, p.tri.clone(), 1); return s == null ? m : join(m, s.build());
    }
    /** Two one-bone meshes as one. */
    public static Bodies.Mesh join(Bodies.Mesh a, Bodies.Mesh b) { int n = a.v.length / 9; int[] v = Arrays.copyOf(a.v, a.v.length + b.v.length), i = Arrays.copyOf(a.i, a.i.length + b.i.length); System.arraycopy(b.v, 0, v, a.v.length, b.v.length); for (int k = 0; k < b.i.length; k++) i[a.i.length + k] = b.i[k] + n; return new Bodies.Mesh(v, i, 1); }
}
