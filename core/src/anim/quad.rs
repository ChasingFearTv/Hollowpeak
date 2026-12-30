//! Four-legged animals of any proportion: gaits, idle life, grazing, attacks and flinches, see Quad.pose.
use super::turn::*;
use super::{NONE, Rig, key, ss};
use std::f64::consts::PI;

/// Hips, chest, neck, head, then upper, lower and foot of hind left, hind right, front left, front right.
pub const BONES: usize = 16;
#[repr(C)]
pub struct Build {
    len: f64,
    leg: f64,
    depth: f64,
    stride: f64,
}
/// What one animal is doing, see Quad.State.
#[repr(C)]
pub struct State {
    phase: f64,
    time: f64,
    seed: f64,
    speed: f64,
    turn: f64,
    buck: f64,
    lean: f64,
    bound: f64,
    graze: f64,
    alert: f64,
    look: f64,
    look_up: f64,
    air: f64,
    rest: f64,
    attack: f64,
    hurt: f64,
    kind: f64,
    low: f64,
    bob: f64,
    sway: f64,
    carry: f64,
    wind: f64,
    act: f64,
    act_t: f64,
    roll: f64,
    paw: f64,
    lift: [f64; 4],
}
#[repr(C)]
pub struct Bent {
    q: [Q; BONES],
    root: V,
}
/// When each leg steps, for walk, trot and gallop.
const OFF: [[f64; 4]; 3] = [[0., 0.5, 0.25, 0.75], [0., 0.5, 0.5, 1.], [0., 0.12, 0.48, 0.60]];

impl Rig {
    pub fn four(&self, m: &Build, s: &mut State, dt: f64, out: &mut Bent) -> bool {
        if self.ids.len() != BONES || self.ids.contains(&NONE) {
            return false;
        }
        let w = 2. * PI;
        let (leg, len, depth) = (m.leg, m.len, m.depth);
        s.time += dt;
        let l = leg / 0.56;
        let v = s.speed / l.sqrt();
        let (run, gal, mut on) = (ss(1.6, 2.6, v), ss(4.0, 5.6, v), ss(0.05, 0.5, v));
        // small legs hurry, but nobody's are a blur
        let cyc = (leg * (1.5 + 1.0 * run + 2.4 * gal) * m.stride).max(s.speed / 3.6);
        let stand = 0.64 - 0.14 * run - 0.16 * gal;
        let t = s.time + s.seed;
        s.phase = (s.phase + s.speed / cyc * dt) % 1.;
        let (br, ph) = ((t * 1.8).sin(), s.phase);
        let step = (0.30 * leg).min(0.4);
        let mut tell = 0.;
        let mut y = br * 0.006 * l - s.low * leg;
        let mut z = 0.;
        let mut pit = 0.;
        let mut neck = (t * 0.5).sin() * 0.05;
        let mut head = (t * 0.37 + 1.).sin() * 0.06;
        let mut ny = (t * 0.23).sin() * (t * 0.61).sin() * 0.35 * (1. - on) + s.look;
        let mut fl = 0_f64;
        y += (w * (ph * 2. - 0.1)).cos() * 0.022 * s.bob * l * on * (1. - gal) + (w * (ph - 0.55)).cos() * 0.07 * l * gal;
        pit += (w * (ph - 0.30)).sin() * 0.13 * gal;
        let flex = (w * (ph + 0.05)).sin() * 0.16 * gal;
        neck += (w * (ph * if gal > 0.5 { 1. } else { 2. } - 0.2)).cos() * 0.07 * on + 0.25 * gal + 0.10 * run;
        head -= 0.12 * gal;
        let mut roll = (w * ph).cos() * 0.03 * s.sway * on * (1. - run);
        neck += s.carry - s.alert * 0.22;
        let swell = |long: f64| ((s.act_t / long).min(1.) * PI).sin();
        match s.act as i32 {
            1 => {
                let k = swell(1.1);
                let e = (s.act_t * 34.).sin() * k;
                roll += e * 0.20;
                tell = e * 0.5;
                neck += 0.2 * k;
            }
            2 => {
                let k = swell(2.3);
                pit += 0.26 * k;
                y -= 0.10 * leg * k;
                z -= 0.12 * l * k;
                neck -= 0.45 * k;
                head -= 0.2 * k;
            }
            3 => {
                let k = swell(2.2);
                neck += 0.8 * k;
                head += (0.25 + (s.act_t * 19.).sin() * 0.05) * k;
                ny += (s.act_t * 2.6).sin() * 0.4 * k;
            }
            _ => {}
        }
        let gz = s.graze * (1. - on);
        neck += gz * 1.15;
        head += gz * (0.35 + (t * 7.).sin() * 0.06 * ss(0.7, 1., gz));
        y -= gz * 0.03 * l;
        pit += gz * 0.08;
        ny *= 1. - gz * 0.7;
        if s.rest > 0. {
            let r = s.rest;
            y -= r * leg * 0.72;
            neck += r * (0.95 + br * 0.02);
            head -= r * 0.35;
            ny *= 1. - r;
        }
        neck -= s.look_up * 0.5;
        head -= s.look_up * 0.4;
        let mut claw = -1.;
        let a = s.attack;
        if a >= 0. {
            match s.kind as i32 {
                0 | 5 => {
                    z = key(a, &[0., 0., 0.18, -0.13, 0.30, 0.26, 0.45, 0.12, 0.75, 0.]) * l;
                    y += key(a, &[0., 0., 0.18, -0.10, 0.30, 0.05, 0.45, 0.]) * l;
                    pit += key(a, &[0., 0., 0.18, 0.10, 0.30, -0.14, 0.6, 0.]);
                    neck += key(a, &[0., 0., 0.18, -0.35, 0.30, 0.42, 0.45, 0.15, 0.75, 0.]);
                    head += key(a, &[0., 0., 0.18, -0.35, 0.28, 0.30, 0.5, 0.]);
                    if s.kind == 5. {
                        let k = key(a, &[0.28, 0., 0.34, 1., 0.70, 1., 0.82, 0.]);
                        tell = ((a - 0.28) * 26.).sin() * 0.75 * k;
                        neck += 0.25 * k;
                        z += 0.10 * k * l;
                    }
                }
                3 => {
                    z = key(a, &[0., 0., 0.20, -0.10, 0.32, 0.20, 0.55, 0.08, 0.85, 0.]) * l;
                    pit += key(a, &[0., 0., 0.20, -0.30, 0.33, 0.10, 0.7, 0.]);
                    roll += s.paw * key(a, &[0., 0., 0.20, -0.16, 0.33, 0.14, 0.7, 0.]);
                    neck += key(a, &[0., 0., 0.20, -0.10, 0.33, 0.15, 0.7, 0.]);
                    ny += s.paw * key(a, &[0., 0., 0.20, 0.25, 0.33, -0.3, 0.7, 0.]);
                    claw = a;
                }
                4 => {
                    y -= key(a, &[0., 0., 0.18, 0.16, 0.50, 0.10, 0.85, 0.]) * leg;
                    roll += key(a, &[0., 0., 0.22, -0.10, 0.42, 0.14, 0.8, 0.]);
                    neck += key(a, &[0., 0., 0.2, 0.25, 0.8, 0.]);
                }
                7 => {
                    pit += key(a, &[0., 0., 0.25, -0.10, 0.75, -0.10, 0.95, 0.]);
                    neck += key(a, &[0., 0., 0.12, 0.25, 0.32, -0.75, 0.78, -0.80, 0.95, 0.]);
                    head += key(a, &[0., 0., 0.3, -0.45, 0.78, -0.5, 0.95, 0.]) + (a * 60.).sin() * 0.02;
                }
                1 => {
                    z = key(a, &[0., 0., 0.22, -0.15, 0.36, 0.30, 0.55, 0.10, 0.85, 0.]) * l;
                    pit += key(a, &[0., 0., 0.22, 0.12, 0.38, -0.16, 0.7, 0.]);
                    neck += key(a, &[0., 0., 0.22, 0.85, 0.36, 0.45, 0.44, -0.45, 0.85, 0.]);
                    head += key(a, &[0., 0., 0.22, 0.55, 0.36, 0.3, 0.44, -0.35, 0.85, 0.]);
                }
                _ => {
                    pit += key(a, &[0., 0., 0.30, -0.75, 0.45, 0.10, 0.8, 0.]);
                    y += key(a, &[0., 0., 0.30, 0.20, 0.45, -0.10, 0.8, 0.]) * l;
                    fl = key(a, &[0., 0., 0.28, 1., 0.42, 0.]);
                }
            }
        }
        if s.hurt >= 0. {
            let a = s.hurt;
            roll += key(a, &[0., 0., 0.06, 0.18, 0.3, 0.]);
            neck += key(a, &[0., 0., 0.06, -0.4, 0.3, 0.]);
            y -= key(a, &[0., 0., 0.06, 0.05, 0.3, 0.]) * l;
        }
        // tilt around the centre before solving the legs, so planted hooves stay on the ground
        pit -= 0.42 * s.buck + 0.19 * s.bound;
        y += 0.14 * leg * s.buck;
        fl = fl.max(0.8 * s.buck);
        roll += s.lean * 0.16;
        neck += 0.27 * s.buck - 0.09 * s.bound;
        // no body tips farther than its legs reach
        let most = 0.55 * leg / (len / 2. + 0.05 * leg) * if a >= 0. && s.kind == 2. { 2. } else { 1. };
        pit = most * (pit / most).tanh();
        z = 0.55 * leg * (z / (0.55 * leg)).tanh();
        let (hl, fr) = ((s.lift[0] + s.lift[1]) / 2., (s.lift[2] + s.lift[3]) / 2.);
        let slope = (fr - hl).atan2(len).clamp(-0.6, 0.6);
        let cy = ((hl + fr) / 2.).clamp(-step, step);
        let side = (w * ph).sin() * s.wind * on;
        let wh = euler(pit - slope + flex * 0.5, side, roll - s.turn * 0.05 * on + s.roll);
        let hip = rot(wh, [0., 0., -len / 2.]);
        out.root = [hip[0], leg + depth + y + cy + hip[1] - (leg + depth), z + hip[2] + len / 2.];
        let c = euler(-flex, s.turn * 0.10 * on - side * 1.7, 0.);
        let wc = mul(wh, c);
        let wn = mul(euler(slope * 0.6, s.turn * 0.15, 0.), mul(lerp(wc, ID, 0.6), euler(neck, ny * 0.5, 0.)));
        let wd = mul(lerp(wn, euler(neck * 0.3, ny + tell, tell * 0.5), 0.55), euler(head, ny * 0.25, (t * 0.29).sin() * 0.05));
        out.q[..4].copy_from_slice(&[wh, c, mul(inv(wc), wn), mul(inv(wn), wd)]);
        let (hips, chest) = (self.ids[0], self.ids[1]);
        let hp = add(self.bones[hips].at, out.root);
        let cp = self.joint(hp, wh, hips, chest);
        let amp = cyc * stand * (1. - 0.35 * gal);
        for i in 0..4 {
            let front = i > 1;
            let bones = [self.ids[4 + i * 3], self.ids[5 + i * 3], self.ids[6 + i * 3]];
            let mut off = OFF[0][i] + (OFF[1][i] - OFF[0][i]) * run;
            off += (OFF[2][i] - off) * gal;
            let k = self.bones[bones[2]].at;
            let span = self.bones[bones[0]].at[1] - k[1];
            let own = (span / (leg * 0.8)).min(1.);
            let wide = amp.min(1.15 * span);
            let u = ((ph + off) % 1. + 1.) % 1.;
            let (zz, up, mut fp);
            if u < stand {
                let k = u / stand;
                zz = (0.5 - k) * wide;
                up = 0.;
                fp = if k > 0.7 { (k - 0.7) * 1.6 } else { 0. };
            } else {
                let k = (u - stand) / (1. - stand);
                zz = (k * k * (3. - 2. * k) - 0.5) * wide;
                up = (PI * k).sin() * leg * own * (0.16 + 0.14 * run + 0.16 * gal);
                fp = 0.9 * (PI * (k * 1.2).min(1.)).sin();
            }
            let (wp, pp, par) = if front { (wc, cp, chest) } else { (wh, hp, hips) };
            let j = self.joint(pp, wp, par, bones[0]);
            let mut tg = [k[0], k[1] + up * on + s.lift[i].clamp(-step, step), k[2] + zz * on];
            if front && fl > 0. {
                tg[1] += fl * leg * 0.75;
                tg[2] += fl * leg * 0.35;
                fp = fl;
                on = on.max(fl);
            }
            if claw >= 0. && front && s.paw == if i % 2 == 0 { 1. } else { -1. } {
                let h = key(claw, &[0., 0., 0.20, 0.72, 0.30, 0.62, 0.46, 0.12, 0.62, 0.]);
                tg[1] += h * leg;
                tg[2] += key(claw, &[0., 0., 0.20, 0.62, 0.30, 0.80, 0.46, 0.40, 0.70, 0.]) * leg;
                tg[0] += s.paw * key(claw, &[0., 0., 0.20, 0.55, 0.34, -0.45, 0.6, 0.]) * leg;
                fp = key(claw, &[0., 0., 0.18, -0.6, 0.32, 0.9, 0.6, 0.]);
                on = on.max(if h > 0.02 { 1. } else { 0. });
            }
            if s.air > 0. {
                tg[1] += s.air * leg * 0.25;
                tg[2] += s.air * if front { 0.15 } else { -0.2 } * l;
            }
            // a leg may be tucked under, but not turned inside out
            let (top, room) = (j[1] - 0.10 * leg, 0.28 * leg);
            if tg[1] > top - room {
                tg[1] = top - room * (-(tg[1] - top + room) / room).exp();
            }
            let r = self.leg(j, bones, tg, [0., 0., if front { 1. } else { -1. }]);
            out.q[4 + i * 3..7 + i * 3].copy_from_slice(&[mul(inv(wp), r.up), mul(inv(r.up), r.low), mul(inv(r.low), axis([1., 0., 0.], fp * on))]);
        }
        true
    }
}
