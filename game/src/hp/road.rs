#[allow(unused_imports)]
use crate::prelude::*;

/// People on the way. Travellers walk from one village to the next, trade, and tell what they have seen. Thieves live off
/// travellers: some with quick fingers, some with a blade. All of them are ordinary villagers with a road instead of a home.
#[derive(Default)]
#[repr(C)]
pub struct Road {
    pub g: Fin<Ref<Game>>,
    pub next: Var<f64>,
    pub t: Var<f64>,
    pub busy: Vol<bool>,
    /// Results from other threads, picked up by the next update.
    pub ready: Fin<Deque<Fun<dyn Fn()>>>,
    // ------------------------------------------------------------ who comes along
    /// Nobody comes along by chance: for test scenes and stories that must not be disturbed.
    pub quiet: Var<bool>,
    /// What the next one on the road is: 0 a human, 1 to 5 one of the lizard folk.
    pub kin: Var<i32>,
}
impl rt::Obj for Road {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 363, name: "hp.Road", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.ready, to);
    }
}
/// What all of `Road` share.
#[derive(Default)]
pub struct RoadStatics {
    pub TRADES: Fin<Arr<Job>>,
    pub WHY: Fin<Arr<Str>>,
}
static ROAD_STATICS: rt::shared::Statics<RoadStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Road {
    #[inline]
    pub fn st() -> &'static RoadStatics { ROAD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RoadStatics) {
        Fin::init(&st.TRADES, arr![Job::SMITH, Job::ENCHANTER, Job::TAILOR, Job::HUNTER, Job::BAKER, Job::JEWELLER, Job::HERBALIST, Job::MERCHANT]);
        Fin::init(&st.WHY, arr![s!("My sister married there, and I have not seen the child yet"),
            s!("They say the well there never freezes. I mean to find out"), s!("I owe somebody an apology, and it is a long walk, which helps"),
            s!("The harvest needs hands, and I have two"), s!("I am carrying letters. No, I do not read them. Not all of them"),
            s!("I was born there. I want to see whether the big tree is still standing")]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Road> {
        let it = Ref::<Road>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.next.set(45.);
        Fin::init(&self.ready, Deque::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.next.set(45.);
        self.ready.clear();
    }
    pub fn update(&self, dt: f64) {
        {
            let mut r: Fun<dyn Fn()> = Default::default();
            while !({ r = self.ready.poll(); r.clone() }).is_null() { (r)(); }
        }
        self.t.sub(dt);
        self.next.sub(dt);
        if self.t.get() > 0. { return; }
        self.t.set(0.5);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if self.quiet.get() || self.next.get() > 0. || self.busy.get() || a.dead() || self.g.state.get() != Game::PLAY { return; }
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        let q: Ref<Gen> = self.g.world.peek().main.clone();
        self.next.set(12.);
        if self.g.delve.holds(x, a.m.y() + 1., z) || a.m.y() < q.column(x, z, &gen_::Col::new()).h.get() - 7. || !q.town_at(x, z, 50.).is_null()
            || !self.g.places.here.peek().is_null() { return; }
        let mut n: i32 = 0;
        for m in self.g.mobs.look() {
            if !m.road.peek().is_null() && !m.dead() { n += 1; }
        }
        if n > 2 { return; }
        self.next.set(33. + self.g.rnd.next_double() * 60.);
        let night: bool = self.g.time.get() < 0.24 || self.g.time.get() > 0.77;
        let mut k: i32 = self.g.rnd.next_int_below(100);
        if self.g.peaceful.get() || self.g.quiet_spawn.get() > 0. || self.g.day.get() == 1 && self.g.play_time.get() < 240. { k = 0; }
        if k < 69 { self.traveller(false); } else if k < (if night { 91 } else { 95 }) { self.traveller(true); } else if k < 98 { self.cutpurse(); } else if k == 98 { self.robbers(2); } else if night && self.g.day.get() > 1 { self.assassin(); } else { self.ambush(); }
    }
    /// A place on open ground some way off, or null. dir: which way from the hero, NaN for any.
    pub fn spot(&self, dir: f64, near: f64, far: f64) -> Arr<f64> {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        for i in 0_i32..24 {
            let d: f64 = if dir.is_nan() { self.g.rnd.next_double() * 6.283 } else { dir + self.g.rnd.next_gaussian() * 0.4 };
            let r: f64 = near + self.g.rnd.next_double() * (far - near);
            let x: f64 = a.m.x() + d.sin() * r;
            let z: f64 = a.m.z() + d.cos() * r;
            if !self.g.world.peek().ready(x, z) { continue; }
            let y: f64 = self.g.world.peek().floor(x, (Blocks::H - 6) as f64, z);
            if y > Blocks::SEA as f64 + 0.4 && (y - a.m.y()).abs() < 16. && self.g.world.peek().id(x.floor() as i32, (y - 0.3).floor() as i32,
                z.floor() as i32) < 32 { return arr![x, y + 0.05, z]; }
        }
        Arr::NULL
    }
    /// Now and then it is one of the lizard folk, and often so near one of their villages.
    pub fn who(&self, at: &Arr<f64>) {
        let near: bool = !self.g.world.peek().main.wells_near(at[0], at[2], 420.).is_empty();
        self.kin.set(if self.g.rnd.next_int_below(100) < (if near { 45 } else { 14 }) { 1 + self.g.rnd.next_int_below(5) } else { 0 });
    }
    pub fn person(&self, p: Part, j: Job, at: &Arr<f64>) -> Ref<Mob> {
        let m: Ref<Mob> = Mob::new(&self.g, actor::Kind::FOLK, at[0], at[1], at[2]);
        m.road.set(Walk::new(p, j));
        m.set_npc_key(self.g.rnd.next_long() | 1_i64 << 62);
        m.folk(j, self.g.rnd.next_int_below(1_i32 << 20) | self.kin.get() << 20);
        m.set_hx(at[0]);
        m.set_hy(at[1]);
        m.set_hz(at[2]);
        m.set_yaw(m.yaw_to(self.g.player.peek().a.m.x(), self.g.player.peek().a.m.z()));
        m.road.peek().band.peek().add(m.clone());
        self.g.mobs.add(m.clone());
        m
    }
    /// Somebody on the way to the nearest village that is not behind them.
    pub fn traveller(&self, peddler: bool) -> Ref<Mob> {
        let at: Arr<f64> = self.spot(f64::NAN, 42., 62.);
        if at.is_null() { return Ref::NULL; }
        self.who(&at);
        let m: Ref<Mob> = self.person(if peddler { Part::PEDDLER } else { Part::TRAVELLER },
            if peddler { Road::st().TRADES[self.g.rnd.next_int_below(Road::st().TRADES.len())] } else if self.g.rnd.next_int_below(3) == 0 { Job::HUNTER } else { Job::VILLAGER }, &at);
        let w: Ref<Walk> = m.road.get();
        w.why.set(Road::st().WHY[self.g.rnd.next_int_below(Road::st().WHY.len())].clone());
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        // walks past the hero until the way is known
        w.to.set(arr![a.m.x() * 2. - at[0], a.m.z() * 2. - at[2]]);
        let here: Ref<World> = self.g.world.get();
        self.busy.set(true);
        here.jobs.submit(30, &{
            let here = here.clone();
            let at = at.clone();
            let a = a.clone();
            let w = w.clone();
            let this = me(self);
            fun!(move || {
                {
                    let end = attempt(|| -> Flow<()> {
                        let q: Ref<Gen> = here.gen_();
                        let cx: i32 = floor_div(at[0] as i32, q.spacing());
                        let cz: i32 = floor_div(at[2] as i32, q.spacing());
                        let mut b: Ref<town::Site> = Ref::NULL;
                        let mut bd: f64 = 1e18;
                        for i in -1..=1 {
                            for k in -1..=1 {
                                let s: Ref<town::Site> = q.site(cx + i, cz + k);
                                if s.is_null() { continue; }
                                let d: f64 = hypot(s.x.get() as f64 - at[0], s.z.get() as f64 - at[2]);
                                let to_hero: f64 = hypot(s.x.get() as f64 - a.m.x(), s.z.get() as f64 - a.m.z());
                                if d > 90. && (d + (if to_hero > d { 400 } else { 0 }) as f64) < bd {
                                    bd = d + (if to_hero > d { 400 } else { 0 }) as f64;
                                    b = s.clone();
                                }
                            }
                        }
                        if !b.is_null() {
                            w.to_name.set(b.name.get());
                            w.to.set(arr![b.x.get() as f64, b.z.get() as f64]);
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    this.busy.set(false);
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
            })
        });
        m
    }
    /// Looks like any other traveller, but takes more interest in the hero's bag than in the road.
    pub fn cutpurse(&self) -> Ref<Mob> {
        let at: Arr<f64> = self.spot(f64::NAN, 34., 50.);
        if at.is_null() { return Ref::NULL; }
        self.who(&at);
        let m: Ref<Mob> = self.person(Part::CUTPURSE, Job::VILLAGER, &at);
        if m.lizard() < 0 { m.wear.set(arr![s!("hood"), s!("scarf")]); }
        m.nature.set(face::Feel::CURIOUS);
        m.set_max(m.set_hp(30.));
        m
    }
    // A lone night encounter. The player sees a warning before combat starts.
    pub fn assassin(&self) -> Ref<Mob> {
        let at: Arr<f64> = self.spot(f64::NAN, 36., 52.);
        if at.is_null() { return Ref::NULL; }
        self.who(&at);
        let m: Ref<Mob> = self.person(Part::ASSASSIN, Job::HUNTER, &at);
        m.name.set(cat!(m.name.get(), " the Nightblade"));
        if m.lizard() < 0 { m.wear.set(arr![s!("hood"), s!("scarf")]); }
        m.set_max(m.set_hp((38 + min(18, self.g.player.peek().growth.level.get())) as f64));
        m.hold(&Loot::weapon_4(&m.rnd, items::Type::DAGGERS, Rarity::UNCOMMON, 2.));
        m.f.peek().weapon.peek().damage.set(4.8);
        m
    }
    pub fn robbers(&self, n: i32) -> List<Ref<Mob>> {
        let at: Arr<f64> = self.spot(f64::NAN, 36., 52.);
        if at.is_null() { return List::new(); }
        let l: List<Ref<Mob>> = self.band(n, &at);
        l
    }
    pub fn band(&self, n: i32, at: &Arr<f64>) -> List<Ref<Mob>> {
        let l: List<Ref<Mob>> = List::new();
        let might: f64 = min(1.1, 0.15 + self.g.player.peek().growth.level.get() as f64 * 0.05);
        let arms: Arr<items::Type> = arr![items::Type::SWORD, items::Type::DAGGERS, items::Type::AXE, items::Type::MACE, items::Type::SPEAR];
        for i in 0_i32..n {
            let mut x: f64 = at[0] + (if i == 0 { 0. } else { self.g.rnd.next_gaussian() * 1.8 });
            let mut z: f64 = at[2] + (if i == 0 { 0. } else { self.g.rnd.next_gaussian() * 1.8 });
            let mut y: f64 = self.g.world.peek().floor(x, at[1] + 3., z);
            if y < 0. || (y - at[1]).abs() > 3. {
                x = at[0];
                z = at[2];
                y = at[1];
            }
            self.who(at);
            let m: Ref<Mob> = self.person(Part::ROBBER, Job::VILLAGER, &arr![x, y + 0.05, z]);
            m.set_might(might);
            if m.lizard() < 0 { m.wear.set(arr![if i == 0 { s!("bandana") } else { s!("hood") }, s!("scarf")]); }
            m.set_max(m.set_hp(30. + might * 26. + (if i == 0 { 14 } else { 0 }) as f64));
            if i == 0 { m.set_scale(m.scale() * 1.06); }
            m.hold(&Loot::weapon_4(&m.rnd, arms[self.g.rnd.next_int_below(arms.len())], if i == 0
                && self.g.rnd.next_int_below(3) == 0 { Rarity::RARE } else if i == 0 { Rarity::UNCOMMON } else { Rarity::COMMON }, 2.));
            m.f.peek().weapon.peek().damage.set(5. + might * 6.);
            m.nature.set(face::Feel::PROUD);
            l.add(m.clone());
        }
        for m in l.look() { m.road.peek().band.set(l.clone()); }
        l
    }
    /// Robbers have found somebody else before they found the hero.
    pub fn ambush(&self) -> Ref<Mob> {
        let v: Ref<Mob> = self.traveller(true);
        if v.is_null() { return Ref::NULL; }
        v.road.peek().danger.set(true);
        v.set_max(v.set_hp(90.));
        let at: Arr<f64> = arr![v.m.x() + 3., v.m.y(), v.m.z() + 2.];
        for m in self.band(2, &at).iter() {
            m.set_outlaw(true);
            m.road.peek().asked.set(true);
            m.set_target(v.up_to::<Actor>());
        }
        self.g.hud.word(&s!("Somebody is calling for help"));
        v.cry(&s!("gasp"), 1.2);
        v
    }
    /// The robbers who took the best thing out of a tombstone are still around when the hero comes back for it.
    pub fn loiter(&self, q: &Ref<marks::Grave>) {
        let y: f64 = self.g.world.peek().floor(q.x.get() + 4., q.y.get() + 3., q.z.get() + 3.);
        let at: Arr<f64> = if y < 0. || (y - q.y.get()).abs() > 3. { arr![q.x.get(), q.y.get() + 0.05, q.z.get()] } else { arr![q.x.get() + 4., y + 0.05,
            q.z.get() + 3.] };
        let l: List<Ref<Mob>> = self.band(2, &at);
        let m: Ref<Mob> = l.get_first();
        if !q.thief.peek().is_empty() { m.name.set(q.thief.get()); }
        m.road.peek().loot.add(q.kept.get());
        q.kept.set(Ref::NULL);
        for o in l.look() {
            o.set_outlaw(true);
            o.road.peek().asked.set(true);
        }
        self.g.hud.word(&s!("They are still here"));
    }
    // ------------------------------------------------------------ on the way
    /// Where somebody on the road goes now: speed along x and z, and where to look.
    pub fn step(&self, m: &Ref<Mob>, dt: f64, run: f64) -> Arr<f64> {
        let w: Ref<Walk> = m.road.get();
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        let d: f64 = m.dist(&h);
        let still: Arr<f64> = arr![0., 0., m.yaw_to(h.m.x(), h.m.z())];
        if self.g.talking.get() == *m { return still; }
        w.hold.sub(dt);
        w.lamp.sub(dt);
        if !w.part.get().crook() {
            if self.g.time.get() < 0.24 || self.g.time.get() > 0.77 { self.g.light(m.m.x(), m.m.y() + 1.2, m.m.z(), 1.6, 1.05, 0.5, 9.); }
            if w.saved.get() && !w.thanked.get() {
                return if d < 3. { still.clone() } else { Road::to(m, h.m.x(), h.m.z(), m.kind.get().walk.get() * 1.8) };
            }
            if w.danger.get() && w.band.peek().is_empty() { w.danger.set(false); }
            if d < 5. && w.hold.get() < -20. {
                w.hold.set(2.5);
                m.act(Gesture::WAVE);
                m.feel(face::Feel::GLAD, 2.);
            }
            if w.hold.get() > 0. && d < 7. { return still; }
            if hypot(w.to.peek()[0] - m.m.x(), w.to.peek()[1] - m.m.z()) < 14. {
                self.next_town(m, &w);
                return still;
            }
            return Road::to(m, w.to.peek()[0], w.to.peek()[1], m.kind.get().walk.get() * 1.25);
        }
        if w.leaving.get() {
            w.away.add(dt);
            let k: f64 = if w.loot.is_empty() { 1.6 * m.kind.get().walk.get() } else { run * 1.02 };
            if d > 62. || w.away.get() > 45. && d > 30. {
                self.gone(m);
                return still;
            }
            return Road::to(m, m.m.x() * 2. - h.m.x() + (m.hx() + w.away.get() * 0.5).sin() * 3., m.m.z() * 2. - h.m.z() + (m.hz()
                + w.away.get() * 0.5).cos() * 3., k);
        }
        if h.dead() || !self.g.places.here.peek().is_null() || !self.g.world.peek().main.town_at(h.m.x(), h.m.z(), 20.).is_null() {
            w.leaving.set(true);
            return still;
        }
        if w.part.get() == Part::ASSASSIN {
            if self.g.sky.day.get() as f64 >= 0.3 || self.g.quiet_spawn.get() > 0. || self.g.peaceful.get() {
                w.leaving.set(true);
                return still;
            }
            if w.asked.get() && w.hold.get() > 0. { return still; }
            if d < 13. && !self.g.player.peek().perks.hidden() && m.sees(&h, 14.) && m.can_attack_hero() {
                if !w.asked.get() {
                    w.asked.set(true);
                    w.hold.set(1.7);
                    m.act(Gesture::POINT);
                    self.g.toast(&cat!(m.name.get(), " draws two blades. Watch your back!"));
                } else { self.anger(m); }
                return still;
            }
            return Road::to(m, h.m.x(), h.m.z(), m.kind.get().walk.get() * 1.55);
        }
        if w.part.get() == Part::CUTPURSE { self.sneak(m, &w, &h, d, &still) } else { self.rob(m, &w, &h, d, &still) }
    }
    pub fn next_town(&self, m: &Ref<Mob>, w: &Ref<Walk>) {
        let q: Ref<Gen> = self.g.world.peek().main.clone();
        let b: Ref<town::Site> = Frontier::next(&q, m.m.x(), m.m.z());
        if !b.is_null() {
            w.to_name.set(b.name.get());
            w.to.set(arr![b.x.get() as f64, b.z.get() as f64]);
            w.news.set(false);
        } else {
            w.to_name.set(Str::NULL);
            w.to.set(arr![m.hx(), m.hz()]);
        }
    }
    pub fn to(m: &Ref<Mob>, x: f64, z: f64, sp: f64) -> Arr<f64> {
        let dx: f64 = x - m.m.x();
        let dz: f64 = z - m.m.z();
        let l: f64 = hypot(dx, dz) + 1e-6;
        arr![dx / l * sp, dz / l * sp, f64::NAN]
    }
    /// Does the hero look this way?
    pub fn watched(&self, m: &Ref<Mob>) -> bool {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        Actor::wrap(h.yaw_to(m.m.x(), m.m.z()) - self.g.player.peek().yaw.get().sin().atan2(-self.g.player.peek().yaw.get().cos())).abs() < 0.75
    }
    /// Comes closer only while the hero looks the other way.
    pub fn sneak(&self, m: &Ref<Mob>, w: &Ref<Walk>, h: &Ref<Actor>, d: f64, still: &Arr<f64>) -> Arr<f64> {
        if d < 1.5 && !self.g.menu.is_open() {
            self.steal(m);
            return still.clone();
        }
        if d < 11. && self.watched(m) {
            if w.lamp.get() < 0. {
                w.lamp.set(6.);
                m.act(if m.rnd.next_boolean() { Gesture::WAVE } else { Gesture::NOD });
                m.feel(face::Feel::GLAD, 2.);
            }
            still.add(2, 1.2);
            return still.clone();
        }
        Road::to(m, h.m.x(), h.m.z(), if d > 14. { m.kind.get().run.get() * 0.6 } else { m.kind.get().walk.get() * 1.7 })
    }
    pub fn steal(&self, m: &Ref<Mob>) {
        let w: Ref<Walk> = m.road.get();
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let peso: i32 = b.count(Items::PESO);
        let mut got: Ref<items::Stack> = Ref::NULL;
        if peso >= 8 && m.rnd.next_int_below(3) > 0 { got = items::Stack::new_2(Items::PESO, max(4, min(peso / 3, 150))); } else {
            let l: List<i32> = List::new();
            for i in 9..36 {
                if !b.s[i].is_null() && b.s[i].tool.peek().is_null() && !Blocks::block(b.s[i].id.get()) { l.add(i); }
            }
            if !l.is_empty() {
                let s: Ref<items::Stack> = b.s[l.get(m.rnd.next_int_below(l.size()))].clone();
                got = items::Stack::new_2(s.id.get(), min(s.n.get(), 6));
            } else if peso > 0 { got = items::Stack::new_2(Items::PESO, min(peso, 10)); }
        }
        w.leaving.set(true);
        m.act(Gesture::POINT);
        if got.is_null() {
            m.feel(face::Feel::WORRY, 4.);
            self.g.toast(&cat!(m.name.get(), " had a hand in your bag, and found nothing worth the trouble"));
            return;
        }
        b.take(got.id.get(), got.n.get());
        w.loot.add(got.clone());
        m.set_outlaw(true);
        self.g.sound.ui(&s!("click"), 0.8, 0.6);
        self.g.shake(0.2);
        self.g.hud.word(&s!("Thief!"));
        self.g.toast(&cat!(m.name.get(), " took ", got.n.get(), " ", got.name(), ". One good hit, and they will let go of it"));
        self.g.player.peek().a.feel(face::Feel::ANGRY, 3.);
    }
    /// Steps into the way, says what they want, and waits for an answer.
    pub fn rob(&self, m: &Ref<Mob>, w: &Ref<Walk>, h: &Ref<Actor>, d: f64, still: &Arr<f64>) -> Arr<f64> {
        let boss: Ref<Mob> = w.band.peek().get_first();
        let lead: bool = boss == *m || boss.dead();
        let night: bool = self.g.time.get() < 0.24 || self.g.time.get() > 0.77;
        if w.waiting.get() {
            if !self.g.menu.is_open() {
                if lead { self.refuse(m, &s!("Wrong answer")); }
            }
            return still.clone();
        }
        if lead && d < 4.6 && !w.asked.get() && !self.g.menu.is_open() && m.sees(h, 8.) {
            if night && m.rnd.next_int_below(3) == 0 { self.refuse(m, &s!("Nobody walks here at night for free")); } else { self.ask(m); }
            return still.clone();
        }
        if d < 3.4 + (if lead { 0. } else { w.band.peek().index_of(m) as f64 * 0.8 }) { return still.clone(); }
        Road::to(m, h.m.x() + (if lead { 0. } else { m.hx().sin() * 3. }), h.m.z() + (if lead { 0. } else { m.hx().cos() * 3. }),
            if d > 16. { m.kind.get().run.get() * 0.7 } else { m.kind.get().walk.get() * 1.5 })
    }
    pub fn ask(&self, m: &Ref<Mob>) {
        let w: Ref<Walk> = m.road.get();
        let p: Ref<Player> = self.g.player.get();
        let peso: i32 = p.bag.count(Items::PESO);
        let want: i32 = max(10, min(400, 12 + peso / 3));
        let mut n: i32 = 0;
        for o in w.band.peek().look() {
            if !o.dead() { n += 1; }
            o.road.peek().asked.set(o.road.peek().waiting.put(true));
        }
        let l: List<Ref<choice::Answer>> = List::new();
        let crew: i32 = n;
        if peso >= want {
            l.add(choice::Answer::new(&cat!("Pay ", want, " pesoGems"), &s!("They keep their word, mostly"), &items::Stack::new_2(Items::PESO, want),
                Hud::GOLD, &{
                let p = p.clone();
                let w = w.clone();
                let m = m.clone();
                let this = me(self);
                fun!(move || {
                    p.bag.take(Items::PESO, want);
                    w.loot.add(items::Stack::new_2(Items::PESO, want));
                    m.act(Gesture::BOW);
                    this.g.toast(&s!("They count the gems, nod, and walk away"));
                    this.off(&w);
                })
            }));
        }
        let odds: i32 = self.odds(crew);
        l.add(choice::Answer::new(&s!("Look them in the eye"), &cat!(odds, " in 100 that they think better of it"), &Ref::NULL, Hud::TEAL, &{
            let m = m.clone();
            let w = w.clone();
            let p = p.clone();
            let this = me(self);
            fun!(move || {
                if this.g.rnd.next_int_below(100) < odds {
                    m.act(Gesture::RECOIL);
                    for o in w.band.peek().look() { o.feel(face::Feel::FEAR, 5.); }
                    this.g.toast(&s!("They look at you, then at each other, and find that they have to be somewhere else"));
                    p.growth.gain(25.);
                    this.off(&w);
                } else { this.refuse(&m, &s!("Nice try")); }
            })
        }));
        l.add(choice::Answer::new(&s!("Fight"), &(if crew == 1 { s!("It is only one") } else { cat!("There are ", crew, " of them") }), &Ref::NULL,
            0xffff7a5a_u32 as i32, &{
            let m = m.clone();
            let this = me(self);
            fun!(move || { this.refuse(&m, &s!("Have it your way")); })
        }));
        m.act(Gesture::POINT);
        m.say(1.6);
        let you: Str = p.a.person.peek().name.get();
        self.g.menu.choice.ask(m, &(if crew > 1 { cat!(m.name.get(), " and friends") } else { m.name.get() }),
            &cat!(arr![s!("That is a heavy bag you have there. Heavy bags are bad for the back. Let us help."),
            s!("This road costs something. It did not yesterday, but today it does."),
            s!("Nobody has to get hurt. That is a nice sentence, is it not? Let us keep it true.")][m.rnd.next_int_below(3)].clone(), "\n",
            if peso >= want { cat!(want, " pesoGems, and you walk on with all your fingers.") } else { s!("What, no gems? Then we take what you are wearing.") }), &l);
    }
    /// How likely it is, out of 100, that a band backs down: a strong and experienced hero with a good blade makes them think.
    pub fn odds(&self, crew: i32) -> i32 {
        let p: Ref<Player> = self.g.player.get();
        let s: Ref<items::Stack> = p.bag.s[p.slot.get()].clone();
        let v: i32 = 22 + (p.stats[0] - 10) * 4 + (p.stats[4] - 10) * 4 + p.growth.level.get() * 3 + (if !s.is_null() && !s.tool.peek().is_null() { 6
            + s.tool.peek().rarity.get().ordinal() * 7 } else { -10 }) - (crew - 1) * 9;
        max(5, min(95, v))
    }
    pub fn off(&self, w: &Ref<Walk>) {
        for o in w.band.peek().look() {
            o.road.peek().waiting.set(false);
            o.road.peek().leaving.set(true);
        }
    }
    pub fn refuse(&self, m: &Ref<Mob>, word: &Str) {
        self.g.hud.word(word);
        self.anger(m);
        m.cry(&s!("grumble"), 1.);
    }
    /// The whole band draws its blades.
    pub fn anger(&self, m: &Ref<Mob>) {
        for o in m.road.peek().band.peek().look() {
            o.road.peek().waiting.set(false);
            o.road.peek().asked.set(true);
            o.road.peek().leaving.set(false);
            if o.road.peek().part.get().crook() { o.set_outlaw(true); }
            if !o.dead() && (o.road.peek().part.get() == Part::ROBBER || o.road.peek().part.get() == Part::ASSASSIN) {
                o.set_target(&self.g.player.peek().a);
                self.g.noticed(o);
            }
        }
    }
    // ------------------------------------------------------------ how it ends
    /// Somebody on the road was hit.
    pub fn hurt(&self, m: &Ref<Mob>, by: &Ref<Actor>) {
        let w: Ref<Walk> = m.road.get();
        if !w.part.get().crook() { return; }
        if w.part.get() == Part::CUTPURSE {
            self.let_go(m);
            w.leaving.set(true);
            m.set_outlaw(true);
            return;
        }
        if *by == self.g.player.peek().a || Tame::own(by) { self.anger(m); }
        let mut up: i32 = 0;
        for o in w.band.peek().look() {
            if !o.dead() { up += 1; }
        }
        if up == 1 && m.hp() > 0. && m.hp() < m.max() * 0.3 {
            self.let_go(m);
            m.set_target(&Ref::NULL);
            w.leaving.set(true);
            m.set_outlaw(false);
            m.feel(face::Feel::FEAR, 6.);
            m.act(Gesture::RECOIL);
            self.g.hud.word(&s!("Keep it! Keep it all!"));
            self.g.pay(8 + m.rnd.next_int_below(20), m.m.x(), m.m.y() + 1., m.m.z());
        }
    }
    pub fn let_go(&self, m: &Ref<Mob>) {
        for s in m.road.peek().loot.look() {
            if s.id.get() == Items::PESO { self.g.pay(s.n.get(), m.m.x(), m.m.y() + 1., m.m.z()); } else { self.g.drop_(s, m.m.x(), m.m.y() + 1.1, m.m.z(),
                m.rnd.next_gaussian(), 3., m.rnd.next_gaussian()); }
        }
        if !m.road.peek().loot.is_empty() { self.g.toast(&s!("Your things are on the ground")); }
        m.road.peek().loot.clear();
    }
    pub fn fallen(&self, m: &Ref<Mob>, by: &Ref<Actor>) {
        let w: Ref<Walk> = m.road.get();
        if w.part.get().crook() {
            self.let_go(m);
            let mut all: bool = true;
            for o in w.band.peek().look() { all &= o.dead(); }
            if !all { return; }
            if *by == self.g.player.peek().a { self.g.goal(&s!("road")); }
            for o in self.g.mobs.look() {
                if !o.road.peek().is_null() && o.road.peek().danger.get() && !o.dead() && o.dist(m.up_to::<Actor>()) < 60. {
                    o.road.peek().danger.set(false);
                    o.road.peek().saved.set(true);
                    o.set_flee(0.);
                    o.feel(face::Feel::JOY, 8.);
                }
            }
        }
    }
    pub fn gone(&self, m: &Ref<Mob>) {
        if !m.road.peek().loot.is_empty() {
            self.g.toast(&cat!(m.name.get(), " got away with your things"));
            self.g.done.add(s!("robbed"));
        }
        m.road.peek().loot.clear();
        m.set_hp(0.);
        m.set_left(true);
    }
    // ------------------------------------------------------------ a talk by the wayside
    pub fn talk(&self, m: &Ref<Mob>) -> bool {
        let w: Ref<Walk> = m.road.get();
        if w.is_null() || m.outlaw() { return !w.is_null(); }
        let you: Str = self.g.player.peek().a.person.peek().name.get();
        let l: List<Ref<choice::Answer>> = List::new();
        w.hold.set(4.);
        m.say(1.5);
        if w.part.get() == Part::ASSASSIN {
            self.g.toast(&cat!(m.name.get(), " watches you in silence."));
            return true;
        }
        if w.part.get() == Part::ROBBER {
            if !w.leaving.get() { self.ask(m); }
            return true;
        }
        if w.part.get() == Part::CUTPURSE {
            l.add(choice::Answer::new(&s!("Keep your hands where I can see them"), &s!(""), &Ref::NULL, Hud::TEAL, &{
                let w = w.clone();
                let m = m.clone();
                let this = me(self);
                fun!(move || {
                    w.leaving.set(true);
                    m.feel(face::Feel::WORRY, 5.);
                    this.g.toast(&cat!(m.name.get(), " smiles, shows two empty hands, and is suddenly in a hurry"));
                    this.g.player.peek().growth.gain(15.);
                })
            }));
            l.add(choice::Answer::new(&s!("Good day to you too"), &s!(""), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                fun!(move || { m.act(Gesture::BOW); })
            }));
            self.g.menu.choice.ask(m, m.name.peek(), &s!("Oh! You turned around. I mean: hello. Lovely weather. Lovely bag, too. Is that a good lock?"), &l);
            return true;
        }
        if w.saved.get() && !w.thanked.get() {
            w.thanked.set(true);
            let gift: Ref<items::Stack> = Loot::prize(&self.g.rnd, if self.g.rnd.next_int_below(5) == 0 { Rarity::VERY_RARE } else { Rarity::RARE }, 2.);
            l.add(choice::Answer::new(&s!("Thank you"), &gift.name(), &gift, Hud::TEAL, &{
                let gift = gift.clone();
                let m = m.clone();
                let this = me(self);
                fun!(move || {
                    if this.g.player.peek().bag.room(&gift) {
                        this.g.player.peek().bag.add(&gift);
                        this.g.hud.got(&gift);
                    } else { this.g.drop_(&gift, m.m.x(), m.m.y() + 1., m.m.z(), 0., 2., 0.); }
                    m.set_trust(m.trust() + 2.);
                    m.act(Gesture::WAVE);
                    this.g.player.peek().growth.gain(60.);
                })
            }));
            m.act(Gesture::BOW);
            self.g.menu.choice.ask(m, m.name.peek(), &cat!("You came. I shouted, and somebody actually came. Do you know how rarely that happens, ", you,
                "?\nPlease take this. I was going to sell it, but now it has a better story."), &l);
            return true;
        }
        let way: Str = if w.to_name.peek().is_null() { s!("wherever the road goes") } else { w.to_name.get() };
        if w.part.get() == Part::PEDDLER {
            l.add(choice::Answer::new(&s!("Show me what you carry"), &cat!(m.job().title, " on the road"), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                let this = me(self);
                fun!(move || { this.g.trade(&m); })
            }));
        }
        l.add(choice::Answer::new(&(if w.news.get() { s!("Safe travels") } else { s!("Any news from the road?") }),
            &(if w.news.get() { s!("") } else { s!("Travellers see a lot") }), &Ref::NULL, Hud::TEAL, &{
            let w = w.clone();
            let m = m.clone();
            let this = me(self);
            fun!(move || {
                if w.news.get() {
                    m.act(Gesture::WAVE);
                    return;
                }
                w.news.set(true);
                this.news(&m);
            })
        }));
        if !w.to_name.peek().is_null() {
            l.add(choice::Answer::new(&s!("Where are you going?"), &s!(""), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                let w = w.clone();
                let this = me(self);
                fun!(move || {
                    m.act(Gesture::POINT);
                    this.g.menu.read(m.name.peek(), &cat!("To ", w.to_name.get(), ", ", Watch::of((w.to.peek()[1] - m.m.z()).atan2(w.to.peek()[0] - m.m.x())),
                        " of here. ", w.why.get(), ". You may walk with me for a while, if you like. Two are better than one, these days."));
                })
            }));
        }
        self.g.menu.choice.ask(m, m.name.peek(), &cat!(if self.g.time.get() > 0.77
            || self.g.time.get() < 0.24 { s!("You gave me a fright! Nobody good is out this late. Except us, of course. ") } else { cat!("Well met, ", you,
            ". ") }, "I am on my way to ", way, "."), &l);
        true
    }
    /// Tells of a building or a dungeon that the hero does not know yet.
    pub fn news(&self, m: &Ref<Mob>) {
        let here: Ref<World> = self.g.world.get();
        let x: f64 = m.m.x();
        let z: f64 = m.m.z();
        here.jobs.submit(20, &{
            let here = here.clone();
            let m = m.clone();
            let this = me(self);
            fun!(move || {
                let q: Ref<Gen> = here.gen_();
                let mut b: Ref<Place> = Ref::NULL;
                let mut bd: f64 = 1e18;
                let all: List<Ref<Place>> = List::copy_all(&q.places_near(x, z, 1100.));
                all.add_all(&q.wells_near(x, z, 1100.));
                for p in all.look() {
                    let d: f64 = hypot(p.site.x.get() as f64 - x, p.site.z.get() as f64 - z);
                    if d < bd && d > 80. && !this.g.places.knows(p) {
                        bd = d;
                        b = p.clone();
                    }
                }
                let f: Ref<Place> = b.clone();
                let fd: f64 = bd;
                this.ready.add({
                    let here = here.clone();
                    let f = f.clone();
                    let m = m.clone();
                    let this = this.clone();
                    fun!(move || {
                        if this.g.world.get() != here || this.g.menu.is_open() { return; }
                        if f.is_null() {
                            this.g.menu.read(m.name.peek(), &cat!("We are in ", Gen::st().BIOMES[here.biome(x, z)].clone(), ". ",
                                if m.road.peek().to_name.peek().is_null() { s!("I have no news from further afield.") } else {
                                cat!("I am bound for ", m.road.peek().to_name.get(), ", about ", round(hypot(m.road.peek().to.peek()[0] - x,
                                    m.road.peek().to.peek()[1] - z)), " steps ", Watch::of((m.road.peek().to.peek()[1] - z).atan2(m.road.peek().to.peek()[0] - x)), ".")
                            }));
                            return;
                        }
                        this.g.places.learn(&f);
                        if f.site.type_.get() == place::Type::DEEPWELL {
                            this.g.menu.read(m.name.peek(), &cat!(if m.lizard() >= 0 { s!("My people live ") } else { s!("There are lizard folk living ") },
                                Watch::of((f.gate.peek()[2] as f64 - z).atan2(f.gate.peek()[0] as f64 - x)), " of here, about ",
                                round(hypot(f.gate.peek()[0] as f64 - x, f.gate.peek()[2] as f64 - z) / 50.) * 50,
                                " steps, and then a good many more straight down. ", f.site.name.get(), ", ",
                                if m.lizard() >= 0 { s!("we") } else { s!("they") }, " call it. Look for an arch with five coloured stones. ",
                                if m.lizard() >= 0 { s!("You will be welcome, as long as your hands stay where they are.") } else { s!("Do not be afraid of the teeth. They will ask whether you have eaten.") }, "\n\n(It is on your map now.)"));
                            return;
                        }
                        this.g.menu.read(m.name.peek(), &cat!("There is a ", f.site.type_.get().label.to_lower_case(), " ",
                            Watch::of((f.site.z.get() as f64 - z).atan2(f.site.x.get() as f64 - x)), " of here, about ", round(fd / 50.) * 50, " steps. ",
                            f.site.name.get(), ", they call it. ", if f.foes.is_empty() { s!("Good people. Tell them I said hello.") } else { s!("I would not go there alone. Something is still living in it, if living is the word.") }, "\n\n(It is on your map now.)"));
                    })
                });
            })
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Part(pub i16);
#[derive(Default)]
pub struct PartData {}
rt::kinds!(Part, PartData, PartStatics, "hp.Road.Part", ["TRAVELLER", "PEDDLER", "CUTPURSE", "ROBBER", "ASSASSIN"]);
/// What all of `Part` share.
#[derive(Default)]
pub struct PartStatics { pub all: rt::shared::Kinds<Part, PartData>, }
static PART_STATICS: rt::shared::Statics<PartStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Part {
    pub const TRAVELLER: Part = Part(0);
    pub const PEDDLER: Part = Part(1);
    pub const CUTPURSE: Part = Part(2);
    pub const ROBBER: Part = Part(3);
    pub const ASSASSIN: Part = Part(4);
    #[inline]
    pub fn st() -> &'static PartStatics { PART_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PartStatics) { st.all.make(5, Part); }
    pub fn construct(self) {}
    pub fn crook(self) -> bool { self == Part::CUTPURSE || self == Part::ROBBER || self == Part::ASSASSIN }
}

/// What somebody on the road is up to.
#[derive(Default)]
#[repr(C)]
pub struct Walk {
    pub part: Fin<Part>,
    pub job: Fin<Job>,
    pub to: Var<Arr<f64>>,
    pub to_name: Var<Str>,
    pub why: Var<Str>,
    /// Members of one band share this list.
    pub band: Var<List<Ref<Mob>>>,
    /// Taken from the hero, and given back by whoever is caught.
    pub loot: Fin<List<Ref<items::Stack>>>,
    pub asked: Var<bool>,
    pub waiting: Var<bool>,
    pub leaving: Var<bool>,
    pub news: Var<bool>,
    pub thanked: Var<bool>,
    /// Was in danger and got out of it alive.
    pub saved: Var<bool>,
    pub danger: Var<bool>,
    pub hold: Var<f64>,
    pub away: Var<f64>,
    pub lamp: Var<f64>,
}
impl rt::Obj for Walk {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 365, name: "hp.Road$Walk", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.part, to);
        rt::cycles::see(&self.job, to);
        rt::cycles::see(&self.to, to);
        rt::cycles::see(&self.band, to);
        rt::cycles::see(&self.loot, to);
    }
}
#[allow(dead_code)]
impl Walk {
    pub fn new(p: Part, j: Job) -> Ref<Walk> {
        let it = Ref::<Walk>::alloc(); it.construct(p, j); it
    }
    pub fn construct(&self, p: Part, j: Job) {
        self.band.set(List::new());
        Fin::init(&self.loot, List::new());
        Fin::init(&self.part, p);
        Fin::init(&self.job, j);
    }
    /// Name of the village at the end of the road, or null.
    pub fn aim(&self) -> Str { self.to_name.get() }
}

