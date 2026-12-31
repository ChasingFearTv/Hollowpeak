#[allow(unused_imports)]
use crate::prelude::*;

/// What the hero has learned from books, people and trying things out: brews, enchantments, and the books themselves. Also the potions that work right now.
#[derive(Default)]
#[repr(C)]
pub struct Lore {
    pub g: Fin<Ref<Game>>,
    pub brews: Fin<Set<Brew>>,
    pub powers: Fin<Set<Power>>,
    pub boons: Fin<Set<wear::Boon>>,
    /// Books that were read, in that order.
    pub books: Fin<Set<Book>>,
    pub left: Fin<Arr<f64>>,
    pub mend: Var<f64>,
    /// Things learned since the journal was last open, for the little star at its tab.
    pub fresh: Var<i32>,
    /// Seconds a night in a bed still helps: real time, not the clock of the world.
    pub rested: Var<f64>,
}
impl rt::Obj for Lore {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 294, name: "hp.Lore", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.brews, to);
        rt::cycles::see(&self.powers, to);
        rt::cycles::see(&self.boons, to);
        rt::cycles::see(&self.books, to);
        rt::cycles::see(&self.left, to);
    }
}
/// What all of `Lore` share.
#[derive(Default)]
pub struct LoreStatics { pub RESTED: Fin<Map<perk::Bonus, f64>>, }
static LORE_STATICS: rt::shared::Statics<LoreStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Lore {
    pub const REST: f64 = (30 * 60) as f64;
    pub const RESTED_TEXT: Str = s!("15 % more damage, 10 % less harm, faster feet and digging, 20 % more experience, and wounds close by themselves");
    #[inline]
    pub fn st() -> &'static LoreStatics { LORE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LoreStatics) {
        Fin::init(&st.RESTED, Map::of([(perk::Bonus::MELEE, 0.15), (perk::Bonus::GUN, 0.15), (perk::Bonus::SPELL, 0.15), (perk::Bonus::HARM, 0.10),
            (perk::Bonus::SPEED, 0.08), (perk::Bonus::DIG, 0.20), (perk::Bonus::LEARN, 0.20)]));
    }
    pub fn new(g: &Ref<Game>) -> Ref<Lore> {
        let it = Ref::<Lore>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.brews, Set::of_sorted([Brew::HEALING]));
        Fin::init(&self.powers, Set::sorted());
        Fin::init(&self.boons, Set::sorted());
        Fin::init(&self.books, Set::linked());
        Fin::init(&self.left, Arr::<f64>::new(Brew::st().ALL.len()));
        Fin::init(&self.g, g.clone());
    }
    pub fn knows(&self, b: Brew) -> bool { self.brews.contains(&b) }
    pub fn knows_1(&self, p: Power) -> bool { self.powers.contains(&p) }
    pub fn knows_boon(&self, b: wear::Boon) -> bool { self.boons.contains(&b) }
    pub fn brews(&self) -> i32 { self.brews.size() }
    pub fn runes(&self) -> i32 { self.powers.size() + self.boons.size() }
    // ------------------------------------------------------------ learning
    pub fn learn(&self, b: Brew) -> bool { self.brews.add(b) && self.news(&cat!("New recipe: ", b.title)) }
    pub fn learn_1(&self, p: Power) -> bool { p != Power::NONE && self.powers.add(p) && self.news(&cat!("New enchantment: ", p.title)) }
    pub fn learn_boon(&self, b: wear::Boon) -> bool {
        b != wear::Boon::NONE && self.boons.add(b) && self.news(&cat!("New enchantment: ", b.title))
    }
    pub fn news(&self, s: &Str) -> bool {
        self.fresh.add(1);
        self.g.toast(s);
        self.g.sound.ui(&s!("goal"), 0.4, 1.15);
        self.g.player.peek().growth.find(Growth::PAGES);
        true
    }
    /// Opens a book, and learns what it teaches the first time.
    pub fn read(&self, b: Book) {
        let first: bool = self.books.add(b);
        self.g.menu.read(&b.title, &cat!(b.text, "\n", b.author));
        if !first { return; }
        self.fresh.add(1);
        if !b.brew.get().is_null() && self.learn(b.brew.get()) || !b.power.get().is_null() && self.learn_1(b.power.get()) || !b.boon.get().is_null()
            && self.learn_boon(b.boon.get()) { return; }
        self.g.player.peek().growth.find(Growth::PAGES / 2.);
    }
    /// What a herbalist or an enchanter would teach next, or null.
    pub fn lesson(&self, m: &Ref<Mob>) -> Any {
        let l: List<Any> = List::new();
        if m.job() == Job::HERBALIST {
            for b in Brew::st().ALL.iter() {
                if !self.knows(b) { l.add(Any::of(b)); }
            }
        } else {
            for p in Power::values().iter() {
                if p != Power::NONE && !self.knows_1(p) { l.add(Any::of(p)); }
            }
            for b in wear::Boon::values().iter() {
                if b != wear::Boon::NONE && !self.knows_boon(b) { l.add(Any::of(b)); }
            }
        }
        if l.is_empty() { Any::NULL } else { l.get(floor_mod_l(m.npc_key() * 31 + 7, l.size() as i64) as i32) }
    }
    // ------------------------------------------------------------ potions at work
    /// Seconds a potion still works.
    pub fn left(&self, b: Brew) -> f64 { self.left[b.ordinal()] }
    pub fn on(&self, b: Brew) -> bool { self.left[b.ordinal()] > 0. }
    pub fn of(&self, q: perk::Bonus) -> f64 {
        let mut v: f64 = if self.rested.get() > 0. { Lore::st().RESTED.get_or_default(&q, 0.) } else { 0. };
        for b in Brew::st().ALL.iter() {
            if b.bonus.get() == q && self.on(b) { v += b.strength.get(); }
        }
        v
    }
    pub fn rest(&self) {
        self.rested.set(Lore::REST);
        self.g.player.peek().limits();
    }
    pub fn drink(&self, b: Brew) {
        let p: Ref<Player> = self.g.player.get();
        let a: Ref<Actor> = p.a.clone();
        if b == Brew::HEALING {
            self.mend.add(14.);
            self.g.later(1.2, &{
                let this = me(self);
                fun!(move || { this.g.voices.remark(&s!("heal")); })
            });
        }
        if b == Brew::STARWATER { p.mana.set(min(p.max_mana(), p.mana.get() + 45.)); }
        if b == Brew::GRAVEMIST { p.perks.vanish(b.lasts.get()); }
        if b.lasts.get() > 0. { self.left.set(b.ordinal(), b.lasts.get()); }
        for i in 0..26 {
            self.g.fx.add(Fx::STAR, a.m.x() + self.g.rnd.next_gaussian() * 0.3, a.m.y() + 0.3 + self.g.rnd.next_double() * 1.4, a.m.z()
                + self.g.rnd.next_gaussian() * 0.3, 0., 1. + self.g.rnd.next_double(), 0., 0.13, 1., 0xff000000_u32 as i32 | b.color.get(), 5., -0.5, 0.8);
        }
        self.g.sound.ui(&s!("spell_soft"), 0.5, 1.5);
        self.g.toast(&cat!(b.title, ": ", b.about.substring_to(0, 1).to_lower_case(), b.about.substring(1)));
        p.limits();
    }
    pub fn update(&self, dt: f64) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if a.dead() {
            self.left.fill(0.);
            self.mend.set(0.);
            return;
        }
        if self.rested.get() > 0. {
            a.set_hp(min(a.max(), a.hp() + dt * 0.25));
            if self.rested.put(self.rested.get() - dt) <= 0. {
                self.rested.set(0.);
                self.g.toast(&s!("You are no longer well rested. A night in a bed helps"));
                self.g.player.peek().limits();
            }
        }
        if self.mend.get() > 0. {
            let v: f64 = min(self.mend.get(), dt * 4.);
            self.mend.sub(v);
            a.set_hp(min(a.max(), a.hp() + v));
        }
        for b in Brew::st().ALL.iter() {
            let i: i32 = b.ordinal();
            if self.left[i] <= 0. { continue; }
            if b == Brew::GRAVEMIST && !self.g.player.peek().perks.hidden() { self.left.set(i, 0.); }
            if self.left.put(i, self.left[i] - dt) <= 0. {
                self.left.set(i, 0.);
                self.g.toast(&cat!(b.title, " wears off"));
                self.g.player.peek().limits();
            }
        }
        if self.on(Brew::OWL) && ((self.g.sky.day.get() as f64) < 0.3 || self.g.world.peek().light(a.m.x(), a.m.y() + 1.,
            a.m.z())[0] < 0.35) { self.g.light(a.m.x(), a.m.y() + 1.9, a.m.z(), 0.62, 0.74, 0.56, 16.); }
    }
    /// For tests and new worlds.
    pub fn forget(&self) {
        self.brews.clear();
        self.brews.add(Brew::HEALING);
        self.powers.clear();
        self.boons.clear();
        self.books.clear();
        self.left.fill(0.);
        self.mend.set(0.);
        self.fresh.set(0);
        self.rested.set(0.);
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.brews.size());
        for b in self.brews.iter() { o.write_utf(&b.name()); }
        o.write_int(self.powers.size());
        for b in self.powers.iter() { o.write_utf(&b.name()); }
        o.write_int(self.boons.size());
        for b in self.boons.iter() { o.write_utf(&b.name()); }
        o.write_int(self.books.size());
        for b in self.books.iter() { o.write_utf(&b.name()); }
        for v in self.left.iter() { o.write_double(v); }
        o.write_int(self.fresh.get());
        o.write_double(self.rested.get());
    }
    pub fn read_1(&self, i: &Input) {
        self.forget();
        macro_rules! row {
            ($t:ty, $to:ident) => {
                for _ in 0..i.read_int() {
                    let n = i.read_utf(); if let Some(v) = <$t>::values().iter().find(|v| v.name().equals(&n)) { self.$to.add(v); }
                }
            }
        } // others are no longer part of the game
        row!(Brew, brews); row!(Power, powers); row!(wear::Boon, boons); row!(Book, books);
        for k in 0..self.left.len() { self.left.set(k, i.read_double()); }
        self.fresh.set(i.read_int()); self.rested.set(i.read_double());
    }
}

