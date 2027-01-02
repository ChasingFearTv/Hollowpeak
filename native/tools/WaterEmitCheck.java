package hp;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Exercises the real FFM call against digests extracted from original MeshWriter. */
public final class WaterEmitCheck {
    private static long hash(long h, long v) { return (h ^ v) * 0x100000001b3L; }
    public static void main(String[] args) throws Exception {
        int region = 64 * 64 * 512;
        short[] blocks = new short[region];
        byte[] sky = new byte[region], warm = new byte[region], cool = new byte[region];
        // Disposable test process; no changes to actual game tables on disk.
        Arrays.fill(Kernels.opaque, 0, 65536, (byte)0);
        Kernels.opaque[3] = 1;
        for (int i = 0; i < region; i++) {
            if (i % 7 == 0) blocks[i] = 3;
            sky[i] = (byte)(i % 16);
            warm[i] = (byte)((i / 2 + 5) % 16);
            cool[i] = (byte)((i / 3 + 10) % 16);
        }
        double[] surfaces = new double[16384], last = new double[3072];
        int[] words = new int[28672];
        float[] coords = new float[24576];
        var expected = Files.readAllLines(Path.of("native/tools/water_emit_fixtures.txt"));
        for (int n = 0; n < expected.size(); n++) {
            Arrays.fill(surfaces, 0);
            for (int c = 0; c < 1024; c++) {
                if ((c + n) % 5 == 0) continue;
                for (int k = 0; k < 4; k++) {
                    int p = c * 16 + k * 4;
                    surfaces[p] = (n == 3 ? 511. : 1. + (c + n * 17) % 490) + ((k + n) % 4) / 8.;
                    surfaces[p+1] = (k-2) / 8.;
                    surfaces[p+2] = (c%7) / 16. - .25;
                    surfaces[p+3] = ((c+k)%9) / 8.;
                }
            }
            Kernels.waterEmit(blocks, sky, warm, cool, surfaces, words, coords, last);
            long h = 0xcbf29ce484222325L;
            for (int c = 0; c < 1024; c++) {
                if (surfaces[c*16] == 0) continue;
                for (int i = c*28; i < c*28+28; i++) h = hash(h, Integer.toUnsignedLong(words[i]));
                for (int i = c*24; i < c*24+24; i++) h = hash(h, Integer.toUnsignedLong(Float.floatToRawIntBits(coords[i])));
                for (int i = c*3; i < c*3+3; i++) h = hash(h, Double.doubleToRawLongBits(last[i]));
            }
            if (!String.format("%d %016x", n, h).equals(expected.get(n))) throw new AssertionError("water emission fixture " + n);
        }
        System.out.println("PASS: 12 original water emission digests through real FFM");
    }
}
