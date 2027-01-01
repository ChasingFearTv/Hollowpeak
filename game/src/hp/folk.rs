#[allow(unused_imports)]
use crate::prelude::*;

/// The life of one villager: sleeps at home, walks to work in the morning, has lunch and gossip on the square, works on,
/// and goes home at dusk. Guards patrol and fight. People open and close doors behind them.
#[derive(Default)]
#[repr(C)]
pub struct Folk {
    /// Where to stand while singing with others: x, y, z, the way to look.
    pub slot: Var<Arr<f64>>,
    pub job: Fin<Job>,
    pub town: Fin<Ref<Town>>,
    /// The village of lizard folk they live in, or null.
    pub place: Fin<Ref<Place>>,
    pub m: Fin<Ref<Mob>>,
    pub g: Fin<Ref<Game>>,
    pub bed: Fin<Arr<f64>>,
    pub post: Fin<Arr<f64>>,
    pub side: Fin<f64>,
    pub shift: Fin<f64>,
    pub goal: Var<Arr<f64>>,
    pub chair: Var<Arr<i32>>,
    pub duty: Var<i32>,
    pub fails: Var<i32>,
    pub route: Var<Ref<Route>>,
    pub wait: Var<f64>,
    pub beat: Var<f64>,
    pub greet: Var<f64>,
    pub slow: Var<f64>,
    pub door_t: Var<f64>,
    pub door: Var<Arr<i32>>,
    pub busy: Var<bool>,
    pub bunk: Var<Arr<i32>>,
    pub night_check: Var<f64>,
    /// Places to stand and talk, those close to home first: nobody crosses a whole great town for a chat.
    pub near: Var<List<Arr<f64>>>,
    pub rally: Var<Arr<f64>>,
    pub step: Var<i32>,
    /// Whom this one is on the way to help, and who is on the way to them.
    pub ward: Var<Ref<Mob>>,
    pub helper: Var<Ref<Mob>>,
    pub care_t: Var<f64>,
    pub care_for: Var<f64>,
    pub nod_t: Var<f64>,
    pub grief: Var<Str>,
    pub nodded: Fin<Map<Ref<Mob>, f64>>,
}
impl rt::Obj for Folk {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 223, name: "hp.Folk", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.slot, to);
        rt::cycles::see(&self.job, to);
        rt::cycles::see(&self.town, to);
        rt::cycles::see(&self.place, to);
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.bed, to);
        rt::cycles::see(&self.post, to);
        rt::cycles::see(&self.goal, to);
        rt::cycles::see(&self.chair, to);
        rt::cycles::see(&self.route, to);
        rt::cycles::see(&self.door, to);
        rt::cycles::see(&self.bunk, to);
        rt::cycles::see(&self.near, to);
        rt::cycles::see(&self.rally, to);
        rt::cycles::see(&self.ward, to);
        rt::cycles::see(&self.helper, to);
        rt::cycles::see(&self.nodded, to);
    }
}
#[allow(dead_code)]
impl Folk {
    pub const BED: i32 = 0;
    pub const WORK: i32 = 1;
    pub const SQUARE: i32 = 2;
    pub const PATROL: i32 = 3;
    pub const ALARM: i32 = 4;
    pub const SING: i32 = 5;
    /// n and i: the record in Chunk.npcs.
    pub fn new(g: &Ref<Game>, m: &Ref<Mob>, n: &Arr<i32>, i: i32, t: &Ref<Town>, deep: &Ref<Place>) -> Ref<Folk> {
        let it = Ref::<Folk>::alloc(); it.construct(g, m, n, i, t, deep); it
    }
    pub fn construct(&self, g: &Ref<Game>, m: &Ref<Mob>, n: &Arr<i32>, i: i32, t: &Ref<Town>, deep: &Ref<Place>) {
        self.duty.set(-1);
        self.step.set(-1);
        self.care_t.set(2.);
        self.nod_t.set(3.);
        Fin::init(&self.nodded, Map::new());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.m, m.clone());
        Fin::init(&self.town, t.clone());
        Fin::init(&self.place, deep.clone());
        Fin::init(&self.job, Job::of(n[i + 7]));
        Fin::init(&self.bed, arr![n[i] as f64 + 0.5, n[i + 1] as f64, n[i + 2] as f64 + 0.5]);
        Fin::init(&self.post, if n[i + 4] < 0 { Arr::NULL } else { arr![n[i + 3] as f64 + 0.5, n[i + 4] as f64, n[i + 5] as f64 + 0.5] });
        Fin::init(&self.side, arr![-PI / 2., PI / 2., PI, 0.][n[i + 6] & 3]);
        Fin::init(&self.shift, (Random::new(n[i + 8] as i64).next_double() - 0.5) * 0.035);
    }
    pub fn reclining(&self) -> bool {
        !self.bunk.peek().is_null() && self.asleep() && !self.m.dead() && self.m.target().is_null() && self.g.talking.get() != self.m && self.m.flee() <= 0.
    }
    pub fn mattress(&self, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = self.g.world.peek().get(x, y, z);
        let id: i32 = v & 255;
        if Den::is(id) { Den::of(v) == Den::BED } else { Home::as_(id) == Blocks::BED }
    }
    pub fn settle_in(&self) {
        let bx: i32 = self.bed[0].floor() as i32;
        let by: i32 = self.bed[1] as i32;
        let bz: i32 = self.bed[2].floor() as i32;
        if !self.bunk.peek().is_null() && !self.mattress(self.bunk.peek()[0], self.bunk.peek()[1], self.bunk.peek()[2]) { self.bunk.set(Arr::NULL); }
        let mut best: f64 = (if self.bunk.peek().is_null() { 27 } else { 0 }) as f64;
        for x in bx - 6..=bx + 6 {
            for z in bz - 6..=bz + 6 {
                for y in by - 1..=by + 1 {
                    let v: i32 = self.g.world.peek().get(x, y, z);
                    if v & 255 == Blocks::DOOR && v >> 8 & 12 == 4 {
                        if hypot(self.g.player.peek().a.m.x() - x as f64 - 0.5, self.g.player.peek().a.m.z() - z as f64 - 0.5) < 1.25 { continue; }
                        let mut clear: bool = true;
                        for o in self.g.mobs.look() {
                            if !o.dead() && hypot(o.m.x() - x as f64 - 0.5, o.m.z() - z as f64 - 0.5) < 0.95 {
                                clear = false;
                                break;
                            }
                        }
                        if clear { self.g.harvest.door(x, y, z); }
                    }
                    let d: f64 = ((x - bx) * (x - bx) + (z - bz) * (z - bz) + 9 * (y - by) * (y - by)) as f64;
                    if d >= best || !self.mattress(x, y, z) { continue; }
                    let spot: Arr<i32> = arr![x, y, z];
                    let mut free: bool = true;
                    for o in self.g.mobs.look() {
                        if *o != self.m && !o.life.peek().is_null() && o.life.peek().reclining() && Arr::same_all(&o.life.peek().bunk.get(), &spot) {
                            free = false;
                            break;
                        }
                    }
                    if free {
                        self.bunk.set(spot.clone());
                        best = d;
                    }
                }
            }
        }
    }
    pub fn lie(&self, sc: f64, dt: f64) {
        let x: i32 = self.bunk.peek()[0];
        let y: i32 = self.bunk.peek()[1];
        let z: i32 = self.bunk.peek()[2];
        let v: i32 = self.g.world.peek().get(x, y, z);
        let s: i32 = if v & 255 == Blocks::BED { Furniture::side(&self.g, x, y, z) } else { v >> 8 & 3 };
        let turn: f64 = arr![-PI / 2., PI / 2., PI, 0.][s];
        let dx: f64 = turn.sin();
        let dz: f64 = turn.cos();
        let next: i32 = self.g.world.peek().get(x + round(dx) as i32, y, z + round(dz) as i32) & 255;
        let extend: bool = v & 255 == Blocks::BED && (next == Blocks::AIR || next == Props::RUG);
        let foot: f64 = 0.86 * sc + (if extend { 0.42 } else { 0. });
        self.m.pose.peek().ease(dt).solve(x as f64 + 0.5 + dx * foot, y as f64 + (if v & 255 == Blocks::BED && !extend { 0.47 } else { 0.71 }), z as f64 + 0.5
            + dz * foot, &Q::mul(&Q::axis(0., 1., 0., turn), &Q::axis(1., 0., 0., -PI / 2.)), sc);
    }
    /// Brings a villager into the world at the place where they would be at this hour.
    pub fn appear(g: &Ref<Game>, n: &Arr<i32>, i: i32, t: &Ref<Town>, deep: &Ref<Place>, key: i64) -> Ref<Mob> {
        let m: Ref<Mob> = Mob::new(g, actor::Kind::FOLK, n[i] as f64 + 0.5, n[i + 1] as f64, n[i + 2] as f64 + 0.5);
        let f: Ref<Folk> = Folk::new(g, &m, n, i, t, deep);
        m.life.set(f.clone());
        m.set_npc_key(key);
        m.folk(f.job.get(), n[i + 8]);
        if !t.is_null() { m.name.set(t.name_2(n, i)); }
        if !t.is_null() { m.set_trust(g.renown(&t.site) as f64); }
        if !deep.is_null() {
            m.name.set(Lizard::name(deep.site.seed.get(), i / Chunk::FOLK + n[i] * 3 + n[i + 2], m.lizard() >= 0, m.name.peek()));
            m.set_trust((if g.places.angry(deep) { -1 } else { 0 }) as f64);
        }
        f.duty.set(f.now());
        f.goal.set(f.aim());
        let mut p: Arr<f64> = f.goal.get();
        if !g.world.peek().ready(p[0], p[2]) { p = f.bed.clone(); }
        let mut y: f64 = g.world.peek().floor(p[0], p[1] + 1.2, p[2]);
        if y < 0. { return Ref::NULL; }
        if (y - p[1]).abs() > 3. {
            p = f.bed.clone();
            y = g.world.peek().floor(p[0], p[1] + 1.2, p[2]);
        }
        m.m.set_x(p[0]);
        m.m.set_y(y + 0.03);
        m.m.set_z(p[2]);
        m.set_hx(f.bed[0]);
        m.set_hy(f.bed[1]);
        m.set_hz(f.bed[2]);
        m.set_yaw(if f.duty.get() == Folk::WORK { f.side.get() } else { m.rnd.next_double() * 6.28 });
        m
    }
    pub fn now(&self) -> i32 {
        if !self.slot.peek().is_null() && !self.g.watch.alarmed(&self.town) { return Folk::SING; }
        if !self.place.is_null() {
            let t: f64 = self.g.time.get() + self.shift.get();
            return if t < 0.235 || t > 0.82 { Folk::BED } else if !self.post.is_null() && (t > 0.27 && t < 0.47 || t > 0.54
                && t < 0.71) { Folk::WORK } else { Folk::SQUARE };
        }
        if self.town.is_null() {
            return if self.post.is_null() { if self.g.time.get() < 0.235 || self.g.time.get() > 0.82 { Folk::BED } else { Folk::SQUARE } } else if self.job.get() == Job::GUARD || !(self.g.time.get() < 0.235 || self.g.time.get() > 0.86) || self.job.get() == Job::STARGAZER { Folk::WORK } else { Folk::BED };
        }
        if self.g.watch.alarmed(&self.town) { return Folk::ALARM; }
        let t: f64 = self.g.time.get() + self.shift.get();
        let night: bool = t < 0.235 || t > 0.80;
        if self.job.get() == Job::GUARD {
            return if (self.m.npc_key() & 1 == 0) == night { if !self.post.is_null() { Folk::WORK } else { Folk::PATROL } } else if night
                || t < 0.46 { Folk::BED } else { Folk::SQUARE };
        }
        if night {
            return if self.job.get() == Job::STARGAZER && (t > 0.80 && t < 0.93) { Folk::WORK } else { Folk::BED };
        }
        if self.post.is_null() { Folk::SQUARE } else if t > 0.27 && t < 0.47 || t > 0.54 && t < 0.71 { Folk::WORK } else { Folk::SQUARE }
    }
    pub fn close(&self, i: i32) -> Arr<f64> {
        if self.near.peek().is_null() {
            self.near.set(List::copy_all(&self.town.spots));
            self.near.peek().sort(rt::list::by_double(|q: &Arr<f64>| hypot(q[0] - self.bed[0], q[2] - self.bed[2])));
            if self.near.peek().size() > 30 { self.near.set(List::copy_all(&self.near.peek().sub_list(0, 30))); }
        }
        self.near.peek().get(min(i, self.near.peek().size() - 1))
    }
    /// The next point on the way along the wall.
    pub fn round(&self) -> Arr<f64> {
        let l: List<Arr<f64>> = self.town.ward.peek().ring.clone();
        if self.step.get() < 0 {
            let mut b: f64 = 1e9;
            {
                let mut i: i32 = 0;
                while i < l.size() {
                    let d: f64 = hypot(l.at(i)[0] - self.m.m.x(), l.at(i)[2] - self.m.m.z());
                    if d < b {
                        b = d;
                        self.step.set(i);
                    }
                    i += 1;
                }
            }
        } else {
            self.step.set(floor_mod(self.step.get() + (if self.m.npc_key() >> 3 & 1 == 0 { 1 } else { -1 }), l.size()));
        }
        l.get(self.step.get())
    }
    pub fn aim(&self) -> Arr<f64> {
        if self.duty.get() == Folk::SING { return self.slot.get(); }
        if self.duty.get() == Folk::ALARM {
            if self.job.get() != Job::GUARD { return self.bed.clone(); }
            self.rally.set(self.g.watch.trouble().copy());
            return self.rally.get();
        }
        if self.duty.get() == Folk::PATROL && !self.town.is_null() && !self.town.ward.peek().is_null()
            && self.town.ward.peek().ring.size() > 5 { return self.round(); }
        if self.duty.get() == Folk::BED { self.bed.clone() } else if self.duty.get() == Folk::WORK { self.post.clone() } else if !self.place.is_null()
            && !self.place.spots.is_empty() { self.place.spots.get(self.m.rnd.next_int_below(self.place.spots.size())) } else if self.town.is_null()
            || self.town.spots.is_empty() { self.bed.clone() } else if self.noon() && self.m.rnd.next_int_below(2) == 0 {
            self.town.spots.get(self.m.rnd.next_int_below(min(14, self.town.spots.size())))
        } else if self.town.site.folk.get() >= 0
            && self.duty.get() != Folk::PATROL { self.close(self.m.rnd.next_int_below(if self.m.rnd.next_int_below(5) == 0 { 30 } else { 12 })) } else {
            self.town.spots.get(self.m.rnd.next_int_below(if self.duty.get() == Folk::PATROL || self.job.get() == Job::CHILD
                || self.m.rnd.next_int_below(4) == 0 { self.town.spots.size() } else { min(14, self.town.spots.size()) }))
        }
    }
    /// Around noon a town meets on its square. Whoever is too far away to get there in time stays near.
    pub fn noon(&self) -> bool {
        self.duty.get() == Folk::SQUARE && self.town.site.folk.get() >= 0 && self.g.time.get() > 0.46 && self.g.time.get() < 0.55
            && hypot(self.m.m.x() - self.town.site.x.get() as f64, self.m.m.z() - self.town.site.z.get() as f64) < 80.
    }
    /// For tests: 0 bed, 1 work, 2 square, 3 patrol.
    pub fn duty(&self) -> i32 { self.duty.get() }
    pub fn there(&self) -> bool { self.busy.get() }
    pub fn asleep(&self) -> bool { self.duty.get() == Folk::BED && self.busy.get() }
    /// Speed and facing for this frame, like Mob.wander.
    pub fn step(&self, dt: f64) -> Arr<f64> {
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        let still: Arr<f64> = arr![0., 0., f64::NAN];
        let dp: f64 = self.m.dist(&p);
        self.wait.sub(dt);
        self.beat.sub(dt);
        self.shut_door(dt);
        if self.g.talking.get() == self.m {
            still.set(2, self.m.yaw_to(p.m.x(), p.m.z()));
            return still;
        }
        let d: i32 = self.now();
        if d != self.duty.get() {
            self.duty.set(d);
            self.bunk.set(Arr::NULL);
            self.night_check.set(0.);
            self.goal.set(Arr::NULL);
            self.route.set(Ref::NULL);
            self.busy.set(false);
            self.fails.set(0);
            self.m.set_mate(&Ref::NULL);
        }
        self.m.m.set_step(0.62);
        if self.m.chatting() { return self.m.chatter(dt, &still); }
        if self.duty.get() == Folk::SING && !self.slot.peek().is_null() && self.busy.get() && self.m.seat.peek().is_null() {
            still.set(2, self.slot.peek()[3]);
            if self.g.voices.speaking(self.m.up_to::<Actor>()) && self.m.f.peek().act().is_null() && self.beat.put(self.beat.get() - 0.) < 0. {
                self.beat.set(3. + self.m.rnd.next_double() * 5.);
                self.m.act(arr![Gesture::TALK, Gesture::CLAP, Gesture::EXPLAIN, Gesture::TALK, Gesture::CHEER][self.m.rnd.next_int_below(5)]);
            }
            return still;
        }
        let kind: Arr<f64> = if self.duty.get() == Folk::ALARM || self.duty.get() == Folk::SING { Arr::NULL } else { self.care(dt, &still) };
        if !kind.is_null() { return kind; }
        // a nod to the hero, then on with the day
        if dp < 3. && !p.dead() && self.duty.get() != Folk::SING && self.duty.get() != Folk::BED && !self.m.home.get() {
            self.m.home.set(true);
            self.greet.set(2.6 + self.m.rnd.next_double());
            self.m.hello();
        }
        if dp > 9. { self.m.home.set(false); }
        if self.greet.put(self.greet.get() - dt) > 0. && dp < 4. {
            still.set(2, self.m.yaw_to(p.m.x(), p.m.z()));
            return still;
        }
        if self.duty.get() == Folk::ALARM && self.job.get() == Job::GUARD && !self.rally.peek().is_null() && self.wait.get() <= 0.
            && (self.route.peek().is_null() || self.route.peek().done.get()) {
            let q: Arr<f64> = self.g.watch.trouble();
            let off: f64 = hypot(q[0] - self.rally.peek()[0], q[2] - self.rally.peek()[2]);
            if off > 6. && off > hypot(q[0] - self.m.m.x(), q[2] - self.m.m.z()) * 0.4 { self.goal.set(Arr::NULL); }
        }
        if !self.m.seat.peek().is_null() {
            if !self.busy.get() || !self.m.sitting() {
                self.m.stand();
                return still;
            }
            return self.arrive(dt, &still);
        }
        if self.goal.peek().is_null() {
            self.grief.set(Str::NULL);
            self.goal.set(if self.duty.get() == Folk::SQUARE && !self.town.is_null() && self.m.rnd.next_int_below(3) == 0 { self.vigil() } else { Arr::NULL });
            if !self.goal.peek().is_null() {
                self.route.set(Ref::NULL);
                self.busy.set(false);
                self.chair.set(Arr::NULL);
                return still;
            }
            self.goal.set(self.aim());
            self.route.set(Ref::NULL);
            self.busy.set(false);
            self.chair.set(Arr::NULL);
            if self.duty.get() == Folk::SQUARE && !self.town.is_null() && self.m.rnd.next_int_below(5) < 2
                && self.rest() {} else if self.duty.get() == Folk::SQUARE && self.m.rnd.next_int_below(3) == 0 {
                for o in self.g.mobs.look() {
                    if *o != self.m && !o.life.peek().is_null() && !o.dead() && !o.chatting() && o.life.peek().duty.get() >= Folk::SQUARE
                        && o.life.peek().duty.get() != Folk::SING && o.dist(self.m.up_to::<Actor>()) < 22. && o.flee() < 0. {
                        self.m.set_mate(o);
                        self.goal.set(arr![o.m.x(), o.m.y(), o.m.z()]);
                        break;
                    }
                }
            }
        }
        if !self.m.mate().is_null() && !self.busy.get() && self.m.dist(self.m.mate().up_to::<Actor>()) < 1.7 {
            self.m.meet(&self.m.mate(), if self.g.time.get() > 0.46 && self.g.time.get() < 0.55
                && self.m.rnd.next_int_below(3) == 0 { 5 } else { self.m.rnd.next_int_below(Moods::st().KINDS.get()) });
            self.goal.set(Arr::NULL);
            return still;
        }
        let gx: f64 = self.goal.peek()[0] - self.m.m.x();
        let gz: f64 = self.goal.peek()[2] - self.m.m.z();
        let gd: f64 = hypot(gx, gz);
        if gd < (if self.duty.get() == Folk::BED { 1.45 } else if self.busy.get() { 1.3 } else { 0.45 })
            && (self.goal.peek()[1] - self.m.m.y()).abs() < 1.8 { return self.arrive(dt, &still); }
        self.busy.set(false);
        if self.route.peek().is_null() {
            if gd < 1.6 && (self.goal.peek()[1] - self.m.m.y()).abs() < 0.8 { return self.walk(gx, gz, gd); }
            self.route.set(Route::new(self.g.world.peek(), self.m.m.x(), self.m.m.y(), self.m.m.z(), self.goal.peek()));
            if self.duty.get() == Folk::ALARM && self.job.get() == Job::GUARD { self.g.routes.add_first(self.route.get()); } else { self.g.routes.add(self.route.get()); }
            return still;
        }
        if !self.route.peek().done.get() { return still; }
        if self.route.peek().way.peek().is_null() || self.route.peek().at.get() >= self.route.peek().way.peek().size() {
            let lost: bool = self.route.peek().way.peek().is_null();
            self.route.set(Ref::NULL);
            if gd < 2. {
                self.goal.set(if lost { Arr::NULL } else { self.goal.get() });
                return still;
            }
            if self.fails.inc() + 1 > 1 {
                if dp > 18. && self.g.world.peek().ready(self.goal.peek()[0], self.goal.peek()[2]) {
                    let y: f64 = self.g.world.peek().floor(self.goal.peek()[0], self.goal.peek()[1] + 1.2, self.goal.peek()[2]);
                    if y > 0. {
                        self.m.m.set_x(self.goal.peek()[0]);
                        self.m.m.set_z(self.goal.peek()[2]);
                        self.m.m.set_y(y + 0.03);
                    }
                    self.fails.set(0);
                } else {
                    self.wait.set(4.);
                    self.goal.set(if self.duty.get() == Folk::SQUARE { Arr::NULL } else { self.goal.get() });
                    self.fails.set(0);
                }
            } else { self.wait.set(1.); }
            return still;
        }
        if self.wait.get() > 0. { return still; }
        let q: Arr<f64> = self.route.peek().way.peek().get(self.route.peek().at.get());
        let dx: f64 = q[0] - self.m.m.x();
        let dz: f64 = q[2] - self.m.m.z();
        let l: f64 = hypot(dx, dz);
        if l < 0.38 || self.route.peek().at.get() + 1 < self.route.peek().way.peek().size() && l < 1.2 && self.ahead(&q,
            self.route.peek().way.peek().at(self.route.peek().at.get() + 1)) {
            self.route.peek().at.add(1);
            self.slow.set(0.);
            return self.walk(dx, dz, l);
        }
        // a high step on the way is taken in one stride
        if q[1] - self.m.m.y() > 0.5 && q[1] - self.m.m.y() < 1.12 { self.m.m.set_step(1.16); }
        self.open_door(self.route.peek().at.get());
        self.open_door(self.route.peek().at.get() + 1);
        self.slow.add(dt);
        if self.slow.get() > 2.6 {
            self.slow.set(0.);
            self.route.set(Ref::NULL);
            self.fails.add(1);
        }
        self.walk(dx, dz, l)
    }
    pub fn dp_near(&self) -> bool { self.m.dist(&self.g.player.peek().a) < 15. }
    /// For tests.
    pub fn caring(&self) -> bool { !self.ward.peek().is_null() }
    pub fn grieving(&self) -> bool { !self.grief.peek().is_null() }
    /// The door of somebody who was struck down today: people stop there for a while.
    pub fn vigil(&self) -> Arr<f64> {
        let l: List<Arr<i32>> = self.g.missing(&self.town);
        if l.is_empty() { return Arr::NULL; }
        let n: Arr<i32> = l.get(self.m.rnd.next_int_below(l.size()));
        let d: Arr<f64> = self.town.door(n[0], n[2]);
        if d.is_null() { return Arr::NULL; }
        self.grief.set(self.town.name_2(&n, 0));
        arr![d[0] + (self.m.rnd.next_double() - 0.5) * 1.6, d[1], d[2] + (self.m.rnd.next_double() - 0.5) * 1.6]
    }
    /// Neighbours look after each other: they tend to whoever is hurt, and greet by name whoever they pass. Returns what to do now, or null to go on with the
    /// day.
    pub fn care(&self, dt: f64, still: &Arr<f64>) -> Arr<f64> {
        if !self.helper.peek().is_null() {
            if self.helper.peek().dead() || self.helper.peek().left() || self.helper.peek().life.peek().ward.get() != self.m { self.helper.set(Ref::NULL); } else if self.helper.peek().dist(self.m.up_to::<Actor>()) < 7. {
                self.m.stand();
                still.set(2, self.m.yaw_to(self.helper.peek().m.x(), self.helper.peek().m.z()));
                return still.clone();
            }
        }
        self.care_t.sub(dt);
        if self.job.get() == Job::CHILD || self.m.flee() > 0. || !self.m.target().is_null() {
            self.drop_();
            return Arr::NULL;
        }
        if self.ward.peek().is_null() && self.care_t.get() < 0. {
            self.care_t.set(2. + self.m.rnd.next_double());
            if self.duty.get() != Folk::BED || !self.busy.get() {
                for o in self.g.mobs.look() {
                    if *o != self.m && !o.life.peek().is_null() && o.life.peek().town == self.town && o.life.peek().place == self.place && !o.dead()
                        && o.hp() < o.max() * 0.8 && o.flee() <= 0. && o.target().is_null() && o.life.peek().helper.peek().is_null()
                        && o.life.peek().ward.peek().is_null() && o.dist(self.m.up_to::<Actor>()) < 28. {
                        self.ward.set(o.clone());
                        o.life.peek().helper.set(self.m.clone());
                        self.care_for.set(0.);
                        self.goal.set(arr![o.m.x(), o.m.y(), o.m.z()]);
                        self.route.set(Ref::NULL);
                        self.busy.set(false);
                        self.m.stand();
                        self.chair.set(Arr::NULL);
                        break;
                    }
                }
            }
        }
        if !self.ward.peek().is_null() {
            let o: Ref<Mob> = self.ward.get();
            self.care_for.add(dt);
            if o.dead() || o.left() || o.flee() > 0. || self.care_for.get() > 40. {
                self.drop_();
                return Arr::NULL;
            }
            if self.m.dist(o.up_to::<Actor>()) < 1.9 {
                still.set(2, self.m.yaw_to(o.m.x(), o.m.z()));
                if self.beat.get() < 0. {
                    self.beat.set(1.7);
                    if o.hp() >= o.max() * 0.98 {
                        o.set_hp(o.max());
                        o.act(Gesture::GREET);
                        o.feel(face::Feel::GLAD, 4.);
                        self.m.feel(face::Feel::FOND, 4.);
                        if self.dp_near() && !self.g.voices.of(&o).is_null() { self.g.voices.write(&o, &self.g.gossip.thanks(&self.m), 0.5); }
                        self.drop_();
                        return still.clone();
                    }
                    if self.dp_near() && !self.g.voices.speaking(self.m.up_to::<Actor>()) && !self.g.voices.of(&self.m).is_null()
                        && o.hp() < o.max() * 0.8 { self.g.voices.write(&self.m, &self.g.gossip.help(&o), 0.5); }
                    self.m.act(Gesture::KNEAD);
                    self.m.feel(face::Feel::WORRY, 2.);
                    o.set_hp(min(o.max(), o.hp() + o.max() * 0.14));
                    o.set_bleeding(o.set_poison(0.));
                }
                return still.clone();
            }
            if self.care_t.get() < 0. {
                self.care_t.set(1.6);
                if self.goal.peek().is_null() || hypot(self.goal.peek()[0] - o.m.x(), self.goal.peek()[2] - o.m.z()) > 1.5 {
                    self.goal.set(arr![o.m.x(), o.m.y(), o.m.z()]);
                    self.route.set(Ref::NULL);
                }
            }
            return Arr::NULL;
        }
        self.nod_t.sub(dt);
        if self.nod_t.get() < 0. && self.duty.get() != Folk::BED && self.m.seat.peek().is_null() {
            self.nod_t.set(0.8);
            for o in self.g.mobs.look() {
                if *o != self.m && !o.life.peek().is_null() && o.life.peek().job.get() != Job::CHILD && (!o.life.peek().town.is_null()
                    && o.life.peek().town == self.town || !o.life.peek().place.is_null() && o.life.peek().place == self.place) && !o.dead() && !o.chatting()
                    && o.life.peek().duty.get() != Folk::BED && o.dist(self.m.up_to::<Actor>()) < 3. && self.g.clock.get() > self.nodded.get_or_default(o, 0.) {
                    self.nodded.put_quiet(o.clone(), self.g.clock.get() + 150.);
                    o.life.peek().nodded.put_quiet(self.m.clone(), self.g.clock.get() + 150.);
                    if self.m.rnd.next_int_below(3) == 0 { break; }
                    let high: bool = o.life.peek().job.get() == Job::RULER;
                    self.m.act(if high { Gesture::BOW } else if self.m.rnd.next_boolean() { Gesture::WAVE } else { Gesture::NOD });
                    if o.f.peek().act().is_null() { o.act(Gesture::NOD); }
                    if self.dp_near() && !self.g.voices.of(&self.m).is_null() && !self.g.voices.speaking(self.m.up_to::<Actor>()) { self.g.voices.write(&self.m, &self.g.gossip.greet(o), 0.4); }
                    break;
                }
            }
        }
        Arr::NULL
    }
    pub fn drop_(&self) {
        if self.ward.peek().is_null() { return; }
        if self.ward.peek().life.peek().helper.get() == self.m { self.ward.peek().life.peek().helper.set(Ref::NULL); }
        self.ward.set(Ref::NULL);
        self.goal.set(Arr::NULL);
        self.route.set(Ref::NULL);
    }
    /// Looks for a free seat.
    pub fn rest(&self) -> bool {
        let l: List<Arr<i32>> = self.town.seats(self.g.world.peek(), self.g.clock.get());
        if l.is_empty() { return false; }
        let q: Arr<i32> = l.get(self.m.rnd.next_int_below(l.size()));
        if hypot(q[0] as f64 - self.m.m.x(), q[2] as f64 - self.m.m.z()) > 30. { return false; }
        let by: Arr<f64> = Actor::beside_6(&self.g, &self.m.m, q[0], q[1], q[2], q[3]);
        if by.is_null() { return false; }
        for o in self.g.mobs.look() {
            if *o != self.m && !o.life.peek().is_null() && !o.life.peek().chair.peek().is_null() && o.life.peek().chair.peek()[0] == q[0]
                && o.life.peek().chair.peek()[1] == q[1] && o.life.peek().chair.peek()[2] == q[2] { return false; }
        }
        self.chair.set(q.clone());
        self.goal.set(arr![by[0], q[1] as f64, by[1]]);
        true
    }
    /// Already closer to the next point than this one is?
    pub fn ahead(&self, a: &Arr<f64>, b: &Arr<f64>) -> bool {
        (b[1] - self.m.m.y()).abs() < 0.8 && hypot(b[0] - self.m.m.x(), b[2] - self.m.m.z()) < hypot(b[0] - a[0], b[2] - a[2])
    }
    pub fn walk(&self, dx: f64, dz: f64, l: f64) -> Arr<f64> {
        let s: f64 = self.m.kind.get().walk.get() * (if self.job.get() == Job::CHILD { 1.75 } else if self.duty.get() == Folk::PATROL { 0.8 } else if self.duty.get() == Folk::ALARM { 3.1 } else if self.duty.get() == Folk::WORK { 1.15 } else { 1. }) / max(l, 0.01);
        arr![dx * s, dz * s, f64::NAN]
    }
    pub fn arrive(&self, dt: f64, still: &Arr<f64>) -> Arr<f64> {
        if !self.busy.get() {
            self.busy.set(true);
            self.wait.set(if self.duty.get() == Folk::SQUARE { 3. + self.m.rnd.next_double() * 9. } else { 2. + self.m.rnd.next_double() * 5. });
            self.beat.set(0.4);
            self.fails.set(0);
            self.m.f.peek().travel.doze.set(false);
            if !self.chair.peek().is_null() && self.duty.get() == Folk::SQUARE {
                let id: i32 = self.g.world.peek().get(self.chair.peek()[0], self.chair.peek()[1], self.chair.peek()[2]) & 255;
                if Props::seat(id) > 0. && self.m.sit(self.chair.peek()[0], self.chair.peek()[1], self.chair.peek()[2], self.chair.peek()[3], Props::seat(id)) {
                    self.wait.set(18. + self.m.rnd.next_double() * 40.);
                    self.beat.set(2.);
                    self.m.f.peek().travel.doze.set(self.m.years.get() > 58 && self.m.rnd.next_int_below(2) == 0);
                }
            }
        }
        match self.duty.get() {
            Folk::ALARM => {
                if self.job.get() != Job::GUARD {
                    self.m.feel(face::Feel::FEAR, 1.);
                    if self.beat.get() < 0. {
                        self.beat.set(3. + self.m.rnd.next_double() * 5.);
                        self.m.act(if self.m.rnd.next_boolean() { Gesture::GASP } else { Gesture::RECOIL });
                    }
                }
            }
            Folk::SING => { still.set(2, if self.slot.peek().is_null() { f64::NAN } else { self.slot.peek()[3] }); }
            Folk::BED => {
                if self.night_check.put(self.night_check.get() - dt) <= 0. {
                    self.settle_in();
                    self.night_check.set(2.5);
                }
                self.m.feel(face::Feel::ASLEEP, 1.);
                if self.bunk.peek().is_null() && self.beat.get() < 0. {
                    self.beat.set(9. + self.m.rnd.next_double() * 9.);
                    self.m.act(Gesture::YAWN);
                }
            }
            Folk::WORK => {
                still.set(2, self.side.get());
                if self.beat.get() < 0. && self.m.f.peek().act().is_null() { self.labour(); }
            }
            _ => {
                if !self.grief.peek().is_null() {
                    self.m.feel(face::Feel::SAD, 1.);
                    if self.beat.get() < 0. && self.m.f.peek().act().is_null() {
                        self.beat.set(5. + self.m.rnd.next_double() * 4.);
                        self.m.act(if self.m.rnd.next_int_below(3) == 0 { Gesture::CRY } else { Gesture::BOW });
                        if self.dp_near() && !self.g.voices.of(&self.m).is_null()
                            && !self.g.voices.speaking(self.m.up_to::<Actor>()) { self.g.voices.write(&self.m, &self.g.gossip.vigil(self.grief.peek()), 0.4); }
                    }
                    if self.wait.get() < 0. { self.goal.set(Arr::NULL); }
                } else if self.m.seat.peek().is_null() && self.beat.get() < 1. && self.m.f.peek().act().is_null() && self.music() {
                    self.beat.set(5. + self.m.rnd.next_double());
                    self.m.act(if self.m.rnd.next_int_below(4) > 0 { Gesture::DANCE } else { Gesture::CLAP });
                    self.m.feel(face::Feel::JOY, 5.);
                } else if !self.m.seat.peek().is_null() {
                    if self.m.f.peek().travel.doze.get() { self.m.feel(face::Feel::ASLEEP, 1.); } else if self.beat.get() < 0.
                        && self.m.f.peek().act().is_null() {
                        self.beat.set(5. + self.m.rnd.next_double() * 9.);
                        if self.m.rnd.next_boolean() { self.m.act(if self.m.rnd.next_int_below(3) > 0 { Gesture::DRINK } else { Gesture::SCRATCH }); }
                    }
                } else if self.beat.get() < 0. && self.m.f.peek().act().is_null() {
                    self.beat.set(4. + self.m.rnd.next_double() * 9.);
                    let k: Arr<Gesture> = arr![Gesture::STRETCH, Gesture::SCRATCH, Gesture::THINK, Gesture::LOOK, Gesture::LOOK, Gesture::POINT, Gesture::PICK];
                    self.m.act(if self.job.get() == Job::CHILD { if self.m.rnd.next_boolean() { Gesture::CHEER } else { Gesture::GIGGLE } } else if self.job.get() == Job::BARD { Gesture::PLAY } else { k[self.m.rnd.next_int_below(k.len())] });
                }
                if self.wait.get() < 0. {
                    self.goal.set(Arr::NULL);
                    self.m.stand();
                }
            }
        }
        still.clone()
    }
    /// A bard plays close by.
    pub fn music(&self) -> bool {
        if self.job.get() == Job::BARD || self.job.get() == Job::GUARD { return false; }
        if self.g.choir.near(self.m.up_to::<Actor>(), 11.) { return true; }
        for o in self.g.mobs.look() {
            if !o.life.peek().is_null() && o.life.peek().job.get() == Job::BARD && !o.dead() && o.f.peek().playing(&s!("PLAY"))
                && o.dist(self.m.up_to::<Actor>()) < 9. { return true; }
        }
        false
    }
    /// One movement of the trade, with its sound and sparks.
    pub fn labour(&self) {
        let k: Gesture = self.job.get().craft.get();
        if self.m.rnd.next_int_below(7) == 0 {
            self.m.act(if self.m.rnd.next_boolean() { Gesture::THINK } else { Gesture::STRETCH });
            self.beat.set(2.2);
            return;
        }
        self.m.act(k);
        self.beat.set(k.seconds.get() + 0.15 + self.m.rnd.next_double() * (if k == Gesture::HAMMER { 0.1 } else { 1.4 }));
        if self.m.dist(&self.g.player.peek().a) > 26. { return; }
        let x: f64 = self.m.m.x() + self.side.get().sin() * 0.7;
        let z: f64 = self.m.m.z() + self.side.get().cos() * 0.7;
        let y: f64 = self.m.m.y() + 0.9;
        match k {
            Gesture::HAMMER => {
                self.g.later(0.42, &{
                    let this = me(self);
                    fun!(move || {
                        if !this.m.dead() {
                            this.g.sound.at(&(if this.job.get() == Job::CARPENTER { s!("dig_wood") } else { s!("clink") }), x, y, z, 0.55, 0.9
                                + this.m.rnd.next_double() * 0.25);
                            if this.job.get() == Job::SMITH { this.g.fx.burst(Fx::CHUNK, 9, x, y, z, 1.6, 2.6, 0.025, 0.45, 0xffffb040_u32 as i32, 1., 9.); }
                        }
                    })
                });
            }
            Gesture::HOE => {
                self.g.later(0.5, &{
                    let this = me(self);
                    fun!(move || { this.g.sound.at(&s!("dig_soil"), x, y - 0.8, z, 0.4, 1.); })
                });
            }
            Gesture::PLAY => {
                for i in 0..4 {
                    let n: i32 = arr![0, 4, 7, 12, 9, 5][self.m.rnd.next_int_below(6)];
                    self.g.later(0.15 + i as f64 * 0.42, &{
                        let this = me(self);
                        fun!(move || { this.g.sound.at(&s!("pluck"), x, y, z, 0.5, (2_f64).powf(n as f64 / 12.)); })
                    });
                }
            }
            Gesture::STIR => {
                if self.m.rnd.next_int_below(3) == 0 { self.g.sound.at(&s!("bubble"), x, y, z, 0.35, 1.); }
            }
            _ => {}
        }
    }
    // ------------------------------------------------------------ doors
    pub fn open_door(&self, i: i32) {
        if i >= self.route.peek().way.peek().size() || !self.door.peek().is_null() { return; }
        let q: Arr<f64> = self.route.peek().way.peek().get(i);
        let x: i32 = q[0].floor() as i32;
        let y: i32 = (q[1] + 0.3).floor() as i32;
        let z: i32 = q[2].floor() as i32;
        let v: i32 = self.g.world.peek().get(x, y, z);
        if v & 255 != Blocks::DOOR || v >> 8 & 4 != 0 || hypot(q[0] - self.m.m.x(), q[2] - self.m.m.z()) > 1.5 { return; }
        if !self.g.harvest.door(x, y, z) { return; }
        self.door.set(arr![x, y, z]);
        self.door_t.set(1.6);
    }
    pub fn shut_door(&self, dt: f64) {
        if self.door.peek().is_null() { return; }
        self.door_t.sub(dt);
        let x: f64 = self.door.peek()[0] as f64 + 0.5;
        let z: f64 = self.door.peek()[2] as f64 + 0.5;
        if self.door_t.get() > 0. || hypot(x - self.m.m.x(), z - self.m.m.z()) < 1.1 { return; }
        let v: i32 = self.g.world.peek().get(self.door.peek()[0], self.door.peek()[1], self.door.peek()[2]);
        if v & 255 == Blocks::DOOR && v >> 8 & 4 != 0 {
            for o in self.g.mobs.look() {
                if hypot(o.m.x() - x, o.m.z() - z) < 0.95 { return; }
            }
            if hypot(self.g.player.peek().a.m.x() - x, self.g.player.peek().a.m.z() - z) < 1.3 { return; }
            self.g.harvest.door(self.door.peek()[0], self.door.peek()[1], self.door.peek()[2]);
        }
        self.door.set(Arr::NULL);
    }
}

