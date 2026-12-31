#[allow(unused_imports)]
use crate::prelude::*;

/// What happens on the highest summits: who wakes up, who may take what, and what the hero has already seen.
#[derive(Default)]
#[repr(C)]
pub struct Heights {
    pub g: Fin<Ref<Game>>,
    pub t: Var<f64>,
    pub sign: Var<f64>,
    /// The summit the hero stands on, or null.
    pub here: Var<Ref<Summit>>,
    pub near: Var<Ref<Summit>>,
    pub close: Vol<List<Ref<Summit>>>,
    pub found: Vol<Fun<dyn Fn()>>,
    pub busy: Vol<bool>,
    pub look_t: Var<f64>,
    pub shown: Var<Ref<items::Stack>>,
    pub shown_of: Var<Ref<Summit>>,
    pub warned: Var<f64>,
}
impl rt::Obj for Heights {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 258, name: "hp.Heights", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.here, to);
        rt::cycles::see(&self.near, to);
        self.close.see(to);
        rt::cycles::see(&self.shown, to);
        rt::cycles::see(&self.shown_of, to);
    }
}
#[allow(dead_code)]
impl Heights {
    pub const TEAL: i32 = Hud::TEAL;
    pub const GOLD: i32 = Hud::GOLD;
    pub fn new(g: &Ref<Game>) -> Ref<Heights> {
        let it = Ref::<Heights>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.close.set(List::new());
        self.warned.set(-99.);
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.here.set(self.near.put(Ref::NULL));
        self.close.set(List::new());
        self.found.set(Default::default());
    }
    pub fn tag(s: &Ref<Summit>, what: &Str) -> Str { cat!(what, ":", s.site.x.get(), ":", s.site.z.get()) }
    /// Is something about this summit settled? hoard, blade, gift, seen
    pub fn is(&self, s: &Ref<Summit>, what: &Str) -> bool { self.g.done.contains(&Heights::tag(s, what)) }
    pub fn mark(&self, s: &Ref<Summit>, what: &Str) { self.g.done.add(Heights::tag(s, what)); }
    /// Summits the hero has stood on or heard of: x, z, type and name, for the map.
    pub fn known(&self) -> List<Arr<Any>> {
        let l: List<Arr<Any>> = List::new();
        for d in self.g.done.iter() {
            if d.starts_with(&s!("peak:")) {
                let p: Arr<Str> = d.split(&s!(":"));
                l.add(arr![Any::of(parse_int(&p[1].clone())), Any::of(parse_int(&p[2].clone())), Any::of(summit::Type::values()[parse_int(&p[3].clone())]),
                    Any::of(p[4].clone())]);
            }
        }
        l
    }
    pub fn learn(&self, s: &Ref<Summit>) {
        self.g.done.add(cat!("peak:", s.site.x.get(), ":", s.site.z.get(), ":", s.site.type_.get().ordinal(), ":", s.site.name.get()));
    }
    // ------------------------------------------------------------ every moment
    pub fn update(&self, dt: f64) {
        self.t.sub(dt);
        self.sign.sub(dt);
        self.look_t.sub(dt);
        let news: Fun<dyn Fn()> = self.found.get();
        if !news.is_null() {
            self.found.set(Default::default());
            (news)();
        }
        if !self.near.peek().is_null() { self.shine(self.near.peek(), dt); }
        if self.t.get() > 0. { return; }
        self.t.set(0.4);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.here.set(self.near.put(Ref::NULL));
        let mut best: f64 = 1e9;
        let w: Ref<World> = self.g.world.get();
        if self.look_t.get() <= 0. && !self.busy.get() {
            self.look_t.set(2.);
            self.busy.set(true);
            let x: f64 = a.m.x();
            let z: f64 = a.m.z();
            w.jobs.submit(30, &{
                let w = w.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let l: List<Ref<Summit>> = w.gen_().summits_near(x, z, 460.);
                            if this.g.world.get() == w { this.close.set(l.clone()); }
                            #[allow(unreachable_code)] Flow::On
                        });
                        this.busy.set(false);
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                })
            });
        }
        for s in self.close.get().iter() {
            let d: f64 = hypot(s.site.x.get() as f64 - a.m.x(), s.site.z.get() as f64 - a.m.z());
            if d < best {
                best = d;
                self.near.set(s.clone());
            }
            if d > 90. || !self.g.world.peek().ready(s.site.x.get() as f64, s.site.z.get() as f64) { continue; }
            if d < 24. && (a.m.y() - s.top.get() as f64).abs() < 14. {
                self.here.set(s.clone());
                if !self.is(&s, &s!("seen")) {
                    self.mark(&s, &s!("seen"));
                    self.learn(&s);
                    self.g.hud.banner(s.site.name.peek(), &s.site.type_.get().about);
                    self.g.sound.ui(&s!("goal"), 0.5, 0.6);
                    self.g.goal(&s!("summit"));
                    self.g.player.peek().growth.find(Growth::PLACE);
                    self.g.player.peek().growth.gain(60.);
                }
            }
            self.people(&s);
        }
    }
    pub fn there(&self, s: &Ref<Summit>, k: actor::Kind) -> bool {
        for m in self.g.mobs.look() {
            if m.peak.get() == *s && m.kind.get() == k { return true; }
        }
        false
    }
    pub fn people(&self, s: &Ref<Summit>) {
        match s.site.type_.get() {
            summit::Type::LAIR => {
                if self.g.peaceful.get() || self.is(s, &s!("slain")) || self.there(s, actor::Kind::DRAGON) { return; }
                let f: Ref<Fiend> = Fiend::new(&self.g, actor::Kind::DRAGON, s.bed.peek()[0], s.bed.peek()[1], s.bed.peek()[2]);
                let r: Random = Random::new(s.site.seed.get() as i64);
                f.hue(fiend::Breath::of(self.g.warmth(s.site.x.get() as f64, s.site.z.get() as f64), self.g.world.peek().biome(s.site.x.get() as f64,
                    s.site.z.get() as f64), &r));
                f.set_yaw(r.next_double() * 6.28);
                f.peak.set(s.clone());
                f.nest(s.bed.peek()[0], s.bed.peek()[1], s.bed.peek()[2], 1.2 + min(0.8, hypot(s.site.x.get() as f64, s.site.z.get() as f64) / 9000.));
                self.g.mobs.add(f.up_to::<Mob>().clone());
            }
            summit::Type::FORGE => {
                if self.g.peaceful.get() || self.is(s, &s!("blade")) || self.there(s, actor::Kind::GARGOYLE) { return; }
                let mut i: i32 = 0;
                for p in s.posts.iter() {
                    let f: Ref<Fiend> = Fiend::new(&self.g, actor::Kind::GARGOYLE, p[0], p[1] + 0.05, p[2]);
                    f.set_yaw(p[3]);
                    f.peak.set(s.clone());
                    f.set_might(0.9);
                    f.set_max(f.set_hp(f.kind.get().hp.get() * 1.5));
                    f.watcher.set(true);
                    f.stone.set(true);
                    f.name.set(arr![s!("The First Watcher"), s!("The Second Watcher"), s!("The Third Watcher"),
                        s!("The Last Watcher")][rt::num::inc(&mut i) & 3].clone());
                    self.g.mobs.add(f.up_to::<Mob>().clone());
                }
            }
            summit::Type::SAGE => {
                if self.there(s, actor::Kind::FOLK) { return; }
                let p: Arr<f64> = s.posts.get(0);
                let m: Ref<Mob> = Mob::new(&self.g, actor::Kind::FOLK, p[0], p[1], p[2]);
                m.folk(Job::STARGAZER, s.site.seed.get());
                m.peak.set(s.clone());
                m.set_rooted(true);
                m.set_yaw(p[3]);
                m.name.set(cat!(Mob::st().NAMES[floor_mod(s.site.seed.get(), Mob::st().NAMES.len())].clone(), " of the ", s.site.name.peek().substring(6),
                    " Garden"));
                self.g.mobs.add(m.clone());
            }
            _ => {}
        }
    }
    /// Signs that can be seen from the valleys: smoke over a dragon, sparks over the forge, petals over the garden.
    pub fn shine(&self, s: &Ref<Summit>, dt: f64) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let x: f64 = s.site.x.get() as f64 + 0.5;
        let z: f64 = s.site.z.get() as f64 + 0.5;
        let d: f64 = hypot(x - a.m.x(), z - a.m.z());
        let r: Random = self.g.rnd.clone();
        if s.site.type_.get() == summit::Type::FORGE && !self.is(s, &s!("blade")) && !s.altar.peek().is_null() && d < 60. {
            let y: f64 = s.altar.peek()[1] as f64 + 1.35 + 0.08 * (self.g.clock.get() * 1.7).sin();
            self.g.show(&self.blade(s), s.altar.peek()[0] as f64 + 0.5, y, s.altar.peek()[2] as f64 + 0.5);
            self.g.light(s.altar.peek()[0] as f64 + 0.5, y, s.altar.peek()[2] as f64 + 0.5, 1.2, 0.9, 2.4, 7.);
            if r.next_double() < dt * 9. {
                self.g.fx.add(Fx::STAR, s.altar.peek()[0] as f64 + 0.5 + r.next_gaussian() * 0.3, y + r.next_gaussian() * 0.3, s.altar.peek()[2] as f64 + 0.5
                    + r.next_gaussian() * 0.3, 0., 0.5, 0., 0.10, 1., 0xffd0b8ff_u32 as i32, 5., -0.1, 0.6);
            }
        }
        if self.sign.get() > 0. { return; }
        match s.site.type_.get() {
            summit::Type::LAIR => {
                self.sign.set(0.55);
                if !self.is(s, &s!("slain")) {
                    self.g.fx.add(Fx::SMOKE, x + r.next_gaussian(), (s.top.get() + 3) as f64, z + r.next_gaussian(), 0.4, 3.2, 0.3,
                        if d > 60. { 2.6 } else { 1.6 }, 24., 0xc0707078_u32 as i32, 0., 0., 0.);
                }
            }
            summit::Type::FORGE => {
                self.sign.set(0.25);
                if !self.is(s, &s!("blade")) && d > 40. {
                    self.g.fx.add(Fx::STAR, x + r.next_gaussian() * 2., (s.top.get() + 4) as f64 + r.next_double() * 30., z + r.next_gaussian() * 2., 0., 5.,
                        0., 1.1, 3., 0xffc0a8ff_u32 as i32, 6., -0.1, 0.3);
                }
            }
            summit::Type::SAGE => {
                self.sign.set(0.5);
                let q: f64 = r.next_double() * 6.283;
                if d < 90. {
                    self.g.fx.add(Fx::STAR, x + q.cos() * 8., (s.top.get() + 5) as f64, z + q.sin() * 8., 0.7, -0.6, 0.4, 0.10, 5., 0xfff8b0d0_u32 as i32,
                        0.6_f32 as f64, 0.02, 0.4);
                }
                if d < 60. && r.next_int_below(24) == 0 { self.g.sound.at(&s!("bell"), x - 5., (s.top.get() + 1) as f64, z + 3., 0.5, 1.6); }
            }
            _ => {}
        }
    }
    /// The blade of a star forge: always the same one, always legendary, and always worth the way.
    pub fn blade(&self, s: &Ref<Summit>) -> Ref<items::Stack> {
        if self.shown_of.get() != *s {
            self.shown_of.set(s.clone());
            let r: Random = Random::new(s.site.seed.get() as i64 * 31 + self.g.seed.get() as i64);
            let k: Arr<items::Type> = arr![items::Type::SWORD, items::Type::GREATSWORD, items::Type::SPEAR, items::Type::DAGGERS, items::Type::GREATAXE,
                items::Type::SCYTHE, items::Type::STAFF, items::Type::MACE];
            self.shown.set(items::Stack::new(&items::Tool::make(k[r.next_int_below(k.len())], 11, 5 + r.next_int_below(4), 1 + r.next_int_below(5),
                Rarity::LEGENDARY, &r)));
        }
        self.shown.get()
    }
    // ------------------------------------------------------------ things that can be used
    pub fn same(p: &Arr<i32>, x: i32, y: i32, z: i32) -> bool { !p.is_null() && p[0] == x && p[1] == y && p[2] == z }
    pub fn use_(&self, x: i32, y: i32, z: i32) -> Str {
        if self.here.peek().is_null() || self.here.peek().site.type_.get() != summit::Type::FORGE { return Str::NULL; }
        if Heights::same(self.here.peek().book.peek(), x, y, z) { return s!("read the smith's page"); }
        if !Heights::same(self.here.peek().altar.peek(), x, y, z) || self.is(self.here.peek(), &s!("blade")) { return Str::NULL; }
        if self.watched(self.here.peek()) { cat!("take ", self.blade(self.here.peek()).name()) } else if self.g.player.peek().bag.count(Items::RAW_STAR) >= 3 { cat!("give 3 star metal for ", self.blade(self.here.peek()).name()) } else { cat!("take ", self.blade(self.here.peek()).name()) }
    }
    /// Do the watchers still live?
    pub fn watched(&self, s: &Ref<Summit>) -> bool {
        for m in self.g.mobs.look() {
            if m.peak.get() == *s && m.kind.get() == actor::Kind::GARGOYLE && !m.dead() { return !m.down_to::<Fiend>().last().is_null(); }
        }
        false
    }
    pub fn used(&self, x: i32, y: i32, z: i32) -> bool {
        if self.use_(x, y, z).is_null() { return false; }
        let s: Ref<Summit> = self.here.get();
        if Heights::same(s.book.peek(), x, y, z) {
            if !self.is(&s, &s!("read")) {
                self.mark(&s, &s!("read"));
                self.g.player.peek().growth.find(Growth::PAGES);
            }
            self.g.menu.read(s.site.name.peek(), s.page.peek());
            return true;
        }
        let mut alive: bool = false;
        for m in self.g.mobs.look() { alive |= m.peak.get() == s && m.kind.get() == actor::Kind::GARGOYLE && !m.dead(); }
        if alive && !self.watched(&s) && self.g.player.peek().bag.count(Items::RAW_STAR) >= 3 {
            self.g.player.peek().bag.take(Items::RAW_STAR, 3);
            self.hand(&s);
            self.g.toast(&s!("The fire takes the metal. The watchers close their eyes"));
            for m in self.g.mobs.look() {
                let mut f: Ref<Fiend> = Default::default();
                if m.peak.get() == s && m.bind_to(&mut f) {
                    f.watcher.set(true);
                    f.calm(4000.);
                }
            }
            return true;
        }
        if alive && !self.watched(&s) && self.g.clock.get() - self.warned.get() > 12. {
            self.warned.set(self.g.clock.get());
            self.g.toast(&s!("The four at the corners are watching. Bring 3 raw star metal, or take it and answer for it"));
            self.g.sound.at(&s!("rock"), s.altar.peek()[0] as f64, s.altar.peek()[1] as f64, s.altar.peek()[2] as f64, 0.8, 0.7);
            return true;
        }
        self.hand(&s);
        if alive {
            self.g.shake(0.5);
            self.g.hud.banner(&s!("The watchers wake"), &s!("Four of them, and they have waited a long time"));
            for m in self.g.mobs.look() {
                let mut f: Ref<Fiend> = Default::default();
                if m.peak.get() == s && m.bind_to(&mut f) && !f.dead() { f.rouse(); }
            }
        }
        true
    }
    pub fn hand(&self, s: &Ref<Summit>) {
        let b: Ref<items::Stack> = self.blade(s).copy(1);
        b.tool.set(self.blade(s).tool.peek().copy());
        self.mark(s, &s!("blade"));
        if self.g.player.peek().bag.room(&b) {
            self.g.player.peek().bag.add(&b);
            self.g.hud.got(&b);
        } else {
            self.g.drop_(&b, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
        }
        self.g.sound.ui(&s!("goal"), 0.7, 1.2);
        self.g.hud.banner(&b.name(), &s!("Made of a fallen star"));
        self.g.goal(&s!("blade"));
        for i in 0..50 {
            self.g.fx.add(Fx::STAR, s.altar.peek()[0] as f64 + 0.5, s.altar.peek()[1] as f64 + 1.2, s.altar.peek()[2] as f64 + 0.5,
                self.g.rnd.next_gaussian() * 2., 1. + self.g.rnd.next_double() * 3., self.g.rnd.next_gaussian() * 2., 0.18, 1.4, 0xffd8c0ff_u32 as i32, 6., 1.,
                0.6);
        }
    }
    /// Somebody who belongs to a summit fell.
    pub fn fallen(&self, m: &Ref<Mob>, by: &Ref<Actor>) {
        if m.kind.get() != actor::Kind::DRAGON || self.is(m.peak.peek(), &s!("slain")) { return; }
        self.mark(m.peak.peek(), &s!("slain"));
        if *by != self.g.player.peek().a { return; }
        self.g.hud.banner(&s!("The hoard is yours"), &cat!(m.name.get(), " will not wake again"));
        self.g.player.peek().growth.gain(200.);
        self.g.goal(&s!("dragon"));
        self.g.delve.note(m.peak.peek().site.name.peek(), &cat!(m.name.get(), " slept here on the gold of many years. Not any more. People in the valleys will say that the smoke is gone, and somebody will ask who climbed up there."));
    }
    /// What the great chest of a summit holds on top of the rest: very rare at least, and often legendary.
    pub fn hoard(g: &Ref<Game>, b: &Ref<Bag>, r: &Random, x: i32, y: i32, z: i32) {
        for s in g.world.peek().gen_().summits_near(x as f64, z as f64, 30.).iter() {
            if Heights::same(s.chest.peek(), x, y, z) {
                {
                    let mut k: i32 = 0;
                    let n: i32 = if s.site.type_.get() == summit::Type::LAIR { 2 } else { 1 };
                    while k < n {
                        let q: Rarity = if r.next_double() < 0.08 + min(0.08, g.luck() * 0.01) { Rarity::LEGENDARY } else { Rarity::VERY_RARE };
                        {
                            let mut i: i32 = 0;
                            while i < b.s.len() {
                                if b.s[i].is_null() {
                                    b.s.set(i, Loot::prize(r, q, 5.));
                                    break;
                                }
                                i += 1;
                            }
                        }
                        k += 1;
                    }
                }
            }
        }
    }
    // ------------------------------------------------------------ the sage
    /// Talks to somebody who lives on a summit. True when that is who it was.
    pub fn talk(&self, m: &Ref<Mob>) -> bool {
        if m.peak.peek().is_null() || m.kind.get() != actor::Kind::FOLK { return false; }
        let s: Ref<Summit> = m.peak.get();
        m.act(Gesture::BOW);
        m.say(2.);
        m.cry(&s!("folk"), 0.9);
        let none: Fun<dyn Fn()> = Default::default();
        let l: List<Ref<choice::Answer>> = List::new();
        if self.is(&s, &s!("gift")) {
            l.add(choice::Answer::new(&s!("Sit for a while"), &s!("Rest until your heart is quiet, and wake up well rested"), &Ref::NULL, Heights::TEAL, &{
                let m = m.clone();
                let this = me(self);
                fun!(move || { this.rest(&m); })
            }));
            l.add(choice::Answer::new(&s!("Go down again"), &s!("The kettle stays warm"), &Ref::NULL, Heights::GOLD, &none));
            self.g.menu.choice.ask(m, m.name.peek(), &s!("You again. Good. The tea is the same as last time, and so is the view. Most things that matter are."), &l);
            return true;
        }
        if !self.is(&s, &s!("duel")) {
            l.add(choice::Answer::new(&s!("I am ready"), &s!("Your own shadow will stand up. It is as strong as you are"), &Ref::NULL, 0xffc0a0ff_u32 as i32, &{
                let m = m.clone();
                let s = s.clone();
                let this = me(self);
                fun!(move || { this.duel(&m, &s); })
            }));
            l.add(choice::Answer::new(&s!("Not yet"), &s!("Nobody up here is in a hurry"), &Ref::NULL, Heights::GOLD, &none));
            self.g.menu.choice.ask(m, m.name.peek(), &s!("You climbed all this way, so you want something. They all do. I have three gifts, and I give one of them to whoever has beaten the only thing that ever really stood in their way.\nShall I ask it to stand up?"), &l);
            return true;
        }
        let held: Ref<items::Tool> = self.g.player.peek().tool();
        let type_: items::Type = if held.is_null() || held.type_.get().digs() { items::Type::SWORD } else { held.type_.get() };
        let arm: Ref<items::Stack> = items::Stack::new(&Loot::weapon_4(&Random::new(s.site.seed.get() as i64 * 7 + type_.ordinal() as i64), type_,
            Rarity::LEGENDARY, 5.));
        l.add(choice::Answer::new(&arm.name(), &s!("Legendary. It was left here by somebody who no longer needed it"), &arm, Rarity::LEGENDARY.argb(), &{
            let s = s.clone();
            let m = m.clone();
            let arm = arm.clone();
            let this = me(self);
            fun!(move || {
                this.give(&s, &m);
                if this.g.player.peek().bag.room(&arm) {
                    this.g.player.peek().bag.add(&arm);
                    this.g.hud.got(&arm);
                } else { this.g.drop_(&arm, m.m.x(), m.m.y() + 1., m.m.z(), 0., 2., 0.); }
            })
        }));
        l.add(choice::Answer::new(&s!("What I know"), &s!("Two whole levels of experience"), &Ref::NULL, 0xffffd060_u32 as i32, &{
            let s = s.clone();
            let m = m.clone();
            let this = me(self);
            fun!(move || {
                this.give(&s, &m);
                let q: Ref<Growth> = this.g.player.peek().growth.clone();
                q.gain((Growth::need(q.level.get()) + Growth::need(q.level.get() + 1)) as f64);
            })
        }));
        l.add(choice::Answer::new(&s!("What I see from here"), &s!("Every town, summit and old place within three kilometres, on your map"),
            &items::Stack::new_2(Props::TELESCOPE, 1), Heights::TEAL, &{
            let s = s.clone();
            let m = m.clone();
            let this = me(self);
            fun!(move || {
                this.give(&s, &m);
                this.survey(s.site.x.get() as f64, s.site.z.get() as f64, 3000.);
            })
        }));
        self.g.menu.choice.ask(m, m.name.peek(), &s!("So. That was you, and you are still standing. Then you know something now that most people only suspect.\nChoose. I would not hurry."), &l);
        true
    }
    pub fn give(&self, s: &Ref<Summit>, m: &Ref<Mob>) {
        self.mark(s, &s!("gift"));
        m.act(Gesture::NOD);
        m.feel(face::Feel::GLAD, 4.);
        self.g.sound.ui(&s!("goal"), 0.6, 1.);
        self.g.goal(&s!("sage"));
    }
    pub fn rest(&self, m: &Ref<Mob>) {
        self.g.player.peek().rest();
        self.g.toast(&s!("You are well rested for 30 minutes"));
        m.act(Gesture::NOD);
    }
    /// The hero's own shadow, with the same weapon.
    pub fn duel(&self, m: &Ref<Mob>, s: &Ref<Summit>) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let f: Ref<Fiend> = Fiend::new(&self.g, actor::Kind::WRAITH, s.site.x.get() as f64 + 0.5, s.top.get() as f64 + 0.1, s.site.z.get() as f64 + 2.5);
        f.name.set(cat!(a.person.peek().name.get(), "'s Shadow"));
        f.peak.set(s.clone());
        f.shadow.set(true);
        f.set_scale(1.04);
        f.set_might(0.4 + self.g.player.peek().growth.level.get() as f64 * 0.06);
        f.set_max(f.set_hp(a.max() * 2.2 + 40.));
        if !self.g.player.peek().tool().is_null() { f.hold(&self.g.player.peek().tool().copy()); }
        f.f.peek().weapon.peek().damage.set(min(a.max() * 0.28, f.f.peek().weapon.peek().damage.get()));
        f.set_target(&f.set_last(&a));
        f.set_yaw(f.yaw_to(a.m.x(), a.m.z()));
        self.g.mobs.add(f.up_to::<Mob>().clone());
        self.g.hud.banner(f.name.peek(), &s!("It knows everything you are going to do"));
        self.g.sound.at(&s!("wraith"), f.m.x(), f.m.y() + 1., f.m.z(), 1., 0.7);
        self.g.fx.burst(Fx::PUFF, 30, f.m.x(), f.m.y() + 0.8, f.m.z(), 0.5, 1.4, 0.7, 1.4, 0xb0302848_u32 as i32, 0., -0.1);
        m.feel(face::Feel::CALM, 6.);
    }
    pub fn beaten(&self, shadow: &Ref<Mob>) {
        if shadow.peak.peek().is_null() { return; }
        self.mark(shadow.peak.peek(), &s!("duel"));
        self.g.hud.banner(&s!("It lies at your feet again"), &s!("Go and talk to the sage"));
        self.g.sound.ui(&s!("goal"), 0.6, 0.9);
    }
    /// Writes everything around a place on the map.
    pub fn survey(&self, x: f64, z: f64, rad: f64) {
        {
            let mut i: f64 = -rad;
            while i <= rad {
                {
                    let mut j: f64 = -rad;
                    while j <= rad {
                        if i * i + j * j <= rad * rad { self.g.known.add(Atlas::cell(x + i, z + j)); }
                        j += Atlas::KNOWN as f64;
                    }
                }
                i += Atlas::KNOWN as f64;
            }
        }
        let w: Ref<World> = self.g.world.get();
        w.jobs.submit(20, &{
            let w = w.clone();
            let this = me(self);
            fun!(move || {
                let l: List<Ref<dungeon::Site>> = w.gen_().deep_near(x, z, rad);
                let m: List<Ref<Summit>> = w.gen_().summits_near(x, z, rad);
                this.found.set({
                    let l = l.clone();
                    let m = m.clone();
                    let this = this.clone();
                    fun!(move || {
                        let mut n: i32 = 0;
                        for s in l.look() {
                            if !s.deep.get() {
                                this.g.delve.deed(s).flags.or(Delve::HEARD);
                                n += 1;
                            }
                        }
                        for s in m.look() {
                            this.learn(s);
                            n += 1;
                        }
                        this.g.toast(&cat!(n, " places are on your map now"));
                        this.g.sound.ui(&s!("open"), 0.6, 0.8);
                    })
                });
            })
        });
    }
}

