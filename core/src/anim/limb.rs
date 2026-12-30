//! Two bones that reach for a place, see Motion.limb and Motion.leg.
use super::Rig;
use super::turn::*;

/// The turns of the upper and lower bone, how far short they fell and where the end really is.
pub struct Reach {
    pub up: Q,
    pub low: Q,
    pub short: f64,
    pub end: V,
}
/// Which way an elbow or knee points while the limb reaches along d: carried over from d0 by the shortest turn.
pub fn carry(d0: V, e0: V, d: V) -> V {
    rot(between(d0, d), e0)
}
/// Turns a bone from r to v and twists it so that its front (sign) faces f.
fn aim(r: V, v: V, f: V, sign: f64) -> Q {
    let q = between(r, v);
    let l = size(v);
    let v = v.map(|c| c / l);
    let g = rot(q, [0., 0., sign]);
    let g = more(g, v, -dot(g, v));
    let f = more(f, v, -dot(f, v));
    if dot(f, f) < 1e-6 {
        return q;
    }
    let c = [g[1] * f[2] - g[2] * f[1], g[2] * f[0] - g[0] * f[2], g[0] * f[1] - g[1] * f[0]];
    mul(axis(v, dot(c, v).atan2(dot(g, f))), q)
}
impl Rig {
    pub(super) fn limb(&self, j: V, [a, b, e]: [usize; 3], t: V, pole: V) -> Reach {
        let (aa, bb, ee) = (&self.bones[a], &self.bones[b], &self.bones[e]);
        let (l1, l2) = (self.len(a, b), self.len(b, e));
        let (all, mut v) = (l1 + l2, sub(t, j));
        let mut d = size(v);
        let (max, min) = (all * 0.995, (l1 - l2).abs() + 0.06 * all);
        let short = (d - max).max(0.);
        if d < 1e-6 {
            v[1] = -1.;
            d = 1.;
        }
        let v = v.map(|c| c / d);
        // legs slow down before they are quite straight or quite folded
        if !aa.arm {
            let four = !aa.leg;
            let e0 = all * if four { 0.90 } else { 0.965 };
            let e1 = all * 0.995 - e0;
            let f0 = (all * if four { 0.52 } else { 0.40 }).max(min + 0.10 * all);
            let f1 = f0 - (all * if four { 0.34 } else { 0.22 }).max(min);
            if d > e0 {
                d = e0 + e1 * (1. - (-(d - e0) / e1).exp());
            } else if d < f0 {
                d = f0 - f1 * (1. - (-(f0 - d) / f1).exp());
            }
        }
        d = min.max(max.min(d));
        let k = (l1 * l1 + d * d - l2 * l2) / (2. * d);
        let h = (l1 * l1 - k * k).max(0.).sqrt();
        let mut p = more(pole, v, -dot(pole, v));
        let mut pl = size(p);
        if pl < 1e-5 {
            p = [0., 0., 1.];
            pl = 1.;
        }
        let p = p.map(|c| c / pl);
        let m: V = std::array::from_fn(|i| v[i] * k + p[i] * h);
        let end = v.map(|c| c * d);
        // the front of each bone lies in the plane of the bend, a quarter turn from the bone
        let (w, sign) = (d - k, if aa.arm || aa.hind { -1. } else { 1. });
        let up = aim(sub(bb.at, aa.at), m, std::array::from_fn(|i| p[i] * k - v[i] * h), sign);
        let low = aim(sub(ee.at, bb.at), sub(end, m), std::array::from_fn(|i| p[i] * w + v[i] * h), sign);
        Reach { up, low, short, end: add(j, end) }
    }
    /// A leg that bends the way its own body was made; way is where the knee points if the leg was made straight.
    pub(super) fn leg(&self, j: V, [a, b, e]: [usize; 3], t: V, way: V) -> Reach {
        let (aa, bb, ee) = (self.bones[a].at, self.bones[b].at, self.bones[e].at);
        let (u, v, dd) = (sub(bb, aa), sub(ee, bb), sub(ee, aa));
        let (l1, l2) = (size(u), size(v));
        let (all, d0) = (l1 + l2, size(dd).max(1e-6));
        let dd = dd.map(|c| c / d0);
        let k0 = dot(u, dd);
        let mut pp = more(u, dd, -k0);
        let h0 = size(pp);
        if h0 < 0.05 * all {
            pp = more(way, dd, -dot(way, dd));
            let n = size(pp).max(1e-6);
            pp = pp.map(|c| c / n);
        } else {
            pp = pp.map(|c| c / h0);
        }
        let mut d = sub(t, j);
        let far = size(d);
        let mut n = far;
        let (min, max) = ((l1 - l2).abs() + 0.06 * all, all * 0.995);
        if n < 1e-6 {
            d = dd;
            n = 1.;
        }
        let d = d.map(|c| c / n);
        let was = max.min(d0);
        let e0 = (0.88 * all).max(was.min(0.97 * all));
        let e1 = max - e0;
        let f0 = (all * 0.56).max(min + 0.12 * all).min(was);
        let f1 = (0.02 * all).max(f0 - (all * 0.36).max(min));
        n = if far > e0 {
            e0 + e1 * (1. - (-(far - e0) / e1).exp())
        } else if far < f0 {
            f0 - f1 * (1. - (-(f0 - far) / f1).exp())
        } else {
            far
        };
        n = min.max(max.min(n));
        let p = carry(dd, pp, d);
        let k = (l1 * l1 + n * n - l2 * l2) / (2. * n);
        let h = (l1 * l1 - k * k).max(0.).sqrt();
        let (kk, ww) = (if l1 * l1 - h0 * h0 <= 0. { 0. } else { k0 }, d0 - k0);
        let of = |x: V, a: f64, y: V, b: f64| -> V { std::array::from_fn(|i| x[i] * a + y[i] * b) };
        let m = of(d, k, p, h);
        let s: V = std::array::from_fn(|i| d[i] * n - m[i]);
        let axes = |f: V, u: V| frame(unit(f), unit(u));
        Reach {
            up: mul(axes(m, of(p, k, d, -h)), inv(axes(u, of(pp, kk, dd, -h0)))),
            low: mul(axes(s, of(p, n - k, d, h)), inv(axes(v, of(pp, ww, dd, h0)))),
            short: (far - max).max(0.),
            end: more(j, d, n),
        }
    }
}
