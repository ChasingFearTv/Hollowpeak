"""Paints the textures of a body: python paint_body.py <body.npz from build_mannequins.py> <folder> <male|female>   (Python with numpy, numba and Pillow)
Every texel knows its place on the body, so lines, seams and cloth are drawn where they belong, whatever the layout of the texture. Writes basecolor, normal
(glTF way: green is up) and orm (occlusion, roughness, metal)."""
import sys, os, numpy as np, numba as nb
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import cage as G, forms as F
from forms import smooth, bump, stroke, fold, noise, path, curve
S = 2048
def rgb(h): return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float) / 255

@nb.njit(cache=False)
def raster(uv, q, att, S):
    K = att.shape[1]; out = np.zeros((S, S, K), np.float32); who = np.full((S, S), -1, np.int32)
    for f in range(len(q)):
        for k in range(2):
            ids = (0, k + 1, k + 2); ax, ay = uv[f, 0, 0] * S - .5, (1 - uv[f, 0, 1]) * S - .5; bx, by = uv[f, k + 1, 0] * S - .5, (1 - uv[f, k + 1, 1]) * S - .5; cx, cy = uv[f, k + 2, 0] * S - .5, (1 - uv[f, k + 2, 1]) * S - .5
            A = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
            if abs(A) < 1e-9: continue
            for y in range(max(0, int(np.floor(min(ay, by, cy)))), min(S - 1, int(np.ceil(max(ay, by, cy)))) + 1):
                for x in range(max(0, int(np.floor(min(ax, bx, cx)))), min(S - 1, int(np.ceil(max(ax, bx, cx)))) + 1):
                    w1 = ((x - ax) * (cy - ay) - (cx - ax) * (y - ay)) / A; w2 = ((bx - ax) * (y - ay) - (x - ax) * (by - ay)) / A; w0 = 1 - w1 - w2; e = -.02
                    if w0 >= e and w1 >= e and w2 >= e:
                        who[y, x] = f
                        for c in range(K): out[y, x, c] = att[q[f, ids[0]], c] * w0 + att[q[f, ids[1]], c] * w1 + att[q[f, ids[2]], c] * w2
    return out, who

@nb.njit(parallel=True, cache=False)
def near(p, a, b):
    o = np.empty(len(p))
    for i in nb.prange(len(p)):
        m = 1e18
        for k in range(len(a)):
            dx, dy, dz = b[k, 0] - a[k, 0], b[k, 1] - a[k, 1], b[k, 2] - a[k, 2]; x, y, z = p[i, 0] - a[k, 0], p[i, 1] - a[k, 1], p[i, 2] - a[k, 2]; t = min(1., max(0., (x * dx + y * dy + z * dz) / (dx * dx + dy * dy + dz * dz + 1e-12))); x -= dx * t; y -= dy * t; z -= dz * t; m = min(m, x * x + y * y + z * z)
        o[i] = m ** .5
    return o

def blur(a, mask, r):
    """Blurs inside the painted places only."""
    def box(z, r):
        for ax in (0, 1):
            for _ in range(2): c = np.cumsum(np.pad(z, [(r + 1, r) if k == ax else (0, 0) for k in (0, 1)]), axis=ax, dtype=np.float64); n = z.shape[ax]; z = ((np.take(c, np.arange(2 * r + 1, n + 2 * r + 1), ax) - np.take(c, np.arange(n), ax)) / (2 * r + 1)).astype(np.float32)
        return z
    return box(a * mask, r) / np.maximum(1e-4, box(mask.astype(np.float32), r))

def grow(imgs, mask, steps=10):
    """Carries the colours over the edges of the pieces, so that nothing foreign shows at the seams."""
    for _ in range(steps):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            m2 = np.roll(mask, (dy, dx), (0, 1)) & ~mask
            for im in imgs: im[m2] = np.roll(im, (dy, dx), (0, 1))[m2]
            mask = mask | m2
    return mask

def main(npz, out, who):
    Z = np.load(npz); fem = who == 'female'; q, uv, reg_f, dig_f = Z['q'], Z['uv'].reshape(-1, 4, 2).astype(np.float64), Z['region'], Z['digit']; att = np.concatenate([Z['sheet'], Z['normal'], Z['loc'], Z['fin'], Z['ao'][:, None]], 1).astype(np.float64)
    T, W = raster(uv, q, att, S); mask = W >= 0; i = np.flatnonzero(mask.ravel()); A = T.reshape(-1, T.shape[2])[i].astype(np.float64); W_ = W.ravel()[i]; reg, dig, chart = reg_f[W_], dig_f[W_], Z['chart'][W_]
    p, n, loc, fin, ao = A[:, :3], A[:, 3:6], A[:, 6:9], A[:, 9:12], A[:, 12]; n = n / (np.linalg.norm(n, axis=1)[:, None] + 1e-9); sx, f, h = p.T; x = np.abs(sx); ahead, behind = smooth(.05, .5, n[:, 1]), smooth(.05, .5, -n[:, 1]); down = np.clip(-n[:, 2], 0, 1); top = np.clip(n[:, 2], 0, 1)
    D, L = F.fine(p, n, loc, fin, reg, dig, fem); col = np.zeros((len(p), 3)); rough = np.full(len(p), .62); mix = lambda m, c, k: col.__setitem__(m, col[m] + (c - col[m]) * np.asarray(k)[:, None])
    soft = noise(p, 16) * .6 + noise(p, 7) * .4; grain = noise(p, .9)
    # ---------------------------------------------------------------- skin
    skin = ~np.isin(reg, (G.TANK, G.SHORTS, G.MOUTH)); m = np.flatnonzero(skin); BASE, WARM, DARK, LIGHT = rgb('EEC6A1'), rgb('E3A081'), rgb('C08A6E'), rgb('F8D9B8'); INK = rgb('7C4634'); col[m] = BASE
    mix(m, LIGHT, np.clip(.11 * soft[m] * (1 - .6 * np.isin(reg[m], (G.HEAD,))) + .18 + .30 * top[m], 0, .5)); red = np.zeros(len(p)); red += np.isin(reg, (G.EAR,)) * .42 * smooth(31.5, 35, x); face = np.isin(reg, (G.HEAD, G.LIPS, G.SCALP))
    red += face * ahead * (.46 * bump(x, h, 20.5, 493, 7.5, 5.5) + .42 * bump(x, h, 0, 491.5, 4.5, 4) + .16 * bump(x, h, 0, 467, 7, 4)) + (reg == G.LEG) * (.32 * bump(x, h, 37.5, 143, 11, 10) * ahead + .14 * behind * bump(x, h, 38, 142, 9, 7)) + (reg == G.ARM) * (.36 * bump(x, h, 83, 332, 8, 8) * behind + .14 * bump(x, h, 79, 332, 7, 6) * ahead) + np.isin(reg, (G.CHEST,)) * .10
    a, t, d = loc.T; hnd = reg == G.HAND; red += hnd * ((d < 0) * .20 + (dig == 0) * (d > 0) * sum(.38 * bump(a, t, ka, kt, .05, .045) for ka, kt in F.KNUCKLES) + (dig > 0) * (.34 * smooth(.70, .95, fin[:, 0]) + .28 * np.exp(-((fin[:, 0] - .43) / .06) ** 2))); ft = reg == G.FOOT; red += ft * (.34 * smooth(3, .8, loc[:, 2]) + .34 * (dig > 10) * smooth(.3, .9, fin[:, 0]) + .22 * bump(f, h, -22, -4, 7, 9))
    mix(m, WARM, np.clip(red[m], 0, .75)); D[m] += (.014 * grain * (1 - .7 * face) + .02 * noise(p, 3) * (1 - face))[m]
    shade = np.clip(.55 * down + .9 * (1 - ao), 0, 1) ** 1.15; mix(m, DARK, np.clip(shade[m] * .62, 0, .7))
    # the face
    m = np.flatnonzero(face | (reg == G.NECK)); X, H, a_ = x[m], h[m], ahead[m]; E = G.EYE * ([1.06, 1.05] if fem else [1, 1]) + G.EYE_AT; lid = [E[11], E[10], E[9], E[7], E[5]]; over = lambda dx, dh, pts: [(u + dx, v + dh) for u, v in pts]
    mix(m, rgb('C98A6A'), .42 * a_ * np.clip(bump(X, H, 10.5, 509, 5, 5) + .8 * bump(X, H, 17, 512.3, 9, 2.6), 0, 1)); mix(m, INK, .72 * a_ * stroke(X, H, over(.2, 2.0, lid[1:]), .42)); D[m] -= .35 * a_ * stroke(X, H, over(.2, 2.0, lid[1:]), .7)
    mix(m, INK, .55 * a_ * stroke(X, H, [E[0], E[1], E[2], E[3], E[4]], .55)); mix(m, rgb('D08C6E'), .35 * a_ * stroke(X, H, over(0, -2.4, [E[0], E[2], E[4]]), 1.1))
    mix(m, rgb('8A4A38'), .80 * a_ * stroke(X, H, [(1.0, 487.4), (2.3, 488.0), (3.7, 487.9)], .55)); mix(m, rgb('C07C5E'), .50 * a_ * smooth(489.3, 487.5, H) * bump(X, H, 0, 486.3, 5.4, 2.2)); mix(m, rgb('CB8A69'), .30 * a_ * stroke(X, H, [(5.0, 493.5), (5.7, 490.5), (4.9, 487.8)], .8)); mix(m, LIGHT, .60 * a_ * np.clip(stroke(X, H, [(0, 508), (0, 500), (0, 494)], 1.3) + bump(X, H, .6, 493.3, 1.7, 1.6), 0, 1))
    mix(m, rgb('D79878'), .28 * a_ * bump(X, H, 0, 483.8, 1.3, 1.6)); lips = np.flatnonzero(reg == G.LIPS); mix(lips, rgb('D98F7A') if fem else rgb('DD9F82'), (.26 if fem else .22) * smooth(10.5, 7, x[lips])); mix(lips, LIGHT, .40 * bump(x[lips], h[lips], 1.5, 477.9, 3, .8)); mix(m, INK, .88 * a_ * stroke(X, H, [(0, 479.5), (4, 479.55), (9.4, 479.3)], .42, False)); mix(m, rgb('BD7A5E'), .55 * a_ * stroke(X, H, [(-4.2, 475.0), (0, 474.5), (4.2, 475.0)], .8)); rough[lips] = .42
    mix(m, rgb('9A5A45'), .5 * np.clip(stroke(X, H, [(0, 466.5), (9, 468), (16, 472.5)], 1.6), 0, 1) * smooth(.1, -.2, n[m, 2])); ears = np.flatnonzero(reg == G.EAR); mix(ears, rgb('A9634B'), .62 * smooth(.95, .45, ao[ears]))
    sc = np.flatnonzero(reg == G.SCALP); mix(sc, rgb('B79C7C'), .38 + .14 * np.clip(noise(p[sc], 1.1), -1, 1))
    # lines, nails
    mix(np.arange(len(p)), INK, L * .78); nl = F.nail(fin, dig); k = np.flatnonzero(nl > .02); mix(k, rgb('F3C6AE'), nl[k] * .9); tip = np.where(dig[k] > 10, smooth(.88, .93, fin[k, 0]), smooth(.955, .975, fin[k, 0])); mix(k, rgb('FBE9DA'), nl[k] * tip * .9); mix(k, rgb('FFF4EA'), nl[k] * .5 * bump(fin[k, 1], fin[k, 0], -.2, np.where(dig[k] > 10, .7, .9), .14, .07)); rough[k] = np.where(nl[k] > .5, .32, rough[k]); rough[m] -= .05 * ahead[m]
    mo = np.flatnonzero(reg == G.MOUTH); col[mo] = rgb('5E2A26')
    # ---------------------------------------------------------------- cloth
    seg = Z['rims']; A0, A1, kind = seg[:, :3].astype(np.float64), seg[:, 3:6].astype(np.float64), seg[:, 6].astype(int)
    def stitched(m, d, at, tone):
        """A row of stitches beside an edge: a groove with threads in it."""
        along = np.arctan2(p[m, 0], p[m, 1] - 3) * 42 + p[m, 2] * .9; g = np.exp(-((d - at) / .32) ** 2); D[m] -= .30 * np.exp(-((d - at) / .6) ** 2); th = g * smooth(-.25, .25, np.sin(along * 2 * np.pi / 2.3)); D[m] += .34 * th; mix(m, tone, .65 * th)
    m = np.flatnonzero(reg == G.TANK); X, FF, H = sx[m], f[m], h[m]; a_, b_ = ahead[m], behind[m]; C0, C1, C2 = rgb('9A9892'), rgb('6B6A66'), rgb('ACAAA3'); col[m] = C0; mix(m, C2, np.clip(.22 + .09 * soft[m] + .25 * top[m], 0, .6)); q_ = np.zeros(len(m))
    for pts, w, k in (([(46, 335), (28, 319), (6, 313)], 3.0, .85), ([(-46, 346), (-30, 326), (-12, 315)], 3.0, .9), ([(44, 318), (20, 309), (-6, 308)], 2.1, 1.0), ([(-45, 322), (-24, 311), (4, 309)], 2.1, 1.0), ([(46, 366), (36, 351), (20, 343)], 2.6, .8), ([(-46, 370), (-35, 356), (-24, 350)], 2.5, .75), ([(-9, 346), (-3, 328), (-1, 314)], 2.8, .35), ([(20, 346), (17, 331), (22, 314)], 2.8, .3), ([(44, 398), (37, 388), (27, 384)], 2.2, .7), ([(-44, 401), (-37, 391), (-28, 386)], 2.2, .7)): q_ += fold(X, H, pts, w, k) * a_
    if fem:
        for pts, w, k in (([(3, 372), (16, 367), (32, 371), (42, 380)], 2.6, .9), ([(-42, 380), (-32, 371), (-16, 367), (-3, 372)], 2.6, .9), ([(-7, 380), (0, 376), (7, 380)], 3.0, .25)): q_ += fold(X, H, pts, w, k) * a_
    else:
        for pts, w, k in (([(7, 374), (19, 370), (34, 375), (42, 384)], 4.0, .6), ([(-42, 384), (-34, 375), (-19, 370), (-7, 374)], 4.0, .6)): q_ += fold(X, H, pts, w, k) * a_
    for pts, w, k in (([(21, 420), (15, 398), (16, 372)], 3.6, .6), ([(-19, 418), (-14, 394), (-17, 368)], 3.6, .6), ([(5, 404), (2, 374), (6, 342)], 2.8, .35), ([(40, 372), (26, 350), (12, 334)], 2.8, .95), ([(-41, 378), (-28, 352), (-10, 332)], 2.8, .95), ([(44, 334), (20, 318), (-4, 312)], 2.6, 1.1), ([(-44, 328), (-22, 313), (4, 309)], 2.5, 1.1)): q_ += fold(-X, H, pts, w, k) * b_
    q_ *= np.interp(H, [318, 352], [.75, .38]); wave = noise(p[m], (13, 13, 4.2)); q_ += .35 * np.exp(-((H - 318) / 6) ** 2) * (1 - 2 * np.abs(wave)) + .16 * noise(p[m], (22, 22, 13)); D[m] += q_
    dn = near(p[m], A0[kind == 0], A1[kind == 0]); da = near(p[m], A0[kind == 1], A1[kind == 1]); de = np.minimum(dn, da); band = smooth(3.9, 3.4, de); D[m] += .55 * band + .07 * band * np.sin((np.arctan2(p[m, 0], p[m, 1]) * 40 + H) * 2 * np.pi / 1.9); mix(m, rgb('85877F'), band * .55); stitched(m, de, 4.5, rgb('C9CAC4')); weave = .03 * grain[m]; D[m] += weave * (1 - band); rough[m] = .90
    th = np.abs(n[m, 1]); mix(m, C1, .34 * smooth(.55, .25, th)); s_ = np.exp(-(((FF - np.where(H > 370, -2, 8)) / .8)) ** 2) * smooth(.45, .2, th) * (H < 372); D[m] -= .5 * s_; mix(m, C1, .55 * s_)
    m = np.flatnonzero(reg == G.SHORTS); X, FF, H = sx[m], f[m], h[m]; a_, b_ = ahead[m], behind[m]; B0, B1, B2 = rgb('4D504B'), rgb('272926'), rgb('6C706A'); col[m] = B0; mix(m, B2, np.clip(.14 + .08 * soft[m] + .2 * top[m], 0, .5)); q_ = np.zeros(len(m)); wide = 1.07 if fem else 1; xp = np.interp(H, [204, 225, 250, 275, 300], np.array([48.5, 48.5, 46.5, 42.5, 38]) * wide); ax = np.abs(X); panel = smooth(xp, xp + .5, ax)
    for s in (1, -1):
        for pts, w, k in (([(3, 262), (16, 271), (34, 275)], 2.4, .8), ([(4, 254), (20, 253), (38, 244)], 2.5, .8), ([(7, 244), (20, 238), (34, 233)], 2.2, .5), ([(30, 292), (22, 280), (10, 272)], 2.4, .55), ([(12, 214), (26, 219), (42, 214)], 2.2, .45)): q_ += fold(s * X + (1.5 if s < 0 else 0), H + (2 if s < 0 else 0), pts, w, k) * a_
        for pts, w, k in (([(5, 250), (22, 244), (44, 250)], 2.6, .95), ([(6, 262), (20, 254), (36, 256)], 2.4, .5), ([(8, 290), (20, 283), (36, 285)], 2.4, .5), ([(12, 216), (28, 221), (44, 216)], 2.2, .45)): q_ += fold(s * X - (1.5 if s < 0 else 0), H, pts, w, k) * b_
    q_ = .5 * q_ + .22 * noise(p[m], (15, 15, 9)); D[m] += q_; mix(m, B1, panel * .62); edge = np.exp(-((ax - xp) / .5) ** 2) * smooth(203, 212, H); D[m] -= .45 * edge; mix(m, rgb('1C1D1B'), .7 * edge); stitched(m, np.abs(ax - xp + 1.9) + 4, 4, rgb('7B7F78')); dh = near(p[m], A0[kind == 2], A1[kind == 2]); band = smooth(5.2, 4.9, dh); D[m] += .30 * band; stitched(m, dh, 4.2, rgb('82867F')); stitched(m, dh, 1.5, rgb('82867F')); mid = np.exp(-(X / .5) ** 2) * (H > 250) * smooth(246, 262, H); D[m] -= .35 * mid; mix(m, rgb('1C1D1B'), .5 * mid); D[m] += .025 * grain[m]; rough[m] = .84
    # the ink of the drawing where cloth ends on the skin, and around the neckline
    if len(seg): de = near(p, A0, A1); k = np.flatnonzero(de < 1.2); mix(k, np.where(np.isin(reg[k], (G.TANK, G.SHORTS))[:, None], rgb('2B2A28'), rgb('7C4634')), .78 * smooth(.62, .34, de[k]))
    # ---------------------------------------------------------------- light and dark of the forms
    cloth = np.isin(reg, (G.TANK, G.SHORTS)); Di = np.zeros(S * S, np.float32); Di[i] = D; Di = Di.reshape(S, S); mk = mask; hollow = (Di - blur(Di, mk, 9)).ravel()[i]; wide_ = (Di - blur(Di, mk, 26)).ravel()[i]
    k = np.flatnonzero(cloth); lo = np.where((reg[k] == G.TANK)[:, None], rgb('5E605C'), rgb('232522')); hi = np.where((reg[k] == G.TANK)[:, None], rgb('CDCEC8'), rgb('7B7F78')); dark = np.clip(smooth(.06, .55, -wide_[k]) * .60 + .30 * smooth(.05, .3, -hollow[k]), 0, .8); col[k] += (lo - col[k]) * dark[:, None]; col[k] += (hi - col[k]) * (np.clip(smooth(.10, .8, wide_[k]) * .42, 0, 1))[:, None]; sh = np.clip(1.0 * (1 - ao[k]) + .35 * down[k], 0, 1); col[k] += (lo * .8 - col[k]) * (sh * .75)[:, None]
    k = np.flatnonzero(skin); col[k] += (DARK - col[k]) * (np.clip(smooth(.05, .4, -hollow[k]) * .35, 0, .5))[:, None]; col *= (1 + .018 * grain + .02 * noise(p, 2.2))[:, None]
    # ---------------------------------------------------------------- slopes: how the height changes along the texture and the surface
    Sm = T[:, :, :3]; N = T[:, :, 3:6]; N = N / (np.linalg.norm(N, axis=2, keepdims=True) + 1e-9); ch = np.full(S * S, -1); ch[i] = chart; ch = ch.reshape(S, S)
    def diff(a, ax, sgn):
        fo, ba = np.roll(a, -1, ax), np.roll(a, 1, ax); okf, okb = np.roll(ch, -1, ax) == ch, np.roll(ch, 1, ax) == ch; e = (lambda z: z[..., None]) if a.ndim == 3 else (lambda z: z); return sgn * np.where(e(okf & okb), (fo - ba) / 2, np.where(e(okf), fo - a, np.where(e(okb), a - ba, 0)))
    Sx, Sy, Dx, Dy = diff(Sm, 1, 1), diff(Sm, 0, -1), diff(Di, 1, 1), diff(Di, 0, -1); Tn = Sx - N * (Sx * N).sum(2, keepdims=True); lt = np.linalg.norm(Tn, axis=2); Tn /= lt[..., None] + 1e-9; Bn = np.cross(N, Tn); c, d_ = (Sy * Tn).sum(2), (Sy * Bn).sum(2); flip = np.where(d_ < 0, -1, 1); ok = mk & (lt > 1e-4) & (np.abs(d_) > 1e-4); gT = np.where(ok, Dx / np.maximum(lt, 1e-4), 0); gB = np.where(ok, (Dy - c * gT) / np.where(ok, d_, 1), 0) * flip; gT, gB = np.clip(gT, -1.6, 1.6), np.clip(gB, -1.6, 1.6); nm = np.stack([-gT, -gB, np.ones_like(gT)], 2); nm /= np.linalg.norm(nm, axis=2, keepdims=True)
    C = np.zeros((S * S, 3), np.float32); C[i] = np.clip(col, 0, 1); C = C.reshape(S, S, 3); O = np.zeros((S * S, 3), np.float32); O[i] = np.stack([np.clip(.35 + .65 * ao, 0, 1), np.clip(rough, 0, 1), np.zeros(len(p))], 1); O = O.reshape(S, S, 3); nm = (nm * .5 + .5).astype(np.float32); nm[~mk] = (.5, .5, 1); grow([C, O, nm], mk.copy()); C[~grow([], mk.copy())] = BASE
    os.makedirs(out, exist_ok=True); P = os.path.join(out, 'body_' + who)
    for a, e in ((C, 'basecolor'), (nm, 'normal'), (O, 'orm')): Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype(np.uint8)).save('%s_%s.png' % (P, e), compress_level=4)
    print('PAINTED', who, 'filled %.2f' % mk.mean(), 'texels for a pixel of the sheet: %.1f' % (1 / np.median(lt[ok])))
if __name__ == '__main__': main(*sys.argv[1:4])
