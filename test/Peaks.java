import hp.*;
import java.awt.image.BufferedImage;
import java.io.File;
import java.util.*;
import java.util.stream.IntStream;
import javax.imageio.ImageIO;

/** Measures how pointed the mountain tops are, and draws them as a shaded map: Peaks [seed] [style] [name of the picture]. */
public class Peaks {
    public static void main(String[] a) throws Exception {
        int seed = a.length > 0 ? Integer.parseInt(a[0]) : 1337, W = 1000, step = 8; Gen.Shared sh = new Gen.Shared(seed, Lands.of(a.length > 1 ? Integer.parseInt(a[1]) : 4));
        double[] sp = new Gen(sh).findSpawn(); double ox = sp[0] - W * step / 2., oz = sp[1] - W * step / 2.; double[] h = new double[W * W], mm = new double[W * W]; ThreadLocal<Gen> tl = ThreadLocal.withInitial(() -> new Gen(sh));
        IntStream.range(0, W).parallel().forEach(j -> { Gen g = tl.get(); Gen.Col o = new Gen.Col(); for (int i = 0; i < W; i++) { g.column(ox + i * step, oz + j * step, o); h[i + j * W] = o.h; mm[i + j * W] = o.mm; } });
        List<int[]> tops = new ArrayList<>(); int R = 6; int rock = 0; double[] slopes = new double[4];
        for (int j = 20; j < W - 20; j++) for (int i = 20; i < W - 20; i++) {
            int k = i + j * W; if (mm[k] < .4) continue; rock++; double s = Math.hypot(h[k + 1] - h[k - 1], h[k + W] - h[k - W]) / (2 * step); slopes[s < .5 ? 0 : s < 1 ? 1 : s < 1.6 ? 2 : 3]++;
            boolean top = h[k] > 170; for (int y = -R; y <= R && top; y++) for (int x = -R; x <= R; x++) if (h[k + x + y * W] > h[k]) { top = false; break; } if (top) tops.add(new int[]{i, j});
        }
        tops.sort((p, q) -> Double.compare(h[q[0] + q[1] * W], h[p[0] + p[1] * W])); int[] ring = {12, 30, 80, 200}; double[][] drop = new double[4][tops.size()]; Gen g = tl.get(); Gen.Col o = new Gen.Col();
        for (int n = 0; n < tops.size(); n++) { int[] t = tops.get(n); double x = ox + t[0] * step, z = oz + t[1] * step, y = h[t[0] + t[1] * W]; for (int r = 0; r < 4; r++) { double s = 0; for (int q = 0; q < 12; q++) { g.column(x + Math.sin(q * .5236) * ring[r], z + Math.cos(q * .5236) * ring[r], o); s += o.h / 12; } drop[r][n] = (y - s) / ring[r]; } }
        System.out.printf("seed %d: %d tops over 170 m in %d mountain spots (%.1f %% of the land)%n", seed, tops.size(), rock, rock * 100. / (W * W)); System.out.printf("  slopes: gentle %.0f %%, steep %.0f %%, very steep %.0f %%, wall %.0f %%%n", slopes[0] * 100 / rock, slopes[1] * 100 / rock, slopes[2] * 100 / rock, slopes[3] * 100 / rock);
        for (int r = 0; r < 4; r++) { double[] d = drop[r].clone(); Arrays.sort(d); if (d.length > 0) System.out.printf("  fall within %3d m of a top: middle %.2f, sharpest tenth %.2f%n", ring[r], d[d.length / 2], d[d.length * 9 / 10]); }
        Integer[] by = new Integer[tops.size()]; for (int n = 0; n < by.length; n++) by[n] = n; Arrays.sort(by, (p, q) -> Double.compare(drop[1][q], drop[1][p]));
        for (int n = 0; n < Math.min(3, by.length); n++) { int[] t = tops.get(by[n]); double x = ox + t[0] * step, z = oz + t[1] * step; System.out.printf("  sharpest %.0f m at %.0f, %.0f:", h[t[0] + t[1] * W], x, z); for (int q = -5; q <= 5; q++) { g.column(x + q * 12, z, o); System.out.printf(" %.0f", o.h); } System.out.print(" |"); for (int q = -5; q <= 5; q++) { g.column(x, z + q * 12, o); System.out.printf(" %.0f%s", o.h, o.edge < 6 ? "w" : ""); } System.out.println(); }
        for (int n = 0, shown = 0; n < tops.size() && shown < 5; n++) { int[] t = tops.get(n); boolean near = false; for (int q = 0; q < n; q++) near |= Math.hypot(tops.get(q)[0] - t[0], tops.get(q)[1] - t[1]) < 60; if (near) continue; shown++; System.out.printf("  top %.0f m at %.0f, %.0f%n", h[t[0] + t[1] * W], ox + t[0] * step, oz + t[1] * step); }
        BufferedImage im = new BufferedImage(W, W, 1); for (int j = 1; j < W - 1; j++) for (int i = 1; i < W - 1; i++) { int k = i + j * W; double dx = (h[k + 1] - h[k - 1]) / (2 * step), dz = (h[k + W] - h[k - W]) / (2 * step), l = 1 / Math.sqrt(1 + dx * dx + dz * dz), s = Math.max(.12, (.55 * -dx + .45 * -dz + .70) * l * -1 + (1.40 * l)); double v = Math.min(1, s) * 255, e = Math.min(1, Math.max(0, (h[k] - 114) / 330)); int c = h[k] < 114 ? 0x3060a0 : (int) (v * (.55 + .45 * e)) << 16 | (int) (v * (.72 + .28 * e)) << 8 | (int) (v * (.42 + .58 * e)); im.setRGB(i, j, c); }
        ImageIO.write(im, "png", new File("shots/" + (a.length > 2 ? a[2] : "peaks") + ".png")); System.exit(0);
    }
}
