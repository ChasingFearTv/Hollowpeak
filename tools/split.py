"""Cuts a model made from a sheet of several things (tools/sheet of references) into one light GLB per thing for art/models.
   python -I tools/split.py sheet.glb "Sword,Greatsword/Axe,Shovel" [triangles 12000] [picture 1024] [-dry] [-held, -blade: handles or blades straight] [-box: furniture with its sides along the axes] [-even: creatures looking ahead, into sources/tripo/cut for bind.py] [-ahead: the same for somebody with a long tail]     rows of the sheet are parted by /, a name that starts with - is left out"""
import sys, json, struct, io, os, numpy as np
from numba import njit
from PIL import Image
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'art', 'models'); CUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'sources', 'tripo', 'cut')
KIND = {5120: 'i1', 5121: 'u1', 5122: '<i2', 5123: '<u2', 5125: '<u4', 5126: '<f4'}; WIDE = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

def read(path):
    a = open(path, 'rb').read(); n = struct.unpack('<I', a[12:16])[0]; j = json.loads(a[20:20+n]); b = a[28+n:]
    def acc(i):
        q = j['accessors'][i]; v = j['bufferViews'][q['bufferView']]; t = np.dtype(KIND[q['componentType']]); k = WIDE[q['type']]; o = v.get('byteOffset', 0) + q.get('byteOffset', 0); st = v.get('byteStride') or t.itemsize * k
        return np.ndarray((q['count'], k), t, b, o, (st, t.itemsize)).copy()
    def mat(q):
        if 'matrix' in q: return np.array(q['matrix'], float).reshape(4, 4).T
        m = np.eye(4); x, y, z, w = q.get('rotation', (0, 0, 0, 1)); m[:3, :3] = np.array([[1-2*(y*y+z*z), 2*(x*y-z*w), 2*(x*z+y*w)], [2*(x*y+z*w), 1-2*(x*x+z*z), 2*(y*z-x*w)], [2*(x*z-y*w), 2*(y*z+x*w), 1-2*(x*x+y*y)]]) * np.array(q.get('scale', (1, 1, 1))); m[:3, 3] = q.get('translation', (0, 0, 0)); return m
    P, N, U, F, M = [], [], [], [], []; at = 0
    def walk(i, up):
        nonlocal at
        q = j['nodes'][i]; m = up @ mat(q)
        if 'mesh' in q:
            for p in j['meshes'][q['mesh']]['primitives']:
                v = acc(p['attributes']['POSITION']) @ m[:3, :3].T + m[:3, 3]; k = np.linalg.inv(m[:3, :3]); f = acc(p['indices']).reshape(-1, 3).astype(np.int64)
                nn = acc(p['attributes']['NORMAL']) @ k if 'NORMAL' in p['attributes'] else np.zeros_like(v); P.append(v); N.append(nn); U.append(acc(p['attributes']['TEXCOORD_0']).astype(float)); F.append(f + at); M.append(np.full(len(f), p.get('material', 0))); at += len(v)
        for c in q.get('children', ()): walk(c, m)
    for r in j['scenes'][j.get('scene', 0)]['nodes']: walk(r, np.eye(4))
    m = j['materials'][0] if j.get('materials') else {}; p = m.get('pbrMetallicRoughness', {}); pics = {}
    for name, t in (('base', p.get('baseColorTexture')), ('rough', p.get('metallicRoughnessTexture')), ('normal', m.get('normalTexture')), ('light', m.get('emissiveTexture'))):
        if t is None: continue
        x = j['textures'][t['index']]; i = x.get('source', x.get('extensions', {}).get('EXT_texture_webp', {}).get('source')); v = j['bufferViews'][j['images'][i]['bufferView']]; pics[name] = Image.open(io.BytesIO(b[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']])).convert('RGB')
    P, N = np.concatenate(P), np.concatenate(N); turn = lambda q: np.stack([-q[:, 2], q[:, 1], q[:, 0]], 1) # what the picture showed looks along +x in the file and along +z here
    return turn(P), turn(N), np.concatenate(U), np.concatenate(F), pics, m

@njit(cache=True)
def groups(n, e):
    p = np.arange(n)
    for k in range(len(e)):
        a, b = e[k]
        while p[a] != a: p[a] = p[p[a]]; a = p[a]
        while p[b] != b: p[b] = p[p[b]]; b = p[b]
        if a != b:
            if a < b: p[b] = a
            else: p[a] = b
    for i in range(n):
        a = i
        while p[a] != a: a = p[a]
        p[i] = a
    return p
def weld(v, cell): _, i = np.unique(np.round(v / cell).astype(np.int64), axis=0, return_inverse=True); return i.reshape(-1)
def edges(f): return np.concatenate([f[:, [0, 1]], f[:, [1, 2]]])

@njit(cache=True)
def step(P, w, f, Q, most, limit, turn):
    """One round of pulling corners onto neighbours, cheapest first. f: corners (one per spot of the picture), w: corner -> place. A corner on a seam only moves along the seam."""
    nf, np_ = len(f), len(P); cnt = np.zeros(np_ + 1, np.int64)
    for t in range(nf):
        for k in range(3): cnt[w[f[t, k]] + 1] += 1
    for i in range(np_): cnt[i + 1] += cnt[i]
    at = cnt.copy(); lst = np.empty(nf * 3, np.int64)
    for t in range(nf):
        for k in range(3): a = w[f[t, k]]; lst[at[a]] = t; at[a] += 1
    cost = np.empty(nf * 6); fr = np.empty(nf * 6, np.int64); to = np.empty(nf * 6, np.int64); m = 0
    for t in range(nf):
        for k in range(3):
            for d in (1, 2):
                a, b = w[f[t, k]], w[f[t, (k + d) % 3]]; q = Q[a]; x, y, z = P[b]
                c = q[0]*x*x + q[1]*y*y + q[2]*z*z + 2*(q[3]*x*y + q[4]*x*z + q[5]*y*z) + 2*(q[6]*x + q[7]*y + q[8]*z) + q[9]; cost[m] = abs(c) + 1e-7 * ((P[a, 0]-x)**2 + (P[a, 1]-y)**2 + (P[a, 2]-z)**2) * q[10]; fr[m] = a; to[m] = b; m += 1
    order = np.argsort(cost); lock = np.zeros(np_, np.bool_); gone = 0; dead = np.zeros(nf, np.bool_); A = np.empty(32, np.int64); B = np.empty(32, np.int64)
    for o in order:
        if nf - gone <= most or cost[o] > limit: break
        a, b = fr[o], to[o]
        if lock[a] or lock[b]: continue
        n = 0; ok = True; shared = 0
        for i in range(cnt[a], cnt[a + 1]):          # where each spot of a goes: the spot of b it shares a face with
            t = lst[i]; ka = -1; kb = -1
            for k in range(3):
                if w[f[t, k]] == a: ka = k
                if w[f[t, k]] == b: kb = k
            if kb < 0: continue
            shared += 1; s, e = f[t, ka], f[t, kb]; hit = False
            for q in range(n):
                if A[q] == s:
                    hit = True
                    if B[q] != e: ok = False
            if not hit:
                if n == 32: ok = False; break
                A[n] = s; B[n] = e; n += 1
        if not ok or shared != 2: continue
        for i in range(cnt[a], cnt[a + 1]):
            t = lst[i]; ka = -1; kb = -1
            for k in range(3):
                if w[f[t, k]] == a: ka = k
                if w[f[t, k]] == b: kb = k
            hit = False
            for q in range(n):
                if A[q] == f[t, ka]: hit = True
            if not hit: ok = False; break
            if kb >= 0: continue
            u, v = P[w[f[t, (ka+1) % 3]]], P[w[f[t, (ka+2) % 3]]]; e = v - u; g = P[a] - u; h = P[b] - u
            x0, y0, z0 = e[1]*g[2]-e[2]*g[1], e[2]*g[0]-e[0]*g[2], e[0]*g[1]-e[1]*g[0]; x1, y1, z1 = e[1]*h[2]-e[2]*h[1], e[2]*h[0]-e[0]*h[2], e[0]*h[1]-e[1]*h[0]
            if x0*x1 + y0*y1 + z0*z1 <= turn * np.sqrt((x0*x0+y0*y0+z0*z0) * (x1*x1+y1*y1+z1*z1)): ok = False; break
        if not ok: continue
        for i in range(cnt[a], cnt[a + 1]):
            t = lst[i]; kb = False
            for k in range(3):
                if w[f[t, k]] == b: kb = True
                lock[w[f[t, k]]] = True
            if kb: dead[t] = True; gone += 1; continue
            for k in range(3):
                for q in range(n):
                    if f[t, k] == A[q]: f[t, k] = B[q]; break
        Q[b] += Q[a]; lock[a] = lock[b] = True
    return f[~dead], gone
def fewer(v, u, f, most):
    size = np.ptp(v, 0).max(); w = weld(v, size * 1e-6); P = np.zeros((w.max() + 1, 3)); P[w] = v; W = w[f]; f = f[(W[:, 0] != W[:, 1]) & (W[:, 1] != W[:, 2]) & (W[:, 0] != W[:, 2])].copy(); a, b, c = P[w[f[:, 0]]], P[w[f[:, 1]]], P[w[f[:, 2]]]; n = np.cross(b-a, c-a); l = np.linalg.norm(n, axis=1); n /= l[:, None] + 1e-30; d = -(n*a).sum(1)
    q = np.stack([n[:,0]**2, n[:,1]**2, n[:,2]**2, n[:,0]*n[:,1], n[:,0]*n[:,2], n[:,1]*n[:,2], n[:,0]*d, n[:,1]*d, n[:,2]*d, d*d, np.ones(len(d))], 1) * (l / size**2)[:, None]; Q = np.zeros((len(P), 11))
    for k in range(3): 
        for i in range(11): Q[:, i] += np.bincount(w[f[:, k]], q[:, i], len(P))
    for r in range(200):
        if len(f) <= most: break
        k = len(f); f, g = step(P, w, f, Q, max(most, int(k * .8)), 1e9, .25 if r < 100 else 0.)
        if g < k * .002: break
    return f

def pack(u, f, pics, size):
    """Lays the patches of the picture this thing uses into a picture of its own."""
    W, H = pics['base'].size; e = groups(len(u), edges(f)); used = np.unique(f); ids, lab = np.unique(e[used], return_inverse=True); px = u[used] * (W, H); lo = np.full((len(ids), 2), 1e9); hi = np.full((len(ids), 2), -1e9); np.minimum.at(lo, lab, px); np.maximum.at(hi, lab, px); lo = np.floor(lo) - 2; hi = np.ceil(hi) + 2; wh = hi - lo
    order = np.argsort(-wh[:, 1])
    def lay(s):
        x = y = tall = 0; at = np.zeros((len(ids), 2), int)
        for i in order:
            w, h = np.maximum(2, np.ceil(wh[i] * s).astype(int)) + 2
            if w > size: return None
            if x + w > size: y += tall; x = tall = 0
            at[i] = x + 1, y + 1; x += w; tall = max(tall, h)
            if y + h > size: return None
        return at
    a, b = .02, 4.
    for _ in range(24):
        m = (a * b) ** .5
        if lay(m) is None: b = m
        else: a = m
    s = min(a, 1.5); at = lay(s); out = {}
    for name, im in pics.items():
        if im.size != (W, H): im = im.resize((W, H), Image.LANCZOS)
        o = Image.new('RGB', (size, size), (128, 128, 255) if name == 'normal' else (0, 0, 0) if name == 'light' else tuple(int(c) for c in np.asarray(im.resize((1, 1)))[0, 0]))
        for i in order:
            w, h = np.maximum(2, np.ceil(wh[i] * s).astype(int)); o.paste(im.resize((int(w) + 2, int(h) + 2), Image.BOX if s < .5 else Image.BICUBIC, box=(max(0, lo[i, 0] - 1/s), max(0, lo[i, 1] - 1/s), min(W, hi[i, 0] + 1/s), min(H, hi[i, 1] + 1/s))), (int(at[i, 0]) - 1, int(at[i, 1]) - 1))
        out[name] = o
    r = np.maximum(2, np.ceil(wh * s)) / wh; nu = np.zeros_like(u); nu[used] = ((px - lo[lab]) * r[lab] + at[lab]) / size; return nu, out, s

def write(path, v, n, u, f, pics, m):
    used, g = np.unique(f, return_inverse=True); g = g.reshape(-1, 3); v, n, u = v[used].astype('<f4'), n[used].astype('<f4'), u[used].astype('<f4'); parts = [v.tobytes(), n.tobytes(), u.tobytes(), g.astype('<u4').tobytes()]
    for name, im in pics.items(): b = io.BytesIO(); im.save(b, 'JPEG', quality=93, subsampling=0); parts.append(b.getvalue())
    views, at = [], 0; body = b''
    for p in parts: views.append({'buffer': 0, 'byteOffset': at, 'byteLength': len(p)}); p += b'\0' * (-len(p) % 4); body += p; at += len(p)
    k = {name: {'index': i} for i, name in enumerate(pics)}; p = m.get('pbrMetallicRoughness', {}); mat = {'pbrMetallicRoughness': {'baseColorTexture': k['base'], 'metallicFactor': p.get('metallicFactor', 1) if 'rough' in k else 0, 'roughnessFactor': p.get('roughnessFactor', 1) if 'rough' in k else .8}}
    if 'rough' in k: mat['pbrMetallicRoughness']['metallicRoughnessTexture'] = k['rough']
    if 'normal' in k: mat['normalTexture'] = k['normal']
    if 'light' in k: mat['emissiveTexture'] = k['light']; mat['emissiveFactor'] = m.get('emissiveFactor', [1, 1, 1])
    a = [{'bufferView': i, 'componentType': 5126, 'count': len(x), 'type': t} for i, (x, t) in enumerate(((v, 'VEC3'), (n, 'VEC3'), (u, 'VEC2')))] + [{'bufferView': 3, 'componentType': 5125, 'count': g.size, 'type': 'SCALAR'}]; a[0]['min'] = v.min(0).tolist(); a[0]['max'] = v.max(0).tolist()
    j = {'asset': {'version': '2.0', 'generator': 'Hollowpeak tools/split.py'}, 'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': [{'mesh': 0}], 'meshes': [{'primitives': [{'attributes': {'POSITION': 0, 'NORMAL': 1, 'TEXCOORD_0': 2}, 'indices': 3, 'material': 0}]}], 'materials': [mat], 'textures': [{'source': i} for i in range(len(pics))], 'images': [{'bufferView': 4 + i, 'mimeType': 'image/jpeg'} for i in range(len(pics))], 'accessors': a, 'bufferViews': views, 'buffers': [{'byteLength': len(body)}]}
    s = json.dumps(j).encode(); s += b' ' * (-len(s) % 4); open(path, 'wb').write(struct.pack('<4sII', b'glTF', 2, 28 + len(s) + len(body)) + struct.pack('<I4s', len(s), b'JSON') + s + struct.pack('<I4s', len(body), b'BIN\0') + body)

def things(v, f, names):
    """Which thing each triangle belongs to: loose pieces whose boxes overlap in the sheet's plane are one thing; then rows from the top, each from the left."""
    size = np.ptp(v, 0).max(); w = weld(v, size * 2e-5); g = groups(w.max() + 1, edges(w[f])); lab = g[w[f[:, 0]]]; ids, lab = np.unique(lab, return_inverse=True); xy = v[f][:, :, :2]; lo = np.full((len(ids), 2), 1e9); hi = -lo; np.minimum.at(lo, lab, xy.min(1)); np.maximum.at(hi, lab, xy.max(1)); part = list(range(len(ids))); box = {i: [*lo[i], *hi[i], np.bincount(lab)[i]] for i in part}
    want = [len(r) for r in names]; total = sum(want); own = {i: [i] for i in part}
    def gap(a, b): return max(a[0] - b[2], b[0] - a[2], 0) + max(a[1] - b[3], b[1] - a[3], 0)
    small = sorted(box, key=lambda i: (box[i][2] - box[i][0] + box[i][3] - box[i][1]))
    while len(box) > total: # the smallest piece joins whatever lies nearest
        i = small.pop(0); 
        if i not in box: continue
        b = box.pop(i); j = min(box, key=lambda k: (gap(b, box[k]), -box[k][4])); c = box[j]; box[j] = [min(b[0], c[0]), min(b[1], c[1]), max(b[2], c[2]), max(b[3], c[3]), b[4] + c[4]]; own[j] += own.pop(i)
    left = sorted(box, key=lambda i: -(box[i][1] + box[i][3])); r = np.full(len(ids), -1); out = []
    for k, row in zip(want, names):
        for i, name in zip(sorted(left[:k], key=lambda i: box[i][0]), row): out.append((name, np.isin(lab, own[i]), box[i]))
        left = left[k:]
    return out

def upright(v, f, a=.06, b=.5):
    """Turns a thing on a handle so that the handle stands straight: a line through the middles of its lower half."""
    t = np.unique(f); q = v[t]; lo, hi = q[:, 1].min(), q[:, 1].max(); y = []; x = []
    for k in np.arange(a, b, .04):
        s = q[abs((q[:, 1] - lo) / (hi - lo) - k) < .02]
        if len(s) > 4: y.append(s[:, 1].mean()); x.append((s[:, [0, 2]].min(0) + s[:, [0, 2]].max(0)) / 2)
    m = np.polyfit(y, np.array(x), 1)[0]; b = np.array([m[0], 1, m[1]]); b /= np.linalg.norm(b); a = np.cross(b, (0, 1, 0)); K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]]); return np.eye(3) + K + K @ K / (1 + b[1])
def ahead(v, f):
    """Turns somebody upright with a long tail so that the belly looks ahead: only what is above the hips tells left from right. Also says where the middle is."""
    p = v[f].mean(1); w = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1); lo, hi = v[f].reshape(-1, 3)[:, 1].min(), v[f].reshape(-1, 3)[:, 1].max(); on = p[:, 1] > lo + .66 * (hi - lo); p, w = p[on], w[on]; r = np.random.default_rng(1); p = p[r.choice(len(p), 50000, p=w / w.sum())]; s = hi - lo; best = (1e9, 90, 0); G = 44; bins = [np.arange(-G, G + 1)] * 3; y = (p[:, 1] - lo) / s * G - G / 2
    for step, span in ((5, 30), (1, 5), (.5, 1)):
        for d in np.arange(best[1] - span, best[1] + span + .01, step):
            a = np.radians(d); c, z = p[:, 0] * np.cos(a) + p[:, 2] * np.sin(a), -p[:, 0] * np.sin(a) + p[:, 2] * np.cos(a); z = (z - np.median(z)) / s * G
            for o in np.median(c) + np.arange(-.03, .031, .006 if step > 1 else .003) * s:
                k = lambda q: np.sqrt(np.histogramdd(np.stack([q / s * G, y, z], 1), bins=bins)[0]); e = abs(k(c - o) - k(o - c)).sum() * (1 + abs(d - 90) * .0005)
                if e < best[0]: best = (e, d, o)
    a = np.radians(best[1]); R = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); return R, best[1], best[2], np.median((p @ R.T)[:, 2])
def even(v, f):
    """Turns a creature about the upright axis so that its left mirrors its right: they stand askew in the pictures."""
    p = v[f].mean(1); w = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1); r = np.random.default_rng(1); p = p[r.choice(len(p), 60000, p=w / w.sum())]; s = np.ptp(p, 0).max(); best = (1e9, 0, 0)
    def off(d, shift):
        a = np.radians(d); c, z = p[:, 0] * np.cos(a) + p[:, 2] * np.sin(a), -p[:, 0] * np.sin(a) + p[:, 2] * np.cos(a); G = 40; c = c - shift; k = lambda x: np.histogramdd(np.stack([x / s * G, p[:, 1] / s * G, z / s * G], 1), bins=[np.arange(-G, G + 1) + .5 - .5] * 3)[0]; A, B = k(c), k(-c); return abs(np.sqrt(A) - np.sqrt(B)).sum()
    def mid(d): a = np.radians(d); c = p[:, 0] * np.cos(a) + p[:, 2] * np.sin(a); return np.median(c)
    for step, span in ((6, 90), (1.5, 6), (.5, 1.5)):
        for d in np.arange(best[1] - span, best[1] + span + .01, step):
            for o in np.arange(-.04, .041, .02) * s if step > 1 else np.arange(-.02, .021, .005) * s:
                e = off(d, mid(d) + o) * (1 + abs(d) * .001)
                if e < best[0]: best = (e, d, mid(d) + o)
    a = np.radians(best[1]); return np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]), best[1]

def square(v, f):
    """Turns furniture about the upright axis until its sides run along the axes, by no more than an eighth of a turn."""
    t = np.unique(f); p = v[t]; best = (1e9, 0)
    for d in np.arange(-45, 45, .5):
        a = np.radians(d); c, z = p[:, 0] * np.cos(a) + p[:, 2] * np.sin(a), -p[:, 0] * np.sin(a) + p[:, 2] * np.cos(a); q = lambda k: np.percentile(k, 99.7) - np.percentile(k, .3); e = q(c) * q(z) * (1 + abs(d) * .0003)
        if e < best[0]: best = (e, d)
    a = np.radians(best[1]); return np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]), best[1]

if __name__ == '__main__':
    flags = [x for x in sys.argv[1:] if x in ('-dry', '-held', '-blade', '-even', '-ahead', '-box')]; a = [x for x in sys.argv[1:] if x not in flags]; dry = '-dry' in flags; names = [r.split(',') for r in a[1].split('/')]; most = int(a[2]) if len(a) > 2 else 12000; size = int(a[3]) if len(a) > 3 else 1024
    v, n, u, f, pics, m = read(a[0]); print('triangles', len(f), 'pictures', {k: x.size for k, x in pics.items()}, 'box', np.ptp(v, 0).round(2)); OUT = CUT if '-even' in flags or '-ahead' in flags else OUT; os.makedirs(OUT, exist_ok=True)
    for name, on, b in things(v, f, names):
        g = f[on]; line = '%-18s %7d triangles, box %s' % (name, len(g), np.round(b[:4], 2).tolist())
        if not dry and not name.startswith('-'):
            R = np.eye(3)
            if '-held' in flags: R = upright(v, g)
            if '-blade' in flags: R = upright(v, g, .5, .94)
            if '-box' in flags: R, d = square(v, g); line += ' turned %.1f' % d
            if '-even' in flags: R, d = even(v, g); line += ' turned %.1f' % d
            if '-ahead' in flags: R, d, mx, mz = ahead(v, g); line += ' turned %.1f' % d
            v0, n0 = v, n; v, n = v @ R.T, n @ R.T; g = fewer(v, u, g, most); nu, p, s = pack(u, g, pics, size); t = np.unique(g); q = v.copy(); q[t] -= (mx, (v[t][:, 1].min() + v[t][:, 1].max()) / 2, mz) if '-ahead' in flags else (v[t].min(0) + v[t].max(0)) / 2; write(os.path.join(OUT, name + '.glb'), q, n, nu, g, p, m); line += ' -> %d, picture x%.2f, %d KB' % (len(g), s, os.path.getsize(os.path.join(OUT, name + '.glb')) // 1024); v, n = v0, n0
        print(line)
