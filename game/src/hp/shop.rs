#[allow(unused_imports)]
use crate::prelude::*;

/// What one villager sells and buys. The goods depend on the job and are rolled anew every other day, with a small chance
/// that something very precious lies on the counter. Each villager also has a purse: that is all they can pay you with.
#[derive(Default)]
#[repr(C)]
pub struct Shop {
    pub job: Fin<Job>,
    pub period: Fin<i32>,
    pub offers: Fin<List<Ref<Offer>>>,
    pub purse: Var<i32>,
    /// Cards this person would part with.
    pub deck: Fin<List<Perk>>,
}
impl rt::Obj for Shop {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 377, name: "hp.Shop", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.job, to);
        rt::cycles::see(&self.offers, to);
        rt::cycles::see(&self.deck, to);
    }
}
/// What all of `Shop` share.
#[derive(Default)]
pub struct ShopStatics {
    // ------------------------------------------------------------ what things are worth, in pesoGems
    pub WORTH: Fin<Arr<f64>>,
    pub RARE: Fin<Arr<f64>>,
    pub BOOK: Fin<Arr<f64>>,
    // ------------------------------------------------------------ cards
    pub CARD: Fin<Arr<f64>>,
    pub BLADES: Fin<Arr<items::Type>>,
    pub TOOLS: Fin<Arr<items::Type>>,
    pub GUNS: Fin<Arr<items::Type>>,
}
static SHOP_STATICS: rt::shared::Statics<ShopStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Shop {
    #[inline]
    pub fn st() -> &'static ShopStatics { SHOP_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ShopStatics) {
        Fin::init(&st.WORTH, Arr::<f64>::new(Items::COUNT));
        {
            Shop::st().WORTH.fill(1.);
            Shop::w(2., &arr![Items::HIDE, Blocks::WOOL, Blocks::WOOL_RED, Blocks::WOOL_BLUE, Blocks::WOOL_GOLD, Items::JELLY, Items::MEAT, Items::POWDER,
                Blocks::MARBLE, Blocks::GLASS, Blocks::ROOF_TEAL, Blocks::REED, Blocks::LILY]);
            Shop::w(3., &arr![Items::RAW_COPPER, Items::HIDE, Blocks::TORCH, Items::FRIED_EGG, Blocks::DOOR]);
            Shop::w(4., &arr![Items::FANG, Items::ROAST, Blocks::GLOWCAP, Items::HONEY, Items::GRILLED_FISH, Items::FISH, Items::BREAD, Props::PUMPKIN]);
            Shop::w(5., &arr![Items::COPPER_BAR, Items::RAW_IRON, Items::STEW, Blocks::LADDER, Blocks::MOONBLOOM]);
            Shop::w(7., &arr![Items::ANTLER, Items::PIE, Blocks::GLOWFRUIT, Blocks::LANTERN, Blocks::RUNESTONE]);
            Shop::w(9., &arr![Items::IRON_BAR, Blocks::CHEST, Blocks::FURNACE, Blocks::BENCH, Blocks::SHELF, Props::BARREL, Props::CRATE, Props::CHAIR,
                Props::TABLE, Props::SACKS, Props::HAY, Props::LOGPILE, Props::CANDLES, Props::FLOWERBOX, Props::SHRUB]);
            Shop::w(12., &arr![Items::TONIC, Items::RAW_GOLD, Blocks::BED, Props::TROUGH, Props::SCARECROW, Props::GOODS, Props::BREAD, Props::SIGN,
                Props::VASES]);
            Shop::w(18., &arr![Items::AMBER_GEM, Blocks::ANCIENTWOOD, Items::GOLD_BAR, Blocks::LAMP, Props::RUG, Props::BANNER, Props::HIVE, Props::GRINDSTONE,
                Props::CAULDRON, Props::FISHRACK, Props::DUMMY]);
            for t in Trinket::st().ALL.iter() { Shop::w(arr![60, 120, 260, 620, 1800][t.rarity.get().ordinal()] as f64, &arr![t.item.get()]); }
            for h in Home::st().ALL.look() { Shop::w(arr![14, 26, 60, 140, 400][h.step.ordinal()] as f64, &arr![h.id]); }
            Shop::w(3., &arr![Items::BUTTER, Items::APPLE]);
            Shop::w(10., &arr![Items::TEACUPS, Items::DROWSE]);
            Shop::w(16., &arr![Items::QUILTS, Items::MENDING]);
            Shop::w(90., &arr![Items::GRAVEBELL]);
            Shop::w(28., &arr![Items::LUMINITE_GEM, Blocks::CRYSTAL_CYAN, Blocks::CRYSTAL_PINK, Props::RACK, Props::WHEEL, Props::LECTERN, Props::LAMPPOST,
                Props::BRAZIER]);
            Shop::w(40., &arr![Items::RUBY_GEM, Items::SAPPHIRE_GEM, Items::RAW_EMBER, Items::RAW_FROST, Items::NIGHTSHARD, Blocks::M_COPPER, Props::ANVIL,
                Props::LOOM, Props::EASEL, Props::HARP, Props::MAPTABLE, Props::BOTTLES]);
            Shop::w(50., &arr![Items::RAW_MOON, Blocks::M_IRON, Items::GLIDER, Props::DOLLS, Props::BELL]);
            Shop::w(65., &arr![Items::EMBER_BAR, Items::FROST_BAR, Items::RAW_SKY, Items::BOAT, Props::TELESCOPE]);
            Shop::w(75., &arr![Items::MOON_BAR]);
            Shop::w(90., &arr![Items::SKY_BAR, Blocks::M_GOLD, Props::STATUE]);
            Shop::w(620., &arr![Items::SHADEHEART, Items::WINTERHEART, Items::CINDERHEART]);
            Shop::w(140., &arr![Items::DIAMOND_GEM, Items::CORE, Props::THRONE, Props::ALTAR]);
            Shop::w(190., &arr![Items::RAW_STAR]);
            Shop::w(280., &arr![Items::STAR_BAR]);
            Shop::w(800., &arr![Blocks::M_DIAMOND]);
            for m in Meat::st().ALL.iter() {
                Shop::w(1.5 + m.raw_hearts.get(), &arr![m.raw()]);
                Shop::w(1.5 + m.roast_hearts.get(), &arr![m.roast()]);
            }
            for b in Brew::st().ALL.iter() { Shop::w((if b == Brew::GRAVEMIST || b == Brew::FOX { 34 } else { 20 }) as f64, &arr![b.item()]); }
            Shop::w(0.5, &arr![Items::SHOT, Items::SHELLS, Items::STICK, Blocks::DIRT, Blocks::COBBLE, Blocks::STONE, Blocks::SAND, Blocks::TILTH,
                Blocks::PATH]);
        }
        Fin::init(&st.RARE, arr![1., 1.7, 3.2, 7., 17.]);
        Fin::init(&st.BOOK, arr![40., 90., 210., 600., 1700.]);
        Fin::init(&st.CARD, arr![45., 100., 240., 650., 1800.]);
        Fin::init(&st.BLADES, arr![items::Type::SWORD, items::Type::SWORD, items::Type::AXE, items::Type::MACE, items::Type::SPEAR, items::Type::DAGGERS,
            items::Type::RAPIER, items::Type::GREATSWORD, items::Type::GREATAXE, items::Type::SCYTHE, items::Type::HAMMER, items::Type::HALBERD,
            items::Type::FLAIL]);
        Fin::init(&st.TOOLS, arr![items::Type::PICK, items::Type::AXE, items::Type::SHOVEL, items::Type::HAMMER]);
        Fin::init(&st.GUNS, arr![items::Type::PISTOL, items::Type::RIFLE, items::Type::SCATTER]);
    }
    /// The same villager on the same day always has the same goods.
    pub fn new(j: Job, who: i64, day: i32, luck: f64) -> Ref<Shop> {
        let it = Ref::<Shop>::alloc(); it.construct(j, who, day, luck); it
    }
    pub fn construct(&self, j: Job, who: i64, day: i32, luck: f64) {
        Fin::init(&self.offers, List::new());
        Fin::init(&self.deck, List::new());
        Fin::init(&self.job, j);
        Fin::init(&self.period, Shop::period(day));
        let r: Random = Random::new(who * 0x5deece66d + self.period.get() as i64 * 7919 ^ 0x2545f4914f6cdd1d);
        r.next_int();
        self.purse.set((j.wealth.get() as f64 * (0.6 + r.next_double() * 0.9)) as i32);
        if j.trades() {
            self.stock(&r, luck);
            self.deal(&Random::new(who * 0x9e3779b97f4a7c15_u64 as i64 ^ self.period.get() as i64 * 104729), luck);
        }
    }
    pub fn period(day: i32) -> i32 { day / 2 }
    pub fn w(v: f64, ids: &Arr<i32>) {
        for i in ids.iter() { Shop::st().WORTH.set(i, v); }
    }
    pub fn value(s: &Ref<items::Stack>) -> f64 {
        if s.is_null() { return 0.; }
        if s.id.get() == Items::PESO { return 1.; }
        if !s.tool.peek().is_null() {
            let t: Ref<items::Tool> = s.tool.get();
            let b: f64 = 7. * (1.85_f64).powf(Items::st().HEADS[t.head.get()].tier as f64) + (3 * t.handle.get()) as f64
                + (if t.gem.get() > 0 { Shop::st().WORTH[Items::st().GEMS[t.gem.get()].item] * 0.8 } else { 0. });
            return b * Shop::st().RARE[t.rarity.get().ordinal()] * (if t.type_.get().gun() { 1.6 } else { 1. }) * (1. - 0.6 * t.used.get() as f64 / max(1,
                t.uses()) as f64);
        }
        if !s.wear.peek().is_null() {
            let w: Ref<Wear> = s.wear.get();
            let b: f64 = 5. + 260. * w.guard().armor * w.slot.get().share.get() + (if w.made.get() >= 9 { 40 } else { w.made.get() * 2 }) as f64;
            return b * Shop::st().RARE[w.rarity.get().ordinal()] * (1. - 0.6 * w.used.get() as f64 / max(1, w.uses()) as f64);
        }
        let p: Spell = Spell::of(s.id.get());
        if !p.is_null() { Shop::st().BOOK[p.rarity.get().ordinal()] } else { Shop::st().WORTH[s.id.get()] }
    }
    /// Price of an offer for a customer, k is how well they bargain (1 is the plain price).
    pub fn price(&self, o: &Ref<Offer>, k: f64) -> i32 { max(1, round(o.price.get() as f64 * k) as i32) }
    /// What a customer pays for one.
    pub fn price_2(s: &Ref<items::Stack>, k: f64) -> i32 { max(1, (Shop::value(s) * k).ceil() as i32) }
    pub fn worth(c: Perk) -> f64 { Shop::st().CARD[c.rarity.get().ordinal()] }
    /// What kinds of cards this trade is about.
    pub fn about(j: Job) -> Set<perk::Way> {
        match j {
            Job::SMITH => { Set::of_sorted([perk::Way::BLADES, perk::Way::WORK]) }
            Job::GUNSMITH => { Set::of_sorted([perk::Way::GUNS]) }
            Job::MINER | Job::CARPENTER | Job::MASON | Job::POTTER => { Set::of_sorted([perk::Way::WORK, perk::Way::BODY]) }
            Job::ENCHANTER => { Set::of_sorted([perk::Way::MAGIC, perk::Way::ART]) }
            Job::STARGAZER | Job::CANDLEMAKER => { Set::of_sorted([perk::Way::SPIRIT, perk::Way::SHADOW, perk::Way::MAGIC]) }
            Job::SCRIBE => { Set::of_sorted([perk::Way::SKILL, perk::Way::MAGIC]) }
            Job::HUNTER => { Set::of_sorted([perk::Way::GUNS, perk::Way::SHADOW, perk::Way::PET]) }
            Job::FARMER | Job::BEEKEEPER => { Set::of_sorted([perk::Way::PET, perk::Way::WORK]) }
            Job::FISHER => { Set::of_sorted([perk::Way::ROAM]) }
            Job::INNKEEPER | Job::BAKER | Job::HERBALIST | Job::MILLER => { Set::of_sorted([perk::Way::BODY, perk::Way::PEOPLE]) }
            Job::TAILOR => { Set::of_sorted([perk::Way::SHADOW, perk::Way::ROAM]) }
            Job::MERCHANT => { Set::copy_sorted(perk::Way::values().iter()) }
            _ => { Set::of_sorted([perk::Way::PEOPLE, perk::Way::SKILL]) }
        }
    }
    /// Is the card about what this person does for a living?
    pub fn likes(&self, c: Perk) -> bool { Shop::about(self.job.get()).contains(&c.way.get()) }
    pub fn deal(&self, r: &Random, luck: f64) {
        let n: i32 = if self.job.get() == Job::MERCHANT { 5 + r.next_int_below(2) } else if self.job.get() == Job::ENCHANTER || self.job.get() == Job::SCRIBE
            || self.job.get() == Job::STARGAZER || self.job.get() == Job::BARD { 2 + r.next_int_below(2) } else { 1 + r.next_int_below(2) };
        let own: Set<perk::Way> = Shop::about(self.job.get());
        {
            let mut t: i32 = 0;
            while t < 200 && self.deck.size() < n {
                let q: Rarity = Rarity::roll(r, luck + (if self.job.get() == Job::MERCHANT { 0.8 } else { 0. }));
                let any: bool = r.next_int_below(4) == 0;
                let l: List<Perk> = List::new();
                for c in Perk::st().ALL.iter() {
                    if c.rarity.get() == q && (any || own.contains(&c.way.get())) && !self.deck.contains(&c) { l.add(c); }
                }
                if !l.is_empty() { self.deck.add(l.get(r.next_int_below(l.size()))); }
                t += 1;
            }
        }
    }
    // ------------------------------------------------------------ goods
    pub fn add(&self, s: &Ref<items::Stack>, left: i32, k: f64) {
        for o in self.offers.look() {
            if o.s.id.get() == s.id.get() && o.s.name().equals(&s.name()) { return; }
        }
        self.offers.add(Offer::new(s, max(1, ((Shop::price_2(s, k) * max(1, if s.tool.peek().is_null()
            && s.wear.peek().is_null() { s.n.get() } else { 1 })) as f64 - 1e-9).ceil() as i32), left, false));
    }
    // Adds some of the listed goods: id and bundle size in pairs.
    /// Furniture from Hearthvale, or from the old places.
    pub fn homely(&self, r: &Random, many: i32, vale: bool) {
        let l: List<i32> = List::new();
        for h in Home::st().ALL.look() {
            if h.vale == vale { l.add(h.id); }
        }
        l.shuffle(r);
        for i in 0..many { self.add(&items::Stack::new_2(l.get(i), 1), 1, 1.2 + r.next_double() * 0.3); }
    }
    pub fn some(&self, r: &Random, many: i32, id_n: &Arr<i32>) {
        let l: List<Arr<i32>> = List::new();
        for i in (0..id_n.len()).step_by(2) { l.add(arr![id_n[i], id_n[i + 1]]); }
        l.shuffle(r);
        {
            let mut i: i32 = 0;
            while i < min(many, l.size()) {
                let q: Arr<i32> = l.get(i);
                self.add(&items::Stack::new_2(q[0], q[1]), 1 + r.next_int_below(if q[1] > 1 { 5 } else { 3 }), 1.15 + r.next_double() * 0.35);
                i += 1;
            }
        }
    }
    pub fn arms(&self, r: &Random, n: i32, luck: f64, level: f64, kinds: &Arr<items::Type>) {
        for i in 0..n {
            self.add(&items::Stack::new(&Loot::weapon_4(r, kinds[r.next_int_below(kinds.len())], Rarity::roll(r, luck), level)), 1, 1.2
                + r.next_double() * 0.3);
        }
    }
    pub fn clothes(&self, r: &Random, n: i32, luck: f64, level: f64, soft: bool) {
        for i in 0..n {
            let mut w: Ref<Wear> = Ref::NULL;
            {
                let mut t: i32 = 0;
                while t < 12 && (w.is_null() || soft == (w.line() == wear::Line::PLATE)) {
                    w = Loot::wear(r, Rarity::roll(r, luck), level);
                    t += 1;
                }
            }
            self.add(&items::Stack::new_1(&w), 1, 1.2 + r.next_double() * 0.3);
        }
    }
    pub fn books(&self, r: &Random, n: i32, luck: f64) {
        for i in 0..n {
            let s: Ref<items::Stack> = items::Stack::new_2(Loot::spell(r, Rarity::roll(r, luck)).book(), 1);
            self.add(&s, 1, 1.1 + r.next_double() * 0.3);
        }
    }
    pub fn stock(&self, r: &Random, luck: f64) {
        let l: f64 = 1. + luck;
        match self.job.get() {
            Job::SMITH => {
                self.arms(r, 2 + r.next_int_below(2), l, 1.6, &Shop::st().BLADES);
                self.arms(r, 1, l, 1.6, &Shop::st().TOOLS);
                self.clothes(r, 1 + r.next_int_below(2), l, 1.8, false);
                self.some(r, 2, &arr![Items::COPPER_BAR, 4, Items::IRON_BAR, 4, Items::GOLD_BAR, 2, Items::COALS, 12, Props::ANVIL, 1, Props::GRINDSTONE, 1,
                    Props::RACK, 1, Blocks::LANTERN, 2]);
            }
            Job::FARMER => {
                self.some(r, 6, &arr![Items::APPLE, 6, Items::BUTTER, 3, Props::WHEAT, 6, Props::CABBAGE, 3, Props::PUMPKIN, 2, Props::CARROT, 5,
                    Props::GRAPES, 5, Items::EGG, 4, Blocks::WOOL, 6, Props::HAY, 2, Props::SCARECROW, 1, Items::BERRIES, 8, Props::TROUGH, 1, Blocks::SAPLING,
                    2]);
            }
            Job::ENCHANTER => {
                self.homely(r, 2, false);
                self.books(r, 3 + r.next_int_below(2), l * 0.8);
                self.arms(r, 1 + r.next_int_below(2), l + 2.2, 2.2, &arr![items::Type::STAFF, items::Type::STAFF, items::Type::SWORD, items::Type::DAGGERS,
                    items::Type::SPEAR]);
                self.some(r, 2, &arr![Items::LUMINITE_GEM, 2, Blocks::LAMP, 1, Blocks::RUNESTONE, 6, Blocks::CRYSTAL_CYAN, 1, Blocks::CRYSTAL_PINK, 1,
                    Props::ALTAR, 1, Blocks::MOONBLOOM, 3, Items::SAPPHIRE_GEM, 1]);
                if r.next_int_below(7) == 0 { self.some(r, 1, &arr![Items::SHADEHEART, 1, Items::WINTERHEART, 1, Items::CINDERHEART, 1]); }
            }
            Job::SCRIBE => {
                self.books(r, 1 + r.next_int_below(2), l * 0.5);
                self.some(r, 3, &arr![Blocks::SHELF, 2, Props::LECTERN, 1, Props::MAPTABLE, 1, Props::CANDLES, 2, Items::FEATHER, 6, Blocks::LANTERN, 1]);
            }
            Job::INNKEEPER => {
                self.some(r, 6, &arr![Items::STEW, 2, Items::PIE, 1, Items::ROAST, 3, Items::BREAD, 3, Items::HONEY, 2, Items::GRILLED_FISH, 2, Items::TONIC,
                    1, Blocks::BED, 1, Props::BARREL, 1, Props::GRAPES, 6, Props::CHAIR, 2]);
            }
            Job::MERCHANT => {
                for i in 0..5 {
                    self.add(&Loot::prize(r, Rarity::at(1 + (if r.next_int_below(3) == 0 { 1 } else { 0 })), 2.), 1, 1.4);
                }
                self.some(r, 7, &arr![Items::GLIDER, 1, Items::BOAT, 1, Items::SKY_BAR, 1, Items::EMBER_BAR, 1, Items::FROST_BAR, 1, Items::MOON_BAR, 1,
                    Items::DIAMOND_GEM, 1, Blocks::ANCIENTWOOD, 2, Blocks::GLOWFRUIT, 4, Blocks::MOONBLOOM, 3, Items::NIGHTSHARD, 1, Props::RUG, 1,
                    Props::TELESCOPE, 1, Props::HARP, 1]);
            }
            Job::BAKER => {
                self.some(r, 5, &arr![Items::BREAD, 3, Items::PIE, 1, Items::PIE, 2, Items::FRIED_EGG, 3, Items::HONEY, 1, Items::BREAD, 6, Props::BREAD, 1,
                    Props::SACKS, 1]);
            }
            Job::MILLER => {
                self.some(r, 5, &arr![Props::WHEAT, 8, Props::SACKS, 1, Blocks::THATCH, 12, Blocks::WOOL, 8, Items::GLIDER, 1, Props::HAY, 2, Items::BREAD, 2,
                    Blocks::REED, 8]);
            }
            Job::TAILOR => {
                self.clothes(r, 3 + r.next_int_below(2), l + 0.6, 1.6, true);
                self.some(r, 3, &arr![Blocks::WOOL, 6, Blocks::WOOL_RED, 4, Blocks::WOOL_BLUE, 4, Blocks::WOOL_GOLD, 4, Props::RUG, 1, Props::BANNER, 1,
                    Props::DUMMY, 1, Props::LOOM, 1]);
            }
            Job::CARPENTER => {
                self.arms(r, 1, l, 1.4, &arr![items::Type::AXE]);
                self.homely(r, 4, true);
                self.some(r, 6, &arr![Blocks::P_OAK, 24, Blocks::P_BIRCH, 24, Blocks::P_CHERRY, 16, Blocks::TIMBER, 16, Props::TABLE, 1, Props::CHAIR, 2,
                    Blocks::CHEST, 1, Blocks::BED, 1, Blocks::DOOR, 2, Blocks::LADDER, 6, Props::BARREL, 1, Props::CRATE, 2, Blocks::SHELF, 1, Items::BOAT, 1]);
            }
            Job::MASON => {
                self.arms(r, 1, l, 1.4, &arr![items::Type::PICK, items::Type::HAMMER]);
                self.some(r, 6, &arr![Blocks::BR_STONE, 24, Blocks::BR_CLAY, 24, Blocks::BR_SLATE, 24, Blocks::BR_SAND, 24, Blocks::MARBLE, 16,
                    Blocks::ROOF_RED, 24, Blocks::ROOF_BLUE, 24, Blocks::ROOF_TEAL, 24, Blocks::GLASS, 12, Blocks::PLASTER, 24, Props::STATUE, 1,
                    Props::THRONE, 1]);
            }
            Job::HERBALIST => {
                for i in 0..2 {
                    self.add(&items::Stack::new_2(Brew::st().ALL[r.next_int_below(Brew::st().ALL.len())].item(), 1), 1 + r.next_int_below(3), 1.2
                        + r.next_double() * 0.3);
                }
                self.some(r, 6, &arr![Items::TONIC, 1, Items::TONIC, 3, Items::SHROOM, 6, Blocks::GLOWCAP, 3, Blocks::MOONBLOOM, 2, Items::JELLY, 4,
                    Items::BERRIES, 8, Blocks::FERN, 6, Blocks::HEATHER, 6, Props::CAULDRON, 1, Props::BOTTLES, 1, Blocks::GLOWFRUIT, 2]);
            }
            Job::HUNTER => {
                self.arms(r, 2, l, 1.3, &arr![items::Type::SPEAR, items::Type::DAGGERS, items::Type::RIFLE]);
                self.clothes(r, 1, l, 0.8, true);
                self.some(r, 3, &arr![Items::HIDE, 5, Items::FANG, 3, Items::ANTLER, 2, Items::ROAST, 3, Items::SHELLS, 10, Items::FEATHER, 6]);
            }
            Job::GUNSMITH => {
                self.arms(r, 2 + r.next_int_below(2), l, 1.8, &Shop::st().GUNS);
                self.some(r, 4, &arr![Items::SHOT, 24, Items::SHOT, 48, Items::SHELLS, 12, Items::POWDER, 8, Items::IRON_BAR, 3, Props::RACK, 1]);
            }
            Job::JEWELLER => {
                self.some(r, 6, &arr![Items::AMBER_GEM, 1, Items::RUBY_GEM, 1, Items::SAPPHIRE_GEM, 1, Items::LUMINITE_GEM, 1, Items::DIAMOND_GEM, 1,
                    Items::GOLD_BAR, 2, Items::MOON_BAR, 1, Items::SKY_BAR, 1, Blocks::CRYSTAL_PINK, 1, Blocks::CRYSTAL_CYAN, 1]);
            }
            Job::FISHER => {
                self.some(r, 5, &arr![Items::FISH, 3, Items::GRILLED_FISH, 3, Items::FISH, 6, Blocks::REED, 8, Blocks::LILY, 3, Items::BOAT, 1,
                    Props::FISHRACK, 1, Props::BARREL, 1]);
            }
            Job::MINER => {
                self.arms(r, 2, l, 1.8, &arr![items::Type::PICK, items::Type::PICK, items::Type::HAMMER, items::Type::SHOVEL]);
                self.some(r, 5, &arr![Items::RAW_COPPER, 6, Items::RAW_IRON, 6, Items::RAW_GOLD, 3, Items::COALS, 16, Blocks::TORCH, 12, Blocks::LANTERN, 2,
                    Items::RAW_EMBER, 1, Items::RAW_FROST, 1, Items::NIGHTSHARD, 1, Items::AMBER_GEM, 1]);
            }
            Job::FLORIST => {
                self.some(r, 7, &arr![Blocks::FL_RED, 6, Blocks::FL_YELLOW, 6, Blocks::FL_BLUE, 6, Blocks::FL_WHITE, 6, Props::FLOWERBOX, 2, Props::SHRUB, 1,
                    Blocks::SAPLING, 3, Blocks::MOONBLOOM, 1, Blocks::HEATHER, 6, Blocks::LILY, 3]);
            }
            Job::PAINTER => {
                self.some(r, 5, &arr![Props::EASEL, 1, Props::EASEL, 2, Props::BANNER, 2, Props::RUG, 1, Blocks::ROOF_TEAL, 16, Blocks::PLASTER, 24,
                    Blocks::WOOL_BLUE, 6, Blocks::WOOL_GOLD, 6]);
            }
            Job::POTTER => {
                self.some(r, 5, &arr![Props::VASES, 1, Props::VASES, 3, Blocks::BR_CLAY, 24, Props::SHRUB, 1, Props::WHEEL, 1, Blocks::CLAY, 12,
                    Blocks::ROOF_RED, 16, Props::FLOWERBOX, 1]);
            }
            Job::BARD => {
                self.books(r, 1, l);
                self.some(r, 3, &arr![Props::HARP, 1, Props::BANNER, 1, Props::CANDLES, 2, Items::FEATHER, 6, Items::PIE, 1, Items::TONIC, 1]);
            }
            Job::BEEKEEPER => {
                self.some(r, 5, &arr![Items::HONEY, 3, Items::HONEY, 6, Props::HIVE, 1, Props::CANDLES, 2, Blocks::FL_YELLOW, 6, Items::BREAD, 2]);
            }
            Job::STARGAZER => {
                self.homely(r, 1, false);
                self.books(r, 1 + r.next_int_below(2), l + 0.4);
                self.some(r, 4, &arr![Props::TELESCOPE, 1, Items::RAW_STAR, 1, Props::MAPTABLE, 1, Blocks::LAMP, 1, Items::LUMINITE_GEM, 1, Items::MOON_BAR, 1,
                    Props::LECTERN, 1]);
            }
            Job::CANDLEMAKER => {
                self.some(r, 5, &arr![Props::CANDLES, 2, Props::CANDLES, 4, Blocks::LANTERN, 2, Blocks::TORCH, 12, Items::HONEY, 1, Blocks::LAMP, 1,
                    Props::LAMPPOST, 1, Props::BRAZIER, 1]);
            }
            Job::DOLLMAKER => {
                self.some(r, 4, &arr![Props::DOLLS, 1, Props::VASES, 1, Blocks::CLAY, 12, Blocks::WOOL_RED, 4, Props::RUG, 1, Props::EASEL, 1, Props::CHAIR,
                    1]);
            }
            Job::HEWER => {
                self.arms(r, 1, l, 1.8, &arr![items::Type::HAMMER, items::Type::PICK, items::Type::MACE]);
                self.some(r, 5, &arr![Blocks::BR_SLATE, 32, Blocks::MARBLE, 24, Blocks::SLATE, 32, Blocks::M_COPPER, 2, Blocks::LAMP, 2, Blocks::LUMINITE, 2,
                    Items::RUBY_GEM, 1, Props::STATUE, 1]);
            }
            Job::TENDER => {
                self.some(r, 6, &arr![Blocks::GLOWCAP, 6, Items::SHROOM, 8, Blocks::MOONBLOOM, 3, Blocks::GLOWFRUIT, 3, Items::TONIC, 2, Blocks::FERN, 8,
                    Props::SHRUB, 1, Blocks::CRYSTAL_CYAN, 1, Items::JELLY, 4]);
            }
            Job::KEEPER => {
                self.some(r, 6, &arr![Items::FISH, 4, Items::GRILLED_FISH, 3, Items::TONIC, 2, Items::SAPPHIRE_GEM, 1, Blocks::REED, 8, Blocks::LILY, 4,
                    Props::CAULDRON, 1, Blocks::CRYSTAL_CYAN, 1, Items::AMBER_GEM, 1]);
            }
            Job::KILNER => {
                self.some(r, 5, &arr![Props::VASES, 2, Blocks::BR_CLAY, 32, Blocks::CLAY, 16, Blocks::LANTERN, 2, Items::EMBER_BAR, 1, Items::COALS, 16,
                    Props::BRAZIER, 1, Props::CANDLES, 3]);
            }
            Job::ECHO => {
                self.books(r, 1 + r.next_int_below(2), l + 0.6);
                self.some(r, 4, &arr![Blocks::RUNESTONE, 6, Items::LUMINITE_GEM, 1, Items::MOON_BAR, 1, Items::AMBER_GEM, 2, Items::NIGHTSHARD, 1,
                    Props::LECTERN, 1]);
            }
            _ => {}
        }
        // now and then something extraordinary: most likely with travelling merchants, but any counter may hold it
        let x: f64 = r.next_double();
        let k: f64 = (if self.job.get() == Job::MERCHANT { 5. } else if self.job.get() == Job::ENCHANTER || self.job.get() == Job::JEWELLER
            || self.job.get() == Job::SMITH { 1.6 } else { 1. }) * (1. + luck * 0.25);
        let q: Rarity = if x < 0.008 * k { Rarity::LEGENDARY } else if x < 0.045 * k { Rarity::VERY_RARE } else if x < 0.11 * k { Rarity::RARE } else { Rarity::NULL };
        if !q.is_null() {
            let mut s: Ref<items::Stack> = Loot::prize(r, q, (1 + q.ordinal()) as f64);
            if r.next_int_below(6) == 0 {
                s = items::Stack::new_2(if q == Rarity::LEGENDARY { Items::STAR_BAR } else if q == Rarity::VERY_RARE { Items::DIAMOND_GEM } else { Items::LUMINITE_GEM }, if q == Rarity::RARE { 3 } else { 2 });
            }
            self.offers.insert(0, Offer::new(&s, max(1, Shop::price_2(&s, 1.1 + r.next_double() * 0.5) * (if s.tool.peek().is_null()
                && s.wear.peek().is_null() { s.n.get() } else { 1 })), 1, true));
        }
    }
    // ------------------------------------------------------------ what they buy
    /// Share of its value this person pays for something, 0 when they have no use for it.
    pub fn wants(&self, s: &Ref<items::Stack>) -> f64 {
        if s.is_null() || s.id.get() == Items::PESO || !self.job.get().trades() { return 0.; }
        let id: i32 = s.id.get();
        let food: bool = id < Items::COUNT && !Items::st().FOOD[id].is_null();
        let good: f64 = 0.55;
        let any: f64 = 0.30;
        let liked: bool = match self.job.get() {
            Job::SMITH => {
                !s.tool.peek().is_null() || !s.wear.peek().is_null() && s.wear.peek().line() == wear::Line::PLATE || id >= Items::RAW_COPPER
                    && id <= Items::GOLD_BAR || id >= Items::RAW_EMBER && id <= Items::STAR_BAR || id == Items::COALS
            }
            Job::GUNSMITH => {
                !s.tool.peek().is_null() && s.tool.peek().type_.get().gun() || id == Items::POWDER || id == Items::CORE || id == Items::IRON_BAR
            }
            Job::MINER => {
                !s.tool.peek().is_null() && s.tool.peek().type_.get().digs() || id >= Items::RAW_COPPER && id <= Items::RAW_GOLD || id >= Items::RAW_EMBER
                    && id <= Items::RAW_STAR || Meat::roasted(id) || id == Items::BREAD || id == Items::PIE
            }
            Job::ENCHANTER | Job::STARGAZER => {
                !Spell::of(id).is_null() || id == Items::CORE || id >= Items::LUMINITE_GEM && id <= Items::AMBER_GEM || id == Blocks::MOONBLOOM
                    || id == Blocks::CRYSTAL_CYAN || id == Blocks::CRYSTAL_PINK || !s.tool.peek().is_null() && s.tool.peek().rarity.get().ordinal() >= 2
                    || id == Items::RAW_STAR || id == Items::STAR_BAR
            }
            Job::SCRIBE => { !Spell::of(id).is_null() || id == Items::FEATHER || id == Items::HIDE || id == Blocks::REED }
            Job::JEWELLER => {
                id >= Items::RUBY_GEM && id <= Items::AMBER_GEM || id == Items::GOLD_BAR || id >= Items::MOON_BAR && id <= Items::STAR_BAR
                    || id == Items::NIGHTSHARD
            }
            Job::HEWER => {
                !s.tool.peek().is_null() && s.tool.peek().type_.get().digs() || id >= Items::RUBY_GEM && id <= Items::AMBER_GEM || id == Items::GOLD_BAR
            }
            Job::TENDER => {
                id == Items::SHROOM || id == Blocks::GLOWCAP || id == Blocks::MOONBLOOM || id == Blocks::FERN || id == Blocks::HEATHER || id >= Blocks::FL_RED
                    && id <= Blocks::FL_WHITE
            }
            Job::KEEPER => { id == Items::FISH || id == Blocks::REED || id == Blocks::LILY || id == Items::SAPPHIRE_GEM }
            Job::KILNER => { id == Blocks::CLAY || id == Items::COALS || id == Items::RAW_EMBER || id == Items::EMBER_BAR }
            Job::ECHO => {
                !Spell::of(id).is_null() || id == Items::FEATHER || id == Items::NIGHTSHARD || id == Blocks::MOONBLOOM
            }
            Job::TAILOR => {
                !s.wear.peek().is_null() || id == Items::HIDE || id >= Blocks::WOOL && id <= Blocks::WOOL_GOLD || id == Items::FEATHER || id == Items::FIBER
            }
            Job::HUNTER => {
                id == Items::HIDE || id == Items::FANG || id == Items::ANTLER || Meat::set_raw(id) || id == Items::BONES || id == Items::FEATHER
            }
            Job::HERBALIST => {
                id == Items::SHROOM || id == Blocks::GLOWCAP || id == Items::JELLY || id == Items::BERRIES || id == Blocks::MOONBLOOM || id == Blocks::FERN
                    || id == Blocks::HEATHER || id == Items::HONEY || id == Blocks::GLOWFRUIT || !Brew::of(id).is_null()
            }
            Job::INNKEEPER | Job::BAKER => { food || id == Props::WHEAT || id == Props::PUMPKIN || id == Items::HONEY || id == Props::GRAPES }
            Job::FARMER | Job::MILLER => {
                id == Props::WHEAT || id == Items::BONES || id == Blocks::SAPLING || id == Items::FIBER || id == Items::EGG || id == Blocks::WOOL
                    || id == Items::HIDE
            }
            Job::FISHER => { id == Items::FISH || id == Items::BREAD || id == Blocks::REED || id == Items::FIBER }
            Job::CARPENTER => { id >= Blocks::P_OAK && id <= Blocks::LOG_CHERRY || id == Blocks::ANCIENTWOOD || id == Items::STICK }
            Job::MASON => {
                id == Blocks::COBBLE || id == Blocks::STONE || id == Blocks::SLATE || id == Blocks::CLAY || id == Blocks::MARBLE || id == Blocks::SAND
                    || id == Blocks::SKYSTONE
            }
            Job::FLORIST | Job::BEEKEEPER => { Blocks::st().KIND[min(id, 255)] as i32 == Blocks::K_PLANT as i32 && id < 256 }
            Job::POTTER | Job::DOLLMAKER => {
                id == Blocks::CLAY || id == Blocks::FL_RED || id == Blocks::FL_BLUE || id == Blocks::WOOL || id == Items::GOLD_BAR
            }
            Job::PAINTER => { id >= Blocks::FL_RED && id <= Blocks::FL_WHITE || id == Items::SAPPHIRE_GEM || id == Items::BERRIES }
            Job::CANDLEMAKER => { id == Items::HONEY || id == Items::FIBER || id == Items::LUMINITE_GEM }
            Job::BARD => { !Spell::of(id).is_null() || food }
            Job::MERCHANT => { true }
            _ => { false }
        };
        if liked { if self.job.get() == Job::MERCHANT { 0.45 } else { good } } else if !s.tool.peek().is_null() || !s.wear.peek().is_null()
            || !Spell::of(id).is_null() || Shop::st().WORTH[min(id, Items::COUNT - 1)] >= 3. { any } else { 0. }
    }
    /// pesoGems paid for one piece of this stack, 0 when it is not wanted.
    pub fn pays(&self, s: &Ref<items::Stack>, favour: f64) -> f64 { Shop::value(s) * self.wants(s) * favour }
    // ------------------------------------------------------------ only what changed is saved
    /// Day count, purse, what is left of every offer, and the cards.
    pub fn state(&self) -> Arr<i32> {
        let m: i32 = self.offers.size() + 2;
        let q: Arr<i32> = Arr::<i32>::new(m + self.deck.size() + 1);
        q.set(0, self.period.get());
        q.set(1, self.purse.get());
        {
            let mut k: i32 = 0;
            while k < self.offers.size() {
                q.set(k + 2, self.offers.at(k).left.get());
                k += 1;
            }
        }
        q.set(m, self.deck.size());
        {
            let mut k: i32 = 0;
            while k < self.deck.size() {
                q.set(m + 1 + k, self.deck.get(k).ordinal());
                k += 1;
            }
        }
        q
    }
    pub fn restore(&self, r: &Arr<i32>) {
        let m: i32 = self.offers.size() + 2;
        if r.is_null() || r[0] != self.period.get() || r.len() != m && (r.len() < m + 1 || r.len() != m + 1 + r[m]) { return; }
        if r.len() > m {
            self.deck.clear();
            {
                let mut k: i32 = 0;
                while k < r[m] {
                    if r[m + 1 + k] < Perk::st().ALL.len() { self.deck.add(Perk::st().ALL[r[m + 1 + k]]); }
                    k += 1;
                }
            }
        }
        self.purse.set(r[1]);
        {
            let mut k: i32 = 0;
            while k < self.offers.size() {
                self.offers.at(k).left.set(r[k + 2]);
                k += 1;
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Offer {
    pub s: Fin<Ref<items::Stack>>,
    pub price: Fin<i32>,
    pub left: Var<i32>,
    /// The rare find of the day.
    pub treasure: Fin<bool>,
}
impl rt::Obj for Offer {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 378, name: "hp.Shop$Offer", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.s, to); }
}
#[allow(dead_code)]
impl Offer {
    pub fn new(s: &Ref<items::Stack>, p: i32, l: i32, t: bool) -> Ref<Offer> {
        let it = Ref::<Offer>::alloc(); it.construct(s, p, l, t); it
    }
    pub fn construct(&self, s: &Ref<items::Stack>, p: i32, l: i32, t: bool) {
        Fin::init(&self.s, s.clone());
        Fin::init(&self.price, p);
        self.left.set(l);
        Fin::init(&self.treasure, t);
    }
}

