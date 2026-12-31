#[allow(unused_imports)]
use crate::prelude::*;

/// Lets Rust move creatures, think for them and fight for them, and does what is to be seen and heard of it. life.rs and mind.rs do the work; what they
/// replace stays in Mob and Swim for playing without Rust.
/// One scene is filled in before each call. Its slots have the order of Scene in life.rs: change both.
#[derive(Default)]
#[repr(C)]
pub struct Minds {
    pub g: Fin<Ref<Game>>,
    pub s: Fin<i64>,
    pub events: Fin<i64>,
    pub blow: Fin<i64>,
    pub mobs: Var<Seg>,
    pub drops: Var<Seg>,
    pub room: Fin<Seg>,
    pub mine: Fin<Arr<f64>>,
}
impl rt::Obj for Minds {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 318, name: "hp.Minds", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.mobs, to);
        rt::cycles::see(&self.drops, to);
        rt::cycles::see(&self.room, to);
        rt::cycles::see(&self.mine, to);
    }
}
/// What all of `Minds` share.
#[derive(Default)]
pub struct MindsStatics {
    /// -Dhp.minds=off: Java thinks, whatever else Rust does.
    pub OFF: Fin<bool>,
    pub NUMBERS: Fin<Count<i64>>,
}
static MINDS_STATICS: rt::shared::Statics<MindsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Minds {
    pub const HERO: i32 = 0;
    pub const MOBS: i32 = 1;
    pub const COUNT: i32 = 2;
    pub const DROPS: i32 = 3;
    pub const DROPPED: i32 = 4;
    pub const EVENTS: i32 = 5;
    pub const HAPPENED: i32 = 6;
    pub const DT: i32 = 7;
    pub const GO: i32 = 8;
    pub const RUN: i32 = 11;
    pub const DRIVE: i32 = 12;
    pub const JUMP: i32 = 13;
    pub const YAW: i32 = 14;
    pub const CROUCH: i32 = 15;
    pub const HIDDEN: i32 = 16;
    pub const PEACEFUL: i32 = 17;
    pub const QUIET: i32 = 18;
    pub const QUAD: i32 = 19;
    pub const TIME: i32 = 26;
    pub const CANCEL: i32 = 27;
    pub const REACH: i32 = 28;
    pub const BUSY: i32 = 29;
    pub const STRUCK_AT: i32 = 30;
    pub const AGAIN: i32 = 31;
    pub const SIZE: i32 = 32;
    pub const ROOM: i32 = 64;
    pub const BLOW: i32 = 23;
    // slots of a creature that only this class fills in, and what the facts mean, see life.rs
    pub const FACTS: i32 = 116;
    pub const DEN: i32 = 117;
    pub const PLACE: i32 = 118;
    pub const MARCHX: i32 = 119;
    pub const MARCHZ: i32 = 120;
    pub const FOE: i64 = 1;
    pub const OWN: i64 = 2;
    pub const STILL: i64 = 4;
    pub const SWIMS: i64 = 8;
    pub const PREY: i64 = 16;
    pub const MARCH: i64 = 32;
    pub const GUIDED: i64 = 64;
    pub const PEACE: i64 = 128;
    pub const LEAVING: i64 = 256;
    pub const RAID: i64 = 512;
    pub const HOME: i64 = 1024;
    pub const ANGRY: i64 = 2048;
    pub const GUARD: i64 = 4096;
    pub const HUNTED: i64 = 8192;
    pub const FOUR: i64 = (1_i32 << 14) as i64;
    pub const STRIKES: i64 = (1_i32 << 15) as i64;
    // events, see life.rs
    pub const E_SWIMS: i32 = 1;
    pub const E_SPLASH: i32 = 2;
    pub const E_RIPPLE: i32 = 3;
    pub const E_BUBBLE: i32 = 4;
    pub const E_DROWN: i32 = 5;
    pub const E_FELL: i32 = 6;
    pub const E_HOP: i32 = 7;
    pub const E_NOTICED: i32 = 8;
    pub const E_WARNS: i32 = 9;
    pub const E_SHOUT: i32 = 10;
    pub const E_UNARM: i32 = 11;
    pub const E_RISE: i32 = 12;
    pub const E_FRIGHT: i32 = 13;
    pub const E_TRUFFLE: i32 = 14;
    pub const E_EATS: i32 = 15;
    pub const E_BUMP: i32 = 16;
    pub const E_STRUCK: i32 = 17;
    pub const E_SNAPS: i32 = 18;
    pub const E_PRESS: i32 = 19;
    pub const E_THROW: i32 = 20;
    pub const E_ROCK: i32 = 21;
    pub const E_GUARD: i32 = 22;
    pub const E_VOICE: i32 = 23;
    // slots of a thing on the ground, see items.rs
    pub const LIFT: i32 = 8;
    pub const REST: i32 = 9;
    pub const SHOW: i32 = 10;
    pub const ID: i32 = 11;
    pub const N: i32 = 12;
    pub const MAX: i32 = 13;
    pub const PLAIN: i32 = 14;
    pub const SMELLS: i32 = 15;
    pub const GONE: i32 = 16;
    #[inline]
    pub fn st() -> &'static MindsStatics { MINDS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MindsStatics) {
        Fin::init(&st.OFF, s!("off").equals(&rt::text::setting(&s!("hp.minds"))));
        Fin::init(&st.NUMBERS, Count::<i64>::new(0));
    }
    pub fn new(g: &Ref<Game>) -> Ref<Minds> {
        let it = Ref::<Minds>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.mobs.set(Minds::many(64));
        self.drops.set(Minds::many(64));
        Fin::init(&self.mine, Arr::<f64>::new(8 * Minds::ROOM));
        Fin::init(&self.g, g.clone());
        Fin::init(&self.room, Minds::many((Minds::SIZE + 8 * Minds::ROOM + Minds::BLOW) as i64));
        Fin::init(&self.s, self.room.address());
        Fin::init(&self.events, self.s.get() + (8 * Minds::SIZE) as i64);
        Fin::init(&self.blow, self.events.get() + (64 * Minds::ROOM) as i64);
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::EVENTS, self.events.get());
    }
    /// A number that nothing else has, for dungeons and places.
    pub fn number() -> i64 { (Minds::st().NUMBERS.step(1) + 1) }
    pub fn many(n: i64) -> Seg { Seg::room(n * 8) }
    pub fn rust(&self) -> Ref<core::Stream> {
        let w: Ref<World> = self.g.world.get();
        if Minds::st().OFF.get() || w.is_null() || self.g.player.peek().is_null() || !Core::thinks() { Ref::NULL } else { w.S.clone() }
    }
    /// Whose record this is, or null when nobody has it any more.
    pub fn who(&self, rec: i64) -> Ref<Actor> {
        if rec == self.g.player.peek().a.rec.get() { return self.g.player.peek().a.clone(); }
        for m in self.g.mobs.look() {
            if m.rec.get() == rec { return m.up_to::<Actor>().clone(); }
        }
        for m in self.g.mobs.look() {
            let a: Ref<Actor> = m.known(rec);
            if !a.is_null() { return a; }
        }
        Ref::NULL
    }
    // ------------------------------------------------------------ what Rust has to know
    /// What others have to know about somebody.
    pub fn facts(&self, m: &Ref<Mob>) {
        let mut f: Ref<Fiend> = Default::default();
        let z: Ref<Fiend> = if m.bind_to(&mut f) { f.clone() } else { Ref::NULL };
        let own: bool = Tame::own(m.up_to::<Actor>());
        let mut k: i64 = if own { Minds::OWN } else if if !z.is_null() { m.kind.get().foe() && z.hostile() } else { m.outlaw()
            || m.kind.get().foe() } { Minds::FOE } else { 0 };
        if !z.is_null() && (z.stone.get() || z.asleep.get()) { k |= Minds::STILL; }
        if m.prey() { k |= Minds::PREY; }
        if !m.march.peek().is_null() {
            k |= Minds::MARCH;
            crate::engine::phys::body::Body::number_3(m.rec.get(), Minds::MARCHX, m.march.peek()[0]);
            crate::engine::phys::body::Body::number_3(m.rec.get(), Minds::MARCHZ, m.march.peek()[1]);
        }
        if self.g.watch.raids(m) { k |= Minds::RAID; }
        crate::engine::phys::body::Body::whole_3(m.rec.get(), Minds::DEN, if m.den.peek().is_null() { 0 } else { m.den.peek().number.get() });
        crate::engine::phys::body::Body::whole_3(m.rec.get(), Minds::PLACE, if m.place.peek().is_null() { 0 } else { m.place.peek().number.get() });
        crate::engine::phys::body::Body::whole_3(m.rec.get(), Minds::FACTS, k);
    }
    /// And what it has to know about itself.
    pub fn all(&self, m: &Ref<Mob>) {
        self.facts(m);
        let mut k: i64 = crate::engine::phys::body::Body::whole(m.rec.get(), Minds::FACTS);
        if m.swim.able() { k |= Minds::SWIMS; }
        if m.guided() { k |= Minds::GUIDED; }
        if !m.q.peek().is_null() { k |= Minds::FOUR; }
        if !m.f.peek().is_null() && !m.f.peek().attack.peek().is_null() { k |= Minds::STRIKES; }
        crate::engine::phys::body::Body::whole_3(m.rec.get(), Minds::FACTS, k);
    }
    pub fn scene(&self, m: &Ref<Mob>, dt: f64) {
        let n: i32 = self.g.mobs.size();
        if self.mobs.peek().byte_size() < n as i64 * 8 { self.mobs.set(Minds::many(n as i64 * 2)); }
        let at: i64 = self.mobs.peek().address();
        for i in 0..n { crate::engine::phys::body::Body::whole_3(at, i, self.g.mobs.at(i).rec.get()); }
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::HERO, self.g.player.peek().a.rec.get());
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::MOBS, at);
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::COUNT, n as i64);
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::DROPPED, 0);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::DT, dt);
        if !m.q.peek().is_null() {
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUAD, m.q.peek().turn.get());
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUAD + 1, m.q.peek().alert.get());
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUAD + 2, m.q.peek().graze.get());
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUAD + 3, m.q.peek().look.get());
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUAD + 4, m.q.peek().attack.get());
            crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::QUAD + 5, m.q.peek().kind.get() as i64);
            crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::QUAD + 6, m.q.peek().paw.get() as i64);
        }
    }
    pub fn back(&self, m: &Ref<Mob>) {
        if m.q.peek().is_null() { return; }
        m.q.peek().turn.set(crate::engine::phys::body::Body::number(self.s.get(), Minds::QUAD));
        m.q.peek().alert.set(crate::engine::phys::body::Body::number(self.s.get(), Minds::QUAD + 1));
        m.q.peek().look.set(crate::engine::phys::body::Body::number(self.s.get(), Minds::QUAD + 3));
        m.q.peek().graze.set(crate::engine::phys::body::Body::number(self.s.get(), Minds::QUAD + 2));
        m.q.peek().attack.set(crate::engine::phys::body::Body::number(self.s.get(), Minds::QUAD + 4));
        m.q.peek().kind.set(crate::engine::phys::body::Body::whole(self.s.get(), Minds::QUAD + 5) as i32);
        m.q.peek().paw.set(crate::engine::phys::body::Body::whole(self.s.get(), Minds::QUAD + 6) as i32);
    }
    pub fn things(&self) {
        let n: i32 = self.g.drops.size();
        if self.drops.peek().byte_size() < n as i64 * 8 { self.drops.set(Minds::many(n as i64 * 2)); }
        let at: i64 = self.drops.peek().address();
        for i in 0..n { crate::engine::phys::body::Body::whole_3(at, i, self.g.drops.at(i).rec.get()); }
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::DROPS, at);
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::DROPPED, n as i64);
    }
    // ------------------------------------------------------------ what Rust does. False or null: Java has to do it
    /// Mob.go.
    pub fn go(&self, m: &Ref<Mob>, dt: f64, wx: f64, wz: f64, face: f64) -> bool {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() || !m.seat.peek().is_null() { return false; }
        self.all(m);
        self.scene(m, dt);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::GO, wx);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::GO + 1, wz);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::GO + 2, face);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::DRIVE, if m.f.peek().is_null() { 0. } else { m.f.peek().drive() * m.size() * 0.8 });
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::JUMP, if m.horse.peek().is_null() { 7.6 } else { m.horse.peek().jump.get() });
        let k: i32 = r.think(Core::GO, m.rec.get(), self.s.get());
        if k == 0 { return false; }
        let sp: f64 = crate::engine::phys::body::Body::number(self.s.get(), Minds::GO);
        self.back(m);
        self.play(m, dt);
        if k == 2 && m.swim.in_() {
            self.scene(m, dt);
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::GO, sp);
            r.think(Core::SWUM, m.rec.get(), self.s.get());
            self.play(m, dt);
        }
        true
    }
    /// Mob.mind.
    pub fn mind(&self, m: &Ref<Mob>) -> bool {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return false; }
        for o in self.g.mobs.look() { self.facts(o); }
        self.all(m);
        self.scene(m, 0.);
        let p: Ref<Player> = self.g.player.get();
        let mut k: i64 = crate::engine::phys::body::Body::whole(m.rec.get(), Minds::FACTS);
        if !m.den.peek().is_null() && self.g.delve.peaceful(m.den.peek()) { k |= Minds::PEACE; }
        if !m.road.peek().is_null() && m.road.peek().leaving.get() { k |= Minds::LEAVING; }
        if !m.life.peek().is_null() && !m.life.peek().place.is_null() {
            k |= Minds::HOME;
            if self.g.places.angry(&m.life.peek().place) { k |= Minds::ANGRY; }
        }
        if m.kind.get() == actor::Kind::FOLK && m.job() == Job::GUARD {
            k |= Minds::GUARD;
            if !m.town().is_null() && self.g.renown(&m.town().site) <= Game::OUTLAW { k |= Minds::HUNTED; }
        }
        crate::engine::phys::body::Body::whole_3(m.rec.get(), Minds::FACTS, k);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::YAW, p.yaw.get());
        crate::engine::phys::body::Body::is_3(self.s.get(), Minds::CROUCH, p.crouch.get());
        crate::engine::phys::body::Body::is_3(self.s.get(), Minds::HIDDEN, p.perks.hidden());
        crate::engine::phys::body::Body::is_3(self.s.get(), Minds::PEACEFUL, self.g.peaceful.get());
        if m.foe() {
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::QUIET,
                (if p.crouch.get() { 0.5 } else { 1. }) * (p.perks.less(perk::Bonus::QUIET) * p.hush()));
        }
        if m.kind.get().hunter() && !self.g.drops.is_empty() {
            self.things();
            for d in self.g.drops.look() {
                crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::SMELLS, Mob::smells(d.s.peek().id.get()) as i64);
            }
        }
        if r.think(Core::MIND, m.rec.get(), self.s.get()) == 0 { return false; }
        self.back(m);
        self.play(m, 0.);
        true
    }
    /// Mob.roam.
    pub fn roam(&self, m: &Ref<Mob>, dt: f64, run: f64) -> Arr<f64> {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return Arr::NULL; }
        self.all(m);
        self.scene(m, dt);
        crate::engine::phys::body::Body::number_3(self.s.get(), Minds::RUN, run);
        if r.think(Core::ROAM, m.rec.get(), self.s.get()) == 0 { Arr::NULL } else { self.way() }
    }
    pub fn way(&self) -> Arr<f64> {
        arr![crate::engine::phys::body::Body::number(self.s.get(), Minds::GO), crate::engine::phys::body::Body::number(self.s.get(), Minds::GO + 1),
            crate::engine::phys::body::Body::number(self.s.get(), Minds::GO + 2)]
    }
    /// Mob.duel.
    pub fn duel(&self, m: &Ref<Mob>, dt: f64, run: f64) -> Arr<f64> {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return Arr::NULL; }
        {
            let mut again: i32 = 0;
            loop {
                let o: Ref<Actor> = m.target();
                self.all(m);
                self.scene(m, dt);
                crate::engine::phys::body::Body::number_3(self.s.get(), Minds::RUN, run);
                crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::AGAIN, again as i64);
                let f: Ref<Fighter> = m.f.get();
                let strikes: bool = !f.is_null() && !f.attack.peek().is_null();
                crate::engine::phys::body::Body::is_3(self.s.get(), Minds::STRUCK_AT, !o.f.peek().is_null() && !o.f.peek().attack.peek().is_null());
                if !f.is_null() {
                    crate::engine::phys::body::Body::number_3(self.s.get(), Minds::TIME, if strikes { f.time.get() } else { 0. });
                    crate::engine::phys::body::Body::number_3(self.s.get(), Minds::CANCEL, if strikes { f.attack.peek().cancel.get() } else { 0. });
                    crate::engine::phys::body::Body::number_3(self.s.get(), Minds::REACH, m.reach());
                    crate::engine::phys::body::Body::is_3(self.s.get(), Minds::BUSY, m.busy());
                }
                let k: i32 = r.think(Core::DUEL, m.rec.get(), self.s.get());
                if k == 0 { return Arr::NULL; }
                let w: Arr<f64> = self.way();
                self.back(m);
                self.play(m, dt);
                if k == 1 { return w; }
                let dx: f64 = o.m.x() - m.m.x();
                let dz: f64 = o.m.z() - m.m.z();
                let d: f64 = hypot(dx, dz) + 1e-6;
                let gap: f64 = d - o.m.w() - m.m.w();
                if if !m.q.peek().is_null() { Wild::power(m, &o, gap, dx / d, dz / d) } else { Wild::feat(m, &o, gap, dx / d, dz / d) } { return arr![0., 0.,
                    w[2]]; }
                again += 1;
            }
        }
    }
    /// 1 when it sees the other one, 0 when not, -1 when Java has to look.
    pub fn sees(&self, m: &Ref<Mob>, o: &Ref<Actor>, r: f64) -> i32 {
        let c: Ref<core::Stream> = self.rust();
        if c.is_null() { -1 } else { c.sees(m.rec.get(), o.rec.get(), r) }
    }
    // ------------------------------------------------------------ what is to be seen and heard
    pub fn play(&self, m: &Ref<Mob>, dt: f64) {
        let n: i32 = crate::engine::phys::body::Body::whole(self.s.get(), Minds::HAPPENED) as i32;
        if n == 0 { return; }
        let l: Arr<f64> = if n > 4 { Arr::<f64>::new(8 * n) } else { self.mine.copy() };
        // what happens may lead to more, which needs the scene
        for i in 0..8 * n { l.set(i, crate::engine::phys::body::Body::number(self.events.get(), i)); }
        for i in 0..n {
            let k: i32 = i * 8;
            let a: f64 = l[k + 1];
            let b: f64 = l[k + 2];
            let c: f64 = l[k + 3];
            let d: f64 = l[k + 4];
            match l[k] as i32 {
                Minds::E_SWIMS => {
                    if !m.f.peek().is_null() {
                        m.f.peek().travel.swim.set(a != 0.);
                        m.f.peek().flow.change();
                    }
                }
                Minds::E_SPLASH => { m.swim.splashes(); }
                Minds::E_RIPPLE => { m.swim.ripples(); }
                Minds::E_BUBBLE => { m.swim.bubbles(a, b); }
                Minds::E_DROWN => { m.swim.chokes(); }
                Minds::E_FELL => { m.fallen(a != 0., dt); }
                Minds::E_HOP => { m.hopped(); }
                Minds::E_NOTICED => { self.g.noticed(m); }
                Minds::E_WARNS => { m.warns(); }
                Minds::E_SHOUT => { m.cry(&s!("shout"), 1.); }
                Minds::E_UNARM => { m.hold(&Ref::NULL); }
                Minds::E_RISE => { m.rises(self.g.mobs.at(a as i32).up_to::<Actor>()); }
                Minds::E_FRIGHT => { m.frightened(); }
                Minds::E_TRUFFLE => { m.truffle(); }
                Minds::E_EATS => {
                    let f: Ref<game::Drop> = self.g.drops.get(a as i32);
                    if f.s.peek().n.dec() - 1 <= 0 { self.g.drops.remove(&f); }
                    m.eat();
                }
                Minds::E_BUMP => {
                    if !m.target().is_null() { m.bump_5(&m.target(), a, b, c, d); }
                }
                Minds::E_STRUCK => {
                    if !m.target().is_null() { m.strikes_5(&m.target(), a, b, c, d); }
                }
                Minds::E_SNAPS => { self.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + 0.7, m.m.z(), a, b); }
                Minds::E_PRESS => { m.f.peek().press(a as i32); }
                Minds::E_THROW => { m.throwing(); }
                Minds::E_ROCK => { m.throws_at(&m.target(), a, b, c); }
                Minds::E_GUARD => { m.f.peek().guard.set(true); }
                Minds::E_VOICE => { self.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + m.m.h() * b, m.m.z(), a, c); }
                _ => { Ex::text(ExKind::IllegalState, &cat!("no such event: ", l[k])).throw(); }
            }
        }
    }
    // ------------------------------------------------------------ blows. The slots of one have the order of Blow in harm.rs: change both
    pub fn blow(&self, b: &Ref<actor::Blow>, d: f64) {
        crate::engine::phys::body::Body::number_3(self.blow.get(), 0, d);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 1, b.push.get());
        crate::engine::phys::body::Body::number_3(self.blow.get(), 2, b.lift.get());
        crate::engine::phys::body::Body::number_3(self.blow.get(), 3, b.dx.get());
        crate::engine::phys::body::Body::number_3(self.blow.get(), 4, b.dz.get());
        crate::engine::phys::body::Body::whole_3(self.blow.get(), 5, b.gem.get() as i64);
    }
    /// Actor.wound.
    pub fn wound(&self, a: &Ref<Actor>, b: &Ref<actor::Blow>, starter: bool, head: bool, guards: bool, fit: f64, weak: f64, kept: f64, deal: f64, plate: f64,
        cost: f64) -> Arr<f64> {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return Arr::NULL; }
        self.blow(b, b.damage.get());
        crate::engine::phys::body::Body::whole_3(self.blow.get(), 6, ((if starter { 1 } else { 0 }) + (if !b.magic.get() && !b.fists.get() { 2 } else { 0 })
            + (if head { 4 } else { 0 }) + (if b.bullet.get() { 8 } else { 0 }) + (if guards { 16 } else { 0 })) as i64);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 7, (if starter { self.g.player.peek().growth.level.get() } else { 0 }) as f64);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 8, fit);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 9, weak);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 10, kept);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 11, deal);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 12, if guards { a.f.peek().guard_time.get() } else { 0. });
        crate::engine::phys::body::Body::number_3(self.blow.get(), 13, if guards { a.f.peek().stamina.get() } else { 0. });
        crate::engine::phys::body::Body::number_3(self.blow.get(), 14, plate);
        crate::engine::phys::body::Body::number_3(self.blow.get(), 15, cost);
        if r.think(Core::WOUND, a.rec.get(), self.blow.get()) == 0 { return Arr::NULL; }
        let held: i32 = crate::engine::phys::body::Body::whole(self.blow.get(), 16) as i32;
        b.push.set(crate::engine::phys::body::Body::number(self.blow.get(), 1));
        b.lift.set(crate::engine::phys::body::Body::number(self.blow.get(), 2));
        arr![crate::engine::phys::body::Body::number(self.blow.get(), 0), held as f64, crate::engine::phys::body::Body::number(self.blow.get(), 13)]
    }
    /// Actor.hit.
    pub fn hit(&self, a: &Ref<Actor>, b: &Ref<actor::Blow>, d: f64) -> bool {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return false; }
        self.blow(b, d);
        r.think(Core::HIT, a.rec.get(), self.blow.get()) != 0
    }
    /// Actor.ails.
    pub fn ails(&self, a: &Ref<Actor>, dt: f64) -> bool {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return false; }
        let fire: f64 = (if self.g.fx.has(&s!("Fire")) { 16 } else { 30 }) as f64;
        let stars: f64 = (if self.g.fx.has(&s!("Stun")) { 0 } else { -1 }) as f64;
        {
            let mut step: i32 = 0;
            loop {
                // a blow in between writes over this one
                crate::engine::phys::body::Body::number_3(self.blow.get(), 7, stars);
                crate::engine::phys::body::Body::number_3(self.blow.get(), 17, dt);
                crate::engine::phys::body::Body::number_3(self.blow.get(), 18, fire);
                crate::engine::phys::body::Body::whole_3(self.blow.get(), 19, step as i64);
                let k: i32 = r.think(Core::AILS, a.rec.get(), self.blow.get());
                step = crate::engine::phys::body::Body::whole(self.blow.get(), 19) as i32;
                if k == 0 { return true; }
                if k == 2 || k == 4 || k == 6 {
                    a.ail(&(if k == 2 { s!("BLEED") } else if k == 4 { s!("POISON") } else { s!("FIRE") }),
                        crate::engine::phys::body::Body::number(self.blow.get(), 0));
                    if a.dead() { return true; }
                } else {
                    a.shows(k, crate::engine::phys::body::Body::number(self.blow.get(), 20), crate::engine::phys::body::Body::number(self.blow.get(), 21),
                        crate::engine::phys::body::Body::number(self.blow.get(), 22));
                }
            }
        }
    }
    // ------------------------------------------------------------ things on the ground
    /// Game.items.
    pub fn items(&self, dt: f64, reach: f64) -> bool {
        let r: Ref<core::Stream> = self.rust();
        if r.is_null() { return false; }
        let n: i32 = self.g.drops.size();
        if n == 0 { return true; }
        let all: Arr<Ref<game::Drop>> = self.g.drops.to_arr();
        for d in all.slice() {
            crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::ID, d.s.peek().id.get() as i64);
            crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::N, d.s.peek().n.get() as i64);
            crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::MAX, d.s.peek().max() as i64);
            crate::engine::phys::body::Body::is_3(d.rec.get(), Minds::PLAIN, d.s.peek().tool.peek().is_null() && d.s.peek().wear.peek().is_null()
                && d.s.peek().id.get() != Items::PESO);
            crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::GONE, 0);
        }
        self.things();
        crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::HERO, self.g.player.peek().a.rec.get());
        let mut from: i32 = n - 1;
        let mut phase: i32 = 0;
        loop {
            crate::engine::phys::body::Body::number_3(self.s.get(), Minds::DT, dt);
            let k: i32 = r.items(self.s.get(), from, phase, reach);
            if k == -2 { return false; }
            if k == -1 { break; }
            let d: Ref<game::Drop> = all[{ from = k >> 2; from }].clone();
            crate::engine::phys::body::Body::whole_3(self.s.get(), Minds::DROPPED, n as i64);
            if k & 3 == 1 { phase = if self.g.player.peek().bag.room(d.s.peek()) { 1 } else { 2 }; } else {
                let left: bool = self.g.got(&d);
                crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::N, d.s.peek().n.get() as i64);
                if left { phase = 3; } else {
                    crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::GONE, 1);
                    crate::engine::phys::body::Body::whole_3(d.rec.get(), Minds::N, 0);
                    from -= 1;
                    phase = 0;
                    if from < 0 { from = -1; }
                }
            }
        }
        let mut any: bool = false;
        for d in all.slice() {
            let gone: i64 = crate::engine::phys::body::Body::whole(d.rec.get(), Minds::GONE);
            any |= gone != 0;
            if gone == 2 { self.g.burnt(d); }
            if gone == 0 { d.s.peek().n.set(crate::engine::phys::body::Body::whole(d.rec.get(), Minds::N) as i32); }
        }
        if any {
            self.g.drops.remove_if(|d: &Ref<game::Drop>| crate::engine::phys::body::Body::whole(d.rec.get(), Minds::GONE) != 0);
        }
        true
    }
}

