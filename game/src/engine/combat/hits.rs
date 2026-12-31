#[allow(unused_imports)]
use crate::prelude::*;

/// Finds which body part a blade, fist or bullet touches, using the bones exactly as they are drawn.
pub struct Hits;
#[allow(dead_code)]
impl Hits {
    /// Closest distance between segments p-q and a-b; writes the position along p-q to o[0] and along a-b to o[1].
    pub fn segments(p: &Arr<f64>, q: &Arr<f64>, a: &Arr<f64>, b: &Arr<f64>, o: &Arr<f64>) -> f64 {
        let ux: f64 = q[0] - p[0];
        let uy: f64 = q[1] - p[1];
        let uz: f64 = q[2] - p[2];
        let vx: f64 = b[0] - a[0];
        let vy: f64 = b[1] - a[1];
        let vz: f64 = b[2] - a[2];
        let wx: f64 = p[0] - a[0];
        let wy: f64 = p[1] - a[1];
        let wz: f64 = p[2] - a[2];
        let A: f64 = ux * ux + uy * uy + uz * uz;
        let B: f64 = ux * vx + uy * vy + uz * vz;
        let C: f64 = vx * vx + vy * vy + vz * vz;
        let D: f64 = ux * wx + uy * wy + uz * wz;
        let E: f64 = vx * wx + vy * wy + vz * wz;
        let d: f64 = A * C - B * B;
        let mut s: f64 = if d < 1e-9 { 0. } else { max(0., min(1., (B * E - C * D) / d)) };
        let mut t: f64 = if C < 1e-9 { 0. } else { (B * s + E) / C };
        if t < 0. {
            t = 0.;
            s = if A < 1e-9 { 0. } else { max(0., min(1., -D / A)) };
        } else if t > 1. {
            t = 1.;
            s = if A < 1e-9 { 0. } else { max(0., min(1., (B - D) / A)) };
        }
        o.set(0, s);
        o.set(1, t);
        let x: f64 = wx + ux * s - vx * t;
        let y: f64 = wy + uy * s - vy * t;
        let z: f64 = wz + uz * s - vz * t;
        (x * x + y * y + z * z).sqrt()
    }
    pub fn hit(b: &Ref<Pose>, f: &Arr<f64>) -> Ref<Hit> {
        let h: Ref<Hit> = Hit::new();
        h.bone.set(f[0] as i32);
        h.part.set(b.rig.bones.at(h.bone.get()).part.get());
        h.x.set(f[1]);
        h.y.set(f[2]);
        h.z.set(f[3]);
        h.t.set(f[4]);
        h
    }
    /// Does the segment p-q with thickness r touch the body? mask leaves out parts that are already gone.
    pub fn test(b: &Ref<Pose>, s: f64, mask: i32, p: &Arr<f64>, q: &Arr<f64>, r: f64) -> Ref<Hit> {
        let f: Arr<f64> = Arr::<f64>::new(5);
        let found: i32 = b.hit(&arr![p[0], p[1], p[2], q[0], q[1], q[2], 0., 0., 0., 0., 0., 0., r, s], false, mask, &f);
        if found >= 0 { return if found == 0 { Ref::NULL } else { Hits::hit(b, &f) }; }
        let mut h: Ref<Hit> = Ref::NULL;
        let o: Arr<f64> = Arr::<f64>::new(2);
        for k in b.rig.bones.look() {
            if k.soft.get() || k.rides() || mask >> k.part.get() & 1 == 0 { continue; }
            let a: Arr<f64> = b.wp[k.id.get()].clone();
            let e: Arr<f64> = b.tip(k.id.get(), s);
            let d: f64 = Hits::segments(p, q, &a, &e, &o) - r - k.r.get() * s;
            if d > 0. { continue; }
            let t: f64 = o[0] + d * 0.02;
            if h.is_null() || t < h.t.get() {
                if h.is_null() { h = Hit::new(); }
                h.t.set(t);
                h.bone.set(k.id.get());
                h.part.set(k.part.get());
                h.x.set(a[0] + (e[0] - a[0]) * o[1]);
                h.y.set(a[1] + (e[1] - a[1]) * o[1]);
                h.z.set(a[2] + (e[2] - a[2]) * o[1]);
            }
        }
        h
    }
    /// A moving blade: several in-between positions are tested so fast swings cannot pass through anyone.
    pub fn sweep(b: &Ref<Pose>, s: f64, mask: i32, p0: &Arr<f64>, q0: &Arr<f64>, p1: &Arr<f64>, q1: &Arr<f64>, r: f64) -> Ref<Hit> {
        let g: Arr<f64> = Arr::<f64>::new(5);
        let found: i32 = b.hit(&arr![p0[0], p0[1], p0[2], q0[0], q0[1], q0[2], p1[0], p1[1], p1[2], q1[0], q1[1], q1[2], r, s], true, mask, &g);
        if found >= 0 { return if found == 0 { Ref::NULL } else { Hits::hit(b, &g) }; }
        for i in 1..=5 {
            let f: f64 = i as f64 / 5.;
            let p: Arr<f64> = Arr::<f64>::new(3);
            let q: Arr<f64> = Arr::<f64>::new(3);
            for k in 0..3 {
                p.set(k, p0[k] + (p1[k] - p0[k]) * f);
                q.set(k, q0[k] + (q1[k] - q0[k]) * f);
            }
            let h: Ref<Hit> = Hits::test(b, s, mask, &p, &q, r);
            if !h.is_null() { return h; }
        }
        Ref::NULL
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Hit {
    pub bone: Var<i32>,
    pub part: Var<i32>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub t: Var<f64>,
}
impl rt::Obj for Hit {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 79, name: "engine.combat.Hits$Hit", above: &[] };
}
#[allow(dead_code)]
impl Hit {
    pub fn new() -> Ref<Hit> {
        let it = Ref::<Hit>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.bone.set(-1);
        self.t.set(1e9);
    }
}

