"""Finds how far the fingers bend around a handle of the game's own thickness (Grips.java: 14.5 mm radius) and where its middle lies in the fist.
blender -b player_character.blend --python gripfit.py     prints GRIP for rig.py and the bends for clips.py. Nothing is written."""
import bpy, sys, os, json, math
import numpy as np
from mathutils import Matrix
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import rig
RADIUS = .0145; arm = bpy.data.objects['Player_Rig']; body = bpy.data.objects['Body']; R = {b.name: np.array(b.matrix_local) for b in arm.data.bones}; names = {g.index: g.name for g in body.vertex_groups}
def part():
    idx, W = [], []; use = ['handL'] + [f + c + 'L' for f in rig.FINGERS for c in 'ABC']
    for v in body.data.vertices:
        w = {names[g.group]: g.weight for g in v.groups if names[g.group] in use}
        if sum(w.values()) > .98: idx.append(v.index); W.append([w.get(n, 0) for n in use])
    return use, np.array([body.data.vertices[i].co for i in idx]), np.array(W)
use, P, W = part(); dom = np.array(use)[W.argmax(1)]; P1 = np.c_[P, np.ones(len(P))]; rel = {}
Rx = lambda a: np.array(Matrix.Rotation(math.radians(a), 4, 'X')); Rz = lambda a: np.array(Matrix.Rotation(math.radians(a), 4, 'Z'))
def finger(f, bends, side):
    """Corners of one finger, bent."""
    M = {'handL': np.eye(4)}; up, at = np.eye(4), 'handL'
    for c, a in zip('ABC', bends): n = f + c + 'L'; up = up @ R[n] @ (Rz(side) if c == 'A' else np.eye(4)) @ Rx(a) @ np.linalg.inv(R[n]); M[n] = up
    sel = np.array([d.startswith(f) for d in dom]); o = np.zeros((sel.sum(), 3))
    for n, m in M.items(): o += W[sel][:, [use.index(n)]] * (P1[sel] @ m.T)[:, :3]
    return o, dom[sel]
def clear(p, at): return np.hypot(p[:, 0] - at[0], p[:, 2] - at[2]) - RADIUS            # the handle runs along Y
def fit(at):
    out, err = {}, 0
    for i, f in enumerate(rig.FINGERS[:4]):
        side = (-7, -1, 4, 11)[i]
        def cost(b): p, d = finger(f, b, side); c = clear(p, at); m = [c[d == f + k + 'L'].min() for k in 'ABC']; return sum((x * 1e3) ** 2 * (4 if x < 0 else 1) for x in m) + .012 * (b[2] - .6 * b[1]) ** 2 + .006 * (b[0] - b[1] + 6) ** 2, m     # joints of one finger bend together
        b, best, m = min((([x, x + 6., .6 * x + 4], *cost([x, x + 6., .6 * x + 4])) for x in range(40, 90, 3)), key=lambda z: z[1])
        for step in (8, 4, 2, 1):
            go = True
            while go:
                go = False
                for k in range(3):
                    for s in (step, -step):
                        t = list(b); t[k] += s
                        if not (20 <= t[0] <= 96 and 30 <= t[1] <= 112 and 5 <= t[2] <= 80): continue
                        c, mm = cost(t)
                        if c < best - 1e-9: b, best, m, go = t, c, mm, True
        out[f] = (b, [round(float(x) * 1e3, 1) for x in m]); err += best
    return out, err
B = lambda p: np.array([p[0], -p[1], p[2] + 13]) * 1.735 / 573
palm = P[dom == 'handL']; best = None
for a in (.34, .37, .40, .43):
    for d in np.arange(-.30, -.12, .01):
        at = B(rig.hand(a, -.01, d)); near = np.abs(palm[:, 1] - at[1]) < .03; c = clear(palm[near], at).min()
        if -.0008 <= c < .0015:
            o, e = fit(at); print('TRY', a, round(d, 2), 'palm %.1f mm' % (c * 1e3), round(e, 1))
            if best is None or e < best[0]: best = e, a, d, o
e, a, d, o = best; at = B(rig.hand(a, -.01, d)); print('GRIP', a, round(d, 3)); [print('BEND', f, *v) for f, v in o.items()]
# the thumb goes the other way round the handle and lies on index and middle finger: bends A B C, then side and roll of its first bone
from mathutils.kdtree import KDTree
BEND = [(64, 48, 29), (72, 54, 33), (62, 58, 18), (54, 42, 20)]; solid = np.concatenate([finger(f, BEND[i], (-7, -1, 4, 11)[i])[0] for i, f in enumerate(rig.FINGERS[:2])]); t = KDTree(len(solid)); [t.insert(p, i) for i, p in enumerate(solid)]; t.balance()
sel = np.array([d.startswith('thumb') for d in dom]); TP, TW, TD = P1[sel][::3], W[sel][::3], dom[sel][::3]; Ry = lambda a: np.array(Matrix.Rotation(math.radians(a), 4, 'Y')); inv = {k: np.linalg.inv(R[k]) for k in ('thumbAL', 'thumbBL', 'thumbCL')}
def thumb(b):
    a = R['thumbAL'] @ Rz(b[3]) @ Ry(b[4]) @ Rx(b[0]) @ inv['thumbAL']; c = a @ R['thumbBL'] @ Rx(b[1]) @ inv['thumbBL']; d = c @ R['thumbCL'] @ Rx(b[2]) @ inv['thumbCL']; o = np.zeros((len(TP), 3))
    for n, m in (('handL', np.eye(4)), ('thumbAL', a), ('thumbBL', c), ('thumbCL', d)): o += TW[:, [use.index(n)]] * (TP @ m.T)[:, :3]
    return o
mid = solid[:, 1].mean() + .002; want = np.array([at[0] + .004, mid, at[2] - RADIUS - .017]); rng = np.random.default_rng(4); LO, HI = np.array([-20, 0, 0, -45, -50]), np.array([55, 60, 70, 45, 50])
def cost(b):
    o = thumb(b); c = clear(o, at).min(); tip = TD == 'thumbCL'; near = np.array([(lambda r: r[2] * (1 if (np.array(q) - np.array(r[0])) @ (np.array(r[0]) - [at[0], r[0][1], at[2]]) > 0 else -1))(t.find(q)) for q in o[tip][::3]]).min(); g = o[tip].mean(0) - want
    return 4 * (min(c, 0) * 1e3) ** 2 + 3 * (min(near - .0005, 0) * 1e3) ** 2 + .25 * (g * 1e3 @ (g * 1e3)) + .0012 * float(b @ b), c * 1e3, near * 1e3, np.linalg.norm(g) * 1e3
pool = sorted(((cost(b), tuple(b)) for b in rng.uniform(LO, HI, (900, 5))), key=lambda z: z[0][0])[:6]; best = None
for c, b in pool:
    b = np.array(b); sig = 10.
    for k in range(260):
        n = np.clip(b + rng.normal(0, sig, 5), LO, HI); x = cost(n)
        if x[0] < c[0]: c, b = x, n
        else: sig = max(.8, sig * .985)
    if best is None or c[0] < best[0][0]: best = c, b
print('THUMB', np.round(best[1], 0), 'cost, from the handle, from the fingers, from the goal in mm', np.round(best[0], 1))
def below(a): c = B(rig.hand(a, 0, 0)); near = (np.abs(palm[:, 0] - c[0]) < .005) & (np.abs(palm[:, 1] - c[1]) < .012); return round(float((palm[near][:, 2].min() - c[2]) / (60 * 1.735 / 573)), 3)
print('PALM surface below the middle of the hand, in hands', [(a, below(a)) for a in (.2, .27, .34)])
