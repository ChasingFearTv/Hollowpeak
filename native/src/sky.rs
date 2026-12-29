//! CPU atmosphere from engine.gfx.Air and Sky.set. Distances in km.
use glam::{DVec3 as V, Vec3};
use std::f64::consts::PI;
const RAY: V = V::new(0.005802, 0.013558, 0.0331);
const OZO: V = V::new(0.000650, 0.001881, 0.000085);
const MIE: f64 = 0.003996;
const RG: f64 = 6360.;
fn extent(r: f64, mu: f64) -> f64 {
    -r * mu + (r * r * (mu * mu - 1.) + 6460. * 6460.).max(0.).sqrt()
}
fn medium(h: f64) -> V {
    V::new(
        (-h / 8.).exp(),
        (-h / 1.2).exp(),
        (1. - (h - 25.).abs() / 15.).max(0.),
    )
}
fn transmission(v: V) -> V {
    (-(RAY * v.x + (MIE + 0.0044) * v.y + OZO * v.z)).exp()
}
fn through(h: f64, mu: f64, steps: usize) -> V {
    let r = RG + h;
    if mu < 0. && r * r * (mu * mu - 1.) + RG * RG >= 0. {
        return V::ZERO;
    }
    let len = extent(r, mu);
    let mut optical = V::ZERO;
    let mut last = 0.;
    for i in 1..=steps {
        let q = i as f64 / steps as f64;
        let end = len * q * q;
        let t = (last + end) * 0.5;
        optical += medium(((r * r + t * t + 2. * r * mu * t).sqrt() - RG).max(0.)) * (end - last);
        last = end;
    }
    transmission(optical)
}
fn sky(sun_y: f64) -> V {
    let sx = (1. - sun_y * sun_y).sqrt();
    let mut sum = V::ZERO;
    let mut weights = 0.;
    for j in 0..4 {
        for i in 0..6 {
            let y = (j as f64 + 0.5) / 4.;
            let s = (1. - y * y).sqrt();
            let az = (i as f64 + 0.5) / 6. * PI;
            let x = s * az.cos();
            let z = s * az.sin();
            let mu = x * sx + y * sun_y;
            let r = RG + 0.2;
            let len = extent(r, y);
            let pr = 3. / (16. * PI) * (1. + mu * mu);
            let g = 0.78;
            let pm = (3. / (8. * PI) * (1. - g * g) * (1. + mu * mu)
                / ((2. + g * g) * (1. + g * g - 2. * g * mu).powf(1.5)))
            .min(6.);
            let mut optical = V::ZERO;
            let mut last = 0.;
            weights += y;
            for k in 1..=14 {
                let q = k as f64 / 14.;
                let end = len * q * q;
                let t = (last + end) * 0.5;
                let dt = end - last;
                last = end;
                let p = V::new(x * t, r + y * t, z * t);
                let rr = p.length();
                let h = (rr - RG).max(0.);
                let ms = (p.x * sx + p.y * sun_y) / rr;
                let m = medium(h);
                optical += m * dt;
                let tr = through(h, ms, 10);
                let more = 0.055 * ((ms + 0.12) / 0.35).clamp(0., 1.);
                sum += y
                    * dt
                    * transmission(optical - m * dt * 0.5)
                    * ((RAY * m.x * pr + MIE * m.y * pm) * tr
                        + (RAY * m.x + MIE * m.y) * more * (0.4 + 0.6 * tr));
            }
        }
    }
    sum / weights
}
pub struct Sky {
    pub sun: Vec3,
    pub color: Vec3,
    pub ambient: Vec3,
    pub ground: Vec3,
    pub day: f32,
    last: f64,
    sc: V,
    sk: V,
}
impl Default for Sky {
    fn default() -> Self {
        Self {
            sun: Vec3::Y,
            color: Vec3::ZERO,
            ambient: Vec3::ZERO,
            ground: Vec3::ZERO,
            day: 0.,
            last: -9.,
            sc: V::ZERO,
            sk: V::ZERO,
        }
    }
}
fn sun_direction(time: f64) -> V {
    let a = (time.fract() - 0.25) * 2. * PI;
    V::new(a.cos() * 0.88, a.sin(), 0.47 * (a.sin().abs() * 0.55 + 0.45)).normalize()
}
pub fn daylight(time: f64) -> f32 {
    ((sun_direction(time).y + 0.12) / 0.4).clamp(0., 1.) as f32
}
impl Sky {
    pub fn set(&mut self, time: f64) {
        let real = sun_direction(time);
        let e = real.y;
        if (e - self.last).abs() > 0.0002 {
            self.last = e;
            self.sc = through(0.2, e.max(0.004), 24);
            self.sk = sky(e.max(-0.3));
        }
        let q = (e + 0.02) / 0.13;
        let k = 8.4 * (1. + 1.9 * (-q * q).exp());
        let night = ((0.06 - e) / 0.22).clamp(0., 1.);
        let night = night * night * (3. - 2. * night);
        let moon = e < -0.05;
        let mut sun = if moon { -real } else { real };
        let col = if moon {
            V::new(0.42, 0.60, 1.02) * ((-0.05 - e) / 0.1).min(1.)
        } else {
            (self.sc * 0.9 + self.sc.element_sum() / 3. * 0.1) * k / PI
                * ((e + 0.05) / 0.07).clamp(0., 1.)
        };
        let amb = (self.sk * 0.72 + self.sk.dot(V::new(0.3, 0.5, 0.2)) * 0.28) * k * 1.42
            + V::new(0.115, 0.17, 0.325) * night
            + 0.012;
        self.ground = (amb * 0.30 + col * sun.y.max(0.) * V::new(0.15, 0.145, 0.10)).as_vec3();
        sun.y = sun.y.max(0.07);
        self.sun = sun.normalize().as_vec3();
        self.color = col.as_vec3();
        self.ambient = amb.as_vec3();
        self.day = ((e + 0.12) / 0.4).clamp(0., 1.) as f32;
    }
}
#[test]
fn java_sky() {
    let mut s = Sky::default();
    for (time, sun, ambient) in [
        (0., [0.42, 0.6, 1.02], [0.127, 0.182, 0.337]),
        (
            0.25,
            [0.56489223, 0.08406865, 0.023009196],
            [0.16161434, 0.17186055, 0.23991771],
        ),
        (
            0.42,
            [2.4503446, 2.2468874, 1.9606886],
            [0.19437495, 0.28812307, 0.46271312],
        ),
    ] {
        s.set(time);
        assert!(s.color.abs_diff_eq(Vec3::from(sun), 1e-6));
        assert!(s.ambient.abs_diff_eq(Vec3::from(ambient), 1e-6));
    }
}
