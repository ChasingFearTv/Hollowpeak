//! Where a chunk is rock and where it is air: Gen.generate's grids and column loop.
use crate::noise::{Noise, ss};

pub const H: usize = 512;
const SEA: f64 = 114.;
const LN: usize = 32 / 4 + 1;
pub const LY: usize = H / 4 + 2;
pub const LAT: usize = LN * LN * LY;
pub type Lattice<'a> = [&'a [f64]; 4];

pub struct Column {
    pub h: f64,
    /// how far overhangs reach
    pub a: f64,
    pub inv: f64,
    pub rough: f64,
    pub heart: f64,
    pub halls: f64,
    pub open: bool,
    pub tight: bool,
    /// has to stay solid up to here because water stands next to it
    pub hold: i32,
}

fn min(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}
fn max(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}

/// How far rock hangs over.
pub fn over(n: &Noise, x: f64, y: f64, z: f64) -> f64 {
    n.n3(x * 0.023, y * 0.031, z * 0.023) * 0.84 + n.n3(x * 0.062, y * 0.075, z * 0.062) * 0.13
}

pub fn lattice(n: &Noise, x0: i32, z0: i32, ny: usize, lat: [&mut [f64]; 4]) {
    let [over, t1, t2, chambers] = lat;
    for lz in 0..LN {
        for lx in 0..LN {
            let (x, z, b) = ((x0 + lx as i32 * 4) as f64, (z0 + lz as i32 * 4) as f64, (lx + lz * LN) * LY);
            for k in 0..ny {
                let y = (k * 4) as f64;
                over[b + k] = if y > SEA - 24. { self::over(n, x, y, z) } else { 0. };
                t1[b + k] = n.n3(x * 0.0155, y * 0.023, z * 0.0155);
                t2[b + k] = n.n3(x * 0.0155 + 200., y * 0.023, z * 0.0155);
                chambers[b + k] = n.n3(x * 0.011, y * 0.019, z * 0.011 + 90.) * 0.75 + n.n3(x * 0.03, y * 0.038, z * 0.03) * 0.3;
            }
        }
    }
}

/// Craggy detail of rock faces: upright cracked columns broken by ledges.
pub fn crag(n: &Noise, x: f64, y: f64, z: f64) -> f64 {
    let a = n.n3(x * 0.105, y * 0.022, z * 0.105).abs();
    let b = n.n3(x * 0.21 + 40., y * 0.060, z * 0.21).abs();
    let w = n.n3(x * 0.019, y * 0.013, z * 0.019 + 70.);
    let ly = (y + 9. * w) * (0.135 + 0.02 * w);
    let f = ly - ly.floor();
    let on = ss(-0.12, 0.30, n.n3(x * 0.027 + 140., y * 0.031, z * 0.027));
    (0.30 - min(a, 0.42)) * 3.4 + (0.20 - min(b, 0.32)) * 1.5 + (ss(0., 0.22, f) - f) * 1.5 * on
}

#[allow(clippy::too_many_arguments)]
pub fn caves(t1: f64, t2: f64, cv: f64, y: f64, dep: f64, att: f64, heart: f64, halls: f64) -> f64 {
    let r = (t1 * t1 + t2 * t2).sqrt();
    let dc = (r - 0.125 * att * ss(3., 8., y)) * 21. + (1. - att) * 8.;
    let thr = 0.40 + (1. - ss(6., 22., y)) * 0.5 + ss(SEA - 6., SEA + 60., y) * (0.32 - 0.26 * heart * ss(14., 34., dep)) - halls * ss(20., 40., dep) + (1. - ss(7., 20., dep)) * 1.2;
    min(dc, (thr - cv) * 24.)
}

/// A great chasm that opens into a glowing hollow.
fn chasm(n: &Noise, x: f64, y: f64, z: f64, c: &[f64]) -> f64 {
    let (dx, dz) = (x - c[0], z - c[1]);
    let dd = (dx * dx + dz * dz).sqrt();
    if dd > 64. {
        return 99.;
    }
    let wob = n.n3(x * 0.06, y * 0.05, z * 0.06) * 2.6;
    let d = if y > 54. { dd - (c[2] + wob + ss(SEA + 5., SEA + 34., y) * 3.) } else { 99. };
    let ey = (y - 64.) / if y > 64. { 22. } else { 17. };
    let er = dd / 46.;
    let e = (er * er + ey * ey).sqrt();
    min(d, (e - 1.) * 14. + wob * 1.6)
}

#[allow(clippy::too_many_arguments)]
pub fn column(n: &Noise, lat: &Lattice, c: &Column, chasms: &[f64], wx: i32, wz: i32, ny: usize, yg: usize, raw: &mut [f64], open: &mut [u8]) {
    let (x, z) = ((wx & 31) as usize, (wz & 31) as usize);
    let (u, v) = (((x & 3) as f64 + 0.5) / 4., ((z & 3) as f64 + 0.5) / 4.);
    let (w0, w1, w2, w3) = ((1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v);
    let b0 = ((x >> 2) + (z >> 2) * LN) * LY;
    let (b1, b2, b3) = (b0 + LY, b0 + LN * LY, b0 + LN * LY + LY);
    let mut f = [[0f64; LY]; 4];
    for (f, a) in f.iter_mut().zip(lat) {
        for (k, f) in f[..ny].iter_mut().enumerate() {
            *f = a[b0 + k] * w0 + a[b1 + k] * w1 + a[b2 + k] * w2 + a[b3 + k] * w3;
        }
    }
    let (px, pz) = (wx as f64 + 0.5, wz as f64 + 0.5);
    for y in 0..=yg {
        let (yc, t, k) = (y as f64 + 0.5, ((y & 3) as f64 + 0.5) / 4., y >> 2);
        let mix = |q: usize| f[q][k] + (f[q][k + 1] - f[q][k]) * t;
        let mut d = (c.h - yc + c.a * mix(0)) * c.inv;
        if c.rough > 0.05 && d > -3. && d < 3. {
            d += crag(n, wx as f64, yc, wz as f64) * c.rough;
        }
        open[y] = (d <= 0.) as u8;
        if d > 0. {
            let dep = c.h - yc;
            let att = if c.open { 1. } else if c.tight { ss(7., 17., dep) } else { ss(3., 12., dep) };
            d = min(d, caves(mix(1), mix(2), mix(3), yc, dep, att, c.heart, c.halls));
        }
        for c in chasms.chunks_exact(3) {
            d = min(d, chasm(n, px, yc, pz, c));
        }
        if y < 3 || (y as i32) < c.hold && y as i32 >= c.hold - 4 && yc < c.h {
            d = max(d, 1.);
        }
        raw[y] = d;
    }
}
