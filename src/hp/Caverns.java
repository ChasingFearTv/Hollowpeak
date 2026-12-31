package hp;

import static hp.Blocks.*;
import static engine.gfx.Gl.*;

import engine.gfx.Gpu;
import java.io.*;
import java.nio.ByteBuffer;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The map of everything under the ground. It draws itself: wherever the hero walks below the surface, the floors that can
 * be reached from there are noted down, metre by metre. Caves lie above each other, so notes are kept in layers.
 */
public final class Caverns {
    static final int N = 512, LAYER = 16, ROCK = 1, POND = 2, FIRE = 3, OPEN = 4, BUILT = 5, SHINY = 6; private static final int REACH = 30;
    /** Chunk and layer to 32 by 32 floors: height above the bottom of the world times 8, plus what kind of floor. */ private final Map<Long, short[]> notes = new ConcurrentHashMap<>();
    private final Game g; public final int tex; /** What the picture shows: middle, half width and height. */ public double x, z, y, span; private double wantX = 1e18, wantZ, wantY, wantSpan; private int wantNews; private volatile int news; private volatile int[] ready; private double[] next; private volatile boolean busy; private double t, lastX = 1e9, lastY, lastZ;
    /** The hero is below the surface now. */ public boolean deep; private int floors;
    Caverns(Game g) { this.g = g; tex = Gpu.tex(GL_RGBA8, N, N, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); }
    void clear() { notes.clear(); floors = 0; news++; deep = false; wantX = 1e18; span = 0; lastX = 1e9; ready = null; }
    /** Square metres known so far. */ public int size() { return floors; }
    private static long key(int cx, int cz, int l) { return (cx & 0xffffffL) << 32 | (cz & 0xffffffL) << 8 | l & 255; }

    // ------------------------------------------------------------ taking notes
    void update(double dt) {
        t -= dt; if (t > 0) return; t = .4; Actor a = g.player.a; if (!g.world.ready(a.m.x(), a.m.z())) return; Gen.Col c = col; g.world.main.column(a.m.x(), a.m.z(), c); deep = a.m.y() < c.h - 5 && g.world.light(a.m.x(), a.m.y() + 1, a.m.z())[0] < .85 || g.delve.holds(a.m.x(), a.m.y() + 1, a.m.z());
        if (!deep || Math.abs(a.m.x() - lastX) + Math.abs(a.m.y() - lastY) + Math.abs(a.m.z() - lastZ) < 2.5) return; lastX = a.m.x(); lastY = a.m.y(); lastZ = a.m.z(); walk((int) Math.floor(a.m.x()), (int) Math.floor(a.m.y() + .3), (int) Math.floor(a.m.z()));
    }
    private final Gen.Col col = new Gen.Col(); private final int side = REACH * 2 + 1; private final int[] queue = new int[side * side], at = new int[side * side];
    private boolean air(int X, int Y, int Z) { int id = g.world.id(X, Y, Z); return !SOLID[id] && id != WATER && id != LAVA; }
    /** Goes from the hero's feet to every floor that can be walked to, and writes them all down. */
    private void walk(int X, int Y, int Z) {
        Arrays.fill(at, 0); int n = 0, q = 0, m = REACH + REACH * side; at[m] = Y; queue[n++] = m; int found = 0;
        while (q < n) {
            int k = queue[q++], i = k % side, j = k / side, y = at[k], wx = X + i - REACH, wz = Z + j - REACH; int f = y; while (f > y - 5 && f > 1 && air(wx, f - 1, wz)) f--; int under = g.world.id(wx, f - 1, wz), kind = under == WATER ? POND : under == LAVA ? FIRE : under >= P_OAK && under <= COBBLE || Props.is(under) ? BUILT : under >= COAL && under <= CRYSTAL_PINK || under == COMB || under == HOARD ? SHINY : ROCK; if (f > y - 5) { short[] s = notes.get(key(wx >> 5, wz >> 5, f / LAYER)); int old = s == null ? 0 : s[(wx & 31) | (wz & 31) << 5] & 0xffff; if (old >> 3 == f) kind = (old & 7) == OPEN ? OPEN : kind; else if (g.world.light(wx + .5, f + .7, wz + .5)[0] > .8) kind = OPEN; if (note(wx, f, wz, kind)) found++; }
            if (kind == OPEN) continue; for (int d = 0; d < 4; d++) { int a = i + (d == 0 ? 1 : d == 1 ? -1 : 0), b = j + (d == 2 ? 1 : d == 3 ? -1 : 0); if (a < 0 || b < 0 || a >= side || b >= side || at[a + b * side] != 0 || (a - REACH) * (a - REACH) + (b - REACH) * (b - REACH) > REACH * REACH) continue; int ax = X + a - REACH, az = Z + b - REACH; for (int up = 0; up <= 2; up++) if (air(ax, f + up, az) && air(ax, f + up + 1, az)) { at[a + b * side] = f + up; queue[n++] = a + b * side; break; } }
        } if (found > 0) { floors += found; news++; if (floors > 300) g.goal("depths"); }
    }
    private boolean note(int X, int Y, int Z, int kind) { short[] s = notes.computeIfAbsent(key(X >> 5, Z >> 5, Y / LAYER), k -> new short[1024]); int i = (X & 31) | (Z & 31) << 5; boolean fresh = s[i] == 0; s[i] = (short) (Y << 3 | kind); return fresh; }

    // ------------------------------------------------------------ the picture
    /** Asks for the caves around a place, seen from a height. Cheap to call every frame. */
    void want(double cx, double cz, double half, double cy) {
        int[] p = ready; if (p != null) { ready = null; ByteBuffer b = ByteBuffer.allocateDirect(N * N * 4); for (int c : p) b.put((byte) (c >> 16)).put((byte) (c >> 8)).put((byte) c).put((byte) 255); b.flip(); glTextureSubImage2D(tex, 0, 0, 0, N, N, GL_RGBA, GL_UNSIGNED_BYTE, b); x = next[0]; z = next[1]; span = next[2]; y = next[3]; busy = false; }
        if (busy || half == wantSpan && Math.abs(cx - wantX) < half * .2 && Math.abs(cz - wantZ) < half * .2 && Math.abs(cy - wantY) < 3 && news == wantNews) return; busy = true; wantX = cx; wantZ = cz; wantSpan = half; wantY = cy; wantNews = news; double h = half * 1.35; next = new double[]{cx, cz, h, cy}; g.world.jobs.submit(6, () -> { try { ready = paint(cx, cz, h, cy); } catch (Throwable e) { busy = false; throw e; } });
    }
    /** The floor nearest to a height at a place, or 0. */ private int floor(int X, int Z, double cy, long[] last, short[][] found) {
        int cx = X >> 5, cz = Z >> 5; long k = key(cx, cz, 0); if (last[0] != k) { last[0] = k; for (int l = 0; l < found.length; l++) found[l] = notes.get(k | l); } int best = 0; double bd = 1e9; int i = (X & 31) | (Z & 31) << 5; for (short[] s : found) if (s != null && s[i] != 0) { int v = s[i] & 0xffff; double d = Math.abs((v >> 3) - cy); if (d < bd) { bd = d; best = v; } } return best;
    }
    private int[] paint(double cx, double cz, double half, double cy) {
        int[] p = new int[N * N], f = new int[N * N]; long[] last = {-1}; short[][] found = new short[H / LAYER + 1][]; double px = half * 2 / N; for (int j = 0; j < N; j++) for (int i = 0; i < N; i++) f[i + j * N] = floor((int) Math.floor(cx - half + (i + .5) * px), (int) Math.floor(cz - half + (j + .5) * px), cy, last, found);
        int e = Math.max(1, (int) Math.round(1.2 / px)); for (int j = 0; j < N; j++) for (int i = 0; i < N; i++) {
            int v = f[i + j * N]; double r, gr, b; if (v == 0) { boolean wall = false; for (int d = 1; d <= e && !wall; d++) wall = i + d < N && f[i + d + j * N] != 0 || i >= d && f[i - d + j * N] != 0 || j + d < N && f[i + (j + d) * N] != 0 || j >= d && f[i + (j - d) * N] != 0; double n = ((i / 6 + j / 6) & 1) * 2; r = wall ? 196 : 19 + n; gr = wall ? 166 : 25 + n; b = wall ? 112 : 32 + n; }
            else { double dy = (v >> 3) - cy, k = Math.max(-1, Math.min(1, dy / 34)), far = Math.max(.34, 1 - Math.max(0, Math.abs(dy) - 7) / 40); r = k < 0 ? 104 + 62 * k : 104 + 110 * k; gr = k < 0 ? 98 + 38 * k : 98 + 88 * k; b = k < 0 ? 104 + 34 * k : 104 + 26 * k; switch (v & 7) { case POND -> { r = 52; gr = 128; b = 186; } case FIRE -> { r = 236; gr = 104; b = 36; } case OPEN -> { r = 150; gr = 196; b = 120; } case BUILT -> { r = r * .8 + 46; gr = gr * .8 + 30; b = b * .8 + 14; } case SHINY -> { r = r * .7 + 46; gr = gr * .7 + 66; b = b * .7 + 72; } default -> { } }
                int o = i > 0 && j > 0 ? f[i - 1 + (j - 1) * N] : v; double s = o == 0 ? .62 : 1 + Math.max(-.3, Math.min(.3, ((v >> 3) - (o >> 3)) * .11)); r *= s * far; gr *= s * far; b *= s * far; }
            p[i + j * N] = (int) Math.max(0, Math.min(255, r)) << 16 | (int) Math.max(0, Math.min(255, gr)) << 8 | (int) Math.max(0, Math.min(255, b));
        } return p;
    }
    /** Draws a part of the picture into a box: middle and half width in metres. */
    void show(engine.ui.Ui u, float bx, float by, float s, float rad, double cx, double cz, double half) { if (span <= 0) { u.rect(bx, by, s, s, rad, 0xff141a20); return; } double w = 2 * span; u.cave(bx, by, s, s, rad, (float) ((cx - half - x + span) / w), (float) ((cz - half - z + span) / w), (float) ((cx + half - x + span) / w), (float) ((cz + half - z + span) / w), 0xffffffff); }
    /** Height of the floor at a place that is on the map, or -1. */
    double known(double X, double Z, double cy) { int v = floor((int) Math.floor(X), (int) Math.floor(Z), cy, new long[]{-1}, new short[H / LAYER + 1][]); return v == 0 ? -1 : v >> 3; }

    void write(DataOutputStream o) throws IOException { o.writeInt(notes.size()); for (var e : notes.entrySet()) { o.writeLong(e.getKey()); for (short s : e.getValue()) o.writeShort(s); } }
    void read(DataInputStream i) throws IOException { clear(); int n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); short[] s = new short[1024]; for (int j = 0; j < 1024; j++) if ((s[j] = i.readShort()) != 0) floors++; notes.put(q, s); } }
}
