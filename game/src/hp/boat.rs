#[allow(unused_imports)]
use crate::prelude::*;

/// A small sailing boat: rowed near the shore, fast under sail on the open sea.
#[derive(Default)]
#[repr(C)]
pub struct Boat {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub yaw: Var<f64>,
    pub speed: Var<f64>,
    pub sail: Var<f64>,
    pub lean: Var<f64>,
    pub bob: Var<f64>,
    pub wake: Var<f64>,
}
impl rt::Obj for Boat {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 145, name: "hp.Boat", above: &[] };
}
#[allow(dead_code)]
impl Boat {
    pub fn new(x: f64, z: f64, yaw: f64) -> Ref<Boat> {
        let it = Ref::<Boat>::alloc(); it.construct(x, z, yaw); it
    }
    pub fn construct(&self, x: f64, z: f64, yaw: f64) {
        self.x.set(x);
        self.z.set(z);
        self.yaw.set(yaw);
    }
    /// The hull with bench, mast and rudder. The origin lies on the waterline, the bow points to +z.
    pub fn hull(s: &Ref<Shape>) {
        let n: i32 = 14;
        let p: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 1);
        for i in 0..=n {
            let t: f64 = i as f64 / n as f64;
            let z: f64 = -1.75 + 3.75 * t;
            let mut w: f64 = 0.74 * (PI * min(1., 0.16 + t * 0.84)).sin().powf(0.62);
            let up: f64 = 0.44 + 0.55 * (max(0., t - 0.45) / 0.55).powf(2.2) + 0.16 * (max(0., 0.3 - t) / 0.3).powf(2.);
            let keel: f64 = -0.34 + 0.5 * (max(0., t - 0.7) / 0.3).powf(2.4);
            if i == n { w = 0.03; }
            p.set(i, arr![z, w, up, keel]);
        }
        for i in 0..n {
            for side in (-1..=1).step_by(2) {
                let a: Arr<f64> = p[i].clone();
                let b: Arr<f64> = p[i + 1].clone();
                let wd: Arr<f64> = arr![0., 0.55, 0.90, 1.];
                let ht: Arr<f64> = arr![0., 0.20, 0.58, 1.];
                for k in 0..3 {
                    s.paint(Sculpt::WOOD, if k == 2 { 0x2f7484 } else if i % 2 == 0 { 0x9a6d42 } else { 0x8c6139 });
                    let u: Arr<f64> = Boat::at(&a, side, wd[k], ht[k]);
                    let v: Arr<f64> = Boat::at(&b, side, wd[k], ht[k]);
                    let c: Arr<f64> = Boat::at(&b, side, wd[k + 1], ht[k + 1]);
                    let d: Arr<f64> = Boat::at(&a, side, wd[k + 1], ht[k + 1]);
                    s.face(&u, &v, &c, &d);
                    s.paint(Sculpt::WOOD, 0x7c5633);
                    s.face(&d, &c, &v, &u);
                }
                let u: Arr<f64> = Boat::at(&a, side, 1., 1.);
                let v: Arr<f64> = Boat::at(&b, side, 1., 1.);
                s.paint(Sculpt::WOOD, 0xd8b070).bar(5, &arr![u[0], u[1], u[2], 0.035, v[0], v[1], v[2], 0.035]);
            }
        }
        let st: Arr<f64> = p[0].clone();
        s.paint(Sculpt::WOOD, 0x8c6139);
        let a: Arr<f64> = Boat::at(&st, -1, 1., 1.);
        let b: Arr<f64> = Boat::at(&st, 1, 1., 1.);
        let c: Arr<f64> = Boat::at(&st, 1, 0.55, 0.2);
        let d: Arr<f64> = Boat::at(&st, -1, 0.55, 0.2);
        s.face(&a, &b, &c, &d);
        s.face(&d, &c, &b, &a);
        s.paint(Sculpt::WOOD, 0xa47a4c).box_(0., -0.06, 0.05, 0.52, 0.03, 1.35).paint(Sculpt::WOOD, 0xb98a56).box_(0., 0.24, -0.85, 0.60, 0.03, 0.16).box_(0.,
            0.24, 0.85, 0.52, 0.03, 0.14).paint(Sculpt::WOOD, 0x6e4c2e).bar(8, &arr![0., -0.05, 0.45, 0.055, 0., 3.35, 0.40, 0.030]).paint(Sculpt::WOOD,
            0x8a6240).bar(6, &arr![0., 0.80, 0.40, 0.030, 0., 0.86, -1.45, 0.022]).box_(0., 0.1, -1.86, 0.02, 0.42, 0.12).bar(5, &arr![0., 0.52, -1.86, 0.02,
            0., 0.62, -1.25, 0.016]).paint(Sculpt::METAL, 0xe0b04a).box_(0., 3.38, 0.40, 0.04, 0.04, 0.04);
        s.paint(Sculpt::LEATHER, 0xc8b48a).bar(4, &arr![0., 3.25, 0.40, 0.008, 0., 0.95, 1.9, 0.008]).bar(4, &arr![0., 3.25, 0.40, 0.008, 0.62, 0.46, -0.2,
            0.008]).bar(4, &arr![0., 3.25, 0.40, 0.008, -0.62, 0.46, -0.2, 0.008]);
    }
    pub fn at(p: &Arr<f64>, side: i32, w: f64, h: f64) -> Arr<f64> { arr![side as f64 * p[1] * w, p[3] + (p[2] - p[3]) * h, p[0]] }
    /// The sail: a wide cloth between mast and boom, blown out to one side.
    pub fn sail(s: &Ref<Shape>) {
        let n: i32 = 7;
        let m: i32 = 8;
        let g: Arr<Arr<Arr<f64>>> = grid![Arr<f64>; n + 1, m + 1];
        for i in 0..=n {
            for j in 0..=m {
                let u: f64 = i as f64 / n as f64;
                let v: f64 = j as f64 / m as f64;
                let belly: f64 = 0.42 * (PI * min(1., u * 1.05)).sin() * (PI * (0.12 + 0.84 * v)).sin();
                let len: f64 = 1.78 * (1. - v.powf(1.25)) + 0.10;
                g[i].clone().set(j, arr![belly, 0.92 + 2.30 * v, 0.36 - len * u]);
            }
        }
        for i in 0..n {
            for j in 0..m {
                let u: f64 = (i as f64 + 0.5) / n as f64;
                let v: f64 = (j as f64 + 0.5) / m as f64;
                let r: f64 = hypot((u - 0.42) * 1.5, (v - 0.30) * 2.);
                let c: i32 = if r < 0.24 { 0xf2c14e } else if r < 0.33 { 0x2f7484 } else if j % 4 == 3 { 0xd8ccb0 } else { 0xf4ead2 };
                s.paint(Sculpt::CLOTH, c);
                let a: Arr<f64> = g[i][j].clone();
                let b: Arr<f64> = g[i + 1][j].clone();
                let d: Arr<f64> = g[i + 1][j + 1].clone();
                let e: Arr<f64> = g[i][j + 1].clone();
                s.face(&a, &b, &d, &e);
                s.face(&e, &d, &b, &a);
            }
        }
    }
    /// Height of the water at a place, or 0 when there is none that carries a boat.
    pub fn water(g: &Ref<Game>, x: f64, z: f64) -> f64 {
        let X: i32 = x.floor() as i32;
        let Z: i32 = z.floor() as i32;
        let l: f64 = g.world.peek().level(X, Z) as f64;
        if l > 0. && g.world.peek().id(X, (l - 0.3).floor() as i32, Z) == Blocks::WATER { l } else { 0. }
    }
    pub fn update(&self, g: &Ref<Game>, dt: f64, turn: f64, thrust: f64, full: bool, manned: bool) {
        let mut lv: f64 = Boat::water(g, self.x.get(), self.z.get());
        let fx: f64 = self.yaw.get().sin();
        let fz: f64 = self.yaw.get().cos();
        if lv <= 0. {
            self.speed.mul((-dt * 6.).exp());
            lv = g.world.peek().floor(self.x.get(), self.y.get() + 1.2, self.z.get()) + 0.30;
        }
        self.sail.add(((if manned && full && thrust > 0. { 1 } else { 0 }) as f64 - self.sail.get()) * min(1., dt * 1.6));
        let want: f64 = if thrust > 0. {
            (4.6 + self.sail.get() * 11.5) * (if manned { 1. + g.player.peek().perks.of(perk::Bonus::BOAT_SPEED) } else { 1. })
        } else if thrust < 0. { -2.4 } else { 0. };
        self.speed.add((want - self.speed.get()) * min(1., dt * (if thrust == 0. { 0.55 } else if self.speed.get() < want { 0.75 } else { 1.3 })));
        self.yaw.set(Actor::wrap(self.yaw.get() + turn * dt * (1.35 - 0.6 * self.sail.get()) * min(1., 0.3 + self.speed.get().abs() / 3.)));
        self.lean.add((turn * min(1., self.speed.get() / 9.) * 0.20 + self.sail.get() * 0.07 - self.lean.get()) * min(1., dt * 2.5));
        let nx: f64 = self.x.get() + fx * self.speed.get() * dt;
        let nz: f64 = self.z.get() + fz * self.speed.get() * dt;
        let dir: f64 = (if self.speed.get() < 0. { -1 } else { 1 }) as f64;
        let ahead: f64 = Boat::water(g, nx + fx * 1.7 * dir, nz + fz * 1.7 * dir);
        let hit: bool = ahead <= 0. || (ahead - lv).abs() > 0.7 || g.world.peek().solid_at(nx + fx * 1.8 * dir, lv + 0.35, nz + fz * 1.8 * dir);
        if hit {
            if self.speed.get().abs() > 5. { g.sound.at(&s!("break"), self.x.get(), self.y.get(), self.z.get(), 0.6, 0.6); }
            self.speed.set(-self.speed.get() * 0.12);
        } else {
            self.x.set(nx);
            self.z.set(nz);
        }
        self.bob.add(dt);
        let wave: f64 = 0.05 * (self.bob.get() * 1.7).sin() + 0.03 * (self.bob.get() * 2.9 + 1.).sin();
        self.y.add((lv + wave - self.y.get()) * min(1., dt * 6.));
        self.wake.sub(dt * self.speed.get().abs());
        if self.wake.get() < 0. && self.speed.get().abs() > 1.5 {
            self.wake.set(0.55);
            for s in (-1_i32..=1).step_by(2) {
                g.fx.add(g.fx.or(&s!("Foam"), Fx::PUFF), self.x.get() + fx * 1.4 + fz * s as f64 * 0.4, lv + 0.06, self.z.get()
                    + fz * 1.4 - fx * s as f64 * 0.4, fz * s as f64 * 1.1 + fx * self.speed.get() * 0.3, 0.5, -fx * s as f64 * 1.1
                    + fz * self.speed.get() * 0.3, 0.16 + self.speed.get().abs() * 0.016, 0.9, 0xb0f0faff_u32 as i32, 0., 2., 0.8);
            }
        }
    }
    pub fn pitch(&self) -> f64 { 0.03 * (self.bob.get() * 1.3 + 0.7).sin() - min(0.06, self.speed.get() * 0.004) }
}

