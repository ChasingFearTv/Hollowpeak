"""The clips themselves, after sheet 4 (third person) and sheet 5 (first person). See animate.py for what the numbers mean."""
import numpy as np
import rig as R
T, PI = 1 / 30, np.pi
def make(A):
    # The places of the hands below were taken from the sheets, with the short arms drawn there. REACH takes them out from the shoulder as far as the arms have grown, so elbows keep
    # their angles; in first person the same places are kept in the picture and the camera stays nearer to the eyes instead.
    REACH, shoulder, eye = [R.LONG], np.array([.158, 0, 0]), np.array([0, .10, .029])
    def H(at, *a, **k): at = np.array(at, float); return A.hand(shoulder + (at - shoulder) * REACH[0] if REACH[0] else at + eye, *a, **k)
    F, P, add, mirror, through = A.foot, A.pose, A.add, A.mirror, A.through; FIST, OPEN, LOOSE, CLAW = A.FIST, A.OPEN, A.LOOSE, A.CLAW; GT = (26, 30, 42); out = {}
    def clip(name, frames, loop, **extra): out[name] = dict(frames=frames, loop=loop, extra=extra)
    wave = lambda i, n, k=1, shift=0.: np.sin(2 * PI * (k * i / n + shift))
    def fist(x, f, h, palm, along, elbow): return H((x, f, h), palm, along, elbow, FIST, GT)
    # ---------------------------------------------------------------- stance of sheet 1
    side = H((.245, .035, -.335), (-.9, -.35, .05), (.10, .16, -1), (.35, -1, -.1), [(14, 20, 12), (18, 24, 15), (22, 28, 17), (26, 30, 18)], (6, 10, 10))
    rest = P(hips=(0, 0, -.006), handL=side, handR=side, footL=F(.163, .075, yaw=0), footR=F(.163, .075, yaw=0)); n = 90
    clip('Idle_Relaxed', [add(rest, hips=(.004 * wave(i, n), 0, .002 * wave(i, n, 2, .6)), chest=(1.1 * wave(i, n, 2), .6 * wave(i, n), 0), spine=(-.5 * wave(i, n, 2), 0, .5 * wave(i, n)), head=(-.8 * wave(i, n, 2, -.05), 1.6 * wave(i, n, 1, .2), 0), clavL=(.9 * wave(i, n, 2), 0), clavR=(.9 * wave(i, n, 2), 0), handL__at=(.002 * wave(i, n, 2), .004 * wave(i, n, 1, .1), .003 * wave(i, n, 2)), handR__at=(.002 * wave(i, n, 2), .004 * wave(i, n, 1, .4), .003 * wave(i, n, 2))) for i in range(n + 1)], True)
    # ---------------------------------------------------------------- 1 idle ready
    gl, gr = fist(.115, .235, -.105, (-.75, -.55, -.1), (-.45, .35, .80), (.75, -.35, -1)), fist(.125, .205, -.085, (-.75, -.55, -.1), (-.40, .30, .85), (.80, -.35, -1))
    ready = P(hips=(0, -.01, -.072), turn_=(3, -8, 0), spine=(3, 2, 0), chest=(4, 3, 0), neck=(-4, 2, 0), head=(-5, 2, 0), clavL=(2, 8), clavR=(2, 8), handL=gl, handR=gr, footL=F(.265, .17, yaw=10, knee=(.45, 1, 0)), footR=F(.265, -.05, yaw=22, knee=(.55, 1, 0))); n = 48
    breathe = lambda p, i, n: add(p, hips=(.006 * wave(i, n), 0, .007 * wave(i, n, 2, -.1)), chest=(1.5 * wave(i, n, 2), 1.2 * wave(i, n), 0), spine=(-.6 * wave(i, n, 2), 0, .8 * wave(i, n)), head=(-.9 * wave(i, n, 2, -.06), -1.0 * wave(i, n), 0), clavL=(1.2 * wave(i, n, 2), 0), clavR=(1.2 * wave(i, n, 2), 0), handL__at=(0, .006 * wave(i, n, 1, .1), .009 * wave(i, n, 2, -.12)), handR__at=(0, .006 * wave(i, n, 1, .6), .009 * wave(i, n, 2, -.18)))
    clip('Idle_Ready', [breathe(ready, i, n) for i in range(n + 1)], True)
    # ---------------------------------------------------------------- walking clips: a foot belongs to the ground while it stands on it
    def stride(speed, cycle, stand, front, width, swing, yaw, strike, off, knee, lift):
        """Gives the foot for a share of its cycle; 0 is the moment it lands. lift: height, heel and toes on the first picture in the air. Until then the foot goes back with the
        ground, so the tips of the toes are clear of it before the foot starts forward."""
        D = speed * cycle; n = round(cycle / T); up = np.ceil(stand * n - 1e-6) / n
        def ground(u): k = u / stand; heel = strike * max(0, 1 - k / .22) if k < .22 else off * max(0, (k - .55) / .45) ** 1.6; return F(width, front - D * u, 0, yaw, heel, knee=knee)
        K = [(stand - .06, ground(stand - .06)), (stand, ground(stand)), (up, F(width, front - D * up, lift[0], yaw, *lift[1:], knee=knee))] + [(stand + (1 - stand) * u, F(width + w, f, h, yaw, heel, toe, knee=knee)) for u, w, f, h, heel, toe in swing] + [(1, ground(0)), (1.05, {**ground(.05)})]; K = [(t, {k: np.array(v, float) for k, v in p.items()}) for t, p in K]
        return lambda u: ground(u % 1) if u % 1 <= stand else through(K, u % 1)
    def walker(name, n, speed, foot, body):
        fr = []
        for i in range(n + 1): u = i / n; p = body(u); [p.update({'foot%s.%s' % (S, k): np.array(v, float) for k, v in foot(u + o).items()}) for S, o in (('L', 0), ('R', .5))]; fr.append(p)
        clip(name, fr, True, ground_speed=speed); clip(name + '_RM', [add(p, root=(0, speed * i * T, 0)) for i, p in enumerate(fr)], False, ground_speed=speed, root_motion=True)
    d = F(.1, 0); c, s = lambda u, k=1, o=0.: np.cos(2 * PI * (k * u + o)), lambda u, k=1, o=0.: np.sin(2 * PI * (k * u + o))
    # ---------------------------------------------------------------- 2 run stride
    run = stride(3.3, 20 * T, .33, .385, .085, [(.28, .01, -.44, .33, 88, 8), (.52, .01, -.10, .27, 62, 5), (.76, 0, .33, .17, 12, 0), (.93, 0, .43, .055, -14, -6)], -8, -14, 46, (.06, 1, 0), (.045, 50, 25))
    # the arm passes from behind (elbow high, fist at the hip) to the front (fist before the chin)
    back, fore = fist(.235, -.125, -.235, (-1, -.1, .1), (.05, .55, -.80), (.55, -1, .25), ), fist(.115, .275, -.03, (-.9, -.35, 0), (-.30, .45, .85), (.55, -.35, -1)); mid = fist(.205, .10, -.245, (-1, -.1, 0), (-.05, .95, -.05), (.35, -1, -.35))
    def arm(u): return through([(0, {k: np.array(v, float) for k, v in back.items()}), (.25, {k: np.array(v, float) for k, v in mid.items()}), (.5, {k: np.array(v, float) for k, v in fore.items()}), (.75, {k: np.array(v, float) for k, v in mid.items()})], u % 1, 1)
    def rb(u):
        # u 0: the left foot lands, so the left arm is behind
        p = P(hips=(.010 * s(u, 1, -.02), .015, -.078 - .028 * c(u, 2, -.17)), turn_=(17, -9 * c(u, 1, -.02), 3.5 * s(u)), spine=(6, 7 * c(u), -2 * s(u)), chest=(4 + 1.5 * c(u, 2), 13 * c(u), -1.5 * s(u)), neck=(-8, -5 * c(u), 0), head=(-15 - 1.5 * c(u, 2, -.1), -6 * c(u), 0), clavL=(3, -9 * c(u)), clavR=(3, 9 * c(u)), handL=H(**{k: 0 for k in ('at', 'palm', 'along', 'elbow')}), handR=H(**{k: 0 for k in ('at', 'palm', 'along', 'elbow')}), footL=d, footR=d)
        for S, o in (('L', -.02), ('R', .48)): p.update({'hand%s.%s' % (S, k): v for k, v in arm(u + o).items()})
        return p
    walker('Run_Stride', 20, 3.3, run, rb)
    # ---------------------------------------------------------------- 3 crouch and sneak
    hang = lambda x, f, h: H((x, f, h), (-.45, -.55, -.5), (.10, .55, -1), (.9, -.45, .15), CLAW, (4, 10, 8), (-5, -1, 3, 7))
    low = P(hips=(.01, -.10, -.475), turn_=(17, -6, 0), spine=(13, -2, 0), chest=(12, 0, 0), neck=(-16, 3, 0), head=(-17, 4, 0), clavL=(0, 8), clavR=(2, 4), handL=hang(.385, .135, -.245), handR=hang(.375, .02, -.265), footL=F(.15, -.15, yaw=4, heel=58, knee=(.75, 1, -.25)), footR=F(.15, .20, yaw=8, knee=(.35, 1, 0))); n = 60
    clip('Crouch_Idle', [add(low, hips=(.004 * wave(i, n), 0, .005 * wave(i, n, 2)), chest=(1.3 * wave(i, n, 2), 1.0 * wave(i, n), 0), head=(-1 * wave(i, n, 2, -.05), 7 * wave(i, n), 0), handL__at=(0, .004 * wave(i, n), .005 * wave(i, n, 2, -.1)), handR__at=(0, -.004 * wave(i, n), .005 * wave(i, n, 2, -.1))) for i in range(n + 1)], True)
    sneak = stride(.85, 34 * T, .60, .27, .105, [(.30, .01, -.22, .11, 38, 10), (.60, .01, .07, .12, 16, 4), (.88, 0, .25, .05, -8, -4)], 2, -9, 34, (.30, 1, 0), (.022, 36, 26))
    def sb(u):
        h = lambda o: H((.255 + .01 * c(u, 1, o), .135 - .075 * c(u, 1, o), -.235 + .02 * c(u, 2, o)), (-.55, -.45, -.5), (.02, .8, -.65), (.9, -.6, .05), CLAW, (4, 10, 8), (-4, -1, 2, 5))
        return P(hips=(.022 * s(u, 1, -.05), -.045, -.235 - .012 * c(u, 2, -.1)), turn_=(20, -7 * c(u), 2.5 * s(u)), spine=(10, 4 * c(u), 0), chest=(9, 8 * c(u), 0), neck=(-14, -3 * c(u), 0), head=(-17, -4 * c(u), 0), clavL=(1, 4 - 3 * c(u)), clavR=(1, 4 + 3 * c(u)), handL=h(0), handR=h(.5), footL=d, footR=d)
    walker('Sneak_Walk', 34, .85, sneak, sb)
    # ---------------------------------------------------------------- 4 jump
    st = P(hips=(0, -.005, -.03), turn_=(3, 0, 0), chest=(2, 0, 0), head=(-3, 0, 0), handL=H((.235, .06, -.32), (-1, -.2, 0), (.05, .2, -1), (.4, -1, 0)), handR=H((.235, .06, -.32), (-1, -.2, 0), (.05, .2, -1), (.4, -1, 0)), footL=F(.175, .075, yaw=4), footR=F(.175, .075, yaw=4))
    swing = H((.225, -.215, -.235), (-.9, .2, .2), (.15, -.45, -.9), (.3, -1, .4), (20, 20, 12)); dip = P(hips=(0, -.10, -.265), turn_=(27, 0, 0), spine=(8, 0, 0), chest=(8, 0, 0), neck=(-10, 0, 0), head=(-15, 0, 0), clavL=(-2, -6), clavR=(-2, -6), handL=swing, handR=swing, footL=F(.175, .075, yaw=4), footR=F(.175, .075, yaw=4))
    reach = H((.255, .155, .165), (-.35, .8, -.2), (.25, .2, 1), (1, -.3, -.3), OPEN, (0, 4, 4), (-7, -2, 3, 9)); push = P(hips=(0, .045, .030), turn_=(2, 0, 0), chest=(-4, 0, 0), neck=(-4, 0, 0), head=(-6, 0, 0), clavL=(13, 4), clavR=(13, 4), handL=reach, handR=reach, footL=F(.165, .075, 0, 4, 58), footR=F(.165, .075, 0, 4, 58))
    airL = H((.455, .065, .215), (-.1, 1, .1), (.62, .08, 1), (.45, -.5, -1), OPEN, (-4, 0, 0), (-9, -3, 4, 11)); airR = H((.465, .075, .195), (-.1, 1, .1), (.70, .08, 1), (.45, -.5, -1), OPEN, (-4, 0, 0), (-9, -3, 4, 11))
    air = P(hips=(0, 0, .01), turn_=(-3, -10, 2), spine=(-4, 3, 0), chest=(-7, 5, 0), neck=(-2, 2, 0), head=(-5, 2, 0), clavL=(20, -2), clavR=(20, -2), handL=airL, handR=airR, footL=F(.235, -.04, .36, 10, 62, 6, knee=(.85, 1, 0)), footR=F(.165, -.07, .05, 2, 46, 8, knee=(.2, 1, 0)))
    fall = P(hips=(0, -.01, .01), turn_=(5, -2, 0), chest=(0, 1, 0), head=(3, 0, 0), clavL=(9, 2), clavR=(9, 2), handL=H((.325, .11, .02), (-.2, .5, -.8), (.9, .25, .25), (.7, -.8, -.4), OPEN, (0, 4, 4)), handR=H((.325, .11, .02), (-.2, .5, -.8), (.9, .25, .25), (.7, -.8, -.4), OPEN, (0, 4, 4)), footL=F(.175, .075, .045, 4, 18, 6), footR=F(.175, .075, .045, 4, 18, 6))
    out_ = H((.30, .165, -.215), (-.4, -.3, -.9), (.25, .9, -.3), (.9, -.7, -.1), LOOSE); land = P(hips=(0, -.095, -.27), turn_=(25, 0, 0), spine=(7, 0, 0), chest=(6, 0, 0), neck=(-9, 0, 0), head=(-14, 0, 0), clavL=(1, 4), clavR=(1, 4), handL=out_, handR=out_, footL=F(.175, .075, yaw=4), footR=F(.175, .075, yaw=4)); touch = add(fall, hips=(0, -.015, -.035), footL__ball=(0, 0, -.045), footR__ball=(0, 0, -.045), footL__heel=-6, footR__heel=-6, footL__toe=-6, footR__toe=-6)
    K = [(0, st), (7, dip), (9, dip), (12, push), (19, air), (26, fall), (28, touch), (32, land), (42, st)]; up, dn = 12, 28; v = [0 if not up < i < dn else .5 * 9.81 * (i - up) * (dn - i) * T * T for i in range(43)]
    fr = [through(K, i) for i in range(43)]
    for i, p in enumerate(fr):
        if i <= 9 or i >= 29: [p.update({'foot%s.ball' % S: st['foot%s.ball' % S], 'foot%s.yaw' % S: st['foot%s.yaw' % S]}) for S in 'LR']
        if 9 < i <= 12 or i == 28: [p.update({'foot%s.ball' % S: st['foot%s.ball' % S].copy(), 'foot%s.yaw' % S: st['foot%s.yaw' % S]}) for S in 'LR']
    clip('Jump_Airborne', fr, False, marks=dict(takeoff=up, apex=20, land=dn)); clip('Jump_Airborne_RM', [add(p, root=(0, 0, h)) for p, h in zip(fr, v)], False, marks=dict(takeoff=up, apex=20, land=dn), root_motion=True)
    # ---------------------------------------------------------------- 5 swing and reach: right arm, from the ready stance and back to it
    guard = fist(.17, .16, -.245, (-.8, -.2, .5), (-.25, 1, .15), (.6, -1, -.5))
    wind = {**P(hips=(-.045, -.04, -.085), turn_=(3, -24, 0), spine=(2, -9, 0), chest=(2, -17, 0), neck=(-3, 14, 0), head=(-4, 22, 0), clavL=(3, 14), clavR=(5, -12), handL=fist(.10, .255, -.06, (-.8, -.4, 0), (-.35, .6, .7), (.7, -.3, -1)), handR=fist(.265, -.085, .015, (-.3, .2, -1), (-.45, .8, .35), (.9, -.8, .15)), footL=F(.255, .23, .075, 10, -6, -4, knee=(.45, 1, 0)), footR=F(.265, -.05, yaw=22, knee=(.6, 1, 0)))}
    hit = {**P(hips=(.035, .165, -.165), turn_=(7, 20, 0), spine=(4, 10, 0), chest=(4, 20, 0), neck=(-3, -14, 0), head=(-5, -20, 0), clavL=(0, -6), clavR=(7, 17), handL=guard, handR=fist(-.005, .318, .075, (.25, -.1, -1), (-.42, .9, .42), (.95, -.1, -.25)), footL=F(.235, .43, yaw=10, knee=(.30, 1, 0)), footR=F(.265, -.05, yaw=22, heel=30, knee=(.25, 1, 0)))}
    past = add(hit, hips=(.006, .006, -.008), turn=(1, 6, 0), chest=(2, 7, 0), head=(0, -6, 0), handR__at=(-.055, -.035, -.035), footR__heel=6, footR__toe=6)
    back_step = {k: (past[k] + ready[k]) / 2 for k in past}; back_step['footL.ball'] = np.array([.25, .30, .05]); back_step['footL.heel'] = np.array(4.); wind['footL.toe'] = np.array(0.)
    clip('Swing_Reach', [through([(0, ready), (7, wind), (10, add(wind, chest=(0, -2, 0), footL__ball=(-.005, .09, .0))), (13, hit), (15, past), (19, past), (23, {**back_step}), (28, ready)], i) for i in range(29)], False, marks=dict(hit=13))
    # ---------------------------------------------------------------- first person: the head stays still, the hands are placed in the picture of the camera
    # Camera_1P moves back and down a little in these clips: the game puts its camera on that bone and sees the hands as sheet 5 draws them
    REACH[0] = 0; calm = dict(turn_=(0, 0, 0), footL=F(.163, .075), footR=F(.163, .075), camera=(0, -.105, -.046))
    def view(l, r, cl=(4, 12), cr=(4, 12), yaw=0.): return P(hips=(0, 0, -.006), clavL=cl, clavR=cr, chest=(0, yaw, 0), neck=(0, -yaw, 0), handL=l, handR=r, **calm)
    def steady(p, i, n, a=1.): return add(p, handL__at=(.002 * a * wave(i, n), .003 * a * wave(i, n, 1, .2), .006 * a * wave(i, n, 1, .0)), handR__at=(.002 * a * wave(i, n, 1, .1), .003 * a * wave(i, n, 1, .3), .006 * a * wave(i, n, 1, .08)), handL__along=(0, 0, .03 * a * wave(i, n, 1, .1)), handR__along=(0, 0, .03 * a * wave(i, n, 1, .18)))
    low_ = (.75, -.25, -1); easy = [(24, 30, 18), (34, 42, 26), (42, 50, 30), (48, 54, 30)]; rel = H((.205, .285, .055), (-.62, -.34, -.66), (-.66, .62, .34), low_, easy, (6, 14, 12), (-3, -1, 2, 4)); idle = view(rel, rel); n = 75
    clip('1P_Idle', [steady(idle, i, n) for i in range(n + 1)], True, first_person=True)
    openL = H((.190, .285, .075), (-.15, .75, -.62), (-.55, .50, .74), low_, [(4, 12, 10), (12, 20, 14), (20, 28, 18), (28, 36, 22)], (-6, 4, 6), (-9, -2, 4, 10)); fistR = fist(.200, .270, .065, (-.85, -.50, .10), (-.38, .42, .82), low_); combat = view(openL, fistR); n = 48
    clip('1P_Combat_Ready', [steady(combat, i, n, 1.3) for i in range(n + 1)], True, first_person=True)
    fl = lambda x, f, h: fist(x, f, h, (-.55, -.30, -.78), (-.62, .70, .30), low_)
    draw = view(fl(.215, .270, .040), H((.255, .190, .080), (-.35, .60, -.70), (-.25, .55, .80), low_, CLAW, (0, 8, 8), (-6, -2, 3, 7)), (4, 14), (8, 0), 5)
    go = view(fl(.215, .265, .045), H((.140, .330, .130), (-.12, .78, -.60), (-.50, .46, .78), low_, [(-2, 8, 8), (8, 16, 12), (14, 22, 14), (22, 30, 18)], (-14, 0, 2), (-11, -3, 5, 12)), (4, 6), (12, 18), -6)
    grab = add(go, handR__at=(-.030, -.040, -.045), handR__along=(-.20, .15, -.45)); clip('1P_Reach_Swing', [through([(0, combat), (5, draw), (10, go), (12, go), (16, grab), (24, combat)], i) for i in range(25)], False, first_person=True, marks=dict(hit=10))
    # ---------------------------------------------------------------- holding things, sheets 6 to 10. A handle has its middle in grip_socket_R and points along s
    BEND = np.array([(64, 48, 29), (72, 54, 33), (62, 58, 18), (54, 42, 20)], float); CLOSE = np.array([(-7, -1, 4, 11)[k] * (1 - min(1, (BEND[k][0] - 20) / 60)) for k in range(4)]); o = R.hand(*R.GRIP) - R.WRIST; u0 = R.hand(.47, -.02, .012) - R.WRIST; u0 /= np.linalg.norm(u0); p0 = np.array([0, 0, -1.]) + u0 * u0[2]; p0 /= np.linalg.norm(p0); t0 = np.array([0, 1., 0]); IN = [float(o @ v) * 1.735 / 573 for v in (u0, p0, t0)]
    def gripped(side, at, s, elbow):
        """A fist around a handle. at: the middle of the fist, s: to the blade. The solver lays the hand in the line of the forearm. x to the left of the body for both hands."""
        m = np.array([side, 1, 1.]); h = A.hand((0, 0, 0), (0, 0, -1), (0, 1, .2), elbow, BEND, (47, 2, 8, 25, -11), CLOSE); h.update(grip=np.array(at, float) * m, shaft=np.array(s, float) * m / np.linalg.norm(s), inside=np.array(IN)); return h
    arm_ = lambda S: {n + S for n in ['clav', 'armHalf', 'arm', 'fore', 'foreHalf', 'foreFull', 'hand'] + [f + c for f in A.FING for c in 'ABC']}; unit = lambda v: np.array(v, float) / np.linalg.norm(v); still = dict(footL=F(.163, .075), footR=F(.163, .075), hips=(0, 0, -.006))
    def hold(name, l, r, cl, cr, both, **extra): p = P(handL=l, handR=r, clavL=cl, clavR=cr, **still); clip(name, [p, p], True, only=arm_('R') | (arm_('L') if both else set()) | ({'ik_grip_L'} if 'two_hands' in extra else set()), layer='upper body: arms only', **extra)
    def first(name, l, r, cl=(4, 12), cr=(4, 12), **extra):
        p = view(l, r, cl, cr); n = 75; move = lambda i: {k.replace('.', '__'): (0, .003 * wave(i, n, 1, .2), .006 * wave(i, n)) for k in p if k in ('handL.at', 'handR.at', 'handL.grip', 'handR.grip')}; clip(name, [add(p, **move(i)) for i in range(n + 1)], True, first_person=True, **extra)
    cam = lambda r, u, d: np.array([-r, d, u + .190])                             # a place in the picture of the first person: right, up, ahead
    # one hand: the arm hangs, the sword goes ahead and a little down
    REACH[0] = R.LONG; hold('Hold_Grip', side, gripped(-1, (-.270, .005, -.575), (-.16, .97, -.16), (.15, -1, 0)), (0, 0), (1, 0), False, holds='one hand')
    REACH[0] = 0; first('1P_Hold_Grip', rel, gripped(-1, cam(.235, -.103, .443), (-.037, .113, .993), (.93, -.33, -.15)), holds='one hand')
    # greatsword: right hand below the guard, left hand at the pommel
    s = unit((-.50, .32, .80)); g = np.array([-.070, .345, -.330]); hold('Hold_TwoHanded', gripped(1, g - s * .14, s, (.55, -.6, -.7)), gripped(-1, g, s, (.9, -.7, -.5)), (0, 8), (1, 2), True, holds='greatsword', two_hands=.14)
    s = unit((-.202, 0, .979)); g = cam(.214, -.037, .453); first('1P_Hold_TwoHanded', gripped(1, g - s * .14, s, (.95, -.24, -.19)), gripped(-1, g, s, (.87, -.36, -.34)), (4, 18), (4, 10), holds='greatsword', two_hands=.14)
    # halberd: hands far apart, the right one below the head of the axe
    a, b = np.array([-.250, .330, -.110]), np.array([.150, .250, -.440]); s = unit(a - b); hold('Hold_Polearm', gripped(1, b, s, (.8, -.8, .1)), gripped(-1, a, s, (.7, -.4, -1)), (0, 4), (2, 6), True, holds='halberd', two_hands=float(np.linalg.norm(a - b)))
    a, s = cam(.251, .017, .469), unit((-.528, -.05, .848)); b = a - s * .24; first('1P_Hold_Polearm', gripped(1, b, s, (.86, -.51, .06)), gripped(-1, a, s, (.76, -.17, -.63)), (4, 18), (6, 12), holds='halberd', two_hands=float(np.linalg.norm(a - b)))
    # staff: upright beside the body, the other hand free for the spell
    REACH[0] = R.LONG; spell = [(4, 10, 8), (10, 16, 10), (16, 22, 14), (22, 28, 18)]
    hold('Hold_Staff', A.hand((.405, .165, -.165), (-.35, .50, .80), (.62, .35, .70), (.15, -.7, -1), spell, (-8, 4, 4), (-9, -3, 4, 10)), gripped(-1, (-.340, .285, -.350), (-.08, .05, .99), (.25, -1, -.3)), (2, 6), (1, 4), True, holds='staff')
    REACH[0] = 0; first('1P_Hold_Staff', H((.215, .285, .060), (-.20, .55, -.80), (-.42, .55, .72), low_, spell, (-6, 4, 6), (-9, -2, 4, 10)), gripped(-1, cam(.243, -.091, .462), (-.11, .064, .992), (.89, -.39, -.24)), holds='staff')
    # the open palm under a floating thing
    soft = [(6, 14, 12), (10, 18, 14), (14, 22, 16), (18, 26, 18)]; palm = A.hand((.235, .300, -.285), (.02, -.05, 1), (.06, 1, .05), (.06, -1, -.35), soft, (-10, 2, 4), (-6, -2, 3, 8)); hold('Hold_PalmUp', side, palm, (0, 0), (1, 2), False, holds='floating thing')
    first('1P_Hold_PalmUp', rel, H((.205, .250, -.010), (-.06, -.35, .93), (-.10, .92, .34), (.25, -.6, -1), soft, (-12, 2, 4), (-7, -2, 4, 9)), holds='floating thing')
    return out
