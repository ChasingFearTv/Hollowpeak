//! What a thrown spell leaves in the air. Its path is remembered and drawn as ribbons and strands of its element that stay where they were made, then
//! curl, drift with the wind and thin out, also after the spell has struck. Nothing here hurts anybody.
#[allow(unused_imports)]
use crate::prelude::*;
use crate::hp::spell::Spell;
use crate::hp::vfx::{looped, Card, Stand, Vfx};
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, PartialEq)]
pub enum Element { Fire, Dart, Meteor, Frost, Storm, Shadow, Wind }

impl Element {
    /// What a flying spell trails behind it; `wind` is the blade thrown by a heavy blow.
    pub fn of(s: Spell, wind: bool) -> Option<Element> {
        if wind { return Some(Element::Wind); }
        match s {
            Spell::FIREBALL => Some(Element::Fire),
            Spell::FIREBOLT => Some(Element::Dart),
            Spell::ICE_LANCE => Some(Element::Frost),
            Spell::BOLT => Some(Element::Storm),
            Spell::SHADOW_BOLT => Some(Element::Shadow),
            _ => None,
        }
    }
}

/// One ribbon or a set of strands laid along the path.
#[derive(Clone, Copy)]
struct Layer {
    sheet: &'static str,
    rgb: i32,
    alpha: f64,
    glow: f64,
    /// Half width where it is born, and how much wider it gets each second.
    wide: f64,
    spread: f64,
    /// Seconds a piece of it lasts.
    life: f64,
    /// How far it winds round the path, turns in radians a metre, and how many strands.
    swirl: f64,
    turns: f64,
    strands: i32,
    /// Metres it keeps to the side of the path.
    side: f64,
    /// Climbing (or sinking) speed, how much the wind has it, how much it curls, how much it crackles.
    rise: f64,
    blow: f64,
    curl: f64,
    jitter: f64,
    /// Metres of path one picture covers.
    tile: f64,
}

const PLAIN: Layer = Layer { sheet: "trail_wisp", rgb: 0xffffff, alpha: 1., glow: 1., wide: 0.2, spread: 0., life: 0.4, swirl: 0., turns: 0.,
    strands: 1, side: 0., rise: 0., blow: 1., curl: 0.5, jitter: 0., tile: 3. };

// The layers of each element, the one underneath first. A sheet named "white" adds its light.
const FIRE: [Layer; 4] = [
    Layer { sheet: "trail_smoke", rgb: 0x52443e, alpha: 0.9, wide: 0.32, spread: 0.8, life: 1.25, rise: 0.95, blow: 1.3, curl: 0.9, tile: 3.4, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xff6a14, alpha: 0.95, glow: 1.7, wide: 0.4, spread: 0.35, life: 0.34, rise: 0.7, curl: 0.6, tile: 2.6, ..PLAIN },
    Layer { sheet: "trail_wisp white", rgb: 0xff9a30, glow: 1.7, wide: 0.13, spread: 0.2, life: 0.5, swirl: 0.34, turns: 2.1, strands: 2, rise: 0.5, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xffdc8a, glow: 2.4, wide: 0.22, life: 0.15, curl: 0.2, tile: 1.8, ..PLAIN },
];
const DART: [Layer; 3] = [
    Layer { sheet: "trail_smoke", rgb: 0x52443e, alpha: 0.7, wide: 0.13, spread: 0.5, life: 0.65, rise: 0.6, blow: 1.3, curl: 0.6, tile: 2.4, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xff7418, alpha: 0.95, glow: 1.8, wide: 0.19, spread: 0.18, life: 0.24, rise: 0.5, curl: 0.4, tile: 2., ..PLAIN },
    Layer { sheet: "trail_wisp white", rgb: 0xffc060, glow: 1.8, wide: 0.07, life: 0.3, swirl: 0.16, turns: 3.2, strands: 2, curl: 0.3, ..PLAIN },
];
const METEOR: [Layer; 3] = [
    Layer { sheet: "trail_smoke", rgb: 0x443632, alpha: 0.85, wide: 0.7, spread: 1.4, life: 1.1, rise: 0.8, blow: 1.5, curl: 1.4, tile: 6., ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xff5c10, glow: 1.8, wide: 0.9, spread: 0.5, life: 0.3, curl: 0.7, tile: 5., ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xffd880, glow: 2.4, wide: 0.45, life: 0.15, curl: 0.2, tile: 3.5, ..PLAIN },
];
const FROST: [Layer; 3] = [
    Layer { sheet: "trail_smoke", rgb: 0xbfe6ff, alpha: 0.55, wide: 0.22, spread: 0.7, life: 0.75, rise: -0.55, curl: 0.7, tile: 3.2, ..PLAIN },
    Layer { sheet: "trail_wisp", rgb: 0xe8faff, alpha: 0.95, glow: 1.5, wide: 0.12, spread: 0.18, life: 0.55, swirl: 0.3, turns: 2.4, strands: 3,
        rise: -0.25, curl: 0.35, tile: 2.6, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0x66d8ff, alpha: 0.75, glow: 1.9, wide: 0.15, life: 0.2, curl: 0.15, tile: 2., ..PLAIN },
];
const STORM: [Layer; 3] = [
    Layer { sheet: "trail_wisp white", rgb: 0x3c7cff, alpha: 0.75, glow: 1.6, wide: 0.28, spread: 0.3, life: 0.3, curl: 0.4, jitter: 0.07, tile: 2.2, ..PLAIN },
    Layer { sheet: "trail_wisp white", rgb: 0xb4f0ff, glow: 2.4, wide: 0.11, life: 0.3, swirl: 0.18, turns: 3.5, strands: 2, curl: 0.2, jitter: 0.3,
        tile: 1.6, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xe6fbff, glow: 2.4, wide: 0.1, life: 0.14, curl: 0., jitter: 0.1, tile: 1.4, ..PLAIN },
];
const SHADOW: [Layer; 3] = [
    Layer { sheet: "trail_smoke", rgb: 0x2a0846, alpha: 0.85, wide: 0.3, spread: 0.6, life: 0.8, rise: 0.25, curl: 1., tile: 3., ..PLAIN },
    Layer { sheet: "trail_wisp white", rgb: 0x9a3cff, glow: 1.8, wide: 0.12, spread: 0.14, life: 0.55, swirl: 0.36, turns: 1.8, strands: 3, curl: 0.5,
        tile: 2.6, ..PLAIN },
    Layer { sheet: "trail_flame white", rgb: 0xd060ff, alpha: 0.8, glow: 2., wide: 0.17, life: 0.18, curl: 0.2, tile: 2., ..PLAIN },
];
/// The blade is wide: a stream off each tip and one from its middle.
const WIND: [Layer; 4] = [
    Layer { sheet: "trail_smoke", rgb: 0xe4f2e8, alpha: 0.6, wide: 0.6, spread: 0.8, life: 0.55, curl: 1., blow: 1.4, tile: 3.5, ..PLAIN },
    Layer { sheet: "trail_wisp", rgb: 0xf4fffa, alpha: 1., glow: 1.6, wide: 0.38, spread: 0.3, life: 0.6, swirl: 0.2, turns: 1.6, strands: 2, side: -1.25, ..PLAIN },
    Layer { sheet: "trail_wisp", rgb: 0xf4fffa, alpha: 1., glow: 1.6, wide: 0.38, spread: 0.3, life: 0.6, swirl: 0.2, turns: 1.6, strands: 2, side: 1.25, ..PLAIN },
    Layer { sheet: "trail_wisp", rgb: 0xd4f8e6, alpha: 1., glow: 1.5, wide: 0.65, spread: 0.5, life: 0.42, curl: 0.4, tile: 3.5, ..PLAIN },
];

fn layers(e: Element) -> &'static [Layer] {
    match e {
        Element::Fire => &FIRE,
        Element::Dart => &DART,
        Element::Meteor => &METEOR,
        Element::Frost => &FROST,
        Element::Storm => &STORM,
        Element::Shadow => &SHADOW,
        Element::Wind => &WIND,
    }
}

/// Loose bits hung along the path, which are what one sees of it from behind: picture, metres apart, size, growth a second, life, colour.
fn bits(e: Element) -> Option<(&'static str, f64, f64, f64, f64, i32)> {
    match e {
        Element::Fire => Some(("fire_burst", 1.3, 0.55, 1.1, 0.42, 0xd0ffa050_u32 as i32)),
        Element::Dart => Some(("fire_burst", 1.6, 0.26, 0.5, 0.26, 0xc0ffa050_u32 as i32)),
        Element::Meteor => Some(("fire_burst", 2.2, 1.3, 2.4, 0.5, 0xc0ff8038_u32 as i32)),
        Element::Frost => Some(("ice_shatter", 1.4, 0.3, 0.25, 0.45, 0xd0dcf6ff_u32 as i32)),
        Element::Storm => Some(("lightning_orb", 1.8, 0.28, 0.5, 0.2, 0xd0ffffff_u32 as i32)),
        Element::Shadow => Some(("void_burst", 1.5, 0.4, 0.8, 0.5, 0xc0ffffff_u32 as i32)),
        Element::Wind => None,
    }
}

#[derive(Clone, Copy)]
struct Point {
    at: [f64; 3],
    age: f64,
    /// Metres flown when it was here.
    s: f64,
}

struct Wake {
    id: i32,
    element: Element,
    points: Vec<Point>,
}

#[derive(Default)]
pub struct Wakes {
    list: RefCell<Vec<Wake>>,
    last: Cell<i32>,
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: [f64; 3], k: f64) -> [f64; 3] { [a[0] * k, a[1] * k, a[2] * k] }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn long(a: [f64; 3]) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = long(a);
    if l < 1e-9 { [0., 0., 0.] } else { mul(a, 1. / l) }
}
/// A number from 0 to 1 that stays the same for the same two.
fn dice(a: i64, b: i64) -> f64 {
    let mut h = (a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA77)) as u64;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2545F4914F6CDD1D);
    (h >> 40) as f64 / (1u64 << 24) as f64
}

impl Wake {
    /// The longest any of it lasts.
    fn life(&self) -> f64 {
        let l = layers(self.element).iter().map(|l| l.life).fold(0., f64::max);
        bits(self.element).map_or(l, |b| l.max(b.4))
    }
    /// Where the path was after s metres, and how old that piece is.
    fn sample(&self, s: f64) -> ([f64; 3], f64) {
        let p = &self.points;
        let i = p.partition_point(|q| q.s < s).clamp(1, p.len() - 1);
        let (a, b) = (p[i - 1], p[i]);
        let k = ((s - a.s) / (b.s - a.s).max(1e-9)).clamp(0., 1.);
        (add(a.at, mul(sub(b.at, a.at), k)), a.age + (b.age - a.age) * k)
    }
    /// Where a piece of the path has drifted to.
    fn moved(&self, l: &Layer, at: [f64; 3], age: f64, s: f64, wind: [f64; 2], clock: f64) -> [f64; 3] {
        let seed = self.id as f64 * 2.39;
        let curl = l.curl * age * 0.55;
        let blown = l.blow * age * (0.5 + age * 1.5);
        let mut p = [at[0] + wind[0] * blown + curl * (s * 1.9 + seed + age * 5.).sin(), at[1] + l.rise * age + curl * (s * 1.3 + seed * 2. - age * 4.).sin(),
            at[2] + wind[1] * blown + curl * (s * 1.7 + seed * 3. + age * 4.).cos()];
        if l.jitter > 0. {
            // it crackles: new every twentieth of a second
            let (n, t) = ((s / 0.3).round() as i64 + self.id as i64 * 977, (clock * 20.) as i64);
            for i in 0..3 { p[i] += (dice(n + i as i64 * 5501, t) - 0.5) * 2. * l.jitter; }
        }
        p
    }
}

impl Wakes {
    pub fn clear(&self) { self.list.borrow_mut().clear(); }
    /// A number for a new thing that will leave a wake.
    pub fn number(&self) -> i32 {
        self.last.set(self.last.get().wrapping_add(1).max(1));
        self.last.get()
    }
    pub fn count(&self) -> i32 { self.list.borrow().len() as i32 }
    /// The thing with this number is here now.
    pub fn feed(&self, id: i32, element: Element, at: [f64; 3]) {
        let mut list = self.list.borrow_mut();
        let i = match list.iter().position(|w| w.id == id) {
            Some(i) => i,
            None => {
                if list.len() >= 24 { list.remove(0); }
                list.push(Wake { id, element, points: vec![Point { at, age: 0., s: 0. }] });
                list.len() - 1
            }
        };
        let p = &mut list[i].points;
        let n = p.len();
        // the last point moves with the head until it is far enough from the one before
        if n >= 2 && long(sub(at, p[n - 2].at)) < 0.35 {
            p[n - 1] = Point { at, age: 0., s: p[n - 2].s + long(sub(at, p[n - 2].at)) };
        } else {
            let last = p[n - 1];
            let gone = long(sub(at, last.at));
            if gone > 1e-4 && n < 200 { p.push(Point { at, age: 0., s: last.s + gone }); }
        }
    }
    pub fn update(&self, dt: f64) {
        self.list.borrow_mut().retain_mut(|w| {
            let life = w.life();
            for p in w.points.iter_mut() { p.age += dt; }
            // one point older than anything shown stays, so that the tail ends smoothly
            let gone = w.points.iter().take_while(|p| p.age > life).count();
            let drop = gone.saturating_sub(1);
            if drop > 0 { w.points.drain(..drop); }
            w.points.last().map_or(false, |p| p.age <= life)
        });
    }
    pub fn draw(&self, g: &Ref<Game>) {
        let list = self.list.borrow();
        if list.is_empty() { return; }
        let cam = g.cam.clone();
        let eye = [cam.x.get(), cam.y.get(), cam.z.get()];
        let wind = [g.fx.wind_x.get(), g.fx.wind_z.get()];
        let clock = g.clock.get();
        for w in list.iter() {
            if w.points.len() < 2 { continue; }
            for (n, l) in layers(w.element).iter().enumerate() { Wakes::ribbon(g, w, l, n, eye, wind, clock); }
            Wakes::hang(g, w, eye, wind, clock);
            if w.element == Element::Storm { Wakes::forks(g, w, eye, wind, clock); }
        }
    }
    /// One layer: short pieces (shorter where it winds) from the head back to where it has faded away.
    fn ribbon(g: &Ref<Game>, w: &Wake, l: &Layer, n: usize, eye: [f64; 3], wind: [f64; 2], clock: f64) {
        let head = w.points[w.points.len() - 1].s;
        let tail = w.points[0].s;
        if head - tail < 0.05 { return; }
        let step = if l.swirl > 0. { 0.15 } else { 0.25 };
        // the marks are fixed on the path, so that nothing crawls along it
        let mut marks: Vec<f64> = vec![head];
        let mut k = (head / step).ceil() as i64 - 1;
        let mut whole = true;
        while k as f64 * step > tail {
            let s = k as f64 * step;
            k -= 1;
            if head - s > 0.02 { marks.push(s); }
            if w.sample(s).1 > l.life || marks.len() >= 180 {
                whole = false;
                break;
            }
        }
        if whole { marks.push(tail); }
        if marks.len() < 2 { return; }
        let name = Str::lit(l.sheet);
        let phase = looped(l.sheet, clock, n as f64 * 0.31 + w.id as f64 * 0.17);
        for strand in 0..l.strands {
            let lap = strand as f64 * std::f64::consts::TAU / l.strands as f64 + n as f64;
            // the line of this strand, and how strong and how wide it is at every mark
            let line: Vec<([f64; 3], f64, f64, f64)> = marks.iter().map(|&s| {
                let (at, age) = w.sample(s);
                let mut p = w.moved(l, at, age, s, wind, clock);
                if l.swirl > 0. || l.side != 0. {
                    let ahead = w.sample((s + 0.2).min(head)).0;
                    let behind = w.sample((s - 0.2).max(tail)).0;
                    let t = unit(sub(ahead, behind));
                    let mut a = unit(cross(t, [0., 1., 0.]));
                    if long(a) < 0.5 { a = [1., 0., 0.]; }
                    let b = cross(a, t);
                    // the strands leave the spell close together and open out as they age
                    let r = l.swirl * (head - s).min(0.9) / 0.9 * (0.6 + age * 2.2);
                    let th = s * l.turns + lap - age * 7.;
                    p = add(p, add(mul(a, th.cos() * r + l.side * (1. + age)), mul(b, th.sin() * r)));
                }
                let old = (age / l.life).clamp(0., 1.);
                // it thins out with age, starts softly where it was cast and does not blind the one who cast it
                let near = ((long(sub(p, eye)) - 0.9) / 2.2).clamp(0., 1.);
                let start = (s / 0.8).clamp(0., 1.);
                let a = (1. - old * old) * (1. - old * 0.35) * near * start * l.alpha;
                (p, a, l.wide * (0.55 + 0.45 * ((head - s) / 0.5).min(1.)) + l.spread * age, s)
            }).collect();
            // both edges of the ribbon, turned towards the eye
            let edges: Vec<([[f64; 3]; 2], f64, f64)> = (0..line.len()).map(|i| {
                let (p, a, wide, s) = line[i];
                let t = sub(line[i.saturating_sub(1)].0, line[(i + 1).min(line.len() - 1)].0);
                let v = sub(p, eye);
                let side = cross(t, v);
                let sine = long(side) / (long(t) * long(v)).max(1e-9);
                let side = mul(unit(side), wide);
                // seen along its length a ribbon is only a line: let it go rather than flicker
                ([sub(p, side), add(p, side)], a * (0.25 + (sine * 3.).min(0.75)), s / l.tile)
            }).collect();
            let col = |a: f64| ((a.clamp(0., 1.) * 255.) as i32) << 24 | l.rgb;
            for i in 1..edges.len() {
                // from the older piece to the newer one
                let (q0, a0, u0) = edges[i];
                let (q1, a1, u1) = edges[i - 1];
                if a0 <= 0.004 && a1 <= 0.004 { continue; }
                let base = u0.floor();
                if u1 - base <= 1. {
                    g.fx.band(&name, q0, q1, col(a0), col(a1), l.glow, u0 - base, u1 - base, phase);
                } else {
                    // the picture starts over in the middle of this piece
                    let k = (base + 1. - u0) / (u1 - u0);
                    let q = [0, 1].map(|e| add(q0[e], mul(sub(q1[e], q0[e]), k)));
                    let a = a0 + (a1 - a0) * k;
                    g.fx.band(&name, q0, q, col(a0), col(a), l.glow, u0 - base, 1., phase);
                    g.fx.band(&name, q, q1, col(a), col(a1), l.glow, 0., u1 - base - 1., phase);
                }
            }
        }
    }
    /// Little bolts that leap about the path and are somewhere else the next moment.
    fn forks(g: &Ref<Game>, w: &Wake, eye: [f64; 3], wind: [f64; 2], clock: f64) {
        let head = w.points[w.points.len() - 1].s;
        let tail = w.points[0].s;
        let beat = (clock * 14.) as i64;
        let mut k = (head / 0.9).floor() as i64;
        while k >= 1 && k as f64 * 0.9 > tail {
            let s = k as f64 * 0.9;
            let seed = w.id as i64 * 631 + k * 17 + beat * 7919;
            k -= 1;
            let (at, age) = w.sample(s);
            if age >= 0.3 { break; }
            if dice(seed, 1) < 0.45 { continue; }
            let a = w.moved(&STORM[0], at, age, s, wind, clock);
            let mut b = w.moved(&STORM[0], w.sample((s - 0.9).max(tail)).0, age, s - 0.9, wind, clock);
            for i in 0..3 { b[i] += (dice(seed, 2 + i as i64) - 0.5) * 0.9; }
            if long(sub(a, eye)) < 2. { continue; }
            let faded = (255. * (1. - age / 0.3)) as i32;
            let c = Card::new("lightning_arc", Stand::Beam, a).to(b).size(0.4, 0.4).color(faded << 24 | 0xffffff).turn(dice(seed, 5), 0.).fade(0., 1.).glow(2.);
            Vfx::show(g, &c);
        }
    }
    /// The loose bits: flames, splinters of ice, little balls of lightning, knots of darkness.
    fn hang(g: &Ref<Game>, w: &Wake, eye: [f64; 3], wind: [f64; 2], clock: f64) {
        let Some((name, apart, size, grow, life, col)) = bits(w.element) else { return };
        let head = w.points[w.points.len() - 1].s;
        let tail = w.points[0].s;
        let l = &layers(w.element)[0];
        let mut k = (head / apart).floor() as i64;
        while k >= 1 && k as f64 * apart > tail {
            let s = k as f64 * apart;
            let seed = w.id as i64 * 131 + k;
            k -= 1;
            let (at, age) = w.sample(s);
            if age >= life { break; }
            let mut p = w.moved(l, at, age * (0.6 + dice(seed, 1)), s, wind, clock);
            for i in 0..3 { p[i] += (dice(seed, 2 + i as i64) - 0.5) * size * 0.7; }
            let near = ((long(sub(p, eye)) - 1.2) / 2.5).clamp(0., 1.);
            let old = age / life;
            let h = size * (0.7 + 0.6 * dice(seed, 5)) + grow * age;
            let a = (((col as u32 >> 24) as f64) * (1. - old * old) * near) as i32;
            let c = Card::new(name, Stand::Face, p).size(h, h).color(col & 0xffffff | a << 24).turn(dice(seed, 6) * 6.28 + age * 3., 0.).fade(0., 1.)
                .glow(1.4).play(0.3 + 0.65 * old);
            Vfx::show(g, &c);
        }
    }
}
