#[allow(unused_imports)]
use crate::prelude::*;

/// A limp body: joints are particles held together by rods and collide with the world. It takes over from the last animated pose, so the
/// change is seamless, and turns its particles back into bone rotations. A severed limb is a second Ragdoll that owns only that part's bones.
#[derive(Default)]
#[repr(C)]
pub struct Ragdoll {
    pub rig: Fin<Ref<Rig>>,
    pub s: Fin<f64>,
    pub mask: Fin<i32>,
    pub x: Fin<Arr<f64>>,
    pub y: Fin<Arr<f64>>,
    pub z: Fin<Arr<f64>>,
    pub ox: Fin<Arr<f64>>,
    pub oy: Fin<Arr<f64>>,
    pub oz: Fin<Arr<f64>>,
    pub rad: Fin<Arr<f64>>,
    pub inv: Fin<Arr<f64>>,
    pub np: Fin<i32>,
    pub head: Fin<Arr<i32>>,
    pub tip_p: Fin<Arr<i32>>,
    pub rods: Fin<List<Arr<f64>>>,
    // a, b, length, 0 rigid | 1 minimum distance
    pub wq: Fin<Arr<Arr<f64>>>,
    pub rel_dir: Fin<Arr<Arr<f64>>>,
    pub acc: Var<f64>,
    pub quiet: Var<f64>,
    pub age: Var<f64>,
    pub has: Fin<Arr<bool>>,
    pub impact: Var<f64>,
    pub joints: Var<Arr<f64>>,
    pub rod_list: Var<Arr<f64>>,
    pub knock: Fin<Arr<f64>>,
}
impl rt::Obj for Ragdoll {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 39, name: "engine.anim.Ragdoll", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.x, to);
        rt::cycles::see(&self.y, to);
        rt::cycles::see(&self.z, to);
        rt::cycles::see(&self.ox, to);
        rt::cycles::see(&self.oy, to);
        rt::cycles::see(&self.oz, to);
        rt::cycles::see(&self.rad, to);
        rt::cycles::see(&self.inv, to);
        rt::cycles::see(&self.head, to);
        rt::cycles::see(&self.tip_p, to);
        rt::cycles::see(&self.rods, to);
        rt::cycles::see(&self.wq, to);
        rt::cycles::see(&self.rel_dir, to);
        rt::cycles::see(&self.has, to);
        rt::cycles::see(&self.joints, to);
        rt::cycles::see(&self.rod_list, to);
        rt::cycles::see(&self.knock, to);
    }
}
#[allow(dead_code)]
impl Ragdoll {
    pub const DT: f64 = 1_f64 / 120.;
    pub const G: f64 = 17.;
    pub fn new(p: &Ref<Pose>, scale: f64, part_mask: i32, vel: &Arr<f64>, from: &Ref<Ragdoll>) -> Ref<Ragdoll> {
        let it = Ref::<Ragdoll>::alloc(); it.construct(p, scale, part_mask, vel, from); it
    }
    pub fn construct(&self, p: &Ref<Pose>, scale: f64, part_mask: i32, vel: &Arr<f64>, from: &Ref<Ragdoll>) {
        Fin::init(&self.rods, List::new());
        Fin::init(&self.knock, Arr::<f64>::new(2));
        Fin::init(&self.rig, p.rig.clone());
        Fin::init(&self.s, scale);
        Fin::init(&self.mask, part_mask);
        let nb: i32 = self.rig.size();
        Fin::init(&self.head, Arr::<i32>::new(nb));
        Fin::init(&self.tip_p, Arr::<i32>::new(nb));
        Fin::init(&self.wq, Arr::<Arr<f64>>::new(nb));
        Fin::init(&self.rel_dir, Arr::<Arr<f64>>::new(nb));
        Fin::init(&self.has, Arr::<bool>::new(nb));
        let pt: List<Arr<f64>> = List::new();
        // x y z r
        for i in 0_i32..nb {
            let b: Ref<rig::Bone> = self.rig.get(i);
            self.head.set(i, self.tip_p.put(i, -1));
            if self.mask.get() >> b.part.get() & 1 == 0 || b.rides() { continue; }
            self.has.set(i, true);
            self.wq.set(i, p.wq[i].copy());
            let h: Arr<f64> = p.wp[i].clone();
            let mut found: i32 = -1;
            {
                let mut k: i32 = 0;
                while k < pt.size() {
                    let q: Arr<f64> = pt.get(k);
                    if (q[0] - h[0]).abs() + (q[1] - h[1]).abs() + (q[2] - h[2]).abs() < 0.012 * self.s.get() {
                        found = k;
                        break;
                    }
                    k += 1;
                }
            }
            if found < 0 {
                found = pt.size();
                pt.add(arr![h[0], h[1], h[2], b.r.get() * self.s.get()]);
            }
            self.head.set(i, found);
            let t: Arr<f64> = p.tip(i, self.s.get());
            let mut f2: i32 = -1;
            {
                let mut k: i32 = 0;
                while k < pt.size() {
                    let q: Arr<f64> = pt.get(k);
                    if (q[0] - t[0]).abs() + (q[1] - t[1]).abs() + (q[2] - t[2]).abs() < 0.03 * self.s.get() {
                        f2 = k;
                        break;
                    }
                    k += 1;
                }
            }
            if f2 < 0 {
                {
                    let mut c: i32 = i + 1;
                    while c < nb && f2 < 0 {
                        let d: Ref<rig::Bone> = self.rig.get(c);
                        if !d.rides() && d.parent.get() == i && self.mask.get() >> d.part.get() & 1 != 0 && hypot(hypot(d.x.get() - b.tx.get(),
                            d.y.get() - b.ty.get()), d.z.get() - b.tz.get()) < 0.02 {
                            f2 = pt.size();
                            pt.add(arr![p.wp[c][0], p.wp[c][1], p.wp[c][2], d.r.get() * self.s.get()]);
                        }
                        c += 1;
                    }
                }
            }
            if f2 < 0 {
                f2 = pt.size();
                pt.add(arr![t[0], t[1], t[2], b.r.get() * self.s.get() * 0.8]);
            }
            self.tip_p.set(i, f2);
            self.rel_dir.set(i, Q::rot(&Q::inv(&self.wq[i]), pt.at(f2)[0] - pt.at(found)[0], pt.at(f2)[1] - pt.at(found)[1], pt.at(f2)[2] - pt.at(found)[2]));
        }
        Fin::init(&self.np, pt.size());
        Fin::init(&self.x, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.y, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.z, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.ox, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.oy, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.oz, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.rad, Arr::<f64>::new(self.np.get()));
        Fin::init(&self.inv, Arr::<f64>::new(self.np.get()));
        for i in 0..self.np.get() {
            let q: Arr<f64> = pt.get(i);
            self.x.set(i, q[0]);
            self.y.set(i, q[1]);
            self.z.set(i, q[2]);
            self.rad.set(i, max(0.02, q[3]));
            self.inv.set(i, 1.);
            self.ox.set(i, self.x[i] - vel[0] * Ragdoll::DT);
            self.oy.set(i, self.y[i] - vel[1] * Ragdoll::DT);
            self.oz.set(i, self.z[i] - vel[2] * Ragdoll::DT);
        }
        if !from.is_null() {
            for i in 0..nb {
                if self.has[i] && from.has[i] {
                    let mut a: i32 = self.head[i];
                    let mut b: i32 = from.head[i];
                    self.ox.set(a, self.x[a] - (from.x[b] - from.ox[b]));
                    self.oy.set(a, self.y[a] - (from.y[b] - from.oy[b]));
                    self.oz.set(a, self.z[a] - (from.z[b] - from.oz[b]));
                    a = self.tip_p[i];
                    b = from.tip_p[i];
                    self.ox.set(a, self.x[a] - (from.x[b] - from.ox[b]));
                    self.oy.set(a, self.y[a] - (from.y[b] - from.oy[b]));
                    self.oz.set(a, self.z[a] - (from.z[b] - from.oz[b]));
                }
            }
        }
        for i in 0..nb {
            if self.has[i] {
                self.rod(self.head[i], self.tip_p[i], 1., 0);
                let pa: i32 = self.rig.bones.at(i).parent.get();
                if pa >= 0 && self.has[pa] {
                    if self.head[i] != self.tip_p[pa] {
                        self.rod(self.head[pa], self.head[i], 1., 0);
                        self.rod(self.tip_p[pa], self.head[i], 1., 0);
                    }
                    let lim: f64 = if self.rig.bones.at(i).soft.get() { 0.25 } else { 0.52 };
                    let a: i32 = self.head[pa];
                    let b: i32 = self.tip_p[i];
                    if a != b {
                        let len: f64 = self.dist(self.head[pa], self.head[i]) + self.dist(self.head[i], self.tip_p[i]);
                        self.rods.add(arr![a as f64, b as f64, len * lim, 1.]);
                    }
                }
            }
        }
        let core: List<i32> = List::new();
        for t in self.rig.trunk.iter() {
            if self.has[t] {
                if !core.contains(&self.head[t]) { core.add(self.head[t]); }
                if !core.contains(&self.tip_p[t]) { core.add(self.tip_p[t]); }
            }
        }
        for i in 0..nb {
            if self.has[i] && !self.rig.bones.at(i).soft.get() && self.rig.bones.at(i).parent.get() >= 0
                && self.rig.trunk.contains(&self.rig.bones.at(i).parent.get()) && !core.contains(&self.head[i]) { core.add(self.head[i]); }
        }
        {
            let mut i: i32 = 0;
            while i < core.size() {
                {
                    let mut j: i32 = i + 1;
                    while j < core.size() {
                        self.rod(core.get(i), core.get(j), 1., 0);
                        j += 1;
                    }
                }
                i += 1;
            }
        }
    }
    pub fn dist(&self, a: i32, b: i32) -> f64 {
        ((self.x[a] - self.x[b]) * (self.x[a] - self.x[b]) + (self.y[a] - self.y[b]) * (self.y[a] - self.y[b])
            + (self.z[a] - self.z[b]) * (self.z[a] - self.z[b])).sqrt()
    }
    pub fn rod(&self, a: i32, b: i32, k: f64, t: i32) {
        if a == b { return; }
        for r in self.rods.look() {
            if r[3] == 0. && (r[0] == a as f64 && r[1] == b as f64 || r[0] == b as f64 && r[1] == a as f64) { return; }
        }
        let d: f64 = self.dist(a, b);
        if d > 1e-4 { self.rods.add(arr![a as f64, b as f64, d * k, t as f64]); }
    }
    /// Pushes the body at a point; nearby joints move more, which makes it tumble.
    pub fn hit(&self, px: f64, py: f64, pz: f64, vx: f64, vy: f64, vz: f64, reach: f64) {
        self.quiet.set(0.);
        for i in 0..self.np.get() {
            let d: f64 = ((self.x[i] - px) * (self.x[i] - px) + (self.y[i] - py) * (self.y[i] - py) + (self.z[i] - pz) * (self.z[i] - pz)).sqrt();
            let k: f64 = (-d / reach).exp() * 0.85 + 0.15;
            self.ox.sub(i, vx * k * Ragdoll::DT);
            self.oy.sub(i, vy * k * Ragdoll::DT);
            self.oz.sub(i, vz * k * Ragdoll::DT);
        }
    }
    pub fn update(&self, dt: f64, g: &Fun<dyn Ground>) {
        self.age.add(dt);
        if self.quiet.get() > 1.5 { return; }
        self.acc.set(min(self.acc.get() + dt, 0.06));
        let mut move_: f64 = 0.;
        self.impact.set(0.);
        let mut steps: i32 = 0;
        while self.acc.get() >= Ragdoll::DT {
            self.acc.sub(Ragdoll::DT);
            steps += 1;
        }
        if steps > 0 {
            self.all(g, steps);
            move_ = self.knock[0];
            self.impact.set(self.knock[1]);
        }
        if move_ / Ragdoll::DT < 0.45 { self.quiet.add(dt); } else { self.quiet.set(0.); }
        for i in 0..self.head.len() {
            if self.has[i] {
                let a: i32 = self.head[i];
                let b: i32 = self.tip_p[i];
                let d: Arr<f64> = Q::rot(&self.wq[i], self.rel_dir[i][0], self.rel_dir[i][1], self.rel_dir[i][2]);
                self.wq.set(i, Q::norm(&Q::mul(&Q::between(d[0], d[1], d[2], self.x[b] - self.x[a], self.y[b] - self.y[a], self.z[b] - self.z[a]),
                    &self.wq[i])));
            }
        }
        self.twist();
    }
    pub fn all(&self, g: &Fun<dyn Ground>, steps: i32) {
        if self.joints.peek().is_null() {
            self.joints.set(Arr::<f64>::new(self.np.get() * 7));
            self.rod_list.set(Arr::<f64>::new(self.rods.size() * 4));
            let mut o: i32 = 0;
            for r in self.rods.look() {
                for k in 0..4 { self.rod_list.get().set(rt::num::inc(&mut o), r[k]); }
            }
        }
        let j: Arr<f64> = self.joints.get();
        {
            let mut i: i32 = 0;
            let mut o: i32 = 0;
            while i < self.np.get() {
                j.set(rt::num::inc(&mut o), self.x[i]);
                j.set(rt::num::inc(&mut o), self.y[i]);
                j.set(rt::num::inc(&mut o), self.z[i]);
                j.set(rt::num::inc(&mut o), self.ox[i]);
                j.set(rt::num::inc(&mut o), self.oy[i]);
                j.set(rt::num::inc(&mut o), self.oz[i]);
                j.set(rt::num::inc(&mut o), self.rad[i]);
                i += 1;
            }
        }
        if !g.limp(&j, self.rod_list.peek(), steps, &self.knock) { Ragdoll::steps(&j, self.rod_list.peek(), steps, g, &self.knock); }
        {
            let mut i: i32 = 0;
            let mut o: i32 = 0;
            while i < self.np.get() {
                self.x.set(i, j[rt::num::inc(&mut o)]);
                self.y.set(i, j[rt::num::inc(&mut o)]);
                self.z.set(i, j[rt::num::inc(&mut o)]);
                self.ox.set(i, j[rt::num::inc(&mut o)]);
                self.oy.set(i, j[rt::num::inc(&mut o)]);
                self.oz.set(i, j[rt::num::inc(&mut o)]);
                i += 1;
                o += 1;
            }
        }
    }
    /// Steps of 1/120 s for joints and rods as Ground.limp gets them. body.rs does the same: change both.
    pub fn steps(p: &Arr<f64>, rods: &Arr<f64>, mut steps: i32, g: &Fun<dyn Ground>, out: &Arr<f64>) {
        let mut move_: f64 = 0.;
        let mut impact: f64 = 0.;
        let n: Arr<f64> = Arr::<f64>::new(3);
        let v: Arr<f64> = Arr::<f64>::new(3);
        {
            while steps > 0 {
                for i in (0..p.len()).step_by(7) {
                    let w: bool = g.water(p[i], p[i + 1], p[i + 2]);
                    let dr: f64 = if w { 0.955 } else { 0.9985 };
                    for k in 0..3 { v.set(k, (p[i + k] - p[i + 3 + k]) * dr); }
                    let l: f64 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    let lim: f64 = 26. * Ragdoll::DT;
                    if l > lim {
                        for k in 0..3 { v.mul(k, lim / l); }
                    }
                    for k in 0..3 { p.set(i + 3 + k, p[i + k]); }
                    p.add(i, v[0]);
                    p.add(i + 1, v[1] - (if w { -Ragdoll::G * 0.12 } else { Ragdoll::G }) * Ragdoll::DT * Ragdoll::DT);
                    p.add(i + 2, v[2]);
                    move_ = max(move_, l);
                }
                for it in 0..10 {
                    for r in (0..rods.len()).step_by(4) {
                        let a: i32 = rods[r] as i32 * 7;
                        let b: i32 = rods[r + 1] as i32 * 7;
                        let dx: f64 = p[b] - p[a];
                        let dy: f64 = p[b + 1] - p[a + 1];
                        let dz: f64 = p[b + 2] - p[a + 2];
                        let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
                        if d < 1e-7 || rods[r + 3] == 1. && d >= rods[r + 2] { continue; }
                        let k: f64 = (d - rods[r + 2]) / d * 0.5;
                        p.add(a, dx * k);
                        p.add(a + 1, dy * k);
                        p.add(a + 2, dz * k);
                        p.sub(b, dx * k);
                        p.sub(b + 1, dy * k);
                        p.sub(b + 2, dz * k);
                    }
                    if it % 3 == 2 || it == 9 {
                        for i in (0..p.len()).step_by(7) {
                            let mut q: f64 = g.push(p[i], p[i + 1], p[i + 2], p[i + 6], &n);
                            if q <= 0. { continue; }
                            q = min(q, 0.25);
                            for k in 0..3 {
                                p.add(i + k, n[k] * q);
                                v.set(k, p[i + k] - p[i + 3 + k]);
                            }
                            let mut vn: f64 = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
                            if vn < 0. {
                                impact = max(impact, -vn / Ragdoll::DT);
                                for k in 0..3 { v.sub(k, vn * 1.18 * n[k]); }
                            }
                            let f: f64 = if it == 9 { 0.80 } else { 0.93 };
                            vn = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
                            for k in 0..3 { p.set(i + 3 + k, p[i + k] - (vn * n[k] + (v[k] - vn * n[k]) * f)); }
                        }
                    }
                }
                steps -= 1;
            }
        }
        out.set(0, move_);
        out.set(1, impact);
    }
    /// Trunk bones also follow the line between left and right limbs, so the body rolls over properly.
    pub fn twist(&self) {
        for t in self.rig.trunk.iter() {
            if self.has[t] {
                let mut l: i32 = -1;
                let mut r: i32 = -1;
                for i in 0..self.head.len() {
                    if self.has[i] && self.rig.bones.at(i).parent.get() == t && !self.rig.bones.at(i).soft.get() {
                        let dx: f64 = self.rig.bones.at(i).x.get() - self.rig.bones.at(t).x.get();
                        if dx > 0.03 { l = i; } else if dx < -0.03 { r = i; }
                    }
                }
                if l < 0 || r < 0 { continue; }
                let rest: Arr<f64> = arr![self.rig.bones.at(l).x.get() - self.rig.bones.at(r).x.get(),
                    self.rig.bones.at(l).y.get() - self.rig.bones.at(r).y.get(), self.rig.bones.at(l).z.get() - self.rig.bones.at(r).z.get()];
                let cur: Arr<f64> = Q::rot(&self.wq[t], rest[0], rest[1], rest[2]);
                let a: i32 = self.head[t];
                let b: i32 = self.tip_p[t];
                let mut ax: f64 = self.x[b] - self.x[a];
                let mut ay: f64 = self.y[b] - self.y[a];
                let mut az: f64 = self.z[b] - self.z[a];
                let al: f64 = (ax * ax + ay * ay + az * az).sqrt();
                if al < 1e-6 { continue; }
                ax /= al;
                ay /= al;
                az /= al;
                let mut wx: f64 = self.x[self.head[l]] - self.x[self.head[r]];
                let mut wy: f64 = self.y[self.head[l]] - self.y[self.head[r]];
                let mut wz: f64 = self.z[self.head[l]] - self.z[self.head[r]];
                let mut c: f64 = cur[0] * ax + cur[1] * ay + cur[2] * az;
                cur.sub(0, c * ax);
                cur.sub(1, c * ay);
                cur.sub(2, c * az);
                c = wx * ax + wy * ay + wz * az;
                wx -= c * ax;
                wy -= c * ay;
                wz -= c * az;
                self.wq.set(t, Q::norm(&Q::mul(&Q::between(cur[0], cur[1], cur[2], wx, wy, wz), &self.wq[t])));
            }
        }
    }
    /// Copies the limp body into a pose for drawing.
    pub fn apply(&self, p: &Ref<Pose>) {
        for i in 0..self.head.len() {
            if self.has[i] {
                p.wq.set(i, self.wq[i].copy());
                p.wp[i].set(0, self.x[self.head[i]]);
                p.wp[i].set(1, self.y[self.head[i]]);
                p.wp[i].set(2, self.z[self.head[i]]);
            }
        }
        // what was cut off goes along at rest beside what is left, or skin and clothes near the cut would be drawn out to the place where it was
        let first: i32 = (0..self.head.len()).find(|i| self.has[*i]).unwrap_or(-1);
        if first >= 0 {
            for i in 0..self.head.len() {
                let b: Ref<rig::Bone> = self.rig.get(i);
                if self.has[i] || b.rides() { continue; }
                let mut u: i32 = b.parent.get();
                while u >= 0 && !self.has[u] { u = self.rig.bones.at(u).parent.get(); }
                if u < 0 { u = first; }
                p.wq.set(i, p.wq[u].copy());
                p.wp.set(i, p.point(u, b.x.get(), b.y.get(), b.z.get(), self.s.get()));
            }
        }
        for i in 0..self.head.len() {
            let b: Ref<rig::Bone> = self.rig.get(i);
            if b.mid.get() <= 0 || self.has[b.mid.get()] == self.has[b.parent.get()] { continue; }
            // cut through here: both ends follow what is left
            let from: i32 = if self.has[b.mid.get()] { b.mid.get() } else { b.parent.get() };
            let to: i32 = if self.has[b.mid.get()] { b.parent.get() } else { b.mid.get() };
            p.wq.set(to, p.wq[from].copy());
            if from == b.mid.get() { p.wp[from].clone().copy_to(0, &p.wp[to].clone(), 0, 3); } else { p.wp.set(to, p.point(from, b.x.get(), b.y.get(),
                b.z.get(), self.s.get())); }
        }
        p.ride(self.s.get());
    }
    pub fn centre(&self) -> Arr<f64> {
        let mut a: f64 = 0.;
        let mut b: f64 = 0.;
        let mut c: f64 = 0.;
        for i in 0..self.np.get() {
            a += self.x[i];
            b += self.y[i];
            c += self.z[i];
        }
        arr![a / self.np.get() as f64, b / self.np.get() as f64, c / self.np.get() as f64]
    }
    pub fn joint(&self, bone: i32) -> Arr<f64> {
        let i: i32 = self.head[bone];
        if i < 0 { self.centre() } else { arr![self.x[i], self.y[i], self.z[i]] }
    }
    /// Largest stretch of any rod, as a share of its length. Used by the physics test.
    pub fn strain(&self) -> f64 {
        let mut m: f64 = 0.;
        for r in self.rods.look() {
            if r[3] == 0. { m = max(m, (self.dist(r[0] as i32, r[1] as i32) - r[2]).abs() / r[2]); }
        }
        m
    }
    pub fn sane(&self) -> bool {
        for i in 0_i32..self.np.get() {
            if !(self.x[i].abs() < 1e7 && self.y[i].abs() < 1e4 && self.z[i].abs() < 1e7) { return false; }
        }
        true
    }
    pub fn lowest(&self) -> f64 {
        let mut m: f64 = 1e9;
        for i in 0..self.np.get() { m = min(m, self.y[i]); }
        m
    }
}

pub trait Ground {
    /// Shows what it holds, see cycles.rs.
    fn seen_(&self, _to: &mut rt::cycles::Trace) {}
    /// Depth of (x, y, z) inside something solid with radius r: writes the outward normal and returns the depth, or 0.
    fn push(&self, x: f64, y: f64, z: f64, r: f64, n: &Arr<f64>) -> f64;
    /// 1 when the point is in water.
    fn water(&self, x: f64, y: f64, z: f64) -> bool;
    /// Does all steps at once: x y z, before x y z, radius of each joint; a, b, length, kind of each rod. Writes the fastest movement and the hardest knock.
    /// False when Ragdoll has to do it.
    fn limp(&self, joints: &Arr<f64>, rods: &Arr<f64>, steps: i32, out: &Arr<f64>) -> bool { return false; }
}

