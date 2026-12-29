"""A part of a picture sheet, enlarged, with a grid in picture pixels: python tools/art/grid.py <pictures> out.png zoom sheet:x0,y0,x1,y1 ... (side by side)"""
import sys, os; from PIL import Image, ImageDraw
src, out, z = sys.argv[1], sys.argv[2], float(sys.argv[3]); ims = []
for s in sys.argv[4:]:
    sh, b = s.split(':'); x0, y0, x1, y1 = [int(v) for v in b.split(',')]; q = Image.open(os.path.join(src, '1000012%s.jpg' % sh)).convert('RGB').crop((x0, y0, x1, y1)).resize((int((x1 - x0) * z), int((y1 - y0) * z)), Image.LANCZOS); g = ImageDraw.Draw(q, 'RGBA')
    for x in range((x0 + 19) // 20 * 20, x1, 20): g.line(((x - x0) * z, 0, (x - x0) * z, 9999), fill=(255, 255, 0, 170 if x % 100 == 0 else 62)); g.text(((x - x0) * z + 2, 0), str(x), fill=(255, 255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0, 255))
    for y in range((y0 + 19) // 20 * 20, y1, 20): g.line((0, (y - y0) * z, 9999, (y - y0) * z), fill=(255, 255, 0, 170 if y % 100 == 0 else 62)); g.text((2, (y - y0) * z - 5), str(y), fill=(255, 255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0, 255))
    ims.append(q)
o = Image.new('RGB', (sum(q.width + 6 for q in ims), max(q.height for q in ims))); x = 0
for q in ims: o.paste(q, (x, 0)); x += q.width + 6
o.save(out)
