package engine.anim;
import engine.core.Log; import engine.gfx.Gpu; import java.nio.*; import java.nio.file.*; import java.util.concurrent.ConcurrentHashMap; import java.util.zip.*;

/** A body somebody modelled elsewhere, as the distance to its skin on a fine grid in the rest pose of the skeleton (made by tools/body.py). Both sides are the same, so only one is kept. */
public final class Body {
    private static final ConcurrentHashMap<String, Body> ALL = new ConcurrentHashMap<>(); private static final Body NONE = new Body();
    private int nx, ny, nz; private double h, x0, y0, z0, most; private byte[] d; private double size = 1, up; /** Tells different bodies apart. */ long sum;
    /** The body in res/bodies with this name, or null when there is none. */
    public static Body of(String name) { Body b = ALL.computeIfAbsent(name, n -> { Path p = Gpu.res.resolve("bodies").resolve(n + ".bin"); if (!Files.exists(p)) return NONE; try { return new Body(Files.readAllBytes(p)); } catch (Exception e) { Log.error("body " + n, e); return NONE; } }); return b == NONE ? null : b; }
    private Body() { }
    private Body(byte[] a) throws DataFormatException {
        ByteBuffer b = ByteBuffer.wrap(a); b.getInt(); nx = b.getInt(); ny = b.getInt(); nz = b.getInt(); h = b.getFloat(); most = b.getFloat(); x0 = b.getFloat(); y0 = b.getFloat(); z0 = b.getFloat(); d = new byte[nx * ny * nz];
        Inflater i = new Inflater(); i.setInput(a, b.position(), b.remaining()); int n = 0; while (n < d.length) { int k = i.inflate(d, n, d.length - n); if (k <= 0) throw new DataFormatException("cut short"); n += k; } i.end(); CRC32C c = new CRC32C(); c.update(a); sum = c.getValue();
    }
    /** The same body as seen from a space in which it is k times smaller: a height y there is y * k + up here. */
    public Body in(double k, double up) { Body b = new Body(); b.nx = nx; b.ny = ny; b.nz = nz; b.h = h; b.most = most; b.x0 = x0; b.y0 = y0; b.z0 = z0; b.d = d; b.size = k; b.up = up; b.sum = sum * 31 + Double.doubleToRawLongBits(k) * 7 + Double.doubleToRawLongBits(up); return b; }
    /** Metres to the skin, below 0 inside; never more than a few centimetres. */
    public double at(double x, double y, double z) { return size == 1 && up == 0 ? own(x, y, z) : own(x * size, y * size + up, z * size) / size; }
    private double own(double x, double y, double z) {
        double u = (Math.abs(x) - x0) / h, v = (y - y0) / h, w = (z - z0) / h; if (u >= nx - 1 || v <= 0 || v >= ny - 1 || w <= 0 || w >= nz - 1) return most; int i = (int) u, j = (int) v, k = (int) w; u -= i; v -= j; w -= k; int o = (i * ny + j) * nz + k, p = o + nz, q = o + ny * nz, r = q + nz;
        double a = (d[o] * (1 - w) + d[o + 1] * w) * (1 - v) + (d[p] * (1 - w) + d[p + 1] * w) * v, b = (d[q] * (1 - w) + d[q + 1] * w) * (1 - v) + (d[r] * (1 - w) + d[r + 1] * w) * v; return (a * (1 - u) + b * u) / 127 * most;
    }
}
