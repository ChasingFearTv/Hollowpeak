#[allow(unused_imports)]
use crate::prelude::*;

/// Special powers of rare, very rare and legendary weapons. Saved by number: add new ones at the end.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Power(pub i16);
#[derive(Default)]
pub struct PowerData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
}
rt::kinds!(Power, PowerData, PowerStatics, "hp.Power", ["NONE", "LEECH", "GIANT", "ECHO", "THUNDER", "WIND", "QUICK", "FORTUNE", "LASTING", "SUN", "SPELL"]);
/// What all of `Power` share.
#[derive(Default)]
pub struct PowerStatics {
    pub FIRST: Fin<Arr<Str>>,
    pub BLADE: Fin<Arr<Str>>,
    pub BLUNT: Fin<Arr<Str>>,
    pub POINT: Fin<Arr<Str>>,
    pub SHOT: Fin<Arr<Str>>,
    pub all: rt::shared::Kinds<Power, PowerData>,
}
static POWER_STATICS: rt::shared::Statics<PowerStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Power {
    pub const NONE: Power = Power(0);
    pub const LEECH: Power = Power(1);
    pub const GIANT: Power = Power(2);
    pub const ECHO: Power = Power(3);
    pub const THUNDER: Power = Power(4);
    pub const WIND: Power = Power(5);
    pub const QUICK: Power = Power(6);
    pub const FORTUNE: Power = Power(7);
    pub const LASTING: Power = Power(8);
    pub const SUN: Power = Power(9);
    pub const SPELL: Power = Power(10);
    #[inline]
    pub fn st() -> &'static PowerStatics { POWER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PowerStatics) {
        st.all.make(11, Power);
        Power::NONE.construct(&s!(""), &s!(""));
        Power::LEECH.construct(&s!("Leeching"), &s!("Part of the damage you deal heals you"));
        Power::GIANT.construct(&s!("Giantslaying"), &s!("Two fifths more damage to golems and other big foes"));
        Power::ECHO.construct(&s!("Echoing"), &s!("One blow in five strikes twice"));
        Power::THUNDER.construct(&s!("Thundering"), &s!("One blow in four sends lightning to others nearby"));
        Power::WIND.construct(&s!("Windcutting"), &s!("Heavy attacks throw a blade of wind"));
        Power::QUICK.construct(&s!("Quickening"), &s!("A fifth faster and far less tiring"));
        Power::FORTUNE.construct(&s!("Fortunate"), &s!("Better finds from ores and fallen foes"));
        Power::LASTING.construct(&s!("Everlasting"), &s!("Never breaks"));
        Power::SUN.construct(&s!("Sunlit"), &s!("Lights the dark, a third stronger at night"));
        Power::SPELL.construct(&s!("Spellwoven"), &s!("Every blow gives back magic power"));
        Fin::init(&st.FIRST, arr![s!("Dawn"), s!("Storm"), s!("Ash"), s!("Star"), s!("Frost"), s!("Moon"), s!("Thorn"), s!("Wyrm"), s!("Sun"), s!("Raven"),
            s!("Tide"), s!("Ember"), s!("Night"), s!("Sky"), s!("Oath"), s!("Dusk"), s!("Iron"), s!("Silver")]);
        Fin::init(&st.BLADE, arr![s!("splitter"), s!("vow"), s!("whisper"), s!("song"), s!("bane"), s!("render"), s!("edge"), s!("fall"), s!("brand"),
            s!("sorrow")]);
        Fin::init(&st.BLUNT, arr![s!("breaker"), s!("fall"), s!("hymn"), s!("crusher"), s!("vow"), s!("toll"), s!("wrath"), s!("anvil")]);
        Fin::init(&st.POINT, arr![s!("seeker"), s!("needle"), s!("sting"), s!("reach"), s!("whisper"), s!("lance"), s!("vow")]);
        Fin::init(&st.SHOT, arr![s!("caller"), s!("voice"), s!("judge"), s!("thunder"), s!("herald"), s!("oath")]);
    }
    pub fn construct(self, t: &Str, a: &Str) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.about, a.clone());
    }
    pub fn at(i: i32) -> Power {
        let v: Arr<Power> = Power::values();
        if i < 0 || i >= v.len() { Power::NONE } else { v[i] }
    }
    /// A power that makes sense on this kind of weapon and differs from another one.
    pub fn pick(r: &Random, t: items::Type, not: Power) -> Power {
        loop {
            let p: Power = Power::values()[1 + r.next_int_below(Power::values().len() - 1)];
            if p == not || t.gun() && (p == Power::WIND || p == Power::SPELL) || p == Power::WIND && t.kind.get() == weapon::Kind::DAGGERS { continue; }
            return p;
        }
    }
    /// The own name of a legendary weapon.
    pub fn name_(r: &Random, t: items::Type) -> Str {
        let e: Arr<Str> = if t.gun() { Power::st().SHOT.clone() } else {
            match Materials::hit(t) {
                materials::Hit::BLUNT => { Power::st().BLUNT.clone() }
                materials::Hit::PIERCE => { Power::st().POINT.clone() }
                _ => { Power::st().BLADE.clone() }
            }
        };
        let a: Str = Power::st().FIRST[r.next_int_below(Power::st().FIRST.len())].clone();
        let b: Str = e[r.next_int_below(e.len())].clone();
        if a.to_lower_case().ends_with(&b.substring_to(0, 1)) || a.equals_ignore_case(&b) { cat!("Dawn", b) } else { cat!(a, b) }
    }
}

