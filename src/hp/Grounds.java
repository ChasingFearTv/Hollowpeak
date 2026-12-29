package hp;

import static org.lwjgl.opengl.GL46C.*;

import engine.core.Store;
import engine.gfx.*;
import java.nio.ByteBuffer;
import java.util.Random;
import java.util.stream.IntStream;

/**
 * Paints one close-up texture per natural material. Colours are factors around 1 that multiply the material's own colour,
 * so one turf works for green meadows and golden steppe alike. Alpha holds height for relief. All tiles repeat without seams.
 */
public final class Grounds {
    public static final int TURF = 0, SOIL = 1, SAND = 2, SNOW = 3, STONE = 4, SLATE = 5, REDROCK = 6, CLAY = 7, MOSS = 8, ICE = 9, SKYSTONE = 10, GRAVEL = 11, WOOD = 12, LITTER = 13, COMBS = 14, COINS = 15, COUNT = 16;
    private static final int N = 512;
    private final float[] r = new float[N * N], g = new float[N * N], b = new float[N * N], h = new float[N * N];
    private final Random rnd;

    private Grounds(int seed) { rnd = new Random(seed * 7919L + 5); }

    private interface P { void at(float u, float v, float[] o); }
    private static float n(float u, float v, int f, int s) { return .5f + Paint.fbm2(u, v, f, f, 4, s) * 1.15f; }
    private static float n(float u, float v, int fx, int fy, int s) { return .5f + Paint.fbm2(u, v, fx, fy, 3, s) * 1.15f; }
    private static float ss(float a, float b, float x) { return (float) Noise.ss(a, b, x); }
    private static float mix(float a, float b, float t) { return a + (b - a) * t; }
    private void fill(P p) {
        float[] o = new float[4];
        for (int y = 0; y < N; y++) for (int x = 0; x < N; x++) { o[3] = .5f; p.at((x + .5f) / N, (y + .5f) / N, o); int i = x + y * N; r[i] = o[0]; g[i] = o[1]; b[i] = o[2]; h[i] = o[3]; }
    }
    private static void set(float[] o, float m, double cr, double cg, double cb) { o[0] = (float) (m * cr); o[1] = (float) (m * cg); o[2] = (float) (m * cb); }
    private static void tint(float[] o, double cr, double cg, double cb, float t) { o[0] = mix(o[0], (float) cr, t); o[1] = mix(o[1], (float) cg, t); o[2] = mix(o[2], (float) cb, t); }
    /** Nearest cell on a wrapping grid: distance to it, distance to the second, offset, and two random numbers of the cell. */
    private static float[] cell(float x, float y, int p, int s) {
        int ix = (int) Math.floor(x), iy = (int) Math.floor(y); float f1 = 9, f2 = 9, ox = 0, oy = 0, h1 = 0, h2 = 0;
        for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
            int qx = Math.floorMod(ix + i, p), qy = Math.floorMod(iy + j, p); float dx = ix + i + Paint.h(qx, qy, 0, s) - x, dy = iy + j + Paint.h(qx, qy, 0, s + 1) - y, d = (float) Math.sqrt(dx * dx + dy * dy);
            if (d < f1) { f2 = f1; f1 = d; ox = dx; oy = dy; h1 = Paint.h(qx, qy, 3, s); h2 = Paint.h(qx, qy, 5, s); } else if (d < f2) f2 = d;
        }
        return new float[]{f1, f2, ox, oy, h1, h2};
    }
    private void over(int x, int y, float a, double cr, double cg, double cb, double hh) { int i = (x & N - 1) + (y & N - 1) * N; r[i] = mix(r[i], (float) cr, a); g[i] = mix(g[i], (float) cg, a); b[i] = mix(b[i], (float) cb, a); h[i] = mix(h[i], (float) hh, a); }
    /** A tapered blade or leaf: one half catches the light, the other stays darker. Sizes are shares of the tile. */
    private void leaf(double x, double y, double len, double w, double ang, double cr, double cg, double cb, double hh, double fold) {
        double c = Math.cos(ang), s = Math.sin(ang), L = len * N, W = w * N; int R = (int) (L + W) + 2, px = (int) (x * N), py = (int) (y * N);
        for (int j = -R; j <= R; j++) for (int i = -R; i <= R; i++) {
            double a = (i * c + j * s) / L, q = -i * s + j * c; if (a < 0 || a > 1) continue; double half = W * Math.sin(Math.PI * Math.pow(a, .62)); double cov = Math.min(1, half - Math.abs(q) + .5); if (cov <= 0) continue;
            double m = 1 + fold * Math.signum(q) * Math.min(1, Math.abs(q)) - .22 * (1 - a); over(px + i, py + j, (float) cov, cr * m, cg * m, cb * m, hh * (.75 + .25 * a));
        }
    }
    /** A round pebble, crumb or cushion lit from the upper left. */
    private void blob(double x, double y, double rad, double sq, double ang, double cr, double cg, double cb, double h0, double h1) {
        double R = rad * N, c = Math.cos(ang), s = Math.sin(ang); int k = (int) R + 2, px = (int) (x * N), py = (int) (y * N);
        for (int j = -k; j <= k; j++) for (int i = -k; i <= k; i++) {
            double p = (i * c + j * s) / R, q = (-i * s + j * c) / (R * sq), d = Math.sqrt(p * p + q * q); double cov = Math.min(1, (1 - d) * R * .7); if (cov <= 0) continue;
            double dome = Math.sqrt(Math.max(0, 1 - d * d)), m = .78 + .30 * dome - .20 * (i + j) / R * .7; over(px + i, py + j, (float) cov, cr * m, cg * m, cb * m, h0 + (h1 - h0) * dome);
        }
    }
    private double u() { return rnd.nextDouble(); }
    private double u(double a, double b) { return a + (b - a) * rnd.nextDouble(); }

    private void paint(int l) {
        switch (l) {
            case TURF -> {
                fill((u, v, o) -> { float a = n(u, v, 4, 11), c = n(u, v, 24, 13); set(o, .58f + .22f * a + .10f * (c - .5f), 1.02, .96, .92); o[3] = .1f; });
                int k = 6500; for (int i = 0; i < k; i++) { double t = i / (double) k, x = u(), y = u(), p = n((float) x, (float) y, 3, 17), m = .72 + .42 * t + u(-.10, .10), yel = u(); leaf(x, y, u(.030, .066), u(.0024, .0046), u() * 6.283, m * (yel > .7 ? 1.10 : .92 + .14 * p), m, m * (yel > .7 ? .74 : .96 - .10 * p), .2 + .75 * t, .10); }
                for (int i = 0; i < 260; i++) { double x = u(), y = u(); if (n((float) x, (float) y, 3, 23) < .60) continue; double a = u() * 6.283, s = u(.0050, .0085), m = u(.95, 1.25); for (int q = 0; q < 3; q++) blob(x + Math.cos(a + q * 2.094) * s, y + Math.sin(a + q * 2.094) * s, s, .95, 0, m * .82, m * 1.08, m * .92, .7, 1); }
            }
            case SOIL -> {
                fill((u, v, o) -> { float a = n(u, v, 4, 31), c = n(u, v, 14, 33), d = n(u, v, 44, 37); float m = .62f + .34f * a + .26f * (c - .5f) + .20f * (d - .5f); set(o, m, 1.02, 1, .98); o[3] = .15f + .35f * c + .1f * d; });
                for (int i = 0; i < 1500; i++) { double m = u(.62, 1.12); blob(u(), u(), u(.003, .013), u(.6, 1), u() * 6, m * 1.03, m, m * .95, .3, .75); }
                for (int i = 0; i < 80; i++) { double m = u(.85, 1.15); blob(u(), u(), u(.007, .019), u(.6, .95), u() * 6, m, m * 1.04, m * 1.12, .4, 1); }
                for (int i = 0; i < 46; i++) { double x = u(), y = u(), a = u() * 6.283, m = u(1.05, 1.35); for (int q = 0; q < 6; q++) { leaf(x, y, .03, .0016, a, m, m * .98, m * .92, .7, 0); x += Math.cos(a) * .022; y += Math.sin(a) * .022; a += u(-.6, .6); } }
            }
            case SAND -> {
                fill((u, v, o) -> { float w = n(u, v, 3, 41), w2 = n(u, v, 8, 43), rp = .5f + .5f * (float) Math.sin((v * 11 + w * 2.6f + w2 * .7f) * 6.2832f); rp = (float) Math.pow(rp, .75); float fade = ss(.30f, .62f, n(u, v, 2, 47)), gr = Paint.h((int) (u * N), (int) (v * N), 1, 49); float m = .93f + .11f * (rp - .5f) * fade + .07f * (w2 - .5f) + .10f * (gr - .5f); set(o, m, 1, .985 + .02 * rp, .95 + .06 * rp); o[3] = .25f + .6f * rp * fade + .08f * gr; });
                for (int i = 0; i < 130; i++) { double m = u(.72, 1.12); blob(u(), u(), u(.0018, .0055), u(.6, 1), u() * 6, m, m * 1.02, m * 1.12, .5, .9); }
            }
            case SNOW -> fill((u, v, o) -> { float a = n(u, v, 3, 51), c = n(u, v, 9, 53), gr = Paint.h((int) (u * N), (int) (v * N), 1, 57), hh = .55f * a + .45f * c; float m = .955f + .07f * (hh - .5f) + .025f * (gr - .5f); set(o, m, 1 - .10 * (1 - ss(.35f, .6f, hh)), 1 - .045 * (1 - ss(.35f, .6f, hh)), 1.01); if (gr > .9975f) set(o, 1.22f, 1, 1, 1); o[3] = hh; });
            case STONE -> {
                fill((u, v, o) -> {
                    float w1 = n(u, v, 5, 61) - .5f, w2 = n(u, v, 5, 63) - .5f; float[] c = cell((u + w1 * .07f) * 5, (v + w2 * .07f) * 5, 5, 65), d = cell((u + w2 * .04f) * 13, (v + w1 * .04f) * 13, 13, 67);
                    float a1 = c[4] * 6.283f, a2 = d[4] * 6.283f, f1 = (float) (c[2] * Math.cos(a1) + c[3] * Math.sin(a1)), f2 = (float) (d[2] * Math.cos(a2) + d[3] * Math.sin(a2)), k = n(u, v, 3, 69), fine = n(u, v, 36, 71), st = n(u, v, 6, 34, 73);
                    float m = .86f + .24f * f1 + .13f * (c[5] - .5f) + .15f * f2 + .07f * (d[5] - .5f) + .12f * (fine - .5f) + .10f * (st - .5f) + .12f * k; float cr = ss(.045f, .008f, c[1] - c[0]) * ss(.42f, .60f, n(u, v, 4, 75)), cr2 = ss(.05f, .01f, d[1] - d[0]) * ss(.56f, .70f, n(u, v, 5, 77)), ed = ss(.05f, .10f, c[1] - c[0]) * ss(.17f, .10f, c[1] - c[0]);
                    set(o, m, 1, .99, .97); tint(o, .30, .29, .32, cr * .72f); tint(o, .42, .41, .43, cr2 * .5f); tint(o, 1.18, 1.17, 1.13, ed * .20f); float li = ss(.64f, .74f, n(u, v, 7, 79)) * ss(.45f, .6f, fine); tint(o, 1.02, 1.08, .80, li * .45f); o[3] = .45f + .5f * f1 + .25f * f2 - .4f * cr - .2f * cr2 + .1f * fine;
                });
            }
            case SLATE -> fill((u, v, o) -> {
                float w = n(u, v, 3, 81), w2 = n(u, v, 9, 83), q = v * 9 + (w - .5f) * 2.4f + (w2 - .5f) * .5f; int row = (int) Math.floor(q); float f = q - row, t = Paint.h(Math.floorMod(row, 9), 2, 0, 85), len = u * (2 + Math.floorMod(row * 5, 3)) + t * 3; int col = (int) Math.floor(len); float fx = len - col, tt = Paint.h(Math.floorMod(row, 9), Math.floorMod(col, 2 + Math.floorMod(row * 5, 3)), 4, 87), g1 = n(u, v, 5, 46, 89);
                float m = .78f + .26f * tt + .24f * (g1 - .5f) + .10f * w; set(o, m, .98, 1, 1.03); tint(o, 1.35, 1.38, 1.42, ss(.16f, .03f, f) * .42f); tint(o, .34, .34, .40, Math.max(ss(.88f, .985f, f), ss(.035f, .008f, Math.min(fx, 1 - fx)) * .8f) * .78f); o[3] = .25f + .45f * tt + .25f * (1 - f) - .35f * ss(.88f, .985f, f);
            });
            case REDROCK -> {
                fill((u, v, o) -> {
                    float w = n(u, v, 3, 91), w2 = n(u, v, 10, 93), q = v * 8 + (w - .5f) * 1.7f + (w2 - .5f) * .35f; int row = (int) Math.floor(q); float f = q - row, a = Paint.h(Math.floorMod(row, 8), 1, 0, 95), c = Paint.h(Math.floorMod(row + 1, 8), 1, 0, 95), t = mix(a, c, ss(.72f, 1, f)), er = n(u, v, 30, 4, 97), fine = n(u, v, 40, 99);
                    float m = .82f + .26f * t + .22f * (er - .5f) + .12f * (fine - .5f); set(o, m, 1.02, .96 + .10 * t, .90 + .22 * t); tint(o, 1.22, 1.36, 1.46, ss(.80f, .92f, t) * .55f); tint(o, .55, .47, .48, ss(.90f, .99f, f) * .50f); tint(o, 1.20, 1.16, 1.10, ss(.14f, .04f, f) * .30f); o[3] = .3f + .4f * t + .3f * er - .3f * ss(.9f, .99f, f);
                });
                for (int i = 0; i < 90; i++) { double m = u(.50, .68), x = u(), y = u(), s = u(.004, .012); blob(x, y, s, u(.5, .8), 0, m, m * .92, m * .92, .25, .05); }
            }
            case CLAY -> fill((u, v, o) -> { float w = n(u, v, 5, 101) - .5f, a = n(u, v, 3, 103), fine = n(u, v, 30, 105); float[] c = cell((u + w * .05f) * 8, (v - w * .05f) * 8, 8, 107); float a1 = c[4] * 6.283f, f1 = (float) (c[2] * Math.cos(a1) + c[3] * Math.sin(a1)), cr = ss(.075f, .015f, c[1] - c[0]); set(o, .86f + .18f * a + .14f * f1 + .10f * (c[5] - .5f) + .08f * (fine - .5f), 1.01, .99, .98); tint(o, .50, .46, .45, cr * .62f); tint(o, 1.14, 1.13, 1.12, ss(.06f, .11f, c[1] - c[0]) * ss(.2f, .12f, c[1] - c[0]) * .3f); o[3] = .5f + .3f * f1 - .45f * cr; });
            case MOSS -> {
                fill((u, v, o) -> { float a = n(u, v, 5, 111); set(o, .52f + .2f * a, .95, 1, .9); o[3] = .05f; });
                int k = 2300; for (int i = 0; i < k; i++) { double t = i / (double) k, m = .74 + .36 * t + u(-.10, .10), y = u(); blob(u(), u(), u(.010, .026) * (1.1 - .4 * t), u(.8, 1), u() * 6, m * (y > .75 ? 1.14 : .94), m * 1.02, m * (y > .75 ? .78 : .94), .1 + .5 * t, .3 + .7 * t); }
                for (int i = 0; i < 5200; i++) { double m = u(.85, 1.38), x = u(), y = u(); leaf(x, y, u(.005, .011), .0016, u() * 6.283, m * 1.02, m * 1.04, m * .84, .8, 0); }
            }
            case ICE -> {
                fill((u, v, o) -> { float a = n(u, v, 3, 121), c = n(u + a * .12f, v + a * .10f, 4, 123), d = n(u + a * .06f, v, 9, 125), e = n(u, v, 3, 26, 127); float v1 = ss(.020f, .003f, Math.abs(c - .5f)), v2 = ss(.016f, .003f, Math.abs(d - .52f)) * .7f, veil = ss(.09f, 0, Math.abs(c - .5f)) * .4f; set(o, .90f + .16f * a + .06f * (e - .5f), .90 + .10 * a, .97 + .03 * a, 1.02); tint(o, 1.24, 1.12, 1.06, Math.max(Math.max(v1, v2), veil) * .85f); o[3] = .5f + .25f * a - .2f * Math.max(v1, v2); });
                for (int i = 0; i < 160; i++) { double s = u(.0015, .006); blob(u(), u(), s, 1, 0, 1.16, 1.09, 1.05, .5, .6); }
            }
            case SKYSTONE -> fill((u, v, o) -> { float a = n(u, v, 3, 131), c = n(u, v, 4, 133), sw = .5f + .5f * (float) Math.sin((c * 5 + a * 2) * 6.2832f), fine = n(u, v, 32, 137); float[] d = cell((u + a * .08f) * 6, (v + c * .08f) * 6, 6, 139); float a1 = d[4] * 6.283f, f1 = (float) (d[2] * Math.cos(a1) + d[3] * Math.sin(a1)); set(o, .88f + .13f * a + .15f * f1 + .10f * (fine - .5f) + .06f * sw, 1.01, 1, .97); float gold = ss(.93f, .99f, sw) * ss(.5f, .62f, a); tint(o, 1.18, 1.02, .66, gold * .75f); tint(o, .56, .54, .52, ss(.05f, .01f, d[1] - d[0]) * .5f); o[3] = .45f + .4f * f1 + .1f * sw - .2f * gold; });
            case GRAVEL -> {
                fill((u, v, o) -> { set(o, .42f + .15f * n(u, v, 10, 141), 1, 1, 1.02); o[3] = .02f; });
                int k = 1500; for (int i = 0; i < k; i++) { double t = i / (double) k, s = mixd(.034, .010, Math.sqrt(t)) * u(.8, 1.2), m = u(.70, 1.30), w = u(-.06, .06); blob(u(), u(), s, u(.65, .95), u() * 6, m * (1 + w), m, m * (1 - w), .1 + .3 * t, .55 + .45 * t); }
            }
            case WOOD -> fill((u, v, o) -> { float w = n(u, v, 3, 2, 151) - .5f, a = n(u + w * .14f, v, 12, 2, 153), fine = n(u, v, 40, 6, 157), k = n(u, v, 3, 159), cr = ss(.50f, .36f, a); set(o, .84f + .26f * k + .20f * (fine - .5f), 1.01, 1, .98); tint(o, .36, .33, .34, cr * .75f); tint(o, 1.26, 1.20, 1.10, ss(.60f, .74f, a) * .3f); o[3] = .8f * (1 - cr) + .2f * fine; });
            case LITTER -> {
                fill((u, v, o) -> { float a = n(u, v, 6, 161), c = n(u, v, 26, 163); set(o, .60f + .22f * a + .16f * (c - .5f), 1.14, .74, .92); o[3] = .1f; });
                int k = 2600; double[][] C = {{1.42, .72, .72}, {1.24, .62, .86}, {1.60, .98, .60}, {1.02, .60, .90}, {.96, .92, .84}}; for (int i = 0; i < k; i++) { double t = i / (double) k, m = .72 + .34 * t + u(-.1, .1); double[] c = C[rnd.nextInt(C.length)]; leaf(u(), u(), u(.026, .048), u(.0065, .0125), u() * 6.283, c[0] * m, c[1] * m, c[2] * m, .2 + .75 * t, .12); }
            }
            case COMBS -> {
                fill((u, v, o) -> { /* cells of wax: some are sealed, some empty, some shine with honey */
                    float[] c = hex(u, v, 6); float a = n(u, v, 5, 171), fine = n(u, v, 34, 173), rim = ss(.11f, .02f, c[0]), t = Paint.h((int) c[1], 3, 7, 1), deep = ss(.02f, .40f, c[0]);
                    if (t < .34f) set(o, .92f - .62f * deep + .12f * a, 1, .86, .72); else if (t < .70f) set(o, 1.06f + .16f * a + .10f * (fine - .5f), 1.02, .98, .82); else { set(o, 1.10f + .1f * a, 1.10, 1.0, .55); tint(o, 1.5, 1.5, 1.3, ss(.20f, .04f, (float) Math.hypot(c[2] + .12f, c[3] + .14f)) * .8f); }
                    tint(o, 1.24, 1.30, 1.36, rim * .8f); o[3] = t < .34f ? .55f * (1 - deep) + .4f * rim : .5f + .35f * rim + .1f * a;
                });
            }
            case COINS -> heap();
            default -> fill((u, v, o) -> set(o, 1, 1, 1, 1));
        }
        Surfaces.terrain(l,r,g,b,h);
        Finish.ground(l,r,g,b,h,N);
        if (l == LITTER) return; // everything else keeps its material's own average colour
        for (float[] c : new float[][]{r, g, b}) { double s = 0; for (float x : c) s += x; float k = (float) (c.length / s); for (int i = 0; i < c.length; i++) c[i] *= k; }
    }
    /** Six-sided cells on a wrapping tile: distance to the wall, number of the cell, place inside it. */
    static float[] hex(float u, float v, int rows) {
        float w = 1f / rows, bx = 0, by = 0, d1 = 9, d2 = 9; int id = 0;
        for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) { int ry = (int) Math.floor(v * rows * 2) + j; float off = (ry & 1) * .5f; int rx = (int) Math.floor(u * rows - off) + i; float cx = rx + off + .5f - u * rows, cy = (ry + .5f) * .5f - v * rows; cy *= 1.732f; float d = (float) Math.sqrt(cx * cx + cy * cy); if (d < d1) { d2 = d1; d1 = d; bx = cx; by = cy; id = Math.floorMod(rx, rows) * 31 + Math.floorMod(ry, rows * 2) * 7; } else if (d < d2) d2 = d; }
        return new float[]{(d2 - d1) * .5f, id, -bx, -by};
    }
    interface Sheet { void at(float[] r, float[] g, float[] b, float[] h); }
    static void coins(Sheet s) { Grounds t = new Grounds(COINS); t.heap(); s.at(t.r, t.g, t.b, t.h); }
    /** A heap of coins, rings and cut stones. */
    private void heap() {
        fill((u, v, o) -> { set(o, .40f + .12f * n(u, v, 9, 181), 1, .92, .8); o[3] = .02f; }); int k = 1250;
        for (int i = 0; i < k; i++) {
            double t = i / (double) k, x = u(), y = u(), s = u(.021, .031), sq = u(.35, 1), an = u() * 3.1416, m = .74 + .36 * t + u(-.10, .10); double[] c = rnd.nextInt(6) == 0 ? new double[]{.96, 1.22, 2.6} : rnd.nextInt(9) == 0 ? new double[]{1.02, .74, .62} : new double[]{1.04, 1, .9};
            if (i % 27 == 0) { double[] q = new double[][]{{1.05, .22, .6}, {.18, .75, 3.0}, {.25, 1.15, 1.0}, {.75, .45, 3.0}}[rnd.nextInt(4)]; blob(x, y, s * .8, .85, an, q[0] * 1.1, q[1] * 1.1, q[2] * 1.1, .5 + .3 * t, 1); blob(x - s * .25, y - s * .25, s * .24, 1, 0, 1.5, 1.7, 3.2, .9, 1); continue; }
            blob(x, y, s * 1.10, sq, an, .42, .36, .22, .05 + .5 * t, .1 + .5 * t); disc(x, y, s, sq, an, m * c[0], m * c[1], m * c[2], .2 + .6 * t);
        }
    }
    /** One coin: a flat face with a raised rim and a small mark. */
    private void disc(double x, double y, double rad, double sq, double ang, double cr, double cg, double cb, double hh) {
        double R = rad * N, c = Math.cos(ang), s = Math.sin(ang); int k = (int) R + 2, px = (int) (x * N), py = (int) (y * N);
        for (int j = -k; j <= k; j++) for (int i = -k; i <= k; i++) { double p = (i * c + j * s) / R, q = (-i * s + j * c) / (R * sq), d = Math.sqrt(p * p + q * q), cov = Math.min(1, (1 - d) * R * .7); if (cov <= 0) continue; double rim = d > .74 ? 1.22 : 1, mark = Math.abs(d - .34) < .09 ? .82 : 1, m = rim * mark * (.98 - .16 * (i + j) / R); over(px + i, py + j, (float) cov, cr * m, cg * m, cb * m, hh + (d > .74 ? .10 : 0)); }
    }
    private static double mixd(double a, double b, double t) { return a + (b - a) * t; }

    /** Paints all layers on every core and uploads them as one array texture. */
    public static int build() {
        boolean some = false; for (byte[] q : Art.land) some |= q != null; boolean fine = some; int S = fine ? N * 2 : N, lv = fine ? 11 : 10, id = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_RGBA8, S, S, COUNT, lv, GL_LINEAR, GL_REPEAT); byte[][] px = Store.get("grounds", Store.code(Grounds.class, Paint.class, Noise.class, Finish.class, Surfaces.class, engine.gfx.Pictures.class) ^ Surfaces.revision(), () -> { byte[][] all = new byte[COUNT][];
        IntStream.range(0, COUNT).parallel().forEach(l -> { Grounds t = new Grounds(l); t.paint(l); byte[] d = new byte[N * N * 4]; for (int i = 0; i < N * N; i++) { d[i * 4] = c8(t.r[i] * .5f); d[i * 4 + 1] = c8(t.g[i] * .5f); d[i * 4 + 2] = c8(t.b[i] * .5f); d[i * 4 + 3] = c8(t.h[i]); } all[l] = d; }); return all; });
        ByteBuffer bb = ByteBuffer.allocateDirect(S * S * 4); for (int l = 0; l < COUNT; l++) { bb.clear(); bb.put(Art.land[l] != null ? Art.land[l] : fine ? Textures.twice(px[l]) : px[l]).flip(); glTextureSubImage3D(id, 0, 0, 0, l, S, S, 1, GL_RGBA, GL_UNSIGNED_BYTE, bb); }
        glGenerateTextureMipmap(id); glTextureParameterf(id, GL_TEXTURE_MAX_ANISOTROPY, 8); return id;
    }
    private static byte c8(float v) { return (byte) (v <= 0 ? 0 : v >= 1 ? 255 : (int) (v * 255 + .5f)); }

    /** Which texture belongs to which voxel. */
    static int of(int voxel) {
        return switch (voxel) { case Blocks.GRASS -> TURF; case Blocks.DIRT -> SOIL; case Blocks.SAND -> SAND; case Blocks.SNOW -> SNOW; case Blocks.SLATE -> SLATE; case Blocks.REDROCK -> REDROCK; case Blocks.CLAY -> CLAY; case Blocks.MOSS -> MOSS; case Blocks.ICE, Blocks.CRYSTAL_CYAN, Blocks.CRYSTAL_PINK -> ICE; case Blocks.SKYSTONE -> SKYSTONE; case Blocks.BEDROCK -> GRAVEL; case Blocks.ANCIENTWOOD -> WOOD; case Blocks.CAPFLESH, Blocks.STEMFLESH -> CLAY; case Blocks.COMB -> COMBS; case Blocks.HOARD -> COINS; default -> STONE; };
    }
}
