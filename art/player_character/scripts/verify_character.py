"""Checks the player character, each part in its own process: verify.sh, or
blender -b player_character.blend --python scripts/verify_character.py -- mesh|clips|glb
mesh   one body, two shapes: clean quads, same corners, symmetry, seams, regions, texture layout, bone weights, height and span
clips  loops close, planted feet stand still, nothing sinks into the floor, wrists stay in a healthy range, IK gives the same pose as the keys, both hands stay on long weapons
glb    the exported files read back: names, axes, scale, shape key, sockets, clips, and the same shape as in Blender in several poses"""
import bpy, bmesh, sys, os, json, struct, math
import numpy as np
from collections import Counter, defaultdict
from mathutils import Vector, Matrix
from mathutils.kdtree import KDTree
from mathutils.bvhtree import BVHTree
HERE = os.path.dirname(os.path.abspath(__file__)); ART = os.path.dirname(HERE); sys.path.insert(0, HERE); import rig
SLOTS = ['body_head', 'body_torso', 'body_arms', 'body_hands', 'body_legs', 'body_feet']; fail, out = [], {}; O = bpy.data.objects; ARM = O['Player_Rig']; BODY = O['Body']; SHAPES = (('male', 0), ('female', 1))
def want(ok, what, got=None):
    if not ok: fail.append('%s: %s' % (what, got))
def key(o, n): k = o.data.shape_keys.key_blocks[n]; v = np.empty(len(k.data) * 3, np.float32); k.data.foreach_get('co', v); return v.reshape(-1, 3).astype(float)
def shape(v): [setattr(o.data.shape_keys.key_blocks['Body_Female'], 'value', v) for o in O if o.type == 'MESH' and o.data.shape_keys and 'Body_Female' in o.data.shape_keys.key_blocks]
def seen(o): bpy.context.view_layer.update(); e = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).data; v = np.empty(len(e.vertices) * 3, np.float32); e.vertices.foreach_get('co', v); v = v.reshape(-1, 3).astype(float); m = np.array(o.matrix_world); return v @ m[:3, :3].T + m[:3, 3]
def play(name, t, arm=ARM): a = bpy.data.actions[name]; arm.data.pose_position = 'POSE'; arm.animation_data_create(); arm.animation_data.action = a; arm.animation_data.action_slot = a.slots[0]; bpy.context.scene.frame_set(int(t))
def texture_places(o):
    """How much of the texture two pieces share (next to nothing), and whether all of it lies inside."""
    S = 1024; m = o.data; u = np.empty(len(m.loops) * 2, np.float32); m.uv_layers[0].data.foreach_get('uv', u); u = u.reshape(-1, 4, 2); c = np.zeros((S, S), np.int16)
    for t in u:
        p = t * S - .5; lo, hi = np.ceil(p.min(0)).astype(int), np.floor(p.max(0)).astype(int)
        for y in range(lo[1], hi[1] + 1):
            for x in range(lo[0], hi[0] + 1):
                e = [(p[(k + 1) % 4][0] - p[k][0]) * (y - p[k][1]) - (p[(k + 1) % 4][1] - p[k][1]) * (x - p[k][0]) for k in range(4)]
                if all(z > 1e-3 for z in e) or all(z < -1e-3 for z in e): c[y % S, x % S] += 1
    return dict(used=round(float((c > 0).mean()), 3), shared=round(float((c > 1).sum() / (c > 0).sum()), 4), outside=int(((u < 0) | (u > 1)).any((1, 2)).sum()))
def weights(o):
    bones = {g.index: g.name for g in o.vertex_groups if g.name in ARM.data.bones}; n = Counter(); worst = 0; aid = set()
    for v in o.data.vertices: w = [(bones[g.group], g.weight) for g in v.groups if g.group in bones and g.weight > 0]; n[len(w)] += 1; worst = max(worst, abs(sum(x for _, x in w) - 1)); aid |= {b for b, _ in w if not ARM.data.bones[b].use_deform}
    return dict(bones_per_corner=dict(sorted(n.items())), worst_sum_error=round(worst, 6), not_deforming=sorted(aid))
def mesh():
    m = BODY.data; K = m.shape_keys.key_blocks; want([k.name for k in K] == ['Basis', 'Body_Female'], 'shape keys', [k.name for k in K]); want([s.name for s in BODY.material_slots] == SLOTS, 'material slots'); q = np.array([p.vertices[:] for p in m.polygons]); b = bmesh.new(); b.from_mesh(m)
    out['corners'] = {k.name: len(k.data) for k in K}; want(len(set(out['corners'].values())) == 1 and len(m.vertices) == len(K[1].data), 'corner count', out['corners']); out['quads'] = len(q); out['open_edges'] = sum(e.is_boundary for e in b.edges); bad = dict(edges_with_3_faces=sum(len(e.link_faces) > 2 for e in b.edges), loose=sum(not p.link_faces for p in b.verts), turned=sum(len(e.link_loops) == 2 and e.link_loops[0].vert == e.link_loops[1].vert for e in b.edges)); want(not any(bad.values()), 'topology', bad); b.free()
    G = defaultdict(set); names = {g.index: g.name for g in BODY.vertex_groups}; [G[names[g.group]].add(p.index) for p in m.vertices for g in p.groups]; E = [tuple(e.vertices) for e, s in zip(m.edges, m.attributes['swap_seam'].data) if s.value]; seams = {}
    for n in sorted(x for x in G if x.startswith('Seam')):
        near = defaultdict(list); [(near[a].append(c), near[c].append(a)) for a, c in E if a in G[n] and c in G[n]]; s = next(iter(G[n])); got, st = {s}, [s]
        while st: [(got.add(c), st.append(c)) for c in near[st.pop()] if c not in got]
        seams[n] = len(got) == len(G[n]) and all(len(x) == 2 for x in near.values())
    out['closed_seams'] = '%d of %d' % (sum(seams.values()), len(seams)); want(all(seams.values()), 'seams', seams); mi = np.array([p.material_index for p in m.polygons]); out['regions'] = {s: int((mi == i).sum() * 2) for i, s in enumerate(SLOTS)}; want(all(out['regions'].values()), 'an empty region')
    for who, n in (('male', 'Basis'), ('female', 'Body_Female')):
        v = key(BODY, n); a, c = v[q[:, 2]] - v[q[:, 0]], v[q[:, 3]] - v[q[:, 1]]; area = np.linalg.norm(np.cross(a, c), axis=1) / 2; vol = sum(float((v[q[:, 0]] * np.cross(v[q[:, i]], v[q[:, j]])).sum()) / 6 for i, j in ((1, 2), (2, 3))); t = KDTree(len(v)); [t.insert(p, i) for i, p in enumerate(v)]; t.balance(); mir = max(t.find((-x, y, z))[2] for x, y, z in v) * 1000
        n1, n2 = np.cross(v[q[:, 1]] - v[q[:, 0]], v[q[:, 2]] - v[q[:, 0]]), np.cross(v[q[:, 2]] - v[q[:, 0]], v[q[:, 3]] - v[q[:, 0]]); size = np.ptp(v, axis=0); d = dict(height_m=round(size[2], 3), span_m=round(size[0], 3), sole=round(float(v[:, 2].min()), 4), tiny=int((area < 1e-9).sum()), dent_mm2=round(float((np.linalg.norm(n1 + n2, axis=1) * ((n1 * n2).sum(1) < 0)).max() * .5e6), 1), litres=round(vol * 1000, 1), mirror_mm=round(mir, 3))
        want(not d['tiny'] and vol > 0 and mir < .2 and d['dent_mm2'] < 25 and abs(d['sole']) < .003, who, d); want(abs(d['span_m'] / d['height_m'] - 1) < .03, who + ': span is not the height', d)
        h = O['Hair_Short']; hv = key(h, n); t = BVHTree.FromPolygons([tuple(x) for x in hv], [tuple(p.vertices) for p in h.data.polygons]); line = {i for p, x in zip(m.polygons, m.attributes['region'].data) if x.value != 1 for i in p.vertices}; N = np.zeros_like(v); [np.add.at(N, q[:, k], n1 + n2) for k in range(4)]; N /= np.linalg.norm(N, axis=1, keepdims=True).clip(1e-12)
        d['scalp_through_hair'] = sum(t.ray_cast(Vector(v[i] + N[i] * 1e-5), Vector(N[i]), .03)[0] is None and t.ray_cast(Vector(v[i] - N[i] * 1e-5), Vector(-N[i]), .006)[0] is not None for i in G['Part_Scalp'] if i not in line); want(not d['scalp_through_hair'], who + ' scalp through hair', d['scalp_through_hair']); out[who] = d
    a, c = key(BODY, 'Basis'), key(BODY, 'Body_Female'); hand = np.unique(q[mi == 3]); off = [float(abs(((c - a)[i, 0] * np.sign(a[i, 0])).mean()) * 1000) for x in np.arange(.70, .86, .03) for i in [hand[abs(abs(a[hand, 0]) - x) < .02]]]; out['woman_beside_her_finger_joints_mm'] = round(max(off), 2); want(max(off) < 1.5, 'the hand of the woman lies beside the bones', off)
    out['uv'] = texture_places(BODY); want(out['uv']['shared'] < .004 and not out['uv']['outside'], 'texture layout', out['uv']); out['weights'] = {}
    for o in list(bpy.data.collections['Character'].objects) + [O['Body_LOD1']]:
        if o.type != 'MESH': continue
        w = out['weights'][o.name] = weights(o); want(max(w['bones_per_corner']) <= 4 and 0 not in w['bones_per_corner'] and w['worst_sum_error'] < 1e-3 and not w['not_deforming'], 'weights of ' + o.name, w); want(o.matrix_world.is_identity, 'transform of ' + o.name)
    B = ARM.data.bones; out['bones'] = dict(all=len(B), deforming=sum(b.use_deform for b in B)); want(all(s in B for s in rig.SOCKETS), 'sockets'); side = [b.name for b in B if b.name.endswith('L') and b.name[:-1] + 'R' in B]; w = max((B[n].head_local * 1 - Vector((-B[n[:-1] + 'R'].head_local.x, *B[n[:-1] + 'R'].head_local.yz))).length for n in side); out['skeleton_mirror_mm'] = round(w * 1000, 4); want(w < 1e-4, 'skeleton is not symmetric', w)
def clips():
    feet = {S: np.array([i for p in BODY.data.polygons if p.material_index == 5 for i in p.vertices if BODY.data.vertices[i].co.x * s > 0]) for S, s in (('L', 1), ('R', -1))}; feet = {k: np.unique(v) for k, v in feet.items()}; P = ARM.pose.bones; pos = lambda n: np.array(P[n].matrix.translation)
    for o in O:
        if o.type == 'MESH' and o is not BODY: o.hide_viewport = True
    for a in sorted(bpy.data.actions, key=lambda a: a.name):
        N = int(a.frame_end); r = out[a.name] = dict(pictures=N); body = not a.get('layer') and not a.get('first_person')
        play(a.name, 0); first = {b.name: b.matrix.copy() for b in P}; play(a.name, N); last = {b.name: b.matrix.copy() for b in P}
        if a['loop']:
            shift = np.array(last['root'].translation - first['root'].translation); d = max(np.linalg.norm(np.array(last[n].translation - first[n].translation) - shift) for n in first); r['loop_gap_mm'] = round(d * 1000, 3); want(d < 5e-4, a.name + ' does not close', d)
        bend = 0.
        for t in range(0, N + 1, 1 if N < 50 else 5):
            play(a.name, t)
            for S in 'LR': bend = max(bend, math.degrees((P['hand' + S].matrix.to_3x3().col[1]).angle(P['hand' + S].matrix.translation - P['fore' + S].matrix.translation)))
        r['wrist_degrees'] = round(bend); want(bend < 41 and (bend < 30 or 'Hold' not in a.name), a.name + ' bends the wrist', bend)
        if body:
            for who, val in SHAPES:
                shape(val); low, slide, stand, prev = 9, 0., 0, {}; rm = a.get('root_motion'); v0 = 0 if rm else a.get('ground_speed', 0) / 30
                for t in range(N + 1):
                    play(a.name, t); v = seen(BODY)
                    for S in 'LR':
                        f = v[feet[S]]; low = min(low, f[:, 2].min()); down = f[:, 2] < .003
                        if S in prev and prev[S][1].any():
                            both = down & prev[S][1]
                            if both.sum() > 12: d = (f - prev[S][0])[both][:, :2] - [0, v0]; slide = max(slide, float(np.linalg.norm(np.median(d, 0)))); stand += 1
                        prev[S] = (f, down)
                r[who] = dict(lowest_mm=round(low * 1000, 1), slide_mm_per_picture=round(slide * 1000, 2), planted=stand); want(low > -.012, a.name + ' %s sinks into the floor' % who, low); want(slide < .0025 or a.name == 'Jump_Airborne', a.name + ' %s slides' % who, slide)                 # Jump_Airborne itself stays at the floor while in the air, the game lifts it
            shape(0)
    # the same pose by IK as by the keys
    worst = 0
    for n, t in (('Run_Stride', 4), ('Crouch_Idle', 10), ('Swing_Reach', 13), ('Idle_Ready', 20), ('Jump_Airborne', 19)):
        play(n, t); bpy.context.view_layer.update(); a = {b: P[b].matrix.copy() for b in ('handL', 'handR', 'footL', 'footR', 'foreL', 'foreR', 'shinL', 'shinR')}
        for k in ('IK_hand_L', 'IK_hand_R', 'IK_foot_L', 'IK_foot_R'): ARM[k] = 1.
        ARM.update_tag(); bpy.context.scene.frame_set(t); bpy.context.view_layer.update(); w = max((P[b].matrix.translation - a[b].translation).length for b in a); worst = max(worst, w); [ARM.__setitem__(k, 0.) for k in ('IK_hand_L', 'IK_hand_R', 'IK_foot_L', 'IK_foot_R')]; ARM.update_tag()
    out['ik_differs_mm'] = round(worst * 1000, 3); want(worst < .003, 'IK gives another pose', worst); arm = bpy.data.actions
    for n in ('Hold_TwoHanded', 'Hold_Polearm', '1P_Hold_TwoHanded', '1P_Hold_Polearm'): play(n, 0); d = (P['handL'].matrix.translation - P['ik_grip_L'].matrix.translation).length; g = (P['grip_socket_L'].matrix.translation - P['grip_socket_R'].matrix.translation).normalized(); off = math.degrees(g.angle(-P['grip_socket_R'].matrix.to_3x3().col[2])); out[n]['second_hand'] = dict(off_mm=round(d * 1000, 2), beside_the_shaft_degrees=round(off, 2)); want(d < .002 and off < 1.5, n + ' second hand is off the weapon', (d, off))
    play('Hold_PalmUp', 0); d = P['float_socket_R'].matrix; palm = (d.translation - P['handR'].matrix.translation).length; out['Hold_PalmUp']['float_up'] = round(d.to_3x3().col[1].z, 3); want(d.to_3x3().col[1].z > .95, 'palm is not up', d.to_3x3().col[1].z)
def read(path): b = open(path, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; return json.loads(b[20:20 + n]), len(b)
def glb():
    X = os.path.join(ART, 'export'); info = {}; files = [os.path.join(X, f) for f in ('player_character.glb', 'player_character_lod1.glb')] + sorted(os.path.join(X, 'gear', f) for f in os.listdir(os.path.join(X, 'gear')) if f.endswith('.glb')); joints = None
    for f in files:
        j, size = read(f); nodes = j['nodes']; r = out[os.path.basename(f)] = dict(mb=round(size / 1e6, 2), triangles=sum(j['accessors'][p['indices']]['count'] // 3 for m in j['meshes'] for p in m['primitives']), corners=sum(j['accessors'][p['attributes']['POSITION']]['count'] for m in j['meshes'] for p in m['primitives']), joints=[len(s['joints']) for s in j.get('skins', [])], morphs=sorted({n for m in j['meshes'] for n in m.get('extras', {}).get('targetNames', [])}), clips=len(j.get('animations', [])), pictures=len(j.get('images', [])))
        for m in j['meshes']:
            for p in m['primitives']: want({'POSITION', 'NORMAL'} <= set(p['attributes']) and ('JOINTS_1' not in p['attributes']), os.path.basename(f) + ' attributes', list(p['attributes']))
        names = {nodes[i]['name'] for s in j.get('skins', []) for i in s['joints']}; joints = joints or names; want(names == joints, os.path.basename(f) + ': another skeleton', sorted(names ^ joints)); want(not [n['name'] for n in nodes if 'mesh' in n and any(abs(x - y) > 1e-6 for x, y in zip(n.get('scale', (1, 1, 1)), (1, 1, 1)))], 'scale in ' + f)
        if f == files[0]:
            have = {n['name'] for n in nodes}; want(set(rig.SOCKETS) <= have, 'sockets in the GLB', set(rig.SOCKETS) - have); bm = next(m for m in j['meshes'] if m['name'].startswith('Body')); r['regions'] = [j['materials'][p['material']]['name'] for p in bm['primitives']]; want(sorted(r['regions']) == sorted(SLOTS), 'regions in the GLB', r['regions']); want(r['morphs'] == ['Body_Female'], 'morph'); want({a['name'] for a in j['animations']} == {a.name for a in bpy.data.actions}, 'clips in the GLB', len(j['animations']))
    # read back and laid over the original
    tests = [(None, 0, 0), (None, 0, 1), ('Run_Stride', 4, 0), ('Crouch_Idle', 10, 1), ('Hold_Staff', 0, 0), ('1P_Hold_TwoHanded', 0, 1), ('Jump_Airborne', 19, 1)]; A = []
    for c, t, s in tests:
        shape(s); ARM.data.pose_position = 'REST'; c and play(c, t); [setattr(b, 'matrix_basis', Matrix.Identity(4)) for b in ARM.pose.bones] if not c else None; bpy.context.view_layer.update(); A.append((seen(BODY), {n: ARM.matrix_world @ ARM.pose.bones[n].matrix for n in rig.SOCKETS}))
    acts = {a.name: a for a in bpy.data.actions}; [setattr(a, 'name', 'old ' + n) for n, a in acts.items()]; old = set(O); bpy.ops.import_scene.gltf(filepath=files[0], bone_heuristic='BLENDER'); new = [o for o in O if o not in old]; arm = next(o for o in new if o.type == 'ARMATURE'); body = next(o for o in new if o.type == 'MESH' and o.name.startswith('Body')); worst, sock = [], []
    for (c, t, s), (v, so) in zip(tests, A):
        body.data.shape_keys.key_blocks['Body_Female'].value = s; arm.data.pose_position = 'REST'; c and play(c, t, arm); w = seen(body); k = KDTree(len(v)); [k.insert(p, i) for i, p in enumerate(v)]; k.balance(); worst.append(round(max(k.find(p)[2] for p in w) * 1000, 3)); M = {n: arm.matrix_world @ arm.pose.bones[n].matrix for n in so}; sock.append(round(max((M[n].translation - so[n].translation).length for n in so) * 1000, 3))
    out['read_back_differs_mm'] = dict(zip(['%s %s' % (c or 'T-pose', 'woman' if s else 'man') for c, t, s in tests], worst)); out['sockets_differ_mm'] = sock; want(max(worst) < .2 and max(sock) < .2, 'the GLB shows another shape', (worst, sock))
    # axes in the file itself: shaft of a weapon along +Z of grip_socket_R, in T-pose
    j, _ = read(files[0]); nodes = j['nodes']; par = {c: i for i, n in enumerate(nodes) for c in n.get('children', [])}
    def world(i):
        m = Matrix.Identity(4)
        while i is not None: n = nodes[i]; q = n.get('rotation', (0, 0, 0, 1)); from mathutils import Quaternion; m = Matrix.LocRotScale(Vector(n.get('translation', (0, 0, 0))), Quaternion((q[3], *q[:3])), Vector(n.get('scale', (1, 1, 1)))) @ m; i = par.get(i)
        return m
    at = {n['name']: world(i) for i, n in enumerate(nodes) if n.get('name') in rig.SOCKETS + ('handR', 'handL', 'head')}; out['axes'] = {n: dict(at=[round(x, 3) for x in at[n].translation], x=[round(x, 2) for x in at[n].col[0][:3]], y=[round(x, 2) for x in at[n].col[1][:3]], z=[round(x, 2) for x in at[n].col[2][:3]]) for n in ('grip_socket_R', 'grip_socket_L', 'float_socket_R', 'Head', 'Belt')}; want(at['grip_socket_R'].translation.x < -.5 and at['Head'].translation.y > 1.4 and at['grip_socket_L'].translation.x > .5, 'axes', out['axes'])
if __name__ == '__main__':
    part = sys.argv[sys.argv.index('--') + 1]; ARM.data.pose_position = 'REST'; dict(mesh=mesh, clips=clips, glb=glb)[part](); print('CHECK', part, json.dumps(out, default=str)); print('FAIL' if fail else 'PASS', part, fail)
