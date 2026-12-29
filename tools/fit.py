"""Cuts the sheets of village pieces and lays every piece into its block: straightened, squared, and stretched to the block's edges.
   python -I tools/fit.py [-dry] [names, parted by commas; all without]      sheets: sources/tripo/vil1..5/model.glb, result: art/models/<name>.glb
   Measures are metres in the block: x 0..1 to the right, y up, z from the wall at 0 towards whoever looks at it. In the file the middle of the block's floor is 0, front +z."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import split
from PIL import Image
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT = os.path.join(ROOT, 'art', 'models')
SHEETS = {1: "Banner,Pennant,Painting/Rug,Cobweb,Climbing Ivy/Window Shutters,Window Flower Box", 2: "Candles,Harp,Telescope/Map Table,Painted Vases,Potted Shrub/Flower Box,Crate",
          3: "Shelf of Clay Dolls,Shelf of Potions,Reed Wall/Founder's Statue,Village Bell,Chimney Pot/Pile of Bones,Spikes", 4: "Smith's Sign,Wall Lantern,Weather Vane/Torch,Door,Ladder/Railing,Iron Bars",
          5: "Chain,Carved Bracket,Carved Roof Boards/Timber Stud,Timber Brace L,Crossed Timber Brace/Palisade Log,Pointed Palisade Log"}
_read = {}
def sheet(k):
    if k not in _read:
        v, n, u, f, pics, m = split.read(os.path.join(ROOT, 'sources', 'tripo', 'vil%d' % k, 'model.glb')); raw = lambda q: np.stack([q[:, 2], q[:, 1], -q[:, 0]], 1); v, n = raw(v), raw(n)
        _read[k] = v, n, u, f, pics, m, {name: on for name, on, b in split.things(v, f, [r.split(',') for r in SHEETS[k].split('/')])}
    return _read[k]

class Piece:
    """A piece of a sheet, its corners its own."""
    def __init__(s, k, name, most):
        v, n, u, f, pics, m, on = sheet(k); g = split.fewer(v, u, f[on[name]], most); t, i = np.unique(g, return_inverse=True); s.v, s.n, s.u, s.f, s.pics, s.m = v[t].copy(), n[t].copy(), u[t].copy(), i.reshape(-1, 3), pics, m; s.n /= np.linalg.norm(s.n, axis=1)[:, None] + 1e-12
    @staticmethod
    def plant(k, name, pot, most, leaves, whole=False):
        """A pot with a plant; pot(height 0..1, h, s, v) says what is pot. The pot is thinned well, the leaves are drawn together in small cells."""
        v, n, u, f, pics, m, on = sheet(k); g = f[on[name]]; q = np.asarray(pics['base']); c = u[g].mean(1); c = q[np.clip((c[:, 1] * q.shape[0]).astype(int), 0, q.shape[0] - 1), np.clip((c[:, 0] * q.shape[1]).astype(int), 0, q.shape[1] - 1)]; y = v[g][:, :, 1].mean(1); y = (y - y.min()) / np.ptp(y); p = pot(y, *hsv(c))
        if whole: w = split.weld(v, np.ptp(v, 0).max() * 2e-5); e = split.groups(w.max() + 1, split.edges(w[g]))[w[g[:, 0]]]; e = np.unique(e, return_inverse=True)[1]; p = (np.bincount(e, p.astype(float)) / np.bincount(e))[e] > .5
        a = split.fewer(v, u, g[p], most); b = split.fewer(v, u, g[~p], leaves); v = v.copy(); b = cells(v, b, leaves); print('  ', name, 'triangles', len(a), len(b)); s = object.__new__(Piece); g = np.concatenate([a, b]); t, i = np.unique(g, return_inverse=True); s.v, s.n, s.u, s.f, s.pics, s.m = v[t].copy(), n[t].copy(), u[t].copy(), i.reshape(-1, 3), pics, m; s.n /= np.linalg.norm(s.n, axis=1)[:, None] + 1e-12; return s
    def rod(s, a, b, r):
        """Something long and upright, laid from one point to another."""
        a, b = np.array(a, float), np.array(b, float); L = np.linalg.norm(b - a); s.box((-r, r), (0, L), (-r, r)); y = (b - a) / L; x = np.cross(y, (0, 0, 1.)); x = x / np.linalg.norm(x) if np.linalg.norm(x) > .1 else np.array((1., 0, 0)); z = np.cross(x, y); R = np.stack([x, y, z], 1); s.v, s.n = s.v @ R.T + a, s.n @ R.T; return s
    def copy(s): o = object.__new__(Piece); o.__dict__ = {k: (x.copy() if isinstance(x, np.ndarray) else x) for k, x in s.__dict__.items()}; return o
    def lo(s): return s.v.min(0)
    def hi(s): return s.v.max(0)
    def turn(s, yaw=0, pitch=0, roll=0): R = rot(yaw, pitch, roll); s.v, s.n = s.v @ R.T, s.n @ R.T; return s
    def areas(s): a, b, c = (s.v[s.f[:, k]] for k in range(3)); q = np.cross(b - a, c - a); l = np.linalg.norm(q, axis=1); return q / (l[:, None] + 1e-30), l
    def square(s, pitch=40, yaw=45, roll=16, band=(0, 1), only=None):
        """Turns something with flat sides until they lie along the axes."""
        q, l = s.areas(); y = s.middle()[:, 1]; y = (y - y.min()) / np.ptp(y); y = (y >= band[0]) & (y <= band[1]); y &= True if only is None else only(*hsv(s.tint())); q, l = q[y], l[y]; r = np.random.default_rng(1); q = q[r.choice(len(q), 6000, p=l / l.sum())]; best = (-1, 0, 0, 0)
        for st, sp in ((6, (yaw, pitch, roll)), (2, (6, 6, 6)), (.5, (2, 2, 2))):
            c = best[1:]
            for y in np.arange(c[0] - sp[0], c[0] + sp[0] + .01, st):
                for p in np.arange(c[1] - sp[1], c[1] + sp[1] + .01, st):
                    for o in np.arange(c[2] - sp[2], c[2] + sp[2] + .01, st):
                        e = ((q @ rot(y, p, o).T) ** 4).sum(1).mean() - (abs(y) + abs(p) + abs(o)) * .0002
                        if e > best[0]: best = (e, y, p, o)
        s.said = 'turned %.0f %.0f %.0f' % best[1:]; return s.turn(*best[1:])
    def box(s, x=None, y=None, z=None, mid=(.5, None, .5)):
        """Stretches to these ends; a side that is left out keeps its shape (scaled like the mean of the others)."""
        a, b = s.lo(), s.hi(); want = [x, y, z]; k = [None if w is None else (w[1] - w[0]) / max(1e-9, b[i] - a[i]) for i, w in enumerate(want)]; g = np.prod([q for q in k if q]) ** (1 / max(1, len([q for q in k if q])))
        for i in range(3):
            q = k[i] or g; t = want[i][0] - a[i] * q if want[i] is not None else (mid[i] if mid[i] is not None else 0) - (a[i] + b[i]) / 2 * q if mid[i] is not None else -a[i] * q; s.v[:, i] = s.v[:, i] * q + t; s.n[:, i] /= q
        s.n /= np.linalg.norm(s.n, axis=1)[:, None] + 1e-12; return s
    def swap(s):
        """What was the right becomes the front (away from the wall)."""
        return s.turn(yaw=-90)
    def mirror(s): s.v[:, 0] = 1 - s.v[:, 0]; s.n[:, 0] *= -1; s.f = s.f[:, ::-1]; return s
    def only(s, keep): s.f = s.f[keep]; t, i = np.unique(s.f, return_inverse=True); s.v, s.n, s.u, s.f = s.v[t], s.n[t], s.u[t], i.reshape(-1, 3); return s
    def middle(s): return s.v[s.f].mean(1)
    def tint(s):
        """Colour of the picture at the middle of every triangle."""
        q = np.asarray(s.pics['base']); c = s.u[s.f].mean(1); return q[np.clip((c[:, 1] * q.shape[0]).astype(int), 0, q.shape[0] - 1), np.clip((c[:, 0] * q.shape[1]).astype(int), 0, q.shape[1] - 1)].astype(float)
def cells(v, f, most):
    e = split.groups(len(v), split.edges(f)); size = np.ptp(v[np.unique(f)], 0).max(); lo, hi = 0, .12
    def go(c): t = np.unique(f); k = np.round(v[t] / (size * c)).astype(np.int64); _, cell = np.unique(k, axis=0, return_inverse=True); cell = cell.reshape(-1); _, first, to = np.unique(np.stack([cell, e[t]], 1), axis=0, return_index=True, return_inverse=True); m = np.full(len(v), -1); m[t] = t[first][to.reshape(-1)]; ce = np.full(len(v), -1); ce[t] = cell; g = ce[f]; g = m[f][(g[:, 0] != g[:, 1]) & (g[:, 1] != g[:, 2]) & (g[:, 0] != g[:, 2])]; return np.unique(g, axis=0), t, cell
    if len(f) <= most: return f
    for _ in range(16):
        c = (lo + hi) / 2; g = go(c)[0]
        if len(g) > most: lo = c
        else: hi = c
    g, t, cell = go(hi); n = np.bincount(cell); mid = np.stack([np.bincount(cell, v[t][:, k]) / n for k in range(3)], 1); v[t] = mid[cell]; return g
def rot(yaw, pitch, roll): a, b, c = np.radians((yaw, pitch, roll)); A = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); B = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]]); C = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]]); return C @ B @ A
def join(*l):
    """Several pieces as one, their pictures side by side."""
    pics = []; [pics.append(p.pics) for p in l if not any(p.pics is q for q in pics)]; k = len(pics); W, H = pics[0]['base'].size; o = l[0].copy(); at = 0; v, n, u, f = [], [], [], []
    for p in l: i = next(i for i, q in enumerate(pics) if q is p.pics); v.append(p.v); n.append(p.n); u.append(np.stack([(p.u[:, 0] + i) / k, p.u[:, 1]], 1)); f.append(p.f + at); at += len(p.v)
    o.v, o.n, o.u, o.f = map(np.concatenate, (v, n, u, f))
    if k > 1:
        o.pics = {}
        for name in pics[0]:
            im = Image.new('RGB', (W * k, H)); [im.paste(q[name].resize((W, H)) if q[name].size != (W, H) else q[name], (i * W, 0)) for i, q in enumerate(pics)]; o.pics[name] = im
    return o
def hsv(c): c = np.asarray(c, float) / 255; mx, mn = c.max(-1), c.min(-1); d = mx - mn + 1e-9; h = np.where(mx == c[..., 0], (c[..., 1] - c[..., 2]) / d % 6, np.where(mx == c[..., 1], (c[..., 2] - c[..., 0]) / d + 2, (c[..., 0] - c[..., 1]) / d + 4)) * 60; return h, d / (mx + 1e-9), mx
def save(name, p, size, dye=None, glow=None):
    """dye: which colours (h, s, v) take a town's dye; it is noted where a picture says what is metal. glow: which shine."""
    nu, pics, s = split.pack(p.u, p.f, p.pics, size); m = dict(p.m); m['pbrMetallicRoughness'] = dict(m.get('pbrMetallicRoughness', {})); h = hsv(np.asarray(pics['base']))
    if dye is not None: r = np.asarray(pics['rough']).copy(); r[..., 2] = np.asarray(Image.fromarray((dye(*h) * 255).astype('uint8')).resize(pics['base'].size)); pics['rough'] = Image.fromarray(r); m['pbrMetallicRoughness']['metallicFactor'] = 0
    if glow is not None: b = np.asarray(pics['base']).astype(float); g = glow(*h).astype(float)[..., None]; pics['light'] = Image.fromarray((b * g).astype('uint8')); m['emissiveFactor'] = [1, 1, 1]
    v = p.v - (.5, 0, .5); split.write(os.path.join(OUT, name + '.glb'), v, p.n, nu, p.f, pics, m); a, b = p.lo(), p.hi(); return '%-24s %5d triangles  x %.2f..%.2f  y %.2f..%.2f  z %.2f..%.2f  picture x%.2f  %4d KB  %s' % (name, len(p.f), a[0], b[0], a[1], b[1], a[2], b[2], s, os.path.getsize(os.path.join(OUT, name + '.glb')) // 1024, getattr(p, 'said', ''))
blue = lambda h, s, v: (h > 195) & (h < 285) & (s > .22)
def gold(h, s, v): return (h > 36) & (h < 62) & (s > .55) & (v > .45)

def banner(): return save('Banner', Piece(1, 'Banner', 3500).square().box((.04, .96), (.34, 2.04), (0, .13)), 1024, blue)
def painting():
    s = Piece(5, 'Timber Stud', 160); legs = [s.copy().rod(*q) for q in (((.14, 0, .74), (.44, 1.52, .42), .035), ((.86, 0, .74), (.56, 1.52, .42), .035), ((.5, 0, .04), (.5, 1.46, .40), .032), ((.08, .53, .66), (.92, .53, .66), .035))]; f = Piece(1, 'Painting', 3500).square().box((.02, .98), (.56, 1.36), (0, .07)); f.v[:, 2] += .625 - (f.v[:, 1] - .56) * .18; return save('Painting', join(f, *legs), 1024)
def pennant():
    pole = Piece(5, 'Pointed Palisade Log', 300).square().box((.445, .555), (-.5, 2.85), (.445, .555)); f = Piece(1, 'Pennant', 3000).square().box((-.2, 1.2), (.95, 2.55), (.56, .70)); return save('Pennant', join(f, pole), 1024, lambda h, s, v: (h > 36) & (h < 62) & (s > .55) & (v > .35))
def rug():
    p = Piece(1, 'Rug', 2500); y = p.v[:, 1]; a, b = y.min(), y.max(); c = np.linspace(a, b, 25); q = [(p.v[abs(y - k) < (b - a) / 24, 0].min(), p.v[abs(y - k) < (b - a) / 24, 0].max()) for k in c]; q = np.array(q); k = np.polyfit(c, q[:, 0], 1), np.polyfit(c, q[:, 1], 1); l, r = np.polyval(k[0], y), np.polyval(k[1], y); p.v[:, 0] = (p.v[:, 0] - l) / (r - l); return save('Rug', p.turn(pitch=-90).box((0, 1), (0, .045), (0, 1)), 1024, lambda h, s, v: ((h < 18) | (h > 345)) & (s > .5))
def cobweb(): return save('Cobweb', Piece(1, 'Cobweb', 5000).box((-.08, 1.08), (-.08, 1.08), (.47, .53)), 512)
def ivy(): return save('Climbing Ivy', Piece(1, 'Climbing Ivy', 1800).box((-.08, 1.08), (-.04, 1.06), (0, .17)), 512)
def window():
    """The frame of a window and its two leaves."""
    p = Piece(1, 'Window Shutters', 3400).square().box((0, 1), (0, 1), (0, .1)); c = p.middle(); leaf = (c[:, 0] > .125) & (c[:, 0] < .875) & (c[:, 1] > .098) & (c[:, 1] < .60 + .27 * np.sqrt(np.maximum(0, 1 - ((c[:, 0] - .5) / .42) ** 2))); left = leaf & (c[:, 0] < .5); return p.copy().only(~leaf).box((-.13, 1.13), (-.1, 1.16), (0, .10)), p.copy().only(left), p.copy().only(leaf & ~left)
def shutters():
    f, l, r = window(); return save('Window Shutters', join(f, r.box((-.52, -.12), (-.02, 1.02), (0, .07)), l.box((1.12, 1.52), (-.02, 1.02), (0, .07))), 1024, lambda h, s, v: ((s < .22) | (h > 70) & (h < 260)) & (v > .30) & (v < .80))
def windowbox():
    f = window()[0]; b = Piece.plant(1, 'Window Flower Box', lambda y, h, s, v: ~((h > 60) & (h < 160) | (h > 270) & (h < 340)), 1500, 3500, True).box((-.08, 1.08), (-.62, .34), (0, .36)); return save('Window Flower Box', join(f, b), 1024, lambda h, s, v: (h > 270) & (h < 340) & (s > .35))
def flame(): return fire(Piece(4, 'Torch', 900).square(pitch=10, yaw=0, roll=20)).box((-.5, .5), (0, 1), (-.5, .5))
def fire(p): h, s, v = hsv(p.tint()); y = p.middle()[:, 1]; y = (y - y.min()) / np.ptp(y); return p.only((y > .70) & (h > 14) & (h < 60) & (s > .55) & (v > .5))
def candles():
    p = Piece(2, 'Candles', 3200).box(None, (0, .60)); t = p.v; l = [p]; c = [(t[:, 0] < .40), (t[:, 0] > .43) & (t[:, 0] < .57), (t[:, 0] > .60)]
    for q in c: a = t[q]; a = a[np.argmax(a[:, 1])]; f = flame(); w = (1 - f.v[:, 1]) ** .7 * np.minimum(1, .45 + f.v[:, 1] * 3); f.v[:, 0] = a[0] + f.v[:, 0] * w * .048; f.v[:, 2] = a[2] + f.v[:, 2] * w * .048; f.v[:, 1] = a[1] - .012 + f.v[:, 1] * .085; l.append(f)
    return save('Candles', join(*l), 1024, None, lambda h, s, v: (h > 14) & (h < 58) & (s > .72) & (v > .78))
def harp(): return save('Harp', Piece(2, 'Harp', 5000).box(None, (0, 1.45)), 1024)
def telescope(): return save('Telescope', Piece(2, 'Telescope', 5000).box(None, (0, 1.42)), 1024)
def maptable(): return save('Map Table', Piece(2, 'Map Table', 5000).square(band=(.1, .72), roll=30).box((-.03, 1.03), (0, .98), (-.03, 1.03)), 1024)
def vases(): return save('Painted Vases', Piece(2, 'Painted Vases', 4000).box(None, (0, .76)), 1024, blue)
def shrub(): return save('Potted Shrub', Piece.plant(2, 'Potted Shrub', lambda y, h, s, v: (y < .42) & ((h < 45) | (h > 340)), 1400, 4000).box(None, (0, 1.12)), 1024, lambda h, s, v: ((h < 48) | (h > 320)) & (s < .42) & (v > .62))
def flowerbox(): return save('Flower Box', Piece.plant(2, 'Flower Box', lambda y, h, s, v: (y < .52) & (h < 50) & (h > 8), 1600, 4000).square().box((0, 1), (0, .68), (.2, .8)), 1024, lambda h, s, v: ((h < 14) | (h > 345)) & (s > .72) & (v > .4))
def crate(): return save('Crate', Piece(2, 'Crate', 2500).square().box((.03, .97), (0, .88), (.03, .97)), 1024)
def dolls(): return save('Shelf of Clay Dolls', Piece(3, 'Shelf of Clay Dolls', 6000).square().box((.0, 1.0), (0, 1.3), (0, .46)), 1024)
def potions(): return save('Shelf of Potions', Piece(3, 'Shelf of Potions', 6000).square().box((0, 1), (0, 1.12), (0, .44)), 1024)
def reedwall(): return save('Reed Wall', Piece(3, 'Reed Wall', 3000).square().turn(yaw=90).box((0, 1), (-.085, 1.02), (.36, .64)), 1024)
def statue(): return save("Founder's Statue", Piece(3, "Founder's Statue", 7000).square(roll=16).box(None, (0, 3.3)), 1024)
def bell(): return save('Village Bell', Piece(3, 'Village Bell', 5000).square(band=(.02, .5)).box((-.2, 1.2), (0, 1.95), None), 1024)
def chimney(): return save('Chimney Pot', Piece(3, 'Chimney Pot', 2500).square().box((.17, .83), (0, .92), (.17, .83)), 1024)
def bones(): return save('Pile of Bones', Piece(3, 'Pile of Bones', 3500).box((.02, .98), None, None, (.5, None, .5)), 1024)
def spikes(): return save('Spikes', Piece(3, 'Spikes', 3500).square(only=lambda h, s, v: (h > 10) & (h < 50) & (s > .35)).box((0, 1), (0, .58), (0, 1)), 1024)
def sign():
    p = Piece(4, "Smith's Sign", 3200).square().box((0, .98), (.12, 1.05), None).swap().box((.44, .56), (.12, 1.05), (0, .98)); r = save('Hanging Sign', p, 512); c = p.middle(); q = p.copy().only((c[:, 2] < .15) | (c[:, 1] > .60)); return r + '\n' + save('Sign Bracket', q, 512)
lit = lambda h, s, v: (h > 38) & (h < 64) & (s > .6) & (v > .55)
def walllamp(): return save('Wall Lantern', Piece(4, 'Wall Lantern', 3500).square(yaw=20).turn(yaw=90).box((.36, .64), (.08, 1.0), (0, .66)), 512, None, lit)
def vane(): return save('Weather Vane', Piece(4, 'Weather Vane', 3000).box(None, (-.5, 1.35)), 512)
def torch(): return save('Torch', Piece(4, 'Torch', 2200).square(pitch=10, yaw=0, roll=20).box(None, (0, .86)), 512, None, lambda h, s, v: (h > 12) & (h < 58) & (s > .66) & (v > .74))
def door():
    p = Piece(4, 'Door', 4500).square().box((0, 1), (0, 2), (.41, .59)); x, y = p.v[:, 0], p.v[:, 1]; b = np.clip((x * 40).astype(int), 0, 39); top = np.array([y[b == i].max() for i in range(40)]); top = np.minimum(top, top[::-1]); top = np.interp(x, (np.arange(40) + .5) / 40, top); k = 1.0; up = y > k; y[up] = k + (y[up] - k) * (2 - k) / np.maximum(.05, top[up] - k); p.v[:, 1] = np.minimum(y, 2); return save('Door', p, 1024)
def ladder(): return save('Ladder', Piece(4, 'Ladder', 2000).square().turn(yaw=90).square(yaw=8, pitch=8, roll=16).box((.06, .94), (0, 1), (.44, .57)), 512)
def railing(): return save('Railing', Piece(4, 'Railing', 2600).square().box((0, 1), (0, 1.06), (.83, 1)), 512)
def bars():
    p = Piece(4, 'Iron Bars', 2800).square().box((0, 1), (0, 1), (0, .14)); c = p.middle(); p.only((c[:, 0] > .075) & (c[:, 0] < .925) & (c[:, 1] < .842)); p.v[:, 1] = np.minimum(p.v[:, 1], .826); p.v[:, 0] = np.clip(p.v[:, 0], .08, .92); return save('Iron Bars', p.box((0, 1), (0, 1), (.43, .57)), 512)
def chain(): return save('Chain', Piece(5, 'Chain', 1600).box((.41, .59), (0, 1), (.41, .59)), 512)
def bracket(): return save('Carved Bracket', Piece(5, 'Carved Bracket', 1800).square().swap().box((.39, .61), (0, 1), (0, 1.02)), 512)
def boards(): return save('Carved Roof Boards', Piece(5, 'Carved Roof Boards', 2400).square(roll=0).box((-.16, 1.16), (-.22, .98), (.42, .58)), 512)
def stud(): return save('Timber Stud', Piece(5, 'Timber Stud', 260).square().box((.36, .64), (0, 1), (0, .10)), 256)
def brace():
    p = Piece(5, 'Timber Brace L', 420).square(roll=0).box((-.02, 1.02), (-.01, 1.01), (0, .10)); r = save('BRACE_R', p, 512); return r + '\n' + save('BRACE_L', p.copy().mirror(), 512)
def cross(): return save('Crossed Timber Brace', Piece(5, 'Crossed Timber Brace', 600).square(roll=0).box((-.02, 1.02), (-.04, 1.02), (0, .11)), 512)
def log():
    """One block of a tall log: the part around its lower band, so that logs on logs do not look like barrels."""
    p = Piece(5, 'Palisade Log', 1100).square().box((-.09, 1.09), (0, 2.1), (-.09, 1.09)); p.only((p.v[p.f][:, :, 1].min(1) < 1.1) & (p.v[p.f][:, :, 1].max(1) > .1)); p.v[:, 1] = np.clip(p.v[:, 1], .1, 1.1) - .1; return save('Palisade Log', p, 512)
def point():
    p = Piece(5, 'Pointed Palisade Log', 1500).square(); y = p.middle()[:, 1]; w = np.ptp(p.v[:, 0]); p.only(y > p.v[:, 1].max() - 1.25 * w); lo = p.v[:, 1].max() - 1.15 * w; p.v[:, 1] = np.maximum(p.v[:, 1], lo); return save('Pointed Palisade Log', p.box((-.04, 1.04), (0, 1.12), (-.04, 1.04)), 512)
ALL = [sign, walllamp, vane, torch, door, ladder, railing, bars, chain, bracket, boards, stud, brace, cross, log, point, pennant, dolls, potions, reedwall, statue, bell, chimney, bones, spikes, banner, painting, rug, cobweb, ivy, shutters, windowbox, candles, harp, telescope, maptable, vases, shrub, flowerbox, crate]
