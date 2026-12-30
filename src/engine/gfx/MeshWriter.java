package engine.gfx;

import java.util.Arrays;

/**
 * Builds geometry in the engine's packed formats. A game's mesher extends this and calls V/tri/box/frustum/leaf and so on.
 * Vertex: 7 ints. Grass tuft: 4 ints. Leaf card: 5 ints. The matching decoders are in res/shaders/common.glsl.
 */
public abstract class MeshWriter {
    /** How a surface is shaded. */
    public static final int F_GROUND = 0, F_BLOCK = 1, F_CRYSTAL = 2, F_PLAIN = 3, F_BARK = 4, F_LAVA = 5, F_CUT = 6, F_WATER = 7, F_FALL = 8, F_GLASS = 9;
    public static final int VERT = 7, TUFT = 4, CARD = 5;

    public static final class Buf {
        public int[] a; public int n; public Buf(int c) { a = new int[c]; }
        public void need(int k) { if (n + k > a.length) a = Arrays.copyOf(a, Math.max(a.length * 2, n + k)); }
        public int[] out() { return Arrays.copyOf(a, n); }
    }
    protected final Buf v = new Buf(1 << 18), si = new Buf(1 << 17), ci = new Buf(1 << 13), wi = new Buf(1 << 13), g = new Buf(1 << 16), l = new Buf(1 << 17);
    protected float[] vf = new float[1 << 17]; // position and normal of every vertex written so far
    /** Index list that tri() appends to: si solid, ci cut-out, wi water. */
    protected Buf cur = si; protected float scale = 1024; protected int capLayer;
    /** Current light (sky, warm, cool; 0..1) used by the shape helpers. */
    protected double ls = 1, lw, lc;
    protected void lightAt(double x, double y, double z) { }
    /** Starts a new mesh. Positions are stored in 1/posScale steps and may range from -4 to 65535 / posScale - 4. */
    protected final void begin(float posScale) { v.n = si.n = ci.n = wi.n = g.n = l.n = 0; cur = si; scale = posScale; }

    // ------------------------------------------------------------ packing
    /** Heights are stored in steps of 1 / YS, so meshes reach up to 546 m. */ public static final int YS = 120;
    protected static int u8(double f) { return f <= 0 ? 0 : f >= 1 ? 255 : (int) (f * 255 + .5); }
    protected static int s8(double f) { return (f <= -1 ? -127 : f >= 1 ? 127 : (int) Math.round(f * 127)) & 255; }
    protected static int oct(double x, double y, double z) { double s = Math.abs(x) + Math.abs(y) + Math.abs(z); if (s < 1e-9) { y = 1; s = 1; } x /= s; z /= s; if (y < 0) { double ox = (1 - Math.abs(z)) * (x >= 0 ? 1 : -1); z = (1 - Math.abs(x)) * (z >= 0 ? 1 : -1); x = ox; } return ((int) Math.round(x * 32767) & 0xffff) | ((int) Math.round(z * 32767) & 0xffff) << 16; }
    protected static int rgb(double r, double gg, double b) { return (r <= 0 ? 0 : r >= 255 ? 255 : (int) r) | (gg <= 0 ? 0 : gg >= 255 ? 255 : (int) gg) << 8 | (b <= 0 ? 0 : b >= 255 ? 255 : (int) b) << 16; }
    protected static int hex(int c) { return (c >> 16 & 255) | (c & 0xff00) | (c & 255) << 16; }
    protected int pxy(double x, double y) { return ((int) Math.round((x + 4) * scale) & 0xffff) | ((int) Math.round(Math.max(0, y) * YS) & 0xffff) << 16; }
    protected int pz(double z) { return (int) Math.round((z + 4) * scale) & 0xffff; }

    /** 128 while something is written that only stands in for a model from afar (see mesh.vert). */ protected int stand;
    protected int V(double x, double y, double z, double nx, double ny, double nz, int flag, int col, double em, int layer, int mat, double ls, double lw, double lc, double ao, double tu, double tv) {
        v.need(7); int n = v.n / 7; int[] a = v.a; int o = v.n; a[o] = pxy(x, y); a[o + 1] = pz(z) | (flag | stand) << 16 | layer << 24; a[o + 2] = col & 0xffffff | u8(em) << 24; a[o + 3] = mat;
        a[o + 4] = u8(ls) | u8(lw) << 8 | u8(lc) << 16 | u8(ao) << 24; a[o + 5] = oct(nx, ny, nz); a[o + 6] = ((int) Math.round(tu * 16384) & 0xffff) | ((int) Math.round(tv * 16384) & 0xffff) << 16; v.n += 7;
        if (n * 6 + 6 > vf.length) vf = Arrays.copyOf(vf, vf.length * 2); int f = n * 6; vf[f] = (float) x; vf[f + 1] = (float) y; vf[f + 2] = (float) z; vf[f + 3] = (float) nx; vf[f + 4] = (float) ny; vf[f + 5] = (float) nz; return n;
    }
    /** The number the next vertex will get. */ protected int next() { return v.n / VERT; }
    /** Makes room for this many more vertices, written directly into v and vf. */ protected final void room(int more) { v.need(more * 7); int n = (v.n / 7 + more) * 6; if (n > vf.length) vf = Arrays.copyOf(vf, Math.max(n, vf.length * 2)); }
    protected void tri(int a, int b, int c) { Buf q = cur; q.need(3); q.a[q.n++] = a; q.a[q.n++] = b; q.a[q.n++] = c; }
    protected void quad(int a, int b, int c, int d) { tri(a, b, c); tri(a, c, d); }
    protected void leaf(double x, double y, double z, double nx, double ny, double nz, double rnd, int col, int layer, double size, double ls, double lw, double lc, double ao) {
        l.need(5); int o = l.n; int[] a = l.a; a[o] = pxy(x, y); a[o + 1] = pz(z) | u8(rnd) << 16 | u8(size / 6) << 24; a[o + 2] = col & 0xffffff | layer << 24; a[o + 3] = u8(ls) | u8(lw) << 8 | u8(lc) << 16 | u8(ao) << 24; a[o + 4] = oct(nx, ny, nz); l.n += 5;
    }

    /** A tuft of three grass blades standing on ground with the given normal. Write them in mixed order: far away only the first ones of a mesh are drawn. */
    protected void tuft(double x, double y, double z, double nx, double nz, double rnd, int col) {
        g.need(TUFT); int o = g.n, light = u8(ls) | u8(lw) << 8 | u8(lc) << 16 | 0xff000000;
        g.a[o] = pxy(x, y); g.a[o + 1] = pz(z) | s8(nx) << 16 | s8(nz) << 24; g.a[o + 2] = col & 0xffffff | u8(rnd) << 24; g.a[o + 3] = light; g.n += TUFT;
    }

    // ------------------------------------------------------------ primitives
    protected static final double TAU = Math.PI * 2;
    protected void frustum(double ax, double ay, double az, double bx, double by, double bz, double r0, double r1, int n, int layer, int col, int flag, double em, double v0, double v1, boolean cap) {
        double dx = bx - ax, dy = by - ay, dz = bz - az, L = Math.sqrt(dx * dx + dy * dy + dz * dz); if (L < 1e-6) return; dx /= L; dy /= L; dz /= L; double ux, uy, uz; if (Math.abs(dy) > .7) { ux = 1 - dx * dx; uy = -dx * dy; uz = -dx * dz; } else { ux = -dx * dy; uy = 1 - dy * dy; uz = -dy * dz; }
        L = Math.sqrt(ux * ux + uy * uy + uz * uz); ux /= L; uy /= L; uz /= L; double vx = dy * uz - dz * uy, vy = dz * ux - dx * uz, vz = dx * uy - dy * ux; int s0 = next(), mat = 0;
        for (int i = 0; i <= n; i++) { double a = i * TAU / n, c = Math.cos(a), s = Math.sin(a), nx = ux * c + vx * s, ny = uy * c + vy * s, nz = uz * c + vz * s, tu = (flag == F_BARK ? 1.0 : 2.0) * i / n; V(ax + nx * r0, ay + ny * r0, az + nz * r0, nx, ny, nz, flag, col, em, layer, mat, ls, lw, lc, .85, tu, v0); V(bx + nx * r1, by + ny * r1, bz + nz * r1, nx, ny, nz, flag, col, em, layer, mat, ls, lw, lc, 1, tu, v1); }
        for (int i = 0; i < n; i++) { int a = s0 + i * 2; tri(a, a + 2, a + 1); tri(a + 1, a + 2, a + 3); }
        if (cap && r1 > .02) { int la = layer != 0 ? capLayer : 0, c0 = V(bx, by, bz, dx, dy, dz, flag, col, em, la, mat, ls, lw, lc, 1, .5, .5); for (int i = 0; i <= n; i++) { double a = i * TAU / n, c = Math.cos(a), s = Math.sin(a); V(bx + (ux * c + vx * s) * r1, by + (uy * c + vy * s) * r1, bz + (uz * c + vz * s) * r1, dx, dy, dz, flag, col, em, la, mat, ls, lw, lc, 1, .5 + c * .48, .5 + s * .48); } for (int i = 0; i < n; i++) tri(c0, c0 + 1 + i, c0 + 2 + i); }
    }
    protected static int mix(int a, int b, double t) { return rgb((a & 255) + ((b & 255) - (a & 255)) * t, (a >> 8 & 255) + ((b >> 8 & 255) - (a >> 8 & 255)) * t, (a >> 16 & 255) + ((b >> 16 & 255) - (a >> 16 & 255)) * t); }
    protected void dome(double x, double y, double z, double r, double h, int col, int col2, double em) {
        int n = 10, m = 4, s0 = next(); for (int j = 0; j <= m; j++) { double p = j * Math.PI / 2 / m, cr = Math.cos(p) * r, cy = Math.sin(p) * h; for (int i = 0; i <= n; i++) { double a = i * TAU / n, c = Math.cos(a), s = Math.sin(a); V(x + c * cr, y + cy, z + s * cr, c * Math.cos(p), Math.sin(p) + .15, s * Math.cos(p), F_PLAIN, mix(col2, col, j / (double) m), em, 0, 0, ls, lw, lc, 1, 0, 0); } }
        for (int j = 0; j < m; j++) for (int i = 0; i < n; i++) { int a = s0 + j * (n + 1) + i, b = a + n + 1; tri(a, b, a + 1); tri(a + 1, b, b + 1); }
        int c0 = V(x, y + h * .18, z, 0, -1, 0, F_PLAIN, mix(0, col2, .8), em * .7, 0, 0, ls, lw, lc, .8, 0, 0); for (int i = 0; i <= n; i++) { double a = i * TAU / n; V(x + Math.cos(a) * r, y, z + Math.sin(a) * r, 0, -1, 0, F_PLAIN, col2, em * .7, 0, 0, ls, lw, lc, .8, 0, 0); } for (int i = 0; i < n; i++) tri(c0, c0 + 1 + i, c0 + 2 + i);
    }
    protected void shard(double x, double y, double z, double nx, double ny, double nz, double len, double rad, float[] c, double em) {
        double ux, uy, uz; if (Math.abs(ny) > .7) { ux = 1; uy = uz = 0; } else { ux = uz = 0; uy = 1; } double vx = ny * uz - nz * uy, vy = nz * ux - nx * uz, vz = nx * uy - ny * ux, L = Math.sqrt(vx * vx + vy * vy + vz * vz); vx /= L; vy /= L; vz /= L; ux = vy * nz - vz * ny; uy = vz * nx - vx * nz; uz = vx * ny - vy * nx;
        for (int i = 0; i < 5; i++) {
            double[][] p = new double[4][]; for (int k = 0; k < 4; k++) { double a = (i + (k == 1 || k == 2 ? 1 : 0)) * TAU / 5, r = k < 2 ? rad * .8 : rad, h = k < 2 ? -.15 : len * .68, cc = Math.cos(a) * r, s = Math.sin(a) * r; p[k] = new double[]{x + nx * h + ux * cc + vx * s, y + ny * h + uy * cc + vy * s, z + nz * h + uz * cc + vz * s}; }
            double a = (i + .5) * TAU / 5, cc = Math.cos(a), s = Math.sin(a), fx = ux * cc + vx * s, fy = uy * cc + vy * s, fz = uz * cc + vz * s, sh = .82 + .09 * (i * 7 % 3); int col = rgb(c[0] * sh, c[1] * sh, c[2] * sh), cl = rgb(c[0], c[1], c[2]); int[] q = new int[4];
            for (int k = 0; k < 4; k++) q[k] = V(p[k][0], p[k][1], p[k][2], fx, fy, fz, F_CRYSTAL, col, em * (k > 1 ? 1 : .5), 0, 0, ls, lw, lc, 1, 0, 0); quad(q[0], q[1], q[2], q[3]); double tx = fx * .8 + nx * .6, ty = fy * .8 + ny * .6, tz = fz * .8 + nz * .6;
            tri(V(p[3][0], p[3][1], p[3][2], tx, ty, tz, F_CRYSTAL, cl, em, 0, 0, ls, lw, lc, 1, 0, 0), V(p[2][0], p[2][1], p[2][2], tx, ty, tz, F_CRYSTAL, cl, em, 0, 0, ls, lw, lc, 1, 0, 0), V(x + nx * len, y + ny * len, z + nz * len, tx, ty, tz, F_CRYSTAL, mix(cl, 0xffffff, .6), em, 0, 0, ls, lw, lc, 1, 0, 0));
        }
    }
    protected void cross(double x, double y, double z, double w, double h, int layer, int n, double sway, int col, double rot) {
        // Three pairs of leaves can share the same budget as three upright cards.
        // Each pair fans out from the crown, cupping toward the central stem.
        Buf o=cur; cur=ci;
        for(int k=0;k<n;k++){
            double a=rot+k*Math.PI/n, c=Math.cos(a), s=Math.sin(a), r=w*.5;
            double lean=(k%2==0?1:-1)*r*(.33+.17*Math.cos(3*a));
            double high=h*(.89+.11*Math.sin(4*a)), bend=.14*r;
            int m=u8(sway);
            int l=V(x-.63*c*r,y,z-.63*s*r,-c*.42,1,-s*.42,F_CUT,col,0,layer,0,ls,lw,lc,.60,0,1);
            int e=V(x+.63*c*r,y,z+.63*s*r,c*.42,1,s*.42,F_CUT,col,0,layer,0,ls,lw,lc,.60,1,1);
            int t=V(x+r*c-s*lean,y+high*.92,z+r*s+c*lean,c*.7-s*.2,.8,s*.7+c*.2,F_CUT,col,0,layer,m,ls,lw,lc,.94,1,0);
            int u=V(x-r*c-s*lean,y+high,z-r*s+c*lean,-c*.7-s*.2,.8,-s*.7+c*.2,F_CUT,col,0,layer,m,ls,lw,lc,1,0,0);
            int v0=V(x+s*bend,y,z-c*bend,0,1,0,F_CUT,col,0,layer,0,ls,lw,lc,.56,.5,1);
            int v1=V(x-s*(lean-bend),y+high*1.045,z+c*(lean-bend),s*.28,1,-c*.28,F_CUT,col,0,layer,m,ls,lw,lc,1,.5,0);
            quad(l,v0,v1,u); quad(v0,e,t,v1);
        }
        cur=o;
    }
    // corner tables shared by every box face: +x -x +y -y +z -z
    protected static final int[][] DIR = {{1, 0, 0}, {-1, 0, 0}, {0, 1, 0}, {0, -1, 0}, {0, 0, 1}, {0, 0, -1}};
    protected static void corner(int f, double u, double w, double[] o) { switch (f) { case 0 -> { o[0] = 1; o[2] = 1 - u; o[1] = w; } case 1 -> { o[0] = 0; o[2] = u; o[1] = w; } case 2 -> { o[1] = 1; o[0] = u; o[2] = 1 - w; } case 3 -> { o[1] = 0; o[0] = u; o[2] = w; } case 4 -> { o[2] = 1; o[0] = u; o[1] = w; } default -> { o[2] = 0; o[0] = 1 - u; o[1] = w; } } }
    protected final double[] co = new double[3];
    /** An axis-aligned box inside voxel (x,y,z). Texture coordinates follow the block grid; skip is a bit mask of faces to leave out. */
    protected void box(double x, double y, double z, double x0, double y0, double z0, double x1, double y1, double z1, int[] lay, int col, int flag, double em, int skip, boolean lit) {
        for (int f = 0; f < 6; f++) {
            if ((skip >> f & 1) != 0) continue; int[] n = DIR[f], q = new int[4]; int la = lay == null ? 0 : lay[f == 2 ? 0 : f == 3 ? 2 : 1];
            for (int k = 0; k < 4; k++) { double u = k == 1 || k == 2 ? 1 : 0, w = k > 1 ? 1 : 0; corner(f, u, w, co); double px = x0 + (x1 - x0) * co[0], py = y0 + (y1 - y0) * co[1], pz = z0 + (z1 - z0) * co[2], tu = f < 2 ? (f == 0 ? 1 - pz : pz) : f == 5 ? 1 - px : px, tv = f == 2 ? pz : f == 3 ? 1 - pz : 1 - py; if (lit) lightAt(x + px + n[0] * .3, y + py + n[1] * .3, z + pz + n[2] * .3); q[k] = V(x + px, y + py, z + pz, n[0], n[1], n[2], flag, col, em, la, 0x0f, ls, lw, lc, 1, tu, tv); } quad(q[0], q[1], q[2], q[3]);
        }
    }

    /** Makes solid triangles that no daylight reaches a mesh of their own (MeshData.deep). */ protected boolean parts;
    /** Leaves those triangles out altogether, for land that is only seen from afar. */ protected boolean shallow;
    /** Does takeDark and compact at once. */ public interface Finisher { MeshData finish(boolean shallow, int[] v, int vn, int[] solid, int sn, int[] cut, int cn, int[] water, int wn); }
    /** Set by the game when it has a faster one than Java. */ public static volatile Finisher finisher;
    /** Takes the dark triangles out of the solid list. */
    private MeshData takeDark() {
        int lit = 0, n = 0, k = 0; int[] to = new int[v.n / VERT]; Buf dv = new Buf(shallow ? 0 : v.n / 2 + VERT * 3), di = new Buf(shallow ? 0 : si.n);
        for (int t = 0; t < si.n; t += 3) {
            int a = si.a[t], b = si.a[t + 1], c = si.a[t + 2];
            if (((v.a[a * VERT + 4] | v.a[b * VERT + 4] | v.a[c * VERT + 4]) & 255) != 0) { si.a[lit++] = a; si.a[lit++] = b; si.a[lit++] = c; continue; }
            if (shallow) continue;
            for (k = 0; k < 3; k++) { int q = si.a[t + k]; if (to[q] == 0) { to[q] = ++n; dv.need(VERT); System.arraycopy(v.a, q * VERT, dv.a, dv.n, VERT); dv.n += VERT; } di.a[di.n++] = to[q] - 1; }
        }
        si.n = lit; if (n == 0) return null; MeshData m = new MeshData(); m.dark = true; m.v = dv.out(); m.nv = n; m.i = di.out(); m.nSolid = di.n; m.g = m.l = new int[0]; heights(m); m.y1 += 1; return m;
    }
    /** Drops vertices nobody uses any more. */
    private void compact() {
        int[] to = new int[v.n / VERT]; for (Buf b : new Buf[]{si, ci, wi}) for (int t = 0; t < b.n; t++) to[b.a[t]] = 1; int n = 0;
        for (int q = 0; q < to.length; q++) if (to[q] != 0) { if (n != q) System.arraycopy(v.a, q * VERT, v.a, n * VERT, VERT); to[q] = n++; } v.n = n * VERT;
        for (Buf b : new Buf[]{si, ci, wi}) for (int t = 0; t < b.n; t++) b.a[t] = to[b.a[t]];
    }
    private static void heights(MeshData m) { int lo = 0xffff, hi = 0; for (int i = 0; i < m.v.length; i += VERT) { int y = m.v[i] >>> 16; lo = Math.min(lo, y); hi = Math.max(hi, y); } m.y0 = lo / (float) YS; m.y1 = hi / (float) YS; }
    protected final MeshData finish() {
        Finisher fast = finisher; MeshData m = parts && fast != null ? fast.finish(shallow, v.a, v.n, si.a, si.n, ci.a, ci.n, wi.a, wi.n) : null; if (m != null) { if (m.deep != null) { heights(m.deep); m.deep.y1 += 1; } return rest(m); }
        MeshData deep = null; if (parts) { deep = takeDark(); compact(); } m = new MeshData(); m.deep = deep; m.v = v.out(); m.nv = v.n / VERT; m.nSolid = si.n; m.nCut = ci.n; m.nWater = wi.n; m.i = new int[si.n + ci.n + wi.n];
        System.arraycopy(si.a, 0, m.i, 0, si.n); System.arraycopy(ci.a, 0, m.i, si.n, ci.n); System.arraycopy(wi.a, 0, m.i, si.n + ci.n, wi.n); return rest(m);
    }
    private MeshData rest(MeshData m) {
        m.g = g.out(); m.ng = g.n / TUFT; m.l = l.out(); m.nl = l.n / CARD; heights(m); for (int i = 0; i < l.n; i += CARD) m.y1 = Math.max(m.y1, (l.a[i] >>> 16) / (float) YS + 1.5f); m.y0 = Math.min(m.y0, m.y1); m.y1 += 1; return m;
    }

}
