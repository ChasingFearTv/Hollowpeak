"""Shows where the cuts run on the picture itself, with a grid in picture pixels: python tools/art/over.py <pictures> <sheet> out.png x0 y0 x1 y1 zoom"""
import sys, os, numpy as np; from PIL import Image, ImageDraw, ImageFilter; import cut
src, sh, out = sys.argv[1:4]; x0, y0, x1, y1, z = [int(v) for v in sys.argv[4:9]]
im = Image.open(os.path.join(src, '1000012%s.jpg' % sh)).convert('RGB'); items = []
for l in open(os.path.join(cut.HERE, 'weapons.txt')):
    l = l.strip()
    if l and l[0] != '#': a = l.split('|'); n = a[0].split(); items += [(n[0], n[1], n[2], [float(v) for v in a[1].split()], a[2])] if n[3] == sh else []
c = 'C:/Users/marti/AppData/Local/Temp/claude/s/612067348386/scratchpad/m%s.npy' % sh
ms = cut.segment(im, items); np.save(c, np.array(ms)) if not os.path.exists(c) or len(sys.argv) < 10 else None
q = im.crop((x0, y0, x1, y1)).resize(((x1 - x0) * z, (y1 - y0) * z), Image.LANCZOS); a = np.asarray(q).copy()
for m in ms:
    k = np.asarray(Image.fromarray((m[y0:y1, x0:x1] * 255).astype(np.uint8)).resize(q.size, Image.BILINEAR)) > 127; e = k & ~np.asarray(Image.fromarray((k * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(5))).astype(bool); a[e] = (255, 0, 255)
q = Image.fromarray(a); g = ImageDraw.Draw(q)
for x in range((x0 + 19) // 20 * 20, x1, 20): g.line(((x - x0) * z, 0, (x - x0) * z, 14 if x % 100 else 9999), fill=(255, 255, 0), width=1); g.text(((x - x0) * z + 2, 0), str(x), fill=(255, 255, 255)) if x % 40 == 0 else None
for y in range((y0 + 19) // 20 * 20, y1, 20): g.line((0, (y - y0) * z, 14 if y % 100 else 9999, (y - y0) * z), fill=(255, 255, 0), width=1); g.text((2, (y - y0) * z), str(y), fill=(255, 255, 255)) if y % 40 == 0 else None
q.save(out)
