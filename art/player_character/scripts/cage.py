"""The control cage of the Hollowpeak mannequins, drawn in pixels of the reference sheets and made only of quads.

One definition gives both bodies: same vertices in the same order, only their places differ. A point is (x, f, h): x to the side (+ is the character's
left), f forward from the body's axis (x = 684 in the LEFT SIDE view), h up from the lowest line of the grid (y = 668). The
soles are drawn 13 pixels below that line in every view, so the ground is h = -13. See build_mannequins.py for what follows."""
import numpy as np

LIFT = 13.0                  # from the ground to the lowest line of the grid
PX = 1.735 / (560.0 + LIFT)  # metres for one pixel: soles y = 681, crown line y = 108 (with hair) is 1.735 m
# regions of the surface, each one ends at a clean loop of edges
HEAD, SCALP, EAR, LIPS, MOUTH, NECK, CHEST, TANK, SHORTS, ARM, HAND, LEG, FOOT, NAIL = range(14)
REGIONS = ['HEAD', 'SCALP', 'EAR', 'LIPS', 'MOUTH', 'NECK', 'CHEST', 'TANK', 'SHORTS', 'ARM', 'HAND', 'LEG', 'FOOT', 'NAIL']


def unit(v): v = np.asarray(v, float); return v / np.linalg.norm(v)
def lerp(a, b, t): return a + (b - a) * t


class Cage:
    """Half a body, x >= 0; whole() mirrors it."""
    def __init__(s): s.v, s.a, s.q, s.r, s.c, s.d, s.loops, s.arm = [], [], [], [], [], [], {}, {}
    def add(s, p): s.v.append(np.asarray(p, float)); s.a.append(np.zeros(6)); return len(s.v) - 1
    def many(s, ps): return [s.add(p) for p in ps]
    def quad(s, a, b, c, d, r, chart=None, digit=0): s.q.append((a, b, c, d)); s.r.append(r); s.c.append(chart or REGIONS[r].lower()); s.d.append(digit)
    def strip(s, A, B, r, closed=False, skip=(), chart=None, digit=0):
        """chart: name of the piece of the texture, or a function from the number of the face to one. Names that end in * are a piece of their own on each side."""
        n = len(A)
        for i in range(n if closed else n - 1):
            if i in skip: continue
            j = (i + 1) % n; s.quad(A[i], A[j], B[j], B[i], r, chart(i) if callable(chart) else chart, digit)
    def whole(s):
        V = np.array(s.v); mid = np.abs(V[:, 0]) < 1e-6; V[mid, 0] = 0; n = len(V); to = np.arange(n); k = n; extra = []
        for i in range(n):
            if not mid[i]: to[i] = k; k += 1; extra.append(V[i] * [-1, 1, 1])
        Q = np.array(s.q); M = to[Q][:, ::-1]; L = {a: list(b) for a, b in s.loops.items()}
        V, Q, N = np.concatenate([V, np.array(extra)]), np.concatenate([Q, M]), {a: [int(to[i]) for i in b] for a, b in L.items()}
        A = np.array(s.a); A = np.concatenate([A, A[~mid]]); names = sorted(set(x + k for x in s.c for k in (('L', 'R') if x.endswith('*') else ('',)))); ch = np.array([names.index(x + (k if x.endswith('*') else '')) for k in 'LR' for x in s.c])
        used = np.unique(Q); at = np.full(len(V), -1); at[used] = np.arange(len(used))      # corners in the middle of openings are not needed
        return dict(v=V[used], q=at[Q], region=np.array(s.r + s.r), chart=ch, charts=names, digit=np.array(s.d + s.d), loc=A[used], left={a: [int(at[i]) for i in b] for a, b in L.items()}, right={a: [int(at[i]) for i in b] for a, b in N.items()})


def sup(th, w, ff, fb, fc, n):
    """A point of a rounded cross-section: th 0 ahead, 90 to the side, 180 behind."""
    t = np.radians(th); a, c = abs(np.sin(t)), np.cos(t); return w * a ** (2 / n), fc + (ff - fc if c >= 0 else fc - fb) * np.sign(c) * abs(c) ** (2 / n)


def ring(hf, hs, hb, w, ff, fb, fc, n=2.35, th=None):
    th = np.arange(9) * 22.5 if th is None else th; o = []
    for t in th:
        x, f = sup(t, w, ff, fb, fc, n); k = np.sin(np.radians(t)) ** 2; o.append([0 if t in (0, 180) else x, f, lerp(hf if t <= 90 else hb, hs, k)])
    return np.array(o)


FEM = lambda v: v == 'female'

# heights ahead, at the side, behind; half width; front, back and middle of the section
TORSO = {
    'male': [
        (265, 279, 262, 53.2, 41.5, -27.0, 5), (277, 287, 276, 51.8, 44.3, -28.5, 6), (290, 294, 290, 50.2, 44.3, -26.8, 8), (304, 304, 304, 47.5, 45.3, -23.5, 10),
        (317, 317, 317, 46.8, 46.8, -25.0, 10), (331, 331, 331, 43.0, 45.3, -25.0, 9), (346, 346, 346, 43.0, 45.8, -26.0, 8), (361, 360, 361, 45.0, 46.8, -27.5, 5),
        (377, 374, 376, 48.0, 47.5, -30.5, -1), (392, 397, 394, 46.5, 46.0, -33.5, -4), (405, 421, 411, 44.3, 42.5, -34.8, -5), (414, 445, 426, 42.0, 39.0, -34.0, -5),
        (420, 447.3, 435, 34.5, 36.0, -31.8, -4), (426, 449.6, 442, 27.5, 32.3, -28.5, -3), (437, 452.8, 448, 22.0, 25.5, -24.8, -1), (446, 457, 454.5, 18.4, 20.5, -21.0, 0)],
    'female': [
        (265, 279, 262, 57.6, 41.0, -29.5, 4), (277, 287, 276, 55.6, 43.8, -31.0, 5), (290, 294, 290, 53.2, 43.8, -29.0, 7), (304, 304, 304, 49.8, 44.8, -24.5, 10),
        (317, 317, 317, 49.0, 46.4, -25.0, 10), (331, 331, 331, 42.0, 44.0, -24.5, 9), (346, 346, 346, 40.3, 43.8, -25.5, 8), (361, 360, 361, 42.0, 45.0, -27.0, 5),
        (377, 374, 376, 45.7, 46.5, -29.5, -1), (392, 397, 394, 44.3, 45.0, -32.0, -4), (405, 421, 411, 42.3, 41.0, -33.0, -5), (414, 445, 426, 40.3, 37.5, -32.5, -5),
        (420, 447.3, 435, 33.5, 34.8, -30.5, -4), (426, 449.6, 442, 27.0, 31.5, -27.5, -3), (437, 452.8, 448, 21.5, 25.0, -24.0, -1), (446, 457, 454.5, 17.9, 20.0, -20.5, 0)]}
WAIST, ARMPIT, SHOULDER, NECKLINE, NECKBASE = 3, 8, 11, 13, 15

# the arm in the FRONT view: outer and inner end of every loop (x, h), then half depth and middle of the depth
ARMS = [((57, 441.5), (50.6, 371), 19.2, -3.6), ((69, 429), (52.8, 366.5), 18.3, -4.6), ((74.6, 408), (55.2, 361.5), 16.8, -5.5), ((79, 384), (59, 355.5), 15.3, -6),
        ((84, 364), (63, 348), 14.3, -6), ((90, 347.5), (66.3, 339.5), 13.3, -6), ((94.8, 337), (67.6, 329.5), 13.3, -5.5), ((98.3, 326), (69.8, 318.5), 14.0, -4),
        ((101, 312), (74.6, 305), 13.2, -1.8), ((103.6, 296.5), (80.3, 290), 11.6, .5), ((105.8, 284), (86.3, 278.8), 10.2, 2.2), ((107.2, 274), (90.3, 269.3), 9.6, 3.5)]

# the same loops with the arms held out, measured on the T-pose of the second sheet: top and bottom end (x, h), half depth, middle of the depth
TEES = [((53.5, 445.2), (48.4, 376), 19.0, -3.8), ((60.5, 445.2), (50.3, 387.5), 18.6, -4.6), ((68, 443.4), (54.0, 399.0), 17.3, -5.4), ((76, 440.2), (61.8, 406.6), 15.6, -6), ((86.5, 437.3), (73, 409.3), 14.3, -6),
        ((98.5, 435.3), (88.5, 410.3), 13.3, -6), ((109.5, 435.2), (103.5, 411), 13.3, -5.6), ((121, 437), (117.5, 409.2), 14.0, -4.6), ((135.5, 436.2), (134, 410.3), 13.2, -3.2), ((151, 434.2), (151, 414), 11.6, -1.6), ((163, 433.6), (163, 415.3), 10.2, -.6), ((172.5, 433.2), (172.5, 415.9), 9.6, 0)]

# the leg: height inside and outside, inner and outer end, front and back
LEGS = {
    'male': [((235, 255), 2.3, 56.2, 40, -20.5), ((221, 228), 5.5, 57.6, 38.3, -18.5), ((206, 206), 9.3, 57.3, 35.7, -16.8), ((190, 190), 12.3, 56.3, 32.8, -15.5), ((172, 172), 15.5, 54.5, 28.8, -14),
             ((158, 158), 18, 53, 25.8, -13.3), ((148.5, 148.5), 19.5, 53, 24.6, -14), ((139, 139), 21.5, 53.8, 22.6, -16.5), ((129, 129), 23, 55.5, 18.6, -20), ((112, 112), 22.6, 58, 14, -25.5),
             ((93, 93), 23.6, 58.5, 10.9, -26.7), ((75, 75), 28.3, 56, 8.4, -23), ((58, 58), 32, 54.3, 6.8, -20), ((33.5, 33.5), 33.5, 54, 6.3, -19.9)],
    'female': [((235, 255), 2.3, 61.2, 40, -23.5), ((221, 228), 5.3, 61.6, 38.3, -20.5), ((206, 206), 9, 59.7, 35.7, -17.8), ((190, 190), 12, 57.8, 32.6, -16), ((172, 172), 15.3, 55, 28.5, -14.3),
               ((158, 158), 18, 53, 25.5, -13.5), ((148.5, 148.5), 19.5, 52.8, 24.3, -14), ((139, 139), 21.5, 53.5, 22.2, -16.3), ((129, 129), 23, 55.3, 18.4, -19.8), ((112, 112), 22.8, 57.8, 13.8, -25.2),
               ((93, 93), 23.8, 58.2, 10.7, -26.4), ((75, 75), 28.6, 55.8, 8.2, -22.8), ((58, 58), 32.3, 54, 6.6, -19.8), ((33.5, 33.5), 33.8, 53.8, 6.1, -19.7)]}

# head: heights ahead, at the side, behind; half width, front, back
SKULL = [(462.3, 478.5, 478, 17.6, 25.0, -16.6), (465.6, 483, 485, 25.2, 39.6, -17.5), (472, 486.5, 489, 27.6, 40.8, -19.0), (479.5, 491, 493.5, 29.2, 42.6, -21.0), (486.5, 496, 498, 30.6, 43.5, -23.8),
         (494, 501, 503, 31.6, 44.2, -26.5), (502, 506.5, 509, 32.3, 44.5, -29.0), (510, 512, 515, 32.8, 45.0, -31.0), (520, 520, 522, 33.0, 45.6, -32.0), (534, 533, 532, 32.0, 44.0, -30.8),
         (542, 541.5, 540.5, 28.7, 39.0, -27.0), (549, 549, 548, 22.6, 30.5, -19.5), (554, 554, 553.5, 14.0, 20.0, -8.5)]
TH = np.array([0, 10, 21, 36, 57, 85, 110, 143, 180.]); EVEN = np.arange(9) * 22.5; ROUND = [2.1, 1.82, 2.0, 2.15, 2.25] + [2.35] * 8; FACE = [.35, .6, .85, 1, 1, 1, 1, 1, 1, .9, .7, .4, .1]; FC = 5
# edge of the eye from its middle, twelve points; the first sits at the inner lower corner of the opening in the face
EYE = np.array([(-5.4, -3.0), (-2.5, -4.0), (.7, -4.2), (3.9, -3.5), (6.3, -1.5), (7.7, 1.1), (6.0, 2.9), (3.0, 3.7), (-.4, 3.8), (-3.6, 3.0), (-6.1, 1.1), (-7.6, -1.3)])
EYE_AT = np.array([16.2, 506.0]); EYE_R = 13.5


def face_f(x, h):
    """How far ahead the plain face (without nose and eyes) is."""
    H = [s[0] for s in SKULL]; w, ff = np.interp(h, H, [s[3] for s in SKULL]), np.interp(h, H, [s[4] for s in SKULL]); return FC + (ff - FC) * max(0, 1 - (abs(x) / w) ** 2.35) ** (1 / 2.35)


EAR_IN = ([0.95, 1.1, 1.1, 1.025, 0.95, 0.95, 0.95, 0.95], 0.25)   # the first loop of the ear: how far inside its outline, how far out from the head
EYE_X = 12.6             # the ball sits nearer to the nose than the opening, so its front follows the turn of the face
def eye_mid(): return np.array([EYE_X, face_f(*EYE_AT) - 1.5 - np.sqrt(EYE_R ** 2 - (EYE_AT[0] - EYE_X) ** 2), EYE_AT[1]])


def head(c, neck, who):
    f = FEM(who); rows = []
    for k, (hf, hs, hb, w, ff, fb) in enumerate(SKULL):
        if f: w *= [.97, .965, .975, .985, 1, 1, 1, 1, 1, 1, 1, 1, 1][k]
        rows.append(ring(hf, hs, hb, w, ff, fb, FC * min(1, (k + 1) / 3), ROUND[k], lerp(EVEN, TH, FACE[k])))
    J, R = rows[0], rows[1:]                       # R[0] runs along the jaw, R[4] to R[7] hold the eye, R[1] to R[3] the mouth
    s = -.5 if f else 0
    R[5-1][0] = (0, 52.6 + s, 492.2); R[4][1] = (4.0, 46.2 + s, 490.8); R[3][0] = (0, 45.4, 486.6); R[3][1] = (4.3, 44.4, 486.4)
    R[5][0] = (0, 48.0 + s, 500.5); R[5][1] = (5.2, 44.3, 501.0); R[6][0] = (0, 45.4 + s / 2, 509.0); R[6][1] = (7.0, 44.2, 510.0); R[1][0][1] = 40.6; R[2][0][1] = 42.3
    for i in (1, 2, 3): R[7][i][1] += .5           # brow
    R[4][2][1] += .5; R[4][3][1] += .7             # cheek
    ids = [c.many(r) for r in [J] + R]; c.strip(neck, ids[0], NECK, chart=lambda i: 'neck' + ('_front' if i < 4 else '_back')); I = ids[1:]
    for k in range(len(ids) - 1):
        a = k - 1                                  # row of R below
        for i in range(8):
            if a in (4, 5, 6) and i in (1, 2, 3): continue          # eye
            if a in (1, 2) and i in (0, 1): continue                # mouth
            if a in (2, 3, 4) and i == 5: continue                  # ear
            scalp = a >= 8 or (a == 7 and i >= 4) or (a in (5, 6) and i >= 4) or (a in (0, 1, 2, 3, 4) and i >= 6)
            c.quad(ids[k][i], ids[k][i + 1], ids[k + 1][i + 1], ids[k + 1][i], (NECK if k == 0 else SCALP if scalp else HEAD), ('neck_front' if i < 4 else 'neck_back') if k == 0 else 'scalp' if a >= 8 or i >= 6 or (i == 5 and a >= 2) else 'face')
    # crown: sixteen corners closed with a grid of quads
    T = I[-1]; t = [c.v[i] for i in T]; m = [c.add((0, y, h)) for y, h in ((14.5, 556.2), (6, 557.3), (-2.5, 556.4))]; q = [c.add((6.6, y, h)) for y, h in ((13.5, 555.7), (6, 556.7), (-2, 555.8))]
    for a in ((T[0], T[1], q[0], m[0]), (m[0], q[0], q[1], m[1]), (m[1], q[1], q[2], m[2]), (m[2], q[2], T[7], T[8]), (T[1], T[2], T[3], q[0]), (q[0], T[3], T[4], q[1]), (q[1], T[4], T[5], q[2]), (q[2], T[5], T[6], T[7])): c.quad(*a, SCALP, 'scalp')
    # eye: a loop on the socket, the edge of the lids, and the edge turned inwards
    E = [I[4][1], I[4][2], I[4][3], I[4][4], I[5][4], I[6][4], I[7][4], I[7][3], I[7][2], I[7][1], I[6][1], I[5][1]]; O = EYE * ([1.06, 1.05] if f else [1, 1]); M = eye_mid()
    if f: O[5] += (.3, .5)
    def ball(p, up): d = np.hypot(p[0] - EYE_X, p[1] - EYE_AT[1]); return M[1] + np.sqrt((EYE_R + up) ** 2 - min(d, EYE_R * .93) ** 2)
    def loop(k, up, mix):
        o = []
        for p in O * k + EYE_AT: a, b = ball(p, up), face_f(*p); o.append((p[0], lerp(a, b, mix), p[1]))
        return c.many(o)
    e1, e2, e3 = loop(np.array([1.27, 1.5]), .9, .9), loop(1.05, 1.0, .12), loop(.97, .1, 0); [c.strip(x, y, HEAD, True, chart='face') for x, y in ((E, e1), (e1, e2), (e2, e3))]; c.loops['eye'] = e2
    # mouth: lips, the line between them and a small hollow behind it, so that the jaw can open
    B = [I[3][0], I[3][1], I[3][2], I[2][2], I[1][2], I[1][1], I[1][0]]; k = 1.0 if f else 0.0
    m1 = c.many([(0, 44.4 + .3 * k, 482.2 + .3 * k), (4.2, 43.9 + .3 * k, 482.5 + .3 * k), (7.9, 41.8, 480.9), (9.7, 40.6, 479.6), (7.9, 41.3, 478.0), (4.2, 43.0 + .3 * k, 476.9 - .3 * k), (0, 43.5 + .3 * k, 476.6 - .3 * k)])
    m2 = c.many([(0, 43.9 + .3 * k, 479.54), (4.2, 43.3 + .2 * k, 479.54), (7.4, 41.4, 479.53), (8.9, 40.5, 479.5), (7.4, 41.3, 479.47), (4.2, 43.2 + .2 * k, 479.46), (0, 43.8 + .3 * k, 479.46)])
    m3 = c.many([(0, 39.5, 480.0), (4, 39, 480.0), (7, 37.6, 479.9), (8, 37, 479.5), (7, 37.6, 479.1), (4, 39, 479.0), (0, 39.5, 479.0)])
    c.strip(B, m1, HEAD, chart='face'); c.strip(m1, m2, LIPS, chart='face'); c.strip(m2, m3, MOUTH); a, b = c.add((0, 36, 479.5)), c.add((4, 35.5, 479.5)); c.loops['lips'] = m2
    c.quad(m3[0], m3[1], b, a, MOUTH); c.quad(m3[1], m3[2], m3[3], b, MOUTH); c.quad(a, b, m3[5], m3[6], MOUTH); c.quad(b, m3[3], m3[4], m3[5], MOUTH)
    # ear: front edge upwards, then back edge downwards
    base = [I[2][5], I[3][5], I[4][5], I[5][5], I[5][6], I[4][6], I[3][6], I[2][6]]
    out = np.array([(1.8, 490.9), (3.6, 496), (4.2, 503.5), (1.6, 510.5), (-6.2, 512.2), (-10.3, 505.5), (-8.8, 496.5), (-3.0, 490.2)]); rim = np.array([30.4, 31.6, 32.8, 34.2, 37.0, 38.0, 35.0, 30.9]); mid = np.array([-2.5, 500.5])
    def ear(k, x): p = (out - mid) * np.reshape(k, (-1, 1)) + mid; return c.many([(x[i], p[i][0], p[i][1]) for i in range(8)])
    rows = [base, ear(EAR_IN[0], lerp(np.full(8, 30.3), rim, EAR_IN[1])), ear(1.0, rim - 1.3), ear(.97, rim + .5), ear(.74, rim - .5), ear(.55, rim - 3.0)]
    for a, b in zip(rows, rows[1:]): c.strip(a, b, EAR, True, chart='ear*')
    z = rows[-1]
    for i in range(3): c.quad(z[i], z[i + 1], z[6 - i], z[7 - i], EAR, 'ear*')


def tube4(c, base, rings, r, at, digit, chart):
    """A finger or toe: square loops, rounded later. rings: four points each (two above, two below), at: how far along each is. chart: pieces for the faces above and below."""
    last = base; which = lambda i: chart[0] if i != 2 else chart[1]
    for k, p in enumerate(rings):
        now = c.many(p); c.strip(last, now, r, True, chart=which, digit=digit); last = now
        for i, side, up in zip(now, (1, -1, -1, 1), (1, 1, -1, -1)): c.a[i][3:] = at[k], side, up
    c.quad(*last, r, chart[0], digit)


def finger(base, tip, n, r0, r1, at, curl, flat=.95, root=0.):
    """Loops of a finger from its root to its tip, bending towards -n by curl (radians) at its two joints."""
    ax = unit(tip - base); n = unit(n - ax * (n @ ax)); s = np.cross(n, ax); L = np.linalg.norm(tip - base); P = base.copy(); last = 0; o = []; a = 0.
    for t, k in at:
        a = root * (t > .25) + curl * ((t > .44) + (t > .72)); d = ax * np.cos(a) - n * np.sin(a); P = P + d * (t - last) * L; last = t; m = n * np.cos(a) + ax * np.sin(a); r = lerp(r0, r1, t) * k * .74
        o.append((P, m * r * flat, s * r))
    return o


def hand(c, wrist, who, tee):
    k = 60.0 * (.965 if FEM(who) else 1); W = np.mean([c.v[i] for i in wrist], 0); u = unit((.99, .05, -.05) if tee else (.175, .05, -.98)); n = np.array((.05, 0, 1) if tee else (.90, .44, .17)); n = unit(n - u * (n @ u)); t = np.cross(n, u); t = t if t[1] > 0 else -t; first = len(c.v)
    P = lambda a, b, d: W + (u * a + t * b + n * d) * k                                     # along the fingers, towards the thumb, towards the back of the hand
    def row(al, ac, th, drop):                                                               # five points on the back from the thumb's side, five in the palm
        e = [.60, .95, 1, .95, .62]; return c.many([P(al[i], ac[i], th * e[i] + drop) for i in range(5)] + [P(al[4 - i], ac[4 - i], -th * e[4 - i] * 1.02 + drop) for i in range(5)])
    order = [9, 0, 1, 2, 3, 4, 5, 6, 7, 8]; w = [wrist[i] for i in order]
    h1 = row([.11] * 5, [.172, .088, 0, -.088, -.165], .135, 0); h2 = row([.275, .28, .28, .275, .265], [.215, .105, -.01, -.125, -.225], .128, -.004); h3 = row([.43, .445, .45, .435, .405], [.205, .085, -.04, -.16, -.258], .104, .006)
    kn = row([.525, .548, .550, .525, .470], [.195, .072, -.066, -.187, -.270], .070, -.004)
    side = lambda i: 'hand_back*' if i in (0, 1, 2, 3, 4, 9) else 'palm*'; [c.strip(x, y, HAND, True, skip=(9,) if x is h1 else (), chart=side) for x, y in ((w, h1), (h1, h2), (h2, h3), (h3, kn))]
    D = kn[:5]; Q = kn[5:][::-1]; at = [(.20, 1.0), (.38, .97), (.45, 1.03), (.54, .96), (.69, .92), (.745, .95), (.82, .90), (.95, .68)]
    for i, (b0, b1, a0, a1, r0, r1) in enumerate([(.134, .176, .535, .925, .0580, .0495), (.002, .0, .55, .99, .0600, .0505), (-.128, -.166, .54, .925, .0565, .0480), (-.230, -.305, .495, .79, .0495, .0420)]):
        o = finger(P(a0, b0, .0), P(a1, b1, -.01), n, r0 * k, r1 * k, at, .16 if tee else (.38, .44, .50, .54)[i], root=.04 if tee else (.16, .22, .28, .32)[i]); g = [[p + m + s, p + m - s, p - m - s, p - m + s] for p, m, s in o]
        if (g[0][0] - g[0][1]) @ t < 0: g = [[a[1], a[0], a[3], a[2]] for a in g]
        tube4(c, [D[i], D[i + 1], Q[i + 1], Q[i]], g, HAND, [x[0] for x in at], i + 1, ('hand_back*', 'palm*'))
    # the thumb grows out of the side of the palm
    b = [h2[0], h1[0], h1[9], h2[9]]; path = [(.265, .262, -.030, .066), (.335, .318, -.050, .064), (.385, .350, -.058, .063), (.44, .380, -.062, .058), (.475, .397, -.063, .060), (.525, .418, -.063, .056), (.572, .436, -.062, .037)]; g = []
    for j, (a, d, e, r) in enumerate(path):
        q0, q1 = np.array(path[max(0, j - 1)][:2]), np.array(path[min(len(path) - 1, j + 1)][:2]); ax = q1 - q0; ax /= np.linalg.norm(ax); dist = np.array([ax[1], -ax[0]]); r *= .74
        C = P(a, d, e); S = (u * dist[0] + t * dist[1]) * r * k; N = n * r * .92 * k + S * .25; g.append([C + N + S, C + N - S, C - N - S, C - N + S])
    tube4(c, b, g, HAND, [.18, .36, .47, .60, .69, .85, .98], 5, ('hand_back*', 'palm*'))
    for i in range(first, len(c.v)): d = c.v[i] - W; c.a[i][:3] = d @ u / k, d @ t / k, d @ n / k
    for i in wrist: d = c.v[i] - W; c.a[i][:3] = d @ u / k, d @ t / k, d @ n / k


def foot(c, ank, who):
    first = len(c.v); O = np.array([43.8, -6.8]); yaw = np.radians(17); F, S = np.array([np.sin(yaw), np.cos(yaw)]), np.array([np.cos(yaw), -np.sin(yaw)]); k = .97 if FEM(who) else 1
    P = lambda a, s, h: (lambda q: (q[0], q[1], h - LIFT))(O + F * a * k + S * s * k)
    def row(T, B, hw, n=2.3, low=.4):
        o = []
        for i in range(12):
            p = np.radians((i - 1.5) * 30); a, b = np.cos(p), np.sin(p); a = np.sign(a) * abs(a) ** (2 / n); b = np.sign(b) * abs(b) ** (2 / n); m = (1 + a) / 2; o.append(P(lerp(B[0], T[0], m), b * hw, max(low, lerp(B[1], T[1], m))))
        return o
    R = [row((13.8, 38.5), (-14, 34), 11), row((18.3, 33), (-16.6, 20.5), 11.9), row((25.5, 28), (-17.2, 7.5), 12.6), row((33.5, 23), (-11.5, .4), 13.2), row((41.5, 18.6), (8, .4), 14.5, 2.6), row((48, 15), (29, .4), 16.6, 2.9)]
    last = ank
    top_ = lambda i: 'foot*' if i in (11, 0, 1, 2, 3, 4, 10) else 'sole*'
    for r in R: now = c.many(r); c.strip(last, now, FOOT, True, chart=top_); last = now
    # roots of the toes: six points above from the big toe outwards, six below
    a = [53.5, 53.6, 52.6, 50.6, 48.2, 44.8]; s = [-16.6, -6.3, -.2, 5.2, 10.2, 15.3]; hi = [8.6, 12.2, 11.2, 10.2, 9.0, 6.4]; lo = [1.6, .5, .5, .5, .5, 1.4]
    top = c.many([P(a[i], s[i], hi[i]) for i in range(6)]); bot = c.many([P(a[i] - 1.0, s[i] * .98, lo[i]) for i in range(6)])
    now = [top[1], top[2], top[3], top[4], top[5], bot[5], bot[4], bot[3], bot[2], bot[1], bot[0], top[0]]; c.strip(last, now, FOOT, True, chart=top_)
    for i, (a0, a1, s0, s1, r) in enumerate([(54, 65.5, -11.2, -10.0, 5.1), (53.5, 64.3, -3.2, -2.4, 3.35), (52, 61.4, 2.6, 3.2, 3.1), (50, 58.2, 7.9, 8.2, 2.95), (47, 54.3, 12.8, 12.6, 2.8)]):
        g = []
        for t, q, dh in ((.30, 1, .6), (.55, .98, .5), (.80, 1.02, 0), (.97, .68, -.1)):
            A, Z, h, e = lerp(a0, a1, t), lerp(s0, s1, t), r * 1.05 + dh, r * q * .76; lowh = max(.45, h - e * 1.25); g.append([P(A, Z - e, h + e * 1.22), P(A, Z + e, h + e * 1.22), P(A, Z + e, lowh), P(A, Z - e, lowh)])
        tube4(c, [top[i], top[i + 1], bot[i + 1], bot[i]], g, FOOT, (.30, .55, .80, .97), 11 + i, ('foot*', 'sole*'))
    for i in range(first, len(c.v)): d = c.v[i][:2] - O; c.a[i][:3] = d @ F / k, d @ S / k, c.v[i][2] + LIFT


def soft(p, who):
    """Small forms on top of the plain sections: chest, collar bones, shoulder blades, the line of the spine."""
    x, f, h = p; g = lambda a, b, s, t: np.exp(-((x - a) / s) ** 2 - ((h - b) / t) ** 2)
    if f > 12:
        f += 13.5 * g(18.5, 382, 13.5, 12) - 1.6 * g(0, 383, 6, 12) - .9 * g(16, 362, 16, 6) if FEM(who) else 1.9 * g(19, 389, 15, 11) - 1.0 * g(0, 388, 6, 14) - .6 * g(18, 372, 16, 5)
        f += 1.1 * g(13, 441, 9, 3.5)
    elif f < -12: f -= 1.6 * g(20, 408, 11, 15); f += 1.8 * g(0, 385, 7, 45) + 1.2 * g(0, 320, 7, 18)
    return np.array([x, f, h])


def build(who, pose=True):
    """pose: True for the T-pose of sheet 2, False for the relaxed stance of sheet 1. The corners are the same ones in both."""
    c = Cage(); shift = -2.3 if FEM(who) else 0; wide = 59.4 if FEM(who) else 54.8
    k = wide / 54.8; bk = -2.5 if FEM(who) else 0
    low = c.many([(0, 30, 253), (16 * k, 39.5, 254), (34 * k, 40, 258), (48.3 * k, 27, 264), (54.8 * k, 6, 268), (50 * k, -12 + bk / 2, 264), (36 * k, -23 + bk, 257), (17 * k, -24 + bk, 252), (0, -14, 250)])
    T = [low]
    for r in TORSO[who]: T.append(c.many([soft(p, who) for p in ring(*r)]))
    for k_, (a, b) in enumerate(zip(T, T[1:])):
        z = k_ - 1; reg = SHORTS if z < WAIST else TANK if z < NECKLINE else CHEST; c.strip(a, b, reg, skip=(3, 4) if ARMPIT <= z < SHOULDER else (), chart=(lambda i, n='shorts' if z < WAIST else 'tank' if z < NECKLINE else 'neck': n + ('_front' if i < 4 else '_back')))
    for z, i, df, dh in ((ARMPIT, 3, -5, 4), (ARMPIT, 5, 4.5, 4), (SHOULDER, 3, -4.5, 0), (SHOULDER, 5, 3.5, -1), (ARMPIT + 1, 3, 1, 0), (ARMPIT + 2, 3, 1, 0), (ARMPIT + 1, 5, -1, 0), (ARMPIT + 2, 5, -1, 0)): c.v[T[z + 1][i]] += (0, df, dh)   # a round armhole
    c.loops.update(waist=T[WAIST + 1], neckline=T[NECKLINE + 1], neck=T[NECKBASE + 1])
    n1 = c.many(ring(453, 463, 463, 16.9 if not FEM(who) else 16.2, 19.3, -18, 1)); n2 = c.many(ring(458.8, 470.5, 470, 16.8 if not FEM(who) else 16.1, 20.5, -16.6, 1.5)); [c.strip(x, y, NECK, chart=lambda i: 'neck' + ('_front' if i < 4 else '_back')) for x, y in ((T[-1], n1), (n1, n2))]; head(c, n2, who)
    # arm: ten corners around the hole that the torso left open
    a, b, d, e = T[ARMPIT + 1], T[ARMPIT + 2], T[ARMPIT + 3], T[SHOULDER + 1]; last = [e[3], e[4], e[5], d[5], b[5], a[5], a[4], a[3], b[3], d[3]]; c.loops['armhole'] = last
    for j, (o, i, dep, fm) in enumerate(TEES if pose else ARMS):
        if pose: sag = 1.0 * min(1, j / 3); o, i = (o[0], o[1] - sag), (i[0], i[1] - sag)          # the outline of the sheet is that of its ink
        o, i = np.array(o) + [shift, 0], np.array(i) + [shift, 0]; slim = .955 if FEM(who) else 1; m = (o + i) / 2; o, i = m + (o - m) * slim, m + (i - m) * slim; pts = []
        for q in range(10):
            p = np.radians((q - 1) * 36); co, si = np.cos(p), np.sin(p); n = 2.15; co = np.sign(co) * abs(co) ** (2 / n); si = np.sign(si) * abs(si) ** (2 / n); z = m + (o - m) * co; pts.append((z[0], fm - dep * slim * si, z[1]))
        now = c.many(pts); c.strip(last, now, ARM, True, chart=lambda i: 'arm_outer*' if i in (9, 0, 1, 2, 3) else 'arm_inner*'); last = now; c.loops['arm%d' % j] = now; c.arm.update({i: (.30, .64, .88, 1)[min(j, 3)] for i in now})
    first = len(c.v); c.loops['wrist'] = last; hand(c, last, who, pose); c.arm.update({i: 1 for i in range(first, len(c.v))})
    # legs: the half ring of the hips closes under the body to twelve corners
    u = c.many([(0, 16, 246.5), (0, 4, 245), (0, -7, 246)]); last = low + [u[2], u[1], u[0]]
    for j, ((hi, ho), xi, xo, ff, fb) in enumerate(LEGS[who]):
        pts = []; mx, rx, mf, rf = (xi + xo) / 2, (xo - xi) / 2, (ff + fb) / 2, (ff - fb) / 2
        for q in range(12):
            turn = lerp(1.1, 1.5, min(1, j / 4)); p = np.radians((q - turn) * 30); co, si = np.cos(p), np.sin(p); n = 2.25; co = np.sign(co) * abs(co) ** (2 / n); si = np.sign(si) * abs(si) ** (2 / n); pts.append((mx + rx * si, mf + rf * co, lerp(hi, ho, (1 + si) / 2)))
        now = c.many(pts); c.strip(last, now, SHORTS if j < 3 else LEG, True, chart=lambda i, n='shorts' if j < 3 else 'leg': n + '_' + ('front' if i in (10, 11, 0, 1, 2, 3, 4) else 'back') + ('*' if n == 'leg' else '')); last = now
        if j == 2: c.loops['hem'] = now
    c.loops['ankle'] = last; foot(c, last, who)
    return c.whole()


def fit(V, Q, steps=7, much=.8):
    """Moves the cage so that the subdivided surface passes through the points that were drawn instead of shrinking inside them."""
    n = len(V); e = np.concatenate([Q[:, [0, 1]], Q[:, [1, 2]], Q[:, [2, 3]], Q[:, [3, 0]]]); key = np.sort(e, 1); u, cnt = np.unique(key, axis=0, return_counts=True); val = np.bincount(u.ravel(), minlength=n); edge = np.zeros(n, bool); edge[u[cnt == 1].ravel()] = True
    b = u[cnt == 1]; P = V.copy(); nf = np.bincount(Q.ravel(), minlength=n)
    def rule(P):
        fc = P[Q].mean(1); mid = P[u].mean(1); F, R, B = np.zeros_like(P), np.zeros_like(P), np.zeros_like(P)
        for k in range(4): np.add.at(F, Q[:, k], fc)
        for k in range(2): np.add.at(R, u[:, k], mid); np.add.at(B, b[:, k], P[b[:, 1 - k]])
        m = val[:, None]; o = (F / nf[:, None] + 2 * R / m + (m - 3) * P) / m; return np.where(edge[:, None], .75 * P + .125 * B, o)
    for _ in range(steps): P = P + (V - rule(P)) * much
    P[np.abs(V[:, 0]) < 1e-6, 0] = 0; assert np.isfinite(P).all(); return P


if __name__ == '__main__':
    for who in ('male', 'female'):
        b = build(who); Q = b['q']; e = np.sort(np.concatenate([Q[:, [0, 1]], Q[:, [1, 2]], Q[:, [2, 3]], Q[:, [3, 0]]]), 1); u, n = np.unique(e, axis=0, return_counts=True)
        print(who, len(b['v']), 'corners', len(Q), 'quads, open edges', (n == 1).sum(), 'with more than two faces', (n > 2).sum(), 'charts', b['charts'])
