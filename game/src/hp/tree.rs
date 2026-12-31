#[allow(unused_imports)]
use crate::prelude::*;

/// The upgrade tree: what a weapon, tool or piece of armor can be made into next, and which materials that takes. Wood becomes stone, iron, gold and
/// diamond; dark magic, ice and fire are where every branch ends. Side branches run through the rarer metals and what great monsters leave behind.
/// A piece keeps its handle, its gem, its quality, its powers and its name, and it comes back from the anvil as good as new.
pub struct Tree;
/// What all of `Tree` share.
#[derive(Default)]
pub struct TreeStatics {
    /// What follows on each weapon head.
    pub NEXT: Fin<Arr<Arr<i32>>>,
    /// What follows on each kind of armor.
    pub MORE: Fin<Arr<Arr<i32>>>,
    /// Place of every material in the drawing: column (how far along) and row.
    pub AT: Fin<Arr<Arr<f64>>>,
    pub PLATE: Fin<Arr<Arr<f64>>>,
    pub CLOTH: Fin<Arr<Arr<f64>>>,
}
static TREE_STATICS: rt::shared::Statics<TreeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Tree {
    /// The three last materials: weapon heads and armor.
    pub const SHADE: i32 = 17;
    pub const WINTER: i32 = 18;
    pub const CINDER: i32 = 19;
    pub const G_WOOD: i32 = 23;
    pub const G_STONE: i32 = 24;
    pub const G_SHADE: i32 = 25;
    pub const G_WINTER: i32 = 26;
    pub const G_CINDER: i32 = 27;
    #[inline]
    pub fn st() -> &'static TreeStatics { TREE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TreeStatics) {
        Fin::init(&st.NEXT, arr![arr![1, 6, 7], arr![2, 3], arr![3], arr![4, 9, 10, 12], arr![5, 11], arr![Tree::SHADE, Tree::WINTER, Tree::CINDER, 13],
            arr![14, 15], arr![11], arr![Tree::SHADE], arr![Tree::CINDER], arr![Tree::WINTER], arr![8, 13], arr![13], arr![Tree::SHADE, Tree::WINTER,
            Tree::CINDER], arr![16], arr![16], arr![Tree::SHADE, Tree::WINTER, Tree::CINDER], Arr::<i32>::new(0), Arr::<i32>::new(0), Arr::<i32>::new(0)]);
        Fin::init(&st.MORE, arr![arr![1, 2], arr![18], arr![3, 17], arr![19], arr![5], arr![6, 9, 10, 12], arr![13, 11], arr![11], arr![Tree::G_SHADE],
            arr![Tree::G_CINDER], arr![Tree::G_WINTER], arr![8, 14], arr![14], arr![Tree::G_SHADE, Tree::G_WINTER, Tree::G_CINDER, 14], arr![Tree::G_SHADE,
            Tree::G_WINTER, Tree::G_CINDER], arr![16], arr![20, Tree::G_WINTER, Tree::G_CINDER], arr![19, 21], arr![15], arr![21], arr![Tree::G_SHADE],
            arr![Tree::G_SHADE, Tree::G_WINTER, Tree::G_CINDER], arr![14], arr![Tree::G_STONE, 7], arr![4, 5, 22], Arr::<i32>::new(0), Arr::<i32>::new(0),
            Arr::<i32>::new(0)]);
        Fin::init(&st.AT, arr![arr![0., 2.5], arr![1., 2.5], arr![2., 1.5], arr![3., 2.5], arr![4., 2.5], arr![5., 2.5], arr![1., 5.], arr![1., 0.], arr![5.,
            0.], arr![4., 5.], arr![4., 4.], arr![4., 0.], arr![4., 1.2], arr![5., 1.2], arr![2., 4.], arr![2., 5.], arr![5., 4.4], arr![6., 0.6], arr![6.,
            2.5], arr![6., 4.4]]);
        Fin::init(&st.PLATE, arr![Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, arr![2., 1.3], arr![3., 2.5], arr![4., 2.5], arr![1., 0.], arr![5., 0.], arr![4.,
            5.], arr![4., 4.], arr![4., 0.], arr![4., 1.2], arr![5., 2.5], arr![5., 1.2], Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL,
            Arr::NULL, arr![2., 5.], arr![0., 2.5], arr![1., 2.5], arr![6., 0.6], arr![6., 2.5], arr![6., 4.4]]);
        Fin::init(&st.CLOTH, arr![arr![0., 2.5], arr![1., 1.], arr![1., 4.], arr![2., 3.4], Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL,
            Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, Arr::NULL, arr![3., 1.], arr![4., 1.], arr![2., 4.8], arr![2., 1.], arr![3., 3.4], arr![5., 0.6],
            arr![5., 4.4], Arr::NULL, Arr::NULL, Arr::NULL, arr![6., 0.6], arr![6., 2.5], arr![6., 4.4]]);
    }
    /// Drawing of the armor branch a material belongs to.
    pub fn at(made: i32) -> Arr<Arr<f64>> {
        if !Tree::st().PLATE[made].is_null() { Tree::st().PLATE.clone() } else { Tree::st().CLOTH.clone() }
    }
    pub fn next(t: &Ref<items::Tool>) -> Arr<i32> { Tree::st().NEXT[t.head.get()].clone() }
    pub fn next_1(w: &Ref<Wear>) -> Arr<i32> {
        if w.slot.get() == wear::Slot::SHIELD {
            let n: Arr<i32> = Tree::st().MORE[w.made.get()].clone();
            return List::of_arr(&n).filter(|&i: &i32| Materials::st().GUARDS[i].clone().mat != Sculpt::CLOTH).to_arr();
        }
        Tree::st().MORE[w.made.get()].clone()
    }
    pub fn next_head(i: i32) -> Arr<i32> { Tree::st().NEXT[i].clone() }
    pub fn next_guard(i: i32) -> Arr<i32> { Tree::st().MORE[i].clone() }
    /// Is this one of the last three?
    pub fn last(head: i32) -> bool { head >= Tree::SHADE }
    pub fn last_guard(made: i32) -> bool { made >= Tree::G_SHADE }
    /// What else a material asks for besides itself, whatever is being made.
    pub fn besides(item: i32) -> Arr<i32> {
        match item {
            Blocks::COBBLE => { arr![Items::FIBER, 2] }
            Items::COPPER_BAR => { arr![Items::COALS, 1, Items::HIDE, 1] }
            Items::IRON_BAR => { arr![Items::COALS, 2, Items::HIDE, 1] }
            Items::GOLD_BAR => { arr![Items::COALS, 3, Items::RUBY_GEM, 1] }
            Items::DIAMOND_GEM => { arr![Items::GOLD_BAR, 2, Items::LUMINITE_GEM, 1] }
            Items::FANG => { arr![Items::BONES, 2, Items::FIBER, 2] }
            Blocks::ANCIENTWOOD => { arr![Items::HONEY, 1, Blocks::MOONBLOOM, 1] }
            Items::NIGHTSHARD => { arr![Items::IRON_BAR, 2, Items::SILK, 1] }
            Items::EMBER_BAR => { arr![Items::COALS, 4, Items::RUBY_GEM, 1] }
            Items::FROST_BAR => { arr![Items::COALS, 4, Items::SAPPHIRE_GEM, 1] }
            Items::MOON_BAR => { arr![Blocks::MOONBLOOM, 2, Items::LUMINITE_GEM, 1] }
            Items::SKY_BAR => { arr![Items::FEATHER, 4, Items::LUMINITE_GEM, 1] }
            Items::STAR_BAR => { arr![Items::DIAMOND_GEM, 1, Items::LUMINITE_GEM, 2] }
            Items::OGREBONE => { arr![Items::HIDE, 2, Items::SINEW, 1] }
            Items::VENOMFANG => { arr![Items::SILK, 1, Items::HIDE, 1] }
            Items::DRAGONTOOTH | Items::DRAGONSCALE => { arr![Items::GOLD_BAR, 2, Items::SINEW, 1] }
            Items::SHADEHEART => { arr![Items::NIGHTSHARD, 4, Items::WRAITHCLOTH, 2, Items::STAR_BAR, 1] }
            Items::WINTERHEART => { arr![Items::FROST_BAR, 4, Items::SAPPHIRE_GEM, 2, Items::STAR_BAR, 1] }
            Items::CINDERHEART => { arr![Items::EMBER_BAR, 4, Items::RUBY_GEM, 2, Items::STAR_BAR, 1] }
            Blocks::WOOL => { arr![Items::FIBER, 3] }
            Items::HIDE => { arr![Items::FIBER, 3] }
            Items::BONES => { arr![Items::SINEW, 1] }
            Items::SILK => { arr![Blocks::WOOL, 2] }
            Blocks::MOONBLOOM => { arr![Items::SILK, 2, Items::SAPPHIRE_GEM, 1] }
            Items::LUMINITE_GEM => { arr![Items::SILK, 3, Items::GOLD_BAR, 1] }
            Items::CHITIN => { arr![Items::SINEW, 1, Items::HIDE, 1] }
            Items::WRAITHCLOTH => { arr![Items::SILK, 2, Items::MOON_BAR, 1] }
            Items::LIVINGSTONE => { arr![Items::IRON_BAR, 2, Items::SINEW, 1] }
            _ => { arr![Items::FIBER, 2] }
        }
    }
    pub fn list(item: i32, n: i32, more: &Arr<i32>, own: &Arr<i32>) -> Arr<Arr<i32>> {
        let l: List<Arr<i32>> = List::new();
        l.add(arr![if item == Blocks::COBBLE { Items::ANYSTONE } else if item == Blocks::P_OAK { Items::ANYPLANK } else { item }, n]);
        for q in arr![more.clone(), own.clone()].iter() {
            for i in (0..q.len()).step_by(2) {
                let mut in_: bool = false;
                for o in l.iter() {
                    if o[0] == q[i] {
                        o.add(1, q[i + 1]);
                        in_ = true;
                    }
                }
                if !in_ { l.add(arr![q[i], q[i + 1]]); }
            }
        }
        l.to_arr()
    }
    /// Price of the step: the core stays, so it takes less than forging anew. What the thing is for adds its own part.
    pub fn price(t: &Ref<items::Tool>, to: i32) -> Arr<Arr<i32>> {
        let item: i32 = Items::st().HEADS[to].clone().item;
        let two: bool = t.type_.get().kind.get().two.get();
        let n: i32 = if Tree::last(to) { if two { 2 } else { 1 } } else { max(1, t.type_.get().heads.get() - 1) };
        if t.type_.get().gun() { Tree::list(item, n, &Tree::besides(item), &arr![Items::POWDER,
            3]) } else if t.type_.get() == items::Type::STAFF { Tree::list(item, n, &Tree::besides(item), &arr![Items::LUMINITE_GEM,
            1]) } else if t.type_.get() == items::Type::FLAIL { Tree::list(item, n, &Tree::besides(item), &arr![Items::IRON_BAR, 1]) } else { Tree::list(item,
            n, &Tree::besides(item), &Arr::<i32>::new(0)) }
    }
    pub fn price_2(w: &Ref<Wear>, to: i32) -> Arr<Arr<i32>> {
        let item: i32 = Materials::st().GUARDS[to].clone().item;
        let n: i32 = if Tree::last_guard(to) { if w.slot.get() == wear::Slot::CHEST { 2 } else { 1 } } else { max(1, w.slot.get().parts.get() - 1) };
        if w.slot.get() == wear::Slot::CLOAK { Tree::list(item, n, &Tree::besides(item), &arr![Blocks::WOOL, 2]) } else { Tree::list(item, n,
            &Tree::besides(item), &Arr::<i32>::new(0)) }
    }
    /// The same thing, one step further.
    pub fn up(t: &Ref<items::Tool>, to: i32) -> Ref<items::Tool> {
        let n: Ref<items::Tool> = items::Tool::new_7(t.type_.get(), to, t.handle.get(), t.gem.get(), t.rarity.get(), t.power.get(), t.power2.get());
        if t.rarity.get() == Rarity::LEGENDARY { n.name.set(t.name.get()); }
        n.weapon.style.set(t.weapon.style.get());
        if !n.weapon.gun.peek().is_null() && !t.weapon.gun.peek().is_null() {
            n.weapon.gun.peek().loaded.set(min(n.weapon.gun.peek().magazine.get(), t.weapon.gun.peek().loaded.get()));
        }
        Charm::keep(t, &n)
    }
    pub fn up_2(w: &Ref<Wear>, to: i32) -> Ref<Wear> {
        let n: Ref<Wear> = Wear::new(w.slot.get(), to, w.rarity.get(), w.boon.get());
        n.dye.set(if n.line() == wear::Line::PLATE && w.slot.get() != wear::Slot::CLOAK { -1 } else { w.dye.get() });
        if w.rarity.get() == Rarity::LEGENDARY { n.name.set(w.name.get()); }
        Charm::keep_2(w, &n)
    }
    /// Everything that lies between this thing and a last tier, shortest way: for tests and the guide.
    pub fn way(armor: bool, from: i32) -> List<i32> {
        let q: Deque<List<i32>> = Deque::new();
        q.add(List::of([from]));
        let seen: Set<i32> = Set::new();
        while !q.is_empty() {
            let l: List<i32> = q.poll();
            let e: i32 = l.get(l.size() - 1);
            if if armor { Tree::last_guard(e) } else { Tree::last(e) } { return l; }
            if !seen.add(e) { continue; }
            for n in (if armor { Tree::st().MORE[e].clone() } else { Tree::st().NEXT[e].clone() }).iter() {
                let k: List<i32> = List::copy_all(&l);
                k.add(n);
                q.add(k.clone());
            }
        }
        List::NULL
    }
}

