#[allow(unused_imports)]
use crate::prelude::*;

/// Column-major 4x4 matrices in float[16].
pub struct M4;
#[allow(dead_code)]
impl M4 {
    pub fn id() -> Arr<f32> {
        let m: Arr<f32> = Arr::<f32>::new(16);
        m.set(0, m.put(5, m.put(10, m.put(15, 1.))));
        m
    }
    pub fn mul(a: &Arr<f32>, b: &Arr<f32>) -> Arr<f32> {
        let r: Arr<f32> = Arr::<f32>::new(16);
        for c in 0..4 {
            for i in 0..4 {
                let mut s: f32 = 0.;
                for k in 0..4 { s += a[i + k * 4] * b[k + c * 4]; }
                r.set(i + c * 4, s);
            }
        }
        r
    }
    pub fn translate(x: f64, y: f64, z: f64) -> Arr<f32> {
        let m: Arr<f32> = M4::id();
        m.set(12, x as f32);
        m.set(13, y as f32);
        m.set(14, z as f32);
        m
    }
    /// Reversed, infinite depth: 1 at the near plane, 0 at the horizon.
    pub fn persp(fov_y: f64, aspect: f64, near: f64) -> Arr<f32> {
        let f: f64 = 1. / (fov_y / 2.).tan();
        let m: Arr<f32> = Arr::<f32>::new(16);
        m.set(0, (f / aspect) as f32);
        m.set(5, f as f32);
        m.set(11, -1.);
        m.set(14, near as f32);
        m
    }
    /// View rotation for yaw (0 looks towards -z, turning right is positive) and pitch (up is positive).
    pub fn view(yaw: f64, pitch: f64, roll: f64) -> Arr<f32> {
        let cy: f64 = yaw.cos();
        let sy: f64 = yaw.sin();
        let cp: f64 = pitch.cos();
        let sp: f64 = pitch.sin();
        let f: Arr<f64> = arr![sy * cp, sp, -cy * cp];
        let r: Arr<f64> = arr![cy, 0., sy];
        let u: Arr<f64> = arr![-sy * sp, cp, cy * sp];
        let c: f64 = roll.cos();
        let s: f64 = roll.sin();
        let m: Arr<f32> = M4::id();
        for i in 0..3 {
            let rr: f64 = r[i] * c + u[i] * s;
            let uu: f64 = u[i] * c - r[i] * s;
            m.set(i * 4, rr as f32);
            m.set(i * 4 + 1, uu as f32);
            m.set(i * 4 + 2, -f[i] as f32);
        }
        m
    }
    pub fn inv(m: &Arr<f32>) -> Arr<f32> {
        let a: Arr<f64> = Arr::<f64>::new(32);
        for r in 0..4 {
            for c in 0..4 { a.set(r * 8 + c, m[r + c * 4] as f64); }
            a.set(r * 8 + 4 + r, 1.);
        }
        for i in 0_i32..4 {
            let mut p: i32 = i;
            for r in i + 1..4 {
                if a[r * 8 + i].abs() > a[p * 8 + i].abs() { p = r; }
            }
            if p != i {
                for c in 0..8 {
                    let t: f64 = a[i * 8 + c];
                    a.set(i * 8 + c, a[p * 8 + c]);
                    a.set(p * 8 + c, t);
                }
            }
            let d: f64 = a[i * 8 + i];
            for c in 0..8 { a.div(i * 8 + c, d); }
            for r in 0..4 {
                if r != i {
                    let f: f64 = a[r * 8 + i];
                    for c in 0..8 { a.sub(r * 8 + c, f * a[i * 8 + c]); }
                }
            }
        }
        let o: Arr<f32> = Arr::<f32>::new(16);
        for r in 0..4 {
            for c in 0..4 { o.set(r + c * 4, a[r * 8 + 4 + c] as f32); }
        }
        o
    }
}

