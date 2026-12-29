"""Joins pictures from shots/ into one sheet: python tools/sheet.py out.png columns width name name ... (add ':x0,y0,x1,y1' to crop, in shares of the picture)"""
import sys
from PIL import Image
out, cols, w = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); ims = []
for n in sys.argv[4:]:
    n, _, c = n.partition(':'); i = Image.open(f'shots/{n}.png').convert('RGB')
    if c: a = [float(v) for v in c.split(',')]; i = i.crop((int(a[0]*i.width), int(a[1]*i.height), int(a[2]*i.width), int(a[3]*i.height)))
    ims.append(i.resize((w, round(i.height*w/i.width)), Image.LANCZOS))
h = max(i.height for i in ims); rows = (len(ims)+cols-1)//cols; s = Image.new('RGB', (w*cols, h*rows))
for k, i in enumerate(ims): s.paste(i, (k%cols*w, k//cols*h))
s.save(out)
