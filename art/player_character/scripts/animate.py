"""The clips of the player character, 30 pictures a second: blender -b player_character.blend --python animate.py   (writes them into the file)
Poses are given as the sheets show them (where hips, hands and feet are) and solved for the bones, so a planted foot stays where it is to the last micrometre.
Places in metres: x away from the middle (to the side of the limb), f forward, h up from the floor. Turns in degrees.
Walking clips stay on the spot while the ground passes below at ground_speed (a property of the clip); the same clip with _RM moves the root bone forward instead."""
import bpy, math, sys, os, json
import numpy as np
from mathutils import Vector, Matrix, Quaternion
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import rig
FPS = 30; rad = math.radians; FING = rig.FINGERS
def V(x, f, h): return Vector((x, -f, h))                    # to the axes of Blender
def turn(pitch=0, yaw=0, roll=0): return Matrix.Rotation(rad(yaw), 3, 'Z') @ Matrix.Rotation(rad(pitch), 3, 'X') @ Matrix.Rotation(rad(roll), 3, 'Y')      # forward, to the left, towards the left shoulder
# ------------------------------------------------------------------ a pose: numbers only, so that two of them can be mixed
OPEN, LOOSE, FIST, CLAW = (6, 8, 6), (22, 26, 16), (78, 92, 62), (14, 34, 24)
def hand(at, palm, along, elbow=(.5, -.5, -1), curl=LOOSE, thumb=(8, 14, 12), fan=(0, 0, 0, 0)):
    """at: the wrist, seen from the middle between the shoulders and turning with the chest; palm: the way it faces; along: the way the fingers point."""
    return dict(at=at, palm=palm, along=along, elbow=elbow, curl=[c + 0. for c in curl] if np.ndim(curl) == 1 else curl, thumb=tuple(thumb) + (0,) * (5 - len(thumb)), fan=fan)
def foot(x, f, h=0., yaw=0., heel=0., toe=None, knee=(.25, 1, 0), roll=0.):
    """x, f, h: the ball of the foot; heel: how far the heel is up (below 0 the toes are up); toe: bend of the toes, by itself they stay flat on the floor."""
    return dict(ball=(x, f, h), yaw=yaw, heel=heel, toe=max(0, heel) if toe is None else toe, knee=knee, roll=roll)
def pose(hips=(0, 0, 0), turn_=(0, 0, 0), spine=(0, 0, 0), chest=(0, 0, 0), neck=(0, 0, 0), head=(0, 0, 0), clavL=(0, 0), clavR=(0, 0), handL=None, handR=None, footL=None, footR=None, root=(0, 0, 0), camera=(0, 0, 0)):
    d = dict(camera=camera, hips=hips, turn=turn_, spine=spine, chest=chest, neck=neck, head=head, clavL=clavL, clavR=clavR, root=root); o = {k: np.array(v, float) for k, v in d.items()}
    for S, h, f in (('L', handL, footL), ('R', handR, footR)):
        for k, v in h.items(): o['hand%s.%s' % (S, k)] = np.array(v, float)
        for k, v in f.items(): o['foot%s.%s' % (S, k)] = np.array(v, float)
    return o
def mirror(p):
    o = {}
    for k, v in p.items():
        n = k.replace('L', '#').replace('R', 'L').replace('#', 'R'); o[n] = v * [1, -1, -1] if k in ('turn', 'spine', 'chest', 'neck', 'head') else v * [-1, 1, 1] if k in ('hips', 'root', 'camera') else v
    return o
def add(p, **kw): o = dict(p); [o.__setitem__(k.replace('__', '.'), o[k.replace('__', '.')] + np.array(v, float)) for k, v in kw.items()]; return o
def through(keys, t, loop=None):
    """A soft line through poses at their times (cubic, without overshoot on holds); loop: length of a clip that goes round."""
    T = [k for k, _ in keys]; P = [p for _, p in keys]; n = len(T)
    if loop: t %= loop; T = [T[-1] - loop] + T + [T[0] + loop, T[1] + loop]; P = [P[-1]] + P + [P[0], P[1]]; T.insert(0, keys[-2][0] - loop); P.insert(0, keys[-2][1])
    i = max(0, min(len(T) - 2, int(np.searchsorted(T, t, 'right')) - 1)); a, b = T[i], T[i + 1]; u = min(1, max(0, (t - a) / (b - a))); o = {}
    for k in P[i]:
        y0, y1 = P[i][k], P[i + 1][k]; d = (y1 - y0) / (b - a)
        def slope(j):
            if j <= 0 or j >= len(T) - 1: return np.zeros_like(y0)
            l, r = (P[j][k] - P[j - 1][k]) / (T[j] - T[j - 1]), (P[j + 1][k] - P[j][k]) / (T[j + 1] - T[j]); wl, wr = T[j + 1] - T[j], T[j] - T[j - 1]; m = (l * wl + r * wr) / (wl + wr); lim = 3 * np.minimum(np.abs(l), np.abs(r)); return np.where(l * r <= 0, 0, np.clip(m, -lim, lim))
        m0, m1 = slope(i) * (b - a), slope(i + 1) * (b - a); o[k] = (2 * u ** 3 - 3 * u * u + 1) * y0 + (u ** 3 - 2 * u * u + u) * m0 + (3 * u * u - 2 * u ** 3) * y1 + (u ** 3 - u * u) * m1
    return o
# ------------------------------------------------------------------ from the pose to the bones
class Solver:
    def __init__(s, arm): s.arm = arm; s.R = {b.name: b.matrix_local.copy() for b in arm.data.bones}; s.par = {b.name: b.parent.name if b.parent else None for b in arm.data.bones}; s.order = [b.name for b in arm.data.bones]; s.tail = {b.name: b.tail_local.copy() for b in arm.data.bones}; s.far = []; s.bends = []; s.twists = []
    def head(s, n): return s.R[n].translation
    def solve(s, p):
        R, M = s.R, {}; rot = lambda m: m.to_3x3()
        def put(n, r3, at): m = r3.to_4x4(); m.translation = at; M[n] = m
        def follow(n): M[n] = M[s.par[n]] @ R[s.par[n]].inverted() @ R[n]
        def bend(n, a): follow(n); q = rot(M[s.par[n]] @ R[s.par[n]].inverted()); put(n, q @ turn(*a) @ rot(R[n]), M[n].translation)
        put('root', rot(R['root']), s.head('root') + V(*p['root'])); base = V(*p['root']); put('hips', turn(*p['turn']) @ rot(R['hips']), s.head('hips') + base + V(*p['hips'])); [bend(k, p[k]) for k in ('spine', 'chest', 'neck', 'head')]
        ch = rot(M['chest']) @ rot(R['chest']).transposed(); mid = (M['chest'] @ R['chest'].inverted()) @ ((s.head('armL') + s.head('armR')) / 2)
        for S, sd in (('L', 1), ('R', -1)):
            W = lambda v: V(v[0] * sd, v[1], v[2]); g = lambda k, t: p['%s%s.%s' % (k, S, t)]
            up, fw = p['clav' + S]; follow('clav' + S); put('clav' + S, ch @ Matrix.Rotation(rad(-fw * sd), 3, 'Z') @ Matrix.Rotation(rad(-up * sd), 3, 'Y') @ rot(R['clav' + S]), M['clav' + S].translation)
            def limb(a, b, end, top, pole, flip):
                """Two bones to a target; the joint points to the pole. Returns where the joint is."""
                l1, l2 = (s.head(b) - s.head(a)).length, (s.head(end) - s.head(b)).length; d = end_at - top; n = d.length; s.far.append((round(n / (l1 + l2), 3), a)); n = min(n, (l1 + l2) * .9995); d.normalize(); side = (pole - d * pole.dot(d)).normalized(); c = (l1 * l1 + n * n - l2 * l2) / (2 * l1 * n); j = top + d * (l1 * c) + side * (l1 * math.sqrt(max(0, 1 - c * c))); hinge = side.cross(d).normalized(); e = top + d * n
                for k, u, h in ((a, j - top, hinge * flip), (b, e - j, hinge)):
                    y = u.normalized(); x = (h - y * h.dot(y)).normalized(); m = Matrix((x, y, x.cross(y))).transposed(); tilt = rot(R[k]).transposed() @ rest_dir[k]; put(k, m @ tilt, top if k == a else j)
                return j, e
            # a bone's own axes in rest may differ a little from the hinge; keep that difference
            rest_dir = {}
            for a, b, end, way, flip in (('arm' + S, 'fore' + S, 'hand' + S, V(0, -1, 0), 1), ('leg' + S, 'shin' + S, 'foot' + S, V(0, 1, 0), -1)):
                d = (s.head(end) - s.head(a)).normalized(); hinge = (way - d * way.dot(d)).normalized().cross(d)
                for k, u, h in ((a, s.head(b) - s.head(a), hinge * flip), (b, s.head(end) - s.head(b), hinge)): y = u.normalized(); x = (h - y * h.dot(y)).normalized(); m = Matrix((x, y, x.cross(y))).transposed(); rest_dir[k] = rot(R[k]) @ m.transposed() @ rot(R[k])
            # ---- arm
            top = M['clav' + S] @ R['clav' + S].inverted() @ s.head('arm' + S); end_at = mid + ch @ W(g('hand', 'at')); pole = (ch @ W(g('hand', 'elbow'))).normalized(); u, pn = (ch @ W(g('hand', 'along'))).normalized(), ch @ W(g('hand', 'palm'))
            if 'hand%s.shaft' % S in p:                                                      # a fist on a handle: the hand goes on in the line of the forearm as far as the handle lets it
                sh, gp, off = (ch @ W(g('hand', 'shaft'))).normalized(), mid + ch @ W(g('hand', 'grip')), g('hand', 'inside')
                for _ in range(12): u = (u - sh * u.dot(sh)).normalized(); pn = u.cross(sh) * sd; end_at = gp - u * off[0] - pn * off[1] - sh * off[2]; j, e = limb('arm' + S, 'fore' + S, 'hand' + S, top, pole, 1); s.far.pop(); u = (e - j).normalized()
                u = (u - sh * u.dot(sh)).normalized(); pn = u.cross(sh) * sd
            j, e = limb('arm' + S, 'fore' + S, 'hand' + S, top, pole, 1); fa = (e - j).normalized(); b = math.degrees(u.angle(fa))
            if 'hand%s.shaft' % S not in p and b > 20: q = Matrix.Rotation(rad((b - 20) * .7), 3, u.cross(fa)); u, pn = q @ u, q @ pn                                 # a free wrist gives way long before it hurts
            s.bends.append((round(math.degrees(u.angle(e - j))), S)); pn = (pn - u * pn.dot(u)).normalized(); x = u.cross(pn); put('hand' + S, Matrix((x, u, x.cross(u))).transposed(), e)
            frame = rot(M['fore' + S]) @ rot(R['fore' + S]).transposed() @ rot(R['hand' + S]); q = (rot(M['hand' + S]) @ frame.transposed()).to_quaternion(); ax = rot(M['fore' + S]).col[1]; tw = 2 * math.atan2(Vector((q.x, q.y, q.z)).dot(ax), q.w); tw = (tw + math.pi) % (2 * math.pi) - math.pi; s.twists.append(round(math.degrees(tw) * sd))
            for k, a in (('foreHalf', .5), ('foreFull', .96)): follow(k + S); put(k + S, Matrix.Rotation(tw * a, 3, ax) @ rot(M[k + S]), M[k + S].translation)
            qa = rot(M['arm' + S]) @ rot(R['arm' + S]).transposed(); base_q = rot(M['clav' + S]) @ rot(R['clav' + S]).transposed(); y0 = base_q @ rot(R['arm' + S]).col[1]; y1 = rot(M['arm' + S]).col[1]; sw = y0.rotation_difference(y1).to_matrix() @ base_q; half = sw.to_quaternion().slerp(qa.to_quaternion(), .5).to_matrix(); put('armHalf' + S, half @ rot(R['armHalf' + S]), top)
            # ---- fingers: every joint turns on its own axis
            cv = g('hand', 'curl'); cv = np.tile(cv, (4, 1)) if cv.ndim == 1 else cv; fan = g('hand', 'fan')
            def joint(n, a, side=0, roll=0): follow(n); m = rot(M[n]); put(n, m @ Matrix.Rotation(rad(side), 3, 'Z') @ Matrix.Rotation(rad(roll), 3, 'Y') @ Matrix.Rotation(rad(a), 3, 'X'), M[n].translation)
            for i, n in enumerate(FING[:4]):
                close = min(1, max(0, (cv[i][0] - 20) / 60)); gather = (-7, -1, 4, 11)[i] * close
                for c, a in zip('ABC', cv[i]): joint(n + c + S, a, (fan[i] + gather) * sd if c == 'A' else 0)
            t = g('hand', 'thumb'); [joint('thumb' + c + S, a, t[3] * sd if c == 'A' else 0, t[4] * sd if c == 'A' else 0) for c, a in zip('ABC', t)]
            # ---- leg
            yaw, heel, roll = (float(g('foot', k)) for k in ('yaw', 'heel', 'roll')); q = Matrix.Rotation(rad(yaw * sd), 3, 'Z') @ Matrix.Rotation(rad(heel), 3, Matrix.Rotation(rad(17 * sd), 3, 'Z') @ Vector((1, 0, 0))) @ Matrix.Rotation(rad(roll * sd), 3, 'Y')
            floor = lambda v: Vector((v.x, v.y, 0)); pv = floor(s.head('toe' + S)); ball = V(g('foot', 'ball')[0] * sd, g('foot', 'ball')[1], g('foot', 'ball')[2]) + base
            if heel < 0: hl = pv - (pv - floor(s.head('foot' + S))) * 1.35; end_at = ball + Matrix.Rotation(rad(yaw * sd), 3, 'Z') @ (hl - pv) + q @ (s.head('foot' + S) - hl)           # on the heel, toes up
            else: tj = s.head('toe' + S); end_at = ball + tj - pv + q @ (s.head('foot' + S) - tj)                                        # rolls about the joint of the toes, so toes on the floor do not creep
            top = M['hips'] @ R['hips'].inverted() @ s.head('leg' + S); kd = W(g('foot', 'knee')); kd = Matrix.Rotation(rad(float(p['turn'][1]) * .5), 3, 'Z') @ kd; kj, e = limb('leg' + S, 'shin' + S, 'foot' + S, top, kd.normalized(), -1); put('foot' + S, q @ rot(R['foot' + S]), e); joint('toe' + S, max(float(g('foot', 'toe')), heel - math.degrees(math.asin(min(1, max(0, g('foot', 'ball')[2]) / .062))) if heel > 0 else -99))     # near the floor the toes give way instead of going into it
            # ---- the handles for IK go with the limbs
            M['ik_hand' + S] = M['hand' + S].copy(); M['ik_foot' + S] = M['foot' + S].copy(); M['ik_hand' + S].translation = e0 = M['hand' + S].translation.copy()
            for k, jt, a, b in (('pole_elbow', j, top_arm(M, S), e0), ('pole_knee', kj, top, e)): out = jt - (a + (b - a) * ((jt - a).dot(b - a) / (b - a).length_squared)); put(k + S, rot(R[k + S]), jt + out.normalized() * .4)
        follow('grip_socket_R'); M['ik_grip_L'] = M['handL'].copy()
        for n in s.order:
            if n not in M: follow(n)
        M['Camera_1P'].translation += V(*p['camera'])
        return M
    def basis(s, M): return {n: (R_ if not s.par[n] else M[s.par[n]] @ s.R[s.par[n]].inverted() @ s.R[n]).inverted() @ M[n] for n, R_ in s.R.items()}
def top_arm(M, S): return M['arm' + S].translation
def write(solver, name, frames, loop, only=None, **extra):
    """Poses for the pictures 0..n as an action; a looping clip ends on its first picture."""
    from bpy_extras import anim_utils
    old = bpy.data.actions.get(name); old and bpy.data.actions.remove(old); act = bpy.data.actions.new(name); act.use_fake_user = True; slot = act.slots.new('OBJECT', 'Player'); bag = anim_utils.action_ensure_channelbag_for_slot(act, slot); B = [solver.basis(solver.solve(p)) for p in frames]; n = len(B); t = np.arange(n, dtype=float)
    for b in solver.order:
        if (b not in only) if only else (b == 'ik_grip_L' and 'two_hands' not in extra): continue                     # a pose for a layer moves its own bones only
        q = np.array([m[b].to_quaternion() for m in B]);
        for i in range(1, n): q[i] = -q[i] if q[i] @ q[i - 1] < 0 else q[i]
        tracks = [('rotation_quaternion', q)]
        if b in ('root', 'hips', 'Camera_1P') or b.startswith(('ik_', 'pole_')): tracks.append(('location', np.array([m[b].translation for m in B])))
        for path, val in tracks:
            still = np.ptp(val, axis=0).max() < 1e-6; idx = [0, n - 1] if still else range(n)
            for c in range(val.shape[1]):
                fc = bag.fcurves.new('pose.bones["%s"].%s' % (b, path), index=c, group_name=b); fc.keyframe_points.add(len(idx)); co = np.stack([t[list(idx)], val[list(idx), c]], 1); fc.keyframe_points.foreach_set('co', co.ravel()); fc.keyframe_points.foreach_set('interpolation', [1] * len(idx)); fc.update()
    act.use_frame_range = True; act.frame_start, act.frame_end = 0, n - 1; act.use_cyclic = loop; act['loop'] = loop; act['seconds'] = (n - 1) / FPS
    for k, v in extra.items():
        if k == 'marks':
            for m, at in v.items(): act.pose_markers.new(m).frame = int(at)
        else: act[k] = v
    return act
def level(arm):
    """Turns the poles so that knees and elbows by IK lie exactly where the keys have them (Blender counts the pole angle from the line between both ends, not from the bone)."""
    a = bpy.data.actions['Crouch_Idle']; arm.animation_data.action = a; arm.animation_data.action_slot = a.slots[0]; sc = bpy.context.scene; P = arm.pose.bones
    for S in 'LR':
        for low, prop in (('fore', 'IK_hand_'), ('shin', 'IK_foot_')):
            sc.frame_set(0); bpy.context.view_layer.update(); goal = P[low + S].matrix.translation.copy(); arm[prop + S] = 1.; c = P[low + S].constraints[prop + S]; mid = c.pole_angle
            def off(x): c.pole_angle = x; arm.update_tag(); sc.frame_set(0); bpy.context.view_layer.update(); return (P[low + S].matrix.translation - goal).length
            lo, hi = mid - .35, mid + .35
            for _ in range(26):
                x, y = lo + (hi - lo) * .382, lo + (hi - lo) * .618
                if off(x) < off(y): hi = y
                else: lo = x
            best = (lo + hi) / 2; off(best); arm[prop + S] = 0.; arm.update_tag()
            if prop == 'IK_hand_' and S == 'L': P[low + S].constraints['IK_grip_L'].pole_angle = best
# ------------------------------------------------------------------ the key poses of the sheets
import clips
def main():
    arm = bpy.data.objects['Player_Rig']; arm.animation_data_create(); bpy.context.scene.render.fps = FPS; s = Solver(arm); out = {}
    for name, c in clips.make(sys.modules[__name__]).items():
        s.far = []; s.bends = []; s.twists = []; a = write(s, name, c['frames'], c['loop'], **c.get('extra', {})); out[name] = [len(c['frames']) - 1, 'loop' if c['loop'] else 'once', 'reach %.3f %s picture %d' % (*max(s.far), s.far.index(max(s.far)) // 4), 'wrist bend %d %s picture %d' % (*max(s.bends), s.bends.index(max(s.bends)) // 2), 'forearm turn %d to %d' % (min(s.twists), max(s.twists))]
    level(arm); a = bpy.data.actions['Idle_Relaxed']; arm.animation_data.action = a; arm.animation_data.action_slot = a.slots[0]; bpy.context.scene.frame_set(0); bpy.context.preferences.filepaths.save_version = 0; bpy.ops.wm.save_mainfile(); print('RESULT', json.dumps(out))
if __name__ == '__main__': sys.modules['animate'] = sys.modules['__main__']; main()
