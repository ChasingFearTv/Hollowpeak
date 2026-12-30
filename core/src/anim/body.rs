//! Two-legged bodies: channels to bones, see Motion.solve.
use super::limb::{Reach, carry};
use super::turn::*;
use super::{NONE, Rig};
use std::f64::consts::PI;

/// Places of the channels, see Motion.
const HX: usize = 0;
const HYAW: usize = 3;
const HPIT: usize = 4;
const HROL: usize = 5;
const CYAW: usize = 6;
const CPIT: usize = 7;
const CROL: usize = 8;
const NYAW: usize = 9;
const NPIT: usize = 10;
const RX: usize = 11;
const BX: usize = 14;
const LX: usize = 17;
const LON: usize = 20;
const FLX: usize = 21;
const FLW: usize = 24;
const FRX: usize = 25;
const FRW: usize = 28;
const ER: usize = 29;
const EL: usize = 30;
const FLP: usize = 31;
const FRP: usize = 32;
const TUCK: usize = 33;
const OX: usize = 34;
const NROL: usize = 37;
const GR: usize = 38;
const GL: usize = 45;
pub const CHANNELS: usize = 68;
/// Bones a body needs, in the order of Motion.Ids: hips, spine, chest, head, left arm, right arm, left leg, right leg.
pub const BONES: usize = 16;
const BELOW: V = [0., -1., 0.];

/// What else decides over a pose.
#[repr(C)]
pub struct With {
    pub grip: f64,
    has_lift: f64,
    lift: [f64; 2],
    has_edge: f64,
    edge: V,
    /// How wide the hands are, right and left, and half of what they hold.
    wide: [[f64; 2]; 2],
    thick: [f64; 2],
}
#[repr(C)]
pub struct Bent {
    q: [Q; BONES],
    root: V,
    slant: [Q; 2],
}
fn v(c: &[f64], at: usize) -> V {
    [c[at], c[at + 1], c[at + 2]]
}
/// Where the middle of a handle lies in a left hand of size 1, see Pose.
fn gx(thick: f64) -> f64 {
    0.032 - 0.866 * (0.0115 + thick)
}
fn gy(thick: f64) -> f64 {
    -0.0554 - 0.5 * (0.0115 + thick)
}
/// The nearest turn to w that a hand on this forearm can take. held: part of the way is left to what lies in the hand.
fn wrist(fore: Q, w: Q, side: f64, held: bool) -> Q {
    const EASY: f64 = 0.30;
    const BENT: f64 = 1.30;
    const TURN: f64 = 1.85;
    let (x, y) = (0.5 * side, -0.866);
    let up = |q: Q| if q[3] < 0. { q.map(|c| -c) } else { q };
    let r = up(mul(inv(fore), w));
    let mut a = 2. * (r[0] * x + r[1] * y).atan2(r[3]);
    if a > PI {
        a -= 2. * PI;
    }
    if a < -PI {
        a += 2. * PI;
    }
    let mut turn = axis([x, y, 0.], a);
    let swing = up(mul(r, inv(turn)));
    let s = 2. * swing[3].min(1.).acos();
    let to = if held && s >= EASY { EASY + (s - EASY) * 0.42 } else { s };
    let to = if to < BENT * 0.8 { to } else { BENT * (1. - 0.2 * (-(to - BENT * 0.8) / (BENT * 0.2)).exp()) };
    // no hand goes all the way round: past its end it comes back, so that it never jumps to the other side
    if !held && a.abs() > TURN {
        turn = axis([x, y, 0.], a.signum() * TURN * (PI - a.abs()) / (PI - TURN));
    }
    let part = |q: Q, k: f64| {
        let a = 2. * q[3].clamp(-1., 1.).acos();
        if a < 1e-6 { ID } else { axis([q[0], q[1], q[2]], a * k) }
    };
    mul(fore, mul(if s < 1e-6 { ID } else { part(swing, to / s) }, turn))
}
/// Ahead and a little outwards is where an elbow's direction is known best.
fn elbow(half: Q, j: V, t: V, side: f64, flare: f64) -> V {
    let mut d = rot(inv(half), sub(t, j));
    if size(d) < 1e-6 {
        d = BELOW;
    }
    rot(half, carry([0.48 * side, -0.26, 0.84], [side * (0.55 + flare * 0.8), -1. + flare * 1.35, 0.], d))
}
/// One arm: side 1 is the left one; what it holds points along b; two is the place of the handle for a second hand.
struct Arm {
    bones: [usize; 3],
    side: f64,
    flare: f64,
    b: V,
    edge: Option<V>,
    two: Option<(V, f64)>,
}
impl Rig {
    pub fn bend(&self, c: &[f64; CHANNELS], w: &With, out: &mut Bent) -> bool {
        if self.ids.len() < BONES || self.ids[..BONES].contains(&NONE) {
            return false;
        }
        let id = |i: usize| self.ids[i];
        let three = |i: usize| [id(i), id(i + 1), id(i + 2)];
        let (hips, spine, chest) = (id(0), id(1), id(2));
        let (arm_l, arm_r) = (three(4), three(7));
        let size_of = (self.len(arm_l[0], arm_l[1]) + self.len(arm_l[1], arm_l[2])) / 0.525;
        let (shoulder, sc) = (self.bones[arm_l[0]].at[1], self.bones[id(10)].at[1] / 0.90);
        let broad = (self.bones[arm_l[0]].at[0].abs() - 0.165 * size_of - 0.04).max(0.);
        let lift = (w.has_lift != 0.).then_some(w.lift);
        let edge = (w.has_edge != 0.).then_some(w.edge);
        let tuck = c[TUCK];
        let step = sc.min(1.);
        let lo = lift.map_or(0., |l| (-0.45 * step).max(l[0].min(l[1]).min(0.)));
        out.root = [c[HX] * sc, c[HX + 1] * sc + lo, c[HX + 2] * sc];
        let wh = euler(c[HPIT], c[HYAW], c[HROL]);
        let s = euler(c[CPIT] * 0.45, c[CYAW] * 0.4, c[CROL] * 0.5);
        let t = euler(c[CPIT] * 0.55, c[CYAW] * 0.6, c[CROL] * 0.5);
        let ws = mul(wh, s);
        let wc = mul(ws, t);
        let hp = add(self.bones[hips].at, out.root);
        let sp = self.joint(hp, wh, hips, spine);
        let cp = self.joint(sp, ws, spine, chest);
        let flip = if c[HPIT].abs() > 1.6 { 0. } else { 1. };
        let face = euler(c[NPIT], c[NYAW], c[HROL] * 0.3 + c[CROL] * 0.3 + c[NROL]);
        let wn = lerp(wc, face, 0.82 * flip * (1. - 0.5 * tuck));
        out.q[..4].copy_from_slice(&[wh, s, t, mul(inv(wc), wn)]);
        for f in 0..2 {
            let (o, bones) = ([FLX, FRX][f], three(10 + 3 * f));
            let k = self.bones[bones[2]].at;
            let j = self.joint(hp, wh, hips, bones[0]);
            let ground = lift.map_or(0., |l| (-0.45 * step).max(l[f].min(0.5 * step)));
            let mut t = [k[0] + c[o] * sc, k[1] + c[o + 1] * sc + ground, k[2] + c[o + 2] * sc];
            if tuck > 0. {
                let u = add(hp, rot(wh, [k[0] * 0.9, -0.40 * sc, 0.30 * sc]));
                t = more(t, sub(u, t), tuck);
            }
            let (yaw, pit) = (c[[FLW, FRW][f]], c[[FLP, FRP][f]]);
            let hw = lerp(mul(wh, axis([0., 1., 0.], -c[HYAW])), ID, 0.4 * (1. - tuck));
            let out_a_little = if f == 0 { 0.10 } else { -0.10 };
            let pole = rot(hw, carry(BELOW, [yaw.sin() + out_a_little, 0., yaw.cos()], rot(inv(hw), sub(t, j))));
            let r = self.limb(j, bones, t, pole);
            let mut ft = mul(axis([0., 1., 0.], yaw), axis([1., 0., 0.], pit));
            if tuck > 0. {
                ft = lerp(ft, r.low, tuck);
            }
            if r.short > 0. {
                ft = lerp(ft, r.low, (r.short * 4.).min(1.));
            }
            out.q[10 + 3 * f..13 + 3 * f].copy_from_slice(&[mul(inv(wh), r.up), mul(inv(r.up), r.low), mul(inv(r.low), ft)]);
        }
        // a body that sinks to reach low ground takes its hands along, or the elbows fold out like wings
        let hand = |o: usize| [c[o] * size_of, shoulder + (c[o + 1] - 1.385) * size_of + lo, c[o + 2] * size_of];
        let (mut rh, mut lh) = (hand(RX), hand(LX));
        if broad > 0. {
            rh[0] += broad * (c[RX] / 0.2).clamp(-1., 1.);
            lh[0] += broad * (c[LX] / 0.2).clamp(-1., 1.);
        }
        if tuck > 0. {
            for (h, x) in [(&mut rh, -0.16), (&mut lh, 0.16)] {
                let u = add(hp, rot(wh, [x, 0.10 * sc, 0.30 * sc]));
                *h = more(*h, sub(u, *h), tuck);
            }
        }
        let b = unit(v(c, BX));
        let right = Arm { bones: arm_r, side: -1., flare: c[ER], b, edge, two: None };
        let (r, mid) = self.arm(wc, cp, rh, &right, c, w, &mut out.q[7..10], &mut out.slant[0]);
        let on = c[LON];
        let mut two = None;
        if on > 0. {
            let k = w.grip * size_of;
            lh = std::array::from_fn(|i| lh[i] + (r.end[i] + b[i] * k - lh[i]) * on);
            two = Some((more(mid, b, k), on));
        }
        let o = if on > 0.5 { b } else { unit(v(c, OX)) };
        let left = Arm { bones: arm_l, side: 1., flare: c[EL], b: o, edge: if on > 0.5 { None } else { edge }, two };
        self.arm(wc, cp, lh, &left, c, w, &mut out.q[4..7], &mut out.slant[1]);
        true
    }
    /// Bends one arm so that the wrist gets to t. Gives where it is and the middle of the handle.
    #[allow(clippy::too_many_arguments)]
    fn arm(&self, wc: Q, cp: V, t: V, m: &Arm, c: &[f64], with: &With, q: &mut [Q], slant: &mut Q) -> (Reach, V) {
        let (side, b) = (m.side, m.b);
        let j = self.joint(cp, wc, self.ids[2], m.bones[0]);
        let half = lerp(wc, axis([0., 1., 0.], c[HYAW] + c[CYAW]), 0.5);
        let (hand, g) = if side < 0. { (0, GR) } else { (1, GL) };
        let (open, k, thick) = (c[g].clamp(0., 1.), self.hand, with.thick[hand]);
        let own = [side * gx(thick) * k * with.wide[hand][0], gy(thick) * k * with.wide[hand][1], 0.];
        let mut aim = t;
        let mut round = 0;
        loop {
            let r = self.limb(j, m.bones, aim, elbow(half, j, aim, side, m.flare));
            let mut w = mul(between(rot(r.low, [0., 0., 1.]), b), r.low);
            if let Some(e) = m.edge {
                let to = more(e, b, -dot(e, b));
                let l = size(to);
                if l > 0.2 {
                    w = mul(lerp(ID, between(rot(w, BELOW), to), (l * 1.4 - 0.2).min(1.)), w);
                }
            }
            let mut h = wrist(r.low, w, side, true);
            if open > 0. {
                let palm = frame([0.5 * side, -0.866, 0.], [-0.866 * side, -0.5, 0.]);
                let o = mul(frame(unit(v(c, g + 1)), unit(v(c, g + 4))), inv(palm));
                h = lerp(h, wrist(r.low, o, side, false), open);
            }
            // the handle stays where it was meant to be, whatever the wrist does
            let mut mid = add(t, rot(w, [side * 0.010 * k, -0.053 * k, 0.]));
            if let Some((two, on)) = m.two {
                mid = more(mid, sub(two, mid), on);
            }
            round += 1;
            if round == 3 {
                q.copy_from_slice(&[mul(inv(wc), r.up), mul(inv(r.up), r.low), mul(inv(r.low), h)]);
                *slant = if open > 0.5 { ID } else { mul(inv(h), w) };
                return (r, mid);
            }
            let is = rot(h, own);
            aim = std::array::from_fn(|i| t[i] + (mid[i] - is[i] - t[i]) * (1. - open));
        }
    }
}
