#[allow(unused_imports)]
use crate::prelude::*;

/// pesoGems, the money of the whole planet. Every gem has one of five colours, and the colour tells its worth: a creature
/// that carries much drops gems of the higher colours. In the bag they are simply counted.
pub struct Peso;
/// What all of `Peso` share.
#[derive(Default)]
pub struct PesoStatics {
    /// Worth of a white, green, blue, purple and golden gem.
    pub WORTH: Fin<Arr<i32>>,
    pub COLOR: Fin<Arr<Str>>,
}
static PESO_STATICS: rt::shared::Statics<PesoStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Peso {
    /// The most gems one purse falls apart into.
    pub const PIECES: i32 = 7;
    #[inline]
    pub fn st() -> &'static PesoStatics { PESO_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PesoStatics) {
        Fin::init(&st.WORTH, arr![1, 5, 20, 100, 500]);
        Fin::init(&st.COLOR, arr![s!("white"), s!("green"), s!("blue"), s!("purple"), s!("golden")]);
    }
    /// Which colour a gem (or a pile) of this worth has, 0 to 4. The colours are those of the rarity steps.
    pub fn step(n: i32) -> i32 {
        let mut s: i32 = 0;
        while s < 4 && n >= Peso::st().WORTH[s + 1] { s += 1; }
        s
    }
    pub fn say(n: i32) -> Str { cat!(n, if n == 1 { s!(" pesoGem") } else { s!(" pesoGems") }) }
    /// Splits an amount into gems, the most precious first. The last one takes what is left when there would be too many.
    pub fn split(mut n: i32) -> List<i32> {
        let l: List<i32> = List::new();
        {
            let mut s: i32 = 4;
            while s >= 0 && n > 0 {
                while n >= Peso::st().WORTH[s] {
                    if l.size() == Peso::PIECES - 1 {
                        l.add(n);
                        return l;
                    }
                    l.add(Peso::st().WORTH[s]);
                    n -= Peso::st().WORTH[s];
                }
                s -= 1;
            }
        }
        l
    }
    /// What a creature carries. might is 0 for ordinary foes and up to 3 for bosses.
    pub fn purse(k: actor::Kind, might: f64, r: &Random) -> i32 {
        let mut n: f64 = match k {
            actor::Kind::GLOB => { (if r.next_int_below(5) < 2 { 1 + r.next_int_below(4) } else { 0 }) as f64 }
            actor::Kind::GRUK => { (2 + r.next_int_below(11)) as f64 }
            actor::Kind::BONELING => { (1 + r.next_int_below(5)) as f64 }
            actor::Kind::GOLEM => { (60 + r.next_int_below(110)) as f64 }
            actor::Kind::OGRE => { (25 + r.next_int_below(40)) as f64 }
            actor::Kind::TROLL | actor::Kind::GARGOYLE => { (12 + r.next_int_below(30)) as f64 }
            actor::Kind::BULL => { (40 + r.next_int_below(70)) as f64 }
            actor::Kind::MIMIC => { (60 + r.next_int_below(120)) as f64 }
            // they eat gems
            actor::Kind::WEAVER => { r.next_int_below(16) as f64 }
            actor::Kind::HOUND | actor::Kind::LYNX => { 0. }
            actor::Kind::BARROW => { (60 + r.next_int_below(120)) as f64 }
            // what they were buried with
            actor::Kind::COLOSSUS => { 0. }
            actor::Kind::HAG => { (15 + r.next_int_below(30)) as f64 }
            actor::Kind::SEXTON => { (30 + r.next_int_below(60)) as f64 }
            // it opens graves too
            actor::Kind::GUTTER => { (6 + r.next_int_below(16)) as f64 }
            actor::Kind::WAX => { 0. }
            actor::Kind::WIDOW => { (50 + r.next_int_below(90)) as f64 }
            // it sits on what others locked away
            actor::Kind::SALT => { (20 + r.next_int_below(40)) as f64 }
            actor::Kind::TOAD | actor::Kind::MOON => { 0. }
            actor::Kind::BASILISK => { (10 + r.next_int_below(40)) as f64 }
            actor::Kind::DRAKE => { (25 + r.next_int_below(50)) as f64 }
            actor::Kind::MANTICORE => { (20 + r.next_int_below(60)) as f64 }
            actor::Kind::HYDRA => { (90 + r.next_int_below(140)) as f64 }
            actor::Kind::TOLLKEEPER => { (90 + r.next_int_below(140)) as f64 }
            actor::Kind::LICH => { (70 + r.next_int_below(110)) as f64 }
            actor::Kind::WRAITH => { (8 + r.next_int_below(24)) as f64 }
            actor::Kind::QUEEN => { (90 + r.next_int_below(120)) as f64 }
            actor::Kind::DRAGON => { (420 + r.next_int_below(500)) as f64 }
            _ => { 0. }
        };
        if k == actor::Kind::BONELING { return n as i32; }
        n *= 0.33;
        // now and then someone has robbed a traveller
        round(n * (1. + might * 2.6)) as i32
    }
}

