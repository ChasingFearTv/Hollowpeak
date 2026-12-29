"""Straightens a creature in sources/tripo/cut that was modelled askew. python -I tools/tilt.py Name turn nod   (degrees: about the upright axis; nod down)"""
import sys, os, shutil, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import split
name, a, b = sys.argv[1], np.radians(float(sys.argv[2])), np.radians(float(sys.argv[3])); p = os.path.join(split.CUT, name + '.glb'); v, n, u, f, pics, m = split.read(p)
g = lambda v: np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1); v, n = g(v), g(n) # x to its left, z ahead
R = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]]) @ np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); v, n = v @ R.T, n @ R.T
split.write(p + '.new', v, n, u, f, pics, m); w = g(split.read(p + '.new')[0])
if abs(w - v).max() > 1e-3: # written the way it is read
    for k in range(4):
        q = np.radians(90 * k); K = np.array([[np.cos(q), 0, np.sin(q)], [0, 1, 0], [-np.sin(q), 0, np.cos(q)]]); split.write(p + '.new', v @ K.T, n @ K.T, u, f, pics, m); w = g(split.read(p + '.new')[0])
        if abs((w - w.mean(0)) - (v - v.mean(0))).max() < 1e-3: break
    else: sys.exit('cannot write it back')
os.replace(p + '.new', p)
if '-half' in sys.argv: # its left side twice: mends what the model got wrong on the other side
    v = g(split.read(p)[0]); v, n, u, f, pics, m = v, g(split.read(p)[1]), *split.read(p)[2:]; at = [float(x[5:]) for x in sys.argv if x.startswith('-mid=')]; mid = at[0] * np.ptp(v[:, 1]) if at else (v[:, 0].min() + v[:, 0].max()) / 2 if '-box' in sys.argv else float(np.median(v[abs(v[:, 1] - np.percentile(v[:, 1], 80)) < .2 * np.ptp(v[:, 1])][:, 0])); s = -1 if '-right' in sys.argv else 1; v[:, 0] = (v[:, 0] - mid) * s; n[:, 0] *= s; f = f if s > 0 else f[:, ::-1]
    f = f[(v[f][:, :, 0] > 0).any(1)]; use, inv = np.unique(f, return_inverse=True); f = inv.reshape(-1, 3); v, n, u = v[use], n[use], u[use]; v[:, 0] = np.maximum(v[:, 0], 0); V = np.vstack([v, v * (-1, 1, 1)]); N = np.vstack([n, n * (-1, 1, 1)]); F = np.vstack([f, f[:, ::-1] + len(v)])
    for k in range(4):
        q = np.radians(90 * k); K = np.array([[np.cos(q), 0, np.sin(q)], [0, 1, 0], [-np.sin(q), 0, np.cos(q)]]); split.write(p + '.new', V @ K.T, N @ K.T, np.vstack([u, u]), F, pics, m); w = g(split.read(p + '.new')[0])
        if abs((w - w.mean(0)) - (V - V.mean(0))).max() < 1e-3: break
    os.replace(p + '.new', p)
