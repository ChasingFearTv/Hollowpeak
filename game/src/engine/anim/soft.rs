#[allow(unused_imports)]
use crate::prelude::*;

/// Swings the soft bones of a pose (capes, ponytails, tails, ears) with weight, drag and wind. Call after Pose.solve.
#[derive(Default)]
#[repr(C)]
pub struct Soft {
    pub ids: Fin<Arr<i32>>,
    pub tip: Fin<Arr<Arr<f64>>>,
    pub old: Fin<Arr<Arr<f64>>>,
    pub was: Fin<Arr<Arr<f64>>>,
    pub fresh: Var<bool>,
    /// Everything that hangs instead: hair and capes.
    pub strands: Fin<List<Ref<Strand>>>,
    pub stiff: Var<f64>,
    pub gravity: Var<f64>,
    pub core: Var<Any>,
    pub core_of: Var<Ref<Solver>>,
    pub rig: Var<Ref<Rig>>,
    pub moves: Var<Arr<i32>>,
    pub again: Var<bool>,
    pub pad: Var<f64>,
    /// When the wind began, for the solver: no two bodies sway together.
    pub since: Var<f64>,
}
impl rt::Obj for Soft {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 59, name: "engine.anim.Soft", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.ids, to);
        rt::cycles::see(&self.tip, to);
        rt::cycles::see(&self.old, to);
        rt::cycles::see(&self.was, to);
        rt::cycles::see(&self.strands, to);
        rt::cycles::see(&self.core, to);
        rt::cycles::see(&self.core_of, to);
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.moves, to);
    }
}
#[allow(dead_code)]
impl Soft {
    pub const FREE: f64 = 0.5;
    pub const MOST: f64 = 1.;
    pub fn new(r: &Ref<Rig>) -> Ref<Soft> {
        let it = Ref::<Soft>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Rig>) {
        self.fresh.set(true);
        Fin::init(&self.strands, List::new());
        self.stiff.set(0.10);
        self.gravity.set(9.);
        self.since.set(chance() * 60.);
        let mut n: i32 = 0;
        for b in r.bones.look() {
            if b.soft.get() && b.hang.get() == 0. { n += 1; } else if b.hang.get() > 0.
                && !(r.bones.at(b.parent.get()).hang.get() > 0.) { self.strands.add(Strand::new(r, b.id.get())); }
        }
        Fin::init(&self.ids, Arr::<i32>::new(n));
        Fin::init(&self.was, Arr::<Arr<f64>>::new(n));
        Fin::init(&self.tip, grid![f64; n, 3]);
        Fin::init(&self.old, grid![f64; n, 3]);
        n = 0;
        for b in r.bones.look() {
            if b.soft.get() && b.hang.get() == 0. { self.ids.set(rt::num::inc(&mut n), b.id.get()); }
        }
    }
    pub fn reset(&self) {
        self.fresh.set(self.again.put(true));
        for s in self.strands.look() { s.reset(); }
    }
    /// Something is worn over the back: long hair lies on it instead of under it.
    pub fn over(&self, metres: f64) {
        self.pad.set(metres);
        for s in self.strands.look() { s.pad.set(metres); }
    }
    pub fn moved(&self, p: &Ref<Pose>, s: f64, dt: f64, wx: f64, wz: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&p.rig) };
        if r.is_null() { return false; }
        if self.core_of.get() != o || self.rig.get() != p.rig {
            self.rig.set(p.rig.clone());
            let l: Arr<i32> = Arr::<i32>::new(Solver::st().LIES.len());
            for i in 0..l.len() { l.set(i, self.rig.peek().find(&Solver::st().LIES[i])); }
            self.core.set(o.soft(&r, &l, self.since.get()));
            self.core_of.set(o.clone());
            let mut n: i32 = 0;
            self.moves.set(Arr::<i32>::new(self.rig.peek().size()));
            for b in self.rig.peek().bones.look() {
                if b.soft.get() || b.mid.get() > 0 { self.moves.get().set(rt::num::inc(&mut n), b.id.get()); }
            }
            self.moves.set(self.moves.get().copy_of(n));
        }
        if self.core.peek().is_null() || !p.moved(&{
            let o = o.clone();
            let r = r.clone();
            let this = me(self);
            fun!(move |q: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, had: &Arr<f64>, quick: f64| o.soft_9(this.core.peek(), &r, &arr![s, dt, wx, wz,
                this.stiff.get(), this.gravity.get(), this.pad.get()], this.again.get(), q, wq, wp, had, quick))
        }, &self.moves.get()) { return false; }
        self.again.set(false);
        true
    }
    pub fn update(&self, p: &Ref<Pose>, s: f64, mut dt: f64, wx: f64, wz: f64) {
        if self.moved(p, s, dt, wx, wz) { return; }
        for h in self.strands.look() { h.update(p, s, min(dt, 0.05), wx, wz); }
        dt = min(dt, 0.033);
        for i in 0_i32..self.ids.len() {
            let b: Ref<rig::Bone> = p.rig.get(self.ids[i]);
            let a: Ref<rig::Bone> = p.rig.get(b.parent.get());
            let mut pw: Arr<f64> = p.wq[b.parent.get()].clone();
            let o: Arr<f64> = Q::rot(&pw, (b.x.get() - a.x.get()) * s, (b.y.get() - a.y.get()) * s, (b.z.get() - a.z.get()) * s);
            let h: Arr<f64> = p.wp[b.id.get()].clone();
            for k in 0..3 { h.set(k, p.wp[b.parent.get()][k] + o[k]); }
            let d: Arr<f64> = Q::rot(&({ pw = Q::mul(&pw, &p.q[b.id.get()]); pw.clone() }), (b.tx.get() - b.x.get()) * s, (b.ty.get() - b.y.get()) * s,
                (b.tz.get() - b.z.get()) * s);
            let L: f64 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let t: Arr<f64> = self.tip[i].clone();
            let q: Arr<f64> = self.old[i].clone();
            if self.fresh.get() || (t[0] - h[0]).abs() + (t[1] - h[1]).abs() + (t[2] - h[2]).abs() > 3. * L + 1. {
                for k in 0..3 { t.set(k, q.put(k, h[k] + d[k])); }
            }
            let dr: f64 = (-3.2 * dt).exp();
            let mut nx: f64 = Default::default();
            let mut ny: f64 = Default::default();
            let mut nz: f64 = Default::default();
            nx = t[0] + (t[0] - q[0]) * dr + wx * dt * dt;
            ny = t[1] + (t[1] - q[1]) * dr - self.gravity.get() * dt * dt;
            nz = t[2] + (t[2] - q[2]) * dr + wz * dt * dt;
            q.set(0, t[0]);
            q.set(1, t[1]);
            q.set(2, t[2]);
            let k: f64 = 1. - (1. - self.stiff.get()).powf(dt * 60.);
            nx += (h[0] + d[0] - nx) * k;
            ny += (h[1] + d[1] - ny) * k;
            nz += (h[2] + d[2] - nz) * k;
            let mut ex: f64 = nx - h[0];
            let mut ey: f64 = ny - h[1];
            let mut ez: f64 = nz - h[2];
            let mut l: f64 = (ex * ex + ey * ey + ez * ez).sqrt();
            if l < 1e-6 {
                ex = d[0];
                ey = d[1];
                ez = d[2];
                l = L;
            }
            let back: Arr<f64> = Q::rot(&pw, 0., 0., -1.);
            let in_: f64 = ex * back[0] + ey * back[1] + ez * back[2];
            if in_ < 0.02 * L {
                let f: f64 = 0.02 * L - in_;
                ex += back[0] * f;
                ey += back[1] * f;
                ez += back[2] * f;
                l = (ex * ex + ey * ey + ez * ez).sqrt();
            }
            ex *= L / l;
            ey *= L / l;
            ez *= L / l;
            // a joint of a tail bends so far and no farther, and it whips, but never snaps
            let mut sw: Arr<f64> = Q::between(d[0], d[1], d[2], ex, ey, ez);
            let a0: f64 = 2. * min(1., sw[3].abs()).acos();
            if a0 > Soft::FREE {
                sw = Q::lerp(&Q::id(), &sw, (Soft::FREE + (Soft::MOST - Soft::FREE) * (1. - (-(a0 - Soft::FREE) / (Soft::MOST - Soft::FREE)).exp())) / a0);
            }
            if !self.fresh.get() && !self.was[i].is_null() {
                sw = Pose::near(&Q::mul(&Q::mul(&p.wq[b.parent.get()], &self.was[i]), &Q::inv(&p.wq[b.parent.get()])), &sw, 26. * dt);
            }
            self.was.set(i, Q::mul(&Q::mul(&Q::inv(&p.wq[b.parent.get()]), &sw), &p.wq[b.parent.get()]));
            let e: Arr<f64> = Q::rot(&sw, d[0], d[1], d[2]);
            for m in 0..3 { t.set(m, h[m] + e[m]); }
            p.wq.set(b.id.get(), Q::mul(&sw, &pw));
        }
        p.halves();
        self.fresh.set(false);
    }
}

