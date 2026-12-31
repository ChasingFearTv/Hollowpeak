#[allow(unused_imports)]
use crate::prelude::*;

/// What can be found: weapons, armor, spell books and treasure for chests, fallen foes and merchants. level 0 is a farmhouse, 5 the deepest dungeon.
pub struct Loot;
/// What all of `Loot` share.
#[derive(Default)]
pub struct LootStatics {
    /// Head and guard materials by how precious they are.
    pub HEADS_BY: Fin<Arr<Arr<i32>>>,
    pub GUARDS_BY: Fin<Arr<Arr<i32>>>,
}
static LOOT_STATICS: rt::shared::Statics<LootStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Loot {
    #[inline]
    pub fn st() -> &'static LootStatics { LOOT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LootStatics) {
        Fin::init(&st.HEADS_BY, arr![arr![0, 1, 2], arr![1, 2, 3, 6], arr![3, 7, 2, 14], arr![3, 4, 9, 10, 12, 14, 15], arr![4, 5, 9, 10, 11, 12, 8, 15],
            arr![13, 11, 5, 13, 16]]);
        Fin::init(&st.GUARDS_BY, arr![arr![0, 1, 0, 2, 23], arr![1, 2, 3, 23, 24], arr![4, 5, 2, 3, 15, 24], arr![5, 7, 5, 15, 17, 18, 19], arr![6, 8, 9, 10,
            11, 12, 16, 17, 20, 19], arr![13, 14, 16, 17, 12, 21, 22]]);
    }
    pub fn step(r: &Random, level: f64) -> i32 {
        let x: f64 = level + r.next_gaussian() * 0.85;
        max(0, min(5, round(x))) as i32
    }
    pub fn pick(r: &Random, v: &Arr<i32>) -> i32 { v[r.next_int_below(v.len())] }
    pub fn weapon(r: &Random, q: Rarity, level: f64) -> Ref<items::Tool> {
        let mut t: items::Type = items::Type::values()[r.next_int_below(items::Type::values().len())];
        if t.digs() && t != items::Type::AXE && t != items::Type::HAMMER && r.next_int_below(3) > 0 { t = items::Type::SWORD; }
        Loot::weapon_4(r, t, q, level)
    }
    pub fn weapon_4(r: &Random, t: items::Type, q: Rarity, level: f64) -> Ref<items::Tool> {
        let h: Arr<i32> = Loot::st().HEADS_BY[max(Loot::step(r, level), q.ordinal() - 1)].clone();
        let hd: i32 = if level >= 4. && q.ordinal() >= 3 && r.next_int_below(8) == 0 { Tree::SHADE
            + r.next_int_below(3) } else { h[r.next_int_below(h.len())] };
        let dl: i32 = if q.ordinal() >= 3 { Loot::pick(r, &arr![3, 5, 6, 7, 8, 9]) } else if q.ordinal() == 2 { Loot::pick(r, &arr![2, 3, 4,
            5]) } else { Loot::pick(r, &arr![0, 1, 2, 4]) };
        let gm: i32 = if q.ordinal() >= 2 || r.next_int_below(5) == 0 { 1 + r.next_int_below(5) } else { 0 };
        items::Tool::make(t, hd, dl, gm, q, r)
    }
    pub fn wear(r: &Random, q: Rarity, level: f64) -> Ref<Wear> { Loot::wear_4(r, wear::Slot::values()[r.next_int_below(6)], q, level) }
    pub fn wear_4(r: &Random, s: wear::Slot, q: Rarity, level: f64) -> Ref<Wear> {
        let h: Arr<i32> = Loot::st().GUARDS_BY[max(Loot::step(r, level), q.ordinal() - 1)].clone();
        let mut made: i32 = h[r.next_int_below(h.len())];
        if s == wear::Slot::SHIELD {
            {
                let mut t: i32 = 0;
                while t < 9 && Materials::st().GUARDS[made].clone().mat == Sculpt::CLOTH {
                    made = h[r.next_int_below(h.len())];
                    t += 1;
                }
            }
            if Materials::st().GUARDS[made].clone().mat == Sculpt::CLOTH { made = Tree::G_WOOD; }
        }
        if level >= 4. && q.ordinal() >= 3 && r.next_int_below(8) == 0 { made = Tree::G_SHADE + r.next_int_below(3); }
        let w: Ref<Wear> = Wear::make(s, made, q, r);
        if w.line() == wear::Line::CLOTH || s == wear::Slot::CLOAK {
            w.dye.set(Loot::pick(r, &arr![0x2f5fa8, 0xa83232, 0x2f7d4f, 0x6a3f98, 0xc8782c, 0x2b8a92, 0x3a3f4c, 0xd8c8a0, 0x8a2f58]));
        }
        w
    }
    pub fn spell(r: &Random, q: Rarity) -> Spell {
        let l: List<Spell> = List::new();
        for s in Spell::values().iter() {
            if s.rarity.get() == q { l.add(s); }
        }
        l.get(r.next_int_below(l.size()))
    }
    /// Something with a rarity: weapon, armor or spell book.
    pub fn prize(r: &Random, q: Rarity, level: f64) -> Ref<items::Stack> {
        let k: i32 = r.next_int_below(10);
        if k == 9 && r.next_int_below(3) == 0 {
            let t: Trinket = Trinket::any(r, q);
            if !t.is_null() { return items::Stack::new_2(t.item.get(), 1); }
        }
        if k < 4 { items::Stack::new(&Loot::weapon(r, q, level)) } else if k < 8 { items::Stack::new_1(&Loot::wear(r, q,
            level)) } else { items::Stack::new_2(Loot::spell(r, q).book(), 1) }
    }
    /// Fills a chest that nobody has opened before.
    pub fn fill(b: &Ref<Bag>, r: &Random, level: f64, luck: f64) {
        let l: List<Ref<items::Stack>> = List::new();
        l.add(items::Stack::new_2(Items::PESO, ((1 + r.next_int_below(4)) as f64 * (1. + level * level * 0.32)) as i32));
        let n: i32 = 2 + r.next_int_below(3) + (level * 0.5) as i32;
        for i in 0..n {
            let k: i32 = r.next_int_below(12);
            l.add(match k {
                0 => { items::Stack::new_2(Blocks::TORCH, 2 + r.next_int_below(6)) }
                1 => { items::Stack::new_2(Items::PIE, 1 + r.next_int_below(2)) }
                2 => { items::Stack::new_2(Items::SHOT, 6 + r.next_int_below(20)) }
                3 => { items::Stack::new_2(Items::TONIC, 1 + r.next_int_below(2)) }
                4 => { items::Stack::new_2(Meat::st().ALL[r.next_int_below(Meat::KINDS)].roast(), 1 + r.next_int_below(3)) }
                5 | 6 => {
                    items::Stack::new_2(if level < 1. { Items::COPPER_BAR } else if level < 2.4 || r.next_int_below(4) != 0 { Items::IRON_BAR } else {
                        Loot::pick(r, &arr![Items::GOLD_BAR, Items::EMBER_BAR, Items::FROST_BAR, Items::MOON_BAR, Items::SKY_BAR])
                    }, 1 + r.next_int_below(4))
                }
                7 | 8 => {
                    items::Stack::new_2(if level < 1. || r.next_int_below(3) != 0 { Items::AMBER_GEM } else { Loot::pick(r, &arr![Items::AMBER_GEM,
                        Items::RUBY_GEM, Items::SAPPHIRE_GEM, Items::LUMINITE_GEM]) }, 1 + r.next_int_below(2))
                }
                9 => {
                    items::Stack::new_2(if level > 3.4 { if r.next_int_below(3) == 0 { Items::STAR_BAR } else { Items::DIAMOND_GEM } } else { Items::FIBER },
                        if level > 3.4 { 1 } else { 3 + r.next_int_below(5) })
                }
                10 => { items::Stack::new_2(Items::POWDER, 2 + r.next_int_below(5)) }
                _ => { items::Stack::new_2(Items::HIDE, 1 + r.next_int_below(3)) }
            });
        }
        let prizes: i32 = if level < 0.6 { if r.next_int_below(3) == 0 { 1 } else { 0 } } else { 1 + (if r.next_double() < level * 0.11 { 1 } else { 0 }) };
        for i in 0..prizes { l.add(Loot::prize(r, Rarity::roll(r, luck + level * 0.42), level)); }
        {
            let mut i: i32 = 0;
            while i < l.size() {
                for k in (i + 1..=l.size() - 1).rev() {
                    if l.get(i).same(&l.get(k)) && l.get(i).max() > 1 {
                        l.get(i).n.set(min(l.get(i).max(), l.get(i).n.get() + l.get(k).n.get()));
                        l.remove_at(k);
                    }
                }
                i += 1;
            }
        }
        for s in l.iter() {
            for t in 0..40 {
                let i: i32 = r.next_int_below(b.s.len());
                if b.s[i].is_null() {
                    b.s.set(i, s.clone());
                    break;
                }
            }
        }
        b.changes.add(1);
    }
    // What a chest of the world holds, judged by where it stands.
    /// Strong vaults still guarantee a rare item. Top-tier pieces are exceptional.
    pub fn treasure(r: &Random, might: f64) -> Rarity {
        let strength: f64 = clamp(might, 0., 1.);
        let f: f64 = r.next_double();
        if strength > 0.70 && f < 0.025 { return Rarity::LEGENDARY; }
        if f < 0.09 + 0.24 * strength { Rarity::VERY_RARE } else { Rarity::RARE }
    }
    pub fn chest(g: &Ref<Game>, b: &Ref<Bag>, x: i32, y: i32, z: i32) {
        let r: Random = Random::new(g.seed.get() as i64 * 31 + Game::key(x, y, z));
        let mut level: f64 = g.world.peek().main.loot_level(x, y, z);
        let u: Ref<Ruin> = g.places.ruin(x as f64, z as f64);
        if !u.is_null() { level = max(level, if u.prize[0] == x && u.prize[1] == y && u.prize[2] == z { 2.8 } else { 1. }); }
        Loot::fill(b, &r, level, g.luck());
        {
            let mut k: i32 = g.player.peek().perks.n(Perk::HUNTER) + (if g.player.peek().trinkets.has(Trinket::KEY) { 1 } else { 0 });
            let mut i: i32 = 0;
            while i < b.s.len() && k > 0 {
                if b.s[i].is_null() {
                    b.s.set(i, Loot::prize(&r, Rarity::roll(&r, g.luck() + 0.5), level));
                    k -= 1;
                }
                i += 1;
            }
        }
        if y > 330 { Heights::hoard(g, b, &r, x, y, z); }
        let d: Ref<Dungeon> = g.delve.at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        if d.is_null() || d.vault.peek().is_null() || d.vault.peek()[0] != x || d.vault.peek()[1] != y || d.vault.peek()[2] != z { return; }
        // the vault never disappoints
        if d.site.type_.get() == dungeon::Type::HIVE { b.add(&items::Stack::new_2(Items::ROYALJELLY, 1 + r.next_int_below(2))); }
        let q: Rarity = Loot::treasure(&r, d.site.might.get());
        {
            let mut i: i32 = 0;
            while i < b.s.len() {
                if b.s[i].is_null() {
                    b.s.set(i, Loot::prize(&r, q, level));
                    break;
                }
                i += 1;
            }
        }
    }
    /// Extra drops of a fallen foe besides its hide and bones. What it wore and fought with stays on the body, see Fallen.
    pub fn fallen(g: &Ref<Game>, a: &Ref<Actor>, out: &Fun<dyn Fn(&Ref<items::Stack>)>) {
        let mut w: Ref<Mob> = Default::default();
        if !a.foe() || a.bind_to(&mut w) && w.called() { return; }
        let r: Random = a.rnd.clone();
        let tr: Trinket = Trinket::left(a);
        if !tr.is_null() { (out)(&items::Stack::new_2(tr.item.get(), 1)); }
        let mut z: Ref<Fiend> = Default::default();
        let mut q: Ref<Mob> = Default::default();
        let heart: i32 = if a.kind.get() == actor::Kind::WRAITH {
            if r.next_int_below(100) < 10 || a.bind_to(&mut z) && z.shadow.get() { Items::SHADEHEART } else { 0 }
        } else if a.kind.get() == actor::Kind::LICH { Items::SHADEHEART } else if a.kind.get() == actor::Kind::LYNX { if r.next_int_below(100) < 5 { Items::WINTERHEART } else { 0 } } else if a.kind.get() == actor::Kind::TROLL { if r.next_int_below(100) < 18 { Items::WINTERHEART } else { 0 } } else if a.kind.get() == actor::Kind::DRAGON { Items::CINDERHEART } else if a.bind_to(&mut q) && !q.den.peek().is_null() && q.role() == Dungeon::BOSS {
            if q.breed.get() == dungeon::Breed::EMBER { Items::CINDERHEART } else if q.breed.get() == dungeon::Breed::FROST { Items::WINTERHEART } else if r.next_int_below(3) == 0 { Items::SHADEHEART } else { 0 }
        } else { 0 };
        if heart > 0 { (out)(&items::Stack::new_2(heart, if a.kind.get() == actor::Kind::DRAGON { 2 } else { 1 })); }
        // Creatures yield their own materials. Only tool users and hoarders carry extra equipment.
        if !(match a.kind.get() {
            actor::Kind::GRUK | actor::Kind::BONELING | actor::Kind::OGRE | actor::Kind::TROLL | actor::Kind::MIMIC | actor::Kind::WRAITH | actor::Kind::LICH | actor::Kind::HAG | actor::Kind::SEXTON | actor::Kind::TOLLKEEPER | actor::Kind::DRAGON => { true }
            _ => { false }
        }) { return; }
        let luck: f64 = g.luck();
        let k: f64 = a.might();
        let mut boss: Ref<Mob> = Default::default();
        let great: bool = a.kind.get() == actor::Kind::DRAGON || a.kind.get() == actor::Kind::LICH || a.bind_to(&mut boss) && boss.lord();
        let p: f64 = if great { 1. } else if Fiend::is(a.kind.get()) && a.kind.get() != actor::Kind::SKITTER { 0.09 + k * 0.06 } else { 0.025 + k * 0.05 };
        if r.next_double() < p {
            (out)(&Loot::prize(&r, if great {
                Rarity::at(max(if a.kind.get() == actor::Kind::DRAGON { 3 } else { 2 }, Rarity::roll(&r, luck + 3. + k).ordinal()))
            } else { Rarity::roll(&r, luck + k * 1.5) }, min(5., 1. + k * 1.2)));
        }
    }
}

