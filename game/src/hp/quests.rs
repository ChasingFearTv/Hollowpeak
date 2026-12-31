#[allow(unused_imports)]
use crate::prelude::*;

/// What the hero has promised to people. Who needs something is settled by the person and the day, so everybody in a town has
/// their own troubles and new ones after a while. Promises kept are remembered: by the town, and by the one who asked.
#[derive(Default)]
#[repr(C)]
pub struct Quests {
    pub g: Fin<Ref<Game>>,
    pub open: Fin<List<Ref<Quest>>>,
    pub past: Fin<List<Ref<Past>>>,
    /// The one shown on the display.
    pub tracked: Var<Ref<Quest>>,
    pub later: Fin<Map<i64, Str>>,
    pub offers: Fin<Map<i64, Ref<Quest>>>,
    pub offers_for: Var<i32>,
}
impl rt::Obj for Quests {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 353, name: "hp.Quests", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.open, to);
        rt::cycles::see(&self.past, to);
        rt::cycles::see(&self.tracked, to);
        rt::cycles::see(&self.later, to);
        rt::cycles::see(&self.offers, to);
    }
}
#[allow(dead_code)]
impl Quests {
    pub const MOST: i32 = 12;
    /// Metres around a town that count as "near" when somebody asks to have foes driven off.
    pub const NEAR: f64 = 900.;
    pub fn new(g: &Ref<Game>) -> Ref<Quests> {
        let it = Ref::<Quests>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.open, List::new());
        Fin::init(&self.past, List::new());
        Fin::init(&self.later, Map::new());
        Fin::init(&self.offers, Map::new());
        self.offers_for.set(-1);
        Fin::init(&self.g, g.clone());
    }
    // ------------------------------------------------------------ who needs what
    /// What this person would like to ask, or null.
    pub fn offer(&self, m: &Ref<Mob>) -> Ref<Quest> {
        if m.life.peek().is_null() || m.town().is_null() || m.trust() < 0. || self.open.size() >= Quests::MOST
            || self.g.renown(&m.town().site) <= Game::OUTLAW { return Ref::NULL; }
        for q in self.open.look() {
            if q.who.get() == m.npc_key() { return Ref::NULL; }
        }
        if self.offers_for.get() != self.g.day.get() {
            self.offers_for.set(self.g.day.get());
            self.offers.clear();
        }
        if self.offers.contains_key(&m.npc_key()) { return self.offers.get(&m.npc_key()); }
        let q: Ref<Quest> = self.think(m);
        self.offers.put_quiet(m.npc_key(), q.clone());
        q
    }
    pub fn think(&self, m: &Ref<Mob>) -> Ref<Quest> {
        let period: i32 = (self.g.day.get() + floor_mod_l(m.npc_key(), 3) as i32) / 3;
        if self.g.done.contains(&cat!("asked ", m.npc_key(), " ", period)) { return Ref::NULL; }
        let job: Job = if m.job() == Job::RULER { Job::ELDER } else { m.job() };
        let r: Random = Random::new(m.npc_key() * 0x9e3779b97f4a7c15_u64 as i64 + period as i64 * 7717);
        r.next_int();
        let t: Ref<Town> = m.town();
        let s: Ref<town::Site> = t.site.clone();
        let lair: Ref<dungeon::Site> = self.g.delve.lair(&t);
        let calm: bool = lair.is_null() || self.g.delve.tamed(&t);
        if job != Job::ELDER && r.next_double() > (if job == Job::CHILD || job == Job::GUARD { 0.5 } else { 0.45 }) { return Ref::NULL; }
        let can: List<Ask> = List::new();
        let mut other: Ref<town::Site> = Ref::NULL;
        let asked: Set<Ask> = Set::sorted();
        for o in self.g.mobs.look() {
            let q: Ref<Quest> = if *o == *m || o.town() != t { Ref::NULL } else { self.offers.get(&o.npc_key()) };
            if !q.is_null() { asked.add(q.ask.get()); }
        }
        for q in self.open.look() {
            if q.town.get() == Settle::key(s.x.get(), s.z.get()) { asked.add(q.ask.get()); }
        }
        for a in Ask::st().ALL.iter() {
            if a.job.get() == job && !asked.contains(&a) && !self.g.done.contains(&cat!("quest ", m.npc_key(), " ", a.name())) {
                if a.kind.get() == ask::Kind::LAIR && calm || a.kind.get() == ask::Kind::READ && (lair.is_null() || self.g.delve.deed(&lair).is(Delve::READ))
                    || a.kind.get() == ask::Kind::CARRY && ({ other = if !other.is_null() { other.clone() } else { self.near(&s) }; other.clone() }).is_null() { continue; }
                can.add(a);
            }
        }
        if can.is_empty() { return Ref::NULL; }
        let a: Ask = if job == Job::ELDER && !calm { Ask::THE_TROUBLE } else { can.get(r.next_int_below(can.size())) };
        if !can.contains(&a) { return Ref::NULL; }
        let q: Ref<Quest> = Quest::new();
        q.ask.set(a);
        q.who.set(m.npc_key());
        q.town.set(Settle::key(s.x.get(), s.z.get()));
        q.giver.set(m.name.get());
        q.home.set(s.name.get());
        q.hx.set(s.x.get());
        q.hz.set(s.z.get());
        q.day.set(self.g.day.get());
        q.seed.set(r.next_long());
        loop {
            q.name.set(Mob::st().NAMES[r.next_int_below(Mob::st().NAMES.len())].clone());
            if !(m.name.peek().starts_with(&q.name.get())) { break; }
        }
        if !lair.is_null() {
            q.lair.set(lair.name.get());
            q.way.set(Watch::of(t.lair.get()));
            if a.kind.get() == ask::Kind::LAIR || a.kind.get() == ask::Kind::READ {
                q.tx.set(lair.x.get());
                q.tz.set(lair.z.get());
                q.place.set(true);
            }
        }
        if !other.is_null() {
            q.other.set(other.name.get());
            if a.kind.get() == ask::Kind::CARRY {
                q.tx.set(other.x.get());
                q.tz.set(other.z.get());
                q.place.set(true);
            }
        }
        q.pay.set(if job == Job::CHILD { 1 } else {
            (match a.kind.get() {
                ask::Kind::BRING => { 10. + Shop::value(&items::Stack::new_2(a.what.get(), 1)) * a.n.get() as f64 * 1.7 }
                ask::Kind::HUNT => { 12. + actor::Kind::values()[a.what.get()].hp.get() * a.n.get() as f64 * 0.55 }
                ask::Kind::CARRY => { 25. + hypot((q.tx.get() - s.x.get()) as f64, (q.tz.get() - s.z.get()) as f64) / 22. }
                ask::Kind::LAIR => { 110. + lair.might.get() * 220. }
                ask::Kind::READ => { 60. + lair.might.get() * 60. }
                _ => unreachable!(),
            }) as i32
        });
        q
    }
    /// The nearest other village within a day's walk.
    pub fn near(&self, s: &Ref<town::Site>) -> Ref<town::Site> {
        let C: i32 = self.g.world.peek().main.spacing();
        let gx: i32 = floor_div(s.x.get(), C);
        let gz: i32 = floor_div(s.z.get(), C);
        let mut best: Ref<town::Site> = Ref::NULL;
        let mut d: f64 = 1e9;
        for i in -3..=3 {
            for j in -3..=3 {
                let o: Ref<town::Site> = if i == 0 && j == 0 { Ref::NULL } else { self.g.world.peek().gen_().site(gx + i, gz + j) };
                if o.is_null() { continue; }
                let e: f64 = hypot((o.x.get() - s.x.get()) as f64, (o.z.get() - s.z.get()) as f64);
                if e < d {
                    d = e;
                    best = o.clone();
                }
            }
        }
        best
    }
    // ------------------------------------------------------------ how it goes
    pub fn lair(&self, q: &Ref<Quest>) -> Ref<dungeon::Site> {
        let C: i32 = self.g.world.peek().main.spacing();
        self.g.world.peek().gen_().deep(0, floor_div(q.hx.get(), C), floor_div(q.hz.get(), C))
    }
    pub fn have(&self, q: &Ref<Quest>) -> i32 {
        match q.ask.get().kind.get() {
            ask::Kind::BRING => { min(q.ask.get().n.get(), self.g.player.peek().bag.count(q.ask.get().what.get())) }
            ask::Kind::HUNT => { min(q.ask.get().n.get(), q.have.get()) }
            ask::Kind::CARRY => { 1 }
            ask::Kind::LAIR => {
                let s: Ref<dungeon::Site> = self.lair(q);
                if !s.is_null() && self.g.delve.deed(&s).is(Delve::WON | Delve::PEACE) { 1 } else { 0 }
            }
            ask::Kind::READ => {
                let s: Ref<dungeon::Site> = self.lair(q);
                if !s.is_null() && self.g.delve.deed(&s).is(Delve::READ) { 1 } else { 0 }
            }
            _ => unreachable!(),
        }
    }
    pub fn ready(&self, q: &Ref<Quest>) -> bool { self.have(q) >= q.ask.get().n.get() }
    /// What has to be done, in a few words.
    pub fn task(&self, q: &Ref<Quest>) -> Str {
        let n: i32 = self.have(q);
        let a: Ask = q.ask.get();
        match a.kind.get() {
            ask::Kind::BRING => {
                if n >= a.n.get() {
                    cat!("Bring the ", Items::st().DEF[a.what.get()].clone().name, " to ", q.giver.get(), " in ", q.home.get())
                } else { cat!(Items::st().DEF[a.what.get()].clone().name, " ", n, " of ", a.n.get()) }
            }
            ask::Kind::HUNT => {
                if n >= a.n.get() { cat!("Tell ", q.giver.get(), " in ", q.home.get()) } else { cat!(Quests::foes(a.what.get()), " near ", q.home.get(), " ",
                    n, " of ", a.n.get()) }
            }
            ask::Kind::CARRY => { cat!("Speak to the elder of ", q.other.get()) }
            ask::Kind::LAIR => {
                if n > 0 { cat!("Tell ", q.giver.get(), " in ", q.home.get()) } else { cat!("End the trouble at ", q.lair.get()) }
            }
            ask::Kind::READ => {
                if n > 0 { cat!("Tell ", q.giver.get(), " in ", q.home.get()) } else { cat!("Read the old pages in ", q.lair.get()) }
            }
            _ => unreachable!(),
        }
    }
    pub fn foes(kind: i32) -> Str {
        match actor::Kind::values()[kind] {
            actor::Kind::WOLF => { s!("Wolves") }
            actor::Kind::GRUK => { s!("Gruks") }
            actor::Kind::GLOB => { s!("Globs") }
            actor::Kind::BONELING => { s!("Bonelings") }
            actor::Kind::BOAR => { s!("Tuskers") }
            actor::Kind::GOLEM => { s!("Golems") }
            actor::Kind::OGRE => { s!("Ogres") }
            actor::Kind::TROLL => { s!("Trolls") }
            actor::Kind::WEAVER => { s!("Weavers") }
            actor::Kind::WRAITH => { s!("Wraiths") }
            actor::Kind::HOUND => { s!("Crypt hounds") }
            actor::Kind::LYNX => { s!("Rime lynxes") }
            actor::Kind::BARROW => { s!("Barrow boars") }
            actor::Kind::COLOSSUS => { s!("Root colossi") }
            actor::Kind::TOLLKEEPER => { s!("Tollkeepers") }
            actor::Kind::LICH => { s!("Liches") }
            actor::Kind::HAG => { s!("Briar hags") }
            actor::Kind::SEXTON => { s!("Pale sextons") }
            actor::Kind::GUTTER => { s!("Gutterkin") }
            actor::Kind::WAX => { s!("Wax pilgrims") }
            actor::Kind::WIDOW => { s!("Iron widows") }
            actor::Kind::SALT => { s!("Saltbound") }
            actor::Kind::TOAD => { s!("Mire toads") }
            actor::Kind::BASILISK => { s!("Glass basilisks") }
            actor::Kind::DRAKE => { s!("Belfry drakes") }
            actor::Kind::MANTICORE => { s!("Manticores") }
            actor::Kind::HYDRA => { s!("Hydras") }
            actor::Kind::MOON => { s!("Moon eaters") }
            _ => { s!("Foes") }
        }
    }
    /// Where to go next, x and z.
    pub fn to(&self, q: &Ref<Quest>) -> Arr<f64> {
        if self.ready(q) && q.ask.get().kind.get() != ask::Kind::CARRY { arr![q.hx.get() as f64,
            q.hz.get() as f64] } else if q.place.get() { arr![q.tx.get() as f64, q.tz.get() as f64] } else { Arr::NULL }
    }
    pub fn killed(&self, m: &Ref<Mob>) {
        for q in self.open.look() {
            if q.ask.get().kind.get() != ask::Kind::HUNT || q.ask.get().what.get() != m.kind.get().ordinal() || q.have.get() >= q.ask.get().n.get()
                || hypot(m.m.x() - q.hx.get() as f64, m.m.z() - q.hz.get() as f64) > Quests::NEAR { continue; }
            q.have.add(1);
            self.g.hud.goal(&cat!(q.ask.get().title, ": ", if q.have.get() < q.ask.get().n.get() { cat!(q.have.get(), " of ",
                q.ask.get().n.get()) } else { cat!("go back to ", q.giver.get()) }));
            if q.have.get() == q.ask.get().n.get() {
                self.g.sound.ui(&s!("goal"), 0.35, 1.1);
                self.guide(q);
            }
        }
    }
    /// Marks the way on the map.
    pub fn guide(&self, q: &Ref<Quest>) {
        self.tracked.set(q.clone());
        let p: Arr<f64> = self.to(q);
        if !p.is_null() { self.g.mark.set(p.clone()); }
    }
    pub fn accept(&self, m: &Ref<Mob>, q: &Ref<Quest>) {
        self.offers.remove(&m.npc_key());
        self.open.add(q.clone());
        q.day.set(self.g.day.get());
        self.g.player.peek().lore.fresh.add(1);
        self.g.sound.ui(&s!("goal"), 0.35, 0.95);
        m.act(Gesture::NOD);
        m.set_trust(m.trust() + 0.5);
        self.guide(q);
        self.g.goal(&s!("quest"));
    }
    /// A promise is taken back. It costs a little trust, not more.
    pub fn drop_(&self, q: &Ref<Quest>) {
        self.open.remove(q);
        if self.tracked.get() == *q { self.tracked.set(if self.open.is_empty() { Ref::NULL } else { self.open.get(0) }); }
        self.g.done.add(cat!("asked ", q.who.get(), " ", (self.g.day.get() + floor_mod_l(q.who.get(), 3) as i32) / 3));
        self.offers.remove(&q.who.get());
        for m in self.g.mobs.look() {
            if m.npc_key() == q.who.get() && !m.life.peek().is_null() { m.set_trust(m.trust() - 1.); }
        }
    }
    /// The open promise this person is waiting for, or can take a delivery of.
    pub fn at(&self, m: &Ref<Mob>) -> Ref<Quest> {
        if m.life.peek().is_null() { return Ref::NULL; }
        for q in self.open.look() {
            if q.ask.get().kind.get() != ask::Kind::CARRY && q.who.get() == m.npc_key() { return q.clone(); }
        }
        if m.job() == Job::ELDER && !m.town().is_null() {
            for q in self.open.look() {
                if q.ask.get().kind.get() == ask::Kind::CARRY && Settle::key(q.tx.get(), q.tz.get()) == Settle::key(m.town().site.x.get(),
                    m.town().site.z.get()) { return q.clone(); }
            }
        }
        for q in self.open.look() {
            if q.who.get() == m.npc_key() { return q.clone(); }
        }
        Ref::NULL
    }
    pub fn here(&self, m: &Ref<Mob>, q: &Ref<Quest>) -> bool {
        self.ready(q) && (q.ask.get().kind.get() != ask::Kind::CARRY || m.job() == Job::ELDER && !m.town().is_null() && m.town().site.x.get() == q.tx.get()
            && m.town().site.z.get() == q.tz.get())
    }
    // ------------------------------------------------------------ promises kept
    /// Hands it in. Returns what the person says.
    pub fn finish(&self, m: &Ref<Mob>, q: &Ref<Quest>) -> Str {
        if !self.here(m, q) { return Str::NULL; }
        let a: Ask = q.ask.get();
        let p: Ref<Player> = self.g.player.get();
        if a.kind.get() == ask::Kind::BRING && !p.bag.take(a.what.get(), a.n.get()) { return Str::NULL; }
        self.open.remove(q);
        if self.tracked.get() == *q { self.tracked.set(if self.open.is_empty() { Ref::NULL } else { self.open.get(0) }); }
        let goal: Arr<f64> = self.g.mark.get();
        if !goal.is_null() && hypot(goal[0] - (if q.place.get() { q.tx.get() } else { q.hx.get() }) as f64,
            goal[1] - (if q.place.get() { q.tz.get() } else { q.hz.get() }) as f64) < 5. { self.g.mark.set(Arr::NULL); }
        let say: Str = q.fill(&a.thanks);
        self.put(&items::Stack::new_2(Items::PESO, q.pay.get()));
        self.g.done.add(cat!("quest ", q.who.get(), " ", a.name()));
        self.g.done.add(cat!("asked ", q.who.get(), " ", (self.g.day.get() + floor_mod_l(q.who.get(), 3) as i32) / 3));
        self.offers.remove(&q.who.get());
        self.past.add(Past::new(&a.title, q.giver.peek(), q.home.peek(), &say, self.g.day.get()));
        self.later.put_quiet(q.who.get(), q.fill(&a.later));
        for o in self.g.mobs.look() {
            if !o.life.peek().is_null() && (o.npc_key() == q.who.get() || *o == *m) { o.set_trust(min(20., o.trust() + 4.)); }
        }
        let home: Ref<town::Site> = self.g.world.peek().gen_().site(floor_div(q.hx.get(), self.g.world.peek().main.spacing()), floor_div(q.hz.get(),
            self.g.world.peek().main.spacing()));
        if !home.is_null() { self.g.renown_2(&home, 2); }
        if a.kind.get() == ask::Kind::CARRY && !m.town().is_null() { self.g.renown_2(&m.town().site, 2); }
        self.gift(m, if a.kind.get() == ask::Kind::CARRY { a.job.get() } else { m.job() }, &Random::new(q.seed.get()));
        p.growth.gain(30. + min(120., q.pay.get() as f64 * 0.3));
        self.g.sound.ui(&s!("goal"), 0.6, 1.);
        self.g.hud.goal(&cat!(a.title, " is done"));
        m.act(if m.job() == Job::CHILD { Gesture::GIGGLE } else { Gesture::CLAP });
        m.say(2.5);
        p.a.feel(face::Feel::JOY, 3.);
        self.g.goal(&s!("kept"));
        say
    }
    pub fn put(&self, s: &Ref<items::Stack>) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let k: Ref<items::Stack> = s.copy(s.n.get());
        self.g.hud.got(s);
        k.n.set(self.g.player.peek().bag.add(&k));
        if k.n.get() > 0 { self.g.drop_(&k, a.m.x(), a.m.y() + 1., a.m.z(), 0., 2., 0.); }
    }
    /// What somebody gives who has more than money: knowledge from the learned, good work from the craftsmen.
    pub fn gift(&self, m: &Ref<Mob>, job: Job, r: &Random) {
        let l: Ref<Lore> = self.g.player.peek().lore.clone();
        let luck: f64 = self.g.luck() + 2.;
        match job {
            Job::HERBALIST | Job::INNKEEPER | Job::BEEKEEPER => {
                let no: List<Brew> = List::new();
                for b in Brew::st().ALL.iter() {
                    if !l.knows(b) { no.add(b); }
                }
                if !no.is_empty() { l.learn(no.get(r.next_int_below(no.size()))); } else { self.put(&items::Stack::new_2(Brew::st().ALL[r.next_int_below(Brew::st().ALL.len())].item(), 2)); }
            }
            Job::ENCHANTER | Job::STARGAZER => {
                let no: List<Any> = List::new();
                for p in Power::values().iter() {
                    if p != Power::NONE && !l.knows_1(p) { no.add(Any::of(p)); }
                }
                for b in wear::Boon::values().iter() {
                    if b != wear::Boon::NONE && !l.knows_boon(b) { no.add(Any::of(b)); }
                }
                if no.is_empty() { self.put(&items::Stack::new_2(Items::LUMINITE_GEM, 3)); } else {
                    let o: Any = no.get(r.next_int_below(no.size()));
                    let mut p: Power = Default::default();
                    if o.bind_to(&mut p) { l.learn_1(p); } else { l.learn_boon(o.take::<wear::Boon>()); }
                }
            }
            Job::SMITH | Job::GUARD | Job::ELDER => {
                self.put(&items::Stack::new(&Loot::weapon_4(r, arr![items::Type::SWORD, items::Type::MACE, items::Type::SPEAR, items::Type::GREATSWORD,
                    items::Type::AXE][r.next_int_below(5)], Rarity::roll(r, luck), 2.)));
            }
            Job::MINER | Job::MASON | Job::CARPENTER => {
                self.put(&items::Stack::new(&Loot::weapon_4(r, if r.next_boolean() { items::Type::PICK } else { items::Type::AXE }, Rarity::roll(r, luck),
                    2.)));
            }
            Job::GUNSMITH => { self.put(&items::Stack::new(&Loot::weapon_4(r, items::Type::PISTOL, Rarity::roll(r, luck), 2.))); }
            Job::TAILOR | Job::HUNTER => { self.put(&items::Stack::new_1(&Loot::wear(r, Rarity::roll(r, luck), 1.6))); }
            Job::SCRIBE | Job::BARD => {
                for i in 0..40 {
                    let b: Book = Book::st().ALL[r.next_int_below(Book::st().ALL.len())];
                    if !l.books.contains(&b) {
                        self.g.later(1.2, &{
                            let l = l.clone();
                            fun!(move || { l.read(b); })
                        });
                        return;
                    }
                }
            }
            Job::CHILD => {}
            _ => {
                if r.next_int_below(3) > 0 { self.put(&items::Stack::new_2(Items::TONIC, 2)); }
            }
        }
    }
    /// Something this person still says about what the hero did, or null.
    pub fn memory(&self, m: &Ref<Mob>) -> Str { self.later.get(&m.npc_key()) }
    pub fn clear(&self) {
        self.open.clear();
        self.past.clear();
        self.later.clear();
        self.offers.clear();
        self.tracked.set(Ref::NULL);
        self.offers_for.set(-1);
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.open.size());
        for q in self.open.look() {
            o.write_utf(&q.ask.get().name());
            o.write_long(q.who.get());
            o.write_long(q.town.get());
            for s in arr![q.giver.get(), q.home.get(), q.other.get(), q.lair.get(), q.way.get(), q.name.get()].iter() { o.write_utf(&s); }
            for v in arr![q.hx.get(), q.hz.get(), q.tx.get(), q.tz.get(), if q.place.get() { 1 } else { 0 }, q.have.get(), q.day.get(),
                q.pay.get()].iter() { o.write_int(v); }
            o.write_long(q.seed.get());
        }
        o.write_int(self.open.index_of(&self.tracked.get()));
        o.write_int(self.past.size());
        for q in self.past.look() {
            o.write_utf(&q.title);
            o.write_utf(&q.giver);
            o.write_utf(&q.home);
            o.write_utf(&q.thanks);
            o.write_int(q.day);
        }
        o.write_int(self.later.size());
        for e in self.later.entries().iter() {
            o.write_long(e.get_key());
            o.write_utf(&e.get_value());
        }
    }
    pub fn read(&self, i: &Input) {
        self.clear();
        let mut n: i32 = i.read_int();
        for k in 0..n {
            let q: Ref<Quest> = Quest::new();
            let a: Str = i.read_utf();
            q.who.set(i.read_long());
            q.town.set(i.read_long());
            q.giver.set(i.read_utf());
            q.home.set(i.read_utf());
            q.other.set(i.read_utf());
            q.lair.set(i.read_utf());
            q.way.set(i.read_utf());
            q.name.set(i.read_utf());
            q.hx.set(i.read_int());
            q.hz.set(i.read_int());
            q.tx.set(i.read_int());
            q.tz.set(i.read_int());
            q.place.set(i.read_int() != 0);
            q.have.set(i.read_int());
            q.day.set(i.read_int());
            q.pay.set(i.read_int());
            q.seed.set(i.read_long());
            for x in Ask::st().ALL.iter() {
                if x.name().equals(&a) { q.ask.set(x); }
            }
            if !q.ask.get().is_null() { self.open.add(q.clone()); }
        }
        let t: i32 = i.read_int();
        self.tracked.set(if t < 0 || t >= self.open.size() { Ref::NULL } else { self.open.get(t) });
        n = i.read_int();
        for k in 0..n { self.past.add(Past::new(&i.read_utf(), &i.read_utf(), &i.read_utf(), &i.read_utf(), i.read_int())); }
        n = i.read_int();
        for k in 0..n { self.later.put_quiet(i.read_long(), i.read_utf()); }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Quest {
    pub ask: Var<Ask>,
    pub who: Var<i64>,
    pub town: Var<i64>,
    pub giver: Var<Str>,
    pub home: Var<Str>,
    pub other: Var<Str>,
    pub lair: Var<Str>,
    pub way: Var<Str>,
    pub name: Var<Str>,
    /// Middle of the giver's town.
    pub hx: Var<i32>,
    pub hz: Var<i32>,
    /// Where to go, when it is not just anywhere.
    pub tx: Var<i32>,
    pub tz: Var<i32>,
    pub place: Var<bool>,
    pub have: Var<i32>,
    pub day: Var<i32>,
    pub pay: Var<i32>,
    pub seed: Var<i64>,
}
impl rt::Obj for Quest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 354, name: "hp.Quests$Quest", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.ask, to); }
}
#[allow(dead_code)]
impl Quest {
    pub fn new() -> Ref<Quest> {
        let it = Ref::<Quest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.giver.set(s!(""));
        self.home.set(s!(""));
        self.other.set(s!(""));
        self.lair.set(s!(""));
        self.way.set(s!(""));
        self.name.set(s!(""));
    }
    /// Fills in the names.
    pub fn fill(&self, s: &Str) -> Str {
        s.replace(&s!("{town}"), &self.home.get()).replace(&s!("{other}"), &self.other.get()).replace(&s!("{lair}"), &self.lair.get()).replace(&s!("{way}"),
            &self.way.get()).replace(&s!("{name}"), &self.name.get())
    }
    pub fn text(&self) -> Str { self.fill(&self.ask.get().text) }
}

/// A promise that was kept.
#[derive(Default)]
#[repr(C)]
pub struct Past {
    pub title: Str,
    pub giver: Str,
    pub home: Str,
    pub thanks: Str,
    pub day: i32,
}
impl rt::Obj for Past {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 355, name: "hp.Quests$Past", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.title, &o.title) && rt::Key::same(&self.giver, &o.giver) && rt::Key::same(&self.home, &o.home) && rt::Key::same(&self.thanks,
            &o.thanks) && rt::Key::same(&self.day, &o.day))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.title)), rt::Key::hash(&self.giver)),
            rt::Key::hash(&self.home)), rt::Key::hash(&self.thanks)), rt::Key::hash(&self.day)))
    }
}
#[allow(dead_code)]
impl Past {
    pub fn new(title: &Str, giver: &Str, home: &Str, thanks: &Str, day: i32) -> Ref<Past> {
        Ref::new(Past { title: title.clone(), giver: giver.clone(), home: home.clone(), thanks: thanks.clone(), day })
    }
}

