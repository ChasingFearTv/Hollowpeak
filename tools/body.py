"""Turns a body from Tripo (T-pose GLB in sources/models) into res/bodies/<name>.bin: the distance to its skin on a grid, in the rest pose
and with the joints of the game's skeleton (Biped, Dress.HERO). Sculpt builds the skin from that. Run: python -I tools/body.py woman|man [picture.png]"""
import sys, os, json, struct, zlib, numpy as np, numba as nb
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
H = .003; BAND = .021; X1, Y0, Y1, Z1 = .50, -.012, 1.50, .186

def load(path):
    d = open(path, 'rb').read(); n = struct.unpack('<I', d[12:16])[0]; j = json.loads(d[20:20 + n]); b = d[28 + n:]
    def acc(i):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; t = {5126: '<f4', 5125: '<u4', 5123: '<u2'}[a['componentType']]; c = {'SCALAR': 1, 'VEC3': 3}[a['type']]; assert v.get('byteStride', 0) in (0, np.dtype(t).itemsize * c)
        return np.frombuffer(b, t, a['count'] * c, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, c)
    p = j['meshes'][0]['primitives'][0]; return acc(p['attributes']['POSITION']).astype(float), acc(p['indices']).reshape(-1, 3).astype(np.int64)

def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def unit(v): return v / np.linalg.norm(v)
def turn(axis, ang, p):
    """Rotates every point around an axis by its own angle."""
    c, s = np.cos(ang)[:, None], np.sin(ang)[:, None]; return p * c + np.cross(axis, p) * s + axis * (p @ axis)[:, None] * (1 - c)
def between(a, b):
    a, b = unit(a), unit(b); c = np.cross(a, b); l = np.linalg.norm(c); return (c / l if l > 1e-6 else np.array([0, 1., 0])), np.arctan2(l, a @ b)

# where the joints are in the file, as shares of its height: arm joints at x, leg joints at y; the third number says how much thicker limbs become than the height alone would make them
BODY = {
    'woman': dict(size=1.72, arm=((.103, .765, -.030), (.160, .615, -.020), (.214, .512, .010)), pit=.722, side=.092, leg=(.470, .287, .062), up=[(0, 0), (.062, .085), (.287, .4815), (.485, .860), (.545, .955), (.645, 1.13), (.715, 1.290), (.765, 1.380), (.800, 1.430), (.830, 1.470), (1, 1.76)],
        wide=[(0, 1), (.42, .96), (.50, .94), (.545, .96), (.645, 1), (.72, 1.04), (.80, 1.02)], deep=[(0, 1), (.50, .95), (.60, .95), (.655, .95), (.735, .92), (.80, .95)], thigh=.90, calf=.98, upper=1.02, fore=1.0, zero=.002, calm=[(.80, 1.13, .0110), (1.13, 1.34, .0150)]),
    'man': dict(size=1.72, arm=((.112, .757, -.042), (.136, .605, -.046), (.157, .505, .008)), pit=.695, side=.088, leg=(.450, .285, .062), up=[(0, 0), (.062, .085), (.285, .4815), (.468, .860), (.540, .955), (.620, 1.13), (.705, 1.300), (.757, 1.380), (.800, 1.436), (.830, 1.470), (1, 1.76)],
        wide=[(0, 1), (.42, .96), (.50, .98), (.56, 1.02), (.62, 1.06), (.70, 1.02), (.80, 1.0)], deep=[(0, 1), (.42, .96), (.50, .92), (.56, .92), (.62, .95), (.68, .90), (.80, .92)], thigh=.92, calf=.95, upper=1.06, fore=1.04, zero=-.010, calm=[(.80, 1.13, .0110), (1.13, 1.34, .0070)]),
}
# the same joints in the game: Dress.HERO
SH, EL, WR = np.array([.165, 1.385, 0]), np.array([.29625, 1.15768, 0]), np.array([.4275, .93035, 0]); HI, KN, AN = np.array([.085, .90, 0]), np.array([.095, .4815, .012]), np.array([.100, .085, -.02])

def pose(v, b):
    h = v[:, 1].max(); v = v / h; K = b['size']; out = np.zeros_like(v); up = np.array(b['up']); zc = b['zero']
    for s in (1, -1):
        side = v[:, 0] * s >= 0; p = v[side] * [s, 1, 1]; x, y, z = p.T
        def mid(sel): q = p[sel]; return (q.min(0) + q.max(0)) / 2
        arm = [np.array(a, float) for a in b['arm']]; leg = [mid((abs(y - a) < .006) & (x < .13)) for a in b['leg']]
        for a, q in zip(b['leg'], leg): q[1] = a
        # the trunk: heights are moved to where the game has them
        Y = np.interp(y, up[:, 0], up[:, 1]); Y = (Y + np.interp(y - .012, up[:, 0], up[:, 1]) + np.interp(y + .012, up[:, 0], up[:, 1])) / 3
        W = np.interp(y, *np.array(b['wide']).T) * K; D = np.interp(y, *np.array(b['deep']).T) * K; q = np.stack([x * W, Y, (z - zc) * D], 1)
        # legs: thigh and shin are laid along the bones, the foot straight ahead
        lh, lk, la = leg; k1 = np.linalg.norm(HI - [0, .10, 0] - KN) / 1; w = 1 - smooth(b['leg'][0] - .02, b['up'][3][0] + .035, y); w = w * smooth(-.004, .012, x)
        def seg(P, a, e, A, E, thick):
            """Lays the piece from a to e onto the one from A to E: stretched along itself, thickness times K."""
            d = P - a; u = unit(e - a); t = d @ u; r = d - t[:, None] * u; ax, an = between(e - a, E - A); L = np.linalg.norm(E - A) / np.linalg.norm(e - a); o = r * K * thick + t[:, None] * u * L; return A + turn(ax, np.full(len(P), an), o)
        HT = KN + (HI - KN) * (np.interp(b['leg'][0], up[:, 0], up[:, 1]) - KN[1]) / (HI[1] - KN[1]); th = seg(p, lh, lk, HT, KN, b['thigh'] * (1 - (1 - b['shorts'][2]) * smooth(b['shorts'][0], b['shorts'][1], y))[:, None] if 'shorts' in b else b['thigh']); sn = seg(p, lk, la, KN, AN, b['calf'])
        kn = smooth(b['leg'][1] + .055, b['leg'][1] - .055, y)[:, None]; low = th * (1 - kn) + sn * kn
        toe = p[(y < .03)]; tip = toe[toe[:, 2] > np.quantile(toe[:, 2], .9)].mean(0) - la; fa = np.arctan2(tip[0], tip[2]) - .03; f = p - la; ft = AN + turn(np.array([0, 1., 0]), np.full(len(p), -fa), f * [K, K, K]); ft[:, 1] = (y - y.min()) * K * .97
        fw = smooth(la[1] + .035, la[1] - .012, y)[:, None]; low = low * (1 - fw) + ft * fw; q = q * (1 - w[:, None]) + low * w[:, None]
        # the arm swings down around the shoulder; every place turns by its own share, so nothing collapses
        # (the file stands with its arms hanging; what lies outside the side of the chest is arm)
        a0, a1, a2 = arm; line = np.interp(y, [a2[1] - .15, a2[1], a1[1], b['pit'] - .02, b['pit'] + .02, .80], [a2[0] - .055, a2[0] - .042, a1[0] - .040, b['side'], b['side'], b['side'] - .004]); near = smooth(b['pit'] - .035, b['pit'] + .035, y)
        wa = np.where(y < b['pit'] - .035, (x > line) * 1., smooth(line - .003 - .024 * near, line + .003 + .036 * near, x)) * (y > a2[1] - .16) * smooth(.845, .81, y)
        u = unit(a1 - a0); L = np.linalg.norm(EL - SH) / np.linalg.norm(a1 - a0); d = p - a0; t = d @ u; r = d - t[:, None] * u; ax, an = between(a1 - a0, EL - SH); loc = r * K * b['upper'] + t[:, None] * u * L
        off = (q - SH) * (1 - wa[:, None]) + loc * wa[:, None]; ua = SH + turn(ax, an * wa, off)
        fo = seg(p, a1, a2, EL, WR, b['fore']); el = smooth(a1[1] + .035, a1[1] - .035, y)[:, None] * (wa[:, None] > .5); ua = ua * (1 - el) + fo * el
        q = np.where(wa[:, None] > 0, ua, q); out[side] = q * [s, 1, 1]
    return out

@nb.njit(cache=False, error_model='numpy')
def raster(v, n, f, org, h, dim, band):
    D = np.full(dim, band * 2, np.float32); S = np.ones(dim, np.int8)
    for t in range(len(f)):
        a, b, c = v[f[t, 0]], v[f[t, 1]], v[f[t, 2]]; na, nb_, nc = n[f[t, 0]], n[f[t, 1]], n[f[t, 2]]; lo = np.zeros(3, np.int64); hi = np.zeros(3, np.int64); out = False
        for k in range(3):
            lo[k] = max(0, int(np.floor((min(a[k], b[k], c[k]) - band - org[k]) / h))); hi[k] = min(dim[k] - 1, int(np.ceil((max(a[k], b[k], c[k]) + band - org[k]) / h)))
            if lo[k] > hi[k]: out = True
        if out: continue
        ab = b - a; ac = c - a
        for i in range(lo[0], hi[0] + 1):
            for j in range(lo[1], hi[1] + 1):
                for k in range(lo[2], hi[2] + 1):
                    px, py, pz = org[0] + i * h - a[0], org[1] + j * h - a[1], org[2] + k * h - a[2]
                    d1 = ab[0] * px + ab[1] * py + ab[2] * pz; d2 = ac[0] * px + ac[1] * py + ac[2] * pz
                    if d1 <= 0 and d2 <= 0: u = 0.; w = 0.
                    else:
                        qx, qy, qz = px - ab[0], py - ab[1], pz - ab[2]; d3 = ab[0] * qx + ab[1] * qy + ab[2] * qz; d4 = ac[0] * qx + ac[1] * qy + ac[2] * qz
                        if d3 >= 0 and d4 <= d3: u = 1.; w = 0.
                        else:
                            vc = d1 * d4 - d3 * d2
                            if vc <= 0 and d1 >= 0 and d3 <= 0: u = d1 / (d1 - d3 + 1e-30); w = 0.
                            else:
                                rx, ry, rz = px - ac[0], py - ac[1], pz - ac[2]; d5 = ab[0] * rx + ab[1] * ry + ab[2] * rz; d6 = ac[0] * rx + ac[1] * ry + ac[2] * rz
                                if d6 >= 0 and d5 <= d6: u = 0.; w = 1.
                                else:
                                    vb = d5 * d2 - d1 * d6
                                    if vb <= 0 and d2 >= 0 and d6 <= 0: u = 0.; w = d2 / (d2 - d6 + 1e-30)
                                    else:
                                        va = d3 * d6 - d5 * d4
                                        if va <= 0 and d4 - d3 >= 0 and d5 - d6 >= 0: w = (d4 - d3) / (d4 - d3 + d5 - d6 + 1e-30); u = 1 - w
                                        else: e = 1. / (va + vb + vc + 1e-30); u = vb * e; w = vc * e
                    gx, gy, gz = px - ab[0] * u - ac[0] * w, py - ab[1] * u - ac[1] * w, pz - ab[2] * u - ac[2] * w; d = np.sqrt(gx * gx + gy * gy + gz * gz)
                    if d < D[i, j, k]:
                        D[i, j, k] = d; m = 1 - u - w; S[i, j, k] = 1 if gx * (na[0] * m + nb_[0] * u + nc[0] * w) + gy * (na[1] * m + nb_[1] * u + nc[1] * w) + gz * (na[2] * m + nb_[2] * u + nc[2] * w) >= 0 else -1
    return D, S

@nb.njit(cache=False)
def outside(far):
    """Marks everything that can be reached from the border without coming near the skin."""
    A, B, C = far.shape; seen = np.zeros(far.shape, np.uint8); st = [(0, B - 1, 0)]; seen[0, B - 1, 0] = 1
    while len(st):
        i, j, k = st.pop()
        for a, b, c in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
            x, y, z = i + a, j + b, k + c
            if 0 <= x < A and 0 <= y < B and 0 <= z < C and not seen[x, y, z] and far[x, y, z]: seen[x, y, z] = 1; st.append((x, y, z))
    return seen

def blur(d, s):
    r = int(3 * s / H) + 1; g = np.exp(-.5 * (np.arange(-r, r + 1) * H / s) ** 2); g /= g.sum()
    for ax in range(3): e = np.pad(d, [(r, r) if k == ax else (0, 0) for k in range(3)], mode='edge'); d = sum(w * np.take(e, np.arange(d.shape[ax]) + i, ax) for i, w in enumerate(g)).astype(np.float32)
    return d

def make(name):
    b = BODY[name]; v, f = load(os.path.join(ROOT, 'sources', 'models', name + '.glb')); v = pose(v, b)
    # the armpits and other places where the skin was squeezed are eased
    e = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]); e = np.concatenate([e, e[:, ::-1]]); cnt = np.bincount(e[:, 0], minlength=len(v))[:, None]
    soft = np.maximum(np.exp(-((abs(v[:, 0]) - .150) ** 2 + ((v[:, 1] - 1.33) * .8) ** 2) / .055 ** 2) * .9, np.exp(-((abs(v[:, 0]) - .125) / .035) ** 2 - ((v[:, 1] - 1.40) / .05) ** 2) * .9)[:, None]
    for _ in range(40): m = np.stack([np.bincount(e[:, 0], v[e[:, 1], k], len(v)) for k in range(3)], 1) / cnt; v = v + (m - v) * soft
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]); n = np.stack([sum(np.bincount(f[:, c], fn[:, k], len(v)) for c in range(3)) for k in range(3)], 1); n /= np.linalg.norm(n, axis=1)[:, None] + 1e-12
    NX = int(round(X1 / H)); dim = (2 * NX + 1, int((Y1 - Y0) / H) + 1, 2 * int(Z1 / H) + 1); org = np.array([-NX * H, Y0, -(dim[2] // 2) * H]); D, S = raster(v, n, f, org, H, dim, BAND)
    out = outside(D > BAND * .8); D = np.minimum(D, BAND); sd = np.where(D > BAND * .8, np.where(out == 1, D, -D), D * S).astype(np.float32); sd = (sd + sd[::-1]) / 2
    ys = org[1] + np.arange(dim[1]) * H
    for y0, y1, s in b['calm']: w = (smooth(y0 - .02, y0 + .01, ys) * (1 - smooth(y1 - .01, y1 + .02, ys)))[None, :, None].astype(np.float32); sd = sd * (1 - w) + blur(sd, s) * w
    sd = plain(sd, org)
    for y in np.arange(.55, 1.2, .05): k = int(round((y - org[1]) / H)); a = sd[:, k, :] < 0; a[abs(np.arange(a.shape[0]) - NX) * H > .19] = False; i, j = np.nonzero(a); print('  y %.2f half width %.3f, z %.3f to %.3f' % (y, (i.max() - NX) * H, j.min() * H + org[2], j.max() * H + org[2]))
    g = sd[NX:]; q = np.clip(np.round(g / BAND * 127), -127, 127).astype(np.int8); os.makedirs(os.path.join(ROOT, 'res', 'bodies'), exist_ok=True)
    head = struct.pack('>4s3i5f', b'BODY', *q.shape, H, BAND, 0, org[1], org[2]); z = zlib.compress(q.tobytes(), 9); open(os.path.join(ROOT, 'res', 'bodies', name + '.bin'), 'wb').write(head + z); print(name, q.shape, len(z) // 1024, 'KB'); return sd, org

def plain(sd, org):
    """Between the legs a body of the game is as plain as a doll: belly and thighs go over into each other in one smooth curve, with nothing in between."""
    X = abs(org[0] + np.arange(sd.shape[0]) * H)[:, None, None]; Y = (org[1] + np.arange(sd.shape[1]) * H)[None, :, None]; Z = (org[2] + np.arange(sd.shape[2]) * H)[None, None, :]
    front = np.interp(Y, [.80, .84, .86, .88, .90, .92, .94, .96, .98, 1.02], [.030, .026, .026, .036, .060, .080, .091, .098, .102, .111]) + 40 * X ** 2
    gap = np.interp(Y, [.66, .70, .74, .80, .84, .86, .874, .89], [.034, .029, .024, .017, .011, .007, .0, -.03])
    def cut(a, b, k): h = np.clip(k - abs(a - b), 0, None) / k; return np.maximum(a, b) + h * h * k * .25
    o = cut(cut(sd, (Z - front) * .8, .012), gap - X, .014); w = smooth(.105, .065, X) * smooth(1.03, .97, Y) * smooth(.62, .72, Y); o = sd * (1 - w) + np.clip(o, -BAND, BAND) * w; w = w * .9
    return (o * (1 - w) + blur(o.astype(np.float32), .0085) * w).astype(np.float32)

def picture(sd, org, path):
    """Front, side and back of the finished body, to look at."""
    from PIL import Image
    ims = []
    for ax, sg in ((2, 1), (2, -1), (0, 1)):
        a = sd if ax == 2 else np.transpose(sd, (2, 1, 0)); a = a[:, :, ::-1] if sg > 0 else a; ins = a < 0; hit = ins.any(2); k = ins.argmax(2); G = np.gradient(a); I, J = np.indices(hit.shape); nx, ny, nz = (g[I, J, k] for g in G); l = np.sqrt(nx ** 2 + ny ** 2 + nz ** 2) + 1e-9; s = np.clip((-nz * .75 + ny * .45 - nx * .45) / l, 0, 1) * .85 + .12
        ims.append(np.where(hit, s, .25).T[::-1])
    im = np.concatenate(ims, 1); Image.fromarray((im * 255).astype(np.uint8)).resize((im.shape[1] * 2, im.shape[0] * 2)).save(path)

# heads: heights in the file and where the game paints the same feature (see face.glsl: eyes, mouth), then widths; everything between is moved along
HEAD = {
    'woman_head': dict(up=[(0, 1.410), (.10, 1.436), (.301, 1.487), (.424, 1.534), (.515, 1.5525), (.545, 1.5585), (.665, 1.5812), (.755, 1.617), (.85, 1.658), (1, 1.7256)], wide=[(0, .279), (.136, .279), (.264, .345), (.40, .335)], deep=(.0245, .282), jaw=.335),
    'man_head': dict(up=[(0, 1.390), (.10, 1.425), (.256, 1.485), (.415, 1.534), (.483, 1.5500), (.517, 1.5575), (.659, 1.5812), (.767, 1.615), (.87, 1.660), (1, 1.7256)], wide=[(0, .252), (.176, .252), (.290, .306), (.42, .300)], deep=(-.019, .271), brow=(1.594, .036, .0100), jaw=.300),
}
HH, HB = .002, .014
def drawn(X, Y, Z):
    """Distance to the head as the game draws it (sources/models/skull.bin, see tools/hair.py), where it stands on the hero."""
    k = np.fromfile(os.path.join(ROOT, 'sources', 'models', 'skull.bin'), '>f4').astype(np.float32).reshape(105, 137, 121); q = [(X / 1.1 + .13) / .0025, ((Y + .014 - 1.48) / 1.1 + 1.48 - 1.42) / .0025, (Z / 1.1 + .15) / .0025]; q = [np.clip(a, 0, n - 1.001) for a, n in zip(q, k.shape)]; i = [a.astype(int) for a in q]; f = [a - b for a, b in zip(q, i)]
    return 1.1 * sum(k[i[0] + a, i[1] + b, i[2] + c] * abs(1 - a - f[0]) * abs(1 - b - f[1]) * abs(1 - c - f[2]) for a in (0, 1) for b in (0, 1) for c in (0, 1))
def head(name):
    b = HEAD[name]; v, f = load(os.path.join(ROOT, 'sources', 'models', name + '.glb')); up = np.array(b['up']); w = np.array(b['wide']); ys = np.linspace(0, 1, 401); g = np.interp(ys, up[:, 0], up[:, 1]); k = np.exp(-.5 * (np.arange(-30, 31) / 10.) ** 2); k /= k.sum(); g = np.convolve(np.pad(g, 30, mode='reflect', reflect_type='odd'), k, 'valid')
    ear = smooth(.270, .300, abs(v[:, 0])) * smooth(.40, .44, v[:, 1]) * smooth(.73, .69, v[:, 1])
    jaw = smooth(.60, .44, v[:, 1]) # eyes and nose have to fit what the game paints, but the lower face keeps the proportions of the file
    v = np.stack([v[:, 0] * (np.interp(abs(v[:, 0]), w[:, 0], w[:, 1]) * (1 - jaw) + b['jaw'] * jaw), np.interp(v[:, 1], ys, g) * (1 - ear) + (1.583 + (v[:, 1] - .58) * .30) * ear, (v[:, 2] + b['deep'][0]) * b['deep'][1]], 1)
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]); n = np.stack([sum(np.bincount(f[:, c], fn[:, q], len(v)) for c in range(3)) for q in range(3)], 1); n /= np.linalg.norm(n, axis=1)[:, None] + 1e-12
    NX = 64; y0 = 1.440; dim = (2 * NX + 1, 148, 141); org = np.array([-NX * HH, y0, -70 * HH]); D, S = raster(v, n, f, org, HH, dim, HB); D = np.minimum(D, HB); out = outside(D > HB * .8); sd = np.where(D > HB * .8, np.where(out == 1, D, -D), D * S).astype(np.float32); sd = (sd + sd[::-1]) / 2
    X, Y, Z = np.meshgrid(abs(org[0] + np.arange(dim[0]) * HH), y0 + np.arange(dim[1]) * HH, org[2] + np.arange(dim[2]) * HH, indexing='ij')
    def ease(sd, w, s): return sd * (1 - w) + blur(sd, s * H / HH) * w
    sd = blur(sd, .0018 * H / HH); front = smooth(.03, .06, Z)
    # eyelids and lips are painted and moved by the game: only their soft shape stays
    bc, bh, bs = b.get('brow', (1.583, .021, .0058)); sd = ease(sd, np.exp(-((X - .0379) / .034) ** 4 - ((Y - bc) / bh) ** 4) * front, bs).astype(np.float32); sd = ease(sd, np.exp(-(X / .032) ** 4 - ((Y - 1.534) / .010) ** 4) * front, .0026).astype(np.float32)
    # the head of the game, which carries hair and ears, is rounder: towards the hairline, the ears and the throat the face swells out softly until both are one
    dr = drawn(X, Y, Z); E = np.clip(dr, -.03, .03) - np.clip(sd, -.03, .03); near = np.exp(-(np.minimum(abs(dr), abs(sd)) / .008) ** 2).astype(np.float32); E = blur((E * near).astype(np.float32), .009 * H / HH) / (blur(near, .009 * H / HH) + 1e-3)
    an = np.degrees(np.arctan2(X, Z + .005)); W = np.maximum(np.maximum(smooth(34, 92, an), smooth(1.600, 1.664, Y)), smooth(1.496, 1.472, Y)); sd = ease(sd, smooth(.008, .020, X) * smooth(.075, .055, X) * smooth(1.545, 1.525, Y) * front, .0050); sd = (sd + W * E).astype(np.float32); sd = ease(sd, W, .0030).astype(np.float32)
    g = sd[NX:]; q = np.clip(np.round(g / HB * 127), -127, 127).astype(np.int8); z = zlib.compress(q.tobytes(), 9); open(os.path.join(ROOT, 'res', 'bodies', name + '.bin'), 'wb').write(struct.pack('>4s3i5f', b'BODY', *q.shape, HH, HB, 0, org[1], org[2]) + z); print(name, q.shape, len(z) // 1024, 'KB'); return sd, org

if __name__ == '__main__':
    sd, org = (head if sys.argv[1] in HEAD else make)(sys.argv[1]);
    if len(sys.argv) > 2: picture(sd, org, sys.argv[2])
