"""Lays the front views over the sheets: python compare_refs.py <folder with the pictures of beauty.py> <out.png>
T-pose against sheet 2, stance against sheet 1. Red: only the drawing, blue: only the model. Prints the shared share of the two outlines."""
import sys, os, numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import measure_refs as M, cage as G
R = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'refs'); tiles = []
def filled(m):
    """The figure without the holes the threshold leaves in it, without letters and lines around it."""
    h, w = m.shape; out = np.zeros_like(m); st = [(0, 0)]; free = ~m; seen = np.zeros_like(m); seen[0, 0] = True
    for y in range(h):
        for x in (0, w - 1): free[y, x] and not seen[y, x] and (st.append((y, x)), seen.__setitem__((y, x), True))
    while st:
        y, x = st.pop()
        for a, b in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= a < h and 0 <= b < w and free[a, b] and not seen[a, b]: seen[a, b] = True; st.append((a, b))
    return ~seen
for who in ('male', 'female'):
    for name, sheet, mid, half in (('front', '2_technical_rigging', 438 if who == 'male' else 436, 185), ('front_relaxed', '1_orthographic_turnaround', 175, 118)):
        im = Image.open('%s/%s_%s.png' % (sys.argv[1], who, name)).convert('RGB'); k = im.size[1] / 1.92 * G.PX; W = 2 * half; top, bot = 560 + G.LIFT, -4; H = int(top - bot); cx, cy = im.size[0] / 2, im.size[1] / 2 + .88 / G.PX * k
        im = im.crop((int(cx - half * k), int(cy - top * k), int(cx + half * k), int(cy - bot * k))).resize((W, H), 3); a = np.asarray(im).astype(int); mine = (np.abs(a - [221, 226, 229]).max(2) > 24)
        ref = Image.open('%s/%s/%s.webp' % (R, who, sheet)).convert('RGB'); sole = 668 + G.LIFT; ref = ref.crop((mid - half, int(sole - top), mid + half, int(sole - top) + H)); p = os.path.join(sys.argv[1], '_t.png'); ref.save(p); his = M.mask(p); os.remove(p); mine, his = filled(mine), filled(his)
        print(who, name, 'shared %.3f' % ((mine & his).sum() / (mine | his).sum())); o = np.asarray(ref).astype(float) * .6 + 60; o[his & ~mine] = (230, 40, 40); o[mine & ~his] = (40, 80, 235); tiles += [Image.fromarray(o.clip(0, 255).astype(np.uint8)), im]
g = Image.new('RGB', (sum(t.size[0] for t in tiles), tiles[0].size[1])); x = 0
for t in tiles: g.paste(t, (x, 0)); x += t.size[0]
g.save(sys.argv[2])
