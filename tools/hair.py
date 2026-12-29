"""Turns a hairstyle from Tripo (GLB in sources/models) into res/hair/<name>.bin. The model gives the shape and the way every lock runs; the game lays its own ribbons of fine
hairs along those ways (engine.anim.Hair, Sculpt.ribbon), over a thin dark version of the model that closes the gaps and casts the shadow.
Places are in the space of the head as it is sculpted (see hp.Styles). sources/models/skull.bin is written by `./run-test.sh hp.Tested`. Run: python -I tools/hair.py long|short|braid|emo|mullet [picture.png]"""
import sys, os, struct, zlib, numpy as np, numba as nb
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from body import load, ROOT, smooth
SK = np.fromfile(os.path.join(ROOT, 'sources', 'models', 'skull.bin'), '>f4').astype(np.float64).reshape(105, 137, 121); SO = np.array([-.13, 1.42, -.15]); SH = .0025
def skull(p):
    q = (p - SO) / SH; q = np.clip(q, 0, np.array(SK.shape) - 1.001); i = q.astype(int); f = q - i; r = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1): r = r + SK[i[:, 0] + a, i[:, 1] + b, i[:, 2] + c] * abs(1 - a - f[:, 0]) * abs(1 - b - f[:, 1]) * abs(1 - c - f[:, 2])
    out = np.linalg.norm((p - SO) / SH - q, axis=1) * SH; return r + out
def skulln(p, e=.005):
    n = np.stack([skull(p + np.eye(3)[k] * e) - skull(p - np.eye(3)[k] * e) for k in range(3)], 1); return n / (np.linalg.norm(n, axis=1)[:, None] + 1e-9)

# flip: the model looks backwards; wide: half the width of its dome in metres; at: its share of the height where the dome is measured; top, z: where the top and the middle of the dome go;
# count: ribbons; size: their width; far: their greatest length; cut(x, y, z, angle in degrees): below 0 there is no hair
def line(a, pts): return np.interp(a, [p[0] for p in pts], [p[1] for p in pts])
HAIR = {
    'long': dict(fall=(1.30, .60), cells=(.0088, .0160), wide=.098, at=.80, top=1.734, z=-.004, count=3000, size=.0066, far=.17, cut=lambda x, y, z, a: y - line(a, [(0, 1.602), (30, 1.600), (38, 1.57), (46, 1.0)])),
    'short': dict(wide=.100, at=.72, top=1.738, z=-.004, count=2600, size=.0060, far=.11, cut=lambda x, y, z, a: y - line(a, [(0, 1.604), (26, 1.600), (40, 1.584), (52, 1.545), (75, 1.535), (110, 1.50), (180, 1.485)])),
    'braid': dict(flip=True, wide=.094, at=.86, top=1.730, z=-.004, count=2800, size=.0056, far=.12, cut=lambda x, y, z, a: np.where(a < 50, z * 0 + y - 1.645, 1)),
    'emo': dict(wide=.102, at=.74, top=1.738, z=-.002, count=2900, size=.0060, far=.15, head=True, cut=lambda x, y, z, a: np.where(a < 48, y - (1.606 - .80 * np.clip(x + .040, 0, .095)), y - line(a, [(48, 1.50), (75, 1.46), (110, 1.47), (180, 1.46)]))),
    'mullet': dict(fall=(1.34, .74), wide=.100, at=.86, top=1.744, z=-.004, count=2800, size=.0060, far=.15, cut=lambda x, y, z, a: np.where(a < 112, y - line(a, [(0, 1.604), (32, 1.606), (44, 1.655), (100, 1.655), (112, 1.62)]), y - 1.36)),
}

@nb.njit(cache=True)
def grid(p, lo, h, dim):
    n = len(p); head = np.full(dim[0] * dim[1] * dim[2], -1, np.int32); nxt = np.empty(n, np.int32)
    for i in range(n):
        c = (int((p[i, 0] - lo[0]) / h) * dim[1] + int((p[i, 1] - lo[1]) / h)) * dim[2] + int((p[i, 2] - lo[2]) / h); nxt[i] = head[c]; head[c] = i
    return head, nxt
@nb.njit(cache=True)
def near(q, m, p, n, lo, h, dim, head, nxt, facing):
    b = -1; bd = (h * 1.5) ** 2; c0 = int((q[0] - lo[0]) / h); c1 = int((q[1] - lo[1]) / h); c2 = int((q[2] - lo[2]) / h)
    for i in range(max(0, c0 - 1), min(dim[0], c0 + 2)):
        for j in range(max(0, c1 - 1), min(dim[1], c1 + 2)):
            for k in range(max(0, c2 - 1), min(dim[2], c2 + 2)):
                e = head[(i * dim[1] + j) * dim[2] + k]
                while e >= 0:
                    d = (p[e, 0] - q[0]) ** 2 + (p[e, 1] - q[1]) ** 2 + (p[e, 2] - q[2]) ** 2
                    if d < bd and n[e, 0] * m[0] + n[e, 1] * m[1] + n[e, 2] * m[2] > facing: bd = d; b = e
                    e = nxt[e]
    return b
@nb.njit(cache=True)
def trace(s, sign, p, n, t, ok, lo, h, dim, head, nxt, step, most, out):
    """Follows the locks over the skin of the model from one place; writes the places passed and returns how many."""
    q = p[s].copy(); m = n[s].copy(); d = t[s] * sign; k = 0
    while k < most:
        out[k, :3] = q; out[k, 3:] = m; k += 1; w = q + d * step; e = near(w, m, p, n, lo, h, dim, head, nxt, .25)
        if e < 0 or not ok[e]: break
        g = t[e]; c = g[0] * d[0] + g[1] * d[1] + g[2] * d[2]
        if abs(c) < .5: break
        d = d * .45 + g * (1. if c > 0 else -1.) * .55; off = (p[e, 0] - w[0]) * n[e, 0] + (p[e, 1] - w[1]) * n[e, 1] + (p[e, 2] - w[2]) * n[e, 2]; q = w + n[e] * off; m = m * .5 + n[e] * .5; m /= np.sqrt((m * m).sum()); d = d - m * (d * m).sum(); d /= np.sqrt((d * d).sum()) + 1e-12
    return k
@nb.njit(cache=True)
def lay(p, n, t, ok, seeds, lo, h, dim, head, nxt, step, most, count, size, seed):
    """Lays ribbons one after another where the fewest are so far."""
    np.random.seed(seed); cover = np.zeros(len(p), np.float32); P = np.zeros((count, 2 * most, 6)); L = np.zeros(count, np.int32); a = np.zeros((most, 6)); b = np.zeros((most, 6)); made = 0; tries = 0
    while made < count and tries < count * 6:
        tries += 1; s = -1
        for _ in range(28):
            c = seeds[np.random.randint(len(seeds))]
            if s < 0 or cover[c] < cover[s]: s = c
        long = most if np.random.random() < .6 else most * 2 // 3; na = trace(s, 1., p, n, t, ok, lo, h, dim, head, nxt, step, long * 2 // 3, a); nb_ = trace(s, -1., p, n, t, ok, lo, h, dim, head, nxt, step, long - na + 1, b); l = na + nb_ - 1
        if l < 5: cover[s] += .5; continue
        for i in range(nb_): P[made, i] = b[nb_ - 1 - i]
        for i in range(1, na): P[made, nb_ - 1 + i] = a[i]
        L[made] = l
        for i in range(l):
            q = P[made, i]; c0 = int((q[0] - lo[0]) / h); c1 = int((q[1] - lo[1]) / h); c2 = int((q[2] - lo[2]) / h)
            for x in range(max(0, c0 - 1), min(dim[0], c0 + 2)):
                for y in range(max(0, c1 - 1), min(dim[1], c1 + 2)):
                    for z in range(max(0, c2 - 1), min(dim[2], c2 + 2)):
                        e = head[(x * dim[1] + y) * dim[2] + z]
                        while e >= 0:
                            if (p[e, 0] - q[0]) ** 2 + (p[e, 1] - q[1]) ** 2 + (p[e, 2] - q[2]) ** 2 < (size * .5) ** 2: cover[e] += step / size
                            e = nxt[e]
        made += 1
    return P[:made], L[:made], cover

def make(name):
    b = HAIR[name]; v, f = load(os.path.join(ROOT, 'sources', 'models', 'hair_' + name + '.glb')); v = v.copy()
    if b.get('flip'): v[:, 0] *= -1; v[:, 2] *= -1
    y0, y1 = v[:, 1].min(), v[:, 1].max(); hh = y1 - y0; at = abs((v[:, 1] - y0) / hh - b['at']) < .02; q = v[at]; x0, x1 = np.percentile(q[:, 0], [2, 98]); z0, z1 = np.percentile(q[:, 2], [2, 98]); k = 2 * b['wide'] / (x1 - x0); kz = (.5 * k + .5 * 2 * (b['wide'] + .012) / (z1 - z0))
    top = np.percentile(v[:, 1], 99.7); print(name, 'metres per unit %.3f, deep %.3f, dome %.3f x %.3f' % (k, kz, x1 - x0, z1 - z0)); v = np.stack([(v[:, 0] - (x0 + x1) / 2) * k, (v[:, 1] - top) * k + b['top'], (v[:, 2] - (z0 + z1) / 2) * kz + b['z']], 1)
    if 'fall' in b: # hair that lay spread out on the ground hangs down along the body
        lo_, by = b['fall']; q = smooth(1.56, lo_, v[:, 1]); v[:, 0] *= 1 - (1 - by) * q; v[:, 2] = np.where(v[:, 2] > 0, v[:, 2] * (1 - (1 - by * .9) * q), v[:, 2] * (1 - (1 - by) * q))
    s = skull(v); a = np.degrees(np.arctan2(abs(v[:, 0]), v[:, 2] + .005)); sa = a * np.sign(v[:, 0]); torn = .008 * np.sin(sa * .42 + 1) + .006 * np.sin(sa * 1.1 + 2.2) + .004 * np.sin(sa * 2.7) # never cut along a straight line
    gone = b['cut'](v[:, 0], v[:, 1] + torn, v[:, 2], a) < 0
    if b.get('head'): # what is left of a face, ears and a neck
        gone |= (s < .006) & (v[:, 1] < 1.640) & (a < 100); gone |= (v[:, 1] < 1.545) & (np.hypot(v[:, 0], v[:, 2] + .01) < .070); gone |= (abs(v[:, 1] - 1.580) < .034) & (abs(v[:, 2] + .004) < .022) & (abs(v[:, 0]) < .092)
    low = .0045; w = s < .05; soft = .004; new = low + soft * np.log1p(np.exp(np.clip((s[w] - low) / soft, -40, 40))); v[w] += skulln(v[w]) * (new - s[w])[:, None] * smooth(1.44, 1.50, v[w, 1])[:, None]
    # and it lies on the shoulders and the back
    for _ in range(6):
        def body(p): t = np.clip(p[:, 0], -.15, .15); u = np.sqrt((p[:, 0] - t) ** 2 + (p[:, 1] - 1.392) ** 2 + (p[:, 2] + .004) ** 2) - .072; return np.minimum(u, (np.sqrt((p[:, 0] / .14) ** 2 + ((p[:, 1] - 1.27) / .18) ** 2 + ((p[:, 2] + .004) / .112) ** 2) - 1) * .11 - .024 * smooth(-.02, .03, p[:, 2]) * smooth(1.46, 1.40, p[:, 1]))
        w = (v[:, 1] < 1.50) & (body(v) < .006); 
        if not w.any(): break
        g = np.stack([body(v[w] + np.eye(3)[k] * .004) - body(v[w] - np.eye(3)[k] * .004) for k in range(3)], 1); g /= np.linalg.norm(g, axis=1)[:, None] + 1e-9; v[w] += g * np.minimum(.006 - body(v[w]), .02)[:, None]
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]); N = len(v)
    def onto(val): return np.stack([sum(np.bincount(f[:, c], val[:, i], N) for c in range(3)) for i in range(val.shape[1])], 1)
    n = onto(fn); n /= np.linalg.norm(n, axis=1)[:, None] + 1e-15; E = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]); deg = np.bincount(E[:, 0], minlength=N) + np.bincount(E[:, 1], minlength=N) + 1e-9
    def mean(val, times):
        for _ in range(times): val = np.stack([np.bincount(E[:, 0], val[E[:, 1], i], N) + np.bincount(E[:, 1], val[E[:, 0], i], N) for i in range(val.shape[1])], 1) / deg[:, None] * .7 + val * .3
        return val
    # locks run where the surface bends least
    d = n[E[:, 1]] - n[E[:, 0]]; e2 = ((v[E[:, 1]] - v[E[:, 0]]) ** 2).sum(1) + 1e-9; T6 = np.stack([d[:, i] * d[:, j] / e2 for i, j in ((0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2))], 1); T = np.stack([np.bincount(E[:, 0], T6[:, i], N) + np.bincount(E[:, 1], T6[:, i], N) for i in range(6)], 1) / deg[:, None]
    T = mean(T, 9); tr = T[:, 0] + T[:, 3] + T[:, 5]; crown = np.array([0, b['top'] - .01, -.045]); g = v - crown; g /= np.linalg.norm(g, axis=1)[:, None] + 1e-9; g[:, 1] -= .8; ns = mean(n, 2); ns /= np.linalg.norm(ns, axis=1)[:, None] + 1e-12; g -= ns * (g * ns).sum(1)[:, None]; g /= np.linalg.norm(g, axis=1)[:, None] + 1e-9
    M = np.empty((N, 3, 3)); 
    for q, (i, j) in enumerate(((0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2))): M[:, i, j] = M[:, j, i] = T[:, q] / (tr + 1e-9)
    M += 9 * ns[:, :, None] * ns[:, None, :] + (.10 if name != 'braid' else .03) * (np.eye(3) - g[:, :, None] * g[:, None, :]); t = np.linalg.eigh(M)[1][:, :, 0]; t *= np.where((t * g).sum(1) < 0, -1, 1)[:, None]
    # seen from outside, from many sides but not from below
    seen = np.zeros(N); R = 34
    for i in range(R):
        yy = 1 - 1.25 * (i + .5) / R; an = i * 2.39996; r = np.sqrt(1 - yy * yy); u = np.array([np.cos(an) * r, yy, np.sin(an) * r]); a1 = np.cross(u, [0, 1, .01]); a1 /= np.linalg.norm(a1); a2 = np.cross(u, a1); px = ((v @ a1 + .6) / .0022).astype(int); py = ((v @ a2 - v.mean(0) @ a2 + .6) / .0022).astype(int); py = np.clip(py, 0, 599); px = np.clip(px, 0, 599); dep = v @ u; Z = np.full((600, 600), -9.); np.maximum.at(Z, (px, py), dep); seen += (dep > Z[px, py] - .004) & (n @ u > .05)
    ok = (seen >= 2) & ~gone; ao = mean((seen / R)[:, None], 6)[:, 0]; ao = np.clip(ao / np.percentile(ao[ok], 85), 0, 1); H = .0035; lo = v.min(0) - .01; dim = ((v.max(0) + .01 - lo) / H).astype(np.int64) + 2; head, nxt = grid(v, lo, H, dim); step = .0045
    P, L, cover = lay(v, ns, t, ok, np.where(ok)[0].astype(np.int64), lo, H, dim, head, nxt, step, int(b['far'] / step), b['count'], b['size'], 7); rng = np.random.default_rng(3); rib = []
    for p, l in zip(P, L):
        p = p[:l]; up = (p[0, 1] - p[-1, 1]) + .5 * (np.linalg.norm(p[-1, :3] - crown) - np.linalg.norm(p[0, :3] - crown)); p = p[::-1] if up < 0 else p; m = int(np.clip(round(l * step / .013), 3, 11)); c = np.arange(l, dtype=float); q = np.linspace(0, l - 1, m + 1); ker = np.array([1, 2, 3, 2, 1.]) / 9; sm = np.stack([np.convolve(np.pad(p[:, i], 2, mode='edge'), ker, 'valid') for i in range(6)], 1); sm[0], sm[-1] = p[0], p[-1]; o = np.stack([np.interp(q, c, sm[:, i]) for i in range(6)], 1); o[:, 3:] /= np.linalg.norm(o[:, 3:], axis=1)[:, None] + 1e-9
        o[:, :3] += o[:, 3:] * (.0008 + .0016 * rng.random()); e = near(o[len(o) // 2, :3].copy(), o[len(o) // 2, 3:].copy(), v, ns, lo, H, dim, head, nxt, 0.); rib.append((o, b['size'] * (.7 + .6 * rng.random()), .60 + .40 * (ao[e] if e >= 0 else .5)))
    # the dark ground: the model itself, a little thinner and with far fewer corners
    base = []
    for cell in b.get('cells', (.0068, .0130)):
        vi = v - ns * .0016; keep = ~gone & (seen >= 1); key = np.floor((vi - lo) / cell).astype(np.int64); flat = key[:, 0] * 10 ** 6 + key[:, 1] * 10 ** 3 + key[:, 2]; flat = flat * 2 + (ns @ np.array([.36, .48, .8]) > 0); uq, inv = np.unique(flat, return_inverse=True); cnt = np.bincount(inv); V = np.stack([np.bincount(inv, vi[:, i]) for i in range(3)], 1) / cnt[:, None]; NN = np.stack([np.bincount(inv, ns[:, i]) for i in range(3)], 1); NN /= np.linalg.norm(NN, axis=1)[:, None] + 1e-9
        F = inv[f[keep[f].all(1)]]; F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]; r = np.argmin(F, 1); F = np.stack([F[np.arange(len(F)), (r + i) % 3] for i in range(3)], 1); F = np.unique(F, axis=0); us, F = np.unique(F, return_inverse=True); F = F.reshape(-1, 3); base.append((V[us], NN[us], F))
    print('  ', len(rib), 'ribbons,', sum(len(r[0]) for r in rib), 'places, uncovered %.1f %%, ground' % (100 * (cover[ok] < .5).mean()), [(len(x[0]), len(x[2])) for x in base], 'low', round(v[~gone, 1].min(), 3))
    o = bytearray(struct.pack('>i', len(rib)))
    for p, w, c in rib: o += struct.pack('>i2f', len(p), w, c) + p.astype('>f4').tobytes()
    for V, NN, F in base: o += struct.pack('>2i', len(V), len(F)) + np.concatenate([V, NN], 1).astype('>f4').tobytes() + F.astype('>i4').tobytes()
    os.makedirs(os.path.join(ROOT, 'res', 'hair'), exist_ok=True); z = zlib.compress(bytes(o), 9); open(os.path.join(ROOT, 'res', 'hair', name + '.bin'), 'wb').write(struct.pack('>i', len(o)) + z); print('  ', len(z) // 1024, 'KB'); return rib, base

def picture(rib, base, path):
    from PIL import Image, ImageDraw
    W = Image.new('RGB', (1500, 560), (150, 170, 190)); d = ImageDraw.Draw(W); G = np.stack(np.meshgrid(*[np.arange(n) for n in SK.shape], indexing='ij'), -1)[abs(SK) < .0018] * SH + SO
    for k, (ax, az) in enumerate(((1, 0), (0, 1), (-1, 0))): # front, from its left side, back
        def pr(p): x = p[:, 0] * ax + (-p[:, 2] if az else 0); return np.stack([250 + k * 500 + x * 1000, 40 + (1.76 - p[:, 1]) * 1000], 1), (p[:, 2] * ax + (p[:, 0] if az else 0))
        items = []; s, z = pr(G); items += [(z[i], 0, s[i], (225, 185, 160)) for i in range(0, len(G), 2)]
        for V, NN, F in base[1:]: s, z = pr(V); items += [(z[t].mean() - .001, 1, s[t], (60, 30, 20)) for t in F]
        for p, w, c in rib: s, z = pr(p); nz = (p[:, 5] * ax + (p[:, 3] if az else 0)); items += [(z[i:i + 2].mean(), 2, s[i:i + 2], tuple(int(q * c * (.45 + .55 * max(0, nz[i]))) for q in (240, 150, 70))) for i in range(len(p) - 1)]
        for z, t, s, c in sorted(items, key=lambda e: e[0]):
            if t == 0: d.rectangle([s[0] - 2, s[1] - 2, s[0] + 2, s[1] + 2], fill=c)
            elif t == 1: d.polygon([tuple(q) for q in s], fill=c)
            else: d.line([tuple(q) for q in s], fill=c, width=3)
    W.save(path)
if __name__ == '__main__':
    r = make(sys.argv[1]);
    if len(sys.argv) > 2: picture(*r, sys.argv[2])
