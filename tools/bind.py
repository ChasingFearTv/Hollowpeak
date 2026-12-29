"""Gives a creature from art/models (cut out by split.py) the bones of the game: weights spread over its skin, then moved into the rest pose.
   python -I tools/bind.py Gruk Ogre ...    reads sources/tripo/cut/<Name>.glb, writes art/models/<Name>.glb and <Name>.skin (measures, bones and weights)
Joints were read off the front and side view: x to the creature's left, y from the ground, z ahead, in parts of its height."""
import sys, os, json, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); os.environ['NUMBA_CACHE_DIR'] = os.path.join(os.path.dirname(os.path.abspath(__file__)), '__pycache__', 'bind'); import split
from numba import njit
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# H height in metres; joints: shoulder elbow wrist tip, hip knee ankle toe, neck; r: half width and depth of the trunk, then thickness of arm, forearm and hand, thigh, shin and foot
B = {
 'Basalt Mason': dict(H=2.134, arm=[(.165, .80, -.03), (.265, .66, -.04), (.305, .53, .01), (.325, .40, .05)], leg=[(.085, .50, 0), (.150, .26, 0), (.175, .09, -.07), (.20, .02, .08)], neck=(0, .86, -.03), r=(.17, .13, .075, .06, .065, .10, .065, .08), stump=0xa04a52, more=[('hips', (0, 0.54, -0.08), (0.12, 0.36, -0.2), 0.09), ('hips', (0.12, 0.36, -0.2), (0.27, 0.2, -0.18), 0.08), ('hips', (0.27, 0.2, -0.18), (0.45, 0.13, -0.06), 0.06), ('hips', (0.45, 0.13, -0.06), (0.56, 0.09, 0.05), 0.04)]),
 'Glowcap Tender': dict(H=2.134, arm=[(.125, .815, -.04), (.20, .655, -.05), (.255, .535, 0), (.285, .40, .02)], leg=[(.07, .50, 0), (.12, .25, .02), (.15, .08, 0), (.19, .02, .11)], neck=(0, .875, -.01), r=(.12, .10, .052, .044, .05, .08, .05, .07), stump=0xa04a52, more=[('hips', (0, 0.55, -0.1), (0.08, 0.38, -0.2), 0.09), ('hips', (0.08, 0.38, -0.2), (0.2, 0.22, -0.29), 0.08), ('hips', (0.2, 0.22, -0.29), (0.35, 0.15, -0.34), 0.06), ('hips', (0.35, 0.15, -0.34), (0.47, 0.08, -0.34), 0.04)]),
 'Cistern Keeper': dict(H=2.134, arm=[(.135, .80, -.04), (.215, .67, -.04), (.265, .565, 0), (.30, .42, .04)], leg=[(.07, .50, 0), (.115, .25, .01), (.135, .08, 0), (.18, .02, .13)], neck=(0, .87, -.01), r=(.13, .11, .055, .048, .05, .08, .055, .07), stump=0xa04a52, more=[('hips', (0, 0.53, -0.1), (0.06, 0.35, -0.16), 0.09), ('hips', (0.06, 0.35, -0.16), (0.14, 0.18, -0.22), 0.08), ('hips', (0.14, 0.18, -0.22), (0.3, 0.07, -0.32), 0.06), ('hips', (0.3, 0.07, -0.32), (0.48, 0.06, -0.5), 0.04)]),
 'Ember Potter': dict(H=2.134, arm=[(.155, .80, -.04), (.245, .66, -.05), (.285, .54, -.01), (.305, .41, .03)], leg=[(.08, .50, 0), (.13, .24, 0), (.145, .09, -.04), (.20, .02, .06)], neck=(0, .86, -.03), r=(.16, .12, .068, .055, .058, .10, .062, .08), stump=0xa04a52, more=[('hips', (0, 0.55, -0.1), (0.08, 0.35, -0.17), 0.09), ('hips', (0.08, 0.35, -0.17), (0.18, 0.17, -0.24), 0.08), ('hips', (0.18, 0.17, -0.24), (0.35, 0.09, -0.36), 0.06), ('hips', (0.35, 0.09, -0.36), (0.5, 0.12, -0.52), 0.04)]),
 'Echo Elder': dict(H=2.134, arm=[(.13, .82, -.04), (.21, .67, -.04), (.26, .55, 0), (.28, .42, .05)], leg=[(.07, .50, 0), (.12, .24, .02), (.14, .08, -.02), (.17, .02, .12)], neck=(0, .875, -.02), r=(.13, .11, .055, .048, .05, .08, .055, .07), stump=0xa04a52, more=[('hips', (0, 0.55, -0.1), (0.1, 0.4, -0.22), 0.09), ('hips', (0.1, 0.4, -0.22), (0.25, 0.22, -0.24), 0.08), ('hips', (0.25, 0.22, -0.24), (0.4, 0.13, -0.15), 0.06), ('hips', (0.4, 0.13, -0.15), (0.57, 0.07, -0.02), 0.04)]),
 'Gruk': dict(H=1.30, arm=[(.215, .70, -.09), (.34, .56, -.07), (.42, .42, 0), (.42, .20, .07)], leg=[(.15, .36, -.05), (.18, .24, -.03), (.18, .10, -.06), (.25, .02, .16)], neck=(0, .74, -.03), r=(.19, .17, .09, .09, .11, .11, .09, .11), stump=0x8a3a54),
 'Ogre': dict(H=2.25, arm=[(.25, .71, -.08), (.37, .54, -.06), (.41, .36, 0), (.42, .20, .04)], leg=[(.15, .36, -.04), (.18, .22, -.03), (.19, .09, -.06), (.24, .02, .12)], neck=(0, .76, -.03), r=(.24, .22, .10, .10, .09, .13, .11, .11), stump=0xb0484a),
 'Troll': dict(H=2.25, arm=[(.14, .78, -.12), (.24, .61, -.13), (.32, .41, -.03), (.30, .15, .02)], leg=[(.09, .53, -.14), (.11, .35, -.09), (.115, .10, -.16), (.16, .01, .08)], neck=(0, .84, -.06), r=(.11, .12, .06, .055, .09, .07, .06, .10), stump=0x4a7a5a),
 'Minotaur': dict(H=2.35, arm=[(.19, .68, -.05), (.30, .54, -.03), (.38, .40, .02), (.37, .27, .07)], leg=[(.12, .42, -.04), (.17, .24, .02), (.18, .10, -.08), (.22, .02, .0)], neck=(0, .74, -.02), r=(.16, .15, .09, .085, .085, .10, .08, .09), stump=0xa04040),
 'Golem': dict(H=2.55, arm=[(.27, .74, -.05), (.33, .59, -.03), (.42, .39, .02), (.43, .18, .03)], leg=[(.14, .45, .02), (.17, .27, .03), (.18, .11, .02), (.24, .03, .16)], neck=(0, .84, -.01), r=(.20, .20, .11, .11, .11, .10, .11, .12), stump=0x6fe8d8, rigid=True, glow='teal'),
 'Wraith': dict(H=2.05, arm=[(.12, .755, 0), (.205, .69, .01), (.27, .645, .03), (.34, .55, .09)], leg=[(.05, .42, 0), (.05, .25, 0), (.05, .10, 0), (.05, .03, .06)], neck=(0, .80, 0), r=(.12, .10, .055, .05, .05, 0, 0, 0), stump=0x203040, glow='white'),
 'Boneling': dict(H=1.63, arm=[(.13, .775, -.03), (.19, .61, -.05), (.26, .475, 0), (.29, .35, .03)], leg=[(.075, .47, -.03), (.10, .29, 0), (.12, .085, -.015), (.18, .01, .10)], neck=(0, .80, -.03), r=(.09, .08, .05, .045, .05, .055, .05, .06), stump=0x9a8a70, like=dict(leg=.84, torso=.46, shoulder=.165, arm=.54, neck=.09, head=.24, hipW=.085, foot=.15)),
 'Root Colossus': dict(H=3.0, arm=[(.22, .76, 0), (.32, .59, 0), (.41, .45, 0), (.40, .27, .02)], leg=[(.12, .43, 0), (.17, .25, 0), (.20, .08, -.02), (.22, .03, .13)], neck=(0, .86, 0), r=(.22, .17, .11, .10, .11, .12, .12, .14), stump=0x6a4a2c, glow='gold'),
 'Tollkeeper': dict(H=2.2, arm=[(.13, .73, -.03), (.205, .60, -.05), (.255, .51, -.01), (.28, .40, .02)], leg=[(.08, .50, 0), (.11, .32, .01), (.13, .09, -.05), (.17, .02, .08)], neck=(0, .79, 0), r=(.13, .11, .06, .055, .055, .08, .065, .08), stump=0x2a2420, glow='gold'),
 'Vesper Lich': dict(H=2.45, arm=[(.11, .69, -.04), (.19, .58, -.02), (.235, .515, .05), (.285, .45, .11)], leg=[(.06, .45, -.02), (.08, .28, 0), (.09, .07, -.03), (.11, .02, .10)], neck=(0, .73, 0), r=(.11, .10, .06, .055, .045, .07, .07, .07), stump=0x3a2a48, glow='gold'),
 'Briar Hag': dict(H=1.95, arm=[(.15, .74, .04), (.24, .60, .05), (.25, .50, .16), (.29, .38, .23)], leg=[(.09, .42, 0), (.11, .25, .02), (.12, .08, .03), (.13, .02, .15)], neck=(0, .79, .12), r=(.15, .15, .06, .05, .07, .08, .06, .08), stump=0x4a3a28),
 'Pale Sexton': dict(H=1.95, arm=[(.10, .77, 0), (.17, .65, .02), (.24, .55, .05), (.31, .43, .08)], leg=[(.06, .47, 0), (.08, .27, 0), (.10, .08, -.01), (.12, .02, .07)], neck=(0, .82, .02), r=(.10, .08, .05, .045, .05, .06, .05, .055), stump=0xb8a888),
 'Gutterkin': dict(H=1.25, arm=[(.15, .74, 0), (.22, .60, .01), (.30, .50, .06), (.34, .38, .11)], leg=[(.10, .38, .03), (.14, .22, .06), (.17, .10, 0), (.21, .02, .12)], neck=(0, .80, .05), r=(.15, .13, .07, .06, .06, .08, .06, .08), stump=0x9a4040),
 'Wax Pilgrim': dict(H=1.90, arm=[(.11, .74, 0), (.20, .60, 0), (.29, .49, .04), (.33, .38, .07)], leg=[(.07, .45, 0), (.10, .25, .01), (.12, .08, 0), (.14, .02, .08)], neck=(0, .80, .02), r=(.11, .12, .06, .06, .06, .07, .07, .08), stump=0xe8c878, glow='gold'),
 'Belfry Drake': dict(H=2.1, arm=[(.10, .66, .14), (.20, .55, .16), (.24, .44, .20), (.28, .32, .26)], leg=[(.08, .46, .14), (.12, .30, .22), (.15, .10, .12), (.18, .03, .24)], neck=(0, .72, .20), r=(.11, .12, .06, .05, .06, .08, .06, .08), headx=.17, stump=0x7a3030,
   more=[('hips', (0, .42, .08), (-.06, .24, -.14), .10), ('hips', (-.06, .24, -.14), (-.18, .16, -.32), .09)], wing=[('A', (.06, .66, .10), (.21, .66, .08), .04), ('B', (.21, .66, .08), (.22, .93, .10), .045), ('C', (.22, .93, .10), (.42, .15, -.03), .07), ('C', (.22, .93, .10), (.47, .60, .0), .07), ('C', (.22, .93, .10), (.32, .52, .0), .07), ('B', (.21, .66, .08), (.26, .60, .06), .05)], at=(.13, 1.386, -.08, 2.4), up=(0, 0, 1)),
 'Saltbound': dict(H=1.95, arm=[(.13, .79, -.08), (.22, .65, -.08), (.30, .52, -.02), (.32, .38, .02)], leg=[(.09, .48, -.05), (.13, .27, -.05), (.17, .08, -.06), (.19, .02, .04)], neck=(.03, .85, -.06), r=(.14, .12, .07, .06, .06, .08, .07, .08), stump=0x5a7068),
}
PERCH = {}; STUB = None
def strain(name, x, p, f, w, H):
    # skin that the rest pose pulls apart: triangles with an edge three times as long as before and longer than a sixteenth of the body
    l = lambda P: np.stack([np.linalg.norm(P[w[f[:, i]]] - P[w[f[:, j]]], axis=1) for i, j in ((0, 1), (1, 2), (2, 0))], 1); a, b = l(x), l(p); bad = ((a > 3 * b) & (a > H / 16)).any(1)
    if bad.any(): c = p[w[f[bad]]].mean(1) / H; print('  STRAIN %s %d of %d, around' % (name, bad.sum(), len(f)), np.round(np.median(c, 0), 2), np.round(c.min(0), 2), np.round(c.max(0), 2))
    return f[~bad] if bad.sum() < len(f) * .015 else f # hands that rested on the belly come free
def crumbs(before, f, w, n):
    # little pieces that came loose when wings were spread
    def size(F): e = np.concatenate([w[F[:, [0, 1]]], w[F[:, [1, 2]]]]); g = split.groups(n, e)[w[F[:, 0]]]; u, k, c = np.unique(g, return_inverse=True, return_counts=True); return c[k]
    a = {tuple(q): s for q, s in zip(before, size(before))}; s = size(f); keep = np.array([k >= 150 or a[tuple(q)] == k for q, k in zip(f, s)]); print('  crumbs', int((~keep).sum())); return f[keep]
def perch(W, last):
    # how a wing turns back from spread to the way the statue holds it
    L = last.T @ W; w = np.sqrt(max(1e-9, 1 + np.trace(L))) / 2; return [round(float(x), 4) for x in ((L[2, 1] - L[1, 2]) / (4 * w), (L[0, 2] - L[2, 0]) / (4 * w), (L[1, 0] - L[0, 1]) / (4 * w), w)]
def seg(p, a, b): d = b - a; t = ((p - a) @ d) / (d @ d); return np.linalg.norm(p - a - np.clip(t, 0, 1)[:, None] * d, axis=1), t
def turn(a, b): a = a / np.linalg.norm(a); b = b / np.linalg.norm(b); v = np.cross(a, b); K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3) + K + K @ K / (1 + a @ b)
@njit(cache=True)
def spread(W, fixed, e, rounds):
    n, k = W.shape; deg = np.zeros(n)
    for a, b in e: deg[a] += 1; deg[b] += 1
    X = W.copy()
    for r in range(rounds):
        X[:] = 0
        for i in range(len(e)):
            a, b = e[i]
            for c in range(k): X[a, c] += W[b, c]; X[b, c] += W[a, c]
        for i in range(n):
            if not fixed[i] and deg[i] > 0:
                for c in range(k): W[i, c] = W[i, c] * -.3 + 1.3 * X[i, c] / deg[i] if r > 40 else X[i, c] / deg[i]
    return W
def near(p, q): # for each p the nearest q
    o = np.empty(len(p), int)
    for i in range(0, len(p), 512): o[i:i+512] = ((p[i:i+512, None] - q[None]) ** 2).sum(2).argmin(1)
    return o
def weights(p, f, bones, label, seed, w):
    """w: corner -> place. Seeds keep their bone, everything between them blends."""
    n = w.max() + 1; e = np.unique(np.sort(np.concatenate([w[f[:, [0, 1]]], w[f[:, [1, 2]]], w[f[:, [2, 0]]]]), 1), axis=0); e = e[e[:, 0] != e[:, 1]]; W = np.zeros((n, bones)); W[np.arange(n)[seed], label[seed]] = 1; g = split.groups(n, e); has = np.zeros(n, bool); has[g[seed]] = True; lone = ~has[g]
    if (~seed & ~lone).any(): # a good start: the nearest seed
        i = np.where(~seed & ~lone)[0]; s = np.where(seed)[0]; W[i, label[s[near(p[i], p[s])]]] = 1
    W = spread(W, seed | lone, e, 500); W = np.clip(W, 0, 1)
    if lone.any(): # loose pieces go with what they lie on
        s = np.where(~lone)[0]
        for c in np.unique(g[lone]): i = np.where(g == c)[0]; q = s[near(p[i], p[s])]; W[i] = W[q].mean(0)
    return W / (W.sum(1)[:, None] + 1e-12)

def biped(name):
    PERCH.clear()
    c = B[name]; v, n, u, f, pics, m = split.read(os.path.join(ROOT, 'sources', 'tripo', 'cut', name + '.glb')); v = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1); n = np.stack([n[:, 2], n[:, 1], -n[:, 0]], 1); lo = v[:, 1].min(); h = np.ptp(v[:, 1]); v = (v - (0, lo, 0)) / h; H = c['H']
    names = ['hips', 'spine', 'chest', 'head'] + [b + s for s in 'LR' for b in ('arm', 'fore', 'hand', 'leg', 'shin', 'foot')] + ['foreHalfL', 'foreFullL', 'foreHalfR', 'foreFullR'] + (['wing' + b + s for s in 'LR' for b in 'ABC'] if 'wing' in c else []); I = {b: i for i, b in enumerate(names)}
    A = np.array(c['arm'], float); L = np.array(c['leg'], float); N = np.array(c['neck'], float); rx, rz, ra, rf, rh, rt, rs, rfo = c['r']; q = c.get('like') or dict(leg=L[0, 1] * H, torso=(A[0, 1] - L[0, 1]) * H, shoulder=A[0, 0] * H, arm=(np.linalg.norm(A[1] - A[0]) + np.linalg.norm(A[2] - A[1])) * H, neck=max(.02, (N[1] - A[0, 1]) * H), head=(1 - N[1]) * H, hipW=L[0, 0] * H, foot=(L[3, 2] - L[2, 2]) * H)
    q = dict(q); q['knee'], q['ankle'], q['hand'] = (.535, .085, .96) if 'like' in c else (L[1, 1] / L[0, 1], L[2, 1] * H, np.linalg.norm(A[3] - A[2]) * H / .185)
    # which bone each place belongs to
    w = split.weld(v, 1e-5); p = np.zeros((w.max() + 1, 3)); p[w] = v; line = lambda y: np.interp(y, [L[0, 1], A[0, 1]], [L[0, 2], A[0, 2]])
    D = np.full((len(p), len(names)), 9.); T = np.zeros_like(D); y = p[:, 1]; tr = np.hypot(p[:, 0] / rx, (p[:, 2] - line(y)) / rz); mid = L[0, 1] + (A[0, 1] - L[0, 1]) * .56; low = L[0, 1] + (A[0, 1] - L[0, 1]) * .22
    out = lambda a, b: np.maximum(0, np.maximum(a - y, y - b)) / rx
    D[:, 0] = np.maximum(tr, 0) + out(L[0, 1] - .03, low); D[:, 1] = tr + out(low, mid); D[:, 2] = tr + out(mid, N[1]); hd = np.array([0, (1 + N[1]) / 2, N[2] + .03]); D[:, 3] = np.where(y > N[1] - .015, .55, 3 + (N[1] - y) * 20)
    if c.get('chin'): D[:, 3] = np.where((y > c['chin'][0]) & (p[:, 2] > c['chin'][1]) & (abs(p[:, 0]) < c['chin'][2]), .3, D[:, 3])
    for s, k in ((1, 'L'), (-1, 'R')):
        S = np.array([s, 1, 1])
        for b, a, z, r in (('arm', A[0], A[1], ra), ('fore', A[1], A[2], rf), ('hand', A[2], A[3], rh), ('leg', L[0], L[1], rt), ('shin', L[1], L[2], rs), ('foot', L[2], L[3], rfo)):
            if r: d, t = seg(p, a * S, z * S); D[:, I[b + k]] = d / r; T[:, I[b + k]] = t
    if rt == 0: D[:, 0] = np.where(y < low, .5, D[:, 0])
    if 'headx' in c: D[:, 3] += 9 * (abs(p[:, 0]) > c['headx'])
    firm = np.zeros(len(p), bool)
    for b, a, z, r in c.get('more', []): d, _ = seg(p, np.array(a), np.array(z)); D[:, I[b]] = np.minimum(D[:, I[b]], d / r * .8); firm |= (d < r) & (p[:, 2] < L[0, 2] - .12)
    for s, k in ((1, 'L'), (-1, 'R')):
        for b, a, z, r in c.get('wing', []): d, _ = seg(p, np.array(a) * (s, 1, 1), np.array(z) * (s, 1, 1)); i = I['wing' + b + k]; D[:, i] = np.minimum(D[:, i], d / r + 9 * (p[:, 0] * s < 0)) if 'stub' not in c else np.where((b == 'A') & (np.bincount(w, STUB == s, len(p)) > 0), .01, 99)
    lab = D.argmin(1); o = np.sort(D, 1); t = T[np.arange(len(p)), lab]; limb = np.isin(lab, [I[b + k] for k in 'LR' for b in ('arm', 'fore', 'leg', 'shin')]); end = np.isin(lab, [I[b + k] for k in 'LR' for b in ('hand', 'foot')]); c0 = {0: (L[0, 1] + .01, low - .02), 1: (low + .03, mid - .03), 2: (mid + .04, A[0, 1]), 3: (N[1] + .035, 9)}
    seed = np.where(limb, (t > .28) & (t < .80), np.where(end, t > .22, False)); trunk = lab < 4
    for b, (a, z) in c0.items(): seed |= (lab == b) & (y > a) & (y < z)
    if 'wing' in c: seed |= (lab >= I['wingAL']) & (o[:, 1] / (o[:, 0] + .05) > 1.4)
    if 'stub' in c: seed |= lab >= I['wingAL']
    seed &= (o[:, 0] < 1.45) | (lab == 3) | ((rt == 0) & (lab == 0)); seed &= (o[:, 1] / (o[:, 0] + .05) > 1.12) | trunk
    if c.get('rigid'): # stones: each stays whole and goes with the bone most of it belongs to
        e = np.concatenate([w[f[:, [0, 1]]], w[f[:, [1, 2]]]]); g = split.groups(len(p), e); W = np.zeros((len(p), len(names))); ids = np.unique(g); print('  loose pieces', len(ids))
    seed |= firm & (lab == 0); W = weights(p, f, len(names), lab, seed, w)
    if os.environ.get('HANDS'):
        for s, k in ((1, 'L'), (-1, 'R')):
            mm = np.linalg.norm(p - A[3] * (s, 1, 1), axis=1) < .07; print('  hand', k, mm.sum(), 'places', {names[i]: (int((lab[mm] == i).sum()), int((seed[mm] & (lab[mm] == i)).sum()), round(float(W[mm, i].mean()), 2)) for i in np.unique(lab[mm])}, 'middle', np.round(p[mm].mean(0) - A[3] * (s, 1, 1), 3), 'faces', int(mm[w[f]].all(1).sum()))
    if c.get('rigid'): W = W ** 5; W /= W.sum(1)[:, None]
    # the forearm turns with the hand little by little
    for s, k in ((1, 'L'), (-1, 'R')):
        _, t = seg(p, A[1] * (s, 1, 1), A[2] * (s, 1, 1)); F = W[:, I['fore' + k]].copy(); t = np.clip(t, 0, 1) * 2; W[:, I['fore' + k]] = F * np.clip(1 - t, 0, 1); W[:, I['foreHalf' + k]] = F * (1 - abs(t - 1)).clip(0); W[:, I['foreFull' + k]] = F * np.clip(t - 1, 0, 1)
    top = np.argsort(-W, 1)[:, :4]; W4 = np.take_along_axis(W, top, 1); W4[W4 < .02] = 0; W4 /= W4.sum(1)[:, None]
    # into the rest pose
    leg, to, sh, arm = q['leg'], q['torso'], q['shoulder'], q['arm']; SY = leg + to; P = np.zeros((len(names), len(p), 3)); R = np.zeros((len(names), 3, 3)); ky = lambda y: np.interp(y, [0, L[0, 1], A[0, 1], 1], [leg - L[0, 1] * H, leg, SY, SY + (1 - A[0, 1]) * H]) if 'like' in c else y * H
    P[:4] = np.stack([p[:, 0] * H, ky(y) + np.where(y < L[0, 1], (y - 0) * H if 'like' in c else 0, 0), (p[:, 2] - line(y)) * H], 1); R[:4] = np.eye(3)
    if 'like' in c: P[:4, :, 1] = np.where(y < L[0, 1], leg + (y - L[0, 1]) * H, ky(y))
    dst = {}
    for s, k in ((1, 'L'), (-1, 'R')):
        S = np.array([s, 1, 1]); d = np.array([s * .5, -.866025, 0]); a0 = np.array([s * sh, SY, 0]); pts = [a0, a0 + d * arm / 2, a0 + d * arm, a0 + d * (arm + .1)]; src = [x * S for x in A]; lg = [np.array([s * q['hipW'], leg, 0]), np.array([s * (q['hipW'] + .01), leg * q['knee'], .012]), np.array([s * (q['hipW'] + .015), q['ankle'], -.02])]; ls = [x * S for x in L]
        def bone(b, a, z, a2, z2):
            r = turn(z - a, z2 - a2); d = (z2 - a2) / np.linalg.norm(z2 - a2); k = np.linalg.norm(z2 - a2) / (np.linalg.norm(z - a) * H); M = (np.eye(3) + (k - 1) * np.outer(d, d)) @ r * H; P[I[b]] = a2 + (p - a) @ M.T; R[I[b]] = r
        bone('arm' + k, src[0], src[1], pts[0], pts[1]); bone('fore' + k, src[1], src[2], pts[1], pts[2]); bone('leg' + k, ls[0], ls[1], lg[0], lg[1]); bone('shin' + k, ls[1], ls[2], lg[1], lg[2])
        for b in ('foreHalf', 'foreFull'): P[I[b + k]] = P[I['fore' + k]]; R[I[b + k]] = R[I['fore' + k]]
        r = R[I['fore' + k]]; P[I['hand' + k]] = pts[2] + (p - src[2]) @ r.T * H; R[I['hand' + k]] = r; P[I['foot' + k]] = lg[2] + (p - ls[2]) * H; R[I['foot' + k]] = np.eye(3); dst[k] = (pts, lg)
        if 'wing' in c:
            X0, Y0, Z0, sp = c.get('at', (0, 0, 0, 1)); at = lambda a, b, z: np.array([s * (X0 + a * sp), Y0 + b * sp, Z0 + z * sp]); T2 = {'A': (at(0, 0, 0), at(.24, .10, -.08)), 'B': (at(.24, .10, -.08), at(.52, .12, .06)), 'C': (at(.52, .12, .06), at(1, 0, -.20))}; done = set(); last = np.eye(3)
            for b, a, z, _ in c['wing']:
                if b in done: continue
                done.add(b); a, z = np.array(a) * S, np.array(z) * S
                if 'stub' in c: # little wings stay as they are and only beat
                    i = I['wing' + b + k]; P[i] = P[I['chest']]; R[i] = np.eye(3); g = lambda q: np.array([q[0] * H, ky(q[1]), (q[2] - line(q[1])) * H]); dst['w' + b + k] = (g(a), g(z)); PERCH['perch' + b] = [0, 0, 0, 1]; continue
                a2, z2 = T2[b]; M = frame(z2 - a2, np.array([0, -1., 0])) @ frame(z - a, np.array(c['up'], float) * S).T; d = (z2 - a2) / np.linalg.norm(z2 - a2); kk = np.linalg.norm(z2 - a2) / (np.linalg.norm(z - a) * H); i = I['wing' + b + k]; P[i] = a2 + (p - a) @ ((np.eye(3) + (kk - 1) * np.outer(d, d)) @ M).T * H; R[i] = M; dst['w' + b + k] = (a2, z2)
                if s > 0: PERCH['perch' + b] = perch(M.T, last); print('  perch', PERCH['perch' + b]); last = M.T
    x = sum(P[top[:, j], np.arange(len(p))] * W4[:, j, None] for j in range(4)); f = f if 'wing' in c and 'stub' not in c else strain(name, x, p * H, f, w, H); X = x[w]; NN = sum(np.einsum('nij,nj->ni', R[top[w][:, j]], n) * W4[w][:, j, None] for j in range(4)); NN /= np.linalg.norm(NN, axis=1)[:, None] + 1e-9
    part = np.zeros(len(names), int)
    for i, bs in enumerate((('head',), ('armL',), ('foreL', 'handL', 'foreHalfL', 'foreFullL'), ('armR',), ('foreR', 'handR', 'foreHalfR', 'foreFullR'), ('legL',), ('shinL', 'footL'), ('legR',), ('shinR', 'footR')) + ((('wingAL', 'wingBL', 'wingCL'), ('wingAR', 'wingBR', 'wingCR')) if 'wing' in c else ())):
        for b in bs: part[I[b]] = i + 1
    cuts = [('head', 0, 'chest', np.array([0, SY + q['neck'], 0]), np.array([0., 1, 0]))]
    for k in 'LR': (pa, lg) = dst[k]; n0 = len(cuts); cuts += [('arm' + k, 0, 'chest', pa[0], pa[1] - pa[0]), ('fore' + k, 2 if k == 'L' else 4, 'arm' + k, pa[1], pa[2] - pa[1])]
    for k in 'LR': (pa, lg) = dst[k]; cuts += [('leg' + k, 0, 'hips', lg[0], lg[1] - lg[0]), ('shin' + k, 6 if k == 'L' else 8, 'leg' + k, lg[1], lg[2] - lg[1])]
    if 'wing' in c: cuts += [('wingA' + k, 0, 'chest', dst['wA' + k][0], dst['wA' + k][1] - dst['wA' + k][0]) for k in 'LR']; ln = lambda P: np.max([np.linalg.norm(P[w[f[:, i]]] - P[w[f[:, j]]], axis=1) for i, j in ((0, 1), (1, 2), (2, 0))], 0); f = crumbs(f, f[(ln(x) < 4 * ln(p) * H) | (ln(x) < .12)], w, len(p)) if 'stub' not in c else f
    wj = {} if 'wing' not in c else dict({'wing%s%s' % (b, k): [round(float(x), 4) for x in (*dst['w' + b + k][0], *dst['w' + b + k][1])] for b in 'ABC' for k in 'LR'}, **{b: v + [0, 0] for b, v in PERCH.items()})
    finish(name, X, NN, u, f, w, top, W4, part, cuts, I, H, pics, m, c, names, dict(size=q, joints=wj) if wj else dict(size=q))

def finish(name, X, NN, u, f, w, top, W4, part, cuts, I, H, pics, m, c, names, more):
    """Divides the skin into the parts that can come off and closes them where they do. cuts: bone, part and bone it hangs on, place, direction."""
    P = len(cuts) + 1; M = np.zeros((w.max() + 1, P)); np.add.at(M, (np.arange(len(M))[:, None], part[top]), W4); fp = M[w[f]].sum(1).argmax(1); key = f * 32 + fp[:, None]; ids, inv = np.unique(key, return_inverse=True); f2 = inv.reshape(-1, 3); at = ids // 32
    out = [X[at], NN[at], u[at], top[w][at], W4[w][at], ids % 32, np.zeros(len(at), int)]
    for i, (b, hang, hb, o0, d) in enumerate(cuts):
        d = d / np.linalg.norm(d); own = out[5] == i + 1; z = (out[0] - o0) @ d; rad = np.linalg.norm(out[0] - o0 - z[:, None] * d, axis=1); ok = own & (abs(z) < .05 * H)
        if ok.sum() < 8: continue
        r = np.percentile(rad[ok], 45); a = np.cross(d, (0, 0, 1.)) if abs(d[2]) < .9 else np.cross(d, (0, 1., 0)); a /= np.linalg.norm(a); e = np.cross(d, a); K = 14; ring = [o0 + r * (np.cos(t) * a + np.sin(t) * e) for t in np.arange(K) * 2 * np.pi / K]
        for side, pt in ((1, hang), (-1, i + 1)):
            m0 = len(out[0]); vs = np.array([o0 + side * d * r * .28] + ring); ns = np.array([side * d] + [side * d * .8 + (x - o0) / r * .6 for x in ring]); ns /= np.linalg.norm(ns, axis=1)[:, None]; bi = I[b] if side < 0 else I[hb]; z = len(vs); out[0] = np.vstack([out[0], vs]); out[1] = np.vstack([out[1], ns]); out[2] = np.vstack([out[2], np.full((z, 2), 1 - 3 / pics['base'].size[0])]); out[3] = np.vstack([out[3], np.tile([bi, 0, 0, 0], (z, 1))]); out[4] = np.vstack([out[4], np.tile([1., 0, 0, 0], (z, 1))]); out[5] = np.r_[out[5], np.full(z, pt)]; out[6] = np.r_[out[6], np.full(z, i + 1)]
            tri = np.array([[0, 1 + j, 1 + (j + 1) % K] if side > 0 else [0, 1 + (j + 1) % K, 1 + j] for j in range(K)]); s = np.cross(vs[tri[0, 1]] - vs[0], vs[tri[0, 2]] - vs[0]) @ d * side; f2 = np.vstack([f2, m0 + (tri if s > 0 else tri[:, ::-1])])
    save(name, out, f2, pics, m, c, names, more)

# four legs. Everything as (z, y) from the side; x: how far out the front and hind legs stand at the top and at the foot; body: half width, half height, height of its middle; back: height of the spine
Q4 = {
 'Mire Toad': dict(H=1.05, back=.62, hips=-.28, chest=.14, neck=(.26, .66), head=(.36, .74), nose=(.52, .72), fore=[(.20, .48), (.26, .32), (.32, .12), (.48, .06)], hind=[(-.30, .48), (-.14, .44), (-.18, .26), (.02, .20)], tail=[(-.46, .50), (-.50, .44), (-.54, .38)], x=(.28, .34, .30, .38), body=(.34, .34, .60), legs=(.15, .11, .12), nk=.28, hd=.28, tl=.05),
 'Glass Basilisk': dict(H=1.35, back=.45, hips=.0, chest=.32, neck=(.50, .48), head=(.64, .52), nose=(.95, .44), fore=[(.44, .38), (.42, .22), (.46, .08), (.60, .03)], hind=[(.0, .36), (.06, .22), (.0, .08), (.10, .03)], tail=[(-.14, .36), (-.50, .26), (-.95, .22)], x=(.20, .30, .22, .32), body=(.26, .26, .64), legs=(.13, .10, .10), nk=.22, hd=.20, tl=.20),
 'Wolf': dict(H=1.0, back=.66, hips=-.30, chest=.30, neck=(.36, .70), head=(.55, .80), nose=(.74, .70), fore=[(.24, .52), (.24, .30), (.27, .09), (.38, .03)], hind=[(-.28, .55), (-.41, .27), (-.38, .10), (-.28, .05)], tail=[(-.40, .66), (-.58, .42), (-.70, .18)], x=(.12, .16, .10, .20), body=(.20, .18, .60), legs=(.09, .065, .07), nk=.17, hd=.17, tl=.10),
 'Bear': dict(H=1.2, back=.68, hips=-.50, chest=.32, neck=(.40, .72), head=(.57, .72), nose=(.88, .64), fore=[(.28, .52), (.31, .28), (.37, .09), (.53, .04)], hind=[(-.50, .52), (-.60, .24), (-.58, .09), (-.38, .04)], tail=[(-.72, .74), (-.82, .62), (-.88, .42)], x=(.20, .23, .19, .23), body=(.30, .28, .62), legs=(.16, .13, .11), nk=.25, hd=.22, tl=.12),
 'Boar': dict(H=.84, back=.60, hips=-.40, chest=.16, neck=(.24, .62), head=(.38, .62), nose=(.78, .50), fore=[(.10, .44), (.12, .24), (.15, .07), (.24, .02)], hind=[(-.42, .46), (-.56, .24), (-.52, .07), (-.45, .02)], tail=[(-.62, .60), (-.71, .45), (-.78, .25)], x=(.16, .20, .16, .19), body=(.25, .28, .60), legs=(.11, .07, .06), nk=.25, hd=.20, tl=.05),
 'Mountain Cat': dict(H=1.0, back=.68, hips=-.22, chest=.42, neck=(.52, .74), head=(.67, .85), nose=(.91, .76), fore=[(.42, .50), (.42, .28), (.47, .09), (.61, .03)], hind=[(-.22, .54), (-.36, .24), (-.31, .08), (-.18, .03)], tail=[(-.38, .68), (-.55, .28), (-.80, .12)], x=(.11, .11, .13, .22), body=(.18, .19, .62), legs=(.10, .07, .07), nk=.14, hd=.14, tl=.08),
 'Cow': dict(H=1.42, back=.76, hips=-.45, chest=.16, neck=(.28, .75), head=(.45, .85), nose=(.70, .70), fore=[(.17, .48), (.18, .27), (.19, .09), (.26, .03)], hind=[(-.42, .54), (-.50, .33), (-.48, .13), (-.40, .08)], tail=[(-.58, .90), (-.66, .58), (-.68, .28)], x=(.13, .15, .14, .16), body=(.28, .26, .64), legs=(.12, .07, .07), nk=.20, hd=.17, tl=.06, tag='hang'),
 'Sheep': dict(H=1.02, back=.68, hips=-.42, chest=.16, neck=(.28, .70), head=(.42, .82), nose=(.62, .70), fore=[(.16, .38), (.16, .24), (.17, .09), (.21, .03)], hind=[(-.46, .40), (-.49, .25), (-.49, .10), (-.42, .05)], tail=[(-.54, .78), (-.61, .58), (-.61, .35)], x=(.12, .13, .13, .17), body=(.29, .29, .58), legs=(.09, .06, .06), nk=.20, hd=.17, tl=.06),
 'Pig': dict(H=.80, back=.60, hips=-.42, chest=.14, neck=(.26, .58), head=(.38, .65), nose=(.70, .63), fore=[(.11, .38), (.14, .22), (.16, .08), (.21, .02)], hind=[(-.46, .40), (-.52, .25), (-.50, .08), (-.42, .02)], tail=[(-.58, .65), (-.64, .70), (-.69, .72)], x=(.15, .15, .15, .15), body=(.29, .29, .54), legs=(.11, .07, .06), nk=.25, hd=.21, tl=.06),
 'Horse': dict(H=1.72, back=.60, hips=-.28, chest=.20, neck=(.27, .62), head=(.43, .86), nose=(.58, .71), fore=[(.21, .42), (.20, .25), (.19, .10), (.26, .03)], hind=[(-.30, .46), (-.37, .25), (-.35, .10), (-.29, .03)], tail=[(-.42, .64), (-.53, .45), (-.58, .15)], x=(.11, .11, .10, .11), body=(.18, .17, .55), legs=(.10, .05, .05), nk=.13, hd=.12, tl=.07),
 'Deer': dict(H=1.52, back=.55, hips=-.32, chest=.10, neck=(.17, .56), head=(.28, .73), nose=(.44, .67), fore=[(.10, .40), (.12, .24), (.10, .08), (.16, .02)], hind=[(-.32, .42), (-.40, .24), (-.41, .08), (-.35, .02)], tail=[(-.42, .54), (-.45, .49), (-.46, .43)], x=(.07, .08, .09, .12), body=(.13, .13, .48), legs=(.09, .045, .045), nk=.12, hd=.10, tl=.05),
 'Donkey': dict(H=1.20, back=.62, hips=-.38, chest=.10, neck=(.20, .62), head=(.45, .79), nose=(.62, .56), fore=[(.11, .42), (.13, .25), (.12, .08), (.18, .02)], hind=[(-.38, .44), (-.45, .26), (-.42, .08), (-.36, .02)], tail=[(-.50, .62), (-.60, .42), (-.65, .20)], x=(.10, .11, .11, .12), body=(.17, .17, .53), legs=(.10, .055, .055), nk=.15, hd=.14, tl=.06),
 'Camel': dict(H=1.85, back=.68, hips=-.42, chest=.06, neck=(.20, .60), head=(.45, .90), nose=(.70, .87), fore=[(.07, .46), (.08, .28), (.08, .09), (.14, .02)], hind=[(-.42, .48), (-.52, .28), (-.49, .09), (-.43, .02)], tail=[(-.54, .66), (-.62, .50), (-.69, .34)], x=(.09, .12, .11, .14), body=(.18, .22, .66), legs=(.11, .06, .06), nk=.13, hd=.11, tl=.06),
 'Rabbit': dict(H=.42, back=.45, hips=-.32, chest=.12, neck=(.24, .48), head=(.32, .58), nose=(.56, .52), fore=[(.20, .32), (.18, .18), (.24, .07), (.32, .03)], hind=[(-.22, .30), (-.33, .12), (-.25, .05), (-.03, .03)], tail=[(-.50, .22), (-.57, .20), (-.62, .20)], x=(.12, .12, .20, .20), body=(.22, .24, .36), legs=(.11, .07, .06), nk=.18, hd=.17, tl=.08),
 'Crypt Hound': dict(H=1.30, back=.66, hips=-.22, chest=.22, neck=(.32, .68), head=(.46, .82), nose=(.70, .74), fore=[(.28, .46), (.30, .28), (.37, .10), (.46, .04)], hind=[(-.20, .48), (-.22, .28), (-.29, .13), (-.20, .03)], tail=[(-.28, .60), (-.48, .34), (-.68, .16)], x=(.12, .18, .10, .14), body=(.14, .14, .56), legs=(.09, .05, .06), nk=.12, hd=.13, tl=.07),
 'Rime Lynx': dict(H=1.40, back=.56, hips=-.32, chest=.20, neck=(.32, .62), head=(.45, .76), nose=(.62, .70), fore=[(.28, .40), (.34, .24), (.42, .09), (.55, .04)], hind=[(-.32, .42), (-.34, .24), (-.38, .10), (-.28, .03)], tail=[(-.42, .52), (-.54, .47), (-.60, .56)], x=(.15, .18, .12, .15), body=(.18, .16, .50), legs=(.10, .08, .09), nk=.19, hd=.17, tl=.07),
 'Barrow Boar': dict(H=1.85, back=.58, hips=-.45, chest=.16, neck=(.38, .56), head=(.50, .52), nose=(.80, .38), fore=[(.22, .36), (.28, .20), (.34, .08), (.44, .03)], hind=[(-.46, .38), (-.46, .22), (-.52, .09), (-.44, .03)], tail=[(-.62, .55), (-.72, .38), (-.80, .25)], x=(.20, .22, .17, .20), body=(.30, .32, .54), legs=(.12, .09, .09), nk=.26, hd=.22, tl=.08),
}
def quad(name):
    c = Q4[name]; v, n, u, f, pics, m = split.read(os.path.join(ROOT, 'sources', 'tripo', 'cut', name + '.glb')); v = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1); n = np.stack([n[:, 2], n[:, 1], -n[:, 0]], 1); h = np.ptp(v[:, 1]); H = c['H']
    v[:, 1] -= v[:, 1].min(); v[:, 0] -= (v[:, 0].min() + v[:, 0].max()) / 2 if c.get('mid', True) else 0; v[:, 2] -= (v[:, 2].min() + v[:, 2].max()) / 2; v /= h; mid = (c['hips'] + c['chest']) / 2; v[:, 2] -= mid; pt = lambda q, x=0.: np.array([x, q[1], q[0] - mid]); f0 = (c['chest'] - c['hips']) / 2; b = c['back']
    J = {'hips': (np.array([0, b, -f0]), np.array([0, b, -.02])), 'chest': (np.array([0, b, 0.]), np.array([0, b, f0])), 'neck': (pt(c['neck']), pt(c['head'])), 'head': (pt(c['head']), pt(c['nose'])), 'tailA': (pt(c['tail'][0]), pt(c['tail'][1])), 'tailB': (pt(c['tail'][1]), pt(c['tail'][2]))}
    for s, k in ((1, 'L'), (-1, 'R')):
        for b0, x0, x1 in (('fore', c['x'][0], c['x'][1]), ('hind', c['x'][2], c['x'][3])):
            l = [pt(q, s * x) for q, x in zip(c[b0], (x0, (x0 + x1) / 2, x1, x1))]
            for i, e in enumerate(('', 'lo', 'ft')): J[b0 + e + k] = (l[i], l[i + 1])
    names = list(J); I = {q: i for i, q in enumerate(names)}; w = split.weld(v, 1e-5); p = np.zeros((w.max() + 1, 3)); p[w] = v; D = np.full((len(p), len(names)), 9.); T = np.zeros_like(D); bx, by, bm = c['body']; y, z = p[:, 1], p[:, 2]
    body = np.hypot(p[:, 0] / bx, (y - bm) / by) + np.maximum(0, abs(z) - f0) / bx; D[:, 0] = body + 9 * (z > 0); D[:, 1] = body + 9 * (z <= 0); lr = c['legs']
    for q, (a, e) in J.items():
        if q in ('hips', 'chest'): continue
        r = c['nk'] if q == 'neck' else c['hd'] if q == 'head' else c['tl'] if q[:4] == 'tail' else lr[1 if 'lo' in q else 2 if 'ft' in q else 0]; d, t = seg(p, a, e); D[:, I[q]] = d / r; T[:, I[q]] = t
        if q[:4] in ('fore', 'hind'): D[:, I[q]] += 9 * (p[:, 0] * a[0] < 0) + (6 * np.maximum(0, y - a[1]) if q[4:] in ('L', 'R') else 0)
    lab = D.argmin(1); t = T[np.arange(len(p)), lab]; o = np.sort(D, 1); nm = np.array(names)[lab]; leg = np.char.startswith(nm, 'fore') | np.char.startswith(nm, 'hind'); ft = np.char.find(nm, 'ft') > 0; seed = np.where(leg, np.where(ft, t > .25, (t > .35) & (t < .82)), False); tl = np.char.startswith(nm, 'tail'); seed |= tl & (t > .25) & (t < .85) | (nm == 'tailB') & (t > .3) | (nm == 'head') & (t > .22) | (nm == 'neck') & (t > .35) & (t < .75)
    seed |= (lab == 0) & (z < -f0 * .35) & (y > c['hind'][0][1] - .02) | (lab == 1) & (z > f0 * .35) & (y > c['fore'][0][1] - .02); seed &= o[:, 0] < 1.5; seed &= (o[:, 1] / (o[:, 0] + .05) > 1.08) | (lab < 2) | (nm == 'head'); W = weights(p, f, len(names), lab, seed, w)
    top = np.argsort(-W, 1)[:, :4]; W4 = np.take_along_axis(W, top, 1); W4[W4 < .02] = 0; W4 /= W4.sum(1)[:, None]; order = ['neck'] + [q + k for k in 'LR' for q in ('fore', 'forelo', 'hind', 'hindlo')]; part = np.zeros(len(names), int)
    for i, q in enumerate(order): part[I[q]] = i + 1
    part[I['head']] = 1
    for k in 'LR':
        for q in ('fore', 'hind'): part[I[q + 'ft' + k]] = part[I[q + 'lo' + k]]
    cuts = [(q, part[I[q.replace('lo', '')]] if 'lo' in q else 0, q.replace('lo', '') if 'lo' in q else 'hips' if 'hind' in q else 'chest', J[q][0] * H, J[q][1] - J[q][0]) for q in order]; leg0 = c['hind'][0][1] * H
    finish(name, v * H, n, u, f, w, top, W4, part, cuts, I, H, pics, m, c, names, dict(size=dict(len=2 * f0 * H, leg=leg0, depth=b * H - leg0), joints={q: [round(float(x) * H, 4) for x in (*a, *e)] for q, (a, e) in J.items()}))

# anything else. S: pieces of the body as (bone, from, to, thickness); a bone name ending in * stands for the left one and is repeated on the right. J: joints of bones that differ from their first piece.
# to: where a piece lies in the rest pose, if not where the model has it, with the direction that stays on top before and after. hard: these bones move as stiff things
def frame(d, up): d = d / np.linalg.norm(d); s = np.cross(up, d); s /= np.linalg.norm(s); return np.stack([s, np.cross(d, s), d], 1)
def spider(n, body, belly, head, jaw, hips, knees, feet, rb, rl, H, size, **more):
    S = [('hips', *body, rb[0]), ('belly', *belly, rb[1]), ('head', *head, rb[2]), ('jaw*', *jaw, rb[3])]; C = [('belly', 0), ('head', 0)]
    for i in range(n): S += [('leg%d*' % i, hips[i], knees[i], rl[0]), ('low%d*' % i, knees[i], feet[i], rl[1])]; C.append(('leg%d*' % i, 0))
    return dict(H=H, S=S, cuts=C, size=size, tips=n, **more)
F = {
 'Weaver': spider(4, ((0, .56, -.02), (0, .56, .20)), ((0, .62, -.12), (0, .64, -.42)), ((0, .60, .26), (0, .58, .40)), ((.05, .50, .42), (.05, .38, .44)), [(.12, .52, .20), (.14, .52, .10), (.14, .52, .0), (.13, .52, -.06)], [(.25, .66, .33), (.42, .73, .17), (.50, .66, -.03), (.43, .74, -.28)], [(.33, .02, .68), (.61, .05, .45), (.71, .06, .14), (.76, .02, -.19)], (.17, .36, .16, .05), (.07, .055), 1.0, 'crawl', stump=0x9aa83a),
 'Skitter': spider(3, ((0, .62, .0), (0, .62, .24)), ((0, .62, -.10), (0, .60, -.60)), ((0, .62, .40), (0, .52, .54)), ((.10, .45, .52), (.10, .33, .64)), [(.12, .40, .24), (.12, .40, .12), (.13, .40, -.04)], [(.22, .50, .30), (.27, .51, .15), (.33, .51, -.13)], [(.31, .06, .46), (.50, .09, .18), (.50, .08, -.30)], (.28, .34, .22, .07), (.07, .07), .56, 'crawl', stump=0xd8b04a),
 'Mimic': dict(H=.98, size=None, stump=0x8a3a4a, hard=('hips', 'lid', 'foreL', 'foreR', 'hindL', 'hindR'), lid=(.55, -.52, 24), S=[('hips', (0, .35, -.38), (0, .35, .02), .45), ('lid', (0, .56, -.52), (0, .80, .0), .3), ('tongueA', (0, .55, -.22), (0, .60, .03), .12), ('tongueB', (0, .60, .03), (0, .38, .25), .12), ('tongueC', (0, .38, .25), (0, .42, .56), .10), ('fore*', (.31, .20, .07), (.40, .03, .13), .10), ('hind*', (.31, .20, -.46), (.40, .03, -.50), .10)], cuts=[('lid', 0), ('fore*', 0), ('hind*', 0)]),
 'Dragon': dict(H=3.2, x0=0, jaw=(.757, .375, .66, .08), size='quad', stump=0x9a3038, S=[('hips', (0, .42, -.05), (0, .43, .10), .14), ('chest', (0, .43, .12), (0, .45, .30), .16), ('neck', (0, .56, .34), (0, .83, .31), .10), ('head', (0, .82, .34), (0, .76, .49), .09), ('head', (.05, .88, .30), (.10, .98, .20), .04), ('head', (-.05, .88, .30), (-.10, .98, .20), .04),
   ('tailA', (.01, .40, -.12), (.05, .29, -.30), .10), ('tailA:1', (.05, .29, -.30), (.15, .20, -.43), .09), ('tailB', (.15, .20, -.43), (.32, .15, -.47), .08), ('tailB:1', (.32, .15, -.47), (.47, .13, -.39), .07), ('tailC', (.47, .13, -.39), (.52, .10, -.23), .06), ('tailC:1', (.52, .10, -.23), (.43, .04, -.04), .05),
   ('fore*', (.12, .42, .28), (.12, .22, .28), .08), ('forelo*', (.12, .22, .28), (.12, .07, .30), .05), ('foreft*', (.12, .07, .30), (.17, .04, .42), .06), ('hind*', (.11, .37, .0), (.16, .20, -.13), .10), ('hindlo*', (.16, .20, -.13), (.17, .07, -.11), .05), ('hindft*', (.17, .07, -.11), (.25, .04, -.04), .07),
   ('wingA*', (.10, .52, .16), (.22, .62, .08), .05), ('wingB*', (.22, .62, .08), (.24, .90, .20), .05), ('wingC*', (.24, .90, .20), (.78, .25, -.08), .05), ('wingC*', (.24, .90, .20), (.55, .86, .10), .05), ('wingC*', (.55, .86, .10), (.78, .45, -.06), .05), ('wingC*', (.30, .86, .16), (.62, .25, -.06), .05), ('wingB*', (.24, .88, .18), (.33, .47, -.02), .05), ('wingA*', (.12, .52, .14), (.26, .50, .02), .05)],
   J={'hips': ((0, .47, -.09), (0, .47, .10)), 'chest': ((0, .47, .10), (0, .47, .29))}, to={'tailA': ((0, .40, -.12), (0, .34, -.31)), 'tailA:1': ((0, .34, -.31), (0, .28, -.50)), 'tailB': ((0, .28, -.50), (0, .23, -.68)), 'tailB:1': ((0, .23, -.68), (0, .20, -.86)), 'tailC': ((0, .20, -.86), (0, .19, -1.05)), 'tailC:1': ((0, .19, -1.05), (0, .19, -1.25)), 'wingA*': ((.10, .52, .16), (.29, .56, .18)), 'wingB*': ((.29, .56, .18), (.53, .56, .37)), 'wingC*': ((.53, .56, .37), (1.32, .56, .06))},
   up={'tail': ((0, 1, 0), (0, 1, 0)), 'wing': ((.2, 0, 1), (0, -1, 0))}, mid=.10, cuts=[('neck', 0)] + [q for k in 'LR' for q in (('fore' + k, 0), ('forelo' + k, 'fore' + k), ('hind' + k, 0), ('hindlo' + k, 'hind' + k))] + [('wingA*', 0)]),
}
F['Gargoyle'] = dict(H=1.75, x0=0, size='quad', stump=0x9a968e, S=[('hips', (0, .22, -.18), (0, .36, -.12), .15), ('chest', (0, .42, -.10), (0, .62, .02), .16), ('neck', (0, .65, .08), (0, .68, .17), .11), ('head', (0, .66, .22), (0, .60, .34), .11), ('head', (.06, .72, .20), (.17, .72, .17), .05), ('head', (-.06, .72, .20), (-.17, .72, .17), .05), ('head', (0, .72, .20), (0, .82, .19), .07), ('tailA', (0, .22, -.29), (0, .15, -.37), .05),
   ('fore*', (.17, .58, .04), (.17, .37, .14), .075), ('forelo*', (.17, .37, .14), (.12, .13, .22), .055), ('foreft*', (.12, .13, .22), (.10, .04, .32), .06), ('hind*', (.13, .24, -.14), (.27, .34, .08), .08), ('hindlo*', (.27, .34, .08), (.24, .12, -.08), .06), ('hindft*', (.24, .12, -.08), (.28, .05, .08), .06),
   ('wingA*', (.10, .62, -.13), (.16, .90, -.06), .045), ('wingA*', (.12, .58, -.13), (.20, .55, -.10), .04), ('wingB*', (.16, .92, -.05), (.36, .92, -.05), .05), ('wingB*', (.20, .90, -.07), (.24, .52, -.08), .045), ('wingB*', (.27, .90, -.07), (.33, .42, -.08), .045), ('wingC*', (.36, .92, -.05), (.43, .05, -.05), .05), ('wingC*', (.36, .92, -.05), (.52, .62, -.05), .05), ('wingC*', (.52, .62, -.05), (.52, .35, -.05), .05)],
   to={'wingA*': ((.10, .62, -.13), (.36, .64, -.15)), 'wingB*': ((.36, .64, -.15), (.56, .64, -.08)), 'wingC*': ((.56, .64, -.08), (1.38, .62, -.28))}, up={'wing': ((0, 0, 1), (0, -1, 0))}, mid=0, cuts=F['Dragon']['cuts'])
F['Hen'] = dict(H=.46, size=None, zero=0, stump=0xb83a44, S=[('hips', (0, .48, -.05), (0, .48, .30), .24), ('neck', (0, .62, .36), (0, .78, .40), .13), ('head', (0, .84, .42), (0, .84, .54), .11), ('leg*', (.12, .20, .04), (.14, .04, .05), .07), ('wing*', (.20, .56, .16), (.21, .47, -.20), .07), ('tail', (0, .60, -.25), (0, .66, -.48), .20)], cuts=[('neck', 0), ('legL', 0), ('wingL', 0), ('legR', 0), ('wingR', 0)])
F['Alligator'] = dict(H=.52, size='quad', stump=0x9a4040, mid=-.12, x0=-.15, S=[('hips', (0, .60, -.62), (0, .62, -.16), .30), ('chest', (0, .62, -.08), (0, .62, .32), .30), ('neck', (0, .66, .46), (0, .72, .62), .26), ('head', (0, .75, .76), (0, .72, 1.30), .18),
   ('tailA', (0, .62, -.72), (.05, .56, -.95), .24), ('tailA:1', (.05, .56, -.95), (.20, .50, -1.17), .21), ('tailB', (.20, .50, -1.17), (.40, .42, -1.22), .18), ('tailB:1', (.40, .42, -1.22), (.65, .28, -1.10), .15), ('tailB:2', (.65, .28, -1.10), (.85, .15, -.85), .12), ('tailB:3', (.85, .15, -.85), (.97, .04, -.55), .09),
   ('fore*', (.25, .50, .15), (.47, .32, .14), .16), ('forelo*', (.47, .32, .14), (.46, .10, .36), .12), ('foreft*', (.46, .10, .36), (.50, .03, .60), .12), ('hind*', (.25, .50, -.60), (.45, .42, -.45), .18), ('hindlo*', (.45, .42, -.45), (.42, .10, -.75), .13), ('hindft*', (.42, .10, -.75), (.55, .03, -.58), .12)],
   J={'hips': ((0, .72, -.66), (0, .72, -.14)), 'chest': ((0, .72, -.12), (0, .72, .42))}, up={'tail': ((0, 1, 0), (0, 1, 0))}, cuts=F['Dragon']['cuts'][:-1],
   to={'tailA': ((0, .62, -.72), (0, .57, -.96)), 'tailA:1': ((0, .57, -.96), (0, .52, -1.23)), 'tailB': ((0, .52, -1.23), (0, .46, -1.45)), 'tailB:1': ((0, .46, -1.45), (0, .38, -1.73)), 'tailB:2': ((0, .38, -1.73), (0, .30, -2.05)), 'tailB:3': ((0, .30, -2.05), (0, .24, -2.38))})
F['Iron Widow'] = spider(4, ((0, .56, -.02), (0, .56, .12)), ((0, .80, -.06), (0, .82, -.16)), ((0, .58, .14), (0, .53, .22)), ((.07, .44, .20), (.09, .32, .22)), [(.13, .53, .16), (.15, .54, .08), (.15, .58, .0), (.13, .62, -.06)], [(.24, .56, .26), (.33, .66, .10), (.36, .74, -.08), (.31, .79, -.22)], [(.29, .02, .36), (.48, .16, .08), (.49, .16, -.10), (.47, .40, -.38)], (.17, .24, .10, .06), (.06, .05), 1.5, 'crawl', stump=0x5a4a30)
def wide(x, y, z, s): return {'wingA*': ((x, y, z), (x + .24 * s, y + .10 * s, z - .08 * s)), 'wingB*': ((x + .24 * s, y + .10 * s, z - .08 * s), (x + .52 * s, y + .12 * s, z + .06 * s)), 'wingC*': ((x + .52 * s, y + .12 * s, z + .06 * s), (x + s, y, z - .2 * s))}
F['Cave Manticore'] = dict(H=1.95, size='quad', dx=.045, mid=-.01, stump=0x9a3038, S=[('hips', (0, .42, -.28), (0, .46, -.02), .13), ('chest', (0, .47, 0), (0, .50, .28), .16), ('neck', (0, .56, .34), (0, .60, .46), .21), ('head', (0, .60, .54), (0, .57, .64), .13), ('tailA', (0, .38, -.34), (.02, .47, -.52), .07), ('tailB', (.02, .47, -.54), (.03, .75, -.63), .08), ('tailB:1', (.03, .75, -.63), (.04, .95, -.45), .08), ('tailB:2', (.04, .95, -.45), (.03, .86, -.17), .08),
   ('fore*', (.14, .45, .27), (.18, .26, .33), .10), ('forelo*', (.18, .26, .33), (.20, .09, .42), .08), ('foreft*', (.20, .09, .42), (.22, .04, .54), .09), ('hind*', (.10, .42, -.20), (.13, .25, -.31), .10), ('hindlo*', (.13, .25, -.31), (.14, .08, -.30), .07), ('hindft*', (.14, .08, -.30), (.15, .04, -.20), .08),
   ('wingAL', (.09, .55, .12), (.13, .70, .18), .045), ('wingBL', (.13, .70, .18), (.155, .85, .24), .05), ('wingCL', (.155, .85, .24), (.43, .22, -.18), .07), ('wingCL', (.155, .85, .24), (.41, .55, .14), .07), ('wingCL', (.155, .85, .24), (.24, .18, -.32), .07), ('wingCL', (.155, .85, .24), (.33, .20, -.25), .07), ('wingCL', (.155, .85, .24), (.42, .40, .0), .07),
   ('wingAR', (-.09, .55, .10), (-.08, .75, .12), .045), ('wingBR', (-.08, .75, .12), (-.065, .94, .12), .05), ('wingCR', (-.065, .94, .12), (-.52, .26, -.28), .07), ('wingCR', (-.065, .94, .12), (-.44, .60, .05), .07), ('wingCR', (-.065, .94, .12), (-.32, .28, -.43), .07), ('wingCR', (-.065, .94, .12), (-.42, .27, -.36), .07), ('wingCR', (-.065, .94, .12), (-.48, .43, -.12), .07)],
   J={'hips': ((0, .48, -.28), (0, .48, -.02)), 'chest': ((0, .48, -.01), (0, .50, .28)), 'tailB': ((.02, .47, -.52), (.03, .95, -.50))}, up={'wing': ((-.063, -.08, .078), (0, -1, 0))}, cuts=F['Dragon']['cuts'], to=wide(.09, .55, .10, 1.1))
F['Catacomb Hydra'] = dict(H=2.4, size='quad', dx=-.03, mid=.19, stump=0x9a3038, S=[('hips', (0, .36, -.02), (0, .38, .18), .14), ('chest', (0, .38, .20), (0, .40, .42), .15), ('neck', (.03, .52, .46), (.08, .78, .42), .09), ('neck:1', (.08, .78, .42), (.09, .92, .46), .08), ('head', (.07, .93, .52), (.04, .88, .68), .09), ('sideL', (.13, .46, .45), (.25, .62, .46), .09), ('sideL:1', (.25, .62, .46), (.29, .78, .38), .08), ('snoutL', (.35, .79, .36), (.50, .70, .38), .09), ('sideR', (-.09, .46, .46), (-.17, .62, .44), .09), ('sideR:1', (-.17, .62, .44), (-.22, .78, .42), .08), ('snoutR', (-.27, .79, .45), (-.39, .70, .53), .09),
   ('tailA', (.02, .36, -.06), (.08, .30, -.25), .11), ('tailA:1', (.08, .30, -.25), (.14, .20, -.42), .10), ('tailB', (.14, .20, -.42), (.11, .10, -.58), .09), ('tailB:1', (.11, .10, -.58), (.01, .06, -.72), .08),
   ('fore*', (.16, .40, .42), (.21, .23, .43), .10), ('forelo*', (.21, .23, .43), (.23, .08, .50), .08), ('foreft*', (.23, .08, .50), (.25, .03, .62), .09), ('hind*', (.12, .38, .04), (.18, .22, .09), .10), ('hindlo*', (.18, .22, .09), (.19, .08, .03), .08), ('hindft*', (.19, .08, .03), (.22, .03, .10), .08)],
   J={'hips': ((0, .42, -.04), (0, .42, .18)), 'chest': ((0, .42, .19), (0, .44, .42)), 'neck': ((.03, .50, .46), (.09, .92, .46))}, cuts=F['Dragon']['cuts'][:-1] + [('side*', 0)])
F['Moon Eater'] = dict(H=1.5, size=None, mid=0, stump=0xb8a8c8, S=[('hips', (0, .20, .02), (0, .58, .02), .10), ('head', (0, .68, .04), (0, .80, .02), .08), ('head', (.03, .80, 0), (.13, .96, 0), .05), ('head', (-.03, .80, 0), (-.13, .96, 0), .05), ('hips', (.10, .55, .06), (.14, .28, .10), .035), ('hips', (-.10, .55, .06), (-.14, .28, .10), .035),
   ('flap*', (.10, .70, -.02), (.48, .84, -.02), .12), ('flap*', (.12, .66, -.02), (.40, .62, -.02), .09), ('low*', (.12, .50, -.02), (.40, .42, -.02), .10), ('low*', (.24, .40, -.02), (.34, .06, -.02), .08)],
   J={'hips': ((0, .55, .02), (0, .20, .02)), 'head': ((0, .66, .03), (0, .80, .03)), 'flapL': ((.06, .66, -.01), (.48, .84, -.02)), 'flapR': ((-.06, .66, -.01), (-.48, .84, -.02)), 'lowL': ((.07, .52, -.01), (.38, .30, -.02)), 'lowR': ((-.07, .52, -.01), (-.38, .30, -.02))}, cuts=[('flapL', 0), ('lowL', 0), ('flapR', 0), ('lowR', 0)])
F['Glob'] = dict(H=.60, size=None, mid=0, zero=0, stump=0x9ae08a, S=[('base', (0, .05, 0), (0, .15, 0), .5), ('mid', (0, .40, 0), (0, .55, 0), .5), ('top', (0, .85, 0), (0, 1, 0), .5)], cuts=[])
F['Queen'] = dict(F['Skitter'], H=1.45, src='Skitter', long=1.35)
def free(name):
    PERCH.clear()
    c = F[name]; H = c['H']; v, n, u, f, pics, m = split.read(os.path.join(ROOT, 'sources', 'tripo', 'cut', c.get('src', name) + '.glb')); v = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1); n = np.stack([n[:, 2], n[:, 1], -n[:, 0]], 1); v[:, 1] -= v[:, 1].min(); h = np.ptp(v[:, 1]); v[:, 0] -= (v[:, 0].min() + v[:, 0].max()) / 2 if 'x0' not in c else c['x0'] * h; v[:, 2] -= (v[:, 2].min() + v[:, 2].max()) / 2 if 'x0' not in c else 0; v /= h; v[:, 0] -= c.get('dx', 0)
    both = lambda b: [(b[:-1] + 'L', 1), (b[:-1] + 'R', -1)] if b.endswith('*') else [(b, 1)]; side = lambda q, s: np.array(q, float) * (s, 1, 1)
    S = [(q, side(a, s), side(e, s), r) for b, a, e, r in c['S'] for q, s in both(b)]; to = {q: (side(a, s), side(e, s)) for b, (a, e) in c.get('to', {}).items() for q, s in both(b)}; first = {}
    for q, a, e, r in S: first.setdefault(q, (a, e))
    own = list(first); w = split.weld(v, 1e-5); p = np.zeros((w.max() + 1, 3)); p[w] = v; D = np.full((len(p), len(own)), 99.)
    for q, a, e, r in S: i = own.index(q); d, _ = seg(p, a, e); d = d / r + 9 * (p[:, 0] * (a + e)[0] < 0) * (q[-1] in 'LR'); D[:, i] = np.minimum(D[:, i], d)
    if 'lid' in c: y0, z0, ang = c['lid']; up = p[:, 1] > y0 - .02 + (p[:, 2] - z0) * .30; tongue = np.isin(D.argmin(1), [own.index(q) for q in own if 'tongue' in q]) & (abs(p[:, 0]) < .17) & (p[:, 1] < .645) & ((p[:, 2] > -.3) & up | (p[:, 2] > .09)); i = [own.index(q) for q in ('hips', 'lid')]; D[:, i[0]] = np.where(tongue | up, 50, D[:, i[0]] * .5); D[:, i[1]] = np.where(up & ~tongue, .01, 60); T = [own.index(q) for q in own if 'tongue' in q]; D[:, T] += 40 * ~tongue[:, None]
    if 'jaw' in c: y0, z0, y1, x1 = c['jaw']; own.append('jaw'); D = np.hstack([D, np.where((p[:, 2] > z0) & (p[:, 1] < y0 - (p[:, 2] - z0) * .12) & (p[:, 1] > y1) & (abs(p[:, 0]) < x1), .01, 60.)[:, None]]); first['jaw'] = (np.array([0, y0 + .005, z0 - .03]), np.array([0, y0 - .04, z0 + .13]))
    lab = D.argmin(1); o = np.sort(D, 1); seed = o[:, 1] / (o[:, 0] + .03) > 1.45
    if 'hard' in c: seed |= np.isin(lab, [own.index(q) for q in c['hard']])
    W = weights(p, f, len(own), lab, seed, w); W = np.hstack([W, np.zeros((len(W), max(0, 4 - len(own))))]); top = np.argsort(-W, 1)[:, :4]; W4 = np.take_along_axis(W, top, 1); W4[W4 < .02] = 0; W4 /= W4.sum(1)[:, None]; top = np.minimum(top, len(own) - 1)
    # into the rest pose
    pos = np.repeat(p[None], len(own), 0); rot = np.repeat(np.eye(3)[None], len(own), 0); last = np.eye(3)
    for q, (a2, e2) in to.items():
        a, e = first[q]; q0 = q; u1, u2 = next(np.array(x, float) for k, x in c['up'].items() if q.startswith(k)); s = -1 if q.endswith('R') else 1; M = frame(e2 - a2, u2 * (s, 1, 1)) @ frame(e - a, u1 * (s, 1, 1)).T; d = (e2 - a2) / np.linalg.norm(e2 - a2); k = np.linalg.norm(e2 - a2) / np.linalg.norm(e - a); i = own.index(q); pos[i] = a2 + (p - a) @ ((np.eye(3) + (k - 1) * np.outer(d, d)) @ M).T; rot[i] = M; turned = (perch(M.T, np.eye(3) if q[4] == 'A' else last), M.T) if q[:4] == 'wing' and s > 0 else None; PERCH.update({'perch' + q[4]: turned[0]} if turned else {}); last = turned[1] if turned else last; print('  perch', q, turned[0]) if turned else None; first[q] = (a2, e2)
    if c.get('still'): PERCH.update({'perch' + q: [0, 0, 0, 1] for q in 'ABC'})
    ln = lambda P: np.max([np.linalg.norm(P[w[f[:, i]]] - P[w[f[:, j]]], axis=1) for i, j in ((0, 1), (1, 2), (2, 0))], 0); tear = 'to' in c
    if 'lid' in c: y0, z0, ang = c['lid']; q = np.radians(ang); M = np.array([[1, 0, 0], [0, np.cos(q), -np.sin(q)], [0, np.sin(q), np.cos(q)]]); i = own.index('lid'); g = np.array([0, y0, z0]); pos[i] = g + (p - g) @ M.T; rot[i] = M; a, e = first['lid']; first['lid'] = (g, g + M @ (e - g))
    x = sum(pos[top[:, j], np.arange(len(p))] * W4[:, j, None] for j in range(4)); X = x[w]
    if tear: f = crumbs(f, f[(ln(x) < 3 * ln(p)) | (ln(x) < .06)], w, len(p)) # skin between two things that only touch
    NN = sum(np.einsum('nij,nj->ni', rot[top[w][:, j]], n) * W4[w][:, j, None] for j in range(4)); NN /= np.linalg.norm(NN, axis=1)[:, None] + 1e-9
    J = {q: first[q] for q in own if ':' not in q}; J.update({q: (np.array(a, float), np.array(e, float)) for q, (a, e) in c.get('J', {}).items()})
    for q in own:
        if ':' in q: J[q.split(':')[0]] = (J[q.split(':')[0]][0], first[q][1])
    if c['size'] == 'crawl':
        a, e = J['hips']; mid = (a[2] + e[2]) / 2; ln = (e[2] - a[2]) * 1.; s = 'LR'
        for i in range(c['tips']):
            for k in s: z = J['low%d%s' % (i, k)][1]; J['tip%d%s' % (i, k)] = (z, z * (1, 0, 1))
        size = dict(high=a[1] * H, len=ln * H, width=abs(J['leg0L'][0][0]) * H, reach=max(J['low%dL' % i][1][0] for i in range(c['tips'])) * H, fan=max(abs(J['low%dL' % i][1][2] - mid) for i in range(c['tips'])) * H)
    elif c['size'] == 'quad': mid = c['mid']; lg = J['hindL'][0][1]; size = dict(len=(J['chest'][1][2] - J['hips'][0][2]) * H, leg=lg * H, depth=(J['hips'][0][1] - lg) * H)
    else: mid = c.get('mid', -.18); size = {}
    X = X - (0, 0, mid); J = {q: (a - (0, 0, mid), e - (0, 0, mid)) for q, (a, e) in J.items()}; k = c.get('long', 1); st = lambda x: np.stack([x[..., 0], x[..., 1], np.where(x[..., 2] < -.12, -.12 + (x[..., 2] + .12) * k, x[..., 2])], -1)
    if k != 1: at = W[:, own.index('belly')][w][:, None]; X = X * (1 - at) + st(X) * at; J['belly'] = (J['belly'][0], st(J['belly'][1]))
    names = [q for q in own if ':' not in q]; I = {q: i for i, q in enumerate(names)}; back = np.array([I[q.split(':')[0]] for q in own]); cuts = [(q, hq) for b, hq in c['cuts'] for q, _ in both(b)]; num = {q: i + 1 for i, (q, _) in enumerate(cuts)}; part = np.zeros(len(own), int); up1 = {'forelo': 'fore', 'foreft': 'forelo', 'hindlo': 'hind', 'hindft': 'hindlo', 'wingB': 'wingA', 'wingC': 'wingB', 'head': 'neck', 'jaw': 'head', 'snout': 'side'}
    def of(q):
        q = q.split(':')[0]
        while q not in num:
            k = q[-1] if q[-1] in 'LR' else ''; b = q[:-1] if k else q
            if b.startswith('low'): q = 'leg' + b[3:] + k
            elif b in up1: r = up1[b]; q = r + k if r + k in I else r
            else: return 0
            if q not in I: return 0
        return num[q]
    for i, q in enumerate(own): part[i] = of(q)
    cl = [(q, num.get(hq, 0), hq or ('chest' if q[:4] in ('fore', 'wing', 'neck', 'side') and 'chest' in I else 'hips'), J[q][0] * H, J[q][1] - J[q][0]) for q, hq in cuts]; names2 = names
    finish(name, X * H, NN, u, f, w, top, W4, part, cl, {q: own.index(q) for q in names}, H, pics, m, dict(c, onto=back), names, dict(size=size, joints={**{b: v + [0, 0] for b, v in PERCH.items()}, **{q: [round(float(x) * H, 4) for x in (*a, *e)] for q, (a, e) in J.items()}}))

def save(name, out, f2, pics, m, c, names, more):
    a = np.asarray(pics['base']).copy(); st = c.get('stump', 0x903030); a[-7:, -7:] = [st >> 16, st >> 8 & 255, st & 255]; pics['base'] = split.Image.fromarray(a)
    if 'rough' in pics: r = np.asarray(pics['rough']).copy(); r[-7:, -7:] = [255, 90, 0]; pics['rough'] = split.Image.fromarray(r)
    if c.get('glow'):
        x = a.astype(float); hi, lw = x.max(2), x.min(2); s = (hi - lw) / (hi + 1); on = np.clip((s - .50) / .2, 0, 1) * np.clip((hi - 110) / 60, 0, 1) * (x[:, :, 2] > x[:, :, 0] + 50) * (x[:, :, 1] > x[:, :, 0] + 50) if c['glow'] == 'teal' else np.clip((hi - 205) / 30, 0, 1) * np.clip((s - .72) / .12, 0, 1) * (x[:, :, 0] >= x[:, :, 1]) * (x[:, :, 1] > x[:, :, 0] * .3) if c['glow'] == 'gold' else np.clip((lw - 175) / 40, 0, 1) * (a.shape[0] > 0)
        on[-7:, -7:] = 0; print('  glowing share %.4f' % on.mean()); pics['light'] = split.Image.fromarray((x * on[:, :, None]).astype('uint8')); m = dict(m, emissiveFactor=[1, 1, 1])
    tint = np.where(out[6] > 0, 0, 1) # takes the creature's own colour, its wings the second one
    if name == 'Dragon': tint = np.where(np.isin(c['onto'][out[3][:, 0]], [names.index('wing%s%s' % (a, b)) for a in 'ABC' for b in 'LR']), 2, tint); more['full'] = 1
    split.write(os.path.join(split.OUT, name + '.glb'), out[0], out[1], out[2], f2, pics, m); W = np.round(out[4] * 255).astype(int); W[:, 0] += 255 - W.sum(1); r = np.concatenate([out[3] if 'onto' not in c else c['onto'][out[3]], W, (out[5] | (tint << 5))[:, None], out[6][:, None]], 1).astype('u1')
    open(os.path.join(split.OUT, name + '.skin'), 'wb').write(json.dumps({'bones': names, 'count': len(r), **more, 'size': {k: round(float(x), 4) for k, x in more['size'].items()}}).encode() + b'\n' + r.tobytes()); print(name, len(f2), 'triangles', len(r), 'corners', {k: round(float(x), 3) for k, x in more['size'].items()})
if __name__ == '__main__':
    for n in sys.argv[1:] or [*B, *Q4, *F]: (biped if n in B else quad if n in Q4 else free)(n)
