package engine.gfx;
import static engine.gfx.Gl.*;
import engine.core.*; import engine.ui.Ui; import java.nio.*;

/**
 * Draws one frame: GPU culling, cascaded shadows, deferred cel shading, optional ray-traced light, water, effects, temporal upscaling and the interface.
 * A game fills scene (static geometry), vox (ray-traced world), bodies (characters), fx and ui, moves cam and sky, then calls frame().
 */
public final class Renderer {
    public final Quality q; public Scene scene; public final Voxels vox; public final Bodies bodies; public final Fx fx; public final Ui ui; public final Camera cam = new Camera(); public final Sky sky = new Sky();
    /** Per-frame game inputs: light in hand (rgb, radius, position), selected block, player position, screen effects. */
    public final float[] held = new float[4], heldPos = new float[3], select = {0, 0, 0, -1}, player = new float[3]; public float hurt, fade, grey; /** Distant land shows the blocks it is made of. */ public boolean blocky; /** Texture arrays the game paints: building blocks and cut-out plants, faces, and close-up natural ground (0 = plain). */ public int blockTextures, groundTextures, surfaceMaps; private final int looksBuf = Gpu.buffer(2048);
    /** How a block texture layer behaves. The low byte is gloss; add the flags that apply. */ public static final int BOARDS = 0x100, EDGE_TINT = 0x200, FULL_TINT = 0x400, CRYSTAL = 0x800, SOLID_CUT = 0x1000, GLOW_LIGHT = 0x2000, GLOW_RUNE = 0x4000, /** Whatever is painted like fire glows. */ GLOW_FIRE = 0x8000; public void looks(int[] perLayer) { glNamedBufferSubData(looksBuf, 0, java.util.Arrays.copyOf(perLayer, 512)); }
    public final float[] faceRects = new float[64]; public boolean flat; public final byte[] mask = new byte[64 * 64]; public boolean maskDirty = true;
    public double gpuMs, scaleNow = 1; private int W, H, frame, reset = 2; private final int ubo, vao, paint, noise3, maskTex, hiz, cloudSh; private final ByteBuffer u = ByteBuffer.allocateDirect(2048).order(ByteOrder.nativeOrder());
    private final Gpu.Prog cull, hizP, solid, cut, water, glass, grass, leaf, body, shSolid, shCut, shLeaf, shBody, light, clouds, cloudShP, ao, rt, atrous, fxP, taa, bloomP, post;
    private Targets[] sets = new Targets[STEP.length]; private static final double[] STEP = {1, .87, .77, .67, .58, .5, .2}; private int step; private int[] hist = new int[2]; private int[] bl = new int[0]; private int[] blW, blH; private int shadowTex, shadowFbo, shadowRes; private int prevGi, prevSh, prevCloud; private double[] prevCam = null; private float[] prevVP; private final double[][] casc = new double[4][]; private double hold, acc; private int cnt;

    private static final class Targets { int w, h, hw, hh, depth, depthC, g0, g1, g2, hdr, hdrC, ao, ao2, clLow; int[] gi = new int[4], sh = new int[4], cl = new int[2]; int fG, fL, fW;
        Targets(int w, int h) { this.w = w; this.h = h; hw = (w + 1) / 2; hh = (h + 1) / 2; int L = GL_LINEAR, N = GL_NEAREST, C = GL_CLAMP_TO_EDGE; depth = Gpu.tex(GL_DEPTH_COMPONENT32F, w, h, 1, N, C); depthC = Gpu.tex(GL_DEPTH_COMPONENT32F, w, h, 1, N, C); g0 = Gpu.tex(GL_RGBA8, w, h, 1, N, C); g1 = Gpu.tex(GL_RGBA16F, w, h, 1, N, C); g2 = Gpu.tex(GL_RGBA8, w, h, 1, N, C); hdr = Gpu.tex(GL_RGBA16F, w, h, 1, L, C); hdrC = Gpu.tex(GL_RGBA16F, w, h, 1, L, C); ao = Gpu.tex(GL_R8, hw, hh, 1, L, C); ao2 = Gpu.tex(GL_R8, hw, hh, 1, L, C); clLow = Gpu.tex(GL_RGBA16F, (hw + 1) / 2, (hh + 1) / 2, 1, L, C); for (int i = 0; i < 4; i++) { gi[i] = Gpu.tex(GL_RGBA16F, hw, hh, 1, i < 2 ? L : N, C); sh[i] = Gpu.tex(GL_RGBA16F, hw, hh, 1, i < 2 ? L : N, C); glClearTexImage(gi[i], 0, GL_RGBA, GL_FLOAT, (ByteBuffer) null); glClearTexImage(sh[i], 0, GL_RGBA, GL_FLOAT, (ByteBuffer) null); } for (int i = 0; i < 2; i++) cl[i] = Gpu.tex(GL_RGBA16F, hw, hh, 1, L, C); fG = Gpu.fbo(depth, g0, g1, g2); fL = Gpu.fbo(0, hdr); fW = Gpu.fbo(depth, hdr); }
        void free() { glDeleteTextures(new int[]{depth, depthC, g0, g1, g2, hdr, hdrC, ao, ao2, clLow, gi[0], gi[1], gi[2], gi[3], sh[0], sh[1], sh[2], sh[3], cl[0], cl[1]}); glDeleteFramebuffers(new int[]{fG, fL, fW}); } }

    private final int[] filtered = new int[5];
    /** Sets how ground and walls are filtered, whenever the option or one of the pictures is another. */
    private void filter() {
        int[] now = {q.filtering, blockTextures, groundTextures, surfaceMaps, surfaceTexture}, usual = {0, 8, 8, 4, 4}; if (java.util.Arrays.equals(now, filtered)) return; System.arraycopy(now, 0, filtered, 0, 5);
        for (int i = 1; i < 5; i++) if (now[i] != 0) glTextureParameterf(now[i], GL_TEXTURE_MAX_ANISOTROPY, q.filtering == 0 ? usual[i] : q.filtering);
    }
    private final Gpu.Prog makeSurfaces;
    private int surfaceTexture, surfaceSize;
    // Unit 32 is independent of the colour/trim sheets on 10 and 18.
    private void updateSurfaces() {
        int size = q.materialSize();
        if (size == surfaceSize) return;
        int levels = Integer.numberOfTrailingZeros(size) + 1;
        int next = Gpu.tex(GL_RGBA8, size, size, levels, GL_LINEAR, GL_REPEAT);
        glTextureParameterf(next, GL_TEXTURE_MAX_ANISOTROPY, 4);
        // Read once per quality change. Release the source after baking the four channels.
        int source = 0;
        try {
            ByteBuffer pixels = Gpu.picture(Gpu.res.resolve("surfaces.png"));
            try {
                int side = (int)Math.sqrt(pixels.remaining() / 4);
                if (side * side * 4 != pixels.remaining() || side < 64)
                    throw new java.io.IOException("Expected four material swatches in a square");
                source = Gpu.tex(GL_RGBA8, side, side, 1, GL_LINEAR, GL_CLAMP_TO_EDGE);
                glTextureSubImage2D(source, 0, 0, 0, side, side, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
                tex(34, source);
            } finally {
                org.lwjgl.stb.STBImage.stbi_image_free(pixels);
            }
        } catch (java.io.IOException e) {
            Log.info("Using procedural materials: " + e.getMessage());
        }
        makeSurfaces.use().i("hasSwatches", source == 0 ? 0 : 1);
        img(0, next, GL_RGBA8);
        Gpu.dispatch(size, size);
        glMemoryBarrier(GL_TEXTURE_UPDATE_BARRIER_BIT | GL_TEXTURE_FETCH_BARRIER_BIT);
        if (source != 0) glDeleteTextures(source);
        glGenerateTextureMipmap(next);
        tex(32, next);
        if (surfaceTexture != 0) glDeleteTextures(surfaceTexture);
        surfaceTexture = next;
        surfaceSize = size;
        cut();
        Log.info("Shared model materials: " + size + " px, four packed channels");
    }

    /** First layer of the material library among the block textures, 0 without it. */ public int libraryLayer;
    private void copyScene(Targets T) { glCopyImageSubData(T.hdr, GL_TEXTURE_2D, 0, 0, 0, 0, T.hdrC, GL_TEXTURE_2D, 0, 0, 0, 0, T.w, T.h, 1); tex(11, T.hdrC); }
    /** Glass, crystal and ice on one side of the water: 0 what is seen through its surface, 1 the rest. First what has a body and hides
     * things (it reads the copied scene), then the light all clear panes let through, then what they throw back. The last two give the same result in any order. */
    private void glass(int side) {
        tex(29, surfaceMaps); /* the fog uses this place too */ scene.bind(); glVertexArrayElementBuffer(vao, scene.index.id); glEnable(GL_CULL_FACE);
        for (int mode = 0; mode < 3; mode++) {
            if (mode == 1) { glDepthMask(false); glEnable(GL_BLEND); glBlendFunc(GL_ZERO, GL_SRC_COLOR); } if (mode == 2) glBlendFunc(GL_ONE, GL_ONE);
            glass.use().i("uMode", mode).i("uSide", side).i("uClear", q.glassLevel()).i("uMirror", q.mirrorLevel()); scene.drawIndexed(0, 2); scene.drawIndexed(1, 2);
        }
        glDepthMask(true); glDisable(GL_BLEND); glDisable(GL_CULL_FACE);
    }
    public Renderer(Quality q) {
        makeSurfaces = Gpu.prog("", "surfaces.comp");
        this.q = q;
        updateSurfaces();
        vao = glCreateVertexArrays(); glBindVertexArray(vao); glClipControl(GL_LOWER_LEFT, GL_ZERO_TO_ONE); glEnable(GL_TEXTURE_CUBE_MAP_SEAMLESS); ubo = Gpu.buffer(2048); lutT = Gpu.tex(GL_RGBA16F, 256, 64, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); lutM = Gpu.tex(GL_RGBA16F, 32, 32, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); lutS = Gpu.tex(GL_RGBA16F, 192, 128, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); clear = Gpu.tex3(GL_TEXTURE_3D, GL_RGBA16F, 1, 1, 1, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); glClearTexImage(clear, 0, GL_RGBA, GL_FLOAT, new float[]{0, 0, 0, 1}); mistTex = Gpu.tex(GL_RG16F, MIST, MIST, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); airLut = Gpu.prog("", "airlut.comp"); fogVol = Gpu.prog("", "fogvol.comp"); paint = Paint.paint(); noise3 = Paint.volume(); maskTex = Gpu.tex(GL_R8UI, 64, 64, 1, GL_NEAREST, GL_REPEAT); hiz = Gpu.tex(GL_R32F, 1024, 512, 10, GL_NEAREST, GL_CLAMP_TO_EDGE); cloudSh = Gpu.tex(GL_R8, 1024, 1024, 1, GL_LINEAR, GL_REPEAT);
        cull = Gpu.prog("", "cull.comp"); hizP = Gpu.prog("", "hiz.comp"); solid = Gpu.prog("", "mesh.vert", "gbuf.frag"); cut = solid; water = Gpu.prog("", "mesh.vert", "water.frag"); glass = Gpu.prog("GLASS", "mesh.vert", "glass.frag"); grass = Gpu.prog("GRASS", "foliage.vert", "foliage.frag"); leaf = Gpu.prog("LEAF", "foliage.vert", "foliage.frag"); body = Gpu.prog("", "body.vert", "body.frag"); shSolid = Gpu.prog("SHADOW", "mesh.vert", "shadow.frag"); shCut = shSolid; shLeaf = Gpu.prog("SHADOW LEAF", "foliage.vert", "foliage.frag"); shBody = Gpu.prog("SHADOW", "body.vert", "body.frag");
        light = Gpu.prog("", "fs.vert", "light.frag"); clouds = Gpu.prog("", "clouds.comp"); cloudShP = Gpu.prog("", "fs.vert", "cloudsh.frag"); ao = Gpu.prog("", "ao.comp"); rt = Gpu.prog("", "rt.comp"); atrous = Gpu.prog("", "atrous.comp"); fxP = Gpu.prog("", "fx.vert", "fx.frag"); taa = Gpu.prog("", "taa.comp"); bloomP = Gpu.prog("", "bloom.comp"); post = Gpu.prog("", "fs.vert", "post.frag"); vox = new Voxels(); bodies = new Bodies(); fx = new Fx(); fx.paint(); ui = new Ui(); cloudFbo = Gpu.fbo(0, cloudSh); newScene();
    }
    private final int cloudFbo, lutT, lutM, lutS, clear, mistTex; private final Gpu.Prog airLut, fogVol; private boolean lutsDone; private final int[] fogTex = new int[3]; private int fogW, fogH, fogD, fogFresh = 2;
    /** Side length of the mist map. */ public static final int MIST = 128; private final double[] mistAt = {0, 0, 1, 0};
    /** Tells the fog where valleys and damp places are: height of the valley floor and dampness (0 to 1) for MIST x MIST points of a square with the given corner and size. */
    public void mist(float[] floorAndDamp, double x, double z, double size) { FloatBuffer b = ByteBuffer.allocateDirect(floorAndDamp.length * 4).order(ByteOrder.nativeOrder()).asFloatBuffer().put(floorAndDamp).flip(); glTextureSubImage2D(mistTex, 0, 0, 0, MIST, MIST, GL_RG, GL_FLOAT, b); mistAt[0] = x; mistAt[1] = z; mistAt[2] = size; mistAt[3] = 1; }
    private void fog(int f) {
        if (!q.shafts || sky.underwater) { tex(28, clear); fogFresh = 2; return; } int w = new int[]{96, 128, 160, 192}[q.preset], h = w * 9 / 16, d = new int[]{40, 56, 64, 80}[q.preset];
        if (w != fogW || d != fogD) { if (fogTex[0] != 0) glDeleteTextures(fogTex); for (int i = 0; i < 3; i++) fogTex[i] = Gpu.tex3(GL_TEXTURE_3D, GL_RGBA16F, w, h, d, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); fogW = w; fogH = h; fogD = d; fogFresh = 2; }
        fogVol.use().i("uMode", 0).i("uFresh", fogFresh > 0 ? 1 : 0).i("uSprays", sky.sprays).fv4("uSpray", sky.spray); for (int i = 0; i < 8; i++) fogVol.f("uSprayD[" + i + "]", sky.sprayDensity[i]); if (fogFresh > 0) fogFresh--; tex(29, fogTex[1 - f]); tex(30, mistTex); glBindImageTexture(0, fogTex[f], 0, true, 0, GL_WRITE_ONLY, GL_RGBA16F); Gpu.dispatch(w, h); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); fogVol.i("uMode", 1); tex(29, fogTex[f]); glBindImageTexture(0, fogTex[2], 0, true, 0, GL_WRITE_ONLY, GL_RGBA16F); Gpu.dispatch(w, h); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(28, fogTex[2]);
    }
    /** Rebuilds geometry memory for the current view distance; the game must then upload its meshes again. */
    private static final double NEAR = .02;
    /** Farthest reach of the viewer's own arms (see Bodies.pass), drawn small right in front of the camera; 0 without. */ public float arms;
    private final float[] tread = new float[96]; private int treads; private final double[] treadD = new double[24];
    /** Grass gives way around this point (relative to the camera); lying presses it flat. Only the 24 nearest count; call every frame. */
    public void tread(double x, double y, double z, double r, boolean lying) { double d = x * x + y * y + z * z; if (d > 34 * 34) return; int at = treads; if (at == 24) { at = 0; for (int i = 1; i < 24; i++) if (treadD[i] > treadD[at]) at = i; if (treadD[at] < d) return; } else treads++; treadD[at] = d; tread[at * 4] = (float) x; tread[at * 4 + 1] = (float) y; tread[at * 4 + 2] = (float) z; tread[at * 4 + 3] = (float) (lying ? -r : r); }
    public void untread() { treads = 0; }
    public void newScene() { if (scene != null) scene.dispose();
        // The heaps grow as needed. Avoid reserving a full cave budget just to show the title.
        double factor = q.preset == 0 ? .32 : q.preset == 1 ? .60 : 1.;
        double n = Math.PI * Math.pow(q.viewChunks + 1.5, 2) * factor;
        scene = new Scene(6144, (long) (n * 26000 + factor * 16_000_000), (long) (n * 39000 + factor * 24_000_000), /* a chunk needs about 20000 vertices, and 100000 more near the camera for its caves */ (long) (n * 9000 + 200_000), (long) (n * 2600 + 1_500_000)); }
    public void resize(int w, int h) { if (w == W && h == H || w <= 0 || h <= 0) return; W = w; H = h; for (int i = 0; i < 6; i++) if (sets[i] != null) { sets[i].free(); sets[i] = null; } if (hist[0] != 0) glDeleteTextures(hist); if (bl.length > 0) glDeleteTextures(bl); for (int i = 0; i < 2; i++) hist[i] = Gpu.tex(GL_RGBA16F, w, h, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); bl = new int[11]; blW = new int[6]; blH = new int[6]; for (int i = 0; i < 6; i++) { blW[i] = Math.max(1, w >> i + 1); blH[i] = Math.max(1, h >> i + 1); bl[i] = Gpu.tex(GL_R11F_G11F_B10F, blW[i], blH[i], 1, GL_LINEAR, GL_CLAMP_TO_EDGE); if (i < 5) bl[6 + i] = Gpu.tex(GL_R11F_G11F_B10F, blW[i], blH[i], 1, GL_LINEAR, GL_CLAMP_TO_EDGE); } reset = 2; prevGi = prevCloud = 0; }
    public void cut() { reset = 2; prevGi = 0; prevCloud = 0; prevCam = null; }

    private Targets targets(double dt) {
        // dynamic resolution: watch GPU time and step down before frames are missed, step up only with clear headroom
        double budget = 1000.0 / q.targetFps * .86; var m = Gpu.timings(); double t = 0; for (double v : m.values()) t += v; gpuMs = t; int base = 0; while (base < 5 && STEP[base] * 100 > q.renderScale + .5) base++; if (!q.dynamic) step = base; else { step = Math.max(step, base); hold += dt; if (hold > .35 && frame > 60) { if (t > budget && step < 5) { step++; hold = -.4; } else if (step > base && t * Math.pow(STEP[step - 1] / STEP[step], 1.75) < budget * .88 && hold > 1.4) { step--; hold = -.4; } } } if (sketch) step = STEP.length - 1; scaleNow = STEP[step]; if (sets[step] == null) sets[step] = new Targets((int) Math.round(W * STEP[step]), (int) Math.round(H * STEP[step])); return sets[step];
    }
    private void v4(double a, double b, double c, double d) { u.putFloat((float) a).putFloat((float) b).putFloat((float) c).putFloat((float) d); } private void m4(float[] m) { for (float f : m) u.putFloat(f); } private static double hal(int i, int b) { double f = 1, r = 0; while (i > 0) { f /= b; r += f * (i % b); i /= b; } return r; }

    private final float[] glow = new float[64]; private int glows; /** Draws very small and fast, for tests that only look now and then. */ public boolean sketch; /** Adds a moving light for the next frame (up to eight; the farthest are left out). Position relative to the camera, colour in light units, reach in metres. */
    public void glow(double x, double y, double z, double r, double g, double b, double reach) { int k = glows; if (k == 8) { double far = x * x + y * y + z * z; k = -1; for (int i = 0; i < 8; i++) { double d = glow[i * 8] * glow[i * 8] + glow[i * 8 + 1] * glow[i * 8 + 1] + glow[i * 8 + 2] * glow[i * 8 + 2]; if (d > far) { far = d; k = i; } } if (k < 0) return; } else glows++; k *= 8; glow[k] = (float) x; glow[k + 1] = (float) y; glow[k + 2] = (float) z; glow[k + 3] = (float) reach; glow[k + 4] = (float) r; glow[k + 5] = (float) g; glow[k + 6] = (float) b; }
    public void frame(double dt) {
        updateSurfaces(); filter();
        Targets T = targets(dt); frame++; sky.clock += dt; int hw = T.hw, hh = T.hh; double cx = cam.x, cy = cam.y, cz = cam.z; if (shadowRes != q.shadowSize) { if (shadowTex != 0) glDeleteTextures(shadowTex); shadowRes = q.shadowSize; shadowTex = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_DEPTH_COMPONENT32F, shadowRes, shadowRes, 4, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); glTextureParameteri(shadowTex, GL_TEXTURE_COMPARE_MODE, GL_COMPARE_REF_TO_TEXTURE); glTextureParameteri(shadowTex, GL_TEXTURE_COMPARE_FUNC, GL_LEQUAL); if (shadowFbo == 0) shadowFbo = glCreateFramebuffers(); glNamedFramebufferDrawBuffer(shadowFbo, GL_NONE); java.util.Arrays.fill(casc, null); }
        // ---- camera and cascades
        float[] P = M4.persp(cam.fov, (double) W / H, NEAR), V = M4.view(cam.yaw, cam.pitch, cam.roll), VPn = M4.mul(P, V); int jn = frame % 16 + 1; double jx = hal(jn, 2) - .5, jy = hal(jn, 3) - .5; float[] Pj = P.clone(); Pj[8] = (float) (-2 * jx / T.w); Pj[9] = (float) (-2 * jy / T.h); float[] VP = M4.mul(Pj, V), prev = prevCam == null ? VPn : M4.mul(prevVP, M4.translate(cx - prevCam[0], cy - prevCam[1], cz - prevCam[2]));
        float[] L = sky.sun; double[] r = {L[2], 0, -L[0]}; double n = Math.hypot(r[0], r[2]); if (n < 1e-4) { r[0] = 1; r[2] = 0; } else { r[0] /= n; r[2] /= n; } double[] up = {L[1] * r[2], L[2] * r[0] - L[0] * r[2], -L[1] * r[0]}; double[] ext = {q.shadowDistance > 200 ? 17 : 14, 52, 160, Math.max(q.shadowDistance, 170)}; boolean[] draw = new boolean[4]; float[][] sh = new float[4][];
        for (int i = 0; i < 4; i++) {
            if (!q.sunShadows) { /* no place lies in this one, so nothing is in its shade */ casc[i] = null; sh[i] = new float[16]; sh[i][12] = 9; sh[i][15] = 1; continue; }
            draw[i] = i < 2 || casc[i] == null || i == 2 && frame % 3 == 1 || i == 3 && frame % 9 == 2; if (draw[i]) { double k = ext[i] * (i < 3 ? .62 : .3), ax = cx + cam.fx() * k, ay = cy + cam.fy() * k * .6, az = cz + cam.fz() * k, tx = 2 * ext[i] / shadowRes, a = ax * r[0] + az * r[2], b = ax * up[0] + ay * up[1] + az * up[2], d = ax * L[0] + ay * L[1] + az * L[2]; a = Math.floor(a / tx) * tx; b = Math.floor(b / tx) * tx; casc[i] = new double[]{a, b, d, r[0], r[2], up[0], up[1], up[2], L[0], L[1], L[2]}; }
            double[] c = casc[i]; double e = 2 * ext[i], D = ext[i] * 2 + 260; float[] m = new float[16]; m[0] = (float) (c[3] / e); m[8] = (float) (c[4] / e); m[12] = (float) ((cx * c[3] + cz * c[4] - c[0]) / e + .5); m[1] = (float) (c[5] / e); m[5] = (float) (c[6] / e); m[9] = (float) (c[7] / e); m[13] = (float) ((cx * c[5] + cy * c[6] + cz * c[7] - c[1]) / e + .5); m[2] = (float) (-c[8] / D); m[6] = (float) (-c[9] / D); m[10] = (float) (-c[10] / D); m[14] = (float) (-(cx * c[8] + cy * c[9] + cz * c[10] - c[2]) / D + .5); m[15] = 1; sh[i] = m;
        }
        int ix = (int) Math.floor(cx), iy = (int) Math.floor(cy), iz = (int) Math.floor(cz); u.clear(); m4(VP); m4(VPn); m4(M4.inv(VP)); m4(prev); for (float[] m : sh) m4(m); v4(cx, cy, cz, sky.clock % 3600); v4(cx - ix, cy - iy, cz - iz, arms > 0 ? NEAR / arms : 0); u.putInt(ix).putInt(iy).putInt(iz).putInt(frame); v4(L[0], L[1], L[2], sky.day); f3(sky.sunCol, q.sunlight); f3(sky.amb, q.skylight); f3(sky.gnd, q.skylight); f3(sky.zen); f3(sky.hor); f3(sky.glow); v4(sky.sunReal[0], sky.sunReal[1], sky.sunReal[2], sky.stars); v4(0, sky.cave, sky.underwater ? 1 : 0, q.rays * sky.shaft);
        v4(held[0], held[1], held[2], held[3]); v4(heldPos[0], heldPos[1], heldPos[2], glows); v4(select[0], select[1], select[2], select[3]); v4(Math.cos(sky.windDir), Math.sin(sky.windDir), sky.wind, flat ? 1 : 0); v4(T.w, T.h, 1.0 / T.w, 1.0 / T.h); v4(q.grassDistance, q.foliageDistance, q.brightness, 0); v4(q.rtLight ? 1 : 0, q.rtShadows && q.sunShadows ? 1 : 0, q.rtReflections ? 1 : 0, q.ao ? q.rtLight ? .7 : 1 : 0); v4(q.rtRays, q.rtSteps, q.rtBounce, q.rtRange); v4(q.bloom ? .16 * q.glow : 0, q.saturation, q.sharpen, q.outlines ? 1 : 0); v4(sky.seaLevel, q.clouds ? Math.max(0, Math.min(1.2, sky.cloudCover * q.cloudAmount)) : 0, sky.cloudBase, sky.cloudBase + (sky.cloudTop - sky.cloudBase) * q.cloudHeight); v4(player[0], player[1], player[2], libraryLayer); v4(sky.haze * q.haze, sky.mist * q.mist, sky.mistHeight, sky.rays * (.35 + .65 * q.rays)); v4(FOG_RANGE, q.cloudShade ? .85 : 0, q.clouds ? sky.cirrus * Math.min(1.5, q.cloudAmount) : 0, blocky ? 1 : 0); v4(mistAt[0], mistAt[1], 1 / mistAt[2], mistAt[3]); for (int i = 0; i < 64; i += 4) v4(glow[i], glow[i + 1], glow[i + 2], glow[i + 3]); glows = 0; u.flip(); glNamedBufferSubData(ubo, 0, u); glBindBufferBase(GL_UNIFORM_BUFFER, 0, ubo);
        if (maskDirty) { ByteBuffer mb = ByteBuffer.allocateDirect(4096).put(mask).flip(); glTextureSubImage2D(maskTex, 0, 0, 0, 64, 64, GL_RED_INTEGER, GL_UNSIGNED_BYTE, mb); maskDirty = false; }
        vox.update(ix, iz); glBindVertexArray(vao); glBindVertexArray(vao); glVertexArrayElementBuffer(vao, scene.index.id); tex(0, blockTextures); tex(1, paint); tex(2, shadowTex); tex(17, maskTex); if (groundTextures == 0) { groundTextures = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_RGBA8, 1, 1, 32, 1, GL_LINEAR, GL_REPEAT); glClearTexImage(groundTextures, 0, GL_RGBA, GL_FLOAT, new float[]{.5f, .5f, .5f, .5f}); } tex(24, groundTextures); tex(29, surfaceMaps); glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 13, looksBuf); tex(19, cloudSh); tex(20, noise3); vox.bind(); glDisable(GL_BLEND); glEnable(GL_DEPTH_TEST); bodies.prepare(VP, sh);
        // ---- culling and shadows
        Gpu.time("shadows"); scene.order(cx, cz); scene.bind(); scene.clearCounts(); glMemoryBarrier(GL_ALL_BARRIER_BITS); scene.cull(cull, 0, 0); for (int i = 0; i < 4; i++) if (draw[i]) scene.cull(cull, i + 2, ext[i] * 3.2); glMemoryBarrier(GL_COMMAND_BARRIER_BIT | GL_SHADER_STORAGE_BARRIER_BIT); glEnable(GL_DEPTH_CLAMP); glEnable(GL_POLYGON_OFFSET_FILL); glPolygonOffset(1.6f, 2f); glDepthFunc(GL_LESS); glDepthMask(true); glDisable(GL_CULL_FACE); glBindFramebuffer(GL_FRAMEBUFFER, shadowFbo); glViewport(0, 0, shadowRes, shadowRes); glClearDepth(1);
        double yaw = Math.atan2(L[0], -L[2]); for (int i = 0; i < 4; i++) if (draw[i]) { glNamedFramebufferTextureLayer(shadowFbo, GL_DEPTH_ATTACHMENT, shadowTex, 0, i); glClear(GL_DEPTH_BUFFER_BIT); scene.bind(); glVertexArrayElementBuffer(vao, scene.index.id); shSolid.use().i("uCascade", i); scene.drawIndexed(i + 2, 0); if (i < 3) scene.drawIndexed(i + 2, 1); shLeaf.use().i("uCascade", i).f("uRight", r[0], r[1], r[2]).f("uUp", up[0], up[1], up[2]); scene.drawPieces(i + 2, 4); if (i < 3) { shBody.use().fv4("uFaceRect", faceRects).i("uCascade", i); bodies.render(i + 1); } } glDisable(GL_POLYGON_OFFSET_FILL); glDisable(GL_DEPTH_CLAMP);
        // ---- visible surfaces, in two passes: what was visible last frame, then whatever the new depth buffer does not hide
        Gpu.time("surfaces"); glBindFramebuffer(GL_FRAMEBUFFER, T.fG); glViewport(0, 0, T.w, T.h); glClearDepth(0); glDepthFunc(GL_GREATER); glClearNamedFramebufferfv(T.fG, GL_COLOR, 0, new float[4]); glClear(GL_DEPTH_BUFFER_BIT); double[] cr = {Math.cos(cam.yaw), 0, Math.sin(cam.yaw)}, cu = {-Math.sin(cam.yaw) * Math.sin(cam.pitch), Math.cos(cam.pitch), Math.cos(cam.yaw) * Math.sin(cam.pitch)};
        for (int v = 0; v < 2; v++) {
            if (v == 1) { hizP.use().i("uFirst", 1); tex(3, T.depth); glBindImageTexture(1, hiz, 0, false, 0, GL_WRITE_ONLY, GL_R32F); Gpu.dispatch(1024, 512); hizP.i("uFirst", 0); for (int l = 1; l < 10; l++) { glMemoryBarrier(GL_SHADER_IMAGE_ACCESS_BARRIER_BIT); glBindImageTexture(0, hiz, l - 1, false, 0, GL_READ_ONLY, GL_R32F); glBindImageTexture(1, hiz, l, false, 0, GL_WRITE_ONLY, GL_R32F); Gpu.dispatch(1024 >> l, 512 >> l); } glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(21, hiz); scene.bind(); scene.cull(cull, 1, 0); glMemoryBarrier(GL_COMMAND_BARRIER_BIT | GL_SHADER_STORAGE_BARRIER_BIT); }
            scene.bind(); glVertexArrayElementBuffer(vao, scene.index.id); glEnable(GL_CULL_FACE); solid.use(); scene.drawIndexed(v, 0); glDisable(GL_CULL_FACE); if (v == 0) { body.use().fv4("uFaceRect", faceRects); bodies.render(); scene.bind(); glVertexArrayElementBuffer(vao, scene.index.id); solid.use(); } scene.drawIndexed(v, 1); leaf.use().f("uRight", cr[0], cr[1], cr[2]).f("uUp", cu[0], cu[1], cu[2]); scene.drawPieces(v, 4); grass.use().i("uTreads", treads); if (treads > 0) grass.fv4("uTread", tread); scene.drawPieces(v, 3);
        }
        // ---- screen-space and ray-traced light
        tex(3, T.depth); tex(4, T.g0); tex(5, T.g1); tex(6, T.g2); tex(12, T.depthC); Gpu.time("sky"); if (!lutsDone) { lutsDone = true; airLut.use().i("uMode", 0); img(0, lutT, GL_RGBA16F); Gpu.dispatch(256, 64); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(26, lutT); airLut.i("uMode", 1); img(0, lutM, GL_RGBA16F); Gpu.dispatch(32, 32); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); } tex(26, lutT); tex(27, lutM); airLut.use().i("uMode", 2); img(0, lutS, GL_RGBA16F); Gpu.dispatch(192, 128); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(25, lutS); Gpu.time("clouds"); if (frame % 16 == 1 || frame < 8) { glBindFramebuffer(GL_FRAMEBUFFER, cloudFbo); glViewport(0, 0, 1024, 1024); glDisable(GL_DEPTH_TEST); cloudShP.use(); glDrawArrays(GL_TRIANGLES, 0, 3); } int f = frame & 1; tex(16, prevCloud == 0 ? T.cl[1 - f] : prevCloud); if (prevCloud == 0) glClearTexImage(T.cl[1 - f], 0, GL_RGBA, GL_FLOAT, new float[]{0, 0, 0, 1}); img(0, T.clLow, GL_RGBA16F); clouds.use().i("uSteps", q.clouds ? q.cloudSteps : 0).i("uMode", 0); Gpu.dispatch((hw + 1) / 2, (hh + 1) / 2); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(31, T.clLow); clouds.i("uMode", 1); img(0, T.cl[f], GL_RGBA16F); Gpu.dispatch(hw, hh); prevCloud = T.cl[f]; tex(9, T.cl[f]); Gpu.time("fog"); fog(f);
        Gpu.time("occlusion"); if (q.ao) { ao.use().i("uBlur", 0); img(0, T.ao2, GL_R8); Gpu.dispatch(hw, hh); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(7, T.ao2); ao.i("uBlur", 1); img(0, T.ao, GL_R8); Gpu.dispatch(hw, hh); } tex(7, T.ao); 
        Gpu.time("ray tracing"); if (q.rtLight || q.rtShadows && q.sunShadows) { rt.use(); if (prevGi == 0) { glClearTexImage(T.gi[1 - f], 0, GL_RGBA, GL_FLOAT, (ByteBuffer) null); prevGi = T.gi[1 - f]; prevSh = T.sh[1 - f]; } tex(16, prevGi); tex(24, prevSh); img(0, T.gi[f], GL_RGBA16F); img(1, T.sh[f], GL_RGBA16F); Gpu.dispatch(hw, hh); prevGi = T.gi[f]; prevSh = T.sh[f]; int src = f; atrous.use(); for (int k = 0; k < q.rtFilter; k++) { glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); tex(8, T.gi[src]); tex(22, T.sh[src]); int dst = 2 + (k & 1); atrous.i("uStep", 1 << k); img(0, T.gi[dst], GL_RGBA16F); img(1, T.sh[dst], GL_RGBA16F); Gpu.dispatch(hw, hh); src = dst; } tex(8, T.gi[src]); tex(22, T.sh[src]); } else { prevGi = 0; tex(8, T.gi[0]); tex(22, T.sh[0]); }
        glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); Gpu.time("lighting"); glDisable(GL_DEPTH_TEST); glBindFramebuffer(GL_FRAMEBUFFER, T.fL); glViewport(0, 0, T.w, T.h); light.use().i("uStained", scene.glass && q.glassLevel() > 2 ? 1 : 0); glDrawArrays(GL_TRIANGLES, 0, 3);
        Gpu.time("water"); glCopyImageSubData(T.hdr, GL_TEXTURE_2D, 0, 0, 0, 0, T.hdrC, GL_TEXTURE_2D, 0, 0, 0, 0, T.w, T.h, 1); glCopyImageSubData(T.depth, GL_TEXTURE_2D, 0, 0, 0, 0, T.depthC, GL_TEXTURE_2D, 0, 0, 0, 0, T.w, T.h, 1); tex(11, T.hdrC); glBindFramebuffer(GL_FRAMEBUFFER, T.fW); glEnable(GL_DEPTH_TEST); if (scene.wetGlass) { glass(0); copyScene(T); glBindFramebuffer(GL_FRAMEBUFFER, T.fW); } glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA); scene.bind(); glVertexArrayElementBuffer(vao, scene.index.id); water.use().i("uWaterLook", q.water); scene.drawIndexed(0, 2); scene.drawIndexed(1, 2); Gpu.time("glass"); /* also without any, else its last time would count forever */ if (scene.glass) { glDisable(GL_BLEND); copyScene(T); glBindFramebuffer(GL_FRAMEBUFFER, T.fW); glass(1); glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA); } glDepthMask(false); fxP.use(); fx.render(); glDepthMask(true); glDisable(GL_BLEND);
        // ---- resolve to window size
        Gpu.time("resolve"); glDisable(GL_DEPTH_TEST); int o = frame & 1; tex(11, T.hdr); tex(16, hist[1 - o]); img(0, hist[o], GL_RGBA16F); taa.use().f("uJit", jx, jy).i("uReset", reset > 0 ? 1 : 0); if (reset > 0) reset--; Gpu.dispatch(W, H); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT);
        if (q.bloom) { bloomP.use(); for (int i = 0; i < 6; i++) { bloomP.i("uMode", i == 0 ? 0 : 1); tex(0, i == 0 ? hist[o] : bl[i - 1]); img(0, bl[i], GL_R11F_G11F_B10F); Gpu.dispatch(blW[i], blH[i]); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); } bloomP.i("uMode", 2); for (int i = 4; i >= 0; i--) { tex(0, i == 4 ? bl[5] : bl[6 + i + 1]); tex(1, bl[i]); img(0, bl[6 + i], GL_R11F_G11F_B10F); Gpu.dispatch(blW[i], blH[i]); glMemoryBarrier(GL_TEXTURE_FETCH_BARRIER_BIT); } }
        glBindFramebuffer(GL_FRAMEBUFFER, 0); glViewport(0, 0, W, H); post.use().f("uFx", hurt, fade, sky.underwater ? 1 : 0, grey); tex(0, hist[o]); tex(1, q.bloom ? bl[6] : bl[5]); glDrawArrays(GL_TRIANGLES, 0, 3); Gpu.time("interface"); ui.flush(W, H); Gpu.endFrame(); scene.endFrame(); bodies.endFrame(); fx.endFrame(); prevCam = new double[]{cx, cy, cz}; prevVP = VPn;
    }
    /** How far the fog volume reaches, in metres. */ public static final double FOG_RANGE = 520;
    /** Surfaces of things made from pictures: pairs of colour + glow and of slope, recolouring and shine (half as large). Frees the pictures. */
    public void sheets(ByteBuffer[] p, int n, int read) { /* the first ones were read from files, the others put together here */ int S = (int) Math.round(Math.sqrt(p[0].remaining() / 4.0)); int[] t = new int[2]; for (int k = 0; k < 2; k++) { int s = S >> k; t[k] = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_RGBA8, s, s, n, 7, GL_LINEAR, GL_CLAMP_TO_EDGE); glTextureParameterf(t[k], GL_TEXTURE_MAX_ANISOTROPY, 8); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); for (int i = 0; i < n; i++) { ByteBuffer b = p[i * 2 + k]; glTextureSubImage3D(t[k], 0, 0, 0, i, s, s, 1, GL_RGBA, GL_UNSIGNED_BYTE, b); if (i < read) org.lwjgl.stb.STBImage.stbi_image_free(b); else org.lwjgl.system.MemoryUtil.memFree(b); } glGenerateTextureMipmap(t[k]); } tex(10, t[0]); tex(18, t[1]); }
    private void f3(float[] f, double k) { v4(f[0] * k, f[1] * k, f[2] * k, 0); }
    private void f3(float[] f) { v4(f[0], f[1], f[2], 0); } private static void tex(int s, int t) { if (t != 0) glBindTextureUnit(s, t); } private static void img(int s, int t, int fmt) { glBindImageTexture(s, t, 0, false, 0, GL_WRITE_ONLY, fmt); }
    public static final int ICO = 160; private int icoTex, icoF, icoG, icoMs, icoMd, icoOne; private Gpu.Prog icoP; private final ByteBuffer icoB = org.lwjgl.system.MemoryUtil.memAlloc(ICO * ICO * 4);
    /** Renders a small picture of whatever draw queues in bodies (about 1.6 units large, more is fine) into one cell of the icon atlas (32 per row). It is painted once to see how much room it takes and then again so that it fills the cell; dark things get a pale rim. Call outside frame(). */
    public void icon(int cell, Runnable draw) {
        if (icoTex == 0) { int S = 32 * ICO; icoTex = Gpu.tex(GL_RGBA8, S, S, 4, GL_LINEAR, GL_CLAMP_TO_EDGE); glClearTexImage(icoTex, 0, GL_RGBA, GL_UNSIGNED_BYTE, (ByteBuffer) null); icoOne = Gpu.tex(GL_RGBA8, ICO, ICO, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); icoMs = glCreateRenderbuffers(); icoMd = glCreateRenderbuffers(); glNamedRenderbufferStorageMultisample(icoMs, 8, GL_RGBA8, ICO, ICO); glNamedRenderbufferStorageMultisample(icoMd, 8, GL_DEPTH_COMPONENT24, ICO, ICO); icoF = glCreateFramebuffers(); glNamedFramebufferRenderbuffer(icoF, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, icoMs); glNamedFramebufferRenderbuffer(icoF, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, icoMd); icoG = Gpu.fbo(0, icoOne); icoP = Gpu.prog("ICON", "body.vert", "icon.frag"); ui.icons = icoTex; }
        double z = .48, cx = 0, cy = 0; for (int pass = 0; pass < 3; pass++) {
            iconPass(z, cx, cy, draw); int x0 = ICO, x1 = -1, y0 = ICO, y1 = -1; for (int i = 0; i < ICO * ICO; i++) if ((icoB.get(i * 4 + 3) & 255) > 100) { int x = i % ICO, y = i / ICO; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
            if (pass == 2 || x1 < 0) break;
            // The fine branches of plants can first become visible at the final resolution.
            if (pass == 1 && x0 >= 6 && y0 >= 6 && x1 < ICO-6 && y1 < ICO-6) break;
            double f = .85 * ICO / Math.max(6, Math.max(x1 - x0 + 1, y1 - y0 + 1)); cx = ((x0 + x1 + 1.0) / ICO - 1) * f; cy = ((y0 + y1 + 1.0) / ICO - 1) * f; z *= f; }
        finishIcon(); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); glTextureSubImage2D(icoTex, 0, cell % 32 * ICO, cell / 32 * ICO, ICO, ICO, GL_RGBA, GL_UNSIGNED_BYTE, icoB); icoDirty = true;
    }
    /** A finished picture for a cell, ICO by ICO, its first row at the bottom. */ public void icon(int cell, byte[] rgba) { if (icoTex == 0) icon(0, () -> { }); icoB.clear(); icoB.put(rgba).flip(); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); glTextureSubImage2D(icoTex, 0, cell % 32 * ICO, cell / 32 * ICO, ICO, ICO, GL_RGBA, GL_UNSIGNED_BYTE, icoB); icoB.clear(); icoDirty = true; }
    private void iconPass(double zoom, double cx, double cy, Runnable draw) {
        u.clear(); for (int i = 0; i < 4; i++) m4(M4.id()); float[] V = M4.view(-.62, -.52, 0), O = M4.id(); O[0] = O[5] = (float) (zoom / .82); O[12] = (float) -cx; O[13] = (float) -cy; O[10] = -.1f; O[14] = .5f; m4(M4.mul(O, V)); u.position(0).limit(896); glNamedBufferSubData(ubo, 0, u); glBindBufferBase(GL_UNIFORM_BUFFER, 0, ubo); glBindVertexArray(vao); glBindFramebuffer(GL_FRAMEBUFFER, icoF); glViewport(0, 0, ICO, ICO); glClearColor(0, 0, 0, 0); glClearDepth(1); glDepthMask(true); glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT); glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LESS); glDisable(GL_CULL_FACE); glDisable(GL_BLEND); glEnable(GL_MULTISAMPLE); tex(0, blockTextures); tex(1, paint); vox.bind(); icoP.use(); draw.run(); bodies.prepare(); bodies.render(); bodies.endFrame();
        glBlitNamedFramebuffer(icoF, icoG, 0, 0, ICO, ICO, 0, 0, ICO, ICO, GL_COLOR_BUFFER_BIT, GL_NEAREST); glPixelStorei(GL_PACK_ALIGNMENT, 4); glGetTextureImage(icoOne, 0, GL_RGBA, GL_UNSIGNED_BYTE, icoB);
    }
    /** Clean borders, enough light in dark things, and a thin rim that sets the picture off from whatever is behind it. */
    private void finishIcon() {
        int N = ICO * ICO; int[] p = new int[N], hist = new int[256]; int n = 0; for (int i = 0; i < N; i++) { p[i] = icoB.getInt(i * 4); int al = icoB.get(i * 4 + 3) & 255; if (al == 255) { int l = ((icoB.get(i * 4) & 255) * 77 + (icoB.get(i * 4 + 1) & 255) * 151 + (icoB.get(i * 4 + 2) & 255) * 28) >> 8; hist[l]++; n++; } } if (n == 0) return;
        int l80 = 0; for (int s = 0; l80 < 255 && (s += hist[l80]) < n * .8; l80++) ; double g = l80 >= 92 ? 1 : Math.max(.52, Math.log(92 / 255.0) / Math.log(Math.max(8, l80) / 255.0)); // Fine stems, fabric and wire silhouettes need a light edge against dark inventory slots.
        int shadows = 0;
        for (int j=0; j<62; j++) shadows += hist[j];
        boolean pale = l80 < 82 || n < N * .265 || shadows > n * .44;
        if (shadows > n * .44) g = Math.min(g,.78);
         byte[] lift = new byte[256]; for (int i = 0; i < 256; i++) lift[i] = (byte) Math.round(255 * Math.pow(i / 255.0, g)); int[] rim = pale ? new int[]{128, 155, 168} : new int[]{9, 13, 17}; double power = pale ? .62 : .80, reach = pale ? (n < N * .05 ? 4.2 : 2.4) : 2.8; int R = (int) Math.ceil(reach);
        byte[] A = new byte[N]; for (int i = 0; i < N; i++) A[i] = icoB.get(i * 4 + 3);
        for (int i = 0; i < N; i++) { int al = A[i] & 255; if (al == 255) { if (g < 1) for (int k = 0; k < 3; k++) icoB.put(i * 4 + k, lift[icoB.get(i * 4 + k) & 255]); continue; } int x = i % ICO, y = i / ICO; double near = 0; for (int b = -R; b <= R; b++) for (int a = -R; a <= R; a++) { int X = x + a, Y = y + b; if (X < 0 || Y < 0 || X >= ICO || Y >= ICO) continue; int q = A[X + Y * ICO] & 255; if (q > 0) near = Math.max(near, q / 255.0 * Math.max(0, Math.min(1, reach + .5 - Math.sqrt(a * a + b * b)))); }
            double a = al / 255.0, e = near * power * (1 - a), t = a + e; if (t < .004) { icoB.putInt(i * 4, 0); continue; } for (int k = 0; k < 3; k++) { double c = a > 0 ? lift[(int) Math.min(255, (icoB.get(i * 4 + k) & 255) / a)] & 255 : 0; icoB.put(i * 4 + k, (byte) (int) Math.round((c * a + rim[k] * e) / t)); } icoB.put(i * 4 + 3, (byte) (int) Math.round(255 * t)); }
    }
    private int porF, porG, porMs, porMd, porW, porH; private Gpu.Prog porP;
    /** Paints whatever draw queues in bodies into ui.portrait, seen from the front (from +z towards -z): tall units high around height mid. Call outside frame(). */
    public void portrait(int w, int h, double tall, double mid, Runnable draw) {
        if (porW != w || porH != h) { if (porW > 0) { glDeleteTextures(ui.portrait); glDeleteRenderbuffers(porMs); glDeleteRenderbuffers(porMd); glDeleteFramebuffers(porF); glDeleteFramebuffers(porG); } porW = w; porH = h; ui.portrait = Gpu.tex(GL_RGBA8, w, h, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); porMs = glCreateRenderbuffers(); porMd = glCreateRenderbuffers(); glNamedRenderbufferStorageMultisample(porMs, 8, GL_RGBA8, w, h); glNamedRenderbufferStorageMultisample(porMd, 8, GL_DEPTH_COMPONENT24, w, h); porF = glCreateFramebuffers(); glNamedFramebufferRenderbuffer(porF, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, porMs); glNamedFramebufferRenderbuffer(porF, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, porMd); porG = Gpu.fbo(0, ui.portrait); if (porP == null) porP = Gpu.prog("PORTRAIT", "body.vert", "body.frag"); }
        u.clear(); for (int i = 0; i < 4; i++) m4(M4.id()); float[] O = M4.id(); O[5] = (float) (2 / tall); O[0] = O[5] * h / w; O[13] = (float) (-mid * O[5]); O[10] = -.1f; O[14] = .5f; m4(O); u.position(0).limit(320); glNamedBufferSubData(ubo, 0, u); u.clear(); glBindBufferBase(GL_UNIFORM_BUFFER, 0, ubo); glBindVertexArray(vao); glBindFramebuffer(GL_FRAMEBUFFER, porF); glViewport(0, 0, w, h); glClearColor(0, 0, 0, 0); glClearDepth(1); glDepthMask(true); glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT); glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LESS); glDisable(GL_CULL_FACE); glDisable(GL_BLEND); glEnable(GL_MULTISAMPLE); tex(0, blockTextures); tex(1, paint); vox.bind(); porP.use().fv4("uFaceRect", faceRects); draw.run(); bodies.prepare(); bodies.render(); bodies.endFrame(); glBlitNamedFramebuffer(porF, porG, 0, 0, w, h, 0, 0, w, h, GL_COLOR_BUFFER_BIT, GL_NEAREST);
    }
    private boolean icoDirty; /** Refreshes the smaller sizes after new icons were drawn. */ public void iconsDone() { if (icoDirty) { glGenerateTextureMipmap(icoTex); icoDirty = false; } glClearColor(0, 0, 0, 0); }
    /** Saves what is on screen. Call after frame() and before swapping. */
    public void screenshot(java.nio.file.Path file) { ByteBuffer d = ByteBuffer.allocateDirect(W * H * 4); glBindFramebuffer(GL_READ_FRAMEBUFFER, 0); glReadBuffer(GL_BACK); glReadPixels(0, 0, W, H, GL_RGBA, GL_UNSIGNED_BYTE, d); var im = new java.awt.image.BufferedImage(W, H, java.awt.image.BufferedImage.TYPE_INT_RGB); for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) { int i = (x + (H - 1 - y) * W) * 4; im.setRGB(x, y, (d.get(i) & 255) << 16 | (d.get(i + 1) & 255) << 8 | d.get(i + 2) & 255); } try { java.nio.file.Files.createDirectories(file.toAbsolutePath().getParent()); javax.imageio.ImageIO.write(im, "png", file.toFile()); } catch (java.io.IOException e) { Log.error("screenshot", e); } }
    public int width() { return W; } public int height() { return H; }
}
