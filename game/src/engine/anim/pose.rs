#[allow(unused_imports)]
use crate::prelude::*;

/// One rotation per bone relative to its parent, plus an offset of the root. World positions and matrices are derived from it.
#[derive(Default)]
#[repr(C)]
pub struct Pose {
    pub rig: Fin<Ref<Rig>>,
    pub q: Fin<Arr<Arr<f64>>>,
    pub root: Fin<Arr<f64>>,
    /// Filled by solve(): world rotation and joint position of every bone.
    pub wq: Fin<Arr<Arr<f64>>>,
    pub wp: Fin<Arr<Arr<f64>>>,
    pub mat: Fin<Arr<f32>>,
    /// Optional size per bone (x, y, z), for squash and stretch.
    pub stretch: Var<Arr<Arr<f64>>>,
    /// Optional width per bone (x, y, z), so that one skeleton fits slim and broad people.
    pub girth: Var<Arr<Arr<f64>>>,
    /// Optional shape of the flesh bones: size (x, y, z) and how far they are moved (x, y, z) before that.
    pub shape: Var<Arr<Arr<f64>>>,
    /// Optional shift of single joints, in the rest pose.
    pub joint: Var<Arr<Arr<f64>>>,
    /// How far flesh swings right now, in world axes, and how much it swells: written by Flesh.
    pub sway: Var<Arr<Arr<f64>>>,
    pub swell: Var<Arr<f64>>,
    pub at: Fin<Arr<f64>>,
    /// Room for what goes to the solver and comes back.
    pub fq: Var<Arr<f64>>,
    pub fwq: Var<Arr<f64>>,
    pub fwp: Var<Arr<f64>>,
    pub fat: Var<Arr<f64>>,
    pub fjoint: Var<Arr<f64>>,
    pub fsize: Var<Arr<f64>>,
    pub fshape: Var<Arr<f64>>,
    pub fsway: Var<Arr<f64>>,
    pub fkept: Var<Arr<f64>>,
    pub scratch: Var<Arr<f64>>,
    pub quick: Var<f64>,
    pub kept: Var<Arr<Arr<f64>>>,
    // A bone that shares the turning of the hand around the forearm.
    /// How joints were turned a moment ago, so that none of them jumps to the other way round.
    pub had: Fin<Arr<f64>>,
    /// How something held lies in the hand, right and left, on top of the turn of the hand: a stick crosses the palm at a slant when the wrist cannot follow.
    /// Written by Motion.
    pub slant: Fin<Arr<Arr<f64>>>,
    /// Half the width of the handle in the right and left hand, for a hand of size 1.
    pub thick: Fin<Arr<f64>>,
    pub leans: Var<Arr<Arr<f64>>>,
    /// The new body of the hero that moves with this pose, or null, see Avatar. While it is live, its hands hold things.
    pub body: Var<Ref<avatar::Body>>,
}
impl rt::Obj for Pose {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 33, name: "engine.anim.Pose", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.root, to);
        rt::cycles::see(&self.wq, to);
        rt::cycles::see(&self.wp, to);
        rt::cycles::see(&self.mat, to);
        rt::cycles::see(&self.stretch, to);
        rt::cycles::see(&self.girth, to);
        rt::cycles::see(&self.shape, to);
        rt::cycles::see(&self.joint, to);
        rt::cycles::see(&self.sway, to);
        rt::cycles::see(&self.swell, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.fq, to);
        rt::cycles::see(&self.fwq, to);
        rt::cycles::see(&self.fwp, to);
        rt::cycles::see(&self.fat, to);
        rt::cycles::see(&self.fjoint, to);
        rt::cycles::see(&self.fsize, to);
        rt::cycles::see(&self.fshape, to);
        rt::cycles::see(&self.fsway, to);
        rt::cycles::see(&self.fkept, to);
        rt::cycles::see(&self.scratch, to);
        rt::cycles::see(&self.kept, to);
        rt::cycles::see(&self.had, to);
        rt::cycles::see(&self.slant, to);
        rt::cycles::see(&self.thick, to);
        rt::cycles::see(&self.leans, to);
        rt::cycles::see(&self.body, to);
    }
}
/// What all of `Pose` share.
#[derive(Default)]
pub struct PoseStatics { pub NONE: Fin<Arr<f64>>, }
static POSE_STATICS: rt::shared::Statics<PoseStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Pose {
    /// The fastest any joint turns, in radians a second: quicker than the quickest blow, but never from one side to the other within a blink.
    pub const QUICK: f64 = 45.;
    pub const THIN: f64 = 0.0105;
    #[inline]
    pub fn st() -> &'static PoseStatics { POSE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PoseStatics) { Fin::init(&st.NONE, Arr::<f64>::new(3)); }
    pub fn new(r: &Ref<Rig>) -> Ref<Pose> {
        let it = Ref::<Pose>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Rig>) {
        Fin::init(&self.root, Arr::<f64>::new(3));
        Fin::init(&self.at, Arr::<f64>::new(3));
        Fin::init(&self.slant, arr![Q::id(), Q::id()]);
        Fin::init(&self.thick, arr![Pose::THIN, Pose::THIN]);
        Fin::init(&self.rig, r.clone());
        Fin::init(&self.q, Arr::<Arr<f64>>::new(r.size()));
        Fin::init(&self.wq, Arr::<Arr<f64>>::new(r.size()));
        Fin::init(&self.wp, Arr::<Arr<f64>>::new(r.size()));
        for i in 0..self.q.len() {
            self.q.set(i, Q::id());
            self.wq.set(i, Q::id());
            self.wp.set(i, Arr::<f64>::new(3));
        }
        Fin::init(&self.mat, Arr::<f32>::new(r.size() * 12));
        Fin::init(&self.had, Arr::<f64>::new(r.size() * 4));
    }
    /// Takes over the build of another body: widths, shapes and joints.
    pub fn like(&self, o: &Ref<Pose>) -> Ref<Pose> {
        self.girth.set(o.girth.get());
        self.shape.set(o.shape.get());
        self.joint.set(o.joint.get());
        me(self)
    }
    /// Where a piece of flesh would be if it did not swing.
    pub fn anchor(&self, i: i32, s: f64, o: &Arr<f64>) {
        let b: Ref<rig::Bone> = self.rig.get(i);
        let p: Ref<rig::Bone> = self.rig.get(b.parent.get());
        let g: Arr<Arr<f64>> = if self.stretch.peek().is_null() { self.girth.get() } else { self.stretch.get() };
        let k: Arr<f64> = if g.is_null() { Arr::NULL } else { g[b.parent.get()].clone() };
        let h: Arr<f64> = if self.shape.peek().is_null() { Arr::NULL } else { self.shape.peek()[i].clone() };
        let mut x: f64 = b.x.get() - p.x.get();
        let mut y: f64 = b.y.get() - p.y.get();
        let mut z: f64 = b.z.get() - p.z.get();
        if !h.is_null() {
            x += h[3];
            y += h[4];
            z += h[5];
        }
        if !k.is_null() {
            let v: Arr<f64> = arr![x, y, z];
            Pose::widen(&self.lean(i), &v, k[0], k[1], k[2]);
            x = v[0];
            y = v[1];
            z = v[2];
        }
        let r: Arr<f64> = Q::rot(&self.wq[b.parent.get()], x * s, y * s, z * s);
        let w: Arr<f64> = self.wp[b.parent.get()].clone();
        o.set(0, w[0] + r[0]);
        o.set(1, w[1] + r[1]);
        o.set(2, w[2] + r[2]);
    }
    pub fn clear(&self) {
        for i in 0..self.q.len() { self.q.set(i, Q::id()); }
        self.root.set(0, self.root.put(1, self.root.put(2, 0.)));
    }
    pub fn set(&self, b: &Str, x: f64, y: f64, z: f64) -> Ref<Pose> {
        let i: i32 = self.rig.find(b);
        if i >= 0 { self.q.set(i, Q::euler(x, y, z)); }
        me(self)
    }
    /// Turns a bone further, on top of what is already there.
    pub fn add(&self, b: &Str, x: f64, y: f64, z: f64) -> Ref<Pose> {
        let i: i32 = self.rig.find(b);
        if i >= 0 { self.q.set(i, Q::mul(&self.q[i], &Q::euler(x, y, z))); }
        me(self)
    }
    pub fn copy(&self, o: &Ref<Pose>) {
        for i in 0..self.q.len() { self.q.set(i, o.q[i].copy()); }
        o.root.copy_to(0, &self.root, 0, 3);
    }
    /// Moves this pose towards another by t (0 to 1). mask may be null, or hold a weight per bone.
    pub fn blend(&self, o: &Ref<Pose>, t: f64, mask: &Arr<f64>) {
        for i in 0..self.q.len() {
            let w: f64 = if mask.is_null() { t } else { t * mask[i] };
            if w > 0. { self.q.set(i, Q::lerp(&self.q[i], &o.q[i], w)); }
        }
        let w: f64 = if mask.is_null() { t } else { t * mask[0] };
        for i in 0..3 { self.root.add(i, (o.root[i] - self.root[i]) * w); }
    }
    /// Places the skeleton in the world: position of the feet, facing (yaw) and size.
    pub fn solve(&self, x: f64, y: f64, z: f64, face: &Arr<f64>, s: f64) {
        if self.placed(x, y, z, face, s) { return; }
        for i in 0..self.q.len() {
            let b: Ref<rig::Bone> = self.rig.get(i);
            if b.parent.get() < 0 {
                self.wq.set(i, Q::mul(face, &self.q[i]));
                let o: Arr<f64> = Q::rot(face, (b.x.get() + self.root[0]) * s, (b.y.get() + self.root[1]) * s, (b.z.get() + self.root[2]) * s);
                self.wp[i].set(0, x + o[0]);
                self.wp[i].set(1, y + o[1]);
                self.wp[i].set(2, z + o[2]);
            } else {
                let p: Ref<rig::Bone> = self.rig.get(b.parent.get());
                let mut j: Arr<f64> = if self.joint.peek().is_null() { Arr::NULL } else { self.joint.peek()[i].clone() };
                if j.is_null() { j = Pose::st().NONE.clone(); }
                if b.mid.get() > 0 {
                    self.half(i);
                    continue;
                }
                if b.twist.get() > 0. {
                    self.twist(i);
                    continue;
                }
                let g: Arr<f64> = if b.digit.get() == 0 { Arr::NULL } else if self.stretch.peek().is_null() { if self.girth.peek().is_null() { Arr::NULL } else { self.girth.peek()[b.parent.get()].clone() } } else { self.stretch.peek()[b.parent.get()].clone() };
                let o: Arr<f64> = Q::rot(&self.wq[b.parent.get()], (b.x.get() - p.x.get() + j[0]) * s * (if g.is_null() { 1. } else { g[0] }),
                    (b.y.get() - p.y.get() + j[1]) * s * (if g.is_null() { 1. } else { g[1] }), (b.z.get() - p.z.get()
                    + j[2]) * s * (if g.is_null() { 1. } else { g[2] }));
                for k in 0..3 { self.wp[i].set(k, self.wp[b.parent.get()][k] + o[k]); }
                self.wq.set(i, Q::mul(&self.wq[b.parent.get()], &self.q[i]));
            }
        }
    }
    pub fn turns(&self) -> Arr<f64> { self.fq.put(Solver::flat(&self.q, 4, self.fq.peek(), &Arr::<f64>::new(0))) }
    pub fn placed(&self, x: f64, y: f64, z: f64, face: &Arr<f64>, s: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&self.rig) };
        if r.is_null() { return false; }
        if self.fat.peek().is_null() {
            self.fwq.set(Arr::<f64>::new(self.q.len() * 4));
            self.fwp.set(Arr::<f64>::new(self.q.len() * 3));
            self.fat.set(Arr::<f64>::new(9));
        }
        self.fat.peek().set(0, x);
        self.fat.peek().set(1, y);
        self.fat.peek().set(2, z);
        face.copy_to(0, &self.fat.get(), 3, 4);
        self.fat.peek().set(7, s);
        self.fat.peek().set(8, self.quick.get());
        let g: Arr<Arr<f64>> = if self.stretch.peek().is_null() { self.girth.get() } else { self.stretch.get() };
        let j: Arr<f64> = if self.joint.peek().is_null() { Arr::NULL } else { self.fjoint.put(Solver::flat(self.joint.peek(), 3, self.fjoint.peek(),
            &Pose::st().NONE)) };
        let k: Arr<f64> = if g.is_null() || !self.rig.digits.get() { Arr::NULL } else { self.fsize.put(Solver::flat(&g, 3, self.fsize.peek(),
            &Arr::<f64>::new(0))) };
        if !o.place(&r, &self.turns(), &self.root, self.fat.peek(), &j, &k, &self.had, self.fwq.peek(), self.fwp.peek()) { return false; }
        for i in 0..self.q.len() {
            self.wq.set(i, Solver::four(self.fwq.peek(), i * 4));
            self.fwp.get().copy_to(i * 3, &self.wp[i].clone(), 0, 3);
        }
        true
    }
    pub fn eased(&self, most: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&self.rig) };
        if r.is_null() { return false; }
        self.fkept.set(Solver::flat(self.kept.peek(), 4, self.fkept.peek(), &Arr::<f64>::new(0)));
        if !o.ease(&r, &self.turns(), self.fkept.peek(), most) { return false; }
        for i in 0..self.q.len() {
            let a: Arr<f64> = self.q[i].clone();
            let k: i32 = i * 4;
            if a[0] != self.fq.peek()[k] || a[1] != self.fq.peek()[k + 1] || a[2] != self.fq.peek()[k + 2] || a[3] != self.fq.peek()[k + 3] { self.q.set(i,
                Solver::four(self.fq.peek(), k)); }
            self.fkept.get().copy_to(k, &self.kept.peek()[i].clone(), 0, 4);
        }
        true
    }
    pub fn moved(&self, m: &Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Arr<f64>, &Arr<f64>, f64) -> bool>, only: &Arr<i32>) -> bool {
        self.fwq.set(Solver::flat(&self.wq, 4, self.fwq.peek(), &Arr::<f64>::new(0)));
        self.fwp.set(Solver::flat(&self.wp, 3, self.fwp.peek(), &Arr::<f64>::new(0)));
        if !(m)(&self.turns(), &self.fwq.get(), &self.fwp.get(), &self.had, self.quick.get()) { return false; }
        for i in only.iter() {
            self.wq.set(i, Solver::four(self.fwq.peek(), i * 4));
            self.fwp.get().copy_to(i * 3, &self.wp[i].clone(), 0, 3);
        }
        true
    }
    pub fn world_turns(&self) -> Arr<f64> { self.fwq.put(Solver::flat(&self.wq, 4, self.fwq.peek(), &Arr::<f64>::new(0))) }
    pub fn world_places(&self) -> Arr<f64> { self.fwp.put(Solver::flat(&self.wp, 3, self.fwp.peek(), &Arr::<f64>::new(0))) }
    pub fn widths(&self) -> Arr<f64> {
        let g: Arr<Arr<f64>> = if self.stretch.peek().is_null() { self.girth.get() } else { self.stretch.get() };
        if g.is_null() { Arr::NULL } else { self.fsize.put(Solver::flat(&g, 3, self.fsize.peek(), &Arr::<f64>::new(0))) }
    }
    pub fn shapes(&self) -> Arr<f64> {
        if self.shape.peek().is_null() { Arr::NULL } else {
            self.fshape.put(Solver::flat(self.shape.peek(), 6, self.fshape.peek(), &arr![1., 1., 1., 0., 0., 0.]))
        }
    }
    /// Which part of the body a line touches, see core/src/anim/hits.rs: 1, 0, or -1 when it has to be found another way.
    pub fn hit(&self, line: &Arr<f64>, sweep: bool, mask: i32, out: &Arr<f64>) -> i32 {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&self.rig) };
        if r.is_null() { -1 } else { o.hit(&r, &self.world_turns(), &self.world_places(), line, sweep, mask, out) }
    }
    pub fn skinned(&self, cx: f64, cy: f64, cz: f64, s: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&self.rig) };
        if r.is_null() { return false; }
        let g: Arr<Arr<f64>> = if self.stretch.peek().is_null() { self.girth.get() } else { self.stretch.get() };
        let n: i32 = self.q.len();
        if !self.sway.peek().is_null() || !self.swell.peek().is_null() {
            if self.fsway.peek().is_null() { self.fsway.set(Arr::<f64>::new(n * 4)); }
            for i in 0..n {
                let w: Arr<f64> = if self.sway.peek().is_null() || self.sway.peek()[i].is_null() { Pose::st().NONE.clone() } else { self.sway.peek()[i].clone() };
                w.copy_to(0, &self.fsway.get(), i * 4, 3);
                self.fsway.peek().set(i * 4 + 3, if self.swell.peek().is_null() { 1. } else { self.swell.peek()[i] });
            }
        }
        o.skin(&r, &self.fwq.put(Solver::flat(&self.wq, 4, self.fwq.peek(), &Arr::<f64>::new(0))), &self.fwp.put(Solver::flat(&self.wp, 3, self.fwp.peek(),
            &Arr::<f64>::new(0))), &arr![cx, cy, cz, s], &(if g.is_null() { Arr::NULL } else { self.fsize.put(Solver::flat(&g, 3, self.fsize.peek(),
            &Arr::<f64>::new(0))) }), &(if self.shape.peek().is_null() { Arr::NULL } else {
            self.fshape.put(Solver::flat(self.shape.peek(), 6, self.fshape.peek(), &arr![1., 1., 1., 0., 0., 0.]))
        }), &(if self.sway.peek().is_null() && self.swell.peek().is_null() { Arr::NULL } else { self.fsway.get() }), &self.mat)
    }
    /// Call once a frame before solve: whatever a movement asks for, every joint gets there in a turn that can be seen, and none of them jumps.
    pub fn ease(&self, dt: f64) -> Ref<Pose> {
        self.quick.set(Pose::QUICK * dt);
        if self.kept.peek().is_null() {
            self.kept.set(Arr::<Arr<f64>>::new(self.q.len()));
            for i in 0..self.q.len() { self.kept.get().set(i, self.q[i].copy()); }
            self.quick.set(0.);
            return me(self);
        }
        if self.eased(self.quick.get()) { return me(self); }
        for i in 0..self.q.len() {
            let b: Ref<rig::Bone> = self.rig.get(i);
            if b.parent.get() < 0 || b.soft.get() || b.hang.get() > 0. || b.digit.get() > 0 || b.rides() { continue; }
            self.q.set(i, Pose::near(&self.kept.peek()[i], &self.q[i], self.quick.get()));
            self.q[i].clone().copy_to(0, &self.kept.peek()[i].clone(), 0, 4);
        }
        me(self)
    }
    /// From a towards b, but no farther than so many radians.
    pub fn near(a: &Arr<f64>, b: &Arr<f64>, most: f64) -> Arr<f64> {
        let d: f64 = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs();
        let g: f64 = 2. * min(1., d).acos();
        if g <= most { b.clone() } else { Q::lerp(a, b, most / g) }
    }
    /// A joint between two bones: turned half-way from one to the other.
    pub fn half(&self, i: i32) {
        let b: Ref<rig::Bone> = self.rig.get(i);
        let c: i32 = b.mid.get();
        let a: i32 = b.parent.get();
        let A: Arr<f64> = self.wq[a].clone();
        let C: Arr<f64> = self.wq[c].clone();
        let mut h: Arr<f64> = Arr::<f64>::new(4);
        let w: f64 = A[0] * C[0] + A[1] * C[1] + A[2] * C[2] + A[3] * C[3];
        let mut s: f64 = (if w < 0. { -1 } else { 1 }) as f64;
        if w.abs() < 0.38 {
            // bent so far that both ways round are as good: the way it went before
            let was: Arr<f64> = Q::mul(&A, &arr![self.had[i * 4], self.had[i * 4 + 1], self.had[i * 4 + 2], self.had[i * 4 + 3]]);
            let mut p: f64 = 0.;
            let mut q: f64 = 0.;
            for k in 0..4 {
                p += was[k] * (A[k] + C[k]);
                q += was[k] * (A[k] - C[k]);
            }
            if p != 0. || q != 0. { s = (if p * p * (2. - 2. * w) >= q * q * (2. + 2. * w) { 1 } else { -1 }) as f64; }
        }
        let mut l: f64 = 0.;
        for k in 0..4 {
            h.set(k, A[k] + s * C[k]);
            l += h[k] * h[k];
        }
        l = l.sqrt();
        for k in 0..4 { h.div(k, l); }
        let mut o: Arr<f64> = Q::mul(&Q::inv(&A), &h);
        if self.quick.get() > 0. {
            let was: Arr<f64> = arr![self.had[i * 4], self.had[i * 4 + 1], self.had[i * 4 + 2], self.had[i * 4 + 3]];
            if was[0] != 0. || was[3] != 0. {
                o = Pose::near(&was, &o, self.quick.get());
                h = Q::mul(&A, &o);
            }
        }
        self.wq.set(i, h.clone());
        o.copy_to(0, &self.had, i * 4, 4);
        self.wp[c].clone().copy_to(0, &self.wp[i].clone(), 0, 3);
    }
    /// Brings them up to date after something else has moved the bones.
    pub fn halves(&self) {
        {
            let mut i: i32 = self.q.len() - 1;
            while i > 0 && self.rig.bones.at(i).mid.get() > 0 {
                self.half(i);
                i -= 1;
            }
        }
    }
    pub fn twist(&self, i: i32) {
        let b: Ref<rig::Bone> = self.rig.get(i);
        let f: i32 = b.parent.get();
        let h: i32 = f + 1;
        let r: Arr<f64> = Q::mul(&Q::inv(&self.wq[f]), &self.wq[h]);
        let x: f64 = b.tx.get() - b.x.get();
        let y: f64 = b.ty.get() - b.y.get();
        let z: f64 = b.tz.get() - b.z.get();
        let l: f64 = (x * x + y * y + z * z).sqrt();
        let mut a: f64 = 2. * ((r[0] * x + r[1] * y + r[2] * z) / l).atan2(r[3]);
        if a > PI { a -= 2. * PI; }
        if a < -PI { a += 2. * PI; }
        if a.abs() > 2.3 {
            let o: f64 = if a > 0. { a - 2. * PI } else { a + 2. * PI };
            let was: f64 = self.had[i * 4];
            if (o - was).abs() < (a - was).abs() { a = o; }
        }
        if self.quick.get() > 0. { a = self.had[i * 4] + max(-self.quick.get(), min(self.quick.get(), a - self.had[i * 4])); }
        self.had.set(i * 4, a);
        self.wq.set(i, Q::mul(&self.wq[f], &Q::axis(x, y, z, a * b.twist.get())));
        self.wp[f].clone().copy_to(0, &self.wp[i].clone(), 0, 3);
    }
    /// Lets fingers and forearms follow bones that were moved by something other than solve(), such as a falling body.
    pub fn ride(&self, s: f64) {
        for i in 0..self.q.len() {
            let b: Ref<rig::Bone> = self.rig.get(i);
            if b.mid.get() > 0 { self.half(i); } else if b.twist.get() > 0. { self.twist(i); } else if b.digit.get() > 0 {
                let p: Ref<rig::Bone> = self.rig.get(b.parent.get());
                let g: Arr<f64> = if self.girth.peek().is_null() { Arr::NULL } else { self.girth.peek()[b.parent.get()].clone() };
                let o: Arr<f64> = Q::rot(&self.wq[b.parent.get()], (b.x.get() - p.x.get()) * s * (if g.is_null() { 1. } else { g[0] }),
                    (b.y.get() - p.y.get()) * s * (if g.is_null() { 1. } else { g[1] }), (b.z.get() - p.z.get()) * s * (if g.is_null() { 1. } else { g[2] }));
                for k in 0..3 { self.wp[i].set(k, self.wp[b.parent.get()][k] + o[k]); }
                self.wq.set(i, Q::mul(&self.wq[b.parent.get()], &self.q[i]));
            }
        }
    }
    /// Where the middle of a handle lies in a left hand of size 1, from the wrist: across the palm just behind the knuckles, farther from it the thicker it is.
    pub fn gx(thick: f64) -> f64 { 0.032 - 0.866 * (0.0115 + thick) }
    pub fn gy(thick: f64) -> f64 { -0.0554 - 0.5 * (0.0115 + thick) }
    /// The middle of what a closed hand (0 right, 1 left) holds.
    pub fn grip(&self, side: i32, s: f64) -> Arr<f64> {
        if !self.body.peek().is_null() { if let Some((p, _)) = Avatar::hand(self, side) { return arr![p[0], p[1], p[2]]; } }
        self.grip_old(side, s)
    }
    /// The same for the hands of this skeleton itself.
    pub fn grip_old(&self, side: i32, s: f64) -> Arr<f64> {
        let h: i32 = self.rig.id(&(if side == 0 { s!("handR") } else { s!("handL") }));
        let g: Arr<f64> = if self.girth.peek().is_null() { Arr::NULL } else { self.girth.peek()[h].clone() };
        let o: Arr<f64> = Q::rot(&self.wq[h], (if side == 0 { -1 } else { 1 }) as f64 * Pose::gx(self.thick[side]) * self.rig.hand.get() * s * (if g.is_null() { 1. } else { g[0] }), Pose::gy(self.thick[side]) * self.rig.hand.get() * s * (if g.is_null() { 1. } else { g[1] }), 0.);
        arr![self.wp[h][0] + o[0], self.wp[h][1] + o[1], self.wp[h][2] + o[2]]
    }
    /// The turn of what a hand holds.
    pub fn held(&self, side: i32) -> Arr<f64> {
        if !self.body.peek().is_null() { if let Some((_, q)) = Avatar::hand(self, side) { return arr![q[0], q[1], q[2], q[3]]; } }
        self.held_old(side)
    }
    pub fn held_old(&self, side: i32) -> Arr<f64> {
        Q::mul(&self.wq[self.rig.id(&(if side == 0 { s!("handR") } else { s!("handL") }))].clone(), &self.slant[side])
    }
    pub fn tip(&self, i: i32, s: f64) -> Arr<f64> {
        let b: Ref<rig::Bone> = self.rig.get(i);
        let o: Arr<f64> = Q::rot(&self.wq[i], (b.tx.get() - b.x.get()) * s, (b.ty.get() - b.y.get()) * s, (b.tz.get() - b.z.get()) * s);
        arr![self.wp[i][0] + o[0], self.wp[i][1] + o[1], self.wp[i][2] + o[2]]
    }
    /// A point fixed to a bone, given in rest-pose coordinates.
    pub fn point(&self, i: i32, x: f64, y: f64, z: f64, s: f64) -> Arr<f64> {
        let b: Ref<rig::Bone> = self.rig.get(i);
        let o: Arr<f64> = Q::rot(&self.wq[i], (x - b.x.get()) * s, (y - b.y.get()) * s, (z - b.z.get()) * s);
        arr![self.wp[i][0] + o[0], self.wp[i][1] + o[1], self.wp[i][2] + o[2]]
    }
    // Skinning matrices relative to the camera.
    /// Arms stand away from the body in the rest pose: how far the length of this bone leans from upright (cosine and sine), or null for all the others, which
    /// are measured along the axes. Flesh leans like the bone it sits on.
    pub fn lean_2(rig: &Ref<Rig>, b: &Ref<rig::Bone>) -> Arr<f64> {
        let mut b = b.clone();
        if b.flesh.get() { b = rig.get(b.parent.get()); }
        if !(b.name.starts_with(&s!("arm")) || b.name.starts_with(&s!("fore"))) { return Arr::NULL; }
        let x: f64 = b.tx.get() - b.x.get();
        let y: f64 = b.ty.get() - b.y.get();
        let l: f64 = hypot(x, y);
        if l < 1e-6 || (x / l).abs() < 0.03 { Arr::NULL } else { arr![-y / l, x / l] }
    }
    /// Makes a vector wider around a leaning bone, not across the body.
    pub fn widen(n: &Arr<f64>, v: &Arr<f64>, kx: f64, ky: f64, kz: f64) {
        if n.is_null() {
            v.mul(0, kx);
            v.mul(1, ky);
            v.mul(2, kz);
            return;
        }
        let mut a: f64 = v[0] * n[0] + v[1] * n[1];
        let mut l: f64 = v[0] * n[1] - v[1] * n[0];
        a *= kx;
        l *= ky;
        v.set(0, a * n[0] + l * n[1]);
        v.set(1, a * n[1] - l * n[0]);
        v.mul(2, kz);
    }
    /// Like put, with the size given across and along a leaning bone.
    pub fn put_13(m: &Arr<f32>, o: i32, q: &Arr<f64>, px: f64, py: f64, pz: f64, rx: f64, ry: f64, rz: f64, sx: f64, sy: f64, sz: f64, n: &Arr<f64>) {
        if n.is_null() || (sx - sy).abs() < 1e-9 {
            Pose::put(m, o, q, px, py, pz, rx, ry, rz, sx, sy, sz);
            return;
        }
        let c: Arr<Arr<f64>> = arr![arr![1., 0., 0.], arr![0., 1., 0.], arr![0., 0., 1.]];
        let t: Arr<f64> = arr![px, py, pz];
        for k in 0..3 {
            Pose::widen(n, &c[k], sx, sy, sz);
            c.set(k, Q::rot(q, c[k][0], c[k][1], c[k][2]));
        }
        for i in 0..3 {
            for k in 0..3 { m.set(o + i * 4 + k, c[k][i] as f32); }
            m.set(o + i * 4 + 3, (t[i] - c[0][i] * rx - c[1][i] * ry - c[2][i] * rz) as f32);
        }
    }
    pub fn lean(&self, i: i32) -> Arr<f64> {
        if self.leans.peek().is_null() {
            self.leans.set(Arr::<Arr<f64>>::new(self.rig.size()));
            {
                let mut k: i32 = 0;
                while k < self.leans.peek().len() {
                    self.leans.get().set(k, Pose::lean_2(&self.rig, self.rig.bones.at(k)));
                    k += 1;
                }
            }
        }
        self.leans.peek()[i].clone()
    }
    pub fn matrices(&self, cx: f64, cy: f64, cz: f64, s: f64) -> Arr<f32> {
        if self.skinned(cx, cy, cz, s) { return self.mat.clone(); }
        let stretch: Arr<Arr<f64>> = if self.stretch.peek().is_null() { self.girth.get() } else { self.stretch.get() };
        for i in 0..self.q.len() {
            let b: Ref<rig::Bone> = self.rig.get(i);
            if b.flesh.get() {
                self.anchor(i, s, &self.at);
                let h: Arr<f64> = if self.shape.peek().is_null() { Arr::NULL } else { self.shape.peek()[i].clone() };
                let mut w: Arr<f64> = if self.sway.peek().is_null() { Arr::NULL } else { self.sway.peek()[i].clone() };
                let k: Arr<f64> = if stretch.is_null() { Arr::NULL } else { stretch[b.parent.get()].clone() };
                let u: f64 = s * (if self.swell.peek().is_null() { 1. } else { self.swell.peek()[i] });
                if w.is_null() { w = Pose::st().NONE.clone(); }
                Pose::put_13(&self.mat, i * 12, &self.wq[b.parent.get()].clone(), self.at[0] + w[0] - cx, self.at[1] + w[1] - cy, self.at[2] + w[2] - cz,
                    b.x.get(), b.y.get(), b.z.get(), u * (if h.is_null() { 1. } else { h[0] }) * (if k.is_null() { 1. } else { k[0] }),
                    u * (if h.is_null() { 1. } else { h[1] }) * (if k.is_null() { 1. } else { k[1] }),
                    u * (if h.is_null() { 1. } else { h[2] }) * (if k.is_null() { 1. } else { k[2] }), &self.lean(i));
                continue;
            }
            Pose::put_13(&self.mat, i * 12, &self.wq[i].clone(), self.wp[i][0] - cx, self.wp[i][1] - cy, self.wp[i][2] - cz, b.x.get(), b.y.get(), b.z.get(),
                if stretch.is_null() { s } else { s * stretch[i][0] }, if stretch.is_null() { s } else { s * stretch[i][1] },
                if stretch.is_null() { s } else { s * stretch[i][2] }, &self.lean(i));
        }
        self.mat.clone()
    }
    /// Writes one 3x4 matrix: scale, turn by q, then move so that rest point (rx, ry, rz) lands on (px, py, pz).
    pub fn put(m: &Arr<f32>, o: i32, q: &Arr<f64>, px: f64, py: f64, pz: f64, rx: f64, ry: f64, rz: f64, sx: f64, sy: f64, sz: f64) {
        let x: f64 = q[0];
        let y: f64 = q[1];
        let z: f64 = q[2];
        let w: f64 = q[3];
        let r: Arr<f64> = arr![(1. - 2. * (y * y + z * z)) * sx, 2. * (x * y - w * z) * sy, 2. * (x * z + w * y) * sz, 2. * (x * y + w * z) * sx,
            (1. - 2. * (x * x + z * z)) * sy, 2. * (y * z - w * x) * sz, 2. * (x * z - w * y) * sx, 2. * (y * z + w * x) * sy, (1. - 2. * (x * x
            + y * y)) * sz];
        let p: Arr<f64> = arr![px, py, pz];
        for i in 0..3 {
            m.set(o + i * 4, r[i * 3] as f32);
            m.set(o + i * 4 + 1, r[i * 3 + 1] as f32);
            m.set(o + i * 4 + 2, r[i * 3 + 2] as f32);
            m.set(o + i * 4 + 3, (p[i] - r[i * 3] * rx - r[i * 3 + 1] * ry - r[i * 3 + 2] * rz) as f32);
        }
    }
}

/// Hands the bones in the world to something that moves some of them, and takes them back.
pub type Moves = dyn Fn(&Arr<f64>, &Arr<f64>, &Arr<f64>, &Arr<f64>, f64) -> bool;

