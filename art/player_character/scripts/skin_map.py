"""The skin below the painted clothes, and the tattoos, as the game needs them. Python 3 with numpy and Pillow, no Blender.

export/player_cloth_male.png, _female.png (2048 x 2048): only where the body wears its painted vest and shorts there is anything in them. Colour: the skin that
  is below. Alpha: 1 to 36 how dark the shadow along the cloth is, 64 to 255 how bright the cloth is (64 + 191 * brightness / 0.8).
export/player_tattoos.png (4096 x 1808): the lower part of the picture sheet of the game, from line 2288 on. Colour and how much ink there is. Three places:
  12 x 3 squares of 320 from (0, 592), 7 squares of 320 from (1760, 136), 8 x 2 strips of 512 x 128 from (0, 1552). DESIGNS below says which one is where.
The designs were supplied by the owner (tattoos/sheet_0 to 3.webp)."""
import os
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import face_map as F

ART = os.path.join(F.ROOT, 'art', 'player_character')
# name, sheet, box; squares first, then strips
DESIGNS = [
    ('Church window', 0, 55, 173, 217, 469), ('Roses', 0, 245, 189, 450, 514), ('Dagger and thorns', 0, 473, 179, 609, 524), ('Cross', 0, 47, 476, 239, 723),
    ('Bat wings', 0, 251, 532, 631, 698), ('Moth', 0, 715, 222, 1005, 392), ('Corner web', 0, 1080, 194, 1295, 413), ('Smoke', 0, 950, 271, 1108, 595),
    ('Bone hand', 0, 722, 417, 944, 708), ('Rune skull', 0, 1105, 462, 1277, 708),
    ('Tribal sleeve', 1, 416, 139, 626, 432), ('Tribal spine', 1, 67, 368, 215, 724), ('Tribal chest', 1, 253, 421, 633, 720), ('Swirl', 1, 725, 132, 890, 433),
    ('Flames', 1, 915, 153, 1103, 432), ('Lightning', 1, 1100, 147, 1305, 432), ('Moon and eye', 1, 752, 467, 1004, 710), ('Star', 1, 1074, 431, 1305, 718),
    ('Dragon', 2, 39, 126, 304, 455), ('Phoenix', 2, 322, 130, 638, 466), ('Compass', 2, 48, 468, 302, 723), ('Flowers', 2, 711, 315, 1001, 464),
    ('Jewels', 2, 1037, 316, 1290, 563), ('Crown and laurel', 2, 729, 475, 983, 724), ('Hanging jewels', 2, 1016, 587, 1305, 724),
    ('Spade crown', 3, 536, 114, 808, 387), ('Wings', 3, 899, 146, 1249, 380), ('Swords and rose', 3, 126, 422, 417, 722), ('Web compass', 3, 517, 418, 827, 723),
    ('Dice', 3, 929, 416, 1226, 719), ('Corner', 3, 19, 99, 186, 268), ('Small corner', 3, 468, 114, 588, 232), ('Side ornament', 3, 20, 306, 105, 513),
    ('Stars', 3, 429, 355, 536, 464), ('Scrolls', 2, 758, 126, 1258, 310),
]
STRIPS = [
    ('Tribal band', 1, 45, 154, 394, 248), ('Rune band', 2, 335, 484, 625, 538), ('Knot band', 2, 335, 538, 625, 591), ('Medallion band', 2, 335, 589, 625, 655),
    ('Dark knot band', 2, 335, 655, 625, 720), ('Barbed wire', 3, 98, 170, 446, 241), ('Thorns', 3, 98, 235, 446, 302),
]


def parts(on):
    """Numbers the pieces of ink that hang together."""
    H, W = on.shape
    lab = np.zeros(H * W, int)
    f = on.ravel()
    n = 0
    for s in np.flatnonzero(f):
        if lab[s]: continue
        n += 1
        lab[s] = n
        todo = [s]
        while todo:
            a = todo.pop()
            x = a % W
            for b, ok in ((a - 1, x > 0), (a + 1, x < W - 1), (a - W, a >= W), (a + W, a < H * W - W)):
                if ok and f[b] and not lab[b]:
                    lab[b] = n
                    todo.append(b)
    return lab.reshape(H, W), n


def cut(pic, lab, n, box, least):
    x0, y0, x1, y1 = box
    a = 1 - pic.min(2)
    a = np.clip((a - .06) / .80, 0, 1)
    all_ = np.bincount(lab.ravel(), minlength=n + 1)
    in_ = np.bincount(lab[y0:y1, x0:x1].ravel(), minlength=n + 1)
    in_[0] = 0
    good = in_ / np.maximum(all_, 1) > .55
    keep = good & (in_ > in_.max() * least)
    if least > .1:  # of a band also what lies within its outline
        ys, xs = np.nonzero(lab[y0:y1, x0:x1] == in_.argmax())
        for k in np.flatnonzero(good & ~keep):
            b, a_ = np.nonzero(lab == k)
            keep[k] = b.min() > ys.min() + y0 and b.max() < ys.max() + y0 and a_.min() > xs.min() + x0 and a_.max() < xs.max() + x0
    if keep.any(): a = a * keep[lab]
    c, a = pic[y0:y1, x0:x1], a[y0:y1, x0:x1]
    on = a > .15
    ys, xs = np.flatnonzero(on.any(1)), np.flatnonzero(on.any(0))
    c, a = c[ys[0]:ys[-1] + 1, xs[0]:xs[-1] + 1], a[ys[0]:ys[-1] + 1, xs[0]:xs[-1] + 1]
    # the colour of the ink without the paper that shines through; plain black where there is no colour
    ink = np.clip((c - (1 - a[..., None])) / np.maximum(a[..., None], .25), 0, 1)
    grey = ink.max(2) - ink.min(2)
    ink = np.where(grey[..., None] > .16, ink, ink.mean(2)[..., None])
    return ink, a


def put(out, ink, a, x, y, w, h, pad):
    k = min((w - 2 * pad) / a.shape[1], (h - 2 * pad) / a.shape[0])
    W, H = max(1, round(a.shape[1] * k)), max(1, round(a.shape[0] * k))
    big = lambda m: np.asarray(Image.fromarray((m * 255).astype(np.uint8)).resize((W, H), Image.LANCZOS)).astype(float) / 255
    al = big(a)
    al = np.clip((al - .5) * (1 + .5 * k) + .5, 0, 1)
    col = np.stack([big(ink[..., i]) for i in range(3)], 2)
    x += (w - W) // 2
    y += (h - H) // 2
    out[y:y + H, x:x + W, :3] = col
    out[y:y + H, x:x + W, 3] = al


def tattoos():
    out = np.zeros((1808, 4096, 4))
    pics, labs = [], []
    for s in range(4):
        im = Image.open(os.path.join(ART, 'tattoos', 'sheet_%d.webp' % s)).convert('RGB')
        pic = np.asarray(im).astype(float) / 255
        small = (pic.min(2) < .80)
        fat = np.asarray(Image.fromarray((small * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(3))) > 0
        pics.append(pic)
        labs.append(parts(fat))
    for i, d in enumerate(DESIGNS):
        ink, a = cut(pics[d[1]], *labs[d[1]], d[2:], .05 if d[0] == 'Moth' else 0)
        put(out, ink, a, i % 12 * 320, 592 + i // 12 * 320, 320, 320, 12)
    for i, d in enumerate(STRIPS):
        ink, a = cut(pics[d[1]], *labs[d[1]], d[2:], .2)
        put(out, ink, a, i % 8 * 512, 1552 + i // 8 * 128, 512, 128, 8)
    Image.fromarray((out * 255).round().astype(np.uint8), 'RGBA').save(os.path.join(F.EXP, 'player_tattoos.png'), optimize=True)
    return out


def cloth(woman):
    name = 'female' if woman else 'male'
    im = Image.open(os.path.join(ART, 'textures', 'body_%s_basecolor.png' % name)).convert('RGB')
    c = np.asarray(im).astype(float)
    S = len(c)
    g = F.Glb('player_character.glb')
    where = Image.new('L', (S, S))
    d = ImageDraw.Draw(where)
    for m in ('body_torso', 'body_arms', 'body_legs'):
        q = g.prim(m, woman)
        uv = q['uv'] * S
        for t in q['t']: d.polygon([tuple(uv[i]) for i in t], fill=255)
    near = np.asarray(where.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.MaxFilter(9))) > 0
    L = (c @ [.3, .59, .11]) / 255
    on = near & (c[..., 0] - c[..., 2] < 24) & (L < .80)
    img = Image.fromarray((on * 255).astype(np.uint8))
    on = np.asarray(img.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(5))) > 0
    base = np.median(c[near & ~on & (L > .7)], 0)
    l0 = base @ [.3, .59, .11] / 255
    dark = np.clip((l0 - .07 - L) / (l0 - .07 - .44), 0, 1) * (near & ~on)
    # only what runs along cloth, or along the end of a piece of skin that cloth covers; folds of knees and elbows stay
    edge = Image.fromarray((((dark > .55) * 255).astype(np.uint8)))
    edge = np.asarray(edge.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(11)).filter(ImageFilter.MaxFilter(5))) > 0
    dark = dark * edge
    # the last pixels before the cloth have some of its colour
    rim = np.asarray(Image.fromarray((on * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(17)).filter(ImageFilter.GaussianBlur(2))).astype(float) / 255
    dark = np.maximum(dark, np.clip(rim * 1.3, 0, 1) * (near & ~on))
    a = np.where(on, 64 + np.clip(L / .8, 0, 1) * 191, np.where(dark > .02, 1 + dark * 35, 0))
    r = np.random.default_rng(3)
    soft = lambda s, k: np.asarray(Image.fromarray((r.random((S // s, S // s)) * 255).astype(np.uint8)).resize((S, S), Image.BICUBIC)).astype(float) / 255 - .5
    grain = 1 + .030 * soft(16, 0) + .035 * soft(64, 0) + .012 * soft(4, 0)
    out = np.zeros((S, S, 4))
    use = np.asarray(Image.fromarray(((a > 0) * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(7))) > 0
    out[..., :3] = np.where(use[..., None], base * grain[..., None], 0)
    out[..., 3] = a
    # beside the pieces of the painting everything goes on as at their rims, or seams would show from further away
    flat = Image.new('L', (S, S))
    d = ImageDraw.Draw(flat)
    for m in ('body_torso', 'body_arms', 'body_legs'):
        q = g.prim(m, woman)
        uv = q['uv'] * S
        for t in q['t']: d.polygon([tuple(uv[i]) for i in t], fill=255)
    known = np.asarray(flat) > 0
    a = a * known
    # the other pieces keep what they have
    for m in ('body_head', 'body_hands', 'body_feet'):
        q = g.prim(m, woman)
        uv = q['uv'] * S
        for t in q['t']: d.polygon([tuple(uv[i]) for i in t], fill=255)
    known = np.asarray(flat) > 0
    for _ in range(40):
        for step, axis in ((1, 0), (-1, 0), (1, 1), (-1, 1)):
            other = np.roll(known, step, axis)
            take = other & ~known
            a = np.where(take, np.roll(a, step, axis), a)
            known = known | take
    out[..., :3] = np.where(a[..., None] > 0, base * grain[..., None], 0)
    out[..., 3] = a
    Image.fromarray(np.clip(out.round(), 0, 255).astype(np.uint8), 'RGBA').save(os.path.join(F.EXP, 'player_cloth_%s.png' % name), optimize=True)
    print(name, 'skin', base.round(), 'cloth', on.mean().round(3), 'shadow', (dark > .02).mean().round(4))


if __name__ == '__main__':
    tattoos()
    for w in (False, True): cloth(w)
    for f in ('player_tattoos.png', 'player_cloth_male.png', 'player_cloth_female.png'): print(f, os.path.getsize(os.path.join(F.EXP, f)))
