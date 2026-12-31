#[allow(unused_imports)]
use crate::prelude::*;

/// The twenty enchantments of the Enchanter. Each has levels, and every level is paid for with Enchantment Points, which the hero earns by doing things.
/// Any weapon, tool, garment or piece of armor can carry any number of them. They are apart from the inborn powers of rare things (Power, Wear.Boon).
/// Saved by name: the order may change, names may not.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Charm(pub i16);
#[derive(Default)]
pub struct CharmData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
    pub on: Fin<On>,
    pub top: Fin<i32>,
    pub base: Fin<i32>,
    pub color: Fin<i32>,
    /// How much one level brings.
    pub step: Fin<f64>,
}
rt::kinds!(Charm, CharmData, CharmStatics, "hp.Charm", ["SHARPNESS", "SMITE", "BANE", "KEEN", "FLAME", "FROST", "VENOM", "SHOVE", "HASTE", "DIG", "PROSPECT",
    "STURDY", "GUARD", "FIREWARD", "SPELLWARD", "RENEWAL", "MAGNET", "LEAP", "GILLS", "OWL"]);
/// What all of `Charm` share.
#[derive(Default)]
pub struct CharmStatics {
    pub LIST: Fin<Arr<Charm>>,
    pub ROMAN: Fin<Arr<Str>>,
    pub all: rt::shared::Kinds<Charm, CharmData>,
}
static CHARM_STATICS: rt::shared::Statics<CharmStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Charm {
    pub const SHARPNESS: Charm = Charm(0);
    pub const SMITE: Charm = Charm(1);
    pub const BANE: Charm = Charm(2);
    pub const KEEN: Charm = Charm(3);
    pub const FLAME: Charm = Charm(4);
    pub const FROST: Charm = Charm(5);
    pub const VENOM: Charm = Charm(6);
    pub const SHOVE: Charm = Charm(7);
    pub const HASTE: Charm = Charm(8);
    pub const DIG: Charm = Charm(9);
    pub const PROSPECT: Charm = Charm(10);
    pub const STURDY: Charm = Charm(11);
    pub const GUARD: Charm = Charm(12);
    pub const FIREWARD: Charm = Charm(13);
    pub const SPELLWARD: Charm = Charm(14);
    pub const RENEWAL: Charm = Charm(15);
    pub const MAGNET: Charm = Charm(16);
    pub const LEAP: Charm = Charm(17);
    pub const GILLS: Charm = Charm(18);
    pub const OWL: Charm = Charm(19);
    // Saved behind the name of the thing, so that worlds from before there were enchantments still open.
    pub const MARK: u16 = '\u{1}' as u16;
    #[inline]
    pub fn st() -> &'static CharmStatics { CHARM_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static CharmStatics) {
        st.all.make(20, Charm);
        Charm::SHARPNESS.construct(&s!("Sharpness"), On::ARMS, 5, 20, 8., &s!("{} % more damage with every hit"), 0xffd0d8e8_u32 as i32);
        Charm::SMITE.construct(&s!("Smite"), On::ARMS, 4, 18, 15., &s!("{} % more damage to bonelings and wraiths"), 0xffffe8a0_u32 as i32);
        Charm::BANE.construct(&s!("Beastbane"), On::ARMS, 4, 18, 15., &s!("{} % more damage to animals and crawling things"), 0xffb8d878_u32 as i32);
        Charm::KEEN.construct(&s!("Keen Edge"), On::ARMS, 3, 30, 7., &s!("{} % chance that a hit does double damage"), 0xffff9a6a_u32 as i32);
        Charm::FLAME.construct(&s!("Flame"), On::ARMS, 3, 30, 25., &s!("{} % chance to set the target on fire"), 0xffff7a30_u32 as i32);
        Charm::FROST.construct(&s!("Frostbite"), On::ARMS, 3, 30, 25., &s!("{} % chance to freeze the target slow"), 0xff9adcff_u32 as i32);
        Charm::VENOM.construct(&s!("Venom"), On::ARMS, 3, 28, 25., &s!("{} % chance to poison the target"), 0xffa0e050_u32 as i32);
        Charm::SHOVE.construct(&s!("Knockback"), On::ARMS, 3, 15, 35., &s!("Hits push {} % harder"), 0xffd8c0a0_u32 as i32);
        Charm::HASTE.construct(&s!("Swift Strikes"), On::MELEE, 3, 32, 7., &s!("Swings {} % faster"), 0xff7af0e0_u32 as i32);
        Charm::DIG.construct(&s!("Efficiency"), On::DIGGERS, 5, 18, 25., &s!("Digs and chops {} % faster"), 0xfff0c860_u32 as i32);
        Charm::PROSPECT.construct(&s!("Prospecting"), On::DIGGERS, 3, 40, 15., &s!("{} % chance that ore gives twice as much"), 0xffffd25a_u32 as i32);
        Charm::STURDY.construct(&s!("Sturdiness"), On::ALL, 3, 22, 25., &s!("Wears out {} % slower"), 0xffa8b0b8_u32 as i32);
        Charm::GUARD.construct(&s!("Protection"), On::WORN, 4, 20, 3., &s!("{} % less harm from every blow"), 0xff8ab0e8_u32 as i32);
        Charm::FIREWARD.construct(&s!("Fire Ward"), On::WORN, 3, 18, 12., &s!("{} % less harm from fire, and flames die sooner"), 0xffff8a5a_u32 as i32);
        Charm::SPELLWARD.construct(&s!("Spell Ward"), On::WORN, 3, 22, 10., &s!("{} % less harm from magic"), 0xffc08aff_u32 as i32);
        Charm::RENEWAL.construct(&s!("Second Wind"), On::CHEST, 3, 40, 1., &s!("Below a third of your health, wounds close at speed {}"),
            0xffff8aa8_u32 as i32);
        Charm::MAGNET.construct(&s!("Magnetism"), On::LEGS, 3, 20, 2., &s!("Things on the ground come to you from {} m farther"), 0xffe86a6a_u32 as i32);
        Charm::LEAP.construct(&s!("Leaping"), On::FEET, 3, 24, 20., &s!("Jump {} % higher, and falls hurt that much less"), 0xffb0f0b0_u32 as i32);
        Charm::GILLS.construct(&s!("Deep Breath"), On::HEAD, 3, 18, 100., &s!("Hold your breath {} % longer"), 0xff5ab8e8_u32 as i32);
        Charm::OWL.construct(&s!("Night Eyes"), On::HEAD, 2, 35, 1., &s!("A soft light in the dark that only you carry, strength {}"), 0xffd8f0a8_u32 as i32);
        Fin::init(&st.LIST, Charm::values());
        Fin::init(&st.ROMAN, arr![s!(""), s!("I"), s!("II"), s!("III"), s!("IV"), s!("V")]);
    }
    pub fn construct(self, t: &Str, o: On, top: i32, base: i32, step: f64, about: &Str, color: i32) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.on, o);
        Fin::init(&self.top, top);
        Fin::init(&self.base, base);
        Fin::init(&self.step, step);
        Fin::init(&self.about, about.clone());
        Fin::init(&self.color, color);
    }
    /// What it does at a level.
    pub fn text(self, l: i32) -> Str { self.about.replace(&s!("{}"), &cat!(round(self.step.get() * l as f64) as i32)) }
    /// Enchantment Points for going from the level before to this one: every level asks for much more, and clever heads need less.
    pub fn cost(self, level: i32, skills: &Arr<i32>) -> i32 {
        round(self.base.get() as f64 * (level as f64).powf(1.55) * max(0.6, 1. - (skills[Skill::INTELLIGENCE.ordinal()] - 10) as f64 * 0.03)) as i32
    }
    pub fn fits(self, t: &Ref<items::Tool>) -> bool {
        match self.on.get() {
            On::ARMS | On::ALL => { true }
            On::MELEE => { !t.type_.get().gun() }
            On::DIGGERS => { t.type_.get().digs() || t.type_.get() == items::Type::GREATAXE }
            _ => { false }
        }
    }
    pub fn fits_1(self, w: &Ref<Wear>) -> bool {
        match self.on.get() {
            On::WORN | On::ALL => { true }
            On::HEAD => { w.slot.get() == wear::Slot::HEAD }
            On::CHEST => { w.slot.get() == wear::Slot::CHEST }
            On::LEGS => { w.slot.get() == wear::Slot::LEGS }
            On::FEET => { w.slot.get() == wear::Slot::FEET }
            _ => { false }
        }
    }
    pub fn fits_stack(self, s: &Ref<items::Stack>) -> bool {
        if !s.tool.peek().is_null() { self.fits(&s.tool.get()) } else { !s.wear.peek().is_null() && self.fits_1(&s.wear.get()) }
    }
    pub fn of(s: &Ref<items::Stack>) -> Arr<i8> {
        if !s.tool.peek().is_null() { s.tool.peek().charms.clone() } else if !s.wear.peek().is_null() { s.wear.peek().charms.clone() } else { Arr::<i8>::new(Charm::st().LIST.len()) }
    }
    /// Share of blows, of ten thousand things, at this level: 0 to 1.
    pub fn part(self, l: i32) -> f64 { self.step.get() * l as f64 / 100. }
    /// Raises an enchantment on a thing to a level.
    pub fn put(s: &Ref<items::Stack>, c: Charm, l: i32) {
        if !s.tool.peek().is_null() { Charm::put_3(&s.tool.get(), c, l); } else if !s.wear.peek().is_null() { s.wear.peek().charms.set(c.ordinal(), l as i8); }
    }
    pub fn put_3(t: &Ref<items::Tool>, c: Charm, l: i32) {
        if c == Charm::HASTE {
            t.weapon.speed.set(t.weapon.speed.get() * ((1. + c.part(l)) / (1. + c.part(t.charms[c.ordinal()] as i32))));
        }
        t.charms.set(c.ordinal(), l as i8);
    }
    /// What was enchanted stays so when a thing is copied, upgraded or given a power.
    pub fn keep(from: &Ref<items::Tool>, to: &Ref<items::Tool>) -> Ref<items::Tool> {
        for c in Charm::st().LIST.iter() { Charm::put_3(to, c, from.charms[c.ordinal()] as i32); }
        to.clone()
    }
    pub fn keep_2(from: &Ref<Wear>, to: &Ref<Wear>) -> Ref<Wear> {
        from.charms.copy_to(0, &to.charms, 0, Charm::st().LIST.len());
        to.clone()
    }
    /// Names of what a thing carries, with levels, or an empty text.
    pub fn list(l: &Arr<i8>) -> Str {
        let s: Text = Text::new();
        for c in Charm::st().LIST.iter() {
            if l[c.ordinal()] as i32 > 0 {
                s.append(&(if s.is_empty() { s!("") } else { s!(", ") })).append(&c.title).append(&(' ' as u16)).append(&Charm::st().ROMAN[l[c.ordinal()] as i32].clone());
            }
        }
        s.to_str()
    }
    pub fn pack(name: &Str, l: &Arr<i8>) -> Str {
        let s: Text = Text::of(name);
        for c in Charm::st().LIST.iter() {
            if l[c.ordinal()] as i32 > 0 { s.append(&Charm::MARK).append(&c.name()).append(&(' ' as u16)).append(&(l[c.ordinal()] as i32)); }
        }
        s.to_str()
    }
    /// The plain name; what follows it goes into the given levels.
    pub fn unpack(s: &Str, to: &Arr<i8>) -> Str {
        let q: Arr<Str> = s.split(&cat!(Charm::MARK));
        for i in 1..q.len() {
            for c in Charm::st().LIST.iter() {
                if q[i].clone().starts_with(&cat!(c.name(), " ")) {
                    to.set(c.ordinal(), max(0, min(c.top.get(), parse_int(&q[i].clone().substring(c.name().len() + 1)))) as i8);
                }
            }
        }
        q[0].clone()
    }
    // ------------------------------------------------------------ at work
    /// Factor on the damage of a blow.
    pub fn blow(t: &Ref<items::Tool>, to: &Ref<Actor>, r: &Random) -> f64 {
        let mut k: f64 = 1. + Charm::SHARPNESS.part(t.charm(Charm::SHARPNESS));
        if to.kind.get() == actor::Kind::BONELING || to.kind.get() == actor::Kind::WRAITH { k += Charm::SMITE.part(t.charm(Charm::SMITE)); }
        if Charm::beast(to.kind.get()) { k += Charm::BANE.part(t.charm(Charm::BANE)); }
        if r.next_double() < Charm::KEEN.part(t.charm(Charm::KEEN)) { k *= 2.; }
        k
    }
    pub fn beast(k: actor::Kind) -> bool {
        match k {
            actor::Kind::SHEEP | actor::Kind::BOAR | actor::Kind::HEN | actor::Kind::WOLF | actor::Kind::DEER | actor::Kind::COW | actor::Kind::PIG | actor::Kind::RABBIT | actor::Kind::GATOR | actor::Kind::HORSE | actor::Kind::DONKEY | actor::Kind::CAMEL | actor::Kind::BEAR | actor::Kind::CAT | actor::Kind::WEAVER | actor::Kind::SKITTER | actor::Kind::QUEEN => { true }
            _ => { false }
        }
    }
    /// What a hit leaves behind.
    pub fn mark(t: &Ref<items::Tool>, to: &Ref<Actor>, r: &Random) {
        if r.next_double() < Charm::FLAME.part(t.charm(Charm::FLAME)) && to.m.wet() <= 0.3 { to.set_burning(max(to.burning(), 1.5
            + t.charm(Charm::FLAME) as f64)); }
        if r.next_double() < Charm::FROST.part(t.charm(Charm::FROST)) { to.set_frozen(max(to.frozen(), 1.5 + t.charm(Charm::FROST) as f64)); }
        if r.next_double() < Charm::VENOM.part(t.charm(Charm::VENOM)) && to.kind.get() != actor::Kind::GOLEM && to.kind.get() != actor::Kind::BONELING
            && to.kind.get() != actor::Kind::GARGOYLE { to.set_poison(max(to.poison(), (2 + 2 * t.charm(Charm::VENOM)) as f64)); }
    }
}

/// What an enchantment can go on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct On(pub i16);
#[derive(Default)]
pub struct OnData { pub label: Fin<Str>, }
rt::kinds!(On, OnData, OnStatics, "hp.Charm.On", ["ARMS", "MELEE", "DIGGERS", "ALL", "WORN", "HEAD", "CHEST", "LEGS", "FEET"]);
/// What all of `On` share.
#[derive(Default)]
pub struct OnStatics { pub all: rt::shared::Kinds<On, OnData>, }
static ON_STATICS: rt::shared::Statics<OnStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl On {
    pub const ARMS: On = On(0);
    pub const MELEE: On = On(1);
    pub const DIGGERS: On = On(2);
    pub const ALL: On = On(3);
    pub const WORN: On = On(4);
    pub const HEAD: On = On(5);
    pub const CHEST: On = On(6);
    pub const LEGS: On = On(7);
    pub const FEET: On = On(8);
    #[inline]
    pub fn st() -> &'static OnStatics { ON_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static OnStatics) {
        st.all.make(9, On);
        On::ARMS.construct(&s!("Weapons and tools"));
        On::MELEE.construct(&s!("Weapons and tools you swing"));
        On::DIGGERS.construct(&s!("Pickaxes, axes, shovels, hammers"));
        On::ALL.construct(&s!("Everything"));
        On::WORN.construct(&s!("Armor and clothes"));
        On::HEAD.construct(&s!("Head"));
        On::CHEST.construct(&s!("Chest"));
        On::LEGS.construct(&s!("Legs"));
        On::FEET.construct(&s!("Feet"));
    }
    pub fn construct(self, l: &Str) { Fin::init(&self.label, l.clone()); }
}

