"""Paints the small textures: hair strands, eyes, leather and buckle. python paint_gear.py <folder>"""
import sys, os, numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from forms import smooth, noise
def rgb(h): return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float) / 255
def save(a, p): Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype(np.uint8)).save(p, compress_level=6)
def slopes(D, k): gx, gy = (np.roll(D, -1, 1) - np.roll(D, 1, 1)) * k / 2, -(np.roll(D, -1, 0) - np.roll(D, 1, 0)) * k / 2; n = np.stack([-gx, -gy, np.ones_like(D)], 2); return n / np.linalg.norm(n, axis=2, keepdims=True) * .5 + .5
def n1(x, y, sx, sy, z=0): return noise(np.stack([x.ravel(), y.ravel(), np.full(x.size, z * 7.3)], 1), (sx, sy, 1)).reshape(x.shape)
def main(out):
    os.makedirs(out, exist_ok=True); y, x = np.mgrid[0:512, 0:512] + .5
    # hair: four clumps side by side, root above, tip below
    u = (x % 128) / 128; v = y / 512; k = np.floor(x / 128); D = .55 * n1(x, y, 3.2, 300, 1) + .45 * n1(x, y, 7.5, 400, 2) + .25 * n1(x, y, 1.8, 180, 3); ridge = 1 - np.abs(u * 2 - 1); base, dark, light = rgb('AF9B82'), rgb('7E6B56'), rgb('D3C3A6'); c = base + (dark - base) * (.22 * smooth(.4, 0, v) + .30 * smooth(.16, 0, ridge))[..., None]; c = c + (light - c) * (.16 * smooth(.40, .7, v) * smooth(1, .8, v) * smooth(.25, .75, ridge))[..., None]
    c = c * (1 + .07 * D + .035 * (k - 1.5))[..., None]; ln = smooth(-.35, -.7, D); c = c + (dark * .85 - c) * (.22 * ln)[..., None]; save(c, out + '/hair_basecolor.png'); save(slopes(D, .55), out + '/hair_normal.png')
    # eye: the middle is the pupil, the radius of the picture is 9 pixels of the sheet
    X, Y = (x / 256 - 1) * 9, (1 - y / 256) * 9; r, a = np.hypot(X, Y), np.arctan2(Y, X); R = 4.75; white = np.ones((512, 512, 3)) * rgb('F7F3EC'); white = white + (rgb('B9A79C') - white) * (.80 * smooth(1.6, 4.0, Y))[..., None]; white = white + (rgb('E3BDA9') - white) * (.45 * smooth(6, 8.5, np.abs(X)))[..., None]
    fib = n1(a * 14, r * 2, 1, 6, 1) * .6 + n1(a * 30, r * 3, 1, 9, 2) * .4; t = smooth(2.6, -3.6, Y); iris = rgb('4A4340') + (rgb('A79C90') - rgb('4A4340')) * t[..., None]; iris = iris * (1 + .16 * fib)[..., None]; iris = iris + (rgb('CFC6B8') - iris) * (.55 * np.exp(-((r - 3.1) / .7) ** 2) * smooth(.5, -2.5, Y))[..., None]; ring = smooth(R - 1.0, R - .25, r); iris = iris + (rgb('2C2523') - iris) * (.85 * ring)[..., None]; pup = smooth(2.15, 1.85, r); iris = iris + (rgb('120E0E') - iris) * pup[..., None]
    c = white + (iris - white) * smooth(R + .12, R - .12, r)[..., None]; c = c * (1 - .38 * smooth(1.2, 3.9, Y))[..., None]
    for px, py, pr, k in ((-1.7, 1.75, 1.15, 1), (1.7, -1.9, .6, .8)): c = c + (1 - c) * (k * smooth(pr + .12, pr - .12, np.hypot(X - px, (Y - py) * .9)))[..., None]
    save(c, out + '/eye_basecolor.png')
    # leather: a strap, v across it. Edges are worn light, a row of stitches runs along both
    y, x = np.mgrid[0:256, 0:1024] + .5; v = y / 256; e = np.minimum(v, 1 - v); T = 2 * np.pi; xs = x / 1024 * T
    def tile(sx, sy, z): return noise(np.stack([np.cos(xs).ravel() * sx, np.sin(xs).ravel() * sx, (v * sy + z * 9.7).ravel()], 1), 1).reshape(x.shape)
    big, mid, small = tile(3, 2.5, 1), tile(14, 7, 2), tile(60, 26, 3); scr = smooth(.52, .8, tile(5, 60, 4)); base, dark, light = rgb('6B4733'), rgb('38231A'), rgb('A3785A'); c = base + (dark - base) * np.clip(.28 + .35 * big + .22 * mid, 0, .8)[..., None]; c = c + (light - c) * np.clip(.65 * smooth(.055, .02, e) + .30 * scr + .16 * small, 0, .8)[..., None]; D = .5 * mid + .5 * small - .8 * scr + 1.5 * smooth(0, .05, e); g = np.exp(-((e - .135) / .016) ** 2); th = g * smooth(-.2, .3, np.sin(x / 1024 * T * 46)); D = D - 2.2 * g + 3.4 * th; c = c + (dark * .7 - c) * (.75 * g)[..., None]; c = c + (rgb('D9B98C') - c) * (.85 * th)[..., None]; c = c + (dark - c) * (.5 * np.exp(-((e - .20) / .02) ** 2))[..., None]
    save(c, out + '/leather_basecolor.png'); save(slopes(D, .55), out + '/leather_normal.png'); print('PAINTED gear')
if __name__ == '__main__': main(sys.argv[1])
