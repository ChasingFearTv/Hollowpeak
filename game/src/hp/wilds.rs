#[allow(unused_imports)]
use crate::prelude::*;

/// Which animals and predators live where, in what numbers, how shy they are, and the colours of their coats.
pub struct Wilds;
/// What all of `Wilds` share.
#[derive(Default)]
pub struct WildsStatics {
    /// Two colours for every coat: the fur, and the mane, belly or patches.
    pub COWS: Fin<Arr<Arr<i32>>>,
    pub PIGS: Fin<Arr<Arr<i32>>>,
    pub HARES: Fin<Arr<Arr<i32>>>,
    pub WHITE: Fin<Arr<Arr<i32>>>,
    pub HORSES: Fin<Arr<Arr<i32>>>,
    pub DONKEYS: Fin<Arr<Arr<i32>>>,
    pub CAMELS: Fin<Arr<Arr<i32>>>,
    pub BEARS: Fin<Arr<Arr<i32>>>,
    pub SNOWBEARS: Fin<Arr<Arr<i32>>>,
    pub CATS: Fin<Arr<Arr<i32>>>,
    pub SNOWCATS: Fin<Arr<Arr<i32>>>,
    pub PANTHERS: Fin<Arr<Arr<i32>>>,
}
static WILDS_STATICS: rt::shared::Statics<WildsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Wilds {
    #[inline]
    pub fn st() -> &'static WildsStatics { WILDS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WildsStatics) {
        Fin::init(&st.COWS, arr![arr![0xf4ece0, 0x2e2a2c], arr![0xf4ece0, 0x8a4c2c], arr![0xb06c3c, 0xf0e0c8], arr![0x6a4030, 0x4a2c22], arr![0x3c3436,
            0xf0e8dc]]);
        Fin::init(&st.PIGS, arr![arr![0xf4b4a4, 0xf4b4a4], arr![0xf4b4a4, 0x5c4640], arr![0xe8a090, 0xf8c8b8], arr![0x9a7464, 0x5a4038]]);
        Fin::init(&st.HARES, arr![arr![0xa88458, 0xd8c09a], arr![0x8c8078, 0xc8c0b8], arr![0x6c4c38, 0xb08c6c], arr![0xe0cca8, 0xf8f0e0]]);
        Fin::init(&st.WHITE, arr![arr![0xf6f4f0, 0xffffff]]);
        Fin::init(&st.HORSES, arr![arr![0x8e4c28, 0x2a1c18], arr![0x40302c, 0x1e1818], arr![0xd8a45c, 0xf4e8cc], arr![0xb4b0ae, 0x5c585c], arr![0xf0ece4,
            0xe0d8cc], arr![0x74381f, 0x8e4a28], arr![0x292432, 0x817c92], arr![0xc2784f, 0xffddab], arr![0x9c8b80, 0x3b2f28], arr![0xe8c6a2, 0x824129]]);
        Fin::init(&st.DONKEYS, arr![arr![0x8e8884, 0x3a3434], arr![0x6e5648, 0x2c2220], arr![0xb0a498, 0x5a4e48]]);
        Fin::init(&st.CAMELS, arr![arr![0xd0a468, 0x966838], arr![0xb48450, 0x76502c], arr![0xe4cca0, 0xae8a5a]]);
        Fin::init(&st.BEARS, arr![arr![0x5e4030, 0x9a7450], arr![0x443028, 0x7a5a40], arr![0x7c5638, 0xb88c5c]]);
        Fin::init(&st.SNOWBEARS, arr![arr![0xeeeae0, 0xfaf6ec]]);
        Fin::init(&st.CATS, arr![arr![0xc89450, 0x7a4a24], arr![0xb88448, 0x5e3a20]]);
        Fin::init(&st.SNOWCATS, arr![arr![0xe0dcd8, 0x6c6a74]]);
        Fin::init(&st.PANTHERS, arr![arr![0x34303c, 0x1c1a24], arr![0xd07c34, 0x2c2020]]);
    }
    pub fn one(r: &Random, k: &Arr<actor::Kind>) -> actor::Kind { k[r.next_int_below(k.len())] }
    /// An animal for this biome (numbers as in Gen.BIOMES); near villages it is a farm animal.
    pub fn grazer(biome: i32, farm: bool, r: &Random) -> actor::Kind {
        if farm {
            return match biome {
                4 | Gen::BADLANDS => { Wilds::one(r, &arr![actor::Kind::CAMEL, actor::Kind::CAMEL, actor::Kind::DONKEY, actor::Kind::HEN]) }
                7 | 9 => {
                    Wilds::one(r, &arr![actor::Kind::SHEEP, actor::Kind::SHEEP, actor::Kind::COW, actor::Kind::HEN, actor::Kind::DONKEY])
                }
                _ => {
                    Wilds::one(r, &arr![actor::Kind::COW, actor::Kind::COW, actor::Kind::PIG, actor::Kind::PIG, actor::Kind::SHEEP, actor::Kind::HEN,
                        actor::Kind::HEN, actor::Kind::HORSE, actor::Kind::DONKEY])
                }
            };
        }
        match biome {
            1 | 2 | 8 => { Wilds::one(r, &arr![actor::Kind::DEER, actor::Kind::DEER, actor::Kind::BOAR, actor::Kind::RABBIT]) }
            3 => { Wilds::one(r, &arr![actor::Kind::DEER, actor::Kind::HEN, actor::Kind::SHEEP, actor::Kind::RABBIT]) }
            4 => { actor::Kind::CAMEL }
            5 => {
                Wilds::one(r, &arr![actor::Kind::HORSE, actor::Kind::HORSE, actor::Kind::BOAR, actor::Kind::SHEEP, actor::Kind::DONKEY, actor::Kind::COW])
            }
            6 => { Wilds::one(r, &arr![actor::Kind::BOAR, actor::Kind::HEN, actor::Kind::PIG]) }
            7 | 9 => {
                Wilds::one(r, &arr![actor::Kind::DEER, actor::Kind::SHEEP, actor::Kind::SHEEP, actor::Kind::RABBIT])
            }
            10 => { Wilds::one(r, &arr![actor::Kind::HEN, actor::Kind::SHEEP, actor::Kind::DONKEY]) }
            Gen::MARSH => { Wilds::one(r, &arr![actor::Kind::PIG, actor::Kind::DEER, actor::Kind::HEN]) }
            Gen::MOOR => {
                Wilds::one(r, &arr![actor::Kind::SHEEP, actor::Kind::SHEEP, actor::Kind::RABBIT, actor::Kind::HORSE])
            }
            Gen::ELDER | Gen::GLADE => { Wilds::one(r, &arr![actor::Kind::DEER, actor::Kind::RABBIT]) }
            Gen::BADLANDS => { Wilds::one(r, &arr![actor::Kind::CAMEL, actor::Kind::DONKEY]) }
            Gen::FIELDS => {
                Wilds::one(r, &arr![actor::Kind::COW, actor::Kind::COW, actor::Kind::HORSE, actor::Kind::SHEEP, actor::Kind::HEN, actor::Kind::RABBIT])
            }
            _ => {
                Wilds::one(r, &arr![actor::Kind::SHEEP, actor::Kind::COW, actor::Kind::HEN, actor::Kind::RABBIT, actor::Kind::HORSE, actor::Kind::DEER,
                    actor::Kind::PIG, actor::Kind::BOAR])
            }
        }
    }
    /// What hunts here, day and night. Null where the land is tame.
    pub fn hunter(biome: i32, r: &Random) -> actor::Kind {
        match biome {
            1 | 2 | 8 => { Wilds::one(r, &arr![actor::Kind::WOLF, actor::Kind::WOLF, actor::Kind::BEAR]) }
            5 | Gen::BADLANDS => { actor::Kind::CAT }
            6 => { Wilds::one(r, &arr![actor::Kind::CAT, actor::Kind::GATOR]) }
            Gen::MARSH => { actor::Kind::GATOR }
            7 => { Wilds::one(r, &arr![actor::Kind::WOLF, actor::Kind::WOLF, actor::Kind::CAT, actor::Kind::BEAR]) }
            9 => { Wilds::one(r, &arr![actor::Kind::BEAR, actor::Kind::CAT, actor::Kind::WOLF]) }
            Gen::ELDER => { Wilds::one(r, &arr![actor::Kind::BEAR, actor::Kind::WOLF]) }
            Gen::MOOR => { actor::Kind::WOLF }
            4 => { if r.next_int_below(3) == 0 { actor::Kind::CAT } else { actor::Kind::NULL } }
            0 | Gen::FIELDS => { if r.next_int_below(4) == 0 { actor::Kind::WOLF } else { actor::Kind::NULL } }
            _ => { actor::Kind::NULL }
        }
    }
    /// The great monsters of the open land. Ogres sleep there by day; the others only come out at night.
    pub fn fiend(biome: i32, night: bool, r: &Random) -> actor::Kind {
        match biome {
            20 | 21 => {
                if night { Wilds::one(r, &arr![actor::Kind::WRAITH, actor::Kind::BARROW, actor::Kind::WEAVER]) } else { actor::Kind::NULL }
            }
            22 | 26 => { if night { Wilds::one(r, &arr![actor::Kind::MOON, actor::Kind::LYNX]) } else { actor::Kind::NULL } }
            23 | 28 => {
                if night { Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::GARGOYLE]) } else { actor::Kind::NULL }
            }
            24 | 29 => { if night { Wilds::one(r, &arr![actor::Kind::TROLL, actor::Kind::LYNX]) } else { actor::Kind::NULL } }
            25 | 30 => {
                if night { Wilds::one(r, &arr![actor::Kind::HOUND, actor::Kind::MANTICORE]) } else { actor::Kind::NULL }
            }
            27 => {
                if night { Wilds::one(r, &arr![actor::Kind::WEAVER, actor::Kind::WIDOW, actor::Kind::HAG]) } else { actor::Kind::NULL }
            }
            1 | 2 => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::WEAVER, actor::Kind::WRAITH, actor::Kind::COLOSSUS])
                } else { Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::OGRE, actor::Kind::COLOSSUS]) }
            }
            6 => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::WEAVER, actor::Kind::WEAVER, actor::Kind::TROLL, actor::Kind::TOAD])
                } else if r.next_int_below(4) == 0 { actor::Kind::TOAD } else { actor::Kind::NULL }
            }
            7 | 9 => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::TROLL, actor::Kind::TROLL, actor::Kind::OGRE, actor::Kind::LYNX, actor::Kind::LYNX])
                } else if r.next_int_below(3) == 0 { Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::LYNX]) } else { actor::Kind::NULL }
            }
            8 => {
                if night { Wilds::one(r, &arr![actor::Kind::TROLL, actor::Kind::OGRE, actor::Kind::WEAVER]) } else { actor::Kind::OGRE }
            }
            5 | Gen::BADLANDS => {
                if r.next_int_below(3) == 0 { Wilds::one(r, &arr![actor::Kind::BULL, actor::Kind::MANTICORE]) } else if night { Wilds::one(r,
                    &arr![actor::Kind::OGRE, actor::Kind::TROLL, actor::Kind::MANTICORE]) } else { actor::Kind::NULL }
            }
            Gen::MOOR => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::WRAITH, actor::Kind::HOUND, actor::Kind::HOUND, actor::Kind::BARROW, actor::Kind::TOLLKEEPER,
                        actor::Kind::SEXTON, actor::Kind::SEXTON])
                } else { Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::BARROW]) }
            }
            Gen::MARSH => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::WRAITH, actor::Kind::TROLL, actor::Kind::HOUND, actor::Kind::HAG, actor::Kind::TOAD, actor::Kind::TOAD])
                } else if r.next_int_below(3) == 0 { Wilds::one(r, &arr![actor::Kind::HAG, actor::Kind::TOAD]) } else { actor::Kind::NULL }
            }
            Gen::ELDER => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::WEAVER, actor::Kind::WRAITH, actor::Kind::COLOSSUS, actor::Kind::HAG, actor::Kind::MOON])
                } else if r.next_int_below(3) == 0 { Wilds::one(r, &arr![actor::Kind::WEAVER, actor::Kind::COLOSSUS,
                    actor::Kind::HAG]) } else { actor::Kind::NULL }
            }
            Gen::GLADE => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::WRAITH, actor::Kind::WEAVER, actor::Kind::MOON, actor::Kind::MOON])
                } else if r.next_int_below(4) == 0 { actor::Kind::MOON } else { actor::Kind::NULL }
            }
            0 | 3 | 4 | Gen::FIELDS => {
                if night && r.next_int_below(3) == 0 {
                    Wilds::one(r, &arr![actor::Kind::OGRE, actor::Kind::WRAITH, actor::Kind::HOUND, actor::Kind::TOLLKEEPER, actor::Kind::GUTTER,
                        actor::Kind::GUTTER])
                } else { actor::Kind::NULL }
            }
            _ => { actor::Kind::NULL }
        }
    }
    /// And those of caves, by height above the bottom of the world.
    pub fn lurker(y: f64, r: &Random) -> actor::Kind {
        if y < 70. {
            Wilds::one(r, &arr![actor::Kind::TROLL, actor::Kind::WEAVER, actor::Kind::BULL, actor::Kind::WRAITH, actor::Kind::WAX, actor::Kind::GUTTER,
                actor::Kind::BASILISK, actor::Kind::WIDOW, actor::Kind::MANTICORE])
        } else {
            Wilds::one(r, &arr![actor::Kind::WEAVER, actor::Kind::WEAVER, actor::Kind::TROLL, actor::Kind::SKITTER, actor::Kind::WAX, actor::Kind::GUTTER,
                actor::Kind::GUTTER, actor::Kind::BASILISK])
        }
    }
    /// Whose smaller relatives live here. water: at the edge of water.
    pub fn small(biome: i32, night: bool, water: bool, r: &Random) -> actor::Kind {
        if biome == 10 {
            return Wilds::one(r, &arr![actor::Kind::SALT, actor::Kind::SALT, actor::Kind::SALT, actor::Kind::BASILISK]);
        }
        if water && r.next_boolean() {
            return if Wilds::swamp(biome) { Wilds::one(r, &arr![actor::Kind::TOAD, actor::Kind::HYDRA]) } else { Wilds::one(r, &arr![actor::Kind::TOAD,
                actor::Kind::SALT, actor::Kind::HYDRA]) };
        }
        match biome {
            1 | 2 => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::HAG, actor::Kind::COLOSSUS, actor::Kind::HOUND, actor::Kind::WIDOW, actor::Kind::MOON])
                } else { Wilds::one(r, &arr![actor::Kind::COLOSSUS, actor::Kind::HAG, actor::Kind::BARROW]) }
            }
            3 => {
                if night { Wilds::one(r, &arr![actor::Kind::MOON, actor::Kind::SEXTON]) } else { Wilds::one(r, &arr![actor::Kind::COLOSSUS,
                    actor::Kind::TOLLKEEPER]) }
            }
            4 => { Wilds::one(r, &arr![actor::Kind::MANTICORE, actor::Kind::BASILISK]) }
            5 => {
                if night { Wilds::one(r, &arr![actor::Kind::MANTICORE, actor::Kind::HOUND]) } else { Wilds::one(r, &arr![actor::Kind::MANTICORE,
                    actor::Kind::BARROW, actor::Kind::TOLLKEEPER]) }
            }
            6 => { Wilds::one(r, &arr![actor::Kind::TOAD, actor::Kind::HYDRA, actor::Kind::COLOSSUS]) }
            7 | 9 => { Wilds::one(r, &arr![actor::Kind::LYNX, actor::Kind::LYNX, actor::Kind::DRAKE]) }
            8 => {
                if night { Wilds::one(r, &arr![actor::Kind::LYNX, actor::Kind::HOUND, actor::Kind::HAG]) } else { Wilds::one(r, &arr![actor::Kind::LYNX,
                    actor::Kind::BARROW, actor::Kind::COLOSSUS]) }
            }
            Gen::MARSH => { Wilds::one(r, &arr![actor::Kind::TOAD, actor::Kind::TOAD, actor::Kind::HYDRA, actor::Kind::HAG]) }
            Gen::MOOR => {
                if night { Wilds::one(r, &arr![actor::Kind::HOUND, actor::Kind::SEXTON, actor::Kind::LICH]) } else { Wilds::one(r, &arr![actor::Kind::BARROW,
                    actor::Kind::BARROW, actor::Kind::TOLLKEEPER]) }
            }
            Gen::ELDER => {
                if night { Wilds::one(r, &arr![actor::Kind::HAG, actor::Kind::MOON, actor::Kind::LICH, actor::Kind::COLOSSUS]) } else { Wilds::one(r,
                    &arr![actor::Kind::HAG, actor::Kind::COLOSSUS]) }
            }
            Gen::GLADE => {
                Wilds::one(r, &arr![actor::Kind::MOON, actor::Kind::MOON, actor::Kind::TOAD, actor::Kind::COLOSSUS])
            }
            Gen::BADLANDS => { Wilds::one(r, &arr![actor::Kind::MANTICORE, actor::Kind::BASILISK, actor::Kind::BARROW]) }
            _ => {
                if night {
                    Wilds::one(r, &arr![actor::Kind::SEXTON, actor::Kind::HOUND, actor::Kind::TOLLKEEPER, actor::Kind::GUTTER])
                } else { Wilds::one(r, &arr![actor::Kind::TOLLKEEPER, actor::Kind::BARROW]) }
            }
        }
    }
    /// Whose smaller relatives live under the ground.
    pub fn small_below(r: &Random) -> actor::Kind {
        Wilds::one(r, &arr![actor::Kind::WAX, actor::Kind::GUTTER, actor::Kind::GUTTER, actor::Kind::WIDOW, actor::Kind::BASILISK, actor::Kind::LICH])
    }
    /// A companion that likes this place, by name.
    pub fn companion(biome: i32, farm: bool, water: bool, r: &Random) -> Str {
        let l: Arr<Str> = if farm {
            arr![s!("Hearth Corgi"), s!("Loaf Cat"), s!("Kettle Sprite"), s!("Flour Mouse"), s!("Stitch Beetle"), s!("Quilt Moth"),
                if water { s!("Pond Duck") } else { s!("Woolly Lamb") }]
        } else if water { arr![s!("Brook Otter"), s!("Rain Peeper"), s!("Pond Duck"), s!("Brook Otter")] } else {
            match biome {
                1 | 2 | 8 | Gen::ELDER => {
                    arr![s!("Button Dormouse"), s!("Acorn Warden"), s!("Thimble Hedgehog"), s!("Truffle Pig"), s!("Bookmark Owl")]
                }
                4 | Gen::BADLANDS | 9 => { arr![s!("Teacup Wyrm")] }
                7 | Gen::MOOR => { arr![s!("Woolly Lamb"), s!("Bookmark Owl"), s!("Teacup Wyrm")] }
                6 | Gen::MARSH => { arr![s!("Rain Peeper"), s!("Dew Gecko")] }
                _ => {
                    arr![s!("Honey Puff"), s!("Dew Gecko"), s!("Woolly Lamb"), s!("Thimble Hedgehog"), s!("Stitch Beetle"), s!("Quilt Moth")]
                }
            }
        };
        l[r.next_int_below(l.len())].clone()
    }
    /// Do alligators live here?
    pub fn swamp(biome: i32) -> bool { biome == 6 || biome == Gen::MARSH }
    /// How many of the great monsters come together.
    pub fn pack(k: actor::Kind, r: &Random) -> i32 {
        if k == actor::Kind::HOUND || k == actor::Kind::GUTTER { 2 + r.next_int_below(2) } else { 1 }
    }
    /// How many of them come together.
    pub fn herd(k: actor::Kind, r: &Random) -> i32 {
        match k {
            actor::Kind::BEAR | actor::Kind::CAT => { 1 }
            actor::Kind::BOAR | actor::Kind::DONKEY | actor::Kind::GATOR => { 1 + r.next_int_below(2) }
            actor::Kind::HOUND | actor::Kind::GUTTER => { 2 + r.next_int_below(2) }
            actor::Kind::HORSE | actor::Kind::CAMEL | actor::Kind::WOLF => { 2 + r.next_int_below(3) }
            _ => { 1 + r.next_int_below(4) }
        }
    }
    pub fn coat(k: actor::Kind, biome: i32, r: &Random) -> Arr<i32> {
        let snow: bool = biome == 7 || biome == 9;
        let c: Arr<Arr<i32>> = match k {
            actor::Kind::COW => { Wilds::st().COWS.clone() }
            actor::Kind::PIG => { Wilds::st().PIGS.clone() }
            actor::Kind::HORSE => { Wilds::st().HORSES.clone() }
            actor::Kind::DONKEY => { Wilds::st().DONKEYS.clone() }
            actor::Kind::CAMEL => { Wilds::st().CAMELS.clone() }
            actor::Kind::RABBIT => { if snow { Wilds::st().WHITE.clone() } else { Wilds::st().HARES.clone() } }
            actor::Kind::BEAR => { if snow { Wilds::st().SNOWBEARS.clone() } else { Wilds::st().BEARS.clone() } }
            actor::Kind::CAT => {
                if snow { Wilds::st().SNOWCATS.clone() } else if biome == 6 { Wilds::st().PANTHERS.clone() } else { Wilds::st().CATS.clone() }
            }
            _ => { Arr::NULL }
        };
        if k == actor::Kind::HORSE { return arr![c[r.next_int_below(c.len())].clone()[0], c[r.next_int_below(c.len())].clone()[1]]; }
        if c.is_null() { Arr::NULL } else { c[r.next_int_below(c.len())].clone() }
    }
    /// From how far an animal runs from somebody who moves this fast and does not crouch.
    pub fn wary(k: actor::Kind, speed: f64) -> f64 {
        match k {
            actor::Kind::DEER => { (if speed > 5. { 14 } else if speed > 2. { 8 } else { 4 }) as f64 }
            actor::Kind::RABBIT => { if speed > 5. { 10. } else if speed > 2. { 6. } else { 2.5 } }
            actor::Kind::HORSE => { (if speed > 5. { 7 } else { 0 }) as f64 }
            _ => { 0. }
        }
    }
    /// From how far a predator goes for people when it is hungry.
    pub fn reach(k: actor::Kind) -> f64 {
        match k {
            actor::Kind::GOLEM => { 13. }
            actor::Kind::OGRE | actor::Kind::BULL => { 18. }
            actor::Kind::DRAGON => { 30. }
            actor::Kind::WEAVER => { 14. }
            actor::Kind::SKITTER | actor::Kind::QUEEN | actor::Kind::MIMIC => { 15. }
            actor::Kind::WOLF => { 20. }
            actor::Kind::GATOR => { 8. }
            actor::Kind::BEAR => { 6. }
            actor::Kind::CAT | actor::Kind::LYNX => { 24. }
            actor::Kind::BARROW => { 14. }
            actor::Kind::TOLLKEEPER => { 16. }
            actor::Kind::HOUND => { 18. }
            _ => { 22. }
        }
    }
    /// How far it follows them.
    pub fn chase(k: actor::Kind) -> f64 {
        match k {
            actor::Kind::GATOR => { 13. }
            actor::Kind::BEAR => { 22. }
            actor::Kind::DRAGON => { 110. }
            actor::Kind::WEAVER | actor::Kind::QUEEN | actor::Kind::MIMIC => { 26. }
            _ => { 38. }
        }
    }
}

