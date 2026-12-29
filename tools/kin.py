"""Bones for the small relatives of the great monsters and for the companions. A family stands in one pose, so it shares one description; feet, hands, nose and tail are found on every body by itself.
   python -I tools/kin.py "Tin Toller" ...    reads sources/tripo/cut/<Name>.glb, writes art/models/<Name>.glb and .skin (see bind.py)"""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import bind, split
read = split.read; TURN = {}; OVER = {}; TWIN = {}
def load(name): return read(os.path.join(bind.ROOT, 'sources', 'tripo', 'cut', name + '.glb'))
def spun(V, a): c, s = np.cos(a), np.sin(a); return np.stack([V[:, 0] * c - V[:, 2] * s, V[:, 1], V[:, 0] * s + V[:, 2] * c], 1)
def mirror(V, y0, y1):
    # how well left and right agree, and where the middle is
    q = V[(V[:, 1] > y0) & (V[:, 1] < y1)]; best = (-1, 0)
    for m in np.linspace(-.10, .10, 21) + (np.percentile(q[:, 0], 2) + np.percentile(q[:, 0], 98)) / 2:
        g = np.round((q - (m, 0, 0)) / .035).astype(int); a = set(map(tuple, np.unique(g, axis=0))); r = sum((-x, y, z) in a for x, y, z in a) / len(a); best = max(best, (r, m))
    return best
def stand(name, deg, y0=0, y1=1, search=26):
    """Height 1, feet on the ground, looking ahead (+z), the middle at x 0. deg: where the front was, from +z towards +x."""
    v = load(name)[0]; V = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1); V[:, 1] -= V[:, 1].min(); h = np.ptp(V[:, 1]); V /= h; P = V[np.random.default_rng(1).permutation(len(V))[:7000]]; best = (-1,)
    for d in np.arange(-search, search + 1, 4 if search else 1): r, m = mirror(spun(P, np.radians(deg + d)), y0, y1); best = max(best, (r - abs(d) * .0006, d, m))
    if search:
        for d in best[1] + np.array([-2, -1, 1, 2]): r, m = mirror(spun(P, np.radians(deg + d)), y0, y1); best = max(best, (r - abs(d) * .0006, d, m))
    TURN[name] = (np.radians(deg + best[1]), best[2] * h); W = spun(V, np.radians(deg + best[1])); W[:, 0] -= best[2]; print('  %s turned %.0f, even %.2f, middle %.2f' % (name, deg + best[1], best[0], best[2])); return W
def twin(v, nn, u, f, c):
    # both wings alike: the fuller one takes the place of the other, seen in a mirror
    q = v - (0, v[:, 1].min(), 0); q = q / np.ptp(v[:, 1]); x, y, z = q[:, 2], q[:, 1], -q[:, 0]
    w = split.weld(v, 1e-5); X = np.stack([x, y, z], 1)
    def on(s, x0, rest=False):
        far = x * s; arm = np.min([bind.seg(X, c[4][i] * (s, 1, 1), c[4][i + 1] * (s, 1, 1))[0] for i in range(3)], 0); inb = ((arm > .062) | (z < c[1] - .02)) & (y > c[2]) & (y < c[3]) & (((far > x0) & (z < c[1] + .13)) | ((far > .21) & (y > c[2] + .02) & (y < c[3] - .04) & (z < c[1] + .22))); F = np.flatnonzero(inb[f].all(1)); e = np.concatenate([w[f[F][:, [0, 1]]], w[f[F][:, [1, 2]]]]); g = split.groups(w.max() + 1, e)[w[f[F][:, 0]]]
        k = np.where((z[f[F]].mean(1) < c[1] + .1) & (y[f[F]].mean(1) > c[2] + .06), far[f[F]].mean(1), 0); best = g[np.argsort(-k)[:40]]; b = np.bincount(best).argmax(); m = np.zeros(len(f), bool); m[F[g == b]] = True
        if rest: # what else is out there on that side: bits of the same wing
            far3 = np.zeros(g.max() + 1); np.maximum.at(far3, g, far[f[F]].max(1) * (z[f[F]].mean(1) < c[1] + .10)); m[F[(far3[g] > .17) & (y[f[F]].mean(1) < c[3] - .03)]] = True
        return m
    def area(s): g = v[f[on(s, c[0])]]; return np.linalg.norm(np.cross(g[:, 1] - g[:, 0], g[:, 2] - g[:, 0]), axis=1).sum()
    a = (area(1), area(-1)); s = 1 if a[0] > a[1] else -1; F = f[on(s, c[0] - .03)][:, ::-1]; k = np.unique(F); at = np.zeros(len(v), int); at[k] = np.arange(len(k)) + len(v); print('   wings %.3f and %.3f' % a)
    kept = np.unique(f[on(s, c[0])]); m = np.zeros(len(v) + len(k), int); m[kept] = s; m[len(v):] = np.where(x[k] * s > c[0], -s, 0); bind.STUB = m
    return np.concatenate([v, v[k] * (1, 1, -1)]), np.concatenate([nn, nn[k] * (1, 1, -1)]), np.concatenate([u, u[k]]), np.concatenate([f[~on(-s, c[0], True)], at[F]])
LEVEL = {}
def patched(path):
    n = os.path.splitext(os.path.basename(path))[0]; v, nn, u, f, p, m = read(path)
    if n in TURN:
        a, mid = TURN[n]; V = spun(np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1), a); V[:, 0] -= mid; N = spun(np.stack([nn[:, 2], nn[:, 1], -nn[:, 0]], 1), a); v = np.stack([-V[:, 2], V[:, 1], V[:, 0]], 1); nn = np.stack([-N[:, 2], N[:, 1], N[:, 0]], 1)
    if n in LEVEL: v = v - np.stack([0 * v[:, 0], v[:, 2] * LEVEL[n][0] - v[:, 0] * LEVEL[n][1], 0 * v[:, 0]], 1)
    if n in TWIN: v, nn, u, f = twin(v, nn, u, f, TWIN[n])
    return v, nn, u, f, p, m
split.read = patched
def two(name, H, deg, t, hands=True, **more):
    """Two legs: t is the family's description, moved to where this one's hands and feet are."""
    V = stand(name, deg, .0, .6); c = {k: ([list(q) for q in x] if k in ('arm', 'leg') else x) for k, x in t.items()}; c.update(H=H, mid=False); A, L = c['arm'], c['leg']; X = abs(V[:, 0]); z0 = np.median(V[(V[:, 1] > L[0][1]) & (V[:, 1] < A[0][1]) & (X < .1), 2]) - c.pop('mz', (A[0][2] + L[0][2]) / 2)
    for q in A + L: q[2] += z0
    if hands:
     hy = A[3][1]; q = V[(V[:, 1] > hy - .12) & (V[:, 1] < A[1][1])]; w = np.percentile(abs(q[:, 0]), 99.4); tip = q[abs(q[:, 0]) > w - .035]; now = np.array([w - .03, np.clip(tip[:, 1].mean(), hy - .08, hy + .08), np.median(tip[:, 2])]); d = now - A[3]; A[3] = list(now)
     for i, k in ((2, .8), (1, .4)): A[i] = list(np.array(A[i]) + d * (k, k, k))
    q = V[(V[:, 1] < .05) & (abs(V[:, 2] - z0) < .22) & (V[:, 2] > z0 - c.pop('heel', .22))]; fx = np.median(abs(q[:, 0])); back, toe = np.percentile(q[:, 2], 4), np.percentile(q[:, 2], 96); L[2][0] = L[3][0] = fx; L[2][2] = back + (toe - back) * .30; L[3][2] = back + (toe - back) * .92; L[1][0] = (L[0][0] + fx) / 2 + .01; L[1][2] = (L[0][2] + L[2][2]) / 2 + .02
    c['neck'] = (c['neck'][0], c['neck'][1], c['neck'][2] + z0); c.update(more); c['wing'] = [(b, (a[0], a[1], a[2] + z0), (e[0], e[1], e[2] + z0), k) for b, a, e, k in c.get('wing', [])]; c['wing'] or c.pop('wing'); 'stub' not in c or c.update(stub=(c['stub'][0], c['stub'][1] + z0, *c['stub'][2:])); 'stub' not in c or TWIN.update({name: (*c['stub'][:4], np.array(A))}); c['more'] = [(b, (a[0], a[1], a[2] + z0), (e[0], e[1], e[2] + z0), k) for b, a, e, k in c.get('more', [])]; bind.B[name] = c; print('   hand', np.round(A[3], 2), 'foot %.2f, %.2f to %.2f, middle %.2f' % (fx, back, toe, z0)); bind.biped(name)
def four(name, H, deg, low=None, **more):
    """Four legs: everything is read off the body; more replaces what it gets wrong."""
    V = stand(name, deg); V[:, 2] -= (V[:, 2].min() + V[:, 2].max()) / 2; X = abs(V[:, 0]); g = V[V[:, 1] < more.pop('feet', .06)]; a, b = np.percentile(g[:, 2], (5, 95))
    for _ in range(12): m = (a + b) / 2; a, b = g[g[:, 2] < m, 2].mean(), g[g[:, 2] >= m, 2].mean()
    m = (a + b) / 2; fh, ff = g[g[:, 2] < m], g[g[:, 2] >= m]; xh, xf = np.median(abs(fh[:, 0])), np.median(abs(ff[:, 0])); q = V[(V[:, 2] > a + (b - a) * .3) & (V[:, 2] < a + (b - a) * .75) & (X < .10)]; bot, top = np.percentile(q[:, 1], 3), np.percentile(q[:, 1], 97); bot = max(bot, .10) if low is None else low
    bk = bot + (top - bot) * .66; q = V[(V[:, 2] > a) & (V[:, 2] < b) & (V[:, 1] > bot) & (V[:, 1] < top)]; bw = np.percentile(abs(q[:, 0]), 88); n = V[(V[:, 2] > np.percentile(V[:, 2], 99.6)) & (V[:, 1] > bot * .7)]; nose = (n[:, 2].mean(), n[:, 1].mean()); hd = V[(V[:, 2] > nose[0] - .34) & (V[:, 1] > (bot + bk) / 2 + .05) & (V[:, 2] > b - .05)]; hc = (hd[:, 2].mean(), hd[:, 1].mean()) if len(hd) else (nose[0] - .15, nose[1]); t = V[V[:, 2] < np.percentile(V[:, 2], .4)]; tip = (t[:, 2].mean(), t[:, 1].mean())
    lt = bot + (bk - bot) * .35; toe = lambda q: np.percentile(q[:, 2], 90); rl = max(.05, np.percentile(X[(V[:, 1] < bot * .6) & (V[:, 2] > m)], 90) - xf + .02); r = (tip[0] + a) / 2; hipz = a + (b - a) * .10; cz = b - (b - a) * .10
    c = dict(H=H, back=bk, hips=hipz, chest=cz, neck=(cz + .05, bk + .03), head=(cz + (hc[0] - cz) * .55, bk + (hc[1] - bk) * .75), nose=nose, fore=[(b - .02, lt), (b, lt * .55), (b - .01, .09), (toe(ff), .03)], hind=[(a, lt), (a - .01, lt * .55), (a - .02, .09), (toe(fh), .03)], tail=[(hipz - .10, bk), ((hipz - .10 + tip[0]) / 2, (bk + tip[1]) / 2), tip], x=(xf * .85, xf, xh * .85, xh), body=(bw, (top - bot) / 2, (top + bot) / 2), legs=(rl * 1.25, rl, rl), nk=.15, hd=.17, tl=.07, mid=False)
    c.update(more); print('   ', {k: np.round(x, 2).tolist() for k, x in c.items() if k not in ('H', 'mid')}); bind.Q4[name] = c; bind.quad(name)
def any_(name, deg, **c): stand(name, deg); bind.F[name] = c; bind.free(name)

TOLL = dict(arm=[(.14, .61, 0), (.21, .50, 0), (.27, .42, .02), (.31, .32, .03)], leg=[(.07, .30, 0), (.08, .22, 0), (.09, .09, 0), (.12, .02, .1)], neck=(0, .655, 0), r=(.16, .13, .08, .065, .065, .11, .08, .10), stump=0x2a2420, glow='gold', chin=(.62, .05, .06))
SEXT = dict(arm=[(.11, .72, 0), (.18, .57, 0), (.23, .45, .02), (.26, .35, .03)], leg=[(.05, .42, 0), (.08, .25, 0), (.10, .07, 0), (.12, .02, .1)], neck=(0, .79, 0), r=(.12, .10, .055, .05, .055, .07, .055, .07), stump=0xb8a888)
SALT = dict(arm=[(.13, .76, 0), (.20, .60, 0), (.25, .46, .02), (.28, .36, .03)], leg=[(.08, .44, 0), (.11, .25, 0), (.13, .07, 0), (.15, .02, .1)], neck=(0, .82, 0), r=(.14, .12, .075, .06, .06, .09, .075, .09), stump=0x5a7068)
S = {}
def fam(H, f, t, *l, **more):
    for i, (n, d) in enumerate(l): S[n] = lambda n=n, d=d, i=i: f(n, H * (.92 + i * .05), d, t, **dict(more, **OVER.get(n, {})))
TAIL = [('hips', (0, .26, -.10), (0, .11, -.28), .08), ('hips', (0, .11, -.28), (0, .11, -.48), .07), ('hips', (0, .11, -.48), (0, .40, -.45), .08)]
RAT = dict(arm=[(.11, .63, 0), (.18, .50, 0), (.25, .38, .02), (.28, .28, .03)], leg=[(.08, .36, 0), (.12, .21, .01), (.12, .06, 0), (.14, .02, .1)], neck=(0, .72, 0), r=(.14, .13, .065, .05, .055, .09, .06, .08), stump=0x9a4a48, more=TAIL)
WAX = dict(arm=[(.15, .55, 0), (.24, .42, 0), (.31, .30, .01), (.33, .20, .02)], leg=[(.08, .21, 0), (.09, .14, 0), (.09, .06, 0), (.10, .02, .1)], neck=(0, .64, 0), r=(.18, .16, .08, .08, .08, .10, .09, .10), stump=0xd8a050)
HAG = dict(arm=[(.13, .60, 0), (.22, .47, 0), (.30, .35, .02), (.33, .23, .03)], leg=[(.07, .30, 0), (.09, .18, 0), (.09, .06, 0), (.10, .02, .1)], neck=(0, .68, 0), r=(.16, .15, .07, .05, .06, .08, .06, .07), stump=0x6a4a38)
LICH = dict(arm=[(.10, .72, 0), (.16, .56, 0), (.21, .42, .02), (.24, .31, .03)], leg=[(.05, .42, 0), (.09, .24, 0), (.12, .07, 0), (.14, .02, .1)], neck=(0, .77, 0), r=(.12, .10, .055, .05, .055, .06, .05, .07), stump=0xb8a888)
IMP = dict(mz=.01, heel=.08, arm=[(.12, .56, .09), (.18, .43, .115), (.175, .355, .225), (.165, .25, .235)], leg=[(.10, .30, .05), (.14, .20, .03), (.13, .07, -.02), (.14, .02, .08)], neck=(0, .64, .02), r=(.12, .12, .06, .06, .07, .075, .06, .08), stump=0x7a3030, up=(0, 0, 1), stub=(.10, -.03, .42, .84), headx=.17,
   more=[('hips', (0, .28, -.12), (0, .17, -.30), .09), ('hips', (0, .17, -.30), (0, .16, -.52), .08)], wing=[('A', (.08, .60, -.10), (.17, .66, -.12), .04), ('B', (.17, .66, -.12), (.26, .70, -.14), .06), ('C', (.26, .70, -.14), (.40, .48, -.16), .08), ('C', (.26, .66, -.14), (.30, .46, -.15), .08)])
ROOT = dict(arm=[(.17, .56, 0), (.27, .52, 0), (.37, .42, 0), (.38, .30, 0)], leg=[(.10, .30, 0), (.17, .20, 0), (.20, .06, 0), (.23, .02, .08)], neck=(0, .68, 0), r=(.17, .16, .08, .08, .10, .10, .09, .10), stump=0x8a6038, glow='gold')
fam(1.25, two, LICH, ('Ash Novice', -90), ('Ink Hexer', 0), ('Violet Cantor', 0), ('Crown Shard', 0), ('Dusk Acolyte', -90))
fam(.95, two, dict(IMP, stub=(.10, -.03, .42, .72)), ('Rafter Imp', -90), hands=False)
fam(.95, two, IMP, ('Tile Skipper', 0), ('Soot Glider', 0), ('Gutter Drake', -45), ('Brass Roost', -90), hands=False)
fam(1.15, two, ROOT, ('Root Stub', -90), ('Bark Knocker', -90), ('Moss Hauler', -90), ('Amber Sapling', -90), ('Shrine Sprout', -90))
fam(.85, two, RAT, ('Cellar Sneak', -90), ('Rind Gnawer', 0), ('Drain Runner', 0), ('Candle Thief', 90), ('Scrap Foreman', -90))
fam(.95, two, WAX, ('Wickling', -90), ('Tallow Drip', 90), ('Honeycomb Walker', 0), ('Soot Apostle', 0), ('Votive Cluster', -90))
fam(1.10, two, HAG, ('Twig Knuckle', -90), ('Burr Sister', 90), ('Rose Crone', 0), ('Marsh Aunt', 0), ('Pitch Matron', -90))
fam(1.15, two, TOLL, ('Tin Toller', -90), ('Rope Ringer', 0), ('Chapel Chime', 0), ('Foundry Knell', 0), ('Verdigris Watch', 90))
fam(1.20, two, SEXT, ('Dust Clerk', -90), ('Pew Tender', 90), ('Votive Keeper', 0), ('Shroud Singer', 0), ('Cairn Deacon', -90))
fam(1.30, two, SALT, ('Brine Deckhand', -90), ('Bilge Lurker', 0), ('Barnacle Mate', 0), ('Shackle Wader', 0), ('Reef Diver', -90))
def quads(H, *l, **c):
    for i, (n, d) in enumerate(l): S[n] = lambda n=n, d=d, i=i: four(n, H * (.92 + i * .05), d, **dict(c, **OVER.get(n, {})))
quads(.70, ('Dust Pup', 90), ('Chapel Cur', 0), ('Marrow Sniffer', 0), ('Black Parish', 90), ('Gravel Mastiff', 0), feet=.2)
quads(.80, ('Frost Kit', 0), ('Snowdrift Prowler', 0), ('Needle Paw', 90), ('Blue Hail', 0), ('Hoarfang', 0), feet=.12)
quads(.55, ('Shard Skink', -130), ('Prism Newt', 0), ('Quartz Creeper', 0), ('Bottleback', -130), ('Mirror Frill', -130), feet=.24)
quads(.50, ('Button Croaker', 0), ('Bog Gulp', 0), ('Lantern Toad', -125), ('Sour Puff', 0), feet=.18)
def legs4(V, low):
    g = V[(V[:, 1] < low) & (abs(V[:, 0]) > .07)]; a, b = np.percentile(g[:, 2], (15, 95))
    for _ in range(12): m = (a + b) / 2; a, b = g[g[:, 2] < m, 2].mean(), g[g[:, 2] >= m, 2].mean()
    o = []
    for q in (g[g[:, 2] < m], g[g[:, 2] >= m]): o.append((np.median(abs(q[:, 0])), np.percentile(q[:, 2], 12), np.percentile(q[:, 2], 92)))
    return o
def roam(n, H, d, S, body, low=.10, tail=None, tip=None, over={}, **c):
    """Four legs and something more, heads or wings: legs and tail are read off the body. body: height, thickness, of the shoulder: height."""
    V = stand(n, d, search=14); V[:, 2] -= (V[:, 2].min() + V[:, 2].max()) / 2; V[:, 0] -= 0; (xh, h0, h1), (xf, f0, f1) = legs4(V, low); y, r, top = body; hz, fz = h0 + .04, f0 + .05; L = []
    for b, x, z, z1 in (('hind', xh, hz, h1), ('fore', xf, fz, f1)): L += [(b + '*', (x * .8, y - .02, z + (.05 if b == 'hind' else 0)), (x * .95, y * .55, z + .01), .09), (b + 'lo*', (x * .95, y * .55, z + .01), (x, .09, z), .075), (b + 'ft*', (x, .08, z), (x, .03, z1 - .02), .08)]
    if tail is None:
        zs = np.linspace(hz - .10, V[:, 2].min() + .02, 5); tail = [(float(np.median(q[:, 0])), float(np.median(q[:, 1])), float(z)) for z in zs for q in [V[abs(V[:, 2] - z) < .03]]]
    k = [('tailA', .10), ('tailA:1', .09), ('tailB', .07), ('tailB:1', .06), ('tailB:2', .06), ('tailB:3', .06)]; k = k[:len(tail) - 1] if len(tail) > 4 else [k[0], k[2], k[3]][:len(tail) - 1]; L += [(q, tail[i], tail[i + 1], w) for i, (q, w) in enumerate(k)]
    c0 = dict(H=H, size='quad', mid=(hz + fz) / 2, stump=0x9a3038, S=[('hips', (0, y, hz), (0, y + .01, (hz + fz) / 2), r), ('chest', (0, y + .01, (hz + fz) / 2 + .02), (0, top, fz), r)] + S + L, J={'hips': ((0, y + .03, hz), (0, y + .03, (hz + fz) / 2)), 'chest': ((0, y + .03, (hz + fz) / 2 + .01), (0, top, fz))}); c0['J'].update(over); c0.update(c); print('   legs %.2f at %.2f, %.2f at %.2f' % (xh, hz, xf, fz)); bind.F[n] = c0; bind.free(n)
CUT = [('tailA', 0), ('neck', 0), ('fore*', 0), ('hind*', 0)]
def heads(n, H, d, main, L=None, R=None, body=(.32, .13, .36), **c):
    """main: neck from, neck to, head from, head to; L and R the same for the others."""
    S = [('neck', main[0], main[1], .10), ('head', main[2], main[3], .10)]
    for k, q in (('L', L), ('R', R)):
        if q: S += [('side' + k, q[0], q[1], .09), ('snout' + k, q[2], q[3], .10)]
    roam(n, H, d, S, body, cuts=CUT + [('side' + k, 0) for k, q in (('L', L), ('R', R)) if q], **c)
def lion(n, H, d, tail, wing, head, body=(.44, .13, .50), **c):
    """wing: root, wrist and the points of the skin, for the left side; it stays as it is and only beats."""
    S = [('neck', (0, body[2] + .06, head[2] - .16), (0, head[1] - .02, head[2] - .06), .20), ('head', (0, head[1], head[2]), (0, head[1] - .04, head[2] + .10), .15)] + [('wingA*', wing[0], wing[1], .05)] + [('wingA*', wing[1], q, .06) for q in wing[2:]]; J = {}
    for s, k in ((1, 'L'), (-1, 'R')): m = lambda q: tuple(np.array(q, float) * (s, 1, 1)); a, b, e = map(m, wing[:3]); h = tuple((np.array(b) + np.array(e)) / 2); J.update({'wingA' + k: (a, b), 'wingB' + k: (b, h), 'wingC' + k: (h, e)})
    roam(n, H, d, S, body, tail=tail, over=J, still=True, cuts=CUT + [('wingA*', 0)], **c)
def crawl(n, H, d, high, mid, rear, knee, low=.2, again=True, r=(.20, .26, .11, .03), th=(.055, .045), hip=.34, bend=.66, up=.10):
    """Many legs, each found by its foot."""
    V = stand(n, d, search=14); v, nn, u, f, *_ = patched(os.path.join(bind.ROOT, 'sources', 'tripo', 'cut', n + '.glb')); x = np.stack([v[:, 2], v[:, 1] - v[:, 1].min(), -v[:, 0]], 1); h = np.ptp(x[:, 1]); x /= h; x[:, 2] -= (x[:, 2].min() + x[:, 2].max()) / 2; w = split.weld(v, 1e-5); F = f[(x[f][:, :, 1] < low).all(1)]; g = split.groups(w.max() + 1, np.concatenate([w[F[:, [0, 1]]], w[F[:, [1, 2]]]])); at = g[w[F[:, 0]]]; ft = []
    for k in np.unique(at):
        q = x[F[at == k]].reshape(-1, 3)
        if np.ptp(q[:, 1]) > .04 and q[:, 1].min() < .25: ft.append(q[q[:, 1] < q[:, 1].min() + .04].mean(0))
    ft = np.array(ft)
    if again: # a sculpture that leans: all feet on one floor
        q = ft[abs(ft[:, 0]) > .06]; k = np.linalg.lstsq(np.stack([q[:, 0], q[:, 2], np.ones(len(q))], 1), q[:, 1], rcond=None)[0]; LEVEL[n] = (0, k[1]); return crawl(n, H, d, high, mid, rear, knee, low, False, r, th, hip, bend, up)
    print('   feet', np.round(ft, 2).tolist()); side = [[q for q in ft if q[0] * s > .06] for s in (1, -1)]; [side[len(side[0]) > len(side[1])].append(q) for q in ft if abs(q[0]) <= .06]; side = [sorted(q, key=lambda q: -q[2]) for q in side]; k = max(len(side[0]), len(side[1])); near = [len(q) for q in side]; [side[i].append(side[1 - i][len(side[i])] * (-1, 1, 1)) for i in (0, 1) for _ in range(k - len(side[i]))]; c0 = np.array([0, 0, ft[:, 2].mean() * .5]); S = [('hips', (0, high, -.10), (0, high, .12), r[0]), ('belly', (0, high + up, -.05), (0, high + up, rear), r[1]), ('head', (0, high - .02, mid), (0, high - .05, mid + .08), r[2]), ('jaw*', (.04, high - .10, mid + .06), (.04, high - .15, mid + .08), r[3])]; C = [('belly', 0), ('head', 0)]
    for K, sd in zip('LR', side):
        for i in range(len(sd)):
            e = sd[i]; j = i; no = .02 if i >= near['LR'.index(K)] else 1; o = lambda q, y: tuple((c0 + (e - c0) * q) * (1, 0, 1) + (0, y, 0)); S += [('leg%d%s' % (j, K) + (':1' if i > j else ''), o(hip, high - .02), o(bend, knee), th[0] * no), ('low%d%s' % (j, K) + (':1' if i > j else ''), o(bend, knee), tuple(e), th[1] * no)]; C += [('leg%d%s' % (j, K), 0)] * (i == j)
    bind.F[n] = dict(H=H, S=S, cuts=C, size='crawl', tips=k, stump=0x3a3028); bind.free(n)
def pal(n, f, H, d, **c): S[n] = lambda: f(n, H, d, **c)
pal('Brook Otter', four, .50, 0, feet=.17); pal('Hearth Corgi', four, .60, -90); pal('Loaf Cat', four, .50, 0); pal('Truffle Pig', four, .60, 0); pal('Woolly Lamb', four, .60, 0); pal('Thimble Hedgehog', four, .45, 0); pal('Dew Gecko', four, .40, 0, feet=.17); pal('Honey Puff', four, .55, 90); pal('Kettle Sprite', four, .55, -90); pal('Rain Peeper', four, .42, -90, back=.42, hips=-.12, chest=.06, neck=(.08, .52), head=(.08, .60), nose=(.22, .66), fore=[(.10, .33), (.13, .2), (.15, .07), (.22, .03)], hind=[(-.10, .24), (.04, .24), (-.04, .07), (.06, .03)], x=(.09, .11, .13, .27), body=(.15, .20, .30), tail=[(-.18, .3), (-.22, .28), (-.25, .26)])
MOUSE = dict(arm=[(.13, .53, 0), (.19, .47, .03), (.17, .42, .10), (.12, .38, .16)], leg=[(.10, .20, 0), (.12, .13, .02), (.13, .05, 0), (.14, .02, .1)], neck=(0, .60, 0), r=(.20, .17, .08, .07, .07, .10, .08, .10), stump=0x9a6048)
OVER_ = 0
pal('Flour Mouse', two, .50, 0, t=MOUSE, hands=False, more=[('hips', (0, .25, -.12), (0, .08, -.35), .07), ('hips', (0, .08, -.35), (0, .08, -.6), .07), ('hips', (0, .08, -.6), (0, .22, -.85), .07)]); pal('Button Dormouse', two, .50, 0, t=dict(MOUSE, arm=[(.15, .55, 0), (.21, .47, .02), (.25, .40, .06), (.26, .33, .08)]), hands=False, more=[('hips', (0, .25, -.15), (0, .12, -.35), .10), ('hips', (0, .12, -.35), (0, .38, -.45), .10)]); pal('Teacup Wyrm', two, .55, 180, hands=False, t=dict(MOUSE, arm=[(.12, .50, .04), (.16, .44, .08), (.16, .38, .14), (.14, .30, .20)], neck=(0, .62, 0)), more=[('chest', (.10, .62, -.12), (.44, .52, -.14), .10), ('chest', (-.10, .62, -.12), (-.44, .52, -.14), .10), ('hips', (0, .30, -.12), (0, .16, -.45), .12), ('hips', (0, .16, -.45), (0, .16, -.80), .10)])
quads(.75, ('Pebble Piglet', 0), ('Ditch Rooter', 0), ('Slateback', 90), ('Lichen Tusk', 0), ('Cairn Charger', 0), feet=.10)
pal('Twin Snapper', heads, .87, 0, main=((-.07, .42, .58), (-.16, .72, .66), (-.17, .85, .72), (-.17, .81, .92)), L=((.06, .42, .58), (.20, .68, .64), (.26, .80, .70), (.31, .77, .90)))
pal('Mire Fork', heads, .92, 0, main=((-.08, .40, .50), (-.13, .78, .58), (-.14, .93, .64), (-.18, .91, .86)), L=((.05, .40, .50), (.15, .68, .46), (.23, .79, .38), (.40, .75, .28)))
pal('Cinder Brood', heads, .95, 0, main=((0, .42, .62), (.02, .76, .64), (.02, .89, .66), (.03, .87, .85)), L=((.07, .41, .62), (.20, .60, .64), (.25, .71, .66), (.27, .68, .86)), R=((-.07, .41, .62), (-.19, .60, .64), (-.20, .72, .66), (-.22, .70, .86)))
pal('Pool Striker', heads, 1.0, -90, main=((-.05, .42, .60), (-.16, .74, .62), (-.20, .88, .52), (-.22, .86, .72)), L=((.05, .42, .60), (.16, .74, .62), (.20, .88, .52), (.22, .86, .72)))
pal('Garnet Triad', heads, 1.05, 0, main=((0, .44, .50), (.02, .78, .54), (.02, .92, .58), (.03, .93, .82)), L=((.06, .44, .50), (.16, .66, .56), (.22, .77, .60), (.33, .73, .74)), R=((-.06, .44, .50), (-.18, .64, .44), (-.24, .78, .38), (-.31, .77, .20)))
W1 = ((.15, .60, .24), (.29, .74, .16), (.38, .50, .02), (.30, .52, -.12), (.34, .60, -.02))
pal('Rust Cub', lion, .78, -90, tail=[(0, .44, -.24), (0, .43, -.36), (0, .52, -.50), (0, .70, -.58), (0, .92, -.50), (0, .92, -.34)], wing=W1, head=(0, .60, .52))
pal('Grotto Stalker', lion, .82, 0, tail=[(0, .44, -.30), (0, .42, -.42), (0, .52, -.55), (0, .72, -.56), (0, .90, -.44), (0, .88, -.26)], wing=((.14, .60, .22), (.24, .68, .14), (.29, .52, -.10), (.28, .54, -.30), (.27, .60, -.10)), head=(0, .52, .46))
pal('Dune Pouncer', lion, .86, 0, tail=[(0, .44, -.24), (0, .44, -.36), (0, .56, -.52), (0, .78, -.56), (0, .95, -.42), (0, .86, -.22)], wing=((.16, .58, .24), (.29, .66, .18), (.38, .42, .06), (.30, .36, -.10), (.34, .50, .0)), head=(0, .58, .50))
pal('Briar Barb', lion, .90, 90, tail=[(0, .46, -.28), (0, .47, -.40), (0, .60, -.54), (0, .80, -.58), (0, .96, -.46), (0, .90, -.32)], wing=((.16, .60, .22), (.30, .66, .12), (.38, .40, -.05), (.30, .32, -.22), (.34, .50, -.05)), head=(0, .66, .46))
pal('Crag Brute', lion, .94, -90, tail=[(0, .46, -.32), (0, .45, -.44), (0, .52, -.58), (0, .70, -.62), (0, .88, -.52), (0, .84, -.40)], wing=((.17, .66, .24), (.31, .80, .16), (.37, .50, .02), (.31, .42, -.16), (.34, .62, -.04)), head=(0, .66, .50), body=(.48, .14, .54))
pal('Pin Walker', crawl, .46, 0, high=.58, mid=.16, rear=-.18, knee=.55)
pal('Spool Spinner', crawl, .48, -90, high=.38, mid=.24, rear=-.34, knee=.42, up=.26, r=(.16, .30, .11, .03))
pal('Latch Skitter', crawl, .50, -90, high=.36, mid=.08, rear=-.10, knee=.36, up=.26, r=(.16, .30, .11, .03))
pal('Gem Watcher', crawl, .52, 0, high=.52, mid=.20, rear=-.30, knee=.48, low=.3)
pal('Anvil Crawler', crawl, .55, 90, high=.50, mid=.34, rear=-.35, knee=.62, low=.33, hip=.50, bend=.76, th=(.08, .10), r=(.30, .38, .15, .03))
pal('Mosscap Hopper', four, .51, -145, feet=.18, nose=(.55, .80), head=(.40, .84), neck=(.27, .74), chest=.18, hips=-.16, back=.72, fore=[(.25, .56), (.24, .42), (.38, .13), (.56, .05)], hind=[(-.15, .55), (.0, .42), (-.27, .11), (-.02, .06)], x=(.17, .25, .24, .38), body=(.26, .24, .70), legs=(.10, .08, .08), tail=[(-.36, .62), (-.44, .58), (-.50, .54)], tl=.05)
def bird(n, H, d, S, **c): return any_(n, d, H=H, size=None, zero=0, mid=.02, stump=0xb87a4a, S=S, cuts=[('neck', 0), ('legL', 0), ('wingL', 0), ('legR', 0), ('wingR', 0)], **c)
pal('Pond Duck', bird, .50, 0, S=[('hips', (0, .42, -.12), (0, .45, .12), .24), ('neck', (0, .62, .18), (0, .80, .22), .10), ('head', (0, .90, .24), (0, .86, .42), .11), ('leg*', (.13, .18, .02), (.14, .03, .05), .07), ('wing*', (.23, .55, .08), (.25, .40, -.25), .07), ('tail', (0, .45, -.30), (0, .52, -.45), .16)])
pal('Bookmark Owl', bird, .55, 0, S=[('hips', (0, .35, .05), (0, .50, .15), .22), ('neck', (0, .62, .20), (0, .66, .25), .12), ('head', (0, .74, .28), (0, .86, .30), .17), ('leg*', (.10, .14, .08), (.11, .03, .12), .07), ('wing*', (.26, .55, .10), (.28, .28, -.10), .08), ('tail', (0, .28, -.18), (0, .12, -.42), .13)])
pal('Acorn Warden', bird, .50, 45, S=[('hips', (0, .30, 0), (0, .48, 0), .24), ('neck', (0, .58, .02), (0, .62, .02), .12), ('head', (0, .70, .03), (0, .84, 0), .18), ('leg*', (.09, .14, .0), (.10, .03, .03), .07), ('wing*', (.24, .50, 0), (.30, .26, 0), .07), ('tail', (0, .40, -.24), (0, .28, -.30), .08)])
def moth(n, H, d, **c):
    V = stand(n, d, search=8 if d == 90 else 26); w = np.percentile(abs(V[:, 0]), 99.5) / .69; zw = np.median(V[(abs(V[:, 0]) > .3) & (V[:, 1] > .5), 2]); s = lambda x, y, z: (x * w, y, z + zw)
    bind.F[n] = dict(dict(H=H, size=None, mid=0, stump=0xb8a8c8, S=[('hips', (0, .34, -.12), (0, .54, -.02), .17), ('hips', (.12, .25, 0), (.14, .05, 0), .08), ('hips', (-.12, .25, 0), (-.14, .05, 0), .08), ('head', (0, .66, .10), (0, .68, .20), .15), ('head', (.06, .78, .08), (.24, .92, .04), .06), ('head', (-.06, .78, .08), (-.24, .92, .04), .06), ('flap*', s(.24, .64, 0), s(.62, .72, 0), .13), ('low*', s(.24, .42, 0), s(.54, .28, 0), .12), ('low*', s(.40, .28, 0), s(.62, .04, 0), .08)],
        J={'hips': ((0, .50, -.02), (0, .25, -.08)), 'head': ((0, .60, .04), (0, .72, .14)), **{b + k: (s(e * x0, y0, 0), s(e * x1, y1, 0)) for b, x0, y0, x1, y1 in (('flap', .16, .62, .64, .74), ('low', .16, .46, .55, .28)) for k, e in (('L', 1), ('R', -1))}}, cuts=[('flapL', 0), ('lowL', 0), ('flapR', 0), ('lowR', 0)]), **c); bind.free(n)
for i, (n, d) in enumerate((('Duskmote', 90), ('Pollen Veil', 45), ('Sleepdust', 10), ('Silver Glint', 90), ('Eclipse Moth', 90))): pal(n, moth, .60 * (.92 + i * .05), d)
pal('Quilt Moth', moth, .45, 0)
def beetle(n, H, d): stand(n, d); bind.F[n] = bind.spider(3, ((0, .30, -.10), (0, .34, .15)), ((0, .55, -.05), (0, .55, -.25)), ((0, .36, .36), (0, .30, .48)), ((.05, .27, .46), (.05, .24, .50)), [(.24, .24, .22), (.27, .24, 0), (.24, .24, -.22)], [(.30, .17, .25), (.34, .17, 0), (.30, .17, -.25)], [(.32, .03, .28), (.36, .03, 0), (.32, .03, -.28)], (.30, .38, .13, .03), (.075, .07), H, 'crawl', stump=0x5a4a30); bind.free(n)
pal('Stitch Beetle', beetle, .40, 90)
if __name__ == '__main__':
    OVER.update({'Moss Hauler': dict(r=(.36, .32, .06, .06, .06, .08, .08, .10), more=[('chest', (-.25, .72, 0), (.25, .72, 0), .28)]), 'Shrine Sprout': dict(r=(.2, .16, .07, .06, .08, .08, .08, .10)), 'Amber Sapling': dict(r=(.08, .08, .05, .04, .06, .05, .05, .08)), 'Wickling': dict(r=(.30, .28, .001, .001, .001, .10, .09, .10))})
    for n in sys.argv[1:] or S: print(n); S[n]()
