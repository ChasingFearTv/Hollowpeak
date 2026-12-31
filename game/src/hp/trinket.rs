#[allow(unused_imports)]
use crate::prelude::*;

/// Small old things with a will of their own. Up to three are worn at once, each kind counts once.
/// Every one has quiet gifts (bonuses, like the ones of cards) and one thing that only it can do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Trinket(pub i16);
#[derive(Default)]
pub struct TrinketData {
    pub item: Fin<i32>,
    pub title: Fin<Str>,
    pub text: Fin<Str>,
    pub tale: Fin<Str>,
    pub where_: Fin<Str>,
    pub rarity: Fin<Rarity>,
    pub of: Fin<actor::Kind>,
    pub gifts: Fin<Arr<Any>>,
}
rt::kinds!(Trinket, TrinketData, TrinketStatics, "hp.Trinket", ["VOW_RING", "HOLLOW_CROWN", "COMPASS", "CHALICE", "GRIMOIRE", "SATCHEL", "KEY", "ROPE",
    "DRAUGHT"]);
/// What all of `Trinket` share.
#[derive(Default)]
pub struct TrinketStatics {
    pub ALL: Fin<Arr<Trinket>>,
    pub all: rt::shared::Kinds<Trinket, TrinketData>,
}
static TRINKET_STATICS: rt::shared::Statics<TrinketStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Trinket {
    pub const VOW_RING: Trinket = Trinket(0);
    pub const HOLLOW_CROWN: Trinket = Trinket(1);
    pub const COMPASS: Trinket = Trinket(2);
    pub const CHALICE: Trinket = Trinket(3);
    pub const GRIMOIRE: Trinket = Trinket(4);
    pub const SATCHEL: Trinket = Trinket(5);
    pub const KEY: Trinket = Trinket(6);
    pub const ROPE: Trinket = Trinket(7);
    pub const DRAUGHT: Trinket = Trinket(8);
    pub const WORN: i32 = 3;
    #[inline]
    pub fn st() -> &'static TrinketStatics { TRINKET_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TrinketStatics) {
        st.all.make(9, Trinket);
        Trinket::VOW_RING.construct(0, &s!("Vow Ring"), Rarity::VERY_RARE, &s!("A blow that would kill you leaves half a heart instead. The ring then rests for five minutes."), &s!("Two people promised to come back. One of them did."), actor::Kind::LICH, &s!("liches in their crypts"), &arr![Any::of(perk::Bonus::HEALTH), Any::of(4)]);
        Trinket::HOLLOW_CROWN.construct(1, &s!("Hollow Crown"), Rarity::LEGENDARY,
            &s!("The restless dead take you for their king and leave you alone, until you strike one of them."),
            &s!("It fits every head that has nothing left to lose."), actor::Kind::SEXTON, &s!("pale sextons, between the graves"),
            &arr![Any::of(perk::Bonus::MANA), Any::of(15)]);
        Trinket::COMPASS.construct(2, &s!("Cartographer's Compass"), Rarity::RARE,
            &s!("Points to the nearest lair and says how far it is. New places teach you more."), &s!("It never pointed north. Its owner never minded."),
            actor::Kind::SALT, &s!("saltbound captains, by their wrecks"), &arr![Any::of(perk::Bonus::FINDS), Any::of(0.35)]);
        Trinket::CHALICE.construct(3, &s!("Cinder Chalice"), Rarity::VERY_RARE, &s!("Every fourth blow sets your foe on fire. Flames hardly hurt you."),
            &s!("Whatever is poured into it, embers come out."), actor::Kind::WAX, &s!("wax pilgrims in their chapel"), &arr![Any::of(perk::Bonus::MELEE),
            Any::of(0.06)]);
        Trinket::GRIMOIRE.construct(4, &s!("Moth Grimoire"), Rarity::VERY_RARE, &s!("Its pages glow in the dark around you, and spells grow stronger by moonlight."), &s!("Opens by itself at dusk. Reads you, more than you read it."), actor::Kind::MOON, &s!("moon eaters in their glades"), &arr![Any::of(perk::Bonus::MANA), Any::of(25), Any::of(perk::Bonus::SPELL), Any::of(0.10)]);
        Trinket::SATCHEL.construct(5, &s!("Delver's Satchel"), Rarity::RARE, &s!("Ores and plants often give double, and things on the ground come to you from further away."), &s!("Always one pocket more than you counted."), actor::Kind::GUTTER, &s!("gutterkin chiefs in their dens"), &arr![Any::of(perk::Bonus::ORE), Any::of(0.30), Any::of(perk::Bonus::PLANT), Any::of(0.30), Any::of(perk::Bonus::REACH), Any::of(2.5)]);
        Trinket::KEY.construct(6, &s!("Vault Key"), Rarity::VERY_RARE, &s!("Chests that nobody has opened yet hold one more treasure, and luck is on your side."), &s!("Opens every lock but the one it was made for."), actor::Kind::WIDOW, &s!("iron widows in their vaults"), &arr![Any::of(perk::Bonus::LUCK), Any::of(0.6)]);
        Trinket::ROPE.construct(7, &s!("Ashen Rope"), Rarity::RARE, &s!("Climbing costs you next to nothing, and falls hurt half as much."),
            &s!("Braided from what was left of a burnt bell tower."), actor::Kind::DRAKE, &s!("belfry drakes, high up"), &arr![Any::of(perk::Bonus::CLIMB),
            Any::of(0.8), Any::of(perk::Bonus::FALL), Any::of(0.5)]);
        Trinket::DRAUGHT.construct(8, &s!("Waking Draught"), Rarity::RARE, &s!("Poison, webs and sleep find no hold on you, and you mend faster."),
            &s!("Do not open. Smelling it is quite enough."), actor::Kind::HAG, &s!("briar hags in the marsh"), &arr![Any::of(perk::Bonus::REGEN),
            Any::of(0.4)]);
        Fin::init(&st.ALL, Trinket::values());
    }
    pub fn construct(self, n: i32, title: &Str, rarity: Rarity, text: &Str, tale: &Str, of: actor::Kind, where_: &Str, gifts: &Arr<Any>) {
        Fin::init(&self.item, Items::TRINKET + n);
        Fin::init(&self.title, title.clone());
        Fin::init(&self.rarity, rarity);
        Fin::init(&self.text, text.clone());
        Fin::init(&self.tale, tale.clone());
        Fin::init(&self.of, of);
        Fin::init(&self.where_, where_.clone());
        Fin::init(&self.gifts, gifts.clone());
    }
    /// The quiet gifts in words.
    pub fn gifts(self) -> Str {
        let b: Text = Text::new();
        for i in (0..self.gifts.len()).step_by(2) {
            let v: f64 = self.gifts[i + 1].clone().number();
            let p: i32 = round(v * 100.) as i32;
            b.append(&(if i > 0 { s!(", ") } else { s!("") })).append(&(match self.gifts[i].clone().take::<perk::Bonus>() {
                perk::Bonus::HEALTH => { cat!("+", (v / 2.) as i32, " hearts") }
                perk::Bonus::MANA => { cat!("+", v as i32, " mana") }
                perk::Bonus::FINDS => { cat!(p, "% more from discoveries") }
                perk::Bonus::MELEE => { cat!("+", p, "% melee damage") }
                perk::Bonus::SPELL => { cat!("+", p, "% spell power") }
                perk::Bonus::ORE => { cat!(p, "% chance of double ore") }
                perk::Bonus::PLANT => { cat!(p, "% chance of double plants") }
                perk::Bonus::REACH => { s!("longer pull on things") }
                perk::Bonus::LUCK => { s!("more luck") }
                perk::Bonus::CLIMB => { cat!(p, "% easier climbing") }
                perk::Bonus::FALL => { cat!(p, "% softer falls") }
                perk::Bonus::REGEN => { cat!(p, "% faster healing") }
                _ => { cat!("+", p, "%") }
            }));
        }
        b.to_str()
    }
    pub fn of(item: i32) -> Trinket {
        if item >= Items::TRINKET && item < Items::TRINKET + Trinket::st().ALL.len() { Trinket::st().ALL[item - Items::TRINKET] } else { Trinket::NULL }
    }
    /// What a great one leaves behind besides everything else. Its masters in their lairs always have it.
    pub fn left(a: &Ref<Actor>) -> Trinket {
        let mut m: Ref<Mob> = Default::default();
        if a.bind_to(&mut m) && (!m.kin.peek().is_null() || m.called()) { return Trinket::NULL; }
        for t in Trinket::st().ALL.iter() {
            if t.of.get() == a.kind.get() {
                let mut m: Ref<Mob> = Default::default();
                return if a.bind_to(&mut m) && m.lord() || a.rnd.next_int_below(100) < 25 { t } else { Trinket::NULL };
            }
        }
        Trinket::NULL
    }
    pub fn any(r: &Random, q: Rarity) -> Trinket {
        let l: List<Trinket> = List::new();
        for t in Trinket::st().ALL.iter() {
            if t.rarity.get() == q { l.add(t); }
        }
        if l.is_empty() { Trinket::NULL } else { l.get(r.next_int_below(l.size())) }
    }
}

/// The three places of the hero, and what the things in them do.
#[derive(Default)]
#[repr(C)]
pub struct Set {
    pub s: Fin<Arr<Ref<items::Stack>>>,
    pub p: Fin<Ref<Player>>,
    pub sum: Fin<Arr<f64>>,
    pub blows: Var<i32>,
    pub vow: Var<f64>,
    pub say: Var<f64>,
    pub seek: Var<f64>,
    pub lair: Var<Arr<f64>>,
    pub told: Var<bool>,
}
impl rt::Obj for Set {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 416, name: "hp.Trinket$Set", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.sum, to);
        rt::cycles::see(&self.lair, to);
    }
}
#[allow(dead_code)]
impl Set {
    pub fn new(p: &Ref<Player>) -> Ref<Set> {
        let it = Ref::<Set>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Player>) {
        Fin::init(&self.s, Arr::<Ref<items::Stack>>::new(Trinket::WORN));
        Fin::init(&self.sum, Arr::<f64>::new(perk::Bonus::values().len()));
        Fin::init(&self.p, p.clone());
    }
    pub fn has(&self, t: Trinket) -> bool {
        for q in self.s.slice() {
            if !q.is_null() && q.id.get() == t.item.get() { return true; }
        }
        false
    }
    pub fn of(&self, b: perk::Bonus) -> f64 { self.sum[b.ordinal()] }
    /// Seconds until the vow holds again.
    pub fn vow(&self) -> f64 { max(0., self.vow.get()) }
    /// Something was put on or taken off.
    pub fn changed(&self) {
        self.sum.fill(0.);
        for t in Trinket::st().ALL.iter() {
            if self.has(t) {
                {
                    let mut i: i32 = 0;
                    while i < t.gifts.len() {
                        {
                            let to = &self.sum; let at = t.gifts[i].clone().take::<perk::Bonus>().ordinal(); let was = to[at]; to.set(at, was + t.gifts[i
                                + 1].clone().number());
                        };
                        i += 2;
                    }
                }
            }
        }
        self.lair.set(Arr::NULL);
        self.seek.set(0.);
        self.p.limits();
    }
    /// Puts one on from a slot of the bag; the place of the oldest is taken when all three are full.
    pub fn wear(&self, b: &Ref<Bag>, i: i32) -> bool {
        let q: Ref<items::Stack> = b.s[i].clone();
        let t: Trinket = if q.is_null() { Trinket::NULL } else { Trinket::of(q.id.get()) };
        if t.is_null() { return false; }
        if self.has(t) {
            self.p.g.toast(&s!("You wear one already"));
            return false;
        }
        let mut k: i32 = 0;
        while k < Trinket::WORN && !self.s[k].is_null() { k += 1; }
        let mut old: Ref<items::Stack> = Ref::NULL;
        if k == Trinket::WORN {
            k = 0;
            old = self.s[0].clone();
        }
        self.s.set(k, q.clone());
        b.s.set(i, old.clone());
        b.changes.add(1);
        self.put(t);
        true
    }
    pub fn put(&self, t: Trinket) {
        self.changed();
        self.p.a.feel(face::Feel::PROUD, 2.);
        self.p.g.sound.ui(&s!("goal"), 0.45, 1.4);
        self.p.g.toast(&cat!(t.title, ": ", t.text));
        self.p.g.goal(&s!("trinket"));
        for i in 0..26 {
            let q: f64 = i as f64 * 0.7;
            self.p.g.fx.add(Fx::STAR, self.p.a.m.x() + q.cos() * 0.5, self.p.a.m.y() + 0.3 + i as f64 * 0.06, self.p.a.m.z() + q.sin() * 0.5, 0., 0.6, 0.,
                0.13, 0.9, t.rarity.get().argb(), 4., 0., 0.3);
        }
    }
    /// The hero would die now.
    pub fn saves(&self) -> bool {
        if !self.has(Trinket::VOW_RING) || self.vow.get() > 0. { return false; }
        let g: Ref<Game> = self.p.g.clone();
        let a: Ref<Actor> = self.p.a.clone();
        self.vow.set(300.);
        self.told.set(false);
        a.set_hp(1.);
        a.set_poison(a.set_burning(a.set_bleeding(a.set_frozen(0.))));
        a.set_hurt_by(0.);
        g.later(0., &{
            let a = a.clone();
            let g = g.clone();
            let this = me(self);
            fun!(move || {
                this.p.perks.shock(a.m.x(), a.m.y() + 1., a.m.z(), 4.5, 4., 9., 3., &Ref::NULL, 0xffffe0a0_u32 as i32);
                for i in 0..60 {
                    g.fx.add(Fx::STAR, a.m.x(), a.m.y() + 1., a.m.z(), a.rnd.next_gaussian() * 3., a.rnd.next_gaussian() * 3., a.rnd.next_gaussian() * 3.,
                        0.16, 1., 0xffffe6b0_u32 as i32, 6., 0., 1.);
                }
            })
        });
        g.sound.ui(&s!("bell"), 0.8, 1.6);
        g.slow(0.35, 0.9);
        g.hud.banner(&s!("The vow holds"), &s!("The ring rests for five minutes"));
        true
    }
    /// The hero hit somebody.
    pub fn hit(&self, o: &Ref<Mob>, melee: bool) {
        if !melee || !self.has(Trinket::CHALICE) || (self.blows.inc() + 1) % 4 != 0 { return; }
        o.set_burning(max(o.burning(), 4.));
        let g: Ref<Game> = self.p.g.clone();
        let e: Arr<f64> = o.mid();
        g.fx.burst(Fx::SPARK, 26, e[0], e[1], e[2], 0.3, 3.5, 0.13, 0.8, 0xffff8a38_u32 as i32, 6., 3.);
        g.sound.at(&s!("spell_fire"), e[0], e[1], e[2], 0.5, 1.4);
    }
    /// Share of the harm of fire that is felt.
    pub fn fire(&self) -> f64 { if self.has(Trinket::CHALICE) { 0.3 } else { 1. } }
    /// The dead bow.
    pub fn king(&self, o: &Ref<Actor>) -> bool {
        let mut m: Ref<Mob> = Default::default();
        self.has(Trinket::HOLLOW_CROWN) && Set::dead(o.kind.get()) && !(o.bind_to(&mut m) && (m.last() == self.p.a || m.role() == Dungeon::BOSS))
    }
    pub fn dead(k: actor::Kind) -> bool {
        match k {
            actor::Kind::BONELING | actor::Kind::WRAITH | actor::Kind::LICH | actor::Kind::SEXTON | actor::Kind::SALT => { true }
            _ => { false }
        }
    }
    pub fn update(&self, dt: f64) {
        let a: Ref<Actor> = self.p.a.clone();
        let g: Ref<Game> = self.p.g.clone();
        self.vow.sub(dt);
        if self.vow.get() <= 0. && !self.told.get() {
            self.told.set(true);
            if self.vow.get() > -1. && self.has(Trinket::VOW_RING) { g.toast(&s!("The vow ring is awake again")); }
        }
        if self.has(Trinket::DRAUGHT) {
            a.set_poison(0.);
            a.set_webbed(0.);
        }
        if self.has(Trinket::GRIMOIRE) && !a.dead() {
            let night: bool = (g.sky.day.get() as f64) < 0.3;
            let dark: f64 = if night { 1. } else { 1. - g.world.peek().light(a.m.x(), a.m.y() + 1.5, a.m.z())[0] };
            self.sum.set(perk::Bonus::SPELL.ordinal(), if night { 0.25 } else { 0.10 });
            if dark > 0.4 {
                g.light(a.m.x(), a.m.y() + 2.3, a.m.z(), 0.55 * dark, 0.62 * dark, 1. * dark, 11.);
                if a.rnd.next_double() < dt * 2. {
                    g.fx.add(Fx::STAR, a.m.x() + a.rnd.next_gaussian() * 0.6, a.m.y() + 1. + a.rnd.next_double() * 1.4, a.m.z() + a.rnd.next_gaussian() * 0.6,
                        0., 0.2, 0., 0.09, 2., 0xffb8c4ff_u32 as i32, 3., 0., 0.3);
                }
            }
        }
        if self.has(Trinket::COMPASS) && self.seek.put(self.seek.get() - dt) < 0. {
            self.seek.set(2.);
            self.lair.set(g.lair_near(a.m.x(), a.m.z()));
        }
    }
    /// Where the compass points: x, z, or null.
    pub fn points(&self) -> Arr<f64> { if self.has(Trinket::COMPASS) { self.lair.get() } else { Arr::NULL } }
    pub fn write(&self, o: &Output) {
        for q in self.s.slice() { Bag::write_2(o, q); }
        o.write_double(max(0., self.vow.get()));
    }
    pub fn read(&self, i: &Input) {
        for k in 0..Trinket::WORN { self.s.set(k, Bag::read(i)); }
        self.vow.set(i.read_double());
        self.told.set(self.vow.get() <= 0.);
        self.changed();
    }
}

