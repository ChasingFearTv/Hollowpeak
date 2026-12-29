"""Gives a bound creature (art/models, .glb + .skin) a mouth: cuts the head along the line of the mouth, lines the inside, adds teeth and a tongue, and hangs the lower part on a bone "jaw".
Run after bind.py or kin.py: python tools/jaw.py "Wolf" ...   (without names: all). The uncut model is kept in sources/tripo/mute."""
import sys, os, json, shutil, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import split
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); ART = os.path.join(ROOT, 'art', 'models'); MUTE = os.path.join(ROOT, 'sources', 'tripo', 'mute')
# where the mouth ends at the back and at the front (forward, up) in tenths of the head's own box; half its width in tenths; f fangs, b blunt teeth, n none (beaks, toads, skulls that have theirs); how far it may stand open
M = {}
for l in '''Alligator 2.5 5.6 9.9 5.0 6 f .7;Barrow Boar 5.5 2.6 8.8 2.6 3 b .5;Bear 5.5 2.3 8.7 2.7 3 f .6;Belfry Drake 6.5 4.0 9.9 4.2 3 f .55;Black Parish 5.5 1.9 8.6 1.7 3 f .6;Blue Hail 7.2 2.9 9.4 2.9 2 f .7;Boar 5.5 2.0 9.2 2.1 3 b .5;Bog Gulp 4.5 4.6 8.7 4.6 6 n .7
Bottleback 3.2 5.3 9.6 4.5 5 n .6;Brass Roost 6.0 3.9 9.8 4.0 2.5 f .6;Briar Barb 6.2 2.6 9.0 2.6 2 f .7;Brook Otter 6.5 5.3 9.6 5.4 4 f .55;Button Croaker 3.2 7.4 7.0 7.5 6 n .7;Cairn Charger 5.5 3.0 9.4 3.2 3 b .5;Camel 6.5 4.7 9.8 4.9 3 b .4;Catacomb Hydra 3.2 4.0 9.9 2.6 4 n .3
Cave Manticore 6.0 3.4 9.6 3.5 2.5 f .7;Chapel Cur 6.2 4.6 9.7 4.3 2.4 f .6;Cinder Brood 5.0 4.3 9.9 4.6 6 f .6;Cow 5.0 1.1 8.8 1.3 3 b .35;Crag Brute 5.0 3.5 9.4 3.5 1.7 f .7;Crypt Hound 5.0 2.6 9.8 1.7 2.5 n .6;Deer 6.8 1.1 9.6 1.1 2 b .35;Dew Gecko 5.6 4.9 9.9 4.3 6 n .5
Ditch Rooter 5.8 1.7 9.2 1.1 2.5 b .5;Donkey 6.2 1.2 9.3 1.0 3 b .45;Dune Pouncer 6.4 3.4 9.5 3.4 1.9 f .7;Dust Pup 6.2 1.4 9.4 1.5 2.4 f .6;Frost Kit 7.0 2.0 9.4 1.9 2 f .6;Gargoyle 5.5 1.7 9.0 1.6 1.4 n .4;Garnet Triad 5.0 5.0 9.9 4.9 6 f .6;Glass Basilisk 4.8 2.9 9.8 2.2 5 f .6
Gravel Mastiff 6.0 1.7 9.6 1.1 3 f .55;Grotto Stalker 6.2 1.6 9.4 1.7 2 f .6;Gutter Drake 6.5 3.4 9.6 2.3 2.4 n .55;Hearth Corgi 6.7 3.2 9.2 2.6 3 n .3;Horse 6.3 1.0 9.4 1.0 3 b .4;Lantern Toad 5.0 6.2 9.6 6.5 6 n .7;Lichen Tusk 5.8 4.4 9.6 4.5 2.4 b .5;Loaf Cat 6.8 4.5 9.6 4.6 2 f .55
Marrow Sniffer 6.0 2.4 9.6 1.7 2 f .55;Mire Fork 3.5 5.2 8.6 6.1 6 f .7;Mire Toad 3.0 5.2 9.4 6.6 6 n .7;Mirror Frill 3.8 2.3 9.8 2.2 6 n .55;Mosscap Hopper 4.0 4.3 7.6 4.6 6 n .7;Mountain Cat 6.2 1.1 9.6 1.7 3 f .7;Needle Paw 6.5 1.6 9.2 1.5 2 f .6;Pebble Piglet 5.6 1.3 9.2 1.3 3 b .45
Pig 6.0 2.6 9.3 2.3 3.4 b .45;Pool Striker 5.0 5.7 9.9 6.1 5 f .7;Prism Newt 3.2 3.6 9.4 3.4 6 n .55;Quartz Creeper 4.8 1.9 9.7 1.7 5 n .5;Rabbit 6.4 1.3 9.0 1.6 2.4 b .35;Rafter Imp 6.0 2.9 9.6 2.8 2 f .6;Rain Peeper 5.6 2.6 9.0 2.7 3 n .6;Rime Lynx 6.5 4.5 9.2 4.5 1.6 f .6
Rust Cub 5.6 2.9 9.3 2.9 1.5 f .6;Shard Skink 4.4 2.6 9.8 2.3 5 n .55;Sheep 6.8 3.3 9.6 3.2 2.4 b .35;Slateback 6.0 1.5 9.4 1.2 3 b .5;Snowdrift Prowler 7.1 2.6 9.5 2.5 1.8 f .6;Soot Glider 6.2 3.2 9.8 3.2 2.4 f .6;Sour Puff 5.5 6.8 9.6 6.9 6 n .7;Thimble Hedgehog 6.0 1.7 9.2 2.1 2.6 b .45
Tile Skipper 5.9 2.3 9.7 2.0 2.4 f .6;Truffle Pig 6.2 3.8 9.2 3.4 3.2 b .45;Twin Snapper 5.0 4.3 9.7 3.4 6 f .6;Wolf 5.2 3.1 9.4 2.8 3 f .65;Woolly Lamb 6.5 4.6 9.8 4.5 2.4 b .35;Barnacle Mate 7.2 2.5 9.8 2.5 1.4 b .5;Bilge Lurker 6.5 2.8 9.0 2.8 1.2 b .5;Boneling 5.0 4.5 9.5 3.1 3 n .35
Brine Deckhand 7.5 2.9 9.7 2.9 1.4 b .5;Button Dormouse 6.2 4.3 9.3 4.7 2 b .45;Candle Thief 6.3 4.3 9.3 5.0 2 b .5;Cellar Sneak 5.5 3.6 9.0 4.6 2 n .5;Crown Shard 6.6 3.5 9.9 3.4 2 n .5;Drain Runner 5.5 2.6 8.8 3.4 2 n .5;Dusk Acolyte 7.2 1.4 9.7 1.6 1.6 n .5;Flour Mouse 6.2 2.1 9.4 2.2 2 b .45
Gruk 6.4 3.4 9.6 3.3 1.8 f .5;Gutterkin 5.5 3.1 9.6 3.4 2 f .6;Ink Hexer 7.4 1.9 9.6 2.0 1.6 n .5;Minotaur 5.8 1.7 8.8 1.5 1.6 b .5;Ogre 6.0 2.7 9.3 2.7 1.9 b .55;Pale Sexton 7.6 5.3 9.7 5.1 1.2 n .5;Rind Gnawer 6.0 3.6 9.4 4.2 1.8 n .5
Saltbound 6.4 4.1 9.3 4.0 1.4 b .5;Scrap Foreman 5.5 2.3 8.6 3.0 2 n .5;Shackle Wader 7.4 3.0 9.7 3.0 1.4 b .5;Teacup Wyrm 6.6 4.0 9.8 4.5 2.2 b .5;Troll 5.8 3.6 8.2 3.2 1.4 b .5 8.0;Hen 6.6 2.5 9.6 2.0 2.4 n .5;Pond Duck 5.0 3.6 9.9 1.6 4 n .4;Bookmark Owl 7.5 3.4 9.4 3.3 1.2 n .5;Basalt Mason 6.4 4.4 9.8 3.5 3 f .5;Glowcap Tender 7.2 4.4 9.9 2.6 3 f .5;Cistern Keeper 6.8 4.7 9.9 3.3 3 f .5;Ember Potter 7.0 3.9 9.7 1.9 3 f .5;Echo Elder 6.8 3.8 9.8 3.0 3 f .5'''.replace('\n', ';').split(';'):
    q = l.split(); i = next(k for k, x in enumerate(q) if x[0].isdigit()); M[' '.join(q[:i])] = [float(x) if x not in 'fbn' else x for x in q[i:]]
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))

def free(u, f, side=1024, cell=8):
    """Four empty patches of the picture, for lining, tongue, teeth and skin of the gums."""
    n = side // cell; used = np.zeros((n + 1, n + 1), bool); t = u[f] % 1.0001; lo, hi = (t.min(1) * n).astype(int), (t.max(1) * n).astype(int)
    for (a, b), (c, d) in zip(lo, hi): used[b:d + 1, a:c + 1] = True
    used = used[:n, :n]; ok = [(y, x) for y, x in zip(*np.nonzero(~used))]
    return ok[-3:] if len(ok) > 2 else [(n - 1, n - 2), (n - 1, n - 3), (n - 1, n - 4)]

def cut(name):
    zh, yh, zf, yf, wide, teeth, most = M[name][:7]; cap = M[name][7] if len(M[name]) > 7 else 99
    os.makedirs(MUTE, exist_ok=True); src = os.path.join(ART, name + '.skin'); a = open(src, 'rb').read()
    if '"jaw"' not in a[:a.index(b'\n')].decode(): [shutil.copyfile(os.path.join(ART, name + e), os.path.join(MUTE, name + e)) for e in ('.glb', '.skin')]
    a = open(os.path.join(MUTE, name + '.skin'), 'rb').read(); e = a.index(b'\n'); h = json.loads(a[:e]); S = np.frombuffer(a[e + 1:], np.uint8).reshape(-1, 10).copy(); v, n, u, f, pics, m = split.read(os.path.join(MUTE, name + '.glb'))
    P = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1).astype(float); N = np.stack([n[:, 2], n[:, 1], -n[:, 0]], 1).astype(float); U = u.astype(float); hd = h['bones'].index('head'); on = ((S[:, :4] == hd) * S[:, 4:8].astype(int)).sum(1) / 255.
    b = P[on > .55]; lo, hi = b.min(0), b.max(0); size = hi - lo; at = lambda z, y: np.array([lo[2] + z / 10 * size[2], lo[1] + y / 10 * size[1]]); H, F = at(zh, yh), at(zf, yf); L = np.linalg.norm(F - H); d = (F - H) / L; up = np.array([-d[1], d[0]]); w0 = wide / 10 * size[0]; zc = at(cap, 0)[0]
    go = lambda p: (p[:, 2] - H[0]) * d[0] + (p[:, 1] - H[1]) * d[1]; over = lambda p: (p[:, 2] - H[0]) * up[0] + (p[:, 1] - H[1]) * up[1]
    k = (on > .55) & (go(P) > .55 * L) & (go(P) < 1.1 * L) & (abs(over(P)) < .22 * L); xc = float(np.median(P[k][:, 0]) + (P[k][:, 0].min() + P[k][:, 0].max()) / 2) / 2 if k.sum() > 5 else 0.
    if abs(xc) < .03 * size[0]: xc = 0.
    pull = lambda p: ss(0, .30 * L, go(p)) * (1 - ss(w0 * .85, w0 * 1.15, abs(p[:, 0] - xc))) * (1 - ss(.55 * L, 1.5 * L, -over(p))) * (p[:, 2] < zc)
    s = over(P); s = np.where(abs(s) < 1e-6, 1e-6, s); near = (go(P) > 0) & (go(P) < 1.5 * L) & (abs(P[:, 0] - xc) < w0 * 1.2) & (on > .2) & (P[:, 2] < zc + .02 * L); T = f; cross = (np.ptp(np.sign(s[T]), 1) > 0) & near[T].any(1); keep = T[~cross]
    vp, vn, vu, vs, low = [P], [N], [U], [S], [s < 0]; count = len(P); new, seam, made = [], [], {}
    def mid(i, j, below):
        nonlocal count
        k = (min(i, j), max(i, j), below)
        if k in made: return made[k]
        t = s[i] / (s[i] - s[j]); vp.append((P[i] + (P[j] - P[i]) * t)[None]); q = N[i] + (N[j] - N[i]) * t; vn.append((q / (np.linalg.norm(q) + 1e-9))[None]); vu.append((U[i] + (U[j] - U[i]) * t)[None]); vs.append(S[i if t < .5 else j][None]); low.append(np.array([below])); made[k] = count; count += 1; return made[k]
    for t in T[cross]:
        k = next(i for i in range(3) if (s[t[i]] < 0) != (s[t[(i + 1) % 3]] < 0) and (s[t[i]] < 0) != (s[t[(i + 2) % 3]] < 0)); x, y, z = t[k], t[(k + 1) % 3], t[(k + 2) % 3]; q = s[x] < 0
        new += [(x, mid(x, y, q), mid(x, z, q)), (mid(x, y, not q), y, z), (mid(x, y, not q), z, mid(x, z, not q))]; seam.append((mid(x, y, True), mid(x, z, True), mid(x, y, False), mid(x, z, False), q))
    P2, N2, U2, S2, low = np.concatenate(vp), np.concatenate(vn), np.concatenate(vu), np.concatenate(vs), np.concatenate(low); F2 = [keep, np.array(new, int).reshape(-1, 3)]; W = np.where(low, pull(P2), 0)
    # the inside
    cells = free(U, f); red, tong, bone = [((x + .5) / 128, (y + .5) / 128) for y, x in cells]; add = dict(p=[], n=[], u=[], s=[], w=[], f=[]); row = S2[np.argmax(np.where(go(P2) > 0, on.max(), 0))].copy(); row[:8] = [hd, 0, 0, 0, 255, 0, 0, 0]; rowh = row
    ref = S[np.nonzero(on > .9)[0][0]] if (on > .9).any() else S[on.argmax()]; rowh = ref.copy(); rowh[:8] = [hd, 0, 0, 0, 255, 0, 0, 0]
    def put(p, nn, uv, w, faces):
        i = len(P2) + sum(len(x) for x in add['p']); p = np.asarray(p, float); add['p'].append(p); add['n'].append(np.asarray(nn, float)); add['u'].append(np.repeat([uv], len(p), 0)); add['s'].append(np.repeat(rowh[None], len(p), 0)); add['w'].append(np.asarray(w, float)); add['f'].append(np.asarray(faces, int) + i)
    U3 = np.array([0, up[1], up[0]]); D3 = np.array([0, d[1], d[0]]); deep = min(w0 * .5, L * .22); rim = []; gz = np.linspace(0, 1.2, 13) * L; mid0 = near & (abs(P[:, 0] - xc) < w0 * .45); G0 = go(P)
    def room(sg):
        o = [];
        for q in gz: k = mid0 & (s * sg > 0) & (abs(G0 - q) < .09 * L); o.append(np.percentile(s[k] * sg, 85) if k.sum() > 2 else np.nan)
        o = np.array(o); ok = ~np.isnan(o); return np.interp(gz, gz[ok], o[ok]) if ok.any() else np.full(len(gz), deep)
    rooms = {1: room(1), -1: room(-1)}; hollow = lambda g, q: min(deep, .42 * float(np.interp(q, gz, rooms[g]))); thick = float(np.median(rooms[-1][4:10])); low1 = min(deep, thick * .42)
    for lx, lz, ux, uz, q in seam:
        p, r = P2[lx], P2[lz]
        if go(p[None])[0] < -.02 * L: continue
        rim += [p, r]
        for down in (True, False):
            g = -1 if down else 1; back = lambda c: np.array([xc, H[1], H[0]]) + D3 * (np.clip(go(c[None])[0], 0, L) * .80) + U3 * g * hollow(g, np.clip(go(c[None])[0], 0, L) * .8) * ss(0, .4 * L, go(c[None])[0])
            a4 = [p, r, back(r), back(p)]; w4 = pull(np.array([p, r, p, r]) - U3 * 1e-5)[[0, 1, 1, 0]] * down; nn = np.repeat([-g * U3], 4, 0)
            tri = np.cross(a4[1] - a4[0], a4[2] - a4[0]); fs = [(0, 1, 2), (0, 2, 3)] if tri @ (-g * U3) > 0 else [(0, 2, 1), (0, 3, 2)]; put(a4, nn, red, w4, fs)
    rim = np.array(rim)
    if len(rim) > 8:
        g = go(rim); ax = abs(rim[:, 0] - xc); live = pull(rim - U3 * 1e-5) > .3; rim, g, ax = rim[live], g[live], ax[live]; front = g.max() if len(g) else 0
        ce = ax < .3 * w0; front = min(g[ce].max() if ce.any() else front, 1.12 * L); sx = rim[:, 0] - xc
        def half(q):
            k = abs(g - q) < .09 * L; a1, b1 = sx[k & (sx > 0)], -sx[k & (sx < 0)]; return min(np.percentile(a1, 75), np.percentile(b1, 75)) if len(a1) and len(b1) else 0
        # tongue
        tw = min(half(.45 * L), half(.7 * L), .3 * L) * .62; pts, nn, fs = [], [], []; J, K = 9, 8
        if name not in ('Boneling', 'Crown Shard', 'Dusk Acolyte', 'Ink Hexer', 'Pale Sexton', 'Crypt Hound', 'Hearth Corgi', 'Catacomb Hydra', 'Gargoyle') and tw > 0:
            for j in range(J):
                t = j / (J - 1); z = (.12 + .74 * t) * front; r = tw * np.sqrt(max(0, 1 - max(0, (t - .55) / .45) ** 2)); 
                for k in range(K): c, si = np.cos(k / K * 6.2832), np.sin(k / K * 6.2832); pts.append(np.array([xc + c * r, H[1], H[0]]) + D3 * z + U3 * (si * min(r * .28, low1 * .45) - low1 * .55)); nn.append(np.array([c * .5, si * up[1], si * up[0]]) + 1e-6)
            for j in range(J - 1):
                for k in range(K): a0, b0, c0, d0 = j * K + k, j * K + (k + 1) % K, (j + 1) * K + k, (j + 1) * K + (k + 1) % K; fs += [(a0, c0, b0), (b0, c0, d0)]
            nn = np.array(nn); nn /= np.linalg.norm(nn, axis=1)[:, None]; put(pts, nn, tong, np.maximum(pull(np.array(pts) * (0, 1, 1) + (xc, 0, 0) - U3 * L * .1), .0), fs)
        if teeth != 'n':
            rows = 7 if teeth == 'f' else 8
            for sd in (-1, 1):
                last = 9.
                for j in range(rows):
                    t = .42 + .54 * j / (rows - 1); z = t * front; r = half(z) * (1 if j < rows - 1 else .45) * .74; r = min(r, last) if j < rows - 1 else min(r, last * .5); last = r if r > 0 and j < rows - 1 else last
                    if r <= 0: continue
                    big = (1.7 if j == rows - 2 else .8 + .3 * (j % 2)) if teeth == 'f' else .8
                    for down in (True, False):
                        gg = 1 if down else -1; ln = min(L * .10 * big, (thick * .62 if down else deep * 1.6)); wd = ln * (.30 if teeth == 'f' else .55); c = np.array([xc + sd * r, H[1], H[0]]) + D3 * (z * .975 + (0 if down else .03 * L)) - U3 * gg * ln * .35; pts = [c + np.array([np.cos(k * 1.2566), 0, 0]) * wd + D3 * np.sin(k * 1.2566) * wd for k in range(5)]; tip = c + U3 * gg * ln
                        if teeth == 'f': pts.append(tip - np.array([sd * wd * .5, 0, 0]) - D3 * wd * .4); fs = [(k, (k + 1) % 5, 5) for k in range(5)]
                        else: pts += [q + U3 * gg * ln * .75 for q in [c + (q - c) * .8 for q in pts]]; pts.append(tip - U3 * gg * ln * .25); fs = sum([[(k, (k + 1) % 5, k + 5), ((k + 1) % 5, (k + 1) % 5 + 5, k + 5), (k + 5, (k + 1) % 5 + 5, 10)] for k in range(5)], [])
                        pts = np.array(pts); nn = pts - (c + U3 * gg * ln * .3); nn /= np.linalg.norm(nn, axis=1)[:, None] + 1e-9; tr = np.array(fs); fl = np.einsum('ij,ij->i', np.cross(pts[tr[:, 1]] - pts[tr[:, 0]], pts[tr[:, 2]] - pts[tr[:, 0]]), nn[tr].mean(1)) < 0; tr[fl] = tr[fl][:, ::-1]; put(pts, nn, bone, np.full(len(pts), pull((c * (0, 1, 1) + (xc, 0, 0) - U3 * L * .1)[None])[0] * down), tr)
    for k, x in zip('pnusw', (P2, N2, U2, S2, W)): add[k].insert(0, x)
    P3, N3, U4, S3, W3 = [np.concatenate(add[k]) for k in 'pnusw']; F3 = np.concatenate([*F2, *add['f']]).astype(int); jaw = len(h['bones']); S3 = S3.copy(); R = np.nonzero(W3 > .004)[0]
    for i in R:
        r = S3[i]; hw = int(r[4:8][r[:4] == hd].sum()); q = int(round(hw * W3[i]))
        if q < 1: continue
        for k in range(4):
            if r[k] == hd and r[4 + k]: x = min(q, int(r[4 + k])); r[4 + k] -= x; break
        k = int(np.argmin(r[4:8])); r[4 + int(np.argmax(r[4:8]))] += 0; lost = int(r[4 + k]); r[k] = jaw; r[4 + k] = min(255, x + lost)
    for key, im in list(pics.items()):
        q = np.asarray(im).copy(); c = q.shape[0] / 128; cs = {'base': [(92, 26, 32), (196, 92, 100), (236, 226, 200)], 'normal': [(128, 128, 255)] * 3, 'rough': [(255, 120, 0), (255, 84, 0), (255, 80, 0)], 'light': [(0, 0, 0)] * 3}.get(key)
        if name in ('Boneling', 'Crown Shard', 'Dusk Acolyte', 'Ink Hexer', 'Pale Sexton', 'Crypt Hound') and key == 'base': cs[0] = (38, 26, 22)
        if cs: [q.__setitem__((slice(int(y * c), int((y + 1) * c)), slice(int(x * c), int((x + 1) * c))), k if q.ndim == 3 else k[0]) for (y, x), k in zip(cells, cs)]
        pics[key] = split.Image.fromarray(q)
    used, g = np.unique(F3, return_inverse=True); split.write(os.path.join(ART, name + '.glb'), P3, N3, U4, F3, pics, m); S3 = S3[used]
    h['bones'].append('jaw'); h['count'] = len(S3); j = np.array([0, H[1], H[0]]) + U3 * L * .02; t = np.array([0, F[1], F[0]]) - U3 * L * .1; h.setdefault('joints', {})['jaw'] = [round(float(x), 4) for x in (*j, *t)]; h['size']['gape'] = most
    open(src, 'wb').write(json.dumps(h).encode() + b'\n' + S3.astype('u1').tobytes()); return '%s: %d cut, jaw %d corners' % (name, len(seam), len(R))
if __name__ == '__main__':
    for x in sys.argv[1:] or M:
        try: print(cut(x))
        except Exception as z: print('  PROBLEM', x, repr(z)[:200])
