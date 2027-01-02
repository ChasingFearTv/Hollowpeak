"""Builds the player character in Blender:
   blender --background --factory-startup --python art/player_character/scripts/build_character.py -- <folder for the .npz the painter reads>
Writes art/player_character/player_character.blend: ONE body in the shape of the man, the shape key Body_Female turns it into the woman (same corners, same order), six
materials for the six regions that can be hidden, hair, eyes, belt and bands with the same shape key, and the skeleton of rig.py with the weights. make.sh then paints
the textures and adds the animations.
Blender axes: Z up, the character looks along -Y, its left is +X, soles on Z = 0, metres. The glTF export (+Y up) turns that into the axes of the game: Y up,
looking along +Z, left at +X. The body stands in the T-pose of sheet 2."""
import bpy, bmesh, os, sys, math, importlib, random, json
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import cage, forms, rig; G = cage; F = forms
ART = os.path.dirname(HERE); PX = cage.PX; TEX = os.path.join(ART, 'textures')
def B(p): p = np.asarray(p, float); return np.stack([p[..., 0], -p[..., 1], p[..., 2] + G.LIFT], -1) * PX      # sheet to Blender
def U(v): return np.stack([v[..., 0] / PX, -v[..., 1] / PX, v[..., 2] / PX - G.LIFT], -1)                      # and back

SLOTS = ['body_head', 'body_torso', 'body_arms', 'body_hands', 'body_legs', 'body_feet']      # cut at the neck, the shoulders, the waist belt, the wrist bands and the ankle bands
SLOT = {G.HEAD: 0, G.SCALP: 0, G.EAR: 0, G.LIPS: 0, G.MOUTH: 0, G.NECK: 0, G.CHEST: 1, G.TANK: 1, G.SHORTS: 4, G.ARM: 2, G.HAND: 3, G.LEG: 4, G.FOOT: 5}
HEADS = (G.HEAD, G.SCALP, G.EAR, G.LIPS, G.MOUTH)
PARTS = {'Part_Head': HEADS, 'Part_Neck': (G.NECK,), 'Hide_1P_Head': HEADS + (G.NECK,), 'Part_Scalp': (G.SCALP,), 'Part_Torso': (G.CHEST, G.TANK), 'Part_Hips': (G.SHORTS,), 'Part_Arm': (G.ARM,), 'Part_Hand': (G.HAND,), 'Part_Leg': (G.LEG,), 'Part_Foot': (G.FOOT,)}
FAMILY = {G.HEAD: 0, G.SCALP: 0, G.EAR: 0, G.LIPS: 0, G.MOUTH: 0, G.NECK: 0, G.CHEST: 1, G.TANK: 1, G.SHORTS: 2, G.ARM: 3, G.HAND: 4, G.LEG: 5, G.FOOT: 6}
SEAMS = {(0, 1): 'Seam_Neck', (1, 2): 'Seam_Waist', (1, 3): 'Seam_Armhole', (3, 4): 'Seam_Wrist', (2, 5): 'Seam_Hem', (5, 6): 'Seam_Ankle'}
DENSE = {'face': 2.0, 'ear*': 1.3, 'hand_back*': 1.5, 'palm*': 1.35, 'scalp': .6, 'mouth': .5, 'sole*': .75, 'neck_front': 1.15}

def picture(file, data):
    """A texture of the project; an empty one is put there until the painter has run."""
    p = os.path.join(TEX, file); k = bpy.data.images.get(file)
    if k: return k
    if not os.path.exists(p): os.makedirs(TEX, exist_ok=True); im = bpy.data.images.new('empty', 8, 8); im.filepath_raw = p; im.file_format = 'PNG'; im.save(); bpy.data.images.remove(im)
    im = bpy.data.images.load(p); im.name = file
    if data: im.colorspace_settings.name = 'Non-Color'
    return im
def material(name, base=None, normal=None, orm=None, color=(1, 1, 1, 1), rough=.7, metal=0.):
    m = bpy.data.materials.get(name)
    if m: return m
    m = bpy.data.materials.new(name); m.diffuse_color = color
    if not m.node_tree: m.use_nodes = True
    t = m.node_tree; b = next(x for x in t.nodes if x.type == 'BSDF_PRINCIPLED'); b.inputs['Base Color'].default_value = color; b.inputs['Roughness'].default_value = rough; b.inputs['Metallic'].default_value = metal
    def tex(f, data, y): n = t.nodes.new('ShaderNodeTexImage'); n.image = picture(f, data); n.location = (-700, y); return n
    if base: t.links.new(tex(base, False, 300).outputs['Color'], b.inputs['Base Color'])
    if orm: s = t.nodes.new('ShaderNodeSeparateColor'); s.location = (-350, 0); t.links.new(tex(orm, True, 0).outputs['Color'], s.inputs[0]); t.links.new(s.outputs['Green'], b.inputs['Roughness']); t.links.new(s.outputs['Blue'], b.inputs['Metallic'])
    if normal: n = t.nodes.new('ShaderNodeNormalMap'); n.location = (-350, -300); t.links.new(tex(normal, True, -300).outputs['Color'], n.inputs['Color']); t.links.new(n.outputs['Normal'], b.inputs['Normal'])
    return m
def lin(h): return tuple((lambda x: x / 12.92 if x < .04045 else ((x + .055) / 1.055) ** 2.4)(int(h[i:i + 2], 16) / 255) for i in (0, 2, 4)) + (1,)
def gear(n):
    return {'Hair': lambda: material('HP_Hair', 'hair_basecolor.png', 'hair_normal.png', rough=.62), 'Hair_Under': lambda: material('HP_Hair_Under', color=lin('A08B71'), rough=.8), 'Eye': lambda: material('HP_Eye', 'eye_basecolor.png', rough=.18), 'Brows': lambda: material('HP_Brows', color=lin('5A4637'), rough=.8), 'Lashes': lambda: material('HP_Lashes', color=lin('2C1F1A'), rough=.7),
            'Leather': lambda: material('HP_Leather', 'leather_basecolor.png', 'leather_normal.png', rough=.58), 'Leather_Dark': lambda: material('HP_Leather_Dark', color=lin('2A1810'), rough=.8), 'Metal': lambda: material('HP_Metal_Buckle', color=lin('B59A62'), rough=.34, metal=.9)}[n]()

def mesh(name, v, f, mats, index, col, uv=None, smooth=True, normals=None, sharp=None, fix=False, crease=None):
    m = bpy.data.meshes.new(name); m.from_pydata([tuple(map(float, p)) for p in v], [], [tuple(map(int, q)) for q in f])
    for x in mats: m.materials.append(x)
    m.polygons.foreach_set('material_index', np.asarray(index, np.int32) if np.ndim(index) else np.full(len(f), index, np.int32)); m.polygons.foreach_set('use_smooth', np.full(len(f), smooth))
    if uv is not None: m.uv_layers.new(name='UVMap').data.foreach_set('uv', np.asarray(uv, np.float32).ravel())
    if fix: b = bmesh.new(); b.from_mesh(m); bmesh.ops.recalc_face_normals(b, faces=b.faces); b.to_mesh(m); b.free()
    m.update()
    if sharp: m.set_sharp_from_angle(angle=math.radians(sharp))
    if crease: e = {tuple(sorted(x)) for x in crease}; m.attributes.new('sharp_edge', 'BOOLEAN', 'EDGE').data.foreach_set('value', [x.key in e for x in m.edges])
    if normals is not None: m.normals_split_custom_set_from_vertices([tuple(map(float, x)) for x in normals])
    o = bpy.data.objects.new(name, m); col.objects.link(o); return o
def arrays(m): v = np.empty(len(m.vertices) * 3); m.vertices.foreach_get('co', v); q = np.empty(len(m.loops), np.int32); m.loops.foreach_get('vertex_index', q); assert len(q) == 4 * len(m.polygons); return v.reshape(-1, 3), q.reshape(-1, 4)
def normals(v, q):
    n = np.cross(v[q[:, 2]] - v[q[:, 0]], v[q[:, 3]] - v[q[:, 1]]); o = np.zeros_like(v)
    for k in range(4): np.add.at(o, q[:, k], n)
    return o / (np.linalg.norm(o, axis=1)[:, None] + 1e-12)

def layout(P, Q, chart, names):
    """One place on the texture for every piece of the surface. Both bodies use the layout of the man, so that clothes and paint fit either."""
    o = mesh('layout', P, Q, [], 0, bpy.context.scene.collection); m = o.data; m.uv_layers.new(name='UVMap'); seen = {}
    for p, c in zip(m.polygons, chart):
        for k in p.edge_keys: seen.setdefault(k, set()).add(int(c))
    for e in m.edges: e.use_seam = len(seen[e.key]) > 1
    vl = bpy.context.view_layer; vl.objects.active = o; o.select_set(True); bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.uv.select_all(action='SELECT'); bpy.ops.uv.unwrap(method='ANGLE_BASED', margin=.002); bpy.ops.uv.average_islands_scale(); bpy.ops.object.mode_set(mode='OBJECT')
    uv = np.empty(len(m.loops) * 2, np.float32); m.uv_layers[0].data.foreach_get('uv', uv); uv = uv.reshape(-1, 4, 2)
    for i, n in enumerate(names): s = chart == i; k = DENSE.get(n.rstrip('LR') if '*' in n else n, 1.); mid = uv[s].mean((0, 1)); uv[s] = (uv[s] - mid) * k + mid
    m.uv_layers[0].data.foreach_set('uv', uv.ravel()); bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.uv.select_all(action='SELECT'); bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method='FRACTION', margin=.004, shape_method='CONCAVE'); bpy.ops.object.mode_set(mode='OBJECT')
    uv = np.empty(len(m.loops) * 2, np.float32); m.uv_layers[0].data.foreach_get('uv', uv); bpy.data.objects.remove(o); bpy.data.meshes.remove(m); return uv.reshape(-1, 4, 2)

def finer(X, Q, levels, uv=None, ints=None):
    """Catmull-Clark on any three numbers of the corners."""
    o = mesh('tmp', X, Q, [], 0, bpy.context.scene.collection, uv=uv)
    for n, a in (ints or {}).items(): o.data.attributes.new(n, 'INT', 'FACE').data.foreach_set('value', np.asarray(a, np.int32))
    s = o.modifiers.new('s', 'SUBSURF'); s.levels = s.render_levels = levels; e = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get())); v, q = arrays(e); out = [v, q]
    if uv is not None: w = np.empty(len(e.loops) * 2, np.float32); e.uv_layers[0].data.foreach_get('uv', w); out.append(w.reshape(-1, 4, 2))
    for n in (ints or {}): w = np.empty(len(q), np.int32); e.attributes[n].data.foreach_get('value', w); out.append(w)
    bpy.data.objects.remove(o); bpy.data.meshes.remove(e); return out

def body(who, col, uv0, Q0, levels, name):
    fem = G.FEM(who); b, d = G.build(who), G.build(who, False); P, D = G.fit(b['v'], b['q']), G.fit(d['v'], d['q'])
    if Q0 is None: t = mesh('t', B(P), b['q'], [], 0, col, fix=True); Q0 = arrays(t.data)[1].copy(); bpy.data.objects.remove(t); uv0 = layout(B(P), Q0, b['chart'], b['charts'])
    v, q, uv, r, ch, dg = finer(B(P), Q0, levels, uv0, dict(region=b['region'], chart=b['chart'], digit=b['digit'])); sh = U(finer(B(D), Q0, levels)[0]); loc, fin = finer(b['loc'][:, :3], Q0, levels)[0], finer(b['loc'][:, 3:], Q0, levels)[0]
    mid = sh[q].mean(1); r[(r == G.SCALP) & (mid[:, 1] > 19.5) & (mid[:, 2] < 532)] = G.HEAD
    n, ns = normals(v, q), normals(B(sh), q); ns = ns * [1, -1, 1]; rv, dv = np.zeros(len(v), int), np.zeros(len(v), int)
    for k in range(4): np.maximum.at(rv, q[:, k], r); np.maximum.at(dv, q[:, k], dg)
    high = (F.big(sh, ns, loc, fin, rv, dv, fem) * PX)[:, None]
    # cloth lies on the skin: its surface stands off a little and ends in a hem that goes down to the skin
    cloth = np.isin(r, (G.TANK, G.SHORTS)); inc, ins = np.zeros(len(v), bool), np.zeros(len(v), bool); inc[q[cloth]] = True; ins[q[~cloth]] = True; rim = np.flatnonzero(inc & ins); new = np.full(len(v), -1); new[rim] = len(v) + np.arange(len(rim)); thick = 1.35 * PX
    only = inc & ~ins
    def dressed(v): n = normals(v, q); base = v + n * high; w = base.copy(); w[only] += n[only] * thick; return np.concatenate([w, base[rim] + n[rim] * thick]), base
    w, base = dressed(v); rest = dressed(B(sh))[0]; q2 = q.copy(); c = q[cloth]; q2[cloth] = np.where(new[c] >= 0, new[c], c); skin = {}
    for f, x in zip(q[~cloth].tolist(), r[~cloth]):
        for k in range(4): skin[tuple(sorted((f[k], f[(k + 1) % 4])))] = int(x)
    hem, hr, hu, hc, rims = [], [], [], [], []
    for f, t, x, cc in zip(q[cloth].tolist(), uv[cloth], r[cloth], ch[cloth]):
        for k in range(4):
            i, j = f[k], f[(k + 1) % 4]; s = skin.get(tuple(sorted((i, j))))
            if s is None: continue
            a, e, a2, e2 = t[k], t[(k + 1) % 4], t[(k + 3) % 4], t[(k + 2) % 4]; hem.append((i, j, new[j], new[i])); hr.append(x); hc.append(cc); hu.append((a + (a - a2) * .3, e + (e - e2) * .3, e, a)); rims.append(np.concatenate([sh[i], sh[j], [0 if s == G.CHEST else 1 if s == G.ARM else 2]]))
    f = np.concatenate([q2, np.array(hem)]); r = np.concatenate([r, hr]); uv = np.concatenate([uv, np.array(hu)]); ch = np.concatenate([ch, hc]); dg = np.concatenate([dg, np.zeros(len(hem), int)])
    for z in ('sh', 'ns', 'loc', 'fin'): pass
    sh, ns, loc, fin = (np.concatenate([z, z[rim]]) for z in (sh, ns, loc, fin)); tex = ['body_%s_%s.png' % (who, k) for k in ('basecolor', 'normal', 'orm')]
    o = mesh(name, w, f, [material(s, *tex) for s in SLOTS], [SLOT[x] for x in r], col, uv=uv, crease=[(a, b) for a, b, *_ in hem]); m = o.data; m.attributes.new('region', 'INT', 'FACE').data.foreach_set('value', r.astype(np.int32)); x = w[:, 0]
    def group(g, ids): g = o.vertex_groups.new(name=g); g.add([int(i) for i in ids], 1, 'REPLACE')
    def sides(g, ids): group(g + '_L', ids[x[ids] > 0]); group(g + '_R', ids[x[ids] < 0])
    for g, regs in PARTS.items(): (sides if g in ('Part_Arm', 'Part_Hand', 'Part_Leg', 'Part_Foot') else group)(g, np.unique(f[np.isin(r, regs)]))
    key, got = {}, {}
    for face, x_ in zip(f.tolist(), r):
        for k in range(4): key.setdefault(tuple(sorted((face[k], face[(k + 1) % 4]))), []).append(FAMILY[int(x_)])
    at = m.attributes.new('swap_seam', 'BOOLEAN', 'EDGE'); flag = np.zeros(len(m.edges), bool)
    for e in m.edges:
        k = tuple(sorted(set(key[tuple(sorted(e.vertices))])))
        if len(k) == 2: flag[e.index] = True; got.setdefault(SEAMS[k], set()).update(e.vertices)
    at.data.foreach_set('value', flag)
    for g in sorted(got): (group if g in ('Seam_Neck', 'Seam_Waist') else sides)(g, np.array(sorted(got[g])))
    return dict(o=o, v=w, q=f, r=r, uv=uv, chart=ch, digit=dg, sheet=sh, normal=ns, loc=loc, fin=fin, rims=np.array(rims), rest=rest, rim=rim, under=(base, q), cage=b, place=P, stance=D), uv0, Q0

def hair(who, body, col):
    """Short cropped hair in layers of pointed clumps that follow the head from the crown. The scalp below stays whole and round, for other hair and for helmets."""
    rnd = random.Random(11); v, q = body['under']; r = body['r'][:len(q)]; skin = BVHTree.FromPolygons([tuple(x) for x in v], [tuple(x) for x in q.tolist()]); n = normals(v, q); s = np.flatnonzero(r == G.SCALP); used, g = np.unique(q[s], return_inverse=True); g = g.reshape(-1, 4); rim = np.zeros(len(v), bool); rim[q[r != G.SCALP]] = True
    P, N, Fc, T, M = [], [], [], [], []; off = np.where(rim[used], .12, .45); P += list(v[used] + n[used] * (off * PX)[:, None]); N += list(n[used]); Fc += g.tolist(); M += [0] * len(g); T += [[(0, 0)] * 4] * len(g)
    crown = np.array([-2.5, -15, 556.]); cent = U(v[q[s]].mean(1)); cn = n[q[s]].mean(1); area = np.linalg.norm(np.cross(v[q[s, 2]] - v[q[s, 0]], v[q[s, 3]] - v[q[s, 1]]), axis=1); order = list(range(len(s))); rnd.shuffle(order); picked = []
    rimpts = U(v[used][rim[used]]); cand = []
    for i in order: cand.append((cent[i], cn[i], float(np.min(np.linalg.norm(rimpts - cent[i], axis=1)))))
    for p, nn, d in cand:
        gap = 2.5 if d < 7 else 4.1
        if all((p - z[0]) @ (p - z[0]) > gap * gap for z in picked): picked.append((p, nn, d))
    picked.sort(key=lambda z: z[0][2])
    for p, nn, d in picked:
        x, f, h = p; top = F.smooth(526, 546, h); radial = np.array([(x - crown[0]) * 1.0, (f - crown[1]) * 1.0 + 2, -8.]); radial /= np.linalg.norm(radial); down = np.array([-.10 * np.sign(x) * (h < 490), .30 if f > 12 else -.38, -1.]); dr = radial * top + down / np.linalg.norm(down) * (1 - top); dr += np.array([rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)]) * .15; dr /= np.linalg.norm(dr); front = d < 6 and f > 15 and h > 528; burn = f > 2 and h < 516
        long = rnd.uniform(15, 21) if d > 9 else rnd.uniform(7.5, 9.5); wide = rnd.uniform(3.2, 4.4) if d > 7 else rnd.uniform(2.2, 3); lift = rnd.uniform(1.6, 2.1) * (.62 if h < 500 else .8 if h < 525 else 1); tip = .45 if d < 9 else .55 + .25 * rnd.random()
        if -13 < f < 6 and h < 521 and abs(x) > 24: long, lift = 4.2, 1.1
        if front: long, lift = rnd.uniform(5.6, 8.2), 1.5
        if burn: long, wide, lift = rnd.uniform(7, 9), 2.3, 1.0
        if h < 490: long, lift = rnd.uniform(5, 7), .9
        tuft = d > 9 and top > .75 and f < 2 and rnd.random() < .16
        if tuft: tip, long, wide = rnd.uniform(3.0, 4.4), long * .85, 2.6
        steps = 5; at = Vector(B(p)); way = Vector((dr[0], -dr[1], dr[2])); tile = rnd.randrange(4); b0 = len(P); flip = rnd.random() < .5
        for k in range(steps):
            t = k / (steps - 1); hit, hn, *_ = skin.find_nearest(at); way = (way - hn * way.dot(hn)).normalized(); side = hn.cross(way).normalized(); up = (.55 + (lift - .55) * math.sin(min(1, t * 2.2) * math.pi / 2)) * (1 - t ** 2) + tip * t ** 2; wd = wide * (.62 + .5 * math.sin(t * 2.2)) * (1 - t ** 2.4) + .07; mid = hit + hn * up * PX
            for e, y in ((-1, -.55), (0, .28), (1, -.55)): P.append(np.array(mid + side * (e * wd * PX) + hn * (y * min(1, wd / 1.6) * PX))); N.append(np.array((hn + side * (e * .12) + way * (.10 * t)).normalized()))
            at = hit + way * (long / (steps - 1) * PX)
        if tuft:                                   # an underside, as its end stands off the head
            for k in range(1, steps - 1): z = b0 + k * 3; Fc.append((z + 2, z, z + 3, z + 5)); M.append(1); T.append([(tile / 4 + .02, .6), (tile / 4 + .2, .6), (tile / 4 + .2, .3), (tile / 4 + .02, .3)])
        for k in range(steps - 1):
            for e in (0, 1):
                a = b0 + k * 3 + e; Fc.append((a, a + 1, a + 4, a + 3)); M.append(1); uu = lambda e_: (tile + .04 + .92 * ((1 - e_ / 2) if flip else e_ / 2)) / 4; T.append([(uu(e), 1 - k / 4), (uu(e + 1), 1 - k / 4), (uu(e + 1), 1 - (k + 1) / 4), (uu(e), 1 - (k + 1) / 4)])
    # every clump looks outwards
    P, N = np.array(P), np.array(N); Fc = np.array(Fc); nn = np.cross(P[Fc[:, 2]] - P[Fc[:, 0]], P[Fc[:, 3]] - P[Fc[:, 1]]); bad = (nn * N[Fc].mean(1)).sum(1) < 0; bad ^= np.array([len(set(x % 3 for x in (q - len(used)))) == 2 and abs(q[0] - q[1]) == 2 for q in Fc]); T = np.array(T, float); Fc[bad] = Fc[bad][:, ::-1]; T[bad] = T[bad][:, ::-1]
    o = mesh('Hair_Short_' + who.capitalize(), P, Fc, [gear('Hair_Under'), gear('Hair')], M, col, uv=T, normals=N); o.vertex_groups.new(name='Hide_1P_Head').add(list(range(len(P))), 1, 'REPLACE'); return o

def eyes(who, col):
    v, f, t = [], [], []; M = G.eye_mid(); R = G.EYE_R; N = 24; big = 1.04 if G.FEM(who) else 1
    for s in (1, -1):
        def at(x, y): X = G.EYE_AT[0] + s * x; return B((s * X, M[1] + math.sqrt(R * R - (X - M[0]) ** 2 - y * y), M[2] + y))
        K = 8; b = len(v); w = 8.5
        for i in range(K + 1):
            for j in range(K + 1):
                a, c = (j / K * 2 - 1), (i / K * 2 - 1); x, y = a * math.sqrt(1 - c * c / 2) * w, c * math.sqrt(1 - a * a / 2) * w; v.append(at(x, y * .8)); t.append((.5 + x / 18 / big, .5 + (y * .8 - .1) / 18 / big))
        for i in range(K):
            for j in range(K): a = b + i * (K + 1) + j; f.append((a, a + 1, a + K + 2, a + K + 1))
    o = mesh('Eyes_' + who.capitalize(), v, f, [gear('Eye')], 0, col, uv=[t[i] for q in f for i in q])
    for s, n in ((1, 'L'), (-1, 'R')): o.vertex_groups.new(name='Eye_' + n).add([i for i, p in enumerate(v) if p[0] * s > 0], 1, 'REPLACE')
    o.vertex_groups.new(name='Hide_1P_Head').add(list(range(len(v))), 1, 'REPLACE'); return o

def face_lines(who, tree, col):
    """Eyebrows and the line of the upper lid, as thin bodies of their own on the face: crisp at any distance, and free to move with an expression."""
    fem = G.FEM(who); v, f, mi = [], [], []
    def on(x, h, up): hit, n, *_ = tree.ray_cast(Vector(B((x, 90, h)).tolist()), Vector((0, 1, 0))); return np.array(hit) + np.array([0, -up * PX, 0])
    brow = [(7.2, 514.2, .8), (8.6, 514.7, 1.65), (12, 516.0, 1.65), (16, 517.2, 1.45), (20, 517.6, 1.1), (23, 516.9, .7), (25.6, 515.5, .1)]
    if fem: brow = [(7.8, 515.2, .6), (9.2, 515.7, 1.25), (12.5, 516.9, 1.25), (16.3, 518.1, 1.1), (20.3, 518.5, .85), (23.3, 517.7, .5), (25.7, 516.3, .08)]
    brow = F.curve(brow, 3)
    for s in (1, -1):
        b = len(v); n = len(brow)
        for x, h, w in brow:
            for d, u in ((w, .25), (w * .2, .95), (-w, .25)): v.append(on(s * x, h + d, u))
        for i in range(n - 1):
            for j in (0, 1): q = (b + i * 3 + j, b + i * 3 + j + 1, b + i * 3 + j + 4, b + i * 3 + j + 3); f.append(q if s > 0 else q[::-1]); mi.append(0)
    E = G.EYE * ([1.06, 1.05] if fem else [1, 1]) * 1.04 + G.EYE_AT; M = G.eye_mid(); lid = [(E[i][0], E[i][1], w) for i, w in ((11, .12), (10, .45), (9, .8), (8, 1.0), (7, 1.1), (6, 1.15), (5, .9))] + [(E[5][0] + (1.9 if fem else .7), E[5][1] + (1.7 if fem else .1), .1)]; lid = F.curve(lid, 3)
    for s in (1, -1):
        b = len(v)
        for x, h, w in lid:
            d = min(G.EYE_R, math.hypot(x - G.EYE_X, h - G.EYE_AT[1])); y = M[1] + math.sqrt((G.EYE_R + 1.35) ** 2 - d * d)
            for dh, u in ((w * 1.15, -.5), (w * .3, .55), (-w * .55, -.3)): v.append(B((s * x, y + u, h + dh)))
        for i in range(len(lid) - 1):
            for j in (0, 1): q = (b + i * 3 + j, b + i * 3 + j + 1, b + i * 3 + j + 4, b + i * 3 + j + 3); f.append(q if s > 0 else q[::-1]); mi.append(1)
    o = mesh('Brows_Lashes_' + who.capitalize(), v, f, [gear('Brows'), gear('Lashes')], mi, col); o.vertex_groups.new(name='Hide_1P_Head').add(list(range(len(v))), 1, 'REPLACE'); return o

class Made:
    def __init__(s): s.v, s.f, s.t, s.m = [], [], [], []
    def face(s, q, uv, m): s.f.append(tuple(q)); s.t.append(uv); s.m.append(m)
def strap(M, tree, mid, axis, half, off, thick, n, m, arc=None, point=False, wraps=6, front=(0, -1, 0)):
    """A band around whatever the ray from mid hits first; arc: only from one angle to another (degrees, to the left), point: with the tip of a belt."""
    ax = Vector(axis).normalized(); a = (Vector(front) - ax * ax.dot(Vector(front))).normalized(); b = ax.cross(a); mid = Vector(mid); close = arc is None; A = [2 * math.pi * k / n for k in range(n)] if close else [math.radians(arc[0] + (arc[1] - arc[0]) * k / (n - 1)) for k in range(n)]; rad = []
    for t in A:
        d = a * math.cos(t) + b * math.sin(t); z = [tree.ray_cast(mid + ax * (half * y), d)[3] for y in (.9, 0, -.9)]; z = [x if x else 0 for x in z]; rad.append(max(z[1], max(z) - 1.2 * PX))
    rad = np.array(rad)
    if close: rad = np.maximum(rad, (np.roll(rad, 1) + np.roll(rad, -1) + 2 * rad) / 4)
    prof = ((1, .1, 0), (.90, 1, .05), (0, 1.12, .5), (-.90, 1, .95), (-1, .1, 1), (-.9, -1, .97), (.9, -1, .03)); K = len(prof); base = len(M.v)
    for k, t in enumerate(A):
        d = a * math.cos(t) + b * math.sin(t); hw = half * ((1 if k < n - 3 else (.94, .62, .10)[k - n + 3]) if point else 1)
        for z, u, _ in prof: M.v.append(np.array(mid + d * (rad[k] + off + thick * u) + ax * (hw * z)))
    for k in range(n if close else n - 1):
        j = (k + 1) % n; u0, u1 = k / n * wraps, (k + 1) / n * wraps
        for i in range(K): i2 = (i + 1) % K; v0, v1 = prof[i][2], prof[i2][2]; M.face((base + k * K + i, base + k * K + i2, base + j * K + i2, base + j * K + i), ((u0, 1 - v0), (u0, 1 - v1), (u1, 1 - v1), (u1, 1 - v0)), m)
    return lambda t: np.array(mid + (a * math.cos(t) + b * math.sin(t)) * (np.interp(t % (2 * math.pi), A + [2 * math.pi], list(rad) + [rad[0]]) + off + thick * 1.12))
def tube(M, pts, rad, m, close=True, sides=6, n=(0, -1, 0)):
    """A round bar along points."""
    pts = np.asarray(pts, float); c = len(pts); base = len(M.v); n = np.asarray(n, float)
    for i in range(c):
        d = (pts[(i + 1) % c] - pts[i - 1]) if close else pts[min(c - 1, i + 1)] - pts[max(0, i - 1)]; d /= np.linalg.norm(d); s = np.cross(d, n); s /= np.linalg.norm(s); u = np.cross(s, d)
        for k in range(sides): a = 2 * math.pi * k / sides; M.v.append(pts[i] + (s * math.cos(a) + u * math.sin(a)) * rad)
    for i in range(c if close else c - 1):
        j = (i + 1) % c
        for k in range(sides): e = (k + 1) % sides; M.face((base + i * sides + k, base + i * sides + e, base + j * sides + e, base + j * sides + k), ((0, 0),) * 4, m)

def leather(who, body, col):
    fem = G.FEM(who); W = who.capitalize(); V = [tuple(p) for p in body['v']]; sub = lambda regs, side=None: BVHTree.FromPolygons(V, [tuple(q) for q, r in zip(body['q'].tolist(), body['r']) if r in regs and (side is None or V[q[0]][0] * side > 0)]); trunk = sub((G.TANK, G.SHORTS)); mats = [gear('Leather'), gear('Leather_Dark'), gear('Metal')]; M = Made(); up = (0, 0, 1)
    strap(M, trunk, B((0, 11, 296.5)), (-.155, 0, 1), 4.2 * PX, .9 * PX, .65 * PX, 72, 0); mid = B((0, 11, 304)); at = strap(M, trunk, mid, up, 5.2 * PX, 1.9 * PX, .8 * PX, 72, 0); strap(M, trunk, mid, up, 4.9 * PX, 3.5 * PX, .55 * PX, 16, 0, arc=(8, 49), point=True, wraps=1)
    X = lambda x: math.asin(x / 47.); place = lambda x, z, o: at(X(x)) * [1, 1, 1] + np.array([0, 0, z * PX]) + (at(X(x)) - np.array([0, mid[1], mid[2]])) * [1, 1, 0] / np.linalg.norm((at(X(x)) - np.array([0, mid[1], mid[2]])) * [1, 1, 0]) * o * PX
    hx, hz, c = 7.4, 7.3, 2.2; ring = []
    for cx, cz, a0 in ((hx - c, hz - c, 0), (-hx + c, hz - c, 90), (-hx + c, -hz + c, 180), (hx - c, -hz + c, 270)):
        for a in (0, 30, 60, 90): a = math.radians(a0 + a); ring.append(place(cx + c * math.cos(a), cz + c * math.sin(a), 1.2))
    tube(M, ring, 1.15 * PX, 2, sides=8); tube(M, [place(-hx, 0, 1.3), place(-3, 0, 2.3), place(2, 0, 2.5), place(hx + .8, 0, 2.2)], .8 * PX, 2, close=False, n=(0, 0, 1))
    for x in (17.5, 27.0):                           # keepers that hold the end of the belt
        b0 = len(M.v)
        for z, o in ((-5.9, -.6), (-5.9, 2.0), (0, 2.4), (5.9, 2.0), (5.9, -.6)):
            for dx in (-1.5, 1.5): M.v.append(place(x + dx, z, o))
        for k in range(4): a = b0 + k * 2; M.face((a, a + 1, a + 3, a + 2), ((.1, k / 4), (.13, k / 4), (.13, k / 4 + .25), (.1, k / 4 + .25)), 0)
    for x in (-13.5, -20.5, -27.5):                  # holes
        b0 = len(M.v); M.v += [place(x + .95 * math.cos(a * math.pi / 4), .95 * math.sin(a * math.pi / 4), .10) for a in range(8)]
        for q in ((0, 1, 2, 3), (0, 3, 4, 7), (4, 5, 6, 7)): M.face([b0 + i for i in q], ((0, 0),) * 4, 1)
    o = [mesh('Belt_Strap_' + W, M.v, M.f, mats, M.m, col, uv=M.t, sharp=50, fix=True)]; L = body['cage']; P = body['place']; M = Made()
    for s, k in ((1, 'left'), (-1, 'right')):
        a, c = P[L[k]['arm10']].mean(0), P[L[k]['wrist']].mean(0); ax = B(a) - B(c); strap(M, sub((G.ARM, G.HAND), s), B(c + (a - c) * .12), ax, 5.4 * PX, .55 * PX, .8 * PX, 36, 0, wraps=2)
    o.append(mesh('Wristbands_' + W, M.v, M.f, mats[:1], 0, col, uv=M.t, sharp=50, fix=True)); M = Made()
    for s in (1, -1): strap(M, sub((G.LEG, G.FOOT), s), B((s * 43.7, -6.8, 34)), up, 5.6 * PX, .55 * PX, .8 * PX, 40, 0, wraps=2)
    o.append(mesh('Anklebands_' + W, M.v, M.f, mats[:1], 0, col, uv=M.t, sharp=50, fix=True))
    for b, g in zip(o, ('Cover_Waist', 'Cover_Wrist', 'Cover_Ankle')):
        x = [p.co.x for p in b.data.vertices]
        if g == 'Cover_Waist': b.vertex_groups.new(name=g).add(list(range(len(x))), 1, 'REPLACE')
        else:
            for s, k in ((1, '_L'), (-1, '_R')): b.vertex_groups.new(name=g + k).add([i for i, q in enumerate(x) if q * s > 0], 1, 'REPLACE')
    return o

def neck_lid(who, body, col):
    """A lid of skin inside the neck. Nobody sees it until the head is hidden for first person; then it closes the opening."""
    v, f = body['v'], body['q']; fam = np.array([FAMILY[int(x)] for x in body['r']]); a = {tuple(sorted((int(q[k]), int(q[(k + 1) % 4])))) for q in f[fam == 0] for k in range(4)}; near = {}
    for q in f[fam == 1]:
        for k in range(4):
            e = (int(q[k]), int(q[(k + 1) % 4]))
            if tuple(sorted(e)) in a: near[e[0]] = e[1]
    i = [next(iter(near))]
    while near[i[-1]] != i[0]: i.append(near[i[-1]])
    p = v[i]; c = p.mean(0); rows = [c + (p - c) * k + np.array([0, 0, z]) for k, z in ((1.012, -.0045), (.72, .004), (.36, .009))]; n = len(i); V = np.concatenate(rows + [[c + [0, 0, .010]]]); F = [(a_ * n + j, a_ * n + (j + 1) % n, (a_ + 1) * n + (j + 1) % n, (a_ + 1) * n + j) for a_ in range(2) for j in range(n)] + [(2 * n + j, 2 * n + (j + 1) % n, 2 * n + (j + 2) % n, 3 * n) for j in range(0, n, 2)]
    at = {int(x): t for q, u, k in zip(f, body['uv'], fam) if k == 1 for x, t in zip(q, u)}; u0 = np.mean([at[j] for j in i], 0); s = np.cross(V[F[0][1]] - V[F[0][0]], V[F[0][3]] - V[F[0][0]]); F = F if s[2] > 0 else [x[::-1] for x in F]
    u0 = at[i[int(np.argmin(p[:, 1]))]]; o = mesh('Neck_Lid_1P_' + who.capitalize(), V, F, [bpy.data.materials['body_torso']], 0, col, uv=[u0] * (4 * len(F))); return o
def openness(body, others):
    """How much of the sky each corner sees, for the soft shadows that are painted in."""
    v, f = [tuple(p) for p in body['v']], body['q'].tolist()
    for o in others: k = len(v); v += [tuple(p.co) for p in o.data.vertices]; f += [[i + k for i in p.vertices] for p in o.data.polygons]
    tree = BVHTree.FromPolygons(v, f); V = body['v']; n = normals(V, body['q']); rng = np.random.default_rng(3); u = rng.normal(size=(20, 3)); u /= np.linalg.norm(u, axis=1)[:, None]; out = np.zeros(len(V))
    for i in np.flatnonzero(V[:, 0] > -1e-5):     # one half; the other one is its mirror
        d = u + n[i] * 1.02; d /= np.linalg.norm(d, axis=1)[:, None]; p = Vector(V[i] + n[i] * .0012); s = 0
        for k in d: l = tree.ray_cast(p, Vector(k), .22)[3]; s += 1 if l is None else min(1, l / .22) ** .6
        out[i] = s / len(d)
    half = KDTree(len(V)); [half.insert(p, i) for i, p in enumerate(V) if p[0] > -1e-5]; half.balance()
    for i in np.flatnonzero(V[:, 0] <= -1e-5): out[i] = out[half.find((-V[i][0], V[i][1], V[i][2]))[1]]
    q = body['q']; a = out.copy()                     # evened out between neighbours
    for _ in range(2):
        t, c = np.zeros(len(V)), np.zeros(len(V)); m = a[q].mean(1)
        for k in range(4): np.add.at(t, q[:, k], m); np.add.at(c, q[:, k], 1)
        a = t / np.maximum(c, 1)
    return a

def references():
    """The sheets as planes, all on the same grid: soles at Z = 0, crown line at 1.735 m, body axis at the origin. One collection for each variant."""
    top = bpy.data.collections.new('References'); bpy.context.scene.collection.children.link(top); sole = 668 + G.LIFT; Q = math.pi / 2; t1, t2, t3 = '1_orthographic_turnaround.webp', '2_technical_rigging.webp', '3_head_hand_foot.webp'
    for who, tx, rx in (('male', 438, 159), ('female', 436, 149)):
        c = bpy.data.collections.new('Ref_' + who.capitalize()); top.children.link(c); R = os.path.join(ART, 'refs', who); k = 95 / 201.5 if who == 'male' else 95 / 219.5; gy = (324 if who == 'male' else 322) + (465 + G.LIFT) / k
        for name, file, mid, ground, k, rot, at in (('Front', t1, 175, sole, 1, (Q, 0, 0), (0, 1, 0)), ('Back', t1, 1170, sole, 1, (Q, 0, math.pi), (0, -1, 0)), ('LeftSide', t1, 684, sole, 1, (Q, 0, Q), (-1, 0, 0)), ('RightSide', t2, rx, sole, 1, (Q, 0, -Q), (1, 0, 0)), ('TPoseFront', t2, tx, sole, 1, (Q, 0, 0), (0, 1.05, 0)), ('HeadFront', t3, 202.5, gy, k, (Q, 0, 0), (0, 1.1, 0))):
            im = bpy.data.images.load(os.path.join(R, file), check_existing=True); im.name = who + '_' + file; e = bpy.data.objects.new('%s_%s' % (name, who), None); e.empty_display_type = 'IMAGE'; e.data = im; w, h = im.size; e.empty_display_size = w * k * PX; e.empty_image_offset = (-mid / w, -(h - ground) / h); e.rotation_euler = rot; e.location = at; e.use_empty_image_alpha = True; e.color[3] = .6; e.empty_image_side = 'FRONT'; c.objects.link(e)
    top.hide_render = True

def follow_shape(m):
    """In the file the paint changes with the body: the textures of the man at Body_Female = 0, those of the woman at 1. The export uses one of them."""
    t = m.node_tree; L = t.links
    for n in [x for x in t.nodes if x.type == 'TEX_IMAGE' and x.image.name.startswith('body_male')]:
        w = t.nodes.new('ShaderNodeTexImage'); w.image = picture(n.image.name.replace('male', 'female'), 'basecolor' not in n.image.name); w.location = (n.location[0], n.location[1] - 140); w.name = 'woman'; x = t.nodes.new('ShaderNodeMix'); x.data_type = 'RGBA'; x.location = (-420, n.location[1]); x.name = 'shape'; to = [l.to_socket for l in n.outputs['Color'].links]
        L.new(n.outputs['Color'], x.inputs[6]); L.new(w.outputs['Color'], x.inputs[7]); [L.new(x.outputs[2], s) for s in to]; d = x.inputs[0].driver_add('default_value').driver; d.type = 'AVERAGE'; v = d.variables.new(); v.targets[0].id_type = 'KEY'; v.targets[0].id = bpy.data.objects['Body'].data.shape_keys; v.targets[0].data_path = 'key_blocks["Body_Female"].value'
def shape(o, v):
    """The woman as a shape key: every corner keeps its number, only its place changes."""
    if not o.data.shape_keys: o.shape_key_add(name='Basis', from_mix=False)
    k = o.shape_key_add(name='Body_Female', from_mix=False); assert len(k.data) == len(v), o.name; k.data.foreach_set('co', np.asarray(v, np.float32).ravel()); k.value = 0; k.slider_min, k.slider_max = 0, 1
def points(o): v = np.empty(len(o.data.vertices) * 3); o.data.vertices.foreach_get('co', v); return v.reshape(-1, 3)
def nearby(v, q, p):
    """The corners of the nearest face of a body for every point and how much each counts."""
    t = BVHTree.FromPolygons([tuple(x) for x in v], q.tolist()); idx, w = np.empty((len(p), 4), int), np.empty((len(p), 4))
    for i, x in enumerate(p): hit, _, f, _ = t.find_nearest(Vector(x)); idx[i] = q[f]; d = np.linalg.norm(v[q[f]] - np.array(hit), axis=1); w[i] = 1 / (d + 1e-5) ** 2
    return idx, w / w.sum(1, keepdims=True)
def joints_meet(man, woman):
    """Both shapes bend around the same bones, but the sheets draw the arm of the woman a centimetre shorter, and then her fingers would fold beside their joints. Gives a function that moves
    the woman along the arm so that elbow, wrist and every knuckle lie where the man has them. How slender she is does not change."""
    arm = lambda p: (p[:, 2] > 380) & (np.abs(p[:, 0]) > 56); i = arm(man) & (man[:, 0] > 0); x = man[i, 0]; d = x - woman[i, 0]; at = np.arange(58, x.max() + 4, 4.); near = [np.abs(x - a) < 5 for a in at]; ok = np.array([n.sum() > 8 for n in near]); mean = np.array([d[n].mean() for n, k in zip(near, ok) if k]); at = at[ok]
    for _ in range(3): mean[1:-1] = (mean[:-2] + 2 * mean[1:-1] + mean[2:]) / 4
    mean *= np.clip((at - 58) / 50, 0, 1) ** 2 * (3 - 2 * np.clip((at - 58) / 50, 0, 1))
    def move(m, w): w = w.copy(); j = arm(m); w[j, 0] += np.sign(m[j, 0]) * np.interp(np.abs(m[j, 0]), at, mean); return w
    return move
def main(out_dir):
    bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; sc.name = 'Player_Character'; sc.unit_settings.system = 'METRIC'; out = {}; references(); uv0 = Q0 = None; os.makedirs(out_dir, exist_ok=True); made = {}
    for who in ('male', 'female'):
        W = who.capitalize(); col = bpy.data.collections.new('Character' if who == 'male' else 'tmp'); sc.collection.children.link(col); low = bpy.data.collections.new('LOD1' if who == 'male' else 'tmp1'); sc.collection.children.link(low)
        b, uv0, Q0 = body(who, col, uv0, Q0, 2, 'Body_' + W); b1 = body(who, low, uv0, Q0, 1, 'Body_LOD1_' + W)[0]
        if who == 'male': hair(who, b, col)
        neck_lid(who, b, col); eyes(who, col); face_lines(who, BVHTree.FromPolygons([tuple(p) for p in b['v']], b['q'].tolist()), col); straps = leather(who, b, col); made[who] = b, b1, {o.name.replace('_' + W, ''): o for o in list(col.objects) + list(low.objects)}
        np.savez(os.path.join(out_dir, 'body_%s.npz' % who), v=b['v'], rest=b['rest'], q=b['q'], uv=b['uv'], region=b['r'], digit=b['digit'], chart=b['chart'], sheet=b['sheet'], normal=b['normal'], loc=b['loc'], fin=b['fin'], rims=b['rims'], ao=openness(b, straps))
    (b, b1, ob), (f, f1, of) = made['male'], made['female']
    for n, o in ob.items():
        if n in of: assert np.array_equal([p.vertices[:] for p in o.data.polygons if len(p.vertices) == 4], [p.vertices[:] for p in of[n].data.polygons if len(p.vertices) == 4]), n; shape(o, points(of[n]))
    o = ob['Hair_Short']; p = points(o); i, w = nearby(b['v'], b['q'], p); shape(o, p + ((f['v'] - b['v'])[i] * w[..., None]).sum(1))      # the hair moves with the scalp below it
    for c in ('tmp', 'tmp1'):
        for x in list(bpy.data.collections[c].objects): bpy.data.objects.remove(x)
        bpy.data.collections.remove(bpy.data.collections[c])
    col = bpy.data.collections['Character']; arm = rig.armature('Player_Rig', col, B)
    def table(b):
        n = len(b['v']); r, d = np.zeros(n, int), np.zeros(n, int)
        for k in range(4): np.maximum.at(r, b['q'][:, k], b['r']); np.maximum.at(d, b['q'][:, k], b['digit'])
        # the borders of regions count for the piece further out: wrist to the hand, ankle to the foot, collar to the neck
        names, T = rig.weights(U(b['v']), r, d, b['loc'], b['fin']); T[n - len(b['rim']):] = T[b['rim']]; return names, T       # the edge of the cloth moves with the skin it ends on
    names, T = table(b); rig.skin(ob['Body'], names, T, arm); rig.skin(ob['Body_LOD1'], *table(b1), arm); rigid = {'Hair_Short': 'head', 'Eyes': 'head', 'Brows_Lashes': 'head', 'Wristbands': 'foreFull', 'Anklebands': 'shin'}
    for n, o in ob.items():
        o.name = n; o.data.name = n
        if n.startswith('Body'): continue
        p = points(o)
        if n in rigid: one = [rigid[n]] if n in ('Hair_Short', 'Eyes', 'Brows_Lashes') else [rigid[n] + 'L', rigid[n] + 'R']; w = np.ones((len(p), 1)) if len(one) == 1 else np.stack([p[:, 0] > 0, p[:, 0] < 0], 1).astype(float); rig.skin(o, one, w, arm)
        else:
            i, w = nearby(b['v'], b['q'], p); w = (T[i] * w[..., None]).sum(1)
            if n == 'Belt_Strap': metal = np.unique([v for q in o.data.polygons if q.material_index == 2 for v in q.vertices]); w[metal] = w[metal].mean(0)                # the buckle stays stiff
            np.put_along_axis(w, np.argsort(-w, 1)[:, 4:], 0, 1); rig.skin(o, names, w / w.sum(1, keepdims=True), arm)
    full = lambda d: (lambda v: d.foreach_get('co', v) or rig.longer(U(v.reshape(-1, 3))))(np.empty(len(d) * 3, np.float32)); K = lambda o: o.data.shape_keys.key_blocks; along = joints_meet(full(K(ob['Body'])['Basis'].data), full(K(ob['Body'])['Body_Female'].data))
    for o in ob.values():                                                         # the arms to their full length, in both shapes
        man, woman = full(K(o)['Basis'].data), full(K(o)['Body_Female'].data); woman = along(man, woman); [d.foreach_set('co', B(p).astype(np.float32).ravel()) for d, p in ((o.data.vertices, man), (K(o)['Basis'].data, man), (K(o)['Body_Female'].data, woman))]
        o.data.update()
    bpy.context.view_layer.update(); [follow_shape(bpy.data.materials[s]) for s in SLOTS]
    for o in ob.values(): out[o.name] = sum(len(p.vertices) - 2 for p in o.data.polygons)
    low = bpy.data.collections['LOD1']; low.hide_render = True; bpy.context.view_layer.layer_collection.children['LOD1'].exclude = True; out['bones'] = len(arm.data.bones); out['deforming'] = sum(x.use_deform for x in arm.data.bones)
    bpy.context.preferences.filepaths.save_version = 0; bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ART, 'player_character.blend'), relative_remap=True); bpy.ops.file.make_paths_relative(); bpy.ops.wm.save_mainfile(); return out
if __name__ == '__main__': print('RESULT', json.dumps(main(sys.argv[sys.argv.index('--') + 1])))
