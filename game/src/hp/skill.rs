#[allow(unused_imports)]
use crate::prelude::*;

/// The five skills of the hero. Everything a skill changes is worked out here, so the numbers on the screens are the numbers the game uses.
/// 10 is ordinary. Skills say how well the hero does things; how much health, stamina and magic there is comes from level-ups alone (see Growth).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Skill(pub i16);
#[derive(Default)]
pub struct SkillData {
    pub title: Fin<Str>,
    pub about: Fin<Str>,
    pub color: Fin<i32>,
}
rt::kinds!(Skill, SkillData, SkillStatics, "hp.Skill", ["STRENGTH", "DEXTERITY", "CONSTITUTION", "INTELLIGENCE", "CHARISMA"]);
/// What all of `Skill` share.
#[derive(Default)]
pub struct SkillStatics {
    pub ALL: Fin<Arr<Skill>>,
    pub all: rt::shared::Kinds<Skill, SkillData>,
}
static SKILL_STATICS: rt::shared::Statics<SkillStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Skill {
    pub const STRENGTH: Skill = Skill(0);
    pub const DEXTERITY: Skill = Skill(1);
    pub const CONSTITUTION: Skill = Skill(2);
    pub const INTELLIGENCE: Skill = Skill(3);
    pub const CHARISMA: Skill = Skill(4);
    /// Where every skill starts, how high a new hero may go in one, and the points a new hero can spend.
    pub const LOW: i32 = 8;
    pub const HIGH: i32 = 16;
    pub const POINTS: i32 = 15;
    #[inline]
    pub fn st() -> &'static SkillStatics { SKILL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SkillStatics) {
        st.all.make(5, Skill);
        Skill::STRENGTH.construct(&s!("Strength"), &s!("Heavy blows, quick digging, armor that feels light"), 0xffe8835a_u32 as i32);
        Skill::DEXTERITY.construct(&s!("Dexterity"), &s!("Quick hands, light feet and a steady aim"), 0xff8ed46a_u32 as i32);
        Skill::CONSTITUTION.construct(&s!("Constitution"), &s!("Takes a beating and gets back up"), 0xfff0626c_u32 as i32);
        Skill::INTELLIGENCE.construct(&s!("Intelligence"), &s!("Strong spells and a mind that clears quickly"), 0xff6ab0ff_u32 as i32);
        Skill::CHARISMA.construct(&s!("Charisma"), &s!("Good prices, lucky finds and quick friends"), 0xfff2c14e_u32 as i32);
        Fin::init(&st.ALL, Skill::values());
    }
    pub fn construct(self, title: &Str, about: &Str, color: i32) {
        Fin::init(&self.title, title.clone());
        Fin::init(&self.about, about.clone());
        Fin::init(&self.color, color);
    }
    pub fn by(value: i32, step: f64) -> f64 { max(0.1, 1. + (value - 10) as f64 * step) }
    pub fn in_(self, skills: &Arr<i32>) -> i32 { skills[self.ordinal()] }
    // strength
    pub fn melee(s: &Arr<i32>) -> f64 { Skill::by(Skill::STRENGTH.in_(s), 0.05) }
    pub fn dig(s: &Arr<i32>) -> f64 { Skill::by(Skill::STRENGTH.in_(s), 0.04) }
    /// How heavy armor feels.
    pub fn weight(s: &Arr<i32>) -> f64 { max(0.2, 1. - (Skill::STRENGTH.in_(s) - 10) as f64 * 0.05) }
    // dexterity
    pub fn shot(s: &Arr<i32>) -> f64 { Skill::by(Skill::DEXTERITY.in_(s), 0.05) }
    pub fn hands(s: &Arr<i32>) -> f64 { min(1.6, Skill::by(Skill::DEXTERITY.in_(s), 0.02)) }
    pub fn feet(s: &Arr<i32>) -> f64 { min(1.3, Skill::by(Skill::DEXTERITY.in_(s), 0.01)) }
    // constitution
    /// Share of any harm that is felt.
    pub fn hurt(s: &Arr<i32>) -> f64 { 1. / Skill::by(Skill::CONSTITUTION.in_(s), 0.04) }
    pub fn breath(s: &Arr<i32>) -> f64 { Skill::by(Skill::CONSTITUTION.in_(s), 0.04) }
    pub fn food(s: &Arr<i32>) -> f64 { Skill::by(Skill::CONSTITUTION.in_(s), 0.05) }
    // intelligence
    pub fn spell(s: &Arr<i32>) -> f64 { Skill::by(Skill::INTELLIGENCE.in_(s), 0.05) }
    pub fn clear(s: &Arr<i32>) -> f64 { Skill::by(Skill::INTELLIGENCE.in_(s), 0.06) }
    /// How long spells rest.
    pub fn rest(s: &Arr<i32>) -> f64 { 1. / Skill::by(Skill::INTELLIGENCE.in_(s), 0.03) }
    // charisma
    pub fn price(s: &Arr<i32>) -> f64 { max(0.6, 1. - (Skill::CHARISMA.in_(s) - 10) as f64 * 0.012) }
    pub fn luck(s: &Arr<i32>) -> f64 { (Skill::CHARISMA.in_(s) - 10) as f64 * 0.12 }
    pub fn trust(s: &Arr<i32>) -> f64 { Skill::by(Skill::CHARISMA.in_(s), 0.08) }
    /// What a value of this skill means, in plain numbers.
    pub fn effects(self, value: i32) -> Arr<Str> {
        let s: Arr<i32> = arr![10, 10, 10, 10, 10];
        s.set(self.ordinal(), value);
        match self {
            Skill::STRENGTH => {
                arr![Skill::say(&s!("Melee damage"), Skill::melee(&s)), Skill::say(&s!("Digging"), Skill::dig(&s)), Skill::say(&s!("Armor weight"),
                    Skill::weight(&s))]
            }
            Skill::DEXTERITY => {
                arr![Skill::say(&s!("Gun damage"), Skill::shot(&s)), Skill::say(&s!("Attack speed"), Skill::hands(&s)), Skill::say(&s!("Running"),
                    Skill::feet(&s))]
            }
            Skill::CONSTITUTION => {
                arr![Skill::say(&s!("Harm taken"), Skill::hurt(&s)), Skill::say(&s!("Stamina returns"), Skill::breath(&s)), Skill::say(&s!("Food heals"),
                    Skill::food(&s))]
            }
            Skill::INTELLIGENCE => {
                arr![Skill::say(&s!("Spell power"), Skill::spell(&s)), Skill::say(&s!("Mana returns"), Skill::clear(&s)), Skill::say(&s!("Spell rest"),
                    Skill::rest(&s))]
            }
            Skill::CHARISMA => {
                arr![Skill::say(&s!("Shop prices"), Skill::price(&s)), Skill::say(&s!("Rare finds"), Skill::rare(Skill::luck(&s)) / Skill::rare(0.)),
                    Skill::say(&s!("Trust grows"), Skill::trust(&s))]
            }
            _ => unreachable!(),
        }
    }
    pub fn rare(luck: f64) -> f64 {
        let mut t: f64 = 0.;
        for r in Rarity::values().iter() {
            if r.ordinal() >= 2 { t += r.chance(luck); }
        }
        t
    }
    pub fn say(what: &Str, factor: f64) -> Str {
        let p: i64 = round((factor - 1.) * 100.);
        if p == 0 { cat!(what, " as usual") } else { say!(&s!("%s %s%d %%"), what, if p > 0 { s!("+") } else { s!("−") }, p.abs()) }
    }
}

