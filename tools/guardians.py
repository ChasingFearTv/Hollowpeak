"""Builds the six Veil guardians in Blender, with their bones, and writes art/models/spirits/wraith*.glb and .skin.

   blender -b --factory-startup -P tools/guardians.py -- [folder for a .blend and pictures]

The .skin file is the one tools/bind.py writes for creatures: bones, weights and where the bones are. game/src/hp/wraith.rs moves them.
Blender looks along +Y with Z up; the game along +Z with Y up. Side 1 is the guardian's left.
"""
import json
import struct
import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / "art/models/spirits"
OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve() if "--" in sys.argv else None

NAMES = ["varg", "prior", "thornqueen", "jackal", "drowned", "oracle"]
# After the card paintings. dark: face and folds, robe, cloth: shoulders and trim, metal, glow: eyes and heart, skin: hands, horn, accent
COLOURS = [
    dict(dark="14304f", robe="2a5f9e", cloth="7fb2e0", metal="c3d3e4", glow="a8f0ff", skin="6fa3d2", horn="9db7d4", accent="d5ecff"),
    dict(dark="1d0f33", robe="4f2489", cloth="7a3fc0", metal="e0a63a", glow="e3a8ff", skin="c9b4d8", horn="b79bd0", accent="c98b2e"),
    dict(dark="0f3a26", robe="156b45", cloth="2fa566", metal="a98a3c", glow="d6ff8a", skin="a9d490", horn="6b4526", accent="d0263f"),
    dict(dark="3a2410", robe="c07a14", cloth="eda727", metal="ffcf4a", glow="fff0a0", skin="8f5c22", horn="5b3a17", accent="223a6e"),
    dict(dark="0b3436", robe="107a78", cloth="2fa9a0", metal="b9d6cf", glow="a6fff2", skin="63b3a6", horn="8fc9bd", accent="7fe0cf"),
    dict(dark="3a0514", robe="b00530", cloth="e31243", metal="e0913a", glow="ffb13d", skin="d99a90", horn="8a1a1c", accent="ff4a3a"),
]
KEYS = ["dark", "robe", "cloth", "metal", "glow", "skin", "horn", "accent"]
WIDE = [.33, .25, .225, .31, .315, .22]
WISPS = 13


def linear(h):
    o = []
    for i in (0, 2, 4):
        v = int(h[i:i + 2], 16) / 255
        o.append(v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4)
    return (*o, 1.)


def near(a, b, t):
    """Between two sets of weights."""
    o = {}
    for w, k in ((a, 1 - t), (b, t)):
        for n, v in w.items():
            if v * k > 1e-4:
                o[n] = o.get(n, 0) + v * k
    return o


class Guardian:
    def __init__(self, k):
        self.k, self.key, self.w = k, NAMES[k], WIDE[k]
        self.group = bpy.data.collections.new(self.key)
        bpy.context.scene.collection.children.link(self.group)
        self.v, self.f, self.m, self.weights = [], [], [], []
        self.joints = {}
        self.parents = {}
        self.pal = []
        for n in KEYS:
            m = bpy.data.materials.new(self.key + " " + n)
            m.use_nodes = True
            c = linear(COLOURS[k][n])
            p = m.node_tree.nodes.get("Principled BSDF")
            p.inputs["Base Color"].default_value = c
            p.inputs["Roughness"].default_value = .35 if n == "metal" else .7
            m.diffuse_color = c
            if n == "glow":
                p.inputs["Emission Color"].default_value = (1, 1, 1, 1)
                p.inputs["Emission Strength"].default_value = 1
            self.pal.append(m)

    def bone(self, name, parent, at):
        self.joints[name] = Vector(at)
        self.parents[name] = parent

    def part(self, verts, faces, mat, weights):
        n = len(self.v)
        self.v += verts
        self.f += [tuple(i + n for i in f) for f in faces]
        self.m += [KEYS.index(mat)] * len(faces)
        self.weights += weights

    def band(self, path, mat, on, n=10, fine=1, up=None):
        """A tube through the rings of path (x, y, z, half width, half depth). on: a bone, or the weights of each ring. fine: rings in between."""
        on = [({o: 1.} if isinstance(o, str) else o) for o in ([on] * len(path) if isinstance(on, (str, dict)) else on)]
        path = [tuple(p[:4]) + (p[-1],) for p in path]
        if fine > 1:
            P, W = [], []
            for j in range(len(path) - 1):
                a, b, c, d = (path[max(0, min(len(path) - 1, j + o))] for o in (-1, 0, 1, 2))
                for s in range(fine):
                    t = s / fine
                    q = [.5 * (2 * b[i] + (c[i] - a[i]) * t + (2 * a[i] - 5 * b[i] + 4 * c[i] - d[i]) * t * t + (3 * b[i] - a[i] - 3 * c[i] + d[i]) * t ** 3) for i in range(5)]
                    q[3], q[4] = max(.0008, q[3]), max(.0008, q[4])
                    P.append(q)
                    W.append(near(on[j], on[j + 1], t))
            path, on = P + [path[-1]], W + [on[-1]]
        vs, fs, ws, Y = [], [], [], Vector(up or (0, 1, 0))
        for j, p in enumerate(path):
            z = (Vector(path[min(j + 1, len(path) - 1)][:3]) - Vector(path[max(j - 1, 0)][:3])).normalized()
            if abs(Y.dot(z)) > .98:
                Y = Vector((0, 0, 1))
            X = Y.cross(z).normalized()
            Y = z.cross(X)
            for i in range(n):
                t = 2 * pi * i / n
                vs.append(Vector(p[:3]) + X * (cos(t) * p[3]) + Y * (sin(t) * p[4]))
                ws.append(on[j])
                if j:
                    a, b = j * n + i, j * n + (i + 1) % n
                    fs.append((a - n, b - n, b, a))
        fs += [tuple(reversed(range(n))), tuple(range(len(vs) - n, len(vs)))]
        self.part(vs, fs, mat, ws)

    def orb(self, x, y, z, w, d, h, mat, on, n=14, rings=8):
        self.band([(x, y, z + h * sin(t), w * cos(t), d * cos(t)) for t in (-1.53 + 3.06 * i / rings for i in range(rings + 1))], mat, on, n)

    def skeleton(self):
        w = self.w
        self.bone("root", None, (0, 0, .9))
        self.bone("chest", "root", (0, 0, .95))
        self.bone("head", "chest", (0, .01, 1.40))
        self.bone("halo", "head", (0, .105, 1.58))
        for a in ("hairA", "hairB"):
            self.bone(a, {"hairA": "head", "hairB": "hairA"}[a], (0, .13, 1.45 if a == "hairA" else 1.18))
        for s, c in ((1, "L"), (-1, "R")):
            S, E, W = Vector((s * w * .93, 0, 1.275)), Vector((s * (w + .10), .035, 1.0)), Vector((s * (w + .10), -.17, .815))
            d = (W - E).normalized()
            self.bone("arm" + c, "chest", S)
            self.bone("fore" + c, "arm" + c, E)
            self.bone("hand" + c, "fore" + c, W)
            self.bone("fing" + c, "hand" + c, W + d * .088)
            self.bone("tips" + c, "fing" + c, W + d * .128)
            self.bone("thumb" + c, "hand" + c, W + d * .03 + Vector((1, 0, 0)).cross(d) * -.03)
            for i in range(3):
                self.bone(f"cloak{c}{i}a", "chest", (s * w, .08 + .035 * i, 1.24))
                self.bone(f"cloak{c}{i}b", f"cloak{c}{i}a", (s * w * 1.16, .16 + .03 * i, .90))
        for i in range(WISPS):
            a = 2 * pi * i / WISPS
            self.bone(f"wisp{i}a", "root", (.18 * cos(a), .13 * sin(a), .84))
            self.bone(f"wisp{i}b", f"wisp{i}a", (.23 * cos(a + .30), .17 * sin(a + .30) + .04, .42))

    def robe(self):
        w = self.w
        both = {"root": .5, "chest": .5}
        self.band([(0, .10, .34, .03), (0, .025, .56, .17, .12), (0, 0, .89, .15, .125), (0, 0, 1.08, w * .80, .145), (0, 0, 1.23, w, .155), (0, 0, 1.33, w * .78, .125), (0, 0, 1.43, .075)],
                  "robe", ["root", "root", both, "chest", "chest", "chest", "chest"], 20, 2)
        for i in range(WISPS):
            a = 2 * pi * i / WISPS
            A, B = f"wisp{i}a", f"wisp{i}b"
            self.band([(.145 * cos(a), .10 * sin(a), 1.0, .05), (.195 * cos(a + .08), .145 * sin(a + .08), .74, .070), (.225 * cos(a + .25), .17 * sin(a + .25) + .035, .48, .066, .05),
                       (.25 * cos(a + .45), .18 * sin(a + .45) + .10, .28 + .06 * sin(5 * a), .042, .030), (.30 * cos(a + .7), .22 * sin(a + .7) + .20, .11 + .09 * sin(4 * a), .002)],
                      "robe" if i % 2 else "cloth", [both, {A: .8, "root": .2}, {A: .6, B: .4}, B, B], 8, 2)
        self.band([(0, 0, .865, .168, .140), (0, 0, .91, .168, .140)], "metal", both, 20)
        self.orb(0, -.142, .888, .034, .016, .036, "glow", both, 8, 4)
        self.orb(0, -.168, 1.13, .038, .026, .058, "glow", "chest", 10, 6)
        for s, c in ((1, "L"), (-1, "R")):
            x = s * w
            self.band([(x * .98, -.095, 1.33, .020), (x * .48, -.148, 1.21, .016), (0, -.166, 1.155, .011)], "metal", "chest", 8, 3)
            for i in range(3):
                A, B = f"cloak{c}{i}a", f"cloak{c}{i}b"
                self.band([(x * .95, .07 + .035 * i, 1.31, .065, .03), (x * 1.08, .13 + .035 * i, 1.10, .085, .03), (x * 1.16, .17 + .03 * i, .88, .09, .025),
                           (x * (1.32 - i * .10), .22 + i * .03, .62 + i * .03, .065, .02), (x * (1.45 - i * .16), .27 + i * .03, .38 + i * .10, .003)],
                          "robe" if i % 2 else "cloth", ["chest", {A: .8, "chest": .2}, {A: .5, B: .5}, B, B], 8, 3)

    def arm(self, s, c):
        """Sleeve, bracer and a hand with four fingers and a thumb, all able to bend."""
        k, x = self.k, s * self.w
        S, E, W = (self.joints[b + c] for b in ("arm", "fore", "hand"))
        d, side = (W - E).normalized(), Vector((1, 0, 0))
        across = side.cross(d).normalized()  # from the little finger to the thumb, up and forward
        if across.z < 0:
            across = -across
        palm = Vector((-s, 0, 0))
        A, F, H = "arm" + c, "fore" + c, "hand" + c
        at = lambda a, b, t, r, q=None: (*a.lerp(b, t), r, q or r)
        big = (1.22, .92, .84, 1.08, 1.14, .84)[k]
        top = S + Vector((-s * .05, 0, .02))
        self.band([at(top, S, 0, .085 * big), at(S, E, .12, .092 * big), at(S, E, .5, .078 * big), at(S, E, .86, .070 * big), at(E, W, .10, .068 * big), at(E, W, .5, .074 * big), at(E, W, .84, .092 * big, .080 * big), at(E, W, .97, .098 * big, .084 * big)],
                  "robe", [{"chest": .6, A: .4}, {A: .85, "chest": .15}, A, {A: .72, F: .28}, {A: .22, F: .78}, F, F, F], 14, 2)
        self.band([at(E, W, .90, .100 * big, .086 * big), at(E, W, .98, .102 * big, .088 * big)], "metal", F, 14)
        self.band([at(E, W, .80, .060 * big), at(E, W, .992, .088 * big, .074 * big)], "dark", F, 14)
        self.band([at(E, W, .72, .034 * big), at(E, W, 1., .030 * big), at(E, W, 1.06, .033 * big)], "skin", [F, {F: .4, H: .6}, H], 10, 2)
        q = lambda a, b=0., h=0.: W + d * (a * big) + across * (b * big) + palm * (h * big)
        self.band([(*q(.012), .030 * big, .020 * big), (*q(.045), .044 * big, .021 * big), (*q(.088), .046 * big, .018 * big), (*q(.100), .038 * big, .012 * big)], "skin", H, 12, 2, up=palm)
        # knuckles move with the scale of the hand
        self.joints["fing" + c], self.joints["tips" + c], self.joints["thumb" + c] = q(.090), q(.132), q(.030, .036)
        G, T, U = "fing" + c, "tips" + c, "thumb" + c
        for i in range(4):
            b, l, r = (i - 1.5) * .0225, (.072, .086, .090, .078)[i], .0112
            claw = k in (1, 3, 5)
            self.band([(*q(.080, b * .95), r * big), (*q(.092 + l * .25, b * 1.05), r * .98 * big), (*q(.092 + l * .5, b * 1.10), r * .9 * big), (*q(.092 + l * .82, b * 1.14, .004), r * .8 * big),
                       (*q(.092 + l * (1.25 if claw else 1.), b * 1.16, .010), r * (.10 if claw else .42) * big)], "skin", [H, G, {G: .5, T: .5}, T, T], 7, 1)
        self.band([(*q(.022, .030), .013 * big), (*q(.045, .050, .010), .0125 * big), (*q(.070, .060, .022), .011 * big), (*q(.096, .062, .034), .005 * big)], "skin", [H, U, U, U], 7, 2)
        self.band([(x * .98, 0, 1.19, .132 * big, .142 * big), (x, 0, 1.215, .140 * big, .150 * big), (x, 0, 1.30, .118 * big, .128 * big), (x * .97, 0, 1.365, .070 * big, .08 * big), (x * .95, 0, 1.39, .012)],
                  "metal" if k == 3 else "cloth", {"chest": .5, A: .5}, 16, 2)
        self.band([(x * .98, 0, 1.18, .136 * big, .146 * big), (x * .985, 0, 1.205, .143 * big, .153 * big)], "metal" if k != 3 else "accent", {"chest": .5, A: .5}, 16)

    def face(self):
        k, H = self.k, "head"
        self.orb(0, .024, 1.51, .175, .160, .212, "robe", H, 18, 10)
        self.orb(0, -.074, 1.498, .130, .118, .158, ("skin", "horn", "skin", "skin", "skin", "skin")[k], H, 18, 10)
        if k != 5:  # a brow that shades the eyes, and a nose
            for s in (1, -1):
                self.band([(s * .012, -.196, 1.535, .012), (s * .060, -.186, 1.562, .016), (s * .112, -.140, 1.560, .006)], "horn" if k in (0, 4) else ("dark" if k != 2 else "horn"), H, 7, 2)
                self.orb(s * .052, -.172, 1.528, .034, .020, .024, "dark", H, 10, 5)
                self.band([(s * .022, -.196, 1.522, .007), (s * .054, -.196, 1.531, .015), (s * .088, -.174, 1.540, .002)], "glow", H, 7, 2)
        if k not in (1, 3):
            self.band([(0, -.190, 1.535, .012), (0, -.208, 1.495, .016), (0, -.214, 1.470, .020, .014), (0, -.192, 1.455, .010)], "skin", H, 8, 2)
        for s in (1, -1):
            if k in (0, 4):  # beards
                for i in range(5):
                    a = s * (.012 + i * .027)
                    self.band([(a, -.165 + abs(a) * .5, 1.45, .030), (a * 1.25, -.200 + abs(a) * .4, 1.34, .036), (a * 1.30, -.205 + abs(a) * .3, 1.22 + i * .02, .024), (a * 1.05, -.190, 1.11 + i * .045, .002)],
                              "accent" if i % 2 == 0 else "horn", [H, {H: .8, "chest": .2}, {H: .5, "chest": .5}, {H: .35, "chest": .65}], 7, 2)
            if k in (0, 5):
                self.band([(s * .120, 0, 1.60, .060), (s * .235, .005, 1.635, .050), (s * (.315 if k == 0 else .245), .012, 1.73, .036), (s * (.325 if k == 0 else .215), .012, 1.84, .020), (s * (.285 if k == 0 else .17), 0, 1.94, .002)], "horn", H, 12, 3)
                self.band([(s * .150, 0, 1.61, .062), (s * .172, 0, 1.617, .061)], "metal", H, 12)
            if k == 2:
                self.band([(s * .09, 0, 1.64, .034), (s * .20, .012, 1.72, .030), (s * .28, .016, 1.84, .022), (s * .27, .01, 1.97, .002)], "horn", H, 8, 3)
                for a, z, x2, z2, r in ((.17, 1.70, .33, 1.70, .018), (.245, 1.79, .40, 1.85, .016), (.28, 1.86, .36, 1.99, .012)):
                    self.band([(s * a, .012, z, r), (s * (a + x2) / 2, -.02, (z + z2) / 2 - .01, r * .8), (s * x2, -.03, z2 + .05, .001)], "horn", H, 7, 2)
                    self.orb(s * (a + x2) / 2, -.035, (z + z2) / 2 + .012, .018, .016, .018, "accent", H, 7, 4)
            if k == 3:
                self.band([(s * .090, .01, 1.62, .058, .040), (s * .115, .02, 1.74, .046, .030), (s * .120, .03, 1.86, .026, .018), (s * .112, .035, 1.95, .001)], "skin", H, 10, 2)
                self.band([(s * .092, -.022, 1.66, .034, .016), (s * .114, -.008, 1.75, .026, .012), (s * .119, .010, 1.85, .010, .006)], "dark", H, 8, 2)
                for i in range(8):  # the striped cloth
                    t = lambda j: (s * (.155 + .018 * sin(j * .5)), -.055 - .018 * j ** .7, 1.56 - .052 * j, .050 + .004 * j, .030)
                    self.band([t(i), t(i + 1)], "accent" if i % 2 else "metal", H if i < 4 else {H: .5, "chest": .5}, 10)
        if k == 1:  # a skull under a hood
            self.band([(0, .060, 1.37, .205, .16), (0, .055, 1.50, .212, .175), (0, .045, 1.64, .186, .165), (0, .0, 1.735, .110, .11), (0, -.070, 1.80, .006)], "robe", H, 20, 2)
            self.band([(.175, -.060, 1.36, .016), (.168, -.118, 1.50, .018), (.110, -.165, 1.655, .018), (0, -.172, 1.715, .020), (-.110, -.165, 1.655, .018), (-.168, -.118, 1.50, .018), (-.175, -.060, 1.36, .016)], "metal", H, 8, 3)
            self.orb(0, -.110, 1.415, .070, .075, .052, "horn", H, 12, 6)
            self.orb(0, -.193, 1.478, .014, .010, .020, "dark", H, 7, 4)
            for z in (1.437, 1.415):
                for i in range(-3, 4):
                    self.orb(i * .0165, -.186 + abs(i) * .006, z, .0078, .008, .012, "skin", H, 6, 3)
            self.band([(-.058, -.176, 1.426, .005), (0, -.190, 1.426, .005), (.058, -.176, 1.426, .005)], "dark", H, 6, 2)
        if k == 3:
            self.band([(0, -.10, 1.492, .098, .088), (0, -.205, 1.474, .062, .054), (0, -.300, 1.462, .044, .036), (0, -.352, 1.468, .030, .024), (0, -.366, 1.470, .006)], "skin", H, 12, 2)
            self.orb(0, -.362, 1.482, .020, .014, .013, "dark", H, 8, 4)
            self.band([(0, 0, 1.585, .172, .160), (0, 0, 1.618, .164, .152)], "metal", H, 20)
        if k in (1, 3):
            for i in range(40):
                t, u = i * pi / 20, (i + 1) * pi / 20
                self.band([(.300 * cos(a), .125, 1.58 + .300 * sin(a), .013 if k == 1 else .024) for a in (t, u)], "metal", "halo", 7)
                if i % (4 if k == 1 else 2) == 0:
                    self.band([(.306 * cos(t), .125, 1.58 + .306 * sin(t), .014), (.395 * cos(t), .125, 1.58 + .395 * sin(t), .001)], "metal", "halo", 6)
        if k in (0, 4, 5):
            self.band([(0, -.005, 1.575, .183, .172), (0, -.005, 1.615, .180, .169)], "metal", H, 20)
            self.orb(0, -.180, 1.597, .018, .012, .020, "glow", H, 8, 4)
        if k == 4:
            for i in range(9):
                a = i * 2 * pi / 9
                x, y = .172 * sin(a), -.165 * cos(a)
                self.band([(x, y, 1.60, .044, .016), (1.10 * x, 1.10 * y, 1.68, .026, .012), (1.22 * x, 1.22 * y, 1.80 + .06 * cos(3 * a), .001)], "metal", H, 6, 2)
        if k == 5:
            self.orb(0, -.180, 1.535, .070, .026, .040, "dark", H, 14, 6)
            self.orb(0, -.196, 1.535, .056, .020, .029, "glow", H, 14, 6)
            self.orb(0, -.217, 1.535, .010, .006, .023, "dark", H, 8, 4)
            self.band([(0, -.160, 1.61, .030, .016), (0, -.158, 1.72, .018, .010), (0, -.140, 1.90, .001)], "metal", H, 8, 2)
        if k in (2, 5):  # long hair
            for i in range(9):
                a = (i - 4) / 4
                x = .165 * sin(a * 1.5)
                y = .05 + .115 * cos(a * 1.5)
                self.band([(x * .75, y * .5, 1.66, .050), (x * 1.06, y, 1.52, .052), (x * 1.18, y + .02, 1.34, .046), (x * 1.35, y + .05, 1.14 + .03 * (i % 3), .036), (x * 1.5 + .02 * sin(i * 2.), y + .09, .92 + .05 * (i % 3), .002)],
                          ("cloth", "robe")[i % 2], [H, {H: .8, "hairA": .2}, "hairA", {"hairA": .4, "hairB": .6}, "hairB"], 8, 2)
        if k == 2:
            for s in (1, -1):
                for i in range(3):
                    self.orb(s * (self.w + .05 - .05 * i), -.11 + .03 * i, 1.33 + .012 * i, .030, .026, .026, "accent", {"chest": .5, "arm" + "LR"[s < 0]: .5}, 8, 5)
                self.band([(s * .22, -.14, 1.28, .012), (s * .10, -.165, 1.10, .011), (-s * .06, -.155, .98, .010), (-s * .15, -.10, .90, .006)], "horn", "chest", 7, 3)

    def finish(self):
        me = bpy.data.meshes.new("Wraith " + self.key)
        me.from_pydata(self.v, [], self.f)
        for m in self.pal:
            me.materials.append(m)
        for p, m in zip(me.polygons, self.m):
            p.use_smooth = True
            p.material_index = m
        ob = bpy.data.objects.new("Wraith " + self.key, me)
        self.group.objects.link(ob)
        me.set_sharp_from_angle(angle=1.1)
        for b in self.joints:
            ob.vertex_groups.new(name=b)
        for i, w in enumerate(self.weights):
            s = sum(w.values())
            for b, v in w.items():
                ob.vertex_groups[b].add([i], v / s, "REPLACE")
        arm = bpy.data.armatures.new("Bones " + self.key)
        rig = bpy.data.objects.new("Bones " + self.key, arm)
        self.group.objects.link(rig)
        bpy.context.view_layer.objects.active = rig
        bpy.ops.object.mode_set(mode="EDIT")
        for b, p in self.joints.items():
            e = arm.edit_bones.new(b)
            e.head, e.tail = p, p + Vector((0, 0, .05))
            if self.parents[b]:
                e.parent = arm.edit_bones[self.parents[b]]
        bpy.ops.object.mode_set(mode="OBJECT")
        ob.parent = rig
        ob.modifiers.new("Bones", "ARMATURE").object = rig
        bpy.ops.object.select_all(action="DESELECT")
        ob.select_set(True)
        rig.select_set(True)
        f = DEST / f"wraith{self.key}.glb"
        bpy.ops.export_scene.gltf(filepath=str(f), export_format="GLB", use_selection=True, export_yup=True, export_animations=False, export_texcoords=False, export_apply=False)
        corners, tris = self.skin(f)
        print("GUARDIAN", self.key, tris, "triangles", corners, "corners", len(self.joints), "bones")
        rig.location.x = (self.k - 2.5) * 1.15

    def skin(self, f):
        """Takes the weights out of the finished file, so that they are in the order the game reads its corners."""
        a = f.read_bytes()
        n = struct.unpack_from("<I", a, 12)[0]
        g, b = json.loads(a[20:20 + n]), a[28 + n:]
        names = [g["nodes"][i]["name"] for i in g["skins"][0]["joints"]]

        def read(i, k):
            c = g["accessors"][i]
            v = g["bufferViews"][c["bufferView"]]
            t, s = {5121: ("B", 1), 5123: ("H", 2), 5126: ("f", 4)}[c["componentType"]]
            o = v.get("byteOffset", 0) + c.get("byteOffset", 0)
            step = v.get("byteStride", k * s)
            return [struct.unpack_from("<" + str(k) + t, b, o + j * step) for j in range(c["count"])]
        o, tris = b"", 0
        for p in g["meshes"][0]["primitives"]:
            at = p["attributes"]
            assert "WEIGHTS_1" not in at
            tris += g["accessors"][p["indices"]]["count"] // 3
            for j, w in zip(read(at["JOINTS_0"], 4), read(at["WEIGHTS_0"], 4)):
                w = [x / sum(w) for x in w]
                q = [round(x * 255) for x in w]
                q[q.index(max(q))] += 255 - sum(q)
                o += bytes(i if x else 0 for i, x in zip(j, q)) + bytes(q) + b"\0\0"
        at = {n: [round(p.x, 4), round(p.z, 4), round(-p.y, 4)] for n, p in self.joints.items()}
        h = {"bones": names, "count": len(o) // 10, "size": {}, "joints": at, "add": [[n, self.parents[n] or n] for n in self.joints]}
        f.with_suffix(".skin").write_bytes(json.dumps(h).encode() + b"\n" + o)
        return len(o) // 10, tris


def pictures():
    s = bpy.context.scene
    s.render.engine = "BLENDER_WORKBENCH"
    s.display.shading.light = "STUDIO"
    s.display.shading.color_type = "MATERIAL"
    s.render.resolution_x, s.render.resolution_y = 1800, 760
    s.world = bpy.data.worlds.new("w")
    c = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    s.collection.objects.link(c)
    s.camera = c
    c.data.type = "ORTHO"
    c.data.ortho_scale = 7.1
    for n, x, y, r in (("front", 1.2, -8, .15), ("back", -1.2, 8, pi - .15 + .3)):
        c.location = (x, y, 1.9)
        c.rotation_euler = (pi / 2 - .11, 0, r)
        s.render.filepath = str(OUT / f"guardians_{n}.png")
        bpy.ops.render.render(write_still=True)


bpy.ops.wm.read_factory_settings(use_empty=True)
for k in range(6):
    g = Guardian(k)
    g.skeleton()
    g.robe()
    for s, c in ((1, "L"), (-1, "R")):
        g.arm(s, c)
    g.face()
    g.finish()
if OUT:
    OUT.mkdir(parents=True, exist_ok=True)
    pictures()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "Guardians.blend"))
