"""Finishing touches for furniture cut by tools/split.py -box: makes fires, lamps and crystals shine and puts pieces into the size the game wants.
   python -I tools/home.py [Names...]     reads sources/tripo/cut/<Name>.glb (kept there the first time), writes art/models/<Name>.glb"""
import sys, os, shutil, numpy as np
from PIL import Image, ImageDraw, ImageFilter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import split
# boxes in heights of the thing, x to the right, z towards the one who looks at it: (x0, x1, y0, y1, z0, z1, darkest brightness that shines, how strongly)
SPEC = {
 'Bed': dict(long=1.40),
 'Furnace': dict(shine=[(-.21, .21, .29, .62, -9, 9, 130, 1.0)], warm=1),
 'Lantern': dict(shine=[(-.17, .17, .10, .52, -.17, .17, 60, 1.0)], paint=(255, 176, 84)),
 'Lamp Post': dict(shine=[(.05, .26, .62, .78, -.12, .12, 120, 1.0)], warm=1, paint=(255, 190, 96)),
 'Enchanter': dict(shine=[(-.26, .22, .73, 1.1, -9, 9, 60, .9), (-.50, -.29, .66, .80, -9, 9, 150, .7)]),
 'Workbench': dict(shine=[(.30, .46, .74, .92, -9, 9, 150, .8)], warm=1),
 'Throne': dict(), 'Brazier': dict(),
 'Rosehip Range': dict(shine=[(.10, .34, .26, .48, .1, 9, 200, .0)], warm=1),
 'Inglenook Hearth': dict(shine=[(-.21, .21, .10, .38, -9, 9, 130, 1.0), (-.30, .30, .60, .82, 0, 9, 170, .8)], warm=1),
 'Quilted Rocker': dict(turn=90), 'Willow Loveseat': dict(turn=90),
 'Pilgrim Cot': dict(turn=90, nod=-5), 'Vigil Kneeler': dict(turn=90, nod=-7), 'Bone Altar': dict(roll=-5.5, nod=-6), 'Stone Coffin': dict(roll=-5.5, nod=-6), 'Ossuary Urn': dict(turn=45), 'Tavern Tap': dict(turn=90),
 'Mending Basket': dict(turn=45), 'Mouse Pantry': dict(turn=45), 'Cat Hearth Basket': dict(nod=-11), 'Shepherds Rest': dict(nod=-5), 'Otter Dock': dict(nod=-3), 'Moonflower Lantern': dict(shine=[(-.40, .10, .50, .86, -.3, .3, 120, 1.0)], paint=(255, 214, 150)),
 'Pine Cradle': dict(turn=90), 'Meadow Bed': dict(nod=-6), 'Quilt Ladder': dict(only=.5),
 'Moth Grimoire': dict(nod=25), 'Delvers Satchel': dict(turn=90), 'Ashen Rope': dict(turn=90), 'Vault Key': dict(roll=-45),
 'Iron Cookstove': dict(warm=1, shine=[(-.4, .4, .1, .6, 0, 9, 150, 1.0)]),
 'Scarecrow': dict(turn=12), 'Beehive': dict(level=1, turn=34, straw=(214, 160, 72)), "Tailor's Dummy": dict(level=1),
 **{n: dict(level=1) for n in ('Market Crate', 'Bread Counter', 'Loom', "Potter's Wheel", 'Hay Bale', 'Stacked Firewood', 'Sacks of Grain', 'Weapon Rack', 'Fish Rack', 'Grindstone', 'Trough')},
}
def do(name):
    c = SPEC[name]; keep = os.path.join(split.CUT, name + '.glb'); out = os.path.join(split.OUT, name + '.glb')
    if not os.path.exists(keep): shutil.copy(out, keep)
    v, n, u, f, pics, m = split.read(keep); h = np.ptp(v[:, 1])
    if 'long' in c: v[:, 0] *= c['long']; n[:, 0] /= c['long']; n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-9
    if 'only' in c: # leaves out what floats in front: keeps triangles in this much of its depth, from the back
        q = -v[:, 0]; ok = (q[f] < q.min() + np.ptp(q) * c['only']).all(1); f = f[ok]; use, inv = np.unique(f, return_inverse=True); v, n, u, f = v[use], n[use], u[use], inv.reshape(-1, 3); h = np.ptp(v[:, 1])
    if 'level' in c: # puts it flat on the ground: a plane through the lowest point of each quarter becomes level
        for _ in range(3):
            x, z = v[:, 0] - (v[:, 0].min() + v[:, 0].max()) / 2, v[:, 2] - (v[:, 2].min() + v[:, 2].max()) / 2; q = [np.where((np.sign(x) == a) & (np.sign(z) == b), v[:, 1], 9).argmin() for a in (-1, 1) for b in (-1, 1)]
            a, b, _d = np.linalg.lstsq(np.stack([x[q], z[q], np.ones(4)], 1), v[q, 1], rcond=None)[0]; N = np.array([-a, 1, -b]) / np.sqrt(a * a + b * b + 1); k = np.cross(N, [0, 1, 0]); K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]]); L = np.eye(3) + K + K @ K / (1 + N[1]); v, n = v @ L.T, n @ L.T; print('  %s: levelled %.1f degrees' % (name, np.degrees(np.arccos(N[1]))))
        h = np.ptp(v[:, 1])
    if 'straw' in c: # a pale seam gets the colour of what is around it
        a = np.asarray(pics['base'].convert('RGB')).astype(float); hi, lo = a.max(2), a.min(2); k = np.clip((hi - 120) / 40, 0, 1) * np.clip((.42 - (hi - lo) / (hi + 1)) / .14, 0, 1); k = np.asarray(Image.fromarray((k * 255).astype('uint8')).filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.GaussianBlur(1.5))) / 255.; s = np.array(c['straw'], float) * (a.mean(2) / 215.)[:, :, None].clip(.4, 1.1); pics['base'] = Image.fromarray((a * (1 - k[:, :, None]) + s * k[:, :, None]).clip(0, 255).astype('uint8'))
    if {'turn', 'roll', 'nod'} & set(c): # turn about the upright axis so that its front looks to z; roll lifts its left side, nod lowers its front
        g = lambda q: np.stack([q[:, 2], q[:, 1], -q[:, 0]], 1); r = lambda q: np.stack([-q[:, 2], q[:, 1], q[:, 0]], 1); a, b, d = np.radians(c.get('turn', 0)), np.radians(c.get('roll', 0)), np.radians(c.get('nod', 0))
        R = np.array([[1, 0, 0], [0, np.cos(d), -np.sin(d)], [0, np.sin(d), np.cos(d)]]) @ np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]) @ np.array([[np.cos(b), -np.sin(b), 0], [np.sin(b), np.cos(b), 0], [0, 0, 1]]); v, n = r(g(v) @ R.T), r(g(n) @ R.T); h = np.ptp(v[:, 1])
    if 'shine' in c:
        p = np.stack([v[:, 2], v[:, 1] - v[:, 1].min(), -v[:, 0]], 1) / h; p[:, [0, 2]] -= (p[:, [0, 2]].min(0) + p[:, [0, 2]].max(0)) / 2; q = p[f].mean(1); base = pics['base'].convert('RGB'); W, H = base.size; a = np.asarray(base).astype(float); L = np.zeros((H, W))
        for x0, x1, y0, y1, z0, z1, dark, strong in c['shine']:
            on = (q[:, 0] > x0) & (q[:, 0] < x1) & (q[:, 1] > y0) & (q[:, 1] < y1) & (q[:, 2] > z0) & (q[:, 2] < z1); im = Image.new('L', (W, H)); d = ImageDraw.Draw(im)
            for t in f[on]: d.polygon([(float(u[i, 0] * W), float(u[i, 1] * H)) for i in t], fill=255, outline=255)
            hi = a.max(2); k = np.clip((hi - dark) / 60, 0, 1); 
            if c.get('warm'): k *= np.clip((a[:, :, 0] - a[:, :, 2] - 60) / 60, 0, 1)
            L = np.maximum(L, np.asarray(im) / 255. * k * strong); print('  %s: %d of %d triangles, %.4f shines' % (name, on.sum(), len(f), (np.asarray(im) / 255. * k).mean()))
        col = np.array(c['paint'], float) * (a.max(2) / 255.)[:, :, None] if 'paint' in c else a; pics['light'] = Image.fromarray((col * L[:, :, None]).clip(0, 255).astype('uint8')); m = dict(m, emissiveFactor=[1, 1, 1])
    back = lambda q: np.stack([q[:, 2], q[:, 1], -q[:, 0]], 1) # split.read turns what it reads
    split.write(out, back(v), back(n), u, f, pics, m)
if __name__ == '__main__':
    for x in sys.argv[1:] or SPEC: do(x)
