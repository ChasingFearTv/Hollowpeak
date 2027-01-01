#[allow(unused_imports)]
use crate::prelude::*;

/// Songs of the villages. One person starts to sing where the village meets, up to four others leave what they are doing and join in, and whoever stands by
/// dances or claps.
/// Five songs belong to the towns and five to the lizard folk. Companions remember them on the road and hum one now and then.
#[derive(Default)]
#[repr(C)]
pub struct Choir {
    pub g: Fin<Ref<Game>>,
    pub length: Fin<Map<Str, f64>>,
    pub asked: Fin<Set<Str>>,
    /// Those who sing or are on their way; the first one has started it.
    pub singers: Fin<List<Ref<Mob>>>,
    pub part: Fin<Map<Ref<Mob>, Str>>,
    pub song: Var<Arr<Str>>,
    pub lately: Fin<Deque<Str>>,
    pub pass_t: Var<f64>,
    pub pass: Var<f64>,
    pub call_t: Var<f64>,
    pub wait_t: Var<f64>,
    pub hum_t: Var<f64>,
    pub passes: Var<i32>,
    pub want: Var<i32>,
    pub on: Var<bool>,
    pub whole: Var<bool>,
    pub spot: Var<Arr<f64>>,
    /// Seconds until somebody starts again.
    pub rest: Var<f64>,
    /// For tests: songs begun, tunes hummed, the last title.
    pub begun: Var<i32>,
    pub hummed: Var<i32>,
    pub last: Var<Str>,
}
impl rt::Obj for Choir {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 164, name: "hp.Choir", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.length, to);
        rt::cycles::see(&self.asked, to);
        rt::cycles::see(&self.singers, to);
        rt::cycles::see(&self.part, to);
        rt::cycles::see(&self.song, to);
        rt::cycles::see(&self.lately, to);
        rt::cycles::see(&self.spot, to);
    }
}
/// What all of `Choir` share.
#[derive(Default)]
pub struct ChoirStatics {
    /// file, title
    pub TOWN: Fin<Arr<Arr<Str>>>,
    pub DEEP: Fin<Arr<Arr<Str>>>,
}
static CHOIR_STATICS: rt::shared::Statics<ChoirStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Choir {
    #[inline]
    pub fn st() -> &'static ChoirStatics { CHOIR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ChoirStatics) {
        Fin::init(&st.TOWN, arr![arr![s!("reel"), s!("Market Day Reel")], arr![s!("waltz"), s!("The Miller's Daughter Waltz")], arr![s!("mugs"),
            s!("Seven Mugs Deep")], arr![s!("lanterns"), s!("Lanterns on the Water")], arr![s!("boots"), s!("Boots Over the Bridge")]]);
        Fin::init(&st.DEEP, arr![arr![s!("badonkers"), s!("Badonkers On My Face")], arr![s!("belly"), s!("Stone Belly Bounce")], arr![s!("stomp"),
            s!("Tail Slap Stomp")], arr![s!("lullaby"), s!("Warm Rock Lullaby")], arr![s!("beads"), s!("Beads and Embers")]]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Choir> {
        let it = Ref::<Choir>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.length, Map::new());
        Fin::init(&self.asked, Set::new());
        Fin::init(&self.singers, List::new());
        Fin::init(&self.part, Map::new());
        Fin::init(&self.lately, Deque::new());
        self.hum_t.set(60.);
        self.rest.set(12.);
        self.last.set(s!(""));
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.stop();
        self.rest.set(12.);
        self.hum_t.set(60.);
    }
    pub fn voices(&self) -> i32 {
        let mut n: i32 = 0;
        for m in self.singers.look() {
            if self.on.get() && m.life.peek().duty() == Folk::SING && m.life.peek().there() { n += 1; }
        }
        n
    }
    /// Seconds until a companion hums, for tests.
    pub fn hurry(&self) {
        self.rest.set(min(self.rest.get(), 0.));
        self.hum_t.set(min(self.hum_t.get(), 0.));
    }
    /// Is somebody singing within so many blocks?
    pub fn near(&self, a: &Ref<Actor>, d: f64) -> bool { self.on.get() && !self.singers.is_empty() && self.singers.at(0).dist(a) < d }
    /// A recorded part, read when it is first needed. Returns its length, or 0 while it is not there.
    pub fn need(&self, n: &Str) -> f64 {
        let l: Option<f64> = self.length.get(n);
        if !l.is_none() { return l.unwrap_or_else(|| rt::shared::null()); }
        if self.asked.add(n.clone()) {
            self.g.jobs.submit(-50, &{
                let n = n.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let q: Ref<Qoa> = Qoa::open(&Files::read_all_bytes(&Gpu::st().res.peek().resolve(&s!("sing")).resolve(&cat!(n, ".qoa"))));
                            this.g.sound.define_3(&cat!("sing_", n), &q.all(), q.rate.get());
                            this.length.put_quiet(n.clone(), q.samples.get() as f64 / q.rate.get() as f64);
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Exception) => { Log::info(&cat!("cannot read the song ", n, ": ", e)); }
                            Err(e) => e.throw(),
                        }
                    }
                })
            });
        }
        0.
    }
    /// The voice somebody sings with when they speak with this one. The two regional voices of the townsfolk have no songs in `res/sing`, so these people
    /// borrow the singing voice of a man or woman of their age.
    pub fn tune(v: &Str) -> Str {
        if s!("m3").equals(v) { s!("m1") } else if s!("w3").equals(v) { s!("w1") } else { v.clone() }
    }
    /// A voice nobody else in the group has yet.
    pub fn voice(&self, m: &Ref<Mob>) -> Str {
        let v: Str = Choir::tune(&self.g.voices.of(m));
        if v.is_null() { return Str::NULL; }
        let l: Arr<Str> = if m.lizard() >= 0 { arr![v.clone(), s!("l3"), s!("l1"), s!("l2"), s!("h_l2"), s!("h_l1"),
            s!("h_l3")] } else if m.person.peek().female.get() { arr![v.clone(), s!("w1"), s!("w2"), s!("h_w1"), s!("h_w2")] } else { arr![v.clone(), s!("m1"),
            s!("m2"), s!("g1"), s!("h_m1"), s!("h_m2"), s!("h_g1")] };
        for s in l.slice() {
            if !self.part.contains_value(s) { return s.clone(); }
        }
        Str::NULL
    }
    pub fn may(&self, m: &Ref<Mob>, t: &Ref<Town>, p: &Ref<Place>) -> bool {
        !m.life.peek().is_null() && !m.dead() && m.tame.peek().is_null() && m.life.peek().town == *t && m.life.peek().place == *p
            && m.life.peek().job.get() != Job::CHILD && m.life.peek().job.get() != Job::GUARD && m.life.peek().job.get() != Job::RULER && m.target().is_null()
            && m.flee() <= 0. && m.trust() >= 0. && !m.life.peek().grieving() && m.life.peek().duty() != Folk::BED && m.life.peek().duty() != Folk::ALARM
            && self.g.talking.get() != *m && !self.g.voices.of(m).is_null()
    }
    pub fn stop(&self) {
        for m in self.singers.look() {
            if !m.life.peek().is_null() { m.life.peek().slot.set(Arr::NULL); }
            self.g.voices.quiet(m.up_to::<Actor>());
        }
        if self.whole.get() && self.on.get() { self.g.sound.fade(&s!("choir"), 3.); }
        self.singers.clear();
        self.part.clear();
        self.on.set(self.whole.put(false));
        self.song.set(Arr::NULL);
    }
    /// A free place to stand near the middle, or null.
    pub fn place(&self, a: f64, r: f64) -> Arr<f64> {
        let x: f64 = self.spot.peek()[0] + a.sin() * r;
        let z: f64 = self.spot.peek()[2] + a.cos() * r;
        if !self.g.world.peek().ready(x, z) { return Arr::NULL; }
        let y: f64 = self.g.world.peek().floor(x, self.spot.peek()[1] + 1.4, z);
        if y < 0. || (y - self.spot.peek()[1]).abs() > 1.1 || self.g.world.peek().solid_at(x, y + 0.6, z) || self.g.world.peek().solid_at(x, y + 1.6,
            z) { Arr::NULL } else { arr![x, y, z, (self.spot.peek()[0] - x).atan2(self.spot.peek()[2] - z)] }
    }
    pub fn call(&self, m: &Ref<Mob>) -> bool {
        let i: i32 = self.singers.size();
        let v: Str = self.voice(m);
        if v.is_null() { return false; }
        for k in 0..9 {
            let q: Arr<f64> = self.place(i as f64 * 1.2566 + k as f64 * 0.13, 1.35 + k as f64 * 0.08);
            if q.is_null() { continue; }
            m.stand();
            m.life.peek().slot.set(q.clone());
            self.singers.add(m.clone());
            self.part.put_quiet(m.clone(), v.clone());
            return true;
        }
        false
    }
    pub fn sing(&self, m: &Ref<Mob>, from: f64) {
        let n: Str = cat!(self.part.get(m), "_", self.song.peek()[0].clone());
        let l: f64 = if self.whole.get() { self.pass.get() } else { self.need(&n) };
        if l <= 0. || from > l - 1. { return; }
        self.g.voices.sing(m, &(if self.whole.get() { Str::NULL } else { cat!("sing_", n) }), l - from, from, if m.lizard() >= 0 { 0.95 } else { 0.8 },
            &(if from == 0. && self.passes.get() == 0 && *m == self.singers.get(0) { cat!("sings “", self.song.peek()[1].clone(), "”") } else { Str::NULL }),
            true);
    }
    pub fn update(&self, dt: f64) {
        if self.g.state.get() != Game::PLAY || self.g.world.peek().is_null() { return; }
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        self.hum(dt);
        let mut t: Ref<Town> = self.g.town.get();
        let p: Ref<Place> = if !self.g.places.here.peek().is_null() && self.g.places.here.peek().site.type_.get() == place::Type::DEEPWELL { self.g.places.here.get() } else { Ref::NULL };
        if !p.is_null() { t = Ref::NULL; }
        if self.singers.is_empty() {
            self.rest.sub(dt);
            if self.rest.get() > 0. { return; }
            self.rest.set(5.);
            let l: List<Arr<f64>> = if !p.is_null() { p.spots.clone() } else if !t.is_null() { t.spots.clone() } else { List::NULL };
            if l.is_null() || l.is_empty() || self.g.fighting() || !t.is_null() && self.g.watch.alarmed(&t) { return; }
            if self.song.peek().is_null() {
                let all: Arr<Arr<Str>> = if !p.is_null() { Choir::st().DEEP.clone() } else { Choir::st().TOWN.clone() };
                loop {
                    self.song.set(all[self.g.rnd.next_int_below(all.len())].clone());
                    if !(self.lately.contains(&self.song.peek()[0].clone())) { break; }
                }
                self.whole.set(self.song.peek()[0].equals(&s!("badonkers")) && self.g.sound.knows(&s!("choir_badonkers")));
            }
            let mut lead: Ref<Mob> = Ref::NULL;
            self.spot.set(Arr::NULL);
            let mut best: f64 = 45.;
            {
                let mut i: i32 = 0;
                while i < min(8, l.size()) && self.spot.peek().is_null() {
                    self.spot.set(l.get(i));
                    let mut free: i32 = 0;
                    for k in 0..5 {
                        if !self.place(k as f64 * 1.2566, 1.35).is_null() { free += 1; }
                    }
                    if free < 5 { self.spot.set(Arr::NULL); }
                    i += 1;
                }
            }
            if self.spot.peek().is_null() { self.spot.set(l.get(0)); }
            if hypot(h.m.x() - self.spot.peek()[0], h.m.z() - self.spot.peek()[2]) > 65. { return; }
            for m in self.g.mobs.look() {
                if self.may(m, &t, &p) {
                    let d: f64 = hypot(m.m.x() - self.spot.peek()[0], m.m.z() - self.spot.peek()[2]) - (if m.life.peek().job.get() == Job::BARD { 25 } else { 0 }) as f64;
                    if d < best {
                        best = d;
                        lead = m.clone();
                    }
                }
            }
            if lead.is_null() || !self.call(&lead) { return; }
            for v in arr![s!("w1"), s!("w2"), s!("m1"), s!("m2"), s!("l1"), s!("l2"), s!("l3")].iter() {
                if !self.whole.get() && v.starts_with(&s!("l")) == !p.is_null() { self.need(&cat!(v, "_", self.song.peek()[0].clone())); }
            }
            self.want.set(1 + self.g.rnd.next_int_below(5));
            if self.want.get() == 1 && self.g.rnd.next_int_below(3) > 0 { self.want.set(4); }
            self.passes.set(0);
            self.wait_t.set(0.);
            self.pass_t.set(0.);
            self.on.set(false);
            return;
        }
        let lead: Ref<Mob> = self.singers.get(0);
        self.wait_t.add(dt);
        if !lead.life.peek().there() && !self.on.get() && self.wait_t.get() > 40. || lead.dead() || lead.left() || !lead.target().is_null() || lead.flee() > 0.
            || self.g.fighting() || lead.dist(&h) > 80. || lead.life.peek().duty() == Folk::ALARM || self.g.talking.get() == lead {
            self.stop();
            self.rest.set(40. + self.g.rnd.next_double() * 40.);
            return;
        }
        {
            let i: Walk<Ref<Mob>> = Walk::new(&self.singers);
            while i.has_next() {
                let m: Ref<Mob> = i.next();
                if m != lead && (m.dead() || m.left() || !m.target().is_null() || m.flee() > 0. || self.g.talking.get() == m || !self.g.mobs.contains(&m)) {
                    m.life.peek().slot.set(Arr::NULL);
                    self.g.voices.quiet(m.up_to::<Actor>());
                    self.part.remove(&m);
                    i.remove();
                }
            }
        }
        if !self.on.get() {
            if lead.life.peek().duty() != Folk::SING || !lead.life.peek().there() { return; }
            if !self.whole.get() && self.need(&cat!(self.part.get(&lead), "_", self.song.peek()[0].clone())) <= 0. { return; }
            self.on.set(true);
            self.begun.add(1);
            self.last.set(self.song.peek()[1].clone());
            self.lately.add(self.song.peek()[0].clone());
            if self.lately.size() > 3 { self.lately.poll(); }
            self.call_t.set(4. + self.g.rnd.next_double() * 3.);
            if self.whole.get() {
                self.g.sound.track(&s!("choir"), &s!("choir_badonkers"), 0.8, 1.);
                self.pass.set(999.);
            } else { self.pass.set(self.need(&cat!(self.part.get(&lead), "_", self.song.peek()[0].clone()))); }
            self.pass_t.set(0.);
            self.sing(&lead, 0.);
        }
        self.pass_t.add(dt);
        self.call_t.sub(dt);
        if self.call_t.get() < 0. && self.singers.size() < self.want.get() {
            self.call_t.set(2. + self.g.rnd.next_double() * 4.);
            let T: Ref<Town> = t.clone();
            let P: Ref<Place> = p.clone();
            let mut next: Ref<Mob> = Ref::NULL;
            let mut best: f64 = 40.;
            for m in self.g.mobs.look() {
                if !self.singers.contains(m) && self.may(m, &T, &P) && m.dist(lead.up_to::<Actor>()) < best {
                    best = m.dist(lead.up_to::<Actor>());
                    next = m.clone();
                }
            }
            if next.is_null() || !self.call(&next) { self.want.set(self.singers.size()); }
        }
        for m in self.singers.look() {
            let at: bool = m.life.peek().duty() == Folk::SING && m.life.peek().there();
            if at && !self.g.voices.speaking(m.up_to::<Actor>()) { self.sing(m, self.pass_t.get()); }
            if at { m.feel(face::Feel::JOY, 2.); }
        }
        if self.whole.get() {
            let d: f64 = ((lead.m.x() - self.g.cam.x.get()).powf(2.) + (lead.m.y() - self.g.cam.y.get()).powf(2.)
                + (lead.m.z() - self.g.cam.z.get()).powf(2.)).sqrt();
            self.g.sound.level(&s!("choir"), 0.95 * min(1., 9. / (d + 4.)) * max(0., 1. - d / 70.));
            if self.pass_t.get() > 3. && self.g.sound.left(&s!("choir")) <= 0. { self.end(); }
        } else if self.pass_t.get() >= self.pass.get() {
            if (self.passes.inc() + 1) as f64 * self.pass.get() > 48. { self.end(); } else {
                self.pass_t.set(0.);
                for m in self.singers.look() {
                    if m.life.peek().there() && m.life.peek().duty() == Folk::SING {
                        self.g.voices.quiet(m.up_to::<Actor>());
                        self.sing(m, 0.);
                    }
                }
            }
        }
    }
    pub fn end(&self) {
        for m in self.singers.look() { m.act(if m.rnd.next_boolean() { Gesture::BOW } else { Gesture::LAUGH }); }
        self.on.set(false);
        self.stop();
        self.rest.set(70. + self.g.rnd.next_double() * 120.);
    }
    /// Somebody who came along hums a tune from home.
    pub fn hum(&self, dt: f64) {
        self.hum_t.sub(dt);
        if self.hum_t.get() > 0. { return; }
        self.hum_t.set(6.);
        if self.g.battle.get() > 0. || self.g.fighting() || self.on.get() || self.g.player.peek().a.dead() { return; }
        let l: List<Ref<Mob>> = List::new();
        for m in self.g.pets.list.iter() {
            if m.kind.get() == actor::Kind::FOLK && !m.dead() && !m.tame.peek().stay.get() && m.target().is_null() && m.dist(&self.g.player.peek().a) < 14.
                && !self.g.voices.of(&m).is_null() && !self.g.voices.speaking(m.up_to::<Actor>()) && self.g.talking.get() != m { l.add(m.clone()); }
        }
        if l.is_empty() { return; }
        let m: Ref<Mob> = l.get(self.g.rnd.next_int_below(l.size()));
        let all: Arr<Arr<Str>> = if m.lizard() >= 0 { Choir::st().DEEP.clone() } else { Choir::st().TOWN.clone() };
        let s: Arr<Str> = all[floor_mod_l(m.npc_key() + self.g.day.get() as i64 * 3 + self.hummed.get() as i64, all.len() as i64) as i32].clone();
        let n: Str = cat!("h_", Choir::tune(&self.g.voices.of(&m)), "_", s[0].clone());
        let d: f64 = self.need(&n);
        if d <= 0. {
            self.hum_t.set(1.);
            return;
        }
        self.g.voices.sing(&m, &cat!("sing_", n), d, 0., 0.5, &cat!("hums “", s[1].clone(), "”"), false);
        m.feel(face::Feel::GLAD, d);
        self.hummed.add(1);
        self.last.set(s[1].clone());
        self.hum_t.set(90. + self.g.rnd.next_double() * 150.);
    }
}

