#[allow(unused_imports)]
use crate::prelude::*;

/// Age and wear for painted block textures. The recipes in Textures say what a material is; this pass adds what time did to it:
/// pits and hairline cracks in stone, open grain and worn edges on wood, scratches and rust on metal, trowel marks in plaster.
/// Everything changes the height too, so the relief in the shader shows it, and everything repeats without seams.
#[derive(Default)]
#[repr(C)]
pub struct Patina {
    pub r: Fin<Arr<f32>>,
    pub g: Fin<Arr<f32>>,
    pub b: Fin<Arr<f32>>,
    pub h: Fin<Arr<f32>>,
    pub N: Fin<i32>,
}
impl rt::Obj for Patina {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 330, name: "hp.Patina", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.h, to);
    }
}
#[allow(dead_code)]
impl Patina {
    pub fn new(N: i32) -> Ref<Patina> {
        let it = Ref::<Patina>::alloc(); it.construct(N); it
    }
    pub fn construct(&self, N: i32) {
        Fin::init(&self.N, N);
        Fin::init(&self.r, Arr::<f32>::new(N * N));
        Fin::init(&self.g, Arr::<f32>::new(N * N));
        Fin::init(&self.b, Arr::<f32>::new(N * N));
        Fin::init(&self.h, Arr::<f32>::new(N * N));
    }
    pub fn of(l: i32) -> Family {
        match l {
            Blocks::X_STONE | Blocks::X_REDROCK | Blocks::X_SLATE | Blocks::X_SKYSTONE | Blocks::X_BEDROCK | Blocks::X_COBBLE | Blocks::X_RUNE | Blocks::X_ORE | Blocks::X_DEEPORE | Blocks::X_MOSS_SIDE => { Family::STONE }
            Blocks::X_BR_STONE | Blocks::X_BR_CLAY | Blocks::X_BR_SAND | Blocks::X_BR_MOSSY | Blocks::X_BR_SLATE | Blocks::X_FURN_SIDE | Blocks::X_FURN_FRONT => { Family::BRICK }
            Blocks::X_DIRT | Blocks::X_SAND | Blocks::X_CLAY | Blocks::X_MOSS | Blocks::X_TURF_SIDE | Blocks::X_SNOW_SIDE | Blocks::X_SNOW | Blocks::X_PATH | Blocks::X_TILTH => { Family::SOIL }
            Blocks::X_P_OAK | Blocks::X_P_BIRCH | Blocks::X_P_PINE | Blocks::X_P_PALM | Blocks::X_P_CHERRY | Blocks::X_BENCH_TOP | Blocks::X_BENCH_SIDE | Blocks::X_CHEST_SIDE | Blocks::X_CHEST_TOP | Blocks::X_SHELF | Blocks::X_LOGTOP | Blocks::X_DOOR_LO | Blocks::X_DOOR_HI | Blocks::X_BED_SIDE => { Family::WOOD }
            Blocks::X_BARK_OAK | Blocks::X_BARK_BIRCH | Blocks::X_BARK_PINE | Blocks::X_BARK_PALM | Blocks::X_BARK_CHERRY | Blocks::X_BARK_ANCIENT => { Family::BARK }
            Blocks::X_PLASTER | Blocks::X_TIMBER => { Family::PLASTER }
            Blocks::X_METAL => { Family::METAL }
            Blocks::X_ROOF => { Family::ROOF }
            Blocks::X_THATCH => { Family::STRAW }
            Blocks::X_WOOL | Blocks::X_BED_TOP => { Family::CLOTH }
            Blocks::X_MARBLE | Blocks::X_ICE => { Family::GLASSY }
            _ => { Family::NONE }
        }
    }
    pub fn ss(a: f32, b: f32, x: f32) -> f32 {
        let t: f32 = max(0., min(1., (x - a) / (b - a)));
        t * t * (3. - 2. * t)
    }
    pub fn n(u: f32, v: f32, fx: i32, fy: i32, oct: i32, s: i32) -> f32 { 0.5 + Paint::fbm2(u, v, fx, fy, oct, s) * 1.15 }
    /// Small round marks on a wrapping grid: how deep the nearest one is here (0 to 1), and its random number.
    pub fn marks(u: f32, v: f32, cells: i32, size: f32, s: i32, out: &Arr<f32>) {
        let x: f32 = u * cells as f32;
        let y: f32 = v * cells as f32;
        let ix: i32 = x as i32;
        let iy: i32 = y as i32;
        out.set(0, 0.);
        out.set(1, 0.);
        out.set(2, 0.);
        for j in -1..=1 {
            for i in -1..=1 {
                let qx: i32 = floor_mod(ix + i, cells);
                let qy: i32 = floor_mod(iy + j, cells);
                let h: f32 = Paint::h(qx, qy, 3, s);
                let r: f32 = size * (0.35 + 0.65 * Paint::h(qx, qy, 5, s));
                let dx: f32 = (ix + i) as f32 + 0.15 + 0.7 * Paint::h(qx, qy, 0, s) - x;
                let dy: f32 = (iy + j) as f32 + 0.15 + 0.7 * Paint::h(qx, qy, 1, s) - y;
                let d: f32 = ((dx * dx * (1. + h) + dy * dy) as f64).sqrt() as f32 / r;
                let k: f32 = 1. - d;
                if k > out[0] {
                    out.set(0, min(1., k * 1.6));
                    out.set(1, h);
                    out.set(2, dy / r);
                }
            }
        }
    }
    /// Hairline cracks: they run along the borders of large cells and only here and there, so they fork and end instead of curling up.
    pub fn crack(u: f32, v: f32, cells: i32, wide: f32, on: f32, s: i32) -> f32 {
        let wx: f32 = Paint::fbm2(u, v, 9, 9, 3, s + 1) * 0.09;
        let wy: f32 = Paint::fbm2(u, v, 9, 9, 3, s + 2) * 0.09;
        let x: f32 = (u + wx) * cells as f32;
        let y: f32 = (v + wy) * cells as f32;
        let ix: i32 = (x as f64).floor() as i32;
        let iy: i32 = (y as f64).floor() as i32;
        let mut f1: f32 = 9.;
        let mut f2: f32 = 9.;
        for j in -1..=1 {
            for i in -1..=1 {
                let qx: i32 = floor_mod(ix + i, cells);
                let qy: i32 = floor_mod(iy + j, cells);
                let dx: f32 = (ix + i) as f32 + Paint::h(qx, qy, 0, s) - x;
                let dy: f32 = (iy + j) as f32 + Paint::h(qx, qy, 1, s) - y;
                let d: f32 = ((dx * dx + dy * dy) as f64).sqrt() as f32;
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                } else if d < f2 { f2 = d; }
            }
        }
        let some: f32 = Patina::ss(on, on + 0.10, Patina::n(u, v, 3, 3, 2, s + 3));
        if some <= 0. { 0. } else { Patina::ss(wide * some, wide * some * 0.25, f2 - f1) * some }
    }
    pub fn shade(&self, i: i32, k: f32) {
        self.r.mul(i, k);
        self.g.mul(i, k);
        self.b.mul(i, k);
    }
    pub fn tint(&self, i: i32, cr: f32, cg: f32, cb: f32, t: f32) {
        self.r.add(i, (cr - self.r[i]) * t);
        self.g.add(i, (cg - self.g[i]) * t);
        self.b.add(i, (cb - self.b[i]) * t);
    }
    /// Works on RGBA bytes with height in alpha.
    pub fn apply(layer: i32, d: &Arr<i8>, N: i32) {
        let f: Family = Patina::of(layer);
        if f == Family::NONE { return; }
        let p: Ref<Patina> = Patina::new(N);
        for i in 0..N * N {
            p.r.set(i, (d[i * 4] as i32 & 255) as f32 / 255.);
            p.g.set(i, (d[i * 4 + 1] as i32 & 255) as f32 / 255.);
            p.b.set(i, (d[i * 4 + 2] as i32 & 255) as f32 / 255.);
            p.h.set(i, (d[i * 4 + 3] as i32 & 255) as f32 / 255.);
        }
        p.age(f, layer * 131 + 7, layer);
        p.light(if f == Family::CLOTH || f == Family::GLASSY { 0.5 } else { 1. });
        for i in 0..N * N {
            d.set(i * 4, Patina::c(p.r[i]));
            d.set(i * 4 + 1, Patina::c(p.g[i]));
            d.set(i * 4 + 2, Patina::c(p.b[i]));
            if layer != Blocks::X_TURF_SIDE { d.set(i * 4 + 3, Patina::c(p.h[i])); }
            // there alpha says where the grass hangs over
        }
    }
    pub fn c(v: f32) -> i8 { max(0, min(255, round_f(v * 255.))) as i8 }
    pub fn age(&self, f: Family, s: i32, layer: i32) {
        let m: Arr<f32> = Arr::<f32>::new(3);
        let q: Arr<f32> = Arr::<f32>::new(3);
        for y in 0_i32..self.N.get() {
            for x in 0_i32..self.N.get() {
                let i: i32 = x + y * self.N.get();
                let u: f32 = (x as f32 + 0.5) / self.N.get() as f32;
                let v: f32 = (y as f32 + 0.5) / self.N.get() as f32;
                let big: f32 = Patina::n(u, v, 2, 2, 3, s);
                let fine: f32 = Patina::n(u, v, 48, 48, 3, s + 1) - 0.5;
                let dust: f32 = Paint::h(x, y, 1, s + 2) - 0.5;
                's1: {
                    match f {
                        Family::STONE | Family::BRICK => {
                            let up: f32 = if f == Family::BRICK { Patina::ss(0.35, 0.6, self.h[i]) } else { 1. };
                            let mid: f32 = Patina::n(u, v, 11, 11, 4, s + 3) - 0.5;
                            self.shade(i, 1. + 0.16 * fine + 0.14 * mid + 0.07 * dust);
                            self.h.add(i, (0.10 * fine + 0.16 * mid) * up);
                            Patina::marks(u, v, 26, 0.30, s + 4, &m);
                            let pit: f32 = m[0] * (if m[1] > 0.55 { 1 } else { 0 }) as f32 * Patina::ss(0.44, 0.60, big);
                            self.shade(i, 1. - 0.46 * pit * up);
                            self.h.sub(i, 0.34 * pit * up);
                            if m[2] > 0.3 && m[0] > 0. && m[0] < 0.35 { self.shade(i, 1. + 0.10 * up); }
                            let crack: f32 = Patina::crack(u, v, 3, 0.030, if f == Family::BRICK { 0.60 } else { 0.52 }, s + 50) * up;
                            self.shade(i, 1. - 0.50 * crack);
                            self.h.sub(i, 0.35 * crack);
                            let stain: f32 = Patina::ss(0.56, 0.78, Patina::n(u, v, 5, 2, 3, s + 7));
                            self.r.mul(i, 1. - 0.13 * stain);
                            self.g.mul(i, 1. - 0.15 * stain);
                            self.b.mul(i, 1. - 0.24 * stain);
                            Patina::marks(u, v, 15, 0.34, s + 8, &q);
                            let li: f32 = if q[0] > 0. && q[1] > 0.80 { Patina::ss(0., 0.3, q[0]) * (0.55 + fine) * up } else { 0. };
                            if layer != Blocks::X_FURN_FRONT && layer != Blocks::X_RUNE { self.tint(i, 0.72, 0.74, 0.52, li * 0.55); }
                        }
                        Family::SOIL => {
                            let mid: f32 = Patina::n(u, v, 14, 14, 4, s + 3) - 0.5;
                            let pale: bool = layer == Blocks::X_SNOW || layer == Blocks::X_SAND;
                            let k: f32 = if pale { 0.4 } else { 1. };
                            self.shade(i, 1. + k * (0.30 * mid + 0.22 * fine + 0.12 * dust));
                            self.h.add(i, 0.30 * mid + 0.16 * fine);
                            Patina::marks(u, v, 18, 0.33, s + 4, &m);
                            if m[1] > (if pale { 0.90 } else { 0.62 }) && m[0] > 0. {
                                let t: f32 = Patina::ss(0., 0.25, m[0]);
                                let dome: f32 = (min(1., m[0]) as f64).sqrt() as f32;
                                let c: f32 = (if pale { 0.80 } else { 0.52 + 0.2 * m[1] }) * (0.75 + 0.35 * dome - 0.12 * m[2]);
                                self.tint(i, c * 1.02, c * 0.97, c * 0.92, t * 0.36);
                                self.h.add(i, 0.16 * dome * t);
                            }
                            if layer == Blocks::X_DIRT || layer == Blocks::X_CLAY || layer == Blocks::X_TURF_SIDE {
                                let root: f32 = Patina::ss(0.011, 0.003, (Patina::n(u, v, 6, 3, 3, s + 9) - 0.5).abs()) * Patina::ss(0.55, 0.65, big);
                                self.tint(i, 0.78, 0.62, 0.42, root * 0.55);
                                self.h.add(i, 0.15 * root);
                            }
                        }
                        Family::WOOD => {
                            let w: f32 = Patina::n(u, v, 3, 6, 2, s + 3) - 0.5;
                            let mut grain: f32 = Patina::n(u + w * 0.04, v + w * 0.006, 5, 110, 3, s + 4) - 0.5;
                            let mut streak: f32 = Patina::n(u, v + w * 0.012, 2, 44, 3, s + 5);
                            let round: bool = layer == Blocks::X_LOGTOP;
                            if round {
                                grain = fine;
                                streak = 0.5;
                            }
                            self.shade(i, 1. + 0.30 * grain + 0.10 * (big - 0.5) + 0.05 * dust);
                            self.h.add(i, 0.22 * grain);
                            let split: f32 = Patina::ss(0.70, 0.80, streak) * Patina::ss(0.52, 0.66, Patina::n(u, v, 4, 9, 2, s + 6));
                            self.shade(i, 1. - 0.50 * split);
                            self.h.sub(i, 0.40 * split);
                            Patina::marks(u, v, 9, 0.22, s + 7, &m);
                            if m[1] > 0.82 && !round {
                                self.shade(i, 1. - 0.30 * m[0]);
                                self.h.sub(i, 0.25 * m[0]);
                            }
                            let worn: f32 = Patina::ss(0.60, 0.80, Patina::n(u, v, 5, 3, 3, s + 8));
                            self.r.add(i, 0.055 * worn);
                            self.g.add(i, 0.05 * worn);
                            self.b.add(i, 0.045 * worn);
                            let grime: f32 = Patina::ss(0.62, 0.82, Patina::n(u, v, 3, 4, 3, s + 9));
                            self.r.mul(i, 1. - 0.16 * grime);
                            self.g.mul(i, 1. - 0.18 * grime);
                            self.b.mul(i, 1. - 0.20 * grime);
                        }
                        Family::BARK => {
                            let a: f32 = Patina::n(u, v, 36, 7, 4, s + 3) - 0.5;
                            let plate: f32 = Patina::ss(0.42, 0.60, Patina::n(u, v, 9, 3, 3, s + 4));
                            self.shade(i, 1. + 0.34 * a + 0.16 * (plate - 0.5) + 0.08 * dust);
                            self.h.add(i, 0.22 * a + 0.12 * plate);
                            let cut: f32 = Patina::ss(0.020, 0.004, (Patina::n(u, v, 7, 16, 3, s + 5) - 0.5).abs()) * self.h[i];
                            self.shade(i, 1. - 0.35 * cut);
                            self.h.sub(i, 0.25 * cut);
                            let moss: f32 = Patina::ss(0.60, 0.74, Patina::n(u, v, 4, 3, 4, s + 6)) * Patina::ss(0.35, 0.7, self.h[i]);
                            if layer != Blocks::X_BARK_PALM { self.tint(i, 0.40, 0.50, 0.24, moss * 0.42); }
                        }
                        Family::PLASTER => {
                            let beam: bool = layer == Blocks::X_TIMBER && self.r[i] - self.b[i] > 0.26;
                            if beam {
                                let gr: f32 = Patina::n(u, v, 30, 30, 3, s + 9) - 0.5;
                                self.shade(i, 1. + 0.26 * gr);
                                self.h.add(i, 0.2 * gr);
                                break 's1;
                            }
                            let sweep: f32 = Patina::n(u + 0.05 * (big - 0.5), v, 5, 13, 3, s + 3) - 0.5;
                            let lump: f32 = Patina::n(u, v, 4, 4, 2, s + 4) - 0.5;
                            self.shade(i, 0.97 + 0.07 * sweep + 0.08 * lump + 0.04 * fine);
                            self.h.set(i, 0.62 + 0.14 * sweep + 0.20 * lump + 0.03 * fine);
                            let crack: f32 = Patina::crack(u, v, 2, 0.020, 0.50, s + 50);
                            self.shade(i, 1. - 0.40 * crack);
                            self.h.sub(i, 0.25 * crack);
                            let stain: f32 = Patina::ss(0.58, 0.80, Patina::n(u, v, 7, 2, 3, s + 7));
                            self.r.mul(i, 1. - 0.07 * stain);
                            self.g.mul(i, 1. - 0.11 * stain);
                            self.b.mul(i, 1. - 0.20 * stain);
                            let gone: f32 = Patina::ss(0.755, 0.775, Patina::n(u, v, 3, 3, 3, s + 8));
                            if gone > 0. {
                                self.tint(i, 0.74, 0.60, 0.47, gone * 0.8);
                                self.h.sub(i, 0.22 * gone);
                            }
                        }
                        Family::METAL => {
                            let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                            let brush: f32 = Patina::n(u, v, 4, 140, 2, s + 3) - 0.5;
                            self.shade(i, 1. + 0.10 * brush + 0.08 * (big - 0.5));
                            for k in 0_i32..3 {
                                let l: f32 = ((u * (k + 1) as f32 + v * (2 - k) as f32 + 0.13 * k as f32 + 0.02 * Patina::n(u, v, 3, 3, 1, s + 20
                                    + k)) % 1. - 0.5).abs();
                                let on: f32 = Patina::ss(0.60, 0.70, Patina::n(u, v, 5, 5, 2, s + 30 + k));
                                self.shade(i, 1. + 0.22 * Patina::ss(0.004, 0.0008, l) * on);
                                {
                                    let to = &self.h; let was = to[i]; to.set(i, was - 0.15 * Patina::ss(0.004, 0.0008, l) * on);
                                };
                            }
                            let dx: f32 = min(u, 1. - u) - 0.14;
                            let dy: f32 = min(v, 1. - v) - 0.14;
                            let rv: f32 = ((dx * dx + dy * dy) as f64).sqrt() as f32;
                            if rv < 0.042 {
                                let dome: f32 = ((1. - rv * rv / (0.042_f32 * 0.042)) as f64).sqrt() as f32;
                                self.shade(i, 0.80 + 0.40 * dome - 1.8 * (dx + dy));
                                self.h.set(i, 0.55 + 0.45 * dome);
                            } else if rv < 0.056 {
                                self.shade(i, 0.55);
                                self.h.sub(i, 0.2);
                            }
                            Patina::marks(u, v, 7, 0.36, s + 6, &m);
                            if m[1] > 0.5 {
                                self.h.sub(i, 0.20 * m[0]);
                                self.shade(i, 1. - 0.10 * m[0]);
                            }
                            let rust: f32 = Patina::ss(0.64, 0.80, Patina::n(u, v, 5, 5, 5, s + 7)) * Patina::ss(0.30, 0.05, e);
                            self.r.mul(i, 1. - 0.22 * rust);
                            self.g.mul(i, 1. - 0.42 * rust);
                            self.b.mul(i, 1. - 0.58 * rust);
                        }
                        Family::ROOF => {
                            let a: f32 = Patina::n(u, v, 30, 30, 4, s + 3) - 0.5;
                            let one: f32 = Paint::h((u * 5. + ((v * 4.) as i32 & 1) as f32 * 0.5) as i32 % 5, (v * 4.) as i32, 3, s) - 0.5;
                            self.shade(i, 1. + 0.24 * a + 0.22 * one + 0.06 * dust);
                            self.h.add(i, 0.16 * a + 0.06 * one);
                            Patina::marks(u, v, 20, 0.30, s + 4, &m);
                            if m[1] > 0.7 {
                                self.shade(i, 1. - 0.28 * m[0]);
                                self.h.sub(i, 0.2 * m[0]);
                            }
                        }
                        Family::STRAW => {
                            let a: f32 = Patina::n(u, v, 90, 7, 3, s + 3) - 0.5;
                            let c: f32 = Patina::n(u + 0.03 * (big - 0.5), v, 46, 4, 3, s + 4) - 0.5;
                            self.shade(i, 0.90 + 0.46 * a + 0.30 * c);
                            self.r.mul(i, 0.96);
                            self.b.mul(i, 0.92);
                            self.h.add(i, 0.30 * a + 0.25 * c);
                            let dark: f32 = Patina::ss(0.62, 0.78, Patina::n(u, v, 24, 3, 3, s + 5));
                            self.shade(i, 1. - 0.30 * dark);
                        }
                        Family::CLOTH => {
                            if layer == Blocks::X_WOOL {
                                // knitted: rows of little v-shaped stitches
                                let cu: f32 = u * 12.;
                                let cv: f32 = v * 14.;
                                let ix: i32 = cu as i32;
                                let mut iy: i32 = Default::default();
                                let fx: f32 = cu - ix as f32 - 0.5;
                                let lean: f32 = fx.abs() * 1.1;
                                let vv: f32 = cv + lean;
                                iy = vv as i32;
                                let fy: f32 = vv - iy as f32 - 0.5;
                                let ax: f32 = (fx.abs() - 0.24) / 0.23;
                                let ay: f32 = fy / 0.52;
                                let dd: f32 = ax * ax + ay * ay;
                                let st: f32 = max(0., 1. - dd);
                                let hair: f32 = Patina::n(u, v, 70, 70, 2, s + 3) - 0.5;
                                let one: f32 = Paint::h(ix % 12, iy % 14, 2, s) - 0.5;
                                let k: f32 = 0.50 + 0.46 * (st as f64).sqrt() as f32 + 0.06 * one + 0.22 * hair;
                                self.r.set(i, self.g.put(i, self.b.put(i, k)));
                                self.h.set(i, 0.10 + 0.80 * (st as f64).sqrt() as f32 + 0.15 * hair);
                            } else {
                                let weave: f32 = (((u * 402.) as f64).sin() * ((v * 402.) as f64).sin()) as f32;
                                self.shade(i, 1. + 0.07 * weave + 0.12 * fine);
                                {
                                    let to = &self.h; let was = to[i]; to.set(i, was + (0.10 * weave + 0.2 * (Patina::n(u, v, 5, 5, 3, s + 3) - 0.5)));
                                };
                            }
                        }
                        Family::GLASSY => {
                            let line: f32 = (Patina::n(u, v, 5, 5, 5, s + 3) - 0.5).abs();
                            let vein: f32 = Patina::ss(0.012, 0.001, line) * Patina::ss(0.48, 0.60, big);
                            self.shade(i, 0.965 + 0.05 * fine);
                            if layer == Blocks::X_MARBLE { self.tint(i, 0.62, 0.60, 0.66, vein * 0.5); } else {
                                self.r.add(i, 0.10 * vein);
                                self.g.add(i, 0.08 * vein);
                            }
                            self.h.add(i, 0.03 * fine);
                            Patina::marks(u, v, 12, 0.22, s + 4, &m);
                            if m[1] > 0.86 {
                                self.shade(i, 1. - 0.10 * m[0]);
                                self.h.sub(i, 0.12 * m[0]);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    /// Bakes soft light: what stands out catches a little, what lies deep stays darker, slopes lean toward a light from above left.
    pub fn light(&self, k: f32) {
        let R: i32 = max(2, self.N.get() / 64);
        let a: Arr<f32> = Arr::<f32>::new(self.N.get() * self.N.get());
        let c: Arr<f32> = Arr::<f32>::new(self.N.get() * self.N.get());
        let w: f32 = 1. / (2 * R + 1) as f32;
        for y in 0..self.N.get() {
            let mut t: f32 = 0.;
            for x in -R..=R { t += self.h[(x & self.N.get() - 1) + y * self.N.get()]; }
            for x in 0..self.N.get() {
                a.set(x + y * self.N.get(), t * w);
                t += self.h[(x + R + 1 & self.N.get() - 1) + y * self.N.get()] - self.h[(x - R & self.N.get() - 1) + y * self.N.get()];
            }
        }
        for x in 0..self.N.get() {
            let mut t: f32 = 0.;
            for y in -R..=R { t += a[x + (y & self.N.get() - 1) * self.N.get()]; }
            for y in 0..self.N.get() {
                c.set(x + y * self.N.get(), t * w);
                t += a[x + (y + R + 1 & self.N.get() - 1) * self.N.get()] - a[x + (y - R & self.N.get() - 1) * self.N.get()];
            }
        }
        for y in 0..self.N.get() {
            for x in 0..self.N.get() {
                let i: i32 = x + y * self.N.get();
                let deep: f32 = max(-0.5, min(0.4, self.h[i] - c[i]));
                let dx: f32 = self.h[(x + 1 & self.N.get() - 1) + y * self.N.get()] - self.h[(x - 1 & self.N.get() - 1) + y * self.N.get()];
                let dy: f32 = self.h[x + (y + 1 & self.N.get() - 1) * self.N.get()] - self.h[x + (y - 1 & self.N.get() - 1) * self.N.get()];
                let sl: f32 = max(-0.35, min(0.35, (dx + dy) * 1.1));
                self.shade(i, 1. + k * (0.62 * deep + 0.20 * sl));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Family(pub i16);
#[derive(Default)]
pub struct FamilyData {}
rt::kinds!(Family, FamilyData, FamilyStatics, "hp.Patina.Family", ["STONE", "BRICK", "SOIL", "WOOD", "BARK", "PLASTER", "METAL", "ROOF", "STRAW", "CLOTH",
    "GLASSY", "NONE"]);
/// What all of `Family` share.
#[derive(Default)]
pub struct FamilyStatics { pub all: rt::shared::Kinds<Family, FamilyData>, }
static FAMILY_STATICS: rt::shared::Statics<FamilyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Family {
    pub const STONE: Family = Family(0);
    pub const BRICK: Family = Family(1);
    pub const SOIL: Family = Family(2);
    pub const WOOD: Family = Family(3);
    pub const BARK: Family = Family(4);
    pub const PLASTER: Family = Family(5);
    pub const METAL: Family = Family(6);
    pub const ROOF: Family = Family(7);
    pub const STRAW: Family = Family(8);
    pub const CLOTH: Family = Family(9);
    pub const GLASSY: Family = Family(10);
    pub const NONE: Family = Family(11);
    #[inline]
    pub fn st() -> &'static FamilyStatics { FAMILY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FamilyStatics) { st.all.make(12, Family); }
    pub fn construct(self) {}
}

