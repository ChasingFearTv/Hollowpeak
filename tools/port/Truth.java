import java.util.*;

/** Prints what Java's own library does, line by line; game/rt/examples/truth.rs prints the same from Rust. Any difference is a fault there. */
public class Truth {
    static StringBuilder o = new StringBuilder(); static void p(Object... v) { for (Object q : v) o.append(q).append(' '); o.append('\n'); }
    public static void main(String[] a) {
        Random r = new Random(42);
        for (int i = 0; i < 300; i++) p(r.nextInt(), r.nextInt(1 + i * 7), r.nextLong(), r.nextDouble(), r.nextFloat(), r.nextBoolean(), r.nextGaussian(), r.nextInt(64));
        // numbers as text
        for (int i = 0; i < 4000; i++) { double d = (r.nextDouble() - .5) * Math.pow(10, r.nextInt(24) - 10); float f = (float) d; p(d, f, String.format(Locale.ROOT, "%.0f %.1f %.2f %.3f %5.1f %+.1f %06.2f %,.1f", d, d, d, d, d, d, d, d), String.format(Locale.ROOT, "%.2f", f)); p(Math.round(d), Math.round(f), Math.rint(d), Math.floor(d), Math.signum(d), (int) d, (long) d, (byte) d, (short) d, (char) (int) d >> 1); }
        for (int i = 0; i < 400; i++) { double d = Math.round(r.nextDouble() * 1000) / 40.0; p(d, String.format(Locale.ROOT, "%.0f %.1f %.2f", d, d, d)); }
        double[] odd = {0, -0.0, 1, -1, .5, -.5, 1.5, 2.5, .49999999999999994, Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 1e-300, 1e300, Double.MIN_VALUE, Double.MAX_VALUE, 4503599627370497.5, 1e7, 9999999, 1e-3, 9.999e-4, 100, 123456789012.0};
        for (double x : odd) { p(x, (float) x, (int) x, (long) x, Math.round(x), Math.round((float) x), Math.signum(x), Double.hashCode(x), Float.hashCode((float) x)); for (double y : odd) p(Math.max(x, y), Math.min(x, y), Double.compare(x, y), Math.IEEEremainder(x, y), x % y, StrictMath.hypot(x, y)); }
        for (int i = 0; i < 500; i++) { int x = r.nextInt(), y = r.nextInt(200) - 100; if (y == 0) y = 7; p(Math.floorMod(x, y), Math.floorDiv(x, y), x / y, x % y, x >> 3, x >>> 5, x << y, x >> y, Integer.bitCount(x), Integer.toHexString(x), Integer.highestOneBit(x), Integer.numberOfTrailingZeros(x)); double u = r.nextGaussian() * 50, v = r.nextGaussian() * 9; p(Math.IEEEremainder(u, v), u % v, StrictMath.hypot(u, v), Math.hypot(u, v)); }
        // tables
        for (int k = 0; k < 40; k++) {
            HashMap<Integer, Integer> m = new HashMap<>(); HashMap<String, Integer> t = new HashMap<>(); HashSet<Long> l = new HashSet<>(); LinkedHashMap<String, Integer> n = new LinkedHashMap<>(); TreeMap<String, Integer> s = new TreeMap<>();
            for (int i = 0; i < 20 + k * 30; i++) { int v = r.nextInt(k % 2 == 0 ? 200 : 1 << 30); String q = "w" + v % 311 + "_x"; m.put(v, i); t.put(q, i); l.add((long) v << 20 ^ i); n.put(q, i); s.put(q, i); if (r.nextInt(4) == 0) { m.remove(v / 2); t.remove("w" + v % 97 + "_x"); n.remove("w" + v % 97 + "_x"); s.remove("w" + v % 97 + "_x"); } }
            p(m.keySet()); p(m.values()); p(t.keySet()); p(l); p(n.keySet()); p(s.keySet()); p(new HashSet<>(t.keySet())); p(new HashMap<>(m).keySet()); HashSet<String> c = new HashSet<>(); c.addAll(t.keySet()); p(c);
            ArrayList<Integer> z = new ArrayList<>(m.keySet()); Collections.shuffle(z, new Random(k)); p(z); z.sort(Comparator.comparingInt(i -> i % 10)); p(z); p(z.hashCode());
            PriorityQueue<int[]> h = new PriorityQueue<>((x, y) -> Integer.compare(x[0], y[0])); for (int i = 0; i < 60; i++) { h.add(new int[]{r.nextInt(8), i}); if (i % 3 == 2) { int[] q = h.poll(); p(q[0], q[1]); } } while (!h.isEmpty()) { int[] q = h.poll(); p(q[0], q[1]); }
        }
        String[] words = {"Hollowpeak", "", "a,b,,c,,", " lead and  trail ", "Straße ünd Öl", "x=1;y=2", "Ab", "aB", "abc", "\ud83d\ude00smile"};
        for (String w : words) { p(w.length(), w.hashCode(), w.toUpperCase(Locale.ROOT), w.toLowerCase(Locale.ROOT), "<" + w.trim() + ">", w.indexOf('a'), w.lastIndexOf('a'), w.indexOf("l"), w.isBlank()); p(Arrays.toString(w.split(","))); p(Arrays.toString(w.split(" ", 2))); p(Arrays.toString(w.split("\\s+"))); p(Arrays.toString(w.split(""))); for (String q : words) p(Integer.signum(w.compareTo(q)), w.compareTo(q), w.contains(q), w.startsWith(q), w.equalsIgnoreCase(q)); }
        p(Arrays.hashCode(new double[]{1.5, -0.0, 3e9}), Arrays.hashCode(new int[]{4, -9, 77}), Arrays.hashCode(new byte[]{4, -9, 77}), List.of("a", "b").hashCode(), Objects.hash(1, 2.5, "x", true));
        System.out.write(o.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8), 0, o.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length); System.out.flush();
    }
}
