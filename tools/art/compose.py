"""Paints what the picture sheets do not have, out of what they do have: python tools/art/compose.py <folder of cut-outs>. A single axe is half a double one, a scythe is a sword blade
bent round, a shovel is cut from the metal of an axe, a staff carries a jewel between two bent blades, guns get barrels from hafts and stocks from wood. Everything keeps the brushwork,
the ink lines and the light from the upper left of the pictures. The results lie beside the cut-outs under the same kind of name."""
import sys, os, numpy as np
from numba import njit
from PIL import Image, ImageDraw, ImageFilter
from concurrent.futures import ProcessPoolExecutor
SRC = sys.argv[1]; SETS = ['wood', 'stone', 'iron', 'gold', 'diamond', 'dark', 'ice', 'fire']
def get(n): return np.asarray(Image.open(os.path.join(SRC, n + '.png')).convert('RGBA')).astype(np.float32)
def put(n, a):
    al = a[..., 3] > 60; ys, xs = np.nonzero(al); cx = a.shape[1] / 2; w = int(max(cx - xs.min(), xs.max() - cx)) + 8; y0, y1 = max(0, ys.min() - 6), min(a.shape[0], ys.max() + 7); b = np.zeros((y1 - y0, 2 * w, 4), np.float32); x0 = int(cx) - w; sx0, sx1 = max(0, x0), min(a.shape[1], x0 + 2 * w); b[:, sx0 - x0:sx1 - x0] = a[y0:y1, sx0:sx1]; b = scale(b, .68) if b.shape[0] > 900 and n not in ('gold_shield_0', 'gold_greatsword_0') else b; Image.fromarray(np.clip(spread(b), 0, 255).astype(np.uint8)).save(os.path.join(SRC, n + '.png'), compress_level=1)
def blur(a, r): return np.asarray(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))).astype(np.float32)
def spread(a):
    """Colours run on beyond the outline."""
    c = a[..., :3] * (a[..., 3:] > 200); w = (a[..., 3] > 200).astype(np.float32)
    for r in (1, 2, 4, 8, 16):
        q = Image.fromarray(np.dstack([np.clip(c, 0, 255), w * 255]).astype(np.uint8)).filter(ImageFilter.BoxBlur(r)); q = np.asarray(q).astype(np.float32); u = q[..., 3:] / 255; hole = (w[..., None] < .5) & (u > .02); c = np.where(hole, q[..., :3] / np.maximum(u, .02), c); w = np.where(hole[..., 0], 1, w)
    return np.dstack([c, a[..., 3]])
def blank(h, w): return np.zeros((int(h), int(w), 4), np.float32)
def over(base, top, x, y):
    """Lays top on base with its middle column at x and its first row at y."""
    x, y = int(round(x - top.shape[1] / 2)), int(round(y)); h, w = top.shape[:2]; y0, y1, x0, x1 = max(0, y), min(base.shape[0], y + h), max(0, x), min(base.shape[1], x + w)
    if y1 <= y0 or x1 <= x0: return base
    t = top[y0 - y:y1 - y, x0 - x:x1 - x]; b = base[y0:y1, x0:x1]; k = t[..., 3:] / 255; o = k + (b[..., 3:] / 255) * (1 - k); b[..., :3] = np.where(o > 0, (t[..., :3] * k + b[..., :3] * (b[..., 3:] / 255) * (1 - k)) / np.maximum(o, 1e-4), 0); b[..., 3:] = o * 255; return base
def size(a, h=None, w=None):
    h = int(h or a.shape[0]); w = int(w or a.shape[1]); q = np.dstack([spread(a)[..., :3], a[..., 3]]); return np.asarray(Image.fromarray(np.clip(q, 0, 255).astype(np.uint8)).resize((w, h), Image.LANCZOS)).astype(np.float32)
def scale(a, k): return size(a, a.shape[0] * k, a.shape[1] * k)
def rows(a, y0, y1): h = a.shape[0]; return a[int(h * y0 / 100):int(h * y1 / 100)].copy()
def core(a, w):
    """Only the middle, w pixels wide."""
    c = a.shape[1] / 2; a = a.copy(); x = np.abs(np.arange(a.shape[1]) + .5 - c); a[..., 3] *= np.clip(w / 2 - x + .5, 0, 1)[None]; return a
def width(a, y0, y1): q = rows(a, y0, y1)[..., 3] > 128; n = q.sum(1); return float(np.median(n[n > 0]))
def turn(a, deg): return np.asarray(Image.fromarray(np.clip(np.dstack([spread(a)[..., :3], a[..., 3]]), 0, 255).astype(np.uint8)).rotate(deg, Image.BICUBIC, expand=True)).astype(np.float32)
def flip(a): return a[:, ::-1].copy()
def sample(a, x, y):
    h, w = a.shape[:2]; q = np.dstack([spread(a)[..., :3], a[..., 3]]); ok = (x >= 0) & (x < w - 1.01) & (y >= 0) & (y < h - 1.01); x = np.clip(x, 0, w - 1.01); y = np.clip(y, 0, h - 1.01); i, j = x.astype(int), y.astype(int); u, v = (x - i)[..., None], (y - j)[..., None]; r = q[j, i] * (1 - u) * (1 - v) + q[j, i + 1] * u * (1 - v) + q[j + 1, i] * (1 - u) * v + q[j + 1, i + 1] * u * v; r[..., 3] *= ok; return r
@njit(cache=True)
def near(c, d, s, reach, best, at, side):
    H, W = best.shape
    for q in range(len(c)):
        for y in range(max(0, int(c[q, 1] - reach)), min(H, int(c[q, 1] + reach + 1))):
            for x in range(max(0, int(c[q, 0] - reach)), min(W, int(c[q, 0] + reach + 1))):
                dx, dy = x - c[q, 0], y - c[q, 1]; e = dx * dx + dy * dy
                if e < best[y, x]: best[y, x] = e; at[y, x] = s[q] + dx * d[q, 0] + dy * d[q, 1]; side[y, x] = -dx * d[q, 1] + dy * d[q, 0]
def bend(a, size_, pts, wide, edge=1):
    """A straight blade (tip up) laid along a curve; pts run from its foot to its tip, wide is its width in pixels at the foot (it keeps its own taper)."""
    H, W = size_; p = np.array(pts, float); n = 400; t = np.linspace(0, len(p) - 1, n); i = np.minimum(t.astype(int), len(p) - 2); f = (t - i)[:, None]; g = lambda k: p[np.clip(k, 0, len(p) - 1)]; c = .5 * (2 * g(i) + (g(i + 1) - g(i - 1)) * f + (2 * g(i - 1) - 5 * g(i) + 4 * g(i + 1) - g(i + 2)) * f ** 2 + (3 * g(i) - g(i - 1) - 3 * g(i + 1) + g(i + 2)) * f ** 3)
    s = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(c, axis=0).T))]); d = np.gradient(c, axis=0); d /= np.hypot(d[:, 0], d[:, 1])[:, None] + 1e-9; best = np.full((H, W), 1e9); at = np.zeros((H, W)); side = np.zeros((H, W)); k = wide / (width(a, 70, 95) + 1e-3); reach = a.shape[1] * k
    near(c, d, s, reach, best, at, side)
    r = sample(a, a.shape[1] / 2 + edge * side / k, a.shape[0] * (1 - at / s[-1]) - 1); r[..., 3] *= (best < reach ** 2) & (at >= 0) & (at <= s[-1]); return r
def poly(size_, pts, soft=.8):
    H, W = size_; im = Image.new('L', (W * 2, H * 2), 0); ImageDraw.Draw(im).polygon([(x * 2, y * 2) for x, y in pts], fill=255); return np.asarray(im.resize((W, H), Image.BOX).filter(ImageFilter.GaussianBlur(soft))).astype(np.float32) / 255
def smooth(pts, n=8, shut=True):
    """Rounds a line of points."""
    p = np.array(pts, float); N = len(p); o = []
    for i in range(N if shut else N - 1):
        a, b, c, d = [p[k % N] if shut else p[min(max(k, 0), N - 1)] for k in (i - 1, i, i + 1, i + 2)]
        for f in np.linspace(0, 1, n, endpoint=False): o.append(.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3))
    return o
def tile(tex, H, W, seed=1):
    """A surface as large as wanted out of a small patch of paint: patches turned over and laid with soft edges."""
    r = np.random.default_rng(seed); h, w = tex.shape[:2]; o = np.zeros((H, W, 3), np.float32); s = np.zeros((H, W, 1), np.float32); wy = np.minimum(np.arange(h) + 1, h - np.arange(h)) / (h * .3); wx = np.minimum(np.arange(w) + 1, w - np.arange(w)) / (w * .3); k = (np.clip(wy, 0, 1)[:, None] * np.clip(wx, 0, 1)[None])[..., None] ** 2 + 1e-4
    for y in range(-h // 2, H, max(4, int(h * .62))):
        for x in range(-w // 2, W, max(4, int(w * .62))):
            q = tex[:, ::-1] if r.random() < .5 else tex; q = q[::-1] if r.random() < .3 else q; X, Y = x + int(r.integers(-w // 8 - 1, w // 8 + 2)), y + int(r.integers(-h // 8 - 1, h // 8 + 2)); y0, y1, x0, x1 = max(0, Y), min(H, Y + h), max(0, X), min(W, X + w)
            if y1 > y0 and x1 > x0: o[y0:y1, x0:x1] += (q[..., :3] * k)[y0 - Y:y1 - Y, x0 - X:x1 - X]; s[y0:y1, x0:x1] += k[y0 - Y:y1 - Y, x0 - X:x1 - X]
    return o / np.maximum(s, 1e-4)
def paint(mask, tex, ink=(26, 20, 18), line=3.2, bevel=9, light=.55, shade=.5):
    """Fills a shape with a surface in the manner of the pictures: an ink line round it, a bright bevel on the upper left, a dark one on the lower right."""
    H, W = mask.shape; d = np.zeros((H, W), np.float32); m = (mask * 255).astype(np.uint8); q = Image.fromarray(m)
    for i in range(int(bevel + line)): d += np.asarray(q) > 127; q = q.filter(ImageFilter.MinFilter(3))
    f = np.asarray(Image.fromarray(np.clip(d * 255 / (bevel + line), 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.5))).astype(np.float32) / 255; gy, gx = np.gradient(f); g = np.hypot(gx, gy) + 1e-6; lit = (gx * .65 + gy * .75) / g * np.clip(g * bevel, 0, 1); c = tex.copy(); c *= (1 + np.clip(lit, 0, 1) * light + np.clip(lit, -1, 0) * shade)[..., None]; k = np.clip((line - d + .6) / 1.6, 0, 1)[..., None]; c = c * (1 - k) + np.array(ink, np.float32) * k; return np.dstack([np.clip(c, 0, 255), mask * 255])
def rod(H, w0, w1, tex, ink=(26, 20, 18), line=2.6):
    """A round shaft, w0 wide above and w1 below."""
    W = int(max(w0, w1)) + 8; y = np.arange(H)[:, None]; hw = (w0 + (w1 - w0) * y / H) / 2; x = (np.arange(W)[None] + .5 - W / 2) / hw; a = np.clip((1 - np.abs(x)) * hw + .5, 0, 1); sh = 1.18 - .95 * np.clip((x + .25), 0, 1) ** 1.6 - .5 * np.clip(-x - .45, 0, 1) + .55 * np.exp(-((x + .38) / .16) ** 2); c = tile(tex, H, W) * np.clip(sh, .25, 1.7)[..., None]; k = np.clip((line - (1 - np.abs(x)) * hw) / 1.5, 0, 1)[..., None]; c = c * (1 - k) + np.array(ink, np.float32) * k; return np.dstack([np.clip(c, 0, 255), a * 255])
def jewel(r, col):
    """A round cut stone with light inside."""
    n = int(r * 2 + 8); Y, X = np.mgrid[:n, :n]; x, y = (X + .5 - n / 2) / r, (Y + .5 - n / 2) / r; d = np.hypot(x, y); an = np.arctan2(y, x); fac = np.round(an / (np.pi / 4)) * np.pi / 4; q = x * np.cos(fac) + y * np.sin(fac); c = np.array(col, np.float32); l = .75 + .5 * np.clip(-(x * .6 + y * .8), -1, 1) + .25 * np.cos(fac * 3 + 1) * (q > .5); inner = np.exp(-((d / .55) ** 2)); o = c * l[..., None] * .8 + (255 - c * .3) * (inner * .55)[..., None]; hi = np.exp(-(((x + .35) ** 2 + (y + .4) ** 2) / .03)); o += 255 * hi[..., None] * .8; line = np.clip((np.abs(q - .52) < .025).astype(float) * .35 + np.clip((d - .93) / .05, 0, 1), 0, 1)[..., None]; o = o * (1 - line) + np.array((24, 18, 26), np.float32) * line; return np.dstack([np.clip(o, 0, 255), np.clip((1 - d) * r + .5, 0, 1) * 255])
def ring(w, h, tex, ink=(26, 20, 18)):
    m = poly((int(h) + 6, int(w) + 6), smooth([(3, h * .5 + 3), (w * .06 + 3, h * .12 + 3), (w * .5 + 3, 3), (w * .94 + 3, h * .12 + 3), (w + 3, h * .5 + 3), (w * .94 + 3, h * .88 + 3), (w * .5 + 3, h + 3), (w * .06 + 3, h * .88 + 3)], 5)); q = paint(m, tile(tex, *m.shape), ink, 2.2, 5, .8, .6); x = np.linspace(-1, 1, m.shape[1]); q[..., :3] *= np.clip(1.15 + .4 * np.exp(-((x + .4) / .2) ** 2) - .75 * np.clip(x, 0, 1) ** 2 - .4 * np.clip(-x - .6, 0, 1), .3, 1.6)[None, :, None]; q[..., :3] = np.clip(q[..., :3], 0, 255); return q
def patch(a, x0, y0, x1, y1): h, w = a.shape[:2]; return a[int(h * y0 / 100):int(h * y1 / 100), int(w * x0 / 100):int(w * x1 / 100), :3].copy()
# what each set is made of: metal (piece, box in hundredths), fittings, wood; colour of its magic
STUFF = {'wood': (('wood_greataxe_0', 10, 7, 32, 14), ('wood_hammer_0', 6, 12, 32, 24), ('wood_greataxe_0', 47, 45, 55, 62), (150, 210, 90)),
         'stone': (('stone_greataxe_0', 14, 8, 36, 20), ('stone_mace_0', 38, 40, 60, 60), ('stone_greataxe_0', 47, 42, 56, 62), (200, 190, 150)),
         'iron': (('iron_shield_0', 24, 24, 38, 36), ('iron_mace_0', 42, 45, 58, 62), ('iron_greataxe_0', 47, 45, 54, 59), (150, 190, 230)),
         'gold': (('gold_greataxe_0', 10, 9, 34, 22), ('gold_mace_0', 42, 43, 58, 62), ('gold_hammer_0', 47, 52, 53, 78), (240, 70, 80)),
         'diamond': (('diamond_shield_0', 16, 16, 42, 42), ('diamond_pick_0', 44, 68, 56, 88), ('diamond_greataxe_0', 47, 48, 54, 64), (170, 225, 255)),
         'dark': (('dark_hammer_0', 30, 20, 38, 26), ('dark_mace_0', 42, 42, 58, 62), ('dark_greataxe_0', 46, 42, 54, 60), (110, 245, 225)),
         'ice': (('ice_hammer_0', 8, 8, 32, 25), ('ice_shield_0', 40, 40, 60, 60), ('ice_hammer_0', 45, 38, 55, 66), (150, 235, 255)),
         'fire': (('fire_hammer_0', 6, 8, 38, 26), ('fire_shield_0', 44, 44, 56, 56), ('fire_hammer_0', 46, 45, 54, 60), (255, 130, 40))}
def stuff(s):
    m, f, w, c = STUFF[s]; dim = {'iron': .70, 'diamond': .88}.get(s, 1); return patch(get(m[0]), *m[1:]) * dim, patch(get(f[0]), *f[1:]), patch(get(w[0]), *w[1:]), c
def haft(s): # the plain shaft of a set and how wide it is: taken from its spear or halberd
    n, y0, y1 = {'wood': ('wood_spear_0', 20, 100), 'stone': ('stone_spear_0', 24, 100), 'iron': ('iron_spear_0', 22, 100), 'gold': ('gold_spear_0', 27, 100), 'diamond': ('diamond_spear_0', 28, 100), 'dark': ('dark_spear_0', 30, 100), 'ice': ('ice_spear_0', 38, 100), 'fire': ('fire_spear_0', 35, 100)}[s]; q = rows(get(n), y0, y1); return q, width(q, 30, 70)
def grip(s, n=None):
    """The lower part of the set's mace: a grip for one hand, with its pommel."""
    y = {'wood': 68, 'stone': 62, 'iron': 63, 'gold': 63, 'diamond': 60, 'dark': 63, 'ice': 58, 'fire': 62}[s]; return rows(get(s + '_mace_0'), y, 100)
def blade(s): # a straight blade of the set, without its guard
    n, y = {'wood': ('wood_greatsword_0', 62), 'stone': ('stone_greatsword_0', 66), 'iron': ('iron_greatsword_0', 53), 'gold': ('gold_greatsword_0', 60), 'diamond': ('diamond_greatsword_0', 52), 'dark': ('dark_greatsword_0', 62), 'ice': ('ice_greatsword_0', 58), 'fire': ('fire_greatsword_0', 62)}[s]; return rows(get(n), 0, y)
def axe(s):
    a = get(s + '_greataxe_0') if os.path.exists(os.path.join(SRC, s + '_greataxe_0.png')) else None
    if a is not None:
        h, w = a.shape[:2]; y = {'wood': 36, 'stone': 37, 'iron': 40, 'gold': 35, 'diamond': 43}[s]; r = {'wood': .066, 'stone': .072, 'iron': .053, 'gold': .034, 'diamond': .048}[s] * h; c = w / 2; X = np.arange(w)[None] + .5; Y = np.arange(h)[:, None] / h * 100; cut = (Y < y) & (X > c + r); a[..., 3] *= ~cut; e = 1 - np.clip(np.abs(X - (c + r - 1.5)) / 3.5, 0, 1) * 1.; k = (e * (Y < y) * (X <= c + r) * (a[..., 3:4][..., 0] > 0) * (np.abs(Y - y / 2) < y))[..., None]; a[..., :3] = a[..., :3] * (1 - k * .8) + np.array((26, 20, 18)) * k * .8; g = h * .20; top = int(h * (y + 6) / 100); low = a[int(top + g):].copy(); mid = lambda q: [float(np.mean(np.nonzero(q[..., 3].mean(0) > 100)[0])), float(np.ptp(np.nonzero(q[..., 3].mean(0) > 100)[0]))]; (c0, w0), (c1, w1) = mid(a[top - 6:top]), mid(low[:6]); n = 60; o = np.zeros_like(low); xs = np.arange(w) + .5 # a shorter haft, joined where it is cut
        for i in range(len(low)):
            f = np.clip(i / n, 0, 1); f = f * f * (3 - 2 * f); k = (w1 / max(w0, 1)) * (1 - f) + f; sx = (xs - c1 - (c0 - c1)) * k + c1; j = np.clip(sx.astype(int), 0, w - 1); o[i] = low[i][j] * ((sx >= 0) & (sx < w))[:, None]
        q = np.vstack([a[:top], o]); e = np.clip(np.arange(-26, 27) / 26, -1, 1); s0 = blur(q[top - 26:top + 27], 3); f = (1 - np.abs(e))[:, None, None] * .7; q[top - 26:top + 27, :, :3] = q[top - 26:top + 27, :, :3] * (1 - f) + s0[..., :3] * f; band = ring(max(w0, w1) * 1.25, 44, stuff(s)[1]); return over(q, band, c0, top - 22)
    # ice and fire: a blade from the shield's rim and the hammer's stone on the haft of the mace
    m, f, wd, col = stuff(s); H, W = 1150, 900; o = blank(H, W); q = haft(s)[0]; gp = grip(s); k = 56 / width(gp, 20, 60); gp = scale(gp, k); sh = rod(H - gp.shape[0] - 40, 46, 50, wd); over(o, sh, W / 2, 60); over(o, gp, W / 2, 60 + sh.shape[0] - 14); c = W / 2
    pts = smooth([(c + 26, 120), (c - 60, 128), (c - 170, 92), (c - 262, 30), (c - 318, 130), (c - 338, 240), (c - 322, 340), (c - 262, 440), (c - 196, 350), (c - 120, 308), (c - 40, 298), (c + 26, 300)], 8); ms = poly((H, W), pts); hd = paint(ms, tile(m, H, W, 3), line=4, bevel=16, light=.7)
    edge = np.clip(((c - 200) - np.arange(W)) / 60, 0, 1)[None, :, None]; tip = tile(patch(get(s + '_greatsword_0'), 36, 10, 46, 40) if s == 'ice' else patch(get('fire_sword_0'), 8, 14, 42, 26), H, W, 5); hd[..., :3] = hd[..., :3] * (1 - edge * .75) + paint(ms, tip, line=4, bevel=20, light=.8)[..., :3] * edge * .75; over(o, hd, W / 2, 0); back = smooth([(c + 20, 140), (c + 90, 150), (c + 150, 120), (c + 168, 210), (c + 150, 300), (c + 90, 268), (c + 20, 280)], 8); over(o, paint(poly((H, W), back), tile(m, H, W, 4), line=4, bevel=14), W / 2, 0)
    bx = poly((H, W), [(c - 42, 96), (c + 42, 96), (c + 46, 326), (c - 46, 326)]); over(o, paint(bx, tile(f, H, W, 6), line=4, bevel=12), W / 2, 0); over(o, jewel(24, col), c, 184); return o
def greataxe(s):
    """Ice and fire: the blade of the axe on both sides of a long haft, a crystal on top."""
    m, f, wd, col = stuff(s); H, W = 1500, 900; o = blank(H, W); c = W / 2; q = haft(s)[0]; gp = grip(s); gp = scale(gp, 62 / width(gp, 20, 60)); sh = rod(H - gp.shape[0] - 60, 50, 56, wd); over(o, sh, c, 80); over(o, gp, c, 80 + sh.shape[0] - 14)
    pts = smooth([(c + 26, 150), (c - 60, 158), (c - 170, 118), (c - 270, 46), (c - 344, 150), (c - 372, 270), (c - 350, 392), (c - 276, 520), (c - 214, 420), (c - 128, 362), (c - 40, 348), (c + 26, 350)], 8); ms = poly((H, W), pts); hd = paint(ms, tile(m, H, W, 3), line=4, bevel=16, light=.7)
    edge = np.clip(((c - 226) - np.arange(W)) / 60, 0, 1)[None, :, None]; tip = tile(patch(get(s + '_greatsword_0'), 36, 10, 46, 40) if s == 'ice' else patch(get('fire_sword_0'), 8, 14, 42, 26), H, W, 5); hd[..., :3] = hd[..., :3] * (1 - edge * .75) + paint(ms, tip, line=4, bevel=20, light=.8)[..., :3] * edge * .75; over(o, hd, c, 0); over(o, flip(hd), c, 0)
    top = poly((H, W), smooth([(c - 34, 124), (c - 24, 70), (c, 14), (c + 24, 70), (c + 34, 124)], 5)); over(o, paint(top, tip, line=4, bevel=10, light=.8), c, 0); bx = poly((H, W), [(c - 48, 116), (c + 48, 116), (c + 52, 384), (c - 52, 384)]); over(o, paint(bx, tile(f, H, W, 6), line=4, bevel=12), c, 0); over(o, jewel(28, col), c, 222); return o
def pick(s):
    b = blade(s); m, f, wd, col = stuff(s); H, W = 1150, 1120; o = blank(H, W); c = W / 2; gp = grip(s); gp = scale(gp, 54 / width(gp, 20, 60)); sh = rod(H - gp.shape[0] - 40, 50, 52, wd); over(o, sh, c, 70); over(o, gp, c, 70 + sh.shape[0] - 14)
    over(o, bend(b, (H, W), [(c - 20, 150), (c - 180, 142), (c - 340, 180), (c - 500, 290)], 88), c, 0); over(o, bend(b, (H, W), [(c + 20, 150), (c + 150, 144), (c + 280, 172), (c + 390, 244)], 88, -1), c, 0); over(o, paint(poly((H, W), smooth([(c - 56, 92), (c + 56, 92), (c + 62, 150), (c + 56, 214), (c - 56, 214), (c - 62, 150)], 4)), tile(f, H, W, 2), line=4, bevel=13), c, 0); top = poly((H, W), smooth([(c - 30, 96), (c - 20, 62), (c, 30), (c + 20, 62), (c + 30, 96)], 5)); over(o, paint(top, tile(f, H, W, 5), line=3.5, bevel=8), c, 0); over(o, jewel(24, col), c, 124); return o
def shovel(s):
    m, f, wd, col = stuff(s); H, W = 1560, 460; o = blank(H, W); c = W / 2; sh = rod(1010, 44, 48, wd); over(o, sh, c, 400); w = 150; shape = smooth([(c, 26), (c - 70, 92), (c - 128, 190), (c - w, 320), (c - 140, 420), (c - 92, 452), (c, 460), (c + 92, 452), (c + 140, 420), (c + w, 320), (c + 128, 190), (c + 70, 92)], 8); ms = poly((H, W), shape); hd = paint(ms, tile(m, H, W, 3), line=4, bevel=18, light=.8, shade=.6); x = (np.arange(W) + .5 - c) / w; hd[..., :3] *= np.clip(1.05 - .35 * x + .28 * np.exp(-(x / .10) ** 2) - .22 * np.exp(-((x - .16) / .10) ** 2), .5, 1.5)[None, :, None]; hd[..., :3] = np.clip(hd[..., :3], 0, 255); over(o, hd, c, 0)
    if s not in ('wood', 'stone'):
        inner = np.asarray(Image.fromarray((ms * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(17))).astype(np.float32) / 255; y = np.arange(H)[:, None] + 0.; e = np.clip((.93 - inner) / .16, 0, 1) * np.clip((410 - y) / 60, 0, 1); b = blade(s); q = patch(b, 38, 25, 62, 80) if s != 'fire' else patch(get('fire_sword_0'), 8, 14, 42, 26); q = tile(q, H, W, 5) * (1.12 if s != 'diamond' else 1); e = e[..., None] * .9; hd = hd.copy(); ink_ = np.clip((ms - .5) * 4, 0, 1); lum = np.clip(paint(ms, q, line=4, bevel=10), 0, 255); hd[..., :3] = hd[..., :3] * (1 - e) + lum[..., :3] * e; hd[..., 3] = ms * 255; o[:480] = 0; over(o, sh, c, 400); over(o, hd, c, 0)
    neck = poly((H, W), smooth([(c - 34, 430), (c - 26, 330), (c, 270), (c + 26, 330), (c + 34, 430), (c + 32, 560), (c - 32, 560)], 6)); over(o, paint(neck, tile(f, H, W, 4), line=3.5, bevel=10), c, 0); over(o, ring(78, 30, f), c, 546)
    if s not in ('wood', 'stone'): over(o, jewel(15, col), c, 372)
    g = poly((H, W), smooth([(c - 112, 1404), (c - 100, 1382), (c, 1376), (c + 100, 1382), (c + 112, 1404), (c + 104, 1428), (c + 40, 1424), (c + 30, 1440), (c + 30, 1452), (c - 30, 1452), (c - 30, 1440), (c - 40, 1424), (c - 104, 1428)], 5)); over(o, ring(70, 28, f), c, 1340); over(o, paint(g, tile(wd, H, W, 7), line=4, bevel=14), c, 0); return o
def scythe(s):
    b = blade(s); m, f, wd, col = stuff(s); H, W = 1900, 1500; o = blank(H, W); c = W / 2; q, w = haft(s); q = scale(q, 46 / w); q = size(q, 1640); over(o, q, c, 210); over(o, bend(b, (H, W), [(c + 30, 182), (c - 160, 130), (c - 360, 150), (c - 540, 260), (c - 660, 430)], 150), c, 0); over(o, bend(b, (H, W), [(c - 10, 190), (c + 60, 150), (c + 130, 150), (c + 190, 190)], 84, -1), c, 0); k = poly((H, W), smooth([(c - 50, 150), (c, 128), (c + 50, 150), (c + 46, 280), (c + 34, 340), (c - 34, 340), (c - 46, 280)], 6)); over(o, paint(k, tile(f, H, W, 4), line=4, bevel=13), c, 0); over(o, jewel(24, col), c, 180); return o
def staff(s):
    b = blade(s); m, f, wd, col = stuff(s); H, W = 2150, 560; o = blank(H, W); c = W / 2; q, w = haft(s); q = size(scale(q, 44 / w), 1720); over(o, q, c, 420)
    over(o, bend(b, (H, W), [(c - 10, 440), (c - 120, 380), (c - 160, 250), (c - 100, 120), (c - 14, 40)], 62), c, 0); over(o, bend(b, (H, W), [(c + 10, 440), (c + 120, 380), (c + 160, 250), (c + 100, 120), (c + 34, 66)], 62, -1), c, 0); k = poly((H, W), smooth([(c - 34, 360), (c, 330), (c + 34, 360), (c + 40, 430), (c + 30, 520), (c - 30, 520), (c - 40, 430)], 6)); over(o, paint(k, tile(f, H, W, 4), line=4, bevel=12), c, 0); over(o, ring(72, 28, f), c, 506); over(o, jewel(74, col), c, 164); return o
def rapier(s):
    b = size(blade(s), 1000); k = 58 / width(b, 60, 90); b = size(b, 1000, b.shape[1] * k); m, f, wd, col = stuff(s); gp = grip(s); gp = scale(gp, 46 / width(gp, 20, 60)); H, W = 1012 + gp.shape[0], 520; o = blank(H, W); c = W / 2; over(o, gp, c, H - gp.shape[0]); over(o, b, c, 10); t = tile(f, H, W, 3); y = 985
    bow = lambda pts, w: np.maximum.reduce([poly((H, W), [(x0 - dy * w, y0 + dx * w), (x1 - dy * w, y1 + dx * w), (x1 + dy * w, y1 - dx * w), (x0 + dy * w, y0 - dx * w)]) for (x0, y0), (x1, y1) in zip(pts, pts[1:]) for dx, dy in [((x1 - x0) / (np.hypot(x1 - x0, y1 - y0) + 1e-6), (y1 - y0) / (np.hypot(x1 - x0, y1 - y0) + 1e-6))]])
    over(o, paint(bow(smooth([(c, y), (c + 90, y + 30), (c + 104, y + 150), (c + 60, H - 120), (c + 10, H - 74)], 10, False), 9), t, line=3, bevel=6), c, 0); over(o, paint(bow(smooth([(c - 150, y - 10), (c - 90, y + 12), (c, y + 6), (c + 90, y + 12), (c + 150, y - 10)], 8, False), 12), t, line=3.4, bevel=8), c, 0); cup = poly((H, W), smooth([(c - 84, y + 12), (c - 60, y - 24), (c, y - 40), (c + 60, y - 24), (c + 84, y + 12), (c + 52, y + 50), (c, y + 62), (c - 52, y + 50)], 6)); over(o, paint(cup, t, line=3.6, bevel=14), c, 0); over(o, jewel(17, col), c, y - 10); return o
def flailgrip(s):
    gp = grip(s); gp = size(scale(gp, 60 / width(gp, 20, 60)), 520); m, f, wd, col = stuff(s); o = blank(590, 200); over(o, gp, 100, 62); over(o, ring(78, 40, f), 100, 46); q = poly((590, 200), [(100 + 24 * np.cos(a), 30 + 24 * np.sin(a)) for a in np.linspace(0, 6.283, 40)]) * (1 - poly((590, 200), [(100 + 11 * np.cos(a), 30 + 11 * np.sin(a)) for a in np.linspace(0, 6.283, 40)])); over(o, paint(q, tile(f, 590, 200), line=2.4, bevel=5), 100, 0); return o
def hang(a, s, turned=True):
    f = stuff(s)[1]; a = a[::-1, ::-1].copy() if turned else a; h, w = a.shape[:2]; k = w / 470; o = blank(h + 70 * k, w); over(o, a, w / 2, 66 * k); n = int(100 * k); q = poly((n, n), [(n / 2 + n * .34 * np.cos(z), n / 2 + n * .34 * np.sin(z)) for z in np.linspace(0, 6.283, 40)]) * (1 - poly((n, n), [(n / 2 + n * .17 * np.cos(z), n / 2 + n * .17 * np.sin(z)) for z in np.linspace(0, 6.283, 40)])); under = o.copy(); o = blank(h + 70 * k, w); over(o, paint(q, tile(f, n, n), line=2.4, bevel=5), w / 2, 0); over(o, under, w / 2, 0); over(o, ring(120 * k, 34 * k, f), w / 2, 62 * k); return o
def flailball(s):
    if s == 'dark': return hang(rows(get('dark_flailhead_0'), 0, 36.5), s)
    if s in ('ice', 'fire', 'diamond'): y = {'ice': 37, 'fire': 34, 'diamond': 45}[s]; a = rows(get(s + '_mace_0'), 0, y); return hang(a, s)
    m, f, wd, col = stuff(s); n = 470; o = blank(n, n); c = n / 2; t = tile(m, n, n, 2)
    for i in range(8): a = i * np.pi / 4; d, e = np.cos(a), np.sin(a); p = [(c + d * 120 - e * 34, c + e * 120 + d * 34), (c + d * 214, c + e * 214), (c + d * 120 + e * 34, c + e * 120 - d * 34)]; over(o, paint(poly((n, n), p), t * 1.1, line=3, bevel=9), c, 0)
    Y, X = np.mgrid[:n, :n]; r = np.hypot(X - c, Y - c) / 140; b = paint(poly((n, n), [(c + 140 * np.cos(a), c + 140 * np.sin(a)) for a in np.linspace(0, 6.283, 90)]), t, line=4, bevel=10); b[..., :3] *= np.clip(1.25 - .75 * np.hypot(X - c + 50, Y - c + 55)[..., None] / 190, .35, 1.3); over(o, b, c, 0)
    for x, y in ((0, 0), (-70, -62), (70, -62), (-70, 62), (70, 62)): p = [(c + x + 30 * np.cos(a), c + y + 30 * np.sin(a)) for a in np.arange(6) * np.pi / 3 + .5]; over(o, paint(poly((n, n), p), t * 1.12, line=2.8, bevel=14, light=.9), c, 0)
    return hang(o[int(c - 128):], s, False)
# guns lie with the muzzle up; what is left in the picture is their underside
def gun(s, kind):
    m, f, wd, col = stuff(s); wood = tile(wd, 1700, 700, 2) if s not in ('gold', 'diamond', 'ice') else tile(patch(get('wood_greataxe_0'), 47, 45, 55, 62) if s != 'ice' else wd, 1700, 700, 2); metal = lambda H, W, k=3: tile(m if s in ('stone', 'fire', 'dark', 'ice', 'wood') else f, H, W, k)
    if kind == 'pistol':
        H, W = 760, 560; o = blank(H, W); c = W / 2; st = smooth([(c - 6, 330), (c + 30, 340), (c + 34, 560), (c + 6, 640), (c - 70, 690), (c - 150, 734), (c - 196, 700), (c - 176, 640), (c - 96, 596), (c - 44, 540), (c - 30, 420)], 7); over(o, paint(poly((H, W), st), wood[:H, :W], line=4, bevel=17), c, 0)
        br = rod(420, 46, 58, m if s in ('stone', 'fire', 'dark', 'ice', 'wood') else f); over(o, br, c + 22, 24); over(o, ring(74, 40, f), c + 22, 14); over(o, ring(66, 26, f), c + 22, 190); lk = poly((H, W), smooth([(c - 14, 400), (c + 46, 392), (c + 58, 470), (c + 46, 560), (c - 6, 566), (c - 22, 480)], 5)); over(o, paint(lk, metal(H, W), line=3.6, bevel=12), c, 0); ham = poly((H, W), smooth([(c + 44, 540), (c + 80, 560), (c + 96, 610), (c + 70, 622), (c + 40, 590)], 5)); over(o, paint(ham, metal(H, W, 5), line=3, bevel=8), c, 0); tr = poly((H, W), smooth([(c - 22, 430), (c - 74, 450), (c - 86, 510), (c - 60, 548), (c - 24, 546), (c - 28, 530), (c - 54, 530), (c - 70, 504), (c - 62, 464), (c - 22, 446)], 4)); over(o, paint(tr, metal(H, W, 6), line=2.4, bevel=4), c, 0); over(o, jewel(19, col), c + 16, 460); cap = poly((H, W), smooth([(c - 196, 700), (c - 176, 650), (c - 140, 690), (c - 146, 740)], 5)); over(o, paint(cap, tile(f, H, W, 7), line=3.4, bevel=9), c, 0); return o
    H, W = 1400, 460; o = blank(H, W); c = W / 2; st = smooth([(c + 26, 560), (c + 30, 880), (c + 44, 990), (c + 30, 1090), (c + 28, 1330), (c + 10, 1384), (c - 120, 1384), (c - 142, 1340), (c - 92, 1130), (c - 44, 1000), (c - 34, 860), (c - 26, 560)], 7); over(o, paint(poly((H, W), st), wood[:H, :W], line=4, bevel=20), c, 0); butt = poly((H, W), smooth([(c + 28, 1330), (c + 8, 1388), (c - 122, 1388), (c - 144, 1338), (c - 60, 1346)], 5)); over(o, paint(butt, tile(f, H, W, 7), line=3.6, bevel=12), c, 0); t = m if s in ('stone', 'fire', 'dark', 'ice', 'wood') else f
    if kind == 'rifle':
        fore = poly((H, W), smooth([(c - 30, 330), (c + 24, 330), (c + 30, 780), (c - 38, 780)], 4)); over(o, rod(900, 34, 50, t), c + 14, 24); over(o, paint(fore, wood[200:200 + H, 100:100 + W], line=3.6, bevel=12), c, 0); over(o, rod(560, 32, 42, t), c + 20, 230); over(o, ring(56, 42, f), c + 14, 12)
        for y in (320, 520, 700): over(o, ring(72, 24, f), c + 2, y)
        sc = rod(300, 38, 34, f); over(o, sc, c + 62, 690); over(o, ring(50, 28, f), c + 62, 680); over(o, ring(48, 24, f), c + 62, 972); over(o, jewel(15, col), c + 62, 676)
    else:
        for e in (-19, 23): over(o, rod(820, 42, 50, t), c + e, 30); over(o, ring(54, 34, f), c + e, 20)
        fore = poly((H, W), smooth([(c - 44, 460), (c + 46, 460), (c + 50, 760), (c - 50, 760)], 4)); over(o, paint(fore, wood[200:200 + H, 100:100 + W], line=3.6, bevel=16), c, 0); over(o, ring(104, 26, f), c + 2, 300)
    lk = poly((H, W), smooth([(c - 40, 790), (c + 46, 780), (c + 56, 880), (c + 46, 986), (c - 30, 990), (c - 48, 890)], 5)); over(o, paint(lk, metal(H, W), line=3.8, bevel=14), c, 0); tr = poly((H, W), smooth([(c - 40, 880), (c - 100, 900), (c - 112, 960), (c - 84, 1006), (c - 40, 1000), (c - 42, 984), (c - 78, 988), (c - 96, 956), (c - 86, 914), (c - 40, 896)], 4)); over(o, paint(tr, metal(H, W, 6), line=2.6, bevel=5), c, 0); ham = poly((H, W), smooth([(c + 40, 950), (c + 78, 972), (c + 92, 1020), (c + 64, 1030), (c + 36, 1000)], 5)); over(o, paint(ham, metal(H, W, 5), line=3, bevel=8), c, 0); over(o, jewel(22, col), c + 4, 862); return o
def crest(a):
    """The gold shield bears the mark of Hollowpeak: a hollow mountain under a star."""
    H, W = a.shape[:2]; k = H / 231; c, d = W / 2, H / 2; Y, X = np.mgrid[:H, :W]; r = np.hypot(X - c, Y - d) / k; bg = np.array((206, 158, 62), np.float32) * np.clip(1.22 - .62 * np.hypot(X - c + 16 * k, Y - d + 18 * k)[..., None] / (62 * k), .55, 1.25); g = a[..., :3] - blur(a, 6)[..., :3]; q = bg + np.roll(g, int(70 * k), 1) * .25; e = np.clip((50.5 - r) / 1.6, 0, 1)[..., None]; a[..., :3] = a[..., :3] * (1 - e) + np.clip(q, 0, 255) * e; P = lambda p: [(c + x * k, d + y * k) for x, y in p]
    peak = poly((H, W), P([(-40, 24), (-22, -4), (-16, 3), (0, -24), (14, 0), (21, -7), (40, 24)])); hollow = poly((H, W), smooth(P([(-11, 24.6), (-10, 12), (0, 2), (10, 12), (11, 24.6)]), 6)); ray = []
    for i in range(16): z = i * np.pi / 8; ray.append((0 + np.sin(z) * (9.5 if i % 4 == 0 else 5.2 if i % 2 == 0 else 2.4), -35 - np.cos(z) * (9.5 if i % 4 == 0 else 5.2 if i % 2 == 0 else 2.4)))
    base = poly((H, W), P([(-44, 28), (44, 28), (38, 34), (-38, 34)])); t = np.ones((H, W, 3), np.float32) * np.array((236, 192, 92), np.float32); over(a, paint(peak * (1 - hollow), t, ink=(84, 52, 18), line=3, bevel=11, light=.45, shade=.5), W / 2, 0); over(a, paint(poly((H, W), P(ray)), t * 1.06, ink=(84, 52, 18), line=2.4, bevel=6, light=.4), W / 2, 0); over(a, paint(base, t, ink=(84, 52, 18), line=2.6, bevel=6, light=.4), W / 2, 0); return a
def guard(a):
    """The golden greatsword gets the winged guard of the iron one, in its own gold."""
    H, W = a.shape[:2]; b = get('iron_greatsword_0'); g = rows(b, 65.8, 75.5); L = lambda q: q[..., :3] @ np.array([.3, .59, .11], np.float32); g[..., :3] = np.clip(np.array((230, 178, 74), np.float32) * (L(g) / 128)[..., None] ** .95, 0, 255); g = size(g, g.shape[0] * 1.02, g.shape[1] * .98); o = blank(H, max(W, g.shape[1] + 20)); c = o.shape[1] / 2; over(o, a, c, 0); over(o, g, c, H * .668); r = rows(a, 69.5, 79); over(o, core(r, width(r, 20, 80) * .8), c, H * .695); return o
def make(s):
    try:
        for n, f in (('axe', axe), ('greataxe', greataxe), ('pick', pick), ('shovel', shovel), ('scythe', scythe), ('staff', staff), ('rapier', rapier), ('flailgrip', flailgrip), ('flailball', flailball), ('pistol', lambda q: gun(q, 'pistol')), ('rifle', lambda q: gun(q, 'rifle')), ('scatter', lambda q: gun(q, 'scatter'))):
            have = {'axe': ('dark',), 'greataxe': ('wood', 'stone', 'iron', 'gold', 'diamond', 'dark'), 'pick': ('stone', 'iron', 'gold', 'diamond', 'dark'), 'scythe': ('dark',), 'rapier': ('wood', 'ice', 'fire'), 'flailgrip': ('dark',)}.get(n, ())
            if s not in have: put('%s_%s_0' % (s, n), f(s))
        if s == 'gold':
            for n, f in (('gold_shield_0', crest), ('gold_greatsword_0', guard)):
                raw = os.path.join(SRC, 'raw_' + n + '.png')
                if not os.path.exists(raw): os.rename(os.path.join(SRC, n + '.png'), raw)
                put(n, f(np.asarray(Image.open(raw).convert('RGBA')).astype(np.float32)))
        return s + ' ok'
    except Exception as e:
        import traceback; return s + ' FAILED\n' + '\n'.join([q[:200] for q in traceback.format_exc().splitlines() if not q.startswith("    ")][-7:])
if __name__ == '__main__':
    with ProcessPoolExecutor(8) as ex:
        for r in ex.map(make, sys.argv[2:] or SETS): print(r)
