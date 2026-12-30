//! Turns button presses into fighting: chains attacks, remembers early presses, spends stamina, dodges, guards, aims, and mixes it all with walking. See Fighter.update.
use super::channels::*;
use super::walk::{Gaits, Travel, travel};

/// One move of a style: what the fighter has to know about it, see Attack.
pub struct Move {
    pub clip: &'static Clip,
    /// When it stops hurting, when the next move may begin, what it costs.
    pub to: f64,
    pub cancel: f64,
    pub stamina: f64,
    pub heavy: bool,
    pub foot: bool,
}
pub struct Style {
    pub ready: C,
    pub guard: C,
    pub speed: f64,
    /// Light, heavy, sprinting and airborne moves; the last two may be missing.
    pub moves: [Vec<Move>; 4],
}
/// Everything about one fighter, as numbers that go to Java and back: see Fighter.numbers. Truth is 1.
#[repr(C)]
pub struct Fighter {
    time: f64,
    stamina: f64,
    max_stamina: f64,
    ready: f64,
    tired: f64,
    chain: f64,
    since: f64,
    queued: f64,
    queued_at: f64,
    guard: f64,
    aiming: f64,
    guard_time: f64,
    aim_yaw: f64,
    aim_pitch: f64,
    recoil: f64,
    recoil_up: f64,
    aim_w: f64,
    guard_w: f64,
    act_t: f64,
    act_speed: f64,
    /// The gesture is a flinch, and which part of the body it moves: all, upper, arms, right.
    hurt: f64,
    mask: f64,
    safe: f64,
    dodge: f64,
    freeze: f64,
    swing: f64,
    tempo: f64,
    recover: f64,
    rolling: f64,
    air_end: f64,
    st_w: f64,
    shoot_t: f64,
    shooting: f64,
    shield: f64,
    // the weapon
    speed: f64,
    effort: f64,
    two: f64,
    gun: f64,
    one_hand: f64,
    reloading: f64,
    reload: f64,
    // the move being made; started gives the new one: 1 + its number + 256 for each set before
    cancel: f64,
    foot: f64,
    heavy: f64,
    started: f64,
    attacking: f64,
    acting: f64,
    // what the body is doing
    sprinting: f64,
    airborne: f64,
    travel: Travel,
}
impl Fighter {
    /// The channels to draw go to out. attack, act and dodge are the movements that are being played.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, t: &Gaits, s: &Style, mut attack: Option<&Clip>, mut act: Option<&Clip>, dodge: &Clip, flow: &mut Flow, out: &mut C, real: f64) {
        let mut dt = real;
        if self.freeze > 0. {
            self.freeze -= dt;
            dt *= 0.06;
        }
        let airborne = self.airborne != 0.;
        self.since += dt;
        self.ready = (self.ready - dt).max(0.);
        self.safe = (self.safe - dt).max(0.);
        self.tired = (self.tired - dt).max(0.);
        self.queued_at += dt;
        if self.queued != 0. && self.queued_at > 0.45 {
            self.queued = 0.;
        }
        if attack.is_none() && self.dodge < 0. && self.tired <= 0. {
            let gain = if self.guard != 0. { 10. } else { 26. };
            self.stamina = self.max_stamina.min(self.stamina + dt * gain * self.recover);
        }
        self.recoil *= (-dt * 13.).exp();
        self.recoil_up *= (-dt * 7.).exp();
        if let Some(a) = attack {
            self.time += dt * self.speed * s.speed * self.tempo;
            let end = self.air_end != 0.;
            if self.time >= a.length || end && !airborne {
                if end {
                    flow.cut = 1.;
                }
                attack = None;
                self.air_end = 0.;
                self.since = 0.;
            }
        }
        let rolling = self.rolling != 0.;
        if self.dodge >= 0. {
            self.dodge += dt * if rolling { 1.05 } else { 1. };
            if self.dodge > if rolling { 0.56 } else { 0.38 } {
                self.dodge = -1.;
                flow.cut = 1.;
            }
        }
        self.started = 0.;
        if self.queued != 0. && self.dodge < 0. && self.stamina > 0. && self.tired <= 0. && (attack.is_none() || self.time >= self.cancel && self.air_end == 0.) {
            attack = Some(self.start(s, attack.is_none(), airborne, flow));
        }
        self.travel.step(dt);
        let (moving, seated) = (self.travel.speed(), self.travel.sitting());
        let toward = |quick: f64| 1. - (-dt * quick).exp();
        let fight = self.ready > 0. || self.guard != 0. || self.aiming != 0. || self.gun != 0.;
        self.st_w += (fight as i32 as f64 - self.st_w) * toward(9.);
        let mut stance = rest();
        mix(&mut stance, &s.ready, self.st_w);
        if self.guard != 0. {
            self.guard_time += dt;
            self.ready = self.ready.max(2.);
        } else {
            self.guard_time = 0.;
        }
        let up = self.guard != 0. && attack.is_none();
        self.guard_w += (up as i32 as f64 - self.guard_w) * toward(18.);
        if self.guard_w > 0.001 {
            mix(&mut stance, &s.guard, self.guard_w);
        }
        if self.shield != 0. && self.one_hand != 0. {
            let (e, on) = (self.guard_w, self.st_w.max(0.55));
            for (i, low, high) in [(LX, 0.27, 0.09), (LY, 1.05, 1.25), (LZ, 0.17, 0.40)] {
                stance[i] += (low + (high - low) * e - stance[i]) * on;
            }
            stance[LON] *= 1. - on;
            stance[EL] += (0.30 - stance[EL]) * on;
            stance[RX] -= 0.05 * e;
            stance[RY] -= 0.12 * e;
            stance[RZ] -= 0.10 * e;
        }
        if self.gun != 0. && self.aiming == 0. && self.shooting == 0. {
            stance[RY] -= 0.22 * self.st_w;
            stance[RZ] -= 0.10 * self.st_w;
            stance[BY] -= 0.45 * self.st_w;
        }
        self.travel.ready = self.st_w.max(self.guard_w);
        let mut base = [0.; N];
        travel(t, &self.travel, &stance, &mut base);
        if self.dodge >= 0. {
            mix(&mut base, &dodge.at(self.dodge), 1.);
        } else if let Some(a) = attack {
            let over = a.at(self.time);
            let (moving, heavy) = ((moving / 3.).min(1.), self.heavy != 0.);
            if airborne || self.foot != 0. || heavy || moving < 0.2 {
                mix(&mut base, &over, 1.);
            } else {
                masked(&mut base, &over, 1., &mask(1., 0.25, 0.));
            }
            if !airborne && moving >= 0.2 && !heavy {
                for i in HX..=HROL {
                    base[i] += (over[i] - base[i]) * 0.6;
                }
            }
        }
        if let Some(a) = act {
            self.act_t += dt * self.act_speed;
            if self.act_t >= a.length {
                act = None;
                flow.cut = 1.;
            } else {
                self.gesture(a.at(self.act_t), a.length, (moving / 2.).min(1.), seated, &mut base);
            }
        }
        let aim = (self.aiming != 0. || self.shooting != 0.) && attack.is_none() && self.dodge < 0.;
        self.aim_w += (aim as i32 as f64 - self.aim_w) * toward(16.);
        if self.gun != 0. && self.aim_w > 0.01 {
            self.aim(&mut base);
        }
        self.shoot_t -= dt;
        self.shooting = if self.shoot_t > 0. { 1. } else { 0. };
        if self.two != 0. && (attack.is_some() || self.aiming != 0. || self.ready > 0. && act.is_none() && self.dodge < 0.) {
            base[LON] = 1.;
        }
        self.attacking = attack.is_some() as i32 as f64;
        self.acting = act.is_some() as i32 as f64;
        flow.step(out, &base, if real > 0. { dt.max(1e-4) } else { 0. });
    }
    fn start(&mut self, s: &Style, fresh: bool, airborne: bool, flow: &mut Flow) -> &'static Clip {
        let kind = if airborne && !s.moves[3].is_empty() {
            3
        } else if self.sprinting != 0. && !s.moves[2].is_empty() {
            2
        } else if self.queued == 2. {
            1
        } else {
            0
        };
        if fresh && self.since > 0.55 {
            self.chain = 0.;
        }
        let set = &s.moves[kind];
        let mut at = 0;
        if kind == 0 {
            at = self.chain as usize % set.len();
            self.chain += 1.;
        } else {
            self.chain = 0.;
        }
        let a = &set[at];
        self.time = 0.;
        self.stamina -= a.stamina * self.effort * if self.two != 0. { 1.25 } else { 1. };
        self.swing += 1.;
        flow.cut = 1.;
        self.ready = 6.;
        if self.stamina <= 0. {
            self.stamina = 0.;
            self.tired = 1.1;
        }
        self.air_end = (airborne && a.to > 5.) as i32 as f64;
        self.queued = 0.;
        (self.cancel, self.foot, self.heavy) = (a.cancel, a.foot as i32 as f64, a.heavy as i32 as f64);
        self.started = (1 + at + kind * 256) as f64;
        a.clip
    }
    /// Plays a one-off gesture such as eating, mining or flinching over the movement.
    fn gesture(&self, mut over: C, length: f64, moving: f64, seated: bool, base: &mut C) {
        let w = (self.act_t * 12.).min(1.) * ((length - self.act_t) * 8.).min(1.);
        let hurt = self.hurt != 0.;
        let mut part = self.mask as i32;
        if part == 0 && (moving > 0.3 || seated) {
            part = 1;
        }
        let mut m = match part {
            0 => mask(1., 1., 1.),
            1 => mask(1., 0.25, 0.),
            _ => mask(1., 0., 0.),
        };
        if part == 3 {
            for i in [LX, LY, LZ, LON, EL, OX, OY, OZ] {
                m[i] = 0.;
            }
            m[GL..PL + 3].fill(0.);
            m[HL..].fill(0.);
        }
        if seated && !hurt {
            for (i, by) in [(RY, HY), (LY, HY), (RZ, HZ), (LZ, HZ)] {
                over[i] += base[by];
            }
        }
        if hurt {
            let r = rest();
            for i in 0..N {
                base[i] += (over[i] - r[i]) * m[i];
            }
        } else {
            masked(base, &over, w, &m);
        }
    }
    fn aim(&self, c: &mut C) {
        let (y, p, two) = (self.aim_yaw.clamp(-1.2, 1.2), self.aim_pitch + self.recoil_up * 0.8, self.two != 0.);
        let (bx, by, bz) = (y.sin() * p.cos(), p.sin(), y.cos() * p.cos());
        let mut a = *c;
        a[CPIT] = c[CPIT] - p * 0.45;
        a[CYAW] = c[CYAW] + y * 0.5;
        a[NYAW] = y;
        a[NPIT] = -p * 0.85;
        let d = if two { 0.26 } else { 0.58 } - self.recoil * 0.075;
        a[RX] = -0.12 + bx * d;
        a[RY] = 1.385 + if two { 0.03 } else { 0.05 } + p * 0.05 + by * d - if two { 0.07 } else { 0. };
        a[RZ] = 0.03 + bz * d;
        a[BX] = bx;
        a[BY] = by + self.recoil * 0.06;
        a[BZ] = bz;
        a[LON] = if two { 1. } else { 0. };
        a[ER] = if two { 0.5 } else { 0.1 };
        mix(c, &a, self.aim_w);
        if self.reloading >= 0. {
            let t = self.reloading / self.reload;
            let k = (t.min(1.) * std::f64::consts::PI).sin();
            c[RY] -= 0.16 * k;
            c[RZ] -= 0.06 * k;
            c[BY] += 0.45 * k;
            c[BX] += 0.25 * k;
            c[LON] = 1. - k;
            c[LX] = 0.10;
            c[LY] = 1.02 + 0.22 * (t * std::f64::consts::PI * 3.).sin();
            c[LZ] = 0.30;
        }
    }
}
