package engine.gfx;
import static engine.gfx.Gl.*;
import java.nio.*; import java.util.*;

/** The 256 x 512 x 256 voxel window the ray tracer reads. It wraps, so moving only uploads the chunks that enter it. Chunks are 32 x 512 x 32 with y fastest, then x, then z. */
public final class Voxels {
    public static final int CS = 32, H = 512, N = 8; final int vox, den, lit, brick, pal, cells, lights; private final long[] slot = new long[N * N]; private final Gpu.Prog brickP; private final int[] cellData = new int[32 * 64 * 32 * 16]; private int lightCount; private int lx = 1 << 30, lz; private boolean lightsDirty = true;
    /** Point lights by chunk key: x, y, z, rgb | level << 24 repeated. */
    private final HashMap<Long, int[]> src = new HashMap<>();
    public Voxels() {
        vox = Gpu.tex3(GL_TEXTURE_3D, GL_R16UI, H, 256, 256, 1, GL_NEAREST, GL_REPEAT); den = Gpu.tex3(GL_TEXTURE_3D, GL_R8_SNORM, H, 256, 256, 1, GL_LINEAR, GL_REPEAT); lit = Gpu.tex3(GL_TEXTURE_3D, GL_RGBA4, H, 256, 256, 1, GL_LINEAR, GL_REPEAT); brick = Gpu.tex3(GL_TEXTURE_3D, GL_R8UI, H / 4, 64, 64, 1, GL_NEAREST, GL_REPEAT);
        glTextureParameteri(den, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE); glTextureParameteri(lit, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE); glClearTexImage(vox, 0, GL_RED_INTEGER, GL_UNSIGNED_SHORT, (ByteBuffer) null); glClearTexImage(den, 0, GL_RED, GL_BYTE, ByteBuffer.allocateDirect(4).put(0, (byte) -127)); glClearTexImage(lit, 0, GL_RGBA, GL_UNSIGNED_SHORT_4_4_4_4, ByteBuffer.allocateDirect(4).order(ByteOrder.nativeOrder()).putShort(0, (short) 0xf00f)); glClearTexImage(brick, 0, GL_RED_INTEGER, GL_UNSIGNED_BYTE, (ByteBuffer) null);
        pal = Gpu.buffer(3072); cells = Gpu.local(cellData.length * 4L); glClearNamedBufferData(cells, GL_R32UI, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null); lights = Gpu.local(16 * 8192); Arrays.fill(slot, Long.MIN_VALUE); brickP = Gpu.prog("", "brick.comp");
    }
    /** Two ints per voxel id, then for every library material (see pid in trace.glsl): rgb | type << 24, then emitted rgb | level << 24 (see trace.glsl). */
    public void palette(int[] p) { glNamedBufferSubData(pal, 0, p); }
    static int at(int cx, int cz) { return (cx & N - 1) + (cz & N - 1) * N; }
    public boolean has(int cx, int cz) { return slot[at(cx, cz)] == ((long) cx << 32 | cz & 0xffffffffL); }
    public void forget(int cx, int cz) { if (has(cx, cz)) slot[at(cx, cz)] = Long.MIN_VALUE; }
    /** Blocks, density of the smooth ground (null when the ground is made of blocks as well) and light of one chunk. */
    public void upload(int cx, int cz, short[] T, byte[] D, short[] L) {
        slot[at(cx, cz)] = (long) cx << 32 | cz & 0xffffffffL; int x = (cx & N - 1) * CS, z = (cz & N - 1) * CS; glPixelStorei(GL_UNPACK_ALIGNMENT, 1); glTextureSubImage3D(vox, 0, 0, x, z, H, CS, CS, GL_RED_INTEGER, GL_UNSIGNED_SHORT, T); if (D != null) { if (db == null) db = ByteBuffer.allocateDirect(D.length); db.clear(); db.put(D).flip(); glTextureSubImage3D(den, 0, 0, x, z, H, CS, CS, GL_RED, GL_BYTE, db); bare = false; } else if (!bare) { bare = true; glClearTexImage(den, 0, GL_RED, GL_BYTE, ByteBuffer.allocateDirect(4).put(0, (byte) -127)); } if (L != null) glTextureSubImage3D(lit, 0, 0, x, z, H, CS, CS, GL_RGBA, GL_UNSIGNED_SHORT_4_4_4_4, L); glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
        glMemoryBarrier(GL_TEXTURE_UPDATE_BARRIER_BIT | GL_TEXTURE_FETCH_BARRIER_BIT); glBindTextureUnit(13, vox); glBindTextureUnit(14, den); glBindImageTexture(0, brick, 0, true, 0, GL_WRITE_ONLY, GL_R8UI); brickP.use(); glUniform2i(brickP.at("uAt"), x / 4 - 1, z / 4 - 1); glDispatchCompute(H / 32, 3, 3); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT);
    }
    /** The same from memory outside Java. */
    public void upload(int cx, int cz, ByteBuffer T, ByteBuffer D, ByteBuffer L) {
        slot[at(cx, cz)] = (long) cx << 32 | cz & 0xffffffffL; int x = (cx & N - 1) * CS, z = (cz & N - 1) * CS; glPixelStorei(GL_UNPACK_ALIGNMENT, 1); glTextureSubImage3D(vox, 0, 0, x, z, H, CS, CS, GL_RED_INTEGER, GL_UNSIGNED_SHORT, T); if (D != null) { glTextureSubImage3D(den, 0, 0, x, z, H, CS, CS, GL_RED, GL_BYTE, D); bare = false; } else if (!bare) { bare = true; glClearTexImage(den, 0, GL_RED, GL_BYTE, ByteBuffer.allocateDirect(4).put(0, (byte) -127)); } if (L != null) glTextureSubImage3D(lit, 0, 0, x, z, H, CS, CS, GL_RGBA, GL_UNSIGNED_SHORT_4_4_4_4, L); glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
        glMemoryBarrier(GL_TEXTURE_UPDATE_BARRIER_BIT | GL_TEXTURE_FETCH_BARRIER_BIT); glBindTextureUnit(13, vox); glBindTextureUnit(14, den); glBindImageTexture(0, brick, 0, true, 0, GL_WRITE_ONLY, GL_R8UI); brickP.use(); glUniform2i(brickP.at("uAt"), x / 4 - 1, z / 4 - 1); glDispatchCompute(H / 32, 3, 3); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT);
    }
    private ByteBuffer db; /** No density in the texture. */ private boolean bare = true;
    public void light(int cx, int cz, short[] L) { if (!has(cx, cz)) return; glPixelStorei(GL_UNPACK_ALIGNMENT, 1); glTextureSubImage3D(lit, 0, 0, (cx & N - 1) * CS, (cz & N - 1) * CS, H, CS, CS, GL_RGBA, GL_UNSIGNED_SHORT_4_4_4_4, L); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); }
    public void light(int cx, int cz, ByteBuffer L) { if (!has(cx, cz)) return; glPixelStorei(GL_UNPACK_ALIGNMENT, 1); glTextureSubImage3D(lit, 0, 0, (cx & N - 1) * CS, (cz & N - 1) * CS, H, CS, CS, GL_RGBA, GL_UNSIGNED_SHORT_4_4_4_4, L); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); }
    public void setLights(int cx, int cz, int[] l) { long k = (long) cx << 32 | cz & 0xffffffffL; int[] o = l.length == 0 ? src.remove(k) : src.put(k, l); if (l.length > 0 || o != null) lightsDirty = true; }
    public void dropLights(int cx, int cz) { if (src.remove((long) cx << 32 | cz & 0xffffffffL) != null) lightsDirty = true; }
    void update(int camX, int camZ) {
        int cx = camX >> 4, cz = camZ >> 4; if (!lightsDirty && cx == lx && cz == lz) return; lightsDirty = false; lx = cx; lz = cz; Arrays.fill(cellData, 0); ArrayList<int[]> all = new ArrayList<>(); for (int[] a : src.values()) for (int i = 0; i < a.length; i += 4) { int dx = a[i] - camX, dz = a[i + 2] - camZ; if (Math.abs(dx) < 118 && Math.abs(dz) < 118) all.add(new int[]{dx * dx + dz * dz, a[i], a[i + 1], a[i + 2], a[i + 3]}); }
        all.sort(Comparator.comparingInt(q -> q[0])); int n = Math.min(all.size(), 8192); int[] out = new int[n * 4]; for (int k = 0; k < n; k++) { int[] q = all.get(k); System.arraycopy(q, 1, out, k * 4, 4); int r = Math.min(15, q[4] >>> 24); for (int z = q[3] - r >> 3; z <= q[3] + r >> 3; z++) for (int y = Math.max(0, q[2] - r >> 3); y <= Math.min(63, q[2] + r >> 3); y++) for (int x = q[1] - r >> 3; x <= q[1] + r >> 3; x++) { int c = ((x & 31) + 32 * (y + 64 * (z & 31))) * 16; if (cellData[c] < 15) cellData[c + ++cellData[c]] = k; } }
        Gpu.put(lights, 0, out); rows(); lightCount = n;
    }
    private static final int ROW = 512; private final int[] shown = new int[32 * 64 * 32 * 16]; private int[] pack = new int[ROW * 256];
    /** Sends only the rows of the light grid that changed; most of it is always empty. */
    private void rows() {
        int n = shown.length / ROW, m = 0; int[] at = new int[n]; for (int r = 0; r < n; r++) if (Arrays.mismatch(cellData, r * ROW, r * ROW + ROW, shown, r * ROW, r * ROW + ROW) >= 0) { if ((m + 1) * ROW > pack.length) pack = Arrays.copyOf(pack, pack.length * 2); System.arraycopy(cellData, r * ROW, pack, m * ROW, ROW); System.arraycopy(cellData, r * ROW, shown, r * ROW, ROW); at[m++] = r; }
        if (m == 0) return; int t = glCreateBuffers(); glNamedBufferStorage(t, java.util.Arrays.copyOf(pack, m * ROW), 0); for (int i = 0; i < m; ) { int e = i + 1; while (e < m && at[e] == at[e - 1] + 1) e++; glCopyNamedBufferSubData(t, cells, i * ROW * 4L, at[i] * ROW * 4L, (e - i) * ROW * 4L); i = e; } glDeleteBuffers(t);
    }
    public int lightCount() { return lightCount; }
    void bind() { glBindTextureUnit(13, vox); glBindTextureUnit(14, den); glBindTextureUnit(15, brick); glBindTextureUnit(23, lit); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 9, pal); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 6, cells); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 7, lights); }
}
