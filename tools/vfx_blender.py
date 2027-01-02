"""Animates the painted spell pictures in Blender and writes one 16 frame sheet (4 by 4, 256 pixels a frame) per effect.

Reads sources/effects/<name>.png, writes art/effects/<name>.png and sources/effects/grimoire_fx.blend. Every effect is a scene of its own
(fx_<name>) whose motion hangs on the keyed value node "phase": open the .blend, pick a scene and press play to watch or change one.

    blender --background --python tools/vfx_blender.py -- [names...]

Inside a running Blender: exec the file with ROOT (the repository) and optionally ONLY (a list of names) set in its globals.
"""
import math
import os
import random
import sys
import tempfile

import bpy
import numpy as np

ROOT = globals().get("ROOT") or os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ONLY = globals().get("ONLY") or (sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
STILLS = os.path.join(ROOT, "sources", "effects")
OUT = os.path.join(ROOT, "art", "effects")
FRAMES, SIZE, ACROSS = 16, 256, 4
TAU = math.tau


def write_sheet(name, atlas):
    whole = bpy.data.images.new("atlas_" + name, SIZE * ACROSS, SIZE * ACROSS, alpha=True)
    whole.pixels.foreach_set(atlas.ravel())
    whole.filepath_raw = os.path.join(OUT, name + ".png")
    whole.file_format = "PNG"
    whole.save()
    bpy.data.images.remove(whole)


class Graph:
    """A few words for building shader nodes. Numbers and sockets can be mixed freely."""

    def __init__(self, tree):
        self.tree = tree

    def node(self, kind, **settings):
        n = self.tree.nodes.new(kind)
        for key, value in settings.items():
            setattr(n, key, value)
        return n

    def feed(self, socket, value):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def math(self, op, *args):
        n = self.node("ShaderNodeMath", operation=op)
        for i, a in enumerate(args):
            self.feed(n.inputs[i], a)
        return n.outputs[0]

    def add(self, a, b):
        return self.math("ADD", a, b)

    def sub(self, a, b):
        return self.math("SUBTRACT", a, b)

    def mul(self, a, b):
        return self.math("MULTIPLY", a, b)

    def sin(self, a):
        return self.math("SINE", a)

    def cos(self, a):
        return self.math("COSINE", a)

    def hi(self, a, b):
        return self.math("MAXIMUM", a, b)

    def lo(self, a, b):
        return self.math("MINIMUM", a, b)

    def sat(self, a):
        return self.lo(self.hi(a, 0.0), 1.0)

    def step(self, x, e0, e1):
        """0 at e0, 1 at e1, smooth between; e0 may be the larger."""
        t = self.sat(self.math("DIVIDE", self.sub(x, e0), self.sub(e1, e0)))
        return self.mul(self.mul(t, t), self.sub(3.0, self.mul(2.0, t)))

    def vec(self, x, y, z=0.0):
        n = self.node("ShaderNodeCombineXYZ")
        for i, a in enumerate((x, y, z)):
            self.feed(n.inputs[i], a)
        return n.outputs[0]

    def parts(self, v):
        n = self.node("ShaderNodeSeparateXYZ")
        self.feed(n.inputs[0], v)
        return n.outputs[0], n.outputs[1], n.outputs[2]

    def noise(self, vector, w=0.0, scale=1.0, detail=2.0, rough=0.5):
        """About -0.5 to 0.5."""
        n = self.node("ShaderNodeTexNoise", noise_dimensions="4D")
        self.feed(n.inputs["Vector"], vector)
        self.feed(n.inputs["W"], w)
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = detail
        n.inputs["Roughness"].default_value = rough
        return self.sub(n.outputs[0], 0.5)

    def image(self, picture, u, v):
        n = self.node("ShaderNodeTexImage", image=picture, extension="CLIP", interpolation="Cubic")
        self.feed(n.inputs["Vector"], self.vec(u, v))
        return n.outputs["Color"], n.outputs["Alpha"]

    def tint(self, colour, k):
        n = self.node("ShaderNodeVectorMath", operation="SCALE")
        self.feed(n.inputs[0], colour)
        self.feed(n.inputs["Scale"], k)
        return n.outputs[0]

    def plus(self, a, b):
        n = self.node("ShaderNodeVectorMath", operation="ADD")
        self.feed(n.inputs[0], a)
        self.feed(n.inputs[1], b)
        return n.outputs[0]

    def emit(self, colour, alpha):
        glow = self.node("ShaderNodeEmission")
        self.feed(glow.inputs["Color"], colour)
        clear = self.node("ShaderNodeBsdfTransparent")
        mix = self.node("ShaderNodeMixShader")
        self.feed(mix.inputs[0], self.sat(alpha))
        self.tree.links.new(clear.outputs[0], mix.inputs[1])
        self.tree.links.new(glow.outputs[0], mix.inputs[2])
        out = self.node("ShaderNodeOutputMaterial")
        self.tree.links.new(mix.outputs[0], out.inputs["Surface"])


class Effect:
    """One scene: a square the camera sees head on, and what is built on it."""

    def __init__(self, name, once):
        self.name, self.once = name, once
        old = bpy.data.scenes.get("fx_" + name)
        if old:
            for o in list(old.collection.objects):
                bpy.data.objects.remove(o)
            bpy.data.scenes.remove(old)
        for block in (bpy.data.materials, bpy.data.meshes, bpy.data.cameras):
            for b in list(block):
                if b.name.startswith((name + "_", "sheet_" + name, "cam_" + name)) and not b.users:
                    block.remove(b)
        scene = self.scene = bpy.data.scenes.new("fx_" + name)
        scene.frame_start, scene.frame_end = 1, FRAMES
        scene.render.fps = 20
        r = scene.render
        r.engine = "BLENDER_EEVEE"
        r.resolution_x = r.resolution_y = SIZE
        r.resolution_percentage = 100
        r.film_transparent = True
        r.dither_intensity = 0.0
        r.image_settings.file_format = "PNG"
        r.image_settings.color_mode = "RGBA"
        r.image_settings.color_depth = "8"
        scene.view_settings.view_transform = "Standard"
        scene.eevee.taa_render_samples = 16
        cam = bpy.data.cameras.new("cam_" + name)
        cam.type, cam.ortho_scale = "ORTHO", 2.0
        eye = bpy.data.objects.new("cam_" + name, cam)
        eye.location = (0.0, 0.0, 5.0)
        scene.collection.objects.link(eye)
        scene.camera = eye
        self.picture = None
        still = os.path.join(STILLS, name.split(" ")[0] + ".png")
        if name == "fire_orb":
            still = os.path.join(STILLS, "fire_burst.png")
        if os.path.exists(still):
            self.picture = bpy.data.images.load(still, check_existing=True)

    def material(self, label):
        """A new see-through material and its graph, with phase 0 to 1 over the loop (or from start to end, for what happens once)."""
        m = bpy.data.materials.new(self.name + "_" + label)
        m.use_nodes = True
        m.node_tree.nodes.clear()
        m.surface_render_method = "BLENDED"
        m.use_backface_culling = False
        g = Graph(m.node_tree)
        value = g.node("ShaderNodeValue")
        value.name = value.label = "phase"
        for f in range(FRAMES):
            value.outputs[0].default_value = f / (FRAMES - 1 if self.once else FRAMES)
            value.outputs[0].keyframe_insert("default_value", frame=f + 1)
        return m, g, value.outputs[0]

    def mesh(self, label, points, uvs, faces, material):
        data = bpy.data.meshes.new(label)
        data.from_pydata(points, [], faces)
        layer = data.uv_layers.new(name="UVMap")
        i = 0
        for face in faces:
            for k in face:
                layer.data[i].uv = uvs[k]
                i += 1
        data.materials.append(material)
        o = bpy.data.objects.new(label, data)
        self.scene.collection.objects.link(o)
        return o

    def sheet(self, build):
        """The picture on the square; build(g, phase, u, v) gives its colour and alpha."""
        m, g, p = self.material("sheet")
        uv = g.node("ShaderNodeTexCoord").outputs["UV"]
        u, v, _ = g.parts(uv)
        colour, alpha = build(g, p, u, v)
        g.emit(colour, alpha)
        corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        self.mesh("sheet_" + self.name, [(c[0] * 2 - 1, c[1] * 2 - 1, 0.0) for c in corners], corners, [(0, 1, 2, 3)], m)

    def ribbon(self, label, colour, strength, path, width, steps=72):
        """A band along path(s), s from 0 to 1, that thins and fades to its ends. Returns the object, to be turned over the frames."""
        m, g, _ = self.material(label)
        u, v, _ = g.parts(g.node("ShaderNodeTexCoord").outputs["UV"])
        ends = g.mul(g.step(u, 0.0, 0.35), g.step(u, 1.0, 0.75))
        across = g.mul(g.step(v, 0.0, 0.5), g.step(v, 1.0, 0.5))
        g.emit(g.vec(*colour), g.mul(g.mul(ends, across), strength))
        points, uvs, faces = [], [], []
        for i in range(steps + 1):
            s = i / steps
            x, y, z = path(s)
            w = width * (0.25 + 0.75 * math.sin(math.pi * s))
            points += [(x, y - w, z), (x, y + w, z)]
            uvs += [(s, 0.0), (s, 1.0)]
            if i:
                k = i * 2
                faces.append((k - 2, k, k + 1, k - 1))
        return self.mesh(label, points, uvs, faces, m)

    def render(self):
        atlas = np.zeros((SIZE * ACROSS, SIZE * ACROSS, 4), np.float32)
        # keys only move in the scene that is shown
        if bpy.context.window:
            bpy.context.window.scene = self.scene
        with tempfile.TemporaryDirectory() as tmp:
            for f in range(FRAMES):
                self.scene.frame_set(f + 1)
                self.scene.render.filepath = os.path.join(tmp, "%02d.png" % f)
                bpy.ops.render.render(write_still=True, scene=self.scene.name)
                shot = bpy.data.images.load(self.scene.render.filepath)
                pixels = np.empty(SIZE * SIZE * 4, np.float32)
                shot.pixels.foreach_get(pixels)
                bpy.data.images.remove(shot)
                # pictures count their rows from below: the first frame goes into the upper left
                row, col = ACROSS - 1 - f // ACROSS, f % ACROSS
                atlas[row * SIZE:(row + 1) * SIZE, col * SIZE:(col + 1) * SIZE] = pixels.reshape(SIZE, SIZE, 4)
        write_sheet(self.name, atlas)
        self.scene.frame_set(1)


# ------------------------------------------------------------------ shared motions

def swirl_noise(g, p, x, y, scale, change=0.6, seed=0.0, detail=2.0):
    """Noise that boils and comes back to where it was after one loop."""
    a = g.mul(p, TAU)
    return g.noise(g.vec(g.add(g.mul(x, scale), seed), g.mul(y, scale), g.mul(g.cos(a), change)), g.mul(g.sin(a), change), 1.0, detail)


def rising_noise(g, p, x, y, across, up, turns=1.0, seed=0.0, detail=2.0):
    """Noise that streams upwards and loops: its height is wound onto a circle."""
    a = g.mul(g.sub(g.mul(y, up), g.mul(p, turns)), TAU)
    radius = across / (TAU * up)
    return g.noise(g.vec(g.add(g.mul(x, across), seed), g.mul(g.cos(a), radius), g.mul(g.sin(a), radius)), seed, 1.0, detail)


def jagged(g, x, y, scale, seed, detail=4.0):
    """A new crackle every frame: seed is the frame."""
    return g.noise(g.vec(g.mul(x, scale), g.mul(y, scale), 0.0), seed, 1.0, detail, 0.7)


def tick(g, p):
    """The frame number, as a seed."""
    return g.mul(g.math("ROUND", g.mul(p, FRAMES)), 7.31)


def polar(g, u, v):
    x, y = g.sub(u, 0.5), g.sub(v, 0.5)
    r = g.math("SQRT", g.add(g.mul(x, x), g.mul(y, y)))
    return r, g.math("ARCTAN2", y, x)


def from_polar(g, r, a):
    return g.add(0.5, g.mul(r, g.cos(a))), g.add(0.5, g.mul(r, g.sin(a)))


def frame_edge(g, u, v, sides=True):
    """Nothing reaches the rim of its frame, where it would bleed into the next one."""
    e = g.mul(g.step(v, 0.0, 0.025), g.step(v, 1.0, 0.975))
    return g.mul(e, g.mul(g.step(u, 0.0, 0.025), g.step(u, 1.0, 0.975))) if sides else e


# ------------------------------------------------------------------ the effects

def fire_plume(fx):
    def build(g, p, u, v):
        high = g.step(v, 0.08, 0.85)
        reach = g.add(0.015, g.mul(high, 0.085))
        dx = rising_noise(g, p, u, v, 5.0, 2.0, 1.0, 1.3)
        dy = rising_noise(g, p, u, v, 7.0, 3.0, 2.0, 9.7)
        fine = rising_noise(g, p, u, v, 14.0, 3.0, 2.0, 4.2)
        sway = g.mul(g.sin(g.add(g.mul(p, TAU), g.mul(v, 5.0))), g.mul(high, 0.022))
        x = g.add(g.add(u, sway), g.mul(g.add(dx, g.mul(fine, 0.5)), g.mul(reach, 2.0)))
        y = g.add(v, g.mul(dy, g.mul(reach, 1.7)))
        colour, alpha = g.image(fx.picture, x, y)
        # tongues tear loose towards the top, and the heart breathes
        tear = rising_noise(g, p, u, v, 8.0, 2.0, 1.0, 21.0)
        alpha = g.mul(alpha, g.sub(1.0, g.mul(g.step(v, 0.4, 0.95), g.step(tear, -0.02, 0.12))))
        beat = g.add(1.08, g.mul(rising_noise(g, p, u, v, 6.0, 2.0, 2.0, 33.0), g.sub(1.0, high)))
        return g.tint(colour, beat), g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)


def fire_embers(fx):
    def build(g, p, u, v):
        colour, alpha = None, None
        for k in range(3):
            age = g.math("FRACT", g.add(p, k / 3.0))
            side = g.add(u, g.mul(swirl_noise(g, p, u, v, 5.0, 0.5, 3.0 * k), 0.08))
            if k == 1:
                side = g.sub(1.0, side)
            c, a = g.image(fx.picture, side, g.sub(v, g.mul(g.sub(age, 0.5), 0.42)))
            a = g.mul(a, g.mul(g.step(age, 0.0, 0.3), g.step(age, 1.0, 0.65)))
            c = g.tint(c, a)
            colour = c if colour is None else g.plus(colour, c)
            alpha = a if alpha is None else g.hi(alpha, a)
        colour = g.tint(colour, g.math("DIVIDE", 1.15, g.hi(alpha, 0.001)))
        return colour, g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)


def fire_burst(fx):
    def build(g, p, u, v):
        left = g.sub(1.0, p)
        size = g.add(0.28, g.mul(g.sub(1.0, g.math("POWER", left, 3.0)), 0.8))
        n1 = g.noise(g.vec(g.mul(u, 6.0), g.mul(v, 6.0), g.mul(p, 1.6)), 0.0, 1.0, 3.0)
        n2 = g.noise(g.vec(g.mul(u, 6.0), g.mul(v, 6.0), g.mul(p, 1.6)), 5.0, 1.0, 3.0)
        reach = g.add(0.02, g.mul(p, 0.16))
        x = g.add(0.5, g.add(g.math("DIVIDE", g.sub(u, 0.5), size), g.mul(n1, reach)))
        y = g.add(g.sub(0.5, g.mul(p, 0.03)), g.add(g.math("DIVIDE", g.sub(v, 0.5), size), g.mul(n2, reach)))
        colour, alpha = g.image(fx.picture, x, y)
        # the painted glow fills its square: shrunk down, the corners would show
        alpha = g.mul(alpha, g.step(g.math("SQRT", g.add(g.math("POWER", g.sub(x, 0.5), 2.0), g.math("POWER", g.sub(y, 0.5), 2.0))), 0.47, 0.2))
        # it burns through from the middle and breaks into scraps
        r, _ = polar(g, u, v)
        holes = g.add(g.noise(g.vec(g.mul(u, 9.0), g.mul(v, 9.0), g.mul(p, 2.0)), 2.0, 1.0, 2.0), g.mul(r, 0.55))
        eaten = g.sub(g.mul(g.step(p, 0.3, 1.0), 0.62), 0.14)
        alpha = g.mul(alpha, g.step(holes, g.sub(eaten, 0.09), g.add(eaten, 0.09)))
        flash = g.mul(g.step(p, 0.3, 0.0), g.step(r, 0.42, 0.0))
        colour = g.plus(g.tint(colour, g.add(1.0, g.mul(g.step(p, 0.4, 0.0), 0.5))), g.tint(g.vec(1.0, 0.85, 0.5), flash))
        alpha = g.hi(alpha, g.mul(flash, 0.9))
        return colour, g.mul(g.mul(alpha, g.step(p, 1.08, 0.8)), frame_edge(g, u, v))
    fx.sheet(build)


def fire_orb(fx):
    def build(g, p, u, v):
        r, a = polar(g, u, v)
        x, y = g.sub(u, 0.5), g.sub(v, 0.5)
        turn = g.add(a, g.mul(swirl_noise(g, p, u, v, 4.0, 0.8, 2.0), 0.9))
        pull = g.add(g.mul(r, 0.72), g.mul(swirl_noise(g, p, u, v, 7.0, 0.9, 11.0, 3.0), 0.09))
        sx, sy = from_polar(g, pull, turn)
        colour, alpha = g.image(fx.picture, sx, sy)
        # flames lick outwards past the body of the ball
        lick = g.noise(g.vec(g.mul(g.cos(a), 2.2), g.mul(g.sin(a), 2.2), g.sub(g.mul(r, 5.0), g.mul(g.sin(g.mul(p, TAU)), 0.9))),
                       g.mul(g.cos(g.mul(p, TAU)), 0.9), 1.0, 3.0)
        rim = g.add(0.36, g.mul(lick, 0.5))
        alpha = g.mul(alpha, g.step(r, g.add(rim, 0.05), g.sub(rim, 0.05)))
        core = g.mul(g.step(r, 0.24, 0.02), g.add(0.75, g.mul(g.sin(g.mul(p, TAU * 2)), 0.12)))
        colour = g.plus(g.tint(colour, 1.1), g.tint(g.vec(1.0, 0.8, 0.42), core))
        return colour, g.mul(g.hi(alpha, core), frame_edge(g, u, v))
    fx.sheet(build)


def sweep(g, p, s):
    """A stroke that is drawn from s = 0 to s = 1 and then runs out behind."""
    head = g.sub(g.mul(g.step(p, -0.3, 0.55), 1.4), 0.1)
    tail = g.sub(g.mul(g.step(p, 0.22, 1.05), 1.4), 0.25)
    return g.mul(g.step(s, g.add(head, 0.04), g.sub(head, 0.1)), g.step(s, tail, g.add(tail, 0.28)))


def fire_slash(fx):
    def build(g, p, u, v):
        # the crescent runs round a point above and left of it
        round_ = g.math("ARCTAN2", g.sub(v, 0.72), g.sub(u, 0.38))
        s = g.math("FRACT", g.add(g.math("DIVIDE", round_, TAU), -0.47))
        s = g.math("DIVIDE", s, 0.8)
        n1 = g.noise(g.vec(g.mul(u, 8.0), g.mul(v, 8.0), g.mul(p, 2.5)), 0.0, 1.0, 3.0)
        n2 = g.noise(g.vec(g.mul(u, 8.0), g.mul(v, 8.0), g.mul(p, 2.5)), 6.0, 1.0, 3.0)
        reach = g.add(0.03, g.mul(p, 0.09))
        colour, alpha = g.image(fx.picture, g.add(u, g.mul(n1, reach)), g.add(v, g.mul(n2, reach)))
        hot = g.mul(g.step(g.math("ABSOLUTE", g.sub(s, g.sub(g.mul(p, 1.9), 0.05))), 0.2, 0.0), 0.7)
        alpha = g.mul(alpha, sweep(g, p, s))
        return g.tint(colour, g.add(1.0, hot)), g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)


def wind_slash(fx):
    def build(g, p, u, v):
        s = g.add(g.mul(u, 0.72), g.mul(v, 0.34))
        n1 = g.noise(g.vec(g.mul(u, 5.0), g.mul(v, 9.0), g.mul(p, 2.0)), 0.0, 1.0, 2.0)
        reach = g.add(0.02, g.mul(p, 0.08))
        colour, alpha = g.image(fx.picture, g.add(u, g.mul(n1, reach)), g.add(v, g.mul(n1, reach)))
        shine = g.mul(g.step(g.math("ABSOLUTE", g.sub(s, g.mul(p, 1.6))), 0.22, 0.0), 0.45)
        return g.tint(colour, g.add(1.0, shine)), g.mul(g.mul(alpha, sweep(g, p, s)), frame_edge(g, u, v))
    fx.sheet(build)


def lightning_bolt(fx):
    def build(g, p, u, v):
        seed = tick(g, p)
        kink = jagged(g, u, v, 11.0, seed)
        fork = jagged(g, u, v, 5.0, g.add(seed, 50.0))
        # the foot and the cloud end stay put, the middle jumps
        middle = g.mul(g.step(v, 0.1, 0.35), g.step(v, 1.0, 0.75))
        x = g.add(u, g.mul(g.add(g.mul(kink, 0.07), g.mul(fork, 0.08)), middle))
        colour, alpha = g.image(fx.picture, x, v)
        front = g.sub(0.72, g.mul(g.step(p, 0.0, 0.2), 0.8))
        alpha = g.mul(alpha, g.step(v, g.sub(front, 0.04), g.add(front, 0.04)))
        bright = g.add(0.95, g.mul(jagged(g, 0.0, 0.0, 1.0, g.add(seed, 9.0), 0.0), 0.9))
        flash = g.mul(g.step(g.math("ABSOLUTE", g.sub(p, 0.24)), 0.14, 0.0), 0.8)
        gone = g.sub(g.mul(g.step(p, 0.55, 1.1), 0.7), 0.38)
        alpha = g.mul(alpha, g.step(g.noise(g.vec(g.mul(u, 14.0), g.mul(v, 14.0), 0.0), seed, 1.0, 2.0), g.sub(gone, 0.05), g.add(gone, 0.05)))
        impact = g.mul(g.step(g.math("ABSOLUTE", g.sub(p, 0.28)), 0.2, 0.0),
                       g.step(g.math("SQRT", g.add(g.math("POWER", g.sub(u, 0.5), 2.0), g.math("POWER", g.mul(g.sub(v, 0.07), 2.5), 2.0))), 0.3, 0.0))
        colour = g.plus(g.tint(colour, g.add(bright, flash)), g.tint(g.vec(0.7, 0.9, 1.0), impact))
        return colour, g.mul(g.hi(alpha, impact), frame_edge(g, u, v))
    fx.sheet(build)


def lightning_arc(fx):
    def build(g, p, u, v):
        seed = tick(g, p)
        # wound on a circle, so the ends meet when the arc is laid end to end
        cx, cy = g.cos(g.mul(u, TAU)), g.sin(g.mul(u, TAU))
        big = g.noise(g.vec(g.mul(cx, 1.3), g.mul(cy, 1.3), 0.0), seed, 1.0, 3.0, 0.7)
        small = g.noise(g.vec(g.mul(cx, 4.0), g.mul(cy, 4.0), g.mul(v, 3.0)), g.add(seed, 3.0), 1.0, 3.0, 0.7)
        pinch = g.mul(g.step(u, 0.0, 0.08), g.step(u, 1.0, 0.92))
        y = g.add(v, g.mul(g.add(g.mul(big, 0.36), g.mul(small, 0.1)), pinch))
        colour, alpha = g.image(fx.picture, u, y)
        bright = g.add(1.15, g.mul(jagged(g, 0.0, 0.0, 1.0, g.add(seed, 9.0), 0.0), 0.8))
        return g.tint(colour, bright), g.mul(alpha, frame_edge(g, u, v, False))
    fx.sheet(build)


def lightning_ring(fx):
    def build(g, p, u, v):
        seed = tick(g, p)
        r, a = polar(g, u, v)
        cx, cy = g.cos(a), g.sin(a)
        jump = g.noise(g.vec(g.mul(cx, 5.0), g.mul(cy, 5.0), g.mul(r, 7.0)), seed, 1.0, 3.0, 0.7)
        slide = g.noise(g.vec(g.mul(cx, 4.0), g.mul(cy, 4.0), g.mul(r, 6.0)), g.add(seed, 4.0), 1.0, 3.0, 0.7)
        sx, sy = from_polar(g, g.add(r, g.mul(jump, 0.07)), g.add(a, g.mul(slide, 0.22)))
        colour, alpha = g.image(fx.picture, sx, sy)
        # a surge runs round it
        surge = g.math("POWER", g.add(0.5, g.mul(g.cos(g.sub(a, g.mul(p, TAU * 2))), 0.5)), 4.0)
        return g.tint(colour, g.add(0.9, g.mul(surge, 0.8))), g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)


def lightning_orb(fx):
    def build(g, p, u, v):
        seed = tick(g, p)
        r, a = polar(g, u, v)
        outer = g.step(r, 0.12, 0.42)
        jx = jagged(g, u, v, 9.0, seed)
        jy = jagged(g, u, v, 9.0, g.add(seed, 20.0))
        spin = g.add(a, g.mul(g.sin(g.mul(p, TAU)), g.mul(g.step(r, 0.34, 0.05), 0.5)))
        swell = g.add(1.0, g.mul(g.sin(g.mul(p, TAU * 2)), 0.04))
        sx, sy = from_polar(g, g.math("DIVIDE", r, swell), spin)
        reach = g.add(0.02, g.mul(outer, 0.06))
        colour, alpha = g.image(fx.picture, g.add(sx, g.mul(jx, reach)), g.add(sy, g.mul(jy, reach)))
        core = g.mul(g.step(r, 0.14, 0.0), g.add(0.5, g.mul(jagged(g, 0.0, 0.0, 1.0, g.add(seed, 7.0), 0.0), 0.9)))
        colour = g.plus(g.tint(colour, 1.05), g.tint(g.vec(0.7, 0.95, 1.0), core))
        return colour, g.mul(g.hi(alpha, core), frame_edge(g, u, v))
    fx.sheet(build)


def turn_over_frames(fx, o, turns, about=1):
    """Keys the object round its upright axis, a whole number of times a loop, so that the loop closes."""
    for f in range(FRAMES + 1):
        o.rotation_euler[about] = TAU * turns * f / FRAMES
        o.keyframe_insert("rotation_euler", index=about, frame=f + 1)


def tipped(fx, o, angle):
    """Tips what is built upright towards the camera, so that its rings show as ovals."""
    holder = bpy.data.objects.new(o.name + "_tip", None)
    holder.rotation_euler[0] = angle
    fx.scene.collection.objects.link(holder)
    o.parent = holder


def wind_tornado(fx):
    def build(g, p, u, v):
        # the painted funnel, its streaks dragged sideways round it
        half = g.add(0.12, g.mul(v, 0.36))
        across = g.lo(g.hi(g.math("DIVIDE", g.sub(u, 0.5), half), -0.99), 0.99)
        round_ = g.sub(g.math("ARCSINE", across), g.mul(p, TAU))
        drag = g.noise(g.vec(g.mul(g.cos(round_), 1.7), g.mul(g.sin(round_), 1.7), g.mul(v, 11.0)), 0.0, 1.0, 2.0)
        sway = g.mul(g.sin(g.add(g.mul(p, TAU), g.mul(v, 6.0))), 0.022)
        colour, alpha = g.image(fx.picture, g.add(g.add(u, sway), g.mul(drag, 0.09)), g.add(v, g.mul(drag, 0.02)))
        return g.tint(colour, g.add(1.0, g.mul(drag, 0.55))), g.mul(g.mul(alpha, 0.85), frame_edge(g, u, v))
    fx.sheet(build)
    rnd = random.Random(7)
    for i in range(22):
        low = -0.86 + 1.55 * (i / 22.0) + rnd.uniform(-0.05, 0.05)
        rise, start = rnd.uniform(0.04, 0.2), rnd.uniform(0, TAU)
        arc = rnd.uniform(1.6, 3.6)
        wide = rnd.uniform(0.9, 1.2)

        def path(s, low=low, rise=rise, start=start, arc=arc, wide=wide):
            y = low + rise * s
            radius = (0.07 + 0.66 * max(0.0, (y + 0.9) / 1.75) ** 1.5) * wide
            a = start + arc * s
            return radius * math.cos(a), y, radius * math.sin(a)

        shade = rnd.choice([(0.92, 0.98, 1.0), (0.66, 0.84, 0.9), (0.4, 0.62, 0.72)])
        o = fx.ribbon("gust%d" % i, shade, 0.85, path, rnd.uniform(0.012, 0.035))
        turn_over_frames(fx, o, rnd.choice([1, 1, 2]))
        tipped(fx, o, 0.3)


def healing_spiral(fx):
    def build(g, p, u, v):
        wob = swirl_noise(g, p, u, v, 4.0, 0.7, 5.0)
        colour, alpha = g.image(fx.picture, g.add(u, g.mul(wob, 0.05)), g.sub(v, g.mul(wob, 0.02)))
        # light climbs the coil, and motes twinkle
        band = g.math("POWER", g.add(0.5, g.mul(g.cos(g.mul(g.sub(g.mul(v, 2.0), p), TAU)), 0.5)), 5.0)
        glint = g.step(swirl_noise(g, p, u, v, 22.0, 3.0, 40.0, 0.0), 0.17, 0.27)
        colour = g.tint(colour, g.add(g.add(0.92, g.mul(band, 0.65)), g.mul(glint, 0.9)))
        return colour, g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)
    for i in range(3):
        def path(s, i=i):
            a = TAU * (s * 1.4 + i / 3.0)
            radius = 0.55 - 0.3 * s
            return radius * math.cos(a), -0.7 + 1.35 * s, radius * math.sin(a)

        o = fx.ribbon("coil%d" % i, (1.0, 0.93, 0.62) if i != 1 else (0.66, 1.0, 0.62), 0.8, path, 0.022)
        turn_over_frames(fx, o, 1)
        tipped(fx, o, 0.36)


def wind_ribbon(fx):
    def build(g, p, u, v):
        a = g.mul(g.sub(u, p), TAU)
        wave = g.add(g.mul(g.sin(a), 0.05), g.mul(g.sin(g.mul(a, 2.0)), 0.022))
        fine = g.noise(g.vec(g.mul(g.cos(a), 1.5), g.mul(g.sin(a), 1.5), g.mul(v, 6.0)), 0.0, 1.0, 2.0)
        colour, alpha = g.image(fx.picture, g.add(u, g.mul(fine, 0.03)), g.add(g.add(v, wave), g.mul(fine, 0.07)))
        shine = g.math("POWER", g.add(0.5, g.mul(g.cos(g.mul(g.sub(g.mul(u, 2.0), g.mul(p, 2.0)), TAU)), 0.5)), 4.0)
        return g.tint(colour, g.add(0.92, g.mul(shine, 0.55))), g.mul(alpha, frame_edge(g, u, v, False))
    fx.sheet(build)


def wind_ring(fx):
    def build(g, p, u, v):
        r, a = polar(g, u, v)
        colour, alpha = None, None
        # two turns of the same picture, each fading out as the next begins, so the whirl never snaps back
        for k in range(2):
            age = g.math("FRACT", g.add(p, k * 0.5))
            back = g.mul(g.sub(age, 0.5), g.add(1.5, g.mul(g.sub(0.5, r), 2.5)))
            drag = swirl_noise(g, p, u, v, 6.0, 0.5, 8.0)
            sx, sy = from_polar(g, g.add(r, g.mul(drag, 0.04)), g.add(a, back))
            c, al = g.image(fx.picture, sx, sy)
            weight = g.sub(1.0, g.math("ABSOLUTE", g.sub(g.mul(age, 2.0), 1.0)))
            al = g.mul(al, weight)
            c = g.tint(c, al)
            colour = c if colour is None else g.plus(colour, c)
            alpha = al if alpha is None else g.add(alpha, al)
        return g.tint(colour, g.math("DIVIDE", 1.08, g.hi(alpha, 0.001))), g.mul(g.lo(g.mul(alpha, 1.2), 1.0), frame_edge(g, u, v))
    fx.sheet(build)


def arcane_circle(fx):
    def build(g, p, u, v):
        r, a = polar(g, u, v)
        # the star turns one way and the ring of signs the other, each by a step of its own symmetry
        inner = g.step(r, 0.285, 0.275)
        outer = g.step(r, 0.375, 0.385)
        middle = g.sub(g.sub(1.0, inner), outer)
        turn = g.add(g.mul(inner, g.mul(p, TAU / 8.0)), g.add(g.mul(middle, g.mul(p, -TAU / 8.0)), g.mul(outer, g.mul(p, TAU / 4.0))))
        sx, sy = from_polar(g, r, g.add(a, turn))
        colour, alpha = g.image(fx.picture, sx, sy)
        wave = g.math("POWER", g.add(0.5, g.mul(g.cos(g.mul(g.sub(g.mul(r, 3.0), p), TAU)), 0.5)), 6.0)
        spark = g.math("POWER", g.add(0.5, g.mul(g.cos(g.sub(a, g.mul(p, TAU))), 0.5)), 12.0)
        colour = g.tint(colour, g.add(g.add(0.9, g.mul(wave, 0.7)), g.mul(spark, 0.6)))
        return colour, g.mul(alpha, frame_edge(g, u, v))
    fx.sheet(build)


def void_burst(fx):
    def build(g, p, u, v):
        r, a = polar(g, u, v)
        colour, alpha = None, None
        # the arms are drawn inwards: two copies, one taking over from the other
        for k in range(2):
            age = g.math("FRACT", g.add(p, k * 0.5))
            twist = g.mul(g.sub(age, 0.5), g.add(0.55, g.mul(g.sub(0.5, r), 2.2)))
            size = g.add(1.12, g.mul(age, -0.24))
            warp = swirl_noise(g, p, u, v, 7.0, 0.8, 3.0)
            sx, sy = from_polar(g, g.add(g.math("DIVIDE", r, size), g.mul(warp, 0.05)), g.add(a, twist))
            c, al = g.image(fx.picture, sx, sy)
            weight = g.sub(1.0, g.math("ABSOLUTE", g.sub(g.mul(age, 2.0), 1.0)))
            al = g.mul(al, weight)
            c = g.tint(c, al)
            colour = c if colour is None else g.plus(colour, c)
            alpha = al if alpha is None else g.add(alpha, al)
        colour = g.tint(colour, g.math("DIVIDE", 1.0, g.hi(alpha, 0.001)))
        core = g.mul(g.step(r, 0.13, 0.0), g.add(0.65, g.mul(g.sin(g.mul(p, TAU * 2)), 0.35)))
        colour = g.plus(colour, g.tint(g.vec(0.95, 0.55, 1.0), core))
        return colour, g.mul(g.hi(g.lo(g.mul(alpha, 1.2), 1.0), core), frame_edge(g, u, v))
    fx.sheet(build)


def ice_shatter(fx):
    """The crystal is cut into shards that shoot out from the middle, stand, and then tumble apart in three dimensions."""
    m, g, p = fx.material("shard")
    u, v, _ = g.parts(g.node("ShaderNodeTexCoord").outputs["UV"])
    colour, alpha = g.image(fx.picture, u, v)
    glint = g.mul(g.step(g.math("ABSOLUTE", g.sub(g.add(u, v), g.mul(g.sub(p, 0.2), 4.5))), 0.16, 0.0), 0.8)
    colour = g.plus(g.tint(colour, g.add(1.0, g.mul(g.step(p, 0.25, 0.0), 0.7))), g.tint(g.vec(0.8, 0.95, 1.0), glint))
    # by where a shard is, not by what part of the picture it carries
    wx, wy, _ = g.parts(g.node("ShaderNodeNewGeometry").outputs["Position"])
    inside = g.step(g.math("SQRT", g.add(g.mul(wx, wx), g.mul(wy, wy))), 0.99, 0.82)
    g.emit(colour, g.mul(alpha, g.mul(g.mul(g.step(p, 1.08, 0.72), inside), frame_edge(g, u, v))))
    rnd = random.Random(11)
    wedges = 16
    cuts = [TAU * (i + rnd.uniform(-0.3, 0.3)) / wedges for i in range(wedges)]
    waist = [rnd.uniform(0.17, 0.3) for _ in range(wedges)]
    for i in range(wedges):
        a0, a1 = cuts[i], cuts[(i + 1) % wedges] + (TAU if i == wedges - 1 else 0.0)
        for ring, (near, far) in enumerate(((0.0, waist[i]), (waist[i], 0.75))):
            corners = [(near * math.cos(a0), near * math.sin(a0)), (far * math.cos(a0), far * math.sin(a0)),
                       (far * math.cos((a0 + a1) / 2), far * math.sin((a0 + a1) / 2)), (far * math.cos(a1), far * math.sin(a1)),
                       (near * math.cos(a1), near * math.sin(a1))]
            if near == 0.0:
                corners = corners[:4]
            mid = (sum(c[0] for c in corners) / len(corners), sum(c[1] for c in corners) / len(corners))
            points = [((x - mid[0]) * 2, (y - mid[1]) * 2, 0.0) for x, y in corners]
            uvs = [(x + 0.5, y + 0.5) for x, y in corners]
            o = fx.mesh("shard%d_%d" % (i, ring), points, uvs, [tuple(range(len(corners)))], m)
            fly = rnd.uniform(0.25, 0.6) * (0.7 if ring == 0 else 1.0)
            tumble = [rnd.uniform(-2.2, 2.2), rnd.uniform(-2.2, 2.2), rnd.uniform(-0.8, 0.8)]
            late = rnd.uniform(0.0, 0.08)
            for f in range(FRAMES):
                t = f / (FRAMES - 1)
                grow = min(1.0, max(0.0, (t - late) / 0.2))
                grow = 1.0 + 2.2 * (grow - 1.0) ** 3 + 1.2 * (grow - 1.0) ** 2
                grow = 0.15 + 0.85 * grow
                apart = max(0.0, (t - 0.55 - late) / 0.45)
                push = 1.0 + apart ** 1.4 * fly
                o.location = (mid[0] * 2 * grow * push, mid[1] * 2 * grow * push - 0.25 * apart * apart, 0.001 * (i * 2 + ring))
                o.scale = (grow * (1.0 - 0.35 * apart),) * 3
                o.rotation_euler = [k * apart for k in tumble]
                for what in ("location", "scale", "rotation_euler"):
                    o.keyframe_insert(what, frame=f + 1)


# name: how it is built, and whether it happens once (over the life of a card) or goes round
EFFECTS = {
    "fire_plume": (fire_plume, False), "fire_slash": (fire_slash, True), "fire_burst": (fire_burst, True),
    "fire_embers": (fire_embers, False), "fire_orb": (fire_orb, False), "lightning_bolt": (lightning_bolt, True),
    "lightning_arc": (lightning_arc, False), "lightning_ring": (lightning_ring, False), "lightning_orb": (lightning_orb, False),
    "wind_tornado": (wind_tornado, False), "wind_slash": (wind_slash, True), "wind_ribbon": (wind_ribbon, False),
    "wind_ring": (wind_ring, False), "ice_shatter": (ice_shatter, True), "healing_spiral": (healing_spiral, False),
    "arcane_circle": (arcane_circle, False), "void_burst": (void_burst, False),
}


# ------------------------------------------------------------------ what flying spells trail behind them

def wrapping_noise(rng, along, across, over=2.0):
    """Noise that repeats without a seam along its length, across and from the last frame to the first; about so many blobs each way."""
    t = np.fft.fftfreq(FRAMES) * FRAMES
    k = np.fft.fftfreq(SIZE) * SIZE
    far = (k[None, None, :] / along) ** 2 + (k[None, :, None] / across) ** 2 + (t[:, None, None] / over) ** 2
    out = np.real(np.fft.ifftn(np.fft.fftn(rng.standard_normal((FRAMES, SIZE, SIZE))) * np.exp(-far)))
    return (out - out.mean()) / out.std()


def trail(kind):
    """A length of trail, seen from the side: it joins up with itself end to end, its flow goes round in 16 frames, and only its shape
    is in it (white, the game gives it its colour)."""
    rng = np.random.default_rng({"smoke": 11, "wisp": 23, "flame": 37}[kind])
    wx, wy = wrapping_noise(rng, 1.6, 2.5), wrapping_noise(rng, 2.0, 3.0)
    streaks = wrapping_noise(rng, 1.4, 11.0)
    billows = wrapping_noise(rng, 4.0, 5.0)
    threads = wrapping_noise(rng, 1.3, 6.0)
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    atlas = np.zeros((SIZE * ACROSS, SIZE * ACROSS, 4), np.float32)
    atlas[..., :3] = 1.0
    for f in range(FRAMES):
        # bent by the slower noise, and streaming towards the tail
        u = (x + wx[f] * SIZE * 0.045 + f * SIZE / FRAMES).astype(int) % SIZE
        v = (y + wy[f] * SIZE * 0.035).astype(int) % SIZE
        s, b, t = streaks[f][v, u], billows[f][v, u], threads[f][v, u]
        high = (y + 0.5) / SIZE * 2 - 1
        ragged = high + np.clip(wy[f] * 0.07, -0.14, 0.14)
        body = np.clip(1 - (ragged / 0.84) ** 2, 0, 1)
        # nothing touches the upper or lower edge of its frame
        body *= np.clip((1 - np.abs(high)) * 12, 0, 1)
        if kind == "smoke":
            a = body ** 1.5 * np.clip(0.58 + 0.2 * b + 0.13 * s, 0, 1)
        elif kind == "flame":
            a = body ** 1.2 * np.clip(0.5 + 0.28 * s + 0.2 * b, 0, 1) ** 2.4 * 1.5
        else:
            ridge = np.clip(1 - np.abs(t) * 1.15, 0, 1) ** 2
            a = body * np.clip(ridge * (0.95 + 0.3 * s) + 0.14 * np.clip(b, 0, 2), 0, 1)
        row, col = ACROSS - 1 - f // ACROSS, f % ACROSS
        atlas[row * SIZE:(row + 1) * SIZE, col * SIZE:(col + 1) * SIZE, 3] = np.clip(a, 0, 1)
    write_sheet("trail_" + kind, atlas)


TRAILS = ("trail_smoke", "trail_wisp", "trail_flame")


def run():
    os.makedirs(OUT, exist_ok=True)
    done = []
    shown = bpy.context.window.scene if bpy.context.window else None
    for name, (build, once) in EFFECTS.items():
        if ONLY and name not in ONLY:
            continue
        fx = Effect(name, once)
        build(fx)
        fx.render()
        done.append(name)
    for name in TRAILS:
        if not ONLY or name in ONLY:
            trail(name[len("trail_"):])
            done.append(name)
    if shown:
        bpy.context.window.scene = shown
    # only the effect scenes go into the file, with their pictures by relative path: nothing else that is open in this Blender
    scenes = {s for s in bpy.data.scenes if s.name.startswith("fx_")}
    if len(scenes) < len(EFFECTS):
        # a run over a few effects in a fresh Blender would leave the others out of the file
        return done
    for scene in scenes:
        # the file keeps the whole text field: overwrite the temporary folder's path, not just its start
        scene.render.filepath = "x" * 1000
        scene.render.filepath = "//"
    bpy.data.libraries.write(os.path.join(STILLS, "grimoire_fx.blend"), scenes, path_remap="RELATIVE", compress=True)
    return done


DONE = run()
