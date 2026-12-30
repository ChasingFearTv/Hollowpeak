//! Directions and turns, see Q.java.
pub type V = [f64; 3];
pub type Q = [f64; 4];
pub const ID: Q = [0., 0., 0., 1.];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn size(v: V) -> f64 {
    dot(v, v).sqrt()
}
/// a and so much of b.
pub fn more(a: V, b: V, k: f64) -> V {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
pub fn unit(v: V) -> V {
    let l = size(v);
    if l < 1e-6 { [0., 0., 1.] } else { [v[0] / l, v[1] / l, v[2] / l] }
}
pub fn mul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn axis(v: V, a: f64) -> Q {
    let l = size(v);
    if l < 1e-9 {
        return ID;
    }
    let (s, c) = (a / 2.).sin_cos();
    [v[0] / l * s, v[1] / l * s, v[2] / l * s, c]
}
/// Yaw (y), then pitch (x), then roll (z).
pub fn euler(x: f64, y: f64, z: f64) -> Q {
    let ((sx, cx), (sy, cy), (sz, cz)) = ((x / 2.).sin_cos(), (y / 2.).sin_cos(), (z / 2.).sin_cos());
    [cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz, cy * cx * cz + sy * sx * sz]
}
pub fn rot(q: Q, [x, y, z]: V) -> V {
    let (tx, ty, tz) = (2. * (q[1] * z - q[2] * y), 2. * (q[2] * x - q[0] * z), 2. * (q[0] * y - q[1] * x));
    [x + q[3] * tx + q[1] * tz - q[2] * ty, y + q[3] * ty + q[2] * tx - q[0] * tz, z + q[3] * tz + q[0] * ty - q[1] * tx]
}
pub fn inv(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn norm(q: Q) -> Q {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l < 1e-9 { ID } else { q.map(|v| v / l) }
}
pub fn lerp(a: Q, b: Q, t: f64) -> Q {
    let s = if a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0. { -1. } else { 1. };
    norm(std::array::from_fn(|i| a[i] + (b[i] * s - a[i]) * t))
}
/// From a towards b, but no farther than so many radians.
pub fn near(a: Q, b: Q, most: f64) -> Q {
    let g = 2. * (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs().min(1.).acos();
    if g <= most { b } else { lerp(a, b, most / g) }
}
/// The turn that takes x to n and z as near to u as it can get.
pub fn frame(n: V, u: V) -> Q {
    let l = size(n) + 1e-12;
    let [ax, ay, az] = n.map(|v| v / l);
    let c = more(u, [ax, ay, az], -dot(u, [ax, ay, az]));
    let l = size(c) + 1e-12;
    let [cx, cy, cz] = c.map(|v| v / l);
    let (bx, by, bz) = (cy * az - cz * ay, cz * ax - cx * az, cx * ay - cy * ax);
    let t = ax + by + cz;
    norm(if t > 0. {
        let s = (t + 1.).sqrt() * 2.;
        [(bz - cy) / s, (cx - az) / s, (ay - bx) / s, s / 4.]
    } else if ax > by && ax > cz {
        let s = (1. + ax - by - cz).sqrt() * 2.;
        [s / 4., (bx + ay) / s, (cx + az) / s, (bz - cy) / s]
    } else if by > cz {
        let s = (1. + by - ax - cz).sqrt() * 2.;
        [(bx + ay) / s, s / 4., (cy + bz) / s, (cx - az) / s]
    } else {
        let s = (1. + cz - ax - by).sqrt() * 2.;
        [(cx + az) / s, (cy + bz) / s, s / 4., (ay - bx) / s]
    })
}
/// The shortest turn that takes direction a to direction b.
pub fn between(a: V, b: V) -> Q {
    let (la, lb) = (size(a), size(b));
    if la < 1e-9 || lb < 1e-9 {
        return ID;
    }
    let ([ax, ay, az], [bx, by, bz]) = (a.map(|v| v / la), b.map(|v| v / lb));
    let d = ax * bx + ay * by + az * bz;
    if d < -0.99999 {
        return axis(if ax.abs() < 0.8 { [0., az, -ay] } else { [-az, 0., ax] }, std::f64::consts::PI);
    }
    norm([ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx, 1. + d])
}
