//! What creatures decide: whom to hunt, to fear and to follow, where to go, and when to strike. Mob.mind, Mob.roam, Mob.duel and
//! Mob.maul do the same: change both. The great monsters, villagers and companions add minds of their own in Java.
use crate::body::Land;
use crate::creature::Creature;
use crate::exact::{atan2, cos, hypot, sin};
use crate::life::{Event, Scene, fact, kind, wrap};

/// Outlaw's town, meal and so on: how far creatures look for food.
const NOSE: f64 = 14.;

/// Everybody else, for a look. SAFETY: records stay where they are, and nobody but this thread changes them.
fn see(p: *mut Creature) -> &'static mut Creature {
    unsafe { &mut *p }
}
fn at(a: i64) -> &'static mut Creature {
    see(a as *mut Creature)
}
fn id(c: &Creature) -> i64 {
    c as *const Creature as i64
}

impl Creature {
    fn mates(&self, s: &Scene) -> impl Iterator<Item = &'static mut Creature> + use<> {
        let me = id(self);
        s.mobs().iter().filter(move |p| **p as i64 != me).map(|p| see(*p))
    }
    pub fn sees(&self, l: &Land, o: &Creature, r: f64) -> bool {
        let d = self.dist(o);
        if d > r || o.dead != 0 {
            return false;
        }
        if d < 4. {
            return true;
        }
        let (p, q) = (self.body.p, o.body.p);
        let a = [p[0], p[1] + self.body.h * 0.85, p[2]];
        let b = [q[0], q[1] + o.body.h * 0.55, q[2]];
        let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let far = (dx * dx + dy * dy + dz * dz).sqrt();
        let mut t = 0.6;
        while t < far - 0.4 {
            if l.solid(a[0] + dx / far * t, a[1] + dy / far * t, a[2] + dz / far * t) {
                return false;
            }
            t += 0.6;
        }
        true
    }
    /// Runs from a place and takes the herd along.
    fn bolt(&mut self, s: &Scene, x: f64, z: f64, lead: bool) {
        self.flee = 4. + self.chance() * 2.;
        self.tx = self.body.p[0] * 2. - x + self.gauss();
        self.tz = self.body.p[2] * 2. - z + self.gauss();
        if lead {
            for o in self.mates(s) {
                if o.kind == self.kind && o.dead == 0 && o.flee < 0. && o.dist(self) < 14. {
                    o.bolt(s, x, z, false);
                }
            }
        }
    }
    /// Runs away from somebody.
    fn away(&mut self, secs: f64, o: &Creature) {
        self.flee = secs;
        self.tx = self.body.p[0] * 2. - o.body.p[0];
        self.tz = self.body.p[2] * 2. - o.body.p[2];
    }
    fn from_home(&self) -> f64 {
        self.far(self.hx, self.hz)
    }

    /// Animals that eat grass look out for hunters and for people in a hurry.
    fn graze(&mut self, s: &mut Scene, p: &Creature) {
        if self.flee > 0. || self.target != 0 {
            return;
        }
        for o in self.mates(s) {
            if !o.sort().hunter() || o.dead != 0 || !(o.target == id(self) && self.dist(o) < 15. || self.dist(o) < 7. && o.fed <= 0.) {
                continue;
            }
            if self.kind == kind::DONKEY && o.kind == kind::WOLF {
                self.target = id(o); // a donkey keeps wolves off the flock
                return;
            }
            return self.bolt(s, o.body.p[0], o.body.p[2], true);
        }
        if s.crouch == 0 {
            let v = hypot(p.body.v[0], p.body.v[2]);
            let wary = self.sort().wary[if v > 5. { 0 } else if v > 2. { 1 } else { 2 }];
            if self.dist(p) < wary {
                return self.bolt(s, p.body.p[0], p.body.p[2], true);
            }
        }
        if self.kind == kind::PIG && s.quad.graze > 0.5 && self.dist(p) < 26. && self.index(420) == 0 {
            s.tell(Event::Truffle, &[]);
        }
    }
    /// Predators look for food that lies around first, then for prey of their size.
    fn hunt(&mut self, l: &Land, s: &mut Scene, p: &Creature) {
        if self.routed != 0 || self.is(fact::MARCH) {
            return;
        }
        if self.fed > 0. {
            if self.last == 0 {
                self.target = 0;
            }
            return;
        }
        if self.cat() {
            let (dx, dz) = (self.body.p[0] - p.body.p[0], self.body.p[2] - p.body.p[2]);
            let d = hypot(dx, dz) + 1e-6;
            self.watched = ((dx * sin(s.hero_yaw) - dz * cos(s.hero_yaw)) / d > 0.72) as i64;
            if self.hp < self.max * 0.3 && self.last != 0 {
                self.target = 0;
                self.last = 0;
                self.fed = 60.;
                self.bolt(s, p.body.p[0], p.body.p[2], false);
                self.flee = 8.;
                return;
            }
        }
        if self.last != 0 {
            return;
        }
        let mut best = NOSE;
        let mut meal = None;
        for (i, d) in s.drops().iter().enumerate() {
            // SAFETY: as above.
            let d = unsafe { &**d };
            if d.smells & if self.kind == kind::BEAR { 3 } else { 1 } == 0 {
                continue;
            }
            let q = self.far(d.x, d.z);
            let q = q + (d.y - self.body.p[1]).abs() * 2.;
            if q < best {
                best = q;
                meal = Some((i, d.x, d.z));
            }
        }
        if let Some((i, x, z)) = meal {
            self.goal = best;
            self.pause = 0.;
            self.tx = x;
            self.tz = z;
            if best < 1.2 + self.body.w {
                self.fed = 260.;
                self.last = 0;
                s.tell(Event::Eats, &[i as f64]);
            } else {
                self.lured = 0.7;
            }
            self.target = 0;
            self.warned = 0.;
            return;
        }
        if self.target != 0 {
            return;
        }
        let mut best = match self.kind {
            kind::GATOR => 7.,
            kind::BEAR => 9.,
            _ => 26.,
        };
        for o in self.mates(s) {
            if o.is(fact::PREY) && o.dead == 0 && (self.kind != kind::WOLF || !o.sort().large()) && self.dist(o) < best && self.sees(l, o, 26.) {
                best = self.dist(o);
                self.target = id(o);
            }
        }
    }
    /// Monsters of different peoples cannot stand each other. Those who hold the same dungeon, building or raid keep the peace.
    fn rivals(&self, o: &Creature) -> bool {
        self.foe()
            && o.foe()
            && !self.is(fact::OWN)
            && !o.is(fact::OWN)
            && self.sort().side != o.sort().side
            && (self.den == 0 || self.den != o.den)
            && (self.place == 0 || self.place != o.place)
            && !(self.is(fact::MARCH) && o.is(fact::MARCH))
            && !(self.is(fact::RAID) && o.is(fact::RAID))
    }
    fn rival(&self, l: &Land, s: &Scene, mut r: f64) -> i64 {
        if self.rooted != 0 || self.is(fact::MARCH) || self.kind == kind::MIMIC || self.sort().hunter() && (self.kind == kind::GATOR || self.fed > 0.) {
            return 0;
        }
        let mut best = 0;
        for o in self.mates(s) {
            if o.dead != 0 || o.kind == kind::DRAGON || o.kind == kind::MIMIC || !self.rivals(o) || o.is(fact::STILL) {
                continue;
            }
            let d = self.dist(o);
            if d < r && self.sees(l, o, r) {
                r = d;
                best = id(o);
            }
        }
        best
    }
    /// Whom to attack and whom to run from.
    pub fn mind(&mut self, l: &Land, s: &mut Scene) {
        // SAFETY: the hero is somebody else.
        let p = unsafe { &*s.hero };
        let k = self.sort();
        let peaceful = s.peaceful != 0;
        if k.beast() {
            if self.is(fact::PREY) { self.graze(s, p) } else { self.hunt(l, s, p) }
        }
        // whoever holds a place does not leave it for a quarrel with the wildlife
        if self.place != 0 && self.target != 0 && self.target != id(p) && self.target != self.last && self.from_home() > 20. {
            self.target = 0;
        }
        let calm = self.routed != 0
            || self.scared > 0.
            || self.kind == kind::GUTTER && self.flee > 0.
            || self.den != 0 && self.last == 0 && self.is(fact::PEACE)
            || (self.fed > 0. || self.lured > 0.) && self.last == 0
            || self.is(fact::LEAVING);
        if calm {
            self.target = 0;
        } else if self.foe() && !peaceful {
            if self.target != 0 {
                let o = at(self.target);
                if o.dead != 0 || self.dist(o) > k.chase {
                    self.target = 0;
                    if self.kind == kind::GATOR || self.kind == kind::BEAR {
                        self.last = 0;
                    }
                }
            } else if self.kind == kind::BEAR && self.last == 0 {
                self.warn(l, s, p);
            } else {
                self.look_out(l, s, p);
            }
        }
        if self.is(fact::HOME) && self.target != 0 {
            let o = at(self.target);
            if o.dead != 0 || self.dist(o) > 44. || self.target == id(p) && !self.is(fact::ANGRY) {
                self.target = 0;
                s.tell(Event::Unarm, &[]);
            }
        } else if self.kind == kind::FOLK && self.is(fact::GUARD) {
            self.guard(l, s, p);
        } else if self.lizard >= 0 && self.civil() && self.target != 0 {
            let o = at(self.target);
            if o.dead != 0 || self.dist(o) > 44. {
                self.target = 0;
                s.tell(Event::Unarm, &[]);
            }
        } else if self.civil() && self.flee < 0. {
            if let Some((i, o)) = s.mobs().iter().enumerate().map(|(i, o)| (i, see(*o))).find(|(_, o)| o.dead == 0 && o.foe() && o.dist(self) < 11.) {
                // the lizard folk do not run from monsters
                if self.lizard >= 0 {
                    s.tell(Event::Rise, &[i as f64]);
                } else {
                    self.away(3., o);
                    s.tell(Event::Fright, &[]);
                }
            }
        }
        if self.kind == kind::DEER && self.flee < 0. && s.crouch == 0 && self.dist(p) < 9. && hypot(p.body.v[0], p.body.v[2]) > 2. {
            self.away(4., p);
        }
        if k.proud() && self.target != 0 {
            let o = at(self.target);
            if o.dead != 0 || self.dist(o) > 24. {
                self.target = 0;
            }
        }
        if peaceful && self.foe() {
            self.target = 0;
        }
    }
    /// A foe without anybody to fight looks for the hero, for people and for its own enemies, and calls those beside it.
    fn look_out(&mut self, l: &Land, s: &mut Scene, p: &Creature) {
        if s.hidden == 0 && self.sees(l, p, self.sort().reach * s.quiet) {
            self.target = id(p);
            s.tell(Event::Noticed, &[]);
        } else if let Some(o) = s.mobs().iter().map(|o| see(*o)).find(|o| o.civil() && o.dead == 0 && self.dist(o) < 14. && self.sees(l, o, 14.)) {
            self.target = id(o);
        }
        if !(self.place != 0 && self.from_home() > 16.) {
            let r = if self.target != 0 {
                self.dist(at(self.target)) * 0.6
            } else if self.place != 0 {
                11.
            } else {
                17.
            };
            let enemy = self.rival(l, s, r);
            if enemy != 0 {
                self.target = enemy;
            }
        }
        if self.target != 0 {
            for o in self.mates(s) {
                if o.kind == self.kind && o.foe() && o.target == 0 && self.dist(o) < 10. {
                    o.target = self.target;
                }
            }
        }
    }
    fn guard(&mut self, l: &Land, s: &mut Scene, p: &Creature) {
        if self.target == 0 && p.dead == 0 && self.is(fact::HUNTED) && self.sees(l, p, 14.) {
            self.target = id(p);
            s.tell(Event::Shout, &[]);
        }
        if self.target == 0 {
            if let Some(o) = s.mobs().iter().map(|o| see(*o)).find(|o| o.dead == 0 && o.foe() && o.dist(self) < 20. && self.sees(l, o, 20.)) {
                self.target = id(o);
                s.tell(Event::Shout, &[]);
            }
        } else {
            let o = at(self.target);
            if o.dead != 0 || self.dist(o) > 26. {
                self.target = 0;
            }
        }
    }
    /// A bear does not start a fight. It stands up and roars at whoever comes close, and only then loses its temper.
    fn warn(&mut self, l: &Land, s: &mut Scene, p: &Creature) {
        let d = self.dist(p);
        let near = p.dead == 0 && s.hidden == 0 && d < if s.crouch != 0 { 6. } else { 12. } && self.sees(l, p, 12.);
        if !near {
            self.warned = (self.warned - 0.1).max(0.);
            return;
        }
        if self.warned == 0. {
            s.quad.kind = 2;
            s.quad.attack = 0.;
            self.bit = 1;
            s.tell(Event::Warns, &[]);
        }
        self.warned += 0.35;
        self.pause = self.pause.max(1.);
        s.quad.look = (-1f64).max(1f64.min(wrap(self.yaw_to(p.body.p[0], p.body.p[2]) - self.yaw)));
        if d < 4.5 || self.warned > 5. {
            self.target = id(p);
            self.warned = 0.;
            s.tell(Event::Noticed, &[]);
        }
    }

    // ------------------------------------------------------------ where to go
    /// Mob.roam: running away, marching or wandering about.
    pub fn roam(&mut self, l: &Land, s: &mut Scene) {
        s.go = [0., 0., f64::NAN];
        let k = self.sort();
        let [x, _, z] = self.body.p;
        if self.flee > 0. {
            if hypot(self.tx - x, self.tz - z) < 1.5 {
                self.tx = x + sin(self.yaw) * 9.;
                self.tz = z + cos(self.yaw) * 9.;
            }
            let weave = if self.kind == kind::RABBIT { sin(self.age * 5. + self.hx) * 0.95 } else { sin(self.age * 1.3 + self.hx) * 0.5 };
            let a = atan2(self.tx - x, self.tz - z) + weave;
            if self.stuck > 0.5 {
                self.tx = x + self.gauss() * 9.;
                self.tz = z + self.gauss() * 9.;
                self.stuck = 0.;
            }
            s.go = [sin(a) * s.run, cos(a) * s.run, f64::NAN];
            return;
        }
        if self.is(fact::MARCH) {
            let (dx, dz) = (self.march_x - x, self.march_z - z);
            let d = hypot(dx, dz);
            if d >= 1.4 {
                let v = if self.routed != 0 {
                    k.run
                } else if d > 9. {
                    k.run * 0.72
                } else {
                    k.walk * 1.5
                };
                s.go = [dx / d * v, dz / d * v, f64::NAN];
            }
            return;
        }
        if self.rooted != 0 || self.pause > 0. {
            return;
        }
        if self.goal.is_nan() {
            self.stroll(l, s);
        }
        let d = hypot(self.tx - x, self.tz - z);
        if d < 0.8 {
            self.goal = f64::NAN;
            self.crossing = 0;
            self.pause = (2. + self.chance() * 7.) * if self.kind == kind::GATOR { 3. } else { 1. };
            return;
        }
        s.go = [(self.tx - x) / d * k.walk, (self.tz - z) / d * k.walk, f64::NAN];
    }
    /// Thinks of a place to go to.
    fn stroll(&mut self, l: &Land, s: &Scene) {
        let a = self.chance() * 6.283;
        let r = 3. + self.chance() * 9.;
        self.tx = self.body.p[0] + sin(a) * r;
        self.tz = self.body.p[2] + cos(a) * r;
        let home = match self.kind {
            _ if self.den != 0 => 5.,
            _ if self.place != 0 => 11.,
            kind::GATOR => 9.,
            _ => 40.,
        };
        if hypot(self.tx - self.hx, self.tz - self.hz) > home {
            self.tx = self.hx;
            self.tz = self.hz;
        }
        self.goal = r;
        self.crossing = 0;
        if self.den == 0 && self.kind != kind::GATOR && self.kind != kind::WRAITH && self.index(4) == 0 && self.is(fact::SWIMS) {
            if let Some(far) = self.across(l, sin(a), cos(a), 30.) {
                [self.tx, self.tz] = far;
                self.crossing = 1;
            }
        }
        if self.crossing == 0 && (self.is(fact::PREY) || self.kind == kind::WOLF && self.den == 0) {
            self.company(s);
        }
    }
    /// Herds stay together.
    fn company(&mut self, s: &Scene) {
        let (mut x, mut z, mut n) = (0., 0., 0);
        for o in self.mates(s) {
            if o.kind == self.kind && o.dead == 0 && o.dist(self) < 26. {
                x += o.body.p[0];
                z += o.body.p[2];
                n += 1;
            }
        }
        if n == 0 {
            return;
        }
        x /= n as f64;
        z /= n as f64;
        let d = self.far(x, z);
        if d > 5.5 {
            self.tx = x + self.gauss() * 2.;
            self.tz = z + self.gauss() * 2.;
            self.goal = d;
        }
    }

    // ------------------------------------------------------------ fights
    /// Mob.duel: approach, circle at the edge of reach, strike, step back. 1 when done, 2 when Java shall try a blow that only this
    /// species has, and ask again if it does not come to that.
    pub fn duel(&mut self, l: &Land, s: &mut Scene) -> i32 {
        let o = at(self.target);
        let k = self.sort();
        let (dx, dz) = (o.body.p[0] - self.body.p[0], o.body.p[2] - self.body.p[2]);
        let d = hypot(dx, dz) + 1e-6;
        let (ux, uz) = (dx / d, dz / d);
        let gap = d - o.body.w - self.body.w;
        s.go = [0., 0., atan2(dx, dz)];
        if self.kind == kind::GLOB {
            s.go = [ux * s.run, uz * s.run, s.go[2]];
            if gap < 0.35 && (o.body.p[1] - self.body.p[1]).abs() < 1.2 && self.cool < 0. {
                self.cool = 1.1;
                s.tell(Event::Bump, &[ux, uz, 5., 1.]);
            }
            return 1;
        }
        if self.is(fact::QUAD) {
            return self.maul(s, o, ux, uz, gap);
        }
        if s.again == 0 {
            if self.thrower != 0 {
                self.throws(l, s, o, d, ux, uz);
                return 1;
            }
            if self.is(fact::STRIKES) {
                if s.time > s.cancel && self.combo > 0 && gap < s.reach * 1.25 {
                    self.combo -= 1;
                    s.tell(Event::Press, &[1.]);
                }
                return 1;
            }
            if s.busy != 0 {
                return 1;
            }
            if self.cool < 0.3 {
                return 2;
            }
        }
        if self.cool < 0. && gap < s.reach {
            let slow = self.kind == kind::GOLEM;
            self.combo = self.index(if slow { 2 } else { 3 }) as i64;
            let blow = if self.index(5) == 0 { 2. } else { 1. };
            s.tell(Event::Press, &[blow]);
            self.cool = if slow { 1.5 } else { 1.0 } + self.chance() * 1.5 + self.combo as f64 * 0.5;
            s.tell(Event::Voice, &[0.8, 0.8, 1.05]);
            return 1;
        }
        if s.struck_at != 0 && d < 3.4 && self.kind == kind::BONELING && sin(self.age * 1.7 + self.hx) > 0.1 && self.mask >> 5 & 1 != 0 {
            s.tell(Event::Guard, &[]);
            return 1;
        }
        let ready = self.cool < 0.25;
        let want = if ready { s.reach * 0.7 } else { s.reach + 1.6 };
        let sp = if gap > want + if ready { 0.12 } else { 0.5 } {
            if gap > 5. { s.run } else { s.run * 0.62 }
        } else if gap < want - 0.8 {
            -k.walk * 1.3
        } else {
            0.
        };
        if self.chance() < s.dt * 0.5 {
            self.side = -self.side;
        }
        let mut st = if gap < want + 1.6 { k.walk * 0.9 * self.side as f64 } else { 0. };
        if self.kind == kind::GOLEM {
            st *= 0.3;
        }
        s.go[0] = ux * sp + uz * st;
        s.go[1] = uz * sp - ux * st;
        1
    }
    fn throws(&mut self, l: &Land, s: &mut Scene, o: &Creature, d: f64, ux: f64, uz: f64) {
        if d < 5. {
            s.go[0] = -ux * s.run * 0.7;
            s.go[1] = -uz * s.run * 0.7;
        } else if d > 14. {
            s.go[0] = ux * s.run;
            s.go[1] = uz * s.run;
        } else if self.cool < 0. && self.sees(l, o, 20.) {
            self.cool = 2.4 + self.chance();
            s.tell(Event::Throw, &[]);
            self.throw_t = 0.30;
        }
        if self.throw_t > 0. {
            self.throw_t -= s.dt;
            if self.throw_t <= 0. {
                s.tell(Event::Rock, &[d, ux, uz]);
            }
        }
    }
    /// How an animal fights: boars ram, donkeys and camels kick, bears strike with both paws, the others bite.
    fn maul(&mut self, s: &mut Scene, o: &Creature, ux: f64, uz: f64, gap: f64) -> i32 {
        use blow::*;
        let k = self.sort();
        let ram = self.kind == kind::BOAR || self.kind == kind::BARROW;
        let kick = matches!(self.kind, kind::DONKEY | kind::CAMEL | kind::BEAR);
        let mut reach = if ram {
            1.1
        } else if self.cat() {
            1.4
        } else {
            1.3
        };
        let way = s.quad.kind;
        let mut lands = match way {
            RAM => 0.36,
            STOMP => 0.42,
            CLAW => 0.30,
            TAIL => 0.38,
            _ => 0.29,
        };
        let tail = way == TAIL;
        if tail {
            reach += 0.7;
        }
        let t = s.quad.attack;
        if t >= 0. {
            if way == SHAKE && self.hits < 3 {
                let n = if t < 0.43 {
                    0
                } else if t < 0.59 {
                    1
                } else {
                    2
                };
                if n > self.hits {
                    self.hits = n;
                    self.bit = 0;
                }
                lands += 0.16 * n as f64;
            }
            if t > lands && t < lands + 0.12 && self.bit == 0 && gap < reach && (tail || cos(wrap(s.go[2] - self.yaw)) > 0.5) {
                self.bit = 1;
                let part = match way {
                    SHAKE => 0.5,
                    CLAW => 0.85,
                    _ => 1.,
                };
                let push = match () {
                    _ if way == SHAKE => 1.,
                    _ if tail => 8.,
                    _ if self.kind == kind::BARROW => 9.,
                    _ if ram => 8.,
                    _ if kick => 7.,
                    _ if self.leap != 0 => 6.5,
                    _ => 4.,
                };
                s.tell(Event::Struck, &[ux, uz, push, part, way as f64]);
            }
            // a wolf that stood still before it bites would lose whatever runs from it
            let chase = self.kind == kind::WOLF && o.is(fact::PREY) && o.flee > 0.;
            let v = if t > 0.16 && t < 0.42 {
                s.run * if self.leap != 0 { 1.5 } else { 1.15 }
            } else if chase && t <= 0.16 {
                s.run
            } else {
                0.
            };
            s.go[0] = sin(self.yaw) * v;
            s.go[1] = cos(self.yaw) * v;
            if t > 0.5 {
                self.leap = 0;
            }
            return 1;
        }
        if s.again == 0 {
            return 2;
        }
        // SAFETY: the hero is somebody else.
        let hero = unsafe { &*s.hero };
        if k.proud() && gap > 3. {
            s.go[0] = ux * s.run;
            s.go[1] = uz * s.run;
            if hero.dist(o) > 24. {
                self.target = 0;
            }
            return 1;
        }
        if self.cat() && std::ptr::eq(o, hero) && self.last == 0 && gap > 4.6 {
            // creeps closer while nobody looks, and waits when somebody does
            s.quad.alert = 0.;
            if self.watched != 0 && gap < 13. {
                return 1;
            }
            let sp = if gap > 14. { s.run * 0.55 } else { k.walk * 1.5 };
            s.go[0] = ux * sp;
            s.go[1] = uz * sp;
            return 1;
        }
        if self.cat() && gap > 2.4 && gap < 5.2 && self.cool < 0. && self.body.ground() {
            self.leap = 1;
            self.bit = 0;
            self.hits = 0;
            s.quad.kind = if self.yes() { CLAW } else { BITE };
            s.quad.attack = 0.10;
            self.cool = 2. + self.chance() * 1.6;
            self.body.v = [ux * s.run * 1.15, 4.2, uz * s.run * 1.15];
            self.body.lift();
            s.tell(Event::Snaps, &[1., 1.]);
            return 1;
        }
        if self.cool < 0. && gap < reach + 0.5 {
            s.quad.attack = 0.;
            self.bit = 0;
            self.hits = 0;
            s.quad.kind = self.blow();
            s.quad.paw = if self.yes() { 1 } else { -1 };
            self.cool = if self.kind == kind::BEAR { 1.1 } else { 1.5 } + self.chance() * 1.4;
            s.tell(Event::Snaps, &[0.9, 1.1]);
            return 1;
        }
        let want = if self.cool < 0.3 {
            0.
        } else if self.kind == kind::BEAR {
            1.6
        } else {
            3.2
        };
        let sp = if gap > want + 1. {
            s.run
        } else if gap < want - 0.6 {
            -k.walk * 1.6
        } else {
            0.
        };
        let st = if self.cool > 0.3 && gap < 6. && self.kind != kind::GATOR { k.walk * 1.9 * self.side as f64 } else { 0. };
        s.go[0] = ux * sp + uz * st;
        s.go[1] = uz * sp - ux * st;
        if st.abs() > 0.1 && sp <= 0. {
            s.go[2] = f64::NAN;
        }
        1
    }
    /// Which blow an animal chooses, as Wild.blow.
    fn blow(&mut self) -> i64 {
        use blow::*;
        use kind as K;
        let r = self.index(10);
        let pick = |a: i32, x: i64, b: i32, y: i64, z: i64| if r < a { x } else if r < b { y } else { z };
        match self.kind {
            K::BOAR | K::BARROW => pick(8, RAM, 8, RAM, BITE),
            K::DONKEY | K::CAMEL => pick(7, STOMP, 7, STOMP, BITE),
            K::COW | K::SHEEP | K::DEER => RAM,
            K::HORSE => STOMP,
            K::BEAR => pick(6, CLAW, 8, STOMP, BITE),
            K::CAT | K::LYNX => pick(6, CLAW, 8, SHAKE, BITE),
            K::WOLF | K::HOUND => pick(3, SHAKE, 5, CLAW, BITE),
            K::GATOR => pick(4, SHAKE, 7, TAIL, BITE),
            K::BASILISK => pick(5, TAIL, 5, TAIL, BITE),
            K::HYDRA => pick(4, TAIL, 6, STOMP, BITE),
            K::MANTICORE => pick(4, STOMP, 8, CLAW, BITE),
            K::TOAD => pick(3, STOMP, 3, STOMP, BITE),
            K::GARGOYLE => pick(5, CLAW, 7, STOMP, BITE),
            _ => BITE,
        }
    }
}
/// Blows of animals as Wild numbers them.
mod blow {
    pub const BITE: i64 = 0;
    pub const RAM: i64 = 1;
    pub const STOMP: i64 = 2;
    pub const CLAW: i64 = 3;
    pub const TAIL: i64 = 4;
    pub const SHAKE: i64 = 5;
}
