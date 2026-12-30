//! Spiders and insects of any proportion: a gait for any number of legs, threats, bites and flinches, see Crawler.pose.
use super::turn::*;
use super::{NONE, Rig, key, ss};
use std::f64::consts::PI;

#[repr(C)]
pub struct Build {
    high: f64,
    len: f64,
    reach: f64,
    fan: f64,
}
/// What one creature is doing, see Crawler.State.
#[repr(C)]
pub struct State {
    phase: f64,
    time: f64,
    seed: f64,
    speed: f64,
    turn: f64,
    look: f64,
    rear: f64,
    attack: f64,
    hurt: f64,
    fold: f64,
    kind: f64,
    lift: [f64; 12],
}
impl Rig {
    /// Hips, belly, head, two jaws, then upper, lower and tip of every leg. out: their turns, then the root in the last one.
    pub fn many(&self, m: &Build, s: &mut State, dt: f64, out: &mut [Q]) -> bool {
        if self.ids.len() < 11 || self.ids.contains(&NONE) || out.len() != self.ids.len() + 1 {
            return false;
        }
        let pairs = (self.ids.len() - 5) / 6;
        let row = |i: usize| if pairs == 1 { 0. } else { 1. - 2.0 * i as f64 / (pairs as f64 - 1.) };
        s.time += dt;
        let t = s.time + s.seed;
        let on = ss(0.05, 0.5, s.speed / m.high);
        let (cyc, stand) = (m.reach * 0.95, 0.62);
        s.phase = (s.phase + (s.speed + s.turn.abs() * m.reach * 0.4) / cyc * dt) % 1.;
        let mut y = (t * 2.1).sin() * 0.012 * m.high + (s.phase * 4. * PI).sin().abs() * 0.03 * m.high * on;
        let (mut z, mut pit) = (0., -s.rear * 0.42);
        let mut roll = (s.phase * 2. * PI).sin() * 0.03 * on;
        let mut jaw = (t * 1.3).sin() * 0.12;
        let (mut hd, mut bl) = (0., (t * 1.7).sin() * 0.05);
        y += s.rear * m.high * 0.16;
        let a = s.attack;
        if a >= 0. {
            if s.kind == 0. {
                z = key(a, &[0., 0., 0.20, -0.22, 0.32, 0.50, 0.50, 0.20, 0.8, 0.]) * m.reach;
                pit += key(a, &[0., 0., 0.20, -0.42, 0.32, 0.22, 0.8, 0.]);
                jaw += key(a, &[0., 0., 0.20, -0.8, 0.33, 0.5, 0.6, 0.]);
                hd = key(a, &[0., 0., 0.20, -0.3, 0.32, 0.3, 0.6, 0.]);
            } else {
                // the belly comes forward to throw silk
                pit += key(a, &[0., 0., 0.30, 0.35, 0.45, -0.15, 0.8, 0.]);
                bl += key(a, &[0., 0., 0.30, 1.25, 0.5, 1.1, 0.85, 0.]);
            }
        }
        if s.hurt >= 0. {
            roll += key(s.hurt, &[0., 0., 0.06, 0.25, 0.3, 0.]);
            y -= key(s.hurt, &[0., 0., 0.06, 0.12, 0.3, 0.]) * m.high;
        }
        let (mut fl, mut bk, mut lf, mut rt) = (0., 0., 0., 0.);
        for i in 0..pairs {
            for k in 0..2 {
                let (v, a) = (s.lift[i * 2 + k], row(i));
                if a > 0.2 {
                    fl += v;
                } else if a < -0.2 {
                    bk += v;
                }
                if k == 0 {
                    lf += v;
                } else {
                    rt += v;
                }
            }
        }
        let n = (pairs as f64).max(1.);
        let slope = ((fl - bk) / (n - n % 2.).max(1.)).atan2(m.fan * 1.4).clamp(-0.6, 0.6);
        let bank = ((lf - rt) / n).atan2(m.reach * 1.6).clamp(-0.5, 0.5);
        y += ((lf + rt) / (2. * n)).clamp(-0.5, 0.5) - s.fold * m.high * 0.55;
        let hips = self.ids[0];
        let w = euler(pit - slope, 0., roll + bank);
        let o = rot(w, [0., 0., -m.len / 2.]);
        let root = [o[0], y + o[1], z + o[2] + m.len / 2.];
        out[..5].copy_from_slice(&[w, euler(-bl, 0., 0.), euler(hd - pit * 0.5, s.look * 0.7, 0.), euler(0., 0., -jaw), euler(0., 0., jaw)]);
        out[self.ids.len()] = [root[0], root[1], root[2], 0.];
        let hp = add(self.bones[hips].at, root);
        for i in 0..pairs {
            for k in 0..2 {
                let at = 5 + (i * 2 + k) * 3;
                let bones = [self.ids[at], self.ids[at + 1], self.ids[at + 2]];
                let sg = if k == 0 { 1. } else { -1. };
                let u = ((s.phase + ((i + k) % 2) as f64 * 0.5 + i as f64 * 0.07) % 1. + 1.) % 1.;
                let (zz, up) = if u < stand {
                    (0.5 - u / stand, 0.)
                } else {
                    let q = (u - stand) / (1. - stand);
                    (q * q * (3. - 2. * q) - 0.5, (PI * q).sin())
                };
                let g = self.bones[bones[2]].at;
                let j = self.joint(hp, w, hips, bones[0]);
                let amp = cyc * stand * on;
                let mut th = if i == 0 { s.rear } else { 0. };
                if i == 0 && a >= 0. && s.kind == 0. {
                    th = th.max(key(a, &[0., 0., 0.18, 1., 0.32, 0.2, 0.5, 0.]));
                }
                let tg = [
                    g[0] * (1. - s.fold * 0.45) - sg * th * m.reach * 0.30,
                    g[1] + up * on * m.high * 0.38 + s.lift[i * 2 + k] + th * m.high * (1.5 + 0.2 * (t * 9. + k as f64).sin()),
                    g[2] + zz * amp + th * m.fan * 0.55 + z * 0.35 - sg * zz * s.turn * m.reach * 0.5,
                ];
                let r = self.limb(j, bones, tg, [sg * 0.25, 1., 0.]);
                out[at..at + 3].copy_from_slice(&[mul(inv(w), r.up), mul(inv(r.up), r.low), ID]);
            }
        }
        true
    }
}
