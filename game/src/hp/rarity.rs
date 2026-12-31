#[allow(unused_imports)]
use crate::prelude::*;

/// The five steps of loot, from plain to legendary: their colours, how much stronger things get, and how often each turns up.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rarity(pub i16);
#[derive(Default)]
pub struct RarityData {
    pub label: Fin<Str>,
    pub color: Fin<i32>,
    /// Damage or protection, and how long it lasts.
    pub might: Fin<f64>,
    pub lasts: Fin<f64>,
}
rt::kinds!(Rarity, RarityData, RarityStatics, "hp.Rarity", ["COMMON", "UNCOMMON", "RARE", "VERY_RARE", "LEGENDARY"]);
/// What all of `Rarity` share.
#[derive(Default)]
pub struct RarityStatics {
    pub OF: Fin<Arr<Rarity>>,
    pub all: rt::shared::Kinds<Rarity, RarityData>,
}
static RARITY_STATICS: rt::shared::Statics<RarityStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Rarity {
    pub const COMMON: Rarity = Rarity(0);
    pub const UNCOMMON: Rarity = Rarity(1);
    pub const RARE: Rarity = Rarity(2);
    pub const VERY_RARE: Rarity = Rarity(3);
    pub const LEGENDARY: Rarity = Rarity(4);
    #[inline]
    pub fn st() -> &'static RarityStatics { RARITY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RarityStatics) {
        st.all.make(5, Rarity);
        Rarity::COMMON.construct(&s!("Common"), 0xb8bcc0, 1., 1.);
        Rarity::UNCOMMON.construct(&s!("Uncommon"), 0x5fd068, 1.10, 1.2);
        Rarity::RARE.construct(&s!("Rare"), 0x4a9cff, 1.22, 1.5);
        Rarity::VERY_RARE.construct(&s!("Very rare"), 0xb46aff, 1.36, 2.);
        Rarity::LEGENDARY.construct(&s!("Legendary"), 0xffa030, 1.55, 3.);
        Fin::init(&st.OF, Arr::<Rarity>::new(Items::COUNT));
        {
            Rarity::st().OF.fill(Rarity::COMMON);
            for h in Home::st().ALL.iter() { Rarity::st().OF.set(h.id, h.step); }
            for t in Trinket::st().ALL.iter() { Rarity::st().OF.set(t.item.get(), t.rarity.get()); }
            Rarity::set(Rarity::RARE, &arr![Items::GRAVEBELL]);
            Rarity::set(Rarity::UNCOMMON, &arr![Items::DROWSE, Items::MENDING, Items::QUILTS, Items::IRON_BAR, Items::RAW_GOLD, Items::GOLD_BAR,
                Items::AMBER_GEM, Items::HIDE, Items::GLIDER, Items::BOAT, Items::POWDER, Items::SHOT, Items::SHELLS, Items::TONIC, Items::PIE,
                Blocks::LANTERN, Blocks::M_IRON, Blocks::M_COPPER, Blocks::CRYSTAL_CYAN, Blocks::CRYSTAL_PINK, Blocks::RUNESTONE, Blocks::MARBLE, Blocks::BED,
                Items::ANTLER, Blocks::GLOWCAP, Blocks::ROOF_TEAL]);
            Rarity::set(Rarity::RARE, &arr![Items::RUBY_GEM, Items::SAPPHIRE_GEM, Items::LUMINITE_GEM, Items::RAW_EMBER, Items::EMBER_BAR, Items::RAW_FROST,
                Items::FROST_BAR, Items::RAW_MOON, Items::MOON_BAR, Items::RAW_SKY, Items::SKY_BAR, Items::NIGHTSHARD, Blocks::ANCIENTWOOD, Blocks::LAMP,
                Blocks::M_GOLD, Blocks::MOONBLOOM]);
            Rarity::set(Rarity::VERY_RARE, &arr![Items::DIAMOND_GEM, Items::CORE, Blocks::M_DIAMOND]);
            Rarity::set(Rarity::LEGENDARY, &arr![Items::RAW_STAR, Items::STAR_BAR, Items::SHADEHEART, Items::WINTERHEART, Items::CINDERHEART]);
        }
    }
    pub fn construct(self, l: &Str, c: i32, m: f64, d: f64) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.color, c);
        Fin::init(&self.might, m);
        Fin::init(&self.lasts, d);
    }
    /// How strongly things of this step glow: nothing for common, everything for legendary.
    pub fn glow(self) -> f32 { arr![0., 0.30, 0.50, 0.74, 1.][self.ordinal()] }
    /// The same light for things in the world, see Bodies.aura.
    pub fn aura(self) -> i32 { Bodies::aura(self.ordinal(), self.color.get()) }
    pub fn argb(self) -> i32 { 0xff000000_u32 as i32 | self.color.get() }
    pub fn at(i: i32) -> Rarity { Rarity::values()[max(0, min(4, i))] }
    /// Luck 0 is everyday loot; each point makes good finds likelier. Chances at luck 0: 65, 26, 8, 0.95 and 0.05 percent.
    pub fn roll(r: &Random, luck: f64) -> Rarity {
        let x: f64 = r.next_double().powf(1. / (1. + max(-0.6, luck) * 0.75));
        let leg: f64 = 0.9995 - min(0.002, max(0., luck) * 0.00012);
        if x > leg { Rarity::LEGENDARY } else if x > 0.99 { Rarity::VERY_RARE } else if x > 0.91 { Rarity::RARE } else if x > 0.65 { Rarity::UNCOMMON } else { Rarity::COMMON }
    }
    /// How likely roll() is to give exactly this step.
    pub fn chance(self, luck: f64) -> f64 {
        let e: f64 = 1. + max(-0.6, luck) * 0.75;
        let t: Arr<f64> = arr![0., 0.65, 0.91, 0.99, 0.9995 - min(0.002, max(0., luck) * 0.00012), 1.];
        t[self.ordinal() + 1].powf(e) - t[self.ordinal()].powf(e)
    }
    pub fn set(q: Rarity, ids: &Arr<i32>) {
        for i in ids.iter() { Rarity::st().OF.set(i, q); }
    }
    /// Potions: those that work at once are common work, invisibility and luck are not.
    pub fn of(b: Brew) -> Rarity { match b { Brew::GRAVEMIST | Brew::FOX => { Rarity::RARE } _ => { Rarity::UNCOMMON } } }
    pub fn of_1(id: i32) -> Rarity {
        let b: Brew = Brew::of(id);
        if !b.is_null() { return Rarity::of(b); }
        let s: Spell = Spell::of(id);
        if !s.is_null() { s.rarity.get() } else if id < 0 || id >= Items::COUNT { Rarity::COMMON } else { Rarity::st().OF[id] }
    }
    pub fn of_stack(s: &Ref<items::Stack>) -> Rarity {
        if s.is_null() { Rarity::COMMON } else if s.id.get() == Items::PESO { Rarity::at(Peso::step(s.n.get())) } else if !s.tool.peek().is_null() { s.tool.peek().rarity.get() } else if !s.wear.peek().is_null() { s.wear.peek().rarity.get() } else { Rarity::of_1(s.id.get()) }
    }
}

