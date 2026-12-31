#[allow(unused_imports)]
use crate::prelude::*;

/// Living hands: four fingers of three bones each and a thumb of three on every hand of a Biped. A hand has a shape (eight numbers, see Shape), given by the
/// channels of Motion or by
/// what it holds; every finger follows it on a spring of its own, a little later than its neighbour, bends back when the hand sweeps through the air and is
/// never quite still.
/// The rest pose is an open hand along the arm with its fingers spread, palm towards the body and thumb forward.
#[derive(Default)]
#[repr(C)]
pub struct Fingers {
    // ------------------------------------------------------------ the movement
    pub now: Fin<Arr<Arr<f64>>>,
    pub vel: Fin<Arr<Arr<f64>>>,
    pub last: Fin<Arr<Arr<f64>>>,
    pub sweep: Fin<Arr<Arr<f64>>>,
    pub fresh: Var<bool>,
    pub t: Var<f64>,
    /// Something in the hand (right, left) decides over its shape; null leaves it to the channels.
    pub held: Fin<Arr<Arr<f64>>>,
    pub state: Var<Arr<f64>>,
    pub turns: Var<Arr<f64>>,
}
impl rt::Obj for Fingers {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 8, name: "engine.anim.Fingers", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.now, to);
        rt::cycles::see(&self.vel, to);
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.sweep, to);
        rt::cycles::see(&self.held, to);
        rt::cycles::see(&self.state, to);
        rt::cycles::see(&self.turns, to);
    }
}
/// What all of `Fingers` share.
#[derive(Default)]
pub struct FingersStatics {
    pub SHAPES: Fin<Map<Str, Arr<f64>>>,
    pub RELAX: Fin<Arr<f64>>,
    pub OPEN: Fin<Arr<f64>>,
    pub SPLAY: Fin<Arr<f64>>,
    pub FLAT: Fin<Arr<f64>>,
    pub FIST: Fin<Arr<f64>>,
    pub GRIP: Fin<Arr<f64>>,
    pub TRIGGER: Fin<Arr<f64>>,
    pub POINT: Fin<Arr<f64>>,
    pub LOOSE: Fin<Arr<f64>>,
    pub CUP: Fin<Arr<f64>>,
    pub CLAW: Fin<Arr<f64>>,
    pub PINCH: Fin<Arr<f64>>,
    pub HOLD: Fin<Arr<f64>>,
    pub CHIN: Fin<Arr<f64>>,
    pub THUMB: Fin<Arr<f64>>,
    pub NAMES: Fin<Arr<Str>>,
    pub JOINTS: Fin<Arr<Str>>,
    /// Metres for a hand of size 1: how far the knuckle is from the wrist, how far towards the thumb, how far towards the palm, the turn away from straight,
    /// and the lengths of the three bones.
    pub PLACE: Fin<Arr<Arr<f64>>>,
    /// Radii at the four ends of the three bones.
    pub THICK: Fin<Arr<Arr<f64>>>,
    /// Directions of the thumb's bones (along the fingers, towards the thumb, towards the palm): stretched out, laid beside the hand, and closed over the
    /// fingers.
    pub THUMB_WAY: Fin<Arr<Arr<Arr<f64>>>>,
}
static FINGERS_STATICS: rt::shared::Statics<FingersStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Fingers {
    /// Bend of the index, middle, ring and little finger (0 straight, 1 closed), how far they are spread (0 side by side, 1 as in the rest pose), how far the
    /// thumb lies across the palm, how far it is bent, and where the fingers bend: above 0 more at the knuckles, below 0 more at the tips.
    pub const N: i32 = 8;
    // ------------------------------------------------------------ the skeleton
    pub const THUMB_AT: i32 = 4;
    #[inline]
    pub fn st() -> &'static FingersStatics { FINGERS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FingersStatics) {
        Fin::init(&st.SHAPES, Map::new());
        Fin::init(&st.RELAX, Fingers::shape_2(&s!("relax"), &arr![0.20, 0.26, 0.31, 0.36, 0.40, 0.22, 0.25, 0.]));
        Fin::init(&st.OPEN, Fingers::shape_2(&s!("open"), &arr![0.02, 0.01, 0.03, 0.07, 1.05, 0., 0.04, 0.]));
        Fin::init(&st.SPLAY, Fingers::shape_2(&s!("splay"), &arr![-0.07, -0.07, -0.05, -0.02, 1.55, -0.10, 0., 0.]));
        Fin::init(&st.FLAT, Fingers::shape_2(&s!("flat"), &arr![0.02, 0.02, 0.02, 0.03, 0.10, 0.05, 0.05, 0.]));
        Fin::init(&st.FIST, Fingers::shape_2(&s!("fist"), &arr![1., 1., 1., 1., 0., 1., 1., 0.]));
        Fin::init(&st.GRIP, Fingers::shape_2(&s!("grip"), &arr![0.88, 0.90, 0.91, 0.92, 0.05, 0.88, 0.80, 0.]));
        Fin::init(&st.TRIGGER, Fingers::shape_2(&s!("trigger"), &arr![0.44, 0.90, 0.92, 0.93, 0.10, 0.80, 0.70, -0.15]));
        Fin::init(&st.POINT, Fingers::shape_2(&s!("point"), &arr![-0.02, 0.90, 0.97, 1., 0.20, 0.92, 0.85, 0.]));
        Fin::init(&st.LOOSE, Fingers::shape_2(&s!("loose"), &arr![0.56, 0.62, 0.67, 0.72, 0.15, 0.62, 0.55, 0.]));
        Fin::init(&st.CUP, Fingers::shape_2(&s!("cup"), &arr![0.27, 0.27, 0.29, 0.32, 0.15, 0.30, 0.25, 0.]));
        Fin::init(&st.CLAW, Fingers::shape_2(&s!("claw"), &arr![0.44, 0.44, 0.46, 0.48, 0.95, 0.15, 0.40, -0.70]));
        Fin::init(&st.PINCH, Fingers::shape_2(&s!("pinch"), &arr![0.52, 0.54, 0.40, 0.34, 0.35, 0.62, 0.45, 0.15]));
        Fin::init(&st.HOLD, Fingers::shape_2(&s!("hold"), &arr![0.38, 0.38, 0.40, 0.43, 0.75, 0.45, 0.35, -0.15]));
        Fin::init(&st.CHIN, Fingers::shape_2(&s!("chin"), &arr![0.42, 0.58, 0.72, 0.80, 0.15, 0.30, 0.20, 0.15]));
        Fin::init(&st.THUMB, Fingers::shape_2(&s!("thumb"), &arr![1., 1., 1., 1., 0., -0.20, 0., 0.]));
        Fin::init(&st.NAMES, arr![s!("index"), s!("middle"), s!("ring"), s!("little"), s!("thumb")]);
        Fin::init(&st.JOINTS, arr![s!("A"), s!("B"), s!("C")]);
        Fin::init(&st.PLACE, arr![arr![0.0835, 0.0272, 0.0005, 0.105, 0.0335, 0.0235, 0.0200], arr![0.0870, 0.0090, -0.0015, 0.025, 0.0365, 0.0260, 0.0212],
            arr![0.0835, -0.0092, -0.0005, -0.060, 0.0340, 0.0245, 0.0205], arr![0.0765, -0.0265, 0.0025, -0.155, 0.0275, 0.0190, 0.0180], arr![0.0200, 0.0215,
            0.0060, 0., 0.0400, 0.0300, 0.0245]]);
        Fin::init(&st.THICK, arr![arr![0.0094, 0.0084, 0.0077, 0.0066], arr![0.0096, 0.0086, 0.0079, 0.0067], arr![0.0093, 0.0083, 0.0076, 0.0065],
            arr![0.0084, 0.0074, 0.0067, 0.0058], arr![0.0138, 0.0104, 0.0094, 0.0076]]);
        Fin::init(&st.THUMB_WAY, arr![arr![arr![0.64, 0.70, 0.32], arr![0.80, 0.58, 0.15], arr![0.90, 0.42, 0.05]], arr![arr![0.80, 0.52, 0.30], arr![0.95,
            0.28, 0.12], arr![0.99, 0.12, 0.06]], arr![arr![0.60, 0.36, 0.71], arr![0.55, -0.52, 0.65], arr![0.22, -0.95, 0.20]]]);
    }
    pub fn new() -> Ref<Fingers> {
        let it = Ref::<Fingers>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.now, arr![Fingers::st().RELAX.copy(), Fingers::st().RELAX.copy()]);
        Fin::init(&self.vel, grid![f64; 2, Fingers::N]);
        Fin::init(&self.last, grid![f64; 2, 3]);
        Fin::init(&self.sweep, grid![f64; 2, 2]);
        self.fresh.set(true);
        self.t.set(chance() * 90.);
        Fin::init(&self.held, Arr::<Arr<f64>>::new(2));
    }
    pub fn shape_2(n: &Str, v: &Arr<f64>) -> Arr<f64> {
        Fingers::st().SHAPES.put_quiet(n.clone(), v.clone());
        v.clone()
    }
    /// A shape by its name, as clips call it.
    pub fn shape(n: &Str) -> Arr<f64> {
        let s: Arr<f64> = Fingers::st().SHAPES.get(n);
        if s.is_null() { Ex::text(ExKind::IllegalArgument, &cat!("no hand shape ", n)).throw(); }
        s
    }
    /// A hand closed around a handle, half of whose width is thick (for a hand of size 1).
    pub fn around(shape: &Arr<f64>, thick: f64) -> Arr<f64> {
        let more: f64 = max(0., thick - Pose::THIN);
        if more < 0.001 { return shape.clone(); }
        let s: Arr<f64> = shape.copy();
        for i in 0..4 {
            if s[i] > 0.6 { s.sub(i, more * 19.); }
        }
        s.sub(5, more * 9.);
        s.sub(6, more * 16.);
        s
    }
    /// Point of the rest pose from its place in the hand: along the fingers, towards the thumb, towards the palm.
    pub fn at(b: &Ref<Biped>, s: i32, d: f64, z: f64, n: f64) -> Arr<f64> {
        let k: f64 = b.hand.get();
        arr![s as f64 * (b.shoulder.get() + b.arm.get() * 0.5 + (0.5 * d - 0.866 * n) * k), b.leg.get() + b.torso.get() - b.arm.get() * 0.866
            + (-0.866 * d - 0.5 * n) * k, z * k]
    }
    pub fn way(f: i32, j: i32) -> Arr<f64> {
        if f == Fingers::THUMB_AT {
            let t: Arr<f64> = Fingers::st().THUMB_WAY[0][j].clone();
            let l: f64 = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
            return arr![t[0] / l, t[1] / l, t[2] / l];
        }
        let a: f64 = Fingers::st().PLACE[f][3];
        arr![a.cos(), a.sin(), 0.]
    }
    /// Place in the hand (along, towards the thumb, towards the palm) where a bone of a finger begins; 3 is the tip.
    pub fn joint(f: i32, j: i32) -> Arr<f64> {
        let p: Arr<f64> = Fingers::st().PLACE[f].clone();
        let o: Arr<f64> = arr![p[0], p[1], p[2]];
        for i in 0..j {
            let w: Arr<f64> = Fingers::way(f, i);
            for k in 0..3 { o.add(k, w[k] * p[4 + i]); }
        }
        o
    }
    pub fn bones(r: &Ref<Rig>, b: &Ref<Biped>) {
        r.hand.set(b.hand.get());
        r.digits.set(true);
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                for f in 0..5 {
                    for j in 0..3 {
                        let p: Arr<f64> = Fingers::joint(f, j);
                        let q: Arr<f64> = Fingers::joint(f, j + 1);
                        let a: Arr<f64> = Fingers::at(b, s, p[0], p[1], p[2]);
                        let e: Arr<f64> = Fingers::at(b, s, q[0], q[1], q[2]);
                        r.bone(&cat!(Fingers::st().NAMES[f].clone(), Fingers::st().JOINTS[j].clone(), n), &(if j == 0 { cat!("hand",
                            n) } else { cat!(Fingers::st().NAMES[f].clone(), Fingers::st().JOINTS[j - 1].clone(), n) }), &arr![a[0], a[1], a[2], e[0], e[1],
                            e[2], Fingers::st().THICK[f][j] * b.hand.get()]).digit(f + 1, j);
                    }
                }
                s -= 2;
            }
        }
    }
    // ------------------------------------------------------------ the sculpture
    /// Adds both hands to the current surface, puff times as thick as bare ones (1 is skin, more is a glove). nail is the colour of the finger nails, or -1,
    /// wrist how thick the arm is where it ends: the hand grows out of it without a seam.
    pub fn sculpt(s: &Ref<Sculpt>, b: &Ref<Biped>, puff: f64, col: i32, nail: i32, wrist: f64) {
        let k: f64 = b.hand.get();
        let g: f64 = puff * k;
        let more: f64 = (puff - 1.) * 0.022 * k;
        let v: Arr<f64> = Fingers::at(b, 1, -0.052, 0., 0.);
        let w: Arr<f64> = Fingers::at(b, 1, -0.004, 0., 0.);
        let h: Arr<f64> = Fingers::at(b, 1, 0.028, 0., 0.001);
        let c: Arr<f64> = Fingers::at(b, 1, 0.053, 0.0005, 0.0005);
        let m: Arr<f64> = Fingers::at(b, 1, 0.040, -0.022, 0.006);
        s.cone(&s!("handL"), v[0], v[1], v[2], w[0], w[1], w[2], wrist - 0.0024 * k, wrist - 0.0010 * k, col, 0.001 * k).mirror().cone(&s!("handL"), w[0],
            w[1], w[2], h[0], h[1], h[2], wrist - 0.0010 * k, 0.0205 * g, col, 0.004 * k).mirror().box_(&s!("handL"), c[0], c[1], c[2], 0.0118 * g, 0.0350 * k
            + more, 0.0345 * k + more, 0.0112 * g, col, 0.018 * k).turn(0., 0., PI / 6.).mirror().ball(&s!("handL"), m[0], m[1], m[2], 0.0125 * g, 0.030 * k
            + more, 0.0125 * g, col, 0.012 * k).turn(0., 0., PI / 6.).mirror();
        for f in 0..5 {
            let n: Str = Fingers::st().NAMES[f].clone();
            for j in 0..3 {
                let p: Arr<f64> = Fingers::joint(f, j);
                let q: Arr<f64> = Fingers::joint(f, j + 1);
                let u: Arr<f64> = Fingers::way(f, j);
                if j == 0 && f < Fingers::THUMB_AT { p.sub(0, 0.008); }
                if j == 2 {
                    for i in 0..3 { q.sub(i, u[i] * Fingers::st().THICK[f][3]); }
                }
                let a: Arr<f64> = Fingers::at(b, 1, p[0], p[1], p[2]);
                let e: Arr<f64> = Fingers::at(b, 1, q[0], q[1], q[2]);
                s.cone(&cat!(n, Fingers::st().JOINTS[j].clone(), "L"), a[0], a[1], a[2], e[0], e[1], e[2], Fingers::st().THICK[f][j] * g,
                    Fingers::st().THICK[f][j + 1] * g, col, (if j == 0 { if f == Fingers::THUMB_AT { 0.016 } else { 0.007 } } else { 0.0035 }) * k).mirror();
            }
        }
        if nail >= 0 {
            for f in 0..5 {
                let q: Arr<f64> = Fingers::joint(f, 3);
                let u: Arr<f64> = Fingers::way(f, 2);
                let r: f64 = Fingers::st().THICK[f][3];
                let back: f64 = if f == Fingers::THUMB_AT { 0.35 } else { 0. };
                let o: Arr<f64> = Fingers::at(b, 1, q[0] - u[0] * r * 1.15, q[1] - u[1] * r * 1.15 + back * r * 0.75,
                    q[2] - u[2] * r * 1.15 - r * (0.80 - back * 0.2));
                s.ball(&cat!(Fingers::st().NAMES[f].clone(), "CL"), o[0], o[1], o[2], r * 0.32 * g, r * 1.02 * k, r * 0.72 * k, nail, 0.001).turn(0., 0.,
                    PI / 6.).mirror();
            }
        }
    }
    pub fn reset(&self) { self.fresh.set(true); }
    /// How bent the fingers of a hand are at the moment, for tests.
    pub fn bend(&self, side: i32) -> f64 {
        let mut s: f64 = 0.;
        for i in 0..4 { s += self.now[side][i]; }
        s / 4.
    }
    pub fn moved(&self, p: &Ref<Pose>, c: &Arr<f64>, dt: f64, size: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        if o.is_null() { return false; }
        if self.state.peek().is_null() {
            self.state.set(Arr::<f64>::new(45));
            self.turns.set(Arr::<f64>::new(120));
        }
        let v: Arr<f64> = self.state.get();
        let a: Arr<f64> = Arr::<f64>::new(37);
        let h: Arr<i32> = arr![p.rig.id(&s!("handR")), p.rig.id(&s!("handL"))];
        a.set(0, dt);
        a.set(1, size);
        p.wp[p.rig.id(&s!("chest"))].clone().copy_to(0, &a, 2, 3);
        for s in 0..2 {
            let d: Arr<f64> = self.held[s].clone();
            a.set(5 + s, (if d.is_null() { 0 } else { 1 }) as f64);
            (if d.is_null() { c.clone() } else { d.clone() }).copy_to(if !d.is_null() { 0 } else if s == 0 { Motion::HR } else { Motion::HL }, &a, 7
                + s * Fingers::N, Fingers::N);
            p.wq[h[s]].clone().copy_to(0, &a, 23 + s * 4, 4);
            p.wp[h[s]].clone().copy_to(0, &a, 31 + s * 3, 3);
            self.now[s].clone().copy_to(0, &v, s * Fingers::N, Fingers::N);
            self.vel[s].clone().copy_to(0, &v, 16 + s * Fingers::N, Fingers::N);
            self.last[s].clone().copy_to(0, &v, 32 + s * 3, 3);
            self.sweep[s].clone().copy_to(0, &v, 38 + s * 2, 2);
        }
        v.set(42, self.t.get());
        v.set(43, (if self.fresh.get() { 1 } else { 0 }) as f64);
        if !o.hands(&v, &a, self.turns.peek()) { return false; }
        self.t.set(v[42]);
        self.fresh.set(false);
        for s in 0..2 {
            v.copy_to(s * Fingers::N, &self.now[s].clone(), 0, Fingers::N);
            v.copy_to(16 + s * Fingers::N, &self.vel[s].clone(), 0, Fingers::N);
            v.copy_to(32 + s * 3, &self.last[s].clone(), 0, 3);
            v.copy_to(38 + s * 2, &self.sweep[s].clone(), 0, 2);
            let b: i32 = p.rig.id(&(if s == 0 { s!("indexAR") } else { s!("indexAL") }));
            for i in 0..15 { p.q.set(b + i, Solver::four(self.turns.peek(), (s * 15 + i) * 4)); }
        }
        true
    }
    /// Moves the fingers on and writes them into the pose: call before Pose.solve, with the channels that went into Motion.solve.
    pub fn update(&self, p: &Ref<Pose>, c: &Arr<f64>, mut dt: f64, size: f64) {
        if !p.rig.digits.get() || self.moved(p, c, dt, size) { return; }
        dt = min(dt, 0.05);
        self.t.add(dt);
        let chest: i32 = p.rig.id(&s!("chest"));
        for s in 0_i32..2 {
            let h: i32 = p.rig.id(&(if s == 0 { s!("handR") } else { s!("handL") }));
            let at: i32 = if s == 0 { Motion::HR } else { Motion::HL };
            let v: Arr<f64> = self.vel[s].clone();
            let o: Arr<f64> = self.now[s].clone();
            let hold: Arr<f64> = self.held[s].clone();
            let sd: f64 = (if s == 0 { -1 } else { 1 }) as f64;
            // how the hand sweeps through the air, as seen from the body: towards the thumb and towards the palm
            if dt > 1e-5 {
                let q: Arr<f64> = p.wq[h].clone();
                let w: Arr<f64> = p.wp[h].clone();
                let b: Arr<f64> = p.wp[chest].clone();
                let tip: Arr<f64> = Q::rot(&q, 0.06 * sd * size, -0.104 * size, 0.);
                let x: Arr<f64> = arr![w[0] + tip[0] - b[0], w[1] + tip[1] - b[1], w[2] + tip[2] - b[2]];
                let thumb: Arr<f64> = Q::rot(&q, 0., 0., 1.);
                let palm: Arr<f64> = Q::rot(&q, -0.866 * sd, -0.5, 0.);
                let mut a: f64 = 0.;
                let mut e: f64 = 0.;
                for i in 0..3 {
                    let d: f64 = if self.fresh.get() { 0. } else { (x[i] - self.last[s][i]) / dt / size };
                    a += d * thumb[i];
                    e += d * palm[i];
                    self.last[s].set(i, x[i]);
                }
                if a.abs() + e.abs() > 14. {
                    a = { e = 0.; e };
                }
                let k: f64 = 1. - (-dt * 26.).exp();
                self.sweep[s].add(0, (a - self.sweep[s][0]) * k);
                self.sweep[s].add(1, (e - self.sweep[s][1]) * k);
            }
            let mut tight: f64 = 0.;
            for i in 0..4 { tight += (if hold.is_null() { c[at + i] } else { hold[i] }) / 4.; }
            let free: f64 = max(0., 1. - tight * 1.15) * (if hold.is_null() { 1. } else { 0.15 });
            let air: f64 = max(-0.30, min(0.30, -self.sweep[s][1] * 0.11)) * free;
            for i in 0_i32..Fingers::N {
                let mut want: f64 = if hold.is_null() { c[at + i] } else { hold[i] };
                if i < 4 {
                    want += air * (0.8 + 0.12 * i as f64) + free * (0.040 * (self.t.get() * 0.83 + i as f64 * 0.75 + (s * 2) as f64).sin()
                        + 0.026 * (self.t.get() * 2.17 + i as f64 * 1.3 + s as f64).sin() + 0.018 * (self.t.get() * 0.31 + i as f64 * 2.1).sin());
                } else if i == 4 {
                    want += free * (0.05 * (self.t.get() * 0.57 + s as f64).sin() + min(0.25, self.sweep[s][1].abs() * 0.05));
                } else if i < 7 { want += free * 0.05 * (self.t.get() * 0.69 + i as f64 + (s * 3) as f64).sin(); }
                let f: f64 = if i < 4 { 19. - i as f64 * 2.1 } else { (if i == 4 { 13 } else { 17 }) as f64 };
                let damp: f64 = 0.62;
                if self.fresh.get() {
                    o.set(i, want);
                    v.set(i, 0.);
                    continue;
                }
                let n: i32 = max(1, (dt * 120.).ceil() as i32);
                let z: f64 = dt / n as f64;
                for m in 0..n {
                    v.set(i, (v[i] + f * f * (want - o[i]) * z) / (1. + 2. * damp * f * z + f * f * z * z));
                    o.add(i, v[i] * z);
                }
                if i < 4 && o[i] > 1.04 {
                    o.set(i, 1.04);
                    v.set(i, 0.);
                }
            }
            Fingers::write(p, s, &o, max(-0.16, min(0.16, -self.sweep[s][0] * 0.055)) * free);
        }
        self.fresh.set(false);
    }
    /// Bends the fingers of one hand (0 right, 1 left) into a shape at once.
    pub fn set(p: &Ref<Pose>, side: i32, shape: &Arr<f64>) {
        if p.rig.digits.get() { Fingers::write(p, side, shape, 0.); }
    }
    pub fn write(p: &Ref<Pose>, s: i32, o: &Arr<f64>, lean: f64) {
        let n: Str = if s == 0 { s!("R") } else { s!("L") };
        let sd: f64 = (if s == 0 { -1 } else { 1 }) as f64;
        let palm: Arr<f64> = arr![-0.866 * sd, -0.5, 0.];
        for f in 0..4 {
            let a: f64 = Fingers::st().PLACE[f][3];
            let c: f64 = o[f];
            let kn: f64 = o[7];
            let mut up: f64 = c * (1. + kn) * 1.55;
            let mid: f64 = max(0., c) * (1. - kn * 0.45) * 1.74;
            let end: f64 = max(0., c) * (1. - kn * 0.55) * 1.10;
            if c < 0. { up = c * 1.55; }
            let shut: f64 = max(0., min(1., c));
            let aside: f64 = a * (o[4] * (1. - 0.8 * shut) - 1.) + lean * (0.8 + 0.1 * f as f64) * (1. - shut);
            // a turn around the palm's own direction leads towards the thumb on the left hand and away from it on the right
            let side: Arr<f64> = Q::axis(palm[0], palm[1], palm[2], aside * sd);
            let bend: Arr<f64> = Q::rot(&Q::axis(palm[0], palm[1], palm[2], a * sd), 0., 0., 1.);
            let i: i32 = p.rig.id(&cat!(Fingers::st().NAMES[f].clone(), "A", n));
            p.q.set(i, Q::mul(&Q::axis(0., 0., 1., -up * sd), &side));
            p.q.set(i + 1, Q::axis(bend[0], bend[1], bend[2], -mid * sd));
            p.q.set(i + 2, Q::axis(bend[0], bend[1], bend[2], -end * sd));
        }
        let i: i32 = p.rig.id(&cat!("thumbA", n));
        let mut was: Arr<f64> = Q::id();
        let in_: f64 = max(-0.2, min(1., o[5]));
        let cu: f64 = max(0., min(1., o[6]));
        let out: f64 = max(0., min(1.3, o[4]));
        for j in 0..3 {
            let k: f64 = if j == 0 { in_ } else if j == 1 { 0.5 * in_ + 0.5 * cu } else { cu * 0.8 + 0.2 * in_ };
            let w: Arr<f64> = Arr::<f64>::new(3);
            for m in 0..3 {
                let open: f64 = Fingers::st().THUMB_WAY[1][j][m] + (Fingers::st().THUMB_WAY[0][j][m] - Fingers::st().THUMB_WAY[1][j][m]) * out;
                w.set(m, open + (Fingers::st().THUMB_WAY[2][j][m] - open) * k);
            }
            let r: Arr<f64> = Fingers::way(Fingers::THUMB_AT, j);
            let from: Arr<f64> = Fingers::turn(&r, sd);
            let to: Arr<f64> = Fingers::turn(&w, sd);
            let g: Arr<f64> = Q::between(from[0], from[1], from[2], to[0], to[1], to[2]);
            p.q.set(i + j, Q::mul(&Q::inv(&was), &g));
            was = g.clone();
        }
    }
    pub fn turn(w: &Arr<f64>, sd: f64) -> Arr<f64> { arr![sd * (0.5 * w[0] - 0.866 * w[2]), -0.866 * w[0] - 0.5 * w[2], w[1]] }
}

