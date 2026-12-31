#[allow(unused_imports)]
use crate::prelude::*;

/// A piece of clothing or armor: where it is worn, what it is made of, its rarity and its colour.
#[derive(Default)]
#[repr(C)]
pub struct Wear {
    pub slot: Fin<Slot>,
    pub made: Fin<i32>,
    pub rarity: Fin<Rarity>,
    pub boon: Fin<Boon>,
    pub used: Var<i32>,
    /// Cloth colour, or -1 for the material's own.
    pub dye: Var<i32>,
    pub name: Var<Str>,
    /// Levels of the enchantments on it, by number.
    pub charms: Fin<Arr<i8>>,
}
impl rt::Obj for Wear {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 429, name: "hp.Wear", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.slot, to);
        rt::cycles::see(&self.rarity, to);
        rt::cycles::see(&self.boon, to);
        rt::cycles::see(&self.charms, to);
    }
}
/// What all of `Wear` share.
#[derive(Default)]
pub struct WearStatics {
    pub NAMES: Fin<Arr<Arr<Str>>>,
    pub LEGEND: Fin<Arr<Str>>,
}
static WEAR_STATICS: rt::shared::Statics<WearStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Wear {
    #[inline]
    pub fn st() -> &'static WearStatics { WEAR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WearStatics) {
        Fin::init(&st.NAMES, arr![arr![s!("Hood"), s!("Tunic"), s!("Trousers"), s!("Shoes"), s!("Cloak"), s!("Targe")], arr![s!("Cap"), s!("Jerkin"),
            s!("Leggings"), s!("Boots"), s!("Mantle"), s!("Buckler")], arr![s!("Helm"), s!("Cuirass"), s!("Greaves"), s!("Sabatons"), s!("Warcloak"),
            s!("Shield")]]);
        Fin::init(&st.LEGEND, arr![s!("Dawnwarden's"), s!("Stormcrown"), s!("Starwoven"), s!("Wyrmguard"), s!("Moonlit King's"), s!("Ashen Saint's"),
            s!("Tidecaller's"), s!("Everwinter"), s!("Sunforged"), s!("Last Queen's"), s!("Skybound"), s!("Hollow Lord's")]);
    }
    pub fn new(s: Slot, made: i32, r: Rarity, b: Boon) -> Ref<Wear> {
        let it = Ref::<Wear>::alloc(); it.construct(s, made, r, b); it
    }
    pub fn construct(&self, s: Slot, made: i32, r: Rarity, b: Boon) {
        self.dye.set(-1);
        Fin::init(&self.charms, Arr::<i8>::new(Charm::st().LIST.len()));
        Fin::init(&self.slot, s);
        Fin::init(&self.made, max(0, min(Materials::st().GUARDS.len() - 1, made)));
        Fin::init(&self.rarity, r);
        Fin::init(&self.boon, b);
        self.name.set(self.title());
    }
    pub fn guard(&self) -> Ref<materials::Guard> { Materials::st().GUARDS[self.made.get()].clone() }
    pub fn line(&self) -> Line {
        let m: i32 = self.guard().mat;
        if m == Sculpt::CLOTH { Line::CLOTH } else if m == Sculpt::LEATHER || self.made.get() == 3 { Line::LEATHER } else { Line::PLATE }
    }
    pub fn title(&self) -> Str {
        let b: Str = cat!(self.guard().name, " ", Wear::st().NAMES[self.line().ordinal()].clone()[self.slot.get().ordinal()].clone());
        if self.rarity.get() == Rarity::LEGENDARY {
            cat!(Wear::st().LEGEND[floor_mod(self.made.get() * 7 + self.slot.get().ordinal() * 3 + self.boon.get().ordinal(),
                Wear::st().LEGEND.len())].clone(), " ", Wear::st().NAMES[self.line().ordinal()].clone()[self.slot.get().ordinal()].clone())
        } else if self.boon.get() == Boon::NONE { b.clone() } else { cat!(self.boon.get().title, " ", b) }
    }
    /// Share of harm kept out by this piece.
    pub fn armor(&self) -> f64 { self.guard().armor * self.slot.get().share.get() * self.rarity.get().might.get() }
    pub fn uses(&self) -> i32 { ((90. + 900. * self.guard().armor * 2.2) * self.rarity.get().lasts.get()) as i32 }
    pub fn color(&self) -> i32 { if self.dye.get() >= 0 { self.dye.get() } else { self.guard().color } }
    /// Light inside precious pieces, by their extra effect.
    pub fn glow(&self) -> i32 {
        match self.boon.get() {
            Boon::HEARTY => { 0xff5a5a }
            Boon::TIRELESS => { 0x7af06a }
            Boon::ARCANE => { 0x5aa8ff }
            Boon::SWIFT => { 0x6af0ff }
            Boon::FEATHER => { 0xf0f8ff }
            Boon::THORNS => { 0xff5ab0 }
            Boon::WARD => { 0xb07aff }
            Boon::MENDING => { 0xb0f05a }
            Boon::VITAL => { 0xff9ac0 }
            Boon::LUCKY => { 0xffd25a }
            _ => { self.rarity.get().color.get() }
        }
    }
    /// Colour of seams and fittings.
    pub fn trim(&self) -> i32 { Gear::st().TRIM[self.rarity.get().ordinal()] }
    pub fn key(&self) -> Str {
        cat!("w", self.slot.get().ordinal(), "/", self.made.get(), "/", self.rarity.get().ordinal(), "/", self.dye.get(), "/", self.boon.get().ordinal())
    }
    /// Its name without anything special about it, such as Iron Helm.
    pub fn common(&self) -> Str {
        if self.dye.get() < 0 && self.rarity.get() == Rarity::COMMON && self.boon.get() == Boon::NONE { self.name.get() } else { Wear::new(self.slot.get(),
            self.made.get(), Rarity::COMMON, Boon::NONE).name.get() }
    }
    pub fn copy(&self) -> Ref<Wear> {
        let w: Ref<Wear> = Wear::new(self.slot.get(), self.made.get(), self.rarity.get(), self.boon.get());
        w.used.set(self.used.get());
        w.dye.set(self.dye.get());
        w.name.set(self.name.get());
        Charm::keep_2(&me(self), &w)
    }
    /// A freshly made piece whose quality depends on luck.
    pub fn make(s: Slot, made: i32, r: Rarity, q: &Random) -> Ref<Wear> {
        Wear::new(s, made, r, if r.ordinal() < 2 { Boon::NONE } else { Boon::values()[1 + q.next_int_below(Boon::values().len() - 1)] })
    }
}

/// Place on the body with its share of a full suit's protection.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Slot(pub i16);
#[derive(Default)]
pub struct SlotData {
    pub label: Fin<Str>,
    pub share: Fin<f64>,
    pub parts: Fin<i32>,
}
rt::kinds!(Slot, SlotData, SlotStatics, "hp.Wear.Slot", ["HEAD", "CHEST", "LEGS", "FEET", "CLOAK", "SHIELD"]);
/// What all of `Slot` share.
#[derive(Default)]
pub struct SlotStatics { pub all: rt::shared::Kinds<Slot, SlotData>, }
static SLOT_STATICS: rt::shared::Statics<SlotStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Slot {
    pub const HEAD: Slot = Slot(0);
    pub const CHEST: Slot = Slot(1);
    pub const LEGS: Slot = Slot(2);
    pub const FEET: Slot = Slot(3);
    pub const CLOAK: Slot = Slot(4);
    pub const SHIELD: Slot = Slot(5);
    #[inline]
    pub fn st() -> &'static SlotStatics { SLOT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SlotStatics) {
        st.all.make(6, Slot);
        Slot::HEAD.construct(&s!("Head"), 0.20, 2);
        Slot::CHEST.construct(&s!("Chest"), 0.40, 5);
        Slot::LEGS.construct(&s!("Legs"), 0.22, 3);
        Slot::FEET.construct(&s!("Feet"), 0.10, 2);
        Slot::CLOAK.construct(&s!("Cloak"), 0.08, 3);
        Slot::SHIELD.construct(&s!("Shield"), 0.12, 4);
    }
    pub fn construct(self, l: &Str, s: f64, p: i32) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.share, s);
        Fin::init(&self.parts, p);
    }
    pub fn at(i: i32) -> Slot { Slot::values()[floor_mod(i, 6)] }
}

/// Cloth hangs, leather is stitched, plate is hammered: each line has its own cut.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Line(pub i16);
#[derive(Default)]
pub struct LineData {}
rt::kinds!(Line, LineData, LineStatics, "hp.Wear.Line", ["CLOTH", "LEATHER", "PLATE"]);
/// What all of `Line` share.
#[derive(Default)]
pub struct LineStatics { pub all: rt::shared::Kinds<Line, LineData>, }
static LINE_STATICS: rt::shared::Statics<LineStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Line {
    pub const CLOTH: Line = Line(0);
    pub const LEATHER: Line = Line(1);
    pub const PLATE: Line = Line(2);
    #[inline]
    pub fn st() -> &'static LineStatics { LINE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LineStatics) { st.all.make(3, Line); }
    pub fn construct(self) {}
}

/// Extra effect of rare and better pieces. Saved by number: add new ones at the end.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Boon(pub i16);
#[derive(Default)]
pub struct BoonData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
}
rt::kinds!(Boon, BoonData, BoonStatics, "hp.Wear.Boon", ["NONE", "HEARTY", "TIRELESS", "ARCANE", "SWIFT", "FEATHER", "THORNS", "WARD", "MENDING", "VITAL",
    "LUCKY"]);
/// What all of `Boon` share.
#[derive(Default)]
pub struct BoonStatics { pub all: rt::shared::Kinds<Boon, BoonData>, }
static BOON_STATICS: rt::shared::Statics<BoonStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Boon {
    pub const NONE: Boon = Boon(0);
    pub const HEARTY: Boon = Boon(1);
    pub const TIRELESS: Boon = Boon(2);
    pub const ARCANE: Boon = Boon(3);
    pub const SWIFT: Boon = Boon(4);
    pub const FEATHER: Boon = Boon(5);
    pub const THORNS: Boon = Boon(6);
    pub const WARD: Boon = Boon(7);
    pub const MENDING: Boon = Boon(8);
    pub const VITAL: Boon = Boon(9);
    pub const LUCKY: Boon = Boon(10);
    #[inline]
    pub fn st() -> &'static BoonStatics { BOON_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BoonStatics) {
        st.all.make(11, Boon);
        Boon::NONE.construct(&s!(""), &s!(""));
        Boon::HEARTY.construct(&s!("Hearty"), &s!("One more heart"));
        Boon::TIRELESS.construct(&s!("Tireless"), &s!("More stamina"));
        Boon::ARCANE.construct(&s!("Arcane"), &s!("More magic power"));
        Boon::SWIFT.construct(&s!("Swift"), &s!("Run a little faster"));
        Boon::FEATHER.construct(&s!("Featherfall"), &s!("Falls hurt far less"));
        Boon::THORNS.construct(&s!("Thorned"), &s!("Attackers hurt themselves"));
        Boon::WARD.construct(&s!("Warding"), &s!("Magic hurts less"));
        Boon::MENDING.construct(&s!("Mending"), &s!("Mends itself"));
        Boon::VITAL.construct(&s!("Vital"), &s!("You heal twice as fast"));
        Boon::LUCKY.construct(&s!("Lucky"), &s!("Better finds"));
    }
    pub fn construct(self, t: &Str, a: &Str) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.about, a.clone());
    }
    pub fn at(i: i32) -> Boon {
        let v: Arr<Boon> = Boon::values();
        if i < 0 || i >= v.len() { Boon::NONE } else { v[i] }
    }
}

