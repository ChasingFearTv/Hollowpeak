package hp;

import static hp.Blocks.*;

import engine.gfx.Paint;

/**
 * Age and wear for painted block textures. The recipes in Textures say what a material is; this pass adds what time did to it:
 * pits and hairline cracks in stone, open grain and worn edges on wood, scratches and rust on metal, trowel marks in plaster.
 * Everything changes the height too, so the relief in the shader shows it, and everything repeats without seams.
 */
final class Patina {
    private enum Family { STONE, BRICK, SOIL, WOOD, BARK, PLASTER, METAL, ROOF, STRAW, CLOTH, GLASSY, NONE }

    private static Family of(int l) {
        return switch (l) {
            case X_STONE, X_REDROCK, X_SLATE, X_SKYSTONE, X_BEDROCK, X_COBBLE, X_RUNE, X_ORE, X_DEEPORE, X_MOSS_SIDE -> Family.STONE; case X_BR_STONE, X_BR_CLAY, X_BR_SAND, X_BR_MOSSY, X_BR_SLATE, X_FURN_SIDE, X_FURN_FRONT -> Family.BRICK;
            case X_DIRT, X_SAND, X_CLAY, X_MOSS, X_TURF_SIDE, X_SNOW_SIDE, X_SNOW, X_PATH, X_TILTH -> Family.SOIL; case X_P_OAK, X_P_BIRCH, X_P_PINE, X_P_PALM, X_P_CHERRY, X_BENCH_TOP, X_BENCH_SIDE, X_CHEST_SIDE, X_CHEST_TOP, X_SHELF, X_LOGTOP, X_DOOR_LO, X_DOOR_HI, X_BED_SIDE -> Family.WOOD;
            case X_BARK_OAK, X_BARK_BIRCH, X_BARK_PINE, X_BARK_PALM, X_BARK_CHERRY, X_BARK_ANCIENT -> Family.BARK; case X_PLASTER, X_TIMBER -> Family.PLASTER; case X_METAL -> Family.METAL; case X_ROOF -> Family.ROOF; case X_THATCH -> Family.STRAW; case X_WOOL, X_BED_TOP -> Family.CLOTH; case X_MARBLE, X_ICE -> Family.GLASSY; default -> Family.NONE;
        };
    }

    private static float ss(float a, float b, float x) { float t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); }
    private static float n(float u, float v, int fx, int fy, int oct, int s) { return .5f + Paint.fbm2(u, v, fx, fy, oct, s) * 1.15f; }

    /** Small round marks on a wrapping grid: how deep the nearest one is here (0 to 1), and its random number. */
    private static void marks(float u, float v, int cells, float size, int s, float[] out) {
        float x = u * cells, y = v * cells; int ix = (int) x, iy = (int) y; out[0] = 0; out[1] = 0; out[2] = 0;
        for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
            int qx = Math.floorMod(ix + i, cells), qy = Math.floorMod(iy + j, cells); float h = Paint.h(qx, qy, 3, s), r = size * (.35f + .65f * Paint.h(qx, qy, 5, s)), dx = ix + i + .15f + .7f * Paint.h(qx, qy, 0, s) - x, dy = iy + j + .15f + .7f * Paint.h(qx, qy, 1, s) - y, d = (float) Math.sqrt(dx * dx * (1 + h) + dy * dy) / r;
            float k = 1 - d; if (k > out[0]) { out[0] = Math.min(1, k * 1.6f); out[1] = h; out[2] = dy / r; }
        }
    }
    /** Hairline cracks: they run along the borders of large cells and only here and there, so they fork and end instead of curling up. */
    private static float crack(float u, float v, int cells, float wide, float on, int s) {
        float wx = (Paint.fbm2(u, v, 9, 9, 3, s + 1)) * .09f, wy = (Paint.fbm2(u, v, 9, 9, 3, s + 2)) * .09f, x = (u + wx) * cells, y = (v + wy) * cells; int ix = (int) Math.floor(x), iy = (int) Math.floor(y); float f1 = 9, f2 = 9;
        for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) { int qx = Math.floorMod(ix + i, cells), qy = Math.floorMod(iy + j, cells); float dx = ix + i + Paint.h(qx, qy, 0, s) - x, dy = iy + j + Paint.h(qx, qy, 1, s) - y, d = (float) Math.sqrt(dx * dx + dy * dy); if (d < f1) { f2 = f1; f1 = d; } else if (d < f2) f2 = d; }
        float some = ss(on, on + .10f, n(u, v, 3, 3, 2, s + 3)); return some <= 0 ? 0 : ss(wide * some, wide * some * .25f, f2 - f1) * some;
    }
    private final float[] r, g, b, h; private final int N;
    private Patina(int N) { this.N = N; r = new float[N * N]; g = new float[N * N]; b = new float[N * N]; h = new float[N * N]; }
    private void shade(int i, float k) { r[i] *= k; g[i] *= k; b[i] *= k; }
    private void tint(int i, float cr, float cg, float cb, float t) { r[i] += (cr - r[i]) * t; g[i] += (cg - g[i]) * t; b[i] += (cb - b[i]) * t; }

    /** Works on RGBA bytes with height in alpha. */
    static void apply(int layer, byte[] d, int N) {
        Family f = of(layer); if (f == Family.NONE) return; Patina p = new Patina(N); for (int i = 0; i < N * N; i++) { p.r[i] = (d[i * 4] & 255) / 255f; p.g[i] = (d[i * 4 + 1] & 255) / 255f; p.b[i] = (d[i * 4 + 2] & 255) / 255f; p.h[i] = (d[i * 4 + 3] & 255) / 255f; }
        p.age(f, layer * 131 + 7, layer); p.light(f == Family.CLOTH || f == Family.GLASSY ? .5f : 1);
        for (int i = 0; i < N * N; i++) { d[i * 4] = c(p.r[i]); d[i * 4 + 1] = c(p.g[i]); d[i * 4 + 2] = c(p.b[i]); if (layer != X_TURF_SIDE) d[i * 4 + 3] = c(p.h[i]); /* there alpha says where the grass hangs over */ }
    }
    private static byte c(float v) { return (byte) Math.max(0, Math.min(255, Math.round(v * 255))); }

    private void age(Family f, int s, int layer) {
        float[] m = new float[3], q = new float[3];
        for (int y = 0; y < N; y++) for (int x = 0; x < N; x++) {
            int i = x + y * N; float u = (x + .5f) / N, v = (y + .5f) / N, big = n(u, v, 2, 2, 3, s), fine = n(u, v, 48, 48, 3, s + 1) - .5f, dust = Paint.h(x, y, 1, s + 2) - .5f;
            switch (f) {
                case STONE, BRICK -> {
                    float up = f == Family.BRICK ? ss(.35f, .6f, h[i]) : 1, mid = n(u, v, 11, 11, 4, s + 3) - .5f; shade(i, 1 + .16f * fine + .14f * mid + .07f * dust); h[i] += (.10f * fine + .16f * mid) * up;
                    marks(u, v, 26, .30f, s + 4, m); float pit = m[0] * (m[1] > .55f ? 1 : 0) * ss(.44f, .60f, big); shade(i, 1 - .46f * pit * up); h[i] -= .34f * pit * up; if (m[2] > .3f && m[0] > 0 && m[0] < .35f) shade(i, 1 + .10f * up);
                    float crack = crack(u, v, 3, .030f, f == Family.BRICK ? .60f : .52f, s + 50) * up; shade(i, 1 - .50f * crack); h[i] -= .35f * crack;
                    float stain = ss(.56f, .78f, n(u, v, 5, 2, 3, s + 7)); r[i] *= 1 - .13f * stain; g[i] *= 1 - .15f * stain; b[i] *= 1 - .24f * stain; marks(u, v, 15, .34f, s + 8, q); float li = q[0] > 0 && q[1] > .80f ? ss(.0f, .3f, q[0]) * (.55f + fine) * up : 0; if (layer != X_FURN_FRONT && layer != X_RUNE) tint(i, .72f, .74f, .52f, li * .55f);
                }
                case SOIL -> {
                    float mid = n(u, v, 14, 14, 4, s + 3) - .5f; boolean pale = layer == X_SNOW || layer == X_SAND; float k = pale ? .4f : 1; shade(i, 1 + k * (.30f * mid + .22f * fine + .12f * dust)); h[i] += .30f * mid + .16f * fine; marks(u, v, 18, .33f, s + 4, m);
                    if (m[1] > (pale ? .90f : .62f) && m[0] > 0) { float t = ss(0, .25f, m[0]), dome = (float) Math.sqrt(Math.min(1, m[0])); float c = (pale ? .80f : .52f + .2f * m[1]) * (.75f + .35f * dome - .12f * m[2]); tint(i, c * 1.02f, c * .97f, c * .92f, t * .36f); h[i] += (.16f * dome) * t; }
                    if (layer == X_DIRT || layer == X_CLAY || layer == X_TURF_SIDE) { float root = ss(.011f, .003f, Math.abs(n(u, v, 6, 3, 3, s + 9) - .5f)) * ss(.55f, .65f, big); tint(i, .78f, .62f, .42f, root * .55f); h[i] += .15f * root; }
                }
                case WOOD -> {
                    float w = n(u, v, 3, 6, 2, s + 3) - .5f, grain = n(u + w * .04f, v + w * .006f, 5, 110, 3, s + 4) - .5f, streak = n(u, v + w * .012f, 2, 44, 3, s + 5); boolean round = layer == X_LOGTOP; if (round) { grain = fine; streak = .5f; }
                    shade(i, 1 + .30f * grain + .10f * (big - .5f) + .05f * dust); h[i] += .22f * grain; float split = ss(.70f, .80f, streak) * ss(.52f, .66f, n(u, v, 4, 9, 2, s + 6)); shade(i, 1 - .50f * split); h[i] -= .40f * split;
                    marks(u, v, 9, .22f, s + 7, m); if (m[1] > .82f && !round) { shade(i, 1 - .30f * m[0]); h[i] -= .25f * m[0]; } float worn = ss(.60f, .80f, n(u, v, 5, 3, 3, s + 8)); r[i] += .055f * worn; g[i] += .05f * worn; b[i] += .045f * worn; float grime = ss(.62f, .82f, n(u, v, 3, 4, 3, s + 9)); r[i] *= 1 - .16f * grime; g[i] *= 1 - .18f * grime; b[i] *= 1 - .20f * grime;
                }
                case BARK -> { float a = n(u, v, 36, 7, 4, s + 3) - .5f, plate = ss(.42f, .60f, n(u, v, 9, 3, 3, s + 4)); shade(i, 1 + .34f * a + .16f * (plate - .5f) + .08f * dust); h[i] += .22f * a + .12f * plate; float cut = ss(.020f, .004f, Math.abs(n(u, v, 7, 16, 3, s + 5) - .5f)) * h[i]; shade(i, 1 - .35f * cut); h[i] -= .25f * cut; float moss = ss(.60f, .74f, n(u, v, 4, 3, 4, s + 6)) * ss(.35f, .7f, h[i]); if (layer != X_BARK_PALM) tint(i, .40f, .50f, .24f, moss * .42f); }
                case PLASTER -> {
                    boolean beam = layer == X_TIMBER && r[i] - b[i] > .26f; if (beam) { float gr = n(u, v, 30, 30, 3, s + 9) - .5f; shade(i, 1 + .26f * gr); h[i] += .2f * gr; break; } float sweep = n(u + .05f * (big - .5f), v, 5, 13, 3, s + 3) - .5f, lump = n(u, v, 4, 4, 2, s + 4) - .5f; shade(i, .97f + .07f * sweep + .08f * lump + .04f * fine); h[i] = .62f + .14f * sweep + .20f * lump + .03f * fine;
                    float crack = crack(u, v, 2, .020f, .50f, s + 50); shade(i, 1 - .40f * crack); h[i] -= .25f * crack; float stain = ss(.58f, .80f, n(u, v, 7, 2, 3, s + 7)); r[i] *= 1 - .07f * stain; g[i] *= 1 - .11f * stain; b[i] *= 1 - .20f * stain;
                    float gone = ss(.755f, .775f, n(u, v, 3, 3, 3, s + 8)); if (gone > 0) { tint(i, .74f, .60f, .47f, gone * .8f); h[i] -= .22f * gone; }
                }
                case METAL -> {
                    float e = Math.min(Math.min(u, 1 - u), Math.min(v, 1 - v)), brush = n(u, v, 4, 140, 2, s + 3) - .5f; shade(i, 1 + .10f * brush + .08f * (big - .5f)); for (int k = 0; k < 3; k++) { float l = Math.abs((u * (k + 1) + v * (2 - k) + .13f * k + .02f * n(u, v, 3, 3, 1, s + 20 + k)) % 1 - .5f), on = ss(.60f, .70f, n(u, v, 5, 5, 2, s + 30 + k)); shade(i, 1 + .22f * ss(.004f, .0008f, l) * on); h[i] -= .15f * ss(.004f, .0008f, l) * on; }
                    float dx = Math.min(u, 1 - u) - .14f, dy = Math.min(v, 1 - v) - .14f, rv = (float) Math.sqrt(dx * dx + dy * dy); if (rv < .042f) { float dome = (float) Math.sqrt(1 - rv * rv / (.042f * .042f)); shade(i, .80f + .40f * dome - 1.8f * (dx + dy)); h[i] = .55f + .45f * dome; } else if (rv < .056f) { shade(i, .55f); h[i] -= .2f; }
                    marks(u, v, 7, .36f, s + 6, m); if (m[1] > .5f) { h[i] -= .20f * m[0]; shade(i, 1 - .10f * m[0]); } float rust = ss(.64f, .80f, n(u, v, 5, 5, 5, s + 7)) * ss(.30f, .05f, e); r[i] *= 1 - .22f * rust; g[i] *= 1 - .42f * rust; b[i] *= 1 - .58f * rust;
                }
                case ROOF -> { float a = n(u, v, 30, 30, 4, s + 3) - .5f, one = Paint.h((int) (u * 5 + ((int) (v * 4) & 1) * .5f) % 5, (int) (v * 4), 3, s) - .5f; shade(i, 1 + .24f * a + .22f * one + .06f * dust); h[i] += .16f * a + .06f * one; marks(u, v, 20, .30f, s + 4, m); if (m[1] > .7f) { shade(i, 1 - .28f * m[0]); h[i] -= .2f * m[0]; } }
                case STRAW -> { float a = n(u, v, 90, 7, 3, s + 3) - .5f, c = n(u + .03f * (big - .5f), v, 46, 4, 3, s + 4) - .5f; shade(i, .90f + .46f * a + .30f * c); r[i] *= .96f; b[i] *= .92f; h[i] += .30f * a + .25f * c; float dark = ss(.62f, .78f, n(u, v, 24, 3, 3, s + 5)); shade(i, 1 - .30f * dark); }
                case CLOTH -> {
                    if (layer == X_WOOL) { // knitted: rows of little v-shaped stitches
                        float cu = u * 12, cv = v * 14; int ix = (int) cu, iy; float fx = cu - ix - .5f, lean = Math.abs(fx) * 1.1f, vv = cv + lean; iy = (int) vv; float fy = vv - iy - .5f, ax = (Math.abs(fx) - .24f) / .23f, ay = fy / .52f, dd = ax * ax + ay * ay, st = Math.max(0, 1 - dd), hair = n(u, v, 70, 70, 2, s + 3) - .5f, one = Paint.h(ix % 12, iy % 14, 2, s) - .5f; float k = .50f + .46f * (float) Math.sqrt(st) + .06f * one + .22f * hair; r[i] = g[i] = b[i] = k; h[i] = .10f + .80f * (float) Math.sqrt(st) + .15f * hair;
                    } else { float weave = (float) (Math.sin(u * 402) * Math.sin(v * 402)); shade(i, 1 + .07f * weave + .12f * fine); h[i] += .10f * weave + .2f * (n(u, v, 5, 5, 3, s + 3) - .5f); }
                }
                case GLASSY -> { float line = Math.abs(n(u, v, 5, 5, 5, s + 3) - .5f), vein = ss(.012f, .001f, line) * ss(.48f, .60f, big); shade(i, .965f + .05f * fine); if (layer == X_MARBLE) tint(i, .62f, .60f, .66f, vein * .5f); else { r[i] += .10f * vein; g[i] += .08f * vein; } h[i] += .03f * fine; marks(u, v, 12, .22f, s + 4, m); if (m[1] > .86f) { shade(i, 1 - .10f * m[0]); h[i] -= .12f * m[0]; } }
                default -> { }
            }
        }
    }
    /** Bakes soft light: what stands out catches a little, what lies deep stays darker, slopes lean toward a light from above left. */
    private void light(float k) {
        int R = Math.max(2, N / 64); float[] a = new float[N * N], c = new float[N * N]; float w = 1f / (2 * R + 1);
        for (int y = 0; y < N; y++) { float t = 0; for (int x = -R; x <= R; x++) t += h[(x & N - 1) + y * N]; for (int x = 0; x < N; x++) { a[x + y * N] = t * w; t += h[(x + R + 1 & N - 1) + y * N] - h[(x - R & N - 1) + y * N]; } }
        for (int x = 0; x < N; x++) { float t = 0; for (int y = -R; y <= R; y++) t += a[x + (y & N - 1) * N]; for (int y = 0; y < N; y++) { c[x + y * N] = t * w; t += a[x + (y + R + 1 & N - 1) * N] - a[x + (y - R & N - 1) * N]; } }
        for (int y = 0; y < N; y++) for (int x = 0; x < N; x++) { int i = x + y * N; float deep = Math.max(-.5f, Math.min(.4f, h[i] - c[i])), dx = h[(x + 1 & N - 1) + y * N] - h[(x - 1 & N - 1) + y * N], dy = h[x + (y + 1 & N - 1) * N] - h[x + (y - 1 & N - 1) * N], sl = Math.max(-.35f, Math.min(.35f, (dx + dy) * 1.1f)); shade(i, 1 + k * (.62f * deep + .20f * sl)); }
    }
}
