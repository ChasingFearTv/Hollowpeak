//! Lets the soft parts of a body move with their own weight, see Flesh.java.
use super::turn::*;
use super::{NONE, Rig, place::Each};

struct Part {
    bone: usize,
    off: V,
    vel: V,
    last: V,
    speed: V,
    bend: f64,
}
pub struct Flesh {
    parts: Vec<Part>,
    fresh: bool,
}
impl Flesh {
    pub fn new(rig: &Rig) -> Flesh {
        let one = |bone| Part { bone, off: [0.; 3], vel: [0.; 3], last: [0.; 3], speed: [0.; 3], bend: 0. };
        Flesh { parts: rig.bones.iter().enumerate().filter(|(_, b)| b.flesh && b.parent != NONE).map(|(i, _)| one(i)).collect(), fresh: true }
    }
    pub fn count(&self) -> usize {
        self.parts.len()
    }
    pub fn reset(&mut self) {
        self.fresh = true;
    }
    /// A blow or a hard landing: everything soft is thrown that way.
    pub fn knock(&mut self, v: V) {
        for (i, p) in self.parts.iter_mut().enumerate() {
            p.vel = more(p.vel, v, 0.6 + 0.4 * (i * 7 % 5) as f64 / 4.);
        }
    }
    /// How far the parts have moved from where they rest: the largest distance.
    pub fn most(&self) -> f64 {
        self.parts.iter().map(|p| size(p.off)).fold(0., f64::max)
    }
    /// weight: how heavy each part is and how firmly held by clothing. out: how far each of them swings and how much it swells.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, rig: &Rig, wq: &[Q], wp: &[V], wide: Each<3>, shape: Each<6>, s: f64, dt: f64, firm: f64, weight: &[[f64; 2]], out: &mut [Q]) {
        let dt = dt.min(0.05);
        for ((p, &[heft, held]), out) in self.parts.iter_mut().zip(weight).zip(out) {
            let b = &rig.bones[p.bone];
            let a = rig.anchor(p.bone, wq, wp, wide, shape, s);
            let d = sub(a, p.last);
            let far = d[0].abs() + d[1].abs() + d[2].abs();
            if self.fresh || far.is_nan() || far >= 1.2 * s + 20. * dt || p.off[0].is_nan() {
                p.last = a;
                (p.speed, p.off, p.vel) = ([0.; 3], [0.; 3], [0.; 3]);
            }
            // what the body does to it: sudden changes of speed push the other way
            let mut f: V = std::array::from_fn(|k| {
                let was = p.speed[k];
                p.speed[k] += ((a[k] - p.last[k]) / dt - was) * (dt * 38.).min(1.);
                -(p.speed[k] - was) / dt * 0.32
            });
            p.last = a;
            // the harder the push, the less of it is passed on
            let soft = 1. / (1. + size(f) / 26.);
            f = f.map(|v| v * soft);
            let down = rot(wq[b.parent], [0., -9.8, 0.]);
            let w = 2. * std::f64::consts::PI * b.pitch * (1. + 0.45 * firm) / heft.sqrt();
            let damp = (0.20 + 0.22 * firm) * 2. * w;
            let most = b.most * s * (0.7 + 0.3 * heft) * (1.15 - 0.55 * firm);
            f = more(f, sub([0., -9.8, 0.], down), 0.55);
            let n = ((dt * 140.).ceil() as i32).max(1);
            let h = dt / n as f64;
            for _ in 0..n {
                // solved backwards in time, so no stiffness can make it explode
                let hard = 1. + (size(p.off) / most - 0.6).max(0.) * 5.;
                for k in 0..3 {
                    p.vel[k] = (p.vel[k] + (f[k] - w * w * hard * p.off[k]) * h) / (1. + damp * hard * h + w * w * hard * h * h);
                    p.off[k] += p.vel[k] * h;
                }
            }
            let len = size(p.off);
            if len > most {
                p.off = p.off.map(|v| v * (most / len));
                p.vel = p.vel.map(|v| v * 0.5);
            }
            let k = 1. - held;
            *out = [p.off[0] * k, p.off[1] * k, p.off[2] * k, out[3]];
            if b.flex != NONE {
                let (x, y) = (wq[rig.bones[b.flex].parent], wq[b.flex]);
                let c = (x[0] * y[0] + x[1] * y[1] + x[2] * y[2] + x[3] * y[3]).abs();
                p.bend += ((2. * c.min(1.).acos() / 2.2).min(1.) - p.bend) * (dt * 14.).min(1.);
                out[3] = 1. + b.tense * p.bend * (0.5 + firm);
            }
        }
        self.fresh = false;
    }
}
