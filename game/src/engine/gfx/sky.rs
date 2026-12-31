#[allow(unused_imports)]
use crate::prelude::*;

/// Sun, moon, sky light, haze, mist and clouds for a time of day (0 midnight, .25 sunrise, .5 noon, .75 sunset). A game may overwrite any field after set().
#[derive(Default)]
#[repr(C)]
pub struct Sky {
    pub time: Var<f64>,
    pub clock: Var<f64>,
    pub sun: Fin<Arr<f32>>,
    pub sun_real: Fin<Arr<f32>>,
    pub sun_col: Fin<Arr<f32>>,
    pub amb: Fin<Arr<f32>>,
    pub gnd: Fin<Arr<f32>>,
    pub zen: Fin<Arr<f32>>,
    pub hor: Fin<Arr<f32>>,
    pub glow: Fin<Arr<f32>>,
    // Night sky above and at the horizon.
    /// Sunlight outside the air.
    pub day: Var<f32>,
    pub stars: Var<f32>,
    pub cave: Var<f32>,
    pub shaft: Var<f32>,
    pub cloud_cover: Var<f32>,
    pub cloud_base: Var<f32>,
    pub cloud_top: Var<f32>,
    pub cirrus: Var<f32>,
    pub sea_level: Var<f32>,
    pub wind: Var<f32>,
    pub wind_dir: Var<f64>,
    pub underwater: Var<bool>,
    /// Haze per metre at sea level, valley mist per metre, how high mist stands, and thin haze near the ground that makes sun rays visible.
    pub haze: Var<f32>,
    pub mist: Var<f32>,
    pub mist_height: Var<f32>,
    pub rays: Var<f32>,
    /// Up to 8 clouds of spray: position, radius; and their density.
    pub spray: Fin<Arr<f32>>,
    pub spray_density: Fin<Arr<f32>>,
    pub sprays: Var<i32>,
    pub last: Var<f64>,
    pub sc: Fin<Arr<f64>>,
    pub sk: Fin<Arr<f64>>,
}
impl rt::Obj for Sky {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 114, name: "engine.gfx.Sky", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.sun, to);
        rt::cycles::see(&self.sun_real, to);
        rt::cycles::see(&self.sun_col, to);
        rt::cycles::see(&self.amb, to);
        rt::cycles::see(&self.gnd, to);
        rt::cycles::see(&self.zen, to);
        rt::cycles::see(&self.hor, to);
        rt::cycles::see(&self.glow, to);
        rt::cycles::see(&self.spray, to);
        rt::cycles::see(&self.spray_density, to);
        rt::cycles::see(&self.sc, to);
        rt::cycles::see(&self.sk, to);
    }
}
/// What all of `Sky` share.
#[derive(Default)]
pub struct SkyStatics {
    pub MOON: Fin<Arr<f32>>,
    pub NZ: Fin<Arr<f32>>,
    pub NH: Fin<Arr<f32>>,
    pub NA: Fin<Arr<f32>>,
}
static SKY_STATICS: rt::shared::Statics<SkyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Sky {
    pub const STRENGTH: f64 = 8.4;
    #[inline]
    pub fn st() -> &'static SkyStatics { SKY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SkyStatics) {
        Fin::init(&st.MOON, arr![0.42, 0.60, 1.02]);
        Fin::init(&st.NZ, arr![0.011, 0.024, 0.080]);
        Fin::init(&st.NH, arr![0.046, 0.086, 0.185]);
        Fin::init(&st.NA, arr![0.115, 0.170, 0.325]);
    }
    pub fn new() -> Ref<Sky> {
        let it = Ref::<Sky>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.time.set(0.4);
        Fin::init(&self.sun, arr![0., 1., 0.]);
        Fin::init(&self.sun_real, arr![0., 1., 0.]);
        Fin::init(&self.sun_col, Arr::<f32>::new(3));
        Fin::init(&self.amb, Arr::<f32>::new(3));
        Fin::init(&self.gnd, Arr::<f32>::new(3));
        Fin::init(&self.zen, Arr::<f32>::new(3));
        Fin::init(&self.hor, Arr::<f32>::new(3));
        Fin::init(&self.glow, Arr::<f32>::new(3));
        self.shaft.set(1.);
        self.cloud_cover.set(0.5);
        self.cloud_base.set(430.);
        self.cloud_top.set(930.);
        self.cirrus.set(0.5);
        self.wind.set(1.);
        self.wind_dir.set(0.7);
        self.haze.set(3.4e-5);
        self.mist.set(0.003);
        self.mist_height.set(7.);
        self.rays.set(4e-4);
        Fin::init(&self.spray, Arr::<f32>::new(32));
        Fin::init(&self.spray_density, Arr::<f32>::new(8));
        self.last.set(-9.);
        Fin::init(&self.sc, Arr::<f64>::new(3));
        Fin::init(&self.sk, Arr::<f64>::new(3));
    }
    /// Eyes adapt: dusk and dawn are shown brighter than a camera with fixed settings would.
    pub fn adapt(e: f64) -> f64 {
        let q: f64 = (e + 0.02) / 0.13;
        1. + 1.9 * (-q * q).exp()
    }
    pub fn set(&self, t: f64) {
        self.time.set(t - t.floor());
        let a: f64 = (self.time.get() - 0.25) * PI * 2.;
        let el: f64 = a.sin();
        let c: f64 = a.cos();
        let x: f64 = c * 0.88;
        let y: f64 = el;
        let z: f64 = 0.47 * (el.abs() * 0.55 + 0.45);
        let L: f64 = (x * x + y * y + z * z).sqrt();
        let e: f64 = y / L;
        self.sun_real.set(0, (x / L) as f32);
        self.sun_real.set(1, e as f32);
        self.sun_real.set(2, (z / L) as f32);
        let k: f64 = Sky::STRENGTH * Sky::adapt(e);
        if (e - self.last.get()).abs() > 2e-4 {
            self.last.set(e);
            let tr: Arr<f64> = crate::engine::gfx::air::Air::through(0.2, max(e, 0.004), 24);
            let s: Arr<f64> = crate::engine::gfx::air::Air::sky(max(-0.3, e));
            for i in 0..3 {
                self.sc.set(i, tr[i]);
                self.sk.set(i, s[i]);
            }
        }
        let mut night: f64 = max(0., min(1., (0.06 - e) / 0.22));
        night = night * night * (3. - 2. * night);
        let moon: bool = e < -0.05;
        let fade: f64 = if moon { min(1., (-0.05 - e) / 0.10) } else { min(1., max(0., (e + 0.05) / 0.07)) };
        let g: f64 = (self.sc[0] + self.sc[1] + self.sc[2]) / 3.;
        let sg: f64 = self.sk[0] * 0.3 + self.sk[1] * 0.5 + self.sk[2] * 0.2;
        for i in 0..3 {
            self.glow.set(i, k as f32);
            let s: f64 = (self.sc[i] * 0.90 + g * 0.10) * k / PI;
            self.sun_col.set(i, ((if moon { Sky::st().MOON[i] as f64 } else { s }) * fade) as f32);
            self.sun.set(i, if moon { -self.sun_real[i] } else { self.sun_real[i] });
            self.zen.set(i, (Sky::st().NZ[i] as f64 * night) as f32);
            self.hor.set(i, (Sky::st().NH[i] as f64 * night) as f32);
            self.amb.set(i, ((self.sk[i] * 0.72 + sg * 0.28) * k * 1.42 + Sky::st().NA[i] as f64 * night + 0.012) as f32);
        }
        for i in 0..3 {
            self.gnd.set(i, (self.amb[i] as f64 * 0.30 + (self.sun_col[i] * max(0., self.sun[1])) as f64 * arr![0.15, 0.145, 0.10][i]) as f32);
        }
        let my: f64 = max(self.sun[1] as f64, 0.07);
        let m: f64 = ((self.sun[0] * self.sun[0]) as f64 + my * my + (self.sun[2] * self.sun[2]) as f64).sqrt();
        self.sun.set(0, (self.sun[0] as f64 / m) as f32);
        self.sun.set(1, (my / m) as f32);
        self.sun.set(2, (self.sun[2] as f64 / m) as f32);
        self.day.set(max(0., min(1., (e + 0.12) / 0.4)) as f32);
        self.stars.set(max(0., min(1., (-e + 0.02) / 0.16)) as f32);
    }
}

