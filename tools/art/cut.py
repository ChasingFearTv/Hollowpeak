"""Cuts the weapons out of the picture sheets: python tools/art/cut.py <folder of pictures> <output folder> [only]. weapons.txt says roughly where each one is; the exact edge is found
here: from the inside and from the wall the cheapest way to every pixel is measured. Crossing an edge is dear for both, walking over what looks like the wall is dear for the weapon and
walking over what does not is dear for the wall; each pixel belongs to whoever reaches it cheaper. The pictures are only read. Each result stands upright, tip up, its outline in the
alpha channel, SCALE times the size of the picture; the middle column is the axis of the weapon. repair.txt then mends the places where hooks and shadows covered something."""
import sys, os, functools, numpy as np
from PIL import Image, ImageDraw, ImageFilter
from numba import njit
from concurrent.futures import ThreadPoolExecutor
SCALE = 2; HERE = os.path.dirname(os.path.abspath(__file__))
@njit(cache=True, nogil=True)
def reach(cost, seed, shut, rounds):
    h, w = cost.shape; d = np.where(seed, 0.0, 1e18); D = 1.41421356
    for r in range(rounds):
        moved = 0; back = r % 2 == 1; s = 1 if back else -1
        for a in range(h):
            y = h - 1 - a if back else a
            for b in range(w):
                x = w - 1 - b if back else b
                if shut[y, x]: continue
                best = d[y, x]; c = cost[y, x]
                for (yy, xx, m) in ((y, x + s, 1.0), (y + s, x, 1.0), (y + s, x + s, D), (y + s, x - s, D)):
                    if 0 <= yy < h and 0 <= xx < w:
                        v = d[yy, xx] + m * (c + cost[yy, xx]) * .5
                        if v < best - 1e-9: best = v
                if best < d[y, x]: d[y, x] = best; moved += 1
        if moved == 0: break
    return d
@njit(cache=True, nogil=True)
def biggest(m):
    """Keeps only the largest connected piece."""
    h, w = m.shape; L = np.zeros((h, w), np.int32); n = 0; bn = 0; bi = 0; st = np.zeros((h * w, 2), np.int64)
    for y in range(h):
        for x in range(w):
            if m[y, x] and L[y, x] == 0:
                n += 1; k = 1; st[0] = (y, x); L[y, x] = n; c = 0
                while k > 0:
                    k -= 1; a = st[k, 0]; b = st[k, 1]; c += 1
                    for (yy, xx) in ((a, b + 1), (a, b - 1), (a + 1, b), (a - 1, b)):
                        if 0 <= yy < h and 0 <= xx < w and m[yy, xx] and L[yy, xx] == 0: L[yy, xx] = n; st[k] = (yy, xx); k += 1
                if c > bn: bn = c; bi = n
    return L == bi
def box(a, r):
    k = 2 * r + 1; q = np.pad(a, ((r + 1, r), (r + 1, r)), 'edge').cumsum(0).cumsum(1); return (q[k:, k:] - q[:-k, k:] - q[k:, :-k] + q[:-k, :-k]) / (k * k)
def blur(a, r): return box(box(a, r), r)
def unlike(a, wall, r=13):
    """How different every pixel is from the wall around it, measured in what is usual there."""
    f = a.astype(np.float64); m = wall.astype(np.float64); n = blur(m, r) + 1e-4; d = np.zeros(m.shape)
    for c in range(3): u = blur(f[..., c] * m, r) / n; v = np.maximum(blur(f[..., c] ** 2 * m, r) / n - u * u, 0); d += (f[..., c] - u) ** 2 / (v + 70)
    return np.sqrt(d / 3)
def outline(s):
    t = s.split(); v = [float(q) for q in t[1:]]
    if t[0] == 'm': a = v[0]; q = list(zip(v[1::2], v[2::2])); return q + [(2 * a - x, y) for x, y in q[::-1]]
    if t[0] == 'h': a = v[0]; q = list(zip(v[1::2], v[2::2])); return q + [(x, 2 * a - y) for x, y in q[::-1]]
    if t[0] == 'o': return [(v[0] + v[2] * np.cos(k * np.pi / 90), v[1] + v[2] * np.sin(k * np.pi / 90)) for k in range(180)]
    if t[0] == 'c':
        x0, y0, x1, y1, r = v; n = np.hypot(x1 - x0, y1 - y0) + 1e-6; w = np.arctan2(y1 - y0, x1 - x0); return [(x1 + r * np.cos(w + k * np.pi / 18), y1 + r * np.sin(w + k * np.pi / 18)) for k in range(-9, 10)] + [(x0 - r * np.cos(w + k * np.pi / 18), y0 - r * np.sin(w + k * np.pi / 18)) for k in range(-9, 10)]
    return list(zip(v[::2], v[1::2]))
@functools.lru_cache(400)
def filled(text, size):
    """The traced shape at four times the size, so that half pixels count."""
    im = Image.new('L', (size[0] * 4, size[1] * 4), 0); g = ImageDraw.Draw(im)
    for hole in (False, True):
        for s in text.split(';'):
            if (s.split()[0] == '-') == hole: g.polygon([(x * 4 + 2, y * 4 + 2) for x, y in outline(s)], fill=0 if hole else 255)
    return im
def shapes(text, size, grown):
    """The traced shape, made larger (grown > 0) or smaller by so many pixels."""
    im = filled(text, size); b = im.getbbox(); k = 2 * int(abs(grown) * 4) + 1; p = k + 4; b = (max(0, b[0] - p) // 4 * 4, max(0, b[1] - p) // 4 * 4, min(im.width, (b[2] + p) // 4 * 4 + 4), min(im.height, (b[3] + p) // 4 * 4 + 4)); q = im.crop(b)
    if k > 1:
        for _ in range((k - 1) // 4): q = q.filter(ImageFilter.MaxFilter(5) if grown > 0 else ImageFilter.MinFilter(5))
    q = q.resize((q.width // 4, q.height // 4), Image.BOX); o = Image.new('L', size, 0); o.paste(q, (b[0] // 4, b[1] // 4)); return np.asarray(o) > 127
def edges(a):
    f = a.astype(np.float32) / 255 * np.array([.9, 1.2, .8], np.float32); g = np.zeros(f.shape[:2], np.float32)
    for dy, dx in ((0, 1), (1, 0), (1, 1), (1, -1)):
        d = np.sqrt(((np.roll(f, (dy, dx), (0, 1)) - f) ** 2).sum(2)); g = np.maximum(g, np.maximum(d, np.roll(d, (-dy, -dx), (0, 1))))
    return g
def segment(im, items):
    a = np.asarray(im); soft = np.asarray(im.filter(ImageFilter.GaussianBlur(.7))); G = edges(soft) ** 1.4; size = im.size; near = np.zeros(a.shape[:2], bool); out = []
    for it in items: near |= shapes(it[4], size, 1)
    ring = np.asarray(Image.fromarray((near * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(31))).astype(bool); D = unlike(soft, ring & ~near, 9); like = np.clip((D - .9) / 1.6, 0, 1); cw = .004 + G + .045 * like; co = .004 + G + .030 * (1 - like)
    for it in items: # the edge may lie this far from the traced line
        lim = shapes(it[4], size, 2.5); core = shapes(it[4], size, -2.5); b = Image.fromarray(lim.astype(np.uint8)).getbbox(); x0, y0, x1, y1 = max(0, b[0] - 3), max(0, b[1] - 3), min(size[0], b[2] + 3), min(size[1], b[3] + 3); s = (slice(y0, y1), slice(x0, x1)); t = np.asarray(shapes(it[4], size, 0)).astype(np.float32); t = np.asarray(Image.fromarray((t * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.2))).astype(np.float32) / 255
        none = np.zeros(lim[s].shape, bool); pull = .05; dw = reach(cw[s] + pull * t[s], ~lim[s], none, 60); do = reach(co[s] + pull * (1 - t[s]), core[s], ~lim[s], 60); m = np.zeros(a.shape[:2], bool); m[s] = do < dw; out.append(m)
    return out
def patch(im, sheet):
    """Paint over the hooks, see patch.txt."""
    a = np.asarray(im).astype(np.float32).copy(); f = os.path.join(HERE, 'patch.txt')
    for l in (open(f) if os.path.exists(f) else []):
        if l[0] == '#' or l.split()[:1] != [sheet]: continue
        x0, y0, x1, y1, dx, dy = [int(v) for v in l.split()[1:]]; X, Y = np.arange(x0, x1), np.arange(y0, y1); k = np.clip(np.minimum(X - x0 + 1, x1 - X) / 3., 0, 1)[None, :, None] * np.clip(np.minimum(Y - y0 + 1, y1 - Y) / 3., 0, 1)[:, None, None]; a[y0:y1, x0:x1] = a[y0:y1, x0:x1] * (1 - k) + a[y0 + dy:y1 + dy, x0 + dx:x1 + dx] * k
    return Image.fromarray(a.astype(np.uint8))
def upright(im, m, ax):
    q = im.resize((im.width * SCALE, im.height * SCALE), Image.LANCZOS); mm = Image.fromarray((m * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.1)).resize(q.size, Image.BICUBIC); q.putalpha(mm)
    x0, y0, x1, y1 = [v * SCALE for v in ax]; ang = np.degrees(np.arctan2(x1 - x0, y0 - y1)); b = mm.getbbox(); cx, cy = (x0 + x1) / 2, (y0 + y1) / 2; R = int(max(abs(b[0] - cx), abs(b[2] - cx), abs(b[1] - cy), abs(b[3] - cy)) * 1.45) + 8
    q = q.transform((2 * R, 2 * R), Image.EXTENT, (cx - R, cy - R, cx + R, cy + R), Image.NEAREST).rotate(ang, Image.BICUBIC); a = np.asarray(q); on = np.nonzero(a[..., 3] > 127); w = max(R - on[1].min(), on[1].max() - R + 1) + 6; return a[max(0, on[0].min() - 6):on[0].max() + 7, max(0, R - w):R + w].copy()
def even(a, mode):
    """Brings both halves of something symmetric together. The outline: the mean of both sides, but where they disagree much the smaller one is right, the rest is wall or hook."""
    al = a[..., 3].astype(np.float32); best = (1e18, 0)
    for s in range(-14, 15): e = np.abs(al - np.roll(al[:, ::-1], s, 1)).sum(); best = min(best, (e, s))
    s = best[1]; a = np.roll(a, -(s // 2), 1); al = a[..., 3].astype(np.float32); b = np.roll(al[:, ::-1], s - 2 * (s // 2), 1); f = lambda v: np.asarray(Image.fromarray(v.astype(np.uint8)).filter(ImageFilter.GaussianBlur(3))).astype(np.float32)
    p, q = f(al), f(b); lo = np.minimum(al, b); a[..., 3] = np.where(np.abs(p - q) > 70, lo, (al + b) / 2).astype(np.uint8); return a
def mend(a, ops):
    """copy y0 y1 dy: takes rows from further along the haft; turn y0 y1 side: takes the other half's mirror image; rod y0 y1: straightens both edges; all in hundredths of the height."""
    H, W = a.shape[:2]
    for o in ops:
        t = o.split(); v = [float(q) for q in t[1:4]]; y0, y1 = int(v[0] * H / 100), int(v[1] * H / 100)
        if t[0] == 'copy':
            d = int(v[2] * H / 100); n = y1 - y0; src = a[y0 + d:y1 + d].copy(); k = np.minimum(np.arange(n) + 1, n - np.arange(n)) / 5.; k = np.clip(k, 0, 1)[:, None, None]; a[y0:y1] = (a[y0:y1] * (1 - k) + src * k).astype(np.uint8)
        elif t[0] == 'turn':
            m = a[y0:y1, ::-1].copy(); c = W // 2
            if v[2] > 0: a[y0:y1, c:] = m[:, c:]
            else: a[y0:y1, :c] = m[:, :c]
        elif t[0] == 'cutx': # everything right (or left, side < 0) of so many hundredths of the width goes
            x = int(float(t[4]) * W / 100); s = a[y0:y1, x:] if v[2] > 0 else a[y0:y1, :x]; s[..., 3] = 0
        elif t[0] == 'rod':
            on = a[y0:y1, :, 3] > 127; c = W // 2; l = np.zeros(y1 - y0); r = np.zeros(y1 - y0)
            for i in range(y1 - y0):
                row = np.nonzero(on[i])[0]
                if len(row): l[i], r[i] = row[0], row[-1]
                else: l[i], r[i] = c, c
            k = int(v[2] * H / 100) | 1; pad = lambda q: np.pad(q, k // 2, 'edge'); med = lambda q: np.array([np.median(z) for z in np.lib.stride_tricks.sliding_window_view(pad(q), k)]); l, r = med(l), med(r); g = np.ones(9) / 9; sm = lambda q: np.convolve(np.pad(q, 4, 'edge'), g, 'valid'); l, r = sm(l), sm(r); X = np.arange(W)[None]
            z = np.clip(np.minimum(X - l[:, None], r[:, None] - X) + .5, 0, 1); a[y0:y1, :, 3] = (z * 255).astype(np.uint8)
    return a
def spread(a):
    """Lets the colours run on beyond the outline, so that no wall shows at the edge."""
    al = a[..., 3].astype(np.float32); f = a[..., :3].astype(np.float32); w = (al > 200).astype(np.float32); c = f * w[..., None]
    for r in (1, 1, 2, 2, 4, 8, 16, 32):
        n = np.stack([box(c[..., i], r) for i in range(3)], -1); u = box(w, r)[..., None]; hole = (w[..., None] < .5) & (u > 1e-3); c = np.where(hole, n / np.maximum(u, 1e-3), c); w = np.where(hole[..., 0], 1, w)
    a[..., :3] = np.clip(c, 0, 255).astype(np.uint8); return a
def piece(im, m, ax, name, ops, out):
    if m.shape != (im.height, im.width): q = np.zeros((im.height, im.width), bool); q[:m.shape[0], :m.shape[1]] = m; m = q
    a = upright(im, m, ax)
    if 'round' in ops: # a round shield: the best circle
        on = np.nonzero(a[..., 3] > 127); cy = (np.percentile(on[0], .3) + np.percentile(on[0], 99.7)) / 2; cx = (np.percentile(on[1], .3) + np.percentile(on[1], 99.7)) / 2; r = np.sqrt((a[..., 3] > 127).sum() / np.pi); Y, X = np.mgrid[:a.shape[0], :a.shape[1]]; a[..., 3] = (np.clip(r - np.hypot(X - cx, Y - cy) + .5, 0, 1) * 255).astype(np.uint8)
    if 'even' in ops: a = even(a, 0)
    a = mend(a, [o for o in ops if ' ' in o]); k = biggest(a[..., 3] > 110); a[..., 3] = np.where(k, a[..., 3], 0); s = np.asarray(Image.fromarray(a[..., 3]).filter(ImageFilter.MedianFilter(5)).filter(ImageFilter.GaussianBlur(1.4))).astype(np.float32); a[..., 3] = np.clip((s - 138) * 3.2 + 128, 0, 255).astype(np.uint8)
    Image.fromarray(spread(a)).save(os.path.join(out, name + '.png'), compress_level=1)
def main():
    src, out = sys.argv[1], sys.argv[2]; only = sys.argv[3] if len(sys.argv) > 3 else ''; os.makedirs(out, exist_ok=True); read = lambda n: [l.strip() for l in open(os.path.join(HERE, n)) if l.strip() and l[0] != '#']; sheets = {}
    fix = {}
    if os.path.exists(os.path.join(HERE, 'repair.txt')):
        for l in read('repair.txt'): k, v = l.split('|'); fix[k.strip()] = [q.strip() for q in v.split(';') if q.strip()]
    for l in read('weapons.txt'): a = l.split('|'); n = a[0].split(); sheets.setdefault(n[3], []).append((n[0], n[1], n[2], [float(v) for v in a[1].split()], a[2]))
    for sh, items in sheets.items():
        if only and not any(only in i[0] for i in items): continue
        im = Image.open(os.path.join(src, '1000012%s.jpg' % sh)).convert('RGB'); ms = segment(im, items); im = patch(im, sh); jobs = []
        for it, m in zip(items, ms):
            on = np.nonzero(m); p = 12; x0, x1, y0, y1 = max(0, on[1].min() - p), on[1].max() + p, max(0, on[0].min() - p), on[0].max() + p; ax = [it[3][0] - x0, it[3][1] - y0, it[3][2] - x0, it[3][3] - y0]; name = '%s_%s_%s' % it[:3]; jobs.append((im.crop((x0, y0, x1, y1)), m[y0:y1, x0:x1], ax, name, fix.get(name, []), out))
        with ThreadPoolExecutor(6) as ex: list(ex.map(lambda j: piece(*j), jobs))
        print(sh, len(items), flush=True)
if __name__ == '__main__': main()
