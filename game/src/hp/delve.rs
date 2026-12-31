#[allow(unused_imports)]
use crate::prelude::*;

/// What the hero does to the old places of the world: who is still down there, which bars stand open, what was read, and how it all ended.
#[derive(Default)]
#[repr(C)]
pub struct Delve {
    pub g: Fin<Ref<Game>>,
    pub deeds: Fin<Map<i64, Ref<Deed>>>,
    pub notes: Fin<List<Ref<Note>>>,
    pub t: Var<f64>,
    pub spike_t: Var<f64>,
    pub beast_t: Var<f64>,
    /// The dungeon whose rooms the hero is in, or null.
    pub inside: Var<Ref<Dungeon>>,
    pub near: Var<Ref<Dungeon>>,
}
impl rt::Obj for Delve {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 184, name: "hp.Delve", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.deeds, to);
        rt::cycles::see(&self.notes, to);
        rt::cycles::see(&self.inside, to);
        rt::cycles::see(&self.near, to);
    }
}
#[allow(dead_code)]
impl Delve {
    pub const SEEN: i32 = 1;
    pub const HEARD: i32 = 2;
    pub const READ: i32 = 4;
    pub const WON: i32 = 8;
    pub const PEACE: i32 = 16;
    pub const RELIC: i32 = 32;
    pub const OPEN: i32 = 64;
    pub const SOLVED: i32 = 128;
    pub fn new(g: &Ref<Game>) -> Ref<Delve> {
        let it = Ref::<Delve>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.deeds, Map::new());
        Fin::init(&self.notes, List::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.deeds.clear();
        self.notes.clear();
        self.inside.set(self.near.put(Ref::NULL));
    }
    pub fn deed(&self, s: &Ref<dungeon::Site>) -> Ref<Deed> {
        self.deeds.compute_if_absent(s.key.get(), |&k: &i64| {
            let k = Some(k);
            let d: Ref<Deed> = Deed::new();
            d.x.set(s.x.get());
            d.z.set(s.z.get());
            d.name.set(s.name.get());
            d.about.set(s.about());
            d.foe.set(s.foe.get().ordinal());
            return d.clone();
        })
    }
    /// Places the hero has seen or heard of, for the map.
    pub fn known(&self) -> List<Ref<Deed>> {
        let l: List<Ref<Deed>> = List::new();
        for d in self.deeds.values().iter() {
            if d.is(Delve::SEEN | Delve::HEARD) { l.add(d.clone()); }
        }
        l
    }
    /// The place behind a town's trouble, or null.
    pub fn lair(&self, t: &Ref<Town>) -> Ref<dungeon::Site> {
        let C: i32 = self.g.world.peek().main.spacing();
        if t.is_null() { Ref::NULL } else { self.g.world.peek().gen_().deep(0, floor_div(t.site.x.get(), C), floor_div(t.site.z.get(), C)) }
    }
    /// Has the hero ended the trouble of this town, one way or the other?
    pub fn tamed(&self, t: &Ref<Town>) -> bool {
        let s: Ref<dungeon::Site> = self.lair(t);
        let d: Ref<Deed> = if s.is_null() { Ref::NULL } else { self.deeds.get(&s.key.get()) };
        !d.is_null() && d.is(Delve::WON | Delve::PEACE)
    }
    pub fn peaceful(&self, d: &Ref<Dungeon>) -> bool {
        let q: Ref<Deed> = self.deeds.get(&d.site.key.get());
        !q.is_null() && q.is(Delve::PEACE)
    }
    pub fn won(&self, d: &Ref<Dungeon>) -> bool { self.deed(&d.site).is(Delve::WON) }
    /// The dungeon around a place, or null.
    pub fn at(&self, x: f64, y: f64, z: f64) -> Ref<Dungeon> {
        for s in self.g.world.peek().gen_().deep_near(x, z, self.g.world.peek().gen_().deep_reach() as f64).iter() {
            let d: Ref<Dungeon> = self.g.world.peek().gen_().dungeon(&s);
            if !d.is_null() && d.holds(x, y, z) { return d; }
        }
        Ref::NULL
    }
    pub fn holds(&self, x: f64, y: f64, z: f64) -> bool { !self.near.peek().is_null() && self.near.peek().holds(x, y, z) }
    // ------------------------------------------------------------ every moment
    pub fn update(&self, dt: f64) {
        self.spikes(dt);
        self.t.sub(dt);
        if self.t.get() > 0. { return; }
        self.t.set(0.35);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.inside.set(self.near.put(Ref::NULL));
        let mut best: f64 = 1e9;
        for s in self.g.world.peek().gen_().deep_near(a.m.x(), a.m.z(), (self.g.world.peek().gen_().deep_reach() + 27) as f64).iter() {
            if !self.g.world.peek().ready(s.x.get() as f64, s.z.get() as f64) { continue; }
            let d: Ref<Dungeon> = self.g.world.peek().gen_().dungeon(&s);
            if d.is_null() { continue; }
            let q: Ref<Deed> = self.deed(&s);
            let far: f64 = hypot(a.m.x() - s.x.get() as f64, a.m.z() - s.z.get() as f64);
            if far < best {
                best = far;
                self.near.set(d.clone());
            }
            let in_: bool = d.holds(a.m.x(), a.m.y() + 0.5, a.m.z());
            if in_ { self.inside.set(d.clone()); }
            if !q.is(Delve::SEEN) && (in_ || hypot(a.m.x() - d.door.peek()[0] as f64, a.m.z() - d.door.peek()[2] as f64) < 15.
                && (a.m.y() - d.door.peek()[1] as f64).abs() < 12.) {
                q.flags.or(Delve::SEEN);
                self.g.hud.banner(s.name.peek(), &s.about());
                self.g.sound.ui(&s!("goal"), 0.35, 0.7);
                self.g.goal(&s!("dungeon"));
                self.g.player.peek().growth.find(Growth::PLACE);
            }
            if s.deep.get() && !q.is(Delve::SEEN) && far < 60. && (a.m.y() - d.door.peek()[1] as f64).abs() < 40.
                && a.m.y() < (self.g.world.peek().gen_().ground_y(a.m.x(), a.m.z()) - 8) as f64 && self.g.rnd.next_int_below(26) == 0 {
                self.g.sound.at(&(if s.type_.get() == dungeon::Type::HIVE { s!("chitter") } else { s!("cave") }), d.door.peek()[0] as f64, (d.door.peek()[1]
                    + 1) as f64, d.door.peek()[2] as f64, 1.6, 0.7);
            }
            self.wake(&d, &q);
            self.gates(&d, &q);
            self.mend(&d, &q);
        }
        if !self.inside.peek().is_null() { self.near.set(self.inside.get()); }
    }
    /// Dwellers appear while the hero is still some rooms away.
    pub fn wake(&self, d: &Ref<Dungeon>, q: &Ref<Deed>) {
        if self.g.peaceful.get() { return; }
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        'l1: for w in d.dwellers.look() {
            if q.fallen.get() >> w.id.get() & 1 != 0 { continue; }
            let dx: f64 = w.x.get() - a.m.x();
            let dz: f64 = w.z.get() - a.m.z();
            let dy: f64 = w.y.get() - a.m.y();
            if dx * dx + dz * dz > (46 * 46) as f64 || dy.abs() > 24. || !self.g.world.peek().ready(w.x.get(), w.z.get()) { continue; }
            for m in self.g.mobs.look() {
                if !m.den.peek().is_null() && m.den.peek().site.key.get() == d.site.key.get() && m.spot.get() == w.id.get() && !m.dead() {
                    if m.role() == Dungeon::BOSS { Places::recall(m); }
                    continue 'l1;
                }
            }
            if !self.g.can_rise(w.kind.get()) {
                self.g.night_watch(d.site.key.get(), hypot(dx, dz));
                continue;
            }
            let m: Ref<Mob> = Mob::of(&self.g, w.kind.get(), w.x.get(), w.y.get() + 0.05, w.z.get());
            m.settle(d, w);
            if w.kind.get() == actor::Kind::BONELING { m.set_emerging(1.); }
            if w.role.get() == Dungeon::PLAIN && !w.out.get() && w.id.get() % 5 < 3 {
                let o: Ref<kin::One> = Kin::pick(w.kind.get(), &Random::new(w.id.get() as i64 * 7919 + w.x.get() as i64));
                if !o.is_null() {
                    m.kin(&o);
                    m.set_max(m.set_hp(m.max() * (1. + w.might.get() * 0.6)));
                }
            }
            self.g.mobs.add(m.clone());
        }
    }
    pub fn gates(&self, d: &Ref<Dungeon>, q: &Ref<Deed>) {
        for o in d.locks.iter() {
            if q.fallen.get() & o.need.get() != o.need.get() && !q.is(Delve::PEACE) { continue; }
            let w: Ref<World> = self.g.world.get();
            let b: Arr<i32> = o.bars.get(0);
            if !w.ready(b[0] as f64, b[2] as f64) { continue; }
            let mut shut: bool = false;
            for p in o.bars.look() { shut |= w.get(p[0], p[1], p[2]) & 255 == Props::BARS; }
            if !shut { continue; }
            w.begin();
            for p in o.bars.iter() {
                if w.get(p[0], p[1], p[2]) & 255 == Props::BARS { w.set(p[0], p[1], p[2], Blocks::AIR, 0); }
            }
            w.end();
            self.g.sound.at(&s!("gate"), b[0] as f64, b[1] as f64, b[2] as f64, 1., 0.8);
            self.g.toast(o.word.peek());
        }
    }
    // ------------------------------------------------------------ the puzzles of realms
    /// Lets the rooms look the way the puzzle stands, as far as they are loaded. What the hero dug away or built stays.
    pub fn mend(&self, d: &Ref<Dungeon>, q: &Ref<Deed>) {
        if !d.site.type_.get().vault() { return; }
        if q.due.peek().is_null() {
            q.due.set(Deque::new());
            if q.state.peek().len() > 0 {
                let n: Ref<core::Numbers> = Core::turn(&self.g.world.peek().gen_().S, d.site.cell.peek(), q.state.peek(), -1);
                if !n.is_null() { self.turned(q, &n); }
            }
        }
        if q.due.peek().is_empty() { return; }
        let w: Ref<World> = self.g.world.get();
        w.begin();
        for k in (1..=q.due.peek().size()).rev() {
            let c: Arr<i32> = q.due.peek().poll();
            if !w.ready(c[0] as f64, c[2] as f64) {
                q.due.peek().add(c.clone());
                continue;
            }
            let v: i32 = w.get(c[0], c[1], c[2]);
            if v != c[3] && (v == c[4] || v == c[5] || v == c[6]) && !(c[3] & 255 == Props::BARS && v == Blocks::AIR) { w.set(c[0], c[1], c[2], c[3], 0); }
        }
        w.end();
    }
    /// Takes over what Core.turn says: whether this was the solution just now, whether it did any good, and the words.
    pub fn turned(&self, q: &Ref<Deed>, n: &Ref<core::Numbers>) -> Arr<Any> {
        let done: bool = n.i() != 0;
        let news: bool = n.i() != 0;
        let good: bool = n.i() != 0;
        let s: Arr<i8> = Arr::<i8>::new(n.i());
        for k in 0..s.len() { s.set(k, n.i() as i8); }
        q.state.set(s.clone());
        if done { q.flags.or(Delve::SOLVED); }
        let word: Str = n.text();
        q.due.peek().clear();
        for k in (1..=n.i()).rev() { q.due.peek().add(n.set_i(7)); }
        arr![Any::of(news), Any::of(good), Any::of(word.clone())]
    }
    pub fn act(d: &Ref<Dungeon>, x: i32, y: i32, z: i32) -> Ref<dungeon::Act> {
        if !d.is_null() {
            for a in d.acts.look() {
                if Delve::same(&a.at, x, y, z) { return a.clone(); }
            }
        }
        Ref::NULL
    }
    /// Is this part of a puzzle, or does it carry one? Such things cannot be broken, or nobody could ever solve it.
    pub fn fast(&self, x: i32, y: i32, z: i32) -> bool {
        !Delve::act(self.near.peek(), x, y, z).is_null() || !Delve::act(self.near.peek(), x, y + 1, z).is_null()
    }
    pub fn turn(&self, d: &Ref<Dungeon>, q: &Ref<Deed>, act: i32) {
        if q.due.peek().is_null() { self.mend(d, q); }
        let n: Ref<core::Numbers> = Core::turn(&self.g.world.peek().gen_().S, d.site.cell.peek(), q.state.peek(), act);
        if n.is_null() { return; }
        let o: Arr<Any> = self.turned(q, &n);
        self.mend(d, q);
        let p: Arr<i32> = d.acts.get(act).at.clone();
        let news: bool = o[0].clone().take::<bool>();
        let good: bool = o[1].clone().take::<bool>();
        let word: Str = o[2].clone().take::<Str>();
        self.g.toast(&word);
        self.g.sound.at(&(if news { s!("gate") } else if self.g.world.peek().id(p[0], p[1],
            p[2]) == Props::BELL { s!("bell") } else if good { s!("clink") } else { s!("click") }), p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5,
            1., if good { 1. } else { 0.8 });
        if !news { return; }
        q.day.set(if q.day.get() == 0 { self.g.day.get() } else { q.day.get() });
        self.g.sound.ui(&s!("won"), 0.7, 1.);
        self.g.hud.banner(&cat!(d.site.name.get(), " opens"), &word);
        self.g.player.peek().growth.gain(Growth::quiet(d.site.might.get()));
        self.note(d.site.name.peek(), &cat!(word, ". What was kept here can be reached now."));
    }
    /// Spikes hurt everyone who does not walk with care.
    pub fn spikes(&self, dt: f64) {
        if self.beast_t.put(self.beast_t.get() - dt) < 0. {
            self.beast_t.set(0.9);
            if self.inside.peek().is_null() {
                for m in self.g.mobs.iter() {
                    if !m.dead() && m.life.peek().is_null() && self.g.hostile(m.up_to::<Actor>(), &self.g.player.peek().a) && m.m.ground()
                        && self.g.world.peek().id(m.m.x().floor() as i32, (m.m.y() + 0.1).floor() as i32, m.m.z().floor() as i32) == Props::SPIKES {
                        let b: Ref<actor::Blow> = actor::Blow::new();
                        b.why.set(s!("SPIKES"));
                        b.damage.set(3.);
                        b.lift.set(3.);
                        b.dx.set(m.yaw().sin());
                        b.dz.set(m.yaw().cos());
                        b.push.set(2.);
                        m.take(&b);
                    }
                }
            }
        }
        self.spike_t.sub(dt);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if a.dead() || self.spike_t.get() > 0. || self.g.creative.get() || self.g.player.peek().crouch.get() || self.g.world.peek().id(a.m.x().floor() as i32,
            (a.m.y() + 0.1).floor() as i32, a.m.z().floor() as i32) != Props::SPIKES { return; }
        self.spike_t.set(0.9);
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.why.set(s!("SPIKES"));
        b.damage.set(3.);
        b.lift.set(4.);
        b.dx.set(-a.yaw().sin());
        b.dz.set(-a.yaw().cos());
        b.push.set(2.);
        a.take(&b);
        if self.g.hints.get() > 0 { self.g.toast(&s!("Crouch to step between spikes")); }
    }
    // ------------------------------------------------------------ those who fall
    /// Somebody of a dungeon was killed.
    pub fn fallen(&self, m: &Ref<Mob>, by: &Ref<Actor>) {
        let d: Ref<Dungeon> = m.den.get();
        let q: Ref<Deed> = self.deed(&d.site);
        q.fallen.or(1_i64 << m.spot.get());
        if q.is(Delve::PEACE) && *by == self.g.player.peek().a {
            q.flags.and(!Delve::PEACE);
            self.g.toast(&cat!("The peace with ", d.site.name.get(), " is broken"));
            for o in self.g.mobs.look() {
                if o.den.get() == d && !o.dead() { o.set_target(by); }
            }
            if !d.site.town.peek().is_null() { self.g.renown_2(d.site.town.peek(), -4); }
        }
        if m.role() == Dungeon::WARDEN && d.gift.get() == Items::RELIC && !q.is(Delve::RELIC | Delve::PEACE) {
            q.flags.or(Delve::RELIC);
            self.g.player.peek().bag.add(&items::Stack::new_2(Items::RELIC, 1));
            self.g.hud.got(&items::Stack::new_2(Items::RELIC, 1));
            self.g.toast(&cat!("The warden carried ", d.gift_word.get(), ". Something in here misses it"));
        }
        if m.role() != Dungeon::BOSS || q.is(Delve::WON) { return; }
        q.flags.or(Delve::WON);
        q.day.set(self.g.day.get());
        let r: Random = Random::new(d.site.seed.get() as i64);
        self.g.pay((10. + d.site.might.get() * 30.) as i32, m.m.x(), m.m.y() + 1., m.m.z());
        self.g.drop_(&Loot::prize(&r, Loot::treasure(&r, d.site.might.get()), 1.6 + d.site.might.get() * 2.6), m.m.x(), m.m.y() + 1., m.m.z(), 0., 4., 0.);
        for o in self.g.mobs.look() {
            if o.den.get() == d && *o != *m && !o.dead() {
                o.set_target(&Ref::NULL);
                o.set_routed(true);
                let dx: f64 = o.m.x() - m.m.x();
                let dz: f64 = o.m.z() - m.m.z();
                let l: f64 = hypot(dx, dz) + 0.1;
                o.march.set(arr![o.m.x() + dx / l * 12., o.m.z() + dz / l * 12.]);
            }
        }
        self.ended(&d, &q, &cat!(m.name.get(), " has fallen"));
    }
    pub fn ended(&self, d: &Ref<Dungeon>, q: &Ref<Deed>, how: &Str) {
        let town: Str = if d.site.town.peek().is_null() { Str::NULL } else { d.site.town.peek().name.get() };
        self.g.hud.banner(&cat!(d.site.name.get(), " is quiet"), how);
        self.g.sound.ui(&s!("won"), 0.8, 1.);
        if !d.site.town.peek().is_null() {
            self.g.renown_2(d.site.town.peek(), if q.is(Delve::PEACE) { 9 } else { 7 });
            self.g.later(4.5, &{
                let town = town.clone();
                let this = me(self);
                fun!(move || { this.g.toast(&cat!(town, " will sleep better tonight")); })
            });
        }
        self.g.goal(&(if q.is(Delve::PEACE) { s!("peace") } else { s!("keeper") }));
        if q.is(Delve::PEACE) { self.g.leaves.peace(); }
        self.g.player.peek().growth.gain(Growth::quiet(d.site.might.get()));
        self.g.player.peek().a.act(Gesture::CHEER);
        self.note(d.site.name.peek(), &(if q.is(Delve::PEACE) { cat!("Peace was made here. ", how, ".") } else {
            cat!(how, ". ", if town.is_null() { s!("Nobody walks these rooms any more.") } else { cat!("Nobody will come from here to trouble ", town,
                " again.") })
        }));
    }
    // ------------------------------------------------------------ things that can be used
    /// What a right click does here, or null.
    pub fn use_(&self, x: i32, y: i32, z: i32) -> Str {
        if self.near.peek().is_null() { return Str::NULL; }
        let q: Ref<Deed> = self.deed(&self.near.peek().site);
        let w: Ref<dungeon::Act> = Delve::act(self.near.peek(), x, y, z);
        if !w.is_null() { return w.word.clone(); }
        if !self.near.peek().book.peek().is_null() && Delve::same(self.near.peek().book.peek(), x, y, z) { return s!("read the old pages"); }
        if !self.near.peek().heart.peek().is_null() && Delve::same(self.near.peek().heart.peek(), x, y, z) {
            return if q.is(Delve::PEACE) { s!("stand still for a moment") } else if q.is(Delve::WON) { Str::NULL } else if q.is(Delve::READ)
                || q.is(Delve::RELIC) { cat!("give ", self.near.peek().gift_word.get()) } else { s!("look at it closely") };
        }
        Str::NULL
    }
    pub fn same(p: &Arr<i32>, x: i32, y: i32, z: i32) -> bool { p[0] == x && p[1] == y && p[2] == z }
    pub fn used(&self, x: i32, y: i32, z: i32) -> bool {
        if self.use_(x, y, z).is_null() { return false; }
        let d: Ref<Dungeon> = self.near.get();
        let q: Ref<Deed> = self.deed(&d.site);
        {
            let mut k: i32 = 0;
            while k < d.acts.size() {
                if Delve::same(&d.acts.at(k).at, x, y, z) {
                    self.turn(&d, &q, k);
                    return true;
                }
                k += 1;
            }
        }
        if Delve::same(d.book.peek(), x, y, z) {
            if !q.is(Delve::READ) {
                self.g.player.peek().growth.find(Growth::PAGES);
                self.g.leaves.leaf();
            }
            q.flags.or(Delve::READ);
            let s: Str = Str::join_arr(&s!("\n"), &d.pages);
            self.note(d.site.name.peek(), &s);
            self.g.menu.read(d.site.name.peek(), &s);
            self.g.goal(&s!("read"));
            return true;
        }
        if q.is(Delve::PEACE) {
            self.g.toast(&s!("All is quiet"));
            return true;
        }
        if !q.is(Delve::READ) && !q.is(Delve::RELIC) {
            self.g.toast(&s!("It waits for something. Perhaps somebody wrote down what"));
            return true;
        }
        let relic: bool = d.gift.get() == Items::RELIC;
        if relic && !q.is(Delve::RELIC) {
            self.g.toast(&cat!("The warden of this place carries ", d.gift_word.get()));
            return true;
        }
        if self.g.player.peek().bag.count(d.gift.get()) < d.gifts.get() {
            self.g.toast(&cat!("You need ", d.gift_word.get()));
            return true;
        }
        self.g.player.peek().bag.take(d.gift.get(), d.gifts.get());
        q.flags.or(Delve::PEACE);
        q.day.set(self.g.day.get());
        for o in self.g.mobs.look() {
            if o.den.get() == d {
                o.set_target(&Ref::NULL);
                o.set_last(&Ref::NULL);
            }
        }
        for i in 0..40 {
            self.g.fx.add(Fx::STAR, x as f64 + 0.5 + self.g.rnd.next_gaussian() * 0.5, (y + 1) as f64 + self.g.rnd.next_double(), z as f64 + 0.5
                + self.g.rnd.next_gaussian() * 0.5, self.g.rnd.next_gaussian() * 0.6, 1.4 + self.g.rnd.next_double(), self.g.rnd.next_gaussian() * 0.6, 0.16,
                1.6, 0xffffe8a0_u32 as i32, 5., -0.3, 0.6);
        }
        self.g.sound.at(&s!("spell_soft"), x as f64, y as f64, z as f64, 1., 0.8);
        self.ended(&d, &q, &(match d.site.foe.get() {
            actor::Kind::WOLF => { cat!("The pack eats. ", d.keeper(), " looks at you and lies down") }
            actor::Kind::GRUK => { cat!(d.keeper(), " takes the toll and gives a word") }
            actor::Kind::SKITTER => { cat!("The workers carry the honey down. ", d.keeper(), " lowers her head, and the hive hums") }
            actor::Kind::GLOB => { s!("The light runs into the water and the slime runs clear") }
            _ => { cat!("The ", d.relic.get(), " is back, and the dead lie down") }
        }));
        true
    }
    // ------------------------------------------------------------ what people say and what is written
    // A villager speaks of the lair, which puts it on the map; or of its end.
    /// The same, but only as far as it is known already.
    pub fn word(&self, t: &Ref<Town>, k: i32) -> Str {
        let s: Ref<dungeon::Site> = self.lair(t);
        if s.is_null() || !self.deed(&s).is(Delve::HEARD | Delve::SEEN | Delve::PEACE | Delve::WON) { Str::NULL } else { self.rumor(t, k) }
    }
    pub fn rumor(&self, t: &Ref<Town>, k: i32) -> Str {
        let s: Ref<dungeon::Site> = self.lair(t);
        if s.is_null() { return Str::NULL; }
        let q: Ref<Deed> = self.deed(&s);
        let way: Str = Watch::of(t.lair.get());
        if q.is(Delve::PEACE) {
            return arr![cat!("They keep the peace, all of them, up at ", s.name.get(), ". I would not have believed it."),
                s!("You gave them what they wanted? And nobody ever thought to ask before."),
                s!("My little one waves at them now. They wave back.")][floor_mod(k, 3)].clone();
        }
        if q.is(Delve::WON) {
            return arr![cat!("No more raids since you went to ", s.name.get(), ". The guards are getting fat."),
                s!("We drink to you on every quiet night. That is every night now."), cat!("I walked to the ", way,
                " yesterday, all alone. First time in my life.")][floor_mod(k, 3)].clone();
        }
        if !q.is(Delve::HEARD | Delve::SEEN) { self.g.toast(&cat!(s.name.get(), " is on your map now")); }
        q.flags.or(Delve::HEARD);
        arr![cat!("They come from ", s.name.get(), ", the old ", s.type_.get().label, " in the ", way, ". Let me show you on the map."),
            cat!("Somebody ought to go to ", s.name.get(), " in the ", way, " and end this. With a sword or without."), cat!("There are old pages in ",
            s.name.get(), ", they say. Whoever reads them would know why all this began.")][floor_mod(k, 3)].clone()
    }
    pub fn note(&self, title: &Str, text: &Str) {
        for n in self.notes.look() {
            if n.title.equals(title) && n.text.equals(text) { return; }
        }
        self.notes.add(Note::new(title, text, self.g.day.get()));
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.deeds.size());
        for e in self.deeds.entries().iter() {
            let d: Ref<Deed> = e.get_value();
            o.write_long(e.get_key());
            o.write_int(d.x.get());
            o.write_int(d.z.get());
            o.write_int(d.flags.get());
            o.write_int(d.day.get());
            o.write_int(d.foe.get());
            o.write_long(d.fallen.get());
            o.write_utf(&d.name.get());
            o.write_utf(&d.about.get());
            if self.g.world.peek().shared.realms.get() {
                o.write_int(d.state.peek().len());
                o.write(&d.state.get());
            }
        }
        o.write_int(self.notes.size());
        for n in self.notes.look() {
            o.write_utf(&n.title);
            o.write_utf(&n.text);
            o.write_int(n.day.get());
        }
    }
    pub fn read(&self, i: &Input) {
        self.clear();
        let mut n: i32 = i.read_int();
        for k in 0..n {
            let key: i64 = i.read_long();
            let d: Ref<Deed> = Deed::new();
            d.x.set(i.read_int());
            d.z.set(i.read_int());
            d.flags.set(i.read_int());
            d.day.set(i.read_int());
            d.foe.set(i.read_int());
            d.fallen.set(i.read_long());
            d.name.set(i.read_utf());
            d.about.set(i.read_utf());
            if self.g.world.peek().shared.realms.get() {
                let l: i32 = i.read_int();
                if l < 0 || l > 64 { Ex::text(ExKind::Io, &cat!("a puzzle of ", l, " parts")).throw(); }
                d.state.set(i.read_n_bytes(l));
                if d.state.peek().len() != l { Ex::new(ExKind::Eof).throw(); }
            }
            self.deeds.put_quiet(key, d.clone());
        }
        n = i.read_int();
        for k in 0..n { self.notes.add(Note::new(&i.read_utf(), &i.read_utf(), i.read_int())); }
    }
}

// The puzzle of a deep place of realms is solved.
/// The memory of one dungeon. fallen has a bit for everybody who lived there.
#[derive(Default)]
#[repr(C)]
pub struct Deed {
    pub x: Var<i32>,
    pub z: Var<i32>,
    pub flags: Var<i32>,
    pub day: Var<i32>,
    pub foe: Var<i32>,
    pub fallen: Var<i64>,
    pub name: Var<Str>,
    pub about: Var<Str>,
    /// How the puzzle stands. Empty until somebody touches it.
    pub state: Var<Arr<i8>>,
    /// Cells that have still to change: x, y, z, voxel, and three it may be now. Null until it was looked after.
    pub due: Var<Deque<Arr<i32>>>,
}
impl rt::Obj for Deed {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 185, name: "hp.Delve$Deed", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.state, to);
        rt::cycles::see(&self.due, to);
    }
}
#[allow(dead_code)]
impl Deed {
    pub fn new() -> Ref<Deed> {
        let it = Ref::<Deed>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.name.set(s!(""));
        self.about.set(s!(""));
        self.state.set(Arr::<i8>::new(0));
    }
    pub fn is(&self, f: i32) -> bool { self.flags.get() & f != 0 }
}

/// A page the hero keeps.
#[derive(Default)]
#[repr(C)]
pub struct Note {
    pub title: Fin<Str>,
    pub text: Fin<Str>,
    pub day: Fin<i32>,
}
impl rt::Obj for Note {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 186, name: "hp.Delve$Note", above: &[] };
}
#[allow(dead_code)]
impl Note {
    pub fn new(t: &Str, x: &Str, d: i32) -> Ref<Note> {
        let it = Ref::<Note>::alloc(); it.construct(t, x, d); it
    }
    pub fn construct(&self, t: &Str, x: &Str, d: i32) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.text, x.clone());
        Fin::init(&self.day, d);
    }
}

