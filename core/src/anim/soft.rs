//! Tails and ears that swing, hair and capes that hang: see Soft.java and Strand.java.
use super::place::halves;
use super::turn::*;
use super::{NONE, Rig};

/// A tail or an ear: springs back to where it was made to be.
struct Swing {
    bone: usize,
    tip: V,
    old: V,
    was: Option<Q>,
}
pub struct Soft {
    swings: Vec<Swing>,
    strands: Vec<Strand>,
    fresh: bool,
}
/// What surrounds it: size, seconds, wind, how stiff and how heavy swinging parts are, and room for a cape under the hair.
#[repr(C)]
pub struct Air {
    size: f64,
    dt: f64,
    wind: [f64; 2],
    stiff: f64,
    gravity: f64,
    pad: f64,
}
/// A body in the world: the turns that were asked for, and where every bone is.
pub struct Body<'a> {
    pub rig: &'a Rig,
    pub q: &'a [Q],
    pub wq: &'a mut [Q],
    pub wp: &'a mut [V],
}
impl Soft {
    /// lies: head, chest, left and right arm, spine, left and right leg, on which hair and capes lie. t: when the wind began.
    pub fn new(rig: &Rig, lies: [usize; 7], t: f64) -> Soft {
        let (mut swings, mut strands) = (vec![], vec![]);
        for (i, b) in rig.bones.iter().enumerate() {
            if b.parent == NONE {
                continue;
            }
            if b.hang > 0. {
                if rig.bones[b.parent].hang <= 0. {
                    strands.push(Strand::new(rig, i, lies, t + strands.len() as f64 * 7.3));
                }
            } else if b.soft {
                swings.push(Swing { bone: i, tip: [0.; 3], old: [0.; 3], was: None });
            }
        }
        Soft { swings, strands, fresh: true }
    }
    pub fn reset(&mut self) {
        self.fresh = true;
        for s in &mut self.strands {
            s.fresh = true;
        }
    }
    pub fn update(&mut self, b: &mut Body, a: &Air, had: &mut [Q], quick: f64) {
        for s in &mut self.strands {
            s.update(b, a);
        }
        let (dt, s) = (a.dt.min(0.033), a.size);
        for w in &mut self.swings {
            w.update(b, a, dt, s, self.fresh);
        }
        halves(b.rig, b.wq, b.wp, had, quick);
        self.fresh = false;
    }
}
impl Swing {
    fn update(&mut self, b: &mut Body, air: &Air, dt: f64, s: f64, fresh: bool) {
        const FREE: f64 = 0.5;
        const MOST: f64 = 1.0;
        let (i, bone) = (self.bone, &b.rig.bones[self.bone]);
        let up = bone.parent;
        let pq = b.wq[up];
        let h = add(b.wp[up], rot(pq, sub(bone.at, b.rig.bones[up].at).map(|v| v * s)));
        b.wp[i] = h;
        let pw = mul(pq, b.q[i]);
        let d = rot(pw, sub(bone.tip, bone.at).map(|v| v * s));
        let long = size(d);
        let off = sub(self.tip, h);
        if fresh || off[0].abs() + off[1].abs() + off[2].abs() > 3. * long + 1. {
            self.tip = add(h, d);
            self.old = self.tip;
        }
        let dr = (-3.2 * dt).exp();
        let push = [air.wind[0], -air.gravity, air.wind[1]];
        let mut n: V = std::array::from_fn(|k| self.tip[k] + (self.tip[k] - self.old[k]) * dr + push[k] * dt * dt);
        self.old = self.tip;
        let k = 1. - (1. - air.stiff).powf(dt * 60.);
        n = std::array::from_fn(|c| n[c] + (h[c] + d[c] - n[c]) * k);
        let mut e = sub(n, h);
        let mut l = size(e);
        if l < 1e-6 {
            e = d;
            l = long;
        }
        let back = rot(pw, [0., 0., -1.]);
        let inn = dot(e, back);
        if inn < 0.02 * long {
            e = more(e, back, 0.02 * long - inn);
            l = size(e);
        }
        let e = e.map(|v| v * long / l);
        // a joint of a tail bends so far and no farther, and it whips, but never snaps
        let mut sw = between(d, e);
        let a = 2. * sw[3].abs().min(1.).acos();
        if a > FREE {
            sw = lerp(ID, sw, (FREE + (MOST - FREE) * (1. - (-(a - FREE) / (MOST - FREE)).exp())) / a);
        }
        if let (false, Some(was)) = (fresh, self.was) {
            sw = near(mul(mul(pq, was), inv(pq)), sw, 26. * dt);
        }
        self.was = Some(mul(mul(inv(pq), sw), pq));
        self.tip = add(h, rot(sw, d));
        b.wq[i] = mul(sw, pw);
    }
}
/// A line with a thickness, on a bone, that hair lies on.
struct Capsule {
    bone: usize,
    ends: [V; 2],
    /// How near every joint may come to it; never farther than it is at rest.
    clear: Vec<f64>,
    /// Where it is now and was a frame ago.
    now: [V; 2],
    was: [V; 2],
}
struct Link {
    bone: usize,
    rest: V,
    len: f64,
    grip: f64,
    at: V,
    was: V,
}
/// One chain of bones that hangs: a rope with weight, not a spring.
struct Strand {
    up: usize,
    drag: f64,
    behind: bool,
    middle: bool,
    links: Vec<Link>,
    /// Length from each joint to the end.
    below: Vec<f64>,
    lies: Vec<Capsule>,
    root: V,
    fresh: bool,
    t: f64,
}
/// The way from the nearest place of a line, and the distance.
fn nearest(c: &[V; 2], p: V) -> (V, f64) {
    let e = sub(c[1], c[0]);
    let l = dot(e, e);
    let k = if l < 1e-12 { 0. } else { (dot(sub(p, c[0]), e) / l).clamp(0., 1.) };
    let o = more(sub(p, c[0]), e, -k);
    let d = size(o);
    let q = d.max(1e-9);
    (o.map(|v| v / q), d)
}
/// Brings b to this distance from a, or only at least this far away; share is how much of the way a goes.
fn tie(a: &mut V, b: &mut V, l: f64, share: f64, at_least: bool) {
    let v = sub(*b, *a);
    let d = size(v);
    if d < 1e-9 || at_least && d >= l {
        return;
    }
    let k = (d - l) / d;
    if share > 0. {
        *a = std::array::from_fn(|i| a[i] + v[i] * k * share);
    }
    *b = std::array::from_fn(|i| b[i] - v[i] * k * (1. - share));
}
/// Keeps b within a cone around the way it hangs from a; least is the cosine of half its width.
fn bend(a: V, b: &mut V, e: V, least: f64) {
    let v = sub(*b, a);
    let (l, inn) = (size(v), dot(v, e));
    if l < 1e-9 || inn >= least * l {
        return;
    }
    let s = more(v, e, -inn);
    let k = l * (1. - least * least).sqrt() / size(s).max(1e-9);
    *b = std::array::from_fn(|i| a[i] + e[i] * least * l + s[i] * k);
}
impl Strand {
    fn new(r: &Rig, first: usize, lies: [usize; 7], t: f64) -> Strand {
        let next = |b: usize| r.bones.iter().position(|c| c.parent == b && c.hang > 0.);
        let f = &r.bones[first];
        let behind = f.hang >= 1.;
        let (mut links, mut at) = (vec![], Some(first));
        while let Some(i) = at {
            let v = sub(r.bones[i].tip, r.bones[i].at);
            let len = size(v);
            let grip = if behind { 0.25 } else { 0.60 * 0.38_f64.powf(links.len() as f64) };
            links.push(Link { bone: i, rest: v.map(|c| c / len), len, grip, at: [0.; 3], was: [0.; 3] });
            at = next(i);
        }
        let mut below = vec![0.; links.len() + 1];
        for i in (0..links.len()).rev() {
            below[i] = below[i + 1] + links[i].len;
        }
        let mut caps: Vec<(usize, [V; 2], f64)> = vec![];
        let [head, chest, arm_l, arm_r, spine, leg_l, leg_r] = lies;
        if head != NONE {
            let (b, tip) = (r.bones[head].at, r.bones[head].tip);
            let h = tip[1] - b[1];
            caps.push((head, [[b[0], b[1] + h * 0.52, b[2]], [b[0], b[1] + h * 0.60, b[2]]], h * 0.43));
        }
        if chest != NONE && arm_l != NONE && arm_r != NONE {
            let (a, b) = (r.bones[arm_l].at, r.bones[arm_r].at);
            let (w, y) = ((a[0] - b[0]).abs() / 2., (a[1] + b[1]) / 2.);
            caps.push((chest, [[a[0] * 0.85, a[1], a[2]], [b[0] * 0.85, b[1], b[2]]], w * 0.42));
            caps.push((chest, [[-w * 0.30, y - w * 0.8, 0.], [w * 0.30, y - w * 0.8, 0.]], w * 0.66));
        }
        if behind {
            for (i, thick) in [(spine, 0.10), (leg_l, 0.11), (leg_r, 0.11)] {
                if i != NONE {
                    caps.push((i, [r.bones[i].at, r.bones[i].tip], thick));
                }
            }
        }
        let lie = |(bone, ends, thick): (usize, [V; 2], f64)| {
            let clear = links.iter().map(|l| thick.min(nearest(&ends, r.bones[l.bone].tip).1 - 0.001)).collect();
            Capsule { bone, ends, clear, now: [[0.; 3]; 2], was: [[0.; 3]; 2] }
        };
        let lies = caps.into_iter().map(lie).collect();
        Strand { up: f.parent, drag: f.drag, behind, middle: !behind && f.at[0].abs() < 0.02, links, below, lies, root: [0.; 3], fresh: true, t }
    }
    fn update(&mut self, b: &mut Body, air: &Air) {
        const STEPS: f64 = 240.;
        let (s, dt, n) = (air.size, air.dt.min(0.05), self.links.len());
        let q = b.wq[self.up];
        let h = add(b.wp[self.up], rot(q, sub(b.rig.bones[self.links[0].bone].at, b.rig.bones[self.up].at).map(|v| v * s)));
        // only the turn around the vertical: hair hangs down whichever way the head nods
        let yl = (q[1] * q[1] + q[3] * q[3]).sqrt();
        let turn = if yl < 0.05 { q } else { [0., q[1] / yl, 0., q[3] / yl] };
        let way = |l: &Link| -> V {
            let (u, v) = (rot(turn, l.rest), rot(q, l.rest));
            let x = more(u, sub(v, u), l.grip);
            let d = size(x).max(1e-6);
            x.map(|c| c / d)
        };
        let e: Vec<V> = self.links.iter().map(way).collect();
        for c in &mut self.lies {
            let at = b.rig.bones[c.bone].at;
            c.now = c.ends.map(|p| add(b.wp[c.bone], rot(b.wq[c.bone], sub(p, at).map(|v| v * s))));
        }
        let go = sub(h, self.root);
        let far = go[0].abs() + go[1].abs() + go[2].abs();
        if self.fresh || far.is_nan() || far >= 1.5 * s + 60. * dt || self.links[0].at[0].is_nan() {
            let mut from = h;
            for (l, e) in self.links.iter_mut().zip(&e) {
                from = std::array::from_fn(|k| from[k] + e[k] * l.len * s);
                (l.at, l.was) = (from, from);
            }
            self.fresh = false;
        } else if dt > 1e-5 {
            let m = ((dt * STEPS).ceil() as i32).clamp(1, 10);
            self.t += dt;
            let t = self.t;
            let gust = 0.75 + 0.45 * (t * 1.3).sin() + 0.30 * (t * 3.1 + 1.).sin() + 0.15 * (t * 7.3).sin();
            let back = rot(q, [0., 0., -1.]);
            for j in 1..=m {
                let k = j as f64 / m as f64;
                self.fall(more(self.root, go, k), k, dt / m as f64, go.map(|v| v / dt), &e, back, air, gust);
            }
            debug_assert!(n > 0);
        } else {
            return self.show(b, h, q);
        }
        self.root = h;
        for c in &mut self.lies {
            c.was = c.now;
        }
        self.show(b, h, q);
    }
    /// A short moment of hanging from r, which moves with v; k is how far the frame has got.
    #[allow(clippy::too_many_arguments)]
    fn fall(&mut self, mut r: V, k: f64, z: f64, v: V, e: &[V], back: V, air: &Air, gust: f64) {
        const TURNS: usize = 5;
        let (n, s) = (self.links.len(), air.size);
        let lose = 1. / (1. + if self.behind { 1.8 } else { 2.7 } * z);
        let catch = if self.behind { 0.8 } else { 0.30 };
        let wind = [air.wind[0], 0., air.wind[1]];
        for i in 0..n {
            let l = &mut self.links[i];
            let stay = 1. / (1. + self.drag * (0.8 + 0.5 * i as f64 / n as f64) * z);
            let mut u: V = std::array::from_fn(|d| {
                let next = if i + 1 < n { self.below[i + 1] * e[i + 1][d] } else { 0. };
                let pull = 9.81 * (self.below[i] * e[i][d] - next) / l.len;
                let u = v[d] + ((l.at[d] - l.was[d]) / z - v[d]) * lose;
                (u + (pull + wind[d] * gust * catch) * z) * stay
            });
            // nothing whips around faster than hair can
            let (fast, most) = (size(sub(u, v)), 7. * s);
            if fast > most {
                u = std::array::from_fn(|d| v[d] + (u[d] - v[d]) * most / fast);
            }
            l.was = l.at;
            l.at = more(l.at, u, z);
        }
        for g in 0..TURNS {
            for i in 0..n {
                self.pull(&mut r, i, 1, if i == 0 { 0. } else { 0.5 }, false, s);
            }
            for i in 1..n {
                self.pull(&mut r, i, 2, if i == 1 { 0. } else { 0.4 }, true, s);
            }
            for (c, lie) in self.lies.iter().enumerate() {
                let cap: [V; 2] = std::array::from_fn(|m| more(lie.was[m], sub(lie.now[m], lie.was[m]), k));
                let room = if self.middle && c > 0 { air.pad } else { 0. };
                for (l, clear) in self.links.iter_mut().zip(&lie.clear) {
                    let (w, d) = nearest(&cap, l.at);
                    let inn = (clear + room) * s - d;
                    if inn > 0. {
                        l.at = more(l.at, w, inn);
                        if g == TURNS - 1 {
                            l.was = std::array::from_fn(|d| l.was[d] + (l.at[d] - v[d] * z - l.was[d]) * 0.10);
                        }
                    }
                }
            }
            if self.behind {
                for l in &mut self.links {
                    let inn = 0.25 * l.len * s * 0.2 - dot(sub(l.at, r), back);
                    if inn > 0. {
                        l.at = more(l.at, back, inn);
                    }
                }
            }
        }
        for i in 0..n {
            let from = if i == 0 { r } else { self.links[i - 1].at };
            bend(from, &mut self.links[i].at, e[i], if i == 0 { 0.42 } else { 0.20 });
            self.pull(&mut r, i, 1, 0., false, s); // never longer than it is
        }
    }
    /// Ties a joint to the one before it, or to the one before that.
    fn pull(&mut self, r: &mut V, i: usize, back: usize, share: f64, at_least: bool, s: f64) {
        let l = if back == 1 { self.links[i].len * s } else { (self.links[i].len + self.links[i - 1].len) * s * 0.90 };
        if i < back {
            return tie(r, &mut self.links[i].at, l, share, at_least);
        }
        let (a, b) = self.links.split_at_mut(i);
        tie(&mut a[i - back].at, &mut b[0].at, l, share, at_least);
    }
    fn show(&self, b: &mut Body, h: V, q: Q) {
        let mut j = h;
        for l in &self.links {
            b.wp[l.bone] = j;
            b.wq[l.bone] = mul(between(rot(q, l.rest), sub(l.at, j)), q);
            j = l.at;
        }
    }
}
