import java.io.*;
import java.nio.*;
import java.nio.file.*;
import org.lwjgl.PointerBuffer;
import org.lwjgl.stb.*;
import org.lwjgl.system.*;

/** A recording in memory: one float array per channel at 44100 Hz. Reads Ogg Vorbis and WAV. */
final class Clip {
    float[][] c; static final int RATE = 44100;
    Clip(float[][] c) { this.c = c; } int n() { return c[0].length; } double sec() { return n() / (double) RATE; }
    static Clip read(Path p) throws IOException {
        byte[] b = Files.readAllBytes(p); if (b.length > 4 && b[0] == 'O' && b[1] == 'g') return ogg(b); if (b.length > 12 && b[0] == 'R' && b[1] == 'I') return wav(b); throw new IOException("unknown kind of file " + p);
    }
    private static Clip ogg(byte[] b) throws IOException {
        /* some files carry an index track beside the sound: only the pages of the Vorbis stream are kept */ ByteArrayOutputStream keep = new ByteArrayOutputStream(); int want = 0; boolean found = false; for (int at = 0; at + 27 < b.length; ) { if (b[at] != 'O' || b[at + 1] != 'g' || b[at + 2] != 'g' || b[at + 3] != 'S') { at++; continue; } int k = b[at + 26] & 255, len = 27 + k, ser = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN).getInt(at + 14); for (int i = 0; i < k && at + 27 + i < b.length; i++) len += b[at + 27 + i] & 255; len = Math.min(len, b.length - at); if (!found && at + 27 + k + 7 < b.length && b[at + 27 + k] == 1 && b[at + 28 + k] == 'v') { found = true; want = ser; } if (found && ser == want) keep.write(b, at, len); at += len; } if (!found) throw new IOException("no Vorbis in it"); b = keep.toByteArray();
        ByteBuffer m = MemoryUtil.memAlloc(b.length).put(b).flip(); try (MemoryStack s = MemoryStack.stackPush()) { IntBuffer ch = s.mallocInt(1), r = s.mallocInt(1); PointerBuffer out = s.mallocPointer(1); int n = STBVorbis.nstb_vorbis_decode_memory(MemoryUtil.memAddress(m), b.length, MemoryUtil.memAddress(ch), MemoryUtil.memAddress(r), MemoryUtil.memAddress(out)); if (n <= 0) throw new IOException("bad ogg"); ShortBuffer d = MemoryUtil.memShortBuffer(out.get(0), n * ch.get(0)); int k = ch.get(0); float[][] c = new float[k][n]; for (int i = 0; i < n; i++) for (int j = 0; j < k; j++) c[j][i] = d.get(i * k + j) / 32768f; org.lwjgl.system.libc.LibCStdlib.nfree(out.get(0)); return new Clip(c).rate(r.get(0)); } finally { MemoryUtil.memFree(m); }
    }
    private static Clip wav(byte[] b) throws IOException {
        ByteBuffer q = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN); int at = 12, fmt = 1, ch = 1, rate = RATE, bits = 16; while (at + 8 <= b.length) { int id = q.getInt(at), len = q.getInt(at + 4); at += 8; if (id == 0x20746d66) { fmt = q.getShort(at) & 0xffff; ch = q.getShort(at + 2); rate = q.getInt(at + 4); bits = q.getShort(at + 14); if (fmt == 0xfffe) fmt = q.getShort(at + 24) & 0xffff; } else if (id == 0x61746164) { if (len < 0 || at + len > b.length) len = b.length - at; int w = bits / 8, n = len / (w * ch); if (fmt != 1 && fmt != 3) throw new IOException("wav kind " + fmt); float[][] c = new float[ch][n]; for (int i = 0; i < n; i++) for (int j = 0; j < ch; j++) { int o = at + (i * ch + j) * w; c[j][i] = fmt == 3 ? w == 8 ? (float) q.getDouble(o) : q.getFloat(o) : w == 1 ? ((b[o] & 255) - 128) / 128f : w == 2 ? q.getShort(o) / 32768f : w == 3 ? ((b[o] & 255) | (b[o + 1] & 255) << 8 | b[o + 2] << 16) / 8388608f : q.getInt(o) / 2147483648f; } return new Clip(c).rate(rate); } at += len + (len & 1); if (len < 0) break; } throw new IOException("no data");
    }
    /** To 44100 Hz with a short windowed sinc. */
    Clip rate(int from) { if (from == RATE) return this; double k = from / (double) RATE, cut = Math.min(1, 1 / k); int n = (int) (n() / k), R = 16; float[][] o = new float[c.length][n]; for (int j = 0; j < c.length; j++) for (int i = 0; i < n; i++) { double x = i * k, s = 0, w = 0; int a = (int) Math.floor(x); int H = (int) Math.ceil(R / cut); for (int t = a - H + 1; t <= a + H; t++) { double d = (x - t) * cut; if (Math.abs(d) >= R) continue; double v = Math.abs(d) < 1e-9 ? 1 : Math.sin(Math.PI * d) / (Math.PI * d); v *= .5 + .5 * Math.cos(Math.PI * d / R); w += v; if (t >= 0 && t < n()) s += v * c[j][t]; } o[j][i] = (float) (s / w); } return new Clip(o); }
    Clip mono() { if (c.length == 1) return this; float[] m = new float[n()]; for (float[] q : c) for (int i = 0; i < m.length; i++) m[i] += q[i] / c.length; return new Clip(new float[][]{m}); }
}
