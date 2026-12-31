#[allow(unused_imports)]
use crate::prelude::*;

/// Potions for the cauldron. Every one is made from things that share its nature, so a curious cook can find it without a recipe:
/// the hint says what kind of things to look for. A brew fills two bottles. Saved by name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Brew(pub i16);
#[derive(Default)]
pub struct BrewData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
    pub hint: Fin<Str>,
    pub color: Fin<i32>,
    /// Seconds it lasts, 0 for those that work at once.
    pub lasts: Fin<f64>,
    pub bonus: Fin<perk::Bonus>,
    pub strength: Fin<f64>,
    /// Item and amount for every ingredient.
    pub in_: Fin<Arr<Arr<i32>>>,
}
rt::kinds!(Brew, BrewData, BrewStatics, "hp.Brew", ["HEALING", "STARWATER", "OXBLOOD", "BARKSKIN", "HAREFOOT", "OWL", "OTTER", "CLIFFMILK", "FOX", "GRAVEMIST",
    "DELVER", "CLEARHEAD"]);
/// What all of `Brew` share.
#[derive(Default)]
pub struct BrewStatics {
    pub ALL: Fin<Arr<Brew>>,
    pub all: rt::shared::Kinds<Brew, BrewData>,
}
static BREW_STATICS: rt::shared::Statics<BrewStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Brew {
    pub const HEALING: Brew = Brew(0);
    pub const STARWATER: Brew = Brew(1);
    pub const OXBLOOD: Brew = Brew(2);
    pub const BARKSKIN: Brew = Brew(3);
    pub const HAREFOOT: Brew = Brew(4);
    pub const OWL: Brew = Brew(5);
    pub const OTTER: Brew = Brew(6);
    pub const CLIFFMILK: Brew = Brew(7);
    pub const FOX: Brew = Brew(8);
    pub const GRAVEMIST: Brew = Brew(9);
    pub const DELVER: Brew = Brew(10);
    pub const CLEARHEAD: Brew = Brew(11);
    /// Bottles from one pot.
    pub const BOTTLES: i32 = 2;
    #[inline]
    pub fn st() -> &'static BrewStatics { BREW_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BrewStatics) {
        st.all.make(12, Brew);
        Brew::HEALING.construct(&s!("Healing Draught"), 0xff5a6a, 0., perk::Bonus::NULL, 0., &s!("Gives back 14 health over a few seconds"),
            &s!("What bees and bushes make, stirred until it blushes."), &arr![Items::BERRIES, 4, Items::HONEY, 1]);
        Brew::STARWATER.construct(&s!("Starwater"), 0x6aa8ff, 0., perk::Bonus::NULL, 0., &s!("Gives back 45 magic power"),
            &s!("A flower that opens at midnight and a fruit that glows by itself."), &arr![Blocks::MOONBLOOM, 1, Blocks::GLOWFRUIT, 1]);
        Brew::OXBLOOD.construct(&s!("Ox Blood"), 0xc8342a, 180., perk::Bonus::MELEE, 0.30, &s!("Blows hit {30} % harder"),
            &s!("Something red from the hunt, something red from the meadow."), &arr![Items::MEAT, 1, Blocks::FL_RED, 2]);
        Brew::BARKSKIN.construct(&s!("Barkskin Brew"), 0x8a7a4a, 180., perk::Bonus::HARM, 0.25, &s!("Harm is {25} % smaller"),
            &s!("What bends in the forest shade, and what does not bend at all."), &arr![Blocks::FERN, 3, Items::BONES, 1]);
        Brew::HAREFOOT.construct(&s!("Harefoot"), 0xf0d050, 180., perk::Bonus::SPEED, 0.18, &s!("You run {18} % faster"),
            &s!("Light as a hen, bright as noon."), &arr![Items::FEATHER, 2, Blocks::FL_YELLOW, 2]);
        Brew::OWL.construct(&s!("Owl Eyes"), 0x9ae06a, 420., perk::Bonus::NULL, 0., &s!("Light surrounds you in the dark"),
            &s!("A lamp that grows in caves and a root that is good for the eyes."), &arr![Blocks::GLOWCAP, 2, Props::CARROT, 2]);
        Brew::OTTER.construct(&s!("Otter Oil"), 0x4ac0c8, 300., perk::Bonus::SWIM, 0.80, &s!("You swim {80} % faster and hold your breath longer"),
            &s!("Three things that never saw dry land."), &arr![Items::FISH, 1, Blocks::REED, 2, Blocks::LILY, 1]);
        Brew::CLIFFMILK.construct(&s!("Cliff Milk"), 0xf0ece0, 300., perk::Bonus::CLIMB, 0.45, &s!("Climbing costs {45} % less stamina"),
            &s!("The purple of the high moor and the crown of one who walks there."), &arr![Blocks::HEATHER, 2, Items::ANTLER, 1]);
        Brew::FOX.construct(&s!("Lucky Fox"), 0xff9a3a, 420., perk::Bonus::LUCK, 2., &s!("Rarer finds everywhere"),
            &s!("Old sunlight turned to stone, and three pieces of sky."), &arr![Items::AMBER_GEM, 1, Blocks::FL_BLUE, 3]);
        Brew::GRAVEMIST.construct(&s!("Grave Mist"), 0xa8a0c8, 25., perk::Bonus::NULL, 0., &s!("Nobody can see you until you strike"),
            &s!("What is left of us, what grows on it, and the flower of the dead hour."), &arr![Items::BONES, 2, Items::SHROOM, 1, Blocks::MOONBLOOM, 1]);
        Brew::DELVER.construct(&s!("Delver's Fire"), 0xff7a2a, 300., perk::Bonus::DIG, 0.50, &s!("You dig {50} % faster"),
            &s!("Breakfast for a miner: grain, something sweet, and a pinch of the seam."), &arr![Props::WHEAT, 2, Items::HONEY, 1, Items::COALS, 2]);
        Brew::CLEARHEAD.construct(&s!("Clear Head"), 0xd8f0ff, 420., perk::Bonus::LEARN, 0.50, &s!("You gain {50} % more experience"),
            &s!("White for quiet, blue for far away, honey for patience."), &arr![Blocks::FL_WHITE, 2, Blocks::FL_BLUE, 1, Items::HONEY, 1]);
        Fin::init(&st.ALL, Brew::values());
    }
    pub fn construct(self, title: &Str, color: i32, lasts: f64, bonus: perk::Bonus, strength: f64, about: &Str, hint: &Str, in_: &Arr<i32>) {
        Fin::init(&self.title, title.clone());
        Fin::init(&self.color, color);
        Fin::init(&self.lasts, lasts);
        Fin::init(&self.bonus, bonus);
        Fin::init(&self.strength, strength);
        Fin::init(&self.hint, hint.clone());
        Fin::init(&self.about, about.replace_all(&s!("[{}]"), &s!("")));
        Fin::init(&self.in_, Arr::<Arr<i32>>::new(in_.len() / 2));
        {
            let mut i: i32 = 0;
            while i < self.in_.len() {
                self.in_.set(i, arr![in_[i * 2], in_[i * 2 + 1]]);
                i += 1;
            }
        }
    }
    pub fn item(self) -> i32 { Items::BREW0 + self.ordinal() }
    pub fn of(item: i32) -> Brew {
        if item >= Items::BREW0 && item < Items::BREW0 + Brew::st().ALL.len() { Brew::st().ALL[item - Items::BREW0] } else { Brew::NULL }
    }
    /// "3 minutes", "25 seconds" or "at once".
    pub fn time(self) -> Str {
        if self.lasts.get() == 0. { s!("at once") } else if self.lasts.get() < 60. { cat!(self.lasts.get() as i32,
            " seconds") } else { say!(&s!("%.0f minutes"), self.lasts.get() / 60.) }
    }
    /// Does exactly this lie in the pot (at least the right amounts and nothing else)?
    pub fn fits(self, pot: &Arr<Ref<items::Stack>>) -> bool {
        let mut kinds: i32 = 0;
        for s in pot.slice() {
            if !s.is_null() {
                kinds += 1;
                let mut ok: bool = false;
                for q in self.in_.slice() { ok |= Items::fits(q[0], s.id.get()) && s.n.get() >= q[1]; }
                if !ok { return false; }
            }
        }
        kinds == self.in_.len()
    }
    /// The same things, but too few of them.
    pub fn nearly(self, pot: &Arr<Ref<items::Stack>>) -> bool {
        let mut kinds: i32 = 0;
        for s in pot.slice() {
            if !s.is_null() {
                kinds += 1;
                let mut ok: bool = false;
                for q in self.in_.slice() { ok |= Items::fits(q[0], s.id.get()); }
                if !ok { return false; }
            }
        }
        kinds == self.in_.len()
    }
}

