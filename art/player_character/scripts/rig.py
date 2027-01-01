"""The skeleton of the player character: joints, sockets, IK and the weights of the skin. Used by build_character.py.
Names are those of the game's own skeleton (game/src/engine/anim/biped.rs: hips, spine, chest, head, armL, foreL, foreHalfL, foreFullL, handL, legL, shinL, footL,
indexAL ...), with root, neck, clav, armHalf and toe added. Places are in pixels of the sheets in T-pose (x to the character's left, f forward, h up), as in cage.py.
Every limb bone bends around its own X axis: a positive turn closes the elbow, the fist and the knee, lifts the thigh, bends the spine forward."""
import numpy as np
import cage as G
from forms import smooth, KNUCKLES
FINGERS = ('index', 'middle', 'ring', 'little', 'thumb')
GRIP, FLOAT = (.40, -.01, -.19), -.79      # middle of the handle in the closed fist and the floating thing above the open palm (see gripfit.py)
SOCKETS = ('grip_socket_L', 'grip_socket_R', 'float_socket_R', 'Head', 'Chest', 'Back', 'Belt', 'Hip_L', 'Hip_R', 'Wrist_L', 'Wrist_R', 'Camera_1P')
HAND_K = 60.0
# The sheets draw the arms short: 1.40 m from fingertip to fingertip at a height of 1.73 m. The owner wants the span of a person, which is the height. Everything is built
# after the sheets first (paint, weights), then the arms grow along their length: most in the upper arm, nothing from the wrist band outwards. Hands keep their size.
_x = np.linspace(0, 300, 3001); _up, _fore = .83, .435; _slope = 1 + np.interp(_x, (56, 72, 99, 113, 145, 156), (0, _up, _up, _fore, _fore, 0)); _long = np.concatenate([[0], np.cumsum((_slope[1:] + _slope[:-1]) / 2 * .1)])
def longer(p):
    """Places in T-pose (pixels) with the arms at their full length."""
    p = np.array(p, float); q = p.reshape(-1, 3); arm = (q[:, 2] > 380) & (np.abs(q[:, 0]) > 56); q[arm, 0] = np.sign(q[arm, 0]) * np.interp(np.abs(q[arm, 0]), _x, _long); return p
WRIST = longer([172.5, .2, 423.4]); ELBOW = longer([106.5, -6.2, 422.5]); LONG = (WRIST[0] - 52) / (172.5 - 52)      # how much longer than drawn
def hand(a, b, d): return WRIST + np.array([a, .05 * a + b, d - .05 * a]) * HAND_K       # along the fingers, to the thumb, to the back
TOE = np.radians(17); ANKLE = np.array([43.8, -6.8, 15.0])
def foot(a, s, h): return np.array([43.8 + np.sin(TOE) * a + np.cos(TOE) * s, -6.8 + np.cos(TOE) * a - np.sin(TOE) * s, h])

def finger_joints():
    """Knuckle, two joints and tip of every finger, from the loops of the hand itself."""
    b = G.build('male', True); v, fin = b['v'], b['loc'][:, 3:]; dv = np.zeros(len(v), int); [np.maximum.at(dv, b['q'][:, k], b['digit']) for k in range(4)]; out = {}
    def ring(g, t): i = (dv == g) & (v[:, 0] > 0) & (np.abs(fin[:, 0] - t) < .002); return longer(v[i].mean(0))
    for g, (ka, kt) in enumerate(KNUCKLES, 1): r = [ring(g, t) for t in (.38, .45, .69, .745, .95)]; tip = r[4] + (r[4] - r[3]) * .28; out[FINGERS[g - 1]] = [hand(ka, kt, .012), (r[0] + 5 * r[1]) / 6, (r[2] + r[3]) / 2, tip]
    a = [ring(5, t) for t in (.18, .47, .60, .85, .98)]; out['thumb'] = [hand(.10, .13, -.01), hand(.275, .285, -.035), (a[1] + a[2]) / 2, a[4] + (a[4] - a[3]) * .15]; return out

def bones():
    """name: (parent, head, tail, the way a positive turn moves the tail, deforms)"""
    o = {}; F, B, U, D = np.array([0, 1., 0]), np.array([0, -1., 0]), np.array([0, 0, 1.]), np.array([0, 0, -1.])
    def add(n, parent, a, b, way, deform=True): o[n] = (parent, np.array(a, float), np.array(b, float), np.array(way, float), deform)
    add('root', None, (0, 0, -13), (0, 30, -13), U, False)
    add('hips', 'root', (0, 2, 268), (0, 1, 302), F); add('spine', 'hips', (0, 1, 302), (0, -2, 350), F); add('chest', 'spine', (0, -2, 350), (0, -4, 446), F); add('neck', 'chest', (0, -4, 446), (0, -1, 470), F); add('head', 'neck', (0, -1, 470), (0, 3, 550), F)
    fj = finger_joints()
    for S, s in (('L', 1), ('R', -1)):
        m = np.array([s, 1, 1.]); A = lambda n, parent, a, b, way, deform=True: add(n + S, parent, np.array(a, float) * m, np.array(b, float) * m, np.array(way, float) * m, deform)
        sh, el, wr = np.array([52, -5, 428.]), ELBOW, WRIST
        A('clav', 'chest', (7, 4, 437), sh, U); A('armHalf', 'clav' + S, sh, sh + (el - sh) * .45, F); A('arm', 'clav' + S, sh, el, F); A('fore', 'arm' + S, el, wr, F)
        A('foreHalf', 'fore' + S, el + (wr - el) * .33, el + (wr - el) * .66, F); A('foreFull', 'fore' + S, el + (wr - el) * .66, wr, F); A('hand', 'fore' + S, wr, hand(.47, -.02, .012), D)
        for n in FINGERS:
            j = fj[n]; way = D if n != 'thumb' else np.array([.55, -.62, -.55])
            for k, c in enumerate('ABC'): A(n + c, ('hand' if k == 0 else n + 'ABC'[k - 1]) + S, j[k], j[k + 1], way)
        A('leg', 'hips', (28, 4, 260), (37.5, 2.2, 141), F); A('shin', 'leg' + S, (37.5, 2.2, 141), ANKLE, B); A('foot', 'shin' + S, ANKLE, foot(34, 0, -6.5), U); A('toe', 'foot' + S, foot(34, 0, -6.5), foot(53, 0, -8), U)
        # where things are held and worn. The middle of a handle lies in grip_socket and the shaft runs along its +Z, as tools do in the game
        g = hand(*GRIP); A('grip_socket_', 'hand' + S, g, g + D * 12, F, False)                          # Z along the shaft to the blade (the side of the thumb), Y the way the palm faces
        if s < 0: p = hand(.27, .0, FLOAT); A('float_socket_', 'hand' + S, p, p + D * 12, (1, 0, 0), False)      # Y away from the open palm: up when the palm is up. Z along the fingers
        A('Wrist_', 'foreFull' + S, el + (wr - el) * .86, wr + (wr - el) * .02, U, False); A('Hip_', 'hips', (55, 4, 288), (55, 4, 274), (1, 0, 0), False)
        A('ik_hand', 'root', wr, hand(.47, -.02, .012), D, False); A('ik_foot', 'root', ANKLE, foot(34, 0, -6.5), U, False); A('pole_elbow', 'root', el + B * 110, el + B * 122, U, False); A('pole_knee', 'root', (37.5, 150, 141), (37.5, 162, 141), U, False)
    add('Head', 'head', (0, 3, 520), (0, 3, 545), F, False); add('Chest', 'chest', (0, 6, 400), (0, 6, 425), F, False); add('Back', 'chest', (0, -30, 405), (0, -30, 430), F, False); add('Belt', 'hips', (0, 8, 304), (0, 8, 320), F, False); add('Camera_1P', 'head', (0, 30, 506), (0, 42, 506), U, False)
    add('ik_grip_L', 'grip_socket_R', hand(*GRIP) * [-1, 1, 1], hand(*GRIP) * [-1, 1, 1] + (o['handL'][2] - o['handL'][1]), D, False)       # the left hand on a weapon held in the right one
    return o

def weights(p, reg, dig, loc, fin):
    """p: places of the corners (T-pose of the man, pixels), reg: region, dig: finger, loc and fin: places in hand, foot and finger. Returns the names of the bones and a table."""
    x0, f, h = p.T; x = np.abs(x0); n = len(p); W = {}; own = np.where(x0 >= 0, 1, 0)
    armish = np.isin(reg, (G.ARM, G.HAND)); headish = np.isin(reg, (G.HEAD, G.SCALP, G.EAR, G.LIPS, G.MOUTH)); leggy = np.isin(reg, (G.LEG, G.FOOT)); low = np.isin(reg, (G.SHORTS, G.LEG, G.FOOT))
    # ---- arm: how much follows the upper arm. Above the joint the turn is spread wider than in the armpit, where the chest must stay
    under = smooth(428, 392, h); a = smooth(38 + 10 * under, 68 + 7 * under, x) * np.where(armish, 1, smooth(372, 398, h)); a = np.where(low | headish, 0, a)
    clav = (1 - a) * .85 * smooth(13, 42, x) * smooth(380, 428, h) * ~(low | headish)
    el = smooth(96, 117, x) * armish; wr = smooth(168.5, 184, x) * armish; fore = a * el * (1 - wr); up = a * (1 - el); half = smooth(96, 62, x); W['armHalf'] = up * half; W['arm'] = up * (1 - half)
    t = (x - 106.5) / 66; f2 = smooth(.50, .86, t); f1 = smooth(.16, .50, t) * (1 - f2); W['foreFull'] = fore * f2; W['foreHalf'] = fore * f1; W['fore'] = fore * (1 - f1 - f2); hd = a * el * wr
    # ---- hand
    al, b, d = loc.T; ft = fin[:, 0]; isf = (dig >= 1) & (dig <= 4); th = dig == 5; hand_ = (reg == G.HAND)
    lat = np.stack([np.exp(-((b - (k[1] + (al - k[0]) * s)) / .052) ** 2) for k, s in zip(KNUCKLES, (.25, 0, -.2, -.45))]); lat = lat ** 1.5 + 1e-9; lat /= lat.sum(0)
    for g in range(4): lat[g] = np.where(isf, dig == g + 1, lat[g])
    ka = sum(lat[g] * KNUCKLES[g][0] for g in range(4)); on = hand_ * ~th * smooth(ka - .075, ka + .085, al) * np.where(isf, 1, smooth(.30, .22, b))
    thenar = hand_ * (dig == 0) * smooth(.04, .24, b) * smooth(.03, .15, al) * smooth(.42, .27, al) * .80; B2 = np.where(th, smooth(.02, .30, ft), 0); C2 = np.where(th, smooth(.44, .62, ft), 0); ta = np.where(th, 1 - B2, thenar * (1 - on))
    W['thumbA'] = hd * ta; W['thumbB'] = hd * np.where(th, B2 * (1 - C2), 0); W['thumbC'] = hd * np.where(th, B2 * C2, 0); rest = hd * np.where(th, 0, 1 - thenar * (1 - on)); q = smooth(.35, .53, ft) * isf; r = smooth(.64, .79, ft) * isf
    for g, name in enumerate(FINGERS[:4]): w = rest * on * lat[g]; W[name + 'A'] = w * (1 - q); W[name + 'B'] = w * q * (1 - r); W[name + 'C'] = w * q * r
    W['hand'] = rest * (1 - on)
    # ---- leg: the crease in front lies higher than behind, between the legs everything stays with the hips longer
    back = smooth(6, -18, f); top, bot = 283 - 4 * back, 243 - 14 * back; drop = 12 * (1 - smooth(0, 15, x)); l = low * smooth(top - drop, bot - .25 * drop, h); l = np.where(leggy, 1, l)
    kn = smooth(154, 128, h) * (low); al2, out_, z = loc.T; fw = low * np.where(reg == G.FOOT, np.maximum(smooth(30, 6, h), smooth(6, 20, al2)), smooth(30, 6, h)); toe = (reg == G.FOOT) * smooth(27, 40, al2)
    W['leg'] = l * (1 - kn); W['shin'] = l * kn * (1 - fw); W['foot'] = l * kn * fw * (1 - toe); W['toe'] = l * kn * fw * toe
    # ---- trunk
    left = np.clip(1 - a - clav - l, 0, 1); hh = h - .12 * (f - 4); nk = smooth(438, 458, h + .22 * np.minimum(0, f)) * smooth(34, 19, x) * ~(low | armish); skull = h - (459 + (20 - f) / 38 * 11); hdw = np.where(headish, np.maximum(.35, smooth(-9, 4, skull)), np.where(reg == G.NECK, smooth(-11, 5, skull), 0)); nk = np.maximum(nk, hdw); cw = smooth(330, 382, hh); sw = smooth(296, 334, hh)
    one = {'head': hdw, 'neck': nk * (1 - hdw), 'chest': (1 - nk) * cw, 'spine': (1 - nk) * (1 - cw) * sw, 'hips': (1 - nk) * (1 - cw) * (1 - sw)}
    names, cols = [], []
    for k, v in one.items(): names.append(k); cols.append(v * left)
    for k, v in {**W, 'clav': clav}.items():
        for S, s in (('L', 1), ('R', 0)): names.append(k + S); cols.append(v * (own == s))
    # at the middle line both legs share
    T = np.array(cols).T; mid = .5 * (1 - smooth(0, 5, x)) * low
    for k in ('leg', 'shin'): i, j = names.index(k + 'L'), names.index(k + 'R'); s = T[:, i] + T[:, j]; big = np.where(own == 1, 1 - mid, mid); T[:, i], T[:, j] = s * big, s * (1 - big)
    o = np.argsort(-T, 1)[:, 4:]; np.put_along_axis(T, o, 0, 1); T[T < .004] = 0; return names, T / T.sum(1, keepdims=True)

def armature(name, col, B):
    """The skeleton as a Blender object. B turns pixels of the sheets into metres."""
    import bpy
    from mathutils import Vector
    R = bones(); ar = bpy.data.armatures.new(name); o = bpy.data.objects.new(name, ar); col.objects.link(o); vl = bpy.context.view_layer; vl.objects.active = o; bpy.ops.object.mode_set(mode='EDIT')
    for n, (parent, a, b, way, deform) in R.items():
        e = ar.edit_bones.new(n); e.head, e.tail = Vector(B(a)), Vector(B(b)); y = (e.tail - e.head).normalized(); w = Vector(B(way) - B(np.zeros(3))); xa = y.cross(w).normalized(); e.align_roll(xa.cross(y)); e.use_deform = deform
        if parent: e.parent = ar.edit_bones[parent]
        e.use_connect = bool(parent) and (ar.edit_bones[parent].tail - e.head).length < 1e-5 and n not in ('hips',)
    bpy.ops.object.mode_set(mode='OBJECT'); kinds = {k: ar.collections.new(k) for k in ('Deform', 'Sockets', 'IK')}
    for b in ar.bones: kinds['Sockets' if b.name in SOCKETS else 'IK' if b.name.startswith(('ik_', 'pole_')) else 'Deform'].assign(b)
    for p in o.pose.bones: p.rotation_mode = 'QUATERNION'
    ar.display_type = 'OCTAHEDRAL'; o.show_in_front = True; ik(o); return o
def ik(o):
    """Switches IK_hand_L and so on (0 or 1) on the armature object: 0 plays the FK keys, 1 lets the limb follow its ik_ and pole_ bones, which every clip moves along.
    IK_grip_L = 1 holds the left hand on the weapon in the right one (bone ik_grip_L, placed by Hold_TwoHanded and Hold_Polearm), whatever the rest of the body does."""
    import bpy, math
    for S in 'LR':
        for low, up, target, pole, prop in (('fore', 'arm', 'ik_hand', 'pole_elbow', 'IK_hand_'), ('shin', 'leg', 'ik_foot', 'pole_knee', 'IK_foot_'), ('fore', 'arm', 'ik_grip_', 'pole_elbow', 'IK_grip_')):
            if prop == 'IK_grip_' and S == 'R': continue
            prop += S; o[prop] = 0.0; o.id_properties_ui(prop).update(min=0., max=1., description='0: FK keys, 1: IK'); end = 'hand' if low == 'fore' else 'foot'
            c = o.pose.bones[low + S].constraints.new('IK'); c.name = prop; c.target = o; c.subtarget = target + S; c.pole_target = o; c.pole_subtarget = pole + S; c.chain_count = 2; c.use_stretch = False
            a, b, p = o.data.bones[up + S], o.data.bones[low + S], o.data.bones[pole + S].head_local; y = a.tail_local - a.head_local; side = (b.tail_local - a.head_local).cross(p - a.head_local).cross(y); xa = a.matrix_local.col[0].xyz; ang = xa.angle(side); c.pole_angle = -ang if xa.cross(side).angle(y) < 1 else ang
            r = o.pose.bones[end + S].constraints.new('COPY_ROTATION'); r.name = prop; r.target = o; r.subtarget = target + S
            for k in (c, r):
                d = k.driver_add('influence').driver; d.type = 'AVERAGE'; v = d.variables.new(); v.targets[0].id = o; v.targets[0].data_path = '["%s"]' % prop
def skin(o, names, T, arm):
    """Gives a mesh its weights and ties it to the skeleton."""
    for j, n in enumerate(names):
        i = np.flatnonzero(T[:, j] > 0)
        if not len(i): continue
        g = o.vertex_groups.get(n) or o.vertex_groups.new(name=n); val = np.round(T[i, j], 4)
        for w in np.unique(val): g.add(i[val == w].tolist(), float(w), 'REPLACE')
    o.parent = arm; m = o.modifiers.new('Armature', 'ARMATURE'); m.object = arm; m.use_deform_preserve_volume = False
if __name__ == '__main__':
    for k, v in bones().items(): print(k, v[0], np.round(v[1], 1), np.round(v[2], 1))
