package engine.gfx;
import static engine.gfx.Vk.*;
import java.lang.foreign.MemorySegment; import java.nio.*; import org.lwjgl.opengl.GL46C;

/**
 * Every drawing call of the engine goes through here, under its OpenGL name. OpenGL is the default; -Dengine.backend=vulkan sends the calls to
 * the Rust library instead. Files that draw import this class in place of GL46C, so both renderers run the same passes, shaders and game.
 * A function that is missing here would reach OpenGL without a context: GlCheck finds those.
 */
public class Gl extends GL46C {
    private Gl() { }
    /** Which renderer runs. Fixed at start, so the choice costs nothing while playing. */ public static final boolean VULKAN = "vulkan".equalsIgnoreCase(System.getProperty("engine.backend", "opengl"));
    private static int align = 4, error, used, queries; private static float far = 1; private static final float[] back = new float[4], few = new float[4]; private static final int[] one = new int[2];
    private static void ints(int p, int l, int[] v, int n) { if (l >= 0) try { UNIFORM.invokeExact(p, l, n * 4, MemorySegment.ofArray(v)); } catch (Throwable t) { throw bad(t); } }
    private static void floats(int p, int l, float[] v, int n) { if (l >= 0) try { UNIFORM.invokeExact(p, l, n * 4, MemorySegment.ofArray(v)); } catch (Throwable t) { throw bad(t); } }
    private static void store(int b, long bytes, MemorySegment v, boolean host) { try { if ((int) BUFFER_STORAGE.invokeExact(b, bytes, v, host ? 1 : 0) == 0) error = GL_OUT_OF_MEMORY; } catch (Throwable t) { throw bad(t); } }
    private static void put(int b, long at, MemorySegment v) { try { BUFFER_PUT.invokeExact(b, at, v.byteSize(), v); } catch (Throwable t) { throw bad(t); } }
    private static void put(int x, int level, int a, int b, int c, int w, int h, int d, int format, int type, MemorySegment v) { try { TEXTURE_PUT.invokeExact(x, level, a, b, c, w, h, d, format, type, align, v); } catch (Throwable t) { throw bad(t); } }
    /** Starts Vulkan in a window without an OpenGL context. */ public static void start(long hwnd, int w, int h, boolean hidden) { Vk.start(hwnd, w, h); if (hidden) try { HIDE.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static void swap() { try { SWAP.invokeExact(); } catch (Throwable t) { throw bad(t); } } public static void vsync(boolean on) { try { VSYNC.invokeExact(on ? 1 : 0); } catch (Throwable t) { throw bad(t); } } public static void stop() { try { STOP.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    /** What the processor waited for since the start, for tests: milliseconds and counts. */ public static double[] spent() { double[] v = new double[9]; try { for (int i = 0; i < 9; i++) v[i] = (long) NUMBER.invokeExact(i + 3) / (i < 5 ? 1e6 : 1); } catch (Throwable t) { throw bad(t); } return v; }
    static int program(String defs, String[] files) { return Vk.program(defs, files); }

    // ---- state
    public static void glEnable(int c) { if (!VULKAN) { GL46C.glEnable(c); return; } try { ENABLE.invokeExact(c, 1); } catch (Throwable t) { throw bad(t); } }
    public static void glDisable(int c) { if (!VULKAN) { GL46C.glDisable(c); return; } try { ENABLE.invokeExact(c, 0); } catch (Throwable t) { throw bad(t); } }
    public static void glDepthFunc(int f) { if (!VULKAN) { GL46C.glDepthFunc(f); return; } try { DEPTH.invokeExact(f, -1); } catch (Throwable t) { throw bad(t); } }
    public static void glDepthMask(boolean on) { if (!VULKAN) { GL46C.glDepthMask(on); return; } try { DEPTH.invokeExact(0, on ? 1 : 0); } catch (Throwable t) { throw bad(t); } }
    public static void glPolygonOffset(float slope, float units) { if (!VULKAN) { GL46C.glPolygonOffset(slope, units); return; } try { OFFSET.invokeExact(slope, units); } catch (Throwable t) { throw bad(t); } }
    public static void glBlendFunc(int a, int b) { if (!VULKAN) { GL46C.glBlendFunc(a, b); return; } try { BLEND.invokeExact(a, b, a, b); } catch (Throwable t) { throw bad(t); } }
    public static void glBlendFuncSeparate(int a, int b, int c, int d) { if (!VULKAN) { GL46C.glBlendFuncSeparate(a, b, c, d); return; } try { BLEND.invokeExact(a, b, c, d); } catch (Throwable t) { throw bad(t); } }
    public static void glViewport(int x, int y, int w, int h) { if (!VULKAN) { GL46C.glViewport(x, y, w, h); return; } try { VIEWPORT.invokeExact(x, y, w, h); } catch (Throwable t) { throw bad(t); } }
    public static void glClipControl(int origin, int depth) { if (!VULKAN) { GL46C.glClipControl(origin, depth); return; } /* Vulkan always counts depth from 0 to 1 */ }
    public static void glPixelStorei(int name, int v) { if (!VULKAN) { GL46C.glPixelStorei(name, v); return; } if (name == GL_UNPACK_ALIGNMENT) align = v; }
    public static void glMemoryBarrier(int bits) { if (!VULKAN) { GL46C.glMemoryBarrier(bits); return; } try { BARRIER.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static void glFinish() { if (!VULKAN) { GL46C.glFinish(); return; } try { FINISH.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static int glGetError() { if (!VULKAN) return GL46C.glGetError(); int e = error; error = 0; return e; }
    public static String glGetString(int name) { if (!VULKAN) return GL46C.glGetString(name); return about(name == GL_RENDERER ? 0 : name == GL_VERSION ? 1 : 2); }
    public static int glGetInteger(int name) { if (!VULKAN) return GL46C.glGetInteger(name); try { return (int) (long) NUMBER.invokeExact(name == GL_SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT ? 1 : 0); } catch (Throwable t) { throw bad(t); } }
    public static int glCreateVertexArrays() { if (!VULKAN) return GL46C.glCreateVertexArrays(); return 1; }
    public static void glBindVertexArray(int a) { if (!VULKAN) { GL46C.glBindVertexArray(a); return; } /* only the index buffer below matters */ }
    public static void glVertexArrayElementBuffer(int a, int b) { if (!VULKAN) { GL46C.glVertexArrayElementBuffer(a, b); return; } try { BIND_BUFFER.invokeExact(GL_ELEMENT_ARRAY_BUFFER, 0, b, 0L, -1L); } catch (Throwable t) { throw bad(t); } }

    public static int glGetIntegeri(int name, int i) { if (!VULKAN) return GL46C.glGetIntegeri(name, i); try { return (int) UNIT.invokeExact(i); } catch (Throwable t) { throw bad(t); } }
    public static int glGetTextureLevelParameteri(int x, int level, int name) { if (!VULKAN) return GL46C.glGetTextureLevelParameteri(x, level, name); try { return Math.max(1, (int) TEXTURE_SIZE.invokeExact(x, name == GL_TEXTURE_WIDTH ? 0 : 1) >> level); } catch (Throwable t) { throw bad(t); } }
    public static void glFlush() { if (!VULKAN) { GL46C.glFlush(); return; } try { int done = (int) WAIT.invokeExact((long) FENCE.invokeExact(), 1, 0L); } catch (Throwable t) { throw bad(t); } }
    // ---- programs
    public static void glUseProgram(int p) { if (!VULKAN) { GL46C.glUseProgram(p); return; } try { used = p; USE.invokeExact(p); } catch (Throwable t) { throw bad(t); } }
    public static int glGetUniformLocation(int p, CharSequence n) { if (!VULKAN) return GL46C.glGetUniformLocation(p, n); return at(p, n.toString()); }
    public static void glProgramUniform1i(int p, int l, int v) { if (!VULKAN) { GL46C.glProgramUniform1i(p, l, v); return; } one[0] = v; ints(p, l, one, 1); }
    public static void glUniform2i(int l, int a, int b) { if (!VULKAN) { GL46C.glUniform2i(l, a, b); return; } one[0] = a; one[1] = b; ints(used, l, one, 2); }
    public static void glProgramUniform1f(int p, int l, float a) { if (!VULKAN) { GL46C.glProgramUniform1f(p, l, a); return; } few[0] = a; floats(p, l, few, 1); }
    public static void glProgramUniform2f(int p, int l, float a, float b) { if (!VULKAN) { GL46C.glProgramUniform2f(p, l, a, b); return; } few[0] = a; few[1] = b; floats(p, l, few, 2); }
    public static void glProgramUniform3f(int p, int l, float a, float b, float c) { if (!VULKAN) { GL46C.glProgramUniform3f(p, l, a, b, c); return; } few[0] = a; few[1] = b; few[2] = c; floats(p, l, few, 3); }
    public static void glProgramUniform4f(int p, int l, float a, float b, float c, float d) { if (!VULKAN) { GL46C.glProgramUniform4f(p, l, a, b, c, d); return; } few[0] = a; few[1] = b; few[2] = c; few[3] = d; floats(p, l, few, 4); }
    public static void glProgramUniform4fv(int p, int l, float[] v) { if (!VULKAN) { GL46C.glProgramUniform4fv(p, l, v); return; } floats(p, l, v, v.length); }

    // ---- buffers
    public static int glCreateBuffers() { if (!VULKAN) return GL46C.glCreateBuffers(); try { return (int) BUFFER.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static void glNamedBufferStorage(int b, long bytes, int flags) { if (!VULKAN) { GL46C.glNamedBufferStorage(b, bytes, flags); return; } store(b, bytes, NONE, (flags & GL_MAP_PERSISTENT_BIT) != 0); }
    public static void glNamedBufferStorage(int b, int[] v, int flags) { if (!VULKAN) { GL46C.glNamedBufferStorage(b, v, flags); return; } store(b, v.length * 4L, MemorySegment.ofArray(v), true); }
    public static ByteBuffer glMapNamedBufferRange(int b, long at, long bytes, int flags) { if (!VULKAN) return GL46C.glMapNamedBufferRange(b, at, bytes, flags); try { long p = (long) BUFFER_MAP.invokeExact(b); return p == 0 ? null : org.lwjgl.system.MemoryUtil.memByteBuffer(p + at, (int) bytes); } catch (Throwable t) { throw bad(t); } }
    public static boolean glUnmapNamedBuffer(int b) { if (!VULKAN) return GL46C.glUnmapNamedBuffer(b); return true; }
    public static void glNamedBufferSubData(int b, long at, ByteBuffer v) { if (!VULKAN) { GL46C.glNamedBufferSubData(b, at, v); return; } put(b, at, of(v)); }
    public static void glNamedBufferSubData(int b, long at, int[] v) { if (!VULKAN) { GL46C.glNamedBufferSubData(b, at, v); return; } put(b, at, MemorySegment.ofArray(v)); }
    public static void glCopyNamedBufferSubData(int a, int b, long from, long to, long bytes) { if (!VULKAN) { GL46C.glCopyNamedBufferSubData(a, b, from, to, bytes); return; } try { BUFFER_COPY.invokeExact(a, b, from, to, bytes); } catch (Throwable t) { throw bad(t); } }
    public static void glClearNamedBufferData(int b, int f, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glClearNamedBufferData(b, f, format, type, v); return; } if (v != null) throw new UnsupportedOperationException(); try { BUFFER_CLEAR.invokeExact(b, 0L, -1L); } catch (Throwable t) { throw bad(t); } }
    public static void glClearNamedBufferSubData(int b, int f, long at, long bytes, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glClearNamedBufferSubData(b, f, at, bytes, format, type, v); return; } if (v != null) throw new UnsupportedOperationException(); try { BUFFER_CLEAR.invokeExact(b, at, bytes); } catch (Throwable t) { throw bad(t); } }
    public static void glDeleteBuffers(int b) { if (!VULKAN) { GL46C.glDeleteBuffers(b); return; } try { BUFFER_DELETE.invokeExact(b); } catch (Throwable t) { throw bad(t); } }
    public static void glDeleteBuffers(int[] a) { if (!VULKAN) { GL46C.glDeleteBuffers(a); return; } for (int b : a) glDeleteBuffers(b); }
    public static void glBindBuffer(int target, int b) { if (!VULKAN) { GL46C.glBindBuffer(target, b); return; } try { BIND_BUFFER.invokeExact(target, 0, b, 0L, -1L); } catch (Throwable t) { throw bad(t); } }
    public static void glBindBufferBase(int target, int slot, int b) { if (!VULKAN) { GL46C.glBindBufferBase(target, slot, b); return; } try { BIND_BUFFER.invokeExact(target, slot, b, 0L, -1L); } catch (Throwable t) { throw bad(t); } }
    public static void glBindBufferRange(int target, int slot, int b, long at, long bytes) { if (!VULKAN) { GL46C.glBindBufferRange(target, slot, b, at, bytes); return; } try { BIND_BUFFER.invokeExact(target, slot, b, at, bytes); } catch (Throwable t) { throw bad(t); } }

    // ---- pictures
    public static int glCreateTextures(int target) { if (!VULKAN) return GL46C.glCreateTextures(target); try { return (int) TEXTURE.invokeExact(target); } catch (Throwable t) { throw bad(t); } }
    public static void glTextureStorage2D(int x, int levels, int f, int w, int h) { if (!VULKAN) { GL46C.glTextureStorage2D(x, levels, f, w, h); return; } try { TEXTURE_STORAGE.invokeExact(x, f, w, h, 1, levels, 1); } catch (Throwable t) { throw bad(t); } }
    public static void glTextureStorage3D(int x, int levels, int f, int w, int h, int d) { if (!VULKAN) { GL46C.glTextureStorage3D(x, levels, f, w, h, d); return; } try { TEXTURE_STORAGE.invokeExact(x, f, w, h, d, levels, 1); } catch (Throwable t) { throw bad(t); } }
    public static void glTextureParameteri(int x, int name, int v) { if (!VULKAN) { GL46C.glTextureParameteri(x, name, v); return; } try { TEXTURE_PARAM.invokeExact(x, name, (float) v); } catch (Throwable t) { throw bad(t); } }
    public static void glTextureParameterf(int x, int name, float v) { if (!VULKAN) { GL46C.glTextureParameterf(x, name, v); return; } try { TEXTURE_PARAM.invokeExact(x, name, v); } catch (Throwable t) { throw bad(t); } }
    public static void glTextureSubImage2D(int x, int level, int a, int b, int w, int h, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glTextureSubImage2D(x, level, a, b, w, h, format, type, v); return; } put(x, level, a, b, 0, w, h, 1, format, type, of(v)); }
    public static void glTextureSubImage2D(int x, int level, int a, int b, int w, int h, int format, int type, FloatBuffer v) { if (!VULKAN) { GL46C.glTextureSubImage2D(x, level, a, b, w, h, format, type, v); return; } put(x, level, a, b, 0, w, h, 1, format, type, MemorySegment.ofBuffer(v)); }
    public static void glTextureSubImage2D(int x, int level, int a, int b, int w, int h, int format, int type, int[] v) { if (!VULKAN) { GL46C.glTextureSubImage2D(x, level, a, b, w, h, format, type, v); return; } put(x, level, a, b, 0, w, h, 1, format, type, MemorySegment.ofArray(v)); }
    public static void glTextureSubImage3D(int x, int level, int a, int b, int c, int w, int h, int d, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glTextureSubImage3D(x, level, a, b, c, w, h, d, format, type, v); return; } put(x, level, a, b, c, w, h, d, format, type, of(v)); }
    public static void glTextureSubImage3D(int x, int level, int a, int b, int c, int w, int h, int d, int format, int type, short[] v) { if (!VULKAN) { GL46C.glTextureSubImage3D(x, level, a, b, c, w, h, d, format, type, v); return; } put(x, level, a, b, c, w, h, d, format, type, MemorySegment.ofArray(v)); }
    public static void glTextureSubImage3D(int x, int level, int a, int b, int c, int w, int h, int d, int format, int type, int[] v) { if (!VULKAN) { GL46C.glTextureSubImage3D(x, level, a, b, c, w, h, d, format, type, v); return; } put(x, level, a, b, c, w, h, d, format, type, MemorySegment.ofArray(v)); }
    public static void glClearTexImage(int x, int level, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glClearTexImage(x, level, format, type, v); return; } try { TEXTURE_CLEAR.invokeExact(x, level, format, type, of(v)); } catch (Throwable t) { throw bad(t); } }
    public static void glClearTexImage(int x, int level, int format, int type, float[] v) { if (!VULKAN) { GL46C.glClearTexImage(x, level, format, type, v); return; } try { TEXTURE_CLEAR.invokeExact(x, level, format, type, MemorySegment.ofArray(v)); } catch (Throwable t) { throw bad(t); } }
    public static void glGenerateTextureMipmap(int x) { if (!VULKAN) { GL46C.glGenerateTextureMipmap(x); return; } try { TEXTURE_MIPS.invokeExact(x); } catch (Throwable t) { throw bad(t); } }
    public static void glCopyImageSubData(int a, int ta, int la, int xa, int ya, int za, int b, int tb, int lb, int xb, int yb, int zb, int w, int h, int d) { if (!VULKAN) { GL46C.glCopyImageSubData(a, ta, la, xa, ya, za, b, tb, lb, xb, yb, zb, w, h, d); return; } try { TEXTURE_COPY.invokeExact(a, b, w, h); } catch (Throwable t) { throw bad(t); } }
    public static void glGetTextureImage(int x, int level, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glGetTextureImage(x, level, format, type, v); return; } try { TEXTURE_READ.invokeExact(x, of(v)); } catch (Throwable t) { throw bad(t); } }
    public static void glReadPixels(int x, int y, int w, int h, int format, int type, ByteBuffer v) { if (!VULKAN) { GL46C.glReadPixels(x, y, w, h, format, type, v); return; } try { TEXTURE_READ.invokeExact(0, of(v)); } catch (Throwable t) { throw bad(t); } }
    public static void glReadBuffer(int b) { if (!VULKAN) { GL46C.glReadBuffer(b); return; } /* reading always takes the finished picture */ }
    public static void glDeleteTextures(int x) { if (!VULKAN) { GL46C.glDeleteTextures(x); return; } try { TEXTURE_DELETE.invokeExact(x); } catch (Throwable t) { throw bad(t); } }
    public static void glDeleteTextures(int[] a) { if (!VULKAN) { GL46C.glDeleteTextures(a); return; } for (int x : a) glDeleteTextures(x); }
    public static void glBindTextureUnit(int unit, int x) { if (!VULKAN) { GL46C.glBindTextureUnit(unit, x); return; } try { BIND_TEXTURE.invokeExact(unit, x); } catch (Throwable t) { throw bad(t); } }
    public static void glBindImageTexture(int unit, int x, int level, boolean layered, int layer, int access, int f) { if (!VULKAN) { GL46C.glBindImageTexture(unit, x, level, layered, layer, access, f); return; } try { BIND_IMAGE.invokeExact(unit, x, level); } catch (Throwable t) { throw bad(t); } }

    // ---- where drawing goes; a multisampled picture stands in for a renderbuffer
    public static int glCreateFramebuffers() { if (!VULKAN) return GL46C.glCreateFramebuffers(); try { return (int) TARGET.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static void glNamedFramebufferTexture(int f, int part, int x, int level) { if (!VULKAN) { GL46C.glNamedFramebufferTexture(f, part, x, level); return; } try { TARGET_PART.invokeExact(f, part, x, 0); } catch (Throwable t) { throw bad(t); } }
    public static void glNamedFramebufferTextureLayer(int f, int part, int x, int level, int layer) { if (!VULKAN) { GL46C.glNamedFramebufferTextureLayer(f, part, x, level, layer); return; } try { TARGET_PART.invokeExact(f, part, x, layer); } catch (Throwable t) { throw bad(t); } }
    public static void glNamedFramebufferDrawBuffers(int f, int[] parts) { if (!VULKAN) { GL46C.glNamedFramebufferDrawBuffers(f, parts); return; } /* always all of them */ }
    public static void glNamedFramebufferDrawBuffer(int f, int part) { if (!VULKAN) { GL46C.glNamedFramebufferDrawBuffer(f, part); return; } /* always all of them */ }
    public static void glNamedFramebufferReadBuffer(int f, int part) { if (!VULKAN) { GL46C.glNamedFramebufferReadBuffer(f, part); return; } /* only the first one is ever read */ }
    public static int glCheckNamedFramebufferStatus(int f, int target) { if (!VULKAN) return GL46C.glCheckNamedFramebufferStatus(f, target); return GL_FRAMEBUFFER_COMPLETE; }
    public static void glDeleteFramebuffers(int f) { if (!VULKAN) { GL46C.glDeleteFramebuffers(f); return; } try { TARGET_DELETE.invokeExact(f); } catch (Throwable t) { throw bad(t); } }
    public static void glDeleteFramebuffers(int[] a) { if (!VULKAN) { GL46C.glDeleteFramebuffers(a); return; } for (int f : a) glDeleteFramebuffers(f); }
    public static void glBindFramebuffer(int target, int f) { if (!VULKAN) { GL46C.glBindFramebuffer(target, f); return; } if (target == GL_READ_FRAMEBUFFER) return; try { BIND_TARGET.invokeExact(f); } catch (Throwable t) { throw bad(t); } }
    public static int glCreateRenderbuffers() { if (!VULKAN) return GL46C.glCreateRenderbuffers(); return glCreateTextures(GL_TEXTURE_2D); }
    public static void glNamedRenderbufferStorageMultisample(int x, int samples, int f, int w, int h) { if (!VULKAN) { GL46C.glNamedRenderbufferStorageMultisample(x, samples, f, w, h); return; } try { TEXTURE_STORAGE.invokeExact(x, f, w, h, 1, 1, samples); } catch (Throwable t) { throw bad(t); } }
    public static void glNamedFramebufferRenderbuffer(int f, int part, int target, int x) { if (!VULKAN) { GL46C.glNamedFramebufferRenderbuffer(f, part, target, x); return; } glNamedFramebufferTexture(f, part, x, 0); }
    public static void glDeleteRenderbuffers(int x) { if (!VULKAN) { GL46C.glDeleteRenderbuffers(x); return; } glDeleteTextures(x); }
    public static void glClearColor(float r, float g, float b, float a) { if (!VULKAN) { GL46C.glClearColor(r, g, b, a); return; } back[0] = r; back[1] = g; back[2] = b; back[3] = a; }
    public static void glClearDepth(double z) { if (!VULKAN) { GL46C.glClearDepth(z); return; } far = (float) z; }
    public static void glClear(int bits) { if (!VULKAN) { GL46C.glClear(bits); return; } try { CLEAR.invokeExact((bits & GL_DEPTH_BUFFER_BIT) != 0 ? 1 : 0, (bits & GL_COLOR_BUFFER_BIT) != 0 ? -2 : -1, far, back[0], back[1], back[2], back[3]); } catch (Throwable t) { throw bad(t); } }
    public static void glClearNamedFramebufferfv(int f, int what, int which, float[] v) { if (!VULKAN) { GL46C.glClearNamedFramebufferfv(f, what, which, v); return; } if (what != GL_COLOR) throw new UnsupportedOperationException(); try { BIND_TARGET.invokeExact(f); CLEAR.invokeExact(0, which, 0f, v[0], v[1], v[2], v[3]); } catch (Throwable t) { throw bad(t); } }
    public static void glBlitNamedFramebuffer(int a, int b, int x0, int y0, int x1, int y1, int X0, int Y0, int X1, int Y1, int bits, int filter) { if (!VULKAN) { GL46C.glBlitNamedFramebuffer(a, b, x0, y0, x1, y1, X0, Y0, X1, Y1, bits, filter); return; } try { RESOLVE.invokeExact(a, b); } catch (Throwable t) { throw bad(t); } }

    // ---- work
    public static void glDispatchCompute(int x, int y, int z) { if (!VULKAN) { GL46C.glDispatchCompute(x, y, z); return; } try { DISPATCH.invokeExact(x, y, z); } catch (Throwable t) { throw bad(t); } }
    public static void glDrawArrays(int mode, int first, int n) { if (!VULKAN) { GL46C.glDrawArrays(mode, first, n); return; } try { DRAW.invokeExact(first, n); } catch (Throwable t) { throw bad(t); } }
    public static void glMultiDrawElementsIndirectCount(int mode, int type, long at, long count, int most, int stride) { if (!VULKAN) { GL46C.glMultiDrawElementsIndirectCount(mode, type, at, count, most, stride); return; } try { DRAW_MANY.invokeExact(1, at, count, most, stride); } catch (Throwable t) { throw bad(t); } }
    public static void glMultiDrawArraysIndirectCount(int mode, long at, long count, int most, int stride) { if (!VULKAN) { GL46C.glMultiDrawArraysIndirectCount(mode, at, count, most, stride); return; } try { DRAW_MANY.invokeExact(0, at, count, most, stride); } catch (Throwable t) { throw bad(t); } }
    public static void glMultiDrawElementsIndirect(int mode, int type, long at, int n, int stride) { if (!VULKAN) { GL46C.glMultiDrawElementsIndirect(mode, type, at, n, stride); return; } try { DRAW_MANY.invokeExact(1, at, -1L, n, stride); } catch (Throwable t) { throw bad(t); } }

    // ---- waiting and timing
    public static long glFenceSync(int c, int flags) { if (!VULKAN) return GL46C.glFenceSync(c, flags); try { return (long) FENCE.invokeExact(); } catch (Throwable t) { throw bad(t); } }
    public static void glDeleteSync(long f) { if (!VULKAN) { GL46C.glDeleteSync(f); return; } /* a fence is only a number */ }
    public static int glClientWaitSync(long f, int flags, long nanos) { if (!VULKAN) return GL46C.glClientWaitSync(f, flags, nanos); try { return (int) WAIT.invokeExact(f, (flags & GL_SYNC_FLUSH_COMMANDS_BIT) != 0 ? 1 : 0, nanos) != 0 ? GL_ALREADY_SIGNALED : GL_TIMEOUT_EXPIRED; } catch (Throwable t) { throw bad(t); } }
    public static void glCreateQueries(int target, int[] a) { if (!VULKAN) { GL46C.glCreateQueries(target, a); return; } for (int i = 0; i < a.length; i++) a[i] = queries++; }
    public static void glQueryCounter(int q, int what) { if (!VULKAN) { GL46C.glQueryCounter(q, what); return; } try { STAMP.invokeExact(q); } catch (Throwable t) { throw bad(t); } }
    public static int glGetQueryObjecti(int q, int what) { if (!VULKAN) return GL46C.glGetQueryObjecti(q, what); try { return (int) STAMP_READY.invokeExact(q); } catch (Throwable t) { throw bad(t); } }
    public static long glGetQueryObjecti64(int q, int what) { if (!VULKAN) return GL46C.glGetQueryObjecti64(q, what); try { return (long) STAMP_VALUE.invokeExact(q); } catch (Throwable t) { throw bad(t); } }
}
