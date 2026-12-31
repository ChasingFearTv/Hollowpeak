#[allow(unused_imports)]
use crate::prelude::*;

/// Light in an earth-like atmosphere, worked out on the processor: colour of the sun after passing the air and average light from the sky. Matches
/// res/shaders/air.glsl.
pub struct Air;
/// What all of `Air` share.
#[derive(Default)]
pub struct AirStatics {
    pub RAY: Fin<Arr<f64>>,
    pub OZO: Fin<Arr<f64>>,
}
static AIR_STATICS: rt::shared::Statics<AirStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Air {
    pub const RG: f64 = 6360.;
    pub const RT: f64 = 6460.;
    pub const MIE: f64 = 3.996e-3;
    pub const MIEA: f64 = 4.4e-3;
    #[inline]
    pub fn st() -> &'static AirStatics { AIR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static AirStatics) {
        Fin::init(&st.RAY, arr![5.802e-3, 13.558e-3, 33.1e-3]);
        Fin::init(&st.OZO, arr![0.650e-3, 1.881e-3, 0.085e-3]);
    }
    pub fn ray(h: f64) -> f64 { (-h / 8.).exp() }
    pub fn mie(h: f64) -> f64 { (-h / 1.2).exp() }
    pub fn ozo(h: f64) -> f64 { max(0., 1. - (h - 25.).abs() / 15.) }
    /// Share of light that reaches a height (km) from outside the air at the given sine of elevation.
    pub fn through(h: f64, mu: f64, steps: i32) -> Arr<f64> {
        let r: f64 = Air::RG + h;
        let d: f64 = r * r * (mu * mu - 1.) + Air::RG * Air::RG;
        if mu < 0. && d >= 0. { return Arr::<f64>::new(3); }
        let L: f64 = -r * mu + max(0., r * r * (mu * mu - 1.) + Air::RT * Air::RT).sqrt();
        let mut a: f64 = 0.;
        let mut b: f64 = 0.;
        let mut c: f64 = 0.;
        let mut last: f64 = 0.;
        for i in 0..steps {
            let q: f64 = (i as f64 + 1.) / steps as f64;
            let t1: f64 = L * q * q;
            let t: f64 = (last + t1) / 2.;
            let dt: f64 = t1 - last;
            let y: f64 = max(0., (r * r + t * t + 2. * r * mu * t).sqrt() - Air::RG);
            last = t1;
            a += Air::ray(y) * dt;
            b += Air::mie(y) * dt;
            c += Air::ozo(y) * dt;
        }
        let o: Arr<f64> = Arr::<f64>::new(3);
        for k in 0..3 { o.set(k, (-(Air::st().RAY[k] * a + (Air::MIE + Air::MIEA) * b + Air::st().OZO[k] * c)).exp()); }
        o
    }
    /// Light arriving from the whole sky on level ground, divided by pi, for sunlight of strength 1 outside the air.
    pub fn sky(sun_y: f64) -> Arr<f64> {
        let sum: Arr<f64> = Arr::<f64>::new(3);
        let sx: f64 = (1. - sun_y * sun_y).sqrt();
        let mut wsum: f64 = 0.;
        let N: i32 = 14;
        for j in 0..4 {
            for i in 0..6 {
                let y: f64 = (j as f64 + 0.5) / 4.;
                let s: f64 = (1. - y * y).sqrt();
                let az: f64 = (i as f64 + 0.5) / 6. * PI;
                let x: f64 = s * az.cos();
                let z: f64 = s * az.sin();
                let mu: f64 = x * sx + y * sun_y;
                let r: f64 = Air::RG + 0.2;
                let L: f64 = -r * y + (r * r * (y * y - 1.) + Air::RT * Air::RT).sqrt();
                let mut last: f64 = 0.;
                wsum += y;
                let pr: f64 = 3. / (16. * PI) * (1. + mu * mu);
                let g: f64 = 0.78;
                let pm: f64 = min(6., 3. / (8. * PI) * (1. - g * g) * (1. + mu * mu) / ((2. + g * g) * (1. + g * g - 2. * g * mu).powf(1.5)));
                let mut oa: f64 = 0.;
                let mut ob: f64 = 0.;
                let mut oc: f64 = 0.;
                for k in 0..N {
                    let q: f64 = (k as f64 + 1.) / N as f64;
                    let t1: f64 = L * q * q;
                    let t: f64 = (last + t1) / 2.;
                    let dt: f64 = t1 - last;
                    last = t1;
                    let px: f64 = x * t;
                    let py: f64 = r + y * t;
                    let pz: f64 = z * t;
                    let rr: f64 = (px * px + py * py + pz * pz).sqrt();
                    let h: f64 = max(0., rr - Air::RG);
                    let ms: f64 = (px * sx + py * sun_y) / rr;
                    let a: f64 = Air::ray(h);
                    let b: f64 = Air::mie(h);
                    let c: f64 = Air::ozo(h);
                    oa += a * dt;
                    ob += b * dt;
                    oc += c * dt;
                    let T: Arr<f64> = Air::through(h, ms, 10);
                    let more: f64 = 0.055 * max(0., min(1., (ms + 0.12) / 0.35));
                    for w in 0..3 {
                        sum.add(w, y * dt * (-(Air::st().RAY[w] * (oa - a * dt / 2.) + (Air::MIE + Air::MIEA) * (ob - b * dt / 2.)
                            + Air::st().OZO[w] * (oc - c * dt / 2.))).exp() * ((Air::st().RAY[w] * a * pr + Air::MIE * b * pm) * T[w] + (Air::st().RAY[w] * a
                            + Air::MIE * b) * more * (0.4 + 0.6 * T[w])));
                    }
                }
            }
        }
        for w in 0..3 { sum.div(w, wsum); }
        sum
    }
}

