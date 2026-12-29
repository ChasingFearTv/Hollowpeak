"""Turns animated skeletons (sources/moves/*.glb, Mixamo names, from Meshy) into moves of the game: res/moves/*.bin, read by engine.anim.Moves.
python -I tools/moves.py [name ...]   See Motion for what the 68 numbers of a pose mean."""
import json, struct, sys, os, glob
import numpy as np
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); FPS = 30; N = 68
def qm(a, b):
    ax, ay, az, aw = np.moveaxis(np.asarray(a, float), -1, 0); bx, by, bz, bw = np.moveaxis(np.asarray(b, float), -1, 0)
    return np.stack([aw*bx+ax*bw+ay*bz-az*by, aw*by-ax*bz+ay*bw+az*bx, aw*bz+ax*by-ay*bx+az*bw, aw*bw-ax*bx-ay*by-az*bz], -1)
def qi(a): return np.asarray(a) * [-1, -1, -1, 1]
def qr(q, v): q, v = np.broadcast_arrays(q, np.concatenate([np.asarray(v, float), np.zeros(np.shape(v)[:-1] + (1,))], -1)); return qm(qm(q, v), qi(q))[..., :3]
def unit(v): return v / np.maximum(1e-9, np.linalg.norm(v, axis=-1, keepdims=True))
def power(q, p): q = np.where(q[..., 3:] < 0, -q, q); a = np.arccos(np.clip(q[..., 3:], -1, 1)); s = np.maximum(1e-9, np.sin(a)); return np.where(a < 1e-6, q, np.concatenate([q[..., :3] / s * np.sin(a * p), np.cos(a * p)], -1))
def turn(p, y, r):
    p, y, r = np.broadcast_arrays(p, y, r); cx, sx, cy, sy, cz, sz = np.cos(p/2), np.sin(p/2), np.cos(y/2), np.sin(y/2), np.cos(r/2), np.sin(r/2)
    return np.stack([cy*sx*cz+sy*cx*sz, sy*cx*cz-cy*sx*sz, cy*cx*sz-sy*sx*cz, cy*cx*cz+sy*sx*sz], -1)
def angles(q):
    """pitch, yaw, roll as Q.euler takes them"""
    z = qr(q, np.array([0., 0, 1])); x = qr(q, np.array([1., 0, 0])); y = qr(q, np.array([0., 1, 0]))
    return -np.arcsin(np.clip(z[..., 1], -1, 1)), np.unwrap(np.arctan2(z[..., 0], z[..., 2])), np.arctan2(x[..., 1], y[..., 1])

class Glb:
    TYPE = {5126: '<f4', 5123: '<u2', 5125: '<u4', 5121: 'u1'}; WIDE = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}
    def __init__(s, path, which=0):
        b = open(path, 'rb').read(); l = struct.unpack('<I', b[12:16])[0]; s.j = json.loads(b[20:20+l]); s.b = b[28+l:]; s.up = {}; s.names = [a.get('name', '').lower() for a in s.j['animations']]
        for i, n in enumerate(s.j['nodes']):
            for c in n.get('children', []): s.up[c] = i
        s.id = {n.get('name', '').split(':')[-1]: i for i, n in enumerate(s.j['nodes'])}
        a = s.j['animations'][which]; s.t = {}
        for c in a['channels']:
            m = a['samplers'][c['sampler']]; s.t[c['target']['node'], c['target']['path']] = s.read(m['input'])[:, 0], s.read(m['output'])
        s.long = max(v[0][-1] for v in s.t.values()); s.time = np.arange(0, s.long + 1e-6, 1 / FPS)
        k = s.j['skins'][0]; ib = s.read(k['inverseBindMatrices']).reshape(-1, 4, 4); s.bind = {}
        for i, m in zip(k['joints'], ib): s.bind[i] = np.linalg.inv(m.T.astype(float))
    def read(s, i):
        a = s.j['accessors'][i]; v = s.j['bufferViews'][a['bufferView']]; w = s.WIDE[a['type']]; t = np.dtype(s.TYPE[a['componentType']])
        return np.frombuffer(s.b, t, a['count'] * w, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, w)
    def of(s, i, what, rest):
        n = s.j['nodes'][i]; k = s.t.get((i, what))
        if k is None: return np.tile(np.array(n.get(what, rest), float), (len(s.time), 1))
        t, v = k; v = v.astype(float).copy()
        if what == 'rotation':
            for q in range(1, len(v)):
                if (v[q] * v[q-1]).sum() < 0: v[q] = -v[q]
        o = np.stack([np.interp(s.time, t, v[:, c]) for c in range(v.shape[1])], -1); return unit(o) if what == 'rotation' else o
    def world(s, name, memo=None):
        def go(i):
            if i in s.done: return s.done[i]
            p, q = s.of(i, 'translation', [0, 0, 0]), s.of(i, 'rotation', [0, 0, 0, 1])
            if i in s.up: P, W = go(s.up[i]); p, q = P + qr(W, p), qm(W, q)
            s.done[i] = p, unit(q); return s.done[i]
        s.done = getattr(s, 'done', {}); return go(s.id[name])
    def still(s, name):
        m = s.bind[s.id[name]]; r = m[:3, :3] / np.linalg.norm(m[:3, :3], axis=0); w = np.sqrt(max(0, 1 + np.trace(r))) / 2
        if w > .05: q = np.array([r[2,1]-r[1,2], r[0,2]-r[2,0], r[1,0]-r[0,1], 4*w*w]) / (4*w)
        else:
            e, v = np.linalg.eigh(np.array([[r[0,0]-r[1,1]-r[2,2], 0, 0, 0], [r[0,1]+r[1,0], r[1,1]-r[0,0]-r[2,2], 0, 0], [r[0,2]+r[2,0], r[1,2]+r[2,1], r[2,2]-r[0,0]-r[1,1], 0], [r[2,1]-r[1,2], r[0,2]-r[2,0], r[1,0]-r[0,1], np.trace(r)]])); q = v[:, -1]
        return m[:3, 3], q / np.linalg.norm(q)

# the standard body of Biped
LEG, HIPW, TORSO, SHOULDER, ARM = .90, .085, .485, .165, .525; HIPS = np.array([0, LEG+.02, 0]); SPINE = np.array([0, LEG+.12, 0]); CHEST = np.array([0, LEG+TORSO*.56, 0])
def convert(path, which=0):
    g = Glb(path, which); n = len(g.time); c = np.zeros((n, N)); P = lambda a: g.world(a)[0]; W = lambda a: g.world(a)[1]; B = lambda a: g.still(a)[0]
    def moved(a): return unit(qm(W(a), qi(g.still(a)[1])))
    bl = np.linalg.norm(B('LeftUpLeg')-B('LeftLeg')) + np.linalg.norm(B('LeftLeg')-B('LeftFoot')); leg = .815 / bl; ba = np.linalg.norm(B('LeftArm')-B('LeftForeArm')) + np.linalg.norm(B('LeftForeArm')-B('LeftHand')); far = ARM / ba
    hip = moved('Hips'); hp, hy, hr = angles(hip); mid = (P('LeftUpLeg') + P('RightUpLeg')) / 2; low = (B('LeftFoot')[1] + B('RightFoot')[1]) / 2
    feet = (P('LeftFoot') + P('RightFoot')) / 2; org = feet[0] * [1, 0, 1]; to = lambda p: (p - org - [0, low, 0]) * leg + [0, .085, 0]
    c[:, 0:3] = to(mid) + qr(hip, np.array([0, .02, 0])) - HIPS; c[:, 3], c[:, 4], c[:, 5] = hy, hp, hr
    che = moved('Spine2'); p, y, r = angles(unit(qm(qi(hip), che))); c[:, 6], c[:, 7], c[:, 8] = y, p, r
    # where the game's chest really ends up with these numbers
    S, C = turn(p*.45, y*.4, r*.5), turn(p*.55, y*.6, r*.5); Wh = turn(hp, hy, hr); Ws = qm(Wh, S); Wc = qm(Ws, C); at = HIPS + c[:, 0:3]; sp = at + qr(Wh, SPINE - HIPS); cp = sp + qr(Ws, CHEST - SPINE)
    hd = unit(qm(Wc, power(unit(qm(qi(Wc), moved('Head'))), 1 / .82))); p, y, r = angles(hd); c[:, 9], c[:, 10], c[:, 37] = y, p, r - .3 * (hr + c[:, 8])
    for side, s, o, fl, gr, hs, fe, b, fw, fp in (('Right', -1, 11, 25, 38, 52, 29, 14, 28, 32), ('Left', 1, 17, 21, 45, 60, 30, 34, 24, 31)):
        j = cp + qr(Wc, np.array([s*SHOULDER, LEG+TORSO, 0]) - CHEST); v = qr(qi(che), P(side+'Hand') - P('Spine2')) - (B(side+'Arm') - B('Spine2'))
        d = np.linalg.norm(v, axis=1, keepdims=True); u = np.clip((d / ba - .60) / .38, 0, 1); k = 1 + (far - 1) * u*u*(3-2*u); w = qr(Wc, v) * k; q = np.linalg.norm(w, axis=1, keepdims=True); w *= np.minimum(1, ARM * .992 / q); c[:, o:o+3] = j + w
        e = qr(Wc, qr(qi(che), P(side+'ForeArm') - P(side+'Arm'))); ax = unit(w); flat = lambda x: unit(x - ax * (x * ax).sum(1, keepdims=True)); e = flat(e); best = np.full(n, -9.); tu = turn(0 * hy, c[:, 3] + c[:, 6], 0 * hy); half = unit(Wc * np.sign((Wc * tu).sum(1, keepdims=True) + 1e-12) + tu)
        bent = np.clip((1 - d[:, 0] / ba) * 12, 0, 1)
        d0 = np.array([s*.48, -.26, .84]); d0 = d0 / np.linalg.norm(d0); dl = unit(qr(qi(half), w)); cr = np.cross(np.tile(d0, (n, 1)), dl); tq = unit(np.concatenate([cr, 1 + (dl * d0).sum(1, keepdims=True)], 1))
        for f in np.arange(-.5, 1.31, .05): # the elbow as Motion.elbow points it
            m = (flat(qr(half, qr(tq, np.array([s*(.55+f*.8), -1+f*1.35, 0])))) * e).sum(1) - .02 * abs(f); c[:, fe] = np.where(m > best, f, c[:, fe]); best = np.maximum(m, best)
        c[:, fe] = smooth(smooth(c[:, fe] * bent, 7), 5)
        h = P(side+'Hand'); f = unit(P(side+'HandMiddle1') - h); i = unit(P(side+'HandIndex1') - P(side+'HandPinky1')); pa = unit(np.cross(f, i) * s); th = unit(np.cross(pa, f) * s); c[:, gr] = 1; c[:, gr+1:gr+4] = f; c[:, gr+4:gr+7] = pa; c[:, b:b+3] = unit(th + f * .35)
        for a, nm in enumerate(('Index', 'Middle', 'Ring', 'Pinky')):
            q = [P(side+'Hand'+nm+str(z)) for z in (1, 2, 3)]; w1, w2 = unit(q[1]-q[0]), unit(q[2]-q[1]); an = lambda w: np.arctan2((w*pa).sum(1), (w*f).sum(1)); a1 = an(w1); a2 = np.arctan2(np.sin(an(w2)-a1), np.cos(an(w2)-a1)); c[:, hs+a] = np.clip((a1 + a2) / 3.29, -.07, 1)
        cl = c[:, hs:hs+4].mean(1); c[:, hs+4] = .45 * (1 - cl); c[:, hs+5] = .12 + .85 * cl; c[:, hs+6] = .15 + .8 * cl
        fo = P(side+'Foot'); c[:, fl:fl+3] = to(fo) - [s*.10, .085, -.02]; toe = (B(side+'ToeBase') - B(side+'Foot')) * [1, 0, 1]; z = qr(moved(side+'Foot'), unit(toe)); turnout = np.arctan2(toe[0], toe[2]); c[:, fw] = np.unwrap(np.arctan2(z[:, 0], z[:, 2])) - turnout * .5; c[:, fp] = -np.arcsin(np.clip(z[:, 1], -1, 1))
    return c, g
def smooth(x, k): return np.convolve(np.pad(x, k//2, mode='edge'), np.ones(k)/k, 'valid')
def cycle(c, share, n=48, pad=2):
    """One stride (left foot lands at 0) of a clip that walks on the spot, with a little of the next and last one around it. The feet's way is divided by the length of the stride."""
    z = c[:, 23] - c[:, 27]; z = z - z.mean(); k = [(z[:-t] * z[t:]).mean() for t in range(5, len(z) * 2 // 3)]; top = [t + 5 for t in range(1, len(k) - 1) if k[t] > k[t-1] and k[t] >= k[t+1]]; T = top[0] if top else len(c) - 1
    turns = max(1, (len(c) - 1) // T); at = lambda t: np.stack([np.interp(t, np.arange(len(c)), c[:, i]) for i in range(N)], -1); u = np.arange(n) / n * T; o = sum(at(u + T * i) for i in range(turns)) / turns
    d = at(u[:6] + T * turns) - o[:6] if len(c) > T * turns + u[5] else None
    if d is None: e = c[-1] - c[0] if len(c) - 1 == T else np.zeros(N); o = o - np.linspace(-.5, .5, n)[:, None] * e
    first = (int(o[:, 23].argmax()) + 1) % n; o = np.roll(o, -first, 0); mid = (o[:, 23].mean() + o[:, 27].mean()) / 2; o[:, 23] -= mid; o[:, 27] -= mid; o[:, 2] -= mid; o[:, 0] -= o[:, 0].mean()
    v = [np.diff(np.append(o[:, i], o[0, i])) * n for i in (23, 27)]; stride = -np.mean([np.percentile(q, share) for q in v]); print('   stride %.2f m in %.2f s' % (stride, T / FPS)); o[:, [23, 27]] /= stride
    lo = (o[:, 22].min() + o[:, 26].min()) / 2; o[:, 1] -= lo; o[:, 22] -= o[:, 22].min(); o[:, 26] -= o[:, 26].min()
    return np.concatenate([o[-pad:], o, o[:pad+1]])
OUT = os.path.join(D, 'res/moves')
def write(name, c, fps=FPS):
    with open(os.path.join(OUT, name + '.bin'), 'wb') as f: f.write(struct.pack('>ii', len(c), fps)); f.write(c.astype('>f4').tobytes())
def cut(c, keys, how=''):
    """Part of a clip in new time: keys are (second of the recording, second of the move). how: a an attack on the spot with the weapon in the right hand, 2 with both hands, d with both hands full, + only what differs from its first moment"""
    s, t = np.array(keys, float).T; fps = 60 if how else FPS; at = np.arange(int(round(t[-1] * fps)) + 1) / fps
    m = np.gradient(s, t) if len(s) > 2 else np.full(len(s), (s[-1]-s[0]) / (t[-1]-t[0])); i = np.clip(np.searchsorted(t, at, 'right') - 1, 0, len(t) - 2); h = t[i+1] - t[i]; u = (at - t[i]) / h
    x = (2*u**3-3*u*u+1)*s[i] + (u**3-2*u*u+u)*h*m[i] + (3*u*u-2*u**3)*s[i+1] + (u**3-u*u)*h*m[i+1]; x = np.maximum.accumulate(np.clip(x, 0, (len(c) - 1) / FPS)) * FPS; o = np.stack([np.interp(x, np.arange(len(c)), c[:, k]) for k in range(N)], -1)
    if how and how != '+':
        for a in (0, 2):
            way = np.linspace(o[0, a], o[-1, a], len(o)) - (0 if a else 0)
            for k in (0, 11, 17, 21, 25): o[:, k + a] -= way
        o[:, 38] = 0
        if '2' in how: o[:, 20] = 1; o[:, 45] = 0
        if 'd' in how: o[:, 45] = 0
    if how == '+': rest = np.zeros(N); rest[[11, 12, 13, 14, 15, 16, 17, 18, 19, 34, 35, 36]] = -.27, .88, .07, -.05, -.35, 1, .27, .88, .07, .05, -.35, 1; o = o - o[0]; o[:, [3, 9]] = np.clip(o[:, [3, 9]], -.8, .8); o[:, 38:52] = 0; o += rest
    return o, fps
# name of the move: (recording, times[, how]). Moves that begin with g_ are gestures (see Gesture), more ways of the same one end in 2, 3 ...
CUTS = {
    'stand1': ('idle_3', None), 'stand2': ('idle_4', None), 'stand3': ('idle_6', None), 'stand4': ('idle_7', None), 'stand5': ('listening_gesture', None),
    'g_wave': ('wave_one_hand', [(.35, 0), (3.2, 2.3)]), 'g_wave2': ('big_wave_hello', [(.55, 0), (4.0, 2.6)]),
    'g_bow': ('formal_bow', [(1.7, 0), (5.2, 2.5)]), 'g_bow2': ('gentlemans_bow', [(.7, 0), (5.9, 3.4)]),
    'g_shrug': ('shrug', [(0, 0), (2, 1.6)]), 'g_shrug2': ('angry_stomp', [(1.9, 0), (4.3, 1.9)]),
    'g_talk': ('talk_with_hands_open', [(.2, 0), (2.9, 2.1)]), 'g_talk2': ('talk_with_left_hand_on_hip', [(1.0, 0), (4.6, 2.7)]), 'g_talk3': ('stand_and_chat', [(.3, 0), (2.3, 1.7)]), 'g_talk4': ('stand_talking_angry', [(.9, 0), (3.6, 2.2)]),
    'g_explain': ('talk_passionately', [(1.0, 0), (4.2, 2.6)]), 'g_explain2': ('talk_passionately', [(4.0, 0), (7.4, 2.7)]), 'g_explain3': ('talk_with_left_hand_raised', [(.4, 0), (4.4, 3.0)]), 'g_explain4': ('stand_talking_angry', [(12.8, 0), (16.2, 2.7)]),
    'g_fume': ('angry_stomp', [(.1, 0), (1.5, 1.2)]), 'g_fume2': ('angry_stomp', [(4.3, 0), (7.5, 2.8)]), 'g_fume3': ('stand_talking_angry', [(6.2, 0), (9.6, 2.7)]),
    'g_cheer': ('cheer_with_both_hands_up', [(.1, 0), (1.8, 1.6)]), 'g_cheer2': ('cheer_with_one_hand_up', [(0, 0), (1.6, 1.6)]), 'g_cheer3': ('agree_gesture', [(1.6, 0), (4.6, 2.4)]),
    'g_scratch': ('confused_scratch', [(.4, 0), (3.0, 2.1)]), 'g_think': ('confused_scratch', [(2.8, 0), (5.6, 2.8)]), 'g_point': ('agree_gesture', [(6.9, 0), (9.0, 1.7)]),
    'g_warm': ('scheming_hand_rub', [(.2, 0), (3.1, 2.6)]), 'g_look': ('idle', [(0, 0), (4.0, 4.0)]), 'g_look2': ('look_around_dumbfounded', [(0, 0), (6.3, 5.2)]), 'g_look3': ('long_breathe_and_look_around', [(.5, 0), (7.5, 6.5)]),
    'sit1': ('chair_sit_idle_f', None), 'sit2': ('chair_sit_idle_m', None), 'sit3': ('sit_and_doze_off', None),
    'g_talk5': ('talk_with_right_hand_open', [(.2, 0), (3.5, 2.6)]), 'g_talk6': ('hand_on_hip_gesture', [(1.2, 0), (4.7, 2.8)]), 'g_cry': ('headache_relief', [(0, 0), (2.9, 2.6)]), 'g_pick2': ('collect_object', [(.8, 0), (5.0, 3.4)]), 'g_pick3': ('female_bend_over_pick_up_inspect', [(.4, 0), (3.6, 2.7)]),
    'g_drink': ('stand_and_drink', [(1.8, 0), (6.4, 3.6)]), 'g_pick': ('male_bend_over_pick_up', [(.6, 0), (3.2, 1.7)]),
    'a_cleave': ('triple_combo_attack', [(.40, 0), (.73, .21), (1.12, .62)], 'a'), 'a_return': ('triple_combo_attack', [(1.20, 0), (1.50, .17), (1.85, .55)], 'a'), 'a_third': ('triple_combo_attack', [(1.90, 0), (2.20, .20), (2.75, .62)], 'a'),
    'a_star': ('attack', [(.40, 0), (1.03, .36), (1.95, .95)], 'a'), 'a_judge': ('sword_judgment', [(.25, 0), (.97, .36), (1.85, .92)], 'a'), 'a_gale': ('charged_slash', [(.75, 0), (1.17, .23), (1.75, .66)], 'a'),
    'a_hack': ('left_slash', [(.35, 0), (.70, .24), (1.02, .60)], 'a'), 'a_cross': ('left_slash', [(1.02, 0), (1.33, .22), (1.80, .62)], 'a'), 'a_combo1': ('double_combo_attack', [(.35, 0), (.63, .20), (.98, .55)], 'a'), 'a_combo2': ('double_combo_attack', [(.92, 0), (1.17, .18), (1.60, .60)], 'a'),
    'a_fell': ('heavy_hammer_swing', [(.75, 0), (1.50, .38), (1.83, .72)], '2'), 'a_axespin': ('axe_spin_attack', [(.10, 0), (.93, .50), (1.75, 1.10)], '2'), 'a_blades': ('double_blade_spin', [(.45, 0), (.87, .22), (1.57, .52), (2.3, .98)], 'd'),
    'c_push': ('mage_soell_cast_4', [(.25, 0), (.73, .20), (1.45, .64)]), 'c_slam': ('mage_soell_cast_2', [(.60, 0), (1.0, .20), (1.25, .33), (2.15, .95)]), 'c_raise': ('mage_soell_cast', [(.45, 0), (1.1, .26), (1.75, .72)]), 'c_ground': ('charged_ground_slam', [(1.2, 0), (1.70, .26), (2.7, .95)]),
    'p_jab': ('left_jab_from_guard', [(.08, 0), (.40, .10), (.95, .36)], 'd'), 'p_cross': ('right_jab_from_guard', [(.15, 0), (.55, .14), (1.1, .44)], 'd'), 'p_hook': ('left_hook_from_guard', [(0, 0), (.30, .155), (.80, .50)], 'd'), 'p_upper': ('right_upper_hook_from_guard', [(.28, 0), (.66, .21), (1.25, .60)], 'd'),
    'k_round': ('step_step_turn_kick', [(1.12, 0), (1.52, .22), (1.97, .60)], 'd'), 'k_high': ('large_step_then_high_kick', [(1.05, 0), (1.54, .26), (1.97, .66)], 'd'), 'k_double': ('double_kick_forward', [(.72, 0), (1.30, .33), (2.05, .84)], 'd'), 'k_spin': ('sweep_kick', [(.62, 0), (1.20, .31), (1.62, .74)], 'd'), 'k_fly': ('rising_flying_kick', [(.0, 0), (.40, .20), (1.05, .74)], 'd'),
    'g_dance': ('joyful_dance_with_hand_sway', [(.5, 0), (6.2, 5.7)]), 'g_dance2': ('bubble_dance', [(.2, 0), (4.0, 3.8)]), 'g_shake': ('finger_wag_no', [(1.0, 0), (3.6, 2.2)]), 'g_cheer4': ('victory_fist_pump', [(0, 0), (1.45, 1.4)]), 'g_cheer5': ('victory', [(.9, 0), (6.0, 3.4)]), 'g_cry2': ('head_hold_in_pain', [(.2, 0), (3.5, 3.0)]), 'stand6': ('happy_sway_standing', None),
    'swim': ('swim_forward', None), 'float': ('swim_idle', None), 'w_orc': ('slow_orc_walk', None), 'w_mummy': ('mummy_stagger', None),
    'stagger': ('face_punch_reaction_1', [(2.12, 0), (2.40, .12), (4.2, .90)], '+'), 'flinch': ('hit_reaction_1', [(0, 0), (.25, .10), (.85, .42)], '+'),
}
if __name__ == '__main__':
    raw = '-raw' in sys.argv; q = np.round; found = {}
    for path in sorted(glob.glob(os.path.join(D, 'sources/moves/*.glb'))):
        for i, name in enumerate(Glb(path).names): found[name] = path, i
    done = {}
    def get(name):
        if name not in done: done[name] = convert(*found[name])
        return done[name]
    if raw:
        for name in found:
            c, g = get(name); write('raw_' + name, c)
            print('%-32s %5.2f s' % (name, g.long), 'hips', q(c[0, :3], 2), '->', q(c[-1, :3], 2), 'low', q(c[:, 1].min(), 2), 'hyaw', q(c[:, 3].min(), 1), q(c[:, 3].max(), 1), 'hpit', q(c[:, 4].min(), 1), q(c[:, 4].max(), 1), 'ends apart', q(np.abs(c[0]-c[-1])[:36].max(), 2))
        sys.exit()
    for f in glob.glob(os.path.join(OUT, '*.bin')): os.remove(f)
    write('walk', cycle(get('casual_walk')[0], 30), 48); write('run', cycle(get('run_02')[0], 11), 48)
    for name, (src, keys, *how) in CUTS.items():
        if src not in found: print('no recording', src, 'for', name); continue
        c = get(src)[0]
        if keys: write(name, *cut(c, keys, *how))
        else: write(name, c)
    print(len(glob.glob(os.path.join(OUT, '*.bin'))), 'moves', sum(os.path.getsize(f) for f in glob.glob(os.path.join(OUT, '*.bin'))) // 1024, 'KB')
