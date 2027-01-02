"""Pictures of the player character in the light of the game: the same two cel steps, sky and ground light and the thin ink line as res/shaders/light.frag.
   blender -b player_character.blend --python scripts/beauty.py -- <folder> <shot> [shot ...]
A shot is who:view[:clip@picture][:wire][:masks], e.g. male:front (T-pose), female:face, both:front:Idle_Relaxed@0, male:pose:Run_Stride@3.
who sets Body_Female: male 0, female 1, half 0.5; both puts 0 and 1 side by side. wire shows the edges of the lighter mesh (LOD1), masks the regions that can be hidden,
eyes the first person (head region hidden, camera at Camera_1P), look_down the same looking down, sheet_down the framing of sheet 5 (seen from in front). SIZE=0.5 makes smaller, quicker pictures."""
import bpy, sys, os, math
import numpy as np
from mathutils import Vector, Matrix
A = sys.argv[sys.argv.index('--') + 1:]; OUT = A[0]; sc = bpy.context.scene
# view: where the camera stands (direction), what it looks at, height and width of the picture in metres
V = dict(front=((0, -1, 0), (0, 0, .88), 1.92, 1.86), three_quarter=((.72, -1, .10), (0, 0, .88), 1.92, 1.86), side=((1, 0, 0), (0, 0, .88), 1.92, 1.2), back=((0, 1, 0), (0, 0, .88), 1.92, 1.86), back_quarter=((-.72, 1, .12), (0, 0, .88), 1.92, 1.86),
         face=((.42, -1, .03), (0, -.02, 1.575), .36, .36), face_front=((0, -1, 0), (0, -.02, 1.575), .36, .36), face_side=((1, -.02, 0), (0, 0, 1.575), .36, .36), face_back=((-.5, 1, .1), (0, 0, 1.575), .36, .36),
         torso=((.35, -1, .08), (0, 0, 1.13), .78, .9), grip=((-.75, -1, .35), (-.27, -.15, 1.03), .30, .36), grip_back=((-1, .5, .2), (-.27, -.15, 1.03), .30, .36), armpit_up=((.25, -1, .1), (.20, -.02, 1.36), .55, .62), elbow=((-.5, -1, .25), (-.1, -.1, 1.16), .6, .7), fists=((0, -1, .05), (0, -.1, 1.22), .42, .62), crouch=((-.7, -1, .25), (0, -.05, .38), .85, .95), crouch_back=((.6, 1, .25), (0, .0, .42), .85, .95), runleg=((1, -.02, .04), (0, .1, .55), .95, .95), armpit=((.25, -1, -.12), (.20, 0, 1.28), .42, .5), armpit_back=((.35, 1, -.1), (.20, 0, 1.28), .42, .5), hand=((.25, -.55, 1), (.745, 0, 1.285), .26, .34), palm=((.2, -.5, -1), (.745, 0, 1.285), .26, .34), hand_relaxed=((.5, -1, .1), (.325, -.02, .74), .26, .30), foot=((.8, -1, .7), (.12, -.05, .10), .40, .42), belt=((.15, -1, .1), (0, 0, .935), .28, .42), look_down=None, eyes=None, sheet_down=None, pose=((.45, -1, .10), (0, 0, .93), 2.15, 2.0), pose_front=((0, -1, .04), (0, 0, .93), 2.15, 2.0), pose_side=((1, -.02, .04), (0, 0, .93), 2.15, 2.0), pose_back=((-.45, 1, .12), (0, 0, .93), 2.15, 2.0), pose_left=((-.6, -1, .10), (0, 0, .93), 2.15, 2.0), pose_jump=((.45, -1, .04), (0, 0, 1.25), 2.15, 2.0), skirt=((-.6, -1, .25), (0, -.05, .80), .8, .9), skirt_top=((-.35, -1, 1.1), (0, -.12, .74), .8, .9), skirt_side=((1, -.3, .2), (0, -.02, .85), .8, .9), legs=((.5, -1, .1), (0, 0, .42), .95, .8))
LINE = dict(SUN=(1.0, .955, .88), SKY=(.37, .40, .45), GROUND=(.29, .265, .25)); SUN = .70; TANK, SHORTS = 7, 8; SIZE = float(os.environ.get('SIZE', 1)); HIDE = ('body_head',); TINT = dict(body_head=(.93, .55, .30), body_torso=(.30, .55, .85), body_arms=(.95, .80, .30), body_hands=(.85, .30, .40), body_legs=(.35, .70, .45), body_feet=(.60, .42, .78))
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
    s = N('ShaderToRGB'); L.new(d.outputs[0], s.inputs[0]); q = N('SeparateColor'); L.new(s.outputs[0], q.inputs[0]); x = M('DIVIDE', q.outputs[0], 1.0); skin = 'Eye' in m.name; body = m.name.startswith('body_'); tone = lambda skin: M('ADD', M('MULTIPLY', step(x, .02, .34 if skin else .12), .84 if skin else .8), M('MULTIPLY', step(x, .34 if skin else .42, .75 if skin else .55), .16 if skin else .2))
    f = tone(skin or body)
    if body:                                                  # the tank top and the shorts take the harder step of cloth
        at = N('Attribute', attribute_name='region'); near = lambda v: M('COMPARE', at.outputs['Fac'], v); cloth = M('MAXIMUM', near(float(TANK)), near(float(SHORTS))); mf = N('Mix', data_type='FLOAT'); L.new(cloth, mf.inputs[0]); L.new(f, mf.inputs[2]); L.new(tone(False), mf.inputs[3]); f = mf.outputs[0]
    g = N('NewGeometry'); z = N('SeparateXYZ'); L.new(nl[0].from_socket if nl else g.outputs['Normal'], z.inputs[0]); mx = N('Mix', data_type='RGBA'); L.new(step(z.outputs[2], -1, .8), mx.inputs[0]); mx.inputs[6].default_value = (*LINE['GROUND'], 1); mx.inputs[7].default_value = (*LINE['SKY'], 1)
    sun = vec('SCALE', Vector(LINE['SUN']) * SUN, 1.0); L.new(f, sun.node.inputs['Scale']); light = vec('ADD', sun, mx.outputs[2]); cl = b.inputs['Base Color'].links; col = cl[0].from_socket if cl else tuple(b.inputs['Base Color'].default_value)[:3]; c = vec('MULTIPLY', light, col)
    if b.inputs['Metallic'].default_value > .5 or 'Leather' in m.name or 'Eye' in m.name or 'Hair' in m.name:
        gl = N('BsdfGlossy'); gl.inputs['Roughness'].default_value = .30 if 'Metal' in m.name else .5; gs = N('ShaderToRGB'); L.new(gl.outputs[0], gs.inputs[0]); c = vec('ADD', c, vec('SCALE', vec('MULTIPLY', gs.outputs[0], (1, .95, .85)), .45 if 'Metal' in m.name else .035))
    e = N('Emission'); L.new(c, e.inputs[0]); L.new(e.outputs[0], out.inputs['Surface'])
def stage():
    sc.render.engine = 'BLENDER_EEVEE'; sc.eevee.taa_render_samples = 24; sc.eevee.use_shadows = True; sc.view_settings.view_transform = 'Standard'; sc.render.film_transparent = True; sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'; w = bpy.data.worlds.new('sky'); sc.world = w
    if not w.node_tree: w.use_nodes = True
    next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND').inputs[1].default_value = 0; l = bpy.data.lights.new('sun', 'SUN'); l.energy = math.pi; l.angle = math.radians(1.2); o = bpy.data.objects.new('sun', l); sc.collection.objects.link(o)
    for m in bpy.data.materials: m.name.startswith(('HP_', 'body_')) and celled(m)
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
def side_by_side(paths, out):
    a = []
    for p in paths: im = bpy.data.images.load(p); w, h = im.size; x = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(x); a.append(x.reshape(h, w, 4)); bpy.data.images.remove(im); os.remove(p)
    x = np.concatenate(a, 1); im = bpy.data.images.new('both', x.shape[1], x.shape[0]); im.pixels.foreach_set(x.ravel()); im.filepath_raw = out; im.file_format = 'PNG'; im.save(); bpy.data.images.remove(im)
def shape(v):
    for o in bpy.data.objects:
        if o.type == 'MESH' and o.data.shape_keys: o.data.shape_keys.key_blocks['Body_Female'].value = v
def play(clip):
    """Clip@picture, or Clip+Layer@picture: the second one only moves the bones it has keys for, as a hold pose over a run."""
    arm = bpy.data.objects['Player_Rig']; arm.data.pose_position = 'POSE' if clip else 'REST'; [o.__setattr__('hide_render', True) for o in bpy.data.objects if o.name.startswith('Prop_')]
    if not clip: return
    n, t = clip.split('@'); base, *over = n.split('+'); a = bpy.data.actions[base]; arm.animation_data_create(); arm.animation_data.action = a; arm.animation_data.action_slot = a.slots[0]; sc.frame_set(int(t)); hold = bpy.data.actions[(over or [base])[0]]
    if over:
        arm.animation_data.action = None
        for c in hold.layers[0].strips[0].channelbags[0].fcurves: path, what = c.data_path.rsplit('.', 1); getattr(arm.path_resolve(path), what)[c.array_index] = c.evaluate(int(t) % max(1, int(hold.frame_end)))
    bpy.context.view_layer.update(); k = hold.name.replace('1P_', '')
    if k in PROPS: prop(k)
# the game's own weapons (art/models, only read): length in metres, place of the right hand on the model, and where the shaft is taken down to the thickness the game gives it
PROPS = dict(Hold_Grip=('Sword', .96, -.196, (-.25, -.178)), Hold_TwoHanded=('Greatsword', 1.45, -.166, (-.25, -.172)), Hold_Polearm=('Halberd', 1.85, -.045, (-.26, -.005)), Hold_Staff=('Staff', 1.80, -.040, (-.26, .005)), Hold_PalmUp=None)
def prop(k):
    arm = bpy.data.objects['Player_Rig']; name = 'Prop_' + k; o = bpy.data.objects.get(name)
    if not o and PROPS[k]:
        f, length, seat, (z0, z1) = PROPS[k]; old = set(bpy.data.objects); oldm = set(bpy.data.materials); bpy.ops.import_scene.gltf(filepath=os.path.join(os.path.dirname(bpy.data.filepath), '..', 'models', f + '.glb')); new = set(bpy.data.objects) - old; o = next(x for x in new if x.type == 'MESH'); m = o.data; v = np.array([o.matrix_world @ x.co for x in m.vertices]); K = length / .5
        r = np.array([np.hypot(*(v[np.abs(v[:, 2] - z) < .012][:, :2] - np.median(v[np.abs(v[:, 2] - z) < .012][:, :2], 0)).T).max() if (np.abs(v[:, 2] - z) < .012).any() else .01 for z in np.arange(z0, z1, .006)]); mid = np.array([v[np.abs(v[:, 2] - z) < .012][:, :2].mean(0) if (np.abs(v[:, 2] - z) < .012).any() else (0, 0) for z in np.arange(z0, z1, .006)]); zz = np.arange(z0, z1, .006); q = np.interp(v[:, 2], zz, np.minimum(1, .0150 / K / r)); cx, cy = np.interp(v[:, 2], zz, mid[:, 0]), np.interp(v[:, 2], zz, mid[:, 1]); fade = np.clip((z1 + .022 - v[:, 2]) / .022, 0, 1) * (np.clip((v[:, 2] + .25) / .02, 0, 1) if k in ('Hold_Grip', 'Hold_TwoHanded') else 1); q = 1 + (q - 1) * fade; v[:, 0] = cx * (1 - fade) * 0 + (v[:, 0] - cx * fade) * q; v[:, 1] = (v[:, 1] - cy * fade) * q; v[:, 2] = np.where((v[:, 2] < z1) & (k == 'Hold_Staff'), z1 + (v[:, 2] - z1) * 1.27, v[:, 2]) - seat; v *= K
        m.vertices.foreach_set('co', v.astype(np.float32).ravel()); m.update(); o.parent = None; o.name = name
        for x in set(bpy.data.materials) - oldm: x.name = 'HP_Prop_' + f; celled(x)
    if not o:                                                                             # a flask of its own, there is none in the game's models
        line = [(0, -.055), (.030, -.053), (.046, -.036), (.050, -.014), (.044, .010), (.028, .028), (.015, .038), (.014, .060), (.020, .064), (.020, .070), (.012, .071)]; cork = [(.012, .062), (.0135, .084), (.012, .088), (0, .088)]; V_, F_, M_ = [], [], []
        for pts, mi in ((line, 0), ([(r * 1.02 + .0004, z) for r, z in line if z < .006] + [(0, .004)], 1), (cork, 2), ([(.062, -.062), (.066, -.060), (.066, -.063), (.062, -.062)], 3)):
            b = len(V_); N_ = 32; V_ += [(r * math.cos(t), r * math.sin(t), z) for r, z in pts for t in np.arange(N_) * 2 * math.pi / N_]; f = [(b + i * N_ + j, b + i * N_ + (j + 1) % N_, b + (i + 1) * N_ + (j + 1) % N_, b + (i + 1) * N_ + j) for i in range(len(pts) - 1) for j in range(N_)]; F_ += f; M_ += [mi] * len(f)
        m = bpy.data.meshes.new(name); m.from_pydata(V_, [], F_); o = bpy.data.objects.new(name, m); sc.collection.objects.link(o); m.polygons.foreach_set('use_smooth', [True] * len(F_)); m.polygons.foreach_set('material_index', M_)
        for n, c, al in (('Glass', (.70, .86, .93), 1), ('Brew', (.08, .55, .95), 1), ('Cork', (.42, .25, .12), 1), ('Ring', (.45, .88, 1.0), 1)):
            x = bpy.data.materials.new('Prop_' + n)
            if not x.node_tree: x.use_nodes = True
            t = x.node_tree; u = next(y for y in t.nodes if y.type == 'OUTPUT_MATERIAL'); e = t.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (*c, 1); mx = t.nodes.new('ShaderNodeMixShader'); mx.inputs[0].default_value = al; tr = t.nodes.new('ShaderNodeBsdfTransparent'); t.links.new(tr.outputs[0], mx.inputs[1]); t.links.new(e.outputs[0], mx.inputs[2]); t.links.new(mx.outputs[0], u.inputs[0]); x.surface_render_method = 'BLENDED'; m.materials.append(x)
    o.hide_render = False; b = arm.pose.bones['grip_socket_R' if PROPS[k] else 'float_socket_R'].matrix; o.rotation_mode = 'QUATERNION'; o.scale = (1, 1, 1)
    o.matrix_world = b if PROPS[k] else b @ Matrix.Rotation(math.radians(-90), 4, 'X') @ Matrix.Scale(.8, 4)                                                     # glTF +Z is the shaft; a floating thing stands along +Y
PAINTED = []
def regions(on):
    """Paints the six regions in six colours, or takes the colours off again."""
    for s in [x for x in PAINTED if not on]: t, src, dst = s; t.links.new(src, dst); PAINTED.remove(s)
    if PAINTED: return
    for m in bpy.data.materials:
        if m.name not in TINT or not on: continue
        t = m.node_tree; e = next(n for n in t.nodes if n.type == 'EMISSION'); v = e.inputs[0].links[0].from_node; w = next(x for x in v.inputs if x.is_linked and x.links[0].from_node.name.startswith('shape') or x == v.inputs[1]); PAINTED.append((t, w.links[0].from_socket, w)) if w.is_linked else None; [t.links.remove(l) for l in list(w.links)]; w.default_value = TINT[m.name]
def wire():
    """The plain body of LOD1 with its edges drawn on."""
    for o in bpy.data.collections['Character'].objects: o.hide_render = o.type == 'MESH'
    bpy.data.collections['LOD1'].hide_render = False; bpy.context.view_layer.layer_collection.children['LOD1'].exclude = False; o = bpy.data.objects['Body_LOD1']; m = bpy.data.materials.new('wire')
    if not m.node_tree: m.use_nodes = True
    t = m.node_tree; e = t.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (.02, .05, .12, 1); t.links.new(e.outputs[0], next(n for n in t.nodes if n.type == 'OUTPUT_MATERIAL').inputs[0]); d = o.copy(); d.data = o.data.copy(); d.data.materials.clear(); d.data.materials.append(m); bpy.data.collections['LOD1'].objects.link(d); z = d.modifiers.new('w', 'WIREFRAME'); z.thickness = .0009; z.use_even_offset = False; z.offset = 1
def hide(names):
    """What the game leaves away: regions of the body (the faces of that material) and things worn."""
    for o in bpy.data.objects:
        if o.name in names: o.hide_render = True
    o = bpy.data.objects['Body']; slots = [s.name for s in o.material_slots]
    for r in names:
        if r not in slots: continue
        z = o.modifiers.new('hide', 'NODES'); g = z.node_group = bpy.data.node_groups.new('hide', 'GeometryNodeTree'); g.interface.new_socket('G', in_out='INPUT', socket_type='NodeSocketGeometry'); g.interface.new_socket('G', in_out='OUTPUT', socket_type='NodeSocketGeometry'); i, u, d, x, c = (g.nodes.new(k) for k in ('NodeGroupInput', 'NodeGroupOutput', 'GeometryNodeDeleteGeometry', 'GeometryNodeInputMaterialIndex', 'FunctionNodeCompare')); d.domain = 'FACE'; d.mode = 'ONLY_FACE'; c.data_type = 'INT'; c.operation = 'EQUAL'; a = [s for s in c.inputs if s.type == 'INT']; g.links.new(x.outputs[0], a[0]); a[1].default_value = slots.index(r); g.links.new(c.outputs[0], d.inputs['Selection']); g.links.new(i.outputs[0], d.inputs[0]); g.links.new(d.outputs[0], u.inputs[0])
def own_body(): hide(('body_head', 'Hair_Short', 'Eyes', 'Brows_Lashes'))        # first person; Neck_Lid_1P closes the hole
def dress():
    """GEAR=a.blend;b.blend: pieces kept by autofit_gear.py --save-blend are put on, and what they cover is left away."""
    off = set()
    for f in filter(None, os.environ.get('GEAR', '').split(';')):
        old = set(bpy.data.objects); name = os.path.basename(f).replace('_fitted.blend', '')
        with bpy.data.libraries.load(f, link=False) as (a, b): b.objects = [n for n in a.objects if n == name]
        for o in b.objects:
            bpy.data.collections['Character'].objects.link(o); arm = bpy.data.objects['Player_Rig']; o.parent = arm; off |= set(filter(None, o.get('hide', '').split(',')))
            for m in o.modifiers:
                if m.type == 'ARMATURE': m.object = arm
    for o in [x for x in bpy.data.objects if x.name.startswith('Player_Rig.')]: bpy.data.objects.remove(o)
    return off
def main():
    off = dress(); sun = stage(); hide(off); cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(cam); sc.camera = cam; first = False; PITCH = dict(eyes=0, look_down=-96, sheet_down=0)
    for shot in sorted(A[1:], key=lambda x: (':wire' in x, any(k in x for k in (':eyes', '_down')), ':masks' in x)):
        who, view, *rest = shot.split(':'); clip = next((r for r in rest if '@' in r), None); play(clip); name = os.path.join(OUT, '_'.join([who, view] + [r.replace('@', '_') for r in rest])); made = []; regions('masks' in rest); 'wire' in rest and wire()
        if view in PITCH and not first: own_body(); first = True
        for w_ in (('male', 'female') if who == 'both' else (who,)):
            shape(dict(male=0, half=.5).get(w_, 1)); bpy.context.view_layer.update(); px = 2.0
            if first:
                eye = bpy.data.objects['Player_Rig'].pose.bones['Camera_1P'].head; cam.data.type = 'PERSP'; cam.data.sensor_fit = 'HORIZONTAL'; cam.data.angle = math.radians(80); cam.data.clip_start = .03; cam.location = eye; cam.rotation_euler = (math.radians(90 + PITCH[view]), 0, math.pi); cam.location = Vector((0, -.50, 1.68)) if view == 'sheet_down' else eye + Vector((0, -.17 * (view == 'look_down'), 0)); cam.data.angle = math.radians(62 if view == 'sheet_down' else 80); cam.rotation_euler = (math.radians(20), 0, 0) if view == 'sheet_down' else cam.rotation_euler; aim(sun, (0, 0, 1), (-.5, -.55, 1) if view == 'sheet_down' else (-.45, .5, 1)); rx, ry = 1600, 706 if view == 'eyes' and 'Hold' not in clip else 900
            else:
                d, at, h, w = V[view]; w = 1.0 if 'Idle_Relaxed@0' in rest and w > 1 else w; k = min(1400 / h, 2000 / w); rx, ry = int(w * k), int(h * k); cam.data.type = 'ORTHO'; cam.data.sensor_fit = 'VERTICAL'; cam.data.ortho_scale = h; aim(cam, at, d); turn = Matrix.Rotation(math.atan2(d[0], -d[1]), 3, 'Z'); aim(sun, (0, 0, 1), turn @ Vector((-.62, -1, .85))); px = 2.0 if h > 1 else 2.6
            sc.render.resolution_x, sc.render.resolution_y = int(rx * SIZE), int(ry * SIZE); f = '%s%s.png' % (name, '' if who != 'both' else '#' + w_); sc.render.filepath = f; bpy.ops.render.render(write_still=True); ink(f, max(1, px * SIZE)); made.append(f)
        if who == 'both': side_by_side(made, name + '.png')
if __name__ == '__main__': main()
