package hp;

import engine.gfx.Paint;
import java.io.*;
import java.nio.file.*;
import java.util.stream.IntStream;

/** CPU-only export of original Paint.paint RGBA data; no GL context or new art. */
public final class WaterPaint {
    private static byte b(float v) { return (byte)(v <= 0 ? 0 : v >= 1 ? 255 : (int)(v * 255)); }
    public static void main(String[] args) throws IOException {
        final int size = 512;
        byte[] pixels = new byte[size * size * 4];
        IntStream.range(0, size).parallel().forEach(y -> {
            for (int x = 0; x < size; x++) {
                float u = x / (float)size, v = y / (float)size;
                float wx = Paint.fbm2(u, v, 4, 4, 3, 90) * .05f, wy = Paint.fbm2(u, v, 4, 4, 3, 95) * .05f;
                float r = .5f + Paint.fbm2(u, v, 4, 4, 5, 1) * 1.15f;
                float[] w = Paint.worley((u + wx) * 8, (v + wy) * 8, 0, 8, 7, false);
                float s = .5f + (Paint.fbm2(u + wx, v + wy, 3, 22, 3, 30) * .8f + Paint.fbm2(u, v, 8, 40, 2, 40) * .5f) * 1.1f;
                int i = (x + y * size) * 4;
                pixels[i] = b(r); pixels[i + 1] = b((w[1] - w[0]) * .9f);
                pixels[i + 2] = b(s); pixels[i + 3] = b(Paint.h(x, y, 0, 99));
            }
        });
        Path dest = Path.of("native/target/paint.hp1");
        Files.createDirectories(dest.getParent());
        Path tmp = Files.createTempFile(dest.getParent(), "paint-", ".tmp");
        try {
            try (var out = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
                out.writeInt(0x48505031); // HPP1, RGBA8 linear, 512..1
                byte[] prev = pixels;
                out.write(prev);
                for (int n = size / 2; n > 0; n /= 2) {
                    byte[] next = new byte[n * n * 4];
                    for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) for (int c = 0; c < 4; c++) {
                        int p = (2 * x + 4 * n * y) * 4 + c;
                        next[(x + y * n) * 4 + c] = (byte)(((prev[p]&255) + (prev[p+4]&255) + (prev[p+8*n]&255) + (prev[p+8*n+4]&255) + 2) / 4);
                    }
                    out.write(next); prev = next;
                }
            }
            try { Files.move(tmp, dest, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING); }
            catch (AtomicMoveNotSupportedException | FileAlreadyExistsException e) { Files.move(tmp, dest, StandardCopyOption.REPLACE_EXISTING); }
        } finally { Files.deleteIfExists(tmp); }
        System.out.println("HPP1 paint texture: " + Files.size(dest) + " bytes, original RGBA channels and deterministic mipmaps");
    }
}
