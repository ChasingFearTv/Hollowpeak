"""Straightens the armor of the pictures into panels that the game wraps around its bodies: python tools/art/suit.py <folder of pictures> <folder of cut-outs> <output folder> [look.png].
suit.txt says where every piece is. Panels nobody drew (backs, mail, the whole ice set) are painted here out of the same surfaces. Writes one more sheet next to those of
solid.py (gearN.png, gearNm.png) and suit.txt with the place of every panel; run it after solid.py."""
import sys, os, numpy as np
from PIL import Image, ImageFilter, ImageDraw
from numba import njit
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); PICS, CUTS, OUT = sys.argv[1:4]; sys.path.insert(0, HERE); argv = sys.argv; sys.argv = [argv[0], CUTS]
import compose as C, solid as S
SETS = ('wood', 'stone', 'iron', 'gold', 'diamond', 'dark', 'ice', 'fire'); UP = 4
@njit(cache=True, nogil=True)
def crisp(a, rounds, k):
    """Sharpens an enlarged drawing: colours flow from the middle of an edge to both sides (shock filter)."""
    h, w, _ = a.shape; b = a.copy()
    for r in range(rounds):
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                L = lambda yy, xx: a[yy, xx, 0] * .3 + a[yy, xx, 1] * .59 + a[yy, xx, 2] * .11
                gx = (L(y, x + 1) - L(y, x - 1)) * .5; gy = (L(y + 1, x) - L(y - 1, x)) * .5; g = np.sqrt(gx * gx + gy * gy)
                if g < 1.2: continue
                xx_ = L(y, x + 1) + L(y, x - 1) - 2 * L(y, x); yy_ = L(y + 1, x) + L(y - 1, x) - 2 * L(y, x); xy = (L(y + 1, x + 1) + L(y - 1, x - 1) - L(y + 1, x - 1) - L(y - 1, x + 1)) * .25
                c = (gx * gx * xx_ + 2 * gx * gy * xy + gy * gy * yy_) / (g * g); s = np.tanh(c * .5) * k
                for i in range(3):
                    v = a[y, x, i]; dx = min(abs(a[y, x + 1, i] - v), abs(v - a[y, x - 1, i])) if (a[y, x + 1, i] - v) * (v - a[y, x - 1, i]) > 0 else 0.; dy = min(abs(a[y + 1, x, i] - v), abs(v - a[y - 1, x, i])) if (a[y + 1, x, i] - v) * (v - a[y - 1, x, i]) > 0 else 0.
                    b[y, x, i] = v - s * np.sqrt(dx * dx + dy * dy)
        a, b = b, a
    return a
@njit(cache=True, nogil=True)
def spill(near, H, W):
    """Paper that comes in from the right edge of a panel: every spot like the paper there that hangs together with the edge."""
    m = np.zeros((H, W), np.uint8); st = np.empty((H * W * 2, 2), np.int32); n = 0
    for y in range(H):
        for x in range(W - 3, W):
            if near[y, x] and not m[y, x]: m[y, x] = 1; st[n, 0] = y; st[n, 1] = x; n += 1
    while n > 0:
        n -= 1; y, x = st[n, 0], st[n, 1]
        for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            a, b = y + dy, x + dx
            if 0 <= a < H and 0 <= b < W and near[a, b] and not m[a, b]: m[a, b] = 1; st[n, 0] = a; st[n, 1] = b; n += 1
    return m
def trim_paper(q, ref, tol, ink):
    """Pulls the armor's own outline out to the right edge and leaves only shadow where the paper showed through."""
    H, W = q.shape[:2]; d = np.sqrt(((q - ref) ** 2).sum(-1)); near = (d < tol) & (S.lum(q) > 44); m = spill(near.astype(np.uint8), H, W).astype(np.float32); m[:, :int(W * .45)] = 0
    e = np.array([W - np.argmax(m[y, ::-1] < .5) if (m[y] < .5).any() else W for y in range(H)], np.float32); e = np.where(e < W, e - 7, e); p = np.pad(e, 6, 'edge'); e = np.min([p[i:i + H] for i in range(13)], 0); e = np.maximum(e, W * .62); p = np.pad(e, 40, 'edge'); g = np.exp(-np.arange(-40, 41) ** 2 / (2 * 11. ** 2)); e = np.convolve(p, g / g.sum(), 'valid')
    m = np.clip(C.blur(m, 1.6) * 2.6, 0, 1); q = q * (1 - m[..., None]) + mend(q, m) * .62 * m[..., None]
    X = np.clip((np.arange(W) + .5)[None] / W * e[:, None] - .5, 0, W - 1.01); i = X.astype(int); f = (X - i)[..., None]; r = np.arange(H)[:, None]; return q[r, i] * (1 - f) + q[r, i + 1] * f
sheets = {}
def picture(n):
    if n not in sheets:
        src = os.path.join(PICS, '1000012%s.jpg' % n); old = os.path.join(CUTS, '..', 'big_%s.npy' % n)
        if os.path.exists(old) and os.path.getmtime(old) > os.path.getmtime(src): sheets[n] = np.load(old).astype(np.float32); return sheets[n] # enlarged before
        q = Image.open(src).convert('RGB'); q = q.resize((q.width * UP, q.height * UP), Image.LANCZOS); a = np.ascontiguousarray(C.blur(np.asarray(q).astype(np.float32), 1.1)); x0, x1 = 200 * UP, 700 * UP; a[:, x0:x1] = crisp(np.ascontiguousarray(a[:, x0:x1]), 9, .55); sheets[n] = a; np.save(old, np.clip(a, 0, 255).astype(np.uint8))
    return sheets[n]
def px(t):
    x, y = [float(v) for v in t.split(',')]; return (220 + x / 2.4, 30 + y / 2.4) if x < 1107 else (220 + (x - 1110) / 2.4, 540 + y / 2.4)
def curve(P, t):
    """Smooth line through points at given places (monotone in place)."""
    v = np.array([p[0] for p in P]); q = np.array([p[1] for p in P]); m = np.gradient(q, v, axis=0) if len(P) > 2 else np.repeat((q[1:] - q[:1]) / (v[1] - v[0]), 2, 0); i = np.clip(np.searchsorted(v, t, 'right') - 1, 0, len(P) - 2); h = (v[i + 1] - v[i])[:, None]; f = ((t - v[i])[:, None] / h); return q[i] * (1 + 2 * f) * (1 - f) ** 2 + m[i] * h * f * (1 - f) ** 2 + q[i + 1] * f * f * (3 - 2 * f) + m[i + 1] * h * f * f * (f - 1)
def panel(sheet, kind, W, H, text, name=''):
    a = picture(sheet); grab = lambda x, y: a[np.clip(y * UP, 0, a.shape[0] - 1).astype(int), np.clip(x * UP, 0, a.shape[1] - 1).astype(int)]; far = []
    if kind == 'D':
        c, rx, ry = text.split(); cx, cy = px(c); rx, ry = float(rx) / 2.4, float(ry) / 2.4; Y, X = np.mgrid[:H, :W]; x, y = cx + (2 * (X + .5) / W - 1) * rx, cy + (2 * (Y + .5) / H - 1) * ry
    else:
        rows = []
        for s in text.split('/'):
            q = s.split(); v = float(q.pop(0)[1:]) if q[0][0] == '@' else None; rows.append([v, [px(t) for t in q]])
        mid = np.array([r[1][0 if kind in 'RL' else 1] for r in rows]); d = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(mid, axis=0).T))]); known = [i for i, r in enumerate(rows) if r[0] is not None or i in (0, len(rows) - 1)]; at = np.interp(d, d[known], [rows[i][0] if rows[i][0] is not None else (0. if i == 0 else 1.) for i in known]); t = (np.arange(H) + .5) / H; n = len(rows[0][1]); K = [curve([(at[i], np.array(rows[i][1][k])) for i in range(len(rows))], t) for k in range(n)]
        u = (np.arange(W) + .5) / W
        if n == 2: # half of something round: near the outline the same angle covers fewer pixels
            f = np.sin(u * np.pi / 2 * .94) / np.sin(np.pi / 2 * .94); x, y = [K[0][:, k][:, None] * (1 - f) + K[1][:, k][:, None] * f for k in (0, 1)]; far = [grab(K[0][:, 0] * (1 - z) + K[1][:, 0] * z, K[0][:, 1] * (1 - z) + K[1][:, 1] * z) for z in (1.05, 1.10, 1.15)]
        else:
            l, m, r = K; g = np.sin(np.clip(np.abs(2 * u - 1), 0, 1) * np.pi / 2 * .94) / np.sin(np.pi / 2 * .94); left = u < .5
            if kind == 'O': # from the front edge to the outermost line: the outer end is the outline
                f = np.sin(u * np.pi / 2 * .94) / np.sin(np.pi / 2 * .94); g0, g1, g2 = (1 - f) * (1 - 2 * f), 4 * f * (1 - f), f * (2 * f - 1); x, y = [l[:, k][:, None] * g0 + m[:, k][:, None] * g1 + r[:, k][:, None] * g2 for k in (0, 1)]; far = [grab(l[:, 0] * (1 - z) * (1 - 2 * z) + m[:, 0] * 4 * z * (1 - z) + r[:, 0] * z * (2 * z - 1), l[:, 1] * (1 - z) * (1 - 2 * z) + m[:, 1] * 4 * z * (1 - z) + r[:, 1] * z * (2 * z - 1)) for z in (1.05, 1.10, 1.15)]
            else: x, y = [m[:, k][:, None] * (1 - g) + np.where(left, l[:, k][:, None], r[:, k][:, None]) * g for k in (0, 1)]; far = [grab(r[:, 0] * z + m[:, 0] * (1 - z), r[:, 1] * z + m[:, 1] * (1 - z)) for z in (1.06, 1.12, 1.18)]; farl = [grab(l[:, 0] * z + m[:, 0] * (1 - z), l[:, 1] * z + m[:, 1] * (1 - z)) for z in (1.06, 1.12, 1.18)]
    x, y = np.clip(x * UP, 0, a.shape[1] - 1.02), np.clip(y * UP, 0, a.shape[0] - 1.02); i, j = x.astype(int), y.astype(int); u, v = (x - i)[..., None], (y - j)[..., None]
    q = np.clip(a[j, i] * (1 - u) * (1 - v) + a[j, i + 1] * u * (1 - v) + a[j + 1, i] * (1 - u) * v + a[j + 1, i + 1] * u * v, 0, 255)
    if name in PAPER and far:
        ref = lambda f: np.repeat(C.blur(np.median(np.stack(f), 0).astype(np.float32)[:, None].repeat(3, 1), 6)[:, 1:2], 1, 1); tol = 60 if sheet == '243' and name == 'skirt' else PAPER[name]
        if kind == 'F': h = W // 2; q = np.concatenate([trim_paper(q[:, :h][:, ::-1], ref(farl), tol, (24, 20, 20))[:, ::-1], trim_paper(q[:, h:], ref(far), tol, (24, 20, 20))], 1)
        else: q = trim_paper(q, ref(far), tol, (24, 20, 20))
    return q
# ---- what is not in the pictures
def emblem(H, W, cx, cy, k, tone, ink):
    """The mark of Hollowpeak, a hollow mountain under a star, raised out of the metal; cx may lie on the edge of a mirrored half."""
    P = lambda p: [(cx + x * k, cy + y * k) for x, y in p]; peak = C.poly((H, W), P([(-40, 24), (-22, -4), (-16, 3), (0, -24), (14, 0), (21, -7), (40, 24)])); peak = np.maximum(peak, C.poly((H, W), P([(40, 24), (22, -4), (16, 3), (0, -24), (-14, 0), (-21, -7), (-40, 24)]))); hollow = C.poly((H, W), C.smooth(P([(-11, 24.6), (-10, 12), (0, 2), (10, 12), (11, 24.6)]), 6)); ray = []
    for i in range(16): z = i * np.pi / 8; l = 10.5 if i % 4 == 0 else 5.6 if i % 2 == 0 else 2.5; ray.append((np.sin(z) * l, -37 - np.cos(z) * l))
    base = C.poly((H, W), P([(-44, 28), (44, 28), (38, 34), (-38, 34)])); t = np.ones((H, W, 3), np.float32) * np.array(tone, np.float32); o = np.zeros((H, W, 4), np.float32)
    for m, b in ((peak * (1 - hollow), 8), (C.poly((H, W), P(ray)), 5), (base, 4)): C.over(o, C.paint(m, t, ink=ink, line=2, bevel=b, light=.5, shade=.5), W / 2, 0)
    return o
def mend(a, m):
    """Fills the marked place from its surroundings, smoothly, with a little of the picture's own unevenness."""
    w = (m[..., None] < .02).astype(np.float32); fill = None # only from what lies outside: nothing of the old drawing may show through
    for r in (160, 80, 40, 20, 10, 5):
        s = C.blur(np.dstack([a * w, w * 255]), r); q = s[..., :3] / np.maximum(s[..., 3:], .5) * 255; have = np.clip(s[..., 3:] / 255 * 5 - .15, 0, 1); fill = q if fill is None else fill * (1 - have) + q * have
    H, W = a.shape[:2]; rng = np.random.default_rng(3); g = C.blur(rng.random((H, W, 4)).astype(np.float32) * 255, 1.2)[..., :1]; g = (g - g.mean()) / max(1e-6, g.std()); t = C.blur(rng.random((H, W, 4)).astype(np.float32) * 255, 14)[..., :1]; t = (t - t.mean()) / max(1e-6, t.std()); fill = np.clip(fill * (1 + g * .018 + t * .035), 0, 255); k = m[..., None]
    return a * (1 - k) + fill * k
def stamp(a, o): k = o[..., 3:] / 255; return a * (1 - k) + o[..., :3] * k
def edge(a, tex, w, top=True, bottom=True, side=False, ink=(26, 20, 18)):
    """A border of trimming along the ends of a panel."""
    H, W = a.shape[:2]; o = np.zeros((H, W, 4), np.float32); t = C.tile(tex, H, W, 9)
    for on, y0, y1 in ((top, 2, w), (bottom, H - w, H - 2)):
        if on: C.over(o, C.paint(C.poly((H, W), [(-9, y0), (W + 9, y0), (W + 9, y1), (-9, y1)]), t, ink=ink, line=2.4, bevel=w * .4, light=.6, shade=.5), W / 2, 0)
    if side: C.over(o, C.paint(C.poly((H, W), [(W - w, -9), (W + 9, -9), (W + 9, H + 9), (W - w, H + 9)]), t, ink=ink, line=2.4, bevel=w * .4), W / 2, 0)
    return stamp(a, o)
def lames(a, ys, W, H, tex, dip, ink=(26, 20, 18)):
    """Plates lying over one another, each with its lower edge at one of the heights ys, dipping towards the middle (x = 0)."""
    o = np.zeros((H, W, 4), np.float32)
    for y in sorted(ys, reverse=True):
        line = [(x, y + dip * max(0, 1 - x / W) ** 1.5) for x in range(-8, W + 9, 8)]; C.over(o, C.paint(C.poly((H, W), [(-60, -60)] + line + [(W + 60, -60)]), tex, ink=ink, line=3, bevel=12, light=.5, shade=.55), W / 2, 0)
    return stamp(a, o)
def rivets(a, pts, tex, r=6):
    H, W = a.shape[:2]; o = np.zeros((H, W, 4), np.float32); t = C.tile(tex, H, W, 4); m = np.zeros((H, W), np.float32); Y, X = np.mgrid[:H, :W]
    for x, y in pts: m = np.maximum(m, np.clip(r - np.hypot(X - x, Y - y) + .5, 0, 1))
    C.over(o, C.paint(m, t * 1.15, line=1.4, bevel=r * .8, light=.9, shade=.6), W / 2, 0); return stamp(a, o)
def mail(W, H, tone, dark):
    """Rings of mail in rows."""
    Y, X = np.mgrid[:H, :W].astype(np.float32); o = np.ones((H, W, 3), np.float32) * np.array(dark, np.float32); s = 16.
    for k in range(2):
        x = (X + (s / 2 if k else 0)) % s - s / 2; y = (Y + (s * .45 if k else 0)) % (s * .9) - s * .45; d = np.hypot(x, y * 1.05); m = np.clip(1.6 - np.abs(d - s * .36), 0, 1) * (np.where(k, y > -5.5, y < 6)); l = .75 + .55 * np.clip(-(x * .5 + y * .8) / (s * .36), -1, 1); o = o * (1 - m[..., None]) + np.array(tone, np.float32) * l[..., None] * m[..., None]
    return np.clip(o, 0, 255)
PAPER = {'pad': 32, 'elbow': 30, 'bracer': 30, 'greave': 30, 'knee': 30, 'boot': 26, 'skirt': 28, 'hand': 26, 'thigh': 28}
LOOK = {'wood': (22, ((150, 112, 66), (74, 86, 46), (38, 44, 26))), 'stone': (22, ((150, 122, 84), (124, 92, 60), (60, 44, 32))), 'iron': (20, ((210, 170, 84), (150, 152, 158), (44, 44, 48))), 'gold': (24, ((236, 190, 88), (206, 160, 74), (74, 46, 20))), 'diamond': (20, ((214, 182, 112), (150, 154, 162), (52, 54, 62))), 'dark': (20, ((124, 124, 134), (96, 96, 104), (20, 20, 26))), 'ice': (20, ((214, 236, 246), (150, 190, 214), (30, 62, 92))), 'fire': (22, ((196, 150, 74), (120, 96, 88), (34, 20, 20)))}
# which part of the breastplate and of the helmet shows their bare metal: top, bottom, left, right
BACK = {'wood': ((.42, .92, .58, .80), (.02, .24, .30, .95)), 'stone': ((.46, .98, .02, .62), (.02, .16, .20, .70)), 'iron': ((.50, .86, .04, .44), (.03, .36, .04, .74)), 'gold': ((.64, .98, .16, .62), (.04, .30, .10, .72)), 'diamond': ((.50, .98, .04, .50), (.04, .32, .12, .78)), 'dark': ((.10, .56, .06, .52), (.02, .26, .06, .60)), 'ice': ((.50, .98, .04, .50), (.04, .32, .12, .78)), 'fire': ((.30, .92, .06, .72), (.02, .22, .10, .70))}
def frost(a, seed):
    """Ice out of diamond: its light and dark in the colours of a glacier, gold trimmings frosted over, needles of rime along the lower edge."""
    L = S.lum(a); r, b = a[..., 0], a[..., 2]; warm = np.clip((r - b - 6) / 34, 0, 1)[..., None]; k = np.clip(L / 255, 0, 1) ** 1.25; stops = np.array([(6, 20, 44), (26, 74, 122), (74, 150, 204), (150, 214, 242), (236, 252, 255)], np.float32); x = k * 4; i = np.clip(x.astype(int), 0, 3); f = (x - i)[..., None]; c = stops[i] * (1 - f) + stops[i + 1] * f; m = C.stuff('ice')[0]; t = C.tile(m, *a.shape[:2], seed); t = t / np.maximum(t.mean((0, 1)), 1); c = c * (.55 + .45 * t); pale = np.stack([L * .82 + 24, L * .93 + 26, L * 1.0 + 30], -1); return np.clip(c * (1 - warm) + pale * warm, 0, 255)
def flake(H, W, cy, R):
    o = np.zeros((H, W, 4), np.float32); im = Image.new('L', (W * 4 + 1600, H * 4), 0); g = ImageDraw.Draw(im); c = (800, cy * 4)
    for i in range(6):
        a = i * np.pi / 3; e = lambda r, b=0.: (c[0] + np.sin(a + b) * r * 4, c[1] - np.cos(a + b) * r * 4); g.line([c, e(R)], fill=255, width=int(R * .42))
        for q, l in ((.42, .30), (.68, .24)):
            for s in (-1, 1): p = e(R * q); g.line([p, (p[0] + np.sin(a + s * .95) * R * l * 4, p[1] - np.cos(a + s * .95) * R * l * 4)], fill=255, width=int(R * .30))
    m = np.asarray(im.crop((800, 0, 800 + W * 4, H * 4)).resize((W, H), Image.BOX)).astype(np.float32) / 255; C.over(o, C.paint(m, np.ones((H, W, 3), np.float32) * np.array((222, 248, 255), np.float32), ink=(16, 52, 88), line=2, bevel=4, light=.4, shade=.35), W / 2, 0); return o
def make(s, tab):
    P = {}; src = 'diamond' if s == 'ice' else s
    for n, (sheet, kind, W, H, text) in tab[src].items(): P[n] = [panel(sheet, kind, W, H, text, n), kind]
    m, f, wd, col = C.stuff(s); trim, (tone, ring, dark) = LOOK[s]; ink = (26, 20, 18) if s != 'ice' else (18, 44, 72); fit = C.tile(f, 64, 64, 2) * 0 + np.array(tone, np.float32)
    if s in ('gold', 'iron'): # their own mark instead of somebody else's
        a = P['chest'][0]; H, W = a.shape[:2]
        if s == 'gold':
            q = C.poly((H, W), [(-9, 146), (60, 148), (262, 160), (286, 206), (240, 262), (222, 318), (150, 372), (-9, 372)], 4); a = mend(a, q); P['chest'][0] = stamp(a, emblem(H, W, 0, 268, 3.1, (238, 192, 92), (92, 58, 20)))
            k = P['knee'][0]; h, w = k.shape[:2]; k = mend(k, C.poly((h, w), [(60, 118), (260, 118), (262, 200), (160, 250), (58, 200)], 7)); P['knee'][0] = stamp(k, emblem(h, w, w / 2, 192, 1.55, (238, 192, 92), (92, 58, 20)))
        else: q = C.poly((H, W), [(-9, 118), (92, 118), (92, 150), (50, 196), (-9, 210)], 5); a = mend(a, q); P['chest'][0] = stamp(a, emblem(H, W, 0, 166, 1.25, (226, 190, 104), (92, 64, 24)))
    if s == 'ice':
        for i, n in enumerate(P): P[n][0] = frost(P[n][0], i + 1)
        a = P['chest'][0]; H, W = a.shape[:2]; P['chest'][0] = stamp(a, flake(H, W, 236, 104)); k = P['knee'][0]; P['disc'][0] = np.concatenate([stamp(P['disc'][0][:, 96:], flake(192, 96, 96, 56))[:, ::-1], stamp(P['disc'][0][:, 96:], flake(192, 96, 96, 56))], 1)
    # the back: plates over plates cut from the same metal as the front, a ridge down the middle, trimmed like the front
    def swatch(n, y0, y1, x0, x1, H, W):
        a = P[n][0]; h, w = a.shape[:2]; q = Image.fromarray(np.clip(a[int(h * y0):int(h * y1), int(w * x0):int(w * x1)], 0, 255).astype(np.uint8)); return np.asarray(q.resize((W, H), Image.LANCZOS)).astype(np.float32)
    cb, ch = BACK[s]; W, H = 384, 512; t = swatch('chest', *cb, H, W); a = lames(t.copy(), [150, 262, 352, 430], W, H, t, 34, ink); a = edge(a, fit, trim, True, True, False, ink); a = rivets(a, [(W * q, 118 + 34 * (1 - q) ** 1.5) for q in (.35, .75)] + [(W * q, 404 + 34 * (1 - q) ** 1.5) for q in (.35, .75)], fit); x = np.arange(W)[None, :, None]; a = a * (1 + .22 * np.exp(-((x - 5) / 7.) ** 2) - .25 * np.exp(-((x - 20) / 10.) ** 2)); P['back'] = [np.clip(a, 0, 255), 'R']
    # behind the head: a comb, a smooth dome, three plates down the neck
    W, H = 320, 640; t = np.concatenate([swatch('helm', *ch, 440, W), swatch('chest', *cb, 200, W)]); a = lames(t.copy(), [452, 528, 600], W, H, t, 20, ink); a = edge(a, fit, trim, False, True, False, ink); o = np.zeros((H, W, 4), np.float32); C.over(o, C.paint(C.poly((H, W), [(-40, -20), (26, -20), (22, 420), (-40, 440)]), np.clip(t * 1.08, 0, 255), ink=ink, line=3, bevel=9), W / 2, 0); a = stamp(a, o); a = rivets(a, [(W * q, 426 + 20 * (1 - q) ** 1.5) for q in (.3, .62, .92)], fit); P['nape'] = [np.clip(a, 0, 255), 'R']
    # a plain plate with trimming, for collars and rims
    W, H = 256, 128; t = C.tile(m, H, W, 11); P['plate'] = [np.clip(edge(C.paint(np.ones((H, W), np.float32), t, line=0, bevel=1)[..., :3], fit, 18, True, True, False, ink), 0, 255), 'F']; P['rim'] = [np.clip(C.paint(np.ones((64, 256), np.float32), C.tile(np.clip(fit, 0, 255), 64, 256, 3), line=0, bevel=1)[..., :3] * (1.1 - .5 * np.abs(np.linspace(-1, 1, 64))[:, None, None] ** 2), 0, 255), 'F']; P['mail'] = [mail(256, 256, ring, dark), 'F']
    if 'elbow' not in P: P['elbow'] = [P['pad'][0][120:312, 100:356], 'O']
    if 'thigh' not in P: P['thigh'] = [np.clip(edge(C.tile(m, 192, 384, 12), fit, 18, True, True, False, ink), 0, 255), 'F']
    if 'disc' not in P: a = C.tile(f, 192, 192, 3); Y, X = np.mgrid[:192, :192]; d = np.hypot(X - 96, Y - 96); P['disc'] = [np.clip(C.paint(np.clip(95 - d, 0, 1), a, ink=ink, line=4, bevel=22)[..., :3], 0, 255), 'D']
    return P
def main():
    tab = {}
    for l in open(os.path.join(HERE, 'suit.txt'), encoding='utf-8'):
        if l.strip() and l[0] != '#': h, t = l.split('|'); s, n, sh, k, W, H = h.split(); tab.setdefault(s, {})[n] = (sh, k, int(W), int(H), t.strip())
    crisp(np.zeros((8, 8, 3), np.float32), 1, .5)
    with ThreadPoolExecutor(7) as ex: list(ex.map(picture, sorted({v[0] for q in tab.values() for v in q.values()})))
    with ThreadPoolExecutor(8) as ex: made = dict(zip(SETS, ex.map(lambda s: make(s, tab), SETS)))
    names = [(s, n) for s in SETS for n in made[s]]; ims = [made[s][n][0] for s, n in names]; place, n = S.pack([(q.shape[1], q.shape[0]) for q in ims]); first = int(np.frombuffer(open(os.path.join(OUT, 'gear.bin'), 'rb').read(4), '<i4')[0]); D = S.SHEET; A = [np.zeros((D, D, 4), np.uint8) for _ in range(n)]; B = [np.zeros((D // 2, D // 2, 4), np.uint8) for _ in range(n)]
    for q in B: q[...] = (128, 128, 0, 0)
    lines = []
    def one(i):
        (s, nm), a, (sh, x, y) = names[i], ims[i], place[i]; h, w = a.shape[:2]; full = np.dstack([a, np.full((h, w), 255.)]).astype(np.uint8); mk, glow, k0, k1 = S.masks(s + '_' + nm, full, np.ones((h, w), np.float32))
        if nm in ('mail', 'rim'): glow = glow * 0
        q = np.pad(np.dstack([full[..., :3], glow]), ((8, 8), (8, 8), (0, 0)), 'edge'); A[sh][y - 8:y + h + 8, x - 8:x + w + 8] = q; mk = np.pad(mk, ((8, 8), (8, 8), (0, 0)), 'edge').astype(np.uint16); mk = ((mk[::2, ::2] + mk[1::2, ::2] + mk[::2, 1::2] + mk[1::2, 1::2]) // 4).astype(np.uint8); B[sh][(y - 8) // 2:(y - 8) // 2 + mk.shape[0], (x - 8) // 2:(x - 8) // 2 + mk.shape[1]] = mk
        return '%s_%s %s %d %.6f %.6f %.6f %.6f %.4f' % (s, nm, made[s][nm][1], first + sh, (x + 1) / D, (y + 1) / D, (w - 2) / D, (h - 2) / D, k0)
    with ThreadPoolExecutor(12) as ex: lines = list(ex.map(one, range(len(names))))
    for i in range(n): Image.fromarray(A[i]).save(os.path.join(OUT, 'gear%d.png' % (first + i)), compress_level=4); Image.fromarray(B[i]).save(os.path.join(OUT, 'gear%dm.png' % (first + i)), compress_level=4)
    open(os.path.join(OUT, 'suit.txt'), 'w', newline='\n').write('\n'.join(lines) + '\n'); print(len(names), 'panels,', n, 'sheet(s) from', first)
    if len(argv) > 4: Image.fromarray(A[0][..., :3]).resize((2048, 2048), Image.LANCZOS).save(argv[4]); Image.fromarray(A[0][..., 3]).resize((1024, 1024)).save(argv[4].replace('.png', '_glow.png'))
if __name__ == '__main__': main()
