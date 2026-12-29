package engine.gfx;
import static org.lwjgl.opengl.GL46C.*;
import java.nio.*; import java.util.stream.IntStream;

/** Tileable noise textures the shaders paint with. */
public final class Paint {
    public static float h(int x, int y, int z, int s) { int n = x * 374761393 + y * 668265263 + z * 1274126177 + s * 974634777; n = (n ^ n >>> 13) * 1274126177; n ^= n >>> 16; return (n & 0xffffff) / 16777216f; }
    static float sm(float t) { return t * t * t * (t * (t * 6 - 15) + 10); }
    static float g(int x, int y, int z, int s, float dx, float dy, float dz) { float a = h(x, y, z, s) * 6.2831853f, u = h(x, y, z, s + 57) * 2 - 1, r = (float) Math.sqrt(1 - u * u); return dx * (float) Math.cos(a) * r + dy * (float) Math.sin(a) * r + dz * u; }
    public static float perlin(float x, float y, float z, int px, int py, int pz, int s) { int ix = (int) Math.floor(x), iy = (int) Math.floor(y), iz = (int) Math.floor(z); float fx = x - ix, fy = y - iy, fz = z - iz, u = sm(fx), v = sm(fy), w = sm(fz), r = 0; for (int k = 0; k < 8; k++) { int a = k & 1, b = k >> 1 & 1, c = k >> 2; float q = (a == 1 ? u : 1 - u) * (b == 1 ? v : 1 - v) * (c == 1 ? w : 1 - w); if (q != 0) r += q * g(Math.floorMod(ix + a, px), Math.floorMod(iy + b, py), Math.floorMod(iz + c, pz), s, fx - a, fy - b, fz - c); } return r; }
    public static float fbm2(float x, float y, int px, int py, int oct, int s) { float a = 1, t = 0, n = 0; for (int o = 0; o < oct; o++) { t += perlin(x * px, y * py, .37f, px, py, 1 << 20, s + o) * a; n += a; a *= .55f; px *= 2; py *= 2; } return t / n; }
    public static float[] worley(float x, float y, float z, int p, int s, boolean d3) { int ix = (int) Math.floor(x), iy = (int) Math.floor(y), iz = (int) Math.floor(z); float f1 = 9, f2 = 9; for (int c = d3 ? -1 : 0; c <= (d3 ? 1 : 0); c++) for (int b = -1; b <= 1; b++) for (int a = -1; a <= 1; a++) { int qx = Math.floorMod(ix + a, p), qy = Math.floorMod(iy + b, p), qz = d3 ? Math.floorMod(iz + c, p) : 0; float dx = ix + a + h(qx, qy, qz, s) - x, dy = iy + b + h(qx, qy, qz, s + 1) - y, dz = d3 ? iz + c + h(qx, qy, qz, s + 2) - z : 0, d = (float) Math.sqrt(dx * dx + dy * dy + dz * dz); if (d < f1) { f2 = f1; f1 = d; } else if (d < f2) f2 = d; } return new float[]{f1, f2}; }
    private static byte b(float v) { return (byte) (v <= 0 ? 0 : v >= 1 ? 255 : (int) (v * 255)); }
    /** r soft clouds, g distance to cell edges, b brush strokes, a grain. */
    public static int paint() {
        int N = 512; ByteBuffer d = ByteBuffer.allocateDirect(N * N * 4); IntStream.range(0, N).parallel().forEach(y -> { for (int x = 0; x < N; x++) { float u = x / (float) N, v = y / (float) N, wx = fbm2(u, v, 4, 4, 3, 90) * .05f, wy = fbm2(u, v, 4, 4, 3, 95) * .05f, r = .5f + fbm2(u, v, 4, 4, 5, 1) * 1.15f; float[] w = worley((u + wx) * 8, (v + wy) * 8, 0, 8, 7, false); float s = .5f + (fbm2(u + wx, v + wy, 3, 22, 3, 30) * .8f + fbm2(u, v, 8, 40, 2, 40) * .5f) * 1.1f; int i = (x + y * N) * 4; d.put(i, b(r)); d.put(i + 1, b((w[1] - w[0]) * .9f)); d.put(i + 2, b(s)); d.put(i + 3, b(h(x, y, 0, 99))); } });
        int t = Gpu.tex(GL_RGBA8, N, N, 10, GL_LINEAR, GL_REPEAT); glTextureSubImage2D(t, 0, 0, 0, N, N, GL_RGBA, GL_UNSIGNED_BYTE, d); glGenerateTextureMipmap(t); glTextureParameterf(t, GL_TEXTURE_MAX_ANISOTROPY, 8); return t;
    }
    /** r billowy cloud shape, g fine detail. */
    public static int volume() { int N = 64; ByteBuffer d = ByteBuffer.allocateDirect(N * N * N * 2); IntStream.range(0, N).parallel().forEach(z -> { for (int y = 0; y < N; y++) for (int x = 0; x < N; x++) { float u = x / (float) N, v = y / (float) N, w = z / (float) N, a = 1 - worley(u * 5, v * 5, w * 5, 5, 3, true)[0], c = 1 - worley(u * 10, v * 10, w * 10, 10, 9, true)[0], e = 1 - worley(u * 20, v * 20, w * 20, 20, 15, true)[0], q = .5f + perlin(u * 4, v * 4, w * 4, 4, 4, 4, 5) * .8f; int i = (x + N * (y + N * z)) * 2; d.put(i, b(a * .55f + c * .25f + q * .3f)); d.put(i + 1, b(c * .6f + e * .4f)); } }); int t = Gpu.tex3(GL_TEXTURE_3D, GL_RG8, N, N, N, 6, GL_LINEAR, GL_REPEAT); glTextureSubImage3D(t, 0, 0, 0, 0, N, N, N, GL_RG, GL_UNSIGNED_BYTE, d); glGenerateTextureMipmap(t); return t; }
}
