package engine.anim;
import engine.gfx.Gpu; import java.nio.ByteBuffer; import java.nio.file.*; import java.util.*; import java.util.concurrent.ConcurrentHashMap;

/** Recorded movement: clips of res/moves, made by tools/moves.py from animated skeletons. They write the same channels as everything else, so they blend with it and fit every body. */
public final class Moves {
    private static final Map<String, Motion.Clip> ALL = new ConcurrentHashMap<>(); private Moves() {}
    /** The clip with this name; look() may ask for one that is not there and gets null. */
    public static Motion.Clip of(String name) { Motion.Clip c = look(name); if (c == null) throw new IllegalArgumentException("no movement " + name); return c; }
    public static Motion.Clip look(String name) {
        Motion.Clip c = ALL.get(name); if (c != null) return c; Path f = Gpu.res.resolve("moves").resolve(name + ".bin"); if (!Files.exists(f)) return null;
        try {
            ByteBuffer b = ByteBuffer.wrap(Files.readAllBytes(f));
            // Git LFS pointers begin with "vers", which looks like nearly two billion frames.
            int n = b.remaining() >= 8 ? b.getInt() : 0;
            int fps = n > 0 ? b.getInt() : 0;
            if (n <= 0 || fps <= 0 || b.remaining() != (long)n * Motion.N * Float.BYTES)
                throw new IllegalArgumentException("Missing or damaged animation " + f
                    + ". Extract the complete game ZIP again. Source builds should run git lfs pull.");
            double[] t = new double[n];
            double[][] k = new double[n][Motion.N];
            for (int i = 0; i < n; i++) {
                t[i] = i / (double)fps;
                for (int j = 0; j < Motion.N; j++) k[i][j] = b.getFloat();
            }
            c = new Motion.Clip(t, k);
        } catch (java.io.IOException e) { throw new java.io.UncheckedIOException(e); }
        ALL.put(name, c); return c;
    }
}
