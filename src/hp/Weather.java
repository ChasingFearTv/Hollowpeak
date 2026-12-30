package hp;

import static hp.Blocks.*;
import static hp.Noise.*;

import engine.gfx.*;
import java.util.*;

/** Clouds, haze and mist that change from day to day, spray around waterfalls, and how loud the water nearby is. */
public final class Weather {
    private final World w; private final Renderer R; private final Noise N; private volatile float[] ready; private volatile double rx, rz; private double ax = 1e9, az; private volatile boolean busy;
    private static final double STEP = 24, SIZE = Renderer.MIST * STEP; private final ArrayList<float[]> falls = new ArrayList<>(); private double fallT; /** 0 to 1: roar of nearby waterfalls and murmur of nearby rivers and shores. */ public double roar, murmur; public double[] nearest; /** A waterfall inside a cavern the hero is in, told like those of a chunk, or null. */ public float[] deep;
    private final Random rnd = new Random(3); private double dropT;
    public Weather(World w, Renderer R) { this.w = w; this.R = R; N = w.main.N; }

    private double wave(double t, int s) { return N.n2(t, s * 17.3) * 1.5; }
    /** days: days since the world began, with the time of day as fraction. */
    public void update(double days, double dt) {
        Sky s = R.sky; Camera c = R.cam; Lands L = w.shared.style; double time = days - Math.floor(days), a = wave(days * 2.3, 1), b = wave(days * 1.1, 2);
        double dawn = Math.exp(-sq((time - .275) / .055)), dusk = Math.exp(-sq((time - .775) / .05)), night = 1 - ss(.10, .24, Math.min(time, 1 - time)) , foggy = clamp(.75 + b * 1.1, .15, 1.7);
        s.cloudCover = (float) clamp(.45 + L.cloud + a * .30, .08, .88); s.cirrus = (float) clamp(.45 + wave(days * 1.7, 3) * .7, 0, .9); s.haze = (float) (3.2e-5 * L.haze * clamp(1 + .5 * wave(days * 1.3, 4) + dawn * .5 + dusk * .3, .5, 2.2)); s.mist = (float) (.0011 + L.mist * foggy * (.030 * dawn + .008 * dusk + .010 * night)); s.mistHeight = (float) (6 + 7 * dawn + 3 * night); s.rays = (float) (3.6e-4 * (1 + 1.6 * dawn + 1.2 * dusk));
        mistMap(c.x, c.z); spray(c, dt);
    }
    private static double sq(double x) { return x * x; }
    /** Works out in the background where the valley floors are and how damp each place is. */
    private void mistMap(double x, double z) {
        float[] m = ready; if (m != null) { ready = null; R.mist(m, rx, rz, SIZE); } if (busy || Math.abs(x - ax) < 380 && Math.abs(z - az) < 380) return; busy = true; ax = x; az = z; double X = Math.floor(x / STEP) * STEP - SIZE / 2, Z = Math.floor(z / STEP) * STEP - SIZE / 2;
        w.jobs.submit(30, () -> { try { int n = Renderer.MIST; Gen g = w.gen(); Gen.Col o = new Gen.Col(); float[] h = new float[n * n], wet = new float[n * n], out = new float[n * n * 2];
            for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { g.column(X + (i + .5) * STEP, Z + (j + .5) * STEP, o); int k = i + j * n; h[k] = (float) Math.max(o.h, SEA); double q = o.habitat!=null ? o.habitat.mist() : switch (o.bio) { case Gen.MARSH -> 1.6; case Gen.ELDER, 6 -> .9; case Gen.GLADE -> .95; case Gen.MOOR, 8 -> .7; case 4, Gen.BADLANDS -> .04; case 5 -> .2; case 7 -> .45; default -> .5; }; if (o.edge < 40) q += .5 * (1 - o.edge / 40); if (o.h < SEA) q = .35; wet[k] = (float) (q * (1 - .85 * o.mm)); }
            float[] low = blur(least(h, n, 2), n, 3), high = blur(h, n, 5); wet = blur(wet, n, 1); for (int k = 0; k < n * n; k++) { double valley = clamp((high[k] - low[k]) / 14, 0, 1); out[k * 2] = Math.min(h[k], low[k] + 3); out[k * 2 + 1] = (float) (wet[k] * (.55 + .8 * valley)); }
            rx = X; rz = Z; ready = out; } finally { busy = false; } });
    }
    private static float[] least(float[] a, int n, int r) { float[] o = new float[a.length]; for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { float m = 1e9f; for (int y = Math.max(0, j - r); y <= Math.min(n - 1, j + r); y++) for (int x = Math.max(0, i - r); x <= Math.min(n - 1, i + r); x++) m = Math.min(m, a[x + y * n]); o[i + j * n] = m; } return o; }
    private static float[] blur(float[] a, int n, int r) { for (int pass = 0; pass < 2; pass++) { float[] o = new float[a.length]; for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { float s = 0; int c = 0; for (int q = -r; q <= r; q++) { int x = pass == 0 ? i + q : i, y = pass == 0 ? j : j + q; if (x < 0 || y < 0 || x >= n || y >= n) continue; s += a[x + y * n]; c++; } o[i + j * n] = s / c; } a = o; } return a; }

    private void spray(Camera c, double dt) {
        fallT -= dt; if (fallT <= 0) { // which falls are near
            fallT = .4; falls.clear(); HashSet<Long> seen = new HashSet<>(); int cx = (int) Math.floor(c.x) >> 5, cz = (int) Math.floor(c.z) >> 5; for (int z = -9; z <= 9; z++) for (int x = -9; x <= 9; x++) { Chunk k = w.chunk(cx + x, cz + z); if (k == null || k.state != Chunk.READY) continue; float[] f = k.falls; for (int i = 0; i < f.length; i += Chunk.FALL) if (seen.add((long) Math.round(f[i] * 4) << 32 ^ Math.round(f[i + 1] * 4) ^ (long) Math.round(f[i + 6]) << 20)) falls.add(Arrays.copyOfRange(f, i, i + Chunk.FALL)); }
            if (deep != null) falls.add(deep); falls.sort(Comparator.comparingDouble(f -> worth(f, c))); roar = 0; nearest = null; for (float[] f : falls) { double d = dist(f, c), size = Math.sqrt((f[5] - f[6]) * f[4]); double v = Math.min(1, size * .16) * Math.exp(-d / (9 + size * 7)); if (v > roar) { roar = v; nearest = new double[]{f[0] + f[2] * 1.5, f[6] + 1, f[1] + f[3] * 1.5}; } }
            int n = 0; for (int i = 0; i < 16; i++) { double a = i * 2.4, r = 1.5 + i * .8; int x = (int) Math.floor(c.x + Math.sin(a) * r), z = (int) Math.floor(c.z + Math.cos(a) * r); float l = w.level(x, z); if (l > 0 && Math.abs(l - c.y) < 9) n++; } murmur += (Math.min(1, n / 9.0) - murmur) * .4;
        }
        Sky s = R.sky; s.sprays = Math.min(8, falls.size()); for (int i = 0; i < s.sprays; i++) { float[] f = falls.get(i); double H0 = f[5] - f[6]; s.spray[i * 4] = (float) (f[0] + f[2] * (1.6 + H0 * .02) - c.x); s.spray[i * 4 + 1] = (float) (f[6] + .4 - c.y); s.spray[i * 4 + 2] = (float) (f[1] + f[3] * (1.6 + H0 * .02) - c.z); s.spray[i * 4 + 3] = (float) (f[4] * 1.3 + 1.5 + H0 * .24); s.sprayDensity[i] = (float) Math.min(.16, .020 + H0 * .0028); }
        dropT += dt; if (dropT < .03) return; dropT = 0; for (int i = 0; i < Math.min(4, falls.size()); i++) { float[] f = falls.get(i); double d = dist(f, c); if (d > 70) continue; double H0 = f[5] - f[6]; int n = 1 + (int) Math.min(5, f[4] * (.5 + H0 * .03)); for (int k = 0; k < n; k++) { double q = (rnd.nextDouble() * 2 - 1) * f[4], out = 1.2 + rnd.nextDouble(), v = Math.min(5.5, 1.4 + H0 * .09); R.fx.add(k % 3 == 0 ? R.fx.or("Mist", Fx.PUFF) : Fx.SPARK, f[0] + f[2] * out - f[3] * q, f[6] + .15, f[1] + f[3] * out + f[2] * q, f[2] * v * .5 + (rnd.nextDouble() - .5) * v, (.4 + rnd.nextDouble()) * v * .8, f[3] * v * .5 + (rnd.nextDouble() - .5) * v, k % 3 == 0 ? .5 + rnd.nextDouble() * .7 + H0 * .02 : .05 + rnd.nextDouble() * .05, k % 3 == 0 ? 1.4 : .7, k % 3 == 0 ? 0x38f2faff : 0xd0eefaff, 0, k % 3 == 0 ? .4 : 9, k % 3 == 0 ? 1.4 : .2); } }
    }
    private static double dist(float[] f, Camera c) { double y = Math.max(f[6], Math.min(f[5], c.y)); return Math.sqrt(sq(f[0] - c.x) + sq(y - c.y) + sq(f[1] - c.z)); }
    private static double worth(float[] f, Camera c) { return dist(f, c) / (3 + Math.sqrt((f[5] - f[6]) * f[4])); }
}
