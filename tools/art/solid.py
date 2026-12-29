"""Makes solid models out of the cut-out pictures: python tools/art/solid.py <folder of cut-outs> <output folder>. gear.txt says of each what it is and where its parts are.
A thickness is found for every point inside the outline as if the outline were blown up like a balloon (del squared u = -2 gives a perfectly round rod for a haft), then flattened for
blades, squared for hammers, turned around the haft for maces and domed for shields. The surface is simplified by quadric edge collapse. All pictures go into square sheets."""
import sys, os, struct, functools, hashlib, pickle, numpy as np
from PIL import Image, ImageFilter
from numba import njit
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); SHEET = 4096
@njit(cache=True, nogil=True)
def balloon(m, rounds):
    h, w = m.shape; u = np.zeros((h, w), np.float32); om = 1.94
    for r in range(rounds):
        top = 0.0
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                if not m[y, x]: continue
                d = ((u[y - 1, x] + u[y + 1, x] + u[y, x - 1] + u[y, x + 1] + 2.0) * .25 - u[y, x]) * om; u[y, x] += d
                if d > top: top = d
        if r > 30 and top < .02: break
    return u
@njit(cache=True, nogil=True)
def grid(t, inside, step, X, Y):
    """Triangles over the shape: cells of the grid, those on the rim cut at the outline. inside: signed distance-like field, > 0 inside."""
    h, w = inside.shape; gh = (h - 1) // step; gw = (w - 1) // step; V = np.zeros((gh * gw * 3 + 9, 3), np.float64); T = np.zeros((gh * gw * 4 + 9, 3), np.int64); nv = 0; nt = 0; id0 = -np.ones((gh + 1, gw + 1), np.int64); ih = -np.ones((gh + 1, gw + 1), np.int64); iv = -np.ones((gh + 1, gw + 1), np.int64)
    for j in range(gh + 1):
        for i in range(gw + 1):
            if inside[j * step, i * step] > 0: V[nv, 0] = i * step; V[nv, 1] = j * step; V[nv, 2] = t[j * step, i * step]; id0[j, i] = nv; nv += 1
    for j in range(gh + 1):
        for i in range(gw + 1):
            a = inside[j * step, i * step]
            if i < gw:
                b = inside[j * step, (i + 1) * step]
                if (a > 0) != (b > 0): V[nv, 0] = (i + a / (a - b)) * step; V[nv, 1] = j * step; ih[j, i] = nv; nv += 1
            if j < gh:
                b = inside[(j + 1) * step, i * step]
                if (a > 0) != (b > 0): V[nv, 0] = i * step; V[nv, 1] = (j + a / (a - b)) * step; iv[j, i] = nv; nv += 1
    p = np.zeros(8, np.int64)
    for j in range(gh):
        for i in range(gw):
            n = 0; c = (id0[j, i], id0[j, i + 1], id0[j + 1, i + 1], id0[j + 1, i]); e = (ih[j, i], iv[j, i + 1], ih[j + 1, i], iv[j, i]); inn = 0
            for k in range(4):
                if c[k] >= 0: inn += 1
            if inn == 0: continue
            if inn == 2 and c[0] >= 0 and c[2] >= 0 and c[1] < 0 and c[3] < 0:
                T[nt, 0] = c[0]; T[nt, 1] = e[0]; T[nt, 2] = e[3]; T[nt + 1, 0] = c[2]; T[nt + 1, 1] = e[2]; T[nt + 1, 2] = e[1]; nt += 2; continue
            if inn == 2 and c[1] >= 0 and c[3] >= 0 and c[0] < 0 and c[2] < 0:
                T[nt, 0] = c[1]; T[nt, 1] = e[1]; T[nt, 2] = e[0]; T[nt + 1, 0] = c[3]; T[nt + 1, 1] = e[3]; T[nt + 1, 2] = e[2]; nt += 2; continue
            for k in range(4):
                if c[k] >= 0: p[n] = c[k]; n += 1
                if e[k] >= 0: p[n] = e[k]; n += 1
            for k in range(1, n - 1): T[nt, 0] = p[0]; T[nt, 1] = p[k]; T[nt, 2] = p[k + 1]; nt += 1
    return V[:nv].copy(), T[:nt].copy()
@njit(cache=True, nogil=True)
def nrm(a, b, c):
    ux = b[0] - a[0]; uy = b[1] - a[1]; uz = b[2] - a[2]; vx = c[0] - a[0]; vy = c[1] - a[1]; vz = c[2] - a[2]; x = uy * vz - uz * vy; y = uz * vx - ux * vz; z = ux * vy - uy * vx; l = np.sqrt(x * x + y * y + z * z)
    return (x / l, y / l, z / l, l) if l > 1e-12 else (0.0, 0.0, 0.0, 0.0)
@njit(cache=True, nogil=True)
def simpler(V, T, target, worst):
    """Quadric edge collapse in passes with a rising threshold; the surface is closed, so nothing special happens at a rim."""
    nv = len(V); nt = len(T); V = V.copy(); T = T.copy(); Q = np.zeros((nv, 10)); dead = np.zeros(nt, np.bool_); N = np.zeros((nt, 3)); live = nt
    for i in range(nt):
        x, y, z, l = nrm(V[T[i, 0]], V[T[i, 1]], V[T[i, 2]]); N[i, 0] = x; N[i, 1] = y; N[i, 2] = z; d = -(x * V[T[i, 0], 0] + y * V[T[i, 0], 1] + z * V[T[i, 0], 2]); q = np.array([x * x, x * y, x * z, x * d, y * y, y * z, y * d, z * z, z * d, d * d]) * (l * .5 + 1e-6)
        for k in range(3): Q[T[i, k]] += q
    W = np.zeros(nv)
    for i in range(nt):
        l = nrm(V[T[i, 0]], V[T[i, 1]], V[T[i, 2]])[3] * .5
        for k in range(3): W[T[i, k]] += l
    start = np.zeros(nv + 1, np.int64); ref = np.zeros(nt * 3, np.int64); touched = np.zeros(nv, np.bool_); m1 = np.zeros(nv, np.int64); stamp = 0
    for it in range(120):
        if live <= target: break
        # compact and list the triangles of every corner
        n = 0
        for i in range(nt):
            if not dead[i]: T[n] = T[i]; N[n] = N[i]; n += 1
        nt = n; dead[:] = False; start[:] = 0
        for i in range(nt):
            for k in range(3): start[T[i, k] + 1] += 1
        for i in range(nv): start[i + 1] += start[i]
        fill = start[:-1].copy()
        for i in range(nt):
            for k in range(3): v = T[i, k]; ref[fill[v]] = i; fill[v] += 1
        touched[:] = False; lim = worst * ((it + 1) / 60.0) ** 3 if it < 60 else worst
        for i in range(nt):
            if dead[i]: continue
            if live <= target: break
            for k in range(3):
                a = T[i, k]; b = T[i, (k + 1) % 3]
                if a > b or touched[a] or touched[b]: continue
                q = Q[a] + Q[b]; w = W[a] + W[b] + 1e-9; best = 1e30; P = np.zeros(3); det = q[0] * (q[4] * q[7] - q[5] * q[5]) - q[1] * (q[1] * q[7] - q[5] * q[2]) + q[2] * (q[1] * q[5] - q[4] * q[2])
                for c in range(4):
                    if c == 0:
                        if abs(det) < 1e-7 * w * w * w: continue
                        px = -(q[3] * (q[4] * q[7] - q[5] * q[5]) - q[1] * (q[6] * q[7] - q[5] * q[8]) + q[2] * (q[6] * q[5] - q[4] * q[8])) / det; py = -(q[0] * (q[6] * q[7] - q[5] * q[8]) - q[3] * (q[1] * q[7] - q[5] * q[2]) + q[2] * (q[1] * q[8] - q[6] * q[2])) / det; pz = -(q[0] * (q[4] * q[8] - q[6] * q[5]) - q[1] * (q[1] * q[8] - q[6] * q[2]) + q[3] * (q[1] * q[5] - q[4] * q[2])) / det
                        mx = (V[a, 0] + V[b, 0]) * .5; my = (V[a, 1] + V[b, 1]) * .5; mz = (V[a, 2] + V[b, 2]) * .5; L = (V[a, 0] - V[b, 0]) ** 2 + (V[a, 1] - V[b, 1]) ** 2 + (V[a, 2] - V[b, 2]) ** 2
                        if (px - mx) ** 2 + (py - my) ** 2 + (pz - mz) ** 2 > L: continue
                    elif c == 1: px, py, pz = V[a, 0], V[a, 1], V[a, 2]
                    elif c == 2: px, py, pz = V[b, 0], V[b, 1], V[b, 2]
                    else: px, py, pz = (V[a, 0] + V[b, 0]) * .5, (V[a, 1] + V[b, 1]) * .5, (V[a, 2] + V[b, 2]) * .5
                    e = q[0] * px * px + 2 * q[1] * px * py + 2 * q[2] * px * pz + 2 * q[3] * px + q[4] * py * py + 2 * q[5] * py * pz + 2 * q[6] * py + q[7] * pz * pz + 2 * q[8] * pz + q[9]
                    if e < best: best = e; P[0] = px; P[1] = py; P[2] = pz
                if best / w > lim: continue
                # how many corners do both share? two for a clean surface
                stamp += 1; common = 0; bad = False
                for s in range(start[a], start[a + 1]):
                    t = ref[s]
                    if dead[t]: continue
                    for kk in range(3): m1[T[t, kk]] = stamp
                stamp += 1
                for s in range(start[b], start[b + 1]):
                    t = ref[s]
                    if dead[t]: continue
                    for kk in range(3):
                        v = T[t, kk]
                        if v != a and v != b and m1[v] == stamp - 1: common += 1; m1[v] = stamp
                if common != 2: continue
                for e in (a, b):
                    o = b if e == a else a
                    for s in range(start[e], start[e + 1]):
                        t = ref[s]
                        if dead[t]: continue
                        if T[t, 0] == o or T[t, 1] == o or T[t, 2] == o: continue
                        A = P if T[t, 0] == e else V[T[t, 0]]; B = P if T[t, 1] == e else V[T[t, 1]]; C = P if T[t, 2] == e else V[T[t, 2]]; x, y, z, l = nrm(A, B, C)
                        if l < 1e-9 or x * N[t, 0] + y * N[t, 1] + z * N[t, 2] < .35: bad = True; break
                        ab = (A[0] - B[0]) ** 2 + (A[1] - B[1]) ** 2 + (A[2] - B[2]) ** 2; bc = (C[0] - B[0]) ** 2 + (C[1] - B[1]) ** 2 + (C[2] - B[2]) ** 2; ca = (A[0] - C[0]) ** 2 + (A[1] - C[1]) ** 2 + (A[2] - C[2]) ** 2
                        if l < .02 * max(ab, bc, ca): bad = True; break
                    if bad: break
                if bad: continue
                V[a] = P; Q[a] = q; W[a] = w
                for s in range(start[b], start[b + 1]):
                    t = ref[s]
                    if dead[t]: continue
                    if T[t, 0] == a or T[t, 1] == a or T[t, 2] == a: dead[t] = True; live -= 1; continue
                    for kk in range(3):
                        if T[t, kk] == b: T[t, kk] = a
                        touched[T[t, kk]] = True
                for s in range(start[a], start[a + 1]):
                    t = ref[s]
                    if dead[t]: continue
                    x, y, z, l = nrm(V[T[t, 0]], V[T[t, 1]], V[T[t, 2]]); N[t, 0] = x; N[t, 1] = y; N[t, 2] = z
                    for kk in range(3): touched[T[t, kk]] = True
                for s in range(start[b], start[b + 1]):
                    t = ref[s]
                    if not dead[t]: x, y, z, l = nrm(V[T[t, 0]], V[T[t, 1]], V[T[t, 2]]); N[t, 0] = x; N[t, 1] = y; N[t, 2] = z
                touched[a] = True; touched[b] = True; break
    n = 0
    for i in range(nt):
        if not dead[i]: T[n] = T[i]; n += 1
    return V, T[:n].copy()
def soft(a, r): return np.asarray(Image.fromarray(a.astype(np.float32)).filter(ImageFilter.GaussianBlur(r))).astype(np.float32) if a.dtype != np.float32 or a.ndim == 2 else a
def fblur(a, r):
    """A soft blur for real numbers (three box blurs)."""
    a = a.astype(np.float64); r = max(1, int(round(r)))
    for _ in range(3):
        for ax in (0, 1):
            k = 2 * r + 1; p = [(0, 0), (0, 0)]; p[ax] = (r + 1, r); q = np.pad(a, p, 'edge').cumsum(ax); a = (np.take(q, range(k, q.shape[ax]), ax) - np.take(q, range(0, q.shape[ax] - k), ax)) / k
    return a.astype(np.float32)
def lum(a): return a[..., 0] * .3 + a[..., 1] * .59 + a[..., 2] * .11
def table():
    r = {}
    for l in open(os.path.join(HERE, 'gear.txt')):
        l = l.split('#')[0].strip()
        if not l: continue
        a = [q.strip() for q in l.split('|')]; r[a[0].split()[0]] = (a[0].split()[1:], a[1].split(), [q.split() for q in a[2].split(';') if q.strip()])
    return r
def straight(al, parts, pad, H):
    """Takes the notches out of a haft: both its edges follow a smooth line, and what one side lacks the other knows."""
    al = al.copy(); W = al.shape[1]; X = np.arange(W)
    for p in parts:
        y0, y1 = int(pad + float(p[1]) / 100 * (H - 2 * pad)), int(pad + float(p[2]) / 100 * (H - 2 * pad)); l = np.full(y1 - y0, np.nan); r = l.copy(); runs = 0
        for i in range(y1 - y0):
            on = np.nonzero(al[y0 + i] > 0)[0]
            if len(on) == 0: continue
            gaps = np.nonzero(np.diff(on) > 1)[0]; runs += len(gaps) > 0; l[i], r[i] = on[0], on[-1]
        ok = ~np.isnan(l)
        if ok.sum() < 20 or runs > ok.sum() * .1: continue # a hand guard beside the grip: leave it
        n = np.arange(len(l)); l = np.interp(n, n[ok], l[ok]); r = np.interp(n, n[ok], r[ok]); k = max(3, int((H - 2 * pad) * .006)); view = lambda q, e: np.lib.stride_tricks.sliding_window_view(np.pad(q, e, 'edge'), 2 * e + 1); mid = np.median(view((l + r) / 2, k * 4), 1); mid = np.convolve(np.pad(mid, k, 'edge'), np.ones(2 * k + 1) / (2 * k + 1), 'valid'); hw = np.median(np.hstack([view(mid - l, k), view(r - mid, k)]), 1); hw = np.convolve(np.pad(hw, 1, 'edge'), np.ones(3) / 3, 'valid')
        wide = np.median(hw)
        for i in range(len(l)):
            if ok[i] and r[i] - l[i] < 3.2 * wide and hw[i] < 1.6 * wide: al[y0 + i] = np.clip(hw[i] + .5 - np.abs(X - mid[i]), -.5, .5)
    return al
def solid(name, im, spec):
    """im: RGBA, tip up. Returns corners (x across, z along, y thickness, in metres with the grip at 0), triangles, corners of the picture, part of each triangle."""
    words, size, parts = spec; full = np.asarray(im); H0, W0 = full.shape[:2]; k = 1 if H0 < 700 else 2; a = np.asarray(im.resize((W0 // k, H0 // k), Image.BOX)).astype(np.float32); H, W = a.shape[:2]; pad = 4; al = np.pad(a[..., 3], pad) / 255. - .5; H += 2 * pad; W += 2 * pad; L, hand = float(size[0]), float(size[1]) / 100; top, low = L * hand, L * (hand - 1); m = (top - low) / (H - 2 * pad) # metres per point
    al = straight(al, [q for q in parts if q[0] in ('haft', 'rod')], pad, H); inside = al > 0; u = balloon(inside, 900); cx = W / 2; Y, X = np.mgrid[:H, :W].astype(np.float32); row = (Y - pad) / (H - 2 * pad) * 100; K = np.full((H, W), 1., np.float32); wall = np.full((H, W), .5, np.float32); boxy = np.zeros((H, W), bool); C = np.full((H, W), 9., np.float32); zone = np.zeros((H, W), np.int8); extra = np.zeros((H, W), np.float32); spins = []; ax = np.abs(X - cx) * m
    for p in parts: # kind from to numbers
        kind, y0, y1 = p[0], float(p[1]), float(p[2]); n = [float(q) for q in p[3:]]; s = (row >= y0) & (row < y1)
        if kind == 'blade': wall[s] = .5 if n and n[0] >= .7 else 0; K[s] = n[0] if n else .25; C[s] = n[1] if len(n) > 1 else .012; zone[s] = 1 # flat, sharp all round
        elif kind == 'guard': K[s] = n[0] if n else .75; C[s] = n[1] if len(n) > 1 else .022; zone[s] = 1
        elif kind == 'knob': K[s] = n[0] if n else 1.; C[s] = n[1] if len(n) > 1 else .05; zone[s] = 1
        elif kind == 'axe': # thick beside the haft, thin at the edge: half width of the socket, thickness there, reach
            w, t0, far = n[0], n[1], n[2]; q = s & (ax > w); K[q] = .55; wall[q] = 0; f = np.clip((ax - w) / (far - w), 0, 1); C[q] = (t0 * (1 - f) ** .8 + .0045)[q]; C[s & (ax <= w)] = n[3] if len(n) > 3 else 9.; zone[s] = 1
        elif kind == 'block': C[s] = n[0]; zone[s] = 1; boxy |= s & ((ax > .055) | (row > y0 + (y1 - y0) * .25)); wall[s] = .8
        elif kind == 'ball': # centre row, radius, then how often its sides are turned around the haft
            cy = pad + n[0] / 100 * (H - 2 * pad); d = np.hypot(X - cx, Y - cy) * m; an = np.degrees(np.arctan2(Y - cy, X - cx)).astype(int) % 360; far_ = np.zeros(360); np.maximum.at(far_, an[inside & s], d[inside & s]); q_ = far_[(np.arange(360) < 60) | (np.arange(360) > 120)]; r = float(np.percentile(q_[q_ > 0], 22)); wall[s] = .8; extra = np.where(s, np.sqrt(np.maximum(r * r - d * d, 0)), extra); K[s] = 1.; C[s] = .035; zone[s] = 1; spins.append((s & (d > r * 1.02), int(n[2]), .9 if len(n) < 4 else n[3]))
        elif kind == 'fins': # share of the outline that is core, number of planes
            for y in range(H):
                if s[y].any(): on = np.nonzero(inside[y])[0]; r = (on[-1] - on[0]) / 2 * n[0] * m if len(on) else 0; extra[y] = np.where(s[y], np.sqrt(np.maximum(r * r - ax[y] ** 2, 0)), extra[y])
            K[s] = .5; C[s] = .010; zone[s] = 1; spins.append((s, int(n[1]), 1.))
        elif kind == 'turn': spins.append((s, int(n[0]), n[1] if len(n) > 1 else 1.)); K[s] = .8; C[s] = .02
        elif kind == 'rod': K[s] = n[0] if n else 1.; C[s] = n[1] if len(n) > 1 else 9.
        elif kind == 'log': # lies across the haft, its ends sawn off flat
            on = np.nonzero((inside & s & (ax > .10)).any(1))[0]; yc, r = (on[0] + on[-1]) / 2, (on[-1] - on[0]) / 2 + .5; extra = np.where(s, np.minimum(np.sqrt(np.maximum(r * r - (Y - yc) ** 2, 0)) * m, 1.7 * np.sqrt(u) * m), extra)
        elif kind == 'head': zone[s] = 1
        elif kind == 'haft': zone[s] = 0
        elif kind == 'dome': r = np.sqrt(((X - cx) / (W / 2 - pad)) ** 2 + ((Y - H / 2) / (H / 2 - pad)) ** 2); extra = n[0] * (1 - np.clip(r, 0, 1) ** 2) + n[1]; zone[:] = 1
    K = fblur(K, 2); C = np.minimum(fblur(np.minimum(C, .08), 2), np.minimum(C, .08) * 1.4); t = K * np.sqrt(u) * m; t = C * (1 - np.exp(-t / np.maximum(C, 1e-5) * 1.15)) if words and 'soft' in words else np.where(C > .079, t, C * np.tanh(t / np.maximum(C, 1e-5))); g1_, g0_ = np.gradient(fblur(u, 1)); near_ = u / (np.hypot(g1_, g0_) + .5) * m; b_ = np.clip(near_ / .024, 0, 1); t = np.where(boxy, np.minimum(C, .0799) * 0 + C * np.sqrt(b_ * (2 - b_)), t); flat = t.copy(); dome = parts and parts[0][0] == 'dome'
    if dome: rim = np.clip(fblur(near_, 1) / .020, 0, 1); t = np.where(inside, extra * 1., 0) * np.sqrt(np.clip(rim * (2 - rim), 0, 1))
    else: t = np.maximum(t, np.where(inside, extra, 0))
    tm = t / m; field = np.where(inside, np.maximum(al, .02), np.minimum(al, -.02)); step = 2 if W * H < 90000 else 3 if W * H < 500000 else 4
    if min(W, H) < 90: step = 1
    us = fblur(np.sqrt(u), 2); out = []; tl = fblur(t, .6 if step < 3 else 1)
    def normals(f):
        s = (f * 1.) ** 2 / m; gy, gx = np.gradient(s, m); return -gx / 2, -gy / 2, f / m * 1. # of the square of the thickness: round to the very rim
    def add(f, sel, turn, back, budget):
        ins = np.where(sel, field, -1.); V, T = grid(f / m, ins.astype(np.float32), step, 0, 0)
        if len(T) == 0: return
        rim = V[:, 2] <= 0; n = len(V); B = V.copy(); B[:, 2] *= -1; mp = np.where(rim, np.arange(n), np.arange(n) + n); VV = np.vstack([V, B]); TT = np.vstack([T, mp[T][:, ::-1]]); used = np.unique(TT); r = -np.ones(len(VV), np.int64); r[used] = np.arange(len(used)); VV = VV[used]; TT = r[TT]; VV, TT = simpler(VV, TT, budget, .45)
        nx, ny, nz = normals(f); out.append((VV, TT, nx, ny, nz, turn, back))
    if dome: add(t, inside, 0., 1, 4200)
    else: add(tl, inside, 0., 0, 4600)
    for sel, n, thin in spins:
        f = flat.copy(); sel = sel & inside
        for i in range(1, n): add(f * 1., sel, np.pi * i / n, 0, 700)
    where = [q for q in parts if q[0] in ('guard', 'turn', 'axe', 'block', 'log', 'ball', 'fins')] or [['', 50, 50]]; q = where[0]; mid = (float(q[1]) + float(q[2])) / 2 if q[0] != 'ball' else float(q[3]); gy_ = int(np.clip(pad + mid / 100 * (H - 2 * pad), 0, H - 1)); anchor = (top - mid / 100 * L, float(t[gy_, int(cx)]))
    P = []; N = []; UV = []; Z = []; I = []; base = 0
    for VV, TT, nx, ny, nz, turn, back in out:
        c = np.cross(VV[TT[:, 1]] - VV[TT[:, 0]], VV[TT[:, 2]] - VV[TT[:, 0]]); side = np.where(VV[TT].mean(1)[:, 2] >= 0, 1, -1); mid = VV[TT].mean(1); zi = zone[np.clip(mid[:, 1].astype(int), 0, H - 1), np.clip(mid[:, 0].astype(int), 0, W - 1)]; key = TT * 4 + (side[:, None] > 0) * 2 + zi[:, None]; uq, inv = np.unique(key, return_inverse=True); inv = inv.reshape(-1, 3); v = uq // 4; sg = np.where(uq & 2, 1., -1.); p = VV[v]; xi = np.clip(np.round(p[:, 0]).astype(int), 0, W - 1); yi = np.clip(np.round(p[:, 1]).astype(int), 0, H - 1)
        gy0, gx0 = np.gradient(us); dx, dy = gx0[yi, xi], gy0[yi, xi]; ln = np.hypot(dx, dy) + 1e-9; dx, dy = dx / ln, dy / ln; th = np.abs(p[:, 2]); run = th.copy(); up = np.ones(len(p), bool)
        for q_ in range(1, 90): w_ = tm[np.clip((p[:, 1] + dy * q_).astype(int), 0, H - 1), np.clip((p[:, 0] + dx * q_).astype(int), 0, W - 1)]; up &= w_ >= run - .15; run = np.where(up, np.maximum(run, w_), run)
        off = np.clip(wall[yi, xi] * run - th, 0, 90) * (1.1 if not dome else 0); uvx, uvy = p[:, 0] + dx * off, p[:, 1] + dy * off
        px = (p[:, 0] + .5 - cx) * m; pz = low + (H - pad - (p[:, 1] + .5)) * m; py = p[:, 2] * m; ex, ey, ez = nx[yi, xi], -ny[yi, xi], np.maximum(nz[yi, xi], 1e-4); l = np.sqrt(ex * ex + ey * ey + ez * ez) + 1e-9; ex, ey, ez = ex / l, ey / l, ez / l * sg
        if dome: # the back of a shield is hollow
            b = sg < 0; py = np.where(b, np.abs(py) - .016 * np.clip(np.abs(py) / .032, 0, 1), py); ex = np.where(b, -ex, ex); ey = np.where(b, -ey, ey)
        if turn: q = px * np.cos(turn) - py * np.sin(turn); py = px * np.sin(turn) + py * np.cos(turn); px = q; q = ex * np.cos(turn) - ez * np.sin(turn); ez = ex * np.sin(turn) + ez * np.cos(turn); ex = q
        g3 = np.stack([py, px, pz], 1); n3 = np.stack([ez, ex, ey], 1); fc = np.cross(g3[inv[:, 1]] - g3[inv[:, 0]], g3[inv[:, 2]] - g3[inv[:, 0]]); inv = np.where(((fc * n3[inv].sum(1)).sum(1) < 0)[:, None], inv[:, ::-1], inv); P.append(g3); N.append(n3); UV.append(np.stack([(uvx + .5 - pad) * k, (uvy + .5 - pad) * k], 1)); Z.append((uq & 1) | (2 if dome else 0) * (sg < 0)); I.append(inv + base); base += len(uq)
    return np.concatenate(P), np.concatenate(N), np.concatenate(UV), np.concatenate(Z), np.concatenate(I), np.asarray(Image.fromarray(zone[pad:H - pad, pad:W - pad].astype(np.uint8) * 255).resize((W0, H0), Image.BILINEAR)) / 255., anchor
def ramp(v, a, b): q = np.clip((v - a) / (b - a), 0, 1); return q * q * (3 - 2 * q)
def light(name, f, L, sat):
    """Where the picture shows light: flames and molten cracks, runes, magic stones, the brightest edges of ice. Everything else stays dark."""
    set_ = name.split('_')[0]; r, g, b = f[..., 0], f[..., 1], f[..., 2]; al = np.clip(f[..., 3] / 255., 0, 1); thin = L - fblur(L * al, 9) / np.maximum(fblur(al, 9), .05); out = np.zeros(L.shape, np.float32)
    hot = ramp(sat, .58, .74) * ramp(r, 165, 220) * ramp(r - g, 25, 55) # molten orange; bronze and wood are never as pure
    if set_ == 'fire':
        near = np.clip(fblur(hot, 5) * 2.6, 0, 1); yellow = ramp(r, 228, 248) * ramp(r - b, 78, 115) * (near if name.startswith('fire_shield') else 1) # a polished boss is not a flame
        pale = ramp(r, 205, 240) * ramp(r - b, 60, 110) * near; red = ramp(sat, .66, .80) * ramp(r, 105, 190) * ramp(r - g, 52, 88) * .6; out = np.maximum.reduce([hot * (.55 + .45 * ramp(g, 70, 170)), pale, yellow, red])
    elif set_ == 'dark':
        cool = np.maximum(ramp(np.minimum(g, b) - r, 14, 60), ramp(b - g, 18, 56) * ramp(r - g, -12, 22)); rune = cool * ramp(L, 90, 150) * ramp(thin, 3, 26); stone = cool * ramp(L, 115, 170) * ramp(sat, .24, .46); fire = ramp(r - g, 38, 66) * ramp(r - b, 70, 115) * ramp(r, 150, 210) * (.35 + .65 * ramp(thin, 6, 28)); ember = ramp(sat, .58, .75) * ramp(r, 95, 150) * .35 * np.clip(fblur(fire, 12) * 5, 0, 1); out = np.maximum.reduce([rune, stone * .8, cool * ramp(L, 80, 150) * .36, fire, ember])
        if name.startswith('dark_hammer'): h = L.shape[0] * 26 // 100; out[:h] = np.maximum(out, ramp(thin, 34, 60) * ramp(L, 160, 200))[:h]
    elif set_ == 'ice':
        cyan = ramp(np.minimum(g, b) - r, 14, 50); rune = ramp(thin, 14, 34) * ramp(L, 168, 205) * ramp(np.minimum(g, b) - r, 22, 48); out = np.maximum(np.maximum(cyan * (.07 + .16 * ramp(L, 170, 225)), rune if name.split('_')[1] in ('greatsword', 'spear') else rune * .45), ramp(L, 226, 246) * .30)
    elif set_ == 'diamond': out = ramp(L, 236, 252) * .25
    if name.split('_')[1] == 'staff': H, W = L.shape; Y, X = np.mgrid[:H, :W]; out = np.maximum(out, np.clip((.036 * H - np.hypot(X - W / 2, Y - .0823 * H)) / 6, 0, 1) * .8) # the stone of a staff
    return fblur(np.clip(out, 0, 1) * al, 1)
def masks(name, full, zone):
    """Second picture: slope of the relief across and along (128 = none), how much a pixel takes the colour of another material, shine. The glow goes into the alpha of the first."""
    f = full.astype(np.float32); L = lum(f); al = f[..., 3] > 128; hi = np.clip(L - fblur(L, 14), -60, 60) + .45 * (L - fblur(L, 3)); hi = fblur(hi, 1.); gy, gx = np.gradient(hi); mx = f[..., :3].max(2); mn = f[..., :3].min(2); sat = (mx - mn) / np.maximum(mx, 1); set_ = name.split('_')[0]; r, g, b = f[..., 0], f[..., 1], f[..., 2]
    glow = light(name, f, L, sat)
    if set_ in ('iron', 'stone'): mask = np.clip((.30 - sat) / .12, 0, 1)
    elif set_ == 'dark': mask = np.clip((.42 - sat) / .15, 0, 1) * (1 - glow)
    elif set_ == 'diamond': mask = np.clip((b - r + 14) / 16, 0, 1)
    elif set_ == 'gold': mask = np.clip((r - b - 18) / 22, 0, 1) * np.clip((g / np.maximum(r, 1) - .56) / .1, 0, 1)
    else: mask = np.ones(L.shape, np.float32)
    brown = np.clip((sat - .20) / .1, 0, 1) * np.clip((r - b - 12) / 14, 0, 1) if set_ != 'gold' else np.clip((sat - .5) / .1, 0, 1) * np.clip((.45 - g / np.maximum(r, 1)) / .1, 0, 1); mask = mask * zone + brown * (1 - zone) # the haft takes the colour of its wood, never that of its rivets
    shine = {'wood': .06, 'stone': .10, 'iron': .55, 'gold': .75, 'diamond': .85, 'ice': .80, 'dark': .40, 'fire': .16}.get(set_, .2) * np.clip(.35 + (L - 70) / 150, .25, 1); shine = np.where(mask > .5, shine, np.minimum(shine, .25)) if set_ in ('iron', 'stone', 'gold', 'diamond') else shine
    q = np.stack([128 + np.clip(gx * 5., -120, 120), 128 + np.clip(gy * 5., -120, 120), mask * 255, shine * 255], -1); w = lambda s: float((L * s).sum() / max(s.sum(), 1) / 255) if s.sum() > 50 else .45; return np.clip(q, 0, 255).astype(np.uint8), (glow * 255).astype(np.uint8), w(mask * al * (zone > .5)), w(mask * al * (zone <= .5))
def pack(sizes):
    """Shelves: tall ones first. Returns sheet, x, y for each and the number of sheets."""
    order = sorted(range(len(sizes)), key=lambda i: -sizes[i][1]); place = [None] * len(sizes); shelves = []; tops = [0]
    for i in order:
        w, h = sizes[i][0] + 16, sizes[i][1] + 16; best = None
        for s in shelves:
            if s[2] >= h and s[3] + w <= SHEET and (best is None or s[2] < best[2]): best = s
        if best is None:
            for k in range(len(tops)):
                if tops[k] + h <= SHEET: best = [k, tops[k], h, 0]; tops[k] += h; break
            else: tops.append(h); best = [len(tops) - 1, 0, h, 0]
            shelves.append(best)
        place[i] = (best[0], best[3] + 8, best[1] + 8); best[3] += w
    return place, len(tops)
def main():
    src, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True); tab = table(); names = [n for n in tab if os.path.exists(os.path.join(src, n + '.png'))]; miss = [n for n in tab if n not in names]
    if miss: print('no picture for', *miss)
    ims = [Image.open(os.path.join(src, n + '.png')).convert('RGBA') for n in names]
    ims = [q.transpose(Image.FLIP_LEFT_RIGHT) if 'flip' in tab[n][0] else q for q, n in zip(ims, names)]
    code = open(__file__, 'rb').read(); keep = os.path.join(src, '..', 'solid-cache'); os.makedirs(keep, exist_ok=True)
    def work(i):
        f = os.path.join(keep, hashlib.sha1(code + repr(tab[names[i]]).encode() + names[i].encode() + ims[i].tobytes()).hexdigest())
        if os.path.exists(f): return pickle.load(open(f, 'rb'))
        s = solid(names[i], ims[i], tab[names[i]]); q = (s, masks(names[i], np.asarray(ims[i]), s[5])); pickle.dump(q, open(f, 'wb'), 4); return q
    work(0)
    with ThreadPoolExecutor(14) as ex: both = list(ex.map(work, range(len(names)))); S = [q[0] for q in both]; M = [q[1] for q in both]
    sizes = [(((q.width + 3) // 2) * 2, ((q.height + 3) // 2) * 2) for q in ims]; place, n = pack(sizes); A = [np.zeros((SHEET, SHEET, 4), np.uint8) for _ in range(n)]; B = [np.zeros((SHEET // 2, SHEET // 2, 4), np.uint8) for _ in range(n)]
    for q in B: q[...] = (128, 128, 0, 0)
    with open(os.path.join(out, 'gear.bin'), 'wb') as f:
        f.write(struct.pack('<ii', n, len(names)))
        for i, nm in enumerate(names):
            s, x, y = place[i]; a = np.asarray(ims[i]); h, w = a.shape[:2]; q = np.dstack([a[..., :3], M[i][1]]); e = np.pad(q, ((8, 8), (8, 8), (0, 0)), 'edge'); A[s][y - 8:y + h + 8, x - 8:x + w + 8] = e; mk = np.pad(M[i][0], ((8, 8), (8, 8), (0, 0)), 'edge'); mk = mk[:mk.shape[0] // 2 * 2, :mk.shape[1] // 2 * 2].astype(np.uint16); mk = ((mk[::2, ::2] + mk[1::2, ::2] + mk[::2, 1::2] + mk[1::2, 1::2]) // 4).astype(np.uint8); hy, hx = (y - 8) // 2, (x - 8) // 2; t = B[s][hy:hy + mk.shape[0], hx:hx + mk.shape[1]]; t[...] = mk[:t.shape[0], :t.shape[1]]
            P, N, UV, Z, I = S[i][:5]; b = nm.encode(); f.write(struct.pack('<i', len(b)) + b + struct.pack('<iiiffff', s, len(P), len(I) * 3, M[i][2], M[i][3], *S[i][6])); f.write(np.concatenate([P, N, (UV + [x, y]) / SHEET], 1).astype('<f4').tobytes()); f.write(Z.astype('u1').tobytes()); f.write(I.astype('<i4').tobytes())
    with ThreadPoolExecutor(8) as ex:
        for i in range(n): ex.submit(Image.fromarray(A[i]).save, os.path.join(out, 'gear%d.png' % i), compress_level=4); ex.submit(Image.fromarray(B[i]).save, os.path.join(out, 'gear%dm.png' % i), compress_level=4)
    if len(sys.argv) > 3:
        for i, nm in enumerate(names): a = np.asarray(ims[i]).astype(np.float32); g = M[i][1][..., None] / 255.; q = np.clip(np.concatenate([a[..., :3] * (a[..., 3:] / 255), a[..., :3] * g * 1.1], 1), 0, 255); q = np.dstack([q, np.full(q.shape[:2], 255)]).astype(np.uint8); Image.fromarray(q).save(os.path.join(sys.argv[3], nm + '.png'), compress_level=1)
    print(len(names), 'pieces,', n, 'sheets,', sum(len(s[4]) for s in S), 'triangles')
if __name__ == '__main__': main()
