package hp;

import java.io.*;
import java.nio.*;
import java.nio.file.*;

/** Writes what Rust gets from Java (tables of noise, facts and rules of blocks, numbers of a kind of world) into a folder, so that the
 * tests of core/src/realm can make whole worlds without the game. Arguments: folder, then seeds. -Dlands=name picks one preset. */
public final class RealmDump {
    private static Object field(Object o, Class<?> c, String n) throws Exception { var f = c.getDeclaredField(n); f.setAccessible(true); return f.get(o); }
    private static void put(ByteArrayOutputStream o, Object v) {
        ByteBuffer b; switch (v) { case int[] a -> { b = ByteBuffer.allocate(a.length * 4).order(ByteOrder.LITTLE_ENDIAN); for (int x : a) b.putInt(x); } case double[] a -> { b = ByteBuffer.allocate(a.length * 8).order(ByteOrder.LITTLE_ENDIAN); for (double x : a) b.putDouble(x); } case byte[] a -> b = ByteBuffer.wrap(a); default -> throw new IllegalArgumentException(); }
        o.writeBytes(b.array());
    }
    public static void main(String[] a) throws Exception {
        Path to = Path.of(a[0]); Files.createDirectories(to); Library.ready(); Files.write(to.resolve("facts.bin"), Core.facts());
        var m = Core.class.getDeclaredMethod("numbers"); m.setAccessible(true); byte[] v = new byte[4 * 65536]; System.arraycopy(Blocks.KV, 0, v, 0, 65536); System.arraycopy(Blocks.solid(), 0, v, 65536, 65536); System.arraycopy(Blocks.full(), 0, v, 2 * 65536, 65536); for (int q = 0; q < 65536; q++) v[3 * 65536 + q] = (byte) Blocks.shape(q);
        var o = new ByteArrayOutputStream(); put(o, v); put(o, m.invoke(null)); Files.write(to.resolve("rules.bin"), o.toByteArray());
        var c = new StringBuilder(); for (int i = 0; i < Blocks.IDS; i++) { int[] q = Blocks.MAT[i]; c.append(i).append(' ').append(q == null ? "128 128 128" : q[0] + " " + q[1] + " " + q[2]).append('\n'); } Files.writeString(to.resolve("colors.txt"), c.toString());
        Lands lands = Lands.valueOf(System.getProperty("lands", "WILD")); for (int i = 1; i < a.length; i++) { int seed = Integer.parseInt(a[i]); o = new ByteArrayOutputStream(); var s = new Gen.Shared(seed, lands, Gen.Generation.valueOf(System.getProperty("kind", "VAST"))); for (String n : new String[]{"p", "gx", "gy", "g3"}) put(o, field(s.n, Noise.class, n)); put(o, new int[]{(int) field(s.n, Noise.class, "mix"), 0}); put(o, field(s, Gen.Shared.class, "numbers")); Files.write(to.resolve(lands == Lands.WILD ? seed + ".bin" : seed + "-" + lands + ".bin"), o.toByteArray()); }
        System.out.println("written to " + to);
    }
}
