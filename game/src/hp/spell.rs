#[allow(unused_imports)]
use crate::prelude::*;

/// Every spell with its rarity, cost and rest. Taught by a spell book; reading another copy makes it stronger. Saved by number: add new ones at the end.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Spell(pub i16);
#[derive(Default)]
pub struct SpellData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
    pub rarity: Fin<Rarity>,
    pub mana: Fin<f64>,
    pub rest: Fin<f64>,
    pub color: Fin<i32>,
}
rt::kinds!(Spell, SpellData, SpellStatics, "hp.Spell", ["BOLT", "WISP", "FIREBALL", "MEND", "STONESKIN", "FROSTRING", "GALE", "CHAIN", "BLINK", "STARFALL",
    "STILLNESS", "ICE_LANCE", "TEMPEST", "PURIFY"]);
/// What all of `Spell` share.
#[derive(Default)]
pub struct SpellStatics { pub all: rt::shared::Kinds<Spell, SpellData>, }
static SPELL_STATICS: rt::shared::Statics<SpellStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Spell {
    pub const BOLT: Spell = Spell(0);
    pub const WISP: Spell = Spell(1);
    pub const FIREBALL: Spell = Spell(2);
    pub const MEND: Spell = Spell(3);
    pub const STONESKIN: Spell = Spell(4);
    pub const FROSTRING: Spell = Spell(5);
    pub const GALE: Spell = Spell(6);
    pub const CHAIN: Spell = Spell(7);
    pub const BLINK: Spell = Spell(8);
    pub const STARFALL: Spell = Spell(9);
    pub const STILLNESS: Spell = Spell(10);
    pub const ICE_LANCE: Spell = Spell(11);
    pub const TEMPEST: Spell = Spell(12);
    pub const PURIFY: Spell = Spell(13);
    #[inline]
    pub fn st() -> &'static SpellStatics { SPELL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SpellStatics) {
        st.all.make(14, Spell);
        Spell::BOLT.construct(&s!("Spark Bolt"), Rarity::COMMON, 5., 0.35, 0x8fd8ff, &s!("A quick bolt that bends towards enemies."));
        Spell::WISP.construct(&s!("Lantern Wisp"), Rarity::COMMON, 8., 2., 0xffe08a, &s!("A light that follows you for two minutes."));
        Spell::FIREBALL.construct(&s!("Fireball"), Rarity::UNCOMMON, 14., 1.2, 0xff7a30, &s!("Bursts into flames where it lands."));
        Spell::MEND.construct(&s!("Mend"), Rarity::UNCOMMON, 18., 8., 0x7af08a, &s!("Heals you over a few seconds."));
        Spell::STONESKIN.construct(&s!("Stoneskin"), Rarity::UNCOMMON, 16., 16., 0xc8b89a, &s!("Halves the harm you take for a while."));
        Spell::FROSTRING.construct(&s!("Frost Ring"), Rarity::RARE, 20., 6., 0xa8e4ff, &s!("A ring of ice that freezes everything around you."));
        Spell::GALE.construct(&s!("Gale Leap"), Rarity::RARE, 14., 3., 0xc8ffe8, &s!("Wind throws you high up and pushes enemies away."));
        Spell::CHAIN.construct(&s!("Chain Lightning"), Rarity::VERY_RARE, 24., 3., 0xb8a0ff, &s!("Jumps from one enemy to the next."));
        Spell::BLINK.construct(&s!("Blink"), Rarity::VERY_RARE, 12., 1.5, 0xe08aff, &s!("Steps through space to where you look."));
        Spell::STARFALL.construct(&s!("Starfall"), Rarity::LEGENDARY, 46., 14., 0xffc860, &s!("Calls burning stars down on a wide place."));
        Spell::STILLNESS.construct(&s!("Stillness"), Rarity::LEGENDARY, 40., 24., 0xfff0c0, &s!("Time almost stops for everyone but you."));
        Spell::ICE_LANCE.construct(&s!("Ice Lance"), Rarity::UNCOMMON, 11., 1.5, 0x9eefff, &s!("A shard of ice that freezes its target."));
        Spell::TEMPEST.construct(&s!("Tempest"), Rarity::VERY_RARE, 30., 9., 0xc8baff, &s!("Shocks nearby enemies and interrupts their attacks."));
        Spell::PURIFY.construct(&s!("Purify"), Rarity::RARE, 18., 12., 0x8affbb, &s!("Clears poison, bleeding, fire and webs."));
    }
    pub fn construct(self, t: &Str, r: Rarity, m: f64, c: f64, col: i32, a: &Str) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.rarity, r);
        Fin::init(&self.mana, m);
        Fin::init(&self.rest, c);
        Fin::init(&self.color, col);
        Fin::init(&self.about, a.clone());
    }
    /// Item number of the book that teaches it.
    pub fn book(self) -> i32 { Items::BOOK0 + self.ordinal() }
    pub fn of(item: i32) -> Spell {
        let i: i32 = item - Items::BOOK0;
        if i >= 0 && i < Spell::values().len() { Spell::values()[i] } else { Spell::NULL }
    }
}

