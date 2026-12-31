#[allow(unused_imports)]
use crate::prelude::*;

/// Taming. Drowse Bread sends a creature to sleep; whoever then lays out what it loves to eat, one to five times,
/// has a friend for life. This is also what such a friend thinks: it follows, helps in a fight, brings home what it
/// finds, waits where it is told to, and comes back when it has been beaten.
#[derive(Default)]
#[repr(C)]
pub struct Tame {
    // ------------------------------------------------------------ a friend
    pub m: Fin<Ref<Mob>>,
    pub stay: Var<bool>,
    pub lost: Var<f64>,
    pub round: Var<f64>,
    pub turn: Var<f64>,
    pub stroll_t: Var<f64>,
    pub sx: Var<f64>,
    pub sz: Var<f64>,
    pub job: Var<f64>,
    pub tries: Var<i32>,
}
impl rt::Obj for Tame {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 399, name: "hp.Tame", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.m, to); }
}
#[allow(dead_code)]
impl Tame {
    pub fn new(m: &Ref<Mob>) -> Ref<Tame> {
        let it = Ref::<Tame>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Mob>) {
        Fin::init(&self.m, m.clone());
        self.stay.set(!m.horse.peek().is_null());
        self.job.set(40. + m.rnd.next_double() * 60.);
    }
    pub fn l(times: i32, why: &Str, food: &Arr<i32>) -> Ref<Love> { Love::new(food, times, why) }
    pub fn love(k: actor::Kind) -> Ref<Love> {
        match k {
            actor::Kind::SHEEP => { Tame::l(2, &s!("It grazes all day, and dreams of a ripe field"), &arr![Props::WHEAT, Blocks::FERN]) }
            actor::Kind::COW => {
                Tame::l(3, &s!("Nothing beats a field somebody else has planted"), &arr![Props::WHEAT, Props::CABBAGE])
            }
            actor::Kind::PIG => { Tame::l(2, &s!("It digs for them all day"), &arr![Items::SHROOM, Props::CARROT, Items::APPLE]) }
            actor::Kind::HEN => { Tame::l(1, &s!("It scratches for grain from dawn to dusk"), &arr![Props::WHEAT, Items::BREAD]) }
            actor::Kind::RABBIT => { Tame::l(1, &s!("You know what rabbits like"), &arr![Props::CARROT, Props::CABBAGE]) }
            actor::Kind::DEER => {
                Tame::l(2, &s!("It stands on its hind legs for the low branches"), &arr![Items::APPLE, Items::BERRIES])
            }
            actor::Kind::HORSE => {
                Tame::l(3, &s!("Windfalls, from the hand"), &arr![Items::APPLE, Props::CARROT, Items::BERRIES, Props::CABBAGE, Props::PUMPKIN,
                    Blocks::GLOWFRUIT])
            }
            actor::Kind::DONKEY => { Tame::l(2, &s!("It walks further for one than for any stick"), &arr![Props::CARROT, Items::APPLE]) }
            actor::Kind::CAMEL => { Tame::l(3, &s!("It chews what grows in the dunes, thorns and all"), &arr![Blocks::CACTUS]) }
            actor::Kind::BOAR => { Tame::l(2, &s!("It turns the forest over for them"), &arr![Items::SHROOM, Items::BERRIES]) }
            actor::Kind::WOLF => { Tame::l(3, &s!("It follows the deer through the snow"), &arr![Meat::MEAT0 + 4, Meat::MEAT0]) }
            actor::Kind::BEAR => { Tame::l(4, &s!("It climbs after it, bees or no bees"), &arr![Items::HONEY, Items::FISH]) }
            actor::Kind::CAT => { Tame::l(3, &s!("It hunts what grazes on the slopes"), &arr![Meat::MEAT0 + 4, Meat::MEAT0 + 12]) }
            actor::Kind::GATOR => { Tame::l(3, &s!("It waits in the water for the river to bring it"), &arr![Items::FISH]) }
            actor::Kind::GLOB => { Tame::l(1, &s!("It rolls through berry bushes and takes the lot along"), &arr![Items::BERRIES]) }
            actor::Kind::GRUK => { Tame::l(2, &s!("Camps smell of it from a mile away"), &arr![Items::ROAST, Items::MEAT]) }
            actor::Kind::BONELING => { Tame::l(2, &s!("Something to replace the parts it has lost"), &arr![Items::BONES]) }
            actor::Kind::GOLEM => { Tame::l(4, &s!("Its heart runs on them"), &arr![Items::LUMINITE_GEM, Items::AMBER_GEM]) }
            actor::Kind::OGRE => {
                Tame::l(4, &s!("Meat, and a great deal of it"), &arr![Meat::MEAT0 + 8, Meat::MEAT0 + 18, Items::ROAST])
            }
            actor::Kind::TROLL => { Tame::l(4, &s!("Its secret weakness is butter"), &arr![Items::BUTTER]) }
            actor::Kind::BULL => { Tame::l(4, &s!("In the maze it remembers the fields"), &arr![Props::WHEAT, Props::CABBAGE]) }
            actor::Kind::MIMIC => { Tame::l(3, &s!("It has only ever wanted to be full of them"), &arr![Items::PESO]) }
            actor::Kind::WEAVER => { Tame::l(3, &s!("What usually ends in its web"), &arr![Items::CHITIN, Items::FEATHER]) }
            actor::Kind::SKITTER => { Tame::l(1, &s!("The hive lives on it"), &arr![Items::HONEY]) }
            actor::Kind::QUEEN => { Tame::l(5, &s!("Food for queens"), &arr![Items::ROYALJELLY]) }
            actor::Kind::WRAITH => { Tame::l(3, &s!("It gathers them on the graves it remembers"), &arr![Blocks::MOONBLOOM]) }
            actor::Kind::GARGOYLE => {
                Tame::l(3, &s!("Rain and old stone, that is all it has ever tasted"), &arr![Items::LIVINGSTONE, Blocks::SLATE])
            }
            actor::Kind::DRAGON => {
                Tame::l(5, &s!("It has heaps of gold, and never enough beef"), &arr![Meat::MEAT0 + 9, Meat::MEAT0 + 8])
            }
            actor::Kind::HOUND => { Tame::l(2, &s!("It guards a whole yard of them, and may not touch one"), &arr![Items::BONES]) }
            actor::Kind::LYNX => { Tame::l(3, &s!("It fishes through holes in the ice"), &arr![Items::FISH]) }
            actor::Kind::BARROW => { Tame::l(4, &s!("They grow in rings around old barrows"), &arr![Items::SHROOM]) }
            actor::Kind::COLOSSUS => { Tame::l(5, &s!("Young trees, to plant where it has slept"), &arr![Blocks::SAPLING]) }
            actor::Kind::TOLLKEEPER => { Tame::l(3, &s!("It has asked for them for three hundred years"), &arr![Items::PESO]) }
            actor::Kind::LICH => { Tame::l(5, &s!("Light that somebody else has lost"), &arr![Items::LUMINITE_GEM]) }
            actor::Kind::HAG => { Tame::l(3, &s!("She knows forty kinds, and likes them all"), &arr![Items::SHROOM]) }
            actor::Kind::SEXTON => {
                Tame::l(3, &s!("Nobody has brought flowers for a long time"), &arr![Blocks::FL_WHITE, Blocks::FL_RED])
            }
            actor::Kind::GUTTER => { Tame::l(1, &s!("It smells the bakery from the drain"), &arr![Items::BREAD]) }
            actor::Kind::WAX => { Tame::l(2, &s!("It was honeycomb once"), &arr![Blocks::COMB, Items::HONEY]) }
            actor::Kind::WIDOW => { Tame::l(3, &s!("It eats what it is made of"), &arr![Items::IRON_BAR]) }
            actor::Kind::SALT => { Tame::l(3, &s!("Fish, the way the cook on board made it"), &arr![Items::GRILLED_FISH, Items::FISH]) }
            actor::Kind::TOAD => { Tame::l(2, &s!("Beetles, the bigger the better"), &arr![Items::CHITIN, Items::JELLY]) }
            actor::Kind::BASILISK => {
                Tame::l(3, &s!("It licks the crystals in its den until they shine"), &arr![Blocks::CRYSTAL_CYAN, Blocks::CRYSTAL_PINK, Blocks::GLASS])
            }
            actor::Kind::DRAKE => {
                Tame::l(3, &s!("It takes the eggs of the pigeons in its tower"), &arr![Items::EGG, Items::FRIED_EGG])
            }
            actor::Kind::MANTICORE => { Tame::l(4, &s!("Goats, sheep, whatever slips on the rocks"), &arr![Meat::MEAT0, Meat::MEAT0 + 4]) }
            actor::Kind::HYDRA => { Tame::l(5, &s!("One for every head, and two for the quarrel"), &arr![Items::FISH]) }
            actor::Kind::MOON => {
                Tame::l(2, &s!("It sleeps among them, and drinks their light"), &arr![Blocks::MOONBLOOM, Blocks::GLOWFRUIT])
            }
            actor::Kind::PAL => {
                Tame::l(1, &s!("Anything from a kitchen where somebody is kind"), &arr![Items::PIE, Items::APPLE, Items::HONEY, Items::BREAD, Items::BERRIES])
            }
            _ => { Ref::NULL }
        }
    }
    /// Somebody who belongs to the hero, by a card or by kindness.
    pub fn own(a: &Ref<Actor>) -> bool {
        let mut m: Ref<Mob> = Default::default();
        a.is_a::<Pet>() || a.bind_to(&mut m) && !m.tame.peek().is_null()
    }
    pub fn love_1(m: &Ref<Mob>) -> Ref<Love> { Tame::love(m.kind.get()) }
    pub fn need(m: &Ref<Mob>) -> i32 {
        if !m.kin.peek().is_null() && !m.kin.peek().pal() { rt::names::max(1, min(Tame::love_1(m).times, 1
            + m.kin.peek().tier / 2)) } else { Tame::love_1(m).times }
    }
    /// How many loaves it takes: the greatest want more than one.
    pub fn doses(m: &Ref<Mob>) -> i32 { if !m.kin.peek().is_null() || m.max() < 90. { 1 } else if m.max() < 200. { 2 } else { 3 } }
    pub fn can(m: &Ref<Mob>) -> bool {
        !m.dead() && m.tame.peek().is_null() && !m.is_a::<Pet>() && m.kind.get() != actor::Kind::FOLK && m.kind.get() != actor::Kind::HERO
            && !Tame::love(m.kind.get()).is_null() && !m.called()
    }
    pub fn foods(l: &Ref<Love>) -> Str {
        let s: Text = Text::new();
        {
            let mut i: i32 = 0;
            while i < l.food.len() {
                s.append(&(if i == 0 { s!("") } else if i == l.food.len() - 1 { s!(" or ") } else { s!(", ") })).append(&Items::st().DEF[l.food[i]].clone().name);
                i += 1;
            }
        }
        s.to_str()
    }
    /// For the guide.
    pub fn guide(k: actor::Kind) -> Str {
        let l: Ref<Love> = Tame::love(k);
        if l.is_null() { Str::NULL } else { cat!(l.why, ". Asleep, it can be won with ", l.times, " x ", Tame::foods(&l), ".") }
    }
    // ------------------------------------------------------------ asleep
    /// A loaf of drowse bread reaches somebody.
    pub fn dose(g: &Ref<Game>, m: &Ref<Mob>) {
        if !Tame::can(m) || m.slumber() > 0. { return; }
        m.drowsy.add(1);
        g.sound.at(&s!("eat"), m.m.x(), m.m.y() + 0.5, m.m.z(), 0.8, 0.9);
        let n: i32 = Tame::doses(m);
        if m.drowsy.get() < n {
            m.set_webbed(rt::names::max(m.webbed(), 2.5));
            g.toast(&cat!(m.title(), " yawns. ", if n - m.drowsy.get() == 1 { s!("One more loaf") } else { cat!(n - m.drowsy.get(), " more loaves") },
                " will do it"));
            return;
        }
        m.drowsy.set(0);
        m.set_slumber(75.);
        m.set_fed_by(0);
        m.set_target(&m.set_last(&Ref::NULL));
        m.set_stun(0.);
        let mut f: Ref<Fiend> = Default::default();
        if m.bind_to(&mut f) { f.settle_down(); }
        g.goal(&s!("drowse"));
        let l: Ref<Love> = Tame::love_1(m);
        g.toast(&cat!(m.title(), " is asleep. Lay out what it loves: ", Tame::foods(&l), " (", Tame::need(m), ")"));
        g.sound.at(&s!("spell_soft"), m.m.x(), m.m.y() + 1., m.m.z(), 0.6, 0.7);
    }
    /// Loaves on the ground tempt everybody who is awake. True while somebody is on the way to one.
    pub fn tempted(m: &Ref<Mob>) -> bool {
        if !Tame::can(m) || m.slumber() > 0. || m.g.drops.is_empty() { return false; }
        let mut best: Ref<game::Drop> = Ref::NULL;
        let mut b: f64 = (if !m.target().is_null() { 7 } else { 11 }) as f64;
        for d in m.g.drops.look() {
            if d.s.peek().id.get() == Items::DROWSE {
                let q: f64 = hypot(d.x() - m.m.x(), d.z() - m.m.z()) + (d.y() - m.m.y()).abs() * 0.5;
                if q < b {
                    b = q;
                    best = d.clone();
                }
            }
        }
        if best.is_null() { return false; }
        let mut f: Ref<Fiend> = Default::default();
        if b < 1.5 + m.m.w() || hypot(best.x() - m.m.x(), best.z() - m.m.z()) < 1. + m.m.w() && m.bind_to(&mut f) && f.aloft.get() {
            if best.s.peek().n.dec() - 1 <= 0 { m.g.drops.remove(&best); }
            Tame::dose(&m.g, m);
            return true;
        }
        m.set_target(&Ref::NULL);
        m.set_goal(b);
        m.set_pause(0.);
        m.set_tx(best.x());
        m.set_tz(best.z());
        true
    }
    /// What [use] does with this creature now, or null.
    pub fn offer(m: &Ref<Mob>, held: i32) -> Str {
        if m.kind.get() == actor::Kind::FOLK { return Str::NULL; }
        if !m.tame.peek().is_null() {
            let l: Ref<Love> = Tame::love_1(m);
            for f in l.food.iter() {
                if f == held && m.hp() < m.max() { return cat!("feed ", m.name.get()); }
            }
            return if m.g.player.peek().crouch.get() {
                if m.tame.peek().stay.get() { cat!("ask ", m.name.get(), " to come along") } else { cat!("ask ", m.name.get(), " to wait here") }
            } else { cat!("pat ", m.name.get()) };
        }
        if m.slumber() <= 0. || !Tame::can(m) { return Str::NULL; }
        for f in Tame::love_1(m).food.iter() {
            if f == held { return cat!("feed ", m.title(), " (", m.fed_by(), " of ", Tame::need(m), ")"); }
        }
        cat!("it would like ", Tame::foods(&Tame::love_1(m)))
    }
    pub fn act(m: &Ref<Mob>, held: i32) {
        if m.kind.get() == actor::Kind::FOLK { return; }
        let g: Ref<Game> = m.g.clone();
        let p: Ref<Player> = g.player.get();
        let mut liked: bool = false;
        if held > 0 {
            for f in Tame::love_1(m).food.iter() { liked |= f == held; }
        }
        if !m.tame.peek().is_null() {
            if liked && m.hp() < m.max() {
                p.spend();
                m.set_hp(min(m.max(), m.hp() + m.max() * 0.6));
                g.sound.at(&s!("eat"), m.m.x(), m.m.y() + 0.5, m.m.z(), 0.8, 1.);
                Tame::hearts(m);
            } else if p.crouch.get() && m.horse.peek().is_null() {
                m.tame.peek().stay.set(!m.tame.peek().stay.get());
                m.set_hx(m.m.x());
                m.set_hy(m.m.y());
                m.set_hz(m.m.z());
                g.toast(&cat!(m.name.get(), if m.tame.peek().stay.get() { s!(" waits here") } else { s!(" comes along") }));
                if !m.tame.peek().stay.get() { g.pets.spare(m); }
            } else { m.pat(); }
            return;
        }
        if m.slumber() <= 0. { return; }
        if !liked {
            g.toast(&cat!("It turns away in its sleep. It would like ", Tame::foods(&Tame::love_1(m))));
            return;
        }
        p.spend();
        m.set_fed_by(m.fed_by() + 1);
        m.set_slumber(rt::names::max(m.slumber(), 40.));
        g.sound.at(&s!("eat"), m.m.x(), m.m.y() + 0.5, m.m.z(), 0.9, 0.9);
        Tame::hearts(m);
        p.a.act(Gesture::NOD);
        if m.fed_by() >= Tame::need(m) { g.pets.win(m); } else { g.toast(&cat!(m.title(), " chews in its sleep. ", Tame::need(m) - m.fed_by(), " more")); }
    }
    pub fn hearts(m: &Ref<Mob>) {
        for i in 0..9 {
            m.g.fx.add(m.g.fx.or(&s!("Heart"), Fx::STAR), m.m.x() + m.rnd.next_gaussian() * m.m.w() * 0.6, m.m.y() + m.m.h() + 0.1, m.m.z()
                + m.rnd.next_gaussian() * m.m.w() * 0.6, 0., 0.8, 0., 0.15, 0.9, 0xffff8ab0_u32 as i32, 4., -0.4, 1.);
        }
    }
    pub fn fights(&self) -> bool {
        self.m.kind.get().dmg.get() > 1. && (self.m.kin.peek().is_null() || !self.m.kin.peek().pal())
    }
    pub fn mind(&self) {
        let h: Ref<Actor> = self.m.g.player.peek().a.clone();
        let mut o: Ref<Mob> = Default::default();
        if !self.m.target().is_null() && (self.m.target().dead() || !(self.m.target().bind_to(&mut o) && o.fair()) || self.m.target().dist(&h) > 26.
            || self.m.dist(&h) > 30.) { self.m.set_target(&Ref::NULL); }
        if self.fights() && self.m.target().is_null() && !h.dead() && !self.stay.get() {
            let mut best: f64 = 17.;
            for o in self.m.g.mobs.look() {
                if *o != self.m && o.engaged() && o.dist(self.m.up_to::<Actor>()) < best && o.dist(&h) < 20. {
                    best = o.dist(self.m.up_to::<Actor>());
                    self.m.set_target(o.up_to::<Actor>());
                }
            }
        }
        if self.m.target().is_null() && self.m.hurt_by() > 5. {
            self.m.set_hp(min(self.m.max(), self.m.hp() + self.m.max() * 0.012));
            self.m.set_last(&Ref::NULL);
        }
        self.m.asleep_now(false);
        let mut o: Ref<Mob> = Default::default();
        if self.stay.get() && self.m.target().is_null() && self.m.last().bind_to(&mut o) && o.fair() && self.fights() { self.m.set_target(o.up_to::<Actor>()); }
    }
    pub fn intent(&self, dt: f64, run: f64) -> Arr<f64> {
        let h: Ref<Actor> = self.m.g.player.peek().a.clone();
        let d: f64 = self.m.dist(&h);
        let pace: f64 = hypot(h.m.vx(), h.m.vz());
        let still: Arr<f64> = arr![0., 0., f64::NAN];
        if self.m.kind.get() == actor::Kind::FOLK {
            if self.m.g.talking.get() == self.m {
                still.set(2, self.m.yaw_to(h.m.x(), h.m.z()));
                return still;
            }
            if !self.m.target().is_null() && self.m.tool.peek().is_null() { Tame::arm(&self.m); } else if self.m.target().is_null()
                && !self.m.tool.peek().is_null() && self.m.hurt_by() > 4. { self.m.hold(&Ref::NULL); }
        }
        self.bring(dt, d);
        if !self.m.target().is_null() { return self.m.fight(dt, run); }
        if self.stay.get() {
            let e: f64 = hypot(self.m.hx() - self.m.m.x(), self.m.hz() - self.m.m.z());
            self.stroll_t.sub(dt);
            if self.stroll_t.get() < 0. {
                self.stroll_t.set(4. + self.m.rnd.next_double() * 8.);
                let a: f64 = self.m.rnd.next_double() * 6.283;
                let r: f64 = 1. + self.m.rnd.next_double() * 4.;
                self.sx.set(self.m.hx() + a.sin() * r);
                self.sz.set(self.m.hz() + a.cos() * r);
            }
            let q: f64 = hypot(self.sx.get() - self.m.m.x(), self.sz.get() - self.m.m.z());
            return if e > 7. { self.towards(self.m.hx(), self.m.hz(), self.m.kind.get().walk.get() * 1.5, e, dt) } else if q > 0.6
                && self.stroll_t.get() > 2. { self.towards(self.sx.get(), self.sz.get(), self.m.kind.get().walk.get(), q, dt) } else { still.clone() };
        }
        self.lost.set(if d > 14. || d > 5. && self.m.stuck() > 0.5 { self.lost.get() + dt } else { rt::names::max(0., self.lost.get() - dt) });
        if d > 30. || self.lost.get() > 3.5 {
            self.beside();
            return still;
        }
        let near: f64 = 2.4 + self.m.m.w() * 1.5;
        if d > near + 1.6 || pace > 1. && d > near {
            return self.towards(h.m.x(), h.m.z(), if d > 7. { rt::names::max(run, pace + 1.6) } else { rt::names::max(pace * 1.02,
                self.m.kind.get().walk.get() * 1.5) }, d - near * 0.8, dt);
        }
        self.stroll_t.sub(dt);
        if self.stroll_t.get() < 0. {
            self.stroll_t.set(3. + self.m.rnd.next_double() * 6.);
            let a: f64 = self.m.rnd.next_double() * 6.283;
            let r: f64 = near + self.m.rnd.next_double() * 1.5;
            self.sx.set(h.m.x() + a.sin() * r);
            self.sz.set(h.m.z() + a.cos() * r);
        }
        let e: f64 = hypot(self.sx.get() - self.m.m.x(), self.sz.get() - self.m.m.z());
        if e > 0.6 && self.stroll_t.get() > 1.4 && e < 6. { return self.towards(self.sx.get(), self.sz.get(), self.m.kind.get().walk.get(), e, dt); }
        self.m.set_pause(rt::names::max(self.m.pause(), 0.5));
        still.set(2, if self.stroll_t.get() < 1.4 { self.m.yaw_to(h.m.x(), h.m.z()) } else { f64::NAN });
        still
    }
    pub fn arm(m: &Ref<Mob>) {
        m.hold(&items::Tool::new(if m.lizard() >= 0 {
            arr![items::Type::HAMMER, items::Type::DAGGERS, items::Type::SPEAR, items::Type::AXE, items::Type::STAFF][m.lizard()]
        } else {
            arr![items::Type::SWORD, items::Type::SPEAR, items::Type::AXE, items::Type::MACE][floor_mod_l(m.npc_key(), 4) as i32]
        }, 3, 1, 0));
    }
    /// Would this person leave home for the hero? Null when they would, else what they say.
    pub fn refuse(m: &Ref<Mob>) -> Str {
        let j: Job = m.job();
        if j == Job::GUARD || j == Job::RULER || j == Job::ELDER { return s!("I am needed here. But I will tell people you asked."); }
        if m.trust() < 2. && !m.g.creative.get() { s!("I go with people I know. Trade with me, or help me, and ask again.") } else { Str::NULL }
    }
    pub fn askable(m: &Ref<Mob>) -> bool {
        m.kind.get() == actor::Kind::FOLK && !m.life.peek().is_null() && m.job() != Job::CHILD && m.trust() >= 0.
    }
    pub fn towards(&self, x: f64, z: f64, speed: f64, left: f64, dt: f64) -> Arr<f64> {
        let mut dx: f64 = x - self.m.m.x();
        let mut dz: f64 = z - self.m.m.z();
        let l: f64 = hypot(dx, dz) + 1e-6;
        let s: f64 = min(speed, rt::names::max(0.6, left * 3.));
        dx /= l;
        dz /= l;
        self.round.sub(dt);
        if self.round.get() > 0. {
            let c: f64 = self.turn.get().cos();
            let q: f64 = self.turn.get().sin();
            let o: f64 = dx;
            dx = dx * c - dz * q;
            dz = o * q + dz * c;
        } else if self.m.stuck() > 0.4 {
            self.round.set(0.6 + self.tries.get() as f64 * 0.2);
            self.turn.set(if self.tries.inc() % 2 == 0 { 1.25 } else { -1.25 });
            self.m.set_stuck(0.);
            if self.tries.get() > 5 {
                self.tries.set(0);
                self.lost.set(9.);
            }
        } else if self.round.get() < -4. { self.tries.set(0); }
        arr![dx * s, dz * s, f64::NAN]
    }
    /// Appears next to the hero.
    pub fn beside(&self) {
        let g: Ref<Game> = self.m.g.clone();
        let h: Ref<Actor> = g.player.peek().a.clone();
        self.lost.set(0.);
        self.m.set_stuck(0.);
        for i in 0_i32..24 {
            let a: f64 = h.yaw() + PI + self.m.rnd.next_gaussian() * (0.5 + i as f64 * 0.1);
            let r: f64 = 1.8 + self.m.m.w() + self.m.rnd.next_double() * 1.6 + i as f64 * 0.05;
            let x: f64 = h.m.x() + a.sin() * r;
            let z: f64 = h.m.z() + a.cos() * r;
            let y: f64 = g.world.peek().floor(x, h.m.y() + 1.9, z);
            if (y - h.m.y()).abs() > 2.2 || !self.m.m.free_3(x, y + 0.06, z) || g.space.peek().medium(x, y + 0.2, z) == 2 { continue; }
            self.m.m.set_x(x);
            self.m.m.set_y(y + 0.06);
            self.m.m.set_z(z);
            self.m.m.set_vx(self.m.m.set_vy(self.m.m.set_vz(0.)));
            self.m.m.set_fell(0.);
            self.m.set_yaw(self.m.yaw_to(h.m.x(), h.m.z()));
            g.fx.burst(Fx::STAR, 16, x, y + self.m.m.h() * 0.5, z, 0.3, 1.4, 0.14, 0.7, 0xffffd0e4_u32 as i32, 4., -0.4);
            return;
        }
    }
    /// What it finds on the way, for the one who feeds it.
    pub fn find(m: &Ref<Mob>) -> i32 {
        if !m.kin.peek().is_null() && m.kin.peek().pal() { m.kin.peek().gift } else {
            match m.kind.get() {
                actor::Kind::SHEEP => { Blocks::WOOL }
                actor::Kind::HEN => { Items::EGG }
                actor::Kind::COW => { Items::BUTTER }
                actor::Kind::PIG | actor::Kind::HAG | actor::Kind::TOAD | actor::Kind::BARROW => { Items::SHROOM }
                actor::Kind::BEAR | actor::Kind::SKITTER => { Items::HONEY }
                actor::Kind::GATOR | actor::Kind::SALT => { Items::FISH }
                actor::Kind::WEAVER | actor::Kind::MOON => { Items::SILK }
                actor::Kind::GLOB => { Items::JELLY }
                actor::Kind::GOLEM => { Items::RAW_IRON }
                actor::Kind::COLOSSUS => { Items::AMBER_GEM }
                actor::Kind::WAX => { Props::CANDLES }
                actor::Kind::GUTTER | actor::Kind::MIMIC | actor::Kind::TOLLKEEPER => { Items::PESO }
                actor::Kind::HOUND | actor::Kind::BONELING | actor::Kind::SEXTON => { Items::BONES }
                _ => { 0 }
            }
        }
    }
    pub fn bring(&self, dt: f64, d: f64) {
        let id: i32 = Tame::find(&self.m);
        self.job.sub(dt);
        if id == 0 || self.job.get() > 0. || d > 12. || self.m.g.fighting() || !self.m.m.ground() { return; }
        self.job.set(200. + self.m.rnd.next_double() * 160.);
        self.m.g.drop_(&items::Stack::new_2(id, if id == Items::PESO { 2 + self.m.rnd.next_int_below(6) } else { 1 }), self.m.m.x(), self.m.m.y() + 0.4,
            self.m.m.z(), 0., 2.6, 0.);
        self.m.g.sound.at(&self.m.voice(false), self.m.m.x(), self.m.m.y() + 0.5, self.m.m.z(), 0.7, 1.2);
        if self.m.g.done.add(s!("gift")) { self.m.g.toast(&cat!(self.m.name.get(), " has found something for you")); }
    }
    pub fn kind(m: &Ref<Mob>) -> Str {
        if !m.horse.peek().is_null() && m.horse.peek().young() { return s!("Foal"); }
        if m.kind.get() == actor::Kind::FOLK { m.job().title.clone() } else if !m.kin.peek().is_null() { m.kin.get().name.clone() } else { Facts::pretty(m.kind.get()) }
    }
}

/// What a kind loves: items that will do, the first is the one in the guide; how often, and why.
#[derive(Default)]
#[repr(C)]
pub struct Love {
    pub food: Arr<i32>,
    pub times: i32,
    pub why: Str,
}
impl rt::Obj for Love {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 400, name: "hp.Tame$Love", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.food, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.food, &o.food) && rt::Key::same(&self.times, &o.times) && rt::Key::same(&self.why, &o.why))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.food)), rt::Key::hash(&self.times)), rt::Key::hash(&self.why)))
    }
}
#[allow(dead_code)]
impl Love {
    pub fn new(food: &Arr<i32>, times: i32, why: &Str) -> Ref<Love> { Ref::new(Love { food: food.clone(), times, why: why.clone() }) }
}

// ------------------------------------------------------------ all of them
/// Everybody the hero has won over, whether near, waiting somewhere or on the way back.
#[derive(Default)]
#[repr(C)]
pub struct All {
    pub g: Fin<Ref<Game>>,
    pub list: Fin<List<Ref<Mob>>>,
    pub away: Fin<Map<Ref<Mob>, f64>>,
}
impl rt::Obj for All {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 401, name: "hp.Tame$All", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.list, to);
        rt::cycles::see(&self.away, to);
    }
}
#[allow(dead_code)]
impl All {
    pub const WITH: i32 = 4;
    pub fn new(g: &Ref<Game>) -> Ref<All> {
        let it = Ref::<All>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.list, List::new());
        Fin::init(&self.away, Map::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.list.clear();
        self.away.clear();
    }
    pub fn win(&self, m: &Ref<Mob>) {
        m.set_slumber(0.);
        m.tame.set(Tame::new(m));
        if !m.place.peek().is_null() {
            self.g.places.fallen(m);
            m.place.set(Ref::NULL);
            m.set_lord(false);
        }
        m.den.set(Ref::NULL);
        m.set_role(0);
        m.set_might(min(m.might(), 1.));
        if m.name.peek().is_null() || !(m.kind.get() == actor::Kind::DRAGON) { m.name.set(Mob::st().NAMES[m.rnd.next_int_below(Mob::st().NAMES.len())].clone()); }
        let mut f: Ref<Fiend> = Default::default();
        if m.bind_to(&mut f) { f.gentle(); }
        m.set_hp(rt::names::max(m.hp(), m.max() * 0.6));
        m.set_target(&m.set_last(&Ref::NULL));
        if !m.horse.peek().is_null() {
            m.set_hx(m.x());
            m.set_hy(m.y());
            m.set_hz(m.z());
        }
        self.list.add(m.clone());
        self.spare(m);
        Tame::hearts(m);
        self.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + m.m.h(), m.m.z(), 0.8, 1.2);
        self.g.hud.banner(m.name.peek(), &cat!("The ", Tame::kind(m).to_lower_case(), " is your friend now"));
        self.g.goal(&s!("tamed"));
        self.g.player.peek().growth.gain((20 + (m.max() * 0.4) as i32) as f64);
        self.g.player.peek().a.feel(face::Feel::JOY, 3.);
    }
    /// Somebody from a village leaves home and comes along.
    pub fn join(&self, m: &Ref<Mob>) {
        self.g.lost_folk.put_quiet(m.npc_key(), i32::MAX);
        if !m.life.peek().is_null() { m.life.peek().slot.set(Arr::NULL); }
        m.stand();
        m.life.set(Ref::NULL);
        m.tame.set(Tame::new(m));
        m.set_max(rt::names::max(m.max(), 80.));
        m.set_hp(m.max());
        m.set_target(&m.set_last(&Ref::NULL));
        m.set_trust(rt::names::max(m.trust(), 5.));
        self.list.add(m.clone());
        self.spare(m);
        Tame::hearts(m);
        m.act(Gesture::CHEER);
        self.g.hud.banner(m.name.peek(), &cat!("The ", m.job().title.to_lower_case(), " comes along with you"));
        self.g.goal(&s!("tamed"));
        self.g.player.peek().growth.gain(40.);
        self.g.choir.hurry();
    }
    /// And goes back to the old life.
    pub fn home(&self, m: &Ref<Mob>) {
        self.list.remove(m);
        self.g.lost_folk.remove(&m.npc_key());
        self.g.mobs.remove(m);
        self.g.fx.burst(Fx::STAR, 14, m.m.x(), m.m.y() + 1., m.m.z(), 0.3, 1.4, 0.14, 0.7, 0xffffd0e4_u32 as i32, 4., -0.4);
        self.g.toast(&cat!(m.name.get(), " goes home"));
    }
    /// Only so many can come along: the one who has walked longest waits.
    pub fn spare(&self, m: &Ref<Mob>) {
        let mut n: i32 = 0;
        for o in self.list.look() {
            if !o.tame.peek().stay.get() { n += 1; }
        }
        if n > All::WITH {
            for o in self.list.look() {
                if *o != *m && !o.tame.peek().stay.get() {
                    o.tame.peek().stay.set(true);
                    o.set_hx(o.m.x());
                    o.set_hy(o.m.y());
                    o.set_hz(o.m.z());
                    self.g.toast(&cat!(o.name.get(), " waits here: ", All::WITH, " can come along at a time"));
                    break;
                }
            }
        }
    }
    pub fn update(&self, dt: f64) {
        for m in self.list.look() {
            if !m.horse.peek().is_null() { m.horse.peek().tick(m, dt); }
        }
        for m in self.list.iter() {
            if m.dead() {
                if m.die_age() > 4. && !self.away.contains_key(&m) {
                    self.away.put_quiet(m.clone(), 90.);
                    self.g.toast(&cat!(m.name.get(), " is hurt, and will come back when it has slept"));
                }
            } else if !self.g.mobs.contains(&m) {
                if !m.tame.peek().stay.get() || hypot(m.m.x() - self.g.player.peek().a.m.x(), m.m.z() - self.g.player.peek().a.m.z()) < 90. {
                    self.g.mobs.add(m.clone());
                    if !m.tame.peek().stay.get() { m.tame.peek().beside(); }
                }
            }
        }
        for e in self.away.entries().iter() { e.set_value(e.get_value() - dt); }
        for m in List::copy_all(&self.away.keys()).iter() {
            if self.away.get(&m).unwrap_or_else(|| rt::shared::null()) < 0. && self.g.world.peek().ready(self.g.player.peek().a.m.x(),
                self.g.player.peek().a.m.z()) {
                self.away.remove(&m);
                self.g.mobs.remove(&m);
                self.list.remove(&m);
                let n: Ref<Mob> = if m.kind.get() == actor::Kind::FOLK {
                    self.person(m.trade.get(), m.seed.get(), m.npc_key(), &m.name.get(), m.max(), m.max() * 0.6, false, self.g.player.peek().a.m.x(),
                        self.g.player.peek().a.m.y(), self.g.player.peek().a.m.z())
                } else {
                    self.make(m.kind.get(), &m.kin.get(), &m.name.get(), m.scale(), m.tint_a.get(), m.tint_b.get(), m.max(), m.max() * 0.6, false,
                        self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y(), self.g.player.peek().a.m.z())
                };
                if !m.horse.peek().is_null() {
                    n.horse.set(m.horse.get());
                    n.horse.peek().busy.set(false);
                }
                let mut a: Ref<Fiend> = Default::default();
                let mut b: Ref<Fiend> = Default::default();
                if n.bind_to(&mut a) && m.bind_to(&mut b) { a.like(&b); }
                self.list.add(n.clone());
                self.g.mobs.add(n.clone());
                if n.horse.peek().is_null() { n.tame.peek().beside(); } else {
                    n.m.set_x(n.set_hx(m.hx()));
                    n.m.set_y(n.set_hy(m.hy()));
                    n.m.set_z(n.set_hz(m.hz()));
                }
                self.g.toast(&cat!(m.name.get(), if n.horse.peek().is_null() { s!(" has found its way back to you") } else { s!(" has returned to its resting place") }));
            }
        }
    }
    pub fn person(&self, j: Job, seed: i32, key: i64, name: &Str, max: f64, hp: f64, stay: bool, x: f64, y: f64, z: f64) -> Ref<Mob> {
        let m: Ref<Mob> = Mob::new(&self.g, actor::Kind::FOLK, x, y, z);
        m.set_npc_key(key);
        m.folk(j, seed);
        m.name.set(name.clone());
        m.set_max(max);
        m.set_hp(hp);
        m.set_trust(5.);
        m.tame.set(Tame::new(&m));
        m.tame.peek().stay.set(stay);
        self.g.lost_folk.put_quiet(key, i32::MAX);
        m
    }
    pub fn make(&self, k: actor::Kind, kin: &Ref<kin::One>, name: &Str, mut scale: f64, a: i32, b: i32, max: f64, hp: f64, stay: bool, x: f64, y: f64,
        z: f64) -> Ref<Mob> {
        let m: Ref<Mob> = Mob::of(&self.g, k, x, y, z);
        if !kin.is_null() {
            m.kin(kin);
            if !kin.pal() {
                let own: f64 = Kin::grown(&self.g.cast, kin);
                scale = rt::names::max(own * 0.94, min(own * 1.06, scale));
            }
        } else if m.horse.peek().is_null() && scale < m.scale() * 0.8 {
            // a pet from before its kind grew
            scale = m.scale();
        }
        m.name.set(name.clone());
        m.set_scale(scale);
        m.m.set_w(Kin::fits(m.wide(), m.wide() * scale, 0.85));
        m.m.set_h(Kin::fits(m.high(), m.high() * scale, 2.75));
        m.set_max(max);
        m.set_hp(hp);
        m.tame.set(Tame::new(&m));
        m.tame.peek().stay.set(!m.horse.peek().is_null() || stay);
        let mut f: Ref<Fiend> = Default::default();
        if m.bind_to(&mut f) {
            f.gentle();
            f.coat_2(a, b);
        } else {
            m.tint_a.set(a);
            m.tint_b.set(b);
        }
        m
    }
    pub fn save(&self, dir: &Path) {
        let t: Path = dir.resolve(&s!("pets.tmp"));
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::create(&t);
                let end = attempt(|| -> Flow<()> {
                    o.write_int(0x48505031);
                    o.write_int(self.list.size());
                    for m in self.list.look() {
                        o.write_int(m.kind.get().ordinal());
                        o.write_utf(&(if m.kind.get() == actor::Kind::FOLK { cat!(m.trade.get().name(), " ", m.seed.get(), " ",
                            m.npc_key()) } else if m.kin.peek().is_null() { s!("") } else { m.kin.get().name.clone() }));
                        o.write_utf(&m.name.get());
                        o.write_double(m.scale());
                        let mut f: Ref<Fiend> = Default::default();
                        o.write_int(if m.bind_to(&mut f) { f.coat(0) } else { m.tint_a.get() });
                        let mut f: Ref<Fiend> = Default::default();
                        o.write_int(if m.bind_to(&mut f) { f.coat(1) } else { m.tint_b.get() });
                        let mut f: Ref<Fiend> = Default::default();
                        o.write_int(if m.bind_to(&mut f) { f.breath.get().ordinal() } else { 0 });
                        o.write_double(m.max());
                        o.write_double(if m.dead() { m.max() * 0.5 } else { m.hp() });
                        o.write_boolean(m.tame.peek().stay.get());
                        let p: Arr<f64> = arr![m.m.x(), m.m.y(), m.m.z(), m.hx(), m.hy(), m.hz()];
                        for v in p.iter() { o.write_double(v); }
                    }
                    Horse::save(&self.list, &o);
                    #[allow(unreachable_code)] Flow::On
                });
                o.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Files::replace(&t, &dir.resolve(&s!("pets.dat")));
    }
    pub fn load(&self, dir: &Path) {
        self.clear();
        let f: Path = dir.resolve(&s!("pets.dat"));
        if !Files::is_regular_file(&f) { return; }
        {
            let end = attempt(|| -> Flow<()> {
                let i: Input = Input::open(&f);
                let end = attempt(|| -> Flow<()> {
                    if i.read_int() != 0x48505031 { Ex::text(ExKind::Io, &s!("not a list of pets")).throw(); }
                    for n in (1..=i.read_int()).rev() {
                        let k: i32 = i.read_int();
                        let kin: Str = i.read_utf();
                        let name: Str = i.read_utf();
                        let scale: f64 = i.read_double();
                        let a: i32 = i.read_int();
                        let b: i32 = i.read_int();
                        let br: i32 = i.read_int();
                        let max: f64 = i.read_double();
                        let hp: f64 = i.read_double();
                        let stay: bool = i.read_boolean();
                        let p: Arr<f64> = Arr::<f64>::new(6);
                        for q in 0..6 { p.set(q, i.read_double()); }
                        if k < 0 || k >= actor::Kind::values().len() { continue; }
                        let who: Arr<Str> = if k == actor::Kind::FOLK.ordinal() { kin.split(&s!(" ")) } else { Arr::NULL };
                        let m: Ref<Mob> = if !who.is_null() {
                            self.person(Job::value_of(&who[0]), parse_int(&who[1].clone()), parse_long(&who[2].clone()), &name, max, hp, stay, p[0], p[1], p[2])
                        } else {
                            self.make(actor::Kind::values()[k], &Kin::of(&kin), &name, scale, a, b, max, hp, stay, p[0], p[1], p[2])
                        };
                        m.set_hx(p[3]);
                        m.set_hy(p[4]);
                        m.set_hz(p[5]);
                        if !m.horse.peek().is_null() && !stay {
                            m.set_hx(m.x());
                            m.set_hy(m.y());
                            m.set_hz(m.z());
                        }
                        let mut z: Ref<Fiend> = Default::default();
                        if m.bind_to(&mut z) { z.breath.set(fiend::Breath::values()[floor_mod(br, 4)]); }
                        self.list.add(m.clone());
                    }
                    Horse::load(&self.list, &i);
                    #[allow(unreachable_code)] Flow::On
                });
                i.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("could not read the pets"), &e); }
                Err(e) => e.throw(),
            }
        }
    }
}

