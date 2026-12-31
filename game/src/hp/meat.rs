#[allow(unused_imports)]
use crate::prelude::*;

/// The meat of every animal, raw and roasted. Potions, quests, hunters and hungry predators take any of them where they ask for "raw meat" or
/// "roast meat" (see Items.fits). Eaten raw it heals a little, roasted a lot. Item ids: raw = MEAT0 + 2 * ordinal, roasted = one more. Append only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Meat(pub i16);
#[derive(Default)]
pub struct MeatData {
    pub raw: Fin<Str>,
    pub roast: Fin<Str>,
    pub from: Fin<Str>,
    /// Hearts it gives back.
    pub raw_hearts: Fin<f64>,
    pub roast_hearts: Fin<f64>,
    pub cut: Fin<Cut>,
    pub raw_color: Fin<i32>,
    pub roast_color: Fin<i32>,
}
rt::kinds!(Meat, MeatData, MeatStatics, "hp.Meat", ["MUTTON", "BOAR", "VENISON", "CHICKEN", "BEEF", "PORK", "RABBIT", "GATOR", "DONKEY", "HORSE", "CAMEL",
    "BEAR"]);
/// What all of `Meat` share.
#[derive(Default)]
pub struct MeatStatics {
    pub ALL: Fin<Arr<Meat>>,
    pub all: rt::shared::Kinds<Meat, MeatData>,
}
static MEAT_STATICS: rt::shared::Statics<MeatStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Meat {
    pub const MUTTON: Meat = Meat(0);
    pub const BOAR: Meat = Meat(1);
    pub const VENISON: Meat = Meat(2);
    pub const CHICKEN: Meat = Meat(3);
    pub const BEEF: Meat = Meat(4);
    pub const PORK: Meat = Meat(5);
    pub const RABBIT: Meat = Meat(6);
    pub const GATOR: Meat = Meat(7);
    pub const DONKEY: Meat = Meat(8);
    pub const HORSE: Meat = Meat(9);
    pub const CAMEL: Meat = Meat(10);
    pub const BEAR: Meat = Meat(11);
    pub const MEAT0: i32 = 338;
    pub const KINDS: i32 = 12;
    #[inline]
    pub fn st() -> &'static MeatStatics { MEAT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MeatStatics) {
        st.all.make(12, Meat);
        Meat::MUTTON.construct(&s!("Raw Mutton"), &s!("Roast Mutton"), &s!("Sheep"), 1., 4., Cut::CHOP, 0xc8504c, 0x96542c);
        Meat::BOAR.construct(&s!("Raw Boar Meat"), &s!("Boar Roast"), &s!("Boars"), 1.5, 5., Cut::HAUNCH, 0xa83a3c, 0x7a3e22);
        Meat::VENISON.construct(&s!("Raw Venison"), &s!("Roast Venison"), &s!("Deer"), 1.5, 5., Cut::HAUNCH, 0x9c2c3a, 0x82421e);
        Meat::CHICKEN.construct(&s!("Raw Chicken"), &s!("Roast Chicken"), &s!("Hens"), 1., 3., Cut::LEG, 0xf0b8a0, 0xc8823a);
        Meat::BEEF.construct(&s!("Raw Beef"), &s!("Steak"), &s!("Cows"), 2., 6., Cut::STEAK, 0xc43a3e, 0x7c4426);
        Meat::PORK.construct(&s!("Raw Pork"), &s!("Roast Pork"), &s!("Pigs"), 1.5, 5., Cut::CHOP, 0xe88c86, 0xb87238);
        Meat::RABBIT.construct(&s!("Raw Rabbit"), &s!("Roast Rabbit"), &s!("Rabbits"), 1., 3., Cut::LONG_LEG, 0xe09a8c, 0xb06a30);
        Meat::GATOR.construct(&s!("Raw Alligator"), &s!("Grilled Alligator"), &s!("Alligators, who lie at the water in marshes and jungles"), 2., 7.,
            Cut::TAIL, 0xf0c8b4, 0xd09450);
        Meat::DONKEY.construct(&s!("Raw Donkey Meat"), &s!("Roast Donkey"), &s!("Donkeys"), 1., 4., Cut::ROLL, 0xb04a44, 0x8c5230);
        Meat::HORSE.construct(&s!("Raw Horse Meat"), &s!("Horse Steak"), &s!("Horses"), 1.5, 5., Cut::STEAK, 0x9e2c34, 0x6c3a22);
        Meat::CAMEL.construct(&s!("Raw Camel Meat"), &s!("Roast Camel"), &s!("Camels, in the desert and the badlands"), 2., 6., Cut::ROLL, 0xbc5648, 0x9c6234);
        Meat::BEAR.construct(&s!("Raw Bear Meat"), &s!("Bear Roast"), &s!("Bears, in deep woods and mountains"), 2., 7., Cut::HAUNCH, 0x8c2830, 0x5c301c);
        Fin::init(&st.ALL, Meat::values());
    }
    pub fn construct(self, raw: &Str, roast: &Str, from: &Str, raw_hearts: f64, roast_hearts: f64, cut: Cut, raw_color: i32, roast_color: i32) {
        Fin::init(&self.raw, raw.clone());
        Fin::init(&self.roast, roast.clone());
        Fin::init(&self.from, from.clone());
        Fin::init(&self.raw_hearts, raw_hearts);
        Fin::init(&self.roast_hearts, roast_hearts);
        Fin::init(&self.cut, cut);
        Fin::init(&self.raw_color, raw_color);
        Fin::init(&self.roast_color, roast_color);
    }
    pub fn raw(self) -> i32 { Meat::MEAT0 + self.ordinal() * 2 }
    pub fn roast(self) -> i32 { self.raw() + 1 }
    /// The animal an item comes from, or null when it is no meat or nobody knows.
    pub fn of(item: i32) -> Meat {
        if item >= Meat::MEAT0 && item < Meat::MEAT0 + Meat::KINDS * 2 { Meat::st().ALL[(item - Meat::MEAT0) / 2] } else { Meat::NULL }
    }
    pub fn set_raw(item: i32) -> bool { item == Items::MEAT || !Meat::of(item).is_null() && (item - Meat::MEAT0) % 2 == 0 }
    pub fn roasted(item: i32) -> bool { item == Items::ROAST || !Meat::of(item).is_null() && (item - Meat::MEAT0) % 2 == 1 }
    /// What fire makes of it; everything that is no raw meat stays as it is.
    pub fn cook(item: i32) -> i32 {
        if item == Items::MEAT { Items::ROAST } else if Meat::set_raw(item) { item + 1 } else { item }
    }
}

/// What the piece looks like.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cut(pub i16);
#[derive(Default)]
pub struct CutData {}
rt::kinds!(Cut, CutData, CutStatics, "hp.Meat.Cut", ["HAUNCH", "LEG", "LONG_LEG", "STEAK", "CHOP", "ROLL", "TAIL"]);
/// What all of `Cut` share.
#[derive(Default)]
pub struct CutStatics { pub all: rt::shared::Kinds<Cut, CutData>, }
static CUT_STATICS: rt::shared::Statics<CutStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Cut {
    pub const HAUNCH: Cut = Cut(0);
    pub const LEG: Cut = Cut(1);
    pub const LONG_LEG: Cut = Cut(2);
    pub const STEAK: Cut = Cut(3);
    pub const CHOP: Cut = Cut(4);
    pub const ROLL: Cut = Cut(5);
    pub const TAIL: Cut = Cut(6);
    #[inline]
    pub fn st() -> &'static CutStatics { CUT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static CutStatics) { st.all.make(7, Cut); }
    pub fn construct(self) {}
}

