#[allow(unused_imports)]
use crate::prelude::*;

/// An animal that came with a card. It follows the hero, helps in its own way, and never turns on anyone friendly.
#[derive(Default)]
#[repr(C)]
pub struct Pet {
    pub base: Mob,
    pub card: Fin<Perk>,
    pub copies: Var<i32>,
    pub level: Var<i32>,
    pub job: Var<f64>,
    pub lost: Var<f64>,
    pub hx2: Var<f64>,
    pub hz2: Var<f64>,
    pub stroll_t: Var<f64>,
    pub load: Fin<List<Ref<game::Drop>>>,
    pub wanted: Var<Ref<game::Drop>>,
    /// Walking around an obstacle: seconds left, the angle, and how often it was needed lately.
    pub round: Var<f64>,
    pub turn: Var<f64>,
    pub calmed: Var<f64>,
    pub tries: Var<i32>,
    /// Things out of reach.
    pub given: Fin<Set<Ref<game::Drop>>>,
}
impl std::ops::Deref for Pet { type Target = Mob; #[inline] fn deref(&self) -> &Mob { &self.base } }
impl rt::Obj for Pet {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 338, name: "hp.Pet", above: &[319, 126] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::Obj::trace_(&self.base, to);
        rt::cycles::see(&self.card, to);
        rt::cycles::see(&self.load, to);
        rt::cycles::see(&self.wanted, to);
        rt::cycles::see(&self.given, to);
    }
}
#[allow(dead_code)]
impl Pet {
    #[inline]
    pub fn sup(&self) -> &Mob { &self.base }
    pub fn new(g: &Ref<Game>, card: Perk, copies: i32) -> Ref<Pet> {
        let it = Ref::<Pet>::alloc(); it.construct(g, card, copies); it
    }
    pub fn construct(&self, g: &Ref<Game>, card: Perk, copies: i32) {
        self.base.construct(g, Pet::body(card), g.player.peek().a.m.x(), g.player.peek().a.m.y(), g.player.peek().a.m.z());
        Fin::init(&self.load, List::new());
        Fin::init(&self.given, Set::new());
        Fin::init(&self.card, card);
        self.name.set(card.title.clone());
        self.set_scale(1.);
        self.job.set(12. + self.rnd.next_double() * 20.);
        match card {
            Perk::GLOBLING => { self.tint_a.set(0x58e0c8); }
            Perk::HEN => { self.tint_a.set(self.tint_b.put(0xffe2a0)); }
            Perk::WOLF => { self.tint_a.set(self.tint_b.put(0xc8d8f0)); }
            Perk::TUSKER => { self.tint_a.set(self.tint_b.put(0xe0a878)); }
            Perk::FAWN => { self.tint_a.set(self.tint_b.put(0xe4ecff)); }
            _ => { self.tint_a.set(self.tint_b.put(0xb0d8c8)); }
        }
        if card == Perk::GLOBLING || card == Perk::FAWN { self.job.set(2.); }
        if !self.f.peek().is_null() {
            self.f.peek().tempo.set(1.);
            self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.));
        }
        self.grow(copies);
        self.set_hp(self.max());
    }
    pub fn body(p: Perk) -> actor::Kind {
        match p {
            Perk::GLOBLING => { actor::Kind::GLOB }
            Perk::HEN => { actor::Kind::HEN }
            Perk::WOLF => { actor::Kind::WOLF }
            Perk::TUSKER => { actor::Kind::BOAR }
            Perk::FAWN => { actor::Kind::DEER }
            _ => { actor::Kind::GOLEM }
        }
    }
    pub fn small(p: Perk) -> f64 {
        match p {
            Perk::GLOBLING => { 1.05 }
            Perk::HEN => { 1.45 }
            Perk::WOLF => { 1.12 }
            Perk::TUSKER => { 1.05 }
            Perk::FAWN => { 0.88 }
            _ => { 0.56 }
        }
    }
    pub fn foe_own(&self) -> bool { false }
    pub fn prey_own(&self) -> bool { false }
    /// Pets look for their own way around things, see towards.
    pub fn guided_own(&self) -> bool { true }
    pub fn fair_own(&self) -> bool { false }
    pub fn purse_own(&self) -> i32 { 0 }
    /// A little stronger with every level of the hero and with every copy of the card.
    pub fn strength(&self) -> f64 { (1. + 0.5 * (self.copies.get() - 1) as f64) * (1. + 0.07 * (self.level.get() - 1) as f64) }
    pub fn force_own(&self) -> f64 {
        if self.card.get() == Perk::PEBBLE { 1.1 * self.strength() } else { 1.5 * self.strength() }
    }
    /// Follows the hero's progress.
    pub fn grow(&self, n: i32) {
        let l: i32 = self.g.player.peek().growth.level.get();
        if n == self.copies.get() && l == self.level.get() { return; }
        let share: f64 = if self.max() > 0. { self.hp() / self.max() } else { 1. };
        self.copies.set(n);
        self.level.set(l);
        self.set_scale(Pet::small(self.card.get()) * (1. + 0.10 * (n - 1) as f64));
        if self.kind.get() == actor::Kind::GOLEM { self.set_size(1.55 * self.scale()); }
        self.m.set_w(max(0.16, self.kind.get().w.get() * self.scale()));
        self.m.set_h(self.kind.get().h.get() * self.scale());
        self.set_max((if self.kind.get() == actor::Kind::GOLEM { 60. } else { max(16., self.kind.get().hp.get() * 1.3) }) * self.strength());
        self.set_hp(self.max() * share);
    }
    /// Appears next to the hero.
    pub fn beside(&self) {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        for i in 0_i32..24 {
            let a: f64 = h.yaw() + PI + self.rnd.next_gaussian() * (0.5 + i as f64 * 0.1);
            let r: f64 = 1.4 + self.rnd.next_double() * 1.6 + i as f64 * 0.05;
            let x: f64 = h.m.x() + a.sin() * r;
            let z: f64 = h.m.z() + a.cos() * r;
            let y: f64 = self.g.world.peek().floor(x, h.m.y() + 1.9, z);
            if (y - h.m.y()).abs() > 2.2 || !self.m.free_3(x, y + 0.06, z) || self.g.space.peek().medium(x, y + 0.2, z) == 2 { continue; }
            self.m.set_x(x);
            self.m.set_y(y + 0.06);
            self.m.set_z(z);
            self.m.set_vx(self.m.set_vz(0.));
            self.m.set_vy(0.);
            self.m.set_fell(0.);
            self.set_yaw(self.yaw_to(h.m.x(), h.m.z()));
            self.lost.set(0.);
            self.g.fx.burst(Fx::STAR, 16, x, y + self.m.h() * 0.5, z, 0.3, 1.4, 0.14, 0.7, 0xff000000_u32 as i32 | self.card.get().way.get().color.get(), 4.,
                -0.4);
            return;
        }
        self.m.set_x(h.m.x());
        self.m.set_y(h.m.y() + 0.05);
        self.m.set_z(h.m.z());
        self.lost.set(0.);
    }
    /// A friendly hand between the ears.
    pub fn pat_own(&self) {
        self.set_hp(min(self.max(), self.hp() + self.max() * 0.2));
        self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h(), self.m.z(), 0.7, 1.25);
        if self.m.ground() {
            self.m.set_vy(3.4);
            self.m.set_ground(false);
        }
        for i in 0..9 {
            self.g.fx.add(self.g.fx.or(&s!("Heart"), Fx::STAR), self.m.x() + self.rnd.next_gaussian() * 0.22, self.m.y() + self.m.h() + 0.1, self.m.z()
                + self.rnd.next_gaussian() * 0.22, 0., 0.8, 0., 0.15, 0.9, 0xffff8ab0_u32 as i32, 4., -0.4, 1.);
        }
        self.g.player.peek().a.act(Gesture::NOD);
        self.g.player.peek().a.feel(face::Feel::FOND, 2.);
    }
    /// Fighters go for whoever fights the hero; the others keep out of the way.
    pub fn mind_own(&self) {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        let fights: bool = self.card.get() == Perk::WOLF || self.card.get() == Perk::TUSKER || self.card.get() == Perk::PEBBLE;
        if !self.target().is_null() && (self.target().dead() || self.target().dist(&h) > 24. || self.dist(&h) > 27.
            || !self.target().down_to::<Mob>().fair()) { self.set_target(&Ref::NULL); }
        if fights && self.target().is_null() && !h.dead() {
            let mut best: f64 = 17.;
            for o in self.g.mobs.look() {
                if o.engaged() && o.dist(me(self).up_to::<Actor>()) < best && o.dist(&h) < 20. {
                    best = o.dist(me(self).up_to::<Actor>());
                    self.set_target(o.up_to::<Actor>());
                }
            }
        }
        if !fights {
            self.set_target(&Ref::NULL);
            if self.flee() < 0. {
                for o in self.g.mobs.look() {
                    if o.target().same_as(&me(self)) && !o.dead() && o.dist(me(self).up_to::<Actor>()) < 5. {
                        self.bolt(o.m.x(), o.m.z(), false);
                        self.set_flee(1.6);
                        break;
                    }
                }
            }
        }
        if self.target().is_null() && self.last().is_null() && self.hurt_by() > 5. { self.set_hp(min(self.max(), self.hp() + self.max() * 0.012)); }
        if self.hurt_by() > 5. { self.set_last(&Ref::NULL); }
    }
    pub fn intent_own(&self, dt: f64, run: f64) -> Arr<f64> {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        let d: f64 = self.dist(&h);
        let pace: f64 = hypot(h.m.vx(), h.m.vz());
        self.round.sub(dt);
        if self.round.get() > 0. { self.calmed.set(0.); } else if self.calmed.put(self.calmed.get() + dt) > 2.5 { self.tries.set(0); }
        if self.tries.get() > 4 {
            self.tries.set(0);
            self.round.set(0.);
            if !self.wanted.peek().is_null() {
                self.given.add(self.wanted.get());
                self.wanted.set(Ref::NULL);
            }
            if d > 3. { self.beside(); }
        }
        if !self.target().is_null() { return self.fight(dt, run); }
        if d > 5. && self.stuck() > 0.6 { self.lost.add(dt * 3.); } else if d > 13. { self.lost.add(dt); } else { self.lost.set(max(0.,
            self.lost.get() - dt)); }
        if d > 27. || self.lost.get() > 2.6 {
            self.beside();
            return arr![0., 0., f64::NAN];
        }
        if self.flee() > 0. { return self.sup().intent_own(dt, run); }
        let v: Arr<f64> = self.task(dt, &h, d, run);
        if !v.is_null() { return v; }
        let near: f64 = 2.2 + self.m.w();
        if d > near + 1.6 || pace > 1. && d > near {
            let s: f64 = if d > 7. { max(run, pace + 1.6) } else { max(pace * 1.02, self.kind.get().walk.get() * 1.5) };
            return self.towards(h.m.x(), h.m.z(), s, d - near * 0.8, f64::NAN);
        }
        // nothing to do: a few steps here and there, or a look at the hero
        self.stroll_t.sub(dt);
        if self.stroll_t.get() < 0. {
            self.stroll_t.set(2.5 + self.rnd.next_double() * 6.);
            let a: f64 = self.rnd.next_double() * 6.283;
            let r: f64 = 1.4 + self.rnd.next_double() * 1.5;
            self.hx2.set(h.m.x() + a.sin() * r);
            self.hz2.set(h.m.z() + a.cos() * r);
        }
        let e: f64 = hypot(self.hx2.get() - self.m.x(), self.hz2.get() - self.m.z());
        if e > 0.5 && self.stroll_t.get() > 1.2 && e < 5. { return self.towards(self.hx2.get(), self.hz2.get(), self.kind.get().walk.get(), e, f64::NAN); }
        self.set_pause(max(self.pause(), 0.5));
        arr![0., 0., if self.stroll_t.get() < 1.6 { self.yaw_to(h.m.x(), h.m.z()) } else { f64::NAN }]
    }
    /// The way towards a place; when something is in the way, along it for a moment, first on one side and then on the other.
    pub fn towards(&self, x: f64, z: f64, speed: f64, left: f64, face: f64) -> Arr<f64> {
        let mut dx: f64 = x - self.m.x();
        let mut dz: f64 = z - self.m.z();
        let l: f64 = hypot(dx, dz) + 1e-6;
        let mut s: f64 = min(speed, max(0.6, left * 3.));
        dx /= l;
        dz /= l;
        if self.round.get() > 0. {
            let c: f64 = self.turn.get().cos();
            let q: f64 = self.turn.get().sin();
            let ox: f64 = dx;
            dx = dx * c - dz * q;
            dz = ox * q + dz * c;
            s = max(s, self.kind.get().walk.get() * 1.5);
        } else if self.stuck() > 0.4 {
            self.round.set(0.55 + self.tries.get() as f64 * 0.25);
            self.turn.set((if self.tries.inc() % 2 == 0 { 1.25 } else { -1.25 }) * (1. + 0.15 * self.tries.get() as f64));
            self.set_stuck(0.);
        }
        arr![dx * s, dz * s, face]
    }
    /// For tests: what it is up to.
    pub fn thought(&self) -> Str {
        cat!("wants ", if self.wanted.peek().is_null() { cat!(s!("nothing")) } else { cat!(self.wanted.peek().s.peek().id.get()) }, ", carries ",
            self.load.size(), ", job ", say!(&s!("%.1f"), self.job.get()), ", stuck ", say!(&s!("%.1f"), self.stuck()), ", flees ", say!(&s!("%.1f"),
            self.flee()), ", fetched ", self.given.size())
    }
    /// What this one does besides following: gather, scratch or heal.
    pub fn task(&self, dt: f64, h: &Ref<Actor>, d: f64, run: f64) -> Arr<f64> {
        self.job.sub(dt);
        match self.card.get() {
            Perk::GLOBLING => {
                self.load.remove_if(|q: &Ref<game::Drop>| !self.g.drops.contains(q));
                {
                    let mut i: i32 = 0;
                    while i < self.load.size() {
                        let q: Ref<game::Drop> = self.load.get(i);
                        q.set_x(self.m.x());
                        q.set_y(self.m.y() + self.m.h() * 0.9 + i as f64 * 0.25);
                        q.set_z(self.m.z());
                        q.set_vx(q.set_vy(q.set_vz(0.)));
                        q.set_age(max(q.age(), 1.));
                        i += 1;
                    }
                }
                if !self.wanted.peek().is_null() && (!self.g.drops.contains(&self.wanted.get())
                    || self.load.contains(&self.wanted.get())) { self.wanted.set(Ref::NULL); }
                self.given.remove_if(|q: &Ref<game::Drop>| !self.g.drops.contains(q));
                if self.load.size() < self.copies.get() * 3 && self.wanted.peek().is_null() && self.job.get() < 0. {
                    self.job.set(0.5);
                    let mut best: f64 = 14.;
                    for q in self.g.drops.look() {
                        let e: f64 = hypot(q.x() - self.m.x(), q.z() - self.m.z()) + (q.y() - self.m.y()).abs() * 2.;
                        if e < best && q.rest() && q.age() > 1.5 && !self.load.contains(q) && !self.given.contains(q) && hypot(q.x() - h.m.x(),
                            q.z() - h.m.z()) < 14. && hypot(q.x() - h.m.x(), q.z() - h.m.z()) > 2.6 && self.g.player.peek().bag.room(q.s.peek()) {
                            best = e;
                            self.wanted.set(q.clone());
                        }
                    }
                }
                if !self.wanted.peek().is_null() {
                    let e: f64 = hypot(self.wanted.peek().x() - self.m.x(), self.wanted.peek().z() - self.m.z());
                    if e < 1. {
                        self.load.add(self.wanted.get());
                        self.wanted.set(Ref::NULL);
                        self.g.sound.at(&s!("pickup"), self.m.x(), self.m.y(), self.m.z(), 0.4, 1.4);
                        return Arr::NULL;
                    }
                    return self.towards(self.wanted.peek().x(), self.wanted.peek().z(), run * 1.3, 9., f64::NAN);
                }
                if !self.load.is_empty() {
                    if d < 2.3 {
                        self.load.clear();
                        return Arr::NULL;
                    }
                    return self.towards(h.m.x(), h.m.z(), run * 1.5, 9., f64::NAN);
                }
                return Arr::NULL;
            }
            Perk::HEN => {
                if self.job.get() < 0. && !self.g.fighting() && self.m.ground() && d < 9. {
                    self.job.set((70. + self.rnd.next_double() * 40.) / self.copies.get() as f64);
                    let q: i32 = self.rnd.next_int_below(100);
                    let s: Ref<items::Stack> = if q < 34 { items::Stack::new_2(Items::EGG, 1) } else if q < 52 { items::Stack::new_2(Items::FEATHER, 1
                        + self.rnd.next_int_below(2)) } else if q < 70 { items::Stack::new_2(Items::BERRIES, 1
                        + self.rnd.next_int_below(3)) } else if q < 88 { items::Stack::new_2(Items::PESO, 1
                        + self.rnd.next_int_below(6)) } else if q < 96 { items::Stack::new_2(Items::AMBER_GEM,
                        1) } else { items::Stack::new_2(if self.rnd.next_boolean() { Items::RUBY_GEM } else { Items::SAPPHIRE_GEM }, 1) };
                    self.g.drop_(&s, self.m.x(), self.m.y() + 0.3, self.m.z(), 0., 2.4, 0.);
                    self.g.sound.at(&s!("hen"), self.m.x(), self.m.y(), self.m.z(), 0.9, 1.1);
                    self.g.fx.burst(Fx::CHUNK, 8, self.m.x(), self.m.y() + 0.05, self.m.z(), 0.1, 1.8, 0.04, 0.5, 0xff8a6a48_u32 as i32, 0., 10.);
                }
                return Arr::NULL;
            }
            Perk::FAWN => {
                if self.job.get() < 0. && !self.g.fighting() && d < 11. && h.hp() < h.max() && !h.dead() {
                    self.job.set(5.);
                    self.g.player.peek().perks.heal(self.copies.get() as f64);
                    for i in 0..12 {
                        let k: f64 = i as f64 / 11.;
                        self.g.fx.add(Fx::STAR, self.m.x() + (h.m.x() - self.m.x()) * k, self.m.y() + self.m.h() * 0.8 + (h.m.y()
                            + 1. - self.m.y() - self.m.h() * 0.8) * k + (k * 3.14).sin() * 0.5, self.m.z() + (h.m.z() - self.m.z()) * k, 0., 0.15, 0., 0.14,
                            0.5 + k * 0.7, 0xffcfe6ff_u32 as i32, 5., 0., 1.);
                    }
                    self.g.sound.at(&s!("clink"), self.m.x(), self.m.y() + 1., self.m.z(), 0.4, 1.5);
                } else if self.job.get() < 0. { self.job.set(1.); }
                return Arr::NULL;
            }
            _ => { return Arr::NULL; }
        }
    }
    pub fn update_own(&self, dt: f64) {
        self.sup().update_own(dt);
        if self.dead() { return; }
        if self.card.get() == Perk::FAWN && (self.g.sky.day.get() as f64) < 0.5 {
            self.g.light(self.m.x(), self.m.y() + self.m.h() * 0.7, self.m.z(), 0.5, 0.6, 0.85, 7.);
            if self.rnd.next_double() < dt * 4. {
                self.g.fx.add(Fx::STAR, self.m.x() + self.rnd.next_gaussian() * 0.3, self.m.y() + self.rnd.next_double() * self.m.h(), self.m.z()
                    + self.rnd.next_gaussian() * 0.3, 0., 0.2, 0., 0.07, 1., 0xffcfe6ff_u32 as i32, 4., 0., 1.);
            }
        }
    }
}

