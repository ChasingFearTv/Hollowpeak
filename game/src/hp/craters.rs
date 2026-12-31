#[allow(unused_imports)]
use crate::prelude::*;

/// Places where a star came down: a scorched bowl with a lump of starmetal in the middle.
#[derive(Default)]
#[repr(C)]
pub struct Craters {
    pub g: Fin<Ref<Gen>>,
    pub c: Fin<Ref<gen_::Col>>,
}
impl rt::Obj for Craters {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 179, name: "hp.Craters", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.c, to);
    }
}
/// What all of `Craters` share.
#[derive(Default)]
pub struct CratersStatics { pub NONE: Fin<Arr<f64>>, }
static CRATERS_STATICS: rt::shared::Statics<CratersStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Craters {
    pub const CELL: i32 = 720;
    #[inline]
    pub fn st() -> &'static CratersStatics { CRATERS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static CratersStatics) { Fin::init(&st.NONE, Arr::<f64>::new(0)); }
    pub fn new(g: &Ref<Gen>) -> Ref<Craters> {
        let it = Ref::<Craters>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Gen>) {
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn cell(&self, gx: i32, gz: i32) -> Arr<f64> {
        let k: i64 = Chunk::key(gx, gz);
        let mut o: Arr<f64> = self.g.S.craters.get(&k);
        if !o.is_null() { return o; }
        o = Craters::st().NONE.clone();
        let N: Ref<Noise> = self.g.N.clone();
        if N.hash(gx, gz, 501) < 0.62 {
            for t in 0..5 {
                let r: f64 = 6. + 5. * N.hash(gx, gz, 502);
                let x: f64 = (gx as f64 + 0.1 + 0.8 * N.hash(gx, gz, 503 + t * 2)) * Craters::CELL as f64;
                let z: f64 = (gz as f64 + 0.1 + 0.8 * N.hash(gx, gz, 504 + t * 2)) * Craters::CELL as f64;
                if hypot(x, z) < 220. { continue; }
                self.g.column(x, z, &self.c);
                if self.c.h.get() < (Blocks::SEA + 5) as f64 || self.c.mm.get() > 0.3 || self.c.edge.get() < r * 2. + 8. { continue; }
                let h: f64 = self.c.h.get();
                let mut lo: f64 = h;
                let mut hi: f64 = h;
                for i in 0..8 {
                    self.g.column(x + hpcore::exact::cos(i as f64 * 0.785) * r * 1.4, z + hpcore::exact::sin(i as f64 * 0.785) * r * 1.4, &self.c);
                    lo = min(lo, self.c.h.get());
                    hi = max(hi, self.c.h.get());
                }
                if hi - lo > 3.2 || !self.g.clear(x, z, r * 2. + 6.) || self.g.isles.in_pool(x, z) { continue; }
                o = arr![x, z, r, h];
                break;
            }
        }
        self.g.S.craters.put_quiet(k, o.clone());
        o
    }
    /// The crater whose rim reaches a point, or null.
    pub fn near(&self, x: f64, z: f64, rad: f64) -> Arr<f64> {
        {
            let mut i: i32 = ((x - rad - 24.) / Craters::CELL as f64).floor() as i32;
            while i as f64 <= ((x + rad + 24.) / Craters::CELL as f64).floor() {
                {
                    let mut j: i32 = ((z - rad - 24.) / Craters::CELL as f64).floor() as i32;
                    while j as f64 <= ((z + rad + 24.) / Craters::CELL as f64).floor() {
                        let q: Arr<f64> = self.cell(i, j);
                        if q.len() > 0 && hypot(q[0] - x, q[1] - z) < rad + q[2] * 1.8 { return q; }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        Arr::NULL
    }
    pub fn shape(&self, q: &Arr<f64>, x: f64, z: f64, o: &Ref<gen_::Col>) {
        let d: f64 = hypot(x - q[0], z - q[1]) / (q[2] * (1. + 0.12 * self.g.N.n2(x * 0.2, z * 0.2)));
        if d > 1.8 || o.wl.get() >= 0. { return; }
        let e: f64 = 1. - d * d;
        o.scar.set(1. - Noise::ss(0.75, 1.7, d + 0.2 * self.g.N.n2(x * 0.35, z * 0.35)));
        o.h.set(o.h.get() + (if d < 1. { -q[2] * 0.36 * e + 1.1 * Noise::ss(0.7, 1., d) } else { 1.1 * (1. - Noise::ss(1., 1.75, d)) }));
    }
    pub fn dress(&self, q: &Arr<f64>, p: &Fun<dyn Fn(i32, i32, i32, i32)>) {
        let y: f64 = q[3] - q[2] * 0.36 + 0.3;
        let r: f64 = 1.2 + q[2] * 0.09;
        for i in -3..=3 {
            for j in -2..=3 {
                for k in -3..=3 {
                    let X: i32 = q[0].floor() as i32 + i;
                    let Y: i32 = y.floor() as i32 + j;
                    let Z: i32 = q[1].floor() as i32 + k;
                    let d: f64 = r + 0.35 * self.g.N.n3(X as f64 * 0.9, Y as f64 * 0.9, Z as f64 * 0.9) - (hpcore::exact::pow(X as f64 + 0.5 - q[0], 2.)
                        + hpcore::exact::pow(Y as f64 + 0.5 - y, 2.) + hpcore::exact::pow(Z as f64 + 0.5 - q[1], 2.)).sqrt();
                    if d > -0.9 { crate::hand::dens(p, X, Y, Z, Blocks::STARMETAL, d); }
                }
            }
        }
    }
}

