//! What a blow does: how much of it gets through, what a raised weapon or shield holds off, how far it throws somebody, and how fire,
//! frost, poison and wounds go on hurting. Actor.wound, Actor.hit and Actor.ails do the same: change both.
use crate::creature::Creature;
use crate::exact::{cos, sin};
use crate::life::kind;

/// One blow. Its slots have the order Minds.java gives them: change both.
#[repr(C)]
pub struct Blow {
    /// How hard, how far it pushes and lifts, and where to. Afterwards: what is left of it.
    pub damage: f64,
    pub push: f64,
    pub lift: f64,
    pub dx: f64,
    pub dz: f64,
    /// 2 fire, 3 frost.
    pub gem: i64,
    /// See below.
    pub how: i64,
    pub level: f64,
    /// Shares, in the order in which they count: tool and charm, breed, armor, cards.
    pub parts: [f64; 4],
    /// How long the guard has been up, breath, the armor of a shield (below 0: none) and what a guard costs the hero's cards.
    pub guard: f64,
    pub stamina: f64,
    pub plate: f64,
    pub cost: f64,
    /// What became of the guard: 0 none, 1 parried, 2 held, 3 broken.
    pub held: i64,
    /// For ails: time, how often fire shows, and where it goes on.
    pub dt: f64,
    pub fire: f64,
    pub step: i64,
    /// Chances for what is to be seen.
    pub luck: [f64; 3],
}
/// By the hero against somebody else.
const HERO: i64 = 1;
/// Neither magic nor fists.
const TOOL: i64 = 2;
const HEAD: i64 = 4;
const BULLET: i64 = 8;
const GUARDS: i64 = 16;

/// Share of a push that reaches the heavy ones.
fn inertia(c: &Creature) -> f64 {
    use kind::*;
    match c.kind {
        DRAGON | QUEEN => 0.05,
        GOLEM => 0.15,
        COLOSSUS | HYDRA => 0.08,
        OGRE | TROLL | BULL | BARROW | TOLLKEEPER | MANTICORE | WIDOW | BEAR => 0.3,
        DEER | GATOR => 0.6,
        _ if c.sort().large() => 0.6,
        _ => 1.,
    }
}
impl Creature {
    /// How much of a blow gets through.
    pub fn wound(&self, b: &mut Blow) {
        let is = |f| b.how & f != 0;
        let mut d = b.damage;
        if is(HERO) {
            // Keep starter hits useful while curbing high-tier one-hit kills.
            d = if d <= 6. { d * 1.08 } else { 6.48 + (d - 6.) * 0.78 };
            if is(TOOL) {
                d *= 0.68 + 0.20 * 1f64.min(b.level / 18.);
            }
        }
        for p in b.parts {
            d *= p;
        }
        if is(HEAD) {
            d *= if is(BULLET) { 2. } else { 1.4 };
        }
        b.held = 0;
        if is(GUARDS) && cos(self.yaw) * b.dz + sin(self.yaw) * b.dx < 0.3 {
            let plate = b.plate >= 0.;
            if b.guard < if plate { 0.30 } else { 0.24 } {
                b.held = 1;
            } else {
                b.stamina -= (6. + d * 2.2) * if plate { 0.55 - b.plate * 1.6 } else { 1. } * b.cost;
                if b.stamina > 0. {
                    b.held = 2;
                    d *= if plate { 0.05 } else { 0.2 };
                    if plate {
                        b.push *= 0.5;
                    }
                    b.push *= 0.5;
                    b.lift = 0.;
                } else {
                    b.held = 3;
                    b.stamina = 0.;
                }
            }
        }
        b.damage = d;
    }
    /// The blow lands.
    pub fn hit(&mut self, b: &Blow) {
        self.hp -= b.damage;
        let inv = inertia(self);
        self.body.v[0] += b.dx * b.push * inv;
        self.body.v[2] += b.dz * b.push * inv;
        if b.lift > 0. {
            self.body.v[1] = self.body.v[1].max(b.lift * inv);
            self.body.lift();
        }
        if b.gem == 2 {
            self.burning = self.burning.max(3.);
        }
        if b.gem == 3 {
            self.frozen = self.frozen.max(3.);
        }
    }
    /// Wounds, poison, fire, dizziness and frost, one step after the other. Stops whenever something is to be seen (odd numbers and 8) or
    /// hurts (2 wounds, 4 poison, 6 fire), and goes on from there when it is asked again. 0 at the end.
    pub fn ails(&mut self, b: &mut Blow) -> i32 {
        let dt = b.dt;
        loop {
            let step = b.step;
            b.step += 1;
            match step {
                0 if self.bleeding > 0. => {
                    self.bleeding -= dt;
                    if self.chance() < dt * 9. {
                        b.luck = [self.gauss(), self.gauss(), 0.];
                        return 1;
                    }
                }
                0 => b.step = 2,
                1 => {
                    if self.bleeding as i32 != (self.bleeding + dt) as i32 {
                        b.damage = 1.;
                        return 2;
                    }
                }
                2 => {
                    if self.webbed > 0. {
                        self.webbed -= dt;
                    }
                    if self.poison <= 0. {
                        b.step = 4;
                        continue;
                    }
                    self.poison -= dt;
                    if self.chance() < dt * 10. {
                        b.luck = [self.gauss(), self.chance(), self.gauss()];
                        return 3;
                    }
                }
                3 => {
                    if self.poison as i32 != (self.poison + dt) as i32 {
                        b.damage = 1. + self.max * 0.006;
                        return 4;
                    }
                }
                4 if self.burning > 0. => {
                    self.burning -= dt;
                    if self.chance() < dt * b.fire {
                        b.luck = [self.gauss(), self.chance(), self.gauss()];
                        return 5;
                    }
                }
                4 => b.step = 7,
                5 => {
                    if (self.burning * 2.) as i32 != ((self.burning + dt) * 2.) as i32 {
                        b.damage = 1.2;
                        return 6;
                    }
                }
                6 => {
                    if self.body.wet > 0.3 {
                        self.burning = 0.;
                    }
                }
                7 => {
                    // only where stars can be shown, which Java says with a number below 0 when they cannot
                    if self.stun > 0.35 && self.dead == 0 && b.level >= 0. && self.chance() < dt * 7. {
                        b.luck[0] = self.chance();
                        return 7;
                    }
                }
                8 => {
                    if self.frozen > 0. {
                        self.frozen -= dt;
                        if self.chance() < dt * 14. {
                            b.luck = [self.gauss(), self.chance(), self.gauss()];
                            return 8;
                        }
                    }
                }
                _ => return 0,
            }
        }
    }
}
