#[allow(unused_imports)]
use crate::prelude::*;

/// Quaternion helpers on double[4] {x, y, z, w}.
pub struct Q;
#[allow(dead_code)]
impl Q {
    pub fn id() -> Arr<f64> { arr![0., 0., 0., 1.] }
    pub fn mul(a: &Arr<f64>, b: &Arr<f64>) -> Arr<f64> {
        arr![a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2]
            + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]]
    }
    pub fn axis(x: f64, y: f64, z: f64, a: f64) -> Arr<f64> {
        let s: f64 = (a / 2.).sin();
        let l: f64 = (x * x + y * y + z * z).sqrt();
        if l < 1e-9 { return Q::id(); }
        arr![x / l * s, y / l * s, z / l * s, (a / 2.).cos()]
    }
    /// Yaw (y), then pitch (x), then roll (z), in radians.
    pub fn euler(x: f64, y: f64, z: f64) -> Arr<f64> {
        let cx: f64 = (x / 2.).cos();
        let sx: f64 = (x / 2.).sin();
        let cy: f64 = (y / 2.).cos();
        let sy: f64 = (y / 2.).sin();
        let cz: f64 = (z / 2.).cos();
        let sz: f64 = (z / 2.).sin();
        arr![cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz, cy * cx * cz + sy * sx * sz]
    }
    pub fn rot(q: &Arr<f64>, x: f64, y: f64, z: f64) -> Arr<f64> {
        let tx: f64 = 2. * (q[1] * z - q[2] * y);
        let ty: f64 = 2. * (q[2] * x - q[0] * z);
        let tz: f64 = 2. * (q[0] * y - q[1] * x);
        arr![x + q[3] * tx + q[1] * tz - q[2] * ty, y + q[3] * ty + q[2] * tx - q[0] * tz, z + q[3] * tz + q[0] * ty - q[1] * tx]
    }
    pub fn inv(q: &Arr<f64>) -> Arr<f64> { arr![-q[0], -q[1], -q[2], q[3]] }
    pub fn norm(q: &Arr<f64>) -> Arr<f64> {
        let l: f64 = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        if l < 1e-9 { return Q::id(); }
        for i in 0..4 { q.div(i, l); }
        q.clone()
    }
    pub fn lerp(a: &Arr<f64>, b: &Arr<f64>, t: f64) -> Arr<f64> {
        let d: f64 = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
        let s: f64 = (if d < 0. { -1 } else { 1 }) as f64;
        let r: Arr<f64> = Arr::<f64>::new(4);
        for i in 0..4 { r.set(i, a[i] + (b[i] * s - a[i]) * t); }
        Q::norm(&r)
    }
    /// The turn that takes x to n and z as near to u as it can get; n and u need not be of length one.
    pub fn frame(n: &Arr<f64>, u: &Arr<f64>) -> Arr<f64> {
        let mut l: f64 = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() + 1e-12;
        let ax: f64 = n[0] / l;
        let ay: f64 = n[1] / l;
        let az: f64 = n[2] / l;
        let k: f64 = u[0] * ax + u[1] * ay + u[2] * az;
        let mut cx: f64 = u[0] - k * ax;
        let mut cy: f64 = u[1] - k * ay;
        let mut cz: f64 = u[2] - k * az;
        l = (cx * cx + cy * cy + cz * cz).sqrt() + 1e-12;
        cx /= l;
        cy /= l;
        cz /= l;
        let bx: f64 = cy * az - cz * ay;
        let by: f64 = cz * ax - cx * az;
        let bz: f64 = cx * ay - cy * ax;
        let t: f64 = ax + by + cz;
        if t > 0. {
            let s: f64 = (t + 1.).sqrt() * 2.;
            return Q::norm(&arr![(bz - cy) / s, (cx - az) / s, (ay - bx) / s, s / 4.]);
        }
        if ax > by && ax > cz {
            let s: f64 = (1. + ax - by - cz).sqrt() * 2.;
            return Q::norm(&arr![s / 4., (bx + ay) / s, (cx + az) / s, (bz - cy) / s]);
        }
        if by > cz {
            let s: f64 = (1. + by - ax - cz).sqrt() * 2.;
            return Q::norm(&arr![(bx + ay) / s, s / 4., (cy + bz) / s, (cx - az) / s]);
        }
        let s: f64 = (1. + cz - ax - by).sqrt() * 2.;
        Q::norm(&arr![(cx + az) / s, (cy + bz) / s, s / 4., (ay - bx) / s])
    }
    /// Shortest turn that takes direction a to direction b.
    pub fn between(mut ax: f64, mut ay: f64, mut az: f64, mut bx: f64, mut by: f64, mut bz: f64) -> Arr<f64> {
        let la: f64 = (ax * ax + ay * ay + az * az).sqrt();
        let lb: f64 = (bx * bx + by * by + bz * bz).sqrt();
        if la < 1e-9 || lb < 1e-9 { return Q::id(); }
        ax /= la;
        ay /= la;
        az /= la;
        bx /= lb;
        by /= lb;
        bz /= lb;
        let d: f64 = ax * bx + ay * by + az * bz;
        if d < -0.99999 {
            let p: Arr<f64> = if ax.abs() < 0.8 { arr![0., az, -ay] } else { arr![-az, 0., ax] };
            return Q::axis(p[0], p[1], p[2], PI);
        }
        Q::norm(&arr![ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx, 1. + d])
    }
}

