package engine.core;
import static org.lwjgl.glfw.GLFW.*; import static engine.gfx.Gl.*; import static org.lwjgl.system.MemoryUtil.NULL;
import org.lwjgl.glfw.*; import org.lwjgl.opengl.*; import java.util.*;

/** The game window with an OpenGL 4.6 context (or Vulkan, see engine.gfx.Gl), plus keyboard and mouse state for the current frame. */
public final class Window {
    public final long id; public int w, h; private final boolean[] down = new boolean[400], hit = new boolean[400], mdown = new boolean[8], mhit = new boolean[8], mup = new boolean[8]; public double mx, my, dx, dy, wheel; private double lx = Double.NaN, ly; public boolean captured, focused = true; public final StringBuilder typed = new StringBuilder(); private boolean full; private int[] saved; private final boolean hidden;
    public Window(String title, int w, int h, boolean fullscreen, boolean hidden, boolean debug) {
        this(title,w,h,fullscreen,hidden,debug,false);
    }
    public Window(String title,int w,int h,boolean fullscreen,boolean hidden,boolean debug,boolean defer) {
        this.hidden = hidden; GLFWErrorCallback.create((c, d) -> Log.error("window system 0x" + Integer.toHexString(c) + " " + org.lwjgl.system.MemoryUtil.memUTF8(d), null)).set(); if (!glfwInit()) throw new RuntimeException("could not start the window system"); glfwWindowHint(GLFW_CONTEXT_VERSION_MAJOR, 4); glfwWindowHint(GLFW_CONTEXT_VERSION_MINOR, 6); glfwWindowHint(GLFW_OPENGL_PROFILE, GLFW_OPENGL_CORE_PROFILE); glfwWindowHint(GLFW_VISIBLE, GLFW_FALSE); glfwWindowHint(GLFW_DEPTH_BITS, 0); glfwWindowHint(GLFW_STENCIL_BITS, 0); glfwWindowHint(GLFW_OPENGL_DEBUG_CONTEXT, debug ? 1 : 0); if (VULKAN) { glfwDefaultWindowHints(); glfwWindowHint(GLFW_CLIENT_API, GLFW_NO_API); glfwWindowHint(GLFW_VISIBLE, GLFW_FALSE); } if (hidden) { glfwWindowHint(GLFW_FOCUSED, 0); glfwWindowHint(GLFW_DECORATED, 0); }
        id = glfwCreateWindow(w, h, title, NULL, NULL); if (id == NULL) { glfwTerminate(); throw new RuntimeException("This game needs a graphics card with OpenGL 4.6."); } if (VULKAN) { int[] a = new int[1], b = new int[1]; glfwGetFramebufferSize(id, a, b); start(GLFWNativeWin32.glfwGetWin32Window(id), a[0], b[0], hidden); } else { glfwMakeContextCurrent(id); GL.createCapabilities(); } this.w = w; this.h = h;
        if (debug && !VULKAN) { glEnable(GL_DEBUG_OUTPUT); glEnable(GL_DEBUG_OUTPUT_SYNCHRONOUS); HashSet<String> seen = new HashSet<>(); glDebugMessageCallback(GLDebugMessageCallback.create((s, t, i, sev, len, msg, up) -> { if (sev == GL_DEBUG_SEVERITY_NOTIFICATION || t == GL_DEBUG_TYPE_PERFORMANCE && sev == GL_DEBUG_SEVERITY_LOW) return; String m = GLDebugMessageCallback.getMessage(len, msg); if (seen.size() < 40 && seen.add(i + (m.length() > 60 ? m.substring(0, 60) : m))) { if (t == GL_DEBUG_TYPE_ERROR) Log.error("OpenGL: " + m, new Throwable()); else Log.info("OpenGL: " + m); } }), 0); }
        glfwSetKeyCallback(id, (win, k, sc, a, m) -> { if (k < 0 || k >= 400) return; if (a == GLFW_PRESS) { down[k] = hit[k] = true; } else if (a == GLFW_RELEASE) down[k] = false; else if (k == GLFW_KEY_BACKSPACE) hit[k] = true; }); glfwSetMouseButtonCallback(id, (win, b, a, m) -> { if (b >= 8) return; if (a == GLFW_PRESS) mdown[b] = mhit[b] = true; else { mdown[b] = false; mup[b] = true; } }); glfwSetCursorPosCallback(id, (win, x, y) -> { if (!Double.isNaN(lx)) { dx += x - lx; dy += y - ly; } lx = x; ly = y; mx = x; my = y; }); glfwSetScrollCallback(id, (win, x, y) -> wheel += y); glfwSetCharCallback(id, (win, c) -> { if (c >= 32 && c < 0xffff) typed.append((char) c); }); glfwSetFramebufferSizeCallback(id, (win, a, b) -> { if (a > 0 && b > 0) { this.w = a; this.h = b; } }); glfwSetWindowFocusCallback(id, (win, f) -> { focused = f; if (!f) { Arrays.fill(down, false); Arrays.fill(mdown, false); } });
        if (!defer) reveal(fullscreen);
    }
    public void reveal(boolean fullscreen) {
        if (!hidden) { if (fullscreen) fullscreen(true); glfwShowWindow(id); glfwFocusWindow(id); int[] a = new int[1], b = new int[1]; glfwGetFramebufferSize(id, a, b); this.w = a[0]; this.h = b[0]; }
    }
    /** The event thread owns GLFW. Only the loader borrows the hidden GL context. */
    public <T> T load(java.util.concurrent.Callable<T> build) throws Exception {
        var caps=VULKAN ? null : GL.getCapabilities();
        if(!VULKAN) { glfwMakeContextCurrent(NULL); GL.setCapabilities(null); }
        var job=new java.util.concurrent.FutureTask<T>(() -> {
            if(!VULKAN) { glfwMakeContextCurrent(id); GL.setCapabilities(caps); }
            try { return build.call(); }
            finally { if(!VULKAN) { GL.setCapabilities(null); glfwMakeContextCurrent(NULL); } glfwPostEmptyEvent(); }
        });
        Thread loader=new Thread(job,"asset-loader");
        loader.start();
        long reportAt=System.nanoTime()+15_000_000_000L;
        while(!job.isDone()) {
            glfwWaitEventsTimeout(.05);
            if(System.nanoTime()>reportAt){
                Log.info("Still loading. "+Store.report());
                var stack=loader.getStackTrace();
                for(int i=0;i<Math.min(stack.length,8);i++)Log.info("  at "+stack[i]);
                reportAt=System.nanoTime()+30_000_000_000L;
            }
        }
        if(!VULKAN) { glfwMakeContextCurrent(id); GL.setCapabilities(caps); }
        try { return job.get(); }
        catch(java.util.concurrent.ExecutionException e) {
            if(e.getCause() instanceof Exception ex) throw ex;
            if(e.getCause() instanceof Error err) throw err;
            throw e;
        }
    }
    /** Sets the picture in the title bar and the task bar from a PNG file. Does nothing when the file is missing. */
    public void icon(java.nio.file.Path png) {
        if (!java.nio.file.Files.exists(png)) return;
        try (GLFWImage.Buffer list = GLFWImage.malloc(2)) {
            java.awt.image.BufferedImage full = javax.imageio.ImageIO.read(png.toFile()); int[] sizes = {48, 16};
            for (int i = 0; i < 2; i++) {
                int n = sizes[i]; java.awt.image.BufferedImage m = new java.awt.image.BufferedImage(n, n, java.awt.image.BufferedImage.TYPE_INT_ARGB);
                m.getGraphics().drawImage(full.getScaledInstance(n, n, java.awt.Image.SCALE_AREA_AVERAGING), 0, 0, null);
                java.nio.ByteBuffer px = org.lwjgl.BufferUtils.createByteBuffer(n * n * 4);
                for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) { int c = m.getRGB(x, y); px.put((byte) (c >> 16)).put((byte) (c >> 8)).put((byte) c).put((byte) (c >>> 24)); }
                list.get(i).set(n, n, px.flip());
            }
            glfwSetWindowIcon(id, list);
        } catch (java.io.IOException e) { Log.error("the window icon could not be read", e); }
    }
    /** Borderless full screen on the monitor the window is on. */
    public void fullscreen(boolean on) { if (hidden || on == full) return; full = on; if (on) { int[] x = new int[1], y = new int[1], a = new int[1], b = new int[1]; glfwGetWindowPos(id, x, y); glfwGetWindowSize(id, a, b); saved = new int[]{x[0], y[0], a[0], b[0]}; long m = glfwGetPrimaryMonitor(); GLFWVidMode v = glfwGetVideoMode(m); glfwSetWindowMonitor(id, m, 0, 0, v.width(), v.height(), v.refreshRate()); } else glfwSetWindowMonitor(id, NULL, Math.max(40, saved[0]), Math.max(40, saved[1]), saved[2], saved[3], 0); }
    /** Size of the window when it does not fill the screen: at once, or when it leaves full screen. It never gets larger than the screen. */
    public void size(int a, int b) {
        if (hidden) return; GLFWVidMode v = glfwGetVideoMode(glfwGetPrimaryMonitor()); if (v != null) { a = Math.min(a, v.width()); b = Math.min(b, v.height()); } int x = v == null ? 40 : Math.max(0, (v.width() - a) / 2), y = v == null ? 40 : Math.max(30, (v.height() - b) / 2);
        if (full) { saved = new int[]{x, y, a, b}; return; } glfwRestoreWindow(id); glfwSetWindowSize(id, a, b); glfwSetWindowPos(id, x, y);
    }
    public void vsync(boolean on) { if (VULKAN) engine.gfx.Gl.vsync(on); else glfwSwapInterval(on ? 1 : 0); }
    public void poll() { Arrays.fill(hit, false); Arrays.fill(mhit, false); Arrays.fill(mup, false); dx = dy = wheel = 0; typed.setLength(0); glfwPollEvents(); }
    public void swap() { if (VULKAN) engine.gfx.Gl.swap(); else glfwSwapBuffers(id); } public boolean closing() { return glfwWindowShouldClose(id); } public void close() { glfwSetWindowShouldClose(id, true); }
    public void capture(boolean on) { if (on == captured) return; captured = on; if (hidden) return; glfwSetInputMode(id, GLFW_CURSOR, on ? GLFW_CURSOR_DISABLED : GLFW_CURSOR_NORMAL); if (on && glfwRawMouseMotionSupported()) glfwSetInputMode(id, GLFW_RAW_MOUSE_MOTION, 1); lx = Double.NaN; if (!on) glfwSetCursorPos(id, w / 2.0, h / 2.0); }
    public boolean key(int k) { return down[k]; } public boolean pressed(int k) { return hit[k]; } public boolean mouse(int b) { return mdown[b]; } public boolean clicked(int b) { return mhit[b]; } public boolean released(int b) { return mup[b]; }
    /** Keys, mouse buttons and the wheel as one row of numbers: keys as GLFW counts them, then the buttons, then the wheel up and down. */ public static final int MOUSE = 400, WHEEL = 408, CODES = 410;
    public boolean holds(int c) { return c >= 0 && (c < MOUSE ? down[c] : c < WHEEL && mdown[c - MOUSE]); } public boolean hits(int c) { return c >= 0 && (c < MOUSE ? hit[c] : c < WHEEL ? mhit[c - MOUSE] : c == WHEEL ? wheel > 0 : wheel < 0); }
    /** What was pressed in this frame, or -1. */ public int any() { for (int c = 0; c < CODES; c++) if (hits(c)) return c; return -1; }
    /** Feeds input from a script, used by automated play tests. */
    public void fake(int key, boolean on) { if (on && !down[key]) hit[key] = true; down[key] = on; } public void fakeMouse(int b, boolean on) { if (on && !mdown[b]) mhit[b] = true; if (!on && mdown[b]) mup[b] = true; mdown[b] = on; } public void fakeMove(double x, double y) { dx += x; dy += y; } public void fakeCursor(double x, double y) { mx = x; my = y; } public void fakeWheel(double v) { wheel += v; } public void fakeType(String s) { typed.append(s); }
    public void destroy() { if (VULKAN) engine.gfx.Gl.stop(); glfwDestroyWindow(id); glfwTerminate(); }
}
