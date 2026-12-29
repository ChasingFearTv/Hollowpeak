package engine.audio;

import java.io.*;
import java.nio.*;

/**
 * Small sound files, about a fifth of plain samples, quick to unpack: the open "Quite OK Audio" method (qoaformat.org) in our own words.
 * A file is a list of frames of 5120 samples per channel; every frame can be unpacked on its own, so music is read piece by piece.
 */
public final class Qoa {
    public static final int SLICE = 20, SLICES = 256, FRAME = SLICE * SLICES; private static final int[] SCALE = {1, 7, 21, 45, 84, 138, 211, 304, 421, 562, 731, 928, 1157, 1419, 1715, 2048}; private static final int[][] DQ = new int[16][8];
    static { double[] q = {.75, -.75, 2.5, -2.5, 4.5, -4.5, 7, -7}; for (int s = 0; s < 16; s++) for (int i = 0; i < 8; i++) { double v = SCALE[s] * q[i]; DQ[s][i] = (int) (v < 0 ? Math.ceil(v - .5) : Math.floor(v + .5)); } }
    private static final int[] Q = {7, 7, 7, 5, 5, 3, 3, 1, 0, 0, 2, 2, 4, 4, 6, 6, 6};
    private final byte[] d; public final int channels, rate, samples; private Qoa(byte[] d) throws IOException { this.d = d; if (d.length < 16 || d[0] != 'q' || d[1] != 'o' || d[2] != 'a' || d[3] != 'f') throw new IOException("not a sound file of this kind"); ByteBuffer b = ByteBuffer.wrap(d); samples = b.getInt(4); int h = b.getInt(8); channels = h >>> 24; rate = h & 0xffffff; if (channels < 1 || channels > 2 || samples <= 0) throw new IOException("damaged sound file"); }
    /** Opens a packed sound; nothing is unpacked yet. */ public static Qoa open(byte[] file) throws IOException { return new Qoa(file); }
    public int frames() { return (samples + FRAME - 1) / FRAME; } /** Bytes of a full frame. */ private int size() { return 8 + channels * 16 + SLICES * 8 * channels; }
    /** Unpacks one frame, channels in turn, and returns how many samples per channel it held. */
    public int frame(int n, short[] out, int at) {
        ByteBuffer b = ByteBuffer.wrap(d); int p = 8 + n * size(), len = Math.min(FRAME, samples - n * FRAME); if (len <= 0 || p + 8 > d.length) return 0; p += 8; int[][] h = new int[channels][4], w = new int[channels][4]; for (int c = 0; c < channels; c++) { for (int i = 0; i < 4; i++) { h[c][i] = b.getShort(p); p += 2; } for (int i = 0; i < 4; i++) { w[c][i] = b.getShort(p); p += 2; } }
        for (int s = 0; s < len; s += SLICE) for (int c = 0; c < channels; c++) { long v = b.getLong(p); p += 8; int[] dq = DQ[(int) (v >>> 60)], hh = h[c], ww = w[c]; int e = Math.min(SLICE, len - s); for (int i = 0; i < e; i++) { int pr = hh[0] * ww[0] + hh[1] * ww[1] + hh[2] * ww[2] + hh[3] * ww[3] >> 13, r = dq[(int) (v >>> 57 - 3 * i) & 7], x = clamp(pr + r); out[at + (s + i) * channels + c] = (short) x; learn(hh, ww, x, r); } }
        return len;
    }
    public short[] all() { short[] o = new short[samples * channels]; for (int i = 0, n = frames(); i < n; i++) frame(i, o, i * FRAME * channels); return o; }
    private static int clamp(int v) { return v < -32768 ? -32768 : Math.min(v, 32767); }
    private static void learn(int[] h, int[] w, int x, int r) { int d = r >> 4; for (int i = 0; i < 4; i++) w[i] += h[i] < 0 ? -d : d; h[0] = h[1]; h[1] = h[2]; h[2] = h[3]; h[3] = x; }
    /** Packs samples, channels in turn. */
    public static byte[] pack(short[] s, int channels, int rate) {
        int n = s.length / channels; int fr = (n + FRAME - 1) / FRAME, size = 8; for (int f = 0; f < fr; f++) { int len = Math.min(FRAME, n - f * FRAME); size += 8 + 16 * channels + (len + SLICE - 1) / SLICE * 8 * channels; } ByteBuffer b = ByteBuffer.allocate(size); b.put((byte) 'q').put((byte) 'o').put((byte) 'a').put((byte) 'f').putInt(n); int[][] h = new int[channels][4], w = new int[channels][4]; int[] last = new int[channels]; for (int c = 0; c < channels; c++) { w[c][2] = -(1 << 13); w[c][3] = 1 << 14; }
        for (int f = 0; f < fr; f++) {
            int from = f * FRAME, len = Math.min(FRAME, n - from); b.putInt(channels << 24 | rate).putShort((short) len).putShort((short) (8 + 16 * channels + (len + SLICE - 1) / SLICE * 8 * channels)); for (int c = 0; c < channels; c++) { for (int i = 0; i < 4; i++) b.putShort((short) h[c][i]); for (int i = 0; i < 4; i++) { w[c][i] = (short) w[c][i]; b.putShort((short) w[c][i]); } }
            for (int o = 0; o < len; o += SLICE) for (int c = 0; c < channels; c++) {
                int e = Math.min(SLICE, len - o); long best = Long.MAX_VALUE, word = 0; int[] bh = null, bw = null; int bs = 0;
                for (int t = 0; t < 16; t++) { int sf = (t + last[c]) % 16; int[] hh = h[c].clone(), ww = w[c].clone(), dq = DQ[sf]; long err = 0, v = sf; int i = 0; for (; i < e; i++) { int x = s[(from + o + i) * channels + c], pr = hh[0] * ww[0] + hh[1] * ww[1] + hh[2] * ww[2] + hh[3] * ww[3] >> 13, res = x - pr; double k = (double) res / SCALE[sf]; int q = Q[(int) Math.max(-8, Math.min(8, Math.round(k))) + 8], r = dq[q], y = clamp(pr + r); long d = x - y; long wp = (long) ww[0] * ww[0] + (long) ww[1] * ww[1] + (long) ww[2] * ww[2] + (long) ww[3] * ww[3]; wp = (wp >> 18) - 0x8ff; if (wp < 0) wp = 0; err += d * d + wp * wp; if (err > best) break; learn(hh, ww, y, r); v = v << 3 | q; } if (i < e) continue; best = err; word = v << (SLICE - e) * 3; bh = hh; bw = ww; bs = sf; }
                b.putLong(word); h[c] = bh; w[c] = bw; last[c] = bs; } }
        return b.array();
    }
}
