package hp;

/** Seeded simplex noise and hashing. Immutable after construction, so every worker thread shares one instance. */
public final class Noise {
    private final int[] p = new int[512];
    private final double[] gx = new double[256], gy = new double[256];
    private static final int[] E = {1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1, 0, 1, 0, 1, -1, 0, 1, 1, 0, -1, -1, 0, -1, 0, 1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1};
    private final int[] g3 = new int[768];
    public final int mix;
    private static final double F2 = .5 * (Math.sqrt(3) - 1), G2 = (3 - Math.sqrt(3)) / 6, F3 = 1 / 3.0, G3 = 1 / 6.0;

    public static final class Rng {
        int s; public Rng(int seed) { s = seed; }
        public double next() { s += 0x6D2B79F5; int t = (s ^ (s >>> 15)) * (1 | s); t = (t + (t ^ (t >>> 7)) * (61 | t)) ^ t; return ((t ^ (t >>> 14)) & 0xffffffffL) / 4294967296.0; }
        public int next(int n) { return (int) (next() * n); }
    }

    public Noise(int seed) {
        mix = (seed ^ 0x5bd1e995) * 1540483477;
        Rng r = new Rng(seed); int[] a = new int[256]; for (int i = 0; i < 256; i++) a[i] = i;
        for (int i = 255; i > 0; i--) { int j = r.next(i + 1), t = a[i]; a[i] = a[j]; a[j] = t; }
        for (int i = 0; i < 512; i++) p[i] = a[i & 255];
        for (int i = 0; i < 256; i++) { double t = i / 256.0 * Math.PI * 2; gx[i] = Math.cos(t); gy[i] = Math.sin(t); int k = (i % 12) * 3; g3[i * 3] = E[k]; g3[i * 3 + 1] = E[k + 1]; g3[i * 3 + 2] = E[k + 2]; }
    }

    private volatile java.lang.foreign.MemorySegment core;
    /** The same tables in Rust. */ java.lang.foreign.MemorySegment core() { var c = core; if (c == null) synchronized (this) { c = core; if (c == null) core = c = Core.noise(this, p, gx, gy, g3, mix); } return c; }

    public double hash(int a, int b, int c) {
        int h = a * 374761393 ^ b * 668265263 ^ c * 1274126177 ^ mix; h = (h ^ (h >>> 13)) * 1274126177; h ^= h >>> 16; h *= 0x85ebca6b; h ^= h >>> 13;
        return (h & 0xffffffffL) / 4294967296.0;
    }
    private static int fl(double v) { int i = (int) v; return v < i ? i - 1 : i; }

    public double n2(double x, double y) {
        double s = (x + y) * F2; int i = fl(x + s), j = fl(y + s); double t = (i + j) * G2, x0 = x - i + t, y0 = y - j + t;
        int i1 = x0 > y0 ? 1 : 0, j1 = 1 - i1; double x1 = x0 - i1 + G2, y1 = y0 - j1 + G2, x2 = x0 - 1 + 2 * G2, y2 = y0 - 1 + 2 * G2;
        int ii = i & 255, jj = j & 255; double n = 0, q = .5 - x0 * x0 - y0 * y0;
        if (q > 0) { int g = p[ii + p[jj]]; q *= q; n += q * q * (gx[g] * x0 + gy[g] * y0); }
        q = .5 - x1 * x1 - y1 * y1; if (q > 0) { int g = p[ii + i1 + p[jj + j1]]; q *= q; n += q * q * (gx[g] * x1 + gy[g] * y1); }
        q = .5 - x2 * x2 - y2 * y2; if (q > 0) { int g = p[ii + 1 + p[jj + 1]]; q *= q; n += q * q * (gx[g] * x2 + gy[g] * y2); }
        return n * 99.2;
    }

    public double n3(double x, double y, double z) {
        double s = (x + y + z) * F3; int i = fl(x + s), j = fl(y + s), k = fl(z + s); double t = (i + j + k) * G3, x0 = x - i + t, y0 = y - j + t, z0 = z - k + t;
        int i1, j1, k1, i2, j2, k2;
        if (x0 >= y0) {
            if (y0 >= z0) { i1 = 1; j1 = 0; k1 = 0; i2 = 1; j2 = 1; k2 = 0; } else if (x0 >= z0) { i1 = 1; j1 = 0; k1 = 0; i2 = 1; j2 = 0; k2 = 1; } else { i1 = 0; j1 = 0; k1 = 1; i2 = 1; j2 = 0; k2 = 1; }
        } else {
            if (y0 < z0) { i1 = 0; j1 = 0; k1 = 1; i2 = 0; j2 = 1; k2 = 1; } else if (x0 < z0) { i1 = 0; j1 = 1; k1 = 0; i2 = 0; j2 = 1; k2 = 1; } else { i1 = 0; j1 = 1; k1 = 0; i2 = 1; j2 = 1; k2 = 0; }
        }
        int ii = i & 255, jj = j & 255, kk = k & 255;
        return 32 * (c3(x0, y0, z0, p[ii + p[jj + p[kk]]]) + c3(x0 - i1 + G3, y0 - j1 + G3, z0 - k1 + G3, p[ii + i1 + p[jj + j1 + p[kk + k1]]])
            + c3(x0 - i2 + 2 * G3, y0 - j2 + 2 * G3, z0 - k2 + 2 * G3, p[ii + i2 + p[jj + j2 + p[kk + k2]]]) + c3(x0 - .5, y0 - .5, z0 - .5, p[ii + 1 + p[jj + 1 + p[kk + 1]]]));
    }
    private double c3(double x, double y, double z, int g) { double q = .6 - x * x - y * y - z * z; if (q <= 0) return 0; g *= 3; q *= q; return q * q * (g3[g] * x + g3[g + 1] * y + g3[g + 2] * z); }

    public static double clamp(double v, double a, double b) { return v < a ? a : v > b ? b : v; }
    public static double lerp(double a, double b, double t) { return a + (b - a) * t; }
    public static double ss(double a, double b, double x) { double t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
}
