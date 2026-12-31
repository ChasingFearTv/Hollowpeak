#[allow(unused_imports)]
use crate::prelude::*;

/// Connects the block world to the engine's movement, ragdolls and rays.
#[derive(Default)]
#[repr(C)]
pub struct Space { pub w: Fin<Ref<World>>, }
impl rt::Obj for Space {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 381, name: "hp.Space", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.w, to); }
}
impl mover::Space for Ref<Space> {
    fn seen_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(self, to) }
    fn boxes(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, out: &Arr<f64>) -> i32 { (**self).boxes(x0, y0, z0, x1, y1, z1, out) }
    fn density(&self, x: f64, y: f64, z: f64) -> f64 { (**self).density(x, y, z) }
    fn normal(&self, x: f64, y: f64, z: f64) -> Arr<f64> { (**self).normal(x, y, z) }
    fn medium(&self, x: f64, y: f64, z: f64) -> i32 { (**self).medium(x, y, z) }
    fn ready(&self, x: f64, z: f64) -> bool { (**self).ready(x, z) }
    fn current(&self, x: f64, y: f64, z: f64, out: &Arr<f64>) { (**self).current(x, y, z, out) }
    fn terraced(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> bool { (**self).terraced(x0, y0, z0, x1, y1, z1) }
    fn move_(&self, body: i64, dt: f64, gravity: f64, terminal: f64) -> bool { (**self).move_(body, dt, gravity, terminal) }
}
impl ragdoll::Ground for Ref<Space> {
    fn seen_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(self, to) }
    fn push(&self, x: f64, y: f64, z: f64, r: f64, n: &Arr<f64>) -> f64 { (**self).push(x, y, z, r, n) }
    fn water(&self, x: f64, y: f64, z: f64) -> bool { (**self).water(x, y, z) }
    fn limp(&self, joints: &Arr<f64>, rods: &Arr<f64>, steps: i32, out: &Arr<f64>) -> bool { (**self).limp(joints, rods, steps, out) }
}
/// What all of `Space` share.
#[derive(Default)]
pub struct SpaceStatics {
    pub PLANT: Fin<Arr<Arr<f32>>>,
    pub FULL: Fin<Arr<Arr<f32>>>,
    pub FIX: Fin<Arr<Arr<f32>>>,
}
static SPACE_STATICS: rt::shared::Statics<SpaceStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Space {
    #[inline]
    pub fn st() -> &'static SpaceStatics { SPACE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SpaceStatics) {
        Fin::init(&st.PLANT, arr![arr![0.2, 0., 0.2, 0.8, 0.8, 0.8]]);
        Fin::init(&st.FULL, arr![arr![0., 0., 0., 1., 1., 1.]]);
        Fin::init(&st.FIX, arr![arr![0.3, 0., 0.3, 0.7, 0.8, 0.7]]);
    }
    pub fn new(w: &Ref<World>) -> Ref<Space> {
        let it = Ref::<Space>::alloc(); it.construct(w); it
    }
    pub fn construct(&self, w: &Ref<World>) { Fin::init(&self.w, w.clone()); }
    pub fn boxes(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, o: &Arr<f64>) -> i32 {
        let mut n: i32 = 0;
        {
            let mut z: i32 = z0.floor() as i32;
            while z <= z1.floor() as i32 {
                {
                    let mut x: i32 = x0.floor() as i32;
                    while x <= x1.floor() as i32 {
                        {
                            let mut y: i32 = y0.floor() as i32 - 1;
                            while y <= y1.floor() as i32 {
                                for b in Blocks::boxes(self.w.get(x, y, z)).iter() {
                                    if n * 6 + 6 > o.len() { return n; }
                                    let i: i32 = rt::num::inc(&mut n) * 6;
                                    o.set(i, (x as f32 + b[0]) as f64);
                                    o.set(i + 1, (y as f32 + b[1]) as f64);
                                    o.set(i + 2, (z as f32 + b[2]) as f64);
                                    o.set(i + 3, (x as f32 + b[3]) as f64);
                                    o.set(i + 4, (y as f32 + b[4]) as f64);
                                    o.set(i + 5, (z as f32 + b[5]) as f64);
                                }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
        n
    }
    pub fn density(&self, x: f64, y: f64, z: f64) -> f64 { self.w.density(x, y, z) }
    pub fn normal(&self, x: f64, y: f64, z: f64) -> Arr<f64> { self.w.normal(x, y, z) }
    pub fn ready(&self, x: f64, z: f64) -> bool { self.w.ready(x, z) }
    pub fn medium(&self, x: f64, y: f64, z: f64) -> i32 {
        let v: i32 = self.w.get(x.floor() as i32, y.floor() as i32, z.floor() as i32);
        let id: i32 = v & 255;
        if id == Blocks::WATER {
            if self.w.get(x.floor() as i32, y.floor() as i32 + 1, z.floor() as i32) & 255 != Blocks::WATER {
                let s: f32 = self.w.level(x.floor() as i32, z.floor() as i32);
                if if s > 0. && (s as f64).ceil() as i32 - 1 == y.floor() as i32 { y > s as f64 } else { y - y.floor() > 0.88 } { return 0; }
            }
            return 1;
        }
        if id == Blocks::LAVA { 2 } else if id == Blocks::LADDER { 3 } else { 0 }
    }
    pub fn current(&self, x: f64, y: f64, z: f64, out: &Arr<f64>) { self.w.current(x.floor() as i32, z.floor() as i32, y, out); }
    /// Natural ground, made of blocks, and nothing else (see Mover.Space).
    pub fn terraced(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> bool {
        if !Blocks::st().CUBIC.get() { return false; }
        {
            let mut z: i32 = z0.floor() as i32;
            while z <= z1.floor() as i32 {
                {
                    let mut x: i32 = x0.floor() as i32;
                    while x <= x1.floor() as i32 {
                        {
                            let mut y: i32 = y0.floor() as i32;
                            while y <= y1.floor() as i32 {
                                let v: i32 = self.w.get(x, y, z);
                                if !Blocks::smooth(v) && Blocks::boxes(v).len() > 0 { return false; }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
        true
    }
    // body.rs does the same as this class: change both
    pub fn move_(&self, m: i64, dt: f64, gravity: f64, terminal: f64) -> bool { !self.w.S.is_null() && self.w.S.move_(m, dt, gravity, terminal) }
    pub fn limp(&self, joints: &Arr<f64>, rods: &Arr<f64>, steps: i32, out: &Arr<f64>) -> bool { !self.w.S.is_null() && self.w.S.limp(joints, rods, steps,
        out) }
    pub fn water(&self, x: f64, y: f64, z: f64) -> bool { self.medium(x, y, z) == 1 }
    pub fn push(&self, x: f64, y: f64, z: f64, r: f64, n: &Arr<f64>) -> f64 {
        let mut best: f64 = 0.;
        let d: f64 = if Blocks::st().CUBIC.get() { -99. } else { self.w.density(x, y, z) };
        if d > -40. {
            let g: Arr<f64> = self.w.normal(x, y, z);
            if d > 0. {
                let mut t: f64 = 0.;
                while t < 0.8 && self.w.density(x + g[0] * t, y + g[1] * t, z + g[2] * t) > 0. { t += 0.08; }
                best = t + r;
            } else if self.w.density(x - g[0] * r, y - g[1] * r, z - g[2] * r) > 0. {
                let mut lo: f64 = 0.;
                let mut hi: f64 = r;
                for i in 0..4 {
                    let m: f64 = (lo + hi) / 2.;
                    if self.w.density(x - g[0] * m, y - g[1] * m, z - g[2] * m) > 0. { hi = m; } else { lo = m; }
                }
                best = r - hi;
            }
            if best > 0. {
                n.set(0, g[0]);
                n.set(1, g[1]);
                n.set(2, g[2]);
            }
        }
        {
            let mut bz: i32 = (z - r).floor() as i32;
            while bz <= (z + r).floor() as i32 {
                {
                    let mut bx: i32 = (x - r).floor() as i32;
                    while bx <= (x + r).floor() as i32 {
                        {
                            let mut by: i32 = (y - r).floor() as i32;
                            while by <= (y + r).floor() as i32 {
                                for b in Blocks::boxes(self.w.get(bx, by, bz)).iter() {
                                    let x0: f64 = (bx as f32 + b[0]) as f64;
                                    let y0: f64 = (by as f32 + b[1]) as f64;
                                    let z0: f64 = (bz as f32 + b[2]) as f64;
                                    let x1: f64 = (bx as f32 + b[3]) as f64;
                                    let y1: f64 = (by as f32 + b[4]) as f64;
                                    let z1: f64 = (bz as f32 + b[5]) as f64;
                                    let cx: f64 = rt::names::max(x0, min(x, x1));
                                    let cy: f64 = rt::names::max(y0, min(y, y1));
                                    let cz: f64 = rt::names::max(z0, min(z, z1));
                                    let dx: f64 = x - cx;
                                    let dy: f64 = y - cy;
                                    let dz: f64 = z - cz;
                                    let q: f64 = dx * dx + dy * dy + dz * dz;
                                    if q > r * r { continue; }
                                    if q > 1e-9 {
                                        let l: f64 = q.sqrt();
                                        if r - l > best {
                                            best = r - l;
                                            n.set(0, dx / l);
                                            n.set(1, dy / l);
                                            n.set(2, dz / l);
                                        }
                                    } else {
                                        let e: Arr<f64> = arr![x - x0, x1 - x, y - y0, y1 - y, z - z0, z1 - z];
                                        let mut k: i32 = 3;
                                        for i in 0..6 {
                                            if e[i] < e[k] - (if k == 3 { 0.15 } else { 0. }) && !self.solid_next(bx, by, bz, i) { k = i; }
                                        }
                                        if e[k] + r > best {
                                            best = e[k] + r;
                                            n.set(0, (if k == 0 { -1 } else if k == 1 { 1 } else { 0 }) as f64);
                                            n.set(1, (if k == 2 { -1 } else if k == 3 { 1 } else { 0 }) as f64);
                                            n.set(2, (if k == 4 { -1 } else if k == 5 { 1 } else { 0 }) as f64);
                                        }
                                    }
                                }
                                by += 1;
                            }
                        }
                        bx += 1;
                    }
                }
                bz += 1;
            }
        }
        best
    }
    pub fn solid_next(&self, x: i32, y: i32, z: i32, side: i32) -> bool {
        Blocks::full_opaque(self.w.get(x + (if side == 0 { -1 } else if side == 1 { 1 } else { 0 }), y
            + (if side == 2 { -1 } else if side == 3 { 1 } else { 0 }), z + (if side == 4 { -1 } else if side == 5 { 1 } else { 0 })))
    }
    pub fn ray(&self, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, max: f64, plants: bool) -> Ref<Ray> {
        if self.w.S.is_null() { return self.look(ox, oy, oz, dx, dy, dz, max, plants); }
        let o: Arr<f64> = Arr::<f64>::new(12);
        let k: i32 = self.w.S.ray(ox, oy, oz, dx, dy, dz, max, plants, &o);
        if k < 0 { return self.look(ox, oy, oz, dx, dy, dz, max, plants); }
        if k == 0 { return Ref::NULL; }
        let r: Ref<Ray> = Ray::new();
        r.x.set(o[0] as i32);
        r.y.set(o[1] as i32);
        r.z.set(o[2] as i32);
        r.v.set(o[3] as i32);
        r.nx.set(o[4] as i32);
        r.ny.set(o[5] as i32);
        r.nz.set(o[6] as i32);
        r.smooth.set(o[7] != 0.);
        r.t.set(o[8]);
        r.n.set(arr![o[9], o[10], o[11]]);
        r.px.set(ox + dx * r.t.get());
        r.py.set(oy + dy * r.t.get());
        r.pz.set(oz + dz * r.t.get());
        r
    }
    /// The same without Rust.
    pub fn look(&self, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, max: f64, plants: bool) -> Ref<Ray> {
        let mut r: Ref<Ray> = Ref::NULL;
        let mut x: i32 = ox.floor() as i32;
        let mut y: i32 = oy.floor() as i32;
        let mut z: i32 = oz.floor() as i32;
        let sx: i32 = if dx > 0. { 1 } else { -1 };
        let sy: i32 = if dy > 0. { 1 } else { -1 };
        let sz: i32 = if dz > 0. { 1 } else { -1 };
        let ix: f64 = (1. / dx).abs();
        let iy: f64 = (1. / dy).abs();
        let iz: f64 = (1. / dz).abs();
        let mut tx: f64 = (if dx > 0. { (x + 1) as f64 - ox } else { ox - x as f64 }) * ix;
        let mut ty: f64 = (if dy > 0. { (y + 1) as f64 - oy } else { oy - y as f64 }) * iy;
        let mut tz: f64 = (if dz > 0. { (z + 1) as f64 - oz } else { oz - z as f64 }) * iz;
        let mut t: f64 = 0.;
        while t < max {
            let v: i32 = self.w.get(x, y, z);
            let id: i32 = v & 255;
            if id != 0 && y < Blocks::H && y >= 0 {
                let mut bs: Arr<Arr<f32>> = Blocks::boxes(v);
                let k: i32 = Blocks::st().KIND[id] as i32;
                if bs.len() == 0 && plants && (k == Blocks::K_PLANT as i32 || id == Blocks::TORCH || id == Blocks::LANTERN || id == Blocks::LADDER
                    || Props::is(id)) {
                    bs = if k == Blocks::K_PLANT as i32 { self.plant(x, z, id) } else if id == Blocks::LADDER { Space::st().FULL.clone() } else { Space::st().FIX.clone() };
                }
                if k == Blocks::K_LEAF as i32 && plants { bs = Space::st().FULL.clone(); }
                for b in bs.iter() {
                    let mut a: f64 = 0.;
                    let mut e: f64 = max;
                    let mut ax: i32 = 1;
                    let mut sg: i32 = 1;
                    let o: Arr<f64> = arr![ox - x as f64, oy - y as f64, oz - z as f64];
                    let d: Arr<f64> = arr![dx, dy, dz];
                    let mut ok: bool = true;
                    {
                        let mut i: i32 = 0;
                        while i < 3 && ok {
                            'c1: {
                                if d[i].abs() < 1e-9 {
                                    if o[i] < b[i] as f64 || o[i] > b[i + 3] as f64 { ok = false; }
                                    break 'c1;
                                }
                                let mut p: f64 = (b[i] as f64 - o[i]) / d[i];
                                let mut q: f64 = (b[i + 3] as f64 - o[i]) / d[i];
                                let mut s: i32 = -1;
                                if p > q {
                                    let c: f64 = p;
                                    p = q;
                                    q = c;
                                    s = 1;
                                }
                                if p > a {
                                    a = p;
                                    ax = i;
                                    sg = s;
                                }
                                if q < e { e = q; }
                                if a > e { ok = false; }
                            }
                            i += 1;
                        }
                    }
                    if ok && a <= max && (r.is_null() || a < r.t.get()) {
                        r = Ray::new();
                        r.t.set(a);
                        r.x.set(x);
                        r.y.set(y);
                        r.z.set(z);
                        r.v.set(v);
                        r.nx.set(if ax == 0 { sg } else { 0 });
                        r.ny.set(if ax == 1 { sg } else { 0 });
                        r.nz.set(if ax == 2 { sg } else { 0 });
                    }
                }
                if !r.is_null() { break; }
            }
            if tx < ty && tx < tz {
                t = tx;
                tx += ix;
                x += sx;
            } else if ty < tz {
                t = ty;
                ty += iy;
                y += sy;
            } else {
                t = tz;
                tz += iz;
                z += sz;
            }
        }
        let lim: f64 = if r.is_null() { max } else { r.t.get() };
        let mut st: f64 = if max > 20. { 0.35 } else { 0.12 };
        let mut p: f64 = 0.;
        if !Blocks::st().CUBIC.get() {
            {
                let mut q: f64 = 0.;
                while q < lim {
                    if self.w.density(ox + dx * q, oy + dy * q, oz + dz * q) > 0. {
                        let mut a: f64 = p;
                        let mut b: f64 = q;
                        for i in 0..7 {
                            let m: f64 = (a + b) / 2.;
                            if self.w.density(ox + dx * m, oy + dy * m, oz + dz * m) > 0. { b = m; } else { a = m; }
                        }
                        let s: Ref<Ray> = Ray::new();
                        s.smooth.set(true);
                        s.t.set(b);
                        let hx: f64 = ox + dx * b;
                        let hy: f64 = oy + dy * b;
                        let hz: f64 = oz + dz * b;
                        s.n.set(self.w.normal(hx, hy, hz));
                        self.find(&s, hx, hy, hz);
                        let ax: f64 = s.n.peek()[0].abs();
                        let ay: f64 = s.n.peek()[1].abs();
                        let az: f64 = s.n.peek()[2].abs();
                        if ay >= ax * 0.8 && ay >= az * 0.8 { s.ny.set(if s.n.peek()[1] > 0. { 1 } else { -1 }); } else if ax > az { s.nx.set(if s.n.peek()[0] > 0. { 1 } else { -1 }); } else { s.nz.set(if s.n.peek()[2] > 0. { 1 } else { -1 }); }
                        r = s.clone();
                        break;
                    }
                    p = q;
                    if q > 12. { st = 0.5; }
                    q += st;
                }
            }
        }
        if !r.is_null() {
            r.px.set(ox + dx * r.t.get());
            r.py.set(oy + dy * r.t.get());
            r.pz.set(oz + dz * r.t.get());
            if r.n.peek().is_null() { r.n.set(arr![r.nx.get() as f64, r.ny.get() as f64, r.nz.get() as f64]); }
        }
        r
    }
    pub fn find(&self, s: &Ref<Ray>, hx: f64, hy: f64, hz: f64) {
        let mut bd: f64 = 9.;
        for c in -1..=1 {
            for b in -1..=1 {
                for a in -1..=1 {
                    let x: i32 = hx.floor() as i32 + a;
                    let y: i32 = hy.floor() as i32 + b;
                    let z: i32 = hz.floor() as i32 + c;
                    let v: i32 = self.w.get(x, y, z);
                    if !Blocks::smooth(v) { continue; }
                    let dx: f64 = x as f64 + 0.5 - hx + s.n.peek()[0] * 0.35;
                    let dy: f64 = y as f64 + 0.5 - hy + s.n.peek()[1] * 0.35;
                    let dz: f64 = z as f64 + 0.5 - hz + s.n.peek()[2] * 0.35;
                    let d: f64 = dx * dx + dy * dy + dz * dz;
                    if d < bd {
                        bd = d;
                        s.x.set(x);
                        s.y.set(y);
                        s.z.set(z);
                        s.v.set(v);
                    }
                }
            }
        }
    }
    /// Where a plant really stands in its cell (see Mesher), so the crosshair has to touch it.
    pub fn plant(&self, x: i32, z: i32, id: i32) -> Arr<Arr<f32>> {
        if id == Blocks::TALLGRASS || id == Blocks::BERRY || id >= Props::WHEAT && id <= Props::CROPS { return Space::st().PLANT.clone(); }
        let a: f32 = (0.5 + (self.w.main.N.hash(x, z, 77) - 0.5) * 0.4) as f32;
        let b: f32 = (0.5 + (self.w.main.N.hash(x, z, 78) - 0.5) * 0.4) as f32;
        let r: f32 = 0.24;
        arr![arr![a - r, 0., b - r, a + r, 0.8, b + r]]
    }
}

/// What a ray meets first: voxel, face normal, distance. smooth means natural ground.
#[derive(Default)]
#[repr(C)]
pub struct Ray {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub v: Var<i32>,
    pub nx: Var<i32>,
    pub ny: Var<i32>,
    pub nz: Var<i32>,
    pub t: Var<f64>,
    pub px: Var<f64>,
    pub py: Var<f64>,
    pub pz: Var<f64>,
    pub smooth: Var<bool>,
    pub n: Var<Arr<f64>>,
}
impl rt::Obj for Ray {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 382, name: "hp.Space$Ray", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.n, to); }
}
#[allow(dead_code)]
impl Ray {
    pub fn new() -> Ref<Ray> {
        let it = Ref::<Ray>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

