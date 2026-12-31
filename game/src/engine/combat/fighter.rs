#[allow(unused_imports)]
use crate::prelude::*;

/// Turns button presses into fighting: chains attacks, remembers early presses, spends stamina, dodges, guards, aims and fires, and mixes it all with
/// walking into one flowing motion. Players and computer-controlled characters use the same class.
#[derive(Default)]
#[repr(C)]
pub struct Fighter {
    pub weapon: Var<Ref<Weapon>>,
    pub off: Var<Ref<Weapon>>,
    /// A shield on the left arm: guarding holds it in front.
    pub shield: Var<bool>,
    pub travel: Fin<Ref<motion::Travel>>,
    pub flow: Fin<Ref<motion::Flow>>,
    pub base: Fin<Arr<f64>>,
    pub over: Fin<Arr<f64>>,
    pub stance: Fin<Arr<f64>>,
    /// How quickly stamina comes back, and what a dodge costs; 1 is ordinary.
    pub recover: Var<f64>,
    pub dodging: Var<f64>,
    pub attack: Var<Ref<Attack>>,
    pub time: Var<f64>,
    pub stamina: Var<f64>,
    pub max_stamina: Var<f64>,
    pub ready: Var<f64>,
    pub tired: Var<f64>,
    pub chain: Var<i32>,
    pub since: Var<f64>,
    pub queued: Var<i32>,
    pub queued_at: Var<f64>,
    pub guard: Var<bool>,
    pub aiming: Var<bool>,
    pub blocked_move: Var<bool>,
    pub guard_time: Var<f64>,
    pub aim_yaw: Var<f64>,
    pub aim_pitch: Var<f64>,
    pub recoil: Var<f64>,
    pub recoil_up: Var<f64>,
    pub aim_w: Var<f64>,
    pub guard_w: Var<f64>,
    pub act: Var<Ref<motion::Clip>>,
    pub act_mask: Var<Arr<f64>>,
    pub act_t: Var<f64>,
    pub act_speed: Var<f64>,
    pub act_w: Var<f64>,
    pub action: Var<Str>,
    /// Seconds of the current dodge left during which nothing hits.
    pub safe: Var<f64>,
    pub dodge: Var<f64>,
    pub freeze: Var<f64>,
    pub swing: Var<i32>,
    pub last_window: Var<i32>,
    pub edge: Fin<Arr<f64>>,
    pub last_tip: Fin<Arr<f64>>,
    pub lift: Fin<Arr<f64>>,
    pub tempo: Var<f64>,
    pub rolling: Var<bool>,
    pub air_end: Var<bool>,
    pub st_w: Var<f64>,
    pub shoot_t: Var<f64>,
    pub shooting: Var<bool>,
}
impl rt::Obj for Fighter {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 73, name: "engine.combat.Fighter", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.weapon, to);
        rt::cycles::see(&self.off, to);
        rt::cycles::see(&self.travel, to);
        rt::cycles::see(&self.flow, to);
        rt::cycles::see(&self.base, to);
        rt::cycles::see(&self.over, to);
        rt::cycles::see(&self.stance, to);
        rt::cycles::see(&self.attack, to);
        rt::cycles::see(&self.act, to);
        rt::cycles::see(&self.act_mask, to);
        rt::cycles::see(&self.edge, to);
        rt::cycles::see(&self.last_tip, to);
        rt::cycles::see(&self.lift, to);
    }
}
#[allow(dead_code)]
impl Fighter {
    pub fn new(w: &Ref<Weapon>) -> Ref<Fighter> {
        let it = Ref::<Fighter>::alloc(); it.construct(w); it
    }
    pub fn construct(&self, w: &Ref<Weapon>) {
        Fin::init(&self.travel, motion::Travel::new());
        Fin::init(&self.flow, motion::Flow::new());
        Fin::init(&self.base, Arr::<f64>::new(Motion::N));
        Fin::init(&self.over, Arr::<f64>::new(Motion::N));
        Fin::init(&self.stance, Motion::rest());
        self.recover.set(1.);
        self.dodging.set(1.);
        self.stamina.set(100.);
        self.max_stamina.set(100.);
        self.since.set(9.);
        self.act_speed.set(1.);
        self.action.set(s!(""));
        self.dodge.set(-1.);
        Fin::init(&self.edge, Arr::<f64>::new(3));
        Fin::init(&self.last_tip, Arr::<f64>::new(3));
        Fin::init(&self.lift, Arr::<f64>::new(2));
        self.tempo.set(1.);
        self.weapon.set(w.clone());
    }
    pub fn style(&self) -> Ref<Style> {
        if !self.off.peek().is_null() { Style::get(&s!("Tempest")) } else { self.weapon.peek().style() }
    }
    pub fn busy(&self) -> bool { !self.attack.peek().is_null() || self.dodge.get() >= 0. }
    /// 1 light, 2 heavy. Presses made a little too early are kept and used as soon as the current move allows it.
    pub fn press(&self, kind: i32) {
        self.queued.set(kind);
        self.queued_at.set(0.);
    }
    pub fn hold(&self, w: &Ref<Weapon>, second: &Ref<Weapon>) {
        if *w == self.weapon.get() && self.off.get() == *second { return; }
        self.weapon.set(w.clone());
        self.off.set(second.clone());
        self.attack.set(Ref::NULL);
        self.flow.change();
        self.chain.set(0);
    }
    pub fn start(&self, a: &Ref<Attack>) {
        self.attack.set(a.clone());
        self.time.set(0.);
        self.stamina.sub(a.stamina.get() * self.weapon.peek().effort.get() * (if self.weapon.peek().kind.get().two.get() { 1.25 } else { 1. }));
        self.swing.add(1);
        self.last_window.set(0);
        self.flow.change();
        self.ready.set(6.);
        if self.stamina.get() <= 0. {
            self.stamina.set(0.);
            self.tired.set(1.1);
        }
    }
    /// Plays a one-off gesture such as eating, mining or flinching over the current movement.
    pub fn play(&self, name: &Str, c: &Ref<motion::Clip>, mask: &Arr<f64>, speed: f64) {
        self.act.set(c.clone());
        self.act_mask.set(mask.clone());
        self.act_t.set(0.);
        self.act_speed.set(speed);
        self.action.set(name.clone());
        self.act_w.set(1.);
        self.flow.change();
    }
    pub fn act(&self) -> Ref<motion::Clip> { self.act.get() }
    pub fn playing(&self, n: &Str) -> bool { !self.act.peek().is_null() && self.action.peek().equals(n) }
    pub fn play_time(&self) -> f64 { if self.act.peek().is_null() { -1. } else { self.act_t.get() } }
    pub fn stop_play(&self) {
        if !self.act.peek().is_null() {
            self.act.set(Ref::NULL);
            self.action.set(s!(""));
            self.flow.change();
        }
    }
    pub fn dodge(&self, roll: bool) -> bool {
        if self.dodge.get() >= 0. || self.stamina.get() < 8. || !self.attack.peek().is_null()
            && self.time.get() < self.attack.peek().cancel.get() * 0.6 { return false; }
        self.attack.set(Ref::NULL);
        self.dodge.set(0.);
        self.stamina.sub((if roll { 18 } else { 11 }) as f64 * self.dodging.get());
        self.rolling.set(roll);
        self.safe.set(if roll { 0.36 } else { 0.24 });
        self.flow.change();
        true
    }
    pub fn rolling(&self) -> bool { self.dodge.get() >= 0. && self.rolling.get() }
    /// A short pause on impact that makes hits feel solid.
    pub fn hit_stop(&self, s: f64) { self.freeze.set(max(self.freeze.get(), s)); }
    pub fn flinch(&self, hard: bool) {
        if hard {
            self.attack.set(Ref::NULL);
            self.queued.set(0);
        }
        self.play(&s!("hurt"), &(if hard { Style::st().STAGGER.clone() } else { Style::st().FLINCH.clone() }),
            &(if hard { Motion::st().ALL.clone() } else { Motion::st().UPPER.clone() }), 1.);
    }
    /// True while the current attack can hurt; each swing has a new number so nobody is hit twice by one swing.
    pub fn live(&self) -> bool { !self.attack.peek().is_null() && self.attack.peek().live(self.time.get()) }
    pub fn hit_id(&self) -> i32 {
        self.swing.get() * 4 + (if self.attack.peek().is_null() { 0 } else { self.attack.peek().window(self.time.get()) })
    }
    /// How fast the current move carries the body forward.
    pub fn drive(&self) -> f64 {
        if self.dodge.get() >= 0. {
            return if self.rolling.get() { 6.4 * self.style().evade.get() * (1. - Motion::ss(0.36, 0.58,
                self.dodge.get())) } else { 7.2 * self.style().evade.get() * (1. - Motion::ss(0.12, 0.34, self.dodge.get())) };
        }
        if self.attack.peek().is_null() || self.freeze.get() > 0. { return 0.; }
        let a: f64 = self.attack.peek().from.get() - 0.07;
        let b: f64 = self.attack.peek().to.get();
        if self.time.get() > a && self.time.get() < b { self.attack.peek().step.get() } else { 0. }
    }
    pub fn num(b: bool) -> f64 { (if b { 1 } else { 0 }) as f64 }
    /// Has the solver do it, see core/src/anim/fighter.rs for the order of the numbers.
    pub fn updated(&self, dt: f64, sprinting: bool, airborne: bool) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        if o.is_null() { return false; }
        let s: Ref<Style> = self.style();
        let k: Any = s.core(&o);
        let g: Any = o.gaits();
        let mask: i32 = if self.act_mask.get() == Motion::st().ALL || self.act.peek().is_null() { 0 } else if self.act_mask.get() == Motion::st().UPPER { 1 } else if self.act_mask.get() == Motion::st().ARMS { 2 } else if self.act_mask.get() == Motion::st().RIGHT { 3 } else { -1 };
        if k.is_null() || g.is_null() || mask < 0 { return false; }
        let w: Ref<Weapon> = self.weapon.get();
        let a: Ref<Attack> = self.attack.get();
        let b: Ref<Gun> = w.gun.get();
        let n: Arr<f64> = arr![self.time.get(), self.stamina.get(), self.max_stamina.get(), self.ready.get(), self.tired.get(), self.chain.get() as f64,
            self.since.get(), self.queued.get() as f64, self.queued_at.get(), Fighter::num(self.guard.get()), Fighter::num(self.aiming.get()),
            self.guard_time.get(), self.aim_yaw.get(), self.aim_pitch.get(), self.recoil.get(), self.recoil_up.get(), self.aim_w.get(), self.guard_w.get(),
            self.act_t.get(), self.act_speed.get(), Fighter::num(self.action.peek().equals(&s!("hurt"))), mask as f64, self.safe.get(), self.dodge.get(),
            self.freeze.get(), self.swing.get() as f64, self.tempo.get(), self.recover.get(), Fighter::num(self.rolling.get()),
            Fighter::num(self.air_end.get()), self.st_w.get(), self.shoot_t.get(), Fighter::num(self.shooting.get()), Fighter::num(self.shield.get()),
            w.speed.get(), w.effort.get(), Fighter::num(w.kind.get().two.get()), Fighter::num(w.kind.get().gun()), Fighter::num(w.kind.get().one_hand()),
            if b.is_null() { -1. } else { b.reloading.get() }, if b.is_null() { 1. } else { b.reload.get() }, if a.is_null() { 0. } else { a.cancel.get() },
            if a.is_null() { 0. } else { Fighter::num(a.limb.get() == attack::Limb::FOOT_L || a.limb.get() == attack::Limb::FOOT_R) },
            if a.is_null() { 0. } else { Fighter::num(a.heavy.get()) }, 0., 0., 0., Fighter::num(sprinting), Fighter::num(airborne), 0., 0., 0., 0., 0., 0.,
            0., 0., 0., 0., 0., 0., 0., 0.];
        Solver::put(&self.travel, &n, 49);
        let m: Arr<f64> = self.flow.numbers();
        if !o.fight(&g, &k, &(if a.is_null() { Any::NULL } else { o.of(&a.clip) }),
            &(if self.act.peek().is_null() { Any::NULL } else { o.of(self.act.peek()) }),
            &o.of(&(if self.rolling.get() { Style::st().ROLL.clone() } else { Style::st().SIDESTEP.clone() })), &n, &m, &self.flow.out, dt) { return false; }
        self.flow.set_numbers(&m);
        Solver::get(&self.travel, &n, 49);
        self.time.set(n[0]);
        self.stamina.set(n[1]);
        self.ready.set(n[3]);
        self.tired.set(n[4]);
        self.chain.set(n[5] as i32);
        self.since.set(n[6]);
        self.queued.set(n[7] as i32);
        self.queued_at.set(n[8]);
        self.guard_time.set(n[11]);
        self.recoil.set(n[14]);
        self.recoil_up.set(n[15]);
        self.aim_w.set(n[16]);
        self.guard_w.set(n[17]);
        self.act_t.set(n[18]);
        self.safe.set(n[22]);
        self.dodge.set(n[23]);
        self.freeze.set(n[24]);
        self.swing.set(n[25] as i32);
        self.air_end.set(n[29] != 0.);
        self.st_w.set(n[30]);
        self.shoot_t.set(n[31]);
        self.shooting.set(n[32] != 0.);
        if n[44] > 0. {
            let q: i32 = n[44] as i32 - 1;
            let set: i32 = q >> 8;
            self.attack.set((if set == 0 { s.light.get() } else if set == 1 { s.heavy.get() } else if set == 2 { s.sprint.get() } else { s.air.get() })[q & 255].clone());
            self.last_window.set(0);
        } else if n[45] == 0. { self.attack.set(Ref::NULL); }
        if n[46] == 0. && !self.act.peek().is_null() {
            self.act.set(Ref::NULL);
            self.action.set(s!(""));
        }
        true
    }
    /// Advances everything and returns the channels to draw. sprinting and airborne choose special attacks.
    pub fn update(&self, mut dt: f64, sprinting: bool, airborne: bool) -> Arr<f64> {
        if self.updated(dt, sprinting, airborne) { return self.flow.out.clone(); }
        let real: f64 = dt;
        if self.freeze.get() > 0. {
            self.freeze.sub(dt);
            dt *= 0.06;
        }
        let sp: f64 = self.weapon.peek().speed.get() * self.style().speed.get() * self.tempo.get();
        self.since.add(dt);
        self.ready.set(max(0., self.ready.get() - dt));
        self.safe.set(max(0., self.safe.get() - dt));
        self.tired.set(max(0., self.tired.get() - dt));
        self.queued_at.add(dt);
        if self.queued.get() != 0 && self.queued_at.get() > 0.45 { self.queued.set(0); }
        if self.attack.peek().is_null() && self.dodge.get() < 0. && self.tired.get() <= 0. {
            self.stamina.set(min(self.max_stamina.get(), self.stamina.get() + dt * (if self.guard.get() { 10 } else { 26 }) as f64 * self.recover.get()));
        }
        self.recoil.mul((-dt * 13.).exp());
        self.recoil_up.mul((-dt * 7.).exp());
        if !self.attack.peek().is_null() {
            self.time.add(dt * sp);
            if self.time.get() >= self.attack.peek().clip.length.get() || self.air_end.get() && !airborne {
                if self.air_end.get() { self.flow.change(); }
                self.attack.set(Ref::NULL);
                self.air_end.set(false);
                self.since.set(0.);
            }
        }
        if self.dodge.get() >= 0. {
            self.dodge.add(dt * (if self.rolling.get() { 1.05 } else { 1. }));
            if self.dodge.get() > (if self.rolling.get() { 0.56 } else { 0.38 }) {
                self.dodge.set(-1.);
                self.flow.change();
            }
        }
        if self.queued.get() != 0 && self.dodge.get() < 0. && self.stamina.get() > 0. && self.tired.get() <= 0. && (self.attack.peek().is_null()
            || self.time.get() >= self.attack.peek().cancel.get() && !self.air_end.get()) {
            let s: Ref<Style> = self.style();
            let set: Arr<Ref<Attack>> = if airborne && !s.air.peek().is_null() { s.air.get() } else if sprinting
                && !s.sprint.peek().is_null() { s.sprint.get() } else if self.queued.get() == 2 { s.heavy.get() } else { s.light.get() };
            if self.attack.peek().is_null() && self.since.get() > 0.55 { self.chain.set(0); }
            let a: Ref<Attack> = if set == s.light.get() { set[self.chain.inc() % set.len()].clone() } else { set[0].clone() };
            if set != s.light.get() { self.chain.set(0); }
            self.start(&a);
            self.air_end.set(airborne && a.to.get() > 5.);
            self.queued.set(0);
        }
        self.travel.step(dt);
        let fight: bool = self.ready.get() > 0. || self.guard.get() || self.aiming.get() || self.weapon.peek().kind.get().gun();
        self.st_w.add(((if fight { 1 } else { 0 }) as f64 - self.st_w.get()) * (1. - (-dt * 9.).exp()));
        let rest: Arr<f64> = Motion::rest();
        rest.copy_to(0, &self.stance, 0, Motion::N);
        Motion::mix(&self.stance, &self.style().ready, self.st_w.get(), &Arr::NULL);
        if self.guard.get() {
            self.guard_time.add(dt);
            self.ready.set(max(self.ready.get(), 2.));
        } else { self.guard_time.set(0.); }
        self.guard_w.add(((if self.guard.get() && self.attack.peek().is_null() { 1 } else { 0 }) as f64 - self.guard_w.get()) * (1. - (-dt * 18.).exp()));
        if self.guard_w.get() > 0.001 { Motion::mix(&self.stance, &self.style().guard, self.guard_w.get(), &Arr::NULL); }
        if self.shield.get() && self.weapon.peek().kind.get().one_hand() {
            let e: f64 = self.guard_w.get();
            let on: f64 = max(self.st_w.get(), 0.55);
            self.stance.add(Motion::LX, (0.27 + (0.09_f64 - 0.27) * e - self.stance[Motion::LX]) * on);
            self.stance.add(Motion::LY, (1.05 + (1.25_f64 - 1.05) * e - self.stance[Motion::LY]) * on);
            self.stance.add(Motion::LZ, (0.17 + (0.40_f64 - 0.17) * e - self.stance[Motion::LZ]) * on);
            self.stance.mul(Motion::LON, 1. - on);
            self.stance.add(Motion::EL, (0.30 - self.stance[Motion::EL]) * on);
            self.stance.sub(Motion::RX, 0.05 * e);
            self.stance.sub(Motion::RY, 0.12 * e);
            self.stance.sub(Motion::RZ, 0.10 * e);
        }
        if self.weapon.peek().kind.get().gun() && !self.aiming.get() && !self.shooting.get() {
            self.stance.sub(Motion::RY, 0.22 * self.st_w.get());
            self.stance.sub(Motion::RZ, 0.10 * self.st_w.get());
            self.stance.sub(Motion::BY, 0.45 * self.st_w.get());
        }
        self.travel.ready.set(max(self.st_w.get(), self.guard_w.get()));
        Motion::travel(&self.travel, &self.stance, &self.base);
        if self.dodge.get() >= 0. {
            (if self.rolling.get() { Style::st().ROLL.clone() } else { Style::st().SIDESTEP.clone() }).at(self.dodge.get(), &self.over);
            Motion::mix(&self.base, &self.over, 1., &Arr::NULL);
        } else if !self.attack.peek().is_null() {
            self.attack.peek().clip.at(self.time.get(), &self.over);
            let moving: f64 = min(1., hypot(self.travel.left.get(), self.travel.forward.get()) / 3.);
            if airborne { Motion::mix(&self.base, &self.over, 1., &Arr::NULL); } else {
                Motion::mix(&self.base, &self.over, 1., &(if self.attack.peek().limb.get() == attack::Limb::FOOT_L
                    || self.attack.peek().limb.get() == attack::Limb::FOOT_R || self.attack.peek().heavy.get()
                    || moving < 0.2 { Motion::st().ALL.clone() } else { Motion::st().UPPER.clone() }));
                if moving >= 0.2 && !self.attack.peek().heavy.get() {
                    for i in Motion::HX..=Motion::HROL { self.base.add(i, (self.over[i] - self.base[i]) * 0.6); }
                }
            }
        }
        if !self.act.peek().is_null() {
            self.act_t.add(dt * self.act_speed.get());
            if self.act_t.get() >= self.act.peek().length.get() { self.stop_play(); } else {
                self.act.peek().at(self.act_t.get(), &self.over);
                let moving: f64 = min(1., hypot(self.travel.left.get(), self.travel.forward.get()) / 2.);
                let rs: Arr<f64> = Motion::rest();
                let w: f64 = min(1., self.act_t.get() * 12.) * min(1., (self.act.peek().length.get() - self.act_t.get()) * 8.);
                let m: Arr<f64> = if self.act_mask.get() == Motion::st().ALL && (moving > 0.3
                    || self.travel.seat.get() > 0.) { Motion::st().UPPER.clone() } else { self.act_mask.get() };
                if self.travel.seat.get() > 0. && !self.action.peek().equals(&s!("hurt")) {
                    self.over.add(Motion::RY, self.base[Motion::HY]);
                    self.over.add(Motion::LY, self.base[Motion::HY]);
                    self.over.add(Motion::RZ, self.base[Motion::HZ]);
                    self.over.add(Motion::LZ, self.base[Motion::HZ]);
                }
                if self.action.peek().equals(&s!("hurt")) {
                    for i in 0..Motion::N { self.base.add(i, (self.over[i] - rs[i]) * m[i]); }
                } else { Motion::mix(&self.base, &self.over, w, &m); }
            }
        }
        self.aim_w.add(((if (self.aiming.get() || self.shooting.get()) && self.attack.peek().is_null()
            && self.dodge.get() < 0. { 1 } else { 0 }) as f64 - self.aim_w.get()) * (1. - (-dt * 16.).exp()));
        if self.weapon.peek().kind.get().gun() && self.aim_w.get() > 0.01 { self.aim(&self.base, self.aim_w.get()); }
        self.shoot_t.sub(dt);
        self.shooting.set(self.shoot_t.get() > 0.);
        if self.weapon.peek().kind.get().two.get() && (!self.attack.peek().is_null() || self.aiming.get() || self.ready.get() > 0. && self.act.peek().is_null()
            && self.dodge.get() < 0.) { self.base.set(Motion::LON, 1.); }
        self.flow.step(&self.base, if real > 0. { max(dt, 1e-4) } else { 0. })
    }
    /// The shape the right (0) or left (1) hand has while it is busy with this weapon, or null when it is free. armed: something really is in the hands.
    pub fn hand(&self, side: i32, armed: bool, lon: f64) -> Arr<f64> {
        let k: weapon::Kind = self.weapon.peek().kind.get();
        if armed && (side == 0 || !self.off.peek().is_null() || k == weapon::Kind::DAGGERS || k.two.get() && lon > 0.4) {
            return if k.gun() && side == 0 { Fingers::st().TRIGGER.clone() } else if k.gun() { Fingers::st().HOLD.clone() } else { Fingers::st().GRIP.clone() };
        }
        if self.shield.get() && side == 1 && (!armed || k.one_hand()) { return Fingers::st().GRIP.clone(); }
        if k == weapon::Kind::FISTS && (!self.attack.peek().is_null() || self.guard.get() || self.st_w.get() > 0.5 && (self.act.peek().is_null()
            || self.action.peek().equals(&s!("hurt")))) { Fingers::st().FIST.clone() } else { Arr::NULL }
    }
    /// How far the guard is up, 0 to 1.
    pub fn guarding(&self) -> f64 { self.guard_w.get() }
    pub fn shot(&self, kick: f64) {
        self.recoil.set(min(1.6, self.recoil.get() + 1.));
        self.recoil_up.add(kick);
        self.shoot_t.set(1.1);
        self.ready.set(6.);
    }
    pub fn aim(&self, c: &Arr<f64>, w: f64) {
        let y: f64 = max(-1.2, min(1.2, self.aim_yaw.get()));
        let p: f64 = self.aim_pitch.get() + self.recoil_up.get() * 0.8;
        let cp: f64 = p.cos();
        let bx: f64 = y.sin() * cp;
        let by: f64 = p.sin();
        let bz: f64 = y.cos() * cp;
        let a: Arr<f64> = c.copy();
        let two: bool = self.weapon.peek().kind.get().two.get();
        a.set(Motion::CPIT, c[Motion::CPIT] - p * 0.45);
        a.set(Motion::CYAW, c[Motion::CYAW] + y * 0.5);
        a.set(Motion::NYAW, y);
        a.set(Motion::NPIT, -p * 0.85);
        let sx: f64 = -0.12;
        let sy: f64 = 1.385 + (if two { 0.03 } else { 0.05 }) + p * 0.05;
        let d: f64 = (if two { 0.26 } else { 0.58 }) - self.recoil.get() * 0.075;
        a.set(Motion::RX, sx + bx * d);
        a.set(Motion::RY, sy + by * d - (if two { 0.07 } else { 0. }));
        a.set(Motion::RZ, 0.03 + bz * d);
        a.set(Motion::BX, bx);
        a.set(Motion::BY, by + self.recoil.get() * 0.06);
        a.set(Motion::BZ, bz);
        a.set(Motion::LON, (if two { 1 } else { 0 }) as f64);
        a.set(Motion::ER, if two { 0.5 } else { 0.1 });
        Motion::mix(c, &a, w, &Arr::NULL);
        if !self.weapon.peek().gun.peek().is_null() && self.weapon.peek().gun.peek().reloading.get() >= 0. {
            let t: f64 = self.weapon.peek().gun.peek().reloading.get() / self.weapon.peek().gun.peek().reload.get();
            let k: f64 = (min(1., t) * PI).sin();
            c.sub(Motion::RY, 0.16 * k);
            c.sub(Motion::RZ, 0.06 * k);
            c.add(Motion::BY, 0.45 * k);
            c.add(Motion::BX, 0.25 * k);
            c.set(Motion::LON, 1. - k);
            c.set(Motion::LX, 0.10);
            c.set(Motion::LY, 1.02 + 0.22 * (t * PI * 3.).sin());
            c.set(Motion::LZ, 0.30);
        }
    }
    /// Turns the weapon so its edge leads the swing. Call with the weapon tip in the body's own frame.
    pub fn track_edge(&self, tip: &Arr<f64>, dt: f64) {
        if dt <= 0. { return; }
        let k: f64 = min(1., dt * 25.);
        for i in 0..3 {
            let v: f64 = (tip[i] - self.last_tip[i]) / dt * 0.12;
            self.edge.add(i, (v - self.edge[i]) * k);
            self.last_tip.set(i, tip[i]);
        }
    }
}

