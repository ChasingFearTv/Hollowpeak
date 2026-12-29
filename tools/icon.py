"""Paints the game's icon: res/icon.png (256 px) and package/hollowpeak.ico."""
import os
from PIL import Image, ImageDraw, ImageFilter

N = 1024
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sky = Image.new("RGB", (1, N))
for y in range(N):
    t = y / N
    a, b = ((28, 74, 104), (120, 190, 186)) if t < .6 else ((120, 190, 186), (250, 214, 150))
    k = t / .6 if t < .6 else (t - .6) / .4
    sky.putpixel((0, y), tuple(int(p + (q - p) * k) for p, q in zip(a, b)))
im = sky.resize((N, N)).convert("RGBA")
d = ImageDraw.Draw(im)
d.ellipse((640, 150, 820, 330), fill=(255, 240, 200))
d.polygon([(0, 760), (190, 520), (330, 640), (520, 430), (1024, 800), (1024, 1024), (0, 1024)], fill=(92, 140, 142))
d.polygon([(90, 1024), (480, 170), (930, 1024)], fill=(66, 74, 88))
d.polygon([(480, 170), (930, 1024), (560, 1024), (520, 700), (570, 480)], fill=(44, 50, 64))
d.polygon([(480, 170), (352, 450), (420, 410), (450, 500), (510, 400), (560, 520), (590, 430), (640, 474)], fill=(244, 248, 252))
d.polygon([(480, 170), (510, 400), (560, 520), (590, 430), (640, 474)], fill=(196, 212, 230))
glow = Image.new("RGBA", (N, N), (0, 0, 0, 0))
g = ImageDraw.Draw(glow)
g.ellipse((330, 600, 650, 1060), fill=(70, 240, 215, 210))
im.alpha_composite(glow.filter(ImageFilter.GaussianBlur(46)))
d = ImageDraw.Draw(im)
d.pieslice((375, 640, 605, 1100), 180, 360, fill=(12, 34, 44))
d.polygon([(490, 700), (556, 806), (490, 960), (424, 806)], fill=(88, 240, 220))
d.polygon([(490, 700), (556, 806), (490, 830)], fill=(190, 255, 244))
d.polygon([(490, 830), (556, 806), (490, 960)], fill=(40, 176, 170))
d.polygon([(0, 1024), (0, 930), (330, 900), (520, 990), (760, 900), (1024, 950), (1024, 1024)], fill=(74, 128, 62))
mask = Image.new("L", (N, N), 0)
ImageDraw.Draw(mask).rounded_rectangle((0, 0, N - 1, N - 1), 190, fill=255)
im.putalpha(mask)
small = im.resize((256, 256), Image.LANCZOS)
small.save("res/icon.png")
os.makedirs("package", exist_ok=True)
small.save("package/hollowpeak.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
