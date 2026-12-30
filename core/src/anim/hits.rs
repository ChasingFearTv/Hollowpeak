//! Which body part a blade, fist or bullet touches, using the bones exactly as they are drawn: see Hits.java.
use super::turn::*;
use super::{NONE, Rig};

pub struct Hit {
    pub bone: usize,
    pub at: V,
    pub t: f64,
}
/// The nearest places of two lines, as shares of their lengths, and how far apart they are.
fn segments(p: V, q: V, a: V, b: V) -> (f64, f64, f64) {
    let (u, v, w) = (sub(q, p), sub(b, a), sub(p, a));
    let (aa, bb, cc, dd, ee) = (dot(u, u), dot(u, v), dot(v, v), dot(u, w), dot(v, w));
    let d = aa * cc - bb * bb;
    let mut s = if d < 1e-9 { 0. } else { ((bb * ee - cc * dd) / d).clamp(0., 1.) };
    let mut t = if cc < 1e-9 { 0. } else { (bb * s + ee) / cc };
    if t < 0. {
        t = 0.;
        s = if aa < 1e-9 { 0. } else { (-dd / aa).clamp(0., 1.) };
    } else if t > 1. {
        t = 1.;
        s = if aa < 1e-9 { 0. } else { ((bb - dd) / aa).clamp(0., 1.) };
    }
    let o: V = std::array::from_fn(|i| w[i] + u[i] * s - v[i] * t);
    (s, t, size(o))
}
impl Rig {
    /// Does the line p-q with thickness r touch the body? mask leaves out parts that are already gone.
    pub fn hit(&self, wq: &[Q], wp: &[V], s: f64, mask: i32, p: V, q: V, r: f64) -> Option<Hit> {
        let mut h: Option<Hit> = None;
        for (i, b) in self.bones.iter().enumerate() {
            if b.loose || mask >> b.part & 1 == 0 {
                continue;
            }
            let a = wp[i];
            let e = add(a, rot(wq[i], sub(b.tip, b.at).map(|v| v * s)));
            let (along, on, d) = segments(p, q, a, e);
            let d = d - r - b.r * s;
            if d > 0. {
                continue;
            }
            let t = along + d * 0.02;
            if h.as_ref().is_none_or(|h| t < h.t) {
                h = Some(Hit { bone: i, at: more(a, sub(e, a), on), t });
            }
        }
        h
    }
    /// A moving blade: positions in between are tested too, so fast swings cannot pass through anyone.
    #[allow(clippy::too_many_arguments)]
    pub fn sweep(&self, wq: &[Q], wp: &[V], s: f64, mask: i32, from: [V; 2], to: [V; 2], r: f64) -> Option<Hit> {
        (1..=5).find_map(|i| {
            let [p, q] = [0, 1].map(|k| more(from[k], sub(to[k], from[k]), i as f64 / 5.0));
            self.hit(wq, wp, s, mask, p, q, r)
        })
    }
    pub(super) fn known(&self, i: i32) -> usize {
        if (0..self.bones.len() as i32).contains(&i) { i as usize } else { NONE }
    }
}
