package engine.anim;
import engine.gfx.Gpu; import java.nio.ByteBuffer; import java.nio.file.*; import java.util.*; import java.util.concurrent.ConcurrentHashMap;

/** Recorded movement: clips of res/moves, made by tools/moves.py from animated skeletons. They write the same channels as everything else, so they blend with it and fit every body. */
public final class Moves {
    private static final Map<String, Motion.Clip> ALL = new ConcurrentHashMap<>(); private Moves() {}
    /** The clip with this name; look() may ask for one that is not there and gets null. */
    public static Motion.Clip of(String name) { Motion.Clip c = look(name); if (c == null) throw new IllegalArgumentException("no movement " + name); return c; }
    public static Motion.Clip look(String name) {
        Motion.Clip c = ALL.get(name); if (c != null) return c; Path f = Gpu.res.resolve("moves").resolve(name + ".bin"); if (!Files.exists(f)) return null;
        try { ByteBuffer b = ByteBuffer.wrap(Files.readAllBytes(f)); int n = b.getInt(); double fps = b.getInt(); double[] t = new double[n]; double[][] k = new double[n][Motion.N]; for (int i = 0; i < n; i++) { t[i] = i / fps; for (int j = 0; j < Motion.N; j++) k[i][j] = b.getFloat(); } c = new Motion.Clip(t, k); } catch (java.io.IOException e) { throw new java.io.UncheckedIOException(e); }
        ALL.put(name, c); return c;
    }
}
