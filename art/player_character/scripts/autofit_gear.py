"""Fits clothes and armour to the player character of Hollowpeak, for the man and the woman at once.

    blender -b --factory-startup --python art/player_character/scripts/autofit_gear.py -- [options] <item or folder> [more items]

An item is a .blend, .glb, .gltf, .fbx or .obj, modelled around the body in player_character.blend as it stands there: T-pose, Body_Female = 0, metres. For every item
the script writes  <out>/<item>.glb  and next to it  <out>/<item>.gear.json  (what the renderer has to know). The item itself and player_character.blend stay as they are.

SOFT (the default: cloth, leather, tunics, trousers, boots)
    1. copies the weights of the body with a Data Transfer modifier (vertex groups, Nearest Face Interpolated), at most four bones for a corner, and ties the piece
       to the shared skeleton,
    2. binds a Surface Deform modifier to the body, sets every shape key of the body to 1 in turn (Body_Female and whatever sliders come later) and keeps the
       result as a shape key of the same name on the piece, then sets the body back to 0.
RIGID (--rigid: helmets, pauldrons, buckles, plates)
    No Surface Deform, so a plate never stretches. The whole piece hangs on one bone: --socket Head, Chest, Back, Belt, Hip_L/R, Wrist_L/R or --bone <any bone>.
    Where the female body is narrower or wider below the socket, the whole piece moves by that one distance: a Body_Female shape key that shifts every corner by the
    same amount, no warping. --no-follow leaves it out.

    --hide body_torso,body_arms   regions of the body the piece covers and the renderer should not draw: body_head, body_torso, body_arms, body_hands, body_legs, body_feet.
                                  The names of things the character wears work too: Hair_Short, Belt_Strap, Wristbands, Anklebands, Brows_Lashes, Eyes.
    --at-socket                   the piece was modelled around (0, 0, 0) in the axes of its --socket (Head, Chest, Back, Belt: upright and looking forward), not in place on the body
    --attach node                 rigid only: hang the piece below the socket as a plain node without any offset instead of weighting it 100 % to the bone
    --gap 2                       least distance to the skin in millimetres after the change of shape (0 turns it off). Only corners that come closer are moved.
    --smooth 2                    how often the copied weights are evened out, good for skirts between the legs
    --settle 5                    soft only: rounds in which cloth that lets skin through in the test poses takes on more of the weights of that skin, kept only while it gets
                                  better. 0 keeps the copied weights as they are. --no-check skips it too.
                                  A short skirt still tucks into the fold between belly and thigh in a deep crouch: weights alone cannot drape cloth. A long skirt needs bones of its own.
    --out <folder>                default: art/player_character/export/gear         --base <file>   default: player_character.blend
    --save-blend                  also keeps <item>_fitted.blend to look at             --no-check     skips the test for clipping in the poses

A folder is done piece by piece. An autofit.json in it may hold the options of each piece:
    {"helmet.blend": {"rigid": true, "socket": "Head", "hide": ["Hair_Short"]}, "tunic.blend": {"hide": ["body_torso"]}}

WEAPONS AND TOOLS need no fitting, only the right origin: (0, 0, 0) is the middle of the handle where the right fist closes, the shaft runs along +Z of the GLB towards
the blade (that is -Y in Blender before the export), the edge looks along X, metres, and a grip of 29 mm across (14.5 mm radius, as in Grips.java). Such a model goes on the
bone grip_socket_R (or grip_socket_L) without any offset, for the man and the woman alike: what is held never shifts with the shape. To get one file with the skeleton in it
all the same: --rigid --socket grip_socket_R --at-socket --attach node <weapon>. Things that float have their middle at (0, 0, 0), stand along +Y and go on float_socket_R."""
import bpy, bmesh, sys, os, json, argparse, math
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
HERE = os.path.dirname(os.path.abspath(__file__)); ART = os.path.dirname(HERE)
REGIONS = ('body_head', 'body_torso', 'body_arms', 'body_hands', 'body_legs', 'body_feet'); HELD = ('grip_socket_L', 'grip_socket_R', 'float_socket_R'); WORN = ('Hair_Short', 'Belt_Strap', 'Wristbands', 'Anklebands', 'Brows_Lashes', 'Eyes'); KINDS = ('.blend', '.glb', '.gltf', '.fbx', '.obj')
# the pictures of the clips in which a piece is tested: the widest bends there are
POSES = (('Idle_Ready', 0), ('Run_Stride', 0), ('Run_Stride', 6), ('Run_Stride', 13), ('Crouch_Idle', 0), ('Jump_Airborne', 8), ('Jump_Airborne', 19), ('Swing_Reach', 9), ('Swing_Reach', 13))
def places(o, attr='co'): v = np.empty(len(o.data.vertices) * 3, np.float32); o.data.vertices.foreach_get(attr, v); return v.reshape(-1, 3).astype(float)
def shown(o):
    """The corners of an object as it looks now, with its modifiers and shape keys, in the world."""
    d = bpy.context.evaluated_depsgraph_get(); e = o.evaluated_get(d); m = e.to_mesh(); v = np.empty(len(m.vertices) * 3, np.float32); m.vertices.foreach_get('co', v); e.to_mesh_clear(); w = np.array(o.matrix_world); return v.reshape(-1, 3) @ w[:3, :3].T + w[:3, 3]
def socket_space(b):
    """From a piece modelled around (0, 0, 0), Z up and looking along -Y as everything in Blender, to its place at a bone in the T-pose. The axes of a socket are those of the GLB (Y up, looking
    along +Z), so +Z of a weapon in its GLB is +Z of the socket."""
    return b.matrix_local @ Matrix.Rotation(math.radians(-90), 4, 'X')
def only(o): bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
# ------------------------------------------------------------------ bringing everything in
def character(base):
    bpy.ops.wm.open_mainfile(filepath=base); arm, body = bpy.data.objects['Player_Rig'], bpy.data.objects['Body']; arm.data.pose_position = 'REST'; shape(body, {}); bpy.context.view_layer.update(); return arm, body
def shape(body, values):
    for k in body.data.shape_keys.key_blocks[1:]: k.value = values.get(k.name, 0)
def bring(path, soft=False):
    """A GLB has every corner at a seam of its texture twice; cloth gets them back as one, or the seam could open when it is fitted."""
    before = set(bpy.data.objects); ext = os.path.splitext(path)[1].lower()
    if ext == '.blend':
        with bpy.data.libraries.load(path, link=False) as (a, b): b.objects = list(a.objects)
        for o in b.objects: o and o.name not in bpy.context.scene.collection.all_objects and bpy.context.scene.collection.objects.link(o)
    elif ext in ('.glb', '.gltf'): bpy.ops.import_scene.gltf(filepath=path)
    else: {'.fbx': bpy.ops.import_scene.fbx, '.obj': bpy.ops.wm.obj_import}[ext](filepath=path)
    bpy.context.view_layer.update(); new = [o for o in bpy.data.objects if o not in before]; piece = [o for o in new if o.type == 'MESH' and not o.name.startswith(('Icosphere', 'glTF_not_exported'))]
    if not piece: raise ValueError('no mesh in ' + path)
    for o in piece: w = o.matrix_world.copy(); o.parent = None; o.matrix_world = w
    for o in new:
        if o not in piece: bpy.data.objects.remove(o)
    if soft and ext in ('.glb', '.gltf'):
        for o in piece: b = bmesh.new(); b.from_mesh(o.data); bmesh.ops.remove_doubles(b, verts=b.verts, dist=1e-5); b.to_mesh(o.data); b.free()
    return piece
def tidy(o, note):
    """Modifiers and transforms applied, nothing left of an older skeleton, all faces looking outwards."""
    only(o); o.hide_set(False); o.hide_viewport = False
    if o.data.users > 1: o.data = o.data.copy()
    if o.data.shape_keys: o.shape_key_clear(); note.append(o.name + ': had shape keys of its own, dropped')
    for m in list(o.modifiers):
        if m.type == 'ARMATURE': o.modifiers.remove(m)
        else: bpy.ops.object.modifier_apply(modifier=m.name)
    o.vertex_groups.clear(); w = o.matrix_world.copy()
    if any(abs(w[i][j] - (i == j)) > 1e-6 for i in range(4) for j in range(4)): note.append('%s: transform applied (scale %s)' % (o.name, ' '.join('%.3g' % x for x in w.to_scale()))); o.data.transform(w); o.matrix_world = Matrix.Identity(4)
    b = bmesh.new(); b.from_mesh(o.data); loose = [v for v in b.verts if not v.link_faces]
    if loose: bmesh.ops.delete(b, geom=loose, context='VERTS'); note.append('%s: %d loose corners removed' % (o.name, len(loose)))
    if w.determinant() < 0: bmesh.ops.reverse_faces(b, faces=b.faces); note.append(o.name + ': was mirrored, faces turned')
    bad = sum(len(e.link_loops) == 2 and e.link_loops[0].vert == e.link_loops[1].vert for e in b.edges)
    if bad: bmesh.ops.recalc_face_normals(b, faces=b.faces); note.append('%s: %d edges between faces that look different ways, normals made consistent' % (o.name, bad))
    b.to_mesh(o.data); b.free(); o.data.update()
def outwards(o, tree, note):
    """A piece that as a whole looks at the skin instead of away from it is inside out. Lining of a shell counts half the area at most."""
    s = 0
    for p in o.data.polygons: q, n, _, _ = tree.find_nearest(p.center); s += p.area * (1 if p.normal.dot(p.center - q) > 0 else -1) if q else 0
    if s < -.2 * sum(p.area for p in o.data.polygons): o.data.flip_normals(); note.append(o.name + ': was inside out, turned')
# ------------------------------------------------------------------ soft pieces
def copy_weights(o, body, arm, smooth):
    for g in body.vertex_groups:
        if g.name in arm.data.bones and arm.data.bones[g.name].use_deform: o.vertex_groups.new(name=g.name)
    only(o); m = o.modifiers.new('Weights', 'DATA_TRANSFER'); m.object = body; m.use_vert_data = True; m.data_types_verts = {'VGROUP_WEIGHTS'}; m.vert_mapping = 'POLYINTERP_NEAREST'; m.layers_vgroup_select_src = 'ALL'; m.layers_vgroup_select_dst = 'NAME'; bpy.ops.object.modifier_apply(modifier=m.name)
    bones = [g.name for g in o.vertex_groups if g.name in arm.data.bones and arm.data.bones[g.name].use_deform]; [o.vertex_groups.remove(g) for g in list(o.vertex_groups) if g.name not in bones]
    col = {g.index: bones.index(g.name) for g in o.vertex_groups}; n = len(o.data.vertices); W = np.zeros((n, len(bones)))
    for v in o.data.vertices:
        for g in v.groups: W[v.index, col[g.group]] = g.weight
    E = np.array([e.vertices[:] for e in o.data.edges]); deg = np.bincount(E.ravel(), minlength=n)[:, None].clip(1)
    for _ in range(smooth): s = np.zeros_like(W); np.add.at(s, E[:, 0], W[E[:, 1]]); np.add.at(s, E[:, 1], W[E[:, 0]]); W = .5 * W + .5 * s / deg
    weights(o, bones, W)
def weights(o, bones, W):
    """Four bones for a corner at most, together exactly 1."""
    if W.shape[1] > 4: np.put_along_axis(W, np.argsort(-W, 1)[:, 4:], 0, 1)
    W[W < .005] = 0; W /= W.sum(1, keepdims=True); o.vertex_groups.clear()
    for j, b in enumerate(bones):
        i = np.flatnonzero(W[:, j])
        if len(i): g = o.vertex_groups.new(name=b); [g.add([int(k)], float(W[k, j]), 'REPLACE') for k in i]
def surface_deform(o, body, note):
    """Binds to the body itself; Blender refuses a target with dented four-cornered faces, then a copy of it in triangles (same corners, same shape keys) does the same."""
    def bind(target):
        only(o); m = o.modifiers.new('Shape', 'SURFACE_DEFORM'); m.target = target; m.falloff = 4; bpy.ops.object.surfacedeform_bind(modifier=m.name); return m
    m = bind(body)
    if m.is_bound: return m, body
    o.modifiers.remove(m); t = body.copy(); t.data = body.data.copy(); t.modifiers.clear(); bpy.context.scene.collection.objects.link(t); b = bmesh.new(); b.from_mesh(t.data); bmesh.ops.triangulate(b, faces=b.faces); b.to_mesh(t.data); b.free(); m = bind(t)
    if not m.is_bound: raise RuntimeError('Surface Deform could not bind ' + o.name)
    return m, t
def shapes(o, body, trees, gap, note):
    """One shape key on the piece for every one on the body."""
    hide = [(m, m.show_viewport) for m in body.modifiers]; [setattr(m, 'show_viewport', False) for m, _ in hide]; m, target = surface_deform(o, body, note); base = places(o); rest = shown(o); out = {}
    for k in body.data.shape_keys.key_blocks[1:]: shape(target, {k.name: 1}); bpy.context.view_layer.update(); out[k.name] = base + shown(o) - rest
    shape(target, {}); o.modifiers.remove(m); target is not body and bpy.data.objects.remove(target); [setattr(m, 'show_viewport', x) for m, x in hide]
    base, moved = clearance(base, trees['Basis'], gap, o); note += ['%s: %d corners moved off the skin' % (o.name, moved)] if moved else []; o.data.vertices.foreach_set('co', base.astype(np.float32).ravel()); o.shape_key_add(name='Basis', from_mix=False)
    for n, v in out.items():
        v, moved = clearance(v, trees[n], gap, o); note += ['%s: %d corners moved off the skin at %s' % (o.name, moved, n)] if moved else []; key = o.shape_key_add(name=n, from_mix=False); key.data.foreach_set('co', v.astype(np.float32).ravel()); key.value = 0
def clearance(v, tree, gap, o):
    """Moves corners that lie in the skin, or closer than the gap, straight out. Neighbours follow a little, so no dent shows."""
    if gap <= 0: return v, 0
    E = np.array([e.vertices[:] for e in o.data.edges]); n = len(v); deg = np.bincount(E.ravel(), minlength=n)[:, None].clip(1); v = v.copy(); total = np.zeros(n, bool)
    for turn in range(4):
        push = np.zeros((n, 3))
        for i, p in enumerate(v):
            q, nn, _, d = tree.find_nearest(Vector(p), .05)
            if q is None: continue
            s = (Vector(p) - q).dot(nn)
            if s < gap and (s > -.03): push[i] = np.array(nn) * (gap - s)
        hit = np.abs(push).sum(1) > 1e-6
        if not hit.any(): break
        total |= hit; soft = push.copy()
        for _ in range(3): s = np.zeros_like(soft); np.add.at(s, E[:, 0], soft[E[:, 1]]); np.add.at(s, E[:, 1], soft[E[:, 0]]); soft = np.where(hit[:, None], push, .5 * soft + .5 * s / deg)
        v += soft
    return v, int(total.sum())
# ------------------------------------------------------------------ rigid pieces
def rigid(pieces, body, arm, a, note, trees):
    name = a.socket or a.bone
    if not name: raise ValueError('a rigid piece needs --socket or --bone')
    if name not in arm.data.bones: raise ValueError('no bone or socket %s. There are: %s' % (name, ', '.join(b.name for b in arm.data.bones if not b.use_deform and not b.name.startswith(('ik_', 'pole_', 'root')))))
    b = arm.data.bones[name]; real = b
    while not real.use_deform: real = real.parent
    if a.at_socket:
        for o in pieces: o.data.transform(socket_space(b))
    allv = np.concatenate([places(o) for o in pieces]); move = {}
    if not a.no_follow and name not in HELD:                                                            # how far the skin below the piece goes, as one distance for all of it
        B0 = body.data.shape_keys.key_blocks['Basis'].data; near = {min(range(len(f)), key=lambda i: (B0[f[i]].co - q).length) and f[0] or f[0] for q, _, j, _ in (trees['Basis'].find_nearest(Vector(p)) for p in allv[::max(1, len(allv) // 600)]) for f in [trees['faces'][j]]}
        for k in body.data.shape_keys.key_blocks[1:]:
            d = np.mean([k.data[i].co - B0[i].co for i in near], 0)
            if np.linalg.norm(d) > .0005: move[k.name] = d
    for o in pieces:
        turn = Matrix.Identity(3)
        if a.attach == 'node': w = socket_space(b); turn = w.to_3x3().inverted(); o.data.transform(w.inverted()); o.parent = arm; o.parent_type = 'BONE'; o.parent_bone = name; bpy.context.view_layer.update(); o.matrix_world = w        # the node itself has no offset: the corners are in the axes of the socket
        else: g = o.vertex_groups.new(name=real.name); g.add(list(range(len(o.data.vertices))), 1, 'REPLACE')
        if move:
            v = places(o); o.shape_key_add(name='Basis', from_mix=False)
            for k, d in move.items(): key = o.shape_key_add(name=k, from_mix=False); key.data.foreach_set('co', (v + np.array(turn) @ d).astype(np.float32).ravel()); key.value = 0
    note += ['whole piece shifts %.1f mm with %s' % (np.linalg.norm(d) * 1e3, k) for k, d in move.items()]; return name, real.name
# ------------------------------------------------------------------ does the body look through?
def skins(body, hide):
    """Corners and faces of the body that are still drawn."""
    slots = [s.name for s in body.material_slots]; f = [tuple(p.vertices) for p in body.data.polygons if slots[p.material_index] not in hide]; return f, np.unique(np.concatenate([np.array(x) for x in f])) if f else np.array([], int)
def clipping(pieces, body, arm, hide, rigid_, learn=None):
    """In every pose, for the man and the woman: how many corners of the skin that is drawn lie outside of a piece which should cover them, and how deep. A corner counts when
    the piece covers it in the T-pose (cloth in front of it, along its normal) and lies behind it in the pose. learn collects (corner of the body, face of the piece over it in the T-pose)."""
    faces, idx = skins(body, hide); out = {}; tri = []; off = 0
    for o in pieces:
        for p in o.data.polygons: tri.append(tuple(i + off for i in p.vertices))
        off += len(o.data.vertices)
    arm.animation_data_create(); sc = bpy.context.scene; F = np.array([f for f in faces if len(f) == 4])
    def normals(v): n = np.zeros_like(v); c = np.cross(v[F[:, 2]] - v[F[:, 0]], v[F[:, 3]] - v[F[:, 1]]); [np.add.at(n, F[:, k], c) for k in range(4)]; return n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-9)
    def tree(): return BVHTree.FromPolygons([tuple(x) for x in np.concatenate([shown(o) for o in pieces])], tri)
    for who, val in (('male', 0), ('female', 1)):
        shape(body, {'Body_Female': val}); [shape(o, {'Body_Female': val}) for o in pieces if o.data.shape_keys]; arm.data.pose_position = 'REST'; bpy.context.view_layer.update(); v, t = shown(body), tree(); n = normals(v)
        covered = np.array([i for i in idx if (lambda h: h[0] is not None)(t.ray_cast(Vector(v[i] + n[i] * 1e-4), Vector(n[i]), .06))], int); over = {i: t.ray_cast(Vector(v[i] + n[i] * 1e-4), Vector(n[i]), .06)[2] for i in covered} if learn is not None else {}; known = set(covered.tolist()); through = [i for i in idx if i not in known and t.ray_cast(Vector(v[i]), Vector(-n[i]), .008)[0] is not None]
        res = {'T-pose': [len(through), 0.]}; arm.data.pose_position = 'POSE'
        for clip, pic in POSES:
            a = bpy.data.actions.get(clip)
            if not a: continue
            arm.animation_data.action = a; arm.animation_data.action_slot = a.slots[0]; sc.frame_set(pic); v, t = shown(body), tree(); n = normals(v); c, deep = 0, 0.
            for i in covered:
                if t.ray_cast(Vector(v[i] + n[i] * 1e-4), Vector(n[i]), .15)[0] is None:
                    h = t.ray_cast(Vector(v[i]), Vector(-n[i]), .03)
                    if h[0] is not None: c += 1; deep = max(deep, h[3]); learn is not None and learn.append((i, tri[over[i]]))
            res['%s@%d' % (clip, pic)] = [c, round(deep * 1e3, 1)]
        out[who] = {'covered': len(covered), 'worst': max(res.items(), key=lambda x: x[1][0]), 'poses': res}
    arm.animation_data.action = None; arm.data.pose_position = 'REST'; shape(body, {}); [shape(o, {}) for o in pieces if o.data.shape_keys]; return out
def read_weights(o, bones):
    col = {g.index: bones.index(g.name) for g in o.vertex_groups if g.name in bones}; W = np.zeros((len(o.data.vertices), len(bones)))
    for v in o.data.vertices:
        for g in v.groups:
            if g.group in col: W[v.index, col[g.group]] = g.weight
    return W
def settle(pieces, body, arm, hide, rounds, note):
    """Cloth that stands off the skin (a skirt) turns about the joint on another circle than the skin below and sinks into it. Where skin comes through in the test poses, the cloth
    over that place takes on more of the weights of exactly that skin; neighbours follow. Kept only as long as it gets better."""
    bones = [b.name for b in arm.data.bones if b.use_deform]; skin = read_weights(body, bones); off = np.cumsum([0] + [len(o.data.vertices) for o in pieces]); best = None; first = None
    for turn in range(rounds + 1):
        learn = []; r = clipping(pieces, body, arm, hide, False, learn); score = sum(c for w in r.values() for c, _ in w['poses'].values()); W = np.concatenate([read_weights(o, bones) for o in pieces]); first = score if first is None else first
        if best is None or score < best[0]: best = (score, W.copy(), r)
        if turn == rounds or not learn: break
        want, n = np.zeros_like(W), np.zeros(len(W))
        for i, f in learn:
            for k in f: want[k] += skin[i]; n[k] += 1
        pull = np.where(n > 0, .7, 0.); want[n > 0] /= n[n > 0, None]; E = np.concatenate([np.array([e.vertices[:] for e in o.data.edges]) + off[j] for j, o in enumerate(pieces)]); deg = np.bincount(E.ravel(), minlength=len(W)).clip(1)[:, None]; step = pull[:, None] * (want - W)
        for _ in range(2): s = np.zeros_like(step); np.add.at(s, E[:, 0], step[E[:, 1]]); np.add.at(s, E[:, 1], step[E[:, 0]]); step = np.where(n[:, None] > 0, step, .5 * step + .5 * s / deg)
        W = (W + step).clip(0); [weights(o, bones, W[off[j]:off[j + 1]].copy()) for j, o in enumerate(pieces)]
    [weights(o, bones, best[1][off[j]:off[j + 1]].copy()) for j, o in enumerate(pieces)]
    if best[0] < first: note.append('weights settled over the test poses: %d places where skin came through, now %d' % (first, best[0]))
    return best[2]
# ------------------------------------------------------------------ one piece from file to file
def fit(path, a):
    arm, body = character(a.base); note = []; name = os.path.splitext(os.path.basename(path))[0]; bad = [h for h in a.hide if h not in REGIONS + WORN]
    if bad: raise ValueError('cannot hide %s. Regions: %s. Worn: %s' % (bad, ', '.join(REGIONS), ', '.join(WORN)))
    pieces = bring(path, not a.rigid); [tidy(o, note) for o in pieces]; K = body.data.shape_keys.key_blocks; faces = [tuple(p.vertices) for p in body.data.polygons]; trees = {k.name: BVHTree.FromPolygons([tuple(p.co) for p in k.data], faces) for k in K}; trees['faces'] = faces
    bone = None
    if a.rigid: socket, bone = rigid(pieces, body, arm, a, note, trees)
    else:
        if a.attach == 'node': raise ValueError('--attach node is for rigid pieces, add --rigid')
        if a.at_socket:
            if not a.socket or a.socket not in arm.data.bones: raise ValueError('--at-socket needs --socket, one of ' + ', '.join(b.name for b in arm.data.bones if not b.use_deform and not b.name.startswith(('ik_', 'pole_', 'root'))))
            [o.data.transform(socket_space(arm.data.bones[a.socket])) for o in pieces]
        for o in pieces: outwards(o, trees['Basis'], note); copy_weights(o, body, arm, a.smooth); shapes(o, body, trees, a.gap / 1000, note)
        socket = None
    for o in pieces:
        if not (a.rigid and a.attach == 'node'): o.parent = arm; m = o.modifiers.new('Armature', 'ARMATURE'); m.object = arm
        o['hide'] = ','.join(a.hide); o['mode'] = 'rigid' if a.rigid else 'soft'; o.data.validate()
    bpy.context.view_layer.update(); check = None if a.no_check else settle(pieces, body, arm, a.hide, a.settle, note) if not a.rigid else clipping(pieces, body, arm, a.hide, a.rigid); os.makedirs(a.out, exist_ok=True); glb = os.path.join(a.out, name + '.glb')
    bpy.context.view_layer.update(); v = np.concatenate([places(o) @ np.array(o.matrix_world)[:3, :3].T + np.array(o.matrix_world)[:3, 3] for o in pieces]); keys = sorted({k.name for o in pieces if o.data.shape_keys for k in o.data.shape_keys.key_blocks[1:]})
    info = dict(name=name, file=os.path.basename(glb), mode='rigid' if a.rigid else 'soft', socket=socket, bone=bone, attach=a.attach if a.rigid else 'skin', hide=a.hide, shape_keys=keys, meshes=[o.name for o in pieces], triangles=sum(len(p.vertices) - 2 for o in pieces for p in o.data.polygons), corners=len(v),
                bounds_m=dict(min=[round(float(x), 3) for x in (v[:, 0].min(), v[:, 2].min(), -v[:, 1].max())], max=[round(float(x), 3) for x in (v[:, 0].max(), v[:, 2].max(), -v[:, 1].min())]), skeleton='Player_Rig', bind_pose='T-pose of player_character.glb', axes='Y up, looking along +Z, metres', notes=note, clipping=check and {w: dict(covered=r['covered'], worst_pose=r['worst'][0], corners_through=r['worst'][1][0], deepest_mm=r['worst'][1][1]) for w, r in check.items()})
    if a.save_blend: bpy.context.preferences.filepaths.save_version = 0; bpy.ops.wm.save_as_mainfile(filepath=os.path.join(a.out, name + '_fitted.blend'), copy=True, relative_remap=True)
    import export_glb; export_glb.write(glb, arm, pieces, clips=False, sockets=True); json.dump(info, open(os.path.join(a.out, name + '.gear.json'), 'w', newline='\n'), indent=1); print('FITTED', json.dumps(dict(info, poses=check and {w: r['poses'] for w, r in check.items()}))); return info
def options(argv):
    p = argparse.ArgumentParser(prog='autofit_gear.py', formatter_class=argparse.RawDescriptionHelpFormatter, description=__doc__); p.add_argument('items', nargs='+'); [p.add_argument('--' + x, action='store_true') for x in ('rigid', 'at-socket', 'no-follow', 'no-check', 'save-blend')]; p.add_argument('--socket'); p.add_argument('--bone'); p.add_argument('--hide', default=''); p.add_argument('--attach', choices=('weights', 'node'), default='weights')
    p.add_argument('--gap', type=float, default=2.); p.add_argument('--smooth', type=int, default=2); p.add_argument('--settle', type=int, default=5); p.add_argument('--out', default=os.path.join(ART, 'export', 'gear')); p.add_argument('--base', default=os.path.join(ART, 'player_character.blend')); a = p.parse_args(argv); a.hide = [h.strip() for h in a.hide.split(',') if h.strip()]; a.out, a.base = os.path.abspath(a.out), os.path.abspath(a.base); return a
def main(argv):
    a = options(argv); jobs, fail = [], []
    for x in a.items:
        x = os.path.abspath(x)
        if os.path.isdir(x):
            f = os.path.join(x, 'autofit.json'); per = json.load(open(f)) if os.path.exists(f) else {}
            for n in sorted(os.listdir(x)):
                if n.lower().endswith(KINDS): b = argparse.Namespace(**vars(a)); [setattr(b, k.replace('-', '_'), v) for k, v in per.get(n, {}).items()]; jobs.append((os.path.join(x, n), b))
        else: jobs.append((x, a))
    for f, b in jobs:
        try: fit(f, b)
        except Exception as e: import traceback; traceback.print_exc(); fail.append('%s: %s' % (os.path.basename(f), e))
    print('DONE %d of %d' % (len(jobs) - len(fail), len(jobs))); [print('FAILED', f) for f in fail]; fail and sys.exit(1)
if __name__ == '__main__': sys.path.insert(0, HERE); main(sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else ['-h'])
