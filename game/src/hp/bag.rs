#[allow(unused_imports)]
use crate::prelude::*;

/// A row of item slots: the player's bag, a chest, a furnace.
#[derive(Default)]
#[repr(C)]
pub struct Bag {
    pub s: Fin<Arr<Ref<items::Stack>>>,
    /// Counts changes, so screens know when to refresh.
    pub changes: Var<i32>,
    /// Chests that lend what they hold while something is made, see Ease.
    pub near: Var<List<Ref<Bag>>>,
    pub wallet: Fin<bool>,
    pub purse: Var<i32>,
}
impl rt::Obj for Bag {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 140, name: "hp.Bag", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.near, to);
    }
}
/// What all of `Bag` share.
#[derive(Default)]
pub struct BagStatics {
    /// Something of the material library has been written since this was last cleared, see Game.store.
    pub library: Var<bool>,
}
static BAG_STATICS: rt::shared::Statics<BagStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Bag {
    #[inline]
    pub fn st() -> &'static BagStatics { BAG_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BagStatics) {}
    pub fn new(n: i32) -> Ref<Bag> {
        let it = Ref::<Bag>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: i32) { self.construct_2(n, false); }
    pub fn new_2(n: i32, wallet: bool) -> Ref<Bag> {
        let it = Ref::<Bag>::alloc(); it.construct_2(n, wallet); it
    }
    pub fn construct_2(&self, n: i32, wallet: bool) {
        self.near.set(List::new());
        Fin::init(&self.s, Arr::<Ref<items::Stack>>::new(n));
        Fin::init(&self.wallet, wallet);
    }
    // Drag and drop can bypass add().
    pub fn deposit(&self) {
        if self.wallet.get() {
            for i in 0..self.s.len() {
                if !self.s[i].is_null() && self.s[i].id.get() == Items::PESO {
                    self.purse.add(self.s[i].n.get());
                    self.s.set(i, Ref::NULL);
                    self.changes.add(1);
                }
            }
        }
    }
    /// Puts as much of a stack away as fits and returns what is left over (0 when all of it fitted).
    pub fn add(&self, in_: &Ref<items::Stack>) -> i32 {
        let mut n: i32 = in_.n.get();
        self.changes.add(1);
        if self.wallet.get() && in_.id.get() == Items::PESO {
            self.purse.add(n);
            return 0;
        }
        if in_.tool.peek().is_null() && in_.wear.peek().is_null() {
            {
                let mut i: i32 = 0;
                while i < self.s.len() && n > 0 {
                    if !self.s[i].is_null() && self.s[i].same(in_) && self.s[i].n.get() < self.s[i].max() {
                        let k: i32 = min(n, self.s[i].max() - self.s[i].n.get());
                        self.s[i].n.add(k);
                        n -= k;
                    }
                    i += 1;
                }
            }
        }
        {
            let mut i: i32 = 0;
            while i < self.s.len() && n > 0 {
                if self.s[i].is_null() {
                    let k: i32 = min(n, in_.max());
                    self.s.set(i, in_.copy(k));
                    n -= k;
                }
                i += 1;
            }
        }
        n
    }
    /// Tidies everything from a slot on: equal things together, tools first, then clothes, potions and food, materials, and blocks last.
    pub fn sort(&self, from: i32) {
        let l: List<Ref<items::Stack>> = List::new();
        for i in from..self.s.len() {
            if !self.s[i].is_null() { l.add(self.s[i].clone()); }
            self.s.set(i, Ref::NULL);
        }
        let b: Ref<Bag> = Bag::new(self.s.len());
        for q in l.look() { b.add(q); }
        l.clear();
        for q in b.s.slice() {
            if !q.is_null() { l.add(q.clone()); }
        }
        l.sort(rt::list::then(rt::list::then(rt::list::then(rt::list::by_int(|a0: &Ref<items::Stack>| Bag::group(a0)),
            rt::list::by_int(|q: &Ref<items::Stack>| if !q.tool.peek().is_null() { q.tool.peek().type_.get().ordinal() } else if !q.wear.peek().is_null() { q.wear.peek().slot.get().ordinal() } else { q.id.get() })), rt::list::by_int(|q: &Ref<items::Stack>| -Rarity::of_stack(q).ordinal())), rt::list::by_int(|q: &Ref<items::Stack>| -q.n.get())));
        {
            let mut i: i32 = 0;
            while i < l.size() {
                self.s.set(from + i, l.get(i));
                i += 1;
            }
        }
        self.changes.add(1);
    }
    pub fn group(q: &Ref<items::Stack>) -> i32 {
        if !q.tool.peek().is_null() { 0 } else if !q.wear.peek().is_null() { 1 } else if q.id.get() == Items::PESO { 2 } else if !Spell::of(q.id.get()).is_null() { 3 } else if !Brew::of(q.id.get()).is_null() || q.id.get() == Items::TONIC { 4 } else if !Items::st().FOOD[q.id.get()].is_null() { 5 } else if !Blocks::block(q.id.get()) { 6 } else { 7 }
    }
    pub fn room(&self, in_: &Ref<items::Stack>) -> bool {
        if self.wallet.get() && in_.id.get() == Items::PESO { return true; }
        for q in self.s.slice() {
            if q.is_null() || q.same(in_) && q.n.get() < q.max() { return true; }
        }
        false
    }
    /// How many items satisfy a recipe entry (an item, or a group such as any planks).
    pub fn count(&self, want: i32) -> i32 {
        let mut n: i32 = if want == Items::PESO { self.purse.get() } else { 0 };
        for q in self.s.slice() {
            if !q.is_null() && q.tool.peek().is_null() && Items::fits(want, q.id.get()) { n += q.n.get(); }
        }
        for b in self.near.peek().look() { n += b.count(want); }
        n
    }
    pub fn take(&self, want: i32, mut n: i32) -> bool {
        if self.count(want) < n { return false; }
        n = self.own(want, n);
        for b in self.near.peek().look() {
            let k: i32 = min(n, b.count(want));
            if k > 0 {
                b.take(want, k);
                n -= k;
            }
        }
        n == 0
    }
    /// Takes from this bag alone and returns what is still missing.
    pub fn own(&self, want: i32, mut n: i32) -> i32 {
        if want == Items::PESO {
            let amount: i32 = min(n, self.purse.get());
            self.purse.sub(amount);
            n -= amount;
        }
        {
            let mut i: i32 = self.s.len() - 1;
            while i >= 0 && n > 0 {
                if !self.s[i].is_null() && self.s[i].tool.peek().is_null() && Items::fits(want, self.s[i].id.get()) {
                    let k: i32 = min(n, self.s[i].n.get());
                    self.s[i].n.sub(k);
                    n -= k;
                    if self.s[i].n.get() == 0 { self.s.set(i, Ref::NULL); }
                }
                i -= 1;
            }
        }
        self.changes.add(1);
        n
    }
    pub fn has(&self, in_: &Arr<Arr<i32>>, times: i32) -> bool {
        for q in in_.slice() {
            if self.count(q[0]) < q[1] * times { return false; }
        }
        true
    }
    pub fn clear(&self) {
        self.purse.set(0);
        self.s.fill(Ref::NULL);
        self.changes.add(1);
    }
    pub fn wear_2(o: &Output, w: &Ref<Wear>) {
        o.write_byte(w.slot.get().ordinal());
        o.write_byte(w.made.get());
        o.write_byte(w.rarity.get().ordinal());
        o.write_byte(w.boon.get().ordinal());
        o.write_int(w.used.get());
        o.write_int(w.dye.get());
        o.write_utf(&Charm::pack(w.name.peek(), &w.charms));
    }
    pub fn wear(i: &Input) -> Ref<Wear> {
        let w: Ref<Wear> = Wear::new(wear::Slot::values()[i.read_byte() as i32], i.read_byte() as i32, Rarity::at(i.read_byte() as i32),
            wear::Boon::at(i.read_byte() as i32));
        w.used.set(i.read_int());
        w.dye.set(i.read_int());
        w.name.set(Charm::unpack(&i.read_utf(), &w.charms));
        w
    }
    pub fn write_2(o: &Output, q: &Ref<items::Stack>) {
        if !q.is_null() && q.id.get() >= Blocks::LIB0 { Bag::st().library.set(true); }
        o.write_short(if q.is_null() { 0 } else { q.id.get() });
        if q.is_null() { return; }
        o.write_int(q.n.get());
        if !q.tool.peek().is_null() {
            let t: Ref<items::Tool> = q.tool.get();
            o.write_utf(&t.type_.get().name());
            o.write_byte(t.head.get());
            o.write_byte(t.handle.get());
            o.write_byte(t.gem.get());
            o.write_byte(t.rarity.get().ordinal());
            o.write_byte(t.power.get().ordinal());
            o.write_byte(t.power2.get().ordinal());
            o.write_int(t.used.get());
            o.write_byte(t.weapon.style.get());
            o.write_short(if t.weapon.gun.peek().is_null() { 0 } else { t.weapon.gun.peek().loaded.get() });
            o.write_utf(&Charm::pack(t.name.peek(), &t.charms));
        } else if !q.wear.peek().is_null() { Bag::wear_2(o, q.wear.peek()); }
    }
    pub fn read(i: &Input) -> Ref<items::Stack> {
        let id: i32 = i.read_short() as i32;
        if id == 0 { return Ref::NULL; }
        let n: i32 = i.read_int();
        if id == Items::WEAR {
            let s: Ref<items::Stack> = items::Stack::new_1(&Bag::wear(i));
            return s;
        }
        if id != Items::TOOL { return if Items::st().DEF[id].is_null() { Ref::NULL } else { items::Stack::new_2(id, n) }; }
        let t: Ref<items::Tool> = items::Tool::new_7(items::Type::value_of(&i.read_utf()), i.read_byte() as i32, i.read_byte() as i32, i.read_byte() as i32,
            Rarity::at(i.read_byte() as i32), Power::at(i.read_byte() as i32), Power::at(i.read_byte() as i32));
        t.used.set(i.read_int());
        t.weapon.style.set(i.read_byte() as i32);
        let l: i32 = i.read_short() as i32;
        let g: Ref<Gun> = t.weapon.gun.get();
        if !g.is_null() { g.loaded.set(min(l, g.magazine.get())); }
        let had: Arr<i8> = Arr::<i8>::new(Charm::st().LIST.len());
        t.name.set(Charm::unpack(&i.read_utf(), &had));
        for c in Charm::st().LIST.iter() { Charm::put_3(&t, c, had[c.ordinal()] as i32); }
        items::Stack::new(&t)
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.s.len() + (if self.purse.get() > 0 { 1 } else { 0 }));
        for q in self.s.slice() { Bag::write_2(o, q); }
        if self.purse.get() > 0 { Bag::write_2(o, &items::Stack::new_2(Items::PESO, self.purse.get())); }
    }
    pub fn read_into(&self, i: &Input) {
        let n: i32 = i.read_int();
        self.clear();
        for k in 0..n {
            let q: Ref<items::Stack> = Bag::read(i);
            if self.wallet.get() && !q.is_null() && q.id.get() == Items::PESO { self.purse.add(q.n.get()); } else if k < self.s.len() { self.s.set(k,
                q.clone()); }
        }
    }
}

