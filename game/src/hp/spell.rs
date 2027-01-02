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
    "STILLNESS", "ICE_LANCE", "TEMPEST", "PURIFY",
    // the grimoire (docs/GRIMOIRE.md)
    "FIREBOLT", "FLAMES", "FLAME_CLOAK", "FIRE_WALL", "FIRE_RUNE", "FROSTBITE", "ICE_STORM", "FROST_CLOAK", "ICE_WALL", "FROST_RUNE", "LIGHTNING_BOLT", "SPARKS", "LIGHTNING_CLOAK", "STORM_RUNE", "THUNDERBOLT", "FAST_HEAL", "RADIANT_WARD", "SUNBURST", "TURN_UNDEAD", "GALE_PUSH", "WHIRLWIND_DASH", "SHADOW_BOLT", "SOUL_TRAP", "VOID_RIFT", "TELEKINESIS", "DETECT_LIFE"]);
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
    pub const FIREBOLT: Spell = Spell(14);
    pub const FLAMES: Spell = Spell(15);
    pub const FLAME_CLOAK: Spell = Spell(16);
    pub const FIRE_WALL: Spell = Spell(17);
    pub const FIRE_RUNE: Spell = Spell(18);
    pub const FROSTBITE: Spell = Spell(19);
    pub const ICE_STORM: Spell = Spell(20);
    pub const FROST_CLOAK: Spell = Spell(21);
    pub const ICE_WALL: Spell = Spell(22);
    pub const FROST_RUNE: Spell = Spell(23);
    pub const LIGHTNING_BOLT: Spell = Spell(24);
    pub const SPARKS: Spell = Spell(25);
    pub const LIGHTNING_CLOAK: Spell = Spell(26);
    pub const STORM_RUNE: Spell = Spell(27);
    pub const THUNDERBOLT: Spell = Spell(28);
    pub const FAST_HEAL: Spell = Spell(29);
    pub const RADIANT_WARD: Spell = Spell(30);
    pub const SUNBURST: Spell = Spell(31);
    pub const TURN_UNDEAD: Spell = Spell(32);
    pub const GALE_PUSH: Spell = Spell(33);
    pub const WHIRLWIND_DASH: Spell = Spell(34);
    pub const SHADOW_BOLT: Spell = Spell(35);
    pub const SOUL_TRAP: Spell = Spell(36);
    pub const VOID_RIFT: Spell = Spell(37);
    pub const TELEKINESIS: Spell = Spell(38);
    pub const DETECT_LIFE: Spell = Spell(39);
    #[inline]
    pub fn st() -> &'static SpellStatics { SPELL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SpellStatics) {
        st.all.make(40, Spell);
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
        Spell::FIREBOLT.construct(&s!("Firebolt"), Rarity::COMMON, 6., 0.45, 0xffa038, &s!("A fast dart of fire that sets its mark alight."));
        Spell::FLAMES.construct(&s!("Flames"), Rarity::COMMON, 5., 0.4, 0xff8228, &s!("A stream of fire. Hold the key to keep it burning."));
        Spell::FLAME_CLOAK.construct(&s!("Flame Cloak"), Rarity::UNCOMMON, 18., 20., 0xff7020, &s!("Flames circle you and burn whoever comes close."));
        Spell::FIRE_WALL.construct(&s!("Fire Wall"), Rarity::RARE, 26., 10., 0xff6818, &s!("A line of fire on the ground where you look."));
        Spell::FIRE_RUNE.construct(&s!("Fire Rune"), Rarity::UNCOMMON, 14., 4., 0xff8c30, &s!("A mark on the ground that bursts under an enemy."));
        Spell::FROSTBITE.construct(&s!("Frostbite"), Rarity::COMMON, 5., 0.4, 0xa8e0ff, &s!("Biting cold that slows. Hold the key to keep it up."));
        Spell::ICE_STORM.construct(&s!("Ice Storm"), Rarity::RARE, 28., 9., 0xbfeaff, &s!("A whirl of ice that walks forward through your enemies."));
        Spell::FROST_CLOAK.construct(&s!("Frost Cloak"), Rarity::UNCOMMON, 18., 20., 0x9edcff, &s!("Shards circle you and slow whoever comes close."));
        Spell::ICE_WALL.construct(&s!("Ice Wall"), Rarity::RARE, 24., 12., 0xb4e6ff, &s!("Jagged ice that throws back whoever walks into it."));
        Spell::FROST_RUNE.construct(&s!("Frost Rune"), Rarity::UNCOMMON, 14., 4., 0xa8ecff, &s!("A mark on the ground that freezes those who step on it."));
        Spell::LIGHTNING_BOLT.construct(&s!("Lightning Bolt"), Rarity::UNCOMMON, 13., 1.1, 0x8fe8ff, &s!("Lightning that strikes at once where you look."));
        Spell::SPARKS.construct(&s!("Sparks"), Rarity::COMMON, 5., 0.4, 0x9fd8ff, &s!("Crackling arcs from your hand. Hold the key to keep them up."));
        Spell::LIGHTNING_CLOAK.construct(&s!("Lightning Cloak"), Rarity::RARE, 24., 22., 0x7fd0ff, &s!("Arcs dance round you and leap at whoever comes near."));
        Spell::STORM_RUNE.construct(&s!("Storm Rune"), Rarity::RARE, 18., 5., 0x60e0ff, &s!("A mark on the ground that calls lightning on an enemy."));
        Spell::THUNDERBOLT.construct(&s!("Thunderbolt"), Rarity::VERY_RARE, 34., 6., 0xc8f0ff, &s!("One great bolt that shakes the ground."));
        Spell::FAST_HEAL.construct(&s!("Fast Heal"), Rarity::COMMON, 16., 3., 0xffe08a, &s!("Heals a little, at once."));
        Spell::RADIANT_WARD.construct(&s!("Radiant Ward"), Rarity::UNCOMMON, 18., 14., 0xffe6a0, &s!("A shield of light that turns away blows from the front."));
        Spell::SUNBURST.construct(&s!("Sunburst"), Rarity::RARE, 24., 8., 0xffd060, &s!("Golden light throws back all round you, worst for the dead."));
        Spell::TURN_UNDEAD.construct(&s!("Turn Undead"), Rarity::UNCOMMON, 20., 10., 0xffe49a, &s!("The dead flee from you."));
        Spell::GALE_PUSH.construct(&s!("Gale Push"), Rarity::UNCOMMON, 12., 3., 0xd8fff0, &s!("A blast of air that throws back those in front of you."));
        Spell::WHIRLWIND_DASH.construct(&s!("Whirlwind Dash"), Rarity::UNCOMMON, 12., 4., 0xc8f4e8, &s!("Rush forward on the wind, through your enemies."));
        Spell::SHADOW_BOLT.construct(&s!("Shadow Bolt"), Rarity::UNCOMMON, 10., 0.9, 0xa050ff, &s!("A knot of darkness that hits hard."));
        Spell::SOUL_TRAP.construct(&s!("Soul Trap"), Rarity::RARE, 18., 8., 0xb468ff, &s!("Binds a foe. Should it fall while bound, its strength is yours."));
        Spell::VOID_RIFT.construct(&s!("Void Rift"), Rarity::VERY_RARE, 34., 14., 0x9040e0, &s!("A tear in the world that draws enemies into it."));
        Spell::TELEKINESIS.construct(&s!("Telekinesis"), Rarity::UNCOMMON, 12., 3., 0x8fe8ff, &s!("Lift a foe and hurl it, or draw fallen things to you."));
        Spell::DETECT_LIFE.construct(&s!("Detect Life"), Rarity::COMMON, 8., 6., 0x80f0c8, &s!("Shows every living thing nearby, even through walls."));
    }
    pub fn construct(self, t: &Str, r: Rarity, m: f64, c: f64, col: i32, a: &Str) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.rarity, r);
        Fin::init(&self.mana, m);
        Fin::init(&self.rest, c);
        Fin::init(&self.color, col);
        Fin::init(&self.about, a.clone());
    }
    /// Item number of the book that teaches it. The first fourteen fill their range to the sail; the later ones have one of their own.
    pub fn book(self) -> i32 { if self.0 < Spell::OLD { Items::BOOK0 + self.ordinal() } else { Items::BOOK1 + self.ordinal() - Spell::OLD as i32 } }
    const OLD: i16 = 14;
    pub fn of(item: i32) -> Spell {
        let i: i32 = if item >= Items::BOOK1 { item - Items::BOOK1 + Spell::OLD as i32 } else { item - Items::BOOK0 };
        let old: bool = item < Items::BOOK1;
        if i >= 0 && i < Spell::values().len() && (!old || i < Spell::OLD as i32) { Spell::values()[i] } else { Spell::NULL }
    }
}

