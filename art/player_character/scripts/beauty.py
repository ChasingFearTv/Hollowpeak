"""Pictures of the mannequins in the light of the game: the same two cel steps, sky and ground light and the thin ink line as res/shaders/light.frag.
   blender -b hollowpeak_mannequins.blend --python scripts/beauty.py -- <folder> <shot> [shot ...]
A shot is who:view or who:view:relaxed (the stance of sheet 1 in place of the T-pose), e.g. male:front, female:face, both:front:relaxed.
male:front:wire shows the edges of the lighter mesh (LOD1) without hair and bands, male:look_down what the player sees of the own body, with the head hidden."""
import bpy, sys, os, math
import numpy as np
from mathutils import Vector, Matrix
A = sys.argv[sys.argv.index('--') + 1:]; OUT = A[0]; sc = bpy.context.scene
# view: where the camera stands (direction), what it looks at, height and width of the picture in metres
V = dict(front=((0, -1, 0), (0, 0, .88), 1.92, 1.6), three_quarter=((.72, -1, .10), (0, 0, .88), 1.92, 1.6), side=((1, 0, 0), (0, 0, .88), 1.92, 1.2), back=((0, 1, 0), (0, 0, .88), 1.92, 1.6), back_quarter=((-.72, 1, .12), (0, 0, .88), 1.92, 1.6),
         face=((.42, -1, .03), (0, -.02, 1.575), .36, .36), face_front=((0, -1, 0), (0, -.02, 1.575), .36, .36), face_side=((1, -.02, 0), (0, 0, 1.575), .36, .36), face_back=((-.5, 1, .1), (0, 0, 1.575), .36, .36),
         torso=((.35, -1, .08), (0, 0, 1.13), .78, .9), armpit=((.25, -1, -.12), (.20, 0, 1.28), .42, .5), armpit_back=((.35, 1, -.1), (.20, 0, 1.28), .42, .5), hand=((.25, -.55, 1), (.60, 0, 1.32), .26, .34), palm=((.2, -.5, -1), (.60, 0, 1.32), .26, .34), hand_relaxed=((.5, -1, .1), (.325, -.02, .74), .26, .30), foot=((.8, -1, .7), (.12, -.05, .10), .40, .42), belt=((.15, -1, .1), (0, 0, .935), .28, .42), look_down=None, legs=((.5, -1, .1), (0, 0, .42), .95, .8))
LINE = dict(SUN=(1.0, .955, .88), SKY=(.37, .40, .45), GROUND=(.29, .265, .25)); SUN = .70
def aim(c, at, d, far=6): d = Vector(d).normalized(); c.location = Vector(at) + d * far; c.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
def celled(m):
    """Swaps the surface for the sum the game makes: colour x (sun in two steps + light of sky and ground x occlusion)."""
    t = m.node_tree; L = t.links; b = next((x for x in t.nodes if x.type == 'BSDF_PRINCIPLED'), None); out = next(x for x in t.nodes if x.type == 'OUTPUT_MATERIAL')
    if not b: return
    N = lambda k, **a: (lambda n: [setattr(n, x, y) for x, y in a.items()] and n or n)(t.nodes.new('ShaderNode' + k)); M = lambda op, a, c: (lambda n: [L.new(z, n.inputs[i]) if hasattr(z, 'links') else setattr(n.inputs[i], 'default_value', z) for i, z in enumerate((a, c))] and n.outputs[0])(N('Math', operation=op))
    def step(x, a, c): n = N('MapRange', interpolation_type='SMOOTHSTEP'); L.new(x, n.inputs[0]); n.inputs[1].default_value = a; n.inputs[2].default_value = c; return n.outputs[0]
    def vec(op, a, c):
        n = N('VectorMath', operation=op)
        for i, z in enumerate((a, c)):
            if hasattr(z, 'links'): L.new(z, n.inputs[i])
            elif op == 'SCALE' and i == 1: n.inputs['Scale'].default_value = z
            else: n.inputs[i].default_value = z
        return n.outputs[0]
    d = N('BsdfDiffuse'); d.inputs[0].default_value = (1, 1, 1, 1); nl = b.inputs['Normal'].links
    if nl: L.new(nl[0].from_socket, d.inputs['Normal'])
    s = N('ShaderToRGB'); L.new(d.outputs[0], s.inputs[0]); q = N('SeparateColor'); L.new(s.outputs[0], q.inputs[0]); x = M('DIVIDE', q.outputs[0], 1.0); skin = any(k in m.name for k in ('Skin', 'Lips', 'Eye')); f = M('ADD', M('MULTIPLY', step(x, .02, .34 if skin else .12), .84 if skin else .8), M('MULTIPLY', step(x, .34 if skin else .42, .75 if skin else .55), .16 if skin else .2))
    g = N('NewGeometry'); z = N('SeparateXYZ'); L.new(nl[0].from_socket if nl else g.outputs['Normal'], z.inputs[0]); mx = N('Mix', data_type='RGBA'); L.new(step(z.outputs[2], -1, .8), mx.inputs[0]); mx.inputs[6].default_value = (*LINE['GROUND'], 1); mx.inputs[7].default_value = (*LINE['SKY'], 1)
    sun = vec('SCALE', Vector(LINE['SUN']) * SUN, 1.0); L.new(f, sun.node.inputs['Scale']); light = vec('ADD', sun, mx.outputs[2]); cl = b.inputs['Base Color'].links; col = cl[0].from_socket if cl else tuple(b.inputs['Base Color'].default_value)[:3]; c = vec('MULTIPLY', light, col)
    if b.inputs['Metallic'].default_value > .5 or 'Leather' in m.name or 'Eye' in m.name or 'Hair' in m.name:
        gl = N('BsdfGlossy'); gl.inputs['Roughness'].default_value = .30 if 'Metal' in m.name else .5; gs = N('ShaderToRGB'); L.new(gl.outputs[0], gs.inputs[0]); c = vec('ADD', c, vec('SCALE', vec('MULTIPLY', gs.outputs[0], (1, .95, .85)), .45 if 'Metal' in m.name else .035))
    e = N('Emission'); L.new(c, e.inputs[0]); L.new(e.outputs[0], out.inputs['Surface'])
def stage():
    sc.render.engine = 'BLENDER_EEVEE'; sc.eevee.taa_render_samples = 24; sc.eevee.use_shadows = True; sc.view_settings.view_transform = 'Standard'; sc.render.film_transparent = True; sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'; w = bpy.data.worlds.new('sky'); sc.world = w
    if not w.node_tree: w.use_nodes = True
    next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND').inputs[1].default_value = 0; l = bpy.data.lights.new('sun', 'SUN'); l.energy = math.pi; l.angle = math.radians(1.2); o = bpy.data.objects.new('sun', l); sc.collection.objects.link(o)
    for m in bpy.data.materials: m.name.startswith('HP_') and celled(m)
    return o
def ink(path, px=1.6):
    """The line around the figure, and the plain backdrop of the sheets."""
    im = bpy.data.images.load(path); w, h = im.size; a = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(a); a = a.reshape(h, w, 4); al = a[..., 3]; r = int(px + 1); grown = al.copy(); thin = al.copy()
    edge = np.pad(al, r, mode='edge')
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            k = np.clip(px + .5 - math.hypot(dx, dy), 0, 1)
            if k > 0: s = edge[r - dy:r - dy + h, r - dx:r - dx + w]; grown = np.maximum(grown, s * k); thin = np.minimum(thin, 1 - (1 - s) * k * .8)
    back = np.array([.855, .875, .89]) + (np.linspace(-.02, .02, h)[:, None, None]); line = np.array([.17, .11, .09]); k = (1 - thin)[..., None] * (al > .01)[..., None]; rgb = np.where(al[..., None] > 1e-3, a[..., :3], line); rgb = rgb * (1 - k) + line * k; o = back * (1 - grown[..., None]) + line * grown[..., None]; o = o * (1 - al[..., None]) + rgb * al[..., None]
    a[..., :3] = o; a[..., 3] = 1; im.pixels.foreach_set(a.ravel()); im.filepath_raw = path; im.file_format = 'PNG'; im.save(); bpy.data.images.remove(im)
def show(who, pose, wire):
    gap = .0
    for c in sc.collection.children:
        on = c.name.startswith('Mannequin') and (who == 'both' or c.name.endswith(who.capitalize())); c.hide_render = not on
        for o in c.objects:
            if o.type != 'MESH': continue
            o.location.x = 0 if who != 'both' else (-1 if 'Male' in o.name or 'male' == o.get('hollowpeak_variant') else 1) * (.43 if pose else .78)
            if o.data.shape_keys: o.data.shape_keys.key_blocks['Relaxed_Stance'].value = pose
def wire(who):
    """The plain body of LOD1 with its edges drawn on."""
    for c in list(sc.collection.children):
        if not c.name.startswith('LOD1'): c.hide_render = True; continue
        c.hide_render = not c.name.endswith(who.capitalize()); bpy.context.view_layer.layer_collection.children[c.name].exclude = False
        if c.hide_render: continue
        o = c.objects[0]; m = bpy.data.materials.get('wire') or bpy.data.materials.new('wire')
        if not m.node_tree: m.use_nodes = True
        t = m.node_tree; e = t.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (.02, .05, .12, 1); t.links.new(e.outputs[0], next(n for n in t.nodes if n.type == 'OUTPUT_MATERIAL').inputs[0]); d = o.copy(); d.data = o.data.copy(); d.shape_key_clear(); d.data.materials.clear(); d.data.materials.append(m); c.objects.link(d); z = d.modifiers.new('w', 'WIREFRAME'); z.thickness = .0009; z.use_even_offset = False; z.offset = 1
def own_body(who):
    """First person: the faces of the head and neck materials and everything worn on the head are gone, the camera stands where the eyes are."""
    import bmesh
    for o in bpy.data.collections['Mannequin_' + who.capitalize()].objects:
        if o.name.startswith(('Hair', 'Eyes', 'Brows')): o.hide_render = True
        if o.name.startswith('Body'):
            head = {i for i, s in enumerate(o.material_slots) if any(k in s.name for k in ('Skin_Head', 'Skin_Neck', 'Lips', 'Mouth'))}; m = o.data = o.data.copy(); b = bmesh.new(); b.from_mesh(m); bmesh.ops.delete(b, geom=[f for f in b.faces if f.material_index in head], context='FACES'); b.to_mesh(m); b.free()
def main():
    sun = stage(); cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = 'ORTHO'
    for shot in A[1:]:
        who, view, *rest = shot.split(':'); pose = float('relaxed' in rest); show(who, pose, False)
        if view == 'look_down':
            own_body(who); cam.data.type = 'PERSP'; cam.data.sensor_fit = 'HORIZONTAL'; cam.data.angle = math.radians(80); cam.data.clip_start = .03; cam.location = (0, -.15, 1.60); cam.rotation_euler = (math.radians(24), 0, 0); aim(sun, (0, 0, 1), (-.5, -.55, 1)); sc.render.resolution_x, sc.render.resolution_y = 1600, 900; sc.render.filepath = os.path.join(OUT, '_'.join([who, view] + rest) + '.png'); bpy.ops.render.render(write_still=True); ink(sc.render.filepath, 2.0); break
        if 'wire' in rest: wire(who)
        d, at, h, w = V[view]
        if who == 'both': w = 1.9 if pose else 3.2
        elif view in ('front', 'back', 'three_quarter', 'back_quarter', 'side') and pose: w = 1.0
        k = min(1400 / h, 2000 / w); sc.render.resolution_x, sc.render.resolution_y = int(w * k), int(h * k); cam.data.sensor_fit = 'VERTICAL'; cam.data.ortho_scale = h; aim(cam, at, d); turn = Matrix.Rotation(math.atan2(d[0], -d[1]), 3, 'Z'); aim(sun, (0, 0, 1), turn @ Vector((-.62, -1, .85)))
        sc.render.filepath = os.path.join(OUT, '_'.join([who, view] + rest) + '.png'); bpy.ops.render.render(write_still=True); ink(sc.render.filepath, 2.0 if h > 1 else 2.6)
if __name__ == '__main__': main()
