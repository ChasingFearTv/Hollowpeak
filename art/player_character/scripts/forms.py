"""The forms on the mannequins that are finer than the cage: bones, tendons, nails, folds. Heights in pixels of the sheets, above the plain surface.
Places are those of the drawing (x, f, h; arms hanging as in the sheets), n the normal there, loc the place in the hand (along, to the thumb, to the back) or foot
(along, outwards, height), fin the place on a finger or toe (along, side, up). big() is real geometry, fine() goes into the normal map and the colour."""
import numpy as np
import cage as G

def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def bump(x, y, a, b, s, t): return np.exp(-((x - a) / s) ** 2 - ((y - b) / t) ** 2)
def path(u, w, pts):
    """Signed distance (left of the way is +) and share of the way for a bent line."""
    pts = np.asarray(pts, float); L = np.linalg.norm(np.diff(pts, axis=0), axis=1); tot = L.sum(); best = np.full(u.shape, 1e9); sd, tt = np.zeros(u.shape), np.zeros(u.shape); go = 0
    for a, b, l in zip(pts, pts[1:], L):
        d = (b - a) / l; x, y = u - a[0], w - a[1]; t = np.clip(x * d[0] + y * d[1], 0, l); ex, ey = x - d[0] * t, y - d[1] * t; q = np.hypot(ex, ey); s = q < best; best = np.where(s, q, best); sd = np.where(s, np.where(d[0] * ey - d[1] * ex >= 0, q, -q), sd); tt = np.where(s, (go + t) / tot, tt); go += l
    return sd, tt
def curve(pts, n=10):
    """A soft line through the points (Catmull-Rom)."""
    p = np.asarray(pts, float); p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]]); o = []
    for i in range(1, len(p) - 2):
        for t in np.arange(n) / n: o.append(.5 * ((2 * p[i]) + (-p[i - 1] + p[i + 1]) * t + (2 * p[i - 1] - 5 * p[i] + 4 * p[i + 1] - p[i + 2]) * t * t + (-p[i - 1] + 3 * p[i] - 3 * p[i + 1] + p[i + 2]) * t ** 3))
    return np.array(o + [p[-2]])
def stroke(u, w, pts, wide, both=True):
    """A drawn line that swells in the middle and runs out at its ends."""
    d, t = path(u, w, curve(pts) if len(pts) > 2 else pts); k = np.sqrt(np.clip(np.sin(np.pi * np.clip(t, 0, 1)), 0, 1)) if both else np.sqrt(np.clip(1 - t, 0, 1)); k = np.maximum(k, .05); return np.exp(-(d / (wide * k)) ** 2) * smooth(0, .15, k)
def fold(u, w, pts, wide, high):
    """A fold of cloth: a ridge with its valley on the right of the way."""
    d, t = path(u, w, curve(pts)); k = np.clip(np.sin(np.pi * np.clip(t, 0, 1)), 0, 1) ** .6; q = wide * (.5 + .5 * k); return high * k * (np.exp(-(d / q) ** 2) - .85 * np.exp(-((d + 1.5 * q) / (.8 * q)) ** 2))

def hashed(i, j, k): n = (i * 73856093) ^ (j * 19349663) ^ (k * 83492791); n = (n ^ (n >> 13)) * 1274126177; n ^= n >> 16; return (n & 0xffff) / 32767.5 - 1
def noise(p, scale):
    """Soft noise from -1 to 1, scale: size of a cell (one number or three)."""
    q = p / np.asarray(scale, float) + 1000.5; i = np.floor(q).astype(np.int64); f = q - i; f = f * f * f * (f * (f * 6 - 15) + 10); o = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1): o = o + hashed(i[:, 0] + a, i[:, 1] + b, i[:, 2] + c) * np.abs(1 - a - f[:, 0]) * np.abs(1 - b - f[:, 1]) * np.abs(1 - c - f[:, 2])
    return o

KNUCKLES = ((.47, .134), (.492, .002), (.485, -.128), (.445, -.230))
def big(p, n, loc, fin, reg, dig, fem):
    """Forms of the real surface, the same on both sides."""
    x, f, h = np.abs(p[:, 0]), p[:, 1], p[:, 2]; D = np.zeros(len(p)); ahead, behind = smooth(.1, .6, n[:, 1]), smooth(.1, .6, -n[:, 1]); k = .75 if fem else 1.
    s = np.isin(reg, (G.CHEST, G.NECK)); D[s] += ((1.1 * stroke(x, h, [(3.5, 436.5), (10, 439.5), (19, 441), (27, 445)], 2.0) - .8 * bump(x, h, 0, 437, 3.2, 3.2) + .55 * k * stroke(x, h, [(3.6, 439), (7.5, 450), (11, 460)], 3.0)) * ahead)[s]
    if not fem: s = (reg == G.NECK); D[s] += (1.0 * bump(x, h, 0, 455, 3, 3.5) * ahead)[s]
    s = reg == G.ARM; out = np.sign(p[:, 0]) * n[:, 0]
    D[s] += (k * 1.9 * bump(x, h, 66, 375, 8, 13) * ahead + k * 1.7 * bump(x, h, 73, 384, 8, 16) * behind - .35 * k * bump(x, h, 79, 382, 9, 12) * smooth(0, .8, out) + 1.5 * bump(x, h, 82.5, 333, 5, 5.5) * behind - 1.1 * bump(x, h, 79, 337, 8, 4.5) * ahead + 1.5 * k * bump(x, h, 90, 318, 8, 12) * smooth(0, .6, out) + .9 * k * bump(x, h, 84, 315, 6, 13) * ahead - .6 * bump(x, h, 92, 290, 9, 9))[s]
    s = np.isin(reg, (G.LEG,)); D[s] += ((2.3 * bump(x, h, 37, 145, 6.5, 7) + 1.2 * bump(x, h, 38.5, 126, 4.5, 5) - 1.3 * bump(x, h, 27.5, 141, 4, 8) - 1.3 * bump(x, h, 47.5, 141, 4, 8) + 1.8 * k * bump(x, h, 29, 166, 6, 10) + 1.4 * k * bump(x, h, 47, 171, 6, 12) - .7 * k * bump(x, h, 38, 164, 3.5, 11) + .8 * bump(x, h, 42, 100, 2.6, 26)) * ahead + (-1.5 * bump(x, h, 38, 142, 7, 5) + 1.8 * k * bump(x, h, 32, 101, 7, 16) + 1.8 * k * bump(x, h, 50, 106, 7, 16) - .9 * k * bump(x, h, 41, 90, 3, 16) + .9 * k * bump(x, h, 29, 170, 5, 18) + .9 * k * bump(x, h, 47, 170, 5, 18)) * behind)[s]
    s = np.isin(reg, (G.FOOT, G.LEG)) & (h < 42); a, o, z = loc.T; side = np.sign(p[:, 0]) * n[:, 0]
    D[s] += (1.9 * bump(f, h, -8.5, 21, 4.6, 5) * smooth(.2, .7, side) + 1.9 * bump(f, h, -6.5, 24, 5, 5.2) * smooth(.2, .7, -side) - .9 * bump(f, h, -18, 25, 4, 7) * smooth(.2, .8, np.abs(side)))[s]
    s = (reg == G.HAND); a, t, d = loc.T; up = smooth(.0, .05, d); q = np.zeros(len(p))
    for ka, kt in KNUCKLES: q += 1.0 * bump(a, t, ka, kt, .045, .048) - .45 * bump(a, t, ka + .01, kt - .066, .05, .018)
    q = q * up * (dig == 0) + (.9 * bump(a, t, .22, .13, .10, .07) + .8 * bump(a, t, .24, -.16, .13, .06) - .9 * bump(a, t, .33, -.01, .09, .07)) * smooth(0, .05, -d) * (dig == 0)
    s2 = (dig > 0) & (dig < 10); q += s2 * smooth(-.3, .8, fin[:, 2]) * (.30 * np.exp(-((fin[:, 0] - .43) / .06) ** 2) + .18 * np.exp(-((fin[:, 0] - .715) / .055) ** 2)); D[s] += q[s]
    D += .35 * nail(fin, dig)
    return D
def nail(fin, dig):
    """1 on the nails."""
    t, s, u = fin.T; toe = dig > 10; c, r, w = np.where(toe, .72, .885), np.where(toe, .24, .115), np.where(toe, .58, .56); q = ((t - c) / r) ** 4 + (s / w) ** 4; return (dig > 0) * (u > .15) * smooth(1.35, .75, q)

def fine(p, n, loc, fin, reg, dig, fem):
    """Lines and small folds. Returns heights and, from 0 to 1, where a line is drawn in the colour."""
    sx, f, h = p.T; x = np.abs(sx); D, L = np.zeros(len(p)), np.zeros(len(p)); ahead, behind = smooth(.05, .5, n[:, 1]), smooth(.05, .5, -n[:, 1])
    def line(m, q, deep, dark): D[m] -= q * deep; L[m] = np.maximum(L[m], q * dark)
    m = np.flatnonzero(np.isin(reg, (G.CHEST, G.NECK))); X, H = x[m], h[m]
    line(m, stroke(X, H, [(3, 433.5), (9, 435.5), (18, 437)], 1.0) * ahead[m], .45, .34); line(m, stroke(X, H, [(4.5, 441), (7.5, 450), (10.5, 459)], 2.0) * ahead[m], .08, .08)
    m = np.flatnonzero(reg == G.ARM); X, H = x[m], h[m]; a = ahead[m]
    line(m, np.maximum(stroke(X, H, [(74, 337), (79, 332), (84, 332.5)], .7), stroke(X, H, [(79, 332), (80.5, 327), (80, 322)], .6) * .3) * a, .3, .26); line(m, stroke(X, H, [(78, 399), (76, 389), (72, 379)], 1.5) * a, .25, .10)
    line(m, np.maximum(stroke(X, H, [(77, 336), (82, 339), (87, 337)], .6), stroke(X, H, [(78, 329), (82.5, 327.5), (87, 330)], .6) * .6) * behind[m], .3, .26)
    m = np.flatnonzero(reg == G.LEG); X, H = x[m], h[m]; a, b = ahead[m], behind[m]
    line(m, np.maximum(stroke(X, H, [(29, 143), (31.5, 136.5), (37, 134), (42.5, 136), (45, 142)], 1.3), stroke(X, H, [(31, 152.5), (35, 155), (40, 154.5)], .9) * .4) * a, .16, .20)
    line(m, np.maximum(stroke(X, H, [(29, 143.5), (37, 141.5), (46, 144)], .7), stroke(X, H, [(32, 138), (38, 137), (44, 139)], .6) * .6) * b, .35, .26); line(m, stroke(X, H, [(41, 112), (41.5, 98), (42.5, 84)], 1.8) * b, .3, .09)
    m = np.flatnonzero(reg == G.FOOT); a, o, z = loc[m].T; up = smooth(2, 6, z); inner = np.sign(sx[m]) * n[m, 0]
    if len(m):
        q = np.zeros(len(m))
        for e, (e1, s1) in enumerate(((50, -11), (50, -3.4), (48.5, 2.4), (46.5, 7.4))): w, t = path(a, o, [(20, -2 + e * 1.5), (e1, s1)]); q += .45 * np.exp(-(w / 1.0) ** 2) * smooth(.05, .4, t) * smooth(1, .85, t)
        D[m] += q * up; line(m, np.maximum(stroke(f[m], h[m], [(-4, 27), (-3, 21), (-6.5, 15.5), (-11, 15)], 1.5), 0) * smooth(.3, .7, np.abs(inner)), .10, .10)
        t, s, u = fin[m].T; line(m, (dig[m] > 10) * (u > 0) * np.exp(-((t - .42) / .035) ** 2), .3, .35); line(m, smooth(2, .8, z) * np.maximum(stroke(a, o, [(44, -14), (38, -3), (42, 12)], .9), stroke(a, o, [(40, 1), (20, 3), (4, 2)], .8) * .6) * (dig[m] == 0), .3, .4)
    m = np.flatnonzero(reg == G.HAND); a, t, d = loc[m].T; palm, back = smooth(0, .04, -d), smooth(0, .04, d); g = dig[m]; ft, fs, fu = fin[m].T
    if len(m):
        q = np.zeros(len(m)); body = g == 0
        for ka, kt in KNUCKLES: w, s = path(a, t, [(.10, kt * .35), (ka - .03, kt)]); q += .50 * np.exp(-(w / .013) ** 2) * smooth(.15, .5, s) * smooth(1, .85, s)
        D[m] += q * back * body
        for pts, w, k in (([(.45, .20), (.43, .06), (.475, -.06), (.50, -.15)], .010, 1), ([(.40, .205), (.36, .07), (.33, -.08), (.31, -.22)], .010, .9), ([(.41, .20), (.33, .09), (.20, .045), (.07, .06)], .011, 1)): line(m, stroke(a, t, pts, w) * palm * body, .35, .42 * k)
        line(m, np.exp(-((a - .015) / .009) ** 2) * palm * body, .35, .5)
        fing = (g > 0) & (g < 5); joints = lambda c, w: np.exp(-((ft - c) / w) ** 2)
        line(m, (fing * np.maximum(joints(.43, .014), joints(.715, .012)) + (g == 5) * joints(.53, .018)) * smooth(.1, -.5, fu), .12, .30); line(m, fing * np.maximum.reduce([joints(.405, .010), joints(.435, .010), joints(.465, .010) * .8, joints(.71, .010), joints(.73, .010) * .7]) * smooth(.25, .8, fu) * smooth(.75, .4, np.abs(fs)), .22, .24); line(m, (g == 5) * np.maximum(joints(.51, .013), joints(.55, .013)) * smooth(.25, .8, fu) * smooth(.75, .4, np.abs(fs)), .22, .24)
    m = np.flatnonzero(dig > 0); q = nail(fin[m], dig[m]); line(m, np.clip(q * (1 - q) * 4, 0, 1), .22, .32)
    return D, L
