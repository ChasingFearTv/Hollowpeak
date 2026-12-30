package engine.gfx;
import static engine.gfx.Gl.*;
import java.nio.*; import java.util.*;

/** All static geometry, kept in a few large GPU buffers and drawn with GPU-generated commands. */
public final class Scene {
    static final int VIEWS = 6, LISTS = 5, OBJ = 112;
    /** First-fit allocator with merging of free neighbours. Sizes are in elements. */
    static final class Heap {
        int id; final int stride; long cap, used; final TreeMap<Long, Long> free = new TreeMap<>(); final String name;
        Heap(String n, long elems, int stride) { name = n; this.stride = stride; cap = Math.min(elems, 2040L * 1024 * 1024 / stride); id = Gpu.local(cap * stride); free.put(0L, cap); }
        long alloc(long n) { if (n == 0) return 0; for (var e : free.entrySet()) if (e.getValue() >= n) { long o = e.getKey(), s = e.getValue(); free.remove(o); if (s > n) free.put(o + n, s - n); used += n; return o; } return -1; }
        /** Makes room for n more elements by moving everything to a larger buffer. False when the limit is reached. */
        boolean grow(long n) { long most = 2040L * 1024 * 1024 / stride, c = Math.min(most, Math.max(cap + n, cap + cap / 2)); if (c < cap + n) return false; int b = Gpu.local(c * stride); if (b == 0 || glGetError() == GL_OUT_OF_MEMORY) return false; glCopyNamedBufferSubData(id, b, 0, 0, cap * stride); glDeleteBuffers(id); id = b; long o = cap, add = c - cap; cap = c; used += add; release(o, add); engine.core.Log.info(name + " memory grew to " + (c * stride >> 20) + " MB"); return true; }
        long take(long n) { long o = alloc(n); return o >= 0 || !grow(n) ? o : alloc(n); }
        void release(long o, long n) { if (n == 0) return; used -= n; var a = free.floorEntry(o); if (a != null && a.getKey() + a.getValue() == o) { free.remove(a.getKey()); o = a.getKey(); n += a.getValue(); } Long b = free.remove(o + n); if (b != null) n += b; free.put(o, n); }
    }
    static final class Obj { long v, i, g, l; int nv, ni, ng, nl, lod, glass, wet; double x, z; }
    final Heap verts, index, grass, leaves; final int max, objBuf, cmdBuf, cntBuf, visBuf, orderBuf; private long[] keys = new long[1024]; private int live; final Obj[] objs; final ArrayDeque<Integer> freeIds = new ArrayDeque<>(); public int high; public int count;
    private final ByteBuffer ring; private final int ringId; private final long ringSize; private long head, frameStart; private long budget; private final ArrayDeque<long[]> fences = new ArrayDeque<>(); private long tail; private final ByteBuffer tmp = ByteBuffer.allocateDirect(OBJ).order(ByteOrder.nativeOrder());
    public Scene(int maxObjects, long vertexCount, long indexCount, long tufts, long cards) {
        max = maxObjects; objs = new Obj[max]; verts = new Heap("vertices", vertexCount, 28); index = new Heap("indices", indexCount, 4); grass = new Heap("grass", tufts, 16); leaves = new Heap("leaves", cards, 20); objBuf = Gpu.local((long) max * OBJ); cmdBuf = Gpu.local((long) VIEWS * LISTS * max * 20); cntBuf = Gpu.local(256); visBuf = Gpu.local(max * 4L); orderBuf = Gpu.buffer(max * 4L); glClearNamedBufferData(visBuf, GL_R32UI, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null); glClearNamedBufferData(objBuf, GL_R32UI, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null);
        for (int i = max - 1; i >= 0; i--) freeIds.push(i); ringSize = (vertexCount < 12_000_000 ? 96L : 192L) << 20; ringId = glCreateBuffers(); int fl = GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT; glNamedBufferStorage(ringId, ringSize, fl); ring = glMapNamedBufferRange(ringId, 0, ringSize, fl);
        if (ring == null) throw new IllegalStateException("Graphics memory unavailable for world uploads. Try Safe Mode.");
        ring.order(ByteOrder.nativeOrder());
    }
    void dispose() {
        for (long[] fence : fences) glDeleteSync(fence[0]);
        fences.clear();
        glUnmapNamedBuffer(ringId);
        glDeleteBuffers(new int[]{verts.id,index.id,grass.id,leaves.id,objBuf,cmdBuf,cntBuf,visBuf,orderBuf,ringId});
    }
    /** Call once per frame before adding meshes. maxBytes limits how much is uploaded, which keeps frame times even. */
    public void beginFrame(long maxBytes) { budget = maxBytes; while (!fences.isEmpty()) { long[] f = fences.peek(); int r = glClientWaitSync(f[0], 0, 0); if (r == GL_TIMEOUT_EXPIRED) break; glDeleteSync(f[0]); tail = f[1]; fences.poll(); } }
    public void endFrame() { if (head != frameStart) { fences.add(new long[]{glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0), head}); frameStart = head; } }
    private long stage(long bytes) { bytes = bytes + 255 & ~255L; long h = head % ringSize; if (h + bytes > ringSize) head += ringSize - h; if (head + bytes - tail > ringSize) return -1; long o = head % ringSize; head += bytes; return o; }
    public static long bytes(MeshData m) { return 4L * (m.size(0) + m.size(1) + m.size(2) + m.size(3)); }
    /** Uploads a mesh. Returns its handle, or -1 when this frame's budget is spent (try again next frame). */
    public int add(MeshData m, int ox, int oy, int oz, float scaleXZ, int lod) { return budget <= 0 ? -1 : force(m, ox, oy, oz, scaleXZ, lod); }
    /** The same for a second part that has to appear in the same frame as the first one, whatever is left of the budget. */
    public int force(MeshData m, int ox, int oy, int oz, float scaleXZ, int lod) {
        long b = bytes(m); if (freeIds.isEmpty()) return -1; long h0 = head, at = b == 0 ? 0 : stage(b); if (at < 0) { head = h0; return -1; } Obj o = new Obj(); o.nv = m.nv; o.glass = m.glass; o.wet = m.wetGlass; o.ni = m.size(1); o.ng = m.ng; o.nl = m.nl; o.v = verts.take(o.nv); o.i = index.take(o.ni); o.g = grass.take(o.ng); o.l = leaves.take(o.nl);
        if (o.v < 0 || o.i < 0 || o.g < 0 || o.l < 0) { if (o.v >= 0) verts.release(o.v, o.nv); if (o.i >= 0) index.release(o.i, o.ni); if (o.g >= 0) grass.release(o.g, o.ng); if (o.l >= 0) leaves.release(o.l, o.nl); if (!full) { full = true; engine.core.Log.error("geometry memory is full: " + usage(), null); } return -1; }
        budget -= b; long p = at; p = put(m, 0, p, verts, o.v); p = put(m, 1, p, index, o.i); p = put(m, 2, p, grass, o.g); put(m, 3, p, leaves, o.l); int id = freeIds.pop(); objs[id] = o; high = Math.max(high, id + 1); count++;
        float ext = lod == 0 ? 33.5f : lod == 1 ? 262 : lod == 2 ? 1030 : 4110; o.lod = lod; o.x = ox + ext / 2; o.z = oz + ext / 2;
        describe(id, o, m, ox, oy, oz, scaleXZ);
        return id;
    }
    /** Writes the GPU's record of an object, see Obj in common.glsl. */
    private void describe(int id, Obj o, MeshData m, int ox, int oy, int oz, float scaleXZ) {
        float ext = o.lod == 0 ? 33.5f : o.lod == 1 ? 262 : o.lod == 2 ? 1030 : 4110, e0 = o.lod == 0 ? -1.5f : -6;
        tmp.clear(); tmp.putInt(ox).putInt(oy).putInt(oz).putInt(o.lod); tmp.putFloat(1 / scaleXZ).putFloat(1f / MeshWriter.YS).putFloat(1 / scaleXZ).putFloat(1);
        tmp.putFloat(e0).putFloat(m.y0 - .5f).putFloat(e0).putFloat(0); tmp.putFloat(ext).putFloat(m.y1 + .5f).putFloat(ext).putFloat(0);
        tmp.putInt((int) o.v).putInt((int) o.i).putInt(m.nSolid).putInt(m.nCut).putInt(m.nWater).putInt((int) o.g).putInt(o.ng).putInt((int) o.l).putInt(o.nl).putInt(m.dark ? 1 : 0).putInt(0).putInt(0);
        tmp.flip(); int[] ob = new int[OBJ / 4]; tmp.asIntBuffer().get(ob); Gpu.put(objBuf, (long) id * OBJ, ob); glClearNamedBufferSubData(visBuf, GL_R32UI, id * 4L, 4, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null);
    }
    private boolean full;
    private long put(MeshData m, int k, long at, Heap h, long o) { int n = m.size(k); if (n == 0) return at; var b = ring.asIntBuffer(); if (m.raw != null) b.put((int) (at / 4), m.raw[k], 0, n); else b.put((int) (at / 4), k == 0 ? m.v : k == 1 ? m.i : k == 2 ? m.g : m.l); glCopyNamedBufferSubData(ringId, h.id, at, o * h.stride, n * 4L); return at + n * 4L; }
    public void remove(int id) {
        Obj o = objs[id]; if (o == null) return;
        verts.release(o.v, o.nv); index.release(o.i, o.ni); grass.release(o.g, o.ng); leaves.release(o.l, o.nl);
        forget(id); count--; full = false;
    }
    private void forget(int id) { objs[id] = null; freeIds.push(id); glClearNamedBufferSubData(objBuf, GL_R32UI, (long) id * OBJ, OBJ, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null); }
    public String usage() { StringBuilder s = new StringBuilder(); for (Heap h : new Heap[]{verts, index, grass, leaves}) s.append(String.format("%s %d/%d MB  ", h.name, h.used * h.stride >> 20, h.cap * h.stride >> 20)); return s.toString(); }

    void bind() { glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 1, objBuf); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 2, verts.id); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 4, cmdBuf); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 5, cntBuf); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 8, visBuf); glBindBuffer(GL_DRAW_INDIRECT_BUFFER, cmdBuf); glBindBuffer(GL_PARAMETER_BUFFER, cntBuf); }
    /** Is there glass close enough to be drawn as such, and does any of it stand in water? */ boolean glass, wetGlass; private static final long GLASS = 420;
    /** Lists all objects from near to far, so that what is close hides the rest before it is shaded. Finer rings come before coarser ones. */
    void order(double cx, double cz) {
        int n = 0; glass = wetGlass = false;
        if (keys.length < high) keys = new long[Math.max(high, keys.length * 2)];
        for (int id = 0; id < high; id++) {
            Obj o = objs[id]; if (o == null) continue;
            long d = (long) (Math.hypot(o.x - cx, o.z - cz) * 16);
            if (o.glass > 0 && d < GLASS * 16) { glass = true; wetGlass |= o.wet > 0; }
            keys[n++] = (long) o.lod << 60 | Math.min(d, 0xffffffffL) << 24 | id;
        }
        Arrays.sort(keys, 0, n); int[] ids = new int[Math.max(1, n)];
        for (int i = 0; i < n; i++) ids[i] = (int) (keys[i] & 0xffffff);
        /* written every frame: making a new buffer for it would let the processor wait for the driver */ live = n; glNamedBufferSubData(orderBuf, 0, ids);
    }
    void clearCounts() { glClearNamedBufferData(cntBuf, GL_R32UI, GL_RED_INTEGER, GL_UNSIGNED_INT, (ByteBuffer) null); }
    void cull(Gpu.Prog p, int view, double shadowDist) { p.use().i("uView", view).i("uCount", live).i("uMax", max).f("uShadowDist", shadowDist); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 14, orderBuf); glDispatchCompute((live + 63) / 64, 1, 1); }
    void drawIndexed(int view, int list) { int l = view * LISTS + list; glMultiDrawElementsIndirectCount(GL_TRIANGLES, GL_UNSIGNED_INT, (long) l * max * 20, l * 4L, high, 20); }
    void drawPieces(int view, int list) { int l = view * LISTS + list; glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 3, list == 3 ? grass.id : leaves.id); glMultiDrawArraysIndirectCount(GL_TRIANGLES, (long) l * max * 20, l * 4L, high, 20); }
}
