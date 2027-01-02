"""Gives the player character the living head of the game and writes export/player_head.bin.

The old heads (res/bodies/*_head.mesh) have a natural nose and ears, eyelids that close over real eyeballs, lips that open onto teeth, and every slider, brow,
tattoo, beard, hairstyle and piercing is made for their measures. This script bends the whole of such a head into the face of the player character: landmarks on
both (lids, brows, lips, chin, cheeks, skull) and a smooth field between them. Nose and ears keep the shape of the old ones. Every corner gets
  - its place on the old head ("canon"), which the shaders use for sliders, expressions, make-up and face tattoos,
  - how much the face is stretched there, so that lids and lips go as far as the larger eyes and the other mouth need,
  - its place on the painted sheet and its bones from the new skin below it.
At the neck it is sewn to the skin of the new body. The field is written too, so that the game can lay hair, beards and jewellery on the new head.
Nothing in the GLB files is changed. Run: python art/player_character/scripts/face_map.py (one minute)
"""
import json, os, struct, sys, zlib
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
EXP = os.path.join(ROOT, 'art', 'player_character', 'export')
U, CY = .0925, 1.578  # face unit and middle of the old face, as in Cast.rect and visage.glsl
VX, VE, VW, VU, VL, VY, VM = .530, .270, .235, .088, .070, -.545, .335
LOUD = True
SEAM, CORNER = 1.4913, .0272  # height of the line between the new lips, half the width of the new mouth
LID = .0125  # so far from its edge a lid still moves


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


# ---------------------------------------------------------------- reading
def old_head(name):
    d = open(os.path.join(ROOT, 'res', 'bodies', name + '.mesh'), 'rb').read()
    r = zlib.decompress(d[4:])
    o, levels = 0, []
    for _ in range(2):
        n = struct.unpack_from('>i', r, o)[0]
        o += 4
        pieces = []
        for _ in range(n):
            kind, nv, nt = struct.unpack_from('>3i', r, o)
            o += 12
            v = np.frombuffer(r, '>f4', nv * 14, o).reshape(-1, 14).astype(float)
            o += nv * 56
            t = np.frombuffer(r, '>i4', nt * 3, o).reshape(-1, 3).astype(int)
            o += nt * 12
            pieces.append((kind, v, t))
        levels.append(pieces)
    return levels


class Glb:
    def __init__(self, file):
        b = open(os.path.join(EXP, file), 'rb').read()
        n = struct.unpack('<I', b[12:16])[0]
        self.j = json.loads(b[20:20 + n])
        self.b = b[28 + n:]

    def part(self, v, off, kind, n):
        v = self.j['bufferViews'][v]
        return np.frombuffer(self.b, kind, n, v.get('byteOffset', 0) + off)

    def acc(self, i):
        a = self.j['accessors'][i]
        t = {5126: '<f4', 5123: '<u2', 5125: '<u4', 5121: 'u1'}[a['componentType']]
        c = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}[a['type']]
        r = np.zeros((a['count'], c)) if 'bufferView' not in a else self.part(a['bufferView'], a.get('byteOffset', 0), t, a['count'] * c).reshape(-1, c).copy()
        if 'sparse' in a:
            s = a['sparse']
            k = {5123: '<u2', 5125: '<u4', 5121: 'u1'}[s['indices']['componentType']]
            at = self.part(s['indices']['bufferView'], s['indices'].get('byteOffset', 0), k, s['count']).astype(int)
            r[at] = self.part(s['values']['bufferView'], s['values'].get('byteOffset', 0), t, s['count'] * c).reshape(-1, c)
        return r

    def prim(self, material, woman):
        for m in self.j['meshes']:
            for p in m['primitives']:
                if self.j['materials'][p['material']]['name'] != material: continue
                a = p['attributes']
                P, N = self.acc(a['POSITION']).astype(float), self.acc(a['NORMAL']).astype(float)
                if woman:
                    P = P + self.acc(p['targets'][0]['POSITION'])
                    if 'NORMAL' in p['targets'][0]: N = N + self.acc(p['targets'][0]['NORMAL'])
                names = [self.j['nodes'][k]['name'] for k in self.j['skins'][0]['joints']]
                return dict(p=P, n=N / np.linalg.norm(N, axis=1)[:, None], t=self.acc(p['indices']).reshape(-1, 3).astype(int),
                            uv=self.acc(a['TEXCOORD_0']).astype(float) if 'TEXCOORD_0' in a else np.zeros((len(P), 2)),
                            j=self.acc(a['JOINTS_0']).astype(int), w=self.acc(a['WEIGHTS_0']).astype(float), names=names)


# ---------------------------------------------------------------- geometry
class Skin:
    """A surface that can be asked for its nearest place and where a ray meets it."""
    def __init__(self, p, t, n=None):
        self.p, self.t = p, t
        self.a, self.ab, self.ac = p[t[:, 0]], p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]
        self.mid = p[t].mean(1)
        self.n = n if n is not None else normals(p, t)

    def ray(self, o, d, first=False):
        """The furthest hit from o along d (or the first one)."""
        h = np.cross(d, self.ac)
        det = (self.ab * h).sum(1)
        ok = abs(det) > 1e-14
        f = np.where(ok, 1 / np.where(ok, det, 1), 0)
        s = o - self.a
        u = f * (s * h).sum(1)
        q = np.cross(s, self.ab)
        v = f * (q @ d)
        t = f * (self.ac * q).sum(1)
        ok &= (u >= -1e-6) & (v >= -1e-6) & (u + v <= 1 + 1e-6) & (t > 1e-6)
        if not ok.any(): return None
        return o + d * (t[ok].min() if first else t[ok].max())

    def near(self, q, keep=None, chart=None):
        """Nearest places: point, normal, triangle, share of its corners. chart: for every q the only group of triangles it may fall on."""
        ids = np.arange(len(self.t)) if keep is None else np.nonzero(keep)[0]
        mid = self.mid[ids].astype(np.float32)
        P, I, B = np.zeros((len(q), 3)), np.zeros(len(q), int), np.zeros((len(q), 3))
        m2 = (mid ** 2).sum(1)
        for s in range(0, len(q), 600):
            x = q[s:s + 600]
            d = m2 - 2 * x.astype(np.float32) @ mid.T
            if chart is not None: d = np.where(self.chart[ids][None] == chart[s:s + 600, None], d, 1e9)
            k = min(40, len(ids) - 1)
            c = ids[np.argpartition(d, k, 1)[:, :k]]
            a, ab, ac = self.a[c], self.ab[c], self.ac[c]
            ap = x[:, None] - a
            d1, d2 = (ab * ap).sum(2), (ac * ap).sum(2)
            aa, bb, cc = (ab * ab).sum(2), (ab * ac).sum(2), (ac * ac).sum(2)
            det = np.maximum(aa * cc - bb * bb, 1e-18)
            v, w = (cc * d1 - bb * d2) / det, (aa * d2 - bb * d1) / det
            in_ = (v >= 0) & (w >= 0) & (v + w <= 1)
            s1, s2 = np.clip(d1 / np.maximum(aa, 1e-18), 0, 1), np.clip(d2 / np.maximum(cc, 1e-18), 0, 1)
            bc = ac - ab
            s3 = np.clip(((ap - ab) * bc).sum(2) / np.maximum((bc * bc).sum(2), 1e-18), 0, 1)
            V = np.stack([np.where(in_, v, 0), s1, 0 * s2, 1 - s3], 2)
            W = np.stack([np.where(in_, w, 0), 0 * s1, s2, s3], 2)
            p = a[:, :, None] + ab[:, :, None] * V[..., None] + ac[:, :, None] * W[..., None]
            e = ((p - x[:, None, None]) ** 2).sum(3)
            if chart is not None: e = np.where(self.chart[c][:, :, None] == chart[s:s + 600, None, None], e, 9)
            j = e.reshape(len(x), -1).argmin(1)
            r = np.arange(len(x))
            c_, f_ = j // 4, j % 4
            P[s:s + 600], I[s:s + 600] = p[r, c_, f_], c[r, c_]
            B[s:s + 600] = np.stack([1 - V[r, c_, f_] - W[r, c_, f_], V[r, c_, f_], W[r, c_, f_]], 1)
        n = (self.n[self.t[I]] * B[:, :, None]).sum(1)
        return P, n / np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None], I, B


def again(s):
    """The same skin after its corners were moved."""
    r = Skin(s.p, s.t, s.n)
    r.uv, r.W = s.uv, s.W
    return r


def weld(p, digits=5):
    _, i = np.unique(np.round(p, digits), axis=0, return_inverse=True)
    return i.ravel()


def normals(p, t):
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    w = weld(p)
    n = np.stack([sum(np.bincount(w[t[:, c]], f[:, k], w.max() + 1) for c in range(3)) for k in range(3)], 1)[w]
    return n / (np.linalg.norm(n, axis=1)[:, None] + 1e-15)


class Field:
    """A smooth way from some places to others, exact at the landmarks."""
    def __init__(self, a, b, soft=0.):
        n = len(a)
        K = np.linalg.norm(a[:, None] - a[None], axis=2) + np.eye(n) * -soft
        A = np.zeros((n + 4, n + 4))
        A[:n, :n] = K
        A[:n, n] = A[n, :n] = 1
        A[:n, n + 1:] = a
        A[n + 1:, :n] = a.T
        R = np.zeros((n + 4, 3))
        R[:n] = b - a
        self.a, self.c = a, np.linalg.solve(A, R)

    def __call__(self, p):
        n = len(self.a)
        out = np.empty_like(p)
        for i in range(0, len(p), 4000):
            q = p[i:i + 4000]
            K = np.linalg.norm(q[:, None] - self.a[None], axis=2)
            out[i:i + 4000] = q + K @ self.c[:n] + self.c[n] + q @ self.c[n + 1:]
        return out


# ---------------------------------------------------------------- landmarks
def loop_of(p, t, s):
    """The open edge of an eye, s: 1 left, -1 right."""
    w = weld(p)
    e = np.sort(np.concatenate([w[t][:, [0, 1]], w[t][:, [1, 2]], w[t][:, [2, 0]]]), 1)
    u, c = np.unique(e, axis=0, return_counts=True)
    k = np.unique(u[c == 1])
    first = np.zeros(w.max() + 1, int)
    first[w[::-1]] = np.arange(len(p))[::-1]
    q = p[first[k]]
    return q[(q[:, 0] * s > .01) & (q[:, 1] > 1.5) & (q[:, 2] > .08)], q[q[:, 1] < 1.45]


def lids(t):
    return VE + VU * np.maximum(1 - t * t, 0) ** .55, VE - VL * np.maximum(1 - t * t, 0) ** .62


def landmarks(new, old, rims, brow, woman):
    """Pairs of places: on the old head, on the new one."""
    A, B = [], []
    def both(a, b):
        A.append(a); B.append(b)
        if abs(a[0]) > 1e-4:
            A.append(np.array(a) * [-1, 1, 1]); B.append(np.array(b) * [-1, 1, 1])
    front = lambda s, x, y: s.ray(np.array([x, y, 0.]), np.array([0, 0, 1.]))
    side = lambda s, y, z: s.ray(np.array([0., y, z]), np.array([1., 0, 0]))
    # the edges of the lids
    q, ring = loop_of(new.p, new.t, 1)
    i0, i1 = q[q[:, 0].argmin()], q[q[:, 0].argmax()]
    line = lambda x: i0[1] + (i1[1] - i0[1]) * (x - i0[0]) / (i1[0] - i0[0])
    up, lo = q[q[:, 1] >= line(q[:, 0]) - 1e-6], q[q[:, 1] <= line(q[:, 0]) + 1e-6]
    up, lo = up[np.argsort(up[:, 0])], lo[np.argsort(lo[:, 0])]
    at = lambda l, x: np.array([x, np.interp(x, l[:, 0], l[:, 1]), np.interp(x, l[:, 0], l[:, 2])])
    eye = dict(x0=i0[0], x1=i1[0], up=up, lo=lo)
    for t in np.linspace(-1, 1, 9):
        x = (i0[0] + i1[0]) / 2 + t * (i1[0] - i0[0]) / 2
        yu, yl = lids(t)
        X = (VX + t * VW) * U
        for l, y in ((up, yu), (lo, yl)) if abs(t) < .99 else ((up, VE),):
            Y = CY + y * U
            k = np.argsort((rims[:, 0] - X) ** 2 + (rims[:, 1] - Y) ** 2)[:6]
            both([X, Y, np.median(rims[k, 2])], at(l, x))
    # the brows
    h = np.linspace(.03, .97, 6)
    b = brow[brow[:, 0] > 0]
    bx0, bx1 = b[:, 0].min(), b[:, 0].max()
    for k in h:
        X, y = .175 + k * .665, .505 + (.055 + .065 * .47) * np.sin(np.clip(k * .86 + .10, 0, 1) * np.pi) - .050 * k * k
        x = bx0 + k * (bx1 - bx0)
        c = b[abs(b[:, 0] - x) < .004]
        both(front(old, X * U, CY + y * U), front(new, x, (c[:, 1].min() + c[:, 1].max()) / 2))
    # the middle line: between the eyes, below the nose, lips, chin
    oy = lambda a, c, f: min(((f(front(old, 0, y)), y) for y in np.arange(a, c, .0005)), key=lambda k: k[0])[1]
    mid = [(1.604, 1.572)]
    low = oy(1.5385, 1.5500, lambda p: p[2])  # the deepest place of the lip groove
    mid += [(CY + (VY + .085) * U, 1.4985), (CY + (VY - (.118 if woman else .098)) * U, 1.4822)]
    mid += [(1.5105 if not woman else 1.5090, 1.4625)]
    for a, c in mid: both(front(old, 0, a), front(new, 0, c))
    both(np.array([0, CY + VY * U, front(old, 0, CY + (VY + .02) * U)[2] - .002]), np.array([0, SEAM, front(new, 0, SEAM + .0015)[2] - .002]))
    for k in (.35, .7, 1.):
        X, x = VM * U * k, CORNER * k
        both(np.array([X, CY + VY * U, front(old, X, CY + (VY + .03) * U)[2] - .002]), np.array([x, SEAM, front(new, x, SEAM + .002)[2] - .002]))
        if k < .9:
            e = (1 - k * k) ** .6
            both(front(old, X, CY + (VY + .085 * e) * U), front(new, x, SEAM + .0072 * e))
            both(front(old, X, CY + (VY - .105 * e) * U), front(new, x, SEAM - .0091 * e))
    down = np.array([0, -1., 0])
    for z, Z in ((.066, .092), (.045, .070)):
        both(old.ray(np.array([0, 1.51, z]), down), new.ray(np.array([0, 1.47, Z]), down, True))
    # cheeks and jaw: rays from the middle of the face
    for d in ((1, .25, .9), (1, 0, .9), (1, -.25, .9), (1, .1, .45), (1, -.3, .45), (1, -.55, .8), (.6, -.8, .8), (1, -.55, .15)):
        d = np.array(d, float) / np.linalg.norm(d)
        both(old.ray(np.array([0, 1.553, .03]), d), new.ray(np.array([0, 1.520, .06]), d))
    # the skull
    co, cn = np.array([0, 1.63, -.020]), np.array([0, 1.63, .021])
    for el in (-20, 0, 20, 40, 60, 78):
        for az in range(0, 181, 30 if el < 50 else 45):
            if el <= 0 and az < 145: continue
            a, e = np.radians(az), np.radians(el)
            d = np.array([np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)])
            if abs(d[0]) < 1e-9: d[0] = 0
            both(old.ray(co, d), new.ray(cn, d))
    both(old.ray(co, -down), new.ray(cn, -down))
    # ears: front, back, top, bottom
    o = dict(y=(1.553, 1.610), z=(-.014, -.058)) if woman else dict(y=(1.553, 1.627), z=(-.009, -.063))
    n = dict(y=(1.5245, 1.5895), z=(.0105, -.0305))
    m = lambda l: (l[0] + l[1]) / 2
    grow = .002
    for a, b in (((m(o['y']), o['z'][0] + .006), (m(n['y']), n['z'][0] + .006)), ((m(o['y']), o['z'][1] - .010), (m(n['y']), n['z'][1] - .010)),
                 ((o['y'][1] + .010, m(o['z'])), (n['y'][1] + .010, m(n['z']))), ((o['y'][0] - .008, m(o['z']) + .008), (n['y'][0] - .008, m(n['z']) + .008))):
        both(side(old, *a), side(new, *b))
    # the neck, round its axis
    for az in range(0, 181, 30):
        d = np.array([np.sin(np.radians(az)) if az % 180 else 0, 0, np.cos(np.radians(az))])
        y = 1.443 + .009 * np.cos(np.radians(180 - az))
        q = old.ray(np.array([0, 1.479, -.030]), d, True)
        r = new.ray(np.array([0, y, 0]), d, True)
        both(q, r)
        both(q - [0, .010, 0], new.ray(np.array([0, y - .010, 0]), d, True))
    for p in ring[::6]: A.append(p); B.append(p)  # below it everything is where it was: shoulders and what lies on them
    for y in (1.30, 1.10, .90):
        for az in range(0, 360, 60):
            p = np.array([.20 * np.sin(np.radians(az)), y, -.02 + .16 * np.cos(np.radians(az))])
            A.append(p); B.append(p)
    return np.array(A), np.array(B), eye, (o, n)


# ---------------------------------------------------------------- nose and ears
def welded(p, t, digits=5):
    """The same surface with one corner for every place: places, triangles, which corner each one was, which one it became."""
    w = weld(p, digits)
    first = np.full(w.max() + 1, -1)
    first[w[::-1]] = np.arange(len(p))[::-1]
    t = w[t]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 2] != t[:, 0])]
    return p[first], t, first, w


def clip(t, e, level, below, *rows):
    """Cuts triangles along the line where e has the level and keeps one side. rows: what the corners carry, mixed for the new ones.
    Returns the triangles, the rows and which corners lie on the line."""
    side = (e < level) if below else (e >= level)
    n = side[t].sum(1)
    out = [tuple(x) for x in t[n == 3]]
    made, pairs = {}, []
    def on(a, b):
        k = (min(a, b), max(a, b))
        if k not in made:
            made[k] = len(e) + len(pairs)
            pairs.append(k)
        return made[k]
    for a, b, c in t[(n == 1) | (n == 2)]:
        k = side[a] * 1 + side[b] * 1 + side[c] * 1
        while side[a] != (k == 1) or side[b] == side[a] or side[c] == side[a]: a, b, c = b, c, a
        x, y = on(a, b), on(a, c)
        if k == 1: out.append((a, x, y))
        else: out += [(x, b, c), (x, c, y)]
    i = np.array(pairs).reshape(-1, 2)
    f = ((level - e[i[:, 0]]) / (e[i[:, 1]] - e[i[:, 0]]))
    mix = [np.concatenate([r, r[i[:, 0]] + (r[i[:, 1]] - r[i[:, 0]]) * f.reshape((-1,) + (1,) * (r.ndim - 1))]) for r in rows]
    return np.array(out), mix, np.arange(len(e), len(e) + len(pairs))


def graft(new, old, carry, edge_of, core, seed, inner=.80, outer=.95, reach=1.35, hold=None):
    """Sews a piece (old, already in its place) to the new skin. carry: what its corners bring along, one row each.
    edge_of: how far from the middle of the piece a place is (1: about its edge); core: up to here the piece keeps its shape exactly; inner, outer: the piece ends at
    the one, the hole of the new skin begins at the other; reach: so far the new skin gives way; hold: places of the new skin that must not move.
    Both edges are joined by a row of triangles and everything between core and reach finds the smoothest way that keeps its own small forms.
    Returns the new skin and the piece: places, normals, what they carry (nan for corners of the new skin), triangles."""
    en = edge_of(new.p)
    T, (np_, nn_, nuv, nW, en), cut1 = clip(new.t, en, outer, False, new.p, new.n, new.uv, new.W, en)
    O, S, of, _ = welded(old.p, old.t, 7)
    eo = edge_of(O)
    S = S[eo[S].min(1) < inner]
    S, (put, ocan, onrm, eo), cut2 = clip(S, eo, inner, True, O, carry[of], old.n[of], eo)
    # one list of places: new skin, then the piece
    pw = weld(np_)
    n0 = pw.max() + 1
    P = np.zeros((n0, 3))
    P[pw] = np_
    X = np.concatenate([P, put])
    ew_ = np.zeros(n0)
    ew_[pw] = en
    en_, en = en, ew_
    K = pw[T]
    K = K[(K[:, 0] != K[:, 1]) & (K[:, 1] != K[:, 2]) & (K[:, 2] != K[:, 0])]
    R1 = list(np.unique(pw[cut1]))
    R2 = list(n0 + np.unique(np.intersect1d(S, cut2)))
    # both rows go round the seed: what lies in the same direction belongs together
    flat = lambda p: p[:, [2, 0]]  # round the upright line, seen from above
    def round_(r):
        d = flat(X[r]) - flat(seed[None])
        a = np.arctan2(d[:, 1], d[:, 0])
        k = np.argsort(a)
        r = [r[i] for i in k]
        return r + r[:1], np.append(a[k], a[k[0]] + 2 * np.pi)
    (A, aa), (B, ab) = round_(R1), round_(R2)
    i = j = 0
    band = []
    while i < len(A) - 1 or j < len(B) - 1:
        if j == len(B) - 1 or i < len(A) - 1 and aa[i + 1] <= ab[j + 1]: band.append((A[i], A[i + 1], B[j])); i += 1
        else: band.append((A[i], B[j + 1], B[j])); j += 1
    band = np.array(band)
    Z = np.concatenate([K, S + n0, band])
    if LOUD: print('rims', len(R1), len(R2), 'longest stitch mm', round(1000 * max(np.linalg.norm(X[band[:, k]] - X[band[:, 2]], axis=1).max() for k in (0, 1)), 1), 'free', 0)
    e = np.concatenate([en, eo])
    free = np.zeros(len(X), bool)
    free[Z] = True
    isnew = np.arange(len(X)) < n0
    free &= np.where(isnew, e < reach, e > core)
    if hold is not None: free &= ~(isnew & hold(X))
    # ways between neighbours, weighted so that the size of the triangles does not matter
    Q = Z[(free[Z]).any(1)]
    ring = np.zeros(len(X), bool)
    ring[Q] = True
    Q2 = Z[ring[Z].any(1)]
    used = np.unique(Q2)
    idx = np.full(len(X), -1)
    idx[used] = np.arange(len(used))
    q = idx[Q2]
    n = len(used)
    eds = np.unique(np.sort(np.concatenate([q[:, [0, 1]], q[:, [1, 2]], q[:, [2, 0]]]), 1), axis=0)
    def lap(x):
        """Each corner against the mean of its neighbours, near ones counting more, measured by how far they are."""
        l = np.maximum(np.linalg.norm(x[eds[:, 0]] - x[eds[:, 1]], axis=1), 1e-4)
        L = np.zeros((n, n))
        L[eds[:, 0], eds[:, 1]] = L[eds[:, 1], eds[:, 0]] = 1 / l
        sm = L.sum(1)
        long = (L > 0).sum(1) / sm
        L = L / sm[:, None] - np.eye(n)
        return L, long
    x = X[used].copy()
    f = free[used]
    seam = np.zeros(len(X), bool)
    seam[band] = True
    # form to keep: its own where the piece is itself, none at the seam
    L, long = lap(x)
    d0 = L @ x
    ew = e[used]
    own = np.where(isnew[used], 0, 1 - smooth(core, inner - .02, ew))
    own[np.unique(q[seam[used][q].any(1)])] = 0
    rows = ring[used]
    def solve(x, d):
        L, long = lap(x)
        W = L / long[:, None]
        r = (d - L @ x) / long[:, None]
        A_ = W[rows][:, f]
        H = A_.T @ A_
        H[np.diag_indices_from(H)] += 1e-7 * np.trace(H) / len(H)
        y = x.copy()
        y[f] += np.linalg.solve(H, A_.T @ r[rows])
        return y
    for _ in range(3): x = solve(x, d0 * own[:, None])
    X[used] = x
    nn = normals(X, Z)
    r = Skin(X[:n0][pw], T, None)
    k = np.where(free[:n0], 1 - smooth(reach - .22, reach, en), 0)
    k[R1] = 1
    k = k[pw][:, None]
    r.n = nn[:n0][pw] * k + nn_ * (1 - k)
    r.n /= np.maximum(np.linalg.norm(r.n, axis=1), 1e-9)[:, None]
    r.uv, r.W = nuv, nW
    # the piece with the row of triangles; the rim of the new skin is in it once more
    t = np.concatenate([S + n0, band])
    have, t = np.unique(t, return_inverse=True)
    t = t.reshape(-1, 3)
    p, pn = X[have], nn[have]
    k = have >= n0
    o = have[k] - n0
    soft = (1 - smooth(core * .8, core, eo[o]))[:, None]
    pn[k] = pn[k] * (1 - soft) + onrm[o] * soft
    pn /= np.maximum(np.linalg.norm(pn, axis=1), 1e-9)[:, None]
    can = np.full((len(have), carry.shape[1]), np.nan)
    can[k] = ocan[o]
    return r, p, pn, can, t


def ears(v, kind):
    """Long and pointed ears, as Sculpt.ears draws them out of the round ones."""
    v = v.copy()
    if kind == 2: return v
    x, y = abs(v[:, 0]), v[:, 1]
    m = smooth(.0910, .1010, x) * smooth(1.532, 1.552, y) * (1 - smooth(1.606, 1.620, y))
    u = smooth(1.566, 1.612, y)
    a = u * np.sqrt(u)
    s = np.sign(v[:, 0]) * m
    k = (.066, .034, .046) if kind == 0 else (.014, .026, .016)
    v[:, 0] += s * k[0] * a
    v[:, 1] += m * k[1] * a
    v[:, 2] -= m * k[2] * a
    return v


def unit(v, most): return np.clip(np.round(np.maximum(v, 0) / most * 255), 0, 255).astype(np.uint8)


def charts(t, n):
    """Which triangles hang together on the sheet."""
    c = np.arange(n)
    while True:
        d = c.copy()
        m = c[t].min(1)
        for k in range(3): np.minimum.at(d, t[:, k], m)
        d = d[d]
        if (d == c).all(): return c[t[:, 0]]
        c = d


def spaced(p, most, first=0):
    """Places evenly spread over p."""
    pick = [first]
    d = ((p - p[first]) ** 2).sum(1)
    while len(pick) < most:
        pick.append(int(d.argmax()))
        d = np.minimum(d, ((p - p[pick[-1]]) ** 2).sum(1))
    return np.array(pick)


def calm(t, n, x, w, times):
    """Evens out what neighbouring corners say. w: how sure each one is."""
    e = np.unique(np.sort(np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]), 1), axis=0)
    e = np.concatenate([e, e[:, ::-1]])
    for _ in range(times):
        s = np.bincount(e[:, 0], w[e[:, 1]], n) + w + 1e-9
        x = np.stack([(np.bincount(e[:, 0], w[e[:, 1]] * x[e[:, 1], k], n) + w * x[:, k]) / s for k in range(x.shape[1])], 1)
    return x


def fit(woman):
    """The field from the old head to the new one, and what the new one is like."""
    full = Glb('player_character.glb')
    f = full.prim('body_head', woman)
    levels = old_head('woman_head' if woman else 'man_head')
    skin = [q for q in levels[0] if q[0] == 0][0]
    old0 = Skin(skin[1][:, :3], skin[2], skin[1][:, 3:6])
    new0 = Skin(f['p'], f['t'], f['n'])
    brow = full.prim('HP_Brows', woman)['p']
    rims_ = skin[1][(abs(skin[1][:, 11]) > .9) & (skin[1][:, 0] > 0), :3]
    A, B, eye, (eo, en) = landmarks(new0, old0, rims_, brow, woman)
    # the nose: as it was, set between the eyes and above the lips of the new face
    base = 1.5455 if woman else 1.5410
    O1, O2 = old0.ray(np.array([0, 1.603, 0]), np.array([0, 0, 1.])), old0.ray(np.array([0, base - .002, 0]), np.array([0, 0, 1.]))
    N1, N2 = new0.ray(np.array([0, 1.5720, 0]), np.array([0, 0, 1.])), new0.ray(np.array([0, 1.5085, 0]), np.array([0, 0, 1.]))
    N2[2] = new0.ray(np.array([0, 1.5045, 0]), np.array([0, 0, 1.]))[2] + .0005
    wide, out = (1.04, .92) if woman else (1.06, .96)
    def set_nose(p, foot=True):
        k = (p[:, 1] - O2[1]) / (O1[1] - O2[1])
        return np.stack([p[:, 0] * wide, N2[1] + k * (N1[1] - N2[1]), (p[:, 2] - O2[2] - k * (O1[2] - O2[2])) * out + N2[2] + k * (N1[2] - N2[2])
                      + (deep * smooth(.007, .025, abs(p[:, 0])) if foot else 0)], 1)
    # its foot stands on the cheeks
    deep = []
    for y in (1.518, 1.526, 1.534, 1.542):
        for x in (-.028, .028):
            n_ = new0.ray(np.array([x, y, 0]), np.array([0, 0, 1.]))
            o_ = old0.ray(np.array([x / wide, O2[1] + (y - N2[1]) / (N1[1] - N2[1]) * (O1[1] - O2[1]), 0]), np.array([0, 0, 1.]))
            deep.append(n_[2] - set_nose(o_[None], False)[0, 2])
    if LOUD: print('foot of the nose, mm', np.round(np.array(deep) * 1000, 1))
    deep = min(float(np.mean(deep)), .0045)
    def nose(p):
        x, y = p[:, 0], p[:, 1]
        return np.hypot(x / np.interp(y, [1.500, 1.512, 1.526, 1.550, 1.575], [.032, .036, .034, .0205, .0175]), np.where(y > 1.527, (y - 1.527) / .047, (y - 1.527) / .0245)) + (p[:, 2] < .09) * 9
    # the ears: as they were, as large as the new head needs them
    my, mz = (eo['y'][0] + eo['y'][1]) / 2, (eo['z'][0] + eo['z'][1]) / 2
    ry, rz = (eo['y'][1] - eo['y'][0]) / 2, (eo['z'][0] - eo['z'][1]) / 2
    ny, nz = (en['y'][0] + en['y'][1]) / 2, (en['z'][0] + en['z'][1]) / 2
    size = 1.06 if woman else .92
    side = np.array([1., 0, 0])
    at = [(0, -rz - .012), (ry + .010, 0), (-ry - .008, .006), (0, rz + .012)]
    dx = np.mean([new0.ray(np.array([0, ny + y * size, nz + z * size]), side)[0] - old0.ray(np.array([0, my + y, mz + z]), side)[0] * 1. for y, z in at])
    x0 = .088
    def set_ear(p):
        s = np.sign(p[:, 0])
        return np.stack([s * (x0 + dx + (abs(p[:, 0]) - x0) * size), ny + (p[:, 1] - my) * size, nz + (p[:, 2] - mz) * size], 1)
    ear = lambda p: np.hypot((p[:, 1] - ny) / (ry * size * np.where(p[:, 1] > ny, 1.75, 1.5)), (p[:, 2] - nz) / (rz * size * np.where(p[:, 2] > nz, 2.2, 1.75))) + (abs(p[:, 0]) < .05) * 9 + np.maximum(.082 - abs(p[:, 0]), 0) * 60
    # what belongs to nose and ears goes where it was set, everything else onto the new skin
    v = skin[1]
    O = v[:, :3]
    nz_, er_ = nose(set_nose(O)) + (O[:, 2] < .05) * 9, ear(set_ear(O))
    own_n, own_e = (nz_ < .66) & (set_nose(O)[:, 1] < 1.556), er_ < .62
    clear = (nose(B) > 1.02) & (ear(B) > .85)
    A, B = A[clear], B[clear]
    i, j = np.nonzero(own_n)[0], np.nonzero(own_e)[0]
    i, j = i[spaced(O[i], 90)], j[spaced(O[j], 150)]
    A, B = np.concatenate([A, O[i], O[j]]), np.concatenate([B, set_nose(O[i]), set_ear(O[j])])
    outside = (old0.n * (O - [0, 1.58, -.03])).sum(1) > 0
    plain = (abs(v[:, 11]) < .02) & (v[:, 6] + v[:, 7] < .002) & (v[:, 9] < .02) & (nz_ > .95) & (er_ > .95) & outside & (O[:, 1] > 1.474)
    plain &= ~((abs(O[:, 0]) < .040) & (abs(O[:, 1] - 1.5276) < .010))
    for most in (160, 330):  # twice: the second time from closer by
        k = np.nonzero(plain)[0]
        k = k[spaced(O[k], most)]
        p = Field(A, B)(O[k])
        q, qn, _, _ = new0.near(p)
        ok = np.linalg.norm(q - p, axis=1) < .014
        A2, B2 = np.concatenate([A, O[k][ok]]), np.concatenate([B, q[ok]])
        if most == 160: A_, B_ = A, B
        field = Field(A2, B2, .0004)
        if most == 160: A, B = np.concatenate([A_, O[k][ok]]), np.concatenate([B_, q[ok]])
    if LOUD: print('landmarks', len(A2), 'skin still off by mm', np.round(np.percentile(np.linalg.norm(new0.near(field(O[plain][::20]))[0] - field(O[plain][::20]), axis=1) * 1000, [50, 90, 99]), 2))
    w = np.linspace(-.6, .6, 9)
    u, l = lids(w)
    x = (eye['x0'] + eye['x1']) / 2 + w * (eye['x1'] - eye['x0']) / 2
    open_ = float(((np.interp(x, eye['up'][:, 0], eye['up'][:, 1]) - np.interp(x, eye['lo'][:, 0], eye['lo'][:, 1])) / ((u - l) * U)).mean())
    if LOUD: print('the eyes stand open so many times further', round(open_, 2))
    return dict(open=open_, back=Field(B2, A2, .0004), full=full, levels=levels, new0=new0, field=field, eye=eye, nose=lambda p: nose(p), ear=ear, size=size, woman=woman)


def head(m, far):
    """One level of the head: the skin of the new neck, the living skin with three kinds of ears, eyeballs, lashes and mouth."""
    field = m['field']
    g = Glb('player_character_lod1.glb') if far else m['full']
    h = g.prim('body_head', m['woman'])
    h['W'] = np.zeros((len(h['p']), len(h['names'])))
    for c in range(4): np.add.at(h['W'], (np.arange(len(h['p'])), h['j'][:, c]), h['w'][:, c])
    new0, pieces = m['new0'], m['levels'][1 if far else 0]
    v, t = [q for q in pieces if q[0] == 0][0][1:]
    O = v[:, :3]
    p = field(O)
    # the last fraction of a millimetre, where the skin is plain
    inner = (abs(v[:, 11]) > .02) | (v[:, 6] + v[:, 7] > .002) | (v[:, 9] > .02) | (m['nose'](p) < .95) | (m['ear'](p) < .95)
    sure = np.where(inner, 0., 1.)
    q, qn, _, _ = new0.near(p)
    d = q - p
    far_off = np.linalg.norm(d, axis=1) > .006
    sure[far_off | ((qn * normals(p, t)).sum(1) < .3)] = 0
    w = smooth(.55, 1., calm(t, len(p), sure[:, None], np.ones(len(p)), 8 if far else 24)[:, 0])
    p = p + calm(t, len(p), d * w[:, None], np.ones(len(p)), 3)
    # no small folds where landmarks stand close together
    one_ = np.ones(len(p))
    held = smooth(.0, .5, np.maximum(abs(v[:, 11]), v[:, 9])) + (m['nose'](p) < .60) + (m['ear'](p) < .60)
    held = np.clip(calm(t, len(p), np.clip(held, 0, 1)[:, None], one_, 2)[:, 0], 0, 1)[:, None]
    for _ in range(3):
        d = p - O
        d = d * held + calm(t, len(p), d, one_, 3 if far else 10) * (1 - held)
        p = O + d
        p = p * held + calm(t, len(p), p, one_, 1 if far else 3) * (1 - held)
    q, qn, _, _ = new0.near(p)
    flat_ = (w * smooth(.004, .002, np.linalg.norm(q - p, axis=1)))[:, None]
    p = p + (q - p) * flat_
    pn = normals(p, t)
    pn = pn * held + calm(t, len(p), pn, one_, 2 if far else 5) * (1 - held)
    pn = pn * (1 - flat_) + qn * flat_
    pn /= np.linalg.norm(pn, axis=1)[:, None]
    # how much everything is stretched there
    def stretch(c):
        k = np.stack([(field(c + np.eye(3)[i] * .006) - field(c - np.eye(3)[i] * .006))[:, i] / .012 for i in range(3)], 1)
        x, y = (abs(c[:, 0]) / U - VX) / .34, ((c[:, 1] - CY) / U - VE) / .24
        g = np.exp(-(x * x + y * y) ** 2)[:, None] * (c[:, 2:] > .03)
        return np.clip(k, .7, 1.8) * (1 - g) + np.array([1., m['open'], 1.]) * g
    # sewn to the neck
    carry = np.concatenate([O, v[:, 6:12], stretch(O)], 1)
    new = Skin(h['p'], h['t'], h['n'])
    new.uv, new.W = h['uv'], h['W']
    line = lambda q: .875 - 25 * (q[:, 1] - 1.4446 + .131 * q[:, 2])
    low, p, n, c, t = graft(new, Skin(p, t, pn), carry, line, .50, np.array([0, 1.4446, 0]), .80, .95, 1.35)
    back = m['back']
    k = np.isnan(c[:, 0])
    c[k] = 0
    c[k, :3], c[k, 9:] = back(p[k]), 1
    skin = Skin(h['p'], h['t'], h['n'])
    skin.chart = charts(h['t'], len(h['p']))
    # the sheet: every triangle on one group of it
    _, _, i, _ = skin.near(p[t].mean(1))
    ch = skin.chart[i]
    pair, t2 = np.unique(np.stack([t.ravel(), np.repeat(ch, 3)], 1), axis=0, return_inverse=True)
    t = t2.reshape(-1, 3)
    p, n, c = p[pair[:, 0]], n[pair[:, 0]], c[pair[:, 0]]
    _, _, i, b = skin.near(p, None, pair[:, 1])
    k = h['t'][i]
    uv = (h['uv'][k] * b[:, :, None]).sum(1)
    W = (h['W'][k] * b[:, :, None]).sum(1)
    # the painter shaded temples and scalp, which hair covered there: the broad shades go (the face paints its own blood and shadows), the fine ones stay
    from PIL import Image, ImageFilter
    pic = np.asarray(Image.open(os.path.join(ROOT, 'art', 'player_character', 'textures', 'body_%s_basecolor.png' % ('female' if m['woman'] else 'male'))).convert('RGB').filter(ImageFilter.BoxBlur(5))).astype(float) / 255
    tone = lambda uv: pic[np.clip((uv[:, 1] * len(pic)).astype(int), 0, len(pic) - 1), np.clip((uv[:, 0] * len(pic)).astype(int), 0, len(pic) - 1)]
    def even(uv, t, y):
        T_ = calm(t, len(uv), tone(uv), np.ones(len(uv)), 2 if far else 5)
        g = np.clip(m['tone'] / np.maximum(T_, .05), .6, 1.7)
        return 1 + (g - 1) * smooth(1.400, 1.440, y)[:, None]
    ny = (h['p'][:, 1] < 1.43) & (h['p'][:, 1] > 1.40)
    m['tone'] = np.median(tone(h['uv'][ny]), 0)
    G = even(uv, t, p[:, 1])
    Gl = even(low.uv, low.t, low.p[:, 1])
    out = []
    used = np.unique(low.t)
    at = np.zeros(len(low.p), int)
    at[used] = np.arange(len(used))
    cl = np.zeros((len(used), 12))
    cl[:, :3], cl[:, 9:] = back(low.p[used]), 1
    y = low.p[used][:, 1]
    cl[:, :3] = np.where((y < 1.424)[:, None], low.p[used], cl[:, :3])
    out.append(dict(kind=0, ear=-1, p=low.p[used], n=low.n[used], t=at[low.t], c=cl, uv=low.uv[used], W=low.W[used]))
    out[0]['gain'] = Gl[used]
    # the ears apart, in three shapes
    moves = (np.abs(ears(c[:, :3], 0) - c[:, :3]).sum(1) > 0)[t].any(1)
    for kind in (-1, 0, 1, 2):
        tt = t[~moves] if kind < 0 else t[moves]
        u, tt = np.unique(tt, return_inverse=True)
        tt = tt.reshape(-1, 3)
        q, qn, qc = p[u], n[u], c[u].copy()
        if kind in (0, 1):
            e = ears(qc[:, :3], kind)
            on = (np.abs(e - qc[:, :3]).sum(1) > 0)[:, None]
            q = q + (e - qc[:, :3]) * m['size']
            qc[:, :3] = e
            qn = np.where(on, normals(q, tt), qn)
        out.append(dict(kind=0, ear=kind, p=q, n=qn, t=tt, c=qc, uv=uv[u], W=W[u], gain=G[u]))
    # eyeballs, lashes, teeth and tongue
    one = np.zeros(len(h['names']))
    one[h['names'].index('head')] = 1
    for kind, v, t in pieces:
        if kind == 0: continue
        O = v[:, :3]
        p = field(O)
        n = normals(p, t)
        if (n * v[:, 3:6]).sum() < 0: n = -n
        c = np.concatenate([O, v[:, 6:12], stretch(O)], 1)
        uv = v[:, 11:13]
        if kind == 1: uv = (p[:, :2] - [np.sign(p[0, 0]) * .049, 1.5715]) / U + .5
        out.append(dict(kind=kind, ear=-1, p=p, n=n, t=t, c=c, uv=uv, W=np.tile(one, (len(p), 1)), extra=v[:, 11:14]))
    return out


def packed(job):
    """Head and field of one sex and level as bytes."""
    woman, far = job
    m = fit(woman)
    out = []
    i32 = lambda *v: out.append(np.array(v, '<i4').tobytes())
    f32 = lambda v: out.append(np.asarray(v, '<f4').tobytes())
    u8 = lambda v, most=1.: out.append(np.clip(np.round(np.asarray(v, float) / most * 255), 0, 255).astype(np.uint8).tobytes())
    if not far:
        i32(len(m['field'].a))
        f32(m['field'].a)
        f32(m['field'].c)
    pieces = head(m, far)
    i32(len(pieces))
    for q in pieces:
        n, c = len(q['p']), q['c']
        none = np.zeros(n)
        i32(q['kind'], q['ear'], n, len(q['t']))
        f32(q['p']); f32(q['n']); f32(c[:, :3]); f32(q['uv'] if q['kind'] != 2 else q['extra'][:, :2])
        u8(np.stack([c[:, 3] / .25, c[:, 4] / .25, c[:, 5], c[:, 7] / .25], 1))
        u8(np.stack([c[:, 6] if q['kind'] == 0 else none, c[:, 8] * .5 + .5 if q['kind'] == 0 else none + .5, q['extra'][:, 2] if q['kind'] == 2 else none, none], 1))
        u8(np.concatenate([c[:, 9:12] / 2, none[:, None]], 1))
        g = q['gain'] / 2 if q['kind'] == 0 else q['extra'] if q['kind'] == 3 else np.ones((n, 3))
        u8(np.concatenate([g, none[:, None]], 1))
        o = np.argsort(-q['W'], 1)[:, :4]
        w = np.take_along_axis(q['W'], o, 1)
        w = np.round(w / w.sum(1)[:, None] * 255).astype(int)
        w[:, 0] += 255 - w.sum(1)
        out.append(o.astype(np.uint8).tobytes())
        out.append(w.astype(np.uint8).tobytes())
        out.append(np.asarray(q['t'], '<i4').tobytes())
    return b''.join(out)


if __name__ == '__main__':
    from multiprocessing import Pool
    LOUD = False
    names = '\n'.join(Glb('player_character.glb').prim('body_head', False)['names']).encode()
    with Pool(4) as pool: parts = pool.map(packed, [(w, f) for w in (False, True) for f in (False, True)])
    raw = struct.pack('<i', len(names)) + names + b''.join(parts)
    with open(os.path.join(EXP, 'player_head.bin'), 'wb') as f: f.write(b'HPH1' + struct.pack('<i', len(raw)) + zlib.compress(raw, 9))
    print('player_head.bin', os.path.getsize(os.path.join(EXP, 'player_head.bin')), 'bytes')
