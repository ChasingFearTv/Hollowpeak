#[allow(unused_imports)]
use crate::prelude::*;

/// Seeded simplex noise and hashing. Immutable after construction, so every worker thread shares one instance.
#[derive(Default)]
#[repr(C)]
pub struct Noise {
    pub p: Fin<Arr<i32>>,
    pub gx: Fin<Arr<f64>>,
    pub gy: Fin<Arr<f64>>,
    pub g3: Fin<Arr<i32>>,
    pub mix: Fin<i32>,
    pub core: Vol<Seg>,
    pub lock_: Monitor,
}
impl rt::Obj for Noise {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 324, name: "hp.Noise", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.gx, to);
        rt::cycles::see(&self.gy, to);
        rt::cycles::see(&self.g3, to);
        self.core.see(to);
    }
}
/// What all of `Noise` share.
#[derive(Default)]
pub struct NoiseStatics {
    pub E: Fin<Arr<i32>>,
    pub F2: Fin<f64>,
    pub G2: Fin<f64>,
}
static NOISE_STATICS: rt::shared::Statics<NoiseStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Noise {
    pub const F3: f64 = 1_f64 / 3.;
    pub const G3: f64 = 1_f64 / 6.;
    #[inline]
    pub fn st() -> &'static NoiseStatics { NOISE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static NoiseStatics) {
        Fin::init(&st.E, arr![1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1, 0, 1, 0, 1, -1, 0, 1, 1, 0, -1, -1, 0, -1, 0, 1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1]);
        Fin::init(&st.F2, 0.5 * ((3_f64).sqrt() - 1.));
        Fin::init(&st.G2, (3. - (3_f64).sqrt()) / 6.);
    }
    pub fn new(seed: i32) -> Ref<Noise> {
        let it = Ref::<Noise>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i32) {
        Fin::init(&self.p, Arr::<i32>::new(512));
        Fin::init(&self.gx, Arr::<f64>::new(256));
        Fin::init(&self.gy, Arr::<f64>::new(256));
        Fin::init(&self.g3, Arr::<i32>::new(768));
        Fin::init(&self.mix, (seed ^ 0x5bd1e995) * 1540483477);
        let r: Ref<Rng> = Rng::new(seed);
        let a: Arr<i32> = Arr::<i32>::new(256);
        for i in 0..256 { a.set(i, i); }
        for i in (1..=255).rev() {
            let j: i32 = r.set_next(i + 1);
            let t: i32 = a[i];
            a.set(i, a[j]);
            a.set(j, t);
        }
        for i in 0..512 { self.p.set(i, a[i & 255]); }
        for i in 0..256 {
            let t: f64 = i as f64 / 256. * PI * 2.;
            self.gx.set(i, t.cos());
            self.gy.set(i, t.sin());
            let k: i32 = i % 12 * 3;
            self.g3.set(i * 3, Noise::st().E[k]);
            self.g3.set(i * 3 + 1, Noise::st().E[k + 1]);
            self.g3.set(i * 3 + 2, Noise::st().E[k + 2]);
        }
    }
    /// The same tables in Rust.
    pub fn core(&self) -> Seg {
        let mut c: Seg = self.core.get();
        if c.is_null() {
            {
                let _in = self.lock_.enter(); c = self.core.get();
                if c.is_null() {
                    self.core.set({ c = Core::noise(&me(self), &self.p, &self.gx, &self.gy, &self.g3, self.mix.get()); c.clone() });
                }
            }
        }
        c
    }
    pub fn hash(&self, a: i32, b: i32, c: i32) -> f64 {
        let mut h: i32 = a * 374761393 ^ b * 668265263 ^ c * 1274126177 ^ self.mix.get();
        h = (h ^ (h as u32 >> 13) as i32) * 1274126177;
        h ^= (h as u32 >> 16) as i32;
        h *= 0x85ebca6b_u32 as i32;
        h ^= (h as u32 >> 13) as i32;
        (h as i64 & 0xffffffff) as f64 / 4294967296.
    }
    pub fn fl(v: f64) -> i32 {
        let i: i32 = v as i32;
        if v < i as f64 { i - 1 } else { i }
    }
    pub fn n2(&self, x: f64, y: f64) -> f64 {
        let s: f64 = (x + y) * Noise::st().F2.get();
        let i: i32 = Noise::fl(x + s);
        let j: i32 = Noise::fl(y + s);
        let t: f64 = (i + j) as f64 * Noise::st().G2.get();
        let x0: f64 = x - i as f64 + t;
        let y0: f64 = y - j as f64 + t;
        let i1: i32 = if x0 > y0 { 1 } else { 0 };
        let j1: i32 = 1 - i1;
        let x1: f64 = x0 - i1 as f64 + Noise::st().G2.get();
        let y1: f64 = y0 - j1 as f64 + Noise::st().G2.get();
        let x2: f64 = x0 - 1. + 2. * Noise::st().G2.get();
        let y2: f64 = y0 - 1. + 2. * Noise::st().G2.get();
        let ii: i32 = i & 255;
        let jj: i32 = j & 255;
        let mut n: f64 = 0.;
        let mut q: f64 = 0.5 - x0 * x0 - y0 * y0;
        if q > 0. {
            let g: i32 = self.p[ii + self.p[jj]];
            q *= q;
            n += q * q * (self.gx[g] * x0 + self.gy[g] * y0);
        }
        q = 0.5 - x1 * x1 - y1 * y1;
        if q > 0. {
            let g: i32 = self.p[ii + i1 + self.p[jj + j1]];
            q *= q;
            n += q * q * (self.gx[g] * x1 + self.gy[g] * y1);
        }
        q = 0.5 - x2 * x2 - y2 * y2;
        if q > 0. {
            let g: i32 = self.p[ii + 1 + self.p[jj + 1]];
            q *= q;
            n += q * q * (self.gx[g] * x2 + self.gy[g] * y2);
        }
        n * 99.2
    }
    pub fn n3(&self, x: f64, y: f64, z: f64) -> f64 {
        let s: f64 = (x + y + z) * Noise::F3;
        let i: i32 = Noise::fl(x + s);
        let j: i32 = Noise::fl(y + s);
        let k: i32 = Noise::fl(z + s);
        let t: f64 = (i + j + k) as f64 * Noise::G3;
        let x0: f64 = x - i as f64 + t;
        let y0: f64 = y - j as f64 + t;
        let z0: f64 = z - k as f64 + t;
        let mut i1: i32 = Default::default();
        let mut j1: i32 = Default::default();
        let mut k1: i32 = Default::default();
        let mut i2: i32 = Default::default();
        let mut j2: i32 = Default::default();
        let mut k2: i32 = Default::default();
        if x0 >= y0 {
            if y0 >= z0 {
                i1 = 1;
                j1 = 0;
                k1 = 0;
                i2 = 1;
                j2 = 1;
                k2 = 0;
            } else if x0 >= z0 {
                i1 = 1;
                j1 = 0;
                k1 = 0;
                i2 = 1;
                j2 = 0;
                k2 = 1;
            } else {
                i1 = 0;
                j1 = 0;
                k1 = 1;
                i2 = 1;
                j2 = 0;
                k2 = 1;
            }
        } else {
            if y0 < z0 {
                i1 = 0;
                j1 = 0;
                k1 = 1;
                i2 = 0;
                j2 = 1;
                k2 = 1;
            } else if x0 < z0 {
                i1 = 0;
                j1 = 1;
                k1 = 0;
                i2 = 0;
                j2 = 1;
                k2 = 1;
            } else {
                i1 = 0;
                j1 = 1;
                k1 = 0;
                i2 = 1;
                j2 = 1;
                k2 = 0;
            }
        }
        let ii: i32 = i & 255;
        let jj: i32 = j & 255;
        let kk: i32 = k & 255;
        32. * (self.c3(x0, y0, z0, self.p[ii + self.p[jj + self.p[kk]]]) + self.c3(x0 - i1 as f64 + Noise::G3, y0 - j1 as f64 + Noise::G3, z0 - k1 as f64
            + Noise::G3, self.p[ii + i1 + self.p[jj + j1 + self.p[kk + k1]]]) + self.c3(x0 - i2 as f64 + 2. * Noise::G3, y0 - j2 as f64 + 2. * Noise::G3,
            z0 - k2 as f64 + 2. * Noise::G3, self.p[ii + i2 + self.p[jj + j2 + self.p[kk + k2]]]) + self.c3(x0 - 0.5, y0 - 0.5, z0 - 0.5, self.p[ii + 1
            + self.p[jj + 1 + self.p[kk + 1]]]))
    }
    pub fn c3(&self, x: f64, y: f64, z: f64, mut g: i32) -> f64 {
        let mut q: f64 = 0.6 - x * x - y * y - z * z;
        if q <= 0. { return 0.; }
        g *= 3;
        q *= q;
        q * q * (self.g3[g] as f64 * x + self.g3[g + 1] as f64 * y + self.g3[g + 2] as f64 * z)
    }
    pub fn clamp(v: f64, a: f64, b: f64) -> f64 { if v < a { a } else if v > b { b } else { v } }
    pub fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
    pub fn ss(a: f64, b: f64, x: f64) -> f64 {
        let t: f64 = Noise::clamp((x - a) / (b - a), 0., 1.);
        t * t * (3. - 2. * t)
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Rng { pub s: Var<i32>, }
impl rt::Obj for Rng {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 325, name: "hp.Noise$Rng", above: &[] };
}
#[allow(dead_code)]
impl Rng {
    pub fn new(seed: i32) -> Ref<Rng> {
        let it = Ref::<Rng>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i32) { self.s.set(seed); }
    pub fn next(&self) -> f64 {
        self.s.add(0x6d2b79f5);
        let mut t: i32 = (self.s.get() ^ (self.s.get() as u32 >> 15) as i32) * (1 | self.s.get());
        t = t + (t ^ (t as u32 >> 7) as i32) * (61 | t) ^ t;
        ((t ^ (t as u32 >> 14) as i32) as i64 & 0xffffffff) as f64 / 4294967296.
    }
    pub fn set_next(&self, n: i32) -> i32 { (self.next() * n as f64) as i32 }
}

