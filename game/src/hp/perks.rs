#[allow(unused_imports)]
use crate::prelude::*;

#[path = "veil.rs"]
mod veil;

/// The cards the hero owns and everything they do. Plain bonuses are summed up; special effects are called from fights, kills, dodges and so on.
#[derive(Default)]
#[repr(C)]
pub struct Perks {
    pub g: Fin<Ref<Game>>,
    pub rnd: Fin<Random>,
    /// Copies of every card.
    pub n: Fin<Arr<i32>>,
    /// The cards the hero carries, in the order they were found, at most places() of them.
    pub slots: Fin<List<Perk>>,
    /// Cards put aside: they do nothing until there is a place for them again.
    pub box_: Fin<List<Perk>>,
    pub spare: Fin<Arr<i32>>,
    pub raised: Fin<Arr<i32>>,
    pub sum: Fin<Arr<f64>>,
    pub offer: Var<Arr<Perk>>,
    /// The ability used with X and the seconds each one still rests; the guardian who stands by the hero.
    pub art: Var<Perk>,
    pub guardian: Var<Perk>,
    pub rest: Fin<Arr<f64>>,
    pub blows: Var<i32>,
    pub bullets: Var<i32>,
    pub spells: Var<i32>,
    pub risen: Var<i32>,
    pub counter: Var<f64>,
    pub runic: Var<f64>,
    pub perfect: Var<f64>,
    pub cry: Var<f64>,
    pub fast: Var<f64>,
    pub wind_rest: Var<f64>,
    pub hide: Var<f64>,
    pub dash: Var<f64>,
    pub spring: Var<f64>,
    pub dash_x: Var<f64>,
    pub dash_z: Var<f64>,
    pub well: Fin<Arr<f64>>,
    pub dashed: Fin<Set<Ref<Mob>>>,
    pub blades: Fin<List<Arr<f64>>>,
    pub prey: Fin<List<Ref<Mob>>>,
    pub pets: Fin<Map<Perk, Ref<Pet>>>,
    pub away: Fin<Map<Perk, f64>>,
    pub spirit: Fin<Ref<Spirit>>,
    /// Potions at work count like cards.
    pub lore: Var<Ref<Lore>>,
    /// Ores and chests the hero can sense.
    pub ores: Fin<List<Arr<f64>>>,
    pub chests: Fin<List<Arr<f64>>>,
    pub found: Fin<List<Arr<f64>>>,
    pub slice: Var<i32>,
    pub sense_t: Var<f64>,
    pub moth_x: Var<f64>,
    pub moth_y: Var<f64>,
    pub moth_z: Var<f64>,
    pub moth_on: Var<f64>,
    pub lines: Fin<List<Arr<f64>>>,
}
impl rt::Obj for Perks {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 335, name: "hp.Perks", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.n, to);
        rt::cycles::see(&self.slots, to);
        rt::cycles::see(&self.box_, to);
        rt::cycles::see(&self.spare, to);
        rt::cycles::see(&self.raised, to);
        rt::cycles::see(&self.sum, to);
        rt::cycles::see(&self.offer, to);
        rt::cycles::see(&self.art, to);
        rt::cycles::see(&self.guardian, to);
        rt::cycles::see(&self.rest, to);
        rt::cycles::see(&self.well, to);
        rt::cycles::see(&self.dashed, to);
        rt::cycles::see(&self.blades, to);
        rt::cycles::see(&self.prey, to);
        rt::cycles::see(&self.pets, to);
        rt::cycles::see(&self.away, to);
        rt::cycles::see(&self.spirit, to);
        rt::cycles::see(&self.lore, to);
        rt::cycles::see(&self.ores, to);
        rt::cycles::see(&self.chests, to);
        rt::cycles::see(&self.found, to);
        rt::cycles::see(&self.lines, to);
    }
}
/// What all of `Perks` share.
#[derive(Default)]
pub struct PerksStatics {
    // ------------------------------------------------------------ choosing
    pub ODDS: Fin<Arr<f64>>,
    pub BLADE: Fin<Ref<items::Tool>>,
}
static PERKS_STATICS: rt::shared::Statics<PerksStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Perks {
    /// Cards for the five skills turn up more often than others, so that every hero can go on learning.
    pub const LEARN: f64 = 2.6;
    #[inline]
    pub fn st() -> &'static PerksStatics { PERKS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PerksStatics) {
        Fin::init(&st.ODDS, arr![42., 28., 17., 9., 4.]);
        Fin::init(&st.BLADE, items::Tool::new(items::Type::SWORD, 3, 3, 0));
    }
    pub fn new(g: &Ref<Game>) -> Ref<Perks> {
        let it = Ref::<Perks>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.rnd, Random::fresh());
        Fin::init(&self.n, Arr::<i32>::new(Perk::st().ALL.len()));
        Fin::init(&self.slots, List::new());
        Fin::init(&self.box_, List::new());
        Fin::init(&self.spare, Arr::<i32>::new(Perk::st().ALL.len()));
        Fin::init(&self.raised, Arr::<i32>::new(5));
        Fin::init(&self.sum, Arr::<f64>::new(perk::Bonus::values().len()));
        Fin::init(&self.rest, Arr::<f64>::new(Perk::st().ALL.len()));
        self.risen.set(-9);
        Fin::init(&self.well, Arr::<f64>::new(3));
        Fin::init(&self.dashed, Set::new());
        Fin::init(&self.blades, List::new());
        Fin::init(&self.prey, List::new());
        Fin::init(&self.pets, Map::sorted());
        Fin::init(&self.away, Map::sorted());
        Fin::init(&self.ores, List::new());
        Fin::init(&self.chests, List::new());
        Fin::init(&self.found, List::new());
        Fin::init(&self.lines, List::new());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.spirit, Spirit::new(g, &me(self)));
    }
    /// How many different cards can be carried at a level.
    pub fn set_places(level: i32) -> i32 {
        if level >= 50 { 30 } else if level >= 35 { 25 } else if level >= 25 { 20 } else if level >= 15 { 15 } else { 10 }
    }
    /// The level that opens a place.
    pub fn opens(place: i32) -> i32 {
        for l in 1..=Growth::MAX {
            if Perks::set_places(l) > place { return l; }
        }
        Growth::MAX
    }
    pub fn places(&self) -> i32 {
        if self.g.creative.get() { Perk::SLOTS } else { Perks::set_places(self.g.player.peek().growth.level.get()) }
    }
    /// Copies the hero owns, carried or put aside.
    pub fn all(&self, p: Perk) -> i32 { self.n(p) + self.spare[p.ordinal()] }
    /// What the cards add to a skill.
    pub fn raised(&self, skill: i32) -> i32 { self.raised[skill] }
    pub fn n(&self, p: Perk) -> i32 { self.n[p.ordinal()] }
    pub fn has(&self, p: Perk) -> bool { self.n[p.ordinal()] > 0 }
    /// Cards and potions together.
    pub fn of(&self, b: perk::Bonus) -> f64 {
        self.sum[b.ordinal()] + (if self.lore.peek().is_null() { 0. } else { self.lore.peek().of(b) })
            + (if self.g.player.peek().is_null() { 0. } else { self.g.player.peek().trinkets.of(b) })
    }
    /// Factor for something the bonus makes smaller, never below a fifth.
    pub fn less(&self, b: perk::Bonus) -> f64 { max(0.2, 1. - self.of(b)) }
    pub fn roll(&self, percent: f64) -> bool { self.rnd.next_double() * 100. < percent }
    pub fn me_(&self) -> Ref<Actor> { self.g.player.peek().a.clone() }
    /// The three cards of this level-up. They stay the same until one is taken.
    pub fn offer(&self) -> Arr<Perk> {
        if !self.offer.peek().is_null() { return self.offer.get(); }
        let pool: List<Perk> = List::new();
        for p in Perk::st().ALL.iter() {
            if self.all(p) < p.most.get() { pool.add(p); }
        }
        let full: bool = self.slots.size() >= self.places();
        let out: List<Perk> = List::new();
        let luck: f64 = max(0., self.g.player.peek().luck());
        while out.size() < 3 && !pool.is_empty() {
            let mut all: f64 = 0.;
            let w: Arr<f64> = Arr::<f64>::new(pool.size());
            let many: Arr<i32> = Arr::<i32>::new(5);
            for p in pool.iter() { many.add(p.rarity.get().ordinal(), 1); }
            for i in 0..w.len() {
                let p: Perk = pool.get(i);
                let r: i32 = p.rarity.get().ordinal();
                w.set(i, Perks::st().ODDS[r] * (1. + luck * 0.18 * r as f64) / many[r] as f64 * (if self.has(p) { if full { 3. } else { 1.5 } } else { 1. }) * (if p.way.get() == perk::Way::SKILL { Perks::LEARN } else { 1. }));
                for q in out.iter() {
                    if q.way.get() == p.way.get() { w.mul(i, 0.35); }
                }
                all += w[i];
            }
            let mut k: f64 = self.rnd.next_double() * all;
            let mut i: i32 = 0;
            while i < w.len() - 1 && ({ k -= w[i]; k }) > 0. { i += 1; }
            out.add(pool.remove_at(i));
        }
        self.offer.put(out.to_arr())
    }
    /// Lays every card down again.
    pub fn forget(&self) {
        self.clear();
        self.n.fill(0);
        self.spare.fill(0);
        self.slots.clear();
        self.box_.clear();
        self.art.set(self.guardian.put(Perk::NULL));
        self.offer.set(Arr::NULL);
        self.rest.fill(0.);
        self.away.clear();
        self.blades.clear();
        self.lines.clear();
        self.hide.set(self.dash.put(self.spring.put(0.)));
        self.count();
        self.g.player.peek().limits();
    }
    /// Takes a card.
    pub fn take(&self, p: Perk) {
        self.offer.set(Arr::NULL);
        self.give(p);
    }
    /// Equip or rank up a Creative card. Existing stored stacks come first.
    pub fn catalogue(&self, p: Perk, remove: bool) -> bool {
        if !self.g.creative.get() { return false; }
        if remove {
            if self.all(p) == 0 { return false; }
            self.lose(p);
        } else {
            if !self.has(p) && self.slots.size() >= self.places() {
                self.g.toast(&s!("Remove a card first"));
                return false;
            }
            if self.spare[p.ordinal()] > 0 { return self.raise(p); }
            if self.all(p) >= p.most.get() {
                self.g.toast(&s!("Already at maximum rank"));
                return false;
            }
            self.give(p);
        }
        true
    }
    pub fn give(&self, p: Perk) {
        if self.all(p) >= p.most.get() { return; }
        if !self.has(p) && (self.spare[p.ordinal()] > 0 || self.slots.size() >= self.places()) {
            if self.spare.inc(p.ordinal()) == 0 { self.box_.add(p); }
            return;
        }
        if !self.has(p) { self.slots.add(p); }
        self.n.add(p.ordinal(), 1);
        if p.way.get() == perk::Way::ART && self.art.get().is_null() { self.art.set(p); }
        if p.way.get() == perk::Way::SPIRIT {
            self.guardian.set(p);
            self.spirit.greet();
        }
        if p == Perk::HUNTER || p.way.get() == perk::Way::PET { self.away.remove(&p); }
        self.count();
        self.g.player.peek().limits();
    }
    /// Puts a card aside with all its copies.
    pub fn lay(&self, p: Perk) {
        if !self.has(p) { return; }
        self.spare.set(p.ordinal(), self.n(p));
        if !self.box_.contains(&p) { self.box_.add(p); }
        self.gone(p);
    }
    pub fn gone(&self, p: Perk) {
        self.n.set(p.ordinal(), 0);
        self.slots.remove(&p);
        let q: Ref<Pet> = self.pets.remove(&p);
        if !q.is_null() { self.send(&q); }
        if self.art.get() == p {
            self.art.set(Perk::NULL);
            self.art.set(self.next(perk::Way::ART, Perk::NULL));
        }
        if self.guardian.get() == p {
            self.guardian.set(Perk::NULL);
            self.guardian.set(self.next(perk::Way::SPIRIT, Perk::NULL));
        }
        self.count();
        self.g.player.peek().limits();
    }
    /// Carries a card again that was put aside.
    pub fn raise(&self, p: Perk) -> bool {
        let k: i32 = self.spare[p.ordinal()];
        if k == 0 || self.slots.size() >= self.places() { return false; }
        self.spare.set(p.ordinal(), 0);
        self.box_.remove(&p);
        for i in 0..k { self.give(p); }
        true
    }
    /// One copy goes to somebody else.
    pub fn lose(&self, p: Perk) {
        let i: i32 = p.ordinal();
        if self.spare[i] > 0 {
            if self.spare.dec(i) - 1 == 0 { self.box_.remove(&p); }
        } else if self.n[i] > 1 {
            self.n.sub(i, 1);
            self.count();
            self.g.player.peek().limits();
        } else if self.n[i] == 1 { self.gone(p); }
    }
    pub fn count(&self) {
        self.sum.fill(0.);
        self.raised.fill(0);
        for p in self.slots.iter() {
            if !p.bonus.get().is_null() {
                {
                    let to = &self.sum; let at = p.bonus.get().ordinal(); let was = to[at]; to.set(at, was + p.each.get() * self.n(p) as f64);
                };
            }
            for i in 0..5 {
                {
                    let to = &self.raised; let was = to[i]; to.set(i, was + p.adds(i) * self.n(p));
                };
            }
        }
    }
    /// Calls one guardian by name.
    pub fn pick(&self, p: Perk) {
        if self.guardian.get() == p { return; }
        self.guardian.set(p);
        self.spirit.greet();
    }
    pub fn next(&self, w: perk::Way, now: Perk) -> Perk {
        let l: List<Perk> = List::new();
        for p in self.slots.iter() {
            if p.way.get() == w { l.add(p); }
        }
        if l.is_empty() { Perk::NULL } else { l.get((l.index_of(&now) + 1) % l.size()) }
    }
    /// Another ability or guardian.
    pub fn swap(&self, ghost: bool) {
        let p: Perk = self.next(if ghost { perk::Way::SPIRIT } else { perk::Way::ART }, if ghost { self.guardian.get() } else { self.art.get() });
        if p.is_null() { return; }
        if ghost {
            self.guardian.set(p);
            self.spirit.greet();
        } else { self.art.set(p); }
        self.g.toast(&p.title);
        self.g.sound.ui(&s!("cloth"), 0.4, 1.3);
    }
    // ------------------------------------------------------------ fighting
    pub fn night(&self) -> bool { (self.g.sky.day.get() as f64) < 0.3 }
    pub fn below(&self) -> bool {
        self.me_().m.y() < 60. && self.g.world.peek().light(self.me_().m.x(), self.me_().m.y() + 1., self.me_().m.z())[0] < 0.2
    }
    pub fn weak(&self) -> bool { self.me_().hp() < self.me_().max() / 3. }
    /// Nobody can see the hero.
    pub fn hidden(&self) -> bool { self.hide.get() > 0. }
    /// Factor for a blow of the hero, a spell or a helper before it lands.
    pub fn deal(&self, o: &Ref<Mob>, b: &Ref<actor::Blow>) -> f64 {
        let mut k: f64 = 0.;
        if o.marked() > 0. { k += 0.08 * self.n(Perk::MARKED) as f64; }
        if b.aid.get() { return 1. + k; }
        k += self.veil_damage(o, b);
        let gun: bool = b.bullet.get();
        let melee: bool = !gun && !b.magic.get();
        let d: f64 = o.dist(&self.me_());
        if melee {
            k += self.of(perk::Bonus::MELEE);
            if b.heavy.get() { k += self.of(perk::Bonus::HEAVY); }
            if b.tool.peek().is_null() { k += 0.6 * self.n(Perk::KNUCKLES) as f64; }
            if !self.me_().m.ground() { k += 0.3 * self.n(Perk::FALLING) as f64; }
            if !b.echo.get() {
                if self.counter.get() > 0. {
                    k += 0.6 * self.n(Perk::COUNTER) as f64;
                    self.counter.set(0.);
                }
                if self.runic.get() > 0. {
                    k += 0.35 * self.n(Perk::RUNIC) as f64;
                    self.runic.set(0.);
                }
                if self.has(Perk::CLEAVER) { b.sever.set(b.sever.get() * (1. + 0.6 * self.n(Perk::CLEAVER) as f64)); }
            }
        }
        if gun {
            k += self.of(perk::Bonus::GUN);
            if d < 8. { k += 0.18 * self.n(Perk::CLOSE) as f64; }
            if d > 25. { k += 0.22 * self.n(Perk::LONG_SHOT) as f64; }
            if !b.at.peek().is_null() && b.at.peek().part.get() == 1 { k += 0.25 * self.n(Perk::HAWK) as f64; }
        }
        if o.hp() >= o.max() * 0.999 { k += 0.25 * self.n(Perk::FIRST_BLOW) as f64; }
        if o.target().is_null() { k += 0.45 * self.n(Perk::AMBUSH) as f64; }
        if self.weak() { k += 0.3 * self.n(Perk::BERSERKER) as f64; }
        if self.perfect.get() > 0. { k += 0.4 * self.n(Perk::PERFECT) as f64; }
        if self.cry.get() > 0. { k += 0.2 * self.n(Perk::WAR_CRY) as f64; }
        if self.night() { k += 0.12 * self.n(Perk::MOONBORN) as f64; }
        if self.has(Perk::COLLECTOR) { k += 0.01 * self.slots.size() as f64; }
        if self.has(Perk::DUELIST) {
            let mut q: i32 = 0;
            for f in self.g.mobs.look() {
                if !f.dead() && f.target() == self.me_() && *f != *o { q += 1; }
            }
            if q == 0 { k += 0.18 * self.n(Perk::DUELIST) as f64; }
        }
        1. + k
    }
    /// What follows a blow that did d damage.
    pub fn dealt(&self, o: &Ref<Mob>, b: &Ref<actor::Blow>, d: f64) {
        if b.aid.get() || b.echo.get() || d <= 0. { return; }
        self.veil_hit(o, b);
        let a: Ref<Actor> = self.me_();
        let gun: bool = b.bullet.get();
        let melee: bool = !gun && !b.magic.get();
        let mx: f64 = o.m.x();
        let my: f64 = o.m.y() + o.m.h() * 0.6;
        let mz: f64 = o.m.z();
        if melee {
            self.blows.add(1);
            if self.has(Perk::BLOOD_FEAST) { self.heal(d * 0.03 * self.n(Perk::BLOOD_FEAST) as f64); }
            let hit: materials::Hit = if b.tool.peek().is_null() { materials::Hit::NULL } else { Materials::hit(b.tool.peek().type_.get()) };
            if self.has(Perk::DEEP_CUTS) && hit == materials::Hit::CUT && o.kind.get() != actor::Kind::GOLEM
                && o.kind.get() != actor::Kind::BONELING { o.set_bleeding(max(o.bleeding(), (2 * self.n(Perk::DEEP_CUTS)) as f64)); }
            if hit == materials::Hit::BLUNT && o.kind.get() != actor::Kind::GOLEM && self.roll((12 * self.n(Perk::BONEBREAKER)) as f64) { o.stagger(0.9); }
            if self.roll((10 * self.n(Perk::FROST_EDGE)) as f64) {
                o.set_frozen(max(o.frozen(), 2.));
                self.g.fx.burst(Fx::STAR, 10, mx, my, mz, 0.3, 1.5, 0.14, 0.6, 0xff9ad8ff_u32 as i32, 4., 0.);
            }
            if self.roll((12 * self.n(Perk::EMBER_EDGE)) as f64) { o.set_burning(max(o.burning(), 3.)); }
            if self.roll((8 * self.n(Perk::STORM_EDGE)) as f64) {
                let done: Set<Ref<Actor>> = Set::new();
                done.add(o.up_to::<Actor>().clone());
                let q: Ref<Mob> = self.closest(mx, my, mz, 8., o);
                if !q.is_null() { self.g.magic.chain(&a, q.up_to::<Actor>(), &arr![mx, my, mz], 3, d * 0.6, &done); }
            }
            if self.has(Perk::WHIRLWIND) && self.blows.get() % 7 == 0 {
                self.shock(a.m.x(), a.m.y() + 0.9, a.m.z(), 3.3, d * 0.6 * self.n(Perk::WHIRLWIND) as f64, 4., 1.5, o, 0xffcfe8ff_u32 as i32);
                self.g.sound.at(&s!("bigswing"), a.m.x(), a.m.y() + 1., a.m.z(), 0.8, 1.3);
            }
            self.spirit.follow(o);
        }
        if gun {
            self.bullets.add(1);
            if self.has(Perk::MARKED) { o.set_marked(6.); }
            if self.roll((35 * self.n(Perk::RICOCHET)) as f64) {
                let q: Ref<Mob> = self.closest(mx, my, mz, 12., o);
                if !q.is_null() {
                    let e: Arr<f64> = q.mid();
                    self.line(mx, my, mz, e[0], e[1], e[2], 0xffffe6a0_u32 as i32, 0.02, 0.10);
                    let c: Ref<actor::Blow> = actor::Blow::new();
                    c.by.set(a.clone());
                    c.damage.set(b.damage.get() * 0.7);
                    c.dx.set(e[0] - mx);
                    c.dz.set(e[2] - mz);
                    let l: f64 = hypot(c.dx.get(), c.dz.get()) + 1e-6;
                    c.dx.div(l);
                    c.dz.div(l);
                    c.push.set(1.);
                    c.bullet.set(c.echo.put(true));
                    c.tool.set(b.tool.get());
                    self.g.sound.at(&s!("ricochet"), mx, my, mz, 0.7, 1.1);
                    self.g.later(0.05, &{
                        let q = q.clone();
                        let c = c.clone();
                        fun!(move || {
                            if !q.dead() { q.take(&c); }
                        })
                    });
                }
            }
            if self.has(Perk::BLAST) && self.bullets.get() % 8 == 0 {
                self.shock(mx, my, mz, 3.2, (12 * self.n(Perk::BLAST)) as f64, 6., 3., &Ref::NULL, 0xffff9a48_u32 as i32);
                self.g.fx.upright(&s!("Explosion"), mx, my + 0.5, mz, 2.2, 0.75, 0xffffffff_u32 as i32, 5.);
                self.g.fx.burst(Fx::SPARK, 40, mx, my, mz, 0.3, 7., 0.13, 0.6, 0xffff8a38_u32 as i32, 6., 6.);
                self.g.fx.burst(Fx::PUFF, 10, mx, my, mz, 0.5, 2.4, 0.7, 0.8, 0x90503828_u32 as i32, 0., -0.8);
                self.g.sound.at(&s!("spell_boom"), mx, my, mz, 0.9, 1.2);
            }
        }
        if self.has(Perk::MERCY) && o.hp() > 0. && o.role() == Dungeon::PLAIN && o.kind.get() != actor::Kind::GOLEM
            && o.hp() < o.max() * 0.08 * self.n(Perk::MERCY) as f64 { o.set_hp(0.); }
    }
    /// Hurts every foe around a point.
    pub fn shock(&self, x: f64, y: f64, z: f64, r: f64, damage: f64, push: f64, lift: f64, not: &Ref<Mob>, color: i32) {
        self.g.fx.add(Fx::RING, x, y - 0.5, z, 0., 0., 0., r * 0.8, 0.5, color, 3., 0., 0.);
        for o in List::copy_all(&self.g.mobs).iter() {
            if o == *not || !o.fair() || !self.g.hostile(&self.me_(), o.up_to::<Actor>()) { continue; }
            let dx: f64 = o.m.x() - x;
            let dy: f64 = o.m.y() + o.m.h() * 0.5 - y;
            let dz: f64 = o.m.z() - z;
            let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt() - o.m.w();
            if d < r { self.hurt(&o, damage * (1. - 0.4 * max(0., d) / r), dx, dz, push, lift, 0); }
        }
    }
    /// A blow of a helper: a spirit, a wave, a ghost blade.
    pub fn hurt(&self, o: &Ref<Mob>, damage: f64, dx: f64, dz: f64, push: f64, lift: f64, gem: i32) {
        let l: f64 = hypot(dx, dz) + 1e-6;
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(self.me_());
        b.damage.set(damage);
        b.dx.set(dx / l);
        b.dz.set(dz / l);
        b.dy.set(0.2);
        b.push.set(push);
        b.lift.set(lift);
        b.gem.set(gem);
        b.magic.set(b.aid.put(true));
        b.sever.set(if push > 5. { 0.8 } else { 0.2 });
        o.take(&b);
        self.g.hud.target.set(o.up_to::<Actor>().clone());
        self.g.hud.target_t.set(5.);
    }
    /// The nearest foe a helper may strike, other than one.
    pub fn closest(&self, x: f64, y: f64, z: f64, mut r: f64, not: &Ref<Mob>) -> Ref<Mob> {
        let mut b: Ref<Mob> = Ref::NULL;
        for o in self.g.mobs.look() {
            if *o == *not || !o.fair() || !self.g.hostile(&self.me_(), o.up_to::<Actor>()) { continue; }
            let d: f64 = (Actor::sq(o.m.x() - x) + Actor::sq(o.m.y() + o.m.h() * 0.5 - y) + Actor::sq(o.m.z() - z)).sqrt();
            if d < r {
                r = d;
                b = o.clone();
            }
        }
        b
    }
    /// Share of any harm that the hero feels.
    pub fn felt(&self, b: &Ref<actor::Blow>) -> f64 {
        let mut k: f64 = self.less(perk::Bonus::HARM);
        if b.magic.get() && self.has(Perk::SALT_CIRCLE) && self.me_().m.ground() { k *= 0.82; }
        if b.gem.get() == 2 || b.gem.get() == 3 { k *= max(0.2, 1. - 0.2 * self.n(Perk::WARM) as f64); }
        if self.weak() { k *= 1. - 0.22 * self.n(Perk::LAST_STAND) as f64; }
        if self.has(Perk::DEEP_MINER) && self.below() { k *= 1. - 0.04 * self.n(Perk::DEEP_MINER) as f64; }
        if self.has(Perk::MAGE_SKIN) && b.damage.get() > 0. {
            let q: f64 = min(self.g.player.peek().mana.get(), b.damage.get() * k * 0.1 * self.n(Perk::MAGE_SKIN) as f64);
            self.g.player.peek().mana.sub(q);
            k -= q / b.damage.get();
        }
        k
    }
    /// The veiled spirit steps in front of a blow.
    pub fn caught(&self, b: &Ref<actor::Blow>) -> bool { !b.by.peek().is_null() && b.by.get() != self.me_() && self.spirit.shield(b) }
    /// The hero was struck.
    pub fn struck(&self, b: &Ref<actor::Blow>, d: f64) {
        if d <= 0. || b.by.peek().is_null() || b.by.get() == self.me_() { return; }
        self.veil_struck(b);
        if self.has(Perk::ADRENALINE) { self.fast.set(4.); }
        let mut o: Ref<Mob> = Default::default();
        if self.has(Perk::THORNY) && !b.bullet.get() && !b.magic.get() && b.by.peek().bind_to(&mut o) && !o.dead() {
            let back: f64 = max(0.5, d * 0.15 * self.n(Perk::THORNY) as f64);
            self.g.later(0.05, &{
                let o = o.clone();
                let b = b.clone();
                let this = me(self);
                fun!(move || {
                    if !o.dead() { this.hurt(&o, back, -b.dx.get(), -b.dz.get(), 1.2, 0., 0); }
                })
            });
        }
    }
    /// True when the hero gets up again instead of dying.
    pub fn rise(&self) -> bool {
        if !self.has(Perk::PHOENIX) || self.risen.get() == self.g.day.get() { return false; }
        self.risen.set(self.g.day.get());
        let a: Ref<Actor> = self.me_();
        a.set_hp(a.max() * 0.5);
        a.set_burning(a.set_bleeding(a.set_frozen(0.)));
        self.g.later(0., &{
            let a = a.clone();
            let this = me(self);
            fun!(move || {
                this.shock(a.m.x(), a.m.y() + 1., a.m.z(), 6., 20., 8., 4., &Ref::NULL, 0x90ff8a38_u32 as i32);
                for i in 0..90 {
                    let q: f64 = this.rnd.next_double() * 6.283;
                    let r: f64 = this.rnd.next_double() * 1.6;
                    this.g.fx.add(Fx::SPARK, a.m.x() + q.cos() * r, a.m.y() + 0.2, a.m.z() + q.sin() * r, q.cos() * 2., 3. + this.rnd.next_double() * 5.,
                        q.sin() * 2., 0.18, 1.2, if i % 3 == 0 { 0xffffe08a_u32 as i32 } else { 0xffff7a30_u32 as i32 }, 7., -1., 1.);
                }
            })
        });
        self.g.sound.at(&s!("spell_fire"), a.m.x(), a.m.y() + 1., a.m.z(), 1., 0.7);
        self.g.slow(0.3, 1.);
        self.g.hud.banner(&s!("You rise from the ashes"), &s!("The phoenix sleeps until tomorrow"));
        a.act(Gesture::CHEER);
        true
    }
    pub fn killed(&self, m: &Ref<Mob>) {
        if !m.foe() { return; }
        self.veil_kill(m);
        self.heal(1.5 * self.n(Perk::VICTOR) as f64);
        let p: Ref<Player> = self.g.player.get();
        p.mana.set(min(p.max_mana(), p.mana.get() + (6 * self.n(Perk::THIEF)) as f64));
        if self.has(Perk::VEIL) { self.vanish((2 * self.n(Perk::VEIL)) as f64); }
    }
    pub fn vanish(&self, t: f64) {
        self.hide.set(max(self.hide.get(), t));
        for o in self.g.mobs.look() {
            if o.target() == self.me_() && o.role() != Dungeon::BOSS { o.set_target(&Ref::NULL); }
        }
    }
    pub fn parried(&self) {
        self.veil_parry();
        if self.has(Perk::COUNTER) { self.counter.set(5.); }
    }
    pub fn dodged(&self) {
        self.veil_dodge();
        if self.has(Perk::PERFECT) { self.perfect.set(3.); }
        self.spirit.hush();
    }
    pub fn landed(&self, v: f64) {
        if v > 10. && self.ready_card(Perk::CLIFF_BLOOM, 15.) { self.heal(4.); self.me_().set_poison(0.); }
        if v > 10. && self.has(Perk::COMET) {
            let a: Ref<Actor> = self.me_();
            self.shock(a.m.x(), a.m.y() + 0.5, a.m.z(), 4.5, (10 * self.n(Perk::COMET)) as f64 * min(2., v / 14.), 6., 3., &Ref::NULL, 0xffffc070_u32 as i32);
            self.g.sound.at(&s!("spell_boom"), a.m.x(), a.m.y(), a.m.z(), 0.6, 1.3);
        }
    }
    /// After every spell.
    pub fn casted(&self, s: Spell, at: &Arr<f64>, power: f64) {
        self.spells.add(1);
        self.veil_cast();
        if self.has(Perk::RUNIC) { self.runic.set(6.); }
        if self.roll((10 * self.n(Perk::ECHO)) as f64) {
            self.g.later(0.35, &{
                let at = at.clone();
                let this = me(self);
                fun!(move || {
                    this.g.magic.cast(s, &this.me_(), &at, power);
                    this.g.hud.word(&s!("Echo"));
                })
            });
        }
        if self.has(Perk::STORM_CALL) && self.spells.get() % 5 == 0 {
            let a: Ref<Actor> = self.me_();
            let o: Ref<Mob> = self.closest(a.m.x(), a.m.y() + 1., a.m.z(), 26., &Ref::NULL);
            if !o.is_null() {
                self.g.later(0.4, &{
                    let o = o.clone();
                    let this = me(self);
                    fun!(move || {
                        this.g.magic.strike(o.m.x(), o.m.y() + o.m.h() * 0.6, o.m.z());
                        this.hurt(&o, (14 * this.n(Perk::STORM_CALL)) as f64, this.rnd.next_gaussian(), this.rnd.next_gaussian(), 3., 3., 0);
                        this.g.sound.at(&s!("spell_thunder"), o.m.x(), o.m.y(), o.m.z(), 1., 0.8);
                    })
                });
            }
        }
    }
    pub fn heal(&self, v: f64) {
        if v > 0. && !self.me_().dead() { self.me_().set_hp(min(self.me_().max(), self.me_().hp() + v)); }
    }
    // ------------------------------------------------------------ getting around
    pub fn feet(&self) -> f64 {
        1. + self.veil_steps() + self.of(perk::Bonus::SPEED) + (if self.fast.get() > 0. { 0.12 * self.n(Perk::ADRENALINE) as f64 } else { 0. }) + (if self.has(Perk::MOONBORN)
            && self.night() { 0.03 * self.n(Perk::MOONBORN) as f64 } else { 0. })
    }
    pub fn dig(&self, tool: i32) -> f64 {
        1. + self.of(perk::Bonus::DIG) + (if tool == 2 { self.of(perk::Bonus::CHOP) } else { 0. }) + (if self.has(Perk::DEEP_MINER)
            && self.below() { 0.15 * self.n(Perk::DEEP_MINER) as f64 } else { 0. })
    }
    /// How much of a stack more comes out of a voxel.
    pub fn more(&self, v: i32, id: i32) -> i32 {
        let natural: bool = v & Blocks::PLACED == 0;
        let b: i32 = v & 255;
        if !natural { return 0; }
        self.veil_mine(b);
        if (b == Blocks::PESO_ORE || b == Blocks::PESO_DEEP) && self.roll((60 * self.n(Perk::GEM_EYES)) as f64) { return 1; }
        if Growth::ore(b) > 0. && self.roll(100. * self.of(perk::Bonus::ORE)) { return 1; }
        if Blocks::st().KIND[b] as i32 == Blocks::K_PLANT as i32 && self.roll(100. * self.of(perk::Bonus::PLANT)) { return 1; }
        0
    }
    pub fn lucky_stone(&self, v: i32) -> bool {
        let b: i32 = v & 255;
        v & Blocks::PLACED == 0 && (b == Blocks::STONE || b == Blocks::SLATE) && self.roll(self.n(Perk::LUCKY_DIG) as f64)
    }
    // ------------------------------------------------------------ abilities
    /// Uses the chosen ability.
    pub fn use_(&self) {
        let p: Perk = self.art.get();
        let a: Ref<Actor> = self.me_();
        if p.is_null() {
            self.g.toast(&s!("You have no ability yet. Some cards bring one"));
            return;
        }
        let i: i32 = p.ordinal();
        let k: i32 = self.n[i];
        if self.rest[i] > 0. || a.stun() > 0. || a.dead() {
            self.g.sound.ui(&s!("empty"), 0.4, 0.9);
            return;
        }
        let fx: f64 = self.g.player.peek().yaw.get().sin();
        let fz: f64 = -self.g.player.peek().yaw.get().cos();
        self.rest.set(i, Perks::resting(p));
        let x: f64 = a.m.x();
        let y: f64 = a.m.y();
        let z: f64 = a.m.z();
        match p {
            Perk::MORPH => { self.g.player.peek().morph.start(); }
            Perk::WAR_CRY => {
                self.cry.set(8.);
                a.act(Gesture::CHEER);
                self.g.sound.at(&s!("bell"), x, y + 1., z, 0.5, 1.6);
                self.g.sound.at(&s!("growl"), x, y + 1., z, 0.9, 0.7);
                self.g.fx.add(Fx::RING, x, y + 1., z, 0., 0., 0., 5., 0.6, 0xffffb060_u32 as i32, 3., 0., 0.);
                for o in self.g.mobs.look() {
                    if o.foe() && !o.dead() && o.dist(&a) < 12. {
                        o.stagger(0.9);
                        o.feel(face::Feel::FEAR, 1.5);
                    }
                }
                self.g.shake(0.3);
            }
            Perk::SMOKE => {
                self.vanish((4 * k) as f64);
                for q in 0..46 {
                    self.g.fx.add(Fx::PUFF, x + self.rnd.next_gaussian() * 0.7, y + self.rnd.next_double() * 1.8, z + self.rnd.next_gaussian() * 0.7,
                        self.rnd.next_gaussian() * 0.9, 0.3, self.rnd.next_gaussian() * 0.9, 0.9, 1.8, 0xc0605868_u32 as i32, 0., -0.2, 1.);
                }
                self.g.sound.at(&s!("cloth"), x, y + 1., z, 1., 0.6);
            }
            Perk::DASH => {
                self.dash.set(0.20);
                self.dash_x.set(fx);
                self.dash_z.set(fz);
                self.dashed.clear();
                a.set_yaw(fx.atan2(fz));
                a.f.peek().safe.set(max(a.f.peek().safe.get(), 0.3));
                self.g.sound.at(&s!("bigswing"), x, y + 1., z, 1., 1.5);
            }
            Perk::SLAM => {
                a.f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().UPPER, 1.6);
                self.g.later(0.28, &{
                    let a = a.clone();
                    let this = me(self);
                    fun!(move || {
                        let cx: f64 = a.m.x() + a.yaw().sin();
                        let cz: f64 = a.m.z() + a.yaw().cos();
                        this.shock(cx, a.m.y() + 0.5, cz, 5.2, (14 * k) as f64, 7., 5., &Ref::NULL, 0xffe0b080_u32 as i32);
                        this.g.fx.burst(Fx::CHUNK, 40, cx, a.m.y() + 0.2, cz, 1.2, 6., 0.14, 1., 0xff8a7a68_u32 as i32, 0., 12.);
                        this.g.fx.burst(Fx::PUFF, 18, cx, a.m.y() + 0.2, cz, 1.4, 2.6, 0.9, 1.1, 0x90b0a088_u32 as i32, 0., 0.);
                        this.g.sound.at(&s!("smash"), cx, a.m.y(), cz, 1., 0.6);
                        this.g.sound.at(&s!("spell_boom"), cx, a.m.y(), cz, 0.7, 0.9);
                        this.g.shake(0.8);
                    })
                });
            }
            Perk::SPRINGWELL => {
                self.spring.set(10.);
                self.well.set(0, x);
                self.well.set(1, self.g.world.peek().floor(x, y + 1., z));
                self.well.set(2, z);
                self.g.sound.at(&s!("spell_soft"), x, y, z, 1., 0.8);
                self.g.sound.at(&s!("splash"), x, y, z, 0.5, 1.3);
            }
            Perk::BLADE_STORM => {
                for q in 0..8 { self.blades.add(arr![x, y + 1.6, z, q as f64 * 0.7854, 6., 0.3 + q as f64 * 0.09, (9 * k) as f64]); }
                self.g.sound.at(&s!("clang"), x, y + 1., z, 0.8, 1.5);
                self.g.sound.at(&s!("spell_frost"), x, y + 1., z, 0.6, 1.2);
            }
            _ => {}
        }
    }
    pub fn resting(p: Perk) -> f64 {
        match p {
            Perk::MORPH => { 55. }
            Perk::WAR_CRY => { 25. }
            Perk::SMOKE => { 30. }
            Perk::DASH => { 5. }
            Perk::SLAM => { 14. }
            Perk::SPRINGWELL => { 40. }
            Perk::BLADE_STORM => { 32. }
            _ => { 0. }
        }
    }
    // ------------------------------------------------------------ every moment
    pub fn update(&self, dt: f64) {
        let a: Ref<Actor> = self.me_();
        if a.dead() { return; }
        let p: Ref<Player> = self.g.player.get();
        for i in 0..self.rest.len() { self.rest.set(i, max(0., self.rest[i] - dt)); }
        self.veil_tick(dt);
        self.counter.sub(dt);
        self.runic.sub(dt);
        self.perfect.sub(dt);
        self.cry.sub(dt);
        self.fast.sub(dt);
        self.hide.sub(dt);
        self.wind_rest.sub(dt);
        if self.hide.get() > 0. {
            a.set_vis(a.vis() + (0.30 - a.vis()) * min(1., dt * 8.));
            if !a.f.peek().attack.peek().is_null() { self.hide.set(0.); }
        } else if a.vis() < 1. { a.set_vis(min(1., a.vis() + dt * 3.)); }
        if self.has(Perk::SECOND_WIND) && self.wind_rest.get() <= 0. && a.f.peek().stamina.get() < 3. {
            a.f.peek().stamina.set(a.f.peek().max_stamina.get() * 0.5);
            a.f.peek().tired.set(0.);
            self.wind_rest.set(40.);
            self.g.hud.word(&s!("Second wind"));
            self.g.fx.burst(Fx::STAR, 14, a.m.x(), a.m.y() + 1., a.m.z(), 0.4, 1.2, 0.13, 0.7, 0xffb8f8a0_u32 as i32, 4., -1.);
            self.g.sound.ui(&s!("spell_soft"), 0.4, 1.4);
        }
        if self.has(Perk::SUNBORN) && !self.night() {
            let sun: f64 = self.g.world.peek().light(a.m.x(), a.m.y() + 1.5, a.m.z())[0];
            if sun > 0.8 {
                p.mana.set(min(p.max_mana(), p.mana.get() + dt * self.n(Perk::SUNBORN) as f64));
                if a.hurt_by() > 7. { self.heal(dt * 0.10 * self.n(Perk::SUNBORN) as f64); }
            }
        }
        if self.has(Perk::CAT_EYES) && self.g.world.peek().light(a.m.x(), a.m.y() + 1., a.m.z())[0] < 0.35 || self.has(Perk::CAT_EYES)
            && self.night() { self.g.light(a.m.x(), a.m.y() + 1.9, a.m.z(), 0.50, 0.56, 0.72, 13.); }
        self.moth_on.sub(dt);
        for i in (0..=self.lines.size() - 1).rev() {
            if self.lines.at(i).put(8, self.lines.at(i)[8] - dt) <= 0. { self.lines.remove_at(i); }
        }
        if self.dash.get() > 0. { self.dashing(&a, dt); }
        if self.spring.get() > 0. { self.springing(&a, dt); }
        self.blades(dt);
        self.companions(dt);
        self.moth(dt);
        self.spirit.update(dt);
        self.sense(dt);
    }
    pub fn dashing(&self, a: &Ref<Actor>, dt: f64) {
        self.dash.sub(dt);
        a.m.set_vx(self.dash_x.get() * 41.);
        a.m.set_vz(self.dash_z.get() * 41.);
        if self.dash.get() <= 0. {
            a.m.set_vx(self.dash_x.get() * 6.);
            a.m.set_vz(self.dash_z.get() * 6.);
        }
        for i in 0..5 {
            self.g.fx.add(Fx::STAR, a.m.x() + self.rnd.next_gaussian() * 0.25, a.m.y() + 0.3 + self.rnd.next_double() * 1.3, a.m.z()
                + self.rnd.next_gaussian() * 0.25, 0., 0., 0., 0.20, 0.5, 0xffa78bfa_u32 as i32, 4., 0., 0.);
        }
        for o in List::copy_all(&self.g.mobs).iter() {
            if o.fair() && self.g.hostile(a, o.up_to::<Actor>()) && o.dist(a) < 1.7 + o.m.w() && self.dashed.add(o.clone()) {
                self.hurt(&o, (9 * self.n(Perk::DASH)) as f64, self.dash_z.get(), -self.dash_x.get(), 5., 2., 0);
                self.g.sound.at(&s!("slice"), o.m.x(), o.m.y() + 1., o.m.z(), 0.9, 1.2);
            }
        }
    }
    pub fn springing(&self, a: &Ref<Actor>, dt: f64) {
        self.spring.sub(dt);
        let x: f64 = self.well[0];
        let y: f64 = self.well[1];
        let z: f64 = self.well[2];
        self.g.light(x, y + 0.6, z, 0.5, 1.1, 1., 8.);
        if self.rnd.next_double() < dt * 40. {
            let q: f64 = self.rnd.next_double() * 6.283;
            let r: f64 = self.rnd.next_double().sqrt() * 3.2;
            self.g.fx.add(Fx::STAR, x + q.cos() * r, y + 0.1, z + q.sin() * r, 0., 0.9, 0., 0.13, 1.1, 0xff8af8d8_u32 as i32, 4., -0.3, 1.);
        }
        if self.rnd.next_double() < dt * 2.5 { self.g.fx.add(Fx::RING, x, y + 0.08, z, 0., 0., 0., 2.6, 0.9, 0xff8af8d8_u32 as i32, 2., 0., 0.); }
        let v: f64 = dt * self.n(Perk::SPRINGWELL) as f64;
        if hypot(a.m.x() - x, a.m.z() - z) < 3.4 && (a.m.y() - y).abs() < 2.5 { self.heal(v); }
        for o in self.g.mobs.look() {
            if !o.dead() && !o.foe() && hypot(o.m.x() - x, o.m.z() - z) < 3.4 { o.set_hp(min(o.max(), o.hp() + v)); }
        }
    }
    /// Ghost blades: they circle for a moment, then each one hunts a foe.
    pub fn blades(&self, dt: f64) {
        let a: Ref<Actor> = self.me_();
        for i in (0..=self.blades.size() - 1).rev() {
            let b: Arr<f64> = self.blades.get(i);
            b.sub(4, dt);
            b.sub(5, dt);
            if b[4] <= 0. {
                self.blades.remove_at(i);
                continue;
            }
            let o: Ref<Mob> = if b[5] > 0. { Ref::NULL } else { self.closest(b[0], b[1], b[2], 24., &Ref::NULL) };
            let mut tx: f64 = Default::default();
            let mut ty: f64 = Default::default();
            let mut tz: f64 = Default::default();
            let mut s: f64 = Default::default();
            if o.is_null() {
                b.add(3, dt * 3.4);
                tx = a.m.x() + b[3].cos() * 1.5;
                ty = a.m.y() + 1.7 + (b[3] * 2.).sin() * 0.15;
                tz = a.m.z() + b[3].sin() * 1.5;
                s = 9.;
            } else {
                let e: Arr<f64> = o.mid();
                tx = e[0];
                ty = e[1];
                tz = e[2];
                s = 21.;
            }
            let dx: f64 = tx - b[0];
            let dy: f64 = ty - b[1];
            let dz: f64 = tz - b[2];
            let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt() + 1e-6;
            let k: f64 = min(1., s * dt / l);
            b.add(0, dx * k);
            b.add(1, dy * k);
            b.add(2, dz * k);
            self.g.fx.add(Fx::STAR, b[0], b[1], b[2], 0., 0., 0., 0.12, 0.3, 0xff9ae4ff_u32 as i32, 5., 0., 0.);
            if !o.is_null() && l < 0.6 + o.m.w() {
                self.hurt(&o, b[6], dx, dz, 2.5, 1., 0);
                self.g.fx.burst(Fx::STAR, 12, b[0], b[1], b[2], 0.1, 3., 0.16, 0.4, 0xffc8f0ff_u32 as i32, 6., 0.);
                self.g.sound.at(&s!("slice"), b[0], b[1], b[2], 0.9, 1.3);
                self.blades.remove_at(i);
            }
        }
    }
    /// A thin line of light that fades within t seconds.
    pub fn line(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, color: i32, wide: f64, t: f64) { self.lines.add(arr![x0, y0, z0, x1, y1, z1,
        color as f64, wide, t, t]); }
    pub fn moth(&self, dt: f64) {
        if !self.has(Perk::MOTH) || !(self.night() || self.g.world.peek().light(self.me_().m.x(), self.me_().m.y() + 1., self.me_().m.z())[0] < 0.5) { return; }
        let a: Ref<Actor> = self.me_();
        let t: f64 = self.g.clock.get() * 1.3;
        let tx: f64 = a.m.x() + t.sin() * 0.9;
        let ty: f64 = a.m.y() + 2.1 + (t * 2.3).sin() * 0.2;
        let tz: f64 = a.m.z() + (t * 0.8).cos() * 0.9;
        if (tx - self.moth_x.get()).abs() + (tz - self.moth_z.get()).abs() > 20. {
            self.moth_x.set(tx);
            self.moth_y.set(ty);
            self.moth_z.set(tz);
        }
        let k: f64 = min(1., dt * 2.6);
        self.moth_x.add((tx - self.moth_x.get()) * k);
        self.moth_y.add((ty - self.moth_y.get()) * k);
        self.moth_z.add((tz - self.moth_z.get()) * k);
        self.moth_on.set(0.1);
        self.g.light(self.moth_x.get(), self.moth_y.get(), self.moth_z.get(), 1.7, 1.35, 0.75, 14.);
        if self.rnd.next_double() < dt * 6. {
            self.g.fx.add(Fx::STAR, self.moth_x.get(), self.moth_y.get(), self.moth_z.get(), 0., -0.2, 0., 0.06, 0.9, 0xffffe0a0_u32 as i32, 4., 0.2, 1.);
        }
    }
    /// Calls the animals that belong to the hero, and lets them rest after they fell.
    pub fn companions(&self, dt: f64) {
        let room: bool = self.g.player.peek().boat.peek().is_null() && !self.g.fly.get() && !self.g.player.peek().gliding.get();
        for p in self.slots.iter() {
            if p.way.get() != perk::Way::PET || p == Perk::MOTH { continue; }
            let mut q: Ref<Pet> = self.pets.get(&p);
            if !q.is_null() && (q.dead() && q.die_age() > 4. || !self.g.mobs.contains(q.up_to::<Mob>())) {
                if q.dead() {
                    self.away.put_quiet(p, 75.);
                    self.g.toast(&cat!(p.title, " needs some rest and will come back"));
                }
                self.pets.remove(&p);
                self.send(&q);
                q = Ref::NULL;
            }
            let w: f64 = self.away.get_or_default(&p, 0.) - dt;
            self.away.put_quiet(p, w);
            if q.is_null() && w <= 0. && room && self.me_().m.ground() && self.g.world.peek().ready(self.me_().m.x(), self.me_().m.z()) {
                q = Pet::new(&self.g, p, self.n(p));
                q.beside();
                self.pets.put_quiet(p, q.clone());
                self.g.mobs.add(q.up_to::<Mob>().clone());
            } else if !q.is_null() {
                q.grow(self.n(p));
                if !room {
                    self.send(&q);
                    self.pets.remove(&p);
                    self.away.put_quiet(p, 0.5);
                }
            }
        }
    }
    pub fn pet(&self, p: Perk) -> Ref<Pet> { self.pets.get(&p) }
    /// Looks for ores around the hero, and for chests a slice at a time.
    pub fn sense(&self, dt: f64) {
        let a: Ref<Actor> = self.me_();
        let cx: i32 = a.m.x().floor() as i32;
        let cy: i32 = (a.m.y() + 1.).floor() as i32;
        let cz: i32 = a.m.z().floor() as i32;
        if self.has(Perk::ORE_SENSE) && self.sense_t.put(self.sense_t.get() - dt) < 0. {
            self.sense_t.set(0.7);
            self.ores.clear();
            for y in -8..=8 {
                for z in -9..=9 {
                    for x in -9..=9 {
                        if x * x + y * y + z * z > 81 { continue; }
                        let v: i32 = self.g.world.peek().get(cx + x, cy + y, cz + z);
                        if Growth::ore(v & 255) > 0. && self.ores.size() < 40 {
                            self.ores.add(arr![(cx + x) as f64 + 0.5, (cy + y) as f64 + 0.5, (cz + z) as f64 + 0.5, Harvest::color(v & 255) as f64]);
                        }
                    }
                }
            }
        }
        if self.has(Perk::NOSE) {
            let x: i32 = self.slice.get() - 40;
            for z in -40..=40 {
                for y in -14..=14 {
                    if self.g.world.peek().get(cx + x, cy + y, cz + z) & 255 == Blocks::CHEST { self.found.add(arr![(cx + x) as f64 + 0.5, (cz + z) as f64
                        + 0.5]); }
                }
            }
            if self.slice.inc() + 1 > 80 {
                self.slice.set(0);
                self.chests.clear();
                self.chests.add_all(&self.found);
                self.found.clear();
            }
        }
    }
    // ------------------------------------------------------------ pictures and saving
    /// The icon of a card: a fitting thing, or the animal or spirit itself.
    pub fn picture(&self, p: Perk) -> i32 {
        if p.way.get() != perk::Way::PET && p.way.get() != perk::Way::SPIRIT || p == Perk::MOTH { return self.g.gear.icon(&p.thing()); }
        let who: Arr<Ref<Actor>> = Arr::<Ref<Actor>>::new(1);
        self.g.gear.picture(&cat!("card ", p.name()), &{
            let who = who.clone();
            let this = me(self);
            fun!(move || {
                if who[0].is_null() {
                    who.set(0, if p.way.get() == perk::Way::PET { Pet::new(&this.g, p, 1).up_to::<Actor>().clone() } else { this.spirit.make(p) });
                    who[0].set_yaw(0.62_f64 - 0.5);
                }
                let a: Ref<Actor> = who[0].clone();
                if a.person.peek().is_null() { return true; }
                return Figure::ready(&this.g.cast, a.fit(), &a.person.get(), &a.worn, Avatar::on(&a));
            })
        }, &{
            let who = who.clone();
            fun!(move || {
                let a: Ref<Actor> = who[0].clone();
                let man: bool = !a.person.peek().is_null() || p == Perk::MARROW;
                a.m.set_vx(a.m.set_vz(0.));
                a.m.set_ground(true);
                if !a.f.peek().is_null() { a.f.peek().ready.set(5.); }
                for i in 0..24 { a.animate(0.04); }
                let lo: Arr<f64> = arr![1e9, 1e9, 1e9];
                let hi: Arr<f64> = arr![-1e9, -1e9, -1e9];
                let sc: f64 = a.model.peek().scale.get() * a.scale();
                {
                    let mut i: i32 = 0;
                    while i < a.model.peek().rig.peek().size() {
                        'c1: {
                            if man && !a.model.peek().rig.peek().bones.at(i).name.matches(&s!("head|chest|spine")) { break 'c1; }
                            for q in arr![a.pose.peek().wp[i].clone(), a.pose.peek().tip(i, sc)].iter() {
                                for j in 0..3 {
                                    lo.set(j, min(lo[j], q[j]));
                                    hi.set(j, max(hi[j], q[j]));
                                }
                            }
                        }
                        i += 1;
                    }
                }
                let tall: f64 = hi[1] - lo[1];
                let wide: f64 = hypot(hi[0] - lo[0], hi[2] - lo[2]);
                let k: f64 = if man { 0.98 / tall } else { 1.12 / max(tall * 1.12, wide * 0.92) };
                a.miniature(&arr![(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2. + (if man { tall * 0.06 } else { 0. }), (lo[2] + hi[2]) / 2.], k,
                    &Q::axis(-(0.62_f64).cos(), 0., (0.62_f64).sin(), 0.42));
            })
        })
    }
    pub fn draw(&self) {
        self.spirit.draw();
        for l in self.lines.look() {
            let k: f64 = l[8] / l[9];
            self.g.beam(l[0], l[1], l[2], l[3], l[4], l[5], l[7], l[6] as i32 & 0xffffff | ((220. * max(0., k)) as i32) << 24, 5.);
        }
        if self.moth_on.get() > 0. {
            let t: f64 = self.g.clock.get() * 1.3;
            let f: f64 = (self.g.clock.get() * 17.).sin().abs();
            for s in (-1..=1).step_by(2) {
                self.g.fx.flash(self.moth_x.get() + t.cos() * s as f64 * 0.06 * f, self.moth_y.get() + 0.04 * f,
                    self.moth_z.get() - t.sin() * s as f64 * 0.06 * f, 0.15, 0xd0ffe0a0_u32 as i32, 4.);
            }
            self.g.fx.flash(self.moth_x.get(), self.moth_y.get(), self.moth_z.get(), 0.5, 0x40ffd080, 2.);
        }
        if self.blades.is_empty() { return; }
        let l: Ref<gear::Look> = self.g.gear.tool(&Perks::st().BLADE);
        for b in self.blades.look() {
            self.g.gear.draw_9(&l, b[0] - self.g.cam.x.get(), b[1] - self.g.cam.y.get(), b[2] - self.g.cam.z.get(), &Q::euler(0., -b[3], PI / 2.), 0.8, 0.,
                -1., 0.8);
        }
    }
    /// Lets an animal leave; nobody goes on fighting it.
    pub fn send(&self, q: &Ref<Pet>) {
        self.g.mobs.remove(q.up_to::<Mob>());
        for o in self.g.mobs.look() {
            if o.target().same_as(q) { o.set_target(&Ref::NULL); }
        }
    }
    pub fn clear(&self) {
        for p in self.pets.values().iter() { self.send(&p); }
        self.pets.clear();
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.slots.size() + self.box_.size());
        for p in self.slots.iter() {
            o.write_utf(&p.name());
            o.write_int(self.n(p));
        }
        for p in self.box_.iter() {
            o.write_utf(&cat!("-", p.name()));
            o.write_int(self.spare[p.ordinal()]);
        }
        o.write_utf(&(if self.art.get().is_null() { s!("") } else { self.art.get().name() }));
        o.write_utf(&(if self.guardian.get().is_null() { s!("") } else { self.guardian.get().name() }));
        o.write_int(self.risen.get());
        o.write_int(if self.offer.peek().is_null() { 0 } else { self.offer.peek().len() });
        if !self.offer.peek().is_null() {
            for p in self.offer.get().iter() { o.write_utf(&p.name()); }
        }
    }
    pub fn read(&self, i: &Input) {
        let mut k: i32 = i.read_int();
        while rt::num::dec(&mut k) > 0 {
            let s: Str = i.read_utf();
            let off: bool = s.starts_with(&s!("-"));
            let p: Perk = Perks::named(&(if off { s.substring(1) } else { s.clone() }));
            let c: i32 = i.read_int();
            if !p.is_null() && off {
                self.box_.add(p);
                self.spare.set(p.ordinal(), min(c, p.most.get()));
            } else if !p.is_null() {
                self.slots.add(p);
                self.n.set(p.ordinal(), min(c, p.most.get()));
            }
        }
        self.art.set(Perks::named(&i.read_utf()));
        self.guardian.set(Perks::named(&i.read_utf()));
        self.risen.set(i.read_int());
        k = i.read_int();
        let l: List<Perk> = List::new();
        while rt::num::dec(&mut k) > 0 {
            let p: Perk = Perks::named(&i.read_utf());
            if !p.is_null() { l.add(p); }
        }
        if !l.is_empty() { self.offer.set(l.to_arr()); }
        self.count();
    }
    pub fn named(s: &Str) -> Perk {
        for p in Perk::st().ALL.iter() {
            if p.name().equals(s) { return p; }
        }
        Perk::NULL
    }
}

