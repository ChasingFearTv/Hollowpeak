use crate::prelude::*;

impl Perks {
    // Use the existing per-card clock. Reserve it before triggering secondary effects.
    pub(super) fn ready_card(&self, card: Perk, delay: f64) -> bool {
        if !self.has(card) || self.rest[card.ordinal()] > 0. {
            return false;
        }
        self.rest.set(card.ordinal(), delay);
        true
    }
    fn focus(&self, points: f64) {
        let p = self.g.player.get();
        p.mana.set(min(p.max_mana(), p.mana.get() + points));
    }
    fn energy(&self, points: f64) {
        let a = self.me_();
        let f = a.f.peek();
        f.stamina
            .set(min(f.max_stamina.get(), f.stamina.get() + points));
    }
    fn swimming(&self) -> bool {
        let a = self.me_();
        self.g.space.peek().medium(a.m.x(), a.m.y() + 0.5, a.m.z()) == 1
    }
    fn longest(&self, seconds: f64) {
        let p = self.g.player.get();
        let mut k = 0;
        for i in 1..p.rests.len() {
            if p.rests[i] > p.rests[k] {
                k = i;
            }
        }
        if p.rests.len() > 0 {
            p.rests.set(k, max(0., p.rests[k] - seconds));
        }
    }
    fn pulse(&self, r: f64, effect: impl Fn(&Ref<Mob>)) {
        let a = self.me_();
        for o in self.g.mobs.look() {
            if o.fair() && o.dist(&a) < r && self.g.hostile(&a, o.up_to::<Actor>()) {
                effect(&o);
            }
        }
    }
    fn tug(o: &Ref<Mob>, x: f64, z: f64, s: f64) {
        let dx = x - o.m.x();
        let dz = z - o.m.z();
        let f = s / max(1., hypot(dx, dz));
        o.m.set_vx(dx * f);
        o.m.set_vz(dz * f);
    }
    pub(super) fn veil_damage(&self, o: &Ref<Mob>, b: &Ref<actor::Blow>) -> f64 {
        let mut k = 0.;
        if b.bullet.get() && o.marked() > 0. {
            if self.has(Perk::DEAD_LETTER) {
                k += 0.35;
            }
            if self.has(Perk::DRY_THUNDER) && crate::weather_live::outdoors().0[4] > 0.15 {
                k += 0.25;
            }
        }
        if b.heavy.get() && !b.magic.get() && !b.bullet.get() {
            if self.has(Perk::ASHGLASS) && o.frozen() > 0. {
                k += 0.4;
            }
            if self.has(Perk::KINGBREAKER) && o.role() == Dungeon::BOSS && o.hp() < o.max() * 0.5 {
                k += 0.24;
            }
        }
        k
    }
    pub(super) fn veil_hit(&self, o: &Ref<Mob>, b: &Ref<actor::Blow>) {
        let a = self.me_();
        let (x, y, z) = (o.m.x(), o.m.y(), o.m.z());
        if b.bullet.get() {
            let d = o.dist(&a);
            if self.has(Perk::PINION) && !o.m.ground() {
                o.m.set_vy(-7.);
                o.set_frozen(max(0.6, o.frozen()));
            }
            if self.has(Perk::NAIL_THE_SKY) && y > a.m.y() + 2. {
                self.focus(8.);
            }
            if o.marked() > 0. {
                if self.has(Perk::DRY_THUNDER) && crate::weather_live::outdoors().0[4] > 0.15 {
                    o.stagger(0.55);
                    self.line(
                        x,
                        y + 4.,
                        z,
                        x,
                        y + 0.6,
                        z,
                        0xffbddaffu32 as i32,
                        0.05,
                        0.17,
                    );
                }
                if self.has(Perk::DEAD_LETTER) {
                    o.set_marked(0.);
                }
            }
            if self.has(Perk::SIGNAL_FIRE) && d > 15. {
                o.set_marked(max(o.marked(), 7.));
                o.set_burning(max(o.burning(), 2.));
            }
            if self.has(Perk::COLD_IRON) && (self.bullets.get() + 1) % 5 == 0 {
                o.set_frozen(max(2., o.frozen()));
            }
            if d < 3. && self.ready_card(Perk::BREACH, 4.) {
                o.stagger(1.);
            }
            if self.has(Perk::CROSSWIND) && crate::weather_live::outdoors().0[1] > 0.5 {
                self.energy(6.);
            }
            if self.has(Perk::WILD_HUNT) && self.g.player.peek().riding.mounted() {
                o.set_bleeding(max(o.bleeding(), 3.));
                o.set_marked(max(o.marked(), 5.));
            }
        } else if b.magic.get() {
            if self.has(Perk::KINDLING) && o.poison() > 0. {
                o.set_burning(max(3., o.burning()));
            }
            if self.has(Perk::BLOT) && o.bleeding() > 0. {
                o.set_poison(max(3., o.poison()));
            }
        } else {
            if self.has(Perk::MAGEBREAKER) && o.marked() > 0. {
                self.focus(4.);
            }
            if o.frozen() > 0. {
                if self.has(Perk::WINTERMINT)
                    && a.poison() > 0.
                    && self.ready_card(Perk::WINTERMINT, 8.)
                {
                    a.set_poison(0.);
                }
                if b.heavy.get() && self.has(Perk::ASHGLASS) {
                    o.set_frozen(0.);
                }
            }
            if self.has(Perk::BELL_RINGER) && (self.blows.get() + 1) % 4 == 0 {
                self.pulse(3.5, |q| {
                    q.stagger(0.5);
                });
            }
            if b.heavy.get() && self.has(Perk::UNDERTOW) && o.dist(&a) > 1.7 {
                Self::tug(o, a.m.x(), a.m.z(), 5.);
            }
            if self.has(Perk::WICK_CUTTER) && o.burning() > 0. {
                o.set_burning(0.);
                self.energy(12.);
            }
            if self.has(Perk::RED_THREAD) && o.bleeding() > 0. {
                let q = self.closest(x, y + 0.6, z, 5., o);
                if !q.is_null() {
                    q.set_bleeding(max(q.bleeding(), 3.));
                    self.line(
                        x,
                        y + 0.6,
                        z,
                        q.m.x(),
                        q.m.y() + 0.7,
                        q.m.z(),
                        0xffed3251u32 as i32,
                        0.024,
                        0.24,
                    );
                }
            }
            if self.has(Perk::COALHEART) && a.burning() > 0. {
                o.set_burning(max(o.burning(), 3.));
            }
            if !a.m.ground() && self.ready_card(Perk::GALE_HOOK, 4.) {
                a.m.set_vy(6.);
            }
            if self.has(Perk::BREAKWATER) && self.swimming() {
                Self::tug(o, a.m.x(), a.m.z(), -7.);
                o.set_burning(0.);
            }
        }
    }
    pub(super) fn veil_cast(&self) {
        let a = self.me_();
        if self.has(Perk::THIRD_EYE) && self.spells.get() % 3 == 0 {
            self.pulse(9., |o| {
                o.set_marked(max(o.marked(), 6.));
            });
        }
        if a.hp() < a.max() * 0.5 && self.ready_card(Perk::WITCH_HAZEL, 12.) {
            a.set_bleeding(0.);
            self.heal(3.);
        }
        if self.has(Perk::SIREN_SONG) && self.g.player.peek().mana.get() < 10. {
            self.pulse(7., |o| Self::tug(o, a.m.x(), a.m.z(), 4.));
        }
        if self.has(Perk::STORM_VESSEL) && a.f.peek().stamina.get() >= 25. {
            self.energy(-10.);
            self.focus(5.);
        }
        if self.has(Perk::PAPER_MOON) && self.spells.get() % 4 == 0 && self.night() {
            self.vanish(3.);
        }
        if self.has(Perk::SUN_DIAL) && !self.night() {
            self.longest(1.);
        }
        if self.has(Perk::COLD_SNAP) && a.frozen() > 0. {
            a.set_frozen(0.);
            self.pulse(4., |o| {
                o.set_frozen(max(o.frozen(), 1.5));
            });
        }
    }
    pub(super) fn veil_struck(&self, b: &Ref<actor::Blow>) {
        let a = self.me_();
        if b.bullet.get() && self.has(Perk::LODESTONE) {
            self.focus(6.);
        }
        let mut o: Ref<Mob> = Default::default();
        if self.has(Perk::CINDER_COAT)
            && a.burning() > 0.
            && b.by.peek().bind_to(&mut o)
            && !o.dead()
        {
            a.set_burning(0.);
            o.set_burning(max(o.burning(), 4.));
        }
        if a.frozen() > 0. && self.ready_card(Perk::SNOWBLIND, 10.) {
            self.vanish(3.);
        }
        if self.weak() && self.ready_card(Perk::MERCY_BELL, 25.) {
            self.pulse(5., |o| {
                o.stagger(1.5);
            });
        }
    }
    pub(super) fn veil_parry(&self) {
        let a = self.me_();
        if self.has(Perk::BRIAR_DEBT) {
            self.pulse(3., |o| {
                o.set_bleeding(max(o.bleeding(), 3.));
            });
        }
        if self.has(Perk::SAINTS_KNOT) && a.bleeding() > 0. {
            a.set_bleeding(0.);
            self.heal(5.);
        }
        if self.has(Perk::LION_RAMPANT) {
            self.pulse(3., |o| {
                o.m.set_vy(6.);
                o.m.set_ground(false);
            });
        }
        if self.has(Perk::NIGHT_WATCH) && self.night() {
            self.pulse(16., |o| {
                o.set_marked(max(8., o.marked()));
            });
        }
    }
    pub(super) fn veil_dodge(&self) {
        if self.has(Perk::HOURGLASS) && !self.art.get().is_null() {
            let i = self.art.get().ordinal();
            self.rest.set(i, max(0., self.rest[i] - 2.));
        }
        let (c, _, _) = crate::weather_live::outdoors();
        if c[3] > 0.25 && self.has(Perk::FOG_WALKER) {
            self.vanish(3.);
        }
        if c[7] > 0.15 && self.ready_card(Perk::VEIL_DANCER, 12.) {
            self.longest(f64::MAX);
        }
    }
    pub(super) fn veil_kill(&self, m: &Ref<Mob>) {
        if self.has(Perk::HUNTMASTER) && m.marked() > 0. {
            let q = self.closest(m.m.x(), m.m.y() + 0.6, m.m.z(), 15., m);
            if !q.is_null() {
                q.set_marked(max(q.marked(), 10.));
            }
        }
        if self.has(Perk::SOUL_CAIRN) && m.frozen() > 0. {
            for o in self.g.mobs.look() {
                if o.fair()
                    && o.dist(m.up_to::<Actor>()) < 5.
                    && self.g.hostile(&self.me_(), o.up_to::<Actor>())
                {
                    o.set_frozen(max(o.frozen(), 2.));
                }
            }
        }
        if self.has(Perk::NIGHT_TITHE) && self.night() {
            self.spirit.wait.set(max(0., self.spirit.wait.get() - 5.));
        }
    }
    pub(super) fn veil_steps(&self) -> f64 {
        let mut extra = 0.;
        if self.has(Perk::DUNE_READER) && crate::weather_live::outdoors().0[5] > 0.15 {
            extra += 0.22;
        }
        if self.has(Perk::SAND_SKIPPER) {
            let p = self.g.player.get();
            if p.sprinting.get() && p.a.m.ground() && p.under() == Blocks::SAND {
                extra += 0.2;
            }
        }
        extra
    }
    pub fn veil_meal(&self, id: i32) {
        let p = self.g.player.get();
        if id == Items::BREAD && self.has(Perk::TRAIL_RATIONS) {
            self.focus(15.);
            p.a.set_bleeding(0.);
        }
        if id == Items::APPLE && self.has(Perk::ORCHARD_PACT) {
            self.energy(20.);
            p.a.set_poison(0.);
        }
        let t = p.lore.rested.get();
        if self.has(Perk::HEARTH_SONG) && t > 0. && t < 600. {
            p.lore.rested.set(min(600., t + 30.));
        }
        if self.has(Perk::WELL_FED) && p.a.hp() >= p.a.max() {
            for i in 0..p.rests.len() {
                p.rests.set(i, max(0., p.rests[i] - 5.));
            }
        }
    }
    pub(super) fn veil_mine(&self, b: i32) {
        if self.has(Perk::STONE_SOUP) && b == Blocks::STONE && self.weak() && self.roll(25.) {
            self.heal(2.);
        }
        if self.has(Perk::QUIET_FORGE) && self.hidden() && Growth::ore(b) > 0. {
            self.hide.set(min(15., self.hide.get() + 3.));
        }
        if self.has(Perk::SHAFT_LIGHT) && self.below() {
            self.rest.set(Perk::SHAFT_LIGHT.ordinal(), 6.);
        }
        if self.has(Perk::GOLD_FEVER) && b == Blocks::GOLD {
            self.energy(1000.);
            self.focus(12.);
        }
        if self.has(Perk::GRAVE_MOSS) && b == Blocks::MOSS {
            self.me_().set_bleeding(0.);
            self.me_().set_burning(0.);
        }
    }
    pub(super) fn veil_tick(&self, dt: f64) {
        let p = self.g.player.get();
        let a = &p.a;
        let lantern = self.has(Perk::LAST_LANTERN) && self.weak() && self.below();
        if lantern {
            self.focus(2. * dt);
        }
        if lantern || self.has(Perk::SHAFT_LIGHT) && self.rest[Perk::SHAFT_LIGHT.ordinal()] > 0. {
            self.g
                .light(a.m.x(), a.m.y() + 1.5, a.m.z(), 1., 0.68, 0.34, 7.);
        }
        let (c, rain, snow) = crate::weather_live::outdoors();
        if self.has(Perk::RAINCATCHER) && rain > 0. {
            self.focus(dt * 4. * rain);
        }
        if c[5] > 0.15 && self.ready_card(Perk::DUNE_READER, 1.) {
            self.pulse(10., |o| {
                o.set_marked(max(o.marked(), 2.));
            });
        }
        if self.has(Perk::WHITE_HEARTH)
            && snow > 0.1
            && p.mana.get() >= 2. * dt
            && (a.frozen() > 0. || a.hp() < a.max())
        {
            self.focus(-2. * dt);
            a.set_frozen(0.);
            self.heal(dt);
        }
        if c[6] > 0.1 && a.burning() > 0. && self.ready_card(Perk::ASH_EATER, 10.) {
            a.set_burning(0.);
            self.heal(8.);
        }
        if self.has(Perk::PEARL_DIVER)
            && p.breath.get() < 3.
            && p.mana.get() >= 10.
            && self.swimming()
        {
            self.focus(-10.);
            p.breath.add(7.);
        }
        if self.has(Perk::REEF_RUNNER) && p.breath.get() >= 19. && self.swimming() {
            self.energy(5. * dt);
        }
        if self.has(Perk::WINDLASS)
            && p.climbing.get()
            && a.f.peek().stamina.get() < 12.
            && p.mana.get() >= 6.
        {
            self.focus(-6.);
            self.energy(18.);
        }
    }
}
