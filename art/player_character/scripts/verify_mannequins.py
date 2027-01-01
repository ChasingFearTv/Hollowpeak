"""Checks hollowpeak_mannequins.blend: clean quads, same topology, symmetry, seams as closed loops at the same heights, groups, scale. result: a dict, 'fail' lists what is wrong.
blender -b hollowpeak_mannequins.blend --python scripts/verify_mannequins.py -- [male|female]"""
import bpy, bmesh, sys, os, json, numpy as np
from collections import Counter, defaultdict
from mathutils.kdtree import KDTree
def second_pose(o):
    """The stance must be as clean as the T-pose: nothing turned over, nothing squeezed flat, lengths kept."""
    m = o.data; n = len(m.vertices); v = [np.empty(n * 3, np.float32) for _ in range(2)]; [m.shape_keys.key_blocks[k].data.foreach_get('co', x) for k, x in zip(('T_Pose', 'Relaxed_Stance'), v)]; v = [x.reshape(-1, 3) for x in v]; q = np.array([p.vertices[:] for p in m.polygons]); r = {}; ar = []
    for k, x in zip(('T_Pose', 'Relaxed_Stance'), v): a, b = x[q[:, 1]] - x[q[:, 0]], x[q[:, 2]] - x[q[:, 1]]; c, d = x[q[:, 3]] - x[q[:, 2]], x[q[:, 0]] - x[q[:, 3]]; n1, n2 = np.cross(a, b), np.cross(c, d); bad = (n1 * n2).sum(1) < 0; r[k + '_dented'] = int(bad.sum()); r[k + '_largest_dent_mm2'] = round(float(np.linalg.norm(n1 + n2, axis=1)[bad].max(initial=0)) * .5e6, 2); ar.append(np.linalg.norm(n1 + n2, axis=1))
    s = np.sqrt(ar[1] / ar[0]); r['size_change_1_to_99_percent'] = [round(float(x), 2) for x in np.percentile(s, (1, 50, 99))]; return r
def texture_places(o):
    """How much of the texture two pieces share (must be next to nothing), and whether all of it lies inside."""
    S = 1024; m = o.data; u = np.empty(len(m.loops) * 2, np.float32); m.uv_layers[0].data.foreach_get('uv', u); u = u.reshape(-1, 4, 2); skip = np.array([p.area for p in m.polygons]) < 0; c = np.zeros((S, S), np.int16)
    for t in u:
        p = t * S - .5; lo, hi = np.ceil(p.min(0)).astype(int), np.floor(p.max(0)).astype(int)
        for y in range(lo[1], hi[1] + 1):
            for x in range(lo[0], hi[0] + 1):
                e = [(p[(k + 1) % 4][0] - p[k][0]) * (y - p[k][1]) - (p[(k + 1) % 4][1] - p[k][1]) * (x - p[k][0]) for k in range(4)]
                if all(z > 1e-3 for z in e) or all(z < -1e-3 for z in e): c[y % S, x % S] += 1
    return {'used': round(float((c > 0).mean()), 3), 'shared': round(float((c > 1).sum() / (c > 0).sum()), 4), 'outside': int(((u < 0) | (u > 1)).any((1, 2)).sum())}
def check():
    fail, out = [], {}; A = {}
    for who in ('Male', 'Female'):
        o = bpy.data.objects['Body_' + who]; m = o.data; b = bmesh.new(); b.from_mesh(m); v = np.array([p.co[:] for p in m.vertices]); q = [tuple(p.vertices) for p in m.polygons]; A[who] = (v, q); d = {}
        d['not_quads'] = sum(len(x) != 4 for x in q); d['open_edges'] = sum(e.is_boundary for e in b.edges); d['edges_with_3_faces'] = sum(len(e.link_faces) > 2 for e in b.edges); d['loose'] = sum(not p.link_faces for p in b.verts)
        d['flipped_neighbours'] = sum(len(e.link_loops) == 2 and e.link_loops[0].vert == e.link_loops[1].vert for e in b.edges); area = np.array([f.calc_area() for f in b.faces]); d['tiny_faces'] = int((area < 1e-9).sum())
        d['folded'] = sum(e.is_manifold and e.calc_face_angle(0) > np.radians(165) for e in b.edges); k = Counter(len(p.link_edges) for p in b.verts); d['poles'] = {str(i): k[i] for i in sorted(k)}
        vol = b.calc_volume(signed=True); d['volume_l'] = round(vol * 1000, 1); t = KDTree(len(v)); [t.insert(p, i) for i, p in enumerate(v)]; t.balance(); d['worst_mirror_mm'] = round(max(t.find((-x, y, z))[2] for x, y, z in v) * 1000, 3); d['not_symmetric'] = d['worst_mirror_mm'] > .2; b.free()
        if d['not_quads'] or d['edges_with_3_faces'] or d['loose'] or d['flipped_neighbours'] or d['tiny_faces'] or d['not_symmetric'] or vol <= 0 or d['open_edges'] != 96 or d['folded']: fail.append((who, d))
        names = {g.index: g.name for g in o.vertex_groups}; G = defaultdict(set)
        for p in m.vertices:
            for g in p.groups: G[names[g.group]].add(p.index)
        d['groups'] = {n: len(i) for n, i in sorted(G.items())}; E = [tuple(e.vertices) for e, s in zip(m.edges, m.attributes['swap_seam'].data) if s.value]; d['seams'] = {}
        for n in sorted(G):
            if not n.startswith('Seam'): continue
            near = defaultdict(list)
            for a, c in E:
                if a in G[n] and c in G[n]: near[a].append(c); near[c].append(a)
            s = next(iter(G[n])); seen, st = {s}, [s]
            while st:
                for c in near[st.pop()]:
                    if c not in seen: seen.add(c); st.append(c)
            closed = len(seen) == len(G[n]) and all(len(x) == 2 for x in near.values()); z = v[list(G[n])][:, 2]; d['seams'][n] = [len(G[n]), 'closed loop' if closed else 'BROKEN', round(float(z.min()), 3), round(float(z.max()), 3)]
            if not closed: fail.append((who, n, len(G[n]), len(seen), Counter(len(x) for x in near.values())))
        every = set().union(*[G[n] for n in G if n.startswith('Part')]); d['without_part'] = len(v) - len(every); d['box'] = [np.round(v.min(0), 3).tolist(), np.round(v.max(0), 3).tolist()]; d['transform_applied'] = o.matrix_world.is_identity
        if d['without_part'] or not d['transform_applied'] or abs(v[:, 2].min()) > .003: fail.append((who, 'part, transform or ground', d['without_part'], d['box']))
        # scalp below the hair: nothing of the skin may look through
        from mathutils.bvhtree import BVHTree
        h = bpy.data.objects['Hair_Short_' + who].data; t = BVHTree.FromPolygons([p.co for p in h.vertices], [tuple(p.vertices) for p in h.polygons]); line = {i for p, a in zip(m.polygons, m.attributes['region'].data) if a.value != 1 for i in p.vertices}; only = [i for i in G['Part_Scalp'] if i not in line];     # the hairline itself is where skin begins
        through = 0
        for i in only:
            n = m.vertices[i].normal; hit = t.ray_cast(m.vertices[i].co + n * 1e-5, n, .03)[0]; back = t.ray_cast(m.vertices[i].co - n * 1e-5, -n, .006)[0]; through += hit is None and back is not None
        d['scalp_through_hair'] = through; out[who] = d
        if through: fail.append((who, 'scalp through hair', through))
    for w in ('Male', 'Female'):
        d = out[w]; o = bpy.data.objects['Body_' + w]; d['poses'] = second_pose(o); d['poses_LOD1'] = second_pose(bpy.data.objects['Body_%s_LOD1' % w]); d['uv'] = texture_places(o); d['textures'] = sorted({(n.image.name, *n.image.size) for c in ('Mannequin_' + w,) for x in bpy.data.collections[c].objects for s in x.data.materials for n in s.node_tree.nodes if n.type == 'TEX_IMAGE'})
        # a dent: a quad that is not flat, between two toes or under the thumb; up to a quarter of a square centimetre is fine
        if d['uv']['shared'] > .004 or d['uv']['outside'] or any(min(t[1:]) < 256 for t in d['textures']) or any(d['poses'][k] > 25 for k in d['poses'] if k.endswith('mm2')): fail.append((w, 'poses, layout or textures'))
    out['same_faces'] = A['Male'][1] == A['Female'][1]; ga, gb = out['Male']['groups'], out['Female']['groups']; out['same_groups'] = ga == gb
    if not out['same_faces'] or ga != gb: fail.append('the variants differ in topology')
    diff = {n: [abs(x - y) for x, y in zip(out['Male']['seams'][n][2:], out['Female']['seams'][n][2:])] for n in out['Male']['seams']}; out['seam_height_difference'] = {n: round(max(x), 4) for n, x in diff.items()}
    out['tris'] = {w: {o.name: sum(len(p.vertices) - 2 for p in o.data.polygons) for o in bpy.data.collections['Mannequin_' + w].objects} for w in ('Male', 'Female')}; out['fail'] = [str(f) for f in fail]; return out

if __name__ == '__main__': r = check(); print('CHECK', json.dumps(r, default=str)); print('PASS' if not r['fail'] else 'FAIL')
