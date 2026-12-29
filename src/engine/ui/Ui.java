package engine.ui;
import static org.lwjgl.opengl.GL46C.*;
import engine.gfx.Gpu; import java.awt.*; import java.awt.font.*; import java.awt.image.BufferedImage; import java.nio.*; import java.util.*;

/** Immediate-mode 2D drawing: rounded panels, text at any size, icons, soft shadows. Coordinates are pixels from the top left, scaled by scale. */
public final class Ui {
    private final Gpu.Prog p = Gpu.prog("", "ui.vert", "ui.frag"); private final Gpu.Stream buf = new Gpu.Stream(80 * 16000); private ByteBuffer b = buf.next(); private int n; private final int atlas, AS = 2048; private int ax = 1, ay = 1, ah; private record G(float u0, float v0, float u1, float v1, int w, int h, int ox, int oy, float adv) { } private final HashMap<Long, G> glyphs = new HashMap<>(); private final HashMap<Integer, FontMetrics> metrics = new HashMap<>(); private final Graphics2D probe = new BufferedImage(8, 8, BufferedImage.TYPE_BYTE_GRAY).createGraphics(); private final HashMap<Integer, Font> fonts = new HashMap<>();
    public int icons, picture, /** A second picture, drawn with chart(). */ picture2, /** A third one, drawn with cave(). */ picture3, /** A figure with a clear background, drawn with portrait(). */ portrait; public float w, h; private final float[] clip = {0, 0, 1e6f, 1e6f}; public float alpha = 1; private float mul = 1; private final String[] family = new String[2]; private final java.util.List<int[]> batches = new ArrayList<>();
    public Ui() { atlas = Gpu.tex(GL_R8, AS, AS, 1, GL_LINEAR, GL_CLAMP_TO_EDGE); glClearTexImage(atlas, 0, GL_RED, GL_UNSIGNED_BYTE, (ByteBuffer) null); Set<String> have = new HashSet<>(Arrays.asList(GraphicsEnvironment.getLocalGraphicsEnvironment().getAvailableFontFamilyNames())); family[0] = pick(have, "Segoe UI Semibold", "Segoe UI", "SansSerif"); family[1] = pick(have, "Palatino Linotype", "Constantia", "Georgia", "Serif"); probe.setRenderingHint(RenderingHints.KEY_FRACTIONALMETRICS, RenderingHints.VALUE_FRACTIONALMETRICS_ON); }
    private static String pick(Set<String> h, String... f) { for (String s : f) if (h.contains(s)) return s; return f[f.length - 1]; }
    private Font font(int face, int px) { return fonts.computeIfAbsent(face << 16 | px, k -> new Font(family[face], face == 1 ? Font.BOLD : Font.PLAIN, px)); }
    private G glyph(int face, int px, char c) {
        long k = (long) face << 40 | (long) px << 20 | c; G g = glyphs.get(k); if (g != null) return g; Font f = font(face, px); FontRenderContext frc = new FontRenderContext(null, true, true); GlyphVector gv = f.createGlyphVector(frc, new char[]{c}); Rectangle r = gv.getPixelBounds(frc, 0, 0); float adv = gv.getGlyphMetrics(0).getAdvanceX(); if (r.width <= 0 || r.height <= 0) { g = new G(0, 0, 0, 0, 0, 0, 0, 0, adv); glyphs.put(k, g); return g; }
        int gw = r.width + 2, gh = r.height + 2; if (ax + gw >= AS) { ax = 1; ay += ah + 1; ah = 0; } if (ay + gh >= AS) { glyphs.clear(); ax = ay = 1; ah = 0; } BufferedImage im = new BufferedImage(gw, gh, BufferedImage.TYPE_BYTE_GRAY); Graphics2D q = im.createGraphics(); q.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON); q.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON); q.setColor(Color.WHITE); q.drawGlyphVector(gv, 1 - r.x, 1 - r.y); q.dispose(); byte[] d = ((java.awt.image.DataBufferByte) im.getRaster().getDataBuffer()).getData(); ByteBuffer bb = ByteBuffer.allocateDirect(d.length); bb.put(d).flip(); glPixelStorei(GL_UNPACK_ALIGNMENT, 1); glTextureSubImage2D(atlas, 0, ax, ay, gw, gh, GL_RED, GL_UNSIGNED_BYTE, bb); glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
        g = new G(ax / (float) AS, ay / (float) AS, (ax + gw) / (float) AS, (ay + gh) / (float) AS, gw, gh, r.x - 1, r.y - 1, adv); glyphs.put(k, g); ax += gw + 1; ah = Math.max(ah, gh); return g;
    }
    private static int abgr(int c, float a) { return c >> 16 & 255 | c & 0xff00 | (c & 255) << 16 | (int) ((c >>> 24) * Math.max(0, Math.min(1, a))) << 24; }
    /** Starts a frame. s scales every coordinate, so layouts are written for a fixed virtual height. */
    public void begin(int pw, int ph, float s) { mul = s; w = pw / s; h = ph / s; clip(0, 0, 1e5f, 1e5f); alpha = veil = 1; }
    /** Over the alpha of single things: how clearly a whole group is drawn. */ public float veil = 1;
    public float scale() { return mul; }
    public void clip(float x, float y, float cw, float ch) { clip[0] = x * mul; clip[1] = y * mul; clip[2] = (x + cw) * mul; clip[3] = (y + ch) * mul; } public void noClip() { clip(0, 0, 1e5f, 1e5f); }
    private void q(float x, float y, float qw, float qh, float u0, float v0, float u1, float v1, int c0, int c1, float rad, float brd, int kind) { if (n >= 16000) return; b.putFloat(x).putFloat(y).putFloat(qw).putFloat(qh).putFloat(u0).putFloat(v0).putFloat(u1).putFloat(v1).putInt(abgr(c0, alpha * veil)).putInt(abgr(c1, alpha * veil)).putFloat(rad).putFloat(brd).putFloat(clip[0]).putFloat(clip[1]).putFloat(clip[2]).putFloat(clip[3]).putInt(kind).putInt(0).putInt(0).putInt(0); n++; }
    /** Cut brass trim, woven fill and bright corner inlays. */
    public void trim(float x,float y,float w,float h,int base,int rim,float notch) {
        q(x*mul,y*mul,w*mul,h*mul,0,0,1,1,base,rim,notch*mul,mul,16);
    }
    public void streak(float x,float y,float dx,float dy,float radius,int color) {
        q(x*mul,y*mul,dx*mul,dy*mul,0,0,1,1,color,0,radius*mul,0,17);
    }
    public void panel(float x, float y, float pw, float ph, float rad, int fill, int border, float bw) { q(x * mul, y * mul, pw * mul, ph * mul, 0, 0, 1, 1, fill, border, rad * mul, bw * mul, 0); }
    // ------------------------------------------------------------------ painted parts, see engine.gfx.Pictures
    private static final int SKIN = 1024; private int skin; private final HashMap<String, float[]> parts = new HashMap<>(); /** Is there a painted part of this name? */ public boolean has(String part) { return parts.containsKey(part); }
    /** Hands over the painted parts of the interface. Each is kept at the same size inside and drawn in its own proportions. */
    public void skin(java.util.List<String> names, java.util.List<engine.gfx.Pictures.Img> pics) {
        if (skin != 0) glDeleteTextures(skin); parts.clear(); skin = 0; if (names.isEmpty()) return; skin = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_RGBA8, SKIN, SKIN, names.size(), 8, GL_LINEAR, GL_CLAMP_TO_EDGE); glPixelStorei(GL_UNPACK_ALIGNMENT, 4); for (int i = 0; i < names.size(); i++) { engine.gfx.Pictures.Img a = pics.get(i); parts.put(names.get(i), new float[]{i, a.w, a.h}); int s = SKIN; for (int m = 0; m < 8; m++, s /= 2) { a = engine.gfx.Pictures.scale(a, s, s); ByteBuffer d = org.lwjgl.system.MemoryUtil.memAlloc(s * s * 4); for (int c : bled(a)) d.put((byte) (c >> 16)).put((byte) (c >> 8)).put((byte) c).put((byte) (c >>> 24)); d.flip(); glTextureSubImage3D(skin, m, 0, 0, i, s, s, 1, GL_RGBA, GL_UNSIGNED_BYTE, d); org.lwjgl.system.MemoryUtil.memFree(d); } } glTextureParameterf(skin, GL_TEXTURE_MAX_ANISOTROPY, 8);
    }
    /** Clear spots beside painted ones take their colour, so that no dark line shows around the part. */ private static int[] bled(engine.gfx.Pictures.Img a) { int[] o = a.p.clone(); for (int i = 0; i < o.length; i++) if (o[i] >>> 24 == 0) { int x = i % a.w; int[] n = {x > 0 ? i - 1 : i, x < a.w - 1 ? i + 1 : i, i >= a.w ? i - a.w : i, i < o.length - a.w ? i + a.w : i}; for (int j : n) if (a.p[j] >>> 24 != 0) { o[i] = a.p[j] & 0xffffff; break; } } return o; }
    /** Draws a painted part at any size: its corners keep their shape, the sides and the middle stretch. False if there is no such part. */
    public boolean part(String name, float x, float y, float pw, float ph, int tint) {
        float[] s = parts.get(name); if (s == null) return false; float k = Math.min(pw / s[1], ph / s[2]), c = .27f * Math.min(s[1], s[2]), cu = c / s[1], cv = c / s[2], d = c * k; float[] X = {x, x + d, x + pw - d, x + pw}, Y = {y, y + d, y + ph - d, y + ph}, U = {0, cu, 1 - cu, 1}, V = {0, cv, 1 - cv, 1}; for (int j = 0; j < 3; j++) for (int i = 0; i < 3; i++) skinned(X[i], Y[j], X[i + 1] - X[i], Y[j + 1] - Y[j], U[i], V[j], U[i + 1], V[j + 1], tint, (int) s[0]); return true;
    }
    /** Draws a painted part as it is, only its left share of the width. */
    public boolean image(String name, float x, float y, float pw, float ph, float share, int tint) { float[] s = parts.get(name); if (s == null) return false; share = Math.max(0, Math.min(1, share)); if (share > 0) skinned(x, y, pw * share, ph, 0, 0, share, 1, tint, (int) s[0]); return true; }
    /** Width of a part divided by its height. */ public float shape(String name) { float[] s = parts.get(name); return s == null ? 1 : s[1] / s[2]; }
    private void skinned(float x, float y, float pw, float ph, float u0, float v0, float u1, float v1, int tint, int layer) { if (pw <= 0 || ph <= 0) return; int was = n; q(x * mul, y * mul, pw * mul, ph * mul, u0, v0, u1, v1, tint, 0, 0, 0, 13); if (n > was) b.putInt(b.position() - 12, layer); }
    public void rect(float x, float y, float pw, float ph, float rad, int fill) { panel(x, y, pw, ph, rad, fill, 0, 0); }
    public void gradient(float x, float y, float pw, float ph, float rad, int top, int bottom) { q(x * mul, y * mul, pw * mul, ph * mul, 0, 0, 1, 1, top, bottom, rad * mul, 0, 6); }
    public void shadow(float x, float y, float pw, float ph, float rad, float blur, int c) { q(x * mul, y * mul, pw * mul, ph * mul, 0, 0, 1, 1, c, 0, rad * mul, blur * mul, 3); }
    public void icon(int cell, float x, float y, float s, int tint) { int per = 32; float u = (cell % per) / (float) per, v = (cell / per) / (float) per, e = 1f / per; q(x * mul, y * mul, s * mul, s * mul, u, v + e, u + e, v, tint, 0, 0, 0, 2); }
    public void picture(float x, float y, float pw, float ph, float rad, float u0, float v0, float u1, float v1, int tint) { q(x * mul, y * mul, pw * mul, ph * mul, u0, v0, u1, v1, tint, 0, rad * mul, 0, 4); }
    public void cave(float x, float y, float pw, float ph, float rad, float u0, float v0, float u1, float v1, int tint) { q(x * mul, y * mul, pw * mul, ph * mul, u0, v0, u1, v1, tint, 0, rad * mul, 0, 12); }
    public void chart(float x, float y, float pw, float ph, float rad, float u0, float v0, float u1, float v1, int tint) { q(x * mul, y * mul, pw * mul, ph * mul, u0, v0, u1, v1, tint, 0, rad * mul, 0, 8); }
    public void portrait(float x, float y, float pw, float ph, int tint) { q(x * mul, y * mul, pw * mul, ph * mul, 0, 1, 1, 0, tint, 0, 0, 0, 9); }
    /** Soft light behind an item, power 0 to 1; near 1 with slowly turning rays. */
    public void glow(float x, float y, float s, int rgb, float power, double time) { q(x * mul, y * mul, s * mul, s * mul, 0, 0, 1, 1, 0xff000000 | rgb, 0, power, (float) (time % 1000), 10); }
    /** A shine that passes over an icon now and then. */
    public void shine(int cell, float x, float y, float s, int rgb, float power, double time) { int per = 32; float u = (cell % per) / (float) per, v = (cell / per) / (float) per, e = 1f / per; q(x * mul, y * mul, s * mul, s * mul, u, v + e, u + e, v, 0xff000000 | rgb, 0, power, (float) (time % 1000), 11); }
    public void ring(float cx, float cy, float r, float width, float share, int on, int off) { q((cx - r) * mul, (cy - r) * mul, r * 2 * mul, r * 2 * mul, 0, 0, 1, 1, on, off, share, width * mul, 5); }
    /** A soft heart, filled from 0 to 1; line is the outline's share of the half width; metal hearts have a shine that passes over them (shine from -2 to 2). */
    public void heart(float x, float y, float s, float fill, int body, int outline, float line, boolean metal, float shine) { q(x * mul, y * mul, s * mul, s * mul, 0, shine, 1, shine, body, outline, Math.max(0, Math.min(1, fill)), line + (metal ? 1 : 0), 7); }
    /** Changes every text before it is drawn, for example to put in the names of keys. */ public java.util.function.UnaryOperator<String> words = s -> s;
    public float width(String s, float size, int face) { s = words.apply(s); int px = Math.max(6, Math.round(size * mul)); float t = 0; for (int i = 0; i < s.length(); i++) t += glyph(face, px, s.charAt(i)).adv; return t / mul; }
    /** Draws text with its baseline at y. align 0 left, .5 centre, 1 right. */
    public void text(String s, float x, float y, float size, int col, float align, int face) { s = words.apply(s); int px = Math.max(6, Math.round(size * mul)); float cx = x * mul - (align == 0 ? 0 : width(s, size, face) * mul * align), by = Math.round(y * mul); for (int i = 0; i < s.length(); i++) { G g = glyph(face, px, s.charAt(i)); if (g.w > 0) q(Math.round(cx) + g.ox, by + g.oy, g.w, g.h, g.u0, g.v0, g.u1, g.v1, col, 0, 0, 0, 1); cx += g.adv; } }
    public void label(String s, float x, float y, float size, int col, float align, int face) { text(s, x, y + size * .07f, size, (col >>> 24) * 3 / 4 << 24 | 0x101018, align, face); text(s, x, y, size, col, align, face); }
    public float wrap(String s, float x, float y, float max, float size, int col, int face) { s = words.apply(s); StringBuilder l = new StringBuilder(); for (String wd : s.split(" ")) { if (l.length() > 0 && width(l + " " + wd, size, face) > max) { text(l.toString(), x, y, size, col, 0, face); y += size * 1.35f; l.setLength(0); } if (l.length() > 0) l.append(' '); l.append(wd); } if (l.length() > 0) { text(l.toString(), x, y, size, col, 0, face); y += size * 1.35f; } return y; }
    /** The illustrated deck has smaller layers than the resizable interface skin. */
    public int cards;
    public void card(int layer, float x, float y, float w, float h, float art, int foil, boolean full, int state) {
        q(x * mul, y * mul, w * mul, h * mul, layer, state, layer, state, -1, foil, full ? mul : -mul, art, 14);
    }
    public void medallion(int layer, float cx, float cy, float r, int tint) {
        q((cx-r) * mul, (cy-r) * mul, 2*r*mul, 2*r*mul, 0, 0, 1, 1, tint, 0, r*mul, layer, 15);
    }
    public void flush(int pw, int ph) { if (n > 0) { p.use().f("uSize", pw, ph); buf.bind(14); glBindTextureUnit(0, atlas); if (icons != 0) glBindTextureUnit(1, icons); if (picture != 0) glBindTextureUnit(2, picture); if (picture2 != 0) glBindTextureUnit(3, picture2); if (portrait != 0) glBindTextureUnit(4, portrait); if (picture3 != 0) glBindTextureUnit(5, picture3); if (skin != 0) glBindTextureUnit(6, skin); if (cards != 0) glBindTextureUnit(7, cards); glEnable(GL_BLEND); glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA); glDisable(GL_DEPTH_TEST); glDisable(GL_CULL_FACE); glDrawArrays(GL_TRIANGLES, 0, n * 6); glDisable(GL_BLEND); } n = 0; b = buf.next(); }
}
