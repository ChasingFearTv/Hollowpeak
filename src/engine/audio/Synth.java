package engine.audio;

import java.util.Random;

/** Small building blocks for making sounds in code: filtered noise, tones, plucked strings, envelopes and echo. */
public final class Synth {
    public interface Wave { double at(double t); }
    public final Random r;
    public Synth(long seed) { r = new Random(seed); }

    /** Samples a wave for some seconds, fades the last bit and brings the loudest point to peak. */
    public static float[] render(double seconds, double peak, Wave w) {
        int n = (int) (seconds * Audio.RATE); float[] o = new float[n]; double m = 1e-6;
        for (int i = 0; i < n; i++) { double v = w.at(i / (double) Audio.RATE); o[i] = (float) v; m = Math.max(m, Math.abs(v)); }
        int fade = Math.min(n / 4, 600);
        for (int i = 0; i < n; i++) { double k = peak / m; if (i >= n - fade) k *= (n - i) / (double) fade; if (i < 40) k *= i / 40.0; o[i] *= (float) k; }
        return o;
    }
    /** Noise through a resonant filter whose centre can move over time. */
    public Wave noise(Wave hz, double q, int mode) {
        double[] s = new double[2]; Random n = new Random(r.nextLong());
        return t -> { double f = 2 * Math.sin(Math.PI * Math.min(.24, hz.at(t) / Audio.RATE)), in = n.nextDouble() * 2 - 1; s[0] += f * s[1]; double hi = in - s[0] - q * s[1]; s[1] += f * hi; return mode == 0 ? s[0] : mode == 1 ? s[1] : hi; };
    }
    public Wave noise(double hz, double q, int mode) { return noise(t -> hz, q, mode); }
    /** A tone that keeps its phase while its pitch moves. shape: 0 sine, 1 triangle, 2 saw, 3 soft square. */
    public static Wave tone(Wave hz, int shape) {
        double[] p = {0};
        return t -> { p[0] += hz.at(t) / Audio.RATE; double x = p[0] - Math.floor(p[0]); return switch (shape) { case 0 -> Math.sin(x * 2 * Math.PI); case 1 -> 1 - 4 * Math.abs(x - .5); case 2 -> 2 * x - 1; default -> Math.tanh(4 * Math.sin(x * 2 * Math.PI)); }; };
    }
    public static Wave tone(double hz, int shape) { return tone(t -> hz, shape); }
    /** Runs a wave through a resonant band filter, for throat and body sounds. */
    public static Wave band(Wave in, double hz, double q) { double[] s = new double[2]; double f = 2 * Math.sin(Math.PI * Math.min(.24, hz / Audio.RATE)); return t -> { s[0] += f * s[1]; double hi = in.at(t) - s[0] - q * s[1]; s[1] += f * hi; return s[1]; }; }
    public static Wave low(Wave in, double hz) { double[] s = {0}; double k = 1 - Math.exp(-2 * Math.PI * hz / Audio.RATE); return t -> s[0] += (in.at(t) - s[0]) * k; }
    public static double fall(double t, double speed) { return t < 0 ? 0 : Math.exp(-t * speed); }
    public static double hump(double t, double up, double len) { return t < 0 || t > len ? 0 : t < up ? t / up : 1 - (t - up) / (len - up); }

    /** Adds a plucked string note to a stereo track. */
    public void pluck(float[] lr, double at, double hz, double gain, double pan, double bright, double hold) {
        int n = (int) (Audio.RATE / hz), start = (int) (at * Audio.RATE), len = (int) (hold * Audio.RATE); double[] d = new double[n]; double lp = 0;
        for (int i = 0; i < n; i++) { lp += ((r.nextDouble() * 2 - 1) - lp) * bright; d[i] = lp; }
        double a = Math.min(1, 1 - pan) * gain, b = Math.min(1, 1 + pan) * gain, prev = 0; int total = lr.length / 2; double keep = Math.pow(.001, 1 / (hz * hold));
        for (int i = 0; i < len; i++) { int k = i % n; double v = d[k]; d[k] = (v * .5 + prev * .5) * keep; prev = v; double e = Math.min(1, i / 60.0); int o = (start + i) % total; lr[o * 2] += (float) (v * a * e); lr[o * 2 + 1] += (float) (v * b * e); }
    }
    /** Adds a soft sustained chord tone. */
    public void pad(float[] lr, double at, double len, double hz, double gain, double pan) {
        int start = (int) (at * Audio.RATE), n = (int) (len * Audio.RATE), total = lr.length / 2; double p1 = r.nextDouble(), p2 = r.nextDouble(), a = Math.min(1, 1 - pan) * gain, b = Math.min(1, 1 + pan) * gain;
        for (int i = 0; i < n; i++) { double t = i / (double) Audio.RATE, e = Math.sin(Math.PI * i / n); e *= e; double v = (Math.sin((hz * t + p1) * 2 * Math.PI) + .5 * Math.sin((hz * 1.003 * t + p2) * 2 * Math.PI) + .22 * Math.sin((hz * 2.001 * t + p1) * 2 * Math.PI)) * e; int o = (start + i) % total; lr[o * 2] += (float) (v * a); lr[o * 2 + 1] += (float) (v * b); }
    }
    /** Adds any mono wave to a stereo track. */
    public static void mix(float[] lr, double at, double len, double gain, double pan, Wave w) { int start = (int) (at * Audio.RATE), n = (int) (len * Audio.RATE), total = lr.length / 2; double a = Math.min(1, 1 - pan) * gain, b = Math.min(1, 1 + pan) * gain; for (int i = 0; i < n; i++) { double v = w.at(i / (double) Audio.RATE); int o = (start + i) % total; lr[o * 2] += (float) (v * a); lr[o * 2 + 1] += (float) (v * b); } }
    /** Wraps a warm hall around a looping stereo track, then brings it to peak. */
    public static void hall(float[] lr, double amount, double peak) {
        int[] d = {1557, 1617, 1491, 1422, 1277, 1356, 1188, 1116}; int n = lr.length / 2;
        for (int ch = 0; ch < 2; ch++) { double[] wet = new double[n]; for (int c = 0; c < 8; c++) { int L = (d[c] + ch * 23) * 2; double[] line = new double[L]; double lp = 0; for (int i = 0; i < n * 2; i++) { int k = i % L, q = i % n; double v = line[k]; lp += (v - lp) * .35; line[k] = lr[q * 2 + ch] + lp * .86; if (i >= n) wet[q] += v; } } for (int i = 0; i < n; i++) lr[i * 2 + ch] += (float) (wet[i] * amount * .125); }
        float m = 1e-6f; for (float v : lr) m = Math.max(m, Math.abs(v)); for (int i = 0; i < lr.length; i++) lr[i] *= (float) (peak / m);
    }
}
