#[allow(unused_imports)]
use crate::prelude::*;

/// Binding a learned power at the Enchanter. Weapons and tools carry powers, clothes and armor carry boons. The hero learns them from books and people,
/// or by unravelling a thing that has one, which destroys it. Common things are too plain to hold magic.
pub struct Rune;
#[allow(dead_code)]
impl Rune {
    /// What the altar wants beside pesoGems: item and amount.
    pub fn needs(p: Power) -> Arr<i32> {
        match p {
            Power::LEECH => { Rune::n(Items::RUBY_GEM, 2) }
            Power::GIANT => { Rune::n(Items::CORE, 1) }
            Power::ECHO => { Rune::n(Items::AMBER_GEM, 4) }
            Power::THUNDER => { Rune::n(Items::SAPPHIRE_GEM, 2) }
            Power::WIND => { Rune::n(Items::FEATHER, 16) }
            Power::QUICK => { Rune::n(Items::SKY_BAR, 1) }
            Power::FORTUNE => { Rune::n(Items::DIAMOND_GEM, 2) }
            Power::LASTING => { Rune::n(Items::STAR_BAR, 1) }
            Power::SUN => { Rune::n(Items::LUMINITE_GEM, 4) }
            Power::SPELL => { Rune::n(Items::MOON_BAR, 1) }
            _ => { Rune::n(Items::PESO, 0) }
        }
    }
    pub fn needs_1(b: wear::Boon) -> Arr<i32> {
        match b {
            wear::Boon::HEARTY => { Rune::n(Items::RUBY_GEM, 1) }
            wear::Boon::TIRELESS => { Rune::n(Items::AMBER_GEM, 3) }
            wear::Boon::ARCANE => { Rune::n(Items::MOON_BAR, 1) }
            wear::Boon::SWIFT => { Rune::n(Items::SKY_BAR, 1) }
            wear::Boon::FEATHER => { Rune::n(Items::FEATHER, 10) }
            wear::Boon::THORNS => { Rune::n(Items::FANG, 6) }
            wear::Boon::WARD => { Rune::n(Items::NIGHTSHARD, 2) }
            wear::Boon::MENDING => { Rune::n(Blocks::ANCIENTWOOD, 4) }
            wear::Boon::VITAL => { Rune::n(Items::HONEY, 8) }
            wear::Boon::LUCKY => { Rune::n(Items::DIAMOND_GEM, 1) }
            _ => { Rune::n(Items::PESO, 0) }
        }
    }
    pub fn n(item: i32, n: i32) -> Arr<i32> { arr![item, n] }
    /// Clever heads waste less: pesoGems for a piece of this rarity.
    pub fn price(r: Rarity, skills: &Arr<i32>) -> i32 {
        round(arr![60., 60., 110., 180., 300.][r.ordinal()] * max(0.5, 1. - (skills[Skill::INTELLIGENCE.ordinal()] - 10) as f64 * 0.04)) as i32
    }
    /// Why this power cannot go on this tool, or null when it can.
    pub fn no(t: &Ref<items::Tool>, p: Power) -> Str {
        if t.rarity.get() == Rarity::COMMON { return s!("Common things cannot hold magic"); }
        if t.has(p) { return cat!("It is already ", p.title.to_lower_case()); }
        if t.type_.get().gun() && (p == Power::WIND || p == Power::SPELL) { return s!("Not for guns"); }
        if p == Power::WIND && t.type_.get() == items::Type::DAGGERS { return s!("Too short for this"); }
        Str::NULL
    }
    pub fn no_2(w: &Ref<Wear>, b: wear::Boon) -> Str {
        if w.rarity.get() == Rarity::COMMON { s!("Common things cannot hold magic") } else if w.boon.get() == b { cat!("It is already ",
            b.title.to_lower_case()) } else { Str::NULL }
    }
    /// The same tool with another power. A legend keeps its name and its second power.
    pub fn enchant(t: &Ref<items::Tool>, p: Power) -> Ref<items::Stack> {
        let o: Ref<items::Tool> = items::Tool::new_7(t.type_.get(), t.head.get(), t.handle.get(), t.gem.get(), t.rarity.get(), p, t.power2.get());
        o.used.set(t.used.get());
        o.weapon.style.set(t.weapon.style.get());
        if !t.weapon.gun.peek().is_null() {
            o.weapon.gun.peek().loaded.set(min(t.weapon.gun.peek().loaded.get(), o.weapon.gun.peek().magazine.get()));
        }
        if t.rarity.get() == Rarity::LEGENDARY { o.name.set(t.name.get()); }
        items::Stack::new(&Charm::keep(t, &o))
    }
    pub fn enchant_2(w: &Ref<Wear>, b: wear::Boon) -> Ref<items::Stack> {
        let o: Ref<Wear> = Wear::new(w.slot.get(), w.made.get(), w.rarity.get(), b);
        o.used.set(w.used.get());
        o.dye.set(w.dye.get());
        if w.rarity.get() == Rarity::LEGENDARY { o.name.set(w.name.get()); }
        items::Stack::new_1(&Charm::keep_2(w, &o))
    }
}

