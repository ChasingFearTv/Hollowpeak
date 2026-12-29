"""Gives creatures a tail that bends: a chain of joints along the real tail of the model, found on the skin itself.
   python -I tools/tail.py [name ...]    changes art/models/<Name>.skin (after bind.py, kin.py and jaw.py); without names: every creature that stands upright or on four legs"""
import sys, os, json, struct, heapq, glob, numpy as np
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); DIR = os.path.join(ROOT, 'art', 'models')
DEBUG = os.environ.get('DEBUG')
def glb(p):
    b = open(p, 'rb').read(); l = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + l]); B = b[20 + l + 8:]; V = []; F = []; n = 0
    def arr(i, t, k): a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; z = np.dtype(t).itemsize; return np.ndarray((a['count'], k), t, B, v.get('byteOffset', 0) + a.get('byteOffset', 0), (v.get('byteStride', z * k), z)).copy()
    for m in j['meshes']:
        for q in m['primitives']: v = arr(q['attributes']['POSITION'], '<f4', 3); f = arr(q['indices'], {5123: '<u2', 5125: '<u4'}[j['accessors'][q['indices']]['componentType']], 1).reshape(-1, 3).astype(int); V.append(v); F.append(f + n); n += len(v)
    return np.concatenate(V).astype(float), np.concatenate(F)
def tail(name, say=True, sure=False):
    P = os.path.join(DIR, name + '.skin'); b = open(P, 'rb').read(); i = b.index(b'\n'); h = json.loads(b[:i]); r = np.frombuffer(b[i + 1:], 'u1').reshape(-1, 10).copy(); N = h['bones']; quad = 'foreL' in N and 'hindL' in N; up = 'armL' in N
    if not (quad or up) or 'tail1' in N or 'tailC' in N: return
    V, F = glb(os.path.join(DIR, name + '.glb')); H = np.ptp(V[:, 1]); J = h.get('joints')
    if J is None: return
    old = [N.index(q) for q in ('tailA', 'tailB') if q in N]; root = N.index('hips')
    if quad and not old: return
    K, w = np.unique(np.round(V / 1e-4).astype(int), axis=0, return_inverse=True); w = w.ravel(); p = K * 1e-4; f = w[F]; W = np.zeros((len(p), len(N))); c = np.zeros(len(p)); np.add.at(c, w, 1)
    for k in range(4): np.add.at(W, (w, r[:, k]), r[:, 4 + k] / 255.)
    W /= c[:, None]; free = W[:, [q for q, n in enumerate(N) if n in ('hips', 'spine', 'tailA', 'tailB', 'legL', 'legR', 'shinL', 'shinR', 'hindL', 'hindR')]].sum(1) > .6
    e = np.unique(np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), 1), axis=0); e = e[(e[:, 0] != e[:, 1]) & free[e[:, 0]] & free[e[:, 1]]]; near = [[] for _ in p]
    for a, d, l in zip(e[:, 0], e[:, 1], np.linalg.norm(p[e[:, 0]] - p[e[:, 1]], axis=1)): near[a].append((d, l)); near[d].append((a, l))
    def walk(s):
        D = np.full(len(p), 1e9); D[s] = 0; q = [(0., s)]
        while q:
            d, a = heapq.heappop(q)
            if d > D[a]: continue
            for n, l in near[a]:
                if d + l < D[n]: D[n] = d + l; heapq.heappush(q, (d + l, n))
        return D
    # the tip: as far over the skin from the middle of the hips as it goes, among what lies behind
    j0 = np.array(J['hips'][:3]) if 'hips' in J else np.array([0, H * .4, 0.]); own = W[:, old].sum(1) > .5 if old else free & (p[:, 2] < np.percentile(p[free, 2], 25)); own &= free
    if DEBUG: print(name, 'own', own.sum(), 'free', free.sum())
    if own.sum() < 40: return
    order = np.where(free)[0][np.argsort(np.linalg.norm(p[free] - (j0 + (0, 0, -.05 * H)), axis=1))]
    for belt in order[::max(1, len(order) // 60)]: # loose crumbs of skin lead nowhere
        D0 = walk(belt); g = np.where(own & (D0 < 1e8))[0]
        if len(g) > own.sum() * .4: break
    if DEBUG: print('   reached', len(g))
    if len(g) < 40: return
    tip = g[np.argmax(D0[g] + (-p[g, 2]) * .5)]; D = walk(tip); step = .035 * H; mid = []; mine = []; rad = []; width = max(np.percentile(abs(p[free, 0]), 85), .05 * H)
    for s in np.arange(0, 3 * H, step):
        m = (D >= s) & (D < s + step)
        if m.sum() < 3: 
            if len(mid) > 2: break
            continue
        q = p[m]; mid.append(q.mean(0)); mine.append(own[m].mean()); rad.append(np.percentile(np.linalg.norm(q - q.mean(0), axis=1), 80))
    rad = np.array(rad); mid = np.array(mid); n = 1
    while n < len(rad) and (mine[n] > .5 if old else rad[n] < .72 * width and (n < 6 or rad[n] < 2.1 * np.median(rad[:n + 1]) + .012 * H)) and np.linalg.norm(mid[n] - mid[n - 1]) < 2.6 * step: n += 1
    L = n * step
    if DEBUG: print(name, 'H %.2f' % H, 'tip', p[tip].round(2), 'width %.2f' % width, 'n', n, 'L %.2f' % (L / H), 'mid0', mid[0].round(2)); print('   rad', (rad[:26] / H).round(3))
    if L < .20 * H or up and not sure and mid[0][2] > -.12 * H: say and print('%-18s no tail to speak of (%.2f of its height)' % (name, L / H)); return
    line = mid[:n][::-1]; line = np.concatenate([line, p[tip][None]]); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]); T = s[-1]; k = 4 if T > .35 * H else 3; at = lambda t: np.array([np.interp(t * T, s, line[:, q]) for q in range(3)]); joint = [at(i / k) for i in range(k + 1)]
    # how far along the tail each point of the skin lies: 0 at the root, 1 at the tip; the root goes over into the body
    t = 1 - D / L; hold = (D < L * 1.12) & free; u = np.clip(t, -.12, 1) * k; names = ['tail' + 'ABCD'[i] for i in range(k)] if quad else ['tail%d' % (i + 1) for i in range(k)]
    new = [q for q in names if q not in N]; ids = {q: N.index(q) if q in N else len(N) + new.index(q) for q in names}; W2 = np.hstack([W, np.zeros((len(p), len(new)))])
    if old: W2[:, root] += W2[:, old].sum(1); W2[:, old] = 0
    ease = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1)); T4 = np.zeros((len(p), k)); 
    for i in range(k): lo = ease((u - i) / .8 + .5); hi = ease((u - i - 1) / .8 + .5) if i < k - 1 else 0; T4[:, i] = lo - hi
    part = np.where(hold, T4.sum(1), 0); W2 *= (1 - part)[:, None]
    for i, q in enumerate(names): W2[:, ids[q]] += T4[:, i] * hold
    A = W2[w]; top = np.argsort(-A, 1)[:, :4]; X = np.take_along_axis(A, top, 1); X[X < .02] = 0; X /= X.sum(1)[:, None]; X = np.round(X * 255).astype(int); X[:, 0] += 255 - X.sum(1); hit = hold[w] | (W[w][:, old].sum(1) > 0 if old else False); solo = np.bincount(w)[w] > 0
    r[hit, :4] = top[hit]; r[hit, 4:8] = X[hit]
    for i, q in enumerate(names): J[q] = [round(float(x), 4) for x in (*joint[i], *joint[i + 1])]
    h['bones'] = N + new; h['add'] = h.get('add', []) + [[q, 'hips' if q == names[0] else names[names.index(q) - 1], round(float(np.median(rad[:n])), 4)] for q in new]
    open(P, 'wb').write(json.dumps(h).encode() + b'\n' + r.tobytes()); print('%-18s tail %.2f of its height, %d joints' % (name, T / H, k))
if __name__ == '__main__':
    for n in sys.argv[1:] or sorted(os.path.basename(q)[:-5] for q in glob.glob(os.path.join(DIR, '*.skin'))):
        try: tail(n)
        except Exception as e: print(n, 'FAILED', repr(e))
