package hp;

import static hp.Blocks.*;
import static hp.Noise.*;
import static org.lwjgl.opengl.GL46C.*;

import engine.gfx.Gpu;
import java.nio.ByteBuffer;
import java.util.*;
import java.util.concurrent.atomic.AtomicInteger;

/** The world map: a picture of the land around a place at any scale, drawn in the background, with states, towns and names. */
public final class Atlas {
    static final int N = 720; /** Edge of the squares that count as explored, in metres. */ static final int KNOWN = 128;
    /** A name on the map. size grows with importance; region names (continents and seas) are written wide. */
    public static final class Label { public String text; public double x, z, weight; public boolean region; public Planet.State state; }
    private static final class Done { int[] pix; int n; double x, z, span; List<Label> labels; List<Town.Site> towns; int known; }
    public final int tex; private volatile Done ready; private volatile boolean busy; private double wantX = 1e18, wantZ, wantSpan; private int wantKnown; private World of;
    /** What the picture shows now: middle and half width in metres. */ public double x, z, span; public List<Label> labels = List.of(); public List<Town.Site> towns = List.of();
    Atlas() { tex = Gpu.tex(GL_RGBA8, N, N, 1, GL_LINEAR, GL_CLAMP_TO_BORDER); }

    /** Map colour of a piece of land. */
    static int color(Gen q, Gen.Col o, double x, double z) {
        double r = o.r, g = o.g, b = o.b; if (o.wl > 0) return 0x4a98c4; if (o.h < SEA) { if(q.S.ecology && q.seaIce(o,x,z)) return 0xb2def0; double k = 1 - Math.min(.62, (SEA - o.h) * .0125); return (int) (64 * k) << 16 | (int) (146 * k) << 8 | (int) (182 * k); }
        double f = Math.min(.8, o.tree * 1.05) * (1 - o.mm); int c = LEAFC[Gen.leaf(o)]; r += ((c >> 16 & 255) * .8 - r) * f; g += ((c >> 8 & 255) * .8 - g) * f; b += ((c & 255) * .8 - b) * f; if (o.bio == 4) { r = 226; g = 200; b = 140; } if (o.bio == Gen.BADLANDS) { r = 196; g = 112; b = 72; } if (o.mm > .35) { double k = Math.min(1, (o.mm - .35) * 2.5) * .7; r += (138 - r) * k; g += (134 - g) * k; b += (128 - b) * k; }
        if (q.S.ecology ? q.white(o,o.h,x,z)>.52 : o.h > SEA + 172 + o.T * 40 || o.T < -.62) { r = 236; g = 242; b = 248; } return (int) clamp(r, 0, 255) << 16 | (int) clamp(g, 0, 255) << 8 | (int) clamp(b, 0, 255);
    }
    static long cell(double x, double z) { return Chunk.key((int) Math.floor(x / KNOWN), (int) Math.floor(z / KNOWN)); }

    /** Asks for the land around a place. Cheap to call every frame; the picture follows as soon as it is ready. known is null when everything may be shown. */
    void want(World w, double cx, double cz, double half, Set<Long> known) {
        if (w != of) { of = w; wantX = 1e18; span = 0; ready = null; labels = List.of(); towns = List.of(); }
        Done d = ready; if (d != null) { ready = null; ByteBuffer b = ByteBuffer.allocateDirect(N * N * 4); int k = N / d.n; for (int j = 0; j < N; j++) for (int i = 0; i < N; i++) { int c = d.pix[Math.min(d.n - 1, i / k) + Math.min(d.n - 1, j / k) * d.n]; b.put((byte) (c >> 16)).put((byte) (c >> 8)).put((byte) c).put((byte) 255); } b.flip(); glTextureSubImage2D(tex, 0, 0, 0, N, N, GL_RGBA, GL_UNSIGNED_BYTE, b); x = d.x; z = d.z; span = d.span; labels = d.labels; towns = d.towns; }
        int kn = known == null ? -1 : known.size(); if (busy || half == wantSpan && Math.abs(cx - wantX) < half * .18 && Math.abs(cz - wantZ) < half * .18 && Math.abs(kn - wantKnown) < 6) return;
        busy = true; wantX = cx; wantZ = cz; wantSpan = half; wantKnown = kn; Set<Long> seen = known == null ? null : new HashSet<>(known); draw(w, 120, cx, cz, half * 1.25, seen, 4, () -> draw(w, N, cx, cz, half * 1.25, seen, 22, () -> busy = false));
    }
    private void draw(World w, int n, double cx, double cz, double half, Set<Long> known, int prio, Runnable then) {
        double px = half * 2 / n; int[] col = new int[n * n]; float[] h = new float[n * n], edge = new float[n * n]; byte[] sea = new byte[n * n]; Planet.State[] st = new Planet.State[n * n]; int parts = 24; AtomicInteger left = new AtomicInteger(parts); boolean fine = px < 14;
        for (int p = 0; p < parts; p++) { int part = p; w.jobs.submit(prio, () -> {
            try { Gen g = w.gen(); Gen.Col o = new Gen.Col(); double[] d = {0}; for (int j = part; j < n; j += parts) for (int i = 0; i < n; i++) { double X = cx - half + (i + .5) * px, Z = cz - half + (j + .5) * px; if (fine) g.column(X, Z, o); else { g.land(X, Z, o); Gen.dry(o); } int k = i + j * n; h[k] = (float) o.h; col[k] = color(g, o, X, Z); sea[k] = (byte) (o.h < SEA ? 1 : o.wl > 0 ? 2 : 0); st[k] = w.shared.planet.state(X, Z, d); edge[k] = (float) d[0]; } }
            finally { if (left.decrementAndGet() == 0) { try { ready = finish(w, n, cx, cz, half, px, col, h, edge, sea, st, known, prio > 9); } finally { then.run(); } } } }); }
    }
    private static Done finish(World w, int n, double cx, double cz, double half, double px, int[] col, float[] h, float[] edge, byte[] sea, Planet.State[] st, Set<Long> known, boolean last) {
        Done q = new Done(); q.n = n; q.x = cx; q.z = cz; q.span = half; q.pix = new int[n * n]; Map<Planet.State, double[]> mid = new HashMap<>(); Map<String, double[]> reg = new HashMap<>(); double steep = Math.min(.12, .55 / px + .012);
        for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) {
            int k = i + j * n, c = col[k]; double r = c >> 16 & 255, g = c >> 8 & 255, b = c & 255, X = cx - half + (i + .5) * px, Z = cz - half + (j + .5) * px; boolean land = sea[k] != 1, coast = false; if (land) { double s = i > 0 && j > 0 ? clamp(1 + ((h[k] - h[k - 1]) + (h[k] - h[k - n])) * steep, .55, 1.4) : 1; r *= s; g *= s; b *= s; } if (i > 0 && i < n - 1 && j > 0 && j < n - 1) coast = (sea[k - 1] == 1 || sea[k + 1] == 1 || sea[k - n] == 1 || sea[k + n] == 1) && land;
            boolean seen = known == null || known.contains(cell(X, Z)); if (!seen) { double l = (r * .4 + g * .45 + b * .15) / 255, m = land ? .62 + l * .55 : .40 + l * .42; double pr = land ? 214 : 150, pg = land ? 194 : 158, pb = land ? 152 : 150; r += (pr * m - r) * .84; g += (pg * m - g) * .84; b += (pb * m - b) * .84; }
            if (land) { Planet.State s = st[k]; double e = edge[k] / px, t = e < 1.1 ? .95 : clamp(1 - (e - 1.1) / 9, 0, 1) * .42 + .05; int a = s.a; if (e < 1.1) a = 0x2a1f1a; r += ((a >> 16 & 255) - r) * t; g += ((a >> 8 & 255) - g) * t; b += ((a & 255) - b) * t; double[] m = mid.computeIfAbsent(s, z -> new double[3]); m[0] += X; m[1] += Z; m[2]++; } if (coast) { r *= .45; g *= .42; b *= .40; }
            if (last && (i % 24 == 12) && (j % 24 == 12)) { double[] m = reg.computeIfAbsent(w.shared.planet.region(X, Z, land ? 1 : -1), z -> new double[3]); m[0] += X; m[1] += Z; m[2]++; }
            q.pix[k] = (int) clamp(r, 0, 255) << 16 | (int) clamp(g, 0, 255) << 8 | (int) clamp(b, 0, 255);
        }
        q.labels = new ArrayList<>(); q.towns = new ArrayList<>(); for (var e : mid.entrySet()) { double[] m = e.getValue(); if (m[2] < n * n * .004) continue; Label l = new Label(); l.state = e.getKey(); l.text = l.state.name; l.x = m[0] / m[2]; l.z = m[1] / m[2]; l.weight = m[2] / (n * n); q.labels.add(l); }
        if (last && half > 6000) for (var e : reg.entrySet()) { double[] m = e.getValue(); if (m[2] < 14) continue; Label l = new Label(); l.region = true; l.text = e.getKey(); l.x = m[0] / m[2]; l.z = m[1] / m[2]; l.weight = m[2] / 900; q.labels.add(l); }
        q.labels.sort((a, b) -> a.region != b.region ? a.region ? 1 : -1 : Double.compare(b.weight, a.weight));
        if (last && half < 4600) { Gen g = w.gen(); int C = g.spacing(); for (int i = (int) Math.floor((cx - half) / C); i <= (cx + half) / C; i++) for (int j = (int) Math.floor((cz - half) / C); j <= (cz + half) / C; j++) { if (known != null) { boolean near = false; for (int a = 0; a <= C && !near; a += KNOWN) for (int b = 0; b <= C && !near; b += KNOWN) near = known.contains(cell(i * C + a, j * C + b)); if (!near) continue; } Town.Site v = g.site(i, j); if (v != null && (known == null || known.contains(cell(v.x, v.z)))) q.towns.add(v); } }
        return q;
    }
}
