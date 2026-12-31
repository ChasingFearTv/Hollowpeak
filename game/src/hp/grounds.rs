#[allow(unused_imports)]
use crate::prelude::*;

/// Paints one close-up texture per natural material. Colours are factors around 1 that multiply the material's own colour,
/// so one turf works for green meadows and golden steppe alike. Alpha holds height for relief. All tiles repeat without seams.
#[derive(Default)]
#[repr(C)]
pub struct Grounds {
    pub r: Fin<Arr<f32>>,
    pub g: Fin<Arr<f32>>,
    pub b: Fin<Arr<f32>>,
    pub h: Fin<Arr<f32>>,
    pub rnd: Fin<Random>,
}
impl rt::Obj for Grounds {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 248, name: "hp.Grounds", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.h, to);
        rt::cycles::see(&self.rnd, to);
    }
}
#[allow(dead_code)]
impl Grounds {
    pub const TURF: i32 = 0;
    pub const SOIL: i32 = 1;
    pub const SAND: i32 = 2;
    pub const SNOW: i32 = 3;
    pub const STONE: i32 = 4;
    pub const SLATE: i32 = 5;
    pub const REDROCK: i32 = 6;
    pub const CLAY: i32 = 7;
    pub const MOSS: i32 = 8;
    pub const ICE: i32 = 9;
    pub const SKYSTONE: i32 = 10;
    pub const GRAVEL: i32 = 11;
    pub const WOOD: i32 = 12;
    pub const LITTER: i32 = 13;
    pub const COMBS: i32 = 14;
    pub const COINS: i32 = 15;
    pub const COUNT: i32 = 16;
    pub const N: i32 = 512;
    pub fn new(seed: i32) -> Ref<Grounds> {
        let it = Ref::<Grounds>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i32) {
        Fin::init(&self.r, Arr::<f32>::new(Grounds::N * Grounds::N));
        Fin::init(&self.g, Arr::<f32>::new(Grounds::N * Grounds::N));
        Fin::init(&self.b, Arr::<f32>::new(Grounds::N * Grounds::N));
        Fin::init(&self.h, Arr::<f32>::new(Grounds::N * Grounds::N));
        Fin::init(&self.rnd, Random::new(seed as i64 * 7919 + 5));
    }
    pub fn n(u: f32, v: f32, f: i32, s: i32) -> f32 { 0.5 + Paint::fbm2(u, v, f, f, 4, s) * 1.15 }
    pub fn n_5(u: f32, v: f32, fx: i32, fy: i32, s: i32) -> f32 { 0.5 + Paint::fbm2(u, v, fx, fy, 3, s) * 1.15 }
    pub fn ss(a: f32, b: f32, x: f32) -> f32 { Noise::ss(a as f64, b as f64, x as f64) as f32 }
    pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
    pub fn fill(&self, p: &Fun<dyn Fn(f32, f32, &Arr<f32>)>) {
        let o: Arr<f32> = Arr::<f32>::new(4);
        for y in 0..Grounds::N {
            for x in 0..Grounds::N {
                o.set(3, 0.5);
                (p)((x as f32 + 0.5) / Grounds::N as f32, (y as f32 + 0.5) / Grounds::N as f32, &o);
                let i: i32 = x + y * Grounds::N;
                self.r.set(i, o[0]);
                self.g.set(i, o[1]);
                self.b.set(i, o[2]);
                self.h.set(i, o[3]);
            }
        }
    }
    pub fn set(o: &Arr<f32>, m: f32, cr: f64, cg: f64, cb: f64) {
        o.set(0, (m as f64 * cr) as f32);
        o.set(1, (m as f64 * cg) as f32);
        o.set(2, (m as f64 * cb) as f32);
    }
    pub fn tint(o: &Arr<f32>, cr: f64, cg: f64, cb: f64, t: f32) {
        o.set(0, Grounds::mix(o[0], cr as f32, t));
        o.set(1, Grounds::mix(o[1], cg as f32, t));
        o.set(2, Grounds::mix(o[2], cb as f32, t));
    }
    /// Nearest cell on a wrapping grid: distance to it, distance to the second, offset, and two random numbers of the cell.
    pub fn cell(x: f32, y: f32, p: i32, s: i32) -> Arr<f32> {
        let ix: i32 = (x as f64).floor() as i32;
        let iy: i32 = (y as f64).floor() as i32;
        let mut f1: f32 = 9.;
        let mut f2: f32 = 9.;
        let mut ox: f32 = 0.;
        let mut oy: f32 = 0.;
        let mut h1: f32 = 0.;
        let mut h2: f32 = 0.;
        for j in -1..=1 {
            for i in -1..=1 {
                let qx: i32 = floor_mod(ix + i, p);
                let qy: i32 = floor_mod(iy + j, p);
                let dx: f32 = (ix + i) as f32 + Paint::h(qx, qy, 0, s) - x;
                let dy: f32 = (iy + j) as f32 + Paint::h(qx, qy, 0, s + 1) - y;
                let d: f32 = ((dx * dx + dy * dy) as f64).sqrt() as f32;
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                    ox = dx;
                    oy = dy;
                    h1 = Paint::h(qx, qy, 3, s);
                    h2 = Paint::h(qx, qy, 5, s);
                } else if d < f2 { f2 = d; }
            }
        }
        arr![f1, f2, ox, oy, h1, h2]
    }
    pub fn over(&self, x: i32, y: i32, a: f32, cr: f64, cg: f64, cb: f64, hh: f64) {
        let i: i32 = (x & Grounds::N - 1) + (y & Grounds::N - 1) * Grounds::N;
        self.r.set(i, Grounds::mix(self.r[i], cr as f32, a));
        self.g.set(i, Grounds::mix(self.g[i], cg as f32, a));
        self.b.set(i, Grounds::mix(self.b[i], cb as f32, a));
        self.h.set(i, Grounds::mix(self.h[i], hh as f32, a));
    }
    /// A tapered blade or leaf: one half catches the light, the other stays darker. Sizes are shares of the tile.
    pub fn leaf(&self, x: f64, y: f64, len: f64, w: f64, ang: f64, cr: f64, cg: f64, cb: f64, hh: f64, fold: f64) {
        let c: f64 = ang.cos();
        let s: f64 = ang.sin();
        let L: f64 = len * Grounds::N as f64;
        let W: f64 = w * Grounds::N as f64;
        let R: i32 = (L + W) as i32 + 2;
        let px: i32 = (x * Grounds::N as f64) as i32;
        let py: i32 = (y * Grounds::N as f64) as i32;
        for j in -R..=R {
            for i in -R..=R {
                let a: f64 = (i as f64 * c + j as f64 * s) / L;
                let q: f64 = -i as f64 * s + j as f64 * c;
                if a < 0. || a > 1. { continue; }
                let half: f64 = W * (PI * a.powf(0.62)).sin();
                let cov: f64 = min(1., half - q.abs() + 0.5);
                if cov <= 0. { continue; }
                let m: f64 = 1. + fold * signum(q) * min(1., q.abs()) - 0.22 * (1. - a);
                self.over(px + i, py + j, cov as f32, cr * m, cg * m, cb * m, hh * (0.75 + 0.25 * a));
            }
        }
    }
    /// A round pebble, crumb or cushion lit from the upper left.
    pub fn blob(&self, x: f64, y: f64, rad: f64, sq: f64, ang: f64, cr: f64, cg: f64, cb: f64, h0: f64, h1: f64) {
        let R: f64 = rad * Grounds::N as f64;
        let c: f64 = ang.cos();
        let s: f64 = ang.sin();
        let k: i32 = R as i32 + 2;
        let px: i32 = (x * Grounds::N as f64) as i32;
        let py: i32 = (y * Grounds::N as f64) as i32;
        for j in -k..=k {
            for i in -k..=k {
                let p: f64 = (i as f64 * c + j as f64 * s) / R;
                let q: f64 = (-i as f64 * s + j as f64 * c) / (R * sq);
                let d: f64 = (p * p + q * q).sqrt();
                let cov: f64 = min(1., (1. - d) * R * 0.7);
                if cov <= 0. { continue; }
                let dome: f64 = max(0., 1. - d * d).sqrt();
                let m: f64 = 0.78 + 0.30 * dome - 0.20 * (i + j) as f64 / R * 0.7;
                self.over(px + i, py + j, cov as f32, cr * m, cg * m, cb * m, h0 + (h1 - h0) * dome);
            }
        }
    }
    pub fn u(&self) -> f64 { self.rnd.next_double() }
    pub fn u_2(&self, a: f64, b: f64) -> f64 { a + (b - a) * self.rnd.next_double() }
    pub fn paint(&self, l: i32) {
        match l {
            Grounds::TURF => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 4, 11);
                    let c: f32 = Grounds::n(u, v, 24, 13);
                    Grounds::set(o, 0.58 + 0.22 * a + 0.10 * (c - 0.5), 1.02, 0.96, 0.92);
                    o.set(3, 0.1);
                }));
                let k: i32 = 6500;
                for i in 0..k {
                    let t: f64 = i as f64 / k as f64;
                    let x: f64 = self.u();
                    let y: f64 = self.u();
                    let p: f64 = Grounds::n(x as f32, y as f32, 3, 17) as f64;
                    let m: f64 = 0.72 + 0.42 * t + self.u_2(-0.10, 0.10);
                    let yel: f64 = self.u();
                    self.leaf(x, y, self.u_2(0.030, 0.066), self.u_2(0.0024, 0.0046), self.u() * 6.283, m * (if yel > 0.7 { 1.10 } else { 0.92 + 0.14 * p }),
                        m, m * (if yel > 0.7 { 0.74 } else { 0.96 - 0.10 * p }), 0.2 + 0.75 * t, 0.10);
                }
                for i in 0..260 {
                    let x: f64 = self.u();
                    let y: f64 = self.u();
                    if (Grounds::n(x as f32, y as f32, 3, 23) as f64) < 0.60 { continue; }
                    let a: f64 = self.u() * 6.283;
                    let s: f64 = self.u_2(0.0050, 0.0085);
                    let m: f64 = self.u_2(0.95, 1.25);
                    for q in 0..3 {
                        self.blob(x + (a + q as f64 * 2.094).cos() * s, y + (a + q as f64 * 2.094).sin() * s, s, 0.95, 0., m * 0.82, m * 1.08, m * 0.92, 0.7,
                            1.);
                    }
                }
            }
            Grounds::SOIL => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 4, 31);
                    let c: f32 = Grounds::n(u, v, 14, 33);
                    let d: f32 = Grounds::n(u, v, 44, 37);
                    let m: f32 = 0.62 + 0.34 * a + 0.26 * (c - 0.5) + 0.20 * (d - 0.5);
                    Grounds::set(o, m, 1.02, 1., 0.98);
                    o.set(3, 0.15 + 0.35 * c + 0.1 * d);
                }));
                for i in 0..1500 {
                    let m: f64 = self.u_2(0.62, 1.12);
                    self.blob(self.u(), self.u(), self.u_2(0.003, 0.013), self.u_2(0.6, 1.), self.u() * 6., m * 1.03, m, m * 0.95, 0.3, 0.75);
                }
                for i in 0..80 {
                    let m: f64 = self.u_2(0.85, 1.15);
                    self.blob(self.u(), self.u(), self.u_2(0.007, 0.019), self.u_2(0.6, 0.95), self.u() * 6., m, m * 1.04, m * 1.12, 0.4, 1.);
                }
                for i in 0..46 {
                    let mut x: f64 = self.u();
                    let mut y: f64 = self.u();
                    let mut a: f64 = self.u() * 6.283;
                    let m: f64 = self.u_2(1.05, 1.35);
                    for q in 0..6 {
                        self.leaf(x, y, 0.03, 0.0016, a, m, m * 0.98, m * 0.92, 0.7, 0.);
                        x += a.cos() * 0.022;
                        y += a.sin() * 0.022;
                        a += self.u_2(-0.6, 0.6);
                    }
                }
            }
            Grounds::SAND => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Grounds::n(u, v, 3, 41);
                    let w2: f32 = Grounds::n(u, v, 8, 43);
                    let mut rp: f32 = 0.5 + 0.5 * (((v * 11. + w * 2.6 + w2 * 0.7) * 6.2832) as f64).sin() as f32;
                    rp = (rp as f64).powf(0.75) as f32;
                    let fade: f32 = Grounds::ss(0.30, 0.62, Grounds::n(u, v, 2, 47));
                    let gr: f32 = Paint::h((u * Grounds::N as f32) as i32, (v * Grounds::N as f32) as i32, 1, 49);
                    let m: f32 = 0.93 + 0.11 * (rp - 0.5) * fade + 0.07 * (w2 - 0.5) + 0.10 * (gr - 0.5);
                    Grounds::set(o, m, 1., 0.985 + 0.02 * rp as f64, 0.95 + 0.06 * rp as f64);
                    o.set(3, 0.25 + 0.6 * rp * fade + 0.08 * gr);
                }));
                for i in 0..130 {
                    let m: f64 = self.u_2(0.72, 1.12);
                    self.blob(self.u(), self.u(), self.u_2(0.0018, 0.0055), self.u_2(0.6, 1.), self.u() * 6., m, m * 1.02, m * 1.12, 0.5, 0.9);
                }
            }
            Grounds::SNOW => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 3, 51);
                    let c: f32 = Grounds::n(u, v, 9, 53);
                    let gr: f32 = Paint::h((u * Grounds::N as f32) as i32, (v * Grounds::N as f32) as i32, 1, 57);
                    let hh: f32 = 0.55 * a + 0.45 * c;
                    let m: f32 = 0.955 + 0.07 * (hh - 0.5) + 0.025 * (gr - 0.5);
                    Grounds::set(o, m, 1. - 0.10 * (1. - Grounds::ss(0.35, 0.6, hh)) as f64, 1. - 0.045 * (1. - Grounds::ss(0.35, 0.6, hh)) as f64, 1.01);
                    if gr > 0.9975 { Grounds::set(o, 1.22, 1., 1., 1.); }
                    o.set(3, hh);
                }));
            }
            Grounds::STONE => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w1: f32 = Grounds::n(u, v, 5, 61) - 0.5;
                    let w2: f32 = Grounds::n(u, v, 5, 63) - 0.5;
                    let c: Arr<f32> = Grounds::cell((u + w1 * 0.07) * 5., (v + w2 * 0.07) * 5., 5, 65);
                    let d: Arr<f32> = Grounds::cell((u + w2 * 0.04) * 13., (v + w1 * 0.04) * 13., 13, 67);
                    let a1: f32 = c[4] * 6.283;
                    let a2: f32 = d[4] * 6.283;
                    let f1: f32 = (c[2] as f64 * (a1 as f64).cos() + c[3] as f64 * (a1 as f64).sin()) as f32;
                    let f2: f32 = (d[2] as f64 * (a2 as f64).cos() + d[3] as f64 * (a2 as f64).sin()) as f32;
                    let k: f32 = Grounds::n(u, v, 3, 69);
                    let fine: f32 = Grounds::n(u, v, 36, 71);
                    let st: f32 = Grounds::n_5(u, v, 6, 34, 73);
                    let m: f32 = 0.86 + 0.24 * f1 + 0.13 * (c[5] - 0.5) + 0.15 * f2 + 0.07 * (d[5] - 0.5) + 0.12 * (fine - 0.5) + 0.10 * (st - 0.5) + 0.12 * k;
                    let cr: f32 = Grounds::ss(0.045, 0.008, c[1] - c[0]) * Grounds::ss(0.42, 0.60, Grounds::n(u, v, 4, 75));
                    let cr2: f32 = Grounds::ss(0.05, 0.01, d[1] - d[0]) * Grounds::ss(0.56, 0.70, Grounds::n(u, v, 5, 77));
                    let ed: f32 = Grounds::ss(0.05, 0.10, c[1] - c[0]) * Grounds::ss(0.17, 0.10, c[1] - c[0]);
                    Grounds::set(o, m, 1., 0.99, 0.97);
                    Grounds::tint(o, 0.30, 0.29, 0.32, cr * 0.72);
                    Grounds::tint(o, 0.42, 0.41, 0.43, cr2 * 0.5);
                    Grounds::tint(o, 1.18, 1.17, 1.13, ed * 0.20);
                    let li: f32 = Grounds::ss(0.64, 0.74, Grounds::n(u, v, 7, 79)) * Grounds::ss(0.45, 0.6, fine);
                    Grounds::tint(o, 1.02, 1.08, 0.80, li * 0.45);
                    o.set(3, 0.45 + 0.5 * f1 + 0.25 * f2 - 0.4 * cr - 0.2 * cr2 + 0.1 * fine);
                }));
            }
            Grounds::SLATE => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Grounds::n(u, v, 3, 81);
                    let w2: f32 = Grounds::n(u, v, 9, 83);
                    let q: f32 = v * 9. + (w - 0.5) * 2.4 + (w2 - 0.5) * 0.5;
                    let row: i32 = (q as f64).floor() as i32;
                    let f: f32 = q - row as f32;
                    let t: f32 = Paint::h(floor_mod(row, 9), 2, 0, 85);
                    let len: f32 = u * (2 + floor_mod(row * 5, 3)) as f32 + t * 3.;
                    let col: i32 = (len as f64).floor() as i32;
                    let fx: f32 = len - col as f32;
                    let tt: f32 = Paint::h(floor_mod(row, 9), floor_mod(col, 2 + floor_mod(row * 5, 3)), 4, 87);
                    let g1: f32 = Grounds::n_5(u, v, 5, 46, 89);
                    let m: f32 = 0.78 + 0.26 * tt + 0.24 * (g1 - 0.5) + 0.10 * w;
                    Grounds::set(o, m, 0.98, 1., 1.03);
                    Grounds::tint(o, 1.35, 1.38, 1.42, Grounds::ss(0.16, 0.03, f) * 0.42);
                    Grounds::tint(o, 0.34, 0.34, 0.40, max(Grounds::ss(0.88, 0.985, f), Grounds::ss(0.035, 0.008, min(fx, 1. - fx)) * 0.8) * 0.78);
                    o.set(3, 0.25 + 0.45 * tt + 0.25 * (1. - f) - 0.35 * Grounds::ss(0.88, 0.985, f));
                }));
            }
            Grounds::REDROCK => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Grounds::n(u, v, 3, 91);
                    let w2: f32 = Grounds::n(u, v, 10, 93);
                    let q: f32 = v * 8. + (w - 0.5) * 1.7 + (w2 - 0.5) * 0.35;
                    let row: i32 = (q as f64).floor() as i32;
                    let f: f32 = q - row as f32;
                    let a: f32 = Paint::h(floor_mod(row, 8), 1, 0, 95);
                    let c: f32 = Paint::h(floor_mod(row + 1, 8), 1, 0, 95);
                    let t: f32 = Grounds::mix(a, c, Grounds::ss(0.72, 1., f));
                    let er: f32 = Grounds::n_5(u, v, 30, 4, 97);
                    let fine: f32 = Grounds::n(u, v, 40, 99);
                    let m: f32 = 0.82 + 0.26 * t + 0.22 * (er - 0.5) + 0.12 * (fine - 0.5);
                    Grounds::set(o, m, 1.02, 0.96 + 0.10 * t as f64, 0.90 + 0.22 * t as f64);
                    Grounds::tint(o, 1.22, 1.36, 1.46, Grounds::ss(0.80, 0.92, t) * 0.55);
                    Grounds::tint(o, 0.55, 0.47, 0.48, Grounds::ss(0.90, 0.99, f) * 0.50);
                    Grounds::tint(o, 1.20, 1.16, 1.10, Grounds::ss(0.14, 0.04, f) * 0.30);
                    o.set(3, 0.3 + 0.4 * t + 0.3 * er - 0.3 * Grounds::ss(0.9, 0.99, f));
                }));
                for i in 0..90 {
                    let m: f64 = self.u_2(0.50, 0.68);
                    let x: f64 = self.u();
                    let y: f64 = self.u();
                    let s: f64 = self.u_2(0.004, 0.012);
                    self.blob(x, y, s, self.u_2(0.5, 0.8), 0., m, m * 0.92, m * 0.92, 0.25, 0.05);
                }
            }
            Grounds::CLAY => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Grounds::n(u, v, 5, 101) - 0.5;
                    let a: f32 = Grounds::n(u, v, 3, 103);
                    let fine: f32 = Grounds::n(u, v, 30, 105);
                    let c: Arr<f32> = Grounds::cell((u + w * 0.05) * 8., (v - w * 0.05) * 8., 8, 107);
                    let a1: f32 = c[4] * 6.283;
                    let f1: f32 = (c[2] as f64 * (a1 as f64).cos() + c[3] as f64 * (a1 as f64).sin()) as f32;
                    let cr: f32 = Grounds::ss(0.075, 0.015, c[1] - c[0]);
                    Grounds::set(o, 0.86 + 0.18 * a + 0.14 * f1 + 0.10 * (c[5] - 0.5) + 0.08 * (fine - 0.5), 1.01, 0.99, 0.98);
                    Grounds::tint(o, 0.50, 0.46, 0.45, cr * 0.62);
                    Grounds::tint(o, 1.14, 1.13, 1.12, Grounds::ss(0.06, 0.11, c[1] - c[0]) * Grounds::ss(0.2, 0.12, c[1] - c[0]) * 0.3);
                    o.set(3, 0.5 + 0.3 * f1 - 0.45 * cr);
                }));
            }
            Grounds::MOSS => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 5, 111);
                    Grounds::set(o, 0.52 + 0.2 * a, 0.95, 1., 0.9);
                    o.set(3, 0.05);
                }));
                let k: i32 = 2300;
                for i in 0..k {
                    let t: f64 = i as f64 / k as f64;
                    let m: f64 = 0.74 + 0.36 * t + self.u_2(-0.10, 0.10);
                    let y: f64 = self.u();
                    self.blob(self.u(), self.u(), self.u_2(0.010, 0.026) * (1.1 - 0.4 * t), self.u_2(0.8, 1.), self.u() * 6.,
                        m * (if y > 0.75 { 1.14 } else { 0.94 }), m * 1.02, m * (if y > 0.75 { 0.78 } else { 0.94 }), 0.1 + 0.5 * t, 0.3 + 0.7 * t);
                }
                for i in 0..5200 {
                    let m: f64 = self.u_2(0.85, 1.38);
                    let x: f64 = self.u();
                    let y: f64 = self.u();
                    self.leaf(x, y, self.u_2(0.005, 0.011), 0.0016, self.u() * 6.283, m * 1.02, m * 1.04, m * 0.84, 0.8, 0.);
                }
            }
            Grounds::ICE => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 3, 121);
                    let c: f32 = Grounds::n(u + a * 0.12, v + a * 0.10, 4, 123);
                    let d: f32 = Grounds::n(u + a * 0.06, v, 9, 125);
                    let e: f32 = Grounds::n_5(u, v, 3, 26, 127);
                    let v1: f32 = Grounds::ss(0.020, 0.003, (c - 0.5).abs());
                    let v2: f32 = Grounds::ss(0.016, 0.003, (d - 0.52).abs()) * 0.7;
                    let veil: f32 = Grounds::ss(0.09, 0., (c - 0.5).abs()) * 0.4;
                    Grounds::set(o, 0.90 + 0.16 * a + 0.06 * (e - 0.5), 0.90 + 0.10 * a as f64, 0.97 + 0.03 * a as f64, 1.02);
                    Grounds::tint(o, 1.24, 1.12, 1.06, max(max(v1, v2), veil) * 0.85);
                    o.set(3, 0.5 + 0.25 * a - 0.2 * max(v1, v2));
                }));
                for i in 0..160 {
                    let s: f64 = self.u_2(0.0015, 0.006);
                    self.blob(self.u(), self.u(), s, 1., 0., 1.16, 1.09, 1.05, 0.5, 0.6);
                }
            }
            Grounds::SKYSTONE => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 3, 131);
                    let c: f32 = Grounds::n(u, v, 4, 133);
                    let sw: f32 = 0.5 + 0.5 * (((c * 5. + a * 2.) * 6.2832) as f64).sin() as f32;
                    let fine: f32 = Grounds::n(u, v, 32, 137);
                    let d: Arr<f32> = Grounds::cell((u + a * 0.08) * 6., (v + c * 0.08) * 6., 6, 139);
                    let a1: f32 = d[4] * 6.283;
                    let f1: f32 = (d[2] as f64 * (a1 as f64).cos() + d[3] as f64 * (a1 as f64).sin()) as f32;
                    Grounds::set(o, 0.88 + 0.13 * a + 0.15 * f1 + 0.10 * (fine - 0.5) + 0.06 * sw, 1.01, 1., 0.97);
                    let gold: f32 = Grounds::ss(0.93, 0.99, sw) * Grounds::ss(0.5, 0.62, a);
                    Grounds::tint(o, 1.18, 1.02, 0.66, gold * 0.75);
                    Grounds::tint(o, 0.56, 0.54, 0.52, Grounds::ss(0.05, 0.01, d[1] - d[0]) * 0.5);
                    o.set(3, 0.45 + 0.4 * f1 + 0.1 * sw - 0.2 * gold);
                }));
            }
            Grounds::GRAVEL => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    Grounds::set(o, 0.42 + 0.15 * Grounds::n(u, v, 10, 141), 1., 1., 1.02);
                    o.set(3, 0.02);
                }));
                let k: i32 = 1500;
                for i in 0..k {
                    let t: f64 = i as f64 / k as f64;
                    let s: f64 = Grounds::mixd(0.034, 0.010, t.sqrt()) * self.u_2(0.8, 1.2);
                    let m: f64 = self.u_2(0.70, 1.30);
                    let w: f64 = self.u_2(-0.06, 0.06);
                    self.blob(self.u(), self.u(), s, self.u_2(0.65, 0.95), self.u() * 6., m * (1. + w), m, m * (1. - w), 0.1 + 0.3 * t, 0.55 + 0.45 * t);
                }
            }
            Grounds::WOOD => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Grounds::n_5(u, v, 3, 2, 151) - 0.5;
                    let a: f32 = Grounds::n_5(u + w * 0.14, v, 12, 2, 153);
                    let fine: f32 = Grounds::n_5(u, v, 40, 6, 157);
                    let k: f32 = Grounds::n(u, v, 3, 159);
                    let cr: f32 = Grounds::ss(0.50, 0.36, a);
                    Grounds::set(o, 0.84 + 0.26 * k + 0.20 * (fine - 0.5), 1.01, 1., 0.98);
                    Grounds::tint(o, 0.36, 0.33, 0.34, cr * 0.75);
                    Grounds::tint(o, 1.26, 1.20, 1.10, Grounds::ss(0.60, 0.74, a) * 0.3);
                    o.set(3, 0.8 * (1. - cr) + 0.2 * fine);
                }));
            }
            Grounds::LITTER => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Grounds::n(u, v, 6, 161);
                    let c: f32 = Grounds::n(u, v, 26, 163);
                    Grounds::set(o, 0.60 + 0.22 * a + 0.16 * (c - 0.5), 1.14, 0.74, 0.92);
                    o.set(3, 0.1);
                }));
                let k: i32 = 2600;
                let C: Arr<Arr<f64>> = arr![arr![1.42, 0.72, 0.72], arr![1.24, 0.62, 0.86], arr![1.60, 0.98, 0.60], arr![1.02, 0.60, 0.90], arr![0.96, 0.92,
                    0.84]];
                for i in 0..k {
                    let t: f64 = i as f64 / k as f64;
                    let m: f64 = 0.72 + 0.34 * t + self.u_2(-0.1, 0.1);
                    let c: Arr<f64> = C[self.rnd.next_int_below(C.len())].clone();
                    self.leaf(self.u(), self.u(), self.u_2(0.026, 0.048), self.u_2(0.0065, 0.0125), self.u() * 6.283, c[0] * m, c[1] * m, c[2] * m, 0.2
                        + 0.75 * t, 0.12);
                }
            }
            Grounds::COMBS => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    // cells of wax: some are sealed, some empty, some shine with honey
                    let c: Arr<f32> = Grounds::hex(u, v, 6);
                    let a: f32 = Grounds::n(u, v, 5, 171);
                    let fine: f32 = Grounds::n(u, v, 34, 173);
                    let rim: f32 = Grounds::ss(0.11, 0.02, c[0]);
                    let t: f32 = Paint::h(c[1] as i32, 3, 7, 1);
                    let deep: f32 = Grounds::ss(0.02, 0.40, c[0]);
                    if t < 0.34 { Grounds::set(o, 0.92 - 0.62 * deep + 0.12 * a, 1., 0.86, 0.72); } else if t < 0.70 { Grounds::set(o, 1.06 + 0.16 * a
                        + 0.10 * (fine - 0.5), 1.02, 0.98, 0.82); } else {
                        Grounds::set(o, 1.10 + 0.1 * a, 1.10, 1., 0.55);
                        Grounds::tint(o, 1.5, 1.5, 1.3, Grounds::ss(0.20, 0.04, hypot((c[2] + 0.12) as f64, (c[3] + 0.14) as f64) as f32) * 0.8);
                    }
                    Grounds::tint(o, 1.24, 1.30, 1.36, rim * 0.8);
                    o.set(3, if t < 0.34 { 0.55 * (1. - deep) + 0.4 * rim } else { 0.5 + 0.35 * rim + 0.1 * a });
                }));
            }
            Grounds::COINS => { self.heap(); }
            _ => {
                self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| { Grounds::set(o, 1., 1., 1., 1.); }));
            }
        }
        Surfaces::terrain(l, &self.r, &self.g, &self.b, &self.h);
        Finish::ground(l, &self.r, &self.g, &self.b, &self.h, Grounds::N);
        if l == Grounds::LITTER { return; }
        // everything else keeps its material's own average colour
        for c in arr![self.r.clone(), self.g.clone(), self.b.clone()].iter() {
            let mut s: f64 = 0.;
            for x in c.iter() { s += x as f64; }
            let k: f32 = (c.len() as f64 / s) as f32;
            for i in 0..c.len() { c.mul(i, k); }
        }
    }
    /// Six-sided cells on a wrapping tile: distance to the wall, number of the cell, place inside it.
    pub fn hex(u: f32, v: f32, rows: i32) -> Arr<f32> {
        let w: f32 = 1. / rows as f32;
        let mut bx: f32 = 0.;
        let mut by: f32 = 0.;
        let mut d1: f32 = 9.;
        let mut d2: f32 = 9.;
        let mut id: i32 = 0;
        for j in -1..=1 {
            for i in -1..=1 {
                let ry: i32 = ((v * rows as f32 * 2.) as f64).floor() as i32 + j;
                let off: f32 = (ry & 1) as f32 * 0.5;
                let rx: i32 = ((u * rows as f32 - off) as f64).floor() as i32 + i;
                let cx: f32 = rx as f32 + off + 0.5 - u * rows as f32;
                let mut cy: f32 = (ry as f32 + 0.5) * 0.5 - v * rows as f32;
                cy *= 1.732;
                let d: f32 = ((cx * cx + cy * cy) as f64).sqrt() as f32;
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    bx = cx;
                    by = cy;
                    id = floor_mod(rx, rows) * 31 + floor_mod(ry, rows * 2) * 7;
                } else if d < d2 { d2 = d; }
            }
        }
        arr![(d2 - d1) * 0.5, id as f32, -bx, -by]
    }
    pub fn coins(s: &Fun<dyn Fn(&Arr<f32>, &Arr<f32>, &Arr<f32>, &Arr<f32>)>) {
        let t: Ref<Grounds> = Grounds::new(Grounds::COINS);
        t.heap();
        (s)(&t.r, &t.g, &t.b, &t.h);
    }
    /// A heap of coins, rings and cut stones.
    pub fn heap(&self) {
        self.fill(&fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            Grounds::set(o, 0.40 + 0.12 * Grounds::n(u, v, 9, 181), 1., 0.92, 0.8);
            o.set(3, 0.02);
        }));
        let k: i32 = 1250;
        for i in 0..k {
            let t: f64 = i as f64 / k as f64;
            let x: f64 = self.u();
            let y: f64 = self.u();
            let s: f64 = self.u_2(0.021, 0.031);
            let sq: f64 = self.u_2(0.35, 1.);
            let an: f64 = self.u() * 3.1416;
            let m: f64 = 0.74 + 0.36 * t + self.u_2(-0.10, 0.10);
            let c: Arr<f64> = if self.rnd.next_int_below(6) == 0 { arr![0.96, 1.22, 2.6] } else if self.rnd.next_int_below(9) == 0 { arr![1.02, 0.74,
                0.62] } else { arr![1.04, 1., 0.9] };
            if i % 27 == 0 {
                let q: Arr<f64> = arr![arr![1.05, 0.22, 0.6], arr![0.18, 0.75, 3.], arr![0.25, 1.15, 1.], arr![0.75, 0.45,
                    3.]][self.rnd.next_int_below(4)].clone();
                self.blob(x, y, s * 0.8, 0.85, an, q[0] * 1.1, q[1] * 1.1, q[2] * 1.1, 0.5 + 0.3 * t, 1.);
                self.blob(x - s * 0.25, y - s * 0.25, s * 0.24, 1., 0., 1.5, 1.7, 3.2, 0.9, 1.);
                continue;
            }
            self.blob(x, y, s * 1.10, sq, an, 0.42, 0.36, 0.22, 0.05 + 0.5 * t, 0.1 + 0.5 * t);
            self.disc(x, y, s, sq, an, m * c[0], m * c[1], m * c[2], 0.2 + 0.6 * t);
        }
    }
    /// One coin: a flat face with a raised rim and a small mark.
    pub fn disc(&self, x: f64, y: f64, rad: f64, sq: f64, ang: f64, cr: f64, cg: f64, cb: f64, hh: f64) {
        let R: f64 = rad * Grounds::N as f64;
        let c: f64 = ang.cos();
        let s: f64 = ang.sin();
        let k: i32 = R as i32 + 2;
        let px: i32 = (x * Grounds::N as f64) as i32;
        let py: i32 = (y * Grounds::N as f64) as i32;
        for j in -k..=k {
            for i in -k..=k {
                let p: f64 = (i as f64 * c + j as f64 * s) / R;
                let q: f64 = (-i as f64 * s + j as f64 * c) / (R * sq);
                let d: f64 = (p * p + q * q).sqrt();
                let cov: f64 = min(1., (1. - d) * R * 0.7);
                if cov <= 0. { continue; }
                let rim: f64 = if d > 0.74 { 1.22 } else { 1. };
                let mark: f64 = if (d - 0.34).abs() < 0.09 { 0.82 } else { 1. };
                let m: f64 = rim * mark * (0.98 - 0.16 * (i + j) as f64 / R);
                self.over(px + i, py + j, cov as f32, cr * m, cg * m, cb * m, hh + (if d > 0.74 { 0.10 } else { 0. }));
            }
        }
    }
    pub fn mixd(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
    /// Paints all layers on every core and uploads them as one array texture.
    pub fn build() -> i32 {
        let mut some: bool = false;
        for q in Art::st().land.slice() { some |= !q.is_null(); }
        let fine: bool = some;
        let S: i32 = if fine { Grounds::N * 2 } else { Grounds::N };
        let lv: i32 = if fine { 11 } else { 10 };
        let id: i32 = Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, S, S, Grounds::COUNT, lv, glc::GL_LINEAR, glc::GL_REPEAT);
        let px: Arr<Arr<i8>> = Store::get(&s!("grounds"), Store::code(&arr![s!("hp::grounds"), s!("engine::gfx::paint"), s!("hp::noise"), s!("hp::finish"),
            s!("hp::surfaces"), s!("engine::gfx::pictures")]) ^ Surfaces::revision(), &fun!(move || {
            let all: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(Grounds::COUNT);
            List::range(0, Grounds::COUNT).parallel().for_each(|&l: &i32| {
                let t: Ref<Grounds> = Grounds::new(l);
                t.paint(l);
                let d: Arr<i8> = Arr::<i8>::new(Grounds::N * Grounds::N * 4);
                for i in 0..Grounds::N * Grounds::N {
                    d.set(i * 4, Grounds::c8(t.r[i] * 0.5));
                    d.set(i * 4 + 1, Grounds::c8(t.g[i] * 0.5));
                    d.set(i * 4 + 2, Grounds::c8(t.b[i] * 0.5));
                    d.set(i * 4 + 3, Grounds::c8(t.h[i]));
                }
                all.set(l, d.clone());
            });
            return all.clone();
        }));
        let bb: Buf = Buf::new_big(S * S * 4);
        for l in 0..Grounds::COUNT {
            bb.clear();
            bb.put_bytes(&(if !Art::st().land[l].is_null() { Art::st().land[l].clone() } else if fine { Textures::twice(&px[l]) } else { px[l].clone() })).flip();
            Gl::gl_texture_sub_image3_d(id, 0, 0, 0, l, S, S, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &bb);
        }
        Gl::gl_generate_texture_mipmap(id);
        Gl::gl_texture_parameterf(id, glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
        id
    }
    pub fn c8(v: f32) -> i8 { (if v <= 0. { 0 } else if v >= 1. { 255 } else { (v * 255. + 0.5) as i32 }) as i8 }
    /// Which texture belongs to which voxel.
    pub fn of(voxel: i32) -> i32 {
        match voxel {
            Blocks::GRASS => { Grounds::TURF }
            Blocks::DIRT => { Grounds::SOIL }
            Blocks::SAND => { Grounds::SAND }
            Blocks::SNOW => { Grounds::SNOW }
            Blocks::SLATE => { Grounds::SLATE }
            Blocks::REDROCK => { Grounds::REDROCK }
            Blocks::CLAY => { Grounds::CLAY }
            Blocks::MOSS => { Grounds::MOSS }
            Blocks::ICE | Blocks::CRYSTAL_CYAN | Blocks::CRYSTAL_PINK => { Grounds::ICE }
            Blocks::SKYSTONE => { Grounds::SKYSTONE }
            Blocks::BEDROCK => { Grounds::GRAVEL }
            Blocks::ANCIENTWOOD => { Grounds::WOOD }
            Blocks::CAPFLESH | Blocks::STEMFLESH => { Grounds::CLAY }
            Blocks::COMB => { Grounds::COMBS }
            Blocks::HOARD => { Grounds::COINS }
            _ => { Grounds::STONE }
        }
    }
}

pub type P = dyn Fn(f32, f32, &Arr<f32>);

pub type Sheet = dyn Fn(&Arr<f32>, &Arr<f32>, &Arr<f32>, &Arr<f32>);

