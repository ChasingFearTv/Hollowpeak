package engine.gfx;

import engine.core.Log; import java.awt.image.BufferedImage; import java.io.IOException; import java.nio.file.*; import java.util.*;

/**
 * Pictures somebody painted and dropped into a folder (-Dengine.art, otherwise art): found by name, cleaned up and brought into the shape the engine needs. File names are matched without
 * regard to case, spaces, dashes and a "(1)" at the end. PNG and JPEG.
 */
public final class Pictures {
    public static Path dir = find(); private Pictures() { }
    /** A packaged game that still lies in the folder it was made in (folder/dist/name/app) looks into folder/art itself, so that new pictures show without making the package again. */
    private static Path find() { Path p = Path.of(System.getProperty("engine.art", "art")).toAbsolutePath().normalize(), q = p.getParent(); if (q != null && q.endsWith("app") && q.getNameCount() > 3 && q.getParent().getParent().endsWith("dist")) { Path own = q.getParent().getParent().resolveSibling("art"); if (java.nio.file.Files.isDirectory(own)) return own; } return p; }
    /** Colours as 0xAARRGGBB, row by row from the top. */ public static final class Img { public final int w, h; public final int[] p; public Img(int w, int h, int[] p) { this.w = w; this.h = h; this.p = p; } public Img(int w, int h) { this(w, h, new int[w * h]); } }
    public static String key(String s) { String k = KEYS.get(s); if (k == null) KEYS.put(s, k = plain(s)); return k; } private static final java.util.concurrent.ConcurrentHashMap<String, String> KEYS = new java.util.concurrent.ConcurrentHashMap<>();
    private static String plain(String s) { return s.toLowerCase(Locale.ROOT).replaceAll("\\.(png|jpe?g)$", "").replaceAll("\\s*\\(\\d+\\)$", "").replaceAll("[^a-z0-9]", ""); }
    /** All pictures in these folders by key; an earlier folder wins. */
    public static Map<String, Path> list(String... subs) {
        TreeMap<String, Path> m = new TreeMap<>(); for (String s : subs) { Path d = dir.resolve(s); if (!Files.isDirectory(d)) continue; try (var q = Files.walk(d, 3)) { for (Path p : q.sorted().toList()) if (Files.isRegularFile(p)) { if (p.toString().toLowerCase(Locale.ROOT).matches(".*\\.(png|jpe?g)")) m.putIfAbsent(key(p.getFileName().toString()), p); else if (p.toString().toLowerCase(Locale.ROOT).matches(".*\\.(webp|gif|bmp|avif|tiff?)")) Log.info("picture not read, save it as PNG: " + p); } } catch (IOException e) { Log.error("pictures in " + d, e); } } return m;
    }
    public static Img load(Path f) { try { BufferedImage b = javax.imageio.ImageIO.read(f.toFile()); if (b == null) throw new IOException("not a picture"); Img o = new Img(b.getWidth(), b.getHeight()); b.getRGB(0, 0, o.w, o.h, o.p, 0, o.w); return o; } catch (IOException | RuntimeException e) { Log.error("picture " + f, e); return null; } }

    private static boolean near(int a, int b, int t) { return Math.abs((a >> 16 & 255) - (b >> 16 & 255)) <= t && Math.abs((a >> 8 & 255) - (b >> 8 & 255)) <= t && Math.abs((a & 255) - (b & 255)) <= t; }
    private static boolean grey(int c) { int r = c >> 16 & 255, g = c >> 8 & 255, b = c & 255; return Math.max(r, Math.max(g, b)) - Math.min(r, Math.min(g, b)) < 14; }
    /** Takes away a plain background, or a painted chequerboard that was meant to be clear. A picture that is clear already, or whose border is full of detail, stays as it is. */
    public static Img clear(Img a) {
        int n = 0, w = a.w, h = a.h; for (int c : a.p) if (c >>> 24 < 16) n++; if (n > a.p.length / 200) return a; int[] edge = new int[2 * (w + h)]; int e = 0; for (int x = 0; x < w; x++) { edge[e++] = a.p[x]; edge[e++] = a.p[x + (h - 1) * w]; } for (int y = 0; y < h; y++) { edge[e++] = a.p[y * w]; edge[e++] = a.p[w - 1 + y * w]; }
        int c1 = common(edge, 0, false), c2 = common(edge, c1, true); int one = 0, two = 0; for (int c : edge) if (near(c, c1, 26)) one++; else if (near(c, c2, 26)) two++; boolean board = grey(c1) && grey(c2) && two > e / 6; if (one + (board ? two : 0) < e * .8) return a; int lo = Math.min(c1 & 255, c2 & 255) - 18, hi = Math.max(c1 & 255, c2 & 255) + 18;
        boolean[] out = new boolean[w * h]; int[] q = new int[w * h]; int head = 0, tail = 0; for (int i = 0; i < w * h; i++) { int x = i % w, y = i / w; if ((x == 0 || y == 0 || x == w - 1 || y == h - 1) && back(a.p[i], c1, board, lo, hi)) { out[i] = true; q[tail++] = i; } }
        while (head < tail) { int i = q[head++], x = i % w; for (int k = 0; k < 4; k++) { int j = k == 0 ? x > 0 ? i - 1 : -1 : k == 1 ? x < w - 1 ? i + 1 : -1 : k == 2 ? i - w : i + w; if (j < 0 || j >= w * h || out[j] || !back(a.p[j], c1, board, lo, hi)) continue; out[j] = true; q[tail++] = j; } }
        Img o = new Img(w, h); for (int i = 0; i < w * h; i++) { if (out[i]) continue; int x = i % w, c = a.p[i] | 0xff000000; boolean rim = x > 0 && out[i - 1] || x < w - 1 && out[i + 1] || i >= w && out[i - w] || i < w * (h - 1) && out[i + w]; if (rim) { double d = 0; for (int k = 0; k < 24; k += 8) d = Math.max(d, Math.abs((c >> k & 255) - (c1 >> k & 255))); double al = Math.max(.12, Math.min(1, d / 90)); int r = (int) (al * 255) << 24; for (int k = 0; k < 24; k += 8) r |= (int) Math.max(0, Math.min(255, ((c >> k & 255) - (c1 >> k & 255) * (1 - al)) / al)) << k; c = r; } o.p[i] = c; } return o;
    }
    private static boolean back(int c, int c1, boolean board, int lo, int hi) { return board ? grey(c) && (c & 255) >= lo && (c & 255) <= hi : near(c, c1, 26); }
    private static int common(int[] p, int not, boolean other) { HashMap<Integer, int[]> m = new HashMap<>(); int[] best = {0, 0, 0, 0}; for (int c : p) { if (other && near(c, not, 26)) continue; int[] q = m.computeIfAbsent(c >> 4 & 0xf0f0f, k -> new int[4]); q[0]++; q[1] += c >> 16 & 255; q[2] += c >> 8 & 255; q[3] += c & 255; if (q[0] > best[0]) best = q; } int n = Math.max(1, best[0]); return 0xff000000 | best[1] / n << 16 | best[2] / n << 8 | best[3] / n; }

    /** Without the empty border. */
    public static Img trim(Img a) { int x0 = a.w, y0 = a.h, x1 = -1, y1 = -1; for (int i = 0; i < a.p.length; i++) if (a.p[i] >>> 24 > 20) { int x = i % a.w, y = i / a.w; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); } return x1 < 0 ? a : cut(a, x0, y0, x1 - x0 + 1, y1 - y0 + 1); }
    public static Img cut(Img a, int x, int y, int w, int h) { Img o = new Img(w, h); for (int j = 0; j < h; j++) System.arraycopy(a.p, x + (y + j) * a.w, o.p, j * w, w); return o; }
    /** The middle, as large as fits. */ public static Img square(Img a) { int s = Math.min(a.w, a.h); return a.w == a.h ? a : cut(a, (a.w - s) / 2, (a.h - s) / 2, s, s); }
    /** Puts b onto a with its corner at x, y. */ public static void put(Img a, Img b, int x, int y) { for (int j = Math.max(0, -y); j < b.h && y + j < a.h; j++) for (int i = Math.max(0, -x); i < b.w && x + i < a.w; i++) { int s = b.p[i + j * b.w], k = x + i + (y + j) * a.w, d = a.p[k]; double sa = (s >>> 24) / 255.0, da = (d >>> 24) / 255.0, oa = sa + da * (1 - sa); if (sa == 0) continue; int r = (int) Math.round(oa * 255) << 24; for (int c = 0; c < 24; c += 8) r |= (int) Math.round(((s >> c & 255) * sa + (d >> c & 255) * da * (1 - sa)) / oa) << c; a.p[k] = r; } }
    /** Any size, larger or smaller, without jagged edges or dark rims. */
    public static Img scale(Img a, int W, int H) {
        if (a.w == W && a.h == H) return a; float[] s = new float[a.w * a.h * 4]; for (int i = 0; i < a.p.length; i++) { int c = a.p[i]; float al = c >>> 24; s[i * 4] = (c >> 16 & 255) * al; s[i * 4 + 1] = (c >> 8 & 255) * al; s[i * 4 + 2] = (c & 255) * al; s[i * 4 + 3] = al; }
        s = line(line(s, a.w, a.h, W), a.h, W, H); Img o = new Img(W, H); for (int i = 0; i < o.p.length; i++) { float al = s[i * 4 + 3]; if (al < .5f) continue; o.p[i] = c8(al) << 24 | c8(s[i * 4] / al) << 16 | c8(s[i * 4 + 1] / al) << 8 | c8(s[i * 4 + 2] / al); } return o;
    }
    /** Scales the rows of a w by h picture to a new width and turns it on its side, so that doing it twice does both directions. */
    private static float[] line(float[] s, int w, int h, int W) { float[] o = new float[W * h * 4]; double r = (double) w / W, reach = Math.max(1, r); for (int x = 0; x < W; x++) { double c = (x + .5) * r - .5; int a = (int) Math.ceil(c - reach), b = (int) Math.floor(c + reach); double[] k = new double[b - a + 1]; double sum = 0; for (int i = a; i <= b; i++) sum += k[i - a] = Math.max(0, 1 - Math.abs(i - c) / reach); for (int y = 0; y < h; y++) for (int i = a; i <= b; i++) { float f = (float) (k[i - a] / sum); int q = (Math.max(0, Math.min(w - 1, i)) + y * w) * 4, d = (y + x * h) * 4; for (int j = 0; j < 4; j++) o[d + j] += s[q + j] * f; } } return o; }
    private static int c8(float v) { return Math.max(0, Math.min(255, Math.round(v))); }
    private static double lum(int c) { return (c >> 16 & 255) * .30 + (c >> 8 & 255) * .59 + (c & 255) * .11; }

    /** Lets a square picture repeat without a visible border: if the two sides do not meet, a strip of one runs over into the other. */
    public static Img seamless(Img a) { for (int turn = 0; turn < 2; turn++) { if (gap(a) > 1.7) a = join(a); a = flip(a); } return a; }
    /** How much harder the step over the border is than the usual step between neighbours. */ private static double gap(Img a) { double e = 0, in = 0; for (int y = 0; y < a.h; y++) { int o = y * a.w; e += Math.abs(lum(a.p[o]) - lum(a.p[o + a.w - 1])); for (int k = 1; k < 9; k++) { int x = k * a.w / 9; in += Math.abs(lum(a.p[o + x]) - lum(a.p[o + x - 1])) / 8; } } return e / Math.max(a.h * .8, in); }
    private static Img join(Img a) { int m = a.w / 9, W = a.w - m; Img o = new Img(W, a.h); for (int y = 0; y < a.h; y++) for (int x = 0; x < W; x++) { int c = a.p[x + y * a.w]; if (x < m) { double t = (x + .5) / m; t = t * t * (3 - 2 * t); int b = a.p[x + W + y * a.w], r = 0; for (int k = 0; k < 32; k += 8) r |= (int) Math.round((c >>> k & 255) * t + (b >>> k & 255) * (1 - t)) << k; c = r; } o.p[x + y * W] = c; } return o; }
    private static Img flip(Img a) { Img o = new Img(a.h, a.w); for (int y = 0; y < a.h; y++) for (int x = 0; x < a.w; x++) o.p[y + x * a.h] = a.p[x + y * a.w]; return o; }
    /** Takes out large bright and dark patches, which would show as a pattern of tiles when the picture repeats. amount from 0 to 1. */
    public static Img even(Img a, double amount) {
        int G = 6; double[] g = new double[G * G], b = new double[G * G]; int[] n = new int[G * G]; double mean = 0; for (int i = 0; i < a.p.length; i++) { int k = i % a.w * G / a.w + i / a.w * G / a.h * G; double l = lum(a.p[i]) + 4; g[k] += l; n[k]++; mean += l / a.p.length; } for (int i = 0; i < G * G; i++) g[i] /= n[i]; for (int y = 0; y < G; y++) for (int x = 0; x < G; x++) b[x + y * G] = g[x + y * G] * .5 + (g[(x + 1) % G + y * G] + g[(x + G - 1) % G + y * G] + g[x + (y + 1) % G * G] + g[x + (y + G - 1) % G * G]) * .125;
        Img o = new Img(a.w, a.h); for (int i = 0; i < a.p.length; i++) { double u = (i % a.w + .5) * G / a.w - .5 + G, v = (i / a.w + .5) * G / a.h - .5 + G; int x = (int) u, y = (int) v; double s = u - x, t = v - y, l = (b[x % G + y % G * G] * (1 - s) + b[(x + 1) % G + y % G * G] * s) * (1 - t) + (b[x % G + (y + 1) % G * G] * (1 - s) + b[(x + 1) % G + (y + 1) % G * G] * s) * t, k = Math.pow(mean / l, amount); int c = a.p[i], r = c & 0xff000000; for (int j = 0; j < 24; j += 8) r |= (int) Math.min(255, (c >> j & 255) * k) << j; o.p[i] = r; } return o;
    }
    /** Mean colour of what can be seen, 0 to 255 each. */ public static double[] mean(Img a) { double[] m = new double[3]; double n = 1e-9; for (int c : a.p) { double al = (c >>> 24) / 255.0; m[0] += (c >> 16 & 255) * al; m[1] += (c >> 8 & 255) * al; m[2] += (c & 255) * al; n += al; } for (int k = 0; k < 3; k++) m[k] /= n; return m; }
    /** How high every spot stands, 0 to 255: light ones up, dark ones down, measured against the picture's own contrast. */
    public static byte[] height(Img a) { double m = 0, v = 0; for (int c : a.p) m += lum(c); m /= a.p.length; for (int c : a.p) v += (lum(c) - m) * (lum(c) - m); double d = Math.max(9, Math.sqrt(v / a.p.length)); byte[] o = new byte[a.p.length]; for (int i = 0; i < o.length; i++) o[i] = (byte) Math.max(0, Math.min(255, (.55 + (lum(a.p[i]) - m) / d * .17) * 255)); return o; }
}
