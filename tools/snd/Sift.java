import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

/** Measures every recording: length, loudness, how many separate sounds are in it, how bright it is, how noisy its pauses are. args: index.json packs wavs out.tsv */
public final class Sift {
    public static void main(String[] a) throws Exception {
        List<String> l = Files.readAllLines(Path.of(a[0])); Map<Integer, String> m = new TreeMap<>(); for (String s : l) { int i = s.indexOf("\": \""); if (i < 0) continue; m.put(Integer.parseInt(s.substring(s.indexOf('"') + 1, i)), s.substring(i + 4, s.lastIndexOf('"'))); }
        List<String> out = m.entrySet().parallelStream().map(e -> { try { String f = e.getValue(), x = f.substring(f.lastIndexOf('.') + 1).toLowerCase(); Path p = x.equals("mp3") || x.equals("flac") ? Path.of(a[2], e.getKey() + ".wav") : Path.of(a[1], f); return e.getKey() + "\t" + measure(Clip.read(p)) + "\t" + f; } catch (Throwable t) { return e.getKey() + "\tBAD " + t.getMessage() + "\t" + e.getValue(); } }).collect(Collectors.toList());
        Files.write(Path.of(a[3]), out); System.out.println(out.size() + " measured, " + out.stream().filter(s -> s.contains("\tBAD")).count() + " unreadable"); out.stream().filter(s -> s.contains("\tBAD")).limit(12).forEach(System.out::println);
    }
    /** seconds, channels, peak dB, loudness of the loud parts dB, floor dB, sounds in it, brightness Hz, share of clipped samples */
    static String measure(Clip k) {
        float[] s = k.mono().c[0]; int W = 441, n = Math.max(1, s.length / W); double[] e = new double[n]; double peak = 0; int clip = 0; for (float v : s) { peak = Math.max(peak, Math.abs(v)); if (Math.abs(v) > .999) clip++; } for (int i = 0; i < n; i++) { double q = 0; for (int j = i * W; j < Math.min(s.length, i * W + W); j++) q += s[j] * s[j]; e[i] = Math.sqrt(q / W); }
        double[] o = e.clone(); Arrays.sort(o); double top = o[(int) (n * .97)], floor = o[(int) (n * .08)], loud = 0; int c = 0; for (double v : e) if (v > top * .25) { loud += v * v; c++; } loud = Math.sqrt(loud / Math.max(1, c)); int runs = 0, quiet = 99; double on = Math.max(top * .16, floor * 3); for (double v : e) { if (v > on) { if (quiet > 12) runs++; quiet = 0; } else quiet++; }
        double z = 0, d = 0; for (int i = 1; i < s.length; i++) { double q = s[i] - s[i - 1]; d += q * q; z += s[i] * s[i]; } double hz = z == 0 ? 0 : Math.asin(Math.min(1, Math.sqrt(d / z) / 2)) / Math.PI * Clip.RATE; return String.format(Locale.ROOT, "%.2f\t%d\t%.0f\t%.0f\t%.0f\t%d\t%.0f\t%.3f", k.sec(), k.c.length, db(peak), db(loud), db(floor), runs, hz, 100.0 * clip / Math.max(1, s.length));
    }
    static double db(double v) { return 20 * Math.log10(Math.max(1e-5, v)); }
}
