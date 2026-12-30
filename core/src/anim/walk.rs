//! Walking, running, swimming, climbing, falling and standing about, see Motion.travel and GroundStride.
use super::channels::*;
use super::ss;
use std::f64::consts::PI;

/// The recorded movements that getting around is made of, see Moves.
pub struct Gaits<'a> {
    pub stands: [&'a Clip; 6],
    pub sits: [&'a Clip; 3],
    pub walk: &'a Clip,
    pub run: &'a Clip,
    pub float: Option<&'a Clip>,
    pub swim: Option<&'a Clip>,
}
/// What somebody is doing, see Motion.Travel. Speeds are in the body's own frame, divided by its size.
#[repr(C)]
pub struct Travel {
    left: f64,
    forward: f64,
    turn: f64,
    vy: f64,
    phase: f64,
    time: f64,
    seed: f64,
    crouch: f64,
    landing: f64,
    seat: f64,
    seat_y: f64,
    air: f64,
    pub ready: f64,
    /// Yes or no, one bit each: steady, full, dozing, on the ground, swimming, climbing, gliding.
    is: f64,
}
impl Travel {
    fn has(&self, bit: i32) -> bool {
        self.is as i32 >> bit & 1 != 0
    }
    fn steady(&self) -> bool {
        self.has(0)
    }
    fn full(&self) -> bool {
        self.has(1)
    }
    fn doze(&self) -> bool {
        self.has(2)
    }
    fn ground(&self) -> bool {
        self.has(3)
    }
    fn swim(&self) -> bool {
        self.has(4)
    }
    fn climb(&self) -> bool {
        self.has(5)
    }
    fn glide(&self) -> bool {
        self.has(6)
    }
    pub fn speed(&self) -> f64 {
        self.left.hypot(self.forward)
    }
    pub fn sitting(&self) -> bool {
        self.seat > 0.
    }
    /// Advances the step cycle; gives 1 or 2 when the left or right foot lands.
    pub fn step(&mut self, dt: f64) -> i32 {
        self.time += dt;
        let mut v = self.speed();
        if self.climb() {
            v = (self.vy.abs() * 1.4).max(self.left.abs());
        }
        if self.swim() {
            v = (v * 0.55).max(0.5);
        }
        let p = self.phase;
        let length = if self.steady() && !self.climb() && !self.swim() && !self.glide() { pace(v) } else { cycle(v) };
        self.phase = (p + v / length * dt) % 1.;
        self.landing = (self.landing - dt * 3.5).max(0.);
        self.air = if self.ground() || self.swim() || self.climb() { 0. } else { self.air + dt };
        if !self.ground() || v < 0.3 {
            0
        } else if p > self.phase {
            1
        } else if p < 0.5 && self.phase >= 0.5 {
            2
        } else {
            0
        }
    }
}
/// A moment of walking or running. The clips are padded by two frames of their 48; the planted foot is aligned with the footstep.
fn sample(m: &Gaits, phase: f64, run: f64) -> C {
    let walk = || m.walk.at((phase + 2.0 / 48.) % 1. + 2.0 / 48.);
    let fast = || m.run.at((phase + 5.0 / 48.) % 1. + 2.0 / 48.);
    if run >= 1. {
        return fast();
    }
    let mut c = walk();
    if run > 0. {
        mix(&mut c, &fast(), run);
    }
    c
}
/// The recordings were made on other bodies, which stood a little lower: here everybody stands up straight.
/// The recordings were made on other bodies, which stood a little lower: here everybody stands up straight, the shoulders low and wide open, the elbows behind the body and the hands beside the thighs.
fn upright(g: &mut C) {
    let up = g[HY] * 0.72;
    g[HY] -= up;
    g[HZ] *= 0.45;
    g[HX] *= 0.75;
    g[HPIT] *= 0.5;
    g[HROL] *= 0.8;
    g[CPIT] = g[CPIT] * 0.42 - 0.025;
    g[CROL] *= 0.7;
    g[NPIT] = g[NPIT] * 0.45;
    g[FLY] = (0.0_f64).max(g[FLY] + 0.022);
    g[FRY] = (0.0_f64).max(g[FRY] + 0.022);
    g[FLW] *= 0.6;
    g[FRW] *= 0.6;
    g[FLX] *= 0.6;
    g[FRX] *= 0.6;
    for s in 0..2 {
        let o = if s == 0 { RX } else { LX };
        let sg = if s == 0 { -1. } else { 1. };
        let x = g[o] * sg;
        let low = ss(1.02, 0.92, g[o + 1]);
        g[o] = sg * (x + (0.215_f64.max(0.215 + (x - 0.24) * 0.55) - x) * low);
        g[o + 1] -= up * 0.85 + 0.018 * low;
        g[o + 2] += (g[o + 2] * 0.55 + 0.010 - g[o + 2]) * low;
        let e = if s == 0 { ER } else { EL };
        g[e] += (g[e].min(-0.34) - g[e]) * low;
    }
}
/// One of the ways to stand still.
fn stand(m: &Gaits, k: i32, t: f64) -> C {
    let mut o = m.stands[k.rem_euclid(m.stands.len() as i32) as usize].round(t);
    upright(&mut o);
    o
}
/// Sitting on something: a recorded way to sit, lifted to the height of the seat, with the feet on the floor.
fn sit(m: &Gaits, s: &Travel, t: f64, c: &mut C) {
    let k = m.sits[if s.doze() { 2 } else { (s.seed * 7.).abs() as i32 as usize % 2 }];
    let (g2, mut g) = (k.at(0.), k.round(t));
    let up = s.seat_y - 0.80 - g2[HY];
    let on = -0.28 - g2[HZ];
    g[HY] += up;
    g[RY] += up;
    g[LY] += up;
    for i in [HZ, RZ, LZ, FLZ, FRZ] {
        g[i] += on;
    }
    mix(c, &g, s.seat);
}
/// Writes the travelling pose. stance is how the character stands when still (relaxed or ready to fight).
pub fn travel(m: &Gaits, s: &Travel, stance: &C, c: &mut C) {
    *c = *stance;
    let v = s.left.hypot(s.forward);
    let t = s.time + s.seed;
    let br = (t * 1.9).sin();
    if s.swim() {
        stroke(m, s, c);
        return;
    }
    if s.climb() {
        climb(s, c);
        return;
    }
    if s.glide() {
        glide(s, c);
        return;
    }
    if !s.ground() && s.air > 0.06 {
        air(s, c);
        return;
    }
    if s.steady() && s.seat == 0. {
        stride(m, s, c);
        return;
    }
    let still = 1. - ss(0.1, 1.1, v);
    let calm = if stance[HY] > -0.03 { still } else { 0. };
    if calm > 0.001 {
        // everybody stands in a way of their own, and changes it from time to time
        let long1: f64 = 34.;
        let w0 = t / long1 + s.seed * 0.37;
        let a = w0.floor() as i32;
        let e = ss(0.94, 1., w0 - a as f64);
        let mut g = stand(m, a, t);
        if e > 0. {
            mix(&mut g, &stand(m, a + 1, t), e);
        }
        
        if s.full() {
            g[GR] = 0.;
            g[BX..=BZ].copy_from_slice(&stance[BX..=BZ]);
        }
        mix(c, &g, calm);
    }
    let sway = (t * 0.55).sin() + (t * 0.31 + 2.).sin() * 0.7;
    c[CPIT] += br * 0.018;
    c[RY] += br * 0.007;
    c[LY] += br * 0.007;
    c[HY] += br * 0.003 - s.crouch * 0.30 - s.landing * 0.20;
    c[CPIT] += s.crouch * 0.45 + s.landing * 0.30;
    c[HPIT] += s.crouch * 0.20;
    let rest = still - calm;
    c[HX] += sway * 0.012 * rest;
    c[HROL] += sway * 0.012 * rest;
    c[CROL] -= sway * 0.016 * rest;
    c[NYAW] += (t * 0.23).sin() * (t * 0.71).sin() * (0.28 * calm + 0.04 * rest);
    if s.seat > 0. {
        sit(m, s, t, c);
        if s.seat > 0.4 {
            return;
        }
    }
    if v < 0.1 {
        return;
    }
    let run = ss(2.4, 6.2, v);
    let on = 1. - still;
    let dx = s.left / v;
    let dz = s.forward / v;
    let ll = cycle(v);
    let w = 2. * PI;
    let ph = s.phase;
    let back = if dz < -0.2 { 1. } else { 0. };
    // recorded steps, as long as the ground needs them
    let mut g = m.walk.at((ph * 48. + 2.) / 48.);
    if run > 0.001 {
        mix(&mut g, &m.run.at((ph * 48. + 2.) / 48.), run);
    }
    for f in 0..2 {
        let o = if f == 0 { FLX } else { FRX };
        let a = g[o + 2] * ll * (1. - 0.25 * dx.abs());
        let y = (0.0_f64).max(g[o + 1]);
        let p = g[if f == 0 { FLP } else { FRP }];
        let side = if f == 0 { 1. } else { -1. };
        let bx = c[o] * 0.35 - side * 0.035 * run;
        let bz = c[o + 2] * 0.3;
        c[o] += (bx + dx * a - c[o]) * on;
        c[o + 1] += (y - c[o + 1]) * on;
        c[o + 2] += (bz + dz * a - c[o + 2]) * on;
        let q = if f == 0 { FLP } else { FRP };
        c[q] = p * on * (if dz < -0.2 { -0.4 } else { 1. });
        let yw = if f == 0 { FLW } else { FRW };
        c[yw] += (dx.atan2(0.35_f64.max(dz.abs())) * 0.35 * (if back > 0. { -1. } else { 1. }) - c[yw] * 0.7) * on;
    }
    let bob = (w * (ph * 2. - 0.06 - run * 0.2)).cos();
    let fw = (-0.35_f64).max(dz);
    c[HY] += (g[HY] - 0.012) * on;
    c[HX] += g[HX] * on;
    c[HYAW] += (g[HYAW] * dz + dx * 0.25) * on;
    c[HROL] += g[HROL] * on;
    c[CYAW] += (g[CYAW] * dz - dx * 0.15) * on;
    c[HPIT] += g[HPIT] * fw * on;
    c[CPIT] += g[CPIT] * fw * on;
    c[CROL] += (g[CROL] - s.turn * 0.055 * (0.4 + run)) * on;
    c[NROL] += g[NROL] * on;
    c[HROL] -= s.turn * 0.045 * run * on;
    c[NPIT] += 0.02 * run - bob * 0.015;
    c[NYAW] += s.turn * 0.06;
    let free = if stance[HY] > -0.03 { 1. } else { 0.45 };
    let sw = (0.17 + 0.20 * run) * free * on;
    for h in 0..2 {
        let a = (w * (ph - 0.05)).cos() * (if h == 0 { -1. } else { 1. });
        let side = if h == 0 { 1. } else { -1. };
        let o = if h == 0 { LX } else { RX };
        if free == 1. {
            for i in 0..3 {
                c[o + i] += (g[o + i] - c[o + i]) * on;
            }
            let e = if h == 0 { EL } else { ER };
            c[e] += (g[e] - c[e]) * on;
        } else {
            c[o + 2] += a * sw * 0.35;
            c[o + 1] += bob * 0.018 * (1. + run) * on;
            c[o] += side * 0.01 * run;
        }
    }
    if free == 1. {
        c[BY] += (-0.15 + 0.25 * run + (w * ph).cos() * 0.2 * run - c[BY]) * on;
        c[BX] += (-0.18 - c[BX]) * on * run;
        for h in [HR, HL] {
                for i in 0..LOOSE.len() {
                    c[h + i] += (LOOSE[i] - c[h + i]) * on * run;
                }
        }
    }
}
fn shape(c: &mut C, at: usize, s: &Shape, k: f64) {
    for i in 0..s.len() {
        c[at + i] += (s[i] - c[at + i]) * k;
    }
}
fn turn(c: &mut C, g: usize, way: [f64; 6]) {
    c[g] = 1.;
    c[g + 1..g + 7].copy_from_slice(&way);
}
fn air(s: &Travel, c: &mut C) {
    let up = ss(-3.5, 3.5, s.vy);
    let fall = ss(-4., -16., s.vy);
    let t = s.time * 9.;
    let k = ss(0.06, 0.2, s.air);
    let mut o = *c;
    o[HPIT] = 0.10 * up - 0.05;
    o[CPIT] = 0.08 - 0.1 * fall;
    o[FLX] = 0.02;
    o[FLY] = 0.30 * up + 0.12;
    o[FLZ] = 0.16 * up - 0.05 + t.sin() * 0.10 * fall;
    o[FLP] = 0.5;
    o[FRX] = -0.02;
    o[FRY] = 0.14 * up + 0.20;
    o[FRZ] = -0.22 * up - 0.08 - t.sin() * 0.10 * fall;
    o[FRP] = 0.7;
    o[LX] = 0.42 + 0.16 * fall;
    o[LY] = 1.12 + 0.10 * up + 0.36 * fall + t.sin() * 0.07 * fall;
    o[LZ] = 0.12 - 0.1 * up;
    o[EL] = 0.35;
    shape(&mut o, HL, &SPLAY, 0.8);
    if c[LON] < 0.5 {
        shape(&mut o, HR, &SPLAY, 0.8);
        o[RX] = -0.42 - 0.12 * fall;
        o[RY] = 1.10 + 0.30 * fall + t.cos() * 0.07 * fall;
        o[RZ] = 0.10 + 0.08 * up;
        o[ER] = 0.35;
    }
    mix(c, &o, k);
}
/// Recorded strokes: treading water when still, long pulls when going somewhere.
fn stroke(m: &Gaits, s: &Travel, c: &mut C) {
    let go = ss(0.3, 1.5, s.left.hypot(s.forward));
    let (Some(still), Some(on)) = (m.float, m.swim) else { return swim(s, c) };
    *c = still.at((s.time + s.seed) % still.length);
    c[HZ] = 0.;
    c[HY] -= 0.10;
    if go > 0. {
        mix(c, &on.at(s.phase * on.length), go);
    }
}
fn swim(s: &Travel, c: &mut C) {
    let w = 2. * PI;
    let p = s.phase * w;
    let go = ss(0.3, 1.5, s.left.hypot(s.forward));
    *c = rest();
    c[HPIT] = 0.25 + 1.0 * go;
    c[HY] = -0.12 + p.sin() * 0.02;
    c[CPIT] = -0.12 * go;
    c[NPIT] = -0.25 * go;
    let sr = p.sin();
    let cr = p.cos();
    c[LX] = 0.30 + 0.26 * (0.0_f64).max(cr);
    c[LY] = 1.10 - 0.05 * go + sr * 0.10;
    c[LZ] = 0.30 + 0.40 * go * (0.4 + 0.6 * sr);
    c[RX] = -c[LX];
    c[RY] = c[LY];
    c[RZ] = c[LZ];
    c[FLX] = 0.04;
    c[FLY] = 0.10 + go * 0.55 + (p * 2.).sin() * 0.09;
    c[FLZ] = -0.10 - go * 0.60;
    c[FRX] = -0.04;
    c[FRY] = 0.10 + go * 0.55 - (p * 2.).sin() * 0.09;
    c[FRZ] = -0.10 - go * 0.60;
    c[FRP] = 0.5 + go * 0.8;
    c[FLP] = c[FRP];
    c[BY] = -0.8;
    c[BZ] = -0.3;
    shape(c, HR, &FLAT, 0.8);
    shape(c, HL, &FLAT, 0.8);
    let push = (0.0_f64).max(-p.sin());
    turn(c, GL, [0.15, 0.25 * (1. - go), 1., -0.35 - 0.5 * push, -1. + 0.4 * push, -0.55 * push]);
    turn(c, GR, [-0.15, 0.25 * (1. - go), 1., 0.35 + 0.5 * push, -1. + 0.4 * push, -0.55 * push]);
}
fn climb(s: &Travel, c: &mut C) {
    let w = 2. * PI;
    let p = s.phase * w;
    let a = p.sin();
    let sl = p.cos();
    *c = rest();
    c[HY] = -0.10 + a.abs() * 0.03;
    c[HZ] = -0.03;
    c[HPIT] = 0.05;
    c[CPIT] = -0.04;
    c[NPIT] = -0.35;
    c[CROL] = a * 0.06;
    c[HX] = a * 0.02;
    c[LX] = 0.24;
    c[LY] = 1.55 + a * 0.22;
    c[LZ] = 0.30;
    c[RX] = -0.24;
    c[RY] = 1.55 - a * 0.22;
    c[RZ] = 0.30;
    turn(c, GL, [-0.10, 1., 0.12, 0., -0.12, 1.]);
    turn(c, GR, [0.10, 1., 0.12, 0., -0.12, 1.]);
    shape(c, HL, &CLAW, 1. - 0.55 * (0.0_f64).max(sl));
    shape(c, HR, &CLAW, 1. - 0.55 * (0.0_f64).max(-sl));
    c[EL] = 0.25;
    c[ER] = c[EL];
    c[FLX] = 0.10;
    c[FLY] = 0.34 - a * 0.20;
    c[FLZ] = 0.20;
    c[FRX] = -0.10;
    c[FRY] = 0.34 + a * 0.20;
    c[FRZ] = 0.20;
    c[FRP] = -0.35;
    c[FLP] = c[FRP];
    c[FLW] = 0.35;
    c[FRW] = -0.35;
    c[BY] = -1.;
    c[BZ] = -0.2;
}
fn glide(s: &Travel, c: &mut C) {
    let t = s.time;
    let a = (t * 2.1).sin() * 0.04;
    *c = rest();
    c[HPIT] = 0.22 + s.forward * 0.015;
    c[HROL] = -s.turn * 0.12 + a * 0.3;
    c[CPIT] = 0.05;
    c[NPIT] = -0.05;
    c[LX] = 0.27;
    c[LY] = 1.86;
    c[LZ] = 0.16;
    c[RX] = -0.27;
    c[RY] = 1.86;
    c[RZ] = 0.16;
    c[BX] = 1.;
    c[BY] = 0.;
    c[BZ] = 0.15;
    c[OX] = -1.;
    c[OY] = 0.;
    c[OZ] = 0.15;
    shape(c, HR, &GRIP, 1.);
    shape(c, HL, &GRIP, 1.);
    c[EL] = 0.1;
    c[ER] = c[EL];
    c[FLX] = 0.02;
    c[FLY] = 0.12 + a;
    c[FLZ] = -0.22 + a;
    c[FRX] = -0.03;
    c[FRY] = 0.20 - a;
    c[FRZ] = -0.32 - a;
    c[FRP] = 0.9;
    c[FLP] = c[FRP];
}
/// Bends down or gives way after a jump: the hands sink with the shoulders and hang below them.
fn sink(s: &Travel, c: &mut C) {
    let y = s.crouch * 0.30 + s.landing * 0.20;
    let z = s.crouch * 0.20 + s.landing * 0.10;
    c[RY] -= y;
    c[LY] -= y;
    c[RZ] += z;
    c[LZ] += z;
}
pub fn cycle(v: f64) -> f64 {
    1.05 + 2.0 * ss(0.8, 6., v)
}
/// Metres per pair of steps. Grow the stride before increasing cadence.
pub fn pace(speed: f64) -> f64 {
    1.04 + 0.52 * ss(0.3, 1.9, speed) + 1.45 * ss(1.6, 4.9, speed) + 0.74 * ss(4.4, 7.1, speed) + (0.0_f64).max(speed - 7.1) * 0.45
}
fn stride(m: &Gaits, s: &Travel, c: &mut C) {
    let v = s.forward.hypot(s.left);
    let go = ss(0.08, 1.55, v);
    let free = 1. - s.ready;
    let idle = (1. - go) * free;
    let time = s.time + s.seed;
    let breath = (time * 1.52).sin();
    if idle > 0. {
        let a = m.stands[0].at(time * 0.76 % m.stands[0].length);
        // Keep the subtle shift of weight. Feet stay put and gaze belongs to the player.
        c[HX] += a[HX] * 0.34 * idle;
        c[HY] += (-0.012 + 0.0025 * breath) * idle;
        c[HYAW] += a[HYAW] * 0.44 * idle;
        c[HROL] += a[HROL] * 0.38 * idle;
        c[CYAW] += a[CYAW] * 0.36 * idle;
        c[CPIT] += (0.012 + 0.009 * breath) * idle;
        c[CROL] -= a[HROL] * 0.32 * idle;
        c[FLW] += 0.11 * idle;
        c[FRW] -= 0.11 * idle;
        c[FLZ] += 0.035 * idle;
        c[FRZ] -= 0.035 * idle;
        for arm in [RX, LX] {
                let sign = if arm == LX { 1. } else { -1. };
                c[arm] += (0.245 * sign + 0.22 * (a[arm] - sign * 0.31) - c[arm]) * idle;
                c[arm + 1] += (0.881 + 0.004 * breath + 0.18 * (a[arm + 1] - 0.86) - c[arm + 1]) * idle;
                c[arm + 2] += (0.062 + 0.24 * (a[arm + 2] - 0.14) - c[arm + 2]) * idle;
                c[if arm == LX { EL } else { ER }] -= 0.29 * idle;
        }
    }
    c[HY] -= s.crouch * 0.30 + s.landing * 0.20;
    c[HPIT] += s.crouch * 0.20;
    c[CPIT] += s.crouch * 0.45 + s.landing * 0.30;
    if go == 0. {
        sink(s, c);
        return;
    }
    let run = ss(1.7, 4.9, v);
    let sprint = ss(4., 7., v);
    let dx = s.left / v;
    let dz = s.forward / v;
    let (a, b) = (sample(m, s.phase, run), sample(m, s.phase + 0.5, run));
    // Pair opposite half-strides so the character doesn't list to one side.
    let bob = (a[HY] + b[HY]) * 0.5;
    c[HY] += (bob * (0.78 + 0.14 * sprint) - 0.018) * go;
    c[HX] += (a[HX] - b[HX]) * 0.30 * go;
    c[HYAW] += ((a[HYAW] - b[HYAW]) * 0.39 * dz + dx * 0.15) * go;
    c[CYAW] += ((a[CYAW] - b[CYAW]) * 0.40 * dz - dx * 0.13) * go;
    c[HROL] += ((a[HROL] - b[HROL]) * 0.24 - s.turn * 0.043 * run) * go;
    c[CROL] += ((a[CROL] - b[CROL]) * 0.22 - s.turn * 0.053 * run) * go;
    let lean = (0.055 + 0.105 * run + 0.105 * sprint) * (-0.28_f64).max(dz) * go;
    c[HPIT] += lean * 0.39;
    c[CPIT] += lean * 0.61 + ((a[CPIT] + b[CPIT]) * 0.5 - 0.39 - 0.18 * run) * 0.29 * go;
    c[NYAW] += s.turn * 0.055 * go;
    c[NPIT] -= lean * 0.15;
    let stride = pace(v);
    let turn = dx.atan2(0.35_f64.max(dz.abs())) * 0.32;
    for i in 0..2 {
        let (q, r) = if i == 0 { (&a, &b) } else { (&b, &a) };
        let foot = if i == 0 { FLX } else { FRX };
        let pitch = if i == 0 { FLP } else { FRP };
        let side = if i == 0 { 1. } else { -1. };
        let along = ((q[FLZ] + r[FRZ]) * 0.5 - 0.055 * (1. - run) - 0.038 * run) * stride;
        // Limit reach in a strafe so the shins don't cross.
        let mut lateral = dx * along;
        if side * lateral < 0. {
            lateral = side * (-0.062_f64).max(side * lateral);
        }
        c[foot] += (lateral - side * 0.019 * run * dz * dz - c[foot] * 0.7) * go;
        c[foot + 1] += (0.0_f64.max((q[FLY] + r[FRY]) * 0.5) * (0.84 + 0.13 * sprint) - c[foot + 1]) * go;
        c[foot + 2] += (along * dz + side * 0.09 * dx.abs() - c[foot + 2] * 0.72) * go;
        c[foot + 3] += (turn * (dz * 4.).clamp(-1., 1.) - c[foot + 3] * 0.7) * go;
        c[pitch] += ((q[FLP] + r[FRP]) * 0.5 * (0.86 + 0.1 * sprint) * (-0.4_f64).max(dz) - c[pitch]) * go;
        // The source run reaches forward from a deeply bent torso. Recenter
        // the wrist arc around the upright shoulders and drive the elbows back.
        let arm = if i == 0 { LX } else { RX };
        let elbow = if i == 0 { EL } else { ER };
        let swing = (q[LZ] + r[RZ]) * 0.5 - (0.091 + 0.344 * run);
        let weight = free * go;
        let lift = (q[LY] + r[RY]) * 0.5 - (0.865 + 0.125 * run);
        c[arm] += (side * (0.25 - swing * 0.17) - c[arm]) * weight;
        c[arm + 1] += (0.865 + run * 0.142 + sprint * 0.035 + lift * (1. + 0.2 * run) - c[arm + 1]) * weight;
        c[arm + 2] += (0.065 + run * 0.112 + swing * (1.06 + 0.21 * sprint) * dz - c[arm + 2]) * weight;
        c[elbow] += (-0.24 + 0.13 * run - c[elbow]) * weight;
        c[arm + 1] += bob * 0.24 * s.ready * go;
        c[arm + 2] += swing * dz * 0.12 * s.ready * go;
    }
    c[BY] += (-0.25 + 0.28 * run + 0.16 * (2. * PI * s.phase).cos() - c[BY]) * free * go;
    c[BX] += (-0.15 - c[BX]) * free * go;
    for h in [HR, HL] {
            for i in 0..LOOSE.len() {
                c[h + i] += (LOOSE[i] - c[h + i]) * run * free * go;
            }
    }
    sink(s, c);
}
