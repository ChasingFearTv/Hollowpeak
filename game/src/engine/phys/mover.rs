#[allow(unused_imports)]
use crate::prelude::*;

/// Moves an upright box through smooth ground and blocks: gravity, steps, slopes, water, ladders and ceilings. Positions are at the feet.
#[derive(Default)]
#[repr(C)]
pub struct Mover {
    pub body: Fin<Ref<crate::engine::phys::body::Body>>,
    pub rec: Fin<i64>,
    pub s: Fin<Fun<dyn Space>>,
    pub cu: Fin<Arr<f64>>,
    pub b: Fin<Arr<f64>>,
    pub out: Fin<Arr<f64>>,
}
impl rt::Obj for Mover {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 121, name: "engine.phys.Mover", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.body, to);
        rt::cycles::see_face(&*self.s, to, |f, to| f.seen_(to));
        rt::cycles::see(&self.cu, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.out, to);
    }
}
#[allow(dead_code)]
impl Mover {
    /// A body of its own, or the part of a creature that moves.
    pub fn new(s: &Fun<dyn Space>) -> Ref<Mover> {
        let it = Ref::<Mover>::alloc(); it.construct(s); it
    }
    pub fn construct(&self, s: &Fun<dyn Space>) { self.construct_2(s, &crate::engine::phys::body::Body::new()); }
    pub fn new_2(s: &Fun<dyn Space>, body: &Ref<crate::engine::phys::body::Body>) -> Ref<Mover> {
        let it = Ref::<Mover>::alloc(); it.construct_2(s, body); it
    }
    pub fn construct_2(&self, s: &Fun<dyn Space>, body: &Ref<crate::engine::phys::body::Body>) {
        Fin::init(&self.cu, Arr::<f64>::new(3));
        Fin::init(&self.b, Arr::<f64>::new(6 * 1600));
        Fin::init(&self.out, Arr::<f64>::new(4));
        Fin::init(&self.s, s.clone());
        Fin::init(&self.body, body.clone());
        Fin::init(&self.rec, body.at.get());
        self.set_w(0.30);
        self.set_h(1.7);
        self.set_step(0.62);
        self.set_slope(1.);
        self.set_drift(0.6);
        self.set_tall(1.02);
        self.under(0., 1., 0.);
    }
    pub fn x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 0) }
    pub fn set_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 0, v) }
    pub fn y(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 1) }
    pub fn set_y(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 1, v) }
    pub fn z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 2) }
    pub fn set_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 2, v) }
    pub fn vx(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 3) }
    pub fn set_vx(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 3, v) }
    pub fn vy(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 4) }
    pub fn set_vy(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 4, v) }
    pub fn vz(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 5) }
    pub fn set_vz(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 5, v) }
    pub fn w(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 6) }
    pub fn set_w(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 6, v) }
    pub fn h(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 7) }
    pub fn set_h(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 7, v) }
    pub fn step(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 8) }
    pub fn set_step(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 8, v) }
    pub fn ground(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 1) }
    pub fn set_ground(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 1, v) }
    pub fn wall(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 2) }
    pub fn set_wall(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 2, v) }
    pub fn water(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 4) }
    pub fn set_water(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 4, v) }
    pub fn lava(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 8) }
    pub fn set_lava(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 8, v) }
    pub fn ladder(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 16) }
    pub fn set_ladder(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 16, v) }
    pub fn head(&self) -> bool { crate::engine::phys::body::Body::mark(self.rec.get(), 32) }
    pub fn set_head(&self, v: bool) -> bool { crate::engine::phys::body::Body::mark_3(self.rec.get(), 32, v) }
    pub fn wall_x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 13) }
    pub fn set_wall_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 13, v) }
    pub fn wall_z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 14) }
    pub fn set_wall_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 14, v) }
    pub fn fell(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 15) }
    pub fn set_fell(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 15, v) }
    pub fn slope(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 16) }
    pub fn set_slope(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 16, v) }
    pub fn wet(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 11) }
    pub fn set_wet(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 11, v) }
    /// How strongly currents carry this body, 0 to 1.
    pub fn drift(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 10) }
    pub fn set_drift(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 10, v) }
    /// Highest step on terraced ground.
    pub fn tall(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 9) }
    pub fn set_tall(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 9, v) }
    pub fn near(&self, ex: f64, ey: f64, ez: f64) -> i32 {
        self.s.boxes(min(self.x(), self.x() + ex) - self.w() - 0.01, self.y() - ey.abs() - 0.01, min(self.z(), self.z() + ez) - self.w() - 0.01, max(self.x(),
            self.x() + ex) + self.w() + 0.01, self.y() + ey.abs() + self.h() + 0.01, max(self.z(), self.z() + ez) + self.w() + 0.01, &self.b)
    }
    pub fn hits(&self, n: i32, px: f64, py: f64, pz: f64) -> bool {
        for i in 0..n {
            let o: i32 = i * 6;
            if px + self.w() > self.b[o] && px - self.w() < self.b[o + 3] && py + self.h() > self.b[o + 1] && py < self.b[o + 4] && pz + self.w() > self.b[o
                + 2] && pz - self.w() < self.b[o + 5] { return true; }
        }
        false
    }
    pub fn free_3(&self, px: f64, py: f64, pz: f64) -> bool {
        let n: i32 = self.s.boxes(px - self.w(), py, pz - self.w(), px + self.w(), py + self.h(), pz + self.w(), &self.b);
        !self.hits(n, px, py, pz) && self.s.density(px, py + self.round(), pz) <= 0. && self.s.density(px, py + self.h() * 0.6, pz) <= 0. && self.s.density(px,
            py + self.h() - 0.1, pz) <= 0.
    }
    /// Radius of the balls that touch smooth ground: bodies that are wider than high get smaller ones, or they would scrape along with their middle.
    pub fn round(&self) -> f64 { min(self.w(), self.h() * 0.5) }
    /// Advances by dt. gravity in m/s²; fall is limited to terminal speed.
    pub fn move_(&self, dt: f64, gravity: f64, terminal: f64) {
        if !self.s.move_(self.rec.get(), dt, gravity, terminal) { self.alone(dt, gravity, terminal); }
    }
    /// The same without Rust. body.rs does the same: change both.
    pub fn alone(&self, dt: f64, gravity: f64, terminal: f64) {
        if !self.s.ready(self.x(), self.z()) { return; }
        self.set_vy(max(-terminal, self.vy() - gravity * dt));
        self.cu.set(0, self.cu.put(1, self.cu.put(2, 0.)));
        if self.wet() > 0. || self.water() {
            self.s.current(self.x(), self.y() + 0.3, self.z(), &self.cu);
            let q: f64 = min(1., self.wet() * 1.3) * self.drift();
            self.cu.mul(0, q);
            self.cu.mul(1, q);
            self.set_vy(self.vy() - self.cu[2] * dt * 5.);
            self.set_vx(self.vx() + self.cu[0]);
            self.set_vz(self.vz() + self.cu[1]);
        }
        let L: f64 = max(self.vx().abs(), max(self.vy().abs(), self.vz().abs())) * dt;
        let k: i32 = max(1, (L / 0.22).ceil() as i32);
        let was: bool = self.ground();
        self.set_ground(self.set_wall(self.set_head(false)));
        let before: f64 = self.vy();
        if self.hits(self.near(0., 0., 0.), self.x(), self.y(), self.z()) { self.free(); }
        for i in 0..k { self.one(self.vx() * dt / k as f64, self.vy() * dt / k as f64, self.vz() * dt / k as f64, was); }
        if !self.wall() {
            self.set_vx(self.vx() - self.cu[0]);
            self.set_vz(self.vz() - self.cu[1]);
        }
        if self.ground() { self.set_fell(before); }
        let m0: i32 = self.s.medium(self.x(), self.y() + 0.15, self.z());
        let m1: i32 = self.s.medium(self.x(), self.y() + self.h() * 0.55, self.z());
        let m2: i32 = self.s.medium(self.x(), self.y() + self.h() * 0.85, self.z());
        self.set_water(m1 == 1);
        self.set_lava(m0 == 2 || m1 == 2);
        self.set_ladder(m0 == 3 || m1 == 3);
        self.set_wet((if m0 == 1 { 0.3 } else { 0. }) + (if m1 == 1 { 0.4 } else { 0. }) + (if m2 == 1 { 0.3 } else { 0. }));
    }
    /// Soil that was put where a body stands lifts it.
    pub fn free(&self) {
        {
            let mut u: f64 = 0.1;
            while u < 3. {
                if !self.hits(self.near(0., u, 0.), self.x(), self.y() + u, self.z()) {
                    if self.s.terraced(self.x() - self.w(), self.y() + 0.01, self.z() - self.w(), self.x() + self.w(), self.y() + self.h() - 0.01, self.z()
                        + self.w()) {
                        self.set_y(self.y() + u);
                        self.set_vy(max(0., self.vy()));
                    }
                    return;
                }
                u += 0.1;
            }
        }
    }
    /// Highest top of a block under the body that is not above the feet, or -1e9.
    pub fn below(&self, n: i32) -> f64 {
        let mut top: f64 = -1e9;
        for i in 0..n {
            let o: i32 = i * 6;
            if self.x() + self.w() > self.b[o] && self.x() - self.w() < self.b[o + 3] && self.z() + self.w() > self.b[o + 2] && self.z() - self.w() < self.b[o
                + 5] && self.b[o + 4] <= self.y() + 0.02 { top = max(top, self.b[o + 4]); }
        }
        top
    }
    pub fn one(&self, dx: f64, dy: f64, dz: f64, was: bool) {
        let n: i32 = self.near(dx, dy.abs() + max(self.step(), self.tall()) + 0.03, dz);
        let sx: f64 = self.x();
        let sy: f64 = self.y();
        let sz: f64 = self.z();
        // blocks: vertical first, then sideways with an automatic step up
        if dy != 0. {
            let t: f64 = self.y() + dy;
            if self.hits(n, self.x(), t, self.z()) {
                if dy < 0. {
                    let mut top: f64 = -1e9;
                    for i in 0..n {
                        let o: i32 = i * 6;
                        if self.x() + self.w() > self.b[o] && self.x() - self.w() < self.b[o + 3] && self.z() + self.w() > self.b[o + 2]
                            && self.z() - self.w() < self.b[o + 5] && self.b[o + 4] <= self.y() + 0.02 && self.b[o + 4] > t { top = max(top, self.b[o + 4]); }
                    }
                    if top > -1e8 { self.set_y(top + 1e-4); }
                    self.set_ground(true);
                    self.under(0., 1., 0.);
                } else { self.set_head(true); }
                self.set_vy(0.);
            } else { self.set_y(t); }
        }
        let mut bx: bool = false;
        let mut bz: bool = false;
        if dx != 0. {
            if self.hits(n, self.x() + dx, self.y(), self.z()) { bx = true; } else { self.set_x(self.x() + dx); }
        }
        if dz != 0. {
            if self.hits(n, self.x(), self.y(), self.z() + dz) { bz = true; } else { self.set_z(self.z() + dz); }
        }
        if bx || bz {
            let mut up: bool = false;
            if (was || self.ground()) && self.vy() <= 0.5 {
                {
                    let mut u: f64 = 0.13;
                    while u <= max(self.tall() + 0.11, self.step()) && !up {
                        if u > self.step() {
                            u = max(u, self.tall());
                            if self.tall() <= self.step() || !self.s.terraced(sx + dx - self.w(), self.y() + 0.02, sz + dz - self.w(), sx + dx + self.w(),
                                self.y() + self.tall() - 0.05, sz + dz + self.w()) { break; }
                        }
                        if !self.hits(n, self.x(), self.y() + u, self.z()) && !self.hits(n, sx + dx, self.y() + u, sz + dz) {
                            let ty: f64 = self.y() + u;
                            let mut lo: f64 = self.y();
                            let mut hi: f64 = ty;
                            self.set_x(sx + dx);
                            self.set_z(sz + dz);
                            for q in 0..6 {
                                let m: f64 = (lo + hi) / 2.;
                                if self.hits(n, self.x(), m, self.z()) { lo = m; } else { hi = m; }
                            }
                            self.set_y(hi + 1e-4);
                            up = true;
                            self.set_ground(true);
                        }
                        u += 0.125;
                    }
                }
            }
            if !up {
                self.set_wall(true);
                self.set_wall_x(if bx { signum(dx) } else { 0. });
                self.set_wall_z(if bz { signum(dz) } else { 0. });
                if bx { self.set_vx(self.vx() * 0.2); }
                if bz { self.set_vz(self.vz() * 0.2); }
            }
        }
        // smooth ground: push three spheres out of it
        for it in 0..3 {
            let mut any: bool = false;
            for q in 0..3 {
                let r: f64 = self.round();
                let cy: f64 = if q == 0 { self.y() + r } else if q == 1 { self.y() + self.h() * 0.5 } else { self.y() + self.h() - r };
                let g: Arr<f64> = self.depth(self.x(), cy, self.z(), r);
                if g.is_null() { continue; }
                any = true;
                let ny: f64 = g[1];
                let p: f64 = g[3];
                if q == 0 && ny > 0.52 {
                    let lift: f64 = min(p / max(0.52, ny), 0.5);
                    if !self.hits(n, self.x(), self.y() + lift, self.z()) { self.set_y(self.y() + lift); }
                    self.set_ground(true);
                    self.set_slope(ny);
                    self.under(g[0], ny, g[2]);
                    if self.vy() < 0. { self.set_vy(0.); }
                } else {
                    let l: f64 = hypot(g[0], g[2]);
                    if ny < -0.4 {
                        self.set_head(true);
                        if self.vy() > 0. { self.set_vy(0.); }
                        self.set_y(self.y() - min(p, 0.1));
                    }
                    if l > 0.05 {
                        let px: f64 = g[0] * min(p, 0.2);
                        let pz: f64 = g[2] * min(p, 0.2);
                        if !self.hits(n, self.x() + px, self.y(), self.z() + pz) {
                            self.set_x(self.x() + px);
                            self.set_z(self.z() + pz);
                        }
                        self.set_wall(true);
                        self.set_wall_x(-g[0] / l);
                        self.set_wall_z(-g[2] / l);
                        let into: f64 = self.vx() * g[0] + self.vz() * g[2];
                        if into < 0. {
                            self.set_vx(self.vx() - g[0] * into / (l * l) * 0.9);
                            self.set_vz(self.vz() - g[2] * into / (l * l) * 0.9);
                        }
                        if q == 0 && ny > 0. && ny <= 0.52 && self.vy() < 0. { self.set_vy(self.vy() * 0.92); }
                    }
                }
            }
            if !any { break; }
        }
        if was && !self.ground() && self.vy() <= 0. && self.vy() > -4. {
            // stay glued to the ground when walking downhill
            let top: f64 = self.below(n);
            let gap: f64 = self.y() - top;
            if gap < self.tall() + 0.03 && self.s.terraced(self.x() - self.w(), top - 0.1, self.z() - self.w(), self.x() + self.w(), self.y() - 0.01, self.z()
                + self.w()) {
                self.set_y(top + 1e-4);
                self.set_ground(true);
                self.set_vy(0.);
                return;
            }
            {
                let mut u: f64 = 0.04;
                while u <= 0.42 {
                    if self.hits(n, self.x(), self.y() - u, self.z()) { break; }
                    let g: Arr<f64> = self.depth(self.x(), self.y() - u + self.round(), self.z(), self.round());
                    if !g.is_null() && g[1] > 0.52 {
                        self.set_y(self.y() - max(0., u - g[3]));
                        self.set_ground(true);
                        self.set_vy(0.);
                        break;
                    }
                    u += 0.06;
                }
            }
        }
    }
    /// Penetration of a sphere into the smooth ground: outward normal and depth, or null.
    pub fn depth(&self, px: f64, py: f64, pz: f64, r: f64) -> Arr<f64> {
        let d0: f64 = self.s.density(px, py, pz);
        let n: Arr<f64> = self.s.normal(px, py, pz);
        let a: f64 = 0.;
        if d0 > 0. {
            let mut t: f64 = 0.;
            while t < 1.6 && self.s.density(px + n[0] * t, py + n[1] * t, pz + n[2] * t) > 0. { t += 0.1; }
            self.out.set(3, t + r * 0.9);
        } else {
            if self.s.density(px - n[0] * r, py - n[1] * r, pz - n[2] * r) <= 0. { return Arr::NULL; }
            let mut lo: f64 = 0.;
            let mut hi: f64 = r;
            for i in 0..6 {
                let m: f64 = (lo + hi) / 2.;
                if self.s.density(px - n[0] * m, py - n[1] * m, pz - n[2] * m) > 0. { hi = m; } else { lo = m; }
            }
            self.out.set(3, r - hi);
            if self.out[3] < 0.002 { return Arr::NULL; }
        }
        self.out.set(0, n[0]);
        self.out.set(1, n[1]);
        self.out.set(2, n[2]);
        self.out.clone()
    }
    pub fn ground_normal(&self) -> Arr<f64> {
        arr![crate::engine::phys::body::Body::number(self.rec.get(), 17), crate::engine::phys::body::Body::number(self.rec.get(), 18),
            crate::engine::phys::body::Body::number(self.rec.get(), 19)]
    }
    pub fn under(&self, x: f64, y: f64, z: f64) {
        crate::engine::phys::body::Body::number_3(self.rec.get(), 17, x);
        crate::engine::phys::body::Body::number_3(self.rec.get(), 18, y);
        crate::engine::phys::body::Body::number_3(self.rec.get(), 19, z);
    }
}

/// What the world must answer. Boxes are written as x0 y0 z0 x1 y1 z1 in world coordinates.
pub trait Space {
    /// Shows what it holds, see cycles.rs.
    fn seen_(&self, _to: &mut rt::cycles::Trace) {}
    /// Writes solid boxes that touch the given range into out and returns how many.
    fn boxes(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, out: &Arr<f64>) -> i32;
    /// Smooth ground: positive inside.
    fn density(&self, x: f64, y: f64, z: f64) -> f64;
    fn normal(&self, x: f64, y: f64, z: f64) -> Arr<f64>;
    /// 0 none, 1 water, 2 lava, 3 climbable
    fn medium(&self, x: f64, y: f64, z: f64) -> i32;
    fn ready(&self, x: f64, z: f64) -> bool;
    /// Current of the water at a point in m/s: along x, along z, and downwards inside a waterfall.
    fn current(&self, x: f64, y: f64, z: f64, out: &Arr<f64>) { out.set(0, out.put(1, out.put(2, 0.))); }
    /// Is everything solid in this range natural ground that is made of whole blocks? Bodies then walk up and down steps of one block.
    fn terraced(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> bool { return false; }
    /// Does the whole of move at once, for the record of a body. False when Mover has to do it.
    fn move_(&self, body: i64, dt: f64, gravity: f64, terminal: f64) -> bool { return false; }
}

