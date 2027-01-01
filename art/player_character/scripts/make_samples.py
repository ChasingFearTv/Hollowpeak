"""Three pieces to test autofit_gear.py with: a tunic (soft), a helmet and a belt buckle (rigid). Plain sample gear, modelled around the man in T-pose like anything else would be.
blender -b player_character.blend --python make_samples.py      writes gear_samples/tunic.blend, helmet.blend, buckle.blend and autofit.json"""
import bpy, bmesh, os, sys, json, math
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
ART = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT = os.path.join(ART, 'gear_samples'); os.makedirs(OUT, exist_ok=True)
def co(o): v = np.empty(len(o.data.vertices) * 3, np.float32); o.data.vertices.foreach_get('co', v); return v.reshape(-1, 3).astype(float)
def mat(n, c, rough=.8, metal=0.):
    m = bpy.data.materials.new('HP_' + n)
    if not m.node_tree: m.use_nodes = True
    b = next(x for x in m.node_tree.nodes if x.type == 'BSDF_PRINCIPLED'); b.inputs['Base Color'].default_value = (*c, 1); b.inputs['Roughness'].default_value = rough; b.inputs['Metallic'].default_value = metal; m.diffuse_color = (*c, 1); return m
def save(name, v, f, mi, mats, thick=0., smooth=50):
    m = bpy.data.meshes.new(name); m.from_pydata([tuple(p) for p in v], [], f); o = bpy.data.objects.new(name, m); bpy.context.scene.collection.objects.link(o); [m.materials.append(x) for x in mats]; m.polygons.foreach_set('material_index', mi); bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
    b = bmesh.new(); b.from_mesh(m); bmesh.ops.recalc_face_normals(b, faces=b.faces); b.to_mesh(m); b.free()
    if thick: z = o.modifiers.new('t', 'SOLIDIFY'); z.thickness = thick; z.offset = 1; z.use_even_offset = False; bpy.ops.object.modifier_apply(modifier='t')
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(smooth)); bpy.data.libraries.write(os.path.join(OUT, name + '.blend'), {o}, fake_user=False, compress=True); print('SAMPLE', name, sum(len(p.vertices) - 2 for p in o.data.polygons))
def grid(rows, n, closed=True): return [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(rows - 1) for j in range(n if closed else n - 1)]
def hull_radius(p, c, th, pad):
    """How far out the convex outline around points p reaches from c in the directions th (plan view)."""
    d = np.stack([np.cos(th), np.sin(th)], 1); ph = np.linspace(0, 2 * math.pi, 180, endpoint=False); e = np.stack([np.cos(ph), np.sin(ph)], 1); sup = ((p[:, :2] - c) @ e.T).max(0) + pad; q = d @ e.T; return np.where(q > .05, sup[None] / np.maximum(q, .05), 9).min(1)
def tunic(body):
    """A tube around the trunk with a skirt, and two short sleeves that grow out of it. Nothing of the body's own mesh is used."""
    V = co(body); reg = {s.name: i for i, s in enumerate(body.material_slots)}; part = {k: np.unique([i for p in body.data.polygons if p.material_index == reg[k] for i in p.vertices]) for k in reg}; trunk = V[np.concatenate([part['body_torso'], part['body_legs']])]; n = 48; th = np.linspace(0, 2 * math.pi, n, endpoint=False) + math.pi / n; v, f, mi = [], [], []
    # --- trunk: outline of every height, from below the crotch to under the arms, then closing over the shoulders to the neck
    zs = np.concatenate([np.linspace(.735, .96, 10), np.linspace(.985, 1.20, 9)]); rows = []
    for z in zs:
        s = trunk[np.abs(trunk[:, 2] - z) < .016]; s = s[np.abs(s[:, 0]) < .2]; c = np.array([0, s[:, 1].mean()]); r = hull_radius(s, c, th, .0085) + .030 * np.clip((.90 - z) / .165, 0, 1) ** 1.3; rows.append(np.stack([c[0] + np.cos(th) * r, c[1] + np.sin(th) * r, np.full(n, z)], 1))
    return V, part, rows, th
def tunic_mesh(body):
    V, part, rows, th = tunic(body); n = len(th); lv = [r for r in rows]; v = np.concatenate(lv); f = grid(len(lv), n); R = len(lv); mi = [1 if i // n < 1 else (2 if 9 <= i // n <= 10 else 0) for i in range(len(f))]
    # --- yoke: rays from a line through chest and shoulders out to the skin, as cloth laid over them; sleeves on the same skin
    b = bmesh.new(); b.from_mesh(body.data); keep = {body.material_slots.find(k) for k in ('body_torso', 'body_arms')}; bmesh.ops.delete(b, geom=[x for x in b.faces if x.material_index not in keep], context='FACES'); [bmesh.ops.bisect_plane(b, geom=list(b.verts) + list(b.edges) + list(b.faces), dist=1e-5, plane_co=p, plane_no=q, clear_outer=True) for p, q in (((.275, 0, 1.32), (1, 0, -.12)), ((-.275, 0, 1.32), (-1, 0, -.12)), ((0, 0, 1.222), (0, 0, -1)))]; [b.verts.remove(x) for x in list(b.verts) if not x.link_faces]
    # an own, coarser mesh on that surface
    [setattr(x, 'material_index', 0) for x in b.faces]; t = bpy.data.meshes.new('yoke'); b.to_mesh(t); b.free(); o = bpy.data.objects.new('yoke', t); bpy.context.scene.collection.objects.link(o); bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
    return v, f, mi, o
def make_tunic(body):
    v, f, mi, yoke = tunic_mesh(body); n = 48
    for mod, kw in (('DECIMATE', dict(ratio=.30, use_symmetry=True, symmetry_axis='X')),): m = yoke.modifiers.new('m', mod); [setattr(m, k, x) for k, x in kw.items()]; bpy.ops.object.modifier_apply(modifier='m')
    b = bmesh.new(); b.from_mesh(yoke.data); b.normal_update()
    for _ in range(2): bmesh.ops.smooth_vert(b, verts=[x for x in b.verts if not x.is_boundary and x.co.z > 1.24], factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    b.normal_update(); tree = BVHTree.FromObject(body, bpy.context.evaluated_depsgraph_get())
    for x in b.verts:                                                              # off the skin, a little wider at the end of the sleeve
        q, nn, _, d = tree.find_nearest(x.co); w = .0085 + .008 * min(1, max(0, (abs(x.co.x) - .19) / .07)); x.co = q + nn * w
    # --- the lower edge of the yoke meets the top ring of the trunk
    edge = [e for e in b.edges if e.is_boundary and all(p.co.z < 1.235 and abs(p.co.x) < .2 for p in e.verts)]; top = [b.verts.new(p) for p in v[-n:]]; ring = [b.edges.new((top[i], top[(i + 1) % n])) for i in range(n)]; bmesh.ops.bridge_loops(b, edges=edge + ring); low = [b.verts.new(p) for p in v[:-n]]; every = low + top
    for q, k in zip(f, mi): x = b.faces.new([every[i] for i in q]); x.material_index = k
    b.edges.ensure_lookup_table(); free = [e for e in b.edges if e.is_boundary and e.calc_length() > 0 and sum(p.co.z for p in e.verts) / 2 > 1.21]; z = bmesh.ops.extrude_edge_only(b, edges=free)['geom']      # a border of even width at the neck and at the sleeves
    for x in z:
        if isinstance(x, bmesh.types.BMFace): x.material_index = 1
        if isinstance(x, bmesh.types.BMVert): x.co += Vector((math.copysign(.016, x.co.x), 0, 0)) if abs(x.co.x) > .2 else (Vector((-x.co.x, -.02 - x.co.y, 0)).normalized() * .003 + Vector((0, 0, .010)))
    bmesh.ops.recalc_face_normals(b, faces=b.faces); b.verts.index_update(); P = [tuple(x.co) for x in b.verts]; F = [[p.index for p in x.verts] for x in b.faces]; I = [x.material_index for x in b.faces]; b.free(); bpy.data.objects.remove(yoke)
    save('tunic', P, F, I, [mat('Tunic_Cloth', (.085, .19, .15)), mat('Tunic_Trim', (.60, .44, .19)), mat('Leather_Sash', (.17, .075, .035))], thick=.0028)
def make_helmet(body, hair):
    """An open helmet of two bands and four plates: rings around head and hair, shared by both shapes."""
    H = [i for p in body.data.polygons if p.material_index == body.material_slots.find('body_head') for i in p.vertices]; P = np.concatenate([co(body)[np.unique(H)], co(hair)] + [np.array([k.co for k in o.data.shape_keys.key_blocks['Body_Female'].data])[s] for o, s in ((body, np.unique(H)), (hair, slice(None)))]); P = P[P[:, 2] > 1.50]; n = 40; th = np.linspace(0, 2 * math.pi, n, endpoint=False); c = np.array([0, P[:, 1].mean()]); top = P[:, 2].max() + .012; z0 = 1.602; rows = []
    s = P[np.abs(P[:, 2] - z0) < .03]; base = hull_radius(s, c, th, .011); high = top - z0
    Q = P[P[:, 2] > z0]; w = np.linalg.norm(Q[:, :2] - c, axis=1); a = np.arctan2(Q[:, 1] - c[1], Q[:, 0] - c[0]); rb = np.interp(a % (2 * math.pi), np.append(th, 2 * math.pi), np.append(base, base[0]))
    high += .012; side = (w + .007) / (1 - np.clip((Q[:, 2] + .007 - z0) / high, 0, .97) ** 2.2) ** (1 / 2.2); base = base * max(1, (side / rb).max())             # a dome just wide enough for hair and skull
    print('DOME wider by %.3f' % max(1, (side / rb).max()))
    for k in range(13): a = k / 13 * math.pi / 2; rows.append((z0 + high * math.sin(a) ** (2 / 2.2), base * math.cos(a) ** (2 / 2.2)))
    top = z0 + high
    v = [np.stack([c[0] + np.cos(th) * r, c[1] + np.sin(th) * r, np.full(n, z)], 1) for z, r in rows]; neck = []
    for d, w in ((.085, .012), (.055, .006), (.026, .002)):                         # cheeks and nape hang below the band, the face stays open
        face = np.clip((np.cos(th + math.pi / 2) - .42) / .22, 0, 1); neck.append(np.stack([c[0] + np.cos(th) * (rows[0][1] + w * .5), c[1] + np.sin(th) * (rows[0][1] + w), rows[0][0] - d * (1 - face)], 1))
    v = neck + v; f = grid(len(v), n); V_ = np.concatenate(v); mi = [1 if 3 <= i // n < 4 else 0 for i in range(len(f))]; tip = len(V_); V_ = np.concatenate([V_, [[c[0], c[1], top + .001]]]); f += [((len(v) - 1) * n + j, (len(v) - 1) * n + (j + 1) % n, tip) for j in range(n)]; mi += [0] * n
    for i, q in enumerate(f):                                                       # the ridge from brow to nape
        m = V_[list(q)].mean(0)
        if abs(m[0]) < .016 and m[2] > z0 + .01: mi[i] = 1
    area = lambda q: np.linalg.norm(np.cross(V_[q[1]] - V_[q[0]], V_[q[2]] - V_[q[0]])) + (np.linalg.norm(np.cross(V_[q[2]] - V_[q[0]], V_[q[3]] - V_[q[0]])) if len(q) == 4 else 0); keep = [i for i, q in enumerate(f) if area(q) > 1e-7]; f = [f[i] for i in keep]; mi = [mi[i] for i in keep]
    save('helmet', V_, f, mi, [mat('Helmet_Metal', (.42, .44, .47), .35, 1.), mat('Helmet_Brass_Metal', (.62, .43, .16), .35, 1.)], thick=.0045, smooth=35)
def make_buckle(belt):
    """A cast plate on the front of the belt."""
    B = co(belt); s = B[(np.abs(B[:, 0]) < .03)]; front = s[:, 1].min(); z = s[s[:, 1] < front + .01][:, 2].mean(); v, f, mi = [], [], []; n = 24
    for r, y in ((.0, .010), (.55, .010), (.80, .007), (.86, .011), (1.0, .009), (1.03, .0), (.0, .0)):
        for t in np.arange(n) * 2 * math.pi / n: q = (abs(math.cos(t)) ** 5 + abs(math.sin(t)) ** 5) ** (-1 / 5); v.append((math.cos(t) * q * .034 * r, front - .0005 - y, z + math.sin(t) * q * .025 * r))
    f = grid(7, n); mi = [1 if i // n in (2, 3, 4) else 0 for i in range(len(f))]; b = bmesh.new(); [b.verts.new(p) for p in v]; b.verts.ensure_lookup_table()
    for q, k in zip(f, mi): b.faces.new([b.verts[i] for i in q]).material_index = k
    bmesh.ops.remove_doubles(b, verts=b.verts, dist=1e-6); bmesh.ops.dissolve_degenerate(b, dist=1e-7, edges=b.edges); b.verts.index_update(); P = [tuple(x.co) for x in b.verts]; F = [[p.index for p in x.verts] for x in b.faces]; I = [x.material_index for x in b.faces]; b.free(); save('buckle', P, F, I, [mat('Buckle_Metal', (.42, .44, .47), .35, 1.), mat('Buckle_Brass_Metal', (.62, .43, .16), .35, 1.)], smooth=30)
bpy.data.objects['Player_Rig'].data.pose_position = 'REST'; O = bpy.data.objects; make_tunic(O['Body']); make_helmet(O['Body'], O['Hair_Short']); make_buckle(O['Belt_Strap'])
json.dump({'tunic.blend': {'hide': ['body_torso', 'Belt_Strap']}, 'helmet.blend': {'rigid': True, 'socket': 'Head', 'hide': ['Hair_Short']}, 'buckle.blend': {'rigid': True, 'socket': 'Belt'}}, open(os.path.join(OUT, 'autofit.json'), 'w', newline='\n'), indent=1)
