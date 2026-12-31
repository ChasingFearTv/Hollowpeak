#[allow(unused_imports)]
use crate::prelude::*;

/// The rider drives the mount's mover. Only one controller may steer a given horse.
#[derive(Default)]
#[repr(C)]
pub struct Riding {
    pub p: Fin<Ref<Player>>,
    pub g: Fin<Ref<Game>>,
    pub mount: Var<Ref<Mob>>,
    pub left: Var<Ref<Mob>>,
    pub right: Var<Ref<Mob>>,
    pub cue: Var<f64>,
    pub pause: Var<f64>,
    pub pair_time: Var<f64>,
    pub together: Var<f64>,
    pub heading: Var<f64>,
    pub last_stride: Var<f64>,
    pub wins: Var<i32>,
    pub balance: Var<Key>,
}
impl rt::Obj for Riding {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 358, name: "hp.Riding", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.mount, to);
        rt::cycles::see(&self.left, to);
        rt::cycles::see(&self.right, to);
        rt::cycles::see(&self.balance, to);
    }
}
#[allow(dead_code)]
impl Riding {
    pub fn new(player: &Ref<Player>) -> Ref<Riding> {
        let it = Ref::<Riding>::alloc(); it.construct(player); it
    }
    pub fn construct(&self, player: &Ref<Player>) {
        Fin::init(&self.p, player.clone());
        Fin::init(&self.g, self.p.g.clone());
    }
    pub fn current(&self) -> Ref<Mob> { self.mount.get() }
    pub fn mounted(&self) -> bool { !self.mount.peek().is_null() }
    pub fn food(&self, m: &Ref<Mob>, id: i32) -> bool {
        for f in Tame::love_1(m).food.iter() {
            if id == f { return true; }
        }
        false
    }
    pub fn offer(&self, m: &Ref<Mob>, id: i32) -> Str {
        if m.horse.peek().is_null() || m.slumber() > 0. || m.dead() || m.is_a::<Pet>() || id == Items::DROWSE { return Str::NULL; }
        if m.horse.peek().busy.get() { return s!("Give the horses a moment"); }
        if m.tame.peek().is_null() { return if Tame::can(m) { s!("[Use] Ride and balance through three bucks") } else { Str::NULL }; }
        if self.food(m, id) && m.hp() < m.max() { return cat!("[Use] Feed ", m.name.get()); }
        if self.p.crouch.get() { return cat!("[Use] Pat ", m.name.get()); }
        if m.horse.peek().young() { return cat!("[Use] Pat ", m.name.get(), "   (foal)"); }
        if self.p.lock.get().same_as(m) {
            return cat!("[Use] Horse options", if self.mate(m).is_null() { s!("") } else { s!("   /   Breed") });
        }
        if self.food(m, id) { return cat!(m.name.get(), " is full    [Lock] Horse options"); }
        cat!("[Use] Ride ", m.name.get(), "    [Lock] Horse options    [Crouch] + [Use] Pat")
    }
    pub fn use_(&self, m: &Ref<Mob>, id: i32) {
        if m.horse.peek().busy.get() { return; }
        if m.tame.peek().is_null() {
            self.ride(m);
            return;
        }
        if self.p.crouch.get() || m.horse.peek().young() || self.food(m, id) && m.hp() < m.max() {
            Tame::act(m, id);
            self.g.goal(&s!("pet"));
        } else if self.p.lock.get().same_as(m) { self.options(m); } else if self.food(m, id) { self.g.toast(&cat!(m.name.get(),
            " is already healthy")); } else { self.ride(m); }
    }
    pub fn mate(&self, m: &Ref<Mob>) -> Ref<Mob> {
        if !self.left.peek().is_null() || !m.horse.peek().ready(m) { return Ref::NULL; }
        let mut best: f64 = 4.5;
        let mut near: Ref<Mob> = Ref::NULL;
        for n in self.g.mobs.look() {
            if *n != *m && !n.horse.peek().is_null() && n.horse.peek().ready(n) && (m.y() - n.y()).abs() < 1. && m.dist(n.up_to::<Actor>()) < best {
                near = n.clone();
                best = m.dist(n.up_to::<Actor>());
            }
        }
        near
    }
    pub fn options(&self, m: &Ref<Mob>) {
        let n: Ref<Mob> = self.mate(m);
        let answers: List<Ref<choice::Answer>> = List::new();
        answers.add(choice::Answer::new(&s!("Ride"), &s!("Take the reins and head out together."), &Ref::NULL, Hud::TEAL, &{
            let m = m.clone();
            let this = me(self);
            fun!(move || { this.ride(&m); })
        }));
        if !n.is_null() {
            answers.add(choice::Answer::new(&cat!("Breed with ", n.name.get()), &s!("The foal will inherit traits from both horses."), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                let n = n.clone();
                let this = me(self);
                fun!(move || { this.pair(&m, &n); })
            }));
        }
        answers.add(choice::Answer::new(&cat!("Pat ", m.name.get()), &s!("Give your horse a little affection."), &Ref::NULL, Hud::TEAL, &{
            let m = m.clone();
            fun!(move || { m.pat(); })
        }));
        answers.add(choice::Answer::new(&s!("Leave"), &s!("Let the horses graze."), &Ref::NULL, Hud::CREAM, &Default::default()));
        let info: Str = if m.horse.peek().rest.get() > 0. { cat!("Resting after a foal. Ready again in ", m.horse.peek().rest.get().ceil() as i32,
            " seconds.") } else if n.is_null() { s!("Bring another rested, tame adult close on level ground to breed.") } else { cat!(n.name.get(),
            " is nearby. Both horses are ready to breed.") };
        self.g.menu.choice.ask(m, m.name.peek(), &info, &answers);
    }
    pub fn take_reins(&self, m: &Ref<Mob>) {
        m.horse.peek().busy.set(true);
        m.set_target(&Ref::NULL);
        m.m.set_vx(m.m.set_vz(0.));
        m.q.peek().act.set(0);
        m.q.peek().graze.set(m.q.peek().rest.put(m.q.peek().look.put(m.q.peek().turn.put(0.))));
        m.asleep_now(false);
    }
    pub fn release(&self, m: &Ref<Mob>) {
        m.horse.peek().busy.set(false);
        m.q.peek().buck.set(m.q.peek().lean.put(m.q.peek().bound.put(m.q.peek().look.put(m.q.peek().turn.put(0.)))));
        if !m.tame.peek().is_null() && m.tame.peek().stay.get() {
            m.set_hx(m.x());
            m.set_hy(m.y());
            m.set_hz(m.z());
        }
    }
    pub fn seat(&self, m: &Ref<Mob>) -> f64 {
        let pelvis: f64 = self.p.a.model.peek().rig.peek().get(self.p.a.model.peek().rig.peek().id(&s!("hips"))).y.get();
        1.32 * m.model.peek().scale.get() * m.scale() - (pelvis - 0.15) * self.p.a.model.peek().scale.get() * self.p.a.scale()
    }
    pub fn ride(&self, m: &Ref<Mob>) {
        if !self.mount.peek().is_null() || m.dead() || !self.g.mobs.contains(m) || m.horse.peek().busy.get() || m.horse.peek().young()
            || m.dist(&self.p.a) > 4.2 || self.p.a.dead() || m.slumber() > 0. || m.tame.peek().is_null() && !Tame::can(m) { return; }
        if !self.left.peek().is_null() || !self.p.a.m.ground() && self.p.a.m.vy().abs() > 0.3 || m.stun() > 0. || !self.p.a.f.peek().attack.peek().is_null()
            || self.p.a.f.peek().dodge.get() >= 0. || !m.m.ground() || m.m.water() || m.m.lava() || self.g.fly.get() || self.p.climbing.get()
            || self.p.gliding.get() || self.p.a.sitting() {
            self.g.toast(&s!("Wait until you and the horse are settled on land"));
            return;
        }
        if !self.p.a.m.free_3(m.x(), m.y() + self.seat(m), m.z()) {
            self.g.toast(&s!("Too little headroom to ride here"));
            return;
        }
        self.take_reins(m);
        self.mount.set(m.clone());
        self.last_stride.set(m.q.peek().phase.get());
        self.p.lock.set(self.p.facing.put(self.p.remains.put(Ref::NULL)).up_to::<Actor>().clone());
        self.p.look.set(Ref::NULL);
        self.p.progress.set(0.);
        self.p.eating.set(-1.);
        self.p.a.f.peek().stop_play();
        self.p.a.f.peek().guard.set(self.p.a.f.peek().aiming.put(self.p.a.f.peek().travel.swim.put(self.p.a.f.peek().travel.glide.put(self.p.a.f.peek().travel.climb.put(false)))));
        self.p.sprinting.set(self.p.crouch.put(false));
        self.p.yaw.set(Actor::wrap(PI - m.yaw()));
        self.p.pitch.set(-0.21);
        self.wins.set(0);
        self.pause.set(0.4);
        self.balance.set(Key::NULL);
        self.g.sound.at(&s!("horse"), m.x(), m.y() + 1., m.z(), 0.65, 1.);
        self.sit();
    }
    pub fn sit(&self) {
        let h: Ref<Mover> = self.mount.peek().m.clone();
        let a: Ref<Mover> = self.p.a.m.clone();
        a.set_x(h.x());
        a.set_y(h.y() + self.seat(self.mount.peek()));
        a.set_z(h.z());
        a.set_vx(h.vx());
        a.set_vy(h.vy());
        a.set_vz(h.vz());
        a.set_ground(h.ground());
        a.set_fell(0.);
        a.set_water(a.set_wall(a.set_lava(a.set_ladder(false))));
        a.set_wet(0.);
        self.p.a.set_yaw(self.mount.peek().yaw());
    }
    pub fn dismount(&self, beside: bool) {
        let h: Ref<Mob> = self.mount.get();
        self.release(&h);
        self.mount.set(Ref::NULL);
        self.p.progress.set(0.);
        self.p.prompt.set(Str::NULL);
        self.p.sprinting.set(false);
        if beside && !self.p.a.dead() && (h.m.ground() || h.m.vy().abs() < 0.1) {
            self.place(&self.p.a, &h, h.yaw() + PI / 2., h.m.w() + self.p.a.m.w() + 0.45);
            self.p.a.m.set_vx(self.p.a.m.set_vz(0.));
        }
    }
    /// Search around the parent or mount for dry, unoccupied ground.
    pub fn place(&self, a: &Ref<Actor>, h: &Ref<Mob>, start: f64, radius: f64) -> bool {
        for i in 0_i32..16 {
            let angle: f64 = start + i as f64 * PI * 0.875;
            let x: f64 = h.x() + angle.sin() * radius;
            let z: f64 = h.z() + angle.cos() * radius;
            let y: f64 = self.g.world.peek().floor(x, h.y() + 1.1, z) + 0.04;
            if (y - h.y()).abs() > 1.1 || !a.m.free_3(x, y, z) || self.g.space.peek().medium(x, y + 0.12, z) != 0 { continue; }
            if *a != self.p.a && hypot(x - self.p.a.x(), z - self.p.a.z()) < a.m.w() + self.p.a.m.w() + 0.2 { continue; }
            let mut blocked: bool = false;
            for o in self.g.mobs.look() {
                if !o.dead() && hypot(x - o.x(), z - o.z()) < a.m.w() + o.m.w() + 0.2 {
                    blocked = true;
                    break;
                }
            }
            if blocked { continue; }
            a.m.set_x(x);
            a.m.set_y(y);
            a.m.set_z(z);
            a.m.set_ground(false);
            return true;
        }
        false
    }
    pub fn buck(&self, dt: f64) {
        if self.balance.get().is_null() {
            self.p.prompt.set(cat!("Get ready to balance    ", self.wins.get(), " / 3"));
            if self.pause.put(self.pause.get() - dt) > 0. { return; }
            self.balance.set(if self.mount.peek().rnd.next_boolean() { Key::LEFT } else { Key::RIGHT });
            self.cue.set(1.8);
            self.g.sound.at(&s!("horse"), self.mount.peek().x(), self.mount.peek().y() + 1., self.mount.peek().z(), 0.45, 1.12);
        }
        self.cue.sub(dt);
        self.p.progress.set(clamp(self.cue.get() / 1.8, 0., 1.));
        self.p.prompt.set(cat!("Balance    ", if self.balance.get() == Key::LEFT { s!("[Left]  Lean left") } else { s!("[Right]  Lean right") }, "    ",
            self.wins.get() + 1, " / 3"));
        let t: f64 = (1.8 - self.cue.get()) * PI / 0.9;
        self.mount.peek().q.peek().buck.set(t.sin() * t.sin());
        self.mount.peek().q.peek().lean.set((if self.balance.get() == Key::LEFT { -1 } else { 1 }) as f64 * self.mount.peek().q.peek().buck.get());
        if self.cue.get() <= 0. || (if self.balance.get() == Key::LEFT { Key::RIGHT } else { Key::LEFT }).hit(&self.g.win) {
            self.dismount(true);
            self.g.toast(&s!("Bucked off! Ride again and tap the indicated direction"));
        } else if self.balance.get().hit(&self.g.win) {
            self.balance.set(Key::NULL);
            self.pause.set(0.45);
            self.p.progress.set(self.mount.peek().q.peek().lean.put(self.mount.peek().q.peek().buck.put(0.)));
            self.g.sound.ui(&s!("click"), 0.6, 1.1);
            if self.wins.inc() + 1 == 3 { self.g.pets.win(self.mount.peek()); }
        }
    }
    pub fn update(&self, dt: f64, active: bool) {
        let h: Ref<Mob> = self.mount.get();
        if h.dead() || self.p.a.dead() || !self.g.mobs.contains(&h) || h.dist(&self.p.a) > 4. || h.m.water() || h.m.lava() || h.stun() > 0. {
            self.dismount(false);
            return;
        }
        if active && Key::CROUCH.hit(&self.g.win) && h.m.ground() {
            self.dismount(true);
            return;
        }
        if h.tame.peek().is_null() {
            if active { self.buck(dt); }
            if self.mount.peek().is_null() { return; }
        } else {
            let id: i32 = if self.p.held().is_null() { 0 } else { self.p.held().id.get() };
            let feed: bool = self.food(&h, id) && h.hp() < h.max();
            self.p.prompt.set(cat!(if feed { s!("[Use] Feed    ") } else { s!("") }, "[Sprint] Gallop    [Jump] Jump    [Crouch] Dismount"));
            if active && feed && Key::USE.hit(&self.g.win) { Tame::act(&h, id); }
            let forward: f64 = (if active { self.axis(Key::FORWARD, Key::BACK) } else { 0 }) as f64;
            let side: f64 = (if active { self.axis(Key::RIGHT, Key::LEFT) } else { 0 }) as f64;
            let moving: bool = forward != 0. || side != 0.;
            self.p.sprinting.set(moving && Key::SPRINT.held(&self.g.win));
            let mut speed: f64 = if moving { h.horse.peek().speed.get() * (if self.p.sprinting.get() { 1. } else { 0.55 }) } else { 0. };
            if h.webbed() > 0. || h.frozen() > 0. { speed *= 0.35; }
            if moving {
                let angle: f64 = PI - self.p.yaw.get() - side.atan2(forward);
                h.turn_to(angle, dt * (if h.m.ground() { 5. } else { 1.6 }));
                h.q.peek().turn.set(clamp(Actor::wrap(angle - h.yaw()), -1., 1.));
                speed *= max(0., (angle - h.yaw()).cos());
            } else { h.q.peek().turn.set(0.); }
            h.steer(h.yaw().sin() * speed, h.yaw().cos() * speed, if h.m.ground() { 6. } else { 0.85 }, dt);
            if active && Key::JUMP.hit(&self.g.win) && h.m.ground() {
                h.m.set_vy(h.horse.peek().jump.get());
                h.m.set_ground(false);
            }
        }
        let height: f64 = h.m.h();
        h.m.set_h(max(height, self.seat(&h) + self.p.a.m.h() + 0.12));
        h.physics(dt, 22.);
        h.m.set_h(height);
        let phase: f64 = h.q.peek().phase.get();
        if h.m.ground() && h.q.peek().speed.get() > 0.8 && (phase < self.last_stride.get() || self.last_stride.get() < 0.5 && phase >= 0.5) {
            self.g.sound.at(&Harvest::step_sound(h.under(), h.m.wet() > 0.02), h.x(), h.y(), h.z(), if self.p.sprinting.get() { 0.55 } else { 0.35 },
                if phase < 0.5 { 0.78 } else { 0.91 });
        }
        self.last_stride.set(phase);
        h.q.peek().bound.set(if h.m.ground() { 0. } else { clamp(h.m.vy() / 10., -1., 1.) });
        self.sit();
    }
    pub fn axis(&self, plus: Key, minus: Key) -> i32 {
        (if plus.held(&self.g.win) { 1 } else { 0 }) - (if minus.held(&self.g.win) { 1 } else { 0 })
    }
    pub fn pose(&self) -> Arr<f64> {
        let c: Arr<f64> = Motion::rest();
        let q: Ref<quad::State> = self.mount.peek().q.get();
        let stride: f64 = min(1., q.speed.get() / 9.);
        let sway: f64 = (q.phase.get() * PI * 2.).sin() * stride;
        let back: Arr<f64> = Q::rot(&self.mount.peek().pose.peek().q[self.mount.peek().model.peek().rig.peek().id(&s!("hips"))].clone(), 0., 0.24,
            self.mount.peek().model.peek().quad.peek().len.get() * 0.5);
        let lift: f64 = self.mount.peek().pose.peek().root[1] + back[1] - 0.24;
        c.set(Motion::HY, -0.04 + clamp(lift, -0.13, 0.25) * self.mount.peek().scale());
        c.set(Motion::HPIT, 0.06 + 0.10 * stride + 0.16 * q.buck.get());
        c.set(Motion::CPIT, 0.06 + 0.08 * q.bound.get());
        c.set(Motion::NPIT, -0.13 - 0.07 * stride);
        c.set(Motion::HROL, 0.025 * sway + 0.18 * q.lean.get());
        let spread: f64 = clamp(0.36 * self.mount.peek().scale() / (self.p.a.scale() * self.p.a.model.peek().scale.get()), 0.32, 0.48);
        c.set(Motion::FLX, spread);
        c.set(Motion::FRX, -spread);
        c.set(Motion::FLY, c.put(Motion::FRY, 0.24 + c[Motion::HY]));
        c.set(Motion::FLZ, c.put(Motion::FRZ, 0.12));
        c.set(Motion::FLW, 0.63);
        c.set(Motion::FRW, -0.63);
        c.set(Motion::FLP, c.put(Motion::FRP, 0.1));
        c.set(Motion::LX, 0.17);
        c.set(Motion::RX, -0.17);
        c.set(Motion::LY, c.put(Motion::RY, 1.16 + c[Motion::HY]));
        c.set(Motion::LZ, c.put(Motion::RZ, 0.39 + stride * 0.04));
        c
    }
    pub fn pair(&self, a: &Ref<Mob>, b: &Ref<Mob>) {
        if !self.mount.peek().is_null() || a.dist(&self.p.a) > 4.2 || !self.g.mobs.contains(a) || self.mate(a) != *b { return; }
        self.p.lock.set(Ref::NULL);
        self.left.set(a.clone());
        self.right.set(b.clone());
        self.take_reins(a);
        self.take_reins(b);
        self.pair_time.set(self.together.put(0.));
        self.heading.set((b.z() - a.z()).atan2(a.x() - b.x()));
        if Actor::wrap(a.yaw() - self.heading.get()).abs() > PI / 2. {
            self.heading.set(Actor::wrap(self.heading.get() + PI));
            self.left.set(b.clone());
            self.right.set(a.clone());
        }
    }
    pub fn approach(&self, m: &Ref<Mob>, x: f64, z: f64, side: f64, dt: f64) {
        m.turn_to(self.heading.get(), dt * 4.5);
        let offset: f64 = side * (0.35 - 0.05 * (self.together.get() * 7.).sin()) * m.scale();
        let dx: f64 = x + self.heading.get().cos() * offset - m.x();
        let dz: f64 = z - self.heading.get().sin() * offset - m.z();
        let k: f64 = min(4., 1.5 / max(0.01, hypot(dx, dz)));
        m.steer(dx * k, dz * k, 12., dt);
        m.physics(dt, 22.);
        m.q.peek().lean.set(side * (self.together.get() * 7.).sin() * 0.58);
        m.q.peek().look.set(-side * 0.44 * min(1., self.together.get() * 2.));
    }
    pub fn interrupted(&self, m: &Ref<Mob>) -> bool {
        m.dead() || !self.g.mobs.contains(m) || m.m.water() || m.m.lava() || m.stun() > 0. || m.hurt_by() < self.pair_time.get() || m.dist(&self.p.a) > 10.
    }
    pub fn companions(&self, dt: f64) {
        if self.p.a.dead() && self.mounted() { self.dismount(false); }
        if self.left.peek().is_null() { return; }
        if self.p.a.dead() || self.interrupted(self.left.peek()) || self.interrupted(self.right.peek()) || self.pair_time.get() > 6. {
            self.end_pair();
            self.g.toast(&s!("The horses need a quiet, open spot"));
            return;
        }
        self.pair_time.add(dt);
        let x: f64 = (self.left.peek().x() + self.right.peek().x()) * 0.5;
        let z: f64 = (self.left.peek().z() + self.right.peek().z()) * 0.5;
        self.approach(&self.left.get(), x, z, 1., dt);
        self.approach(&self.right.get(), x, z, -1., dt);
        // Rendering subframes can leave the mover a fraction above its contact plane.
        if self.left.peek().dist(self.right.peek().up_to::<Actor>()) > 1.04 || self.left.peek().m.vy().abs() > 0.1 || self.right.peek().m.vy().abs() > 0.1
            || Actor::wrap(self.left.peek().yaw() - self.heading.get()).abs() > 0.1 || Actor::wrap(self.right.peek().yaw() - self.heading.get()).abs() > 0.1 {
            self.together.set(0.);
            return;
        }
        if self.together.get() == 0. {
            Tame::hearts(self.left.peek());
            Tame::hearts(self.right.peek());
        }
        self.together.add(dt);
        if self.together.get() < 1.85 || !self.left.peek().m.ground() || !self.right.peek().m.ground() { return; }
        let foal: Ref<Mob> = Horse::foal(self.left.peek(), self.right.peek());
        if self.place(foal.up_to::<Actor>(), self.left.peek(), self.heading.get() + PI * 0.5, 1.12) {
            foal.set_hx(foal.x());
            foal.set_hy(foal.y());
            foal.set_hz(foal.z());
            foal.set_yaw(self.heading.get());
            Horse::begin_rest(self.left.peek(), self.right.peek());
            self.g.mobs.add(foal.clone());
            self.g.pets.win(&foal);
            self.g.goal(&s!("foal"));
            self.g.fx.burst(Fx::STAR, 32, foal.x(), foal.y() + 0.38, foal.z(), 0.32, 1.7, 0.14, 0.85, 0xffffdb99_u32 as i32, 4., -0.4);
            self.g.sound.at(&s!("spell_soft"), foal.x(), foal.y(), foal.z(), 0.8, 1.3);
        } else { self.g.toast(&s!("The foal needs more room. Try an open field")); }
        self.end_pair();
    }
    pub fn end_pair(&self) {
        self.release(self.left.peek());
        self.release(self.right.peek());
        self.left.set(self.right.put(Ref::NULL));
    }
}

