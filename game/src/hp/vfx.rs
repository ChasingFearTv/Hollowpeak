//! Timed effects made of the painted pictures in art/effects: one card is one picture with its own size, place, colour and life, and a lamp is a light
//! that fades with it. Nothing here hurts anybody. Every cast is told in three beats: a charge that tightens, a sharp release and a slow linger.
#[allow(unused_imports)]
use crate::prelude::*;
use std::cell::RefCell;

/// How a card stands in the world.
#[derive(Clone, Copy, PartialEq)]
pub enum Stand {
    /// Towards the eye, for bursts and orbs.
    Face,
    /// Standing upright and turning about its own axis towards the eye, for flames, bolts and whirls.
    Upright,
    /// Lying on the ground.
    Flat,
    /// A picture that lies along the line from `at` to `to`, repeated as often as it fits.
    Beam,
    /// An upright picture stretched from its upper end `at` down to `to`.
    Column,
}
/// Width of a picture over its height.
pub fn aspect(name: &str) -> f64 {
    match name.split(' ').next().unwrap_or("") {
        "fire_plume" => 0.668,
        "fire_slash" => 1.207,
        "fire_burst" => 1.073,
        "fire_embers" => 0.818,
        "lightning_bolt" => 0.741,
        "lightning_arc" => 2.358,
        "lightning_ring" => 1.854,
        "lightning_orb" => 1.057,
        "wind_tornado" => 0.935,
        "wind_slash" => 1.574,
        "wind_ribbon" => 1.77,
        "wind_ring" => 1.785,
        "ice_shatter" => 1.055,
        "healing_spiral" => 0.855,
        "arcane_circle" => 1.011,
        "void_burst" => 1.044,
        "fire_orb" => 1.073,
        _ => 1.,
    }
}
/// Does a picture play once, from the first moment of its card to the last, rather than go round?
fn once(name: &str) -> bool {
    matches!(name.split(' ').next().unwrap_or(""), "fire_burst" | "fire_slash" | "lightning_bolt" | "wind_slash" | "ice_shatter")
}
/// Frames a second of the ones that go round.
fn rate(name: &str) -> f64 {
    match name.split(' ').next().unwrap_or("") {
        "lightning_arc" | "trail_wisp" => 24.,
        "trail_flame" => 22.,
        "lightning_orb" | "lightning_ring" | "wind_tornado" => 20.,
        "fire_orb" => 18.,
        "fire_plume" | "wind_ring" => 16.,
        "wind_ribbon" | "healing_spiral" | "void_burst" => 14.,
        "arcane_circle" => 10.,
        _ => 12.,
    }
}
/// Where an animation that goes round has got to at this time; offset sets one apart from another.
pub fn looped(name: &str, clock: f64, offset: f64) -> f64 { (clock * rate(name) / 16. + offset).rem_euclid(1.) }
#[derive(Clone)]
pub struct Card {
    pub name: &'static str,
    pub stand: Stand,
    pub at: [f64; 3],
    pub to: [f64; 3],
    pub vel: [f64; 3],
    /// `at` is measured from this actor's feet.
    pub follow: Option<Ref<Actor>>,
    /// Height in metres at the start and at the end (for a Flat one its width, for a Beam its thickness).
    pub size: [f64; 2],
    pub turn: f64,
    pub spin: f64,
    pub col: i32,
    pub glow: f64,
    /// Below zero while it still waits.
    pub age: f64,
    pub life: f64,
    /// Seconds it takes to appear.
    pub rise: f64,
    /// Share of its life before it begins to fade.
    pub hold: f64,
    pub flicker: f64,
    /// How far its animation has got, 0 to 1. Below zero: it runs by itself.
    pub play: f64,
}
impl Card {
    pub fn new(name: &'static str, stand: Stand, at: [f64; 3]) -> Card {
        Card { name, stand, at, to: at, vel: [0.; 3], follow: None, size: [1., 1.], turn: 0., spin: 0., col: 0xffffffff_u32 as i32, glow: 1.4, age: 0.,
            life: 0.5, rise: 0.04, hold: if once(name) { 0.75 } else { 0.35 }, flicker: 0., play: -1. }
    }
    pub fn size(mut self, from: f64, to: f64) -> Card { self.size = [from, to]; self }
    pub fn life(mut self, life: f64) -> Card { self.life = life; self }
    pub fn after(mut self, wait: f64) -> Card { self.age = -wait; self }
    pub fn color(mut self, col: i32) -> Card { self.col = col; self }
    pub fn glow(mut self, glow: f64) -> Card { self.glow = glow; self }
    pub fn turn(mut self, turn: f64, spin: f64) -> Card { self.turn = turn; self.spin = spin; self }
    pub fn vel(mut self, x: f64, y: f64, z: f64) -> Card { self.vel = [x, y, z]; self }
    pub fn fade(mut self, rise: f64, hold: f64) -> Card { self.rise = rise; self.hold = hold; self }
    pub fn flicker(mut self, f: f64) -> Card { self.flicker = f; self }
    pub fn play(mut self, play: f64) -> Card { self.play = play; self }
    pub fn to(mut self, to: [f64; 3]) -> Card { self.to = to; self }
    pub fn on(mut self, who: &Ref<Actor>) -> Card { self.follow = Some(who.clone()); self }
}
#[derive(Clone)]
pub struct Lamp {
    pub at: [f64; 3],
    pub follow: Option<Ref<Actor>>,
    pub rgb: [f64; 3],
    pub reach: f64,
    pub age: f64,
    pub life: f64,
}
/// One layer of a sound: name, loudness, pitch, seconds after the cast.
pub type Layer = (&'static str, f64, f64, f64);
#[derive(Default)]
pub struct Vfx {
    cards: RefCell<Vec<Card>>,
    lamps: RefCell<Vec<Lamp>>,
    /// Seconds the sky stays darkened.
    pub gloom: Var<f64>,
}
impl Vfx {
    pub fn clear(&self) {
        self.cards.borrow_mut().clear();
        self.lamps.borrow_mut().clear();
        self.gloom.set(0.);
    }
    pub fn card(&self, c: Card) {
        let mut l = self.cards.borrow_mut();
        if l.len() < 700 { l.push(c); }
    }
    /// A light that fades out over its life.
    pub fn lamp(&self, at: [f64; 3], rgb: [f64; 3], reach: f64, life: f64) { self.lamp_after(at, rgb, reach, life, 0.) }
    pub fn lamp_after(&self, at: [f64; 3], rgb: [f64; 3], reach: f64, life: f64, wait: f64) {
        let mut l = self.lamps.borrow_mut();
        if l.len() < 40 { l.push(Lamp { at, follow: None, rgb, reach, age: -wait, life }); }
    }
    pub fn lamp_on(&self, who: &Ref<Actor>, height: f64, rgb: [f64; 3], reach: f64, life: f64) {
        let mut l = self.lamps.borrow_mut();
        if l.len() < 40 { l.push(Lamp { at: [0., height, 0.], follow: Some(who.clone()), rgb, reach, age: 0., life }); }
    }
    pub fn count(&self) -> i32 { self.cards.borrow().len() as i32 }
    pub fn update(&self, dt: f64) {
        if self.gloom.get() > 0. { self.gloom.sub(dt); }
        self.cards.borrow_mut().retain_mut(|c| { c.age += dt; c.age < c.life });
        self.lamps.borrow_mut().retain_mut(|l| { l.age += dt; l.age < l.life });
    }
    pub fn draw(&self, g: &Ref<Game>) {
        for c in self.cards.borrow().iter() {
            if c.age >= 0. { Vfx::show(g, c); }
        }
        for l in self.lamps.borrow().iter() {
            if l.age < 0. { continue; }
            let t = l.age / l.life;
            let k = (1. - t) * (1. - t) * 0.5 + (1. - t) * 0.5;
            let mut at = l.at;
            if let Some(a) = &l.follow { at = [a.m.x() + at[0], a.m.y() + at[1], a.m.z() + at[2]]; }
            g.light(at[0], at[1], at[2], l.rgb[0] * k, l.rgb[1] * k, l.rgb[2] * k, l.reach);
        }
    }
    /// Draws one card at the point of its life it has reached. Also used for pictures that live for one frame only.
    pub fn show(g: &Ref<Game>, c: &Card) {
        let t = (c.age / c.life).clamp(0., 1.);
        let grow = 1. - (1. - t) * (1. - t) * (1. - t);
        let h = c.size[0] + (c.size[1] - c.size[0]) * grow;
        let mut a = if c.rise > 0. { (c.age / c.rise).min(1.) } else { 1. };
        if t > c.hold {
            let q = (t - c.hold) / (1. - c.hold).max(1e-6);
            a *= 1. - q * q * (3. - 2. * q);
        }
        if c.flicker > 0. { a *= 1. - c.flicker * g.rnd.next_double(); }
        let alpha = ((c.col as u32 >> 24) as f64 * a.clamp(0., 1.)) as i32;
        if alpha <= 0 || h <= 0. { return; }
        let col = c.col & 0xffffff | alpha << 24;
        let mut at = [c.at[0] + c.vel[0] * c.age, c.at[1] + c.vel[1] * c.age, c.at[2] + c.vel[2] * c.age];
        if let Some(q) = &c.follow { at = [at[0] + q.m.x(), at[1] + q.m.y(), at[2] + q.m.z()]; }
        let cam = g.cam.clone();
        let eye = [cam.x.get(), cam.y.get(), cam.z.get()];
        let turn = c.turn + c.spin * c.age;
        let wide = h * aspect(c.name);
        let fx = g.fx.clone();
        let name = Str::lit(c.name);
        let phase = if c.play >= 0. { c.play } else if once(c.name) { t } else { looped(c.name, g.clock.get(), 0.) };
        match c.stand {
            Stand::Face => {
                let (rt, up) = (fx.rt.get(), fx.up.get());
                let (cs, sn) = (turn.cos(), turn.sin());
                let right = [0, 1, 2].map(|i| (rt[i] * cs + up[i] * sn) * wide / 2.);
                let top = [0, 1, 2].map(|i| (up[i] * cs - rt[i] * sn) * h / 2.);
                fx.card(&name, at, right, top, col, c.glow, 0., 1., phase);
            }
            Stand::Upright => {
                let (ex, ez) = (at[0] - eye[0], at[2] - eye[2]);
                let d = (ex * ex + ez * ez).sqrt().max(1e-6);
                let lean = turn.sin() * h * 0.08;
                let right = [-ez / d * wide / 2., 0., ex / d * wide / 2.];
                fx.card(&name, at, right, [-ez / d * lean, h / 2., ex / d * lean], col, c.glow, 0., 1., phase);
            }
            Stand::Flat => {
                let (cs, sn) = (turn.cos() * h / 2., turn.sin() * h / 2.);
                fx.card(&name, at, [cs, 0., sn], [-sn, 0., cs], col, c.glow, 0., 1., phase);
            }
            Stand::Beam => {
                let b = [c.to[0] + c.vel[0] * c.age, c.to[1] + c.vel[1] * c.age, c.to[2] + c.vel[2] * c.age];
                let axis = [b[0] - at[0], b[1] - at[1], b[2] - at[2]];
                let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
                if len < 0.05 { return; }
                let dir = axis.map(|v| v / len);
                let m = [(at[0] + b[0]) / 2. - eye[0], (at[1] + b[1]) / 2. - eye[1], (at[2] + b[2]) / 2. - eye[2]];
                let mut side = [dir[1] * m[2] - dir[2] * m[1], dir[2] * m[0] - dir[0] * m[2], dir[0] * m[1] - dir[1] * m[0]];
                let l = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
                if l < 1e-6 { return; }
                side = side.map(|v| v / l * h / 2.);
                let n = (len / wide.max(0.1)).ceil().clamp(1., 24.) as i32;
                // the picture runs along the beam: each piece is cut where it wraps round
                let phase = (c.spin * c.age + c.turn).rem_euclid(1.);
                for i in 0..n {
                    let (q0, q1) = (i as f64 / n as f64 * len, (i + 1) as f64 / n as f64 * len);
                    let cut = q0 + (q1 - q0) * (1. - phase);
                    for (s0, s1, u0, u1) in [(q0, cut, phase, 1.), (cut, q1, 0., phase)] {
                        if s1 - s0 < 0.01 { continue; }
                        let mid = (s0 + s1) / 2.;
                        let half = (s1 - s0) / 2.;
                        let centre = [at[0] + dir[0] * mid, at[1] + dir[1] * mid, at[2] + dir[2] * mid];
                        fx.card(&name, centre, dir.map(|v| v * half), side, col, c.glow, u0, u1, phase);
                    }
                }
            }
            Stand::Column => {
                let top = [(at[0] - c.to[0]) / 2., (at[1] - c.to[1]) / 2., (at[2] - c.to[2]) / 2.];
                let mid = [c.to[0] + top[0], c.to[1] + top[1], c.to[2] + top[2]];
                let e = [mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]];
                let r = [e[1] * top[2] - e[2] * top[1], e[2] * top[0] - e[0] * top[2], e[0] * top[1] - e[1] * top[0]];
                let l = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
                if l < 1e-6 { return; }
                let len = (top[0] * top[0] + top[1] * top[1] + top[2] * top[2]).sqrt() * 2.;
                let half = len * aspect(c.name) * h / 2.;
                fx.card(&name, mid, r.map(|v| v / l * half), top, col, c.glow, 0., 1., phase);
            }
        }
    }
    /// Plays the layers of a sound: a snap, a body and a tail, each a little different every time.
    pub fn sound(g: &Ref<Game>, at: [f64; 3], layers: &[Layer]) {
        for &(name, gain, pitch, wait) in layers {
            let gain = gain * (0.93 + g.rnd.next_double() * 0.14);
            let pitch = pitch * (0.93 + g.rnd.next_double() * 0.14);
            if wait <= 0. { g.sound.at(&Str::lit(name), at[0], at[1], at[2], gain, pitch); } else {
                let g2 = g.clone();
                g.later(wait, &{ fun!(move || { g2.sound.at(&Str::lit(name), at[0], at[1], at[2], gain, pitch); }) });
            }
        }
    }
}
