//! Fingers that follow a shape, each on a spring of its own, see Fingers.update.
use super::turn::*;

/// Numbers of a hand's shape.
pub const N: usize = 8;
/// Bones of the fingers of one hand: three each of index, middle, ring and little finger and thumb.
pub const BONES: usize = 15;
#[repr(C)]
pub struct Hands {
    now: [[f64; N]; 2],
    vel: [[f64; N]; 2],
    last: [V; 2],
    sweep: [[f64; 2]; 2],
    t: f64,
    fresh: f64,
}
/// What both hands (right, left) are to do and where they are in the world.
#[repr(C)]
pub struct Asked {
    dt: f64,
    size: f64,
    chest: V,
    has_hold: [f64; 2],
    want: [[f64; N]; 2],
    turn: [Q; 2],
    at: [V; 2],
}
/// The turn away from straight of each finger, see Fingers.PLACE.
const ASIDE: [f64; 4] = [0.105, 0.025, -0.060, -0.155];
/// The thumb's bones stretched out, beside the hand and closed over the fingers, see Fingers.THUMB_WAY.
const THUMB: [[V; 3]; 3] = [
    [[0.64, 0.70, 0.32], [0.80, 0.58, 0.15], [0.90, 0.42, 0.05]],
    [[0.80, 0.52, 0.30], [0.95, 0.28, 0.12], [0.99, 0.12, 0.06]],
    [[0.60, 0.36, 0.71], [0.55, -0.52, 0.65], [0.22, -0.95, 0.20]],
];

impl Hands {
    pub fn update(&mut self, a: &Asked, out: &mut [[Q; BONES]; 2]) {
        let dt = a.dt.min(0.05);
        self.t += dt;
        let (t, fresh) = (self.t, self.fresh != 0.);
        for s in 0..2 {
            let sd = if s == 0 { -1. } else { 1. };
            let (side, held, want) = (s as f64, a.has_hold[s] != 0., &a.want[s]);
            // how the hand sweeps through the air, as seen from the body: towards the thumb and towards the palm
            if dt > 1e-5 {
                let q = a.turn[s];
                let tip = rot(q, [0.06 * sd * a.size, -0.104 * a.size, 0.]);
                let x: V = std::array::from_fn(|i| a.at[s][i] + tip[i] - a.chest[i]);
                let d: V = std::array::from_fn(|i| if fresh { 0. } else { (x[i] - self.last[s][i]) / dt / a.size });
                self.last[s] = x;
                let mut go = [dot(d, rot(q, [0., 0., 1.])), dot(d, rot(q, [-0.866 * sd, -0.5, 0.]))];
                if go[0].abs() + go[1].abs() > 14. {
                    go = [0.; 2];
                }
                let k = 1. - (-dt * 26.).exp();
                for (w, g) in self.sweep[s].iter_mut().zip(go) {
                    *w += (g - *w) * k;
                }
            }
            let sweep = self.sweep[s];
            let tight: f64 = want[..4].iter().map(|v| v / 4.).sum();
            let free = (1. - tight * 1.15).max(0.) * if held { 0.15 } else { 1. };
            let air = (-sweep[1] * 0.11).clamp(-0.30, 0.30) * free;
            for (i, &base) in want.iter().enumerate() {
                let f = i as f64;
                let mut want = base;
                if i < 4 {
                    let life = 0.040 * (t * 0.83 + f * 0.75 + side * 2.).sin() + 0.026 * (t * 2.17 + f * 1.3 + side).sin() + 0.018 * (t * 0.31 + f * 2.1).sin();
                    want += air * (0.8 + 0.12 * f) + free * life;
                } else if i == 4 {
                    want += free * (0.05 * (t * 0.57 + side).sin() + (sweep[1].abs() * 0.05).min(0.25));
                } else if i < 7 {
                    want += free * 0.05 * (t * 0.69 + f + side * 3.).sin();
                }
                let (o, v) = (&mut self.now[s][i], &mut self.vel[s][i]);
                if fresh {
                    (*o, *v) = (want, 0.);
                    continue;
                }
                let quick = if i < 4 { 19. - f * 2.1 } else if i == 4 { 13. } else { 17. };
                let n = ((dt * 120.).ceil() as i32).max(1);
                let z = dt / n as f64;
                for _ in 0..n {
                    *v = (*v + quick * quick * (want - *o) * z) / (1. + 2. * 0.62 * quick * z + quick * quick * z * z);
                    *o += *v * z;
                }
                if i < 4 && *o > 1.04 {
                    (*o, *v) = (1.04, 0.);
                }
            }
            write(sd, &self.now[s], (-sweep[0] * 0.055).clamp(-0.16, 0.16) * free, &mut out[s]);
        }
        self.fresh = 0.;
    }
}
fn write(sd: f64, o: &[f64; N], lean: f64, out: &mut [Q; BONES]) {
    let palm = [-0.866 * sd, -0.5, 0.];
    for f in 0..4 {
        let (a, c, kn) = (ASIDE[f], o[f], o[7]);
        let up = if c < 0. { c * 1.55 } else { c * (1. + kn) * 1.55 };
        let mid = c.max(0.) * (1. - kn * 0.45) * 1.74;
        let end = c.max(0.) * (1. - kn * 0.55) * 1.10;
        let shut = c.clamp(0., 1.);
        let aside = a * (o[4] * (1. - 0.8 * shut) - 1.) + lean * (0.8 + 0.1 * f as f64) * (1. - shut);
        let side = axis(palm, aside * sd);
        let bend = rot(axis(palm, a * sd), [0., 0., 1.]);
        out[f * 3..f * 3 + 3].copy_from_slice(&[mul(axis([0., 0., 1.], -up * sd), side), axis(bend, -mid * sd), axis(bend, -end * sd)]);
    }
    let turn = |w: V| [sd * (0.5 * w[0] - 0.866 * w[2]), -0.866 * w[0] - 0.5 * w[2], w[1]];
    let (inn, cu, wide) = (o[5].clamp(-0.2, 1.), o[6].clamp(0., 1.), o[4].clamp(0., 1.3));
    let mut was = ID;
    for j in 0..3 {
        let k = [inn, 0.5 * inn + 0.5 * cu, cu * 0.8 + 0.2 * inn][j];
        let w: V = std::array::from_fn(|m| {
            let open = THUMB[1][j][m] + (THUMB[0][j][m] - THUMB[1][j][m]) * wide;
            open + (THUMB[2][j][m] - open) * k
        });
        let g = between(turn(unit(THUMB[0][j])), turn(w));
        out[12 + j] = mul(inv(was), g);
        was = g;
    }
}
