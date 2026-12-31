#[allow(unused_imports)]
use crate::prelude::*;

/// The great monsters. Each one lives by a rule that can be learned: ogres can be fed, trolls turn to stone in the sun and
/// mend unless they burn, a minotaur can be lured into a wall, gargoyles are statues by day, wraiths fear light, a mimic is
/// a chest until it is opened, a spider's silk is torn by a dodge, a hive answers for each of its own, and a dragon sleeps
/// on its hoard until somebody is too loud or too greedy, and can be bought off with gold.
#[derive(Default)]
#[repr(C)]
pub struct Fiend {
    pub base: Mob,
    /// Turned to stone: trolls in the sun, gargoyles by day.
    pub stone: Var<bool>,
    /// Never turns to stone.
    pub hardy: Var<bool>,
    /// Stands guard as a statue, day and night, until somebody gives it a reason.
    pub watcher: Var<bool>,
    /// Somebody's own shadow: does not fear the light.
    pub shadow: Var<bool>,
    pub raging: Var<bool>,
    /// Asleep: dragons on their hoard, ogres by day.
    pub asleep: Var<bool>,
    /// In the air, and how high it wants to be.
    pub aloft: Var<bool>,
    pub cruise: Var<f64>,
    /// A dragon's hoard, x, y and z of its bed, or null.
    pub bed: Var<Arr<f64>>,
    pub breath: Var<Breath>,
    pub sky_cool: Var<f64>,
    pub fire: Var<f64>,
    pub fire_cool: Var<f64>,
    pub sky: Var<f64>,
    pub scorch: Var<f64>,
    pub roar: Var<f64>,
    pub blow_t: Var<f64>,
    pub roll: Var<f64>,
    pub calm_for: Var<f64>,
    pub mend_t: Var<f64>,
    pub charge: Var<f64>,
    pub charge_cool: Var<f64>,
    pub cx: Var<f64>,
    pub cz: Var<f64>,
    pub spit: Var<f64>,
    pub brood: Var<f64>,
    pub warm_t: Var<f64>,
    pub bitten: Var<bool>,
    pub skin1: Var<i32>,
    pub skin2: Var<i32>,
    pub grey: Var<f64>,
    pub gifts: Fin<List<Arr<f64>>>,
    pub given: Var<i32>,
    pub stolen: Var<i32>,
    // ------------------------------------------------------------ chains, tongues, looks, heads and dust
    pub tongue: Var<f64>,
    pub caught: Var<Ref<Actor>>,
    pub rope_color: Var<i32>,
    pub gaze: Var<f64>,
    pub head_cool: Fin<Arr<f64>>,
    pub gone: Fin<Arr<f64>>,
    pub snap: Fin<Arr<f64>>,
    pub dive: Var<f64>,
    /// Hatched in a fight: carries nothing, and is worth nothing.
    pub young: Var<bool>,
    pub dir_y: Var<f64>,
    pub jaw: Var<f64>,
    pub beat_t: Var<f64>,
    // ------------------------------------------------------------ chests that are not chests
    /// What a mimic has swallowed.
    pub belly: Var<Ref<Bag>>,
}
impl std::ops::Deref for Fiend { type Target = Mob; #[inline] fn deref(&self) -> &Mob { &self.base } }
impl rt::Obj for Fiend {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 215, name: "hp.Fiend", above: &[319, 126] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::Obj::trace_(&self.base, to);
        rt::cycles::see(&self.bed, to);
        rt::cycles::see(&self.breath, to);
        rt::cycles::see(&self.gifts, to);
        rt::cycles::see(&self.caught, to);
        rt::cycles::see(&self.head_cool, to);
        rt::cycles::see(&self.gone, to);
        rt::cycles::see(&self.snap, to);
        rt::cycles::see(&self.belly, to);
    }
}
#[allow(dead_code)]
impl Fiend {
    #[inline]
    pub fn sup(&self) -> &Mob { &self.base }
    pub fn new(g: &Ref<Game>, k: actor::Kind, x: f64, y: f64, z: f64) -> Ref<Fiend> {
        let it = Ref::<Fiend>::alloc(); it.construct(g, k, x, y, z); it
    }
    pub fn construct(&self, g: &Ref<Game>, k: actor::Kind, x: f64, y: f64, z: f64) {
        self.base.construct(g, k, x, y, z);
        self.breath.set(Breath::EMBER);
        self.sky_cool.set(14.);
        self.fire.set(-1.);
        self.fire_cool.set(5.);
        self.sky.set(-1.);
        self.charge.set(-1.);
        self.charge_cool.set(3.);
        self.spit.set(0.5);
        self.brood.set(5.);
        Fin::init(&self.gifts, List::new());
        Fin::init(&self.head_cool, arr![1., 1.6]);
        Fin::init(&self.gone, Arr::<f64>::new(2));
        Fin::init(&self.snap, Arr::<f64>::new(2));
        let bio: i32 = g.world.peek().biome(x, z);
        let snow: bool = bio == 7 || bio == 9;
        match k {
            actor::Kind::OGRE => {
                self.set_scale(1.18 + self.rnd.next_double() * 0.16);
                self.set_size(1.5);
                self.tint_a.set(self.pick(&(if snow { arr![0xc8c4b4, 0xb0b0ac] } else { arr![0xb49a68, 0xa88a5c, 0x9a9a68] })));
                self.hold(&items::Tool::new(items::Type::HAMMER, if self.rnd.next_int_below(4) == 0 { 14 } else { 0 }, 0, 0));
                self.f.peek().tempo.set(0.66);
            }
            actor::Kind::TROLL => {
                self.set_scale(1.12 + self.rnd.next_double() * 0.16);
                self.set_size(1.4);
                self.tint_a.set(self.pick(&(if snow { arr![0xa8bcc4, 0x94a8b4] } else { arr![0x6e8c80, 0x7c8a5c, 0x5e7c84] })));
                self.f.peek().tempo.set(0.86);
            }
            actor::Kind::BULL => {
                self.set_scale(1.12 + self.rnd.next_double() * 0.08);
                self.set_size(1.3);
                let c: Arr<Arr<i32>> = arr![arr![0x8a5c3c, 0x3a2620], arr![0x5c4038, 0x241a18], arr![0xb8a48c, 0x5a4a40]];
                let q: Arr<i32> = c[self.rnd.next_int_below(3)].clone();
                self.tint_a.set(q[0]);
                self.tint_b.set(q[1]);
                self.hold(&items::Tool::new(items::Type::GREATAXE, 3, 3, 0));
                self.f.peek().tempo.set(0.84);
            }
            actor::Kind::GARGOYLE => {
                self.set_scale(1. + self.rnd.next_double() * 0.10);
                self.set_size(1.);
                self.tint_a.set(self.pick(&arr![0x9498a0, 0x8a8478, 0x7e8890]));
                self.sky_cool.set(1. + self.rnd.next_double() * 3.);
            }
            actor::Kind::WRAITH => {
                self.set_scale(1.06 + self.rnd.next_double() * 0.08);
                self.tint_a.set(self.pick(&arr![0x343850, 0x3c3044, 0x2c4048]));
                self.tint_b.set(0x24283a);
                self.hold(&items::Tool::new(if self.rnd.next_int_below(3) == 0 { items::Type::SCYTHE } else { items::Type::GREATSWORD }, 11, 7, 0));
                self.f.peek().tempo.set(0.80);
                self.set_vis(0.88);
            }
            actor::Kind::WEAVER => {
                self.set_scale(0.95 + self.rnd.next_double() * 0.35);
                let c: Arr<Arr<i32>> = if snow { arr![arr![0xd8dce0, 0x7c94a8]] } else if bio == 6 || bio == Gen::MARSH { arr![arr![0x4a5c34,
                    0xe0c040]] } else { arr![arr![0x4a3c38, 0xc84a30], arr![0x3a3444, 0xb890e0], arr![0x7a5c40, 0xe8d8a8]] };
                let q: Arr<i32> = c[self.rnd.next_int_below(c.len())].clone();
                self.tint_a.set(q[0]);
                self.tint_b.set(q[1]);
            }
            actor::Kind::SKITTER | actor::Kind::QUEEN => {
                self.set_scale(if k == actor::Kind::QUEEN { 1.25 } else { 0.95 + self.rnd.next_double() * 0.25 });
                self.tint_a.set(self.pick(&arr![0xc07a2c, 0xa8642c]));
                self.tint_b.set(0xe8b850);
            }
            actor::Kind::DRAGON => {
                self.set_scale(1.38);
                self.hue(Breath::of(g.warmth(x, z), bio, &self.rnd));
                self.set_role(Dungeon::BOSS);
                if self.might() < 1. { self.set_might(1.4); }
            }
            actor::Kind::HOUND | actor::Kind::LYNX => { self.set_scale(0.94 + self.rnd.next_double() * 0.16); }
            actor::Kind::BARROW => {
                self.set_scale(1. + self.rnd.next_double() * 0.14);
                self.asleep.set(g.sky.day.get() as f64 > 0.5);
            }
            actor::Kind::COLOSSUS => {
                self.set_size(1.7);
                self.f.peek().tempo.set(0.58);
                self.f.peek().weapon.peek().thickness.set(0.30);
                self.asleep.set(true);
            }
            actor::Kind::HAG => {
                self.set_size(1.15);
                self.charge_cool.set(0.8);
                self.f.peek().tempo.set(0.84);
            }
            actor::Kind::SEXTON => {
                self.set_size(1.15);
                self.hold(&items::Tool::new(if self.rnd.next_int_below(3) == 0 { items::Type::SCYTHE } else { items::Type::SHOVEL }, 2, 1, 0));
                self.f.peek().tempo.set(0.8);
            }
            actor::Kind::GUTTER => {
                self.set_scale(0.94 + self.rnd.next_double() * 0.14);
                self.hold(&(if self.rnd.next_int_below(3) == 0 { Ref::NULL } else { items::Tool::new(items::Type::DAGGERS, self.rnd.next_int_below(3), 0,
                    0) }));
                self.f.peek().tempo.set(1.1);
            }
            actor::Kind::WAX => {
                self.set_size(1.1);
                self.f.peek().tempo.set(0.66);
            }
            actor::Kind::SALT => {
                self.set_size(1.2);
                self.f.peek().tempo.set(0.7);
                self.charge_cool.set(1.);
            }
            actor::Kind::DRAKE => {
                self.set_size(1.15);
                self.sky_cool.set(1. + self.rnd.next_double() * 3.);
                self.book.set(arr![Spell::FIREBALL]);
            }
            actor::Kind::MANTICORE => {
                self.set_scale(0.95 + self.rnd.next_double() * 0.12);
                self.sky_cool.set(2. + self.rnd.next_double() * 3.);
            }
            actor::Kind::WIDOW | actor::Kind::TOAD | actor::Kind::BASILISK => {
                self.set_scale(0.94 + self.rnd.next_double() * 0.16);
                self.charge_cool.set(1.);
            }
            actor::Kind::HYDRA => {
                if self.might() < 1. { self.set_might(1.); }
            }
            actor::Kind::MOON => {
                self.set_scale(0.95 + self.rnd.next_double() * 0.2);
                self.aloft.set(true);
                self.cruise.set(y + 1.5);
                self.charge_cool.set(2.);
            }
            actor::Kind::TOLLKEEPER => {
                self.set_size(1.35);
                self.charge_cool.set(1.2);
                self.hold(&items::Tool::new(items::Type::MACE, 2, 1, 0));
                self.f.peek().tempo.set(0.74);
            }
            actor::Kind::LICH => {
                self.set_size(1.2);
                self.hold(&items::Tool::new(items::Type::STAFF, 6, 3, 0));
                self.f.peek().tempo.set(0.8);
                self.chant();
            }
            _ => {}
        }
        if !self.f.peek().is_null() {
            self.f.peek().weapon.peek().damage.set(k.dmg.get());
            self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.));
        }
        let gr: f64 = Kin::great(&g.cast, k) * (0.84 + self.rnd.next_double() * 0.33);
        self.set_scale(self.scale() * gr);
        self.set_size(self.size() * gr);
        self.m.set_w(Kin::fits(k.w.get(), k.w.get() * self.scale(), 0.85));
        self.m.set_h(Kin::fits(k.h.get(), k.h.get() * self.scale(), 2.75));
        self.skin1.set(self.tint_a.get());
        self.skin2.set(self.tint_b.get());
        if !self.model.peek().crawl.peek().is_null() || k == actor::Kind::MIMIC {
            self.c.set(crawler::State::new());
            self.c.peek().seed.set(self.rnd.next_double() * 50.);
        }
        if !self.model.peek().wings.peek().is_null() { self.wings.set(self.model.peek().wings.peek().copy()); }
    }
    pub fn is(k: actor::Kind) -> bool { k.ordinal() >= actor::Kind::OGRE.ordinal() && k != actor::Kind::PAL }
    /// What a lich knows by heart.
    pub fn chant(&self) { self.book.set(arr![Spell::BOLT, Spell::CHAIN, Spell::BLINK, Spell::BOLT]); }
    pub fn pick(&self, v: &Arr<i32>) -> i32 { v[self.rnd.next_int_below(v.len())] }
    pub fn hue(&self, b: Breath) {
        self.breath.set(b);
        self.tint_a.set(self.skin1.put(b.scales.get()));
        self.tint_b.set(self.skin2.put(b.belly.get()));
        self.name.set(b.names[self.rnd.next_int_below(b.names.len())].clone());
    }
    pub fn settle_own(&self, d: &Ref<Dungeon>, w: &Ref<dungeon::Dweller>) {
        self.sup().settle_own(d, w);
        self.skin1.set(self.tint_a.get());
        self.skin2.set(self.tint_b.get());
        if self.kind.get() == actor::Kind::QUEEN {
            self.set_max(self.set_hp(self.kind.get().hp.get() * (1. + self.might() * 0.8)));
            self.set_scale(1.25 + self.might() * 0.1);
            self.m.set_w(self.kind.get().w.get() * self.scale());
            self.m.set_h(self.kind.get().h.get() * self.scale());
        }
        if self.kind.get() == actor::Kind::LICH {
            self.set_max(self.set_hp(self.kind.get().hp.get() * (1.2 + self.might() * 0.9)));
            self.set_scale((1.04 + self.might() * 0.04) * Kin::great(&self.g.cast, self.kind.get()));
            self.m.set_w(Kin::fits(self.kind.get().w.get(), self.kind.get().w.get() * self.scale(), 0.85));
            self.m.set_h(Kin::fits(self.kind.get().h.get(), self.kind.get().h.get() * self.scale(), 2.75));
            self.hold(&Loot::weapon_4(&self.rnd, items::Type::STAFF, Rarity::at(2 + (if self.might() > 1.4 { 1 } else { 0 })), 1. + self.might() * 2.));
            if self.book.peek().len() < 2 { self.chant(); }
        }
        if !self.f.peek().is_null() { self.f.peek().weapon.peek().damage.set(self.kind.get().dmg.get() * (1. + self.might() * 0.35)); }
    }
    /// Lies down on a hoard.
    pub fn nest(&self, x: f64, y: f64, z: f64, strength: f64) {
        self.bed.set(arr![x, y, z]);
        self.set_hx(x);
        self.set_hy(y);
        self.set_hz(z);
        self.asleep.set(true);
        self.set_might(strength);
        self.set_max(self.set_hp(self.kind.get().hp.get() * (0.8 + strength * 0.35)));
    }
    // ------------------------------------------------------------ light and dark
    /// Does the sun shine on it?
    pub fn sunlit(&self) -> bool {
        self.g.sky.day.get() as f64 > 0.45 && self.g.world.peek().light(self.m.x(), self.m.y() + self.m.h() * 0.7, self.m.z())[0] > 0.72
    }
    /// Brightness of lamps, torches and fire around it, 0 to 1.
    pub fn lamps(&self) -> f64 {
        let l: Arr<f64> = self.g.world.peek().light(self.m.x(), self.m.y() + 1., self.m.z());
        let mut v: f64 = max(l[1], l[2] * 0.8);
        if self.dist(&self.g.player.peek().a) < 7. && self.g.player.peek().lit() { v = max(v, 0.8); }
        v
    }
    pub fn weak_own(&self, b: &Ref<actor::Blow>) -> f64 {
        let mut k: f64 = self.sup().weak_own(b);
        let fire_b: bool = b.gem.get() == 2 || !b.tool.peek().is_null() && Items::st().HEADS[b.tool.peek().head.get()].trait_ == materials::Trait::EMBER
            || !b.tool.peek().is_null() && b.tool.peek().head.get() == Tree::CINDER;
        let ice: bool = b.gem.get() == 3 || !b.tool.peek().is_null() && Items::st().HEADS[b.tool.peek().head.get()].trait_ == materials::Trait::FROST
            || !b.tool.peek().is_null() && b.tool.peek().head.get() == Tree::WINTER;
        match self.kind.get() {
            actor::Kind::TROLL => {
                if self.stone.get() {
                    k *= if !b.tool.peek().is_null() && b.tool.peek().type_.get() == items::Type::PICK { 1.5 } else { 0.12 };
                } else if fire_b { k *= 1.5; }
            }
            actor::Kind::GARGOYLE => {
                if self.stone.get() {
                    k *= if !b.tool.peek().is_null() && Materials::hit(b.tool.peek().type_.get()) == materials::Hit::BLUNT { 1. } else { 0.4 };
                }
            }
            actor::Kind::WRAITH => {
                let silver: bool = !b.tool.peek().is_null() && (Items::st().HEADS[b.tool.peek().head.get()].trait_ == materials::Trait::MOON
                    || b.tool.peek().head.get() == 4 || Tree::last(b.tool.peek().head.get()));
                let lit: f64 = self.lamps();
                if !b.magic.get() && b.gem.get() == 0 && !silver {
                    k *= 0.35;
                    if b.by.get() == self.g.player.peek().a && self.g.done.add(s!("wraith")) {
                        self.g.toast(&s!("Plain steel passes through it. Use magic, a gem, gold or moonsilver, and fight beside a light"));
                    }
                }
                if lit > 0.45 { k *= 1.6; }
            }
            actor::Kind::HOUND => {
                if !b.tool.peek().is_null() && Materials::hit(b.tool.peek().type_.get()) == materials::Hit::BLUNT { k *= 1.35; }
            }
            actor::Kind::LYNX => {
                if fire_b { k *= 1.6; } else if ice { k *= 0.2; }
            }
            actor::Kind::COLOSSUS => {
                if self.asleep.get() { k *= 1.6; }
                if fire_b || !b.tool.peek().is_null() && b.tool.peek().type_.get() == items::Type::AXE { k *= 1.5; } else if !b.tool.peek().is_null()
                    && Materials::hit(b.tool.peek().type_.get()) != materials::Hit::CUT { k *= 0.7; }
            }
            actor::Kind::SEXTON => {
                if !b.tool.peek().is_null() && Materials::hit(b.tool.peek().type_.get()) == materials::Hit::BLUNT { k *= 1.35; }
            }
            actor::Kind::HAG => {
                if fire_b { k *= 1.6; }
            }
            actor::Kind::WIDOW | actor::Kind::BASILISK => {
                if !b.tool.peek().is_null() { k *= if Materials::hit(b.tool.peek().type_.get()) == materials::Hit::BLUNT { 1.5 } else { 0.6 }; }
            }
            actor::Kind::SALT => {
                if fire_b { k *= 1.3; } else if ice { k *= 0.6; }
            }
            actor::Kind::TOAD | actor::Kind::HYDRA => {
                if fire_b { k *= 1.4; }
            }
            actor::Kind::DRAKE => {
                if fire_b { k *= 0.2; } else if ice { k *= 1.6; }
                if self.aloft.get() && b.bullet.get() { k *= 1.4; }
            }
            actor::Kind::MOON => {
                if fire_b { k *= 1.8; }
                if self.asleep.get() { k *= 1.6; }
            }
            actor::Kind::WAX => {
                if fire_b { k *= 1.7; } else if ice { k *= 1.3; } else if !b.tool.peek().is_null()
                    && Materials::hit(b.tool.peek().type_.get()) != materials::Hit::CUT { k *= 0.6; }
            }
            actor::Kind::LICH => {
                if b.magic.get() && b.gem.get() == 0 { k *= 0.55; }
                if self.lamps() > 0.55 { k *= 1.3; }
            }
            actor::Kind::SKITTER | actor::Kind::QUEEN | actor::Kind::MIMIC | actor::Kind::WEAVER => {
                if fire_b { k *= 1.4; }
            }
            actor::Kind::DRAGON => {
                if self.breath.get() == Breath::EMBER && fire_b || self.breath.get() == Breath::FROST && ice { k *= 0.15; }
                if self.breath.get() == Breath::EMBER && ice || self.breath.get() == Breath::FROST && fire_b { k *= 1.45; }
                if self.asleep.get() { k *= 2.2; }
            }
            _ => {
                if self.asleep.get() { k *= 1.8; }
            }
        }
        k
    }
    pub fn provoked_own(&self, by: &Ref<Actor>) {
        if !self.tame.peek().is_null() {
            self.sup().provoked_own(by);
            return;
        }
        if self.asleep.get() { self.wake(); }
        self.calm_for.set(0.);
        if self.stone.get() && self.kind.get() == actor::Kind::GARGOYLE { self.stone.set(false); }
        if !self.stone.get() { self.sup().provoked_own(by); }
        if self.kind.get() == actor::Kind::SKITTER || self.kind.get() == actor::Kind::QUEEN {
            for o in self.g.mobs.look() {
                if (o.kind.get() == actor::Kind::SKITTER || o.kind.get() == actor::Kind::QUEEN) && o.target().is_null()
                    && o.dist(me(self).up_to::<Actor>()) < 26. { o.set_target(by); }
            }
        }
    }
    /// Falls out of whatever it was doing.
    pub fn settle_down(&self) {
        if self.aloft.get() { self.land(); }
        self.aloft.set(false);
        self.fire.set(self.sky.put(self.charge.put(-1.)));
        self.roar.set(0.);
        self.asleep.set(false);
    }
    /// Belongs to somebody now: no hoard, no post, no fear of daylight.
    pub fn gentle(&self) {
        self.settle_down();
        self.stone.set(self.watcher.put(self.shadow.put(false)));
        self.hardy.set(true);
        self.bed.set(Arr::NULL);
        self.calm_for.set(0.);
        self.peak.set(Ref::NULL);
    }
    pub fn asleep_now_own(&self, on: bool) {
        self.asleep.set(on);
        if !on && self.kind.get() == actor::Kind::MOON { self.aloft.set(true); }
    }
    pub fn coat(&self, i: i32) -> i32 { if i == 0 { self.skin1.get() } else { self.skin2.get() } }
    pub fn coat_2(&self, a: i32, b: i32) {
        self.tint_a.set(self.skin1.put(a));
        self.tint_b.set(self.skin2.put(b));
    }
    pub fn like(&self, b: &Ref<Fiend>) {
        self.breath.set(b.breath.get());
        self.coat_2(b.skin1.get(), b.skin2.get());
    }
    pub fn kin_own(&self, o: &Ref<kin::One>) -> Ref<Mob> {
        self.sup().kin_own(o);
        self.asleep.set(false);
        self.skin1.set(self.skin2.put(0xffffff));
        self.c.set(if self.model.peek().crawl.peek().is_null() { Ref::NULL } else { crawler::State::new() });
        self.wings.set(if self.model.peek().wings.peek().is_null() { Ref::NULL } else { self.model.peek().wings.peek().copy() });
        me(self).up_to::<Mob>().clone()
    }
    /// Opens its eyes.
    pub fn wake(&self) {
        if !self.asleep.get() { return; }
        self.asleep.set(false);
        self.set_target(&self.g.player.peek().a);
        self.set_last(&self.g.player.peek().a);
        if self.kind.get() != actor::Kind::DRAGON {
            self.g.noticed(me(self).up_to::<Mob>());
            if self.kind.get() == actor::Kind::COLOSSUS {
                self.roar.set(1.4);
                self.g.shake(0.5);
                self.g.fx.burst(Fx::CHUNK, 40, self.m.x(), self.m.y() + 1., self.m.z(), 1., 4., 0.09, 1., 0xff6a5438_u32 as i32, 0., 10.);
                self.g.sound.at(&s!("crumble"), self.m.x(), self.m.y() + 1., self.m.z(), 1., 0.7);
            }
            return;
        }
        self.roar.set(1.7);
        self.g.sound.at(&s!("dragon"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 1.);
        self.g.shake(0.8);
        self.g.hud.banner(self.name.peek(), &s!("The master of this mountain is awake"));
        self.fire_cool.set(3.);
        self.sky_cool.set(11.);
    }
    /// Leaves everybody alone for a while.
    pub fn calm(&self, sec: f64) {
        self.calm_for.set(sec);
        self.set_target(&self.set_last(&Ref::NULL));
    }
    /// A watcher has seen enough.
    pub fn rouse(&self) {
        self.watcher.set(false);
        self.stone.set(false);
        self.calm_for.set(0.);
        self.set_target(&self.set_last(&self.g.player.peek().a));
        self.hardy.set(true);
        self.g.fx.burst(Fx::CHUNK, 24, self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z(), self.m.w(), 3., 0.07, 0.8, 0xff9a968e_u32 as i32, 0., 10.);
        self.g.sound.at(&s!("crumble"), self.m.x(), self.m.y() + 1., self.m.z(), 0.8, 1.1);
    }
    /// Neither stone nor at peace, see foe.
    pub fn hostile(&self) -> bool { !self.stone.get() && self.calm_for.get() <= 0. }
    pub fn foe_own(&self) -> bool {
        self.tame.peek().is_null() && self.kind.get().foe() && !self.stone.get() && self.calm_for.get() <= 0. && (self.kind.get() != actor::Kind::WAX
            || !self.last().is_null() || !self.target().is_null())
    }
    /// What it does to whom it has hit.
    pub fn harmed(&self, o: &Ref<Actor>, d: f64) {
        match self.kind.get() {
            actor::Kind::HAG => { o.venom(me(self).up_to::<Actor>(), 4.); }
            actor::Kind::SEXTON => {
                self.set_hp(min(self.max(), self.hp() + d * 2.));
                self.g.fx.add(Fx::STAR, o.m.x(), o.m.y() + 1., o.m.z(), (self.m.x() - o.m.x()) * 1.5, 0.5, (self.m.z() - o.m.z()) * 1.5, 0.2, 0.7,
                    0xff9ae0c0_u32 as i32, 5., 0., 0.);
            }
            actor::Kind::WAX | actor::Kind::DRAKE => { o.set_burning(max(o.burning(), 2.)); }
            actor::Kind::TOAD | actor::Kind::HYDRA => { o.venom(me(self).up_to::<Actor>(), 4.); }
            actor::Kind::MANTICORE => {
                if self.q.peek().kind.get() == 2 { o.venom(me(self).up_to::<Actor>(), 7.); }
            }
            actor::Kind::WIDOW => { o.set_bleeding(max(o.bleeding(), 4.)); }
            actor::Kind::SALT => { o.set_frozen(max(o.frozen(), 1.)); }
            actor::Kind::GUTTER => {
                if *o != self.g.player.peek().a || self.stolen.get() > 0 { return; }
                let n: i32 = min(self.g.player.peek().bag.count(Items::PESO), 4 + self.rnd.next_int_below(18));
                if n <= 0 { return; }
                self.g.player.peek().bag.take(Items::PESO, n);
                self.purse.set(self.purse() + n);
                self.stolen.set(n);
                self.set_flee(14.);
                self.set_tx(self.m.x() * 2. - o.m.x());
                self.set_tz(self.m.z() * 2. - o.m.z());
                self.set_target(&Ref::NULL);
                self.g.toast(&cat!("The gutterkin has ", n, " of your pesoGems, and runs"));
                self.g.sound.at(&s!("coin"), self.m.x(), self.m.y() + 1., self.m.z(), 0.9, 1.3);
            }
            _ => {}
        }
    }
    /// Something grabs whoever still stands there a moment later.
    pub fn snare(&self, o: &Ref<Actor>, wait: f64, color: i32, hurts: f64) {
        let x: f64 = o.m.x();
        let y: f64 = o.m.y();
        let z: f64 = o.m.z();
        self.g.sound.at(&s!("creak"), x, y, z, 0.8, 0.8);
        for i in 0..26 {
            let a: f64 = i as f64 * 0.2417;
            self.g.fx.add(Fx::CHUNK, x + a.sin() * 1.1, y + 0.05, z + a.cos() * 1.1, 0., 1.2 + self.rnd.next_double(), 0., 0.06, wait, color, 0., 5., 0.5);
        }
        self.g.later(wait, &{
            let o = o.clone();
            let this = me(self);
            fun!(move || {
                if this.dead() || this.stun() > 0. || o == this.g.player.peek().a && !this.can_attack_hero() { return; }
                this.g.sound.at(&s!("crumble"), x, y, z, 0.7, 1.4);
                for i in 0..24 {
                    let a: f64 = this.rnd.next_double() * 6.283;
                    let l: f64 = this.rnd.next_double().sqrt() * 1.1;
                    this.g.fx.add(Fx::CHUNK, x + a.sin() * l, y + 0.1, z + a.cos() * l, 0., 3. + this.rnd.next_double() * 3., 0., 0.08, 0.8, color, 0., 10.,
                        0.5);
                }
                if hypot(o.m.x() - x, o.m.z() - z) < 1.3 && (o.m.y() - y).abs() < 1. && !o.dead() && (o.f.peek().is_null() || o.f.peek().safe.get() <= 0.) {
                    let b: Ref<actor::Blow> = actor::Blow::new();
                    b.by.set(this.up_to::<Actor>().clone());
                    b.magic.set(true);
                    b.damage.set(hurts * this.force());
                    b.dy.set(0.5);
                    b.push.set(0.);
                    o.take(&b);
                    o.set_webbed(max(o.webbed(), 1.2));
                }
            })
        });
    }
    // ------------------------------------------------------------ what it thinks a few times a second
    pub fn mind_own(&self) {
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        if self.kind.get() == actor::Kind::TROLL || self.kind.get() == actor::Kind::GARGOYLE {
            let mut still: bool = if self.kind.get() == actor::Kind::TROLL { self.sunlit() } else {
                (self.watcher.get() || self.g.sky.day.get() as f64 > 0.45 && self.den.peek().is_null()) && self.last().is_null()
            };
            if self.hardy.get() { still = false; }
            if still && !self.stone.get() {
                self.stone.set(true);
                self.set_target(&Ref::NULL);
                self.set_last(&Ref::NULL);
                self.g.sound.at(&s!("rock"), self.m.x(), self.m.y() + 1., self.m.z(), 0.9, 1.2);
                self.g.fx.burst(Fx::PUFF, 12, self.m.x(), self.m.y() + self.m.h() * 0.5, self.m.z(), self.m.w(), 0.8, 0.5, 0.9, 0x90a8a49c_u32 as i32, 0., 0.);
                if self.kind.get() == actor::Kind::TROLL && self.dist(&p) < 40. && self.g.done.add(s!("trollstone")) { self.g.toast(&s!("Sunlight turns trolls to stone. It will wake when the sun is gone")); }
            } else if !still && self.stone.get() {
                self.stone.set(false);
                self.g.fx.burst(Fx::CHUNK, 24, self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z(), self.m.w(), 3., 0.07, 0.8, 0xff9a968e_u32 as i32, 0.,
                    10.);
                self.g.sound.at(&s!("crumble"), self.m.x(), self.m.y() + 1., self.m.z(), 0.8, 1.2);
            }
            if self.stone.get() {
                self.set_target(&Ref::NULL);
                return;
            }
        }
        if self.calm_for.get() > 0. {
            self.set_target(&Ref::NULL);
            return;
        }
        if self.kind.get() == actor::Kind::OGRE || self.kind.get() == actor::Kind::DRAGON {
            if self.gift(&p) { return; }
        }
        if self.wish() > 0 && self.paid(&p) { return; }
        if self.kind.get() == actor::Kind::COLOSSUS {
            if self.asleep.get() {
                self.set_target(&self.set_last(&Ref::NULL));
                if self.dist(&p) < 14. && self.g.done.add(s!("colossus")) { self.g.toast(&s!("Something enormous sleeps among the roots. It wakes when a tree falls")); }
                return;
            }
            if self.target().is_null() && self.last().is_null() && self.age() > 40. && self.hurt_by() > 40. {
                self.asleep.set(true);
                self.set_hp(self.max());
                return;
            }
        }
        if self.kind.get() == actor::Kind::BARROW && self.last().is_null() && self.target().is_null() && self.den.peek().is_null() {
            self.asleep.set(self.g.sky.day.get() as f64 > 0.5);
            if self.asleep.get() {
                if !self.g.peaceful.get() && !p.dead() && !self.g.player.peek().crouch.get() && self.dist(&p) < (if hypot(p.m.vx(),
                    p.m.vz()) > 5. { 8. } else { 3.5 }) { self.wake(); }
                return;
            }
        }
        if self.kind.get() == actor::Kind::OGRE && self.last().is_null() && self.target().is_null() && (self.asleep.get() || self.g.sky.day.get() as f64 > 0.5)
            && self.den.peek().is_null() {
            self.asleep.set(self.g.sky.day.get() as f64 > 0.4);
            if self.asleep.get() {
                let loud: bool = !self.g.player.peek().crouch.get() && self.dist(&p) < (if hypot(p.m.vx(), p.m.vz()) > 5. { 9. } else { 4.5 });
                if loud && !self.g.peaceful.get() && !p.dead() { self.wake(); }
                return;
            }
        }
        if self.kind.get() == actor::Kind::DRAGON && self.asleep.get() {
            let d: f64 = self.dist(&p);
            let v: f64 = hypot(p.m.vx(), p.m.vz());
            let loud: bool = !p.dead() && !self.g.peaceful.get() && !self.g.player.peek().perks.hidden()
                && d < (if self.g.player.peek().crouch.get() { 2.6 } else { (if v > 5. { 17 } else if v > 1. { 9 } else { 4 }) as f64 });
            if loud { self.roll.add(0.3); } else { self.roll.set(max(0., self.roll.get() - 0.1)); }
            if d < 34. && self.g.done.add(s!("dragon")) { self.g.toast(&s!("It is asleep. Walk softly, or bring gold: dragons can be bought")); }
            if self.roll.get() > (if self.g.player.peek().crouch.get() { 2.4 } else { 1.1 }) { self.wake(); }
            return;
        }
        if self.kind.get() == actor::Kind::MOON {
            let day: bool = self.g.sky.day.get() as f64 > 0.5 && self.den.peek().is_null() && self.last().is_null() && self.target().is_null();
            if day != self.asleep.get() {
                self.asleep.set(day);
                self.aloft.set(!day);
                if !day && self.m.ground() { self.m.set_vy(3.); }
            }
            if self.asleep.get() { return; }
        }
        if self.kind.get() == actor::Kind::WRAITH && !self.shadow.get() && (self.sunlit() || self.g.sky.day.get() as f64 > 0.5 && self.den.peek().is_null()
            && self.g.world.peek().light(self.m.x(), self.m.y() + 1., self.m.z())[0] > 0.5) {
            self.warm_t.add(0.4);
            if self.warm_t.get() > 4. {
                self.fade();
                return;
            }
        }
        if self.kind.get() == actor::Kind::DRAGON && !self.target().is_null() && (self.target().dead() || hypot(self.target().m.x() - self.hx(),
            self.target().m.z() - self.hz()) > 95.) {
            self.set_target(&Ref::NULL);
            self.set_last(&Ref::NULL);
        }
        self.sup().mind_own();
        if self.kind.get() == actor::Kind::DRAGON && self.target().is_null() && !self.aloft.get() && !self.bed.peek().is_null()
            && hypot(self.m.x() - self.hx(), self.m.z() - self.hz()) < 2.5 {
            self.asleep.set(true);
            self.roll.set(0.);
            self.set_hp(self.max());
        }
    }
    /// A tree has fallen near a sleeper of the woods.
    pub fn felled(&self) {
        if self.kind.get() == actor::Kind::COLOSSUS && self.asleep.get() && !self.g.peaceful.get() {
            self.wake();
            self.g.toast(&s!("The forest noticed. Something gets up between the roots"));
        }
    }
    /// What buys peace with it, and how many: a grave hound wants a bone, a tollkeeper its toll. 0 for nothing.
    pub fn wish(&self) -> i32 {
        match self.kind.get() {
            actor::Kind::HOUND => { Items::BONES }
            actor::Kind::TOLLKEEPER => { Items::PESO }
            actor::Kind::HAG => { Items::SHROOM }
            actor::Kind::GUTTER => { Items::BREAD }
            actor::Kind::WIDOW => { Items::IRON_BAR }
            actor::Kind::SALT => { Items::STEW }
            actor::Kind::TOAD => { Items::CHITIN }
            _ => { 0 }
        }
    }
    pub fn paid(&self, p: &Ref<Actor>) -> bool {
        let want: i32 = self.wish();
        let many: i32 = if self.kind.get() == actor::Kind::TOLLKEEPER { 10 } else if self.kind.get() == actor::Kind::HAG { 3 } else { 1 };
        for d in self.g.drops.iter() {
            if d.s.peek().id.get() != want || d.s.peek().n.get() < many { continue; }
            let q: f64 = hypot(d.x() - self.m.x(), d.z() - self.m.z()) + (d.y() - self.m.y()).abs();
            if q > 12. { continue; }
            self.set_target(&Ref::NULL);
            self.set_last(&Ref::NULL);
            self.set_goal(q);
            self.set_pause(0.);
            self.set_tx(d.x());
            self.set_tz(d.z());
            if q > 1.4 + self.m.w() { return true; }
            if want == Items::PESO || d.s.peek().n.put(d.s.peek().n.get() - many) <= 0 { self.g.drops.remove(&d); }
            self.g.sound.at(&(if want == Items::PESO { s!("coin") } else { s!("eat") }), self.m.x(), self.m.y() + 0.6, self.m.z(), 0.9, 0.8);
            if self.kind.get() == actor::Kind::TOLLKEEPER { self.g.sound.at(&s!("bell"), self.m.x(), self.m.y() + 2., self.m.z(), 0.7, 1.2); }
            self.calm_for.set(600.);
            self.g.fx.burst(Fx::STAR, 12, self.m.x(), self.m.y() + self.m.h() * 0.8, self.m.z(), 0.3, 1.2, 0.14, 0.8, 0xffffe0a0_u32 as i32, 4., 0.);
            if self.dist(p) < 30. {
                self.g.toast(&(match self.kind.get() {
                    actor::Kind::HOUND => { s!("The hound takes the bone and lies down. Somebody taught it that, long ago") }
                    actor::Kind::HAG => { s!("The hag sniffs at the mushrooms, and hands you something in return") }
                    actor::Kind::GUTTER => {
                        if self.stolen.get() > 0 { s!("The gutterkin gives back what it took, more or less") } else { s!("The gutterkin eats, and looks away while you pass") }
                    }
                    actor::Kind::WIDOW => { s!("The widow turns the bar over, and works it into a leg. It has what it came for") }
                    actor::Kind::SALT => { s!("The sailor holds the bowl in both hands, and sits down facing the sea") }
                    actor::Kind::TOAD => { s!("The toad swallows, blinks, and is content with the world") }
                    _ => { s!("The tollkeeper counts, and steps aside. The road is open") }
                }));
                self.g.player.peek().growth.gain((if self.kind.get() == actor::Kind::TOLLKEEPER { 25 } else { 12 }) as f64);
            }
            if self.kind.get() == actor::Kind::HAG {
                self.g.drop_(&items::Stack::new_2(Brew::st().ALL[self.rnd.next_int_below(Brew::st().ALL.len())].item(), 1), self.m.x() + self.yaw().sin(),
                    self.m.y() + 1., self.m.z() + self.yaw().cos(), 0., 2., 0.);
            }
            if self.kind.get() == actor::Kind::GUTTER && self.stolen.get() > 0 {
                self.g.drop_(&items::Stack::new_2(Items::PESO, max(1, self.stolen.get() * 3 / 4)), self.m.x(), self.m.y() + 1., self.m.z(), 0., 2., 0.);
                self.purse.set(max(0, self.purse() - self.stolen.get()));
                self.stolen.set(0);
            }
            return true;
        }
        false
    }
    /// Calls the dead of this place out of the ground.
    pub fn raise(&self, most: i32) {
        if self.g.sky.day.get() as f64 >= 0.3 { return; }
        let mut n: i32 = 0;
        for o in self.g.mobs.look() {
            if o.kind.get() == actor::Kind::BONELING && !o.dead() && o.dist(me(self).up_to::<Actor>()) < 26. { n += 1; }
        }
        {
            let mut i: i32 = 0;
            while i < 2 && n < most {
                'c1: {
                    let a: f64 = self.yaw() + (i as f64 - 0.5) * 2.2;
                    let x: f64 = self.m.x() + a.sin() * 2.4;
                    let z: f64 = self.m.z() + a.cos() * 2.4;
                    let y: f64 = self.g.world.peek().floor(x, self.m.y() + 1.5, z);
                    if y < 0. || (y - self.m.y()).abs() > 3. { break 'c1; }
                    let s: Ref<Mob> = Mob::new(&self.g, actor::Kind::BONELING, x, y + 0.05, z);
                    if !s.m.free_3(x, y + 0.3, z) { break 'c1; }
                    s.set_emerging(1.);
                    s.set_target(&self.target());
                    s.set_called(true);
                    self.g.mobs.add(s.clone());
                    self.g.fx.burst(Fx::CHUNK, 18, x, y + 0.2, z, 0.25, 3., 0.07, 0.8, 0xff6a5a48_u32 as i32, 0., 9.);
                    self.g.fx.burst(Fx::STAR, 12, x, y + 0.8, z, 0.3, 1.4, 0.16, 0.8, 0xffb89aff_u32 as i32, 4., 0.);
                }
                i += 1;
                n += 1;
            }
        }
    }
    /// Goes up like smoke, and leaves nothing.
    pub fn fade(&self) {
        for i in 0..30 {
            self.g.fx.add(Fx::STAR, self.m.x() + self.rnd.next_gaussian() * 0.4, self.m.y() + self.rnd.next_double() * 1.8, self.m.z()
                + self.rnd.next_gaussian() * 0.4, 0., 1.4, 0., 0.16, 1.2, 0xff9adcff_u32 as i32, 4., -0.4, 1.);
        }
        self.g.sound.at(&s!("wraith"), self.m.x(), self.m.y() + 1., self.m.z(), 0.6, 1.5);
        self.m.set_y(-500.);
        self.set_dead(true);
        self.set_die_age(self.rest() + 3.);
    }
    /// Ogres take meat, dragons take gold.
    pub fn gift(&self, p: &Ref<Actor>) -> bool {
        let mut best: Ref<game::Drop> = Ref::NULL;
        let mut b: f64 = 13.;
        for d in self.g.drops.look() {
            let id: i32 = d.s.peek().id.get();
            let want: bool = if self.kind.get() == actor::Kind::OGRE { Meat::set_raw(id) || Meat::roasted(id) || id == Items::STEW || id == Items::PIE } else {
                id == Items::PESO && d.s.peek().n.get() >= 20 || id == Items::GOLD_BAR || id == Items::DIAMOND_GEM || id == Items::RUBY_GEM
                    || id == Blocks::M_GOLD || id == Blocks::M_DIAMOND
            };
            if !want { continue; }
            let q: f64 = hypot(d.x() - self.m.x(), d.z() - self.m.z()) + (d.y() - self.m.y()).abs();
            if q < b {
                b = q;
                best = d.clone();
            }
        }
        if best.is_null() { return false; }
        if self.kind.get() == actor::Kind::OGRE {
            self.asleep.set(false);
            self.set_target(&Ref::NULL);
            self.set_last(&Ref::NULL);
            self.set_goal(b);
            self.set_pause(0.);
            self.set_tx(best.x());
            self.set_tz(best.z());
            if b > 1.5 + self.m.w() { return true; }
            self.g.sound.at(&s!("eat"), self.m.x(), self.m.y() + 1.5, self.m.z(), 1., 0.5);
            if best.s.peek().n.dec() - 1 <= 0 { self.g.drops.remove(&best); }
            if self.given.inc() + 1 >= 2 {
                self.calm_for.set(420.);
                self.given.set(0);
                if self.dist(p) < 30. {
                    self.g.toast(&s!("The ogre pats its belly. It has nothing against you any more"));
                    self.g.player.peek().growth.gain(12.);
                }
            }
            return true;
        }
        if self.aloft.get() || self.fire.get() >= 0. { return false; }
        let id: i32 = best.s.peek().id.get();
        self.given.add(if id == Items::PESO { best.s.peek().n.get() } else if id == Blocks::M_DIAMOND { 900 } else if id == Items::DIAMOND_GEM { 150 * best.s.peek().n.get() } else if id == Blocks::M_GOLD { 400 } else if id == Items::GOLD_BAR { 60 * best.s.peek().n.get() } else { 70 * best.s.peek().n.get() });
        self.g.drops.remove(&best);
        self.g.fx.burst(Fx::STAR, 18, best.x(), best.y() + 0.3, best.z(), 0.3, 2., 0.2, 0.7, 0xffffe08a_u32 as i32, 5., 0.);
        self.g.sound.at(&s!("coin"), best.x(), best.y(), best.z(), 0.8, 0.7);
        if self.given.get() < 500 {
            if self.dist(p) < 30. {
                self.g.toast(&cat!(self.name.get(), " looks at the gold, and waits for more (", self.given.get(), " of 500)"));
            }
            return true;
        }
        self.given.set(0);
        self.calm_for.set(1200.);
        self.set_target(&Ref::NULL);
        self.set_last(&Ref::NULL);
        self.asleep.set(false);
        if self.dist(p) < 40. {
            self.g.toast(&cat!(self.name.get(), " accepts your tribute and lays a scale before you"));
            self.g.drop_(&items::Stack::new_2(Items::DRAGONSCALE, 2 + self.rnd.next_int_below(3)), self.m.x() + self.yaw().sin() * 2., self.m.y() + 1.,
                self.m.z() + self.yaw().cos() * 2., 0., 3., 0.);
            self.g.sound.at(&s!("dragon"), self.m.x(), self.m.y() + 2., self.m.z(), 0.6, 0.8);
            self.g.goal(&s!("tribute"));
            self.g.player.peek().growth.gain(120.);
        }
        true
    }
    pub fn update_own(&self, dt: f64) {
        if self.dead() { return; }
        self.calm_for.sub(dt);
        self.fire_cool.sub(dt);
        self.sky_cool.sub(dt);
        self.charge_cool.sub(dt);
        self.spit.sub(dt);
        self.brood.sub(dt);
        self.roar.sub(dt);
        self.c(dt);
        if self.kind.get() == actor::Kind::TROLL && !self.stone.get() && self.burning() <= 0. {
            self.mend_t.sub(dt);
            if self.mend_t.get() <= 0. {
                self.mend_t.set(0.5);
                if self.hp() < self.max() && self.hurt_by() > 1. {
                    self.set_hp(min(self.max(), self.hp() + self.max() * 0.025));
                    self.g.fx.add(Fx::STAR, self.m.x() + self.rnd.next_gaussian() * self.m.w(), self.m.y() + self.rnd.next_double() * self.m.h(), self.m.z()
                        + self.rnd.next_gaussian() * self.m.w(), 0., 0.8, 0., 0.12, 0.8, 0xff8af070_u32 as i32, 3., -0.3, 1.);
                }
            }
        } else { self.mend_t.set(4.); }
        if self.kind.get() == actor::Kind::SALT && self.m.wet() > 0.5 && self.hp() < self.max() && self.hurt_by() > 2. { self.set_hp(min(self.max(), self.hp()
            + self.max() * 0.03 * dt)); }
        if self.kind.get() == actor::Kind::HYDRA { self.set_heads(dt); }
        if self.kind.get() == actor::Kind::BASILISK { self.stare(dt); }
        if self.tongue.get() > 0. { self.lash(dt); }
        if self.kind.get() == actor::Kind::MOON && (self.g.sky.day.get() as f64) < 0.5 {
            self.g.light(self.m.x(), self.m.y() + 0.6 * self.m.h(), self.m.z(), 0.35, 0.5, 0.45, 6.);
            if self.rnd.next_double() < dt * 5. {
                self.g.fx.add(Fx::STAR, self.m.x() + self.rnd.next_gaussian() * 0.5, self.m.y() + self.rnd.next_double() * self.m.h(), self.m.z()
                    + self.rnd.next_gaussian() * 0.5, 0., -0.25, 0., 0.07, 1.4, 0xffc8f0d8_u32 as i32, 4., 0., 0.5);
            }
            if self.hp() < self.max() && self.target().is_null() { self.set_hp(min(self.max(), self.hp() + self.max() * 0.01 * dt)); }
        }
        if self.kind.get() == actor::Kind::WAX {
            let y: f64 = self.m.y() + self.m.h() * 0.97;
            self.g.light(self.m.x(), y, self.m.z(), 2.6, 1.7, 0.7, 11.);
            if self.rnd.next_double() < dt * 20. {
                self.g.fx.add(Fx::SPARK, self.m.x() + self.rnd.next_gaussian() * 0.02, y, self.m.z() + self.rnd.next_gaussian() * 0.02, 0., 0.5, 0., 0.06, 0.3,
                    0xffffb050_u32 as i32, 6., -1., 0.);
            }
            if self.burning() > 0. && self.rnd.next_double() < dt * 10. {
                self.g.fx.add(Fx::CHUNK, self.m.x() + self.rnd.next_gaussian() * 0.2, self.m.y() + 1., self.m.z() + self.rnd.next_gaussian() * 0.2, 0., 0., 0.,
                    0.05, 0.6, 0xfff0d890_u32 as i32, 0., 8., 0.);
            }
        }
        if self.kind.get() == actor::Kind::WRAITH && self.rnd.next_double() < dt * 12. {
            self.g.fx.add(self.g.fx.or(&s!("Shadow"), Fx::PUFF), self.m.x() + self.rnd.next_gaussian() * 0.3, self.m.y() + 0.15 + self.rnd.next_double() * 0.3,
                self.m.z() + self.rnd.next_gaussian() * 0.3, 0., 0.15, 0., 0.35, 1.2, 0x50404a70, 0., -0.05, 0.);
        }
        self.grey.add(((if self.stone.get() { 1 } else { 0 }) as f64 - self.grey.get()) * min(1., dt * 3.));
        self.tint_a.set(Fiend::mix(self.skin1.get(), 0x9a9a94, self.grey.get()) | (if self.grey.get() > 0.3 { 0xfd000000_u32 as i32 } else { 0 }));
        self.tint_b.set(Fiend::mix(self.skin2.get(), 0x8a8a86, self.grey.get()) | (if self.grey.get() > 0.3 { 0xfd000000_u32 as i32 } else { 0 }));
        if self.asleep.get() {
            if self.rnd.next_double() < dt * 0.7 {
                self.g.fx.add(self.g.fx.or(&s!("Sleep"), Fx::PUFF), self.m.x() + self.yaw().sin() * self.m.w() * 1.6, self.m.y() + 0.4, self.m.z()
                    + self.yaw().cos() * self.m.w() * 1.6, 0., 0.4, 0., 0.25, 1.4, 0x60e0e0e0, 0., -0.1, 0.);
            }
        }
        self.sup().update_own(dt);
        if self.kind.get() == actor::Kind::DRAGON { self.flames(dt); }
        if self.kind.get() == actor::Kind::QUEEN && !self.target().is_null() && !self.dead() { self.lay(); }
    }
    pub fn c(&self, dt: f64) {
        if self.c.peek().is_null() { return; }
        if self.c.peek().attack.get() >= 0. {
            self.c.peek().attack.add(dt);
            if self.c.peek().attack.get() > 0.95 { self.c.peek().attack.set(-1.); }
        }
        if self.c.peek().hurt.get() >= 0. {
            self.c.peek().hurt.add(dt);
            if self.c.peek().hurt.get() > 0.35 { self.c.peek().hurt.set(-1.); }
        }
        if self.hurt_by() < dt * 1.5 { self.c.peek().hurt.set(0.); }
        let want: f64 = (if !self.target().is_null() && self.dist(&self.target()) < 7. && self.c.peek().attack.get() < 0.
            && self.cool() > 0.4 { 1 } else { 0 }) as f64;
        self.c.peek().rear.add(((if self.kind.get() == actor::Kind::WEAVER || self.kind.get() == actor::Kind::WIDOW { want * 0.8 } else { want * 0.3 }) - self.c.peek().rear.get()) * min(1., dt * 5.));
        if !self.target().is_null() {
            let a: f64 = Actor::wrap(self.yaw_to(self.target().m.x(), self.target().m.z()) - self.yaw());
            self.c.peek().look.add((max(-1., min(1., a)) - self.c.peek().look.get()) * min(1., dt * 6.));
        }
    }
    pub fn mix(a: i32, b: i32, t: f64) -> i32 {
        let mut r: i32 = 0;
        for s in (0..24).step_by(8) { r |= (((a >> s & 255) as f64 * (1. - t) + (b >> s & 255) as f64 * t) as i32) << s; }
        r
    }
    // ------------------------------------------------------------ where it goes
    pub fn intent_own(&self, dt: f64, run: f64) -> Arr<f64> {
        let still: Arr<f64> = arr![0., 0., f64::NAN];
        if self.stone.get() || self.asleep.get() || self.roar.get() > 0. {
            if self.roar.get() > 0. && !self.target().is_null() { still.set(2, self.yaw_to(self.target().m.x(), self.target().m.z())); }
            return still;
        }
        if self.target().is_null() && self.kind.get() == actor::Kind::DRAGON {
            if self.aloft.get() && self.sky.get() < 0. {
                self.cruise.set(self.floor());
                if self.m.y() - self.floor() < 0.6 { self.land(); }
            }
            if !self.bed.peek().is_null() {
                let dx: f64 = self.hx() - self.m.x();
                let dz: f64 = self.hz() - self.m.z();
                let d: f64 = hypot(dx, dz);
                if d < 1.5 { return still; }
                return arr![dx / d * self.kind.get().walk.get() * 2., dz / d * self.kind.get().walk.get() * 2., f64::NAN];
            }
            return still;
        }
        self.sup().intent_own(dt, run)
    }
    pub fn floor(&self) -> f64 {
        let f: f64 = self.g.world.peek().floor(self.m.x(), self.m.y() + 1., self.m.z());
        if f < 0. { self.m.y() } else { f }
    }
    pub fn land(&self) {
        self.aloft.set(false);
        self.sky.set(-1.);
        self.sky_cool.set(13. + self.rnd.next_double() * 8.);
        self.g.shake(0.5 * max(0., 1. - self.dist(&self.g.player.peek().a) / 40.));
        self.g.sound.at(&s!("bigswing"), self.m.x(), self.m.y(), self.m.z(), 1., 0.5);
        self.g.fx.burst(Fx::PUFF, 22, self.m.x(), self.m.y() + 0.2, self.m.z(), 1.4, 4., 0.7, 0.9, 0x90d8ccb0_u32 as i32, 0., -0.2);
    }
    pub fn fight_own(&self, dt: f64, mut run: f64) -> Arr<f64> {
        let o: Ref<Actor> = self.target();
        let dx: f64 = o.m.x() - self.m.x();
        let dz: f64 = o.m.z() - self.m.z();
        let d: f64 = hypot(dx, dz) + 1e-6;
        let ux: f64 = dx / d;
        let uz: f64 = dz / d;
        let face: f64 = dx.atan2(dz);
        let gap: f64 = d - o.m.w() - self.m.w();
        let r: Arr<f64> = arr![0., 0., face];
        match self.kind.get() {
            actor::Kind::BULL => {
                if self.rush(dt, &r, &o, d, ux, uz, gap, run) { return r; }
            }
            actor::Kind::WRAITH => {
                if gap < 2.2 && o == self.g.player.peek().a && self.rnd.next_double() < dt * 1.2 {
                    self.g.player.peek().mana.set(max(0., self.g.player.peek().mana.get() - 4.));
                    self.g.fx.add(Fx::STAR, o.m.x(), o.m.y() + 1., o.m.z(), -ux * 2., 0.5, -uz * 2., 0.16, 0.7, 0xff70a8ff_u32 as i32, 5., 0., 0.);
                }
                if self.lamps() > 0.55 { run *= 0.6; }
            }
            actor::Kind::BARROW => {
                if self.rush(dt, &r, &o, d, ux, uz, gap, run) { return r; }
            }
            actor::Kind::COLOSSUS => {
                if self.charge_cool.get() < 0. && gap < 5. && self.f.peek().attack.peek().is_null() && self.stun() <= 0. {
                    self.charge_cool.set(7. + self.rnd.next_double() * 3.);
                    self.f.peek().press(2);
                    self.g.sound.at(&s!("creak"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.5);
                    self.g.later(0.75, &{
                        let this = me(self);
                        fun!(move || {
                            if this.dead() || this.stun() > 0. { return; }
                            this.g.shake(0.7);
                            this.g.sound.at(&s!("crumble"), this.m.x(), this.m.y(), this.m.z(), 1., 0.6);
                            for i in 0..40 {
                                let a: f64 = i as f64 * 0.157;
                                let l: f64 = 1.5 + this.rnd.next_double() * 4.;
                                this.g.fx.add(Fx::CHUNK, this.m.x() + a.sin() * l, this.m.y() + 0.1, this.m.z() + a.cos() * l, 0., 3.
                                    + this.rnd.next_double() * 3., 0., 0.10, 0.9, 0xff6a5438_u32 as i32, 0., 10., 0.5);
                            }
                            if !this.target().is_null() && this.dist(&this.target()) < 6.2 && this.target().m.y() - this.m.y() < 1.2
                                && (this.target().f.peek().is_null() || this.target().f.peek().safe.get() <= 0.) {
                                let l: f64 = hypot(this.target().m.x() - this.m.x(), this.target().m.z() - this.m.z()) + 1e-6;
                                this.bump(&this.target(), (this.target().m.x() - this.m.x()) / l, (this.target().m.z() - this.m.z()) / l, 4.);
                                this.target().set_webbed(max(this.target().webbed(), 1.1));
                            }
                        })
                    });
                    return r;
                }
            }
            actor::Kind::GUTTER => {
                if gap < 0.8 && o == self.g.player.peek().a && self.stolen.get() == 0 && self.stun() <= 0.
                    && self.rnd.next_double() < dt * 0.7 { self.harmed(&o, 0.); }
            }
            actor::Kind::HAG => {
                if self.charge_cool.get() < 0. && gap > 0.4 && gap < 13. && self.stun() <= 0. && self.f.peek().attack.peek().is_null() && self.sees(&o, 16.) {
                    self.charge_cool.set(5. + self.rnd.next_double() * 4.);
                    self.f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().ALL, 1.);
                    self.snare(&o, 0.8, 0xff4a6a30_u32 as i32, 3.);
                    return r;
                }
            }
            actor::Kind::SEXTON => {
                if self.charge_cool.get() < 0. && gap > 1. && gap < 9. && self.stun() <= 0. && self.f.peek().attack.peek().is_null() && self.sees(&o, 14.) {
                    self.charge_cool.set(8. + self.rnd.next_double() * 4.);
                    self.f.peek().press(2);
                    self.snare(&o, 0.7, 0xff5a4a3a_u32 as i32, 2.);
                    return r;
                }
            }
            actor::Kind::TOLLKEEPER => {
                if self.charge_cool.get() < 0. && gap < 14. && self.f.peek().attack.peek().is_null() && self.stun() <= 0. {
                    self.charge_cool.set(16. + self.rnd.next_double() * 6.);
                    self.g.sound.at(&s!("bell"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.7);
                    self.g.shake(0.2);
                    for i in 0..28 {
                        let a: f64 = i as f64 * 0.2244;
                        self.g.fx.add(Fx::STAR, self.m.x(), self.m.y() + self.m.h() * 0.9, self.m.z(), a.sin() * 6., 0., a.cos() * 6., 0.2, 0.8,
                            0xffffb860_u32 as i32, 4., 0., 0.);
                    }
                    if o == self.g.player.peek().a && self.g.done.add(s!("toll")) { self.g.toast(&s!("It asks for a toll. Throw down 10 pesoGems, or fight")); }
                    self.raise(3);
                }
            }
            actor::Kind::LICH => {
                if self.brood.get() < 0. && self.hp() < self.max() * 0.8 {
                    self.brood.set(15. + self.rnd.next_double() * 6.);
                    self.f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().ALL, 1.);
                    self.g.sound.at(&s!("wraith"), self.m.x(), self.m.y() + 1.5, self.m.z(), 1., 0.6);
                    self.g.later(0.6, &{
                        let this = me(self);
                        fun!(move || {
                            if !this.dead() { this.raise(4); }
                        })
                    });
                    return r;
                }
                let w: f64 = if d < 5. { -run * 0.8 } else if d > 12. { run * 0.8 } else { 0. };
                let st: f64 = if d < 14. { self.kind.get().walk.get() * self.side() as f64 } else { 0. };
                if gap > 1.6 {
                    let c: Arr<f64> = self.sup().fight_own(dt, run);
                    if d < 14. {
                        c.set(0, ux * w + uz * st);
                        c.set(1, uz * w - ux * st);
                    }
                    return c;
                }
            }
            actor::Kind::GARGOYLE | actor::Kind::DRAKE | actor::Kind::MANTICORE => { return self.swoop(dt, &r, &o, d, ux, uz, gap, run); }
            actor::Kind::SALT => {
                if self.charge_cool.get() < 0. && gap > 2.2 && gap < 9. && self.stun() <= 0. && self.f.peek().attack.peek().is_null() && self.sees(&o, 12.) {
                    self.charge_cool.set(6. + self.rnd.next_double() * 4.);
                    self.f.peek().press(2);
                    self.g.sound.at(&s!("clang"), self.m.x(), self.m.y() + 1., self.m.z(), 0.8, 0.6);
                    self.reel(&o, 0.55, 0xff8a9a98_u32 as i32, 1.);
                    return r;
                }
            }
            actor::Kind::TOAD => {
                if self.tongue.get() > 0. { return r; }
                if self.charge_cool.get() < 0. && gap > 1.4 && gap < 7.5 && self.m.ground() && self.stun() <= 0. && self.sees(&o, 10.) {
                    self.charge_cool.set(5. + self.rnd.next_double() * 3.);
                    self.q.peek().kind.set(0);
                    self.q.peek().attack.set(0.);
                    self.g.sound.at(&s!("blob"), self.m.x(), self.m.y() + 0.6, self.m.z(), 1., 0.5);
                    self.reel(&o, 0.30, 0xffd86a7a_u32 as i32, 0.8);
                    return r;
                }
                if self.m.ground() && gap > 3. && self.cool() > -0.5 && self.rnd.next_double() < dt * 2.5 {
                    self.m.set_vy(5.6);
                    self.m.set_vx(ux * run * 1.3);
                    self.m.set_vz(uz * run * 1.3);
                    self.m.set_ground(false);
                }
            }
            actor::Kind::HYDRA => { self.bites(dt, &o, ux, uz, face, gap); }
            actor::Kind::MOON => { return self.flutter(dt, &r, &o, d, ux, uz, gap, run); }
            actor::Kind::WEAVER | actor::Kind::WIDOW | actor::Kind::SKITTER | actor::Kind::QUEEN | actor::Kind::MIMIC => { return self.crawl_9(dt, &r, &o, d,
                ux, uz, face, gap, run); }
            actor::Kind::DRAGON => { return self.rage(dt, &r, &o, d, ux, uz, face, gap, run); }
            _ => {}
        }
        self.sup().fight_own(dt, run)
    }
    /// A minotaur lowers its head and runs in a straight line. If it hits a wall, it needs a moment.
    pub fn rush(&self, dt: f64, r: &Arr<f64>, o: &Ref<Actor>, d: f64, ux: f64, uz: f64, gap: f64, run: f64) -> bool {
        if self.charge.get() < 0. {
            if self.charge_cool.get() > 0. || gap < 4. || gap > 17. || !self.f.peek().is_null() && !self.f.peek().attack.peek().is_null()
                || !self.q.peek().is_null() && self.q.peek().attack.get() >= 0. || self.stun() > 0. || !self.sees(o, 20.) { return false; }
            self.charge.set(0.);
            self.bitten.set(false);
            self.g.sound.at(&(if self.kind.get() == actor::Kind::BARROW { s!("boar") } else { s!("bull") }), self.m.x(), self.m.y() + 1.6, self.m.z(), 1., 0.8);
            return true;
        }
        self.charge.add(dt);
        if self.charge.get() < 0.75 {
            self.cx.set(ux);
            self.cz.set(uz);
            if self.rnd.next_double() < dt * 14. {
                self.g.fx.burst(Fx::PUFF, 2, self.m.x() - ux * 0.3, self.m.y() + 0.1, self.m.z() - uz * 0.3, 0.1, 1., 0.3, 0.5, 0x90c8b898_u32 as i32, 0., 0.);
            }
            return true;
        }
        r.set(0, self.cx.get() * run * 1.75);
        r.set(1, self.cz.get() * run * 1.75);
        r.set(2, self.cx.get().atan2(self.cz.get()));
        if !self.bitten.get() && gap < 0.55 && (o.m.y() - self.m.y()).abs() < 1.8 {
            self.bitten.set(true);
            self.bump(o, self.cx.get(), self.cz.get(), 11.);
        }
        if self.rnd.next_double() < dt * 20. {
            self.g.fx.burst(Fx::PUFF, 1, self.m.x(), self.m.y() + 0.1, self.m.z(), 0.2, 0.8, 0.35, 0.5, 0x80c8b898_u32 as i32, 0., 0.);
        }
        let hit: bool = self.charge.get() > 0.95 && self.m.wall() && hypot(self.m.vx(), self.m.vz()) < run * 0.7;
        if hit {
            self.stagger(2.6);
            self.g.shake(0.5);
            self.g.sound.at(&s!("crumble"), self.m.x(), self.m.y() + 1., self.m.z(), 1., 1.);
            self.g.fx.burst(Fx::CHUNK, 26, self.m.x() + self.cx.get(), self.m.y() + 1.4, self.m.z() + self.cz.get(), 0.4, 4., 0.08, 0.8, 0xff9a968e_u32 as i32,
                0., 10.);
            if self.dist(&self.g.player.peek().a) < 20. { self.g.hud.word(&s!("It is stunned")); }
        }
        if hit || self.charge.get() > 2.6 || self.bitten.get() && self.charge.get() > 1.6 {
            self.charge.set(-1.);
            self.charge_cool.set(5. + self.rnd.next_double() * 3.);
        }
        true
    }
    /// Gargoyles drop on people from the air, strike, and climb again.
    pub fn swoop(&self, dt: f64, r: &Arr<f64>, o: &Ref<Actor>, d: f64, ux: f64, uz: f64, gap: f64, run: f64) -> Arr<f64> {
        if !self.aloft.get() && self.sky_cool.get() < 0. && (gap > 3. || self.sky_cool.get() < -3.)
            && (if !self.f.peek().is_null() { self.f.peek().attack.peek().is_null() } else { self.q.peek().attack.get() < 0. }) {
            self.aloft.set(true);
            self.sky.set(2.2 + self.rnd.next_double() * 1.6);
            self.m.set_vy(6.);
            self.g.sound.at(&s!("flap"), self.m.x(), self.m.y() + 1., self.m.z(), 0.8, 1.);
        }
        if self.aloft.get() {
            self.sky.sub(dt);
            if self.sky.get() > 0. {
                self.cruise.set(o.m.y() + 5.5);
                let k: f64 = if gap > 5. { run * 1.1 } else { run * 0.5 };
                r.set(0, (ux + uz * 0.8 * self.side() as f64) * k);
                r.set(1, (uz - ux * 0.8 * self.side() as f64) * k);
                return r.clone();
            }
            self.cruise.set(o.m.y() + 0.4);
            r.set(0, ux * run * 1.7);
            r.set(1, uz * run * 1.7);
            if gap < 1. && (self.m.y() - o.m.y()).abs() < 1.8 {
                self.aloft.set(false);
                self.sky_cool.set(5. + self.rnd.next_double() * 5.);
                self.bump(o, ux, uz, 6.);
            } else if self.sky.get() < -2.5 {
                self.aloft.set(false);
                self.sky_cool.set(4.);
            }
            return r.clone();
        }
        self.sup().fight_own(dt, run)
    }
    /// Something long shoots out and pulls whoever does not step aside.
    pub fn reel(&self, o: &Ref<Actor>, wait: f64, color: i32, wide: f64) {
        self.g.later(wait, &{
            let o = o.clone();
            let this = me(self);
            fun!(move || {
                if this.dead() || this.stun() > 0. || o.dead() || !o.reachable_from(this.up_to::<Actor>()) { return; }
                let x: f64 = this.yaw().sin();
                let z: f64 = this.yaw().cos();
                let dx: f64 = o.m.x() - this.m.x();
                let dz: f64 = o.m.z() - this.m.z();
                let on: f64 = dx * x + dz * z;
                let off: f64 = (dx * z - dz * x).abs();
                this.rope_color.set(color);
                this.tongue.set(0.45);
                this.caught.set(Ref::NULL);
                this.g.sound.at(&s!("whip"), this.m.x(), this.m.y() + 1., this.m.z(), 0.8, 0.9);
                if on < 0. || on > 10. || off > wide || (o.m.y() - this.m.y()).abs() > 2.5 { return; }
                if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
                    this.g.dodged(&o, this.up_to::<Actor>());
                    return;
                }
                this.caught.set(o.clone());
                this.bump(&o, -x, -z, 0.);
                if this.kind.get() == actor::Kind::TOAD { o.set_webbed(max(o.webbed(), 0.5)); }
            })
        });
    }
    pub fn lash(&self, dt: f64) {
        self.tongue.sub(dt);
        let y: f64 = self.m.y() + self.m.h() * 0.7;
        let far: f64 = if !self.caught.peek().is_null() { hypot(self.caught.peek().m.x() - self.m.x(),
            self.caught.peek().m.z() - self.m.z()) } else { 6. * (max(0., self.tongue.get()) / 0.45 * PI).sin() };
        let a: f64 = if !self.caught.peek().is_null() { self.yaw_to(self.caught.peek().m.x(), self.caught.peek().m.z()) } else { self.yaw() };
        let ty: f64 = if !self.caught.peek().is_null() { self.caught.peek().m.y() + 1. } else { y };
        for i in 1..14 {
            let k: f64 = i as f64 / 13.;
            self.g.fx.add(Fx::CHUNK, self.m.x() + a.sin() * far * k, y + (ty - y) * k, self.m.z() + a.cos() * far * k, 0., 0., 0., 0.07, 0.06,
                self.rope_color.get(), 0., 0., 0.);
        }
        if !self.caught.peek().is_null() {
            if far < 1. + self.m.w() + self.caught.peek().m.w() || self.caught.peek().dead() {
                self.caught.set(Ref::NULL);
                return;
            }
            let k: f64 = min(1., dt * 9.);
            self.caught.peek().m.set_vx(self.caught.peek().m.vx() + (-a.sin() * 9. - self.caught.peek().m.vx()) * k);
            self.caught.peek().m.set_vz(self.caught.peek().m.vz() + (-a.cos() * 9. - self.caught.peek().m.vz()) * k);
        }
    }
    /// Whoever looks a basilisk in the eye grows stiff; its own reflection does the same to it.
    pub fn stare(&self, dt: f64) {
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        if self.target() != p || !self.can_attack_hero() || self.asleep.get() || p.dead() || self.stun() > 0. || self.dist(&p) > 13.
            || Actor::wrap(self.yaw_to(p.m.x(), p.m.z()) - self.yaw()).cos() < 0.7 || !self.sees(&p, 13.) {
            self.gaze.set(max(0., self.gaze.get() - dt));
            return;
        }
        let e: Arr<f64> = arr![self.m.x(), self.m.y() + self.m.h() * 0.75, self.m.z()];
        let shield: bool = p.f.peek().guard.get() && p.f.peek().shield.get() && Actor::wrap(p.yaw_to(self.m.x(), self.m.z()) - p.yaw()).cos() > 0.5;
        if shield {
            self.gaze.add(dt * 1.2);
            if self.gaze.get() > 1. {
                self.gaze.set(-4.);
                self.stagger(3.2);
                self.g.fx.burst(Fx::STAR, 20, e[0], e[1], e[2], 0.3, 2., 0.14, 0.8, 0xffa8ffe0_u32 as i32, 5., 0.);
                self.g.hud.word(&s!("It sees itself"));
            }
            return;
        }
        let a: f64 = self.g.player.peek().yaw.get();
        let c: f64 = Actor::wrap((self.m.x() - p.m.x()).atan2(p.m.z() - self.m.z()) - a).cos();
        let met: bool = c > 0.90;
        self.gaze.set(if met { self.gaze.get() + dt } else { max(min(self.gaze.get(), 0.), self.gaze.get() - dt * 1.5) });
        if self.gaze.get() > 0.3 && self.g.done.add(s!("basilisk")) { self.g.toast(&s!("Do not look into its eyes. Turn away, or raise a shield")); }
        if self.gaze.get() > 0.2 && self.rnd.next_double() < dt * 16. {
            let k: f64 = self.rnd.next_double();
            self.g.fx.add(Fx::STAR, e[0] + (p.m.x() - e[0]) * k, e[1] + (p.m.y() + 1.5 - e[1]) * k, e[2] + (p.m.z() - e[2]) * k, 0., 0.1, 0., 0.09, 0.5,
                0xff9affc8_u32 as i32, 5., 0., 0.);
        }
        if self.gaze.get() > 1.9 {
            self.gaze.set(-2.5);
            p.set_webbed(max(p.webbed(), 2.4));
            self.g.sound.at(&s!("rock"), p.m.x(), p.m.y() + 1., p.m.z(), 1., 0.7);
            self.g.fx.burst(Fx::CHUNK, 24, p.m.x(), p.m.y() + 1., p.m.z(), 0.4, 1.5, 0.06, 0.8, 0xffb8c0b8_u32 as i32, 0., 8.);
            self.g.hud.word(&s!("You cannot move"));
        }
    }
    pub fn flank(&self, i: i32) -> i32 {
        let b: i32 = self.model.peek().rig.peek().find(&(if i == 0 { s!("sideL") } else { s!("sideR") }));
        for c in self.model.peek().rig.peek().cuts.look() {
            if c.bone.get() == b { return c.part.get(); }
        }
        -1
    }
    /// How many of its heads are still on.
    pub fn heads(&self) -> i32 {
        let mut n: i32 = 1;
        for i in 0..2 {
            if self.flank(i) >= 0 && self.mask() >> self.flank(i) & 1 != 0 { n += 1; }
        }
        n
    }
    /// The heads at the sides bite on their own.
    pub fn bites(&self, dt: f64, o: &Ref<Actor>, ux: f64, uz: f64, face: f64, gap: f64) {
        for i in 0..2 {
            self.head_cool.sub(i, dt);
            let p: i32 = self.flank(i);
            if p < 0 || self.mask() >> p & 1 == 0 || self.head_cool[i] > 0. || gap > 1.9 || self.stun() > 0.
                || Actor::wrap(face - self.yaw()).cos() < 0.1 { continue; }
            self.head_cool.set(i, 2.2 + self.rnd.next_double() * 1.8);
            let k: i32 = i;
            self.snap.set(i, 0.5);
            self.g.sound.at(&s!("hiss"), self.m.x(), self.m.y() + 1.6, self.m.z(), 0.8, 1.1);
            self.g.later(0.22, &{
                let o = o.clone();
                let this = me(self);
                fun!(move || {
                    if !this.dead() && this.stun() <= 0. && !o.dead() && this.dist(&o) - this.m.w() - o.m.w() < 2.1
                        && this.mask() >> this.flank(k) & 1 != 0 { this.bump(&o, ux, uz, 3.); }
                })
            });
        }
    }
    /// Loses a head with every third of its life, and grows it again unless the wound burns.
    pub fn set_heads(&self, dt: f64) {
        for i in 0..2 {
            self.snap.sub(i, dt);
            let p: i32 = self.flank(i);
            if p < 0 { continue; }
            let on: bool = self.mask() >> p & 1 != 0;
            if on && self.hp() < self.max() * (if i == 0 { 0.66 } else { 0.36 }) && self.hurt_by() < 0.5 && self.g.opt.dismember.get() {
                if !self.sever(p, &Ref::NULL).is_null() {
                    self.gone.set(i, 11.);
                    self.g.sound.at(&s!("dragon"), self.m.x(), self.m.y() + 2., self.m.z(), 0.8, 1.4);
                    if self.dist(&self.g.player.peek().a) < 24. { self.g.hud.word(&s!("One head less")); }
                }
            } else if !on {
                if self.burning() > 0. { self.gone.set(i, 1e9); }
                if self.gone[i] < 1e8 && self.gone.put(i, self.gone[i] - dt) < 0. {
                    self.set_mask(self.mask() | self.model.peek().rig.peek().subtree(p));
                    self.set_cuts(self.cuts() & !(1_i32 << p));
                    self.set_hp(min(self.max(), self.hp() + self.max() * 0.16));
                    self.g.fx.burst(Fx::STAR, 24, self.m.x(), self.m.y() + self.m.h(), self.m.z(), 0.5, 2., 0.16, 0.9, 0xffff6a7a_u32 as i32, 5., 0.);
                    self.g.sound.at(&s!("blob"), self.m.x(), self.m.y() + 1.5, self.m.z(), 1., 0.5);
                    if self.dist(&self.g.player.peek().a) < 30. {
                        self.g.hud.word(&s!("The head has grown back"));
                        if self.g.done.add(s!("hydra")) { self.g.toast(&s!("Its heads grow back. Fire closes the wound")); }
                    }
                }
            }
        }
    }
    /// Circles above people, lets dust rain on them, and drops down now and then.
    pub fn flutter(&self, dt: f64, r: &Arr<f64>, o: &Ref<Actor>, d: f64, ux: f64, uz: f64, gap: f64, run: f64) -> Arr<f64> {
        self.aloft.set(true);
        if self.dive.get() > 0. {
            self.dive.sub(dt);
            self.cruise.set(o.m.y() + 0.5);
            r.set(0, ux * run * 1.5);
            r.set(1, uz * run * 1.5);
            if gap < 0.5 && (self.m.y() - o.m.y()).abs() < 1.7 {
                self.dive.set(0.);
                self.bump(o, ux, uz, 4.);
            }
            return r.clone();
        }
        self.cruise.set(o.m.y() + 2.7 + (self.age() * 2.1).sin() * 0.4);
        if self.rnd.next_double() < dt * 0.3 { self.side_1(-self.side()); }
        let k: f64 = if gap > 4. { 1. } else if gap < 2.5 { -0.6 } else { 0. };
        r.set(0, (ux * k + uz * self.side() as f64) * run * 0.8);
        r.set(1, (uz * k - ux * self.side() as f64) * run * 0.8);
        if self.charge_cool.get() < 0. && d < 7. {
            self.charge_cool.set(6. + self.rnd.next_double() * 4.);
            let x: f64 = o.m.x();
            let y: f64 = o.m.y();
            let z: f64 = o.m.z();
            for i in 0..70 {
                let a: f64 = self.rnd.next_double() * 6.283;
                let l: f64 = self.rnd.next_double().sqrt() * 2.6;
                self.g.fx.add(Fx::STAR, x + a.sin() * l, y + 2.6 + self.rnd.next_double(), z + a.cos() * l, 0., -0.8, 0., 0.11, 2.6, 0xffd8c8ff_u32 as i32, 4.,
                    0., 0.3);
            }
            self.g.sound.at(&s!("clink"), x, y + 2., z, 0.5, 0.6);
            self.g.later(1.1, &{
                let o = o.clone();
                let this = me(self);
                fun!(move || { this.dust(&o, x, y, z); })
            });
            self.g.later(1.9, &{
                let o = o.clone();
                let this = me(self);
                fun!(move || { this.dust(&o, x, y, z); })
            });
        } else if self.cool() < 0. && gap < 5. {
            self.set_cool(3. + self.rnd.next_double() * 2.);
            self.dive.set(1.3);
        }
        r.clone()
    }
    pub fn dust(&self, o: &Ref<Actor>, x: f64, y: f64, z: f64) {
        if self.dead() || o.dead() || *o == self.g.player.peek().a && !self.can_attack_hero() || hypot(o.m.x() - x, o.m.z() - z) > 2.6
            || (o.m.y() - y).abs() > 2.5 { return; }
        o.set_webbed(max(o.webbed(), 1.));
        if *o == self.g.player.peek().a {
            self.g.player.peek().mana.set(max(0., self.g.player.peek().mana.get() - 10.));
            if self.g.done.add(s!("dust")) { self.g.toast(&s!("The dust makes you drowsy. Get out of it")); }
        }
    }
    /// Everything with many legs, and the mimic.
    pub fn crawl_9(&self, dt: f64, r: &Arr<f64>, o: &Ref<Actor>, d: f64, ux: f64, uz: f64, face: f64, gap: f64, run: f64) -> Arr<f64> {
        let reach: f64 = (if self.kind.get() == actor::Kind::QUEEN { 1.5 } else if self.kind.get() == actor::Kind::WEAVER { 1.1 } else if self.kind.get() == actor::Kind::WIDOW { 1.4 } else { 0.8 }) * self.scale();
        if self.c.peek().attack.get() >= 0. {
            if self.c.peek().kind.get() == 1 {
                if self.c.peek().attack.get() > 0.34 && !self.bitten.get() {
                    self.bitten.set(true);
                    self.web(o, d);
                }
                return r.clone();
            }
            if self.c.peek().attack.get() > 0.28 && self.c.peek().attack.get() < 0.40 && !self.bitten.get() && gap < reach
                && (o.m.y() - self.m.y()).abs() < 1.6 && Actor::wrap(face - self.yaw()).cos() > 0.4 {
                self.bitten.set(true);
                self.bump(o, ux, uz, (if self.kind.get() == actor::Kind::QUEEN { 8 } else { 4 }) as f64);
                if self.kind.get() == actor::Kind::WEAVER && !o.f.peek().is_null() && o.f.peek().safe.get() <= 0. { o.venom(me(self).up_to::<Actor>(), 5.); }
                if self.kind.get() == actor::Kind::MIMIC && *o == self.g.player.peek().a { o.set_webbed(max(o.webbed(), 0.8)); }
            }
            let k: f64 = if self.c.peek().attack.get() > 0.16 && self.c.peek().attack.get() < 0.40 { run * 1.1 } else { 0. };
            r.set(0, self.yaw().sin() * k);
            r.set(1, self.yaw().cos() * k);
            return r.clone();
        }
        if (self.kind.get() == actor::Kind::WEAVER || self.kind.get() == actor::Kind::WIDOW) && self.spit.get() < 0. && gap > 3. && gap < 15. && self.sees(o,
            18.) {
            self.spit.set(6. + self.rnd.next_double() * 4.);
            self.c.peek().kind.set(1);
            self.c.peek().attack.set(0.);
            self.bitten.set(false);
            self.g.sound.at(&s!("hiss"), self.m.x(), self.m.y() + 0.6, self.m.z(), 0.9, 0.9);
            return r.clone();
        }
        if self.cool() < 0. && gap < reach + 0.4 {
            self.c.peek().kind.set(0);
            self.c.peek().attack.set(0.);
            self.bitten.set(false);
            self.set_cool((if self.kind.get() == actor::Kind::SKITTER { 0.9 } else { 1.2 }) + self.rnd.next_double() * 1.1);
            self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + 0.6, self.m.z(), 0.9, 1.1);
            return r.clone();
        }
        let want: f64 = if self.cool() < 0.3 { 0. } else if self.kind.get() == actor::Kind::SKITTER { 0.8 } else { 2.2 };
        let sp: f64 = if gap > want + 0.6 { run } else if gap < want - 0.5 { -self.kind.get().walk.get() * 1.8 } else { 0. };
        let st: f64 = if self.cool() > 0.3 && gap < 5. { self.kind.get().walk.get() * 1.8 * self.side() as f64 } else { 0. };
        if self.rnd.next_double() < dt * 0.6 { self.side_1(-self.side()); }
        r.set(0, ux * sp + uz * st);
        r.set(1, uz * sp - ux * st);
        r.clone()
    }
    pub fn web(&self, o: &Ref<Actor>, d: f64) {
        let y: f64 = self.m.y() + self.m.h() * 0.8;
        let vy: f64 = (o.m.y() + 0.9 - y) / (d / 17.) + 9.8 * d / 34.;
        let u: Arr<f64> = arr![(o.m.x() - self.m.x()) / d, (o.m.z() - self.m.z()) / d];
        self.g.web(me(self).up_to::<Actor>(), self.m.x() + u[0] * 0.6, y, self.m.z() + u[1] * 0.6, u[0] * 17., vy, u[1] * 17.);
    }
    /// A queen calls new workers out of her eggs while she is in danger.
    pub fn lay(&self) {
        if self.brood.get() > 0. { return; }
        self.brood.set((if self.hp() < self.max() * 0.5 { 6 } else { 9 }) as f64 + self.rnd.next_double() * 3.);
        let mut n: i32 = 0;
        for o in self.g.mobs.look() {
            if o.kind.get() == actor::Kind::SKITTER && !o.dead() && o.dist(me(self).up_to::<Actor>()) < 30. { n += 1; }
        }
        if n > 7 { return; }
        self.g.sound.at(&s!("chitter"), self.m.x(), self.m.y() + 1., self.m.z(), 1., 0.6);
        for i in 0_i32..2 {
            let a: f64 = self.yaw() + PI + (i as f64 - 0.5) * 1.4;
            let x: f64 = self.m.x() + a.sin() * 2.6;
            let z: f64 = self.m.z() + a.cos() * 2.6;
            let y: f64 = self.g.world.peek().floor(x, self.m.y() + 1.5, z);
            if y < 0. || (y - self.m.y()).abs() > 3. { continue; }
            let s: Ref<Fiend> = Fiend::new(&self.g, actor::Kind::SKITTER, x, y + 0.1, z);
            if !s.m.free_3(x, y + 0.3, z) { continue; }
            s.set_target(&self.target());
            s.young.set(true);
            self.g.mobs.add(s.up_to::<Mob>().clone());
            self.g.fx.burst(Fx::CHUNK, 16, x, y + 0.4, z, 0.2, 3., 0.07, 0.7, 0xfff0e0b8_u32 as i32, 0., 9.);
            self.g.sound.at(&s!("blob"), x, y, z, 0.9, 0.7);
        }
    }
    // ------------------------------------------------------------ the dragon
    pub fn rage(&self, dt: f64, r: &Arr<f64>, o: &Ref<Actor>, d: f64, ux: f64, uz: f64, face: f64, gap: f64, run: f64) -> Arr<f64> {
        let furious: bool = self.hp() < self.max() * 0.45;
        if furious && !self.raging.get() {
            self.raging.set(true);
            self.g.hud.word(&cat!(self.name.get(), " is furious"));
            self.g.sound.at(&s!("dragon"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.85);
            self.sky_cool.set(0.);
        }
        if self.aloft.get() {
            self.sky.sub(dt);
            if self.sky.get() > 0. {
                self.cruise.set(max(o.m.y(), self.floor()) + 11.);
                let k: f64 = max(-1., min(1., (d - 15.) / 8.));
                r.set(0, (ux * k + uz * self.side() as f64) * run * 1.15);
                r.set(1, (uz * k - ux * self.side() as f64) * run * 1.15);
                let v: f64 = hypot(r[0], r[1]);
                r.set(2, if self.fire.get() >= 0. { face } else if v > 0.5 { r[0].atan2(r[1]) * 1. } else { face });
                if self.fire.get() < 0. && self.fire_cool.get() < 0. && d < 26. {
                    self.fire.set(0.);
                    self.fire_cool.set(3.4);
                }
                return r.clone();
            }
            self.cruise.set(self.floor());
            r.set(0, ux * run * 0.4);
            r.set(1, uz * run * 0.4);
            if self.m.y() - self.floor() < 0.7 || self.m.ground() {
                self.land();
                if gap < 5. {
                    self.g.magic.around(me(self).up_to::<Actor>(), self.m.x(), self.m.y() + 0.5, self.m.z(), 6., 7. * self.force(), 9., Spell::GALE);
                }
            }
            return r.clone();
        }
        if self.sky_cool.get() < 0. && self.fire.get() < 0. && self.q.peek().attack.get() < 0. && self.g.world.peek().light(self.m.x(), self.m.y() + 3.,
            self.m.z())[0] > 0.6 {
            self.aloft.set(true);
            self.sky.set((if furious { 13 } else { 9 }) as f64);
            self.m.set_vy(7.);
            self.m.set_ground(false);
            self.side_1(if self.rnd.next_boolean() { 1 } else { -1 });
            self.g.sound.at(&s!("flap"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.6);
            self.g.fx.burst(Fx::PUFF, 26, self.m.x(), self.m.y() + 0.2, self.m.z(), 1.6, 6., 0.6, 0.8, 0x90d8ccb0_u32 as i32, 0., -0.2);
            if gap < 4. {
                self.g.magic.around(me(self).up_to::<Actor>(), self.m.x(), self.m.y() + 0.5, self.m.z(), 5., 2., 8., Spell::GALE);
            }
            return r.clone();
        }
        if self.fire.get() >= 0. { return r.clone(); }
        if self.q.peek().attack.get() >= 0. {
            let at: f64 = Wild::lands(self.q.peek().kind.get());
            let tail: bool = self.q.peek().kind.get() == Wild::TAIL;
            if tail { self.q.peek().spin.set(0.); }
            if self.q.peek().attack.get() > at && self.q.peek().attack.get() < at + 0.12 && !self.bitten.get()
                && gap < (if self.q.peek().kind.get() == 2 { 2.4 } else { 2.9 }) && (o.m.y() - self.m.y()).abs() < 3. && (tail
                || Actor::wrap(face - self.yaw()).cos() > 0.3) {
                self.bitten.set(true);
                self.bump(o, ux, uz, (if self.q.peek().kind.get() == 2 || tail { 10 } else { 6 }) as f64);
                Wild::struck(me(self).up_to::<Mob>(), o, self.q.peek().kind.get(), ux, uz);
            }
            let k: f64 = if self.q.peek().attack.get() > 0.16 && self.q.peek().attack.get() < 0.40 { run * 0.7 } else { 0. };
            r.set(0, self.yaw().sin() * k);
            r.set(1, self.yaw().cos() * k);
            return r.clone();
        }
        if self.fire_cool.get() < 0. && gap > 1.5 && gap < 15. && Actor::wrap(face - self.yaw()).cos() > 0.7 {
            self.fire.set(0.);
            self.fire_cool.set((if furious { 4. } else { 6.5 }) + self.rnd.next_double() * 3.);
            return r.clone();
        }
        if self.cool() < 0. && gap < 3.2 && Actor::wrap(face - self.yaw()).cos() < 0.3 {
            self.q.peek().kind.set(Wild::TAIL);
            self.q.peek().attack.set(0.);
            self.bitten.set(false);
            self.set_cool(1.6 + self.rnd.next_double());
            return r.clone();
        }
        if self.cool() < 0. && gap < 2.6 && Actor::wrap(face - self.yaw()).cos() > 0.5 {
            self.q.peek().kind.set(if self.rnd.next_int_below(3) == 0 { 2 } else { 0 });
            self.q.peek().attack.set(0.);
            self.bitten.set(false);
            self.set_cool((if furious { 1. } else { 1.5 }) + self.rnd.next_double());
            self.g.sound.at(&s!("growl"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.5);
            return r.clone();
        }
        let want: f64 = if self.cool() < 0.5 { 1.2 } else { 4. };
        let sp: f64 = if gap > want + 1. { run * 0.62 } else if gap < want - 1.5 { -self.kind.get().walk.get() } else { 0. };
        r.set(0, ux * sp);
        r.set(1, uz * sp);
        r.clone()
    }
    /// From the jaws, in the direction of the head.
    pub fn mouth(&self) -> Arr<f64> {
        let h: i32 = self.model.peek().rig.peek().id(&s!("head"));
        let p: Arr<f64> = self.pose.peek().tip(h, self.model.peek().scale.get() * self.scale());
        let b: Arr<f64> = self.pose.peek().wp[h].clone();
        let x: f64 = p[0] - b[0];
        let y: f64 = p[1] - b[1];
        let z: f64 = p[2] - b[2];
        let l: f64 = (x * x + y * y + z * z).sqrt() + 1e-6;
        arr![p[0], p[1], p[2], x / l, y / l, z / l]
    }
    /// How wide the jaws stand open, 0 to 1.
    pub fn gape(&self) -> f64 {
        if self.roar.get() > 0. { min(1., self.roar.get() * 2.) } else if self.fire.get() >= 0. { min(1., self.fire.get() * 1.6) } else {
            (if self.kind.get() == actor::Kind::DRAGON && self.q.peek().attack.get() > 0.1 && self.q.peek().attack.get() < 0.3 { 1 } else { 0 }) as f64
        }
    }
    pub fn morph_pull(&self, victim: &Ref<Actor>) {
        self.caught.set(victim.clone());
        self.tongue.set(0.45);
        self.rope_color.set(if self.kind.get() == actor::Kind::TOAD { 0xffd86a7a_u32 as i32 } else { 0xff8a9a98_u32 as i32 });
    }
    pub fn morph_tick(&self, dt: f64) {
        if self.tongue.get() > 0. { self.lash(dt); }
        if self.kind.get() == actor::Kind::HYDRA {
            for i in 0..self.snap.len() { self.snap.sub(i, dt); }
        }
    }
    pub fn breathe_as_hero(&self, dt: f64, at: &Arr<f64>) {
        let a: Arr<f64> = self.mouth();
        let x: f64 = at[0] - a[0];
        let y: f64 = at[1] - a[1];
        let z: f64 = at[2] - a[2];
        let d: f64 = (x * x + y * y + z * z).sqrt() + 1e-6;
        self.fire.set(1.);
        self.stream(dt, &a, x / d, y / d, z / d, &self.g.player.peek().a);
    }
    pub fn close_jaws(&self) {
        self.fire.set(-1.);
        self.scorch.set(0.);
    }
    pub fn flames(&self, dt: f64) {
        if self.fire.get() < 0. { return; }
        let before: f64 = self.fire.get();
        self.fire.add(dt);
        let o: Ref<Actor> = self.target();
        if o.is_null() || self.stun() > 0. || self.fire.get() > 2.5 {
            self.fire.set(-1.);
            return;
        }
        let a: Arr<f64> = self.mouth();
        if self.fire.get() < 0.75 {
            if before == 0. || before < 0.02 { self.g.sound.at(&s!("fire"), a[0], a[1], a[2], 1., 0.5); }
            self.g.light(a[0], a[1], a[2], (self.breath.get().fire.get() >> 16 & 255) as f64 / 60. * self.fire.get(),
                (self.breath.get().fire.get() >> 8 & 255) as f64 / 60. * self.fire.get(), (self.breath.get().fire.get() & 255) as f64 / 60. * self.fire.get(),
                12.);
            for i in 0..2 {
                self.g.fx.add(Fx::SPARK, a[0] + self.rnd.next_gaussian() * 0.5, a[1] + self.rnd.next_gaussian() * 0.5, a[2] + self.rnd.next_gaussian() * 0.5,
                    0., 0., 0., 0.14, 0.3, self.breath.get().fire.get(), 6., 0., 0.);
            }
            return;
        }
        if before < 0.75 { self.g.sound.at(&s!("breath"), a[0], a[1], a[2], 1., 1.); }
        let e: Arr<f64> = o.mid();
        let mut x: f64 = e[0] - a[0];
        let mut y: f64 = e[1] - a[1];
        let mut z: f64 = e[2] - a[2];
        let l: f64 = (x * x + y * y + z * z).sqrt() + 1e-6;
        x /= l;
        y /= l;
        z /= l;
        if self.scorch.get() == 0. || before < 0.75 {
            self.cx.set(x);
            self.cz.set(z);
            self.dir_y.set(y);
        }
        let k: f64 = min(1., dt * 1.7);
        self.cx.add((x - self.cx.get()) * k);
        self.dir_y.add((y - self.dir_y.get()) * k);
        self.cz.add((z - self.cz.get()) * k);
        let n: f64 = (self.cx.get() * self.cx.get() + self.dir_y.get() * self.dir_y.get() + self.cz.get() * self.cz.get()).sqrt();
        let fx: f64 = self.cx.get() / n;
        let fy: f64 = self.dir_y.get() / n;
        let fz: f64 = self.cz.get() / n;
        // the stream follows slowly, so that running sideways helps
        self.stream(dt, &a, fx, fy, fz, me(self).up_to::<Actor>());
    }
    pub fn stream(&self, dt: f64, a: &Arr<f64>, fx: f64, fy: f64, fz: f64, owner: &Ref<Actor>) {
        for i in 0..11 {
            let s: f64 = 13. + self.rnd.next_double() * 7.;
            self.g.fx.add(if self.breath.get() == Breath::FROST { self.g.fx.or(&s!("Frost"),
                Fx::STAR) } else if self.breath.get() == Breath::STORM { Fx::STAR } else if self.breath.get() == Breath::MIRE { self.g.fx.or(&s!("Poison"),
                Fx::SPARK) } else if self.breath.get() == Breath::EMBER { self.g.fx.or(&s!("Dragon Breath"), Fx::SPARK) } else { Fx::SPARK }, a[0], a[1], a[2],
                fx * s + self.rnd.next_gaussian() * 1.8, fy * s + self.rnd.next_gaussian() * 1.4, fz * s + self.rnd.next_gaussian() * 1.8, 0.45
                + self.rnd.next_double() * 0.65, 0.75, if i % 3 == 0 { 0xffffffff_u32 as i32 & (self.breath.get().fire.get() | 0x404040) } else { self.breath.get().fire.get() }, 6., (if self.breath.get() == Breath::EMBER { -2 } else { 1 }) as f64, 1.1);
        }
        if self.rnd.next_int_below(3) == 0 {
            self.g.fx.add(Fx::PUFF, a[0] + fx * 5., a[1] + fy * 5., a[2] + fz * 5., fx * 6., 1., fz * 6., 1.1, 1.,
                if self.breath.get() == Breath::MIRE { 0x807aa040_u32 as i32 } else { 0x70484038 }, 0., -0.6, 1.);
        }
        self.g.light(a[0] + fx * 4., a[1] + fy * 4., a[2] + fz * 4., (self.breath.get().fire.get() >> 16 & 255) as f64 / 40.,
            (self.breath.get().fire.get() >> 8 & 255) as f64 / 40., (self.breath.get().fire.get() & 255) as f64 / 40., 20.);
        self.scorch.sub(dt);
        if self.scorch.get() > 0. { return; }
        self.scorch.set(0.22);
        let all: List<Ref<Actor>> = List::copy_all(self.g.mobs.up_to::<Actor>());
        all.add(self.g.player.peek().a.clone());
        for t in all.iter() {
            if t == *owner || t.dead() || !self.g.hostile(owner, &t) || !owner.same_as(&me(self)) && !t.foe() { continue; }
            let q: Arr<f64> = t.mid();
            let px: f64 = q[0] - a[0];
            let py: f64 = q[1] - a[1];
            let pz: f64 = q[2] - a[2];
            let far: f64 = (px * px + py * py + pz * pz).sqrt() + 1e-6;
            if far > 17. || (px * fx + py * fy + pz * fz) / far < (0.24 + 0.5 / far).cos() || !self.g.space.peek().ray(a[0], a[1], a[2], px / far, py / far,
                pz / far, max(0.1, far - 0.6), false).is_null() { continue; }
            if !t.f.peek().is_null() && t.f.peek().safe.get() > 0. {
                self.g.dodged(&t, me(self).up_to::<Actor>());
                continue;
            }
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.by.set(owner.clone());
            b.magic.set(true);
            b.damage.set(if owner.same_as(&me(self)) { 2.3 * self.force() } else { 4. });
            b.dx.set(fx);
            b.dz.set(fz);
            b.push.set(1.6);
            b.gem.set(self.breath.get().gem.get());
            t.take(&b);
            if self.breath.get() == Breath::STORM { t.set_stun(max(t.stun(), 0.25)); }
            if self.breath.get() == Breath::MIRE { t.venom(owner, 5.); }
        }
    }
    // ------------------------------------------------------------ moving
    pub fn go_own(&self, dt: f64, wx: f64, wz: f64, face: f64) {
        if self.stone.get() {
            self.m.set_vx(self.m.set_vz(0.));
            self.physics(dt, 22.);
            return;
        }
        if !self.aloft.get() {
            if self.kind.get() == actor::Kind::WRAITH {
                let was: f64 = self.m.vy();
                self.sup().go_own(dt, wx, wz, face);
                if !self.m.ground() && self.m.vy() < -2.5 { self.m.set_vy(-2.5); }
                return;
            }
            if (self.kind.get() == actor::Kind::WEAVER || self.kind.get() == actor::Kind::WIDOW || self.kind.get() == actor::Kind::SKITTER) && self.m.wall()
                && hypot(wx, wz) > 0.3 {
                self.m.set_vy(max(self.m.vy(), 3.6));
                self.m.set_ground(false);
                self.m.set_fell(0.);
            }
            // eight legs hold on to everything
            self.sup().go_own(dt, wx, wz, face);
            return;
        }
        if self.kind.get() == actor::Kind::MOON && self.target().is_null() { self.cruise.set(self.floor() + 1.6 + (self.age() * 0.7).sin() * 0.5); }
        self.steer(wx, wz, if self.kind.get() == actor::Kind::DRAGON { 1.4 } else { 2.6 }, dt);
        let up: f64 = max(-7., min(6., (self.cruise.get() - self.m.y()) * 1.1));
        self.m.set_vy(self.m.vy() + (up - self.m.vy()) * min(1., dt * 2.2));
        self.m.set_ground(false);
        let t: f64 = if face.is_nan() { wx.atan2(wz) } else { face };
        if hypot(wx, wz) > 0.2 || !face.is_nan() { self.turn_to(t, dt * 2.6); }
        self.m.set_fell(0.);
        self.physics(dt, 0.);
        self.m.set_fell(0.);
    }
    /// How wide the wings are open, and how hard they beat.
    pub fn wingbeat(&self) -> Arr<f64> {
        if self.kind.get() == actor::Kind::DRAGON {
            return if self.aloft.get() { arr![1., if self.m.vy() < -2. { 0.15 } else { 0.95 }] } else if self.asleep.get() { arr![0.,
                0.] } else if self.roar.get() > 0. { arr![1., 0.4] } else if self.fire.get() >= 0. { arr![0.55,
                0.1] } else if !self.target().is_null() { arr![0.22, 0.] } else { arr![0.05, 0.] };
        }
        if self.aloft.get() { arr![1., if self.m.vy() < -2. { 0.2 } else { 1. }] } else { arr![if self.stone.get() { 0.18 } else if !self.target().is_null() { 0.35 } else { 0.1 }, 0.] }
    }
    // ------------------------------------------------------------ moving parts that no walk or blow takes care of
    pub fn limbs(&self, dt: f64) {
        if self.kind.get() == actor::Kind::MOON {
            self.pose.peek().clear();
            let t: f64 = self.age();
            let beat: f64 = (if self.asleep.get() || self.m.ground() && !self.aloft.get() { 0 } else { 1 }) as f64;
            let w: f64 = (t * 9.).sin() * beat;
            let low: f64 = (t * 9. - 0.7).sin() * beat;
            let v: f64 = min(1., hypot(self.m.vx(), self.m.vz()) / 4.);
            self.pose.peek().root.set(1, -w * 0.06);
            self.pose.peek().set(&s!("hips"), if beat > 0. { 0.45 + v * 0.35 } else { 1.35 }, 0., (t * 1.3).sin() * 0.05);
            self.pose.peek().set(&s!("head"), if beat > 0. { -0.35 - v * 0.2 } else { -0.9 }, 0., 0.);
            if beat == 0. {
                {
                    let to = self.pose.peek().root.clone(); let was = to[1]; to.set(1, was - self.m.h() * 0.34);
                };
            }
            let br: f64 = (t * 0.9).sin() * 0.05 * (1. - beat);
            for i in 0..2 {
                let s: f64 = (if i == 0 { 1 } else { -1 }) as f64;
                let n: Str = if i == 0 { s!("L") } else { s!("R") };
                self.pose.peek().set(&cat!("flap", n), 0., s * (w * 0.85 - 0.15 * beat + br), 0.);
                self.pose.peek().set(&cat!("low", n), 0., s * (low * 0.60 - 0.10 * beat + br), s * 0.1 * low);
            }
            return;
        }
        if self.kind.get() == actor::Kind::HYDRA {
            let t: f64 = self.age() + (self.skin1.get() % 7) as f64;
            for i in 0..2 {
                let s: f64 = (if i == 0 { 1 } else { -1 }) as f64;
                let k: f64 = if self.snap[i] > 0. { ((0.5 - self.snap[i]) / 0.5 * PI).sin() } else { 0. };
                let n: Str = if i == 0 { s!("L") } else { s!("R") };
                self.pose.peek().set(&cat!("side", n), (t * 0.9 + (i * 2) as f64).sin() * 0.08 + k * 0.55, (t * 0.6
                    + i as f64 * 1.7).sin() * 0.16 - s * k * 0.4, (t * 0.75 + i as f64).sin() * 0.06);
                self.pose.peek().set(&cat!("snout", n), (t * 0.8 + (i * 2) as f64 - 0.8).sin() * 0.12 + k * 0.2, (t * 0.5
                    + (i * 3) as f64).sin() * 0.3 - s * 0.15, 0.);
            }
            let v: f64 = min(1., hypot(self.m.vx(), self.m.vz()) / 4.);
            let a: f64 = (t * (1.1 + v * 3.)).sin() * 0.16;
            self.pose.peek().set(&s!("tailA"), 0., a, 0.);
            self.pose.peek().set(&s!("tailB"), 0., (t * (1.1 + v * 3.) - 0.9).sin() * 0.22, 0.);
        }
        if self.kind.get() == actor::Kind::MANTICORE {
            let t: f64 = self.age();
            let k: f64 = if self.q.peek().attack.get() >= 0. && self.q.peek().kind.get() == 2 { (min(1.,
                self.q.peek().attack.get() / 0.75) * PI).sin() } else { 0. };
            self.pose.peek().set(&s!("tailA"), (t * 1.1).sin() * 0.06 + k * 0.35, (t * 0.8).sin() * 0.18 * (1. - k), 0.);
            self.pose.peek().set(&s!("tailB"), (t * 1.1 - 0.8).sin() * 0.08 + k * 0.5, (t * 0.8 - 0.8).sin() * 0.22 * (1. - k), 0.);
        }
        if !self.wings.peek().is_null() {
            let w: Arr<f64> = self.wingbeat();
            self.wings.peek().pose(self.pose.peek(), w[0], w[1], dt);
            if self.aloft.get() && self.kind.get() == actor::Kind::DRAGON && self.beat_t.put(self.beat_t.get() - dt) < 0. && w[1] > 0.5 {
                self.beat_t.set(0.82);
                if self.dist(&self.g.player.peek().a) < 90. { self.g.sound.at(&s!("flap"), self.m.x(), self.m.y() + 2., self.m.z(), 1., 0.7); }
            }
        }
        if self.kind.get() == actor::Kind::DRAGON {
            self.q.peek().rest.add(((if self.asleep.get() { 1 } else { 0 }) as f64 - self.q.peek().rest.get()) * min(1., dt * 1.8));
            self.jaw.set(self.jaw.get() + (self.gape() - self.jaw.get()) * min(1., dt * 9.));
            let t: f64 = self.age() + (self.skin1.get() % 7) as f64;
            let v: f64 = min(1., hypot(self.m.vx(), self.m.vz()) / 4.);
            let low: f64 = self.q.peek().rest.get();
            self.pose.peek().set(&s!("jaw"), self.jaw.get() * 0.62 + (t * 1.1).sin() * 0.02, 0., 0.);
            let s: f64 = (if self.q.peek().attack.get() >= 0. && self.q.peek().kind.get() == 2 { 2 } else { 1 }) as f64;
            let a: f64 = (t * (1.1 + v * 3.)).sin() * (0.16 + v * 0.10) * s * (1. - low * 0.6) + low * 0.55;
            let b: f64 = (t * (1.1 + v * 3.) - 0.9).sin() * (0.22 + v * 0.12) * s * (1. - low * 0.6) + low * 0.75;
            self.pose.peek().set(&s!("tailA"), -0.08 + (t * 0.9).sin() * 0.03 + low * 0.10, a, 0.);
            self.pose.peek().set(&s!("tailB"), 0.04 + (t * 0.9 - 0.8).sin() * 0.05, b, 0.);
            self.pose.peek().set(&s!("tailC"), 0.08 + (t * 0.9 - 1.6).sin() * 0.07, b * 1.25, 0.);
            if self.aloft.get() { self.pose.peek().set(&s!("tailA"), 0.16, a * 0.5, 0.); }
        }
        if self.kind.get() == actor::Kind::MIMIC {
            self.pose.peek().clear();
            let t: f64 = self.c.peek().time.put(self.c.peek().time.get() + dt);
            let mut open: f64 = if self.target().is_null() { 0.10 + 0.06 * (t * 1.6).sin() } else { 0.55 + 0.25 * (t * 9.).sin() };
            let mut bite: f64 = 0.;
            let mut z0: f64 = 0.;
            if self.c.peek().attack.get() >= 0. {
                let a: f64 = self.c.peek().attack.get();
                bite = if a < 0.22 { a / 0.22 } else if a < 0.34 { 1. - (a - 0.22) / 0.12 * 1.5 } else { max(-0.5, -0.5 + (a - 0.34) * 1.2) };
                open = max(0.02, 0.5 + bite * 0.9);
                z0 = if a < 0.22 { -0.10 * a / 0.22 } else if a < 0.36 { -0.10 + (a - 0.22) / 0.14 * 0.55 } else { max(0., 0.45 * (1. - (a - 0.36) / 0.4)) };
            }
            let air: f64 = (if self.m.ground() { 0 } else { 1 }) as f64;
            let sq: f64 = self.want_hop();
            self.pose.peek().root.set(1, -sq * 0.10 + (t * 1.6).sin().abs() * 0.01);
            self.pose.peek().root.set(2, z0);
            self.pose.peek().set(&s!("hips"), -self.m.vy() * 0.03 - max(0., bite) * 0.25 + sq * 0.12, 0., (t * 1.3).sin() * 0.03);
            self.pose.peek().set(&s!("lid"), -open, 0., 0.);
            let w: f64 = (t * 3.1).sin();
            let out: f64 = if self.target().is_null() { 0.2 } else { 1. };
            self.pose.peek().set(&s!("tongueA"), 0.1 - out * 0.15 + w * 0.12, (t * 2.2).sin() * 0.35 * out, 0.);
            self.pose.peek().set(&s!("tongueB"), 0.3 * w + (1. - out) * 0.9, (t * 2.2 - 0.7).sin() * 0.5 * out, 0.);
            self.pose.peek().set(&s!("tongueC"), 0.4 * (t * 3.1 - 0.8).sin(), (t * 2.2 - 1.4).sin() * 0.7 * out, 0.);
            for i in 0..4 {
                let n: Str = cat!(if i < 2 { s!("fore") } else { s!("hind") }, if i % 2 == 0 { s!("L") } else { s!("R") });
                let sd: f64 = (if i % 2 == 0 { 1 } else { -1 }) as f64;
                self.pose.peek().set(&n, (if i < 2 { -1 } else { 1 }) as f64 * (air * 0.7 - sq * 0.5), 0., sd * (sq * 0.4 - air * 0.2));
            }
        }
    }
    pub fn pretender(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = g.world.peek().get(x, y, z);
        if v & 255 != Blocks::CHEST || v & Blocks::PLACED != 0 || g.peaceful.get() || g.chests.contains_key(&Game::key(x, y, z)) { return false; }
        let mut h: i64 = Game::key(x, y, z) * 0x9e3779b97f4a7c15_u64 as i64 ^ g.seed.get() as i64 * 0x632be59bd9b4e019;
        h ^= (h as u64 >> 31) as i64;
        h *= 0x94d049bb133111eb_u64 as i64;
        if (floor_mod_l((h as u64 >> 24) as i64, 100 as i64) as i32) >= 13 || g.world.peek().main.loot_level(x, y, z) < 1.2 { return false; }
        let d: Ref<Dungeon> = g.delve.at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        d.is_null() || d.vault.peek().is_null() || d.vault.peek()[0] != x || d.vault.peek()[1] != y || d.vault.peek()[2] != z
    }
    /// Somebody touches a chest. True when it was something else.
    pub fn trap(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        if !Fiend::pretender(g, x, y, z) { return false; }
        let b: Ref<Bag> = Bag::new(27);
        Loot::chest(g, &b, x, y, z);
        g.world.get().begin();
        g.world.get().set(x, y, z, Blocks::AIR, 0);
        g.world.get().end();
        let f: Ref<Fiend> = Fiend::new(g, actor::Kind::MIMIC, x as f64 + 0.5, y as f64 + 0.02, z as f64 + 0.5);
        f.belly.set(b.clone());
        f.set_might(max(0., g.world.peek().main.loot_level(x, y, z) / 4. - 0.3));
        f.set_max(f.set_hp(f.kind.get().hp.get() * (1. + f.might() * 0.7)));
        f.set_yaw(f.yaw_to(g.player.peek().a.m.x(), g.player.peek().a.m.z()));
        f.set_target(&f.set_last(&g.player.peek().a));
        f.set_cool(0.1);
        g.mobs.add(f.up_to::<Mob>().clone());
        g.sound.at(&s!("creak"), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 1., 0.8);
        g.shake(0.3);
        g.hud.word(&s!("It is a mimic"));
        g.fx.burst(Fx::PUFF, 10, x as f64 + 0.5, y as f64 + 0.4, z as f64 + 0.5, 0.4, 1.4, 0.4, 0.6, 0x90c8b898_u32 as i32, 0., 0.);
        true
    }
    /// Once in a while a false chest breathes, for those who look.
    pub fn breathe(g: &Ref<Game>) {
        let a: Ref<Actor> = g.player.peek().a.clone();
        if g.rnd.next_int_below(5) > 0 { return; }
        let X: i32 = a.m.x().floor() as i32;
        let Y: i32 = a.m.y().floor() as i32;
        let Z: i32 = a.m.z().floor() as i32;
        if a.m.y() > 300. { return; }
        for y in Y - 2..=Y + 3 {
            for z in Z - 7..=Z + 7 {
                for x in X - 7..=X + 7 {
                    if g.world.peek().id(x, y, z) == Blocks::CHEST && Fiend::pretender(g, x, y, z) {
                        for i in 0..4 {
                            g.fx.add(Fx::PUFF, x as f64 + 0.5 + g.rnd.next_gaussian() * 0.15, y as f64 + 0.55, z as f64 + 0.5 + g.rnd.next_gaussian() * 0.15,
                                0., 0.25, 0., 0.16, 1.1, 0x70d8e0c0, 0., -0.1, 0.);
                        }
                        g.sound.at(&s!("creak"), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 0.12, 0.55);
                    }
                }
            }
        }
    }
    pub fn die_own(&self, b: &Ref<actor::Blow>) {
        self.sup().die_own(b);
        if !self.peak.peek().is_null() {
            if self.shadow.get() { self.g.heights.beaten(me(self).up_to::<Mob>()); } else { self.g.heights.fallen(me(self).up_to::<Mob>(), b.by.peek()); }
        }
        if !self.belly.peek().is_null() {
            for s in self.belly.peek().s.slice() {
                if !s.is_null() {
                    self.g.drop_(s, self.m.x(), self.m.y() + 0.5, self.m.z(), self.rnd.next_gaussian(), 4., self.rnd.next_gaussian());
                }
            }
        }
        self.belly.set(Ref::NULL);
    }
}

/// What a dragon breathes, by the land it lives in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Breath(pub i16);
#[derive(Default)]
pub struct BreathData {
    pub scales: Fin<i32>,
    pub belly: Fin<i32>,
    pub fire: Fin<i32>,
    pub gem: Fin<i32>,
    pub names: Fin<Arr<Str>>,
}
rt::kinds!(Breath, BreathData, BreathStatics, "hp.Fiend.Breath", ["EMBER", "FROST", "STORM", "MIRE"]);
/// What all of `Breath` share.
#[derive(Default)]
pub struct BreathStatics { pub all: rt::shared::Kinds<Breath, BreathData>, }
static BREATH_STATICS: rt::shared::Statics<BreathStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Breath {
    pub const EMBER: Breath = Breath(0);
    pub const FROST: Breath = Breath(1);
    pub const STORM: Breath = Breath(2);
    pub const MIRE: Breath = Breath(3);
    #[inline]
    pub fn st() -> &'static BreathStatics { BREATH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BreathStatics) {
        st.all.make(4, Breath);
        Breath::EMBER.construct(0xb24a30, 0xecc08a, 0xffff8a38_u32 as i32, 2, &arr![s!("Cindermaw"), s!("Old Ashenwing"), s!("Scoria"), s!("Emberthroat")]);
        Breath::FROST.construct(0xc4dcec, 0xf6faff, 0xffa8e4ff_u32 as i32, 3, &arr![s!("Rimewing"), s!("Hoarfang"), s!("Mother Winter"),
            s!("Glaive of the North")]);
        Breath::STORM.construct(0x4e5c90, 0xc4bce4, 0xffc8b0ff_u32 as i32, 0, &arr![s!("Thunderjaw"), s!("Galescale"), s!("Stormcrown"),
            s!("The Rolling Dark")]);
        Breath::MIRE.construct(0x4e7c40, 0xd4cc88, 0xffa8e050_u32 as i32, 0, &arr![s!("Verdigrin"), s!("Mosstooth"), s!("Bitterbreath"), s!("Old Fen")]);
    }
    pub fn construct(self, s: i32, b: i32, f: i32, g: i32, n: &Arr<Str>) {
        Fin::init(&self.scales, s);
        Fin::init(&self.belly, b);
        Fin::init(&self.fire, f);
        Fin::init(&self.gem, g);
        Fin::init(&self.names, n.clone());
    }
    pub fn of(warmth: f64, biome: i32, r: &Random) -> Breath {
        if biome == Gen::MARSH || biome == 6 { Breath::MIRE } else if warmth < -0.35 { Breath::FROST } else if warmth > 0.35 { Breath::EMBER } else if r.next_int_below(5) < 2 { Breath::EMBER } else if r.next_boolean() { Breath::STORM } else { Breath::FROST }
    }
}

