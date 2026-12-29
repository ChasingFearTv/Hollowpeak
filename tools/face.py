"""Makes a living head out of a head from Tripo (GLB in sources/models): res/bodies/<name>.mesh, the very mesh of the file with fewer corners, plus eyeballs, lashes, teeth and a tongue,
and res/bodies/<name>.bin, the distance to its skin, which hair and hats lie on. Eyelids and lips are cut free, and every corner knows how far it goes when an eye closes or the jaw drops
(res/shaders/visage.glsl moves and paints them). Both heads get the same places for eyes and mouth and the same skull, so every slider and every hairstyle fits both.
Run (the woman first): python -I tools/face.py woman_head|man_head [picture.png]"""
import sys, os, struct, zlib, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from body import load, smooth, raster, outside, blur, ROOT, H
U, CY, CROWN = .0925, 1.578, 1.7256 # face unit and the middle of the face, as in Cast.rect; the top of the head
EX, EY, EW, UP, LO = .530, .270, .235, .088, .070 # eyes: middle, half the width, how far the lids stand open. The same numbers are in visage.glsl
MY, MW = -.545, .335 # mouth
HEAD = { # size: metres per unit of the file; eye: from x to x and y to y, corner to corner; chin, neck: heights in the file; lips: how high the red goes above and below the line between them
    'woman_head': dict(size=.325, eye=(.082, .217, .603, .648), seam=(.383, .095), chin=.262, neck=(.165, 1.467), lips=(.080, .118)),
    'man_head': dict(size=.300, eye=(.098, .230, .581, .626), seam=(.353, .113), chin=.185, neck=(.152, 1.467), lips=(.056, .098)),
}
SH, SB = .002, .040; DIM = (101, 160, 148); ORG = np.array([-.100, 1.420, -.164]) # the distance grid

def normals(v, f): fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]); n = np.stack([sum(np.bincount(f[:, c], fn[:, q], len(v)) for c in range(3)) for q in range(3)], 1); return n / (np.linalg.norm(n, axis=1)[:, None] + 1e-15)
def sphere(p): x = np.linalg.lstsq(np.c_[2 * p, np.ones(len(p))], (p ** 2).sum(1), rcond=None)[0]; return x[:3], np.sqrt(x[3] + x[:3] @ x[:3])
def look(sd, org, h, p):
    q = np.clip((p - org) / h, 0, np.array(sd.shape) - 1.001); i = q.astype(int); f = q - i; return sum(sd[i[:, 0] + a, i[:, 1] + b, i[:, 2] + c] * abs(1 - a - f[:, 0]) * abs(1 - b - f[:, 1]) * abs(1 - c - f[:, 2]) for a in (0, 1) for b in (0, 1) for c in (0, 1))
def spread(v, f, n): # evens a value per corner out over the surface
    one = v.ndim == 1; v = (v[:, None] if one else v).astype(np.float64).copy(); c = np.maximum(np.bincount(f.ravel(), minlength=len(v)), 1)
    for _ in range(n): m = v[f].mean(1); v = np.stack([np.bincount(f.ravel(), np.repeat(m[:, k], 3), len(v)) / c for k in range(v.shape[1])], 1)
    return v[:, 0] if one else v
def grad(fn, p, e=.003): g = np.stack([fn(p + np.eye(3)[k] * e) - fn(p - np.eye(3)[k] * e) for k in range(3)], 1); return g / (np.linalg.norm(g, axis=1)[:, None] + 1e-9)
def body_at(name):
    a = open(os.path.join(ROOT, 'res', 'bodies', name + '.bin'), 'rb').read(); m, nx, ny, nz, h, most, x0, y0, z0 = struct.unpack('>4s3i5f', a[:36]); d = np.frombuffer(zlib.decompress(a[36:]), np.int8).reshape(nx, ny, nz).astype(np.float32) / 127 * most
    return lambda p: look(d, np.array([x0, y0, z0]), h, np.stack([abs(p[:, 0]), p[:, 1], p[:, 2]], 1))

def eyeball(v, n, st, nb, box):
    """The corners of one eyeball: what hangs together with its middle and lies on one smooth cap, within the corners of the eye."""
    x0, x1, y0, y1 = box; cx, cy = (x0 + x1) / 2, (y0 + y1) / 2; X = (v[:, 0] - cx) / (x1 - x0) * 2; Y = (v[:, 1] - cy) / (y1 - y0) * 2; ok = (abs(X) < 1.04) & (abs(Y) < 1.12) & (v[:, 2] > .08); A = np.stack([np.ones(len(v)), X, Y, X * X, X * Y, Y * Y, X ** 3, X ** 4], 1); ball = np.where(ok & (np.hypot(X, Y) < .55) & (n[:, 2] > .2))[0]
    for it in range(5):
        k = np.linalg.lstsq(A[ball], v[ball, 2], rcond=None)[0]; e = v[:, 2] - A @ k; e -= np.median(e[ball]); good = ok & (abs(e) < .0040) & (n[:, 2] > -.1); todo = ball[(np.hypot(X, Y)[ball] < .4)].tolist(); got = set(todo)
        while todo:
            i = todo.pop()
            for j in nb[st[i]:st[i + 1]]:
                if good[j] and j not in got: got.add(j); todo.append(j)
        ball = np.array(sorted(got))
    c, r = sphere(v[ball]); return ball, c, r

# where the woman's eyeballs show between the lids, in her file: her own right eye, then the left
SEEN = {'woman_head': (((-0.20875, 0.607), (-0.2, 0.622), (-0.1875, 0.6335), (-0.1725, 0.638), (-0.155, 0.6395), (-0.13, 0.637), (-0.115, 0.6295), (-0.105, 0.6175), (-0.097, 0.6065), (-0.125, 0.6025), (-0.15, 0.601), (-0.175, 0.60175), (-0.2, 0.60425)),
    ((0.0715, 0.604), (0.08, 0.617), (0.09125, 0.633), (0.1025, 0.63675), (0.125, 0.637), (0.15, 0.636), (0.1625, 0.6325), (0.1725, 0.626), (0.18, 0.6185), (0.186, 0.6075), (0.175, 0.60425), (0.15, 0.6), (0.125, 0.59925), (0.1, 0.601)))}
def within(p, o):
    o = np.array(o); c = np.zeros(len(p), bool)
    for a, b in zip(o, np.roll(o, -1, 0)): c ^= ((a[1] > p[:, 1]) != (b[1] > p[:, 1])) & (p[:, 0] < (b[0] - a[0]) * (p[:, 1] - a[1]) / (b[1] - a[1] + 1e-12) + a[0])
    return c

SKULL_Y = np.array([.62, .75, .90, 1.05, 1.20, 1.35, 1.50])
def field(P, n, f):
    """Distance to a skin on the grid, both sides alike."""
    D, S = raster(P, n, f, ORG, SH, DIM, .009); D = np.where(D > .0085, SB, D).astype(np.float32)
    o_ = outside(D > .0085); step = [(i, j, k_) for i in (-1, 0, 1) for j in (-1, 0, 1) for k_ in (-1, 0, 1) if (i, j, k_) != (0, 0, 0)]; far = D > .0085; sg = np.where(far, np.where(o_ == 1, 1, -1), S)
    for _ in range(17): # further out from place to place
        E = np.pad(D, 1, constant_values=SB); D = np.where(far, np.minimum(D, np.min([E[1 + i:E.shape[0] - 1 + i, 1 + j:E.shape[1] - 1 + j, 1 + k_:E.shape[2] - 1 + k_] + SH * np.sqrt(i * i + j * j + k_ * k_) for i, j, k_ in step], 0)), D).astype(np.float32)
    sd = (D * sg).astype(np.float32); sd = blur((sd + sd[::-1]) / 2, .0016 * H / SH); return sd
def make(name):
    b = HEAD[name]; v, f = load(os.path.join(ROOT, 'sources', 'models', name + '.glb')); v = v.copy(); n = normals(v, f); N = len(v)
    a = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]], f[:, [1, 0]], f[:, [2, 1]], f[:, [0, 2]]]); a = a[np.argsort(a[:, 0], kind='stable')]; st = np.searchsorted(a[:, 0], np.arange(N + 1)); nb = a[:, 1]
    box = {s: b['eye'] if s > 0 else (-b['eye'][1], -b['eye'][0], *b['eye'][2:]) for s in (-1, 1)}
    if name in SEEN:
        balls = []
        for s, o in zip((-1, 1), SEEN[name]): q = np.where(within(v, o) & (v[:, 2] > .05) & (n[:, 2] > -.2))[0]; balls.append((q, *sphere(v[q]))); a_ = np.array(o); box[s] = (*np.sort(a_[[a_[:, 0].argmin(), a_[:, 0].argmax()], 0]), a_[:, 1].min(), a_[:, 1].max())
    else: balls = [eyeball(v, n, st, nb, box[s]) for s in (-1, 1)]
    eye = np.zeros(N, bool)
    for q, c, r in balls: eye[q] = True; print(name, 'eyeball', len(q), 'x %.3f..%.3f y %.3f..%.3f' % (*np.percentile(v[q, 0], [.5, 99.5]), *np.percentile(v[q, 1], [.5, 99.5])), 'r %.3f' % r)
    # into face units: x to its left, y up from the middle of the face, z forward
    k = b['size'] / U; zc = {'woman_head': -.03, 'man_head': -.045}[name]
    def unit(p): y = CROWN + (p[:, 1] - 1) * b['size']; return np.stack([p[:, 0] * k, (y - CY) / U, (p[:, 2] + zc) * k], 1)
    p = unit(v); eyes = [(p[q], unit(c[None])[0], r * k) for q, c, r in balls]
    seam = (CROWN + (b['seam'][0] - 1) * b['size'] - CY) / U; chin = (CROWN + (b['chin'] - 1) * b['size'] - CY) / U; ey = (CROWN + ((box[1][2] * UP + box[1][3] * LO) / (UP + LO) - 1) * b['size'] - CY) / U
    # heads share the places of eyes and mouth: shifted a little in height, everything between goes along
    base = (1.430 - CY) / U; low = (CROWN + (b['neck'][0] - 1) * b['size'] - CY) / U; ys = np.array([low, chin, seam, ey, 1.62]); yt = np.array([base, -1.02, MY, EY, 1.62]); fine = np.linspace(-3, 3, 1201); g = np.interp(fine, ys, yt); g[fine < ys[0]] = yt[0] + (fine[fine < ys[0]] - ys[0]); ker = np.exp(-.5 * (np.arange(-40, 41) / 14.) ** 2); g = np.convolve(np.pad(g, 40, mode='reflect', reflect_type='odd'), ker / ker.sum(), 'valid')
    def warp(q): q = q.copy(); q[:, 1] = np.interp(q[:, 1], fine, g); return q
    p = warp(p); out = []; mids = [warp(unit(np.array([[(box[s][0] + box[s][1]) / 2, sum(box[s][2:]) / 2, 0]])))[0, 0] for s in (-1, 1)]; off = -sum(mids) / 2; apart = EX / ((mids[1] - mids[0]) / 2)
    def middle(q): # the face stands in the middle and the eyes as far apart as on everybody; all of the face goes along
        q = q.copy(); w = np.exp(-((q[:, 1] - EY) / .55) ** 2) * smooth(-.7, .5, q[:, 2]); q[:, 0] += off * w; q[:, 0] *= 1 + (apart - 1) * w * np.exp(-(q[:, 0] / .95) ** 4); return q
    p = middle(p); print('  face moved by %.3f, eyes further apart by %.3f' % (off, apart))
    for i, s in enumerate((-1, 1)): # the eyes, brought to one width and height
        q = box[s]; e = middle(warp(unit(np.array([[q[0], q[2], .20], [q[1], q[3], .20]])))); x0, x1 = sorted(e[:, 0]); y0, y1 = sorted(e[:, 1]); c = np.array([(x0 + x1) / 2, (y0 * UP + y1 * LO) / (UP + LO)]); m = np.array([2 * EW / (x1 - x0), (UP + LO) / (y1 - y0)]); print('  eye', s, 'middle', c.round(3), 'made wider by', m.round(2))
        d = p[:, :2] - c; w = smooth(2.9, 1.0, np.hypot(d[:, 0] / (x1 - x0) * 2, d[:, 1] / .23)) * smooth(-.4, .3, p[:, 2]); p[:, :2] += ((np.array([s * EX, EY]) - c) + d * (m - 1)) * w[:, None]; out.append(balls[i][0])
    # the mouth: brought to one width
    mw = b['seam'][1] * k; w = np.exp(-(p[:, 0] / .55) ** 4 - ((p[:, 1] - MY) / .28) ** 4) * smooth(0, .3, p[:, 2]); p[:, 0] *= 1 + (MW / mw - 1) * w
    n = normals(p, f); q = p[:, 2] > .3; xs = np.linspace(-MW * .97, MW * .97, 41); line = []
    for x in xs: # the line between the lips, where the skin turns from looking down to looking up
        t = np.where(q & (abs(p[:, 0] - x) < .012) & (abs(p[:, 1] - MY) < .10))[0]; t = t[np.argsort(p[t, 1])]; y, z = p[t, 1], n[t, 1]; cu = np.r_[0, np.cumsum(z)]; i = np.arange(8, len(t) - 8); val = (cu[i] - cu[i - 8]) / 8 - (cu[i + 8] - cu[i]) / 8 if len(i) else np.array([0]); line.append(y[i[val.argmax()]] if len(i) and val.max() > .3 else np.nan)
    line = np.array(line); ok = ~np.isnan(line); line = np.interp(xs, xs[ok], line[ok]); line = np.convolve(np.pad(line, 2, mode='edge'), [.1, .2, .4, .2, .1], 'valid'); print('  lips meet at', line[::8].round(3))
    seamy = np.interp(p[:, 0], xs, line); t = p[:, 0] / MW; at = abs(t)
    # one skull: the man's is laid onto the woman's, which hair and hats are made for
    M = lambda q: np.stack([q[:, 0] * U, q[:, 1] * U + CY, q[:, 2] * U], 1)
    # the skull stands in the middle and is as wide and deep as hers, long before it is laid onto it
    def girth(y): q = p[abs(p[:, 1] - y) < .03]; return np.percentile(q[:, 0], [.2, 99.8]).tolist() + np.percentile(q[:, 2], [.2, 99.8]).tolist()
    g = np.array([girth(y) for y in SKULL_Y]); print('  skull', g.round(2).tolist())
    if name == 'woman_head': q = np.stack([np.stack([-(g[:, 1] - g[:, 0]) / 2, (g[:, 1] - g[:, 0]) / 2], 1), g[:, 2:]]).transpose(1, 0, 2).reshape(-1, 4); np.save(os.path.join(ROOT, 'sources', 'models', 'girth.npy'), q)
    q = np.load(os.path.join(ROOT, 'sources', 'models', 'girth.npy')); at_ = smooth(-.1, .5, p[:, 2]) * .55 - .15; w = smooth(0, 1, (p[:, 1] - at_) / (.90 - at_)); ip = lambda a: np.interp(p[:, 1], SKULL_Y, a)
    for c, a in ((0, 0), (2, 2)): lo, hi, ql, qh = ip(g[:, a]), ip(g[:, a + 1]), ip(q[:, a]), ip(q[:, a + 1]); p[:, c] += (ql + (p[:, c] - lo) / (hi - lo) * (qh - ql) - p[:, c]) * w
    n = normals(p, f); hair = np.maximum(smooth(.50, .99, p[:, 1]), smooth(.45, -.40, p[:, 2]) * smooth(-.95, -.40, p[:, 1])) * (1 - smooth(.72, .98, abs(p[:, 0])) * smooth(-.75, -.40, p[:, 1]) * smooth(.80, .42, p[:, 1]))
    if name == 'woman_head': D = field(M(p), n, f)[DIM[0] // 2:]
    else: a = open(os.path.join(ROOT, 'res', 'bodies', 'woman_head.bin'), 'rb').read(); nx, ny, nz = struct.unpack('>3i', a[4:16]); D = np.frombuffer(zlib.decompress(a[36:]), np.int8).reshape(nx, ny, nz).astype(np.float32) / 127 * SB; D = blur(D, .0032 * H / SH)
    o = np.array([0, ORG[1], ORG[2]]); fn = lambda q: look(D, o, SH, np.stack([abs(q[:, 0]), q[:, 1], q[:, 2]], 1))
    d = fn(M(p)); print('  off the skull by mm', np.percentile(abs(d[hair > .5]) * 1000, [50, 90, 99]).round(1))
    for _ in range(4): P = M(p); d = fn(P); p -= grad(fn, P, .006) * (d * hair * .9)[:, None] / U
    # the throat goes over into the body
    B = body_at(name.replace('_head', '')); P = M(p); W = smooth(1.512, 1.486, P[:, 1]) * smooth(.056, .022, P[:, 2]) * smooth(.034, .012, abs(B(P))) * smooth(-.1, .55, (normals(p, f) * grad(B, P, .006)).sum(1))
    W = spread(W, f, 25)
    for k in range(4): P = M(p); d = np.clip(B(P), -.02, .02); p -= spread(grad(B, P, .006) * (d * W * .9)[:, None], f, 30 - 8 * k) / U
    for _ in range(2): P = M(p); d = np.clip(B(P), -.012, .012); p -= grad(B, P, .006) * (d * smooth(1.488, 1.474, P[:, 1]) * smooth(.056, .030, P[:, 2]))[:, None] / U
    # below the jaw runs one clean line from the chin to the throat: the hollow between them is filled, folds and all
    for _ in range(6):
        P = M(p); ax = abs(P[:, 0]); low = 1.4850 + 10.5 * ax ** 2; w = smooth(.002, .014, P[:, 2]) * smooth(.062, .046, ax) * smooth(1.518, 1.508, P[:, 1]) * smooth(.072 - 6 * ax ** 2, .058 - 6 * ax ** 2, P[:, 2]); over = np.maximum(P[:, 1] - low, 0); p[:, 1] -= spread(over * w, f, 2) / U
    P = M(p); w = smooth(.000, .012, P[:, 2]) * smooth(.066, .050, abs(P[:, 0])) * smooth(1.508, 1.499, P[:, 1]) * smooth(1.474, 1.480, P[:, 1]) * smooth(.080, .062, P[:, 2]) * smooth(.35, -.2, normals(p, f)[:, 1]); q = spread(p, f, 24); p += (q - p) * w[:, None]
    # wherever the head ends it dives under the skin of the body, so no ragged edge is ever seen
    P = M(p); rad = np.hypot(P[:, 0], P[:, 2] + .026); rest = np.maximum(np.maximum(P[:, 1] - 1.479, .066 - rad), np.minimum(P[:, 2] - .034, P[:, 1] - 1.470)); rest = np.minimum(rest, P[:, 1] - b['neck'][1]); p -= grad(B, P, .006) * np.maximum(smooth(1.477, 1.468, P[:, 1]) * .004, smooth(.016, .003, rest) * .008)[:, None] / U; n = normals(p, f); P = M(p); nw = (smooth(1.492, 1.480, P[:, 1]) * W)[:, None]; n = n * (1 - nw) + grad(B, P, .006) * nw
    # ---- how every corner moves
    lidU = np.zeros(N); lidL = np.zeros(N); rim = np.zeros(N); zc_ = np.zeros(N); caps = []; rims = []
    for i, s in enumerate((-1, 1)):
        q = out[i]; c, r = sphere(p[q]); ex = p[q]; tx = np.linspace(-1, 1, 33); bx = s * EX + tx * EW * .985; up = np.array([ex[abs(ex[:, 0] - x) < .014][:, 1].max() if (abs(ex[:, 0] - x) < .014).any() else np.nan for x in bx]); lo = np.array([ex[abs(ex[:, 0] - x) < .014][:, 1].min() if (abs(ex[:, 0] - x) < .014).any() else np.nan for x in bx])
        g = ~np.isnan(up); up, lo = np.interp(bx, bx[g], up[g]), np.interp(bx, bx[g], lo[g]); ends = (up[[0, -1]] + lo[[0, -1]]) / 2; up[0] = lo[0] = ends[0]; up[-1] = lo[-1] = ends[1]; sm = lambda a: np.convolve(np.pad(a, 1, mode='edge'), [.25, .5, .25], 'valid'); up, lo = sm(up), sm(lo)
        u = np.interp(p[:, 0], bx, up); l = np.interp(p[:, 0], bx, lo); mid = (u + l) / 2; meet = l + .16 * (u - l); side = smooth(EW * 1.18, EW * .96, abs(p[:, 0] - s * EX)); face_ = (p[:, 2] > .25) & ~eye; ab = p[:, 1] - u; be = l - p[:, 1]
        wu = np.where(p[:, 1] > mid, smooth(.150, .012, ab), 0) * side * face_; wl = np.where(p[:, 1] <= mid, smooth(.130, .012, be), 0) * side * face_; near = abs(p[:, 0] - s * EX) < EW * 1.2; lidU += np.where(near, (u - meet) * wu, 0); lidL += np.where(near, (meet - l) * wl, 0); rim += np.where(near, wu - wl, 0)
        def ball(x, y, c=c, r=r): return c[2] + np.sqrt(np.maximum(r * r - (x - c[0]) ** 2 - (y - c[1]) ** 2, 1e-4))
        ny_ = p[:, 1] - (u - meet) * wu + (meet - l) * wl; zc_ += np.where(near & (wu + wl > 0), np.maximum(ball(p[:, 0], ny_) + .022 - p[:, 2], 0) * np.maximum(wu, wl), 0)
        # the eyeball itself reaches in under the lids
        I, J = 21, 17; gx, gy = np.meshgrid(np.linspace(-1.20, 1.20, I), np.linspace(-1.35, 1.35, J)); X = s * EX + gx.ravel() * EW; Y = EY + (UP - LO) / 2 + gy.ravel() * (UP + LO) / 2; back = .10 * np.maximum(0, np.maximum(abs(gx.ravel()) - 1, (abs(gy.ravel()) - 1) * .8)); V = np.stack([X, Y, ball(X, Y) - .004 - back], 1); nn = V - c; nn /= np.linalg.norm(nn, axis=1)[:, None]; T = [(j * I + a, j * I + a + 1, j * I + a + I + 1, j * I + a + I) for j in range(J - 1) for a in range(I - 1)]; F = np.array([t_ for a, b_, c_, d_ in T for t_ in ((a, b_, c_), (a, c_, d_))]); caps.append((V, nn, F, np.stack([gx.ravel(), gy.ravel()], 1), s)); rims.append((bx, up, lo, meet, ball, s))
    chinw = smooth(-1.75, -1.10, p[:, 1]) * smooth(-.55, .25, p[:, 2]); under = np.clip(seamy - p[:, 1], 0, 9); prof = np.maximum(1 - t * t, 0) ** .55; inside = np.where(p[:, 1] < seamy, prof + (1 - prof) * smooth(0, .34, under), 0); beyond = smooth(MY + .10, MY - .36, p[:, 1]); jaw = np.where(at < 1, inside, beyond); mixw = smooth(.90, 1.12, at); jaw = np.where(at < .9, inside, inside * (at < 1) * (1 - mixw) + beyond * np.maximum(mixw, at >= 1)) * chinw
    hu, hl = b['lips']; v2 = np.maximum(1 - t * t, 0); bow = 1 - .30 * np.exp(-(t / .13) ** 2) + .10 * np.exp(-((at - .28) / .15) ** 2); top = seamy + hu * v2 ** .75 * bow; bot = seamy - hl * v2 ** .60; lip = smooth(.016, -.006, np.maximum(p[:, 1] - top, bot - p[:, 1])) * (at < 1.02) * smooth(.35, .5, p[:, 2])
    # ---- fewer corners: fine around eyes, lips and nose, coarser on the skull
    lower = (p[:, 1] < seamy) & (at < .97) & (p[:, 2] > .3); de = np.minimum(*[np.hypot((p[:, 0] - s * EX) / 1.5, p[:, 1] - EY) for s in (-1, 1)]); dm = np.hypot(p[:, 0] / 1.6, p[:, 1] - MY); dn = np.hypot(p[:, 0], p[:, 1] + .13); front = p[:, 2] > .2; ears = (abs(p[:, 0]) > .88) & (p[:, 1] < .7) & (p[:, 1] > -.6)
    parts = []
    for far in (0, 1):
        lev = np.where(front & ((de < .22) | (dm < .22)), 0, np.where(front & ((dn < .30) | (de < .40) | (dm < .36)) | ears, 1, np.where(front, 2, 3))); cell = (np.array([.0125, .0190, .0300, .0460]) * (2.2 if far else 1))[lev]; keep = ~eye & (P[:, 1] > b['neck'][1] - .001) & ((P[:, 1] > 1.479) | (np.hypot(P[:, 0], P[:, 2] + .026) < .066) | ((P[:, 2] > .034) & (P[:, 1] > 1.470)))
        key = np.floor((p + 5) / cell[:, None]).astype(np.int64); flat = (((key[:, 0] * 2003 + key[:, 1]) * 2003 + key[:, 2]) * 4 + lev) * 4 + lower * 2 + (n @ np.array([.3, .3, .9]) > 0); uq, inv = np.unique(flat, return_inverse=True); cnt = np.bincount(inv); av = lambda a: np.bincount(inv, a) / cnt; V = np.stack([av(p[:, i]) for i in range(3)], 1); NN = np.stack([av(n[:, i]) for i in range(3)], 1); NN /= np.linalg.norm(NN, axis=1)[:, None] + 1e-9; att = np.stack([av(lidU), av(lidL), av(jaw), av(lip), av(zc_)], 1)
        ff = f[keep[f].all(1)]; cross = lower[ff].any(1) & ~lower[ff].all(1) & (at[ff].max(1) < .97) & (abs(p[ff, 1] - seamy[ff]).max(1) < .05); ff = ff[~cross]; F = inv[ff]; F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]; r = np.argmin(F, 1); F = np.unique(np.stack([F[np.arange(len(F)), (r + i) % 3] for i in range(3)], 1), axis=0); us, F = np.unique(F, return_inverse=True); F = F.reshape(-1, 3); near_ = av(rim)[us]; parts.append([(0, V[us], NN[us], att[us], np.c_[near_, near_ * 0, near_ * 0], F)])
        for V, nn, F, uv, s in caps: # 1 eyeball
            c = np.zeros((len(V), 5)); parts[far].append((1, V, nn, c, np.c_[uv / 3 + .5, np.zeros(len(V))], F))
        for bx, up, lo, meet, ball, s in rims: # 2 lashes: a fan along the upper lid, a short one below. colour: along, from root to tip, 1 below
            for below in (0, 1):
                K = 24; a = np.linspace(-.90 if not below else -.35, .995, K + 1) * s; x = s * EX + a * EW; ru = np.interp(x, bx, up); rl = np.interp(x, bx, lo); y = rl - .004 if below else ru + .004; z = ball(x, y) + .020; o_ = a * s; L = (.030 + .012 * smooth(-.2, .9, o_)) if below else .052 + .062 * smooth(-.7, .95, o_); dx = s * (.10 + .75 * smooth(-.4, 1, o_)); dy = -np.ones(K + 1) * .8 if below else .55 + .25 * smooth(-1, 0, o_) - .1 * o_; dz = .75 - .35 * smooth(0, 1, o_); d = np.stack([dx, dy, dz], 1); d /= np.linalg.norm(d, axis=1)[:, None]; root = np.stack([x, y, z], 1); m2 = root + d * L[:, None] * .5 - np.array([0, .10, 0]) * L[:, None] * (0 if below else 1); tip = root + d * L[:, None]
                V = np.concatenate([root, m2, tip]); tr = (ru - (rl + .16 * (ru - rl))); trl = .16 * (ru - rl); c = np.zeros((len(V), 5)); c[:, 1 if below else 0] = np.tile(trl if below else tr, 3); ncl = y + (trl if below else -tr); c[:, 4] = np.tile(np.maximum(ball(x, ncl) + .020 - z, 0), 3); e = np.linspace(0, 1, K + 1); col = np.c_[np.tile(e, 3), np.repeat([0, .5, 1], K + 1), np.full(3 * K + 3, below)]; F = [t_ for h_ in range(2) for i in range(K) for t_ in ((h_ * (K + 1) + i, h_ * (K + 1) + i + 1, (h_ + 1) * (K + 1) + i + 1), (h_ * (K + 1) + i, (h_ + 1) * (K + 1) + i + 1, (h_ + 1) * (K + 1) + i))]; parts[far].append((2, V, np.tile([0, .25, .97], (len(V), 1)), c, col, np.array(F)))
        # 3 the inside of the mouth: a dark bag, two rows of teeth and a tongue. colour: what it is made of
        mz = np.percentile(p[(abs(p[:, 0]) < .05) & (abs(p[:, 1] - MY) < .02), 2], 60); lips_z = lambda x: np.interp(abs(x), [0, MW * .35, MW * .7, MW], np.array([mz] + [np.percentile(p[(abs(abs(p[:, 0]) - a) < .03) & (abs(p[:, 1] - MY) < .03) & (p[:, 2] > .3), 2], 60) for a in (MW * .35, MW * .7, MW)]))
        def sheet(rows, col, jw):
            I = rows.shape[1]; J = rows.shape[0]; V = rows.reshape(-1, 3); T = [(j * I + a, j * I + a + 1, (j + 1) * I + a + 1, (j + 1) * I + a) for j in range(J - 1) for a in range(I - 1)]; F = np.array([t_ for a, b_, c_, d_ in T for t_ in ((a, b_, c_), (a, c_, d_))]); nn = normals(V, F); nn *= np.where(nn[:, 2:3] < 0, -1, 1); c = np.zeros((len(V), 5)); c[:, 2] = np.repeat(jw, I); parts[far].append((3, V, nn, c, np.tile(col, (len(V), 1)) if np.ndim(col) == 1 else np.repeat(col, I, 0), F))
        th = np.linspace(-1, 1, 25); X = th * MW * 1.05; Z = lips_z(X) - .030
        sheet(np.stack([np.stack([X * a, MY + h_ + 0 * X, Z - d_ * (1 - .75 * th ** 4)], 1) for a, h_, d_ in ((1, .11, .05), (1, .15, .24), (.8, .08, .52), (.8, -.08, .52), (.80, -.15, .28), (.78, -.12, .16))]), np.array([.20, .035, .045]), np.array([0, 0, .3, .7, 1, 1]))
        X = th * MW * .72; Z = lips_z(X) - .100 - .12 * th ** 2
        sheet(np.stack([np.stack([X, MY + h_ + 0 * X, Z + d_], 1) for h_, d_ in ((.080, -.02), (.02, .006), (-.034, .004), (-.042, -.02))]), np.array([.93, .91, .87]), np.zeros(4)); sheet(np.stack([np.stack([X * .92, MY + h_ + 0 * X, Z + d_ - .022], 1) for h_, d_ in ((-.030, -.02), (-.038, .004), (-.075, .006), (-.120, -.02))]), np.array([.90, .88, .84]), np.ones(4))
        X = th * MW * .55; sheet(np.stack([np.stack([X, MY + h_ - .02 * th ** 2, lips_z(X) - d_ - .10 * th ** 2], 1) for h_, d_ in ((-.120, .13), (-.070, .16), (-.055, .28), (-.075, .42))]), np.array([.78, .33, .34]), np.array([1, 1, .95, .9]))
    o = bytearray()
    for far in parts:
        o += struct.pack('>i', len(far))
        for kind, V, NN, at_, col, F in far: o += struct.pack('>3i', kind, len(V), len(F)) + np.concatenate([M(V), NN, at_, col], 1).astype('>f4').tobytes() + F.astype('>i4').tobytes()
    z = zlib.compress(bytes(o), 9); open(os.path.join(ROOT, 'res', 'bodies', name + '.mesh'), 'wb').write(struct.pack('>i', len(o)) + z); print('  corners', [sum(len(x[1]) for x in q) for q in parts], 'triangles', [sum(len(x[5]) for x in q) for q in parts], len(z) // 1024, 'KB')
    # the distance to its skin, closed eyes and mouth and all, both sides alike
    sd = field(P, n, f); g = sd[DIM[0] // 2:]; q = np.clip(np.round(g / SB * 127), -127, 127).astype(np.int8); open(os.path.join(ROOT, 'res', 'bodies', name + '.bin'), 'wb').write(struct.pack('>4s3i5f', b'BODY', *q.shape, SH, SB, 0, ORG[1], ORG[2]) + zlib.compress(q.tobytes(), 9)); return parts

def picture(parts, path):
    from PIL import Image
    S = 640; imgs = []
    for close, open_, ang in ((0, 0, 0), (0, 0, .7), (1, .8, 0)):
        Zb = np.full((S, S), -9.); I = np.full((S, S, 3), 40.)
        for kind, V, NN, a, col, F in parts[0]:
            q = V.copy(); q[:, 1] += (-a[:, 0] + a[:, 1]) * close - a[:, 2] * open_ * .30; q[:, 2] += a[:, 4] * close; c, s = np.cos(ang), np.sin(ang); R = np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]]); q = q @ R.T; m = NN @ R.T; x = q[:, 0] * 225 + S / 2; y = S / 2 - (q[:, 1] - .15) * 225
            for t in F:
                X, Y = x[t], y[t]; x0, x1, y0, y1 = int(max(0, X.min())), int(min(S - 1, X.max() + 1)), int(max(0, Y.min())), int(min(S - 1, Y.max() + 1)); d = (X[1] - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (Y[1] - Y[0])
                if abs(d) < 1e-9 or x1 < x0 or y1 < y0: continue
                gx, gy = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1)); w1 = ((gx - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (gy - Y[0])) / d; w2 = ((X[1] - X[0]) * (gy - Y[0]) - (gx - X[0]) * (Y[1] - Y[0])) / d; w0 = 1 - w1 - w2; ins = (w0 >= -.001) & (w1 >= -.001) & (w2 >= -.001); z = w0 * q[t[0], 2] + w1 * q[t[1], 2] + w2 * q[t[2], 2]; ins &= z > Zb[gy, gx]
                if not ins.any(): continue
                nn = w0[..., None] * m[t[0]] + w1[..., None] * m[t[1]] + w2[..., None] * m[t[2]]; li = np.clip(nn @ np.array([-.45, .55, .70]), 0, 1)[..., None] * .8 + .2; base = np.array([225, 175, 150.]) if kind == 0 else np.array([240, 240, 240.]) if kind == 1 else np.array([30, 20, 20.]) if kind == 2 else col[t[0]] * 255
                if kind == 0: l = a[t, 3].mean(); base = base * (1 - l) + np.array([200, 90, 95]) * l
                r = I[gy, gx]; r[ins] = (base * li)[ins]; I[gy, gx] = r; zz = Zb[gy, gx]; zz[ins] = z[ins]; Zb[gy, gx] = zz
        imgs.append(I)
    Image.fromarray(np.concatenate(imgs, 1).clip(0, 255).astype('uint8')).save(path)
if __name__ == '__main__':
    r = make(sys.argv[1])
    if len(sys.argv) > 2: picture(r, sys.argv[2])
