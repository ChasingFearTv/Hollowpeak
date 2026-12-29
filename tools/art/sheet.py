"""Lays cut-out pictures in rows on a plain ground, with a scale of tenths at the side: python tools/art/sheet.py out.png width height file ..."""
import sys; from PIL import Image, ImageDraw
W, H = int(sys.argv[2]), int(sys.argv[3]); rows = [[]]; x = 0
for f in sys.argv[4:]:
    q = Image.open(f).convert('RGBA'); k = min(H / q.height, 1.6); q = q.resize((max(1, int(q.width * k)), max(1, int(q.height * k))), Image.LANCZOS)
    if x + q.width + 34 > W: rows.append([]); x = 0
    rows[-1].append(q); x += q.width + 34
o = Image.new('RGB', (W, len(rows) * (H + 10)), (214, 92, 190)); g = ImageDraw.Draw(o)
for j, r in enumerate(rows):
    x = 26
    for q in r:
        y = j * (H + 10) + 4; o.paste(q, (x, y), q)
        for k in range(1, 20): g.line((x - 12 + (k % 2) * 5, y + q.height * k / 20, x - 3, y + q.height * k / 20), fill=(255, 255, 255) if k % 10 else (0, 0, 0), width=2)
        x += q.width + 34
o.save(sys.argv[1])
