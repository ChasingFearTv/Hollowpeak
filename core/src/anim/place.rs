//! Where every bone is in the world, and the matrices that move the skin there: see Pose.solve and Pose.matrices.
use super::turn::*;
use super::{NONE, Rig};
use std::f64::consts::PI;

#[repr(C)]
pub struct Where {
    at: V,
    face: Q,
    size: f64,
    /// How far a joint may turn in this frame, 0 when that does not matter.
    quick: f64,
}
/// Something for every bone, or nothing at all.
pub type Each<'a, const N: usize> = Option<&'a [[f64; N]]>;
/// Fills m row by row: size, turn, then moved so that rest point r lands on p.
fn put(m: &mut [f32], q: Q, p: V, r: V, s: V, lean: Option<[f64; 2]>) {
    let c: [V; 3] = match lean {
        Some(n) if (s[0] - s[1]).abs() >= 1e-9 => {
            let one = |v: V| rot(q, widen(Some(n), v, s));
            [one([1., 0., 0.]), one([0., 1., 0.]), one([0., 0., 1.])]
        }
        _ => {
            let [x, y, z, w] = q;
            [
                [(1. - 2. * (y * y + z * z)) * s[0], 2. * (x * y + w * z) * s[0], 2. * (x * z - w * y) * s[0]],
                [2. * (x * y - w * z) * s[1], (1. - 2. * (x * x + z * z)) * s[1], 2. * (y * z + w * x) * s[1]],
                [2. * (x * z + w * y) * s[2], 2. * (y * z - w * x) * s[2], (1. - 2. * (x * x + y * y)) * s[2]],
            ]
        }
    };
    for i in 0..3 {
        for k in 0..3 {
            m[i * 4 + k] = c[k][i] as f32;
        }
        m[i * 4 + 3] = (p[i] - c[0][i] * r[0] - c[1][i] * r[1] - c[2][i] * r[2]) as f32;
    }
}
/// Makes a direction wider around a leaning bone, not across the body.
fn widen(n: Option<[f64; 2]>, v: V, k: V) -> V {
    let Some(n) = n else { return [v[0] * k[0], v[1] * k[1], v[2] * k[2]] };
    let (a, l) = ((v[0] * n[0] + v[1] * n[1]) * k[0], (v[0] * n[1] - v[1] * n[0]) * k[1]);
    [a * n[0] + l * n[1], a * n[1] - l * n[0], v[2] * k[2]]
}
impl Rig {
    pub fn count(&self) -> usize {
        self.bones.len()
    }
    /// Lets no joint turn faster than the eye can follow.
    pub fn ease(&self, q: &mut [Q], kept: &mut [Q], most: f64) {
        for ((b, q), k) in self.bones.iter().zip(q).zip(kept) {
            if b.parent != NONE && !b.loose {
                *q = near(*k, *q, most);
                *k = *q;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn place(&self, q: &[Q], root: V, w: &Where, joint: Each<3>, size: Each<3>, had: &mut [Q], wq: &mut [Q], wp: &mut [V]) {
        let s = w.size;
        for (i, b) in self.bones.iter().enumerate() {
            let p = b.parent;
            if p == NONE {
                wq[i] = mul(w.face, q[i]);
                wp[i] = add(w.at, rot(w.face, add(b.at, root).map(|v| v * s)));
            } else if b.mid > 0 {
                let (a, c) = (wq[p], wq[b.mid]);
                wq[i] = half(a, c, &mut had[i], w.quick);
                wp[i] = wp[b.mid];
            } else if b.twist > 0. {
                let r = mul(inv(wq[p]), wq[p + 1]);
                wq[i] = mul(wq[p], twist(r, sub(b.tip, b.at), b.twist, &mut had[i][0], w.quick));
                wp[i] = wp[p];
            } else {
                let j = joint.map_or([0.; 3], |j| j[i]);
                let g = if b.digit { size.map_or([1.; 3], |g| g[p]) } else { [1.; 3] };
                let from = self.bones[p].at;
                let o: V = std::array::from_fn(|k| (b.at[k] - from[k] + j[k]) * s * g[k]);
                wp[i] = add(wp[p], rot(wq[p], o));
                wq[i] = mul(wq[p], q[i]);
            }
        }
    }
    /// shape: size and shift of flesh; sway: how far it swings; swell: how much it swells, as the first of its numbers.
    #[allow(clippy::too_many_arguments)]
    pub fn matrices(&self, wq: &[Q], wp: &[V], eye: V, s: f64, size: Each<3>, shape: Each<6>, sway: Each<4>, out: &mut [f32]) {
        for (i, (b, m)) in self.bones.iter().zip(out.chunks_exact_mut(12)).enumerate() {
            if !b.flesh || b.parent == NONE {
                let k = size.map_or([s; 3], |g| g[i].map(|v| s * v));
                put(m, wq[i], sub(wp[i], eye), b.at, k, b.lean);
                continue;
            }
            let p = b.parent;
            let k = size.map_or([1.; 3], |g| g[p]);
            let h = shape.map_or([1., 1., 1., 0., 0., 0.], |h| h[i]);
            let w = sway.map_or([0., 0., 0., 1.], |w| w[i]);
            let at = add(self.anchor(i, wq, wp, size, shape, s), [w[0], w[1], w[2]]);
            let u = s * w[3];
            put(m, wq[p], sub(at, eye), b.at, [u * h[0] * k[0], u * h[1] * k[1], u * h[2] * k[2]], b.lean);
        }
    }
}
impl Rig {
    /// Where a piece of flesh would be if it did not swing.
    pub(super) fn anchor(&self, i: usize, wq: &[Q], wp: &[V], size: Each<3>, shape: Each<6>, s: f64) -> V {
        let (b, p) = (&self.bones[i], self.bones[i].parent);
        let h = shape.map_or([0.; 6], |h| h[i]);
        let v = add(sub(b.at, self.bones[p].at), [h[3], h[4], h[5]]);
        let v = widen(b.lean, v, size.map_or([1.; 3], |g| g[p]));
        add(wp[p], rot(wq[p], v.map(|v| v * s)))
    }
}
/// Brings the joints between joints up to date after something else has moved the bones.
pub fn halves(r: &Rig, wq: &mut [Q], wp: &mut [V], had: &mut [Q], quick: f64) {
    for i in (1..r.bones.len()).rev() {
        let b = &r.bones[i];
        if b.mid == 0 {
            break;
        }
        wq[i] = half(wq[b.parent], wq[b.mid], &mut had[i], quick);
        wp[i] = wp[b.mid];
    }
}
/// A joint between two bones: turned half-way from one to the other.
fn half(a: Q, c: Q, had: &mut Q, quick: f64) -> Q {
    let w = a[0] * c[0] + a[1] * c[1] + a[2] * c[2] + a[3] * c[3];
    let mut s = if w < 0. { -1. } else { 1. };
    if w.abs() < 0.38 {
        // bent so far that both ways round are as good: the way it went before
        let was = mul(a, *had);
        let (mut p, mut q) = (0., 0.);
        for k in 0..4 {
            p += was[k] * (a[k] + c[k]);
            q += was[k] * (a[k] - c[k]);
        }
        if p != 0. || q != 0. {
            s = if p * p * (2. - 2. * w) >= q * q * (2. + 2. * w) { 1. } else { -1. };
        }
    }
    let h: Q = std::array::from_fn(|k| a[k] + s * c[k]);
    let l = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2] + h[3] * h[3]).sqrt();
    let mut h = h.map(|v| v / l);
    let mut o = mul(inv(a), h);
    if quick > 0. && (had[0] != 0. || had[3] != 0.) {
        o = near(*had, o, quick);
        h = mul(a, o);
    }
    *had = o;
    h
}
/// Shares the turning of the hand around the forearm.
fn twist(r: Q, v: V, share: f64, had: &mut f64, quick: f64) -> Q {
    let mut a = 2. * (dot([r[0], r[1], r[2]], v) / size(v)).atan2(r[3]);
    if a > PI {
        a -= 2. * PI;
    }
    if a < -PI {
        a += 2. * PI;
    }
    if a.abs() > 2.3 {
        let o = if a > 0. { a - 2. * PI } else { a + 2. * PI };
        if (o - *had).abs() < (a - *had).abs() {
            a = o;
        }
    }
    if quick > 0. {
        a = *had + (a - *had).clamp(-quick, quick);
    }
    *had = a;
    axis(v, a * share)
}
