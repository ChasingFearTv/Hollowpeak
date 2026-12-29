"""python tools/quad.py out.png cols width name ... : joins pictures of shots/ into one sheet (keeps their shape)."""
import sys
from PIL import Image
out, cols, w, names = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]
ims = [Image.open('shots/' + n + '.png').convert('RGB') for n in names]
h = round(w * ims[0].height / ims[0].width)
sheet = Image.new('RGB', (cols * w, (len(ims) + cols - 1) // cols * h))
for i, m in enumerate(ims): sheet.paste(m.resize((w, h), Image.LANCZOS), (i % cols * w, i // cols * h))
sheet.save(out)
