//! A moment of movement as a list of numbers: where hips, hands and feet are, how the body twists, where the weapon points. See Motion.java.

/// How many channels there are.
pub const N: usize = 68;
pub type C = [f64; N];
pub const HX: usize = 0;
pub const HY: usize = 1;
pub const HZ: usize = 2;
pub const HYAW: usize = 3;
pub const HPIT: usize = 4;
pub const HROL: usize = 5;
pub const CYAW: usize = 6;
pub const CPIT: usize = 7;
pub const CROL: usize = 8;
pub const NYAW: usize = 9;
pub const NPIT: usize = 10;
pub const RX: usize = 11;
pub const RY: usize = 12;
pub const RZ: usize = 13;
pub const BX: usize = 14;
pub const BY: usize = 15;
pub const BZ: usize = 16;
pub const LX: usize = 17;
pub const LY: usize = 18;
pub const LZ: usize = 19;
pub const LON: usize = 20;
pub const FLX: usize = 21;
pub const FLY: usize = 22;
pub const FLZ: usize = 23;
pub const FLW: usize = 24;
pub const FRX: usize = 25;
pub const FRY: usize = 26;
pub const FRZ: usize = 27;
pub const FRW: usize = 28;
pub const ER: usize = 29;
pub const EL: usize = 30;
pub const FLP: usize = 31;
pub const FRP: usize = 32;
pub const TUCK: usize = 33;
pub const OX: usize = 34;
pub const OY: usize = 35;
pub const OZ: usize = 36;
pub const NROL: usize = 37;
/// Open hands: how much, where the fingers point, where the palm faces.
pub const GR: usize = 38;
pub const FR: usize = 39;
pub const PR: usize = 42;
pub const GL: usize = 45;
pub const FL: usize = 46;
pub const PL: usize = 49;
/// Shapes of the right and left hand.
pub const HR: usize = 52;
pub const HL: usize = 60;
pub type Shape = [f64; 8];
pub const RELAX: Shape = [0.20, 0.26, 0.31, 0.36, 0.40, 0.22, 0.25, 0.];
pub const SPLAY: Shape = [-0.07, -0.07, -0.05, -0.02, 1.55, -0.10, 0., 0.];
pub const FLAT: Shape = [0.02, 0.02, 0.02, 0.03, 0.10, 0.05, 0.05, 0.];
pub const GRIP: Shape = [0.88, 0.90, 0.91, 0.92, 0.05, 0.88, 0.80, 0.];
pub const LOOSE: Shape = [0.56, 0.62, 0.67, 0.72, 0.15, 0.62, 0.55, 0.];
pub const CLAW: Shape = [0.44, 0.44, 0.46, 0.48, 0.95, 0.15, 0.40, -0.70];

/// Standing relaxed.
pub fn rest() -> C {
    let mut c = [0.; N];
    for (at, v) in [(RX, [-0.27, 0.88, 0.07]), (BX, [-0.05, -0.35, 1.]), (LX, [0.27, 0.88, 0.07]), (OX, [0.05, -0.35, 1.]), (FR, [0., -1., 0.]), (FL, [0., -1., 0.]), (PR, [1., 0., 0.]), (PL, [-1., 0., 0.])] {
        c[at..at + 3].copy_from_slice(&v);
    }
    c[HR..HL].copy_from_slice(&RELAX);
    c[HL..].copy_from_slice(&RELAX);
    c
}
/// How much of the upper body, the hips and the legs takes part.
pub fn mask(up: f64, hip: f64, leg: f64) -> C {
    let mut m = [up; N];
    m[HX..=HROL].fill(hip);
    m[FLX..=FRW].fill(leg);
    m[FLP..=TUCK].fill(leg);
    if hip == 0. {
        for i in [CYAW, CPIT, CROL, NYAW, NPIT, NROL] {
            m[i] = 0.;
        }
    }
    m
}
pub fn mix(a: &mut C, b: &C, w: f64) {
    for (a, b) in a.iter_mut().zip(b) {
        *a += (b - *a) * w;
    }
}
pub fn masked(a: &mut C, b: &C, w: f64, m: &C) {
    for i in 0..N {
        a[i] += (b[i] - a[i]) * w * m[i];
    }
}
/// Key poses over time, joined by smooth curves.
pub struct Clip {
    pub length: f64,
    t: Vec<f64>,
    k: Vec<C>,
    m: Vec<C>,
}
impl Clip {
    pub fn new(t: &[f64], k: &[C]) -> Clip {
        let n = t.len();
        let mut m = vec![[0.; N]; n];
        for i in 1..n.max(1) - 1 {
            for (c, m) in m[i].iter_mut().enumerate() {
                let a = (k[i][c] - k[i - 1][c]) / (t[i] - t[i - 1]).max(1e-4);
                let b = (k[i + 1][c] - k[i][c]) / (t[i + 1] - t[i]).max(1e-4);
                *m = if a * b <= 0. { 0. } else { 2. * a * b / (a + b) };
            }
        }
        Clip { length: t[n - 1], t: t.to_vec(), k: k.to_vec(), m }
    }
    pub fn at(&self, x: f64) -> C {
        let (t, n) = (&self.t, self.t.len());
        if x <= t[0] {
            return self.k[0];
        }
        if x.is_nan() || x >= self.length {
            return self.k[n - 1];
        }
        let mut i = if n < 9 { 0 } else { (n - 2).min((x / self.length * (n - 1) as f64) as usize) };
        while i > 0 && x < t[i] {
            i -= 1;
        }
        while x > t[i + 1] {
            i += 1;
        }
        let d = t[i + 1] - t[i];
        let u = (x - t[i]) / d;
        let (u2, u3) = (u * u, u * u * u);
        let (a, b, c, e) = (2. * u3 - 3. * u2 + 1., u3 - 2. * u2 + u, -2. * u3 + 3. * u2, u3 - u2);
        let (k, l, m, o) = (&self.k[i], &self.k[i + 1], &self.m[i], &self.m[i + 1]);
        std::array::from_fn(|q| a * k[q] + b * d * m[q] + c * l[q] + e * d * o[q])
    }
    /// A clip that runs round and round.
    pub fn round(&self, x: f64) -> C {
        let x = x % self.length;
        self.at(if x < 0. { x + self.length } else { x })
    }
}
/// Keeps momentum when the movement being played changes: the difference fades out like a damped spring instead of jumping.
#[repr(C)]
pub struct Flow {
    off: C,
    vel: C,
    prev: C,
    pub cut: f64,
    half: f64,
}
impl Flow {
    pub fn step(&mut self, out: &mut C, target: &C, dt: f64) {
        const ROUND: f64 = 6.283185307;
        if dt > 0. {
            if self.cut != 0. {
                for i in 0..N {
                    let v = (out[i] - self.prev[i]) / dt;
                    self.off[i] = out[i] - target[i];
                    if i == HYAW || i == NYAW || i == HPIT {
                        self.off[i] -= (self.off[i] / ROUND).round_ties_even() * ROUND;
                    }
                    self.vel[i] = v.clamp(-14., 14.);
                }
                self.cut = 0.;
            }
            let y = 1.3862944 / self.half;
            let e = (-y * dt).exp();
            for (o, v) in self.off.iter_mut().zip(&mut self.vel) {
                let j = *v + *o * y;
                *o = e * (*o + j * dt);
                *v = e * (*v - j * y * dt);
            }
        }
        self.prev = *out;
        for i in 0..N {
            out[i] = target[i] + self.off[i];
        }
    }
}
