package hp;
import static hp.Blocks.*;
import engine.gfx.MeshData;
import engine.gfx.MeshWriter;
import java.util.Arrays;

/**
 * Turns voxels into geometry. Natural ground becomes blocks, or a smooth surface (surface nets over the density field) when Blocks.CUBIC is off. Building blocks keep
 * crisp shapes, and plants, leaves, grass and crystals are added on top. Also flood-fills sky, warm and cool light. One instance per worker thread.
 */
public final class Mesher extends MeshWriter {
    static final int RS = 64, P = 16, RZ = RS * H, W = CS + 2, C = CS + 1; // region size, padding, z stride, density window, cells
    static final int TUFTS = 14;
    final Gen gen; final Noise N;
    final short[] R = new short[RS * RS * H]; final byte[] RD = new byte[RS * RS * H], sky = new byte[RS * RS * H], warm = new byte[RS * RS * H], cool = new byte[RS * RS * H];
    final int[] top = new int[RS * RS], low = new int[RS * RS]; int[] Q = new int[1 << 20]; final float[] ED = new float[W * W * H]; final int[] VI = new int[C * C * H]; byte[][] tints = new byte[9][]; /** Level of open water per column (0 = dry), its current and white water. */ final float[] LV = new float[RS * RS], FX = new float[RS * RS], FZ = new float[RS * RS], FO = new float[RS * RS];
    public Mesher(Gen g) { gen = g; N = g.N; capLayer = X_LOGTOP; }

    // ------------------------------------------------------------ light
    private void push(int qt) { if (qt >= Q.length) Q = Arrays.copyOf(Q, Q.length * 2); }
    private void spread(byte[] A, int qt) {
        int qh = 0;
        while (qh < qt) {
            int i = Q[qh++], L = A[i] - 1; if (L < 1) continue; int c = i >> HB, y = i & H - 1, x = c & 63, z = c >> 6; if (qt + 6 >= Q.length) Q = Arrays.copyOf(Q, Q.length * 2);
            if (y < H - 1 && A[i + 1] < L && !LOP[R[i + 1] & 0xffff]) { A[i + 1] = (byte) L; Q[qt++] = i + 1; } if (y > 0 && A[i - 1] < L && !LOP[R[i - 1] & 0xffff]) { A[i - 1] = (byte) L; Q[qt++] = i - 1; }
            if (x > 0 && A[i - H] < L && !LOP[R[i - H] & 0xffff]) { A[i - H] = (byte) L; Q[qt++] = i - H; } if (x < RS - 1 && A[i + H] < L && !LOP[R[i + H] & 0xffff]) { A[i + H] = (byte) L; Q[qt++] = i + H; }
            if (z > 0 && A[i - RZ] < L && !LOP[R[i - RZ] & 0xffff]) { A[i - RZ] = (byte) L; Q[qt++] = i - RZ; } if (z < RS - 1 && A[i + RZ] < L && !LOP[R[i + RZ] & 0xffff]) { A[i + RZ] = (byte) L; Q[qt++] = i + RZ; }
        }
    }
    void light() {
        if (Core.on) { Core.light(R, sky, warm, cool, top, low); return; }
        Arrays.fill(sky, (byte) 0); Arrays.fill(warm, (byte) 0); Arrays.fill(cool, (byte) 0); int[] em = new int[256]; int en = 0;
        for (int c = 0; c < RS * RS; c++) {
            int b = c * H, y = H - 1; while (y >= 0 && R[b + y] == 0) y--; top[c] = y; Arrays.fill(sky, b + y + 1, b + H, (byte) 15); int L = 15;
            while (y >= 0) { int t = R[b + y] & 0xffff; if (LOP[t]) break; L -= ATT[t & 255]; if (L <= 0) break; sky[b + y] = (byte) L; y--; } low[c] = y + 1; for (int q = y, lim = SEA + 14; q > lim; ) { while (q > lim && LOP[R[b + q] & 0xffff]) q--; int e = q; while (q > lim - 40 && q > 0 && !LOP[R[b + q] & 0xffff]) q--; if (e - q >= 26) for (int k = q + 1; k <= e; k++) if (sky[b + k] < 11) sky[b + k] = 11; } /* open air under a floating isle gets light from the sides */
            for (int k = top[c]; k >= 0; k--) { int t = R[b + k] & 255; if (t > 15 && (t == LIB || t == LIB_X || t == LIB_Z)) t = what(R[b + k]); if (t > 15 && (EMW[t] | EMC[t]) != 0) { if (en == em.length) em = Arrays.copyOf(em, en * 2); em[en++] = b + k; } }
        }
        int qt = 0;
        for (int z = 0; z < RS; z++) for (int x = 0; x < RS; x++) {
            int c = x + z * RS, b = c * H, t = Math.max(Math.max(x > 0 ? top[c - 1] : 0, x < RS - 1 ? top[c + 1] : 0), Math.max(z > 0 ? top[c - RS] : 0, z < RS - 1 ? top[c + RS] : 0));
            for (int y = low[c]; y <= t; y++) { int i = b + y, L = sky[i] - 1; if (L < 1) continue; if ((x > 0 && sky[i - H] < L && !LOP[R[i - H] & 0xffff]) || (x < RS - 1 && sky[i + H] < L && !LOP[R[i + H] & 0xffff]) || (z > 0 && sky[i - RZ] < L && !LOP[R[i - RZ] & 0xffff]) || (z < RS - 1 && sky[i + RZ] < L && !LOP[R[i + RZ] & 0xffff])) { push(qt); Q[qt++] = i; } }
        }
        spread(sky, qt);
        qt = 0; for (int k = 0; k < en; k++) { int e = EMW[what(R[em[k]])]; if (e > 0) { warm[em[k]] = (byte) e; push(qt); Q[qt++] = em[k]; } } if (qt > 0) spread(warm, qt);
        qt = 0; for (int k = 0; k < en; k++) { int e = EMC[what(R[em[k]])]; if (e > 0) { cool[em[k]] = (byte) e; push(qt); Q[qt++] = em[k]; } } if (qt > 0) spread(cool, qt);
    }
    /** Averages light of the open voxels around a point (chunk-local block coordinates). */
    @Override protected void lightAt(double x, double y, double z) {
        int s = 0, w = 0, c = 0, n = 0, x0 = (int) Math.floor(x + P - .5), y0 = (int) Math.floor(y - .5), z0 = (int) Math.floor(z + P - .5);
        for (int k = 0; k < 8; k++) { int yy = y0 + (k >> 1 & 1); if (yy < 0 || yy >= H) continue; int i = yy + H * (x0 + (k & 1) + RS * (z0 + (k >> 2))); if (!LOP[R[i] & 0xffff]) { s += sky[i]; w += warm[i]; c += cool[i]; n++; } }
        if (n > 0) { double q = 1.0 / (n * 15); ls = s * q; lw = w * q; lc = c * q; } else ls = lw = lc = 0;
    }
    int occ(double x, double y, double z) { int yy = Math.max(0, Math.min(H - 1, (int) Math.floor(y))); return LOP[R[yy + H * ((int) Math.floor(x) + RS * (int) Math.floor(z))] & 0xffff] ? 1 : 0; }

    // ------------------------------------------------------------ smooth density helpers
    float dn(int i) { int t = R[i] & 0xffff, d = RD[i]; if (KV[t] == K_SMOOTH) return d < 1 ? 1 : d; return d < -127 ? -127 : d > -1 ? -1 : d; }
    double dtri(double x, double y, double z) {
        int ix = (int) Math.floor(x), iy = Math.max(0, Math.min(H - 2, (int) Math.floor(y))), iz = (int) Math.floor(z), i = iy + H * (ix + RS * iz); double fx = x - ix, fy = Math.max(0, Math.min(1, y - iy)), fz = z - iz;
        double a = dn(i) * (1 - fy) + dn(i + 1) * fy, b = dn(i + H) * (1 - fy) + dn(i + H + 1) * fy, c = dn(i + RZ) * (1 - fy) + dn(i + RZ + 1) * fy, d = dn(i + RZ + H) * (1 - fy) + dn(i + RZ + H + 1) * fy; return (a * (1 - fx) + b * fx) * (1 - fz) + (c * (1 - fx) + d * fx) * fz;
    }
    /** Height of the smooth ground surface just under voxel y of a column. */
    double groundY(int rb, int y) { if (CUBIC) return y; double d1 = dn(rb + y - 1), d0 = dn(rb + y); return d1 <= 0 || d0 > 0 ? y : y - .5 + d1 / (d1 - d0); }
    static final int[] EA = {0, 2, 4, 6, 0, 1, 4, 5, 0, 1, 2, 3}, EB = {1, 3, 5, 7, 2, 3, 6, 7, 4, 5, 6, 7};
    int tr, tg, tb; void tintAt(int rx, int rz) { byte[] t = tints[((rx + 16) >> 5) + ((rz + 16) >> 5) * 3]; int i = ((rx + 16 & 31) + (rz + 16 & 31) * CS) * 3; tr = t[i] & 255; tg = t[i + 1] & 255; tb = t[i + 2] & 255; }

    // ------------------------------------------------------------ chunk mesh
    public MeshData mesh(Chunk[] ck) { return mesh(ck, true); }
    /** The mesh of ck[4]; the others are its neighbours. deep: with everything that lies in the dark, which only matters near the camera. */
    public MeshData mesh(Chunk[] ck, boolean deep) {
        Chunk me = ck[4]; for(int j=0;j<winter.length;j++)winter[j]=(byte)(me.bio[j]==7||me.bio[j]==29?1:0); begin(1024); waiting = 0; parts = true; anyGlass = wetGlass = 0; shallow = !deep;
        for (int k = 0; k < 9; k++) {
            int kx = k % 3, kz = k / 3, x0 = kx == 0 ? 16 : 0, xn = kx == 1 ? 32 : 16, z0 = kz == 0 ? 16 : 0, zn = kz == 1 ? 32 : 16, dx = kx == 0 ? 0 : kx == 1 ? 16 : 48, dz = kz == 0 ? 0 : kz == 1 ? 16 : 48; tints[k] = ck[k].tint;
            for (int z = 0; z < zn; z++) for (int x = 0; x < xn; x++) { int q = x0 + x + CS * (z0 + z), d = dx + x + RS * (dz + z); float lv = LV[d] = ck[k].surface(q); boolean f = lv > 0 && ck[k].level[q] > 0; FX[d] = f ? ck[k].flowX[q] / 32f : 0; FZ[d] = f ? ck[k].flowZ[q] / 32f : 0; FO[d] = f ? (ck[k].foam[q] & 255) / 255f : 0; }
            for (int z = 0; z < zn; z++) { int s = H * (x0 + CS * (z0 + z)), d = H * (dx + RS * (dz + z)); System.arraycopy(ck[k].t(), s, R, d, H * xn); System.arraycopy(ck[k].d(), s, RD, d, H * xn); }
        }
        light(); int X0 = me.cx * CS, Z0 = me.cz * CS, yMax = 0; for (int z = P - 1; z <= P + CS; z++) for (int x = P - 1; x <= P + CS; x++) yMax = Math.max(yMax, top[x + z * RS]); yMax = Math.min(yMax + 2, H - 2);
        short[] lt = new short[VOX]; if (Core.on) Core.pack(R, sky, warm, cool, top, lt); else for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int r = H * (P + x + RS * (P + z)), o = H * (x + CS * z), t = Math.min(H - 1, top[P + x + RS * (P + z)] + 17); for (int y = 0; y <= t; y++) lt[o + y] = LOP[R[r + y] & 0xffff] ? 0 : (short) (sky[r + y] << 12 | warm[r + y] << 8 | cool[r + y] << 4 | 15); for (int y = t + 1; y < H; y++) lt[o + y] = (short) (0xf00f | warm[r + y] << 8 | cool[r + y] << 4); }
        if (CUBIC) { gq.n = 0; objects(X0, Z0, yMax); grass(me); } else { ground(yMax); grass(me); objects(X0, Z0, yMax); } for (int i = 0; i < me.falls.length; i += Chunk.FALL) fall(me.falls, i, X0, Z0); if (shallow) plugs();
        Noise.Rng rn = new Noise.Rng(me.cx * 73856093 ^ me.cz * 19349663); int[] a = l.a; // shuffled so distant chunks can draw any prefix
        for (int i = l.n / 5 - 1; i > 0; i--) { int j = rn.next(i + 1), p = i * 5, q = j * 5; for (int k = 0; k < 5; k++) { int t = a[p + k]; a[p + k] = a[q + k]; a[q + k] = t; } }
        MeshData out = finish(); out.light = lt; out.glass = anyGlass; out.wetGlass = wetGlass; return out;
    }
    /** For Rust: cells and positions of the ground's corners, and the look of every kind of ground. */ private int[] cells; private double[] spots; private byte[] tint; private float[] looks; private final int[] made = new int[2];
    private boolean quickGround(int yMax) {
        if (cells == null) { cells = new int[1 << 16]; spots = new double[6 << 16]; tint = new byte[9 * 3 * CS * CS]; looks = new float[256 * 8]; }
        int n = Core.surface(R, RD, yMax, ED, cells, spots); if (n < 0) return false; Arrays.fill(VI, -1); gq.n = 0; for (int k = 0; k < 9; k++) System.arraycopy(tints[k], 0, tint, k * 3 * CS * CS, 3 * CS * CS);
        for (int t = 0; t < 256; t++) if (KV[t] == K_SMOOTH) { for (int j = 0; j < 3; j++) looks[t * 8 + j] = MAT[t][j]; System.arraycopy(SURF[t], 0, looks, t * 8 + 3, 4); looks[t * 8 + 7] = GLOW[t]; }
        room(n); cur.need(n * 18); gq.need(n * 4); Core.ground(n, R, sky, warm, cool, tint, looks, ED, cells, spots, VI, v.a, vf, cur.a, gq.a, made); v.n = n * VERT; cur.n = made[0]; gq.n = made[1]; return true;
    }
    private void ground(int yMax) {
        if (Core.on && v.n == 0 && cur.n == 0 && quickGround(yMax)) return;
        for (int z = 0; z < W; z++) for (int x = 0; x < W; x++) { int s = H * (P - 1 + x + RS * (P - 1 + z)), d = H * (x + W * z); for (int y = 0; y <= yMax + 1; y++) { int t = R[s + y] & 0xffff, q = RD[s + y]; ED[d + y] = KV[t] == K_SMOOTH ? (q < 1 ? 1 : q) : FOP[t] ? 2 : (q > -1 ? -1 : q); } }
        Arrays.fill(VI, -1); float[] vc = new float[8]; int[] off = {0, H, W * H, W * H + H, 1, H + 1, W * H + 1, W * H + H + 1}, ro = {0, H, RZ, RZ + H, 1, H + 1, RZ + 1, RZ + H + 1};
        for (int cz = 0; cz < C; cz++) for (int cx = 0; cx < C; cx++) {
            int a = H * (cx + W * cz), rb = H * (P - 1 + cx + RS * (P - 1 + cz)), m0 = (ED[a] > 0 ? 1 : 0) | (ED[a + H] > 0 ? 2 : 0) | (ED[a + W * H] > 0 ? 4 : 0) | (ED[a + W * H + H] > 0 ? 8 : 0);
            for (int y = 0; y < yMax; y++) {
                int y1 = a + y + 1, m1 = (ED[y1] > 0 ? 1 : 0) | (ED[y1 + H] > 0 ? 2 : 0) | (ED[y1 + W * H] > 0 ? 4 : 0) | (ED[y1 + W * H + H] > 0 ? 8 : 0), m = m0 | m1 << 4; m0 = m1; if (m == 0 || m == 255) continue;
                boolean hard = false, cube = false; int nS = 0; for (int k = 0; k < 8; k++) { float q = ED[a + y + off[k]]; vc[k] = q; if (q == -128) hard = true; if (q > 0) { if (KV[R[rb + y + ro[k]] & 0xffff] == K_SMOOTH) nS++; else cube = true; } } if (nS == 0) continue;
                double px = 0, py = 0, pz = 0; int n = 0;
                for (int e = 0; e < 12; e++) {
                    int i = EA[e], j = EB[e]; float p = vc[i], q = vc[j]; if ((p > 0) == (q > 0)) continue; double t = p / (p - q), x = (i & 1) + (e < 4 ? t : 0), z = (i >> 1 & 1) + (e > 3 && e < 8 ? t : 0), yy = (i >> 2) + (e > 7 ? t : 0); px += x; py += yy; pz += z; n++;
                }
                px /= n; py /= n; pz /= n; if (hard) { px = px * .25 + .375; py = py * .25 + .375; pz = pz * .25 + .375; } // dug-out areas follow the voxel grid so tunnels are a full block wide
                // The dual-grid corner next to a full block must meet the actual voxel edge,
                // even where a path and a carved-out doorway share that corner.
                if (cube) { px = pz = .5; py = .5; }
                double gx = P - 1 + cx + px, gy = y + py, gz = P - 1 + cz + pz, h = .85, nx = dtri(gx - h, gy, gz) - dtri(gx + h, gy, gz), ny = dtri(gx, gy - h, gz) - dtri(gx, gy + h, gz), nz = dtri(gx, gy, gz - h) - dtri(gx, gy, gz + h), L = Math.sqrt(nx * nx + ny * ny + nz * nz); if (L < 1e-3) { nx = nz = 0; ny = 1; } else { nx /= L; ny /= L; nz /= L; }
                double r = 0, gg = 0, b = 0, w0 = 0, w1 = 0, w2 = 0, w3 = 0, em = 0, sw = 0; int s = 0, wa = 0, co = 0, na = 0;
                for (int k = 0; k < 8; k++) {
                    int i = rb + y + ro[k], t = R[i] & 0xffff; if(t==MOWN) t=GRASS;
                    if (KV[t] == K_SMOOTH) { int[] M = MAT[t]; float[] S = SURF[t]; double w = (t == GRASS || t == SNOW) && ny > .1 ? 3.5 : 1; if (t == GRASS) { tintAt(P - 1 + cx + (k & 1), P - 1 + cz + (k >> 1 & 1)); r += tr * w; gg += tg * w; b += tb * w; } else { r += M[0] * w; gg += M[1] * w; b += M[2] * w; } w0 += S[0] * w; w1 += S[1] * w; w2 += S[2] * w; w3 += S[3] * w; em += GLOW[t] * w; sw += w; }
                    if (!LOP[t]) { s += sky[i]; wa += warm[i]; co += cool[i]; na++; }
                }
                double q = na > 0 ? 1.0 / (na * 15) : 0, bx = gx + .5, by = gy + .5, bz = gz + .5, ao = 1 - .2 * occ(bx + nx * 1.4, by + ny * 1.4, bz + nz * 1.4) - .1 * occ(bx + nx * 2.6, by + ny * 2.6, bz + nz * 2.6);
                ao -= .11 * (occ(bx + nx + 1.2, by + ny + .2, bz + nz) + occ(bx + nx - 1.2, by + ny + .2, bz + nz) + occ(bx + nx, by + ny + .2, bz + nz + 1.2) + occ(bx + nx, by + ny + .2, bz + nz - 1.2)); em /= sw;
                VI[y + H * (cx + C * cz)] = V(cx - .5 + px, y + .5 + py, cz - .5 + pz, nx, ny, nz, em > .05 ? F_CRYSTAL : F_GROUND, rgb(r / sw, gg / sw, b / sw), em, 0, u8(w0 / sw) | u8(w1 / sw) << 8 | u8(w2 / sw) << 16 | u8(w3 / sw) << 24, s * q, wa * q, co * q, Math.max(ao, .3), 0, 0);
            }
        }
        gq.n = 0;
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) {
            int e = H * (x + 1 + W * (z + 1)), rb = H * (P + x + RS * (P + z)), q = H * (x + 1 + C * (z + 1));
            for (int y = 1; y < yMax; y++) {
                boolean s = ED[e + y] > 0, sy = ED[e + y + 1] > 0, sx = ED[e + H + y] > 0, sz = ED[e + W * H + y] > 0;
                if (s != sy && KV[R[s ? rb + y : rb + y + 1] & 0xffff] == K_SMOOTH) { int a = VI[q + y - H - C * H], b = VI[q + y - H], c = VI[q + y], d = VI[q + y - C * H]; face(a, b, c, d, !s); if (s && R[rb + y] == GRASS && (R[rb+y+1]&255)!=Props.RUG && KV[R[rb + y + 1] & 0xffff] != K_FLUID && !FOP[R[rb + y + 1] & 0xffff] && (a | b | c | d) >= 0) { gq.need(4); gq.a[gq.n++] = a; gq.a[gq.n++] = b; gq.a[gq.n++] = c; gq.a[gq.n++] = d; } }
                if (s != sx && KV[R[s ? rb + y : rb + H + y] & 0xffff] == K_SMOOTH) face(VI[q + y - 1 - C * H], VI[q + y - C * H], VI[q + y], VI[q + y - 1], !s);
                if (s != sz && KV[R[s ? rb + y : rb + RZ + y] & 0xffff] == K_SMOOTH) face(VI[q + y - 1 - H], VI[q + y - 1], VI[q + y], VI[q + y - H], !s);
            }
        }
    }
    private final Buf gq = new Buf(1 << 13);
    private void face(int a, int b, int c, int d, boolean flip) {
        if ((a | b | c | d) < 0) return; float[] f = vf; int A = a * 6, B = b * 6, Cc = c * 6, D = d * 6; float d1 = sq(f[A] - f[Cc]) + sq(f[A + 1] - f[Cc + 1]) + sq(f[A + 2] - f[Cc + 2]), d2 = sq(f[B] - f[D]) + sq(f[B + 1] - f[D + 1]) + sq(f[B + 2] - f[D + 2]);
        if (d1 <= d2) { if (flip) { tri(a, c, b); tri(a, d, c); } else { tri(a, b, c); tri(a, c, d); } } else if (flip) { tri(a, d, b); tri(b, d, c); } else { tri(a, b, d); tri(b, c, d); }
    }
    private static float sq(float x) { return x * x; }
    private static int mixc(int a, int b, int c, int d, int sh, double wa, double wb, double wc, double wd) { return (int) ((a >>> sh & 255) * wa + (b >>> sh & 255) * wb + (c >>> sh & 255) * wc + (d >>> sh & 255) * wd); }
    /** Grass tufts are written in passes, so any prefix of the list covers the chunk evenly. */
    private void grass(Chunk me) {
        Noise.Rng rn = new Noise.Rng(me.cx * 73856093 ^ me.cz * 19349663 ^ 77); g.need(gq.n * TUFTS); int[] V_ = v.a, G = gq.a;
        for (int k = 0; k < TUFTS; k++) for (int q = 0; q < gq.n; q += 4) {
            double u = rn.next(), w = rn.next(), wa = (1 - u) * (1 - w), wb = (1 - u) * w, wc = u * w, wd = u * (1 - w); int a = G[q], b = G[q + 1], c = G[q + 2], d = G[q + 3], A = a * 7, B = b * 7, Cc = c * 7, D = d * 7; int rnd = rn.next(256);
            if (!CUBIC && mixc(V_[A + 3], V_[B + 3], V_[Cc + 3], V_[D + 3], 0, wa, wb, wc, wd) < 150) continue; int fa = a * 6, fb = b * 6, fc = c * 6, fd = d * 6; double ny = vf[fa + 4] * wa + vf[fb + 4] * wb + vf[fc + 4] * wc + vf[fd + 4] * wd; if (ny < .5) continue;
            double x = vf[fa] * wa + vf[fb] * wb + vf[fc] * wc + vf[fd] * wd, y = vf[fa + 1] * wa + vf[fb + 1] * wb + vf[fc + 1] * wc + vf[fd + 1] * wd, z = vf[fa + 2] * wa + vf[fb + 2] * wb + vf[fc + 2] * wc + vf[fd + 2] * wd; int o = g.n;
            g.a[o] = pxy(x, y); g.a[o + 1] = pz(z) | s8(vf[fa + 3] * wa + vf[fb + 3] * wb + vf[fc + 3] * wc + vf[fd + 3] * wd) << 16 | s8(vf[fa + 5] * wa + vf[fb + 5] * wb + vf[fc + 5] * wc + vf[fd + 5] * wd) << 24;
            int ca = V_[A + 2], cb = V_[B + 2], cc = V_[Cc + 2], cd = V_[D + 2], la = V_[A + 4], lb = V_[B + 4], l2 = V_[Cc + 4], ld = V_[D + 4];
            g.a[o + 2] = mixc(ca, cb, cc, cd, 0, wa, wb, wc, wd) | mixc(ca, cb, cc, cd, 8, wa, wb, wc, wd) << 8 | mixc(ca, cb, cc, cd, 16, wa, wb, wc, wd) << 16 | rnd << 24;
            g.a[o + 3] = mixc(la, lb, l2, ld, 0, wa, wb, wc, wd) | mixc(la, lb, l2, ld, 8, wa, wb, wc, wd) << 8 | mixc(la, lb, l2, ld, 16, wa, wb, wc, wd) << 16 | mixc(la, lb, l2, ld, 24, wa, wb, wc, wd) << 24; g.n += 4;
        }
    }

    // ------------------------------------------------------------ everything that is not smooth ground
    private static final int[] N6 = {H, -H, 1, -1, RZ, -RZ}, DX8 = {0, 1, -1, 0, 0, 1, 1, -1, -1}, DZ8 = {0, 0, 0, 1, -1, 1, -1, 1, -1};
    private static final int[] BARK = {X_BARK_OAK, X_BARK_BIRCH, X_BARK_PINE, X_BARK_PALM, X_BARK_CHERRY, X_BARK_OAK, X_CACTUS}; private static final double[] TRR = {.34, .24, .3, .21, .32, .56, .36};
    private final byte[] winter = new byte[CS*CS];
    // Check once per leafy column, including planted trees and mountainous snow.
    private boolean frostAt(int x,int z,int i,int y){
        int q=x+CS*z;
        if(winter[q]==0){
            winter[q]=-1;
            for(int k=1;k<=Math.min(y,36);k++){
                int id=R[i-k]&0xffff;
                if(id==SNOW){winter[q]=1;break;}
                if(KV[id]==K_SMOOTH)break;
            }
        }
        return winter[q]>0;
    }
    private static int snowy(int color,double amount){
        return mix(color,rgb(235,246,255),amount);
    }
    int leafColor(int id, int x, int z, int y) {
        int c = LEAFC[id]; double r = c >> 16 & 255, gg = c >> 8 & 255, b = c & 255, t = N.n2(x * .055 + 3, z * .055);
        if (id == L_AUTUMN) { double k = Noise.clamp(t * .9 + .5, 0, 1); r = 238 - 20 * k; gg = 178 - 104 * k; b = 50 - 12 * k; } else if (id == L_CHERRY) { double k = Noise.clamp(t * .8 + .5, 0, 1); r = 255 - 10 * k; gg = 204 - 62 * k; b = 222 - 36 * k; } else if (id == L_ANCIENT) { double k = Noise.clamp(t + .5 + (y & 7) * .03, 0, 1); r = 40 + 60 * k; gg = 178 + 30 * k; b = 170 - 70 * k; } else { r += t * 26; gg += t * 10; }
        double m = .92 + N.hash(x, z, y) * .16; return rgb(r * m, gg * m, b * m);
    }
    private void objects(int X0, int Z0, int yMax) {
        byte[] hasW = new byte[H]; for (int z = P - 3; z <= P + CS + 2; z++) for (int x = P - 3; x <= P + CS + 2; x++) { int b = H * (x + RS * z), t = Math.min(top[x + z * RS], H - 2); for (int y = 0; y <= t; y++) { int q = R[b + y]; if (q == LAVA || q == WATER && !open(x + z * RS, y)) if (R[b + y + 1] != q) hasW[y] |= q == WATER ? 1 : 2; } }
        for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) {
            surface(x, z); int rx = P + x, rz = P + z, rb = H * (rx + RS * rz), wx = X0 + x, wz = Z0 + z, yt = Math.min(top[rx + rz * RS] + 1, H - 2);
            for (int y = 1; y <= yt; y++) {
                int i = rb + y, vx = R[i] & 0xffff, id = vx & 255, k = KV[vx];
                if (hasW[y] != 0 && (k == K_FLUID || k == K_SMOOTH)) fluid(x, y, z, i, vx, k, hasW[y]); if (id == WATER && LV[rx + rz * RS] == 0) falls(x, y, z, i); if (k == K_AIR || k == K_FLUID) continue;
                switch (k) {
                    case K_SMOOTH -> { if (CUBIC) natural(x, y, z, i, id, wx, wz); if (CRYSTAL[id] != null) crystals(x, y, z, i, id, wx, wz); }
                    case K_TRUNK -> { if (CUBIC) fullCube(x, y, z, i, id, FACE[id], WHITE, 0, seed(wx, y, wz)); else trunk(x, y, z, i, rb, id); }
                    case K_LEAF -> { if (CUBIC) foliage(x, y, z, i, id, wx, wz); else leaves(x, y, z, i, id, wx, wz); }
                    case K_PLANT -> plant(x, y, z, i, rb, id, wx, wz, rx, rz);
                    case K_FIX -> fixture(x, y, z, i, rb, vx, id);
                    case K_CUBE -> cube(x, y, z, i, vx, id);
                }
            }
        }
        flush();
    }
    private void fluid(int x, int y, int z, int i, int vx, int k, int has) {
        for (int f = 1; f <= 2; f++) {
            if ((has & f) == 0) continue; int fid = f == 1 ? WATER : LAVA; boolean e = vx == fid && R[i + 1] != fid && !(f == 1 && open(i >> HB, y)); if (!e && k == K_SMOOTH && !CUBIC) for (int q = 0; q < 49 && !e; q++) { int j = i + (q % 7 - 3) * H + (q / 7 - 3) * RZ; if (R[j] == fid && R[j + 1] != fid && !LOP[R[j + 1] & 0xffff] && !(f == 1 && open(j >> HB, y))) e = true; } if (!e) continue;
            double yy = y + (f == 1 ? .88 : .8); int[] p = new int[4]; for (int c = 0; c < 4; c++) { int cx = x + (c == 1 || c == 2 ? 1 : 0), cz = z + (c < 2 ? 1 : 0); if (f == 1) { lightAt(cx, y + 1.5, cz); p[c] = V(cx, yy, cz, 0, 1, 0, F_WATER, 0xffffff, 0, 0, 0, ls, lw, lc, 1, 0, 0); } else p[c] = V(cx, yy, cz, 0, 1, 0, F_LAVA, rgb(255, 120, 30), 1, 0, 0, 0, 1, 0, 1, 0, 0); }
            Buf o = cur; if (f == 1) cur = wi; quad(p[0], p[1], p[2], p[3]); cur = o;
        }
    }
    /** Whether voxel y holds the surface of the natural water in a column, or falling water above it. */
    private boolean open(int c, int y) { return LV[c] > 0 && (int) Math.ceil(LV[c]) - 1 <= y; }
    private boolean wet(int c) { return LV[c] > 0 && (R[c * H + (int) Math.ceil(LV[c]) - 1] & 255) == WATER; }
    private double cL, cX, cZ, cO;
    /** Water level, current and foam at a block corner, blended from the columns around it that belong to the same water. */
    private void cornerWater(int cx, int cz, double ref) {
        for (int r = 1; r < 5; r++) { double w = 0; cL = cX = cZ = cO = 0; for (int z = cz - r; z < cz + r; z++) for (int x = cx - r; x < cx + r; x++) { int c = x + z * RS; if (LV[c] <= 0 || Math.abs(LV[c] - ref) > .95) continue; double q = 1 / (.3 + (x + .5 - cx) * (x + .5 - cx) + (z + .5 - cz) * (z + .5 - cz)); w += q; cL += LV[c] * q; cX += FX[c] * q; cZ += FZ[c] * q; cO += FO[c] * q; } if (w > 0) { cL /= w; cX /= w; cZ /= w; cO /= w; return; } }
        cL = ref; cX = cZ = cO = 0;
    }
    /** Open water of one column: a gently sloping piece that also reaches a little way under the banks. */
    private void surface(int x, int z) {
        int rx = P + x, rz = P + z, c = rx + rz * RS, b = c * H; double ref = 0; if (wet(c)) ref = LV[c]; else if (CUBIC) return; else { int best = 99; for (int dz = -3; dz <= 3; dz++) for (int dx = -3; dx <= 3; dx++) { int d = dx * dx + dz * dz; if (d >= best || !wet(c + dx + dz * RS)) continue; float lv = LV[c + dx + dz * RS]; int y = (int) Math.ceil(lv) - 1; if (KV[R[b + y] & 0xffff] != K_SMOOTH && (KV[R[b + y - 1] & 0xffff] != K_SMOOTH || groundY(b, y) < lv - .15)) continue; best = d; ref = LV[c + dx + dz * RS]; } if (ref == 0) return; }
        double[] h = new double[4]; int[] p = new int[4]; double[] u = new double[12]; for (int k = 0; k < 4; k++) { cornerWater(rx + (k == 1 || k == 2 ? 1 : 0), rz + (k < 2 ? 1 : 0), ref); h[k] = cL; u[k * 3] = cX; u[k * 3 + 1] = cZ; u[k * 3 + 2] = cO; } double nx = (h[0] + h[3] - h[1] - h[2]) / 2, nz = (h[2] + h[3] - h[0] - h[1]) / 2;
        for (int k = 0; k < 4; k++) { int cx = x + (k == 1 || k == 2 ? 1 : 0), cz = z + (k < 2 ? 1 : 0); lightAt(cx, h[k] + 1.1, cz); p[k] = V(cx, h[k], cz, nx, 1, nz, F_WATER, 0xffffff, u[k * 3 + 2], 0, 0, ls, lw, lc, 1, 1 + u[k * 3] * .2, 1 + u[k * 3 + 1] * .2); } Buf o = cur; cur = wi; quad(p[0], p[1], p[2], p[3]); cur = o;
    }
    /** A waterfall: two curved sheets that leave the lip, bend over and drop into the pool. Each chunk draws the strips inside it. */
    private void fall(float[] f, int o, int X0, int Z0) {
        double lx = f[o] - X0, lz = f[o + 1] - Z0, dx = f[o + 2], dz = f[o + 3], w = f[o + 4] + .35, up = f[o + 5], lo = f[o + 6], H0 = up - lo, tE = Math.sqrt(2 * (H0 + .4) / 9.8), v0 = Math.min(2.3, (1.45 + H0 * .012) / tE); int n = Math.max(3, (int) Math.ceil(w * 2 / .7)), m = 5 + (int) Math.ceil(H0 / 1.4); Buf keep = cur; cur = wi;
        for (int lay = 0; lay < 2; lay++) for (int i = 0; i < n; i++) {
            double sm = ((i + .5) / n * 2 - 1) * w, mx = lx - dz * sm, mz = lz + dx * sm; if (mx < 0 || mz < 0 || mx >= CS || mz >= CS) continue; int cy = (int) (up - .8), c = (int) (mx + dx * .75) + P + ((int) (mz + dz * .75) + P) * RS; if (H0 > 2 && f[o + 7] == 0 && (R[c * H + cy] & 255) != WATER && KV[R[c * H + cy] & 0xffff] != K_SMOOTH) continue; int[] a = new int[2 * (m + 1)];
            for (int e = 0; e < 2; e++) { double s01 = (i + e) / (double) n, s = (s01 * 2 - 1) * w, edge = Math.min(1, Math.min(s01, 1 - s01) * n * .8), bow = (N.n2(f[o] + s * .7, f[o + 1] + lay * 9) * .28 - (1 - edge) * .25) * (lay == 0 ? 1 : 1.3) + lay * .16;
                for (int k = 0; k <= m; k++) { double back = k == 0 ? -1.1 : k == 1 ? -.3 : 0, t = k < 2 ? 0 : tE * (k - 1.0) / (m - 1), out = back + v0 * t + bow * Math.min(1, t * 2.2), y = up + .03 - (k == 0 ? .04 : 0) - 4.9 * t * t, X = lx - dz * s + dx * out, Z = lz + dx * s + dz * out, len = k < 2 ? 1 + back : 1 + up - y; lightAt(X + dx * .7, Math.max(y, lo + .6) + .3, Z + dz * .7); double ny = 1 / (1 + 3 * t); a[e * (m + 1) + k] = V(X, y, Z, dx * (1 - ny), ny + .05, dz * (1 - ny), F_FALL, 0xffffff, (k == 0 ? 0 : 1) * (lay == 0 ? 1 : .75) * (.25 + .75 * edge), 0, 255, ls, lw, lc, 1, (s + 16) / 16 + lay * .37, len / 40); } }
            for (int k = 0; k < m; k++) quad(a[k], a[k + 1], a[m + 2 + k], a[m + 1 + k]);
        }
        cur = keep;
    }
    private void falls(int x, int y, int z, int i) {
        double hh = R[i + 1] == WATER ? 1 : .88; boolean lit = false; for (int f = 0; f < 6; f++) { if (f == 2 || f == 3) continue; int n = KV[R[i + N6[f]] & 0xffff]; if (n != K_AIR && n != K_PLANT) continue; if (!lit) { lightAt(x + .5, y + .5, z + .5); lit = true; } int[] q = new int[4]; for (int k = 0; k < 4; k++) { corner(f, k == 1 || k == 2 ? 1 : 0, k > 1 ? 1 : 0, co); q[k] = V(x + co[0], y + co[1] * hh, z + co[2], DIR[f][0], 0, DIR[f][2], F_FALL, 0xffffff, 0, 0, 0, ls, lw, lc, 1, 0, 0); } Buf o = cur; cur = wi; quad(q[0], q[1], q[2], q[3]); cur = o; }
    }
    private void crystals(int x, int y, int z, int i, int id, int wx, int wz) {
        float[] c = CRYSTAL[id]; int done = 0; for (int q = 0; q < 6 && done < 2; q++) {
            int j = i + N6[q]; if (R[j] != 0) continue; done++; int nx = DIR[q][0], ny = DIR[q][1], nz = DIR[q][2]; double d1 = dn(i), d0 = dn(j), t = CUBIC ? .5 : Noise.clamp(d1 / (d1 - d0), .1, .9); lightAt(x + .5 + nx, y + .5 + ny, z + .5 + nz); int n = 3 + (int) (N.hash(wx, y, wz) * 3);
            for (int s = 0; s < n; s++) { double r1 = N.hash(wx + s * 31, y, wz + q) - .5, r2 = N.hash(wx, y + s * 17, wz + q) - .5, r3 = N.hash(wx, y, wz + s * 13 + q), ax = nx + r2 * .9, ay = ny + r3 * .5 - .1, az = nz + r1 * .9, L = Math.sqrt(ax * ax + ay * ay + az * az); shard(x + .5 + nx * (t - .12) + (nx != 0 ? 0 : r1 * .75), y + .5 + ny * (t - .12) + (ny != 0 ? 0 : (nx != 0 ? r1 : r2) * .75), z + .5 + nz * (t - .12) + (nz != 0 ? 0 : r2 * .75), ax / L, ay / L, az / L, (id == COAL ? .24 : .3) + r3 * .3, .08 + r3 * .07, c, c[3]); }
        }
    }
    private void trunk(int x, int y, int z, int i, int rb, int id) {
        double r = TRR[id - T_OAK]; int la = BARK[id - T_OAK], W_ = 0xffffff, below = KV[R[i - 1] & 0xffff]; lightAt(x + .5, y + .5, z + .5); for (int q = 0; q < 6; q++) { int j = i + N6[q]; if (!LOP[R[j] & 0xffff]) { ls = Math.max(ls, sky[j] / 15.0); lw = Math.max(lw, warm[j] / 15.0); lc = Math.max(lc, cool[j] / 15.0); } }
        boolean cont = KV[R[i + 1] & 0xffff] == K_TRUNK; for (int q = 1; q < 9 && !cont; q++) if (KV[R[i + 1 + DX8[q] * H + DZ8[q] * RZ] & 0xffff] == K_TRUNK) cont = true; double r1 = id == CACTUS ? r : cont ? r * .93 : r * .45, cx = x + .5, cz = z + .5;
        if (below == K_TRUNK) frustum(cx, y, cz, cx, y + 1, cz, r, r1, 9, la, W_, F_BARK, 0, 1, 0, !cont);
        else if (below == K_SMOOTH || below == K_CUBE) { double gy = below == K_SMOOTH ? groundY(rb, y) - .35 : y, m = Math.max(gy + .5, y + .55); frustum(cx, gy, cz, cx, m, cz, id == CACTUS ? r : r * 1.75, r * 1.02, 9, la, W_, F_BARK, 0, 1, .5, false); frustum(cx, m, cz, cx, Math.max(gy + .9, y + 1), cz, r * 1.02, r1, 9, la, W_, F_BARK, 0, .5, 0, !cont); }
        else {
            int px = 0, pz = 0; boolean f = false; for (int q = 0; q < 9 && !f; q++) if (KV[R[i - 1 + DX8[q] * H + DZ8[q] * RZ] & 0xffff] == K_TRUNK) { px = DX8[q]; pz = DZ8[q]; f = true; }
            if (f) frustum(cx + px, y, cz + pz, cx, y + 1, cz, r * .8, r1 * .75, 7, la, W_, F_BARK, 0, 1, 0, !cont);
            else { for (int q = 1; q < 5 && !f; q++) if (KV[R[i + DX8[q] * H + DZ8[q] * RZ] & 0xffff] == K_TRUNK) { px = DX8[q]; pz = DZ8[q]; f = true; } if (id == CACTUS || !f) { frustum(cx + px, y + .45, cz + pz, cx, y + .55, cz, r * .9, r * .9, 8, la, W_, F_BARK, 0, 1, 0, false); frustum(cx, y + .35, cz, cx, y + 1, cz, r * .9, r1 * .9, 8, la, W_, F_BARK, 0, 1, 0, !cont); } else frustum(cx + px, y + .4, cz + pz, cx, y + .6, cz, r * .75, r * .62, 7, la, W_, F_BARK, 0, 1, 0, !cont); }
        }
    }
    private void leaves(int x, int y, int z, int i, int id, int wx, int wz) {
        int ex = 0; for (int q = 0; q < 6; q++) { int kk = KV[R[i + N6[q]] & 0xffff]; if (kk != K_LEAF && kk != K_SMOOTH) ex++; } if (ex == 0) return; double nx = 0, ny = 0, nz = 0; int cnt = 0;
        for (int dz = -2; dz <= 2; dz++) for (int dx = -2; dx <= 2; dx++) for (int dy = -2; dy <= 2; dy++) { int j = i + dy + dx * H + dz * RZ; if (y + dy > 0 && y + dy < H && KV[R[j] & 0xffff] == K_LEAF) { nx -= dx; ny -= dy; nz -= dz; cnt++; } }
        ny += 4; double L = Math.sqrt(nx * nx + ny * ny + nz * nz); if (L < 1e-3) { ny = 1; L = 1; } nx /= L; ny /= L; nz /= L; boolean pine = id == L_PINE; int col = leafColor(id, wx, wz, y), la = pine ? X_NEEDLE : id == L_CHERRY ? X_BLOSSOM : X_LEAF;
        if(frostAt(x,z,i,y)) col=snowy(col,Noise.clamp(.57+.41*ny+.12*(N.hash(wx,wz,y)-.5),.16,.99));
        lightAt(x + .5 + nx * .8, y + .5 + ny * .8, z + .5 + nz * .8); double ao = Noise.clamp(1.12 - cnt / 125.0, .5, 1) * (ny < -.2 ? .8 : 1);
        for (int s = 0; s < 3; s++) { double r1 = N.hash(wx + s * 57, y, wz), r2 = N.hash(wx, y + s * 31, wz + 7), r3 = N.hash(wx + 3, y, wz + s * 91); leaf(x + .5 + (r1 - .5) * .9 + nx * .15, y + .5 + (r2 - .5) * .9, z + .5 + (r3 - .5) * .9 + nz * .15, nx + (r1 - .5) * .5, ny + (r2 - .5) * .5, nz + (r3 - .5) * .5, r1, col, la, (pine ? 1.6 : 1.5) + r2 * .5, ls, lw, lc, ao); }
    }
    private static final int WHITE = 0xffffff;
    private void plant(int x, int y, int z, int i, int rb, int id, int wx, int wz, int rx, int rz) {
        double r = N.hash(wx, wz, 77), r2 = N.hash(wx, wz, 78), ox = x + .5 + (r - .5) * .4, oz = z + .5 + (r2 - .5) * .4, gy = groundY(rb, y) - .06, rot = r * 3; lightAt(x + .5, y + .7, z + .5);
        switch (id) {
            case TALLGRASS -> { tintAt(rx, rz); cross(ox, gy, oz, 1.1, .95 + r2 * .5, X_TALLGRASS, 3, 1, rgb(tr, tg, tb), rot); }
            case FERN -> { tintAt(rx, rz); cross(ox, gy, oz, 1.35, .85 + r2 * .3, X_FERN, 3, .6, ls < .3 ? rgb(80, 190, 170) : rgb(tr * .8, tg * .95, tb * .8), rot); }
            case HEATHER -> cross(ox, gy, oz, 1.0, .72 + r2 * .24, X_HEATHER, 3, .8, WHITE, rot);
            case FL_RED, FL_YELLOW, FL_BLUE, FL_WHITE -> { cross(ox, gy, oz, .98, .80 + r2 * .22, X_FL_RED + id - FL_RED, 2, .8, WHITE, rot); cross(x + 1 - (ox - x), gy, z + 1 - (oz - z), .86, .56 + r * .24, X_FL_RED + id - FL_RED, 1, .8, WHITE, rot + .8); }
            case MOONBLOOM -> cross(ox, gy, oz, .95, 1.05 + r2 * .2, X_MOONBLOOM, 3, .7, WHITE, rot);
            case REED -> cross(ox, gy - .2, oz, 1, 2.1 + r2 * .5, X_REED, 3, .9, WHITE, rot); case DEADBUSH -> cross(ox, gy, oz, 1.1, 1, X_DEADBUSH, 2, .2, WHITE, rot); case SAPLING -> cross(x + .5, gy, z + .5, .9, .95, X_SAPLING, 2, .6, WHITE, rot);
            case LILY -> {
                // A raised blossom over the pad; a shallow tent gives it a profile from shore.
                Buf out=cur; cur=ci;
                int tip=V(x+.5,y+.025,z+.5,0,1,0,F_CUT,WHITE,0,X_LILY,0,ls,lw,lc,1,.5,.5);
                int[] p=new int[4];
                for(int c=0;c<4;c++){
                    double a=rot+c*Math.PI/2;
                    p[c]=V(x+.5+Math.cos(a)*.55,y-.1,z+.5+Math.sin(a)*.55,.32*Math.cos(a),1,.32*Math.sin(a),F_CUT,WHITE,0,X_LILY,0,ls,lw,lc,.82,c==1||c==2?1:0,c>1?1:0);
                }
                for(int c=0;c<4;c++)tri(tip,p[(c+1)%4],p[c]);
                cur=out;
            }
            case MUSHROOM -> { for (int s = 0; s < 3; s++) { double a = rot + s * 2.2, d = s > 0 ? .24 : 0, h = s > 0 ? .22 : .38, q = s > 0 ? .13 : .21, px = ox + Math.cos(a) * d, pz = oz + Math.sin(a) * d; frustum(px, gy, pz, px, gy + h, pz, q * .38, q * .3, 6, 0, rgb(240, 226, 200), F_PLAIN, 0, 0, 0, false); dome(px, gy + h * .85, pz, q, q * .85, rgb(216, 92, 58), rgb(240, 180, 130), 0); } }
            case GLOWCAP -> { for (int s = 0; s < 4; s++) { double a = rot + s * 1.9, d = s > 0 ? .3 : 0, h = s > 0 ? .2 + r2 * .15 : .5, q = s > 0 ? .13 : .22, px = ox + Math.cos(a) * d, pz = oz + Math.sin(a) * d; frustum(px, gy, pz, px, gy + h, pz, q * .3, q * .22, 6, 0, rgb(190, 240, 235), F_PLAIN, .25, 0, 0, false); dome(px, gy + h * .85, pz, q, q * .9, rgb(70, 225, 230), rgb(170, 255, 240), .7); } }
            case BIGGLOW -> { double h = 2.6 + r2 * 1.6, bx = x + .5 + (r - .5) * .8, bz = z + .5 + (r2 - .5) * .8; boolean vi = r > .6; frustum(x + .5, gy - .2, z + .5, bx, gy + h * .55, bz, .34, .2, 9, 0, rgb(170, 226, 226), F_PLAIN, .16, 0, 0, false); frustum(bx, gy + h * .55, bz, bx, gy + h, bz, .2, .24, 9, 0, rgb(180, 240, 236), F_PLAIN, .25, 0, 0, false); dome(bx, gy + h - .15, bz, 1.5 + r2 * .5, 1.05, vi ? rgb(176, 104, 255) : rgb(46, 196, 226), vi ? rgb(236, 178, 255) : rgb(150, 255, 236), .62); }
            case GLOWFRUIT -> { frustum(x + .5, y + .5, z + .5, x + .5, y + 1.4, z + .5, .03, .03, 5, 0, rgb(96, 120, 70), F_PLAIN, 0, 0, 0, false); shard(x + .5, y + .75, z + .5, 0, -1, 0, .62, .24, new float[]{255, 196, 84}, .9); }
            case STALAG, STALAC -> { boolean up = id == STALAG; int[] M = MAT[y < 30 ? SLATE : STONE]; int c = rgb(M[0], M[1], M[2]); double d1 = dn(i + 1), d0 = dn(i), ty = !CUBIC && d1 > 0 && d0 < 0 ? y + 1.5 - d1 / (d1 - d0) : y + 1; for (int s = 0; s < 3; s++) { double a = rot + s * 2, d = s > 0 ? .26 : 0, h = s > 0 ? .4 + r2 * .3 : .9 + r * .8, q = s > 0 ? .16 : .26, px = ox + Math.cos(a) * d, pz = oz + Math.sin(a) * d; if (up) frustum(px, gy - .2, pz, px, gy + h, pz, q, .02, 7, 0, c, F_PLAIN, 0, 0, 0, false); else frustum(px, ty - h, pz, px, ty + .25, pz, .02, q, 7, 0, c, F_PLAIN, 0, 0, 0, false); } }
            case BERRY -> { for (int s = 0; s < 9; s++) { double a = s * 2.4 + r * 6, d = s < 3 ? .1 : .32, yy = gy + .25 + s % 3 * .2, nx = Math.cos(a), nz = Math.sin(a); leaf(ox + nx * d, yy, oz + nz * d, nx * .7, .6, nz * .7, N.hash(wx + s, wz, 3), rgb(78, 140, 60), X_LEAF, .75, ls, lw, lc, .9); if (s < 7) shard(ox + nx * .42, yy + .05, oz + nz * .42, nx * .8, .6, nz * .8, .13, .075, new float[]{226, 52, 66}, .04); } }
            case PALMTOP -> palm(x, y, z, wx, wz, rot);
            case Props.WHEAT -> { for (int s = 0; s < 14; s++) { double a = N.hash(wx + s, wz, 31), b = N.hash(wx, wz + s, 32), px = x + .06 + a * .88, pz = z + .06 + b * .88, h = .74 + N.hash(wx + s, wz + s, 33) * .26, l = (a - .5) * .16, k = (b - .5) * .16; frustum(px, gy, pz, px + l, gy + h, pz + k, .011, .008, 3, 0, rgb(206, 170, 76), F_PLAIN, 0, 0, 0, false); shard(px + l, gy + h - .04, pz + k, l, 1, k, .25, .034, new float[]{240, 196, 92}, .02); } }
            case Props.CABBAGE -> { dome(ox, gy, oz, .20, .20, rgb(160, 206, 108), rgb(96, 152, 74), 0); for (int s = 0; s < 6; s++) { double a = rot + s * 1.047; leaf(ox + Math.cos(a) * .20, gy + .11, oz + Math.sin(a) * .20, Math.cos(a) * .6, .8, Math.sin(a) * .6, r, rgb(118, 176, 84), X_LEAF, .62, ls, lw, lc, .95); } }
            case Props.PUMPKIN -> { for (int s = 0; s < 8; s++) { double a = rot + s * .7854; dome(ox + Math.cos(a) * .10, gy, oz + Math.sin(a) * .10, .155, .33, rgb(240, 146, 44), rgb(186, 88, 26), 0); } frustum(ox, gy + .29, oz, ox + .05, gy + .44, oz + .02, .035, .022, 6, 0, rgb(96, 128, 62), F_PLAIN, 0, 0, 0, true); for (int s = 0; s < 3; s++) { double a = rot + 1 + s * 2.1; leaf(ox + Math.cos(a) * .36, gy + .09, oz + Math.sin(a) * .36, 0, 1, 0, r2, rgb(92, 142, 64), X_LEAF, .7, ls, lw, lc, .95); } }
            case Props.CARROT -> { for (int s = 0; s < 3; s++) { double a = rot + s * 2.1, px = ox + Math.cos(a) * .22, pz = oz + Math.sin(a) * .22; dome(px, gy, pz, .05, .055, rgb(240, 130, 40), rgb(206, 96, 30), 0); cross(px, gy + .04, pz, .34, .36, X_FERN, 2, .5, rgb(120, 200, 80), a); } }
            case Props.GRAPES -> { frustum(x + .5, gy, z + .5, x + .5, gy + 1.5, z + .5, .035, .03, 6, 0, rgb(122, 86, 54), F_PLAIN, 0, 0, 0, true); for (int s = 0; s < 12; s++) { double a = rot + s * 2.4, h = .35 + s * .095, nx = Math.cos(a), nz = Math.sin(a); leaf(x + .5 + nx * .17, gy + h, z + .5 + nz * .17, nx * .8, .5, nz * .8, N.hash(wx + s, wz, 3), rgb(98, 156, 62), X_LEAF, .72, ls, lw, lc, .92); if (s % 3 == 0) for (int e = 0; e < 5; e++) dome(x + .5 + nx * .28 + (e % 2 - .5) * .06, gy + h - .05 - e * .035, z + .5 + nz * .28 + (e / 2 % 2 - .5) * .06, .042, .042, rgb(140, 74, 170), rgb(84, 40, 116), 0); } }
        }
    }
    private void palm(int x, int y, int z, int wx, int wz, double rot) {
        Buf o = cur; cur = ci; int col = rgb(108, 178, 62); for (int f = 0; f < 9; f++) { double a = rot + f / 9.0 * TAU, ln = 2.7 + N.hash(wx + f, wz, 4) * .8, up = .55 + N.hash(wx, wz + f, 5) * .5, c = Math.cos(a), s = Math.sin(a), px = -s * .55, pz = c * .55; int pa = 0, pb = 0;
            for (int q = 0; q <= 4; q++) { double t = q / 4.0, rr = ln * t * (1 - .12 * t), yy = y + up * t * 1.6 - t * t * 2.6, w = .35 + .65 * Math.sin(Math.min(1, t * 1.25 + .12) * 2.6); int sw = u8(t * .6), A = V(x + .5 + c * rr + px * w, yy, z + .5 + s * rr + pz * w, c * .3, .95, s * .3, F_CUT, col, 0, X_FROND, sw, ls, lw, lc, .8 + .2 * t, 0, 1 - t), B = V(x + .5 + c * rr - px * w, yy, z + .5 + s * rr - pz * w, c * .3, .95, s * .3, F_CUT, col, 0, X_FROND, sw, ls, lw, lc, .8 + .2 * t, 1, 1 - t); if (q > 0) quad(pa, pb, B, A); pa = A; pb = B; } } cur = o;
    }
    /** A furnishing, see Props. */
    // Local UVs for a complete illustration on a sub-panel. Don't crop to block coordinates.
    private void panel(int x,int y,int z,double[] b,int face,int layer,int color) {
        int[] normal=DIR[face], idx=new int[4];
        for(int k=0;k<4;k++) {
            double u=k==1||k==2 ? 1:0, w=k>1 ? 1:0;
            corner(face,u,w,co);
            idx[k]=V(x+b[0]+(b[3]-b[0])*co[0],y+b[1]+(b[4]-b[1])*co[1],z+b[2]+(b[5]-b[2])*co[2],
                normal[0],normal[1],normal[2],F_BLOCK,color,0,layer,0,ls,lw,lc,1,
                layer==X_P_OAK ? w : u,layer==X_P_OAK ? .25*(face%4)+.02+.21*u : 1-w);
        }
        quad(idx[0],idx[1],idx[2],idx[3]);
    }

    private void prop(int x, int y, int z, double gy, int vx) {
        Props.Prop o = Props.of(vx); if (o == null) return; int side = Props.side(vx); double[] q = new double[6];
        for (Props.Part a : o.parts) { double[] p = a.p(); int c = Props.color(a, vx), col = rgb(c >> 16 & 255, c >> 8 & 255, c & 255); System.arraycopy(p, 0, q, 0, 3); Props.turn(side, q, 0);
            if ((vx&255)==BENCH && a.tex()==X_P_OAK && p[4]-p[1]>.6) {
                // Vertical posts use a single board, with its grain running the length of the leg.
                for(int f=0;f<6;f++) panel(x,y,z,p,f,X_P_OAK,col);
                continue;
            }
            if ((vx&255)==BENCH && (a.tex()==X_BENCH_TOP || a.tex()==X_BENCH_SIDE)) {
                int f = a.tex()==X_BENCH_TOP ? 2 : p[2]<.5 ? 5 : 4;
                box(x,y,z,p[0],p[1],p[2],p[3],p[4],p[5],null,
                    f==2 ? rgb(212,200,170) : rgb(83,53,33),F_PLAIN,0,1<<f,false);
                panel(x,y,z,p,f,a.tex(),col);
                continue;
            }
            switch (a.kind()) {
                case Props.BOX -> { q[3] = p[3]; q[4] = p[4]; q[5] = p[5]; Props.turn(side, q, 3); box(x, y + gy, z, Math.min(q[0], q[3]), q[1], Math.min(q[2], q[5]), Math.max(q[0], q[3]), q[4], Math.max(q[2], q[5]), a.tex() == 0 ? null : new int[]{a.tex(), a.tex(), a.tex()}, col, a.tex() == 0 ? F_PLAIN : F_BLOCK, a.glow(), 0, false); }
                case Props.ROD -> { q[3] = p[3]; q[4] = p[4]; q[5] = p[5]; Props.turn(side, q, 3); frustum(x + q[0], y + gy + q[1], z + q[2], x + q[3], y + gy + q[4], z + q[5], p[6], p[7], a.n(), a.tex(), col, a.tex() == 0 ? F_PLAIN : F_BARK, a.glow(), 0, 1, p[7] > .02); }
                case Props.BALL -> dome(x + q[0], y + gy + q[1], z + q[2], p[3], p[4], col, mix(0, col, .75), a.glow());
                default -> { q[3] = p[3]; q[4] = p[4]; q[5] = p[5]; Props.turnDir(side, q, 3); double l = Math.sqrt(q[3] * q[3] + q[4] * q[4] + q[5] * q[5]); shard(x + q[0], y + gy + q[1], z + q[2], q[3] / l, q[4] / l, q[5] / l, p[6], p[7], new float[]{c >> 16 & 255, c >> 8 & 255, c & 255}, a.glow()); }
            } }
    }
    private void fixture(int x, int y, int z, int i, int rb, int vx, int id) { if (Furniture.OWN[id] && !Furniture.MASS[id]) return; stand = Furniture.MASS[id] ? 128 : 0; fixed(x, y, z, i, rb, vx, id); stand = 0; }
    private void fixed(int x, int y, int z, int i, int rb, int vx, int id) {
        double gy = KV[R[i - 1] & 0xffff] == K_SMOOTH ? groundY(rb, y) - y : 0; lightAt(x + .5, y + .5, z + .5); int m = vx >> 8 & 127, dark = rgb(84, 80, 92);
        if (Props.hangs(id)) gy = 0; else { double top = Props.top(R[i - 1] & 255); if (top > 0 && id != Props.TABLE) gy = top - 1; }
        if (id >= Props.FIRST) { prop(x, y, z, gy, vx); return; }
        if (id == TORCH) { box(x, y, z, .44, gy - .1, .44, .56, gy + .55, .56, null, rgb(140, 96, 58), F_PLAIN, 0, 0, false); box(x, y, z, .4, gy + .5, .4, .6, gy + .66, .6, null, rgb(255, 178, 70), F_PLAIN, 1, 0, false); box(x, y, z, .45, gy + .66, .45, .55, gy + .8, .55, null, rgb(255, 236, 150), F_PLAIN, 1, 0, false); }
        else if (id == LANTERN) { box(x, y, z, .3, gy, .3, .7, gy + .08, .7, null, dark, F_PLAIN, 0, 0, false); box(x, y, z, .34, gy + .08, .34, .66, gy + .46, .66, null, rgb(255, 206, 110), F_PLAIN, 1, 0, false); box(x, y, z, .28, gy + .46, .28, .72, gy + .55, .72, null, dark, F_PLAIN, 0, 0, false); box(x, y, z, .42, gy + .55, .42, .58, gy + .68, .58, null, dark, F_PLAIN, 0, 0, false); }
        else if (id == DOOR) { float[] b = DOORB[(m & 4) != 0 ? m & 3 ^ 2 : m & 3][0]; int la = (m & 8) != 0 ? X_DOOR_HI : X_DOOR_LO; for (int q = 0; q < 6; q++) { int j = i + N6[q]; if (!LOP[R[j] & 0xffff]) ls = Math.max(ls, sky[j] / 15.0 * .9); } box(x, y, z, b[0], b[1], b[2], b[3], b[4], b[5], new int[]{la, la, la}, WHITE, F_BLOCK, 0, 0, false); }
        else { int s = m & 3; double e = .07; Buf o = cur; cur = ci; int[] q = new int[4]; for (int k = 0; k < 4; k++) { double u = k == 1 || k == 2 ? 1 : 0, w = k > 1 ? 1 : 0, px = s == 0 ? e : s == 1 ? 1 - e : u, pz = s == 2 ? e : s == 3 ? 1 - e : u; q[k] = V(x + px, y + w, z + pz, s == 0 ? 1 : s == 1 ? -1 : 0, 0, s == 2 ? 1 : s == 3 ? -1 : 0, F_CUT, WHITE, 0, X_LADDER, 0, ls, lw, lc, 1, u, 1 - w); } quad(q[0], q[1], q[2], q[3]); cur = o; }
    }
    private void cube(int x, int y, int z, int i, int vx, int id) {
        if (id == LIB || id == LIB_X || id == LIB_Z) { int[] F = FACE[what(vx)]; int s = shape(vx), m = vx >> 8 & 127; if (SEE[m] > 0) { glass(x, y, z, i, vx, s, F, hex(TINT[m]), SEE[m], BODY[m], m < Library.PICTURED && Library.layers > 0); return; } if (s == S_CUBE) { fullCube(x, y, z, i, id, F, WHITE, 0, 0); return; } int skip = 0; for (int f = 0; f < 6; f++) if (FOP[R[i + N6[f]] & 0xffff]) skip |= 1 << f; parts(x, y, z, s, F, WHITE, F_BLOCK, 0, skip); return; }
        int[] F = FACE[id]; if (F == null || Furniture.OWN[id] && (id!=GLASS || Openings.window(vx))) return; int col = hex(F[3]), s = vx >> 8 & 127; double em = GLOW[id]; if (id == GRASS) { tintAt(P + x, P + z); col = rgb(tr, tg, tb); }
        if (id == BENCH) { lightAt(x+.5,y+.72,z+.5); prop(x,y,z,0,Props.at(BENCH,3)); return; }
        if (id == BED || id == CHEST) { float[] b = boxes(vx)[0]; box(x, y, z, b[0], b[1], b[2], b[3], b[4], b[5], F, col, F_BLOCK, 0, 0, true); return; }
        if (id == GLASS && (s == S_CUBE || s == S_SLAB || s == S_PANEL_X || s == S_PANEL_Z)) glass(x, y, z, i, vx, s, F, 0xf6fcf8, WINDOW, 0, false); // the gaps in its frame
        if (s == S_CUBE) { fullCube(x, y, z, i, id, F, col, em, 0); return; }
        Buf o = cur; if (id == GLASS) cur = ci; int fl = id == GLASS ? F_CUT : F_BLOCK, skip = 0; for (int f = 0; f < 6; f++) if (FOP[R[i + N6[f]] & 0xffff]) skip |= 1 << f;
        if (s >= S_SLOPE && s < S_SLOPE + 4) slope(x, y, z, s - S_SLOPE, F, col, fl, em, skip); else if (s >= S_SLOPE_TOP && s < S_END) shaped(x, y, z, s, F, col, fl, em, skip); else if (s >= S_CORNER && s < S_COUNT) hip(x, y, z, (s - S_CORNER) & 3, s >= S_VALLEY, F, col, fl, em, skip);
        else if (s == S_FENCE) { box(x, y, z, .38, 0, .38, .62, 1, .62, F, col, fl, em, skip & 12, true); int[] fd = {0, 1, 4, 5}; for (int d : fd) { int n = R[i + N6[d]] & 0xffff; if (!((n >> 8 & 127) == S_FENCE && KV[n] == K_CUBE) && !FOP[n]) continue; for (double h : new double[]{.35, .72}) box(x, y, z, d == 0 ? .62 : d == 1 ? 0 : .44, h, d == 4 ? .62 : d == 5 ? 0 : .44, d == 0 ? 1 : d == 1 ? .38 : .56, h + .14, d == 4 ? 1 : d == 5 ? .38 : .56, F, col, fl, em, d == 0 ? 3 : d == 1 ? 3 : 48, true); } }
        else parts(x, y, z, s, F, col, fl, em, skip);
        cur = o;
    }
    /** Faces of something that lets light through, see glass.frag. Between two pieces of the same material there are none. */
    private void glass(int x, int y, int z, int i, int vx, int s, int[] F, int tint, int how, double body, boolean picture) {
        Buf o = cur; cur = wi; int own = what(vx); for (float[] b : SHAPES[s]) for (int f = 0; f < 6; f++) {
            boolean rim = f == 0 ? b[3] == 1 : f == 1 ? b[0] == 0 : f == 2 ? b[4] == 1 : f == 3 ? b[1] == 0 : f == 4 ? b[5] == 1 : b[2] == 0; int n = R[i + N6[f]] & 0xffff;
            if (rim && (FOP[n] || what(n) == own && (shape(n) == S_CUBE || shape(n) == s && !(s == S_SLAB && f == 3)))) continue; int[] p = new int[4]; double r = rim ? .5 : 0; lightAt(x + (b[0] + b[3]) / 2 + DIR[f][0] * r, y + (b[1] + b[4]) / 2 + DIR[f][1] * r, z + (b[2] + b[5]) / 2 + DIR[f][2] * r); boolean wet = rim && (n & 255) == WATER; if (wet) wetGlass++; anyGlass++;
            for (int q = 0; q < 4; q++) { corner(f, q == 1 || q == 2 ? 1 : 0, q > 1 ? 1 : 0, co); double X = b[0] + co[0] * (b[3] - b[0]), Y = b[1] + co[1] * (b[4] - b[1]), Z = b[2] + co[2] * (b[5] - b[2]); p[q] = V(x + X, y + Y, z + Z, DIR[f][0], DIR[f][1], DIR[f][2], F_GLASS, tint, body, F[f == 2 ? 0 : f == 3 ? 2 : 1], how | (wet ? 8 : 0) | (picture ? 16 : 0), ls, lw, lc, 1, f < 2 ? Z : X, f == 2 || f == 3 ? Z : 1 - Y); }
            quad(p[0], p[1], p[2], p[3]); }
        cur = o;
    }
    private int anyGlass, wetGlass;
    private void parts(int x, int y, int z, int s, int[] F, int col, int fl, double em, int skip) {
        for (float[] b : SHAPES[s < S_COUNT ? s : 0]) { int sk = 0; for (int f = 0; f < 6; f++) if ((skip >> f & 1) != 0 && (f == 0 ? b[3] == 1 : f == 1 ? b[0] == 0 : f == 2 ? b[4] == 1 : f == 3 ? b[1] == 0 : f == 4 ? b[5] == 1 : b[2] == 0)) sk |= 1 << f; box(x, y, z, b[0], b[1], b[2], b[3], b[4], b[5], F, col, fl, em, sk, true); }
    }
    /** Anything from Shapes: its faces one after another, without those that lie against a whole block. */
    private void shaped(int x, int y, int z, int s, int[] F, int col, int fl, double em, int skip) {
        for (Shapes.Face a : Shapes.FACES[s]) { if (a.side() >= 0 && (skip >> a.side() & 1) != 0) continue; double[][] p = a.p(), n = a.n(), t = a.t(); int[] q = new int[p.length]; for (int k = 0; k < p.length; k++) { double[] c = p[k], m = n[k]; lightAt(x + c[0] + m[0] * .3, y + c[1] + m[1] * .3, z + c[2] + m[2] * .3); q[k] = V(x + c[0], y + c[1], z + c[2], m[0], m[1], m[2], fl, col, em, F[a.lay()], (s>=S_ROUND && s<S_ROUND+3 || s==S_DOME || s==S_BALL) ? 0 : 0x0f, ls, lw, lc, 1, t[k][0], t[k][1]); } if (q.length == 4) quad(q[0], q[1], q[2], q[3]); else tri(q[0], q[1], q[2]); }
    }
    private void slope(int x, int y, int z, int d, int[] F, int col, int fl, double em, int skip) {
        // local frame: a runs up the slope, c runs across it
        double[][] ax = {{1, 0, 0, 1, 0, 0}, {-1, 0, 1, -1, 1, 1}, {0, 1, 0, -1, 1, 0}, {0, -1, 1, 1, 0, 1}}; double[] A = ax[d]; double ux = A[0], uz = A[1], cx = -A[1] * (d < 2 ? 1 : 1), cz = A[0]; // across = up rotated by 90 degrees
        double ox = (ux < 0 ? 1 : 0) + (cx < 0 ? 1 : 0), oz = (uz < 0 ? 1 : 0) + (cz < 0 ? 1 : 0), r = Math.sqrt(.5); int[] q = new int[4]; double[][] P4 = {{0, 0}, {0, 1}, {1, 1}, {1, 0}};
        for (int k = 0; k < 4; k++) { double a = P4[k][0], c = P4[k][1], px = ox + ux * a + cx * c, pz = oz + uz * a + cz * c; lightAt(x + px - ux * .3, y + a + .4, z + pz - uz * .3); q[k] = V(x + px, y + a, z + pz, -ux * r, r, -uz * r, fl, col, em, F[0], 0x05, ls, lw, lc, 1, c, 1 - a); } quad(q[0], q[1], q[2], q[3]);
        int back = ux > 0 ? 0 : ux < 0 ? 1 : uz > 0 ? 4 : 5; box(x, y, z, 0, 0, 0, 1, 1, 1, F, col, fl, em, (63 ^ (1 << back | 8)) | skip, true);
        for (int side = 0; side < 2; side++) { double nx = side == 0 ? -cx : cx, nz = side == 0 ? -cz : cz; int f = nx > 0 ? 0 : nx < 0 ? 1 : nz > 0 ? 4 : 5; if ((skip >> f & 1) != 0) continue; int[] t = new int[3]; double[][] pa = {{0, 0}, {1, 0}, {1, 1}}; for (int k = 0; k < 3; k++) { double px = ox + ux * pa[k][0] + cx * side, pz = oz + uz * pa[k][0] + cz * side; lightAt(x + px + nx * .3, y + pa[k][1], z + pz + nz * .3); t[k] = V(x + px, y + pa[k][1], z + pz, nx, 0, nz, fl, col, em, F[1], 0, ls, lw, lc, 1, pa[k][0], 1 - pa[k][1]); } if (side == 0) tri(t[0], t[2], t[1]); else tri(t[0], t[1], t[2]); }
    }
    /** Corner of a roof: a hip where two slopes meet outside, a valley where they meet inside. */
    private void hip(int x, int y, int z, int d, boolean valley, int[] F, int col, int fl, double em, int skip) {
        double hx = d == 0 || d == 3 ? 1 : 0, hz = d < 2 ? 1 : 0, lx = 1 - hx, lz = 1 - hz, r = Math.sqrt(.5), vv = valley ? 1 : 0; /* the hip line runs from the low corner to the high one */
        for (int half = 0; half < 2; half++) { boolean alongX = half == 0; /* this half rises with x (valley) or with z (hip) */ double[] a = {lx, 0, lz}, b = {hx, 1, hz}, c = {hx, vv, lz}, e = {lx, vv, hz}, m = alongX ? c : e; boolean risesX = alongX == valley; double nx = risesX ? (hx > .5 ? -r : r) : 0, nz = risesX ? 0 : (hz > .5 ? -r : r); double[][] t = {a, m, b}; int[] q = new int[3]; for (int k = 0; k < 3; k++) { double[] p = t[k]; lightAt(x + p[0] + nx * .4, y + p[1] + .4, z + p[2] + nz * .4); double run = risesX ? (hx > .5 ? p[0] : 1 - p[0]) : hz > .5 ? p[2] : 1 - p[2], across = risesX ? p[2] : p[0]; q[k] = V(x + p[0], y + p[1], z + p[2], nx, r, nz, fl, col, em, F[0], 0, ls, lw, lc, 1, across, 1 - run); }
            double ux = m[0] - a[0], uy = m[1] - a[1], uz = m[2] - a[2], wx = b[0] - a[0], wy = b[1] - a[1], wz = b[2] - a[2]; boolean up = uz * wx - ux * wz > 0; if (up) tri(q[0], q[1], q[2]); else tri(q[0], q[2], q[1]); }
        int fx = hx > .5 ? 0 : 1, fz = hz > .5 ? 4 : 5; box(x, y, z, 0, 0, 0, 1, 1, 1, F, col, fl, em, (valley ? 63 ^ (1 << fx | 1 << fz | 8) : 63 ^ 8) | skip, true);
        /* the two sides that are triangles: for a hip those at the high corner, for a valley the opposite ones */
        for (int k = 0; k < 2; k++) { boolean sx = k == 0; int f = sx ? valley ? fx ^ 1 : fx : valley ? fz ^ 1 : fz; if ((skip >> f & 1) != 0) continue; double at = sx ? valley ? lx : hx : valley ? lz : hz, n = at > .5 ? 1 : -1; double[] lo = sx ? new double[]{at, 0, lz} : new double[]{lx, 0, at}, hi0 = sx ? new double[]{at, 0, hz} : new double[]{hx, 0, at}, hi1 = {hi0[0], 1, hi0[2]}; double[][] t = {lo, hi0, hi1}; int[] q = new int[3]; for (int j = 0; j < 3; j++) { double[] p = t[j]; lightAt(x + p[0] + (sx ? n * .3 : 0), y + p[1], z + p[2] + (sx ? 0 : n * .3)); q[j] = V(x + p[0], y + p[1], z + p[2], sx ? n : 0, 0, sx ? 0 : n, fl, col, em, F[1], 0, ls, lw, lc, 1, sx ? p[2] : p[0], 1 - p[1]); }
            double c = sx ? (hi0[2] - lo[2]) * -n : (hi0[0] - lo[0]) * n; if (c > 0) tri(q[0], q[1], q[2]); else tri(q[0], q[2], q[1]); }
    }
    /** A number of its own for every block of the world, never 0. */
    private static int seed(int x, int y, int z) { int h = x * 0x2c1b3c6d ^ y * 0x297a2d39 ^ z * 0x5f356495; h = (h ^ h >>> 15) * 0x2c1b3c6d; h = (h ^ h >>> 12) * 0x297a2d39; return h ^ h >>> 15 | 1; }
    /** Materials without an up or down: every block shows its texture turned another way. */
    static final boolean[] TURNS = new boolean[256]; static { for (int l : new int[]{X_DIRT, X_STONE, X_SAND, X_SNOW, X_CLAY, X_SLATE, X_MOSS, X_ICE, X_SKYSTONE, X_ORE, X_DEEPORE, X_PATH, X_CAP, X_BEDROCK, X_TURF_TOP, X_LEAFB, X_NEEDLEB, X_BLOSSOMB}) TURNS[l] = true; }
    /** A block of natural ground. Tops of turf are remembered, because grass grows there. */
    private void natural(int x, int y, int z, int i, int id, int wx, int wz) {
        if (FOP[R[i + 1] & 0xffff] && FOP[R[i - 1] & 0xffff] && FOP[R[i + H] & 0xffff] && FOP[R[i - H] & 0xffff] && FOP[R[i + RZ] & 0xffff] && FOP[R[i - RZ] & 0xffff]) return;
        int[] F = FACE[id]; int col = hex(F[3]); if (id == GRASS) { tintAt(P + x, P + z); col = rgb(tr, tg, tb); } fullCube(x, y, z, i, id, F, col, GLOW[id], seed(wx, y, wz));
    }
    /** A block of leaves: six faces with gaps, and a few twigs that stick out so that crowns look soft. */
    private void foliage(int x, int y, int z, int i, int id, int wx, int wz) {
        int open = 0; for (int f = 0; f < 6; f++) { int nb = R[i + N6[f]] & 0xffff; if (KV[nb] != K_LEAF && !FOP[nb]) open |= 1 << f; } if (open == 0) return;
        int col = leafColor(id, wx, wz, y), h = seed(wx, y, wz), la = id == L_PINE ? X_NEEDLEB : id == L_CHERRY ? X_BLOSSOMB : X_LEAFB;
        boolean frost=frostAt(x,z,i,y);
        if(frost)col=snowy(col,(open & 4)!=0?.82:.36);
        Buf o = cur; cur = ci; double nx = 0, ny = 0, nz = 0;
        for (int f = 0; f < 6; f++) {
            if ((open >> f & 1) == 0) continue; nx += DIR[f][0]; ny += DIR[f][1]; nz += DIR[f][2]; int fi = i + N6[f], t = h >>> f * 3 & 3; int[] p = new int[4]; double[] aos = new double[4];
            for (int q = 0; q < 4; q++) {
                double u = q == 1 || q == 2 ? 1 : 0, w = q > 1 ? 1 : 0; corner(f, u, w, co); int sx = co[0] > .5 ? H : -H, sy = co[1] > .5 ? 1 : -1, sz = co[2] > .5 ? RZ : -RZ, U = f < 2 ? sy : sx, Vv = f < 4 ? sz : sy, s = 0, wa = 0, c = 0, n = 0, full = 0;
                for (int k = 0; k < 4; k++) { int j = fi + ((k & 1) != 0 ? U : 0) + (k > 1 ? Vv : 0), v = R[j] & 0xffff; if (KV[v] == K_LEAF || LOP[v]) full++; if (!LOP[v]) { s += sky[j]; wa += warm[j]; c += cool[j]; n++; } }
                double k = 1.0 / (Math.max(n, 1) * 15), ao = (1 - .15 * full) * (f == 3 ? .74 : f == 2 ? 1 : .90); aos[q] = ao; int g = q + t & 3;
                p[q] = V(x + co[0], y + co[1], z + co[2], DIR[f][0] * .8 + (co[0] - .5) * .7, DIR[f][1] * .8 + (co[1] - .5) * .7 + .25, DIR[f][2] * .8 + (co[2] - .5) * .7, F_CUT, frost && DIR[f][1]>0 ? snowy(col,.94) : col, 0, la, u8(.22), s * k, wa * k, c * k, ao, g == 1 || g == 2 ? 1 : 0, g > 1 ? 0 : 1);
            }
            if (aos[0] + aos[2] >= aos[1] + aos[3]) quad(p[0], p[1], p[2], p[3]); else quad(p[1], p[2], p[3], p[0]);
        }
        cur = o; double L = Math.sqrt(nx * nx + ny * ny + nz * nz); if (L < .5 || (h >>> 20 & 3) == 0) return; nx /= L; ny /= L; nz /= L; lightAt(x + .5 + nx * .8, y + .5 + ny * .8, z + .5 + nz * .8); double r1 = (h >>> 8 & 255) / 255.0, r2 = (h >>> 16 & 255) / 255.0;
        leaf(x + .5 + nx * .42 + (r1 - .5) * .5, y + .5 + ny * .42 + (r2 - .5) * .4, z + .5 + nz * .42 + (r2 - .5) * .5, nx + (r1 - .5) * .5, ny + .4, nz + (r2 - .5) * .5, r1, col, id == L_PINE ? X_NEEDLE : id == L_CHERRY ? X_BLOSSOM : X_LEAF, .95 + r2 * .35, ls, lw, lc, .95);
    }
    /** By texture layer, how natural blocks may differ: 2 turned, 1 mirrored, 0 not at all. */ static final byte[] RULES = new byte[256]; static { for (int la = 0; la < 256; la++) RULES[la] = (byte) (TURNS[la] ? 2 : la == X_LOGTOP || la >= X_BARK_OAK && la <= X_BARK_ANCIENT || la >= X_P_OAK && la <= X_MARBLE || la == X_THATCH || la == X_PLASTER || la == X_WOOL || la == X_ROOF || la == X_COBBLE ? 0 : 1); }
    /** Whole blocks that Rust will write together. Anything else that writes a vertex has them written first, so the order stays. */ private static final int QUEUE = 256; private final int[] queue = new int[QUEUE * 10]; private int waiting;
    @Override protected int next() { flush(); return super.next(); }
    @Override protected int V(double x, double y, double z, double nx, double ny, double nz, int flag, int col, double em, int layer, int mat, double ls, double lw, double lc, double ao, double tu, double tv) { if (waiting > 0) flush(); return super.V(x, y, z, nx, ny, nz, flag, col, em, layer, mat, ls, lw, lc, ao, tu, tv); }
    private void flush() {
        int n = waiting; if (n == 0) return; waiting = 0; room(n * 24); si.need(n * 36); gq.need(n * 4); Core.cubes(n, queue, (CUBIC ? 1 : 0) | (shallow ? 2 : 0), v.n / VERT, R, sky, warm, cool, v.a, vf, si.a, si.n, gq.a, gq.n, made);
        v.n += made[0] * 4 * VERT; si.n += made[0] * 6; gq.n += made[1];
    }
    /** One whole block. seed 0 keeps the texture as it is; any other number turns and shades it a little, so natural blocks differ. */
    private void fullCube(int x, int y, int z, int i, int id, int[] F, int col, double em, int seed) {
        boolean glass = id == GLASS; Buf o = cur; if (glass) cur = ci;
        if (Core.on && cur == si) { if (waiting == QUEUE) flush(); int k = waiting++ * 10; long e = Double.doubleToRawLongBits(em); queue[k] = i; queue[k + 1] = id; queue[k + 2] = seed; queue[k + 3] = col; queue[k + 4] = (int) e; queue[k + 5] = (int) (e >>> 32); queue[k + 6] = F[0]; queue[k + 7] = F[1]; queue[k + 8] = F[2]; return; }
        for (int f = 0; f < 6; f++) {
            int nb = R[i + N6[f]] & 0xffff; if (FOP[nb] && (CUBIC || KV[nb] != K_SMOOTH) || glass && nb == id) continue; int fi = i + N6[f], la = F[f == 2 ? 0 : f == 3 ? 2 : 1]; if (shallow && unlit(fi, f)) continue; int[] p = new int[4]; double[] aos = new double[4];
            // convex edges get a painted bevel: bits are u-, u+, v-, v+
            int edge = 0; for (int e = 0; e < 4; e++) { corner(f, e == 0 ? 0 : e == 1 ? 1 : .5, e == 2 ? 0 : e == 3 ? 1 : .5, co); int st = co[0] != .5 && f > 1 ? (co[0] > .5 ? H : -H) : co[1] != .5 && f != 2 && f != 3 ? (co[1] > .5 ? 1 : -1) : (co[2] > .5 ? RZ : -RZ); if (!FOP[R[i + st] & 0xffff]) edge |= 1 << e; }
            int turn = 0; boolean flip = false; if (seed != 0) { int s = seed >>> f * 4; if (TURNS[la]) turn = s & 3; else flip = (s & 1) != 0 && RULES[la] == 1; for (int k = 0; k < turn; k++) edge = (edge & 1) << 2 | (edge & 4) >> 1 | (edge & 2) << 2 | (edge & 8) >> 3; if (flip) edge = edge & 12 | (edge & 1) << 1 | (edge & 2) >> 1; edge |= (seed >>> 24 | 1) << 8; }
            for (int q = 0; q < 4; q++) {
                double u = q == 1 || q == 2 ? 1 : 0, w = q > 1 ? 1 : 0; corner(f, u, w, co); int sx = co[0] > .5 ? H : -H, sy = co[1] > .5 ? 1 : -1, sz = co[2] > .5 ? RZ : -RZ, U = f < 2 ? sy : sx, Vv = f < 4 ? sz : sy; boolean o0 = LOP[R[fi] & 0xffff], o1 = LOP[R[fi + U] & 0xffff], o2 = LOP[R[fi + Vv] & 0xffff], o3 = o1 && o2 || LOP[R[fi + U + Vv] & 0xffff]; int s = 0, wa = 0, c = 0, n = 0;
                if (!o0) { s += sky[fi]; wa += warm[fi]; c += cool[fi]; n++; } if (!o1) { s += sky[fi + U]; wa += warm[fi + U]; c += cool[fi + U]; n++; } if (!o2) { s += sky[fi + Vv]; wa += warm[fi + Vv]; c += cool[fi + Vv]; n++; } if (!o3) { s += sky[fi + U + Vv]; wa += warm[fi + U + Vv]; c += cool[fi + U + Vv]; n++; }
                double k = 1.0 / (Math.max(n, 1) * 15), ao = 1 - .17 * ((o1 ? 1 : 0) + (o2 ? 1 : 0) + (o3 ? 1 : 0)); aos[q] = ao; p[q] = V(x + co[0], y + co[1], z + co[2], DIR[f][0], DIR[f][1], DIR[f][2], glass ? F_CUT : F_BLOCK, col, em, la, glass ? 0 : edge, s * k, wa * k, c * k, ao, tu(q + turn & 3, flip), tv(q + turn & 3));
            }
            if (f == 2 && id == GRASS && R[i]!=MOWN && (nb&255)!=Props.RUG && seed != 0 && KV[nb] != K_FLUID) { gq.need(4); for (int q = 0; q < 4; q++) gq.a[gq.n++] = p[q]; }
            if (aos[0] + aos[2] >= aos[1] + aos[3]) quad(p[0], p[1], p[2], p[3]); else quad(p[1], p[2], p[3], p[0]);
        }
        cur = o;
    }
    /** Do all cells in front of a block face lie in the dark? i is the cell in front of it. */
    private boolean unlit(int i, int f) { int a = f < 2 ? 1 : H, b = f < 4 ? RZ : 1; return (sky[i] | sky[i + a] | sky[i - a] | sky[i + b] | sky[i - b] | sky[i + a + b] | sky[i + a - b] | sky[i - a + b] | sky[i - a - b]) == 0; }
    /** Where the dark parts are left out, black panes close the holes through which one would look into nothing. */
    private void plugs() {
        lw = lc = 0; ls = 1 / 255.0; for (int z = 0; z < CS; z++) for (int x = 0; x < CS; x++) { int b = H * (P + x + RS * (P + z)), t = Math.min(H - 2, top[P + x + RS * (P + z)] + 1); for (int y = 1; y <= t; y++) { int i = b + y; if (sky[i] <= 0 || sky[i] > 4 || LOP[R[i] & 0xffff]) continue;
            for (int f = 0; f < 6; f++) { int j = i + N6[f]; if (sky[j] != 0 || LOP[R[j] & 0xffff]) continue; int[] q = new int[4]; for (int k = 0; k < 4; k++) { corner(f, k == 1 || k == 2 ? 1 : 0, k > 1 ? 1 : 0, co); q[k] = V(x + co[0], y + co[1], z + co[2], -DIR[f][0], -DIR[f][1], -DIR[f][2], F_PLAIN, 0x101010, 0, 0, 0, ls, 0, 0, 1, 0, 0); } quad(q[0], q[3], q[2], q[1]); } } }
    }
    private static double tu(int q, boolean flip) { return (q == 1 || q == 2) != flip ? 1 : 0; } private static double tv(int q) { return q > 1 ? 0 : 1; }

    // ------------------------------------------------------------ distant terrain
    private Gen.Col[] lodC = {}; private static final java.util.Map<String, double[]> LT = java.util.Map.ofEntries(java.util.Map.entry("oak", new double[]{L_OAK, 2.6, 6.5}), java.util.Map.entry("autumn", new double[]{L_AUTUMN, 2.6, 6.5}), java.util.Map.entry("joak", new double[]{L_JUNGLE, 2.8, 8}), java.util.Map.entry("birch", new double[]{L_BIRCH, 1.9, 8}), java.util.Map.entry("cherry", new double[]{L_CHERRY, 3, 6}), java.util.Map.entry("acacia", new double[]{L_ACACIA, 3, 7}), java.util.Map.entry("jungle", new double[]{L_JUNGLE, 4, 16}), java.util.Map.entry("pine", new double[]{L_PINE, 2.2, 8}), java.util.Map.entry("palm", new double[]{L_JUNGLE, 2, 9}), java.util.Map.entry("willow", new double[]{L_WILLOW, 3.4, 7}), java.util.Map.entry("giant", new double[]{L_ELDER, 5.4, 25}));
    /** A coarse tile of distant land with n by n cells. step 4: single trees, step 16: a card per tree crown, step 64: only colours. */
    public MeshData lod(int x0, int z0, int step, int n, boolean trees) {
        int S = n + 3; if (lodC.length < S * S) { lodC = new Gen.Col[S * S]; for (int i = 0; i < lodC.length; i++) lodC[i] = new Gen.Col(); }
        for (int j = 0; j < S; j++) for (int i = 0; i < S; i++) { Gen.Col o = lodC[i + j * S]; double x = x0 + (i - 1) * step, z = z0 + (j - 1) * step; if (step > 16) { gen.land(x, z, o); Gen.dry(o); } else gen.column(x, z, o); if (o.edge < step * .55 && stream(o, step)) o.h = Math.min(o.h, o.near - .5); }
        parts = false; begin(n * step <= 260 ? 240 : n * step <= 1030 ? 60 : 15); double sink = step > 16 ? 5 : step > 4 ? 1.2 : .3;
        for (int j = 0; j <= n; j++) for (int i = 0; i <= n; i++) {
            int k = i + 1 + (j + 1) * S; Gen.Col o = lodC[k]; double sx = (lodC[k + 1].h - lodC[k - 1].h) / (2 * step), sz = (lodC[k + S].h - lodC[k - S].h) / (2 * step), L = Math.sqrt(1 + sx * sx + sz * sz), ny = 1 / L; int t = gen.cover(o, ny * (step > 16 ? .86 : step > 4 ? .92 : 1), o.h, x0 + i * step, z0 + j * step); int[] M = MAT[t]; double r = M[0], gg = M[1], b = M[2]; if (t == GRASS) { r = o.r; gg = o.g; b = o.b; }
            if (step > 4 && t == GRASS) { double f = Noise.clamp(o.tree * (step > 16 ? 1.1 : .5), 0, .8) * (1 - o.mm); int c = LEAFC[Gen.leaf(o)]; r += ((c >> 16 & 255) * .8 - r) * f; gg += ((c >> 8 & 255) * .8 - gg) * f; b += ((c & 255) * .8 - b) * f; }
            float[] W_ = SURF[t]; V(i * step, Math.max(0, o.h - (o.h > SEA && o.h < SEA + sink + .3 ? Math.max(0, o.h - SEA - .3) : sink)), j * step, -sx / L, ny, -sz / L, F_GROUND, rgb(r, gg, b), 0, 0, u8(W_[0]) | u8(W_[1]) << 8 | u8(W_[2]) << 16 | u8((float) gen.white(o, o.h, x0 + i * step, z0 + j * step)) << 24, 1, 0, 0, 1, 0, 0);
        }
        for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { int a = i + j * (n + 1), b = a + n + 1; /* cut each square along its flatter diagonal, so ridges and cliff edges stay straight instead of turning into teeth */ int k0 = i + 1 + (j + 1) * S; double d1 = Math.abs(lodC[k0].h - lodC[k0 + S + 1].h), d2 = Math.abs(lodC[k0 + 1].h - lodC[k0 + S].h); if (d2 < d1 || d1 == d2 && (i + j & 1) != 0) { tri(a, b, a + 1); tri(a + 1, b, b + 1); } else { tri(a, b, b + 1); tri(a, b + 1, a + 1); } }
        cur = wi; double wy = SEA - .14; for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { if (!sea(i, j, S)) continue; int i0 = i; while (i + 1 < n && sea(i + 1, j, S)) i++; int a = far(i0 * step, wy, (j + 1) * step, null); far((i + 1) * step, wy, (j + 1) * step, null); far((i + 1) * step, wy, j * step, null); far(i0 * step, wy, j * step, null); quad(a, a + 1, a + 2, a + 3); }
        if (step <= 16) for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { // rivers and lakes: the land around them cuts out their shape
            double ref = 0; boolean any = false; for (int q = 0; q < 4; q++) { Gen.Col o = lodC[i + 1 + (q & 1) + (j + 1 + (q >> 1)) * S]; if (o.near < SEA || !stream(o, step)) continue; ref = Math.max(ref, o.near); any |= o.wl >= 0 || o.edge < step * .55; } if (!any) continue;
            int a = v.n / 7; for (int q = 0; q < 4; q++) { int di = q == 1 || q == 2 ? 1 : 0, dj = q < 2 ? 1 : 0; Gen.Col o = lodC[i + 1 + di + (j + 1 + dj) * S]; far((i + di) * step, (o.near >= SEA && stream(o, step) ? o.near : ref) - .04, (j + dj) * step, o); } quad(a, a + 1, a + 2, a + 3);
        }
        cur = si; if (step == 16) for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) { // far woods: one or two cards per crown
            Gen.Col o = lodC[i + 1 + (j + 1) * S]; if (o.h < SEA + 2 || o.edge < (gen.S.ecology ? 2 : 14) || o.mm > .5) continue; if(gen.S.ecology && (o.tree<=0 || o.surfaceBio==4 || o.surfaceBio==Gen.BADLANDS || o.surfaceBio==Gen.GLADE)) continue;
            int c = Gen.leaf(o); boolean pine = c == L_PINE; double many = Math.min(3, o.tree * 2.6); int X = x0 + i * step, Z = z0 + j * step;
            for (int q = 0; q < 3; q++) { if (N.hash(X + q, Z, 77) > many - q) break; double u = N.hash(X, Z + q, 78), w = N.hash(X + q, Z, 79), y = (o.h * (1 - u) + lodC[i + 2 + (j + 1) * S].h * u) * (1 - w) + (lodC[i + 1 + (j + 2) * S].h * (1 - u) + lodC[i + 2 + (j + 2) * S].h * u) * w - 1, tall = .8 + .5 * N.hash(X, Z, 80 + q); if(gen.S.ecology) tall*=(o.surfaceBio==7 || o.surfaceBio==29 ? .73 : o.surfaceBio==Gen.ELDER ? 1.75 : o.surfaceBio==6 ? 1.38 : 1)*(1-.26*o.exposure);
                int m = pine ? 3 : 2; for (int k = 0; k < m; k++) { double f = k / (double) m; leaf((i + u) * step + (pine ? 0 : (k - .5) * 3), y + (pine ? 3.5 + k * 4 : 5.2 + k * 1.3) * tall, (j + w) * step + (pine ? 0 : (k - .5) * 2.2), (k - .5) * .5, .8, .25, N.hash(X, Z + k, q), gen.snowTree(o,X,Z)?snowy(leafColor(c,X,Z,k),.68+.22*f):leafColor(c,X,Z,k), pine ? X_NEEDLE : c == L_CHERRY ? X_BLOSSOM : X_LEAF, (pine ? 5.6 - k * 1.5 : 5.6) * Math.min(1, tall), 1, 0, 0, .8 + .2 * f); } }
        }
        if (trees) { int c = n * step / 16, cx0 = Math.floorDiv(x0, 16), cz0 = Math.floorDiv(z0, 16); for (int q = 0; q < c * c; q++) for (Gen.Tree t : gen.treesFor(cx0 + q % c, cz0 + q / c)) {
            double[] s = LT.get(t.t); if (s == null) continue; boolean pine = t.t.equals("pine"); int m = pine ? 5 : 6, la = pine ? X_NEEDLE : t.t.equals("cherry") ? X_BLOSSOM : X_LEAF;
            for (int k = 0; k < m; k++) { double a = k * 2.4 + t.seed, f = k / (double) m, dx, dy, dz, sz; if (pine) { dx = Math.cos(a) * .4; dz = Math.sin(a) * .4; dy = 2.5 + f * 11; sz = 5.4 * (1 - f * .72); } else { dx = k > 0 ? Math.cos(a) * s[1] * .62 : 0; dz = k > 0 ? Math.sin(a) * s[1] * .62 : 0; dy = s[2] - 1.4 + k % 3 * .9; sz = s[1] * 1.45; }
                if(t.height>0) {
                    dy=pine ? 2+f*t.height : t.height+1-(1-f)*Math.max(1,t.height*.27);
                    double scale=t.crown/s[1];
                    dx*=scale; dz*=scale;
                    sz*=pine ? scale : .77*scale;
                }
                leaf(t.x - x0 + .5 + dx, t.y + dy, t.z - z0 + .5 + dz, pine ? Math.cos(a) * .7 : dx / s[1], .75, pine ? Math.sin(a) * .7 : dz / s[1], N.hash(t.x, t.z, k), t.snowy?snowy(leafColor((int) s[0],t.x,t.z,k),.65+.30*f):leafColor((int) s[0], t.x, t.z, k), la, Math.min(sz, 6), 1, 0, 0, .8 + .2 * f); } } }
        return finish();
    }
    private static boolean stream(Gen.Col o, int step) { return o.ww > (step > 4 ? 2.4 : 0); }
    private boolean sea(int i, int j, int S) { for (int q = 0; q < 4; q++) if (lodC[i + 1 + (q & 1) + (j + 1 + (q >> 1)) * S].h < SEA + .4) return true; return false; }
    private int far(double x, double y, double z, Gen.Col o) { return V(x, y, z, 0, 1, 0, F_WATER, 0xffffff, o == null ? 0 : o.foam * .7, 0, 0, 1, 0, 0, 1, o == null ? 0 : 1 + o.fx * .2, o == null ? 0 : 1 + o.fz * .2); }
}
