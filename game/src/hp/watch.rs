#[allow(unused_imports)]
use crate::prelude::*;

/// Keeps the town the hero is in: shuts the gates at dusk, rings the bell when somebody turns violent, sends the guards
/// and lets everyone else run home. Some nights the town's old enemy comes to a gate and tries to break it.
#[derive(Default)]
#[repr(C)]
pub struct Watch {
    pub g: Fin<Ref<Game>>,
    pub t: Var<Ref<Town>>,
    pub beat: Var<f64>,
    pub puff: Var<f64>,
    pub alarm: Var<f64>,
    pub stay: Var<f64>,
    pub thanks: Var<f64>,
    pub where_: Fin<Arr<f64>>,
    pub rung: Var<bool>,
    pub shut: Fin<Map<Ref<ward::Gate>, f64>>,
    pub ajar: Fin<Map<Ref<ward::Gate>, f64>>,
    pub broken: Fin<Set<Ref<ward::Gate>>>,
    /// The attackers of tonight, and how many the hero has brought down.
    pub raid: Fin<List<Ref<Mob>>>,
    pub raiders: Var<i32>,
    pub felled: Var<i32>,
    pub fled: Var<bool>,
    pub aim: Var<Arr<f64>>,
    pub at: Var<Ref<ward::Gate>>,
    pub raid_day: Var<i64>,
    pub side: Var<Str>,
}
impl rt::Obj for Watch {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 428, name: "hp.Watch", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.t, to);
        rt::cycles::see(&self.where_, to);
        rt::cycles::see(&self.shut, to);
        rt::cycles::see(&self.ajar, to);
        rt::cycles::see(&self.broken, to);
        rt::cycles::see(&self.raid, to);
        rt::cycles::see(&self.aim, to);
        rt::cycles::see(&self.at, to);
    }
}
#[allow(dead_code)]
impl Watch {
    pub fn new(g: &Ref<Game>) -> Ref<Watch> {
        let it = Ref::<Watch>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.where_, Arr::<f64>::new(3));
        Fin::init(&self.shut, Map::new());
        Fin::init(&self.ajar, Map::new());
        Fin::init(&self.broken, Set::new());
        Fin::init(&self.raid, List::new());
        self.raid_day.set(-1);
        self.side.set(s!(""));
        Fin::init(&self.g, g.clone());
    }
    pub fn raids(&self, m: &Ref<Mob>) -> bool { !self.raid.is_empty() && self.raid.contains(m) }
    /// Do these two raid a town together?
    pub fn together(&self, a: &Ref<Mob>, b: &Ref<Mob>) -> bool { self.raid.contains(a) && self.raid.contains(b) }
    pub fn clear(&self) {
        self.t.set(Ref::NULL);
        self.alarm.set(self.stay.put(0.));
        self.rung.set(false);
        self.shut.clear();
        self.ajar.clear();
        self.broken.clear();
        self.raid.clear();
        self.raid_day.set(-1);
        if !self.g.world.peek().is_null() { self.g.world.peek().gates.clear(); }
    }
    pub fn alarmed(&self, q: &Ref<Town>) -> bool { !q.is_null() && *q == self.t.get() && self.alarm.get() > 0. }
    /// Where the trouble is.
    pub fn trouble(&self) -> Arr<f64> { self.where_.clone() }
    pub fn raided(&self) -> bool { !self.raid.is_empty() }
    /// For tests: raiders still standing.
    pub fn raiders(&self) -> i32 {
        let mut n: i32 = 0;
        for m in self.raid.look() {
            if !m.dead() { n += 1; }
        }
        n
    }
    pub fn town(&self) -> Ref<Town> { self.t.get() }
    pub fn of(angle: f64) -> Str {
        arr![s!("east"), s!("south-east"), s!("south"), s!("south-west"), s!("west"), s!("north-west"), s!("north"),
            s!("north-east")][floor_mod_l(round(angle / (PI / 4.)), 8) as i32].clone()
    }
    pub fn night(&self) -> bool { self.g.time.get() > 0.815 || self.g.time.get() < 0.225 }
    /// Somebody was attacked in the open; the bell is rung if it happened in town.
    pub fn violence(&self, by: &Ref<Actor>) {
        if !self.t.peek().is_null() && !self.t.peek().ward.peek().is_null() && (by.m.y() - self.t.peek().site.y.get() as f64).abs() < 26.
            && hypot(by.m.x() - self.t.peek().site.x.get() as f64, by.m.z() - self.t.peek().site.z.get() as f64) < self.t.peek().site.radius.get()
            + 30. { self.call(by.m.x(), by.m.y(), by.m.z(), 9.); }
    }
    pub fn call(&self, x: f64, y: f64, z: f64, sec: f64) {
        self.where_.set(0, x);
        self.where_.set(1, y);
        self.where_.set(2, z);
        self.alarm.set(max(self.alarm.get(), sec));
        if self.rung.get() { return; }
        self.rung.set(true);
        for i in 0..6 {
            self.g.later(0.1 + i as f64 * 0.75, &{
                let this = me(self);
                fun!(move || {
                    if !this.t.peek().is_null() {
                        this.g.sound.at(&s!("alarm_bell"), this.t.peek().site.x.get() as f64, (this.t.peek().site.y.get() + 9) as f64,
                            this.t.peek().site.z.get() as f64, 2.6, 1.);
                    }
                })
            });
        }
    }
    pub fn update(&self, dt: f64) {
        self.smoke(dt);
        self.alarm.sub(dt);
        if self.alarm.get() < 0. { self.rung.set(false); }
        for e in self.ajar.entries().iter() { e.set_value(e.get_value() - dt); }
        self.bash(dt);
        if self.beat.put(self.beat.get() - dt) > 0. { return; }
        self.beat.set(0.4);
        let q: Ref<Town> = self.g.world.peek().gen_().town_at(self.g.player.peek().a.m.x(), self.g.player.peek().a.m.z(), 34.);
        if q != self.t.get() {
            let keep: i64 = self.raid_day.get();
            self.clear();
            self.raid_day.set(keep);
            self.t.set(q.clone());
            if !self.t.peek().is_null() && !self.t.peek().ward.peek().is_null() {
                for o in self.t.peek().ward.peek().gates.look() {
                    for b in o.bars.look() { self.g.world.peek().gates.add(Game::key(b[0], b[1], b[2])); }
                }
            }
        }
        if self.t.peek().is_null() || self.t.peek().ward.peek().is_null() { return; }
        self.stay.add(0.4);
        // who is a danger here?
        let mut worst: Ref<Mob> = Ref::NULL;
        let mut near: f64 = 1e9;
        for m in self.g.mobs.look() {
            if !m.dead() && m.foe() && m.den.peek().is_null() && (m.m.y() - self.t.peek().site.y.get() as f64).abs() < 26. {
                let d: f64 = hypot(m.m.x() - self.t.peek().site.x.get() as f64, m.m.z() - self.t.peek().site.z.get() as f64);
                if d < self.t.peek().site.radius.get() + 40. && d < near && (!m.march.peek().is_null() || !m.target().is_null()
                    || d < self.t.peek().site.radius.get()) {
                    near = d;
                    worst = m.clone();
                }
            }
        }
        if !worst.is_null() { self.call(worst.m.x(), worst.m.y(), worst.m.z(), 5.); }
        for o in self.t.peek().ward.peek().gates.iter() { self.gate(&o); }
        self.raid();
    }
    // ------------------------------------------------------------ gates
    pub fn shut(&self, o: &Ref<ward::Gate>) -> bool {
        for b in o.bars.look() {
            if self.g.world.peek().get(b[0], b[1], b[2]) == b[3] { return true; }
        }
        false
    }
    pub fn local(&self, o: &Ref<ward::Gate>, x: f64, z: f64) -> Arr<f64> {
        let dx: f64 = x - o.x.get() as f64 - 0.5;
        let dz: f64 = z - o.z.get() as f64 - 0.5;
        if o.side.get() < 2 { arr![dz, if o.side.get() == 1 { dx } else { -dx }] } else { arr![dx, if o.side.get() == 3 { dz } else { -dz }] }
    }
    pub fn gate(&self, o: &Ref<ward::Gate>) {
        if !self.g.world.peek().ready((o.x.get() - 8) as f64, (o.z.get() - 8) as f64) || !self.g.world.peek().ready((o.x.get() + 8) as f64, (o.z.get()
            + 8) as f64) { return; }
        if !self.night() { self.broken.remove(o); }
        let mut close: bool = !self.broken.contains(o) && (self.night() || self.alarm.get() > 0.) && self.ajar.get_or_default(o, 0.) <= 0.;
        let mut in_: bool = false;
        let mut foe: bool = false;
        let half: f64 = if self.t.peek().ward.peek().level.get() == 0 { 1.6 } else { 2.6 };
        for m in self.g.mobs.look() {
            if !m.dead() && (m.m.y() - o.y.get() as f64).abs() < 4. {
                let p: Arr<f64> = self.local(o, m.m.x(), m.m.z());
                if p[0].abs() > half + 4. || p[1].abs() > 7. { continue; }
                if m.foe() { foe = true; } else if p[0].abs() < half - 0.2 && p[1].abs() < 2.6 { in_ = true; }
            }
        }
        let p: Arr<f64> = self.local(o, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.z());
        let hero: bool = p[0].abs() < half + 0.4 && p[1].abs() < 1.2;
        if in_ && !foe { self.ajar.put_quiet(o.clone(), 2.); }
        if in_ && !foe || hero { close = false; }
        let is: bool = self.shut(o);
        if close != is { self.set(o, close, &(if is { s!("door") } else { s!("gate") })); }
    }
    pub fn set(&self, o: &Ref<ward::Gate>, close: bool, sound: &Str) {
        let w: Ref<World> = self.g.world.get();
        w.begin();
        for b in o.bars.iter() {
            let v: i32 = w.get(b[0], b[1], b[2]);
            if close && v & 255 == Blocks::AIR { w.set(b[0], b[1], b[2], b[3], 0); } else if !close && v == b[3] { w.set(b[0], b[1], b[2], Blocks::AIR, 0); }
        }
        w.end();
        self.g.sound.at(sound, o.x.get() as f64 + 0.5, (o.y.get() + 1) as f64, o.z.get() as f64 + 0.5, 1.,
            if self.t.peek().ward.peek().level.get() == 2 { 0.8 } else { 1.1 });
    }
    /// Is this cell part of a town gate?
    pub fn gate_3(&self, x: i32, y: i32, z: i32) -> Ref<ward::Gate> {
        if self.t.peek().is_null() || self.t.peek().ward.peek().is_null() || !self.g.world.peek().gates.contains(&Game::key(x, y, z)) { return Ref::NULL; }
        for o in self.t.peek().ward.peek().gates.look() {
            for b in o.bars.look() {
                if b[0] == x && b[1] == y && b[2] == z { return o.clone(); }
            }
        }
        Ref::NULL
    }
    /// The hero asks to be let through.
    pub fn knock(&self, x: i32, y: i32, z: i32) -> bool {
        let o: Ref<ward::Gate> = self.gate_3(x, y, z);
        if o.is_null() { return false; }
        if self.g.renown(&self.t.peek().site) <= Game::OUTLAW {
            self.g.toast(&s!("The guards will not open for you"));
            return true;
        }
        self.ajar.put_quiet(o.clone(), 6.);
        self.set(&o, false, &s!("gate"));
        true
    }
    // ------------------------------------------------------------ night raids
    pub fn raid(&self) {
        if self.raid.is_empty() {
            if self.g.peaceful.get() || self.raid_day.get() == self.day() || self.stay.get() < 25. || !(self.g.time.get() > 0.85 && self.g.time.get() < 0.985
                || self.g.time.get() < 0.12) { return; }
            self.raid_day.set(self.day());
            if Random::new(self.t.peek().site.x.get() as i64 * 31 + self.t.peek().site.z.get() as i64 * 17
                + self.raid_day.get() * 7919).next_double() < 0.34 { self.begin(); }
            return;
        }
        let rout: bool = !self.night() || self.raiders.get() > 2 && self.raiders() * 3 <= self.raiders.get();
        if rout && !self.fled.get() {
            self.fled.set(true);
            if self.night() { self.g.hud.banner(&s!("They run!"), &cat!(self.t.peek().many(), " do not like these odds")); }
        }
        for i in (0..=self.raid.size() - 1).rev() {
            let m: Ref<Mob> = self.raid.get(i);
            if m.dead() {
                if m.last() == self.g.player.peek().a { self.felled.add(1); }
                self.raid.remove_at(i);
            } else if !self.g.mobs.contains(&m) {
                if !m.routed() { self.raiders.sub(1); }
                self.raid.remove_at(i);
            } else if rout {
                m.set_routed(true);
                let dx: f64 = m.m.x() - self.t.peek().site.x.get() as f64;
                let dz: f64 = m.m.z() - self.t.peek().site.z.get() as f64;
                let l: f64 = hypot(dx, dz) + 0.1;
                m.set_target(&Ref::NULL);
                m.march.set(arr![m.m.x() + dx / l * 40., m.m.z() + dz / l * 40.]);
                if m.dist(&self.g.player.peek().a) > 60. && l > self.t.peek().site.radius.get() || m.lost.inc() + 1 > 60 { self.g.mobs.remove(&m); }
            } else if !self.at.peek().is_null() && (self.broken.contains(&self.at.get()) || !self.shut(self.at.peek())) {
                let p: Arr<f64> = self.local(self.at.peek(), m.m.x(), m.m.z());
                m.march.set(if p[1] > 1. { arr![self.at.peek().x.get() as f64 + 0.5, self.at.peek().z.get() as f64
                    + 0.5] } else { arr![self.t.peek().site.x.get() as f64 + 0.5, self.t.peek().site.z.get() as f64 + 0.5] });
            }
        }
        if !self.raid.is_empty() { return; }
        if self.raiders.get() <= 0 { return; }
        let n: Str = self.t.peek().site.name.get();
        for m in self.g.mobs.look() {
            if !m.life.peek().is_null() && !m.dead() && m.life.peek().town == self.t.get() {
                m.feel(face::Feel::GLAD, 6.);
                if m.dist(&self.g.player.peek().a) < 40. { m.act(Gesture::CHEER); }
                if self.felled.get() > 0 { m.set_trust(m.trust() + 2.); }
            }
        }
        if self.felled.get() > 0 {
            let pay: i32 = (18 + 14 * self.t.peek().site.size.get()) * (self.felled.get() + 1) / 2 + 10;
            self.g.player.peek().bag.add(&items::Stack::new_2(Items::PESO, pay));
            self.g.renown_2(&self.t.peek().site, 3);
            self.g.player.peek().growth.gain((40 + 8 * self.felled.get()) as f64);
            self.g.hud.banner(&cat!(n, " stands"), &cat!("The elder thanks you with ", Peso::say(pay)));
            self.g.sound.ui(&s!("goal"), 0.5, 1.);
        } else { self.g.hud.banner(&cat!(n, " stands"), &cat!("The guards held the ", self.side.get(), " gate")); }
        self.aim.set(Arr::NULL);
        self.at.set(Ref::NULL);
    }
    pub fn day(&self) -> i64 { (if self.g.time.get() < 0.5 { self.g.day.get() - 1 } else { self.g.day.get() }) as i64 }
    /// The enemy gathers outside the gate that faces its home. For tests too.
    pub fn begin(&self) -> bool {
        if self.t.peek().is_null() || self.t.peek().ward.peek().is_null() || self.g.delve.tamed(self.t.peek()) { return false; }
        if self.raided() { return true; }
        let mut best: f64 = -9.;
        self.at.set(Ref::NULL);
        for o in self.t.peek().ward.peek().gates.look() {
            let a: f64 = ((o.z.get() - self.t.peek().site.z.get()) as f64).atan2((o.x.get() - self.t.peek().site.x.get()) as f64);
            let c: f64 = (a - self.t.peek().lair.get()).cos();
            if c > best && self.g.world.peek().ready(o.x.get() as f64, o.z.get() as f64) {
                best = c;
                self.at.set(o.clone());
            }
        }
        if self.at.peek().is_null() { return false; }
        let dx: i32 = if self.at.peek().side.get() == 1 { 1 } else if self.at.peek().side.get() == 0 { -1 } else { 0 };
        let dz: i32 = if self.at.peek().side.get() == 3 { 1 } else if self.at.peek().side.get() == 2 { -1 } else { 0 };
        let n: i32 = 3 + self.t.peek().ward.peek().level.get() + max(0, self.g.opt.difficulty.get() - 1)
            + (if self.t.peek().foe.get() == actor::Kind::GLOB { 2 } else { 0 });
        self.raid.clear();
        self.felled.set(0);
        self.fled.set(false);
        {
            let mut i: i32 = 0;
            while i < n * 6 && self.raid.size() < n {
                'c1: {
                    let d: f64 = 30. - i as f64 * 0.3 + self.g.rnd.next_double() * 6.;
                    let s: f64 = (self.g.rnd.next_double() - 0.5) * 18.;
                    let x: f64 = self.at.peek().x.get() as f64 + 0.5 + dx as f64 * d + dz as f64 * s;
                    let z: f64 = self.at.peek().z.get() as f64 + 0.5 + dz as f64 * d + dx as f64 * s;
                    if !self.g.world.peek().ready(x, z) { break 'c1; }
                    let y: f64 = self.g.world.peek().floor(x, (Blocks::H - 6) as f64, z);
                    if y < Blocks::SEA as f64 + 0.5 || (y - self.at.peek().y.get() as f64).abs() > 14. { break 'c1; }
                    let m: Ref<Mob> = Mob::of(&self.g, self.t.peek().foe.get(), x, y + 0.05, z);
                    if !m.m.free_3(x, y + 0.3, z) { break 'c1; }
                    m.march.set(arr![self.at.peek().x.get() as f64 + 0.5 + dx as f64 * 1.2, self.at.peek().z.get() as f64 + 0.5 + dz as f64 * 1.2]);
                    self.g.mobs.add(m.clone());
                    self.raid.add(m.clone());
                }
                i += 1;
            }
        }
        self.raiders.set(self.raid.size());
        if self.raiders.get() == 0 { return false; }
        self.side.set(Watch::of(((self.at.peek().z.get() - self.t.peek().site.z.get()) as f64).atan2((self.at.peek().x.get() - self.t.peek().site.x.get()) as f64)));
        self.g.hud.banner(&cat!("The bell of ", self.t.peek().site.name.get(), " rings"), &cat!(self.t.peek().many(), " at the ", self.side.get(), " gate"));
        self.call((self.at.peek().x.get() + dx * 12) as f64, self.at.peek().y.get() as f64, (self.at.peek().z.get() + dz * 12) as f64, 12.);
        true
    }
    /// Attackers in front of a shut gate beat on it until it breaks.
    pub fn bash(&self, dt: f64) {
        if self.at.peek().is_null() || self.raid.is_empty() || self.broken.contains(&self.at.get()) || self.t.peek().is_null()
            || !self.shut(self.at.peek()) { return; }
        let mut n: i32 = 0;
        for m in self.raid.look() {
            let p: Arr<f64> = self.local(self.at.peek(), m.m.x(), m.m.z());
            if !m.dead() && m.target().is_null() && p[0].abs() < 3.4 && p[1] > 0. && p[1] < 3.4 {
                n += 1;
                if !m.f.peek().is_null() && m.f.peek().attack.peek().is_null() && self.g.rnd.next_double() < dt * 0.8 { m.f.peek().press(1); }
            }
        }
        if n == 0 { return; }
        let h: f64 = self.shut.get_or_default(&self.at.get(), 0.);
        let k: f64 = h + dt * n as f64;
        if (k / 1.4) as i32 != (h / 1.4) as i32 {
            let y: f64 = self.at.peek().y.get() as f64 + 1.2;
            self.g.sound.at(&(if self.t.peek().ward.peek().level.get() == 2 { s!("clang") } else { s!("smash") }), self.at.peek().x.get() as f64 + 0.5, y,
                self.at.peek().z.get() as f64 + 0.5, 1.2, 0.7 + self.g.rnd.next_double() * 0.2);
            self.g.fx.burst(Fx::CHUNK, 8, self.at.peek().x.get() as f64 + 0.5, y, self.at.peek().z.get() as f64 + 0.5, 0.8, 2.4, 0.07, 0.6,
                if self.t.peek().ward.peek().level.get() == 2 { 0xff9098a0_u32 as i32 } else { 0xff8a6038_u32 as i32 }, 0., 11.);
        }
        self.shut.put_quiet(self.at.get(), k);
        if k > arr![10., 32., 64.][self.t.peek().ward.peek().level.get()] {
            self.broken.add(self.at.get());
            self.shut.remove(&self.at.get());
            self.set(&self.at.get(), false, &s!("crumble"));
            self.g.fx.burst(Fx::CHUNK, 40, self.at.peek().x.get() as f64 + 0.5, self.at.peek().y.get() as f64 + 1.4, self.at.peek().z.get() as f64 + 0.5, 1.6,
                4., 0.11, 1.1, 0xff8a6038_u32 as i32, 0., 11.);
            self.g.hud.banner(&cat!("The ", self.side.get(), " gate is broken"), &s!("Stand with the guards"));
        }
    }
    /// Smoke rises from the chimneys while people are at home and cooking.
    pub fn smoke(&self, dt: f64) {
        if self.t.peek().is_null() || self.g.blind.get() || self.puff.put(self.puff.get() - dt) > 0. { return; }
        self.puff.set(0.16);
        let busy: bool = self.g.time.get() > 0.24 && self.g.time.get() < 0.34 || self.g.time.get() > 0.46 && self.g.time.get() < 0.56
            || self.g.time.get() > 0.68 && self.g.time.get() < 0.93;
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        for c in self.t.peek().smoke.look() {
            let d: f64 = (c[0] - self.g.cam.x.get()).abs() + (c[2] - self.g.cam.z.get()).abs();
            if d > 170. || !busy && rt::num::inc(&mut k) % 3 != 0 || rt::num::inc(&mut n) > 13 { continue; }
            let q: i32 = 0xb0 + self.g.rnd.next_int_below(40);
            self.g.fx.add(Fx::SMOKE, c[0] + self.g.rnd.next_gaussian() * 0.04, c[1], c[2] + self.g.rnd.next_gaussian() * 0.04,
                self.g.rnd.next_gaussian() * 0.10, 1.7 + self.g.rnd.next_double() * 0.4, self.g.rnd.next_gaussian() * 0.10, 0.62
                + self.g.rnd.next_double() * 0.22, 19. + self.g.rnd.next_double() * 7., 0x8c000000_u32 as i32 | q << 16 | q << 8 | q, 0., 0., 0.);
        }
    }
}

