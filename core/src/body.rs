//! How bodies and rays meet the world: what is solid, walking, falling, swimming, limp bodies and what a ray hits.
//! engine/phys/Mover.java, engine/anim/Ragdoll.java and hp/Space.java do the same: change both.
use crate::blocks::*;
use crate::exact::hypot;
use crate::rules::Rules;
use crate::stream::{Cells, Held, Plot, Shared};
use std::cell::RefCell;
use std::sync::Arc;

pub type Box6 = [f32; 6];
type V3 = [f64; 3];
fn floor(x: f64) -> i32 {
    x.floor() as i32
}
/// A box in the world. Java adds a whole number and a float as floats.
fn place(b: &Box6, x: i32, y: i32, z: i32) -> [f64; 6] {
    let at = [x as f32, y as f32, z as f32];
    std::array::from_fn(|i| (at[i % 3] + b[i]) as f64)
}

/// A chunk that is being looked into. The cells go first, they belong to the chunk.
struct Seen {
    at: (i32, i32),
    c: Option<Held<'static>>,
    p: Option<Arc<Plot>>,
}
/// The world as one thread looks at it for a moment. Nobody changes the chunks it has looked into until it goes or rests.
pub struct Land<'a> {
    s: &'a Shared,
    pub rules: Arc<Rules>,
    pub cubic: bool,
    seen: RefCell<[Option<Seen>; 4]>,
}
impl<'a> Land<'a> {
    /// None as long as nobody said what blocks look like.
    pub fn new(s: &'a Shared) -> Option<Land<'a>> {
        let (rules, cubic) = s.shown()?;
        Some(Land { s, rules, cubic, seen: RefCell::default() })
    }
    fn plot<R>(&self, x: i32, z: i32, f: impl FnOnce(Option<(&Plot, &Cells)>) -> R) -> R {
        let k = (x >> 5, z >> 5);
        let e = &mut self.seen.borrow_mut()[(k.0 & 1 | (k.1 & 1) << 1) as usize];
        if e.as_ref().is_none_or(|e| e.at != k) {
            *e = None;
            let p = self.s.plot(k);
            // SAFETY: the chunk is kept beside its cells, which are dropped first.
            let c = p.as_ref().map(|p| unsafe { std::mem::transmute::<Held<'_>, Held<'static>>(p.hold()) });
            *e = Some(Seen { at: k, c, p });
        }
        f(e.as_ref().and_then(|e| Some((e.p.as_deref()?, &**e.c.as_ref()?))))
    }
    /// Lets others change what this has looked into.
    pub fn rest(&self) {
        self.seen.borrow_mut().iter_mut().for_each(|e| *e = None);
    }
    pub fn ready(&self, x: f64, z: f64) -> bool {
        self.plot(floor(x), floor(z), |p| p.is_some())
    }
    fn at(x: i32, y: i32, z: i32) -> usize {
        y as usize + H * ((x & 31) + 32 * (z & 31)) as usize
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> u16 {
        if y < 0 {
            return BEDROCK;
        }
        if y >= H as i32 {
            return AIR;
        }
        self.plot(x, z, |p| p.map_or(BEDROCK | PLACED, |(_, c)| c.t[Self::at(x, y, z)]))
    }
    pub fn id(&self, x: i32, y: i32, z: i32) -> u16 {
        self.get(x, y, z) & 255
    }
    /// Kind of a block, before anybody placed it.
    fn sort(&self, id: u16) -> u8 {
        self.rules.kind[(id & 255) as usize]
    }
    fn smooth(&self, v: u16) -> bool {
        self.rules.kind[v as usize] == K_SMOOTH
    }
    pub fn boxes(&self, v: u16) -> &[Box6] {
        &self.rules.bumps[self.rules.bump[v as usize] as usize]
    }
    fn level(&self, x: i32, z: i32) -> f32 {
        self.plot(x, z, |p| p.map_or(0., |(p, c)| p.surface(c, x, z)))
    }
    fn den(&self, x: i32, y: i32, z: i32) -> f32 {
        if y < 0 {
            return 127.;
        }
        if y >= H as i32 {
            return -127.;
        }
        let q = self.plot(x, z, |p| p.map(|(_, c)| (c.t[Self::at(x, y, z)], c.d[Self::at(x, y, z)])));
        let Some((v, d)) = q else { return -1. };
        if self.smooth(v) { d.max(1) as f32 } else { d.clamp(-127, -1) as f32 }
    }
    pub fn density(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.cubic {
            return -1.;
        }
        let (x, y, z) = (x - 0.5, y - 0.5, z - 0.5);
        let (ix, iy, iz) = (floor(x), floor(y), floor(z));
        let (fx, fy, fz) = (x - ix as f64, y - iy as f64, z - iz as f64);
        let mut r = 0.;
        for k in 0..8 {
            let side = |bit: i32, f: f64| if k & bit != 0 { f } else { 1. - f };
            let w = side(1, fx) * side(2, fy) * side(4, fz);
            if w > 0. {
                r += w * self.den(ix + (k & 1), iy + (k >> 1 & 1), iz + (k >> 2)) as f64;
            }
        }
        r
    }
    pub fn normal(&self, x: f64, y: f64, z: f64) -> V3 {
        if self.cubic {
            return [0., 1., 0.];
        }
        let e = 0.35;
        let a = self.density(x - e, y, z) - self.density(x + e, y, z);
        let b = self.density(x, y - e, z) - self.density(x, y + e, z);
        let c = self.density(x, y, z - e) - self.density(x, y, z + e);
        let l = (a * a + b * b + c * c).sqrt();
        if l < 1e-6 { [0., 1., 0.] } else { [a / l, b / l, c / l] }
    }
    pub fn solid(&self, x: f64, y: f64, z: f64) -> bool {
        let (ix, iy, iz) = (floor(x), floor(y), floor(z));
        let p = [x - ix as f64, y - iy as f64, z - iz as f64];
        self.boxes(self.get(ix, iy, iz)).iter().any(|b| (0..3).all(|i| p[i] >= b[i] as f64 && p[i] <= b[i + 3] as f64)) || self.density(x, y, z) > 0.
    }
    /// 0 none, 1 water, 2 lava, 3 climbable
    pub fn medium(&self, x: f64, y: f64, z: f64) -> i32 {
        let (ix, iy, iz) = (floor(x), floor(y), floor(z));
        match self.id(ix, iy, iz) {
            WATER => {
                if self.id(ix, iy + 1, iz) != WATER {
                    let s = self.level(ix, iz);
                    let dry = if s > 0. && (s as f64).ceil() as i32 - 1 == iy { y > s as f64 } else { y - y.floor() > 0.88 };
                    if dry {
                        return 0;
                    }
                }
                1
            }
            LAVA => 2,
            LADDER => 3,
            _ => 0,
        }
    }
    fn current(&self, x: f64, y: f64, z: f64) -> V3 {
        let (x, z) = (floor(x), floor(z));
        self.plot(x, z, |p| {
            let i = ((x & 31) + (z & 31) * 32) as usize;
            let Some((p, _)) = p.filter(|p| p.0.level[i] > 0) else { return [0.; 3] };
            let mut o = [p.flow[0][i] as f64 / 32., p.flow[1][i] as f64 / 32., 0.];
            for f in &p.falls {
                let f = f.map(f64::from);
                let (qx, qz) = (x as f64 + 0.5 - f[0], z as f64 + 0.5 - f[1]);
                let (a, s) = (qx * f[2] + qz * f[3], qz * f[2] - qx * f[3]);
                if a > -0.4 && a < 1.9 && s.abs() < f[4] && y > f[6] + 0.2 && y < f[5] {
                    o[2] = 1.;
                }
            }
            o
        })
    }
    /// Natural ground, made of blocks, and nothing else.
    fn terraced(&self, a: V3, b: V3) -> bool {
        if !self.cubic {
            return false;
        }
        let (a, b) = (a.map(floor), b.map(floor));
        for z in a[2]..=b[2] {
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    let v = self.get(x, y, z);
                    if !self.smooth(v) && !self.boxes(v).is_empty() {
                        return false;
                    }
                }
            }
        }
        true
    }
    /// Solid boxes that touch a range, at most 1600.
    fn near(&self, a: V3, b: V3, o: &mut Vec<[f64; 6]>) {
        o.clear();
        let (a, b) = (a.map(floor), b.map(floor));
        for z in a[2]..=b[2] {
            for x in a[0]..=b[0] {
                for y in a[1] - 1..=b[1] {
                    for q in self.boxes(self.get(x, y, z)) {
                        if o.len() == 1600 {
                            return;
                        }
                        o.push(place(q, x, y, z));
                    }
                }
            }
        }
    }
    /// How deep a ball lies inside something solid, and the way out.
    pub fn push(&self, x: f64, y: f64, z: f64, r: f64) -> (f64, V3) {
        let (mut best, mut n) = (0., [0.; 3]);
        let d = if self.cubic { -99. } else { self.density(x, y, z) };
        if d > -40. {
            let g = self.normal(x, y, z);
            let along = |t: f64| self.density(x + g[0] * t, y + g[1] * t, z + g[2] * t);
            let back = |t: f64| self.density(x - g[0] * t, y - g[1] * t, z - g[2] * t);
            if d > 0. {
                let mut t = 0.;
                while t < 0.8 && along(t) > 0. {
                    t += 0.08;
                }
                best = t + r;
            } else if back(r) > 0. {
                let (mut lo, mut hi) = (0., r);
                for _ in 0..4 {
                    let m = (lo + hi) / 2.;
                    if back(m) > 0. { hi = m } else { lo = m }
                }
                best = r - hi;
            }
            if best > 0. {
                n = g;
            }
        }
        for bz in floor(z - r)..=floor(z + r) {
            for bx in floor(x - r)..=floor(x + r) {
                for by in floor(y - r)..=floor(y + r) {
                    for b in self.boxes(self.get(bx, by, bz)) {
                        let q = place(b, bx, by, bz);
                        let c = [q[0].max(x.min(q[3])), q[1].max(y.min(q[4])), q[2].max(z.min(q[5]))];
                        let (dx, dy, dz) = (x - c[0], y - c[1], z - c[2]);
                        let far = dx * dx + dy * dy + dz * dz;
                        if far > r * r {
                            continue;
                        }
                        if far > 1e-9 {
                            let l = far.sqrt();
                            if r - l > best {
                                best = r - l;
                                n = [dx / l, dy / l, dz / l];
                            }
                            continue;
                        }
                        let e = [x - q[0], q[3] - x, y - q[1], q[4] - y, z - q[2], q[5] - z];
                        let mut k = 3;
                        for i in 0..6 {
                            if e[i] < e[k] - if k == 3 { 0.15 } else { 0. } && !self.shut(bx, by, bz, i) {
                                k = i;
                            }
                        }
                        if e[k] + r > best {
                            best = e[k] + r;
                            n = [0.; 3];
                            n[k / 2] = if k & 1 == 0 { -1. } else { 1. };
                        }
                    }
                }
            }
        }
        (best, n)
    }
    /// Is the block next to this one whole and opaque?
    fn shut(&self, x: i32, y: i32, z: i32, side: usize) -> bool {
        let mut p = [x, y, z];
        p[side / 2] += if side & 1 == 0 { -1 } else { 1 };
        self.rules.full[self.get(p[0], p[1], p[2]) as usize] != 0
    }

    /// What a ray meets first.
    pub fn ray(&self, o: V3, d: V3, max: f64, plants: bool) -> Option<Hit> {
        const FULL: [Box6; 1] = [[0., 0., 0., 1., 1., 1.]];
        const FIX: [Box6; 1] = [[0.3, 0., 0.3, 0.7, 0.8, 0.7]];
        const PLANT: [Box6; 1] = [[0.2, 0., 0.2, 0.8, 0.8, 0.8]];
        let mut hit: Option<Hit> = None;
        let mut c = o.map(floor);
        let step = d.map(|d| if d > 0. { 1 } else { -1 });
        let inv = d.map(|d| (1. / d).abs());
        let mut next: V3 = std::array::from_fn(|i| (if d[i] > 0. { (c[i] + 1) as f64 - o[i] } else { o[i] - c[i] as f64 }) * inv[i]);
        let mut t = 0.;
        while t < max {
            let v = self.get(c[0], c[1], c[2]);
            let id = v & 255;
            if id != 0 && c[1] < H as i32 && c[1] >= 0 {
                let kind = self.sort(id);
                let own;
                let mut bs = self.boxes(v);
                if bs.is_empty() && plants && (kind == K_PLANT || id == TORCH || id == LANTERN || id == LADDER || self.rules.prop[id as usize]) {
                    bs = if kind == K_PLANT {
                        if id == TALLGRASS || id == BERRY || (176..=180).contains(&id) {
                            &PLANT
                        } else {
                            let at = |k| (0.5 + (self.s.hash(c[0], c[2], k) - 0.5) * 0.4) as f32;
                            let (a, b, r) = (at(77), at(78), 0.24f32);
                            own = [[a - r, 0., b - r, a + r, 0.8, b + r]];
                            &own
                        }
                    } else if id == LADDER {
                        &FULL
                    } else {
                        &FIX
                    };
                }
                if kind == K_LEAF && plants {
                    bs = &FULL;
                }
                for b in bs {
                    let (mut a, mut e, mut axis, mut sign, mut ok) = (0., max, 1, 1, true);
                    for i in 0..3 {
                        let at = o[i] - c[i] as f64;
                        let (lo, hi) = (b[i] as f64, b[i + 3] as f64);
                        if d[i].abs() < 1e-9 {
                            ok = !(at < lo || at > hi);
                        } else {
                            let (mut p, mut q, mut s) = ((lo - at) / d[i], (hi - at) / d[i], -1);
                            if p > q {
                                (p, q, s) = (q, p, 1);
                            }
                            if p > a {
                                (a, axis, sign) = (p, i, s);
                            }
                            if q < e {
                                e = q;
                            }
                            ok = !(a > e);
                        }
                        if !ok {
                            break;
                        }
                    }
                    if ok && a <= max && hit.as_ref().is_none_or(|h| a < h.t) {
                        let mut face = [0; 3];
                        face[axis] = sign;
                        hit = Some(Hit { at: c, v, face, t: a, smooth: false, n: face.map(f64::from) });
                    }
                }
                if hit.is_some() {
                    break;
                }
            }
            let i = if next[0] < next[1] && next[0] < next[2] { 0 } else if next[1] < next[2] { 1 } else { 2 };
            t = next[i];
            next[i] += inv[i];
            c[i] += step[i];
        }
        if self.cubic {
            return hit;
        }
        // smooth ground in front of it
        let lim = hit.as_ref().map_or(max, |h| h.t);
        let on = |t: f64| self.density(o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t) > 0.;
        let (mut st, mut p, mut q) = (if max > 20. { 0.35 } else { 0.12 }, 0., 0.);
        while q < lim {
            if on(q) {
                let (mut a, mut b) = (p, q);
                for _ in 0..7 {
                    let m = (a + b) / 2.;
                    if on(m) { b = m } else { a = m }
                }
                let at: V3 = std::array::from_fn(|i| o[i] + d[i] * b);
                let n = self.normal(at[0], at[1], at[2]);
                let (at, v) = self.find(at, n);
                let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
                let sign = |i: usize| if n[i] > 0. { 1 } else { -1 };
                let mut face = [0; 3];
                let i = if ay >= ax * 0.8 && ay >= az * 0.8 { 1 } else if ax > az { 0 } else { 2 };
                face[i] = sign(i);
                return Some(Hit { at, v, face, t: b, smooth: true, n });
            }
            p = q;
            if q > 12. {
                st = 0.5;
            }
            q += st;
        }
        hit
    }
    /// The cell of smooth ground that a point on its surface belongs to.
    fn find(&self, h: V3, n: V3) -> ([i32; 3], u16) {
        let (mut best, mut at, mut found) = (9., [0; 3], 0);
        for c in -1..=1 {
            for b in -1..=1 {
                for a in -1..=1 {
                    let p = [floor(h[0]) + a, floor(h[1]) + b, floor(h[2]) + c];
                    let v = self.get(p[0], p[1], p[2]);
                    if !self.smooth(v) {
                        continue;
                    }
                    let q: V3 = std::array::from_fn(|i| p[i] as f64 + 0.5 - h[i] + n[i] * 0.35);
                    let d = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
                    if d < best {
                        (best, at, found) = (d, p, v);
                    }
                }
            }
        }
        (at, found)
    }
}
pub struct Hit {
    pub at: [i32; 3],
    pub v: u16,
    pub face: [i32; 3],
    pub t: f64,
    pub smooth: bool,
    pub n: V3,
}

/// An upright box that walks. Its place is at the feet. The first part of a creature, see creature.rs.
#[repr(C)]
pub struct Mover {
    pub p: V3,
    pub v: V3,
    pub w: f64,
    pub h: f64,
    step: f64,
    tall: f64,
    drift: f64,
    pub wet: f64,
    marks: i64,
    wall_at: [f64; 2],
    pub fell: f64,
    slope: f64,
    under: V3,
}
const GROUND: i32 = 1;
const WALL: i32 = 2;
const IN_WATER: i32 = 4;
const IN_LAVA: i32 = 8;
const ON_LADDER: i32 = 16;
const HEAD: i32 = 32;

struct Walk<'a, 'b> {
    land: &'a Land<'b>,
    m: &'a mut Mover,
    b: Vec<[f64; 6]>,
    marks: i32,
}
thread_local!(static BOXES: RefCell<Vec<[f64; 6]>> = const { RefCell::new(Vec::new()) });

impl Mover {
    pub fn ground(&self) -> bool {
        self.marks & GROUND as i64 != 0
    }
    pub fn wall(&self) -> bool {
        self.marks & WALL as i64 != 0
    }
    pub fn lava(&self) -> bool {
        self.marks & IN_LAVA as i64 != 0
    }
    /// Leaves the ground.
    pub fn lift(&mut self) {
        self.marks &= !(GROUND as i64);
    }
    pub fn go(&mut self, land: &Land, dt: f64, gravity: f64, terminal: f64) {
        if !land.ready(self.p[0], self.p[2]) {
            return;
        }
        let marks = self.marks as i32;
        let mut w = Walk { land, m: self, b: BOXES.take(), marks };
        w.go(dt, gravity, terminal);
        w.m.marks = w.marks as i64;
        BOXES.set(w.b);
    }
}
fn signum(x: f64) -> f64 {
    if x == 0. { x } else { x.signum() }
}
impl Walk<'_, '_> {
    fn is(&self, mark: i32) -> bool {
        self.marks & mark != 0
    }
    fn mark(&mut self, mark: i32, on: bool) {
        self.marks = if on { self.marks | mark } else { self.marks & !mark };
    }
    fn near(&mut self, e: V3) {
        let (m, w) = (&*self.m, self.m.w);
        let [x, y, z] = m.p;
        let lo = [x.min(x + e[0]) - w - 0.01, y - e[1].abs() - 0.01, z.min(z + e[2]) - w - 0.01];
        let hi = [x.max(x + e[0]) + w + 0.01, y + e[1].abs() + m.h + 0.01, z.max(z + e[2]) + w + 0.01];
        self.land.near(lo, hi, &mut self.b);
    }
    fn hits(&self, x: f64, y: f64, z: f64) -> bool {
        let (w, h) = (self.m.w, self.m.h);
        self.b.iter().any(|b| x + w > b[0] && x - w < b[3] && y + h > b[1] && y < b[4] && z + w > b[2] && z - w < b[5])
    }
    /// Highest top of a block under the body that is not above the feet, or -1e9.
    fn below(&self) -> f64 {
        let ([x, y, z], w) = (self.m.p, self.m.w);
        self.b.iter().filter(|b| x + w > b[0] && x - w < b[3] && z + w > b[2] && z - w < b[5] && b[4] <= y + 0.02).fold(-1e9, |t, b| t.max(b[4]))
    }
    fn round(&self) -> f64 {
        self.m.w.min(self.m.h * 0.5)
    }
    fn go(&mut self, dt: f64, gravity: f64, terminal: f64) {
        self.m.v[1] = (-terminal).max(self.m.v[1] - gravity * dt);
        let mut cu = [0.; 3];
        if self.m.wet > 0. || self.is(IN_WATER) {
            cu = self.land.current(self.m.p[0], self.m.p[1] + 0.3, self.m.p[2]);
            let q = (self.m.wet * 1.3).min(1.) * self.m.drift;
            cu[0] *= q;
            cu[1] *= q;
            self.m.v[1] -= cu[2] * dt * 5.;
            self.m.v[0] += cu[0];
            self.m.v[2] += cu[1];
        }
        let v = self.m.v;
        let long = v[0].abs().max(v[1].abs().max(v[2].abs())) * dt;
        let k = ((long / 0.22).ceil() as i32).max(1);
        let was = self.is(GROUND);
        self.marks &= !(GROUND | WALL | HEAD);
        let before = self.m.v[1];
        self.near([0.; 3]);
        let p = self.m.p;
        if self.hits(p[0], p[1], p[2]) {
            self.free();
        }
        for _ in 0..k {
            let v = self.m.v;
            self.one(v.map(|v| v * dt / k as f64), was);
        }
        if !self.is(WALL) {
            self.m.v[0] -= cu[0];
            self.m.v[2] -= cu[1];
        }
        if self.is(GROUND) {
            self.m.fell = before;
        }
        let ([x, y, z], h) = (self.m.p, self.m.h);
        let at = [y + 0.15, y + h * 0.55, y + h * 0.85].map(|y| self.land.medium(x, y, z));
        self.mark(IN_WATER, at[1] == 1);
        self.mark(IN_LAVA, at[0] == 2 || at[1] == 2);
        self.mark(ON_LADDER, at[0] == 3 || at[1] == 3);
        let part = |k: usize, much: f64| if at[k] == 1 { much } else { 0. };
        self.m.wet = part(0, 0.3) + part(1, 0.4) + part(2, 0.3);
    }
    /// Soil that was put where a body stands lifts it.
    fn free(&mut self) {
        let mut u = 0.1;
        while u < 3. {
            self.near([0., u, 0.]);
            let ([x, y, z], w, h) = (self.m.p, self.m.w, self.m.h);
            if !self.hits(x, y + u, z) {
                if self.land.terraced([x - w, y + 0.01, z - w], [x + w, y + h - 0.01, z + w]) {
                    self.m.p[1] += u;
                    self.m.v[1] = self.m.v[1].max(0.);
                }
                return;
            }
            u += 0.1;
        }
    }
    fn one(&mut self, d: V3, was: bool) {
        let [dx, dy, dz] = d;
        let (step, tall, w, h) = (self.m.step, self.m.tall, self.m.w, self.m.h);
        self.near([dx, dy.abs() + step.max(tall) + 0.03, dz]);
        let [sx, _, sz] = self.m.p;
        // blocks: vertical first, then sideways with an automatic step up
        if dy != 0. {
            let [x, y, z] = self.m.p;
            let t = y + dy;
            if self.hits(x, t, z) {
                if dy < 0. {
                    let on = |b: &&[f64; 6]| x + w > b[0] && x - w < b[3] && z + w > b[2] && z - w < b[5] && b[4] <= y + 0.02 && b[4] > t;
                    let top = self.b.iter().filter(on).fold(-1e9, |t: f64, b| t.max(b[4]));
                    if top > -1e8 {
                        self.m.p[1] = top + 1e-4;
                    }
                    self.mark(GROUND, true);
                    self.m.under = [0., 1., 0.];
                } else {
                    self.mark(HEAD, true);
                }
                self.m.v[1] = 0.;
            } else {
                self.m.p[1] = t;
            }
        }
        let (mut bx, mut bz) = (false, false);
        if dx != 0. {
            let p = self.m.p;
            bx = self.hits(p[0] + dx, p[1], p[2]);
            if !bx {
                self.m.p[0] += dx;
            }
        }
        if dz != 0. {
            let p = self.m.p;
            bz = self.hits(p[0], p[1], p[2] + dz);
            if !bz {
                self.m.p[2] += dz;
            }
        }
        if bx || bz {
            let mut up = false;
            if (was || self.is(GROUND)) && self.m.v[1] <= 0.5 {
                let mut u = 0.13;
                while u <= (tall + 0.11).max(step) && !up {
                    let [x, y, z] = self.m.p;
                    if u > step {
                        u = u.max(tall);
                        if tall <= step || !self.land.terraced([sx + dx - w, y + 0.02, sz + dz - w], [sx + dx + w, y + tall - 0.05, sz + dz + w]) {
                            break;
                        }
                    }
                    if !self.hits(x, y + u, z) && !self.hits(sx + dx, y + u, sz + dz) {
                        let (mut lo, mut hi) = (y, y + u);
                        for _ in 0..6 {
                            let m = (lo + hi) / 2.;
                            if self.hits(sx + dx, m, sz + dz) { lo = m } else { hi = m }
                        }
                        self.m.p = [sx + dx, hi + 1e-4, sz + dz];
                        up = true;
                        self.mark(GROUND, true);
                    }
                    u += 0.125;
                }
            }
            if !up {
                self.mark(WALL, true);
                self.m.wall_at = [if bx { signum(dx) } else { 0. }, if bz { signum(dz) } else { 0. }];
                if bx {
                    self.m.v[0] *= 0.2;
                }
                if bz {
                    self.m.v[2] *= 0.2;
                }
            }
        }
        // smooth ground: push three balls out of it
        for _ in 0..3 {
            let mut any = false;
            for q in 0..3 {
                let r = self.round();
                let [x, y, z] = self.m.p;
                let cy = if q == 0 { y + r } else if q == 1 { y + h * 0.5 } else { y + h - r };
                let Some([gx, ny, gz, p]) = self.depth(x, cy, z, r) else { continue };
                any = true;
                if q == 0 && ny > 0.52 {
                    let lift = (p / ny.max(0.52)).min(0.5);
                    if !self.hits(x, y + lift, z) {
                        self.m.p[1] += lift;
                    }
                    self.mark(GROUND, true);
                    self.m.slope = ny;
                    self.m.under = [gx, ny, gz];
                    if self.m.v[1] < 0. {
                        self.m.v[1] = 0.;
                    }
                    continue;
                }
                let l = hypot(gx, gz);
                if ny < -0.4 {
                    self.mark(HEAD, true);
                    if self.m.v[1] > 0. {
                        self.m.v[1] = 0.;
                    }
                    self.m.p[1] -= p.min(0.1);
                }
                if l > 0.05 {
                    let (px, pz) = (gx * p.min(0.2), gz * p.min(0.2));
                    if !self.hits(x + px, self.m.p[1], z + pz) {
                        self.m.p[0] += px;
                        self.m.p[2] += pz;
                    }
                    self.mark(WALL, true);
                    self.m.wall_at = [-gx / l, -gz / l];
                    let v = &mut self.m.v;
                    let into = v[0] * gx + v[2] * gz;
                    if into < 0. {
                        v[0] -= gx * into / (l * l) * 0.9;
                        v[2] -= gz * into / (l * l) * 0.9;
                    }
                    if q == 0 && ny > 0. && ny <= 0.52 && v[1] < 0. {
                        v[1] *= 0.92;
                    }
                }
            }
            if !any {
                break;
            }
        }
        // stay glued to the ground when walking downhill
        if was && !self.is(GROUND) && self.m.v[1] <= 0. && self.m.v[1] > -4. {
            let top = self.below();
            let [x, y, z] = self.m.p;
            if y - top < tall + 0.03 && self.land.terraced([x - w, top - 0.1, z - w], [x + w, y - 0.01, z + w]) {
                self.m.p[1] = top + 1e-4;
                self.mark(GROUND, true);
                self.m.v[1] = 0.;
                return;
            }
            let mut u = 0.04;
            while u <= 0.42 {
                if self.hits(x, y - u, z) {
                    break;
                }
                let r = self.round();
                if let Some(g) = self.depth(x, y - u + r, z, r).filter(|g| g[1] > 0.52) {
                    self.m.p[1] -= (u - g[3]).max(0.);
                    self.mark(GROUND, true);
                    self.m.v[1] = 0.;
                    break;
                }
                u += 0.06;
            }
        }
    }
    /// How far a ball reaches into the smooth ground: the way out and the depth.
    fn depth(&self, x: f64, y: f64, z: f64, r: f64) -> Option<[f64; 4]> {
        let s = self.land;
        if s.cubic {
            return None;
        }
        let d0 = s.density(x, y, z);
        let n = s.normal(x, y, z);
        let inside = |t: f64| s.density(x - n[0] * t, y - n[1] * t, z - n[2] * t) > 0.;
        let deep = if d0 > 0. {
            let mut t = 0.;
            while t < 1.6 && s.density(x + n[0] * t, y + n[1] * t, z + n[2] * t) > 0. {
                t += 0.1;
            }
            t + r * 0.9
        } else {
            if !inside(r) {
                return None;
            }
            let (mut lo, mut hi) = (0., r);
            for _ in 0..6 {
                let m = (lo + hi) / 2.;
                if inside(m) { hi = m } else { lo = m }
            }
            if r - hi < 0.002 {
                return None;
            }
            r - hi
        };
        Some([n[0], n[1], n[2], deep])
    }
}

/// The joints of a limp body, held together by rods: x y z, where they were, radius. A rod: from, to, length, 1 when it may be longer.
/// Gives the fastest movement of a joint in one step and the hardest knock.
pub fn limp(land: &Land, p: &mut [[f64; 7]], rods: &[[f64; 4]], steps: i32) -> [f64; 2] {
    const DT: f64 = 1. / 120.;
    const G: f64 = 17.;
    let (mut fastest, mut impact) = (0f64, 0f64);
    for _ in 0..steps {
        for q in p.iter_mut() {
            let wet = land.medium(q[0], q[1], q[2]) == 1;
            let drag = if wet { 0.955 } else { 0.9985 };
            let mut v = [(q[0] - q[3]) * drag, (q[1] - q[4]) * drag, (q[2] - q[5]) * drag];
            let (l, lim) = ((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(), 26. * DT);
            if l > lim {
                v = v.map(|v| v * (lim / l));
            }
            (q[3], q[4], q[5]) = (q[0], q[1], q[2]);
            q[0] += v[0];
            q[1] += v[1] - (if wet { -G * 0.12 } else { G }) * DT * DT;
            q[2] += v[2];
            fastest = fastest.max(l);
        }
        for it in 0..10 {
            for r in rods {
                let (a, b) = (r[0] as usize, r[1] as usize);
                let (dx, dy, dz) = (p[b][0] - p[a][0], p[b][1] - p[a][1], p[b][2] - p[a][2]);
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                if d < 1e-7 || r[3] == 1. && d >= r[2] {
                    continue;
                }
                let k = (d - r[2]) / d * 0.5;
                for (i, e) in [dx, dy, dz].into_iter().enumerate() {
                    p[a][i] += e * k;
                    p[b][i] -= e * k;
                }
            }
            if it % 3 != 2 && it != 9 {
                continue;
            }
            for q in p.iter_mut() {
                let (deep, n) = land.push(q[0], q[1], q[2], q[6]);
                if deep <= 0. {
                    continue;
                }
                let deep = deep.min(0.25);
                for i in 0..3 {
                    q[i] += n[i] * deep;
                }
                let mut v = [q[0] - q[3], q[1] - q[4], q[2] - q[5]];
                let into = |v: &V3| v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
                let vn = into(&v);
                if vn < 0. {
                    impact = impact.max(-vn / DT);
                    for i in 0..3 {
                        v[i] -= vn * 1.18 * n[i];
                    }
                }
                let f = if it == 9 { 0.80 } else { 0.93 };
                let vn = into(&v);
                for i in 0..3 {
                    q[i + 3] = q[i] - (vn * n[i] + (v[i] - vn * n[i]) * f);
                }
            }
        }
    }
    [fastest, impact]
}
