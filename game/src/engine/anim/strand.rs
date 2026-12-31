#[allow(unused_imports)]
use crate::prelude::*;

/// One chain of bones that hangs: a lock of hair, a ponytail, a cape. It is a rope with weight, not a spring. Every joint falls, is held by the one above it
/// at a length
/// that never changes, is slowed by the air and lies on the head, the shoulders and the back. Left alone it hangs exactly the way it was sculpted: gravity
/// pulls every piece
/// along its own resting direction, which turns with the way the head looks but stays upright when the head nods or tilts. Used by Soft.
#[derive(Default)]
#[repr(C)]
pub struct Strand {
    pub rig: Fin<Ref<Rig>>,
    pub n: Fin<i32>,
    pub up: Fin<i32>,
    pub id: Fin<Arr<i32>>,
    pub rest: Fin<Arr<Arr<f64>>>,
    pub at: Fin<Arr<Arr<f64>>>,
    pub was: Fin<Arr<Arr<f64>>>,
    pub len: Fin<Arr<f64>>,
    pub below: Fin<Arr<f64>>,
    pub grip: Fin<Arr<f64>>,
    pub drag: Fin<f64>,
    pub behind: Fin<bool>,
    /// What it lies on: capsules on bones, x y z of both ends, radius.
    pub cb: Fin<Arr<i32>>,
    pub ca: Fin<Arr<Arr<f64>>>,
    /// How near every joint may come to each of them; never farther than it is at rest.
    pub clear: Fin<Arr<Arr<f64>>>,
    pub root: Fin<Arr<f64>>,
    pub cp: Var<Arr<Arr<f64>>>,
    pub cq: Var<Arr<Arr<f64>>>,
    pub fresh: Var<bool>,
    /// Room for a cape between the back and the hair that falls over it, in metres.
    pub pad: Var<f64>,
    pub middle: Fin<bool>,
    pub t: Var<f64>,
}
impl rt::Obj for Strand {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 61, name: "engine.anim.Strand", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.id, to);
        rt::cycles::see(&self.rest, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.was, to);
        rt::cycles::see(&self.len, to);
        rt::cycles::see(&self.below, to);
        rt::cycles::see(&self.grip, to);
        rt::cycles::see(&self.cb, to);
        rt::cycles::see(&self.ca, to);
        rt::cycles::see(&self.clear, to);
        rt::cycles::see(&self.root, to);
        rt::cycles::see(&self.cp, to);
        rt::cycles::see(&self.cq, to);
    }
}
#[allow(dead_code)]
impl Strand {
    pub const STEPS: i32 = 240;
    pub const TURNS: i32 = 5;
    pub fn new(r: &Ref<Rig>, first: i32) -> Ref<Strand> {
        let it = Ref::<Strand>::alloc(); it.construct(r, first); it
    }
    pub fn construct(&self, r: &Ref<Rig>, first: i32) {
        Fin::init(&self.root, Arr::<f64>::new(3));
        self.fresh.set(true);
        self.t.set(chance() * 60.);
        Fin::init(&self.rig, r.clone());
        let mut k: i32 = 1;
        {
            let mut b: i32 = first;
            while ({ b = Strand::next(r, b); b }) >= 0 { k += 1; }
        }
        Fin::init(&self.n, k);
        Fin::init(&self.id, Arr::<i32>::new(self.n.get()));
        self.id.set(0, first);
        for i in 1..self.n.get() { self.id.set(i, Strand::next(r, self.id[i - 1])); }
        let f: Ref<rig::Bone> = r.get(first);
        Fin::init(&self.up, f.parent.get());
        Fin::init(&self.drag, f.drag.get());
        Fin::init(&self.behind, f.hang.get() >= 1.);
        Fin::init(&self.middle, !self.behind.get() && f.x.get().abs() < 0.02);
        Fin::init(&self.rest, grid![f64; self.n.get(), 3]);
        Fin::init(&self.at, grid![f64; self.n.get(), 3]);
        Fin::init(&self.was, grid![f64; self.n.get(), 3]);
        Fin::init(&self.len, Arr::<f64>::new(self.n.get()));
        Fin::init(&self.below, Arr::<f64>::new(self.n.get() + 1));
        Fin::init(&self.grip, Arr::<f64>::new(self.n.get()));
        for i in 0..self.n.get() {
            let b: Ref<rig::Bone> = r.get(self.id[i]);
            let x: f64 = b.tx.get() - b.x.get();
            let y: f64 = b.ty.get() - b.y.get();
            let z: f64 = b.tz.get() - b.z.get();
            self.len.set(i, (x * x + y * y + z * z).sqrt());
            self.rest[i].set(0, x / self.len[i]);
            self.rest[i].set(1, y / self.len[i]);
            self.rest[i].set(2, z / self.len[i]);
            self.grip.set(i, if self.behind.get() { 0.25 } else { 0.60 * (0.38_f64).powf(i as f64) });
        }
        for i in (0..=self.n.get() - 1).rev() { self.below.set(i, self.below[i + 1] + self.len[i]); }
        let bones: List<i32> = List::new();
        let caps: List<Arr<f64>> = List::new();
        let hd: i32 = r.find(&s!("head"));
        let ch: i32 = r.find(&s!("chest"));
        let al: i32 = r.find(&s!("armL"));
        let ar: i32 = r.find(&s!("armR"));
        let sp: i32 = r.find(&s!("spine"));
        if hd >= 0 {
            let b: Ref<rig::Bone> = r.get(hd);
            let h: f64 = b.ty.get() - b.y.get();
            bones.add(hd);
            caps.add(arr![b.x.get(), b.y.get() + h * 0.52, b.z.get(), b.x.get(), b.y.get() + h * 0.60, b.z.get(), h * 0.43]);
        }
        if ch >= 0 && al >= 0 && ar >= 0 {
            let c: Ref<rig::Bone> = r.get(ch);
            let a: Ref<rig::Bone> = r.get(al);
            let b: Ref<rig::Bone> = r.get(ar);
            let w: f64 = (a.x.get() - b.x.get()).abs() / 2.;
            let y: f64 = (a.y.get() + b.y.get()) / 2.;
            bones.add(ch);
            caps.add(arr![a.x.get() * 0.85, a.y.get(), a.z.get(), b.x.get() * 0.85, b.y.get(), b.z.get(), w * 0.42]);
            bones.add(ch);
            caps.add(arr![-w * 0.30, y - w * 0.8, 0., w * 0.30, y - w * 0.8, 0., w * 0.66]);
        }
        if self.behind.get() {
            if sp >= 0 {
                let b: Ref<rig::Bone> = r.get(sp);
                bones.add(sp);
                caps.add(arr![b.x.get(), b.y.get(), b.z.get(), b.tx.get(), b.ty.get(), b.tz.get(), 0.10]);
            }
            for l in arr![s!("legL"), s!("legR")].iter() {
                if r.find(&l) >= 0 {
                    let b: Ref<rig::Bone> = r.get(r.id(&l));
                    bones.add(b.id.get());
                    caps.add(arr![b.x.get(), b.y.get(), b.z.get(), b.tx.get(), b.ty.get(), b.tz.get(), 0.11]);
                }
            }
        }
        Fin::init(&self.cb, Arr::<i32>::new(bones.size()));
        Fin::init(&self.ca, caps.to_arr());
        Fin::init(&self.clear, grid![f64; self.cb.len(), self.n.get()]);
        self.cp.set(grid![f64; self.cb.len(), 6]);
        self.cq.set(grid![f64; self.cb.len(), 6]);
        for c in 0..self.cb.len() {
            self.cb.set(c, bones.get(c));
            for i in 0..self.n.get() {
                let b: Ref<rig::Bone> = r.get(self.id[i]);
                let o: Arr<f64> = Arr::<f64>::new(4);
                Strand::near(&self.ca[c], b.tx.get(), b.ty.get(), b.tz.get(), &o);
                self.clear[c].set(i, min(self.ca[c][6], o[3] - 0.001));
            }
        }
    }
    pub fn next(r: &Ref<Rig>, b: i32) -> i32 {
        for c in r.bones.look() {
            if c.parent.get() == b && c.hang.get() > 0. { return c.id.get(); }
        }
        -1
    }
    pub fn ids(&self) -> Arr<i32> { self.id.clone() }
    pub fn reset(&self) { self.fresh.set(true); }
    /// The nearest place of a capsule's middle line: the way from there (unit) and the distance.
    pub fn near(c: &Arr<f64>, x: f64, y: f64, z: f64, o: &Arr<f64>) {
        let ex: f64 = c[3] - c[0];
        let ey: f64 = c[4] - c[1];
        let ez: f64 = c[5] - c[2];
        let l: f64 = ex * ex + ey * ey + ez * ez;
        let k: f64 = if l < 1e-12 { 0. } else { max(0., min(1., ((x - c[0]) * ex + (y - c[1]) * ey + (z - c[2]) * ez) / l)) };
        o.set(0, x - c[0] - ex * k);
        o.set(1, y - c[1] - ey * k);
        o.set(2, z - c[2] - ez * k);
        o.set(3, (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt());
        let q: f64 = max(1e-9, o[3]);
        o.div(0, q);
        o.div(1, q);
        o.div(2, q);
    }
    pub fn update(&self, p: &Ref<Pose>, s: f64, dt: f64, wx: f64, wz: f64) {
        let q: Arr<f64> = p.wq[self.up.get()].clone();
        let h: Arr<f64> = Arr::<f64>::new(3);
        let f: Ref<rig::Bone> = self.rig.get(self.id[0]);
        let a: Ref<rig::Bone> = self.rig.get(self.up.get());
        let o: Arr<f64> = Q::rot(&q, (f.x.get() - a.x.get()) * s, (f.y.get() - a.y.get()) * s, (f.z.get() - a.z.get()) * s);
        for k in 0..3 { h.set(k, p.wp[self.up.get()][k] + o[k]); }
        // only the turn around the vertical: hair hangs down whichever way the head nods
        let yl: f64 = (q[1] * q[1] + q[3] * q[3]).sqrt();
        let turn: Arr<f64> = if yl < 0.05 { q.clone() } else { arr![0., q[1] / yl, 0., q[3] / yl] };
        let e: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(self.n.get());
        for i in 0..self.n.get() {
            let u: Arr<f64> = Q::rot(&turn, self.rest[i][0], self.rest[i][1], self.rest[i][2]);
            let v: Arr<f64> = Q::rot(&q, self.rest[i][0], self.rest[i][1], self.rest[i][2]);
            let g: f64 = self.grip[i];
            let x: f64 = u[0] + (v[0] - u[0]) * g;
            let y: f64 = u[1] + (v[1] - u[1]) * g;
            let z: f64 = u[2] + (v[2] - u[2]) * g;
            let l: f64 = max(1e-6, (x * x + y * y + z * z).sqrt());
            e.set(i, arr![x / l, y / l, z / l]);
        }
        for c in 0..self.cb.len() {
            let b: Ref<rig::Bone> = self.rig.get(self.cb[c]);
            for m in 0..2 {
                let w: Arr<f64> = Q::rot(&p.wq[self.cb[c]], (self.ca[c][m * 3] - b.x.get()) * s, (self.ca[c][m * 3 + 1] - b.y.get()) * s, (self.ca[c][m * 3
                    + 2] - b.z.get()) * s);
                for k in 0..3 { self.cq.peek()[c].set(m * 3 + k, p.wp[self.cb[c]][k] + w[k]); }
            }
        }
        let far: f64 = (h[0] - self.root[0]).abs() + (h[1] - self.root[1]).abs() + (h[2] - self.root[2]).abs();
        if self.fresh.get() || !(far < 1.5 * s + 60. * dt) || self.at[0][0] != self.at[0][0] {
            for i in 0..self.n.get() {
                for k in 0..3 {
                    self.at[i].clone().set(k, self.was[i].put(k, (if i == 0 { h[k] } else { self.at[i - 1][k] }) + e[i][k] * self.len[i] * s));
                }
            }
            h.copy_to(0, &self.root, 0, 3);
            for c in 0..self.cb.len() { self.cp.get().set(c, self.cq.peek()[c].copy()); }
            self.fresh.set(false);
        } else if dt > 1e-5 {
            let m: i32 = max(1, min(10, (dt * Strand::STEPS as f64).ceil() as i32));
            let z: f64 = dt / m as f64;
            let vx: f64 = (h[0] - self.root[0]) / dt;
            let vy: f64 = (h[1] - self.root[1]) / dt;
            let vz: f64 = (h[2] - self.root[2]) / dt;
            let r: Arr<f64> = Arr::<f64>::new(3);
            let cap: Arr<f64> = Arr::<f64>::new(6);
            let w: Arr<f64> = Arr::<f64>::new(4);
            self.t.add(dt);
            let gust: f64 = 0.75 + 0.45 * (self.t.get() * 1.3).sin() + 0.30 * (self.t.get() * 3.1 + 1.).sin() + 0.15 * (self.t.get() * 7.3).sin();
            for j in 1..=m {
                let k: f64 = j as f64 / m as f64;
                for i in 0..3 { r.set(i, self.root[i] + (h[i] - self.root[i]) * k); }
                for i in 0..self.n.get() {
                    let x: Arr<f64> = self.at[i].clone();
                    let y: Arr<f64> = self.was[i].clone();
                    let thin: f64 = self.drag.get() * (0.8 + 0.5 * i as f64 / self.n.get() as f64);
                    let stay: f64 = 1. / (1. + thin * z);
                    let lose: f64 = 1. / (1. + (if self.behind.get() { 1.8 } else { 2.7 }) * z);
                    let air: f64 = if self.behind.get() { 0.8 } else { 0.30 };
                    let v: Arr<f64> = arr![(x[0] - y[0]) / z, (x[1] - y[1]) / z, (x[2] - y[2]) / z];
                    let b: Arr<f64> = arr![vx, vy, vz];
                    for d in 0..3 {
                        let pull: f64 = 9.81 * (self.below[i] * e[i][d] - (if i + 1 < self.n.get() { self.below[i + 1] * e[i
                            + 1][d] } else { 0. })) / self.len[i];
                        v.set(d, b[d] + (v[d] - b[d]) * lose);
                        // hairs rub against each other
                        v.set(d, (v[d] + (pull + (if d == 0 { wx } else if d == 2 { wz } else { 0. }) * gust * air) * z) * stay);
                    }
                    // nothing whips around faster than hair can
                    let fast: f64 = ((v[0] - vx) * (v[0] - vx) + (v[1] - vy) * (v[1] - vy) + (v[2] - vz) * (v[2] - vz)).sqrt();
                    let most: f64 = 7. * s;
                    for d in 0..3 {
                        if fast > most { v.set(d, b[d] + (v[d] - b[d]) * most / fast); }
                        y.set(d, x[d]);
                        x.add(d, v[d] * z);
                    }
                }
                for g in 0..Strand::TURNS {
                    for i in 0..self.n.get() {
                        Strand::tie(&(if i == 0 { r.clone() } else { self.at[i - 1].clone() }), &self.at[i], self.len[i] * s, if i == 0 { 0. } else { 0.5 },
                            false);
                    }
                    for i in 1..self.n.get() {
                        Strand::tie(&(if i == 1 { r.clone() } else { self.at[i - 2].clone() }), &self.at[i], (self.len[i] + self.len[i - 1]) * s * 0.90,
                            if i == 1 { 0. } else { 0.4 }, true);
                    }
                    for c in 0..self.cb.len() {
                        for d in 0..6 { cap.set(d, self.cp.peek()[c][d] + (self.cq.peek()[c][d] - self.cp.peek()[c][d]) * k); }
                        for i in 0..self.n.get() {
                            let x: Arr<f64> = self.at[i].clone();
                            Strand::near(&cap, x[0], x[1], x[2], &w);
                            let in_: f64 = (self.clear[c][i] + (if self.middle.get() && c > 0 { self.pad.get() } else { 0. })) * s - w[3];
                            if in_ > 0. {
                                for d in 0..3 {
                                    x.add(d, w[d] * in_);
                                    if g == Strand::TURNS - 1 {
                                        {
                                            let to = &self.was[i].clone(); let was = to[d]; to.set(d, was + (x[d] - Strand::b(vx, vy, vz,
                                                d) * z - self.was[i][d]) * 0.10);
                                        };
                                    }
                                }
                            }
                        }
                    }
                    if self.behind.get() {
                        let bk: Arr<f64> = Q::rot(&p.wq[self.up.get()], 0., 0., -1.);
                        for i in 0..self.n.get() {
                            let x: Arr<f64> = self.at[i].clone();
                            let in_: f64 = 0.25 * self.len[i] * s * 0.2 - (x[0] - r[0]) * bk[0] - (x[1] - r[1]) * bk[1] - (x[2] - r[2]) * bk[2];
                            if in_ > 0. {
                                for d in 0..3 { x.add(d, bk[d] * in_); }
                            }
                        }
                    }
                }
                for i in 0..self.n.get() {
                    Strand::bend(&(if i == 0 { r.clone() } else { self.at[i - 1].clone() }), &self.at[i], &e[i], if i == 0 { 0.42 } else { 0.20 });
                    Strand::tie(&(if i == 0 { r.clone() } else { self.at[i - 1].clone() }), &self.at[i], self.len[i] * s, 0., false);
                }
                // never longer than it is
            }
            h.copy_to(0, &self.root, 0, 3);
            for c in 0..self.cb.len() { self.cq.peek()[c].clone().copy_to(0, &self.cp.peek()[c].clone(), 0, 6); }
        }
        let mut j: Arr<f64> = h.clone();
        for i in 0..self.n.get() {
            let d: Arr<f64> = Q::rot(&q, self.rest[i][0], self.rest[i][1], self.rest[i][2]);
            p.wp[self.id[i]].set(0, j[0]);
            p.wp[self.id[i]].set(1, j[1]);
            p.wp[self.id[i]].set(2, j[2]);
            p.wq.set(self.id[i], Q::mul(&Q::between(d[0], d[1], d[2], self.at[i][0] - j[0], self.at[i][1] - j[1], self.at[i][2] - j[2]), &q));
            j = self.at[i].clone();
        }
    }
    /// A lock never stands up: it keeps within a cone around the way it hangs; least is the cosine of half its width.
    pub fn bend(a: &Arr<f64>, b: &Arr<f64>, e: &Arr<f64>, least: f64) {
        let x: f64 = b[0] - a[0];
        let y: f64 = b[1] - a[1];
        let z: f64 = b[2] - a[2];
        let l: f64 = (x * x + y * y + z * z).sqrt();
        let in_: f64 = x * e[0] + y * e[1] + z * e[2];
        if l < 1e-9 || in_ >= least * l { return; }
        let sx: f64 = x - e[0] * in_;
        let sy: f64 = y - e[1] * in_;
        let sz: f64 = z - e[2] * in_;
        let q: f64 = max(1e-9, (sx * sx + sy * sy + sz * sz).sqrt());
        let k: f64 = l * (1. - least * least).sqrt() / q;
        b.set(0, a[0] + e[0] * least * l + sx * k);
        b.set(1, a[1] + e[1] * least * l + sy * k);
        b.set(2, a[2] + e[2] * least * l + sz * k);
    }
    pub fn b(x: f64, y: f64, z: f64, d: i32) -> f64 { if d == 0 { x } else if d == 1 { y } else { z } }
    /// Brings b to this distance from a (or only at least this far away); share is how much of the way a goes.
    pub fn tie(a: &Arr<f64>, b: &Arr<f64>, l: f64, share: f64, at_least: bool) {
        let x: f64 = b[0] - a[0];
        let y: f64 = b[1] - a[1];
        let z: f64 = b[2] - a[2];
        let d: f64 = (x * x + y * y + z * z).sqrt();
        if d < 1e-9 || at_least && d >= l { return; }
        let k: f64 = (d - l) / d;
        if share > 0. {
            a.add(0, x * k * share);
            a.add(1, y * k * share);
            a.add(2, z * k * share);
        }
        b.sub(0, x * k * (1. - share));
        b.sub(1, y * k * (1. - share));
        b.sub(2, z * k * (1. - share));
    }
}

