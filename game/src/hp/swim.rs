#[allow(unused_imports)]
use crate::prelude::*;

/// life.rs does the same: change both. Everybody but the hero in the water. Those who can swim cross it, come up for air and look for the nearest shore. The
/// others keep away from deep water, and when they are pushed in they go under within a few seconds.
#[derive(Default)]
#[repr(C)]
pub struct Swim {
    pub o: Fin<Ref<Mob>>,
    pub rec: Fin<i64>,
}
impl rt::Obj for Swim {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 398, name: "hp.Swim", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.o, to); }
}
#[allow(dead_code)]
impl Swim {
    pub fn new(o: &Ref<Mob>) -> Ref<Swim> {
        let it = Ref::<Swim>::alloc(); it.construct(o); it
    }
    pub fn construct(&self, o: &Ref<Mob>) {
        Fin::init(&self.o, o.clone());
        Fin::init(&self.rec, o.rec.get());
        self.set_shore_x(f64::NAN);
    }
    /// Is in water too deep to stand in.
    pub fn in_(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 109) }
    pub fn set_in_(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 109, v) }
    pub fn under(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 110) }
    pub fn set_under(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 110, v) }
    pub fn bite(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 111) }
    pub fn set_bite(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 111, v) }
    pub fn look(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 112) }
    pub fn set_look(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 112, v) }
    pub fn shore_x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 113) }
    pub fn set_shore_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 113, v) }
    pub fn shore_z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 114) }
    pub fn set_shore_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 114, v) }
    pub fn splash(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 115) }
    pub fn set_splash(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 115, v) }
    /// Wool soaks, bones and stone sink, and eight legs are good for walls only.
    pub fn swims(k: actor::Kind) -> bool {
        match k {
            actor::Kind::SHEEP | actor::Kind::HEN | actor::Kind::RABBIT | actor::Kind::CAMEL | actor::Kind::BONELING | actor::Kind::GOLEM | actor::Kind::TROLL | actor::Kind::GARGOYLE | actor::Kind::WEAVER | actor::Kind::SKITTER | actor::Kind::QUEEN | actor::Kind::HOUND | actor::Kind::BARROW | actor::Kind::COLOSSUS | actor::Kind::TOLLKEEPER | actor::Kind::SEXTON | actor::Kind::WAX | actor::Kind::WIDOW | actor::Kind::BASILISK | actor::Kind::MANTICORE | actor::Kind::DRAKE | actor::Kind::MOON | actor::Kind::PAL => { false }
            _ => { true }
        }
    }
    /// One grown villager in six never learned it. Companions of the hero always can.
    pub fn able(&self) -> bool {
        Tame::own(self.o.up_to::<Actor>()) || self.o.lizard() >= 0 || !self.o.kin.peek().is_null() && Kin::wet(self.o.kin.peek())
            || (if self.o.kind.get() == actor::Kind::FOLK && !self.o.life.peek().is_null() { self.o.life.peek().job.get() == Job::CHILD
            || (floor_mod_l(self.o.npc_key(), 6 as i64) as i32) != 0 } else { Swim::swims(self.o.kind.get()) })
    }
    /// How deep the water is at a place, counted from its surface; 0 on dry land.
    pub fn depth(&self, x: f64, z: f64) -> f64 {
        let mut top: i32 = -1;
        let y0: i32 = (self.o.m.y() + 1.3).floor() as i32;
        for y in (y0 - 9 + 1..=y0).rev() {
            if self.o.g.space.peek().medium(x, y as f64 + 0.2, z) == 1 {
                if top < 0 { top = y; }
            } else if self.o.g.world.peek().solid_at(x, y as f64 + 0.5, z) { return (if top < 0 { 0 } else { top - y }) as f64; } else if top >= 0 { return (top - y) as f64; }
        }
        (if top < 0 { 0 } else { 9 }) as f64
    }
    pub fn deep(&self, x: f64, z: f64) -> bool { self.depth(x, z) > self.o.m.h() * 0.62 + 0.15 }
    /// Must this one not go there?
    pub fn feared(&self, x: f64, z: f64) -> bool { !self.able() && self.deep(x, z) }
    /// Dry land on the other side of the water in that direction, or null: x, z.
    pub fn across(&self, dx: f64, dz: f64, far: f64) -> Arr<f64> {
        let mut wet: bool = false;
        {
            let mut r: f64 = 2.;
            while r < far {
                let x: f64 = self.o.m.x() + dx * r;
                let z: f64 = self.o.m.z() + dz * r;
                if !self.o.g.world.peek().ready(x, z) { return Arr::NULL; }
                if self.deep(x, z) { wet = true; } else if wet && self.depth(x, z) < 0.5 && (self.o.g.world.peek().floor(x, self.o.m.y() + 3.,
                    z) - self.o.m.y()).abs() < 3. { return arr![x + dx * 1.5, z + dz * 1.5]; }
                r += 1.5;
            }
        }
        Arr::NULL
    }
    pub fn shore(&self) {
        self.set_shore_x(f64::NAN);
        let mut best: f64 = 1e9;
        for i in 0..16 {
            let a: f64 = i as f64 * 0.3927;
            let sx: f64 = hpcore::exact::sin(a);
            let sz: f64 = hpcore::exact::cos(a);
            {
                let mut r: f64 = 1.;
                while r < min(best, 34.) {
                    let x: f64 = self.o.m.x() + sx * r;
                    let z: f64 = self.o.m.z() + sz * r;
                    if !self.deep(x, z) && self.o.g.world.peek().floor(x, self.o.m.y() + 2.6, z) < self.o.m.y() + 2.4 {
                        best = r;
                        self.set_shore_x(x + sx * 0.8);
                        self.set_shore_z(z + sz * 0.8);
                        break;
                    }
                    r += if r < 6. { 0.75 } else { 2. };
                }
            }
        }
    }
    /// One moment in deep water. wx and wz are where they want to go. Returns false on land and in the shallows, where everybody walks.
    pub fn step(&self, dt: f64, mut wx: f64, mut wz: f64, face: f64) -> bool {
        let m: Ref<Mover> = self.o.m.clone();
        let was: bool = self.in_();
        self.set_in_(if self.in_() {
            !(m.ground() && m.wet() < 0.6) && (m.wet() > 0.2 || self.deep(m.x(), m.z()) && self.o.g.world.peek().floor(m.x(), m.y() + 0.5, m.z()) < m.y() - 0.8)
        } else { m.wet() > 0.55 });
        if !self.o.f.peek().is_null() && self.in_() != was {
            self.o.f.peek().travel.swim.set(self.in_());
            self.o.f.peek().flow.change();
        }
        if !self.in_() {
            self.set_under(max(0., self.under() - dt));
            return false;
        }
        if !was && self.o.age() < 0.6 && !self.able() {
            self.o.set_left(true);
            return true;
        }
        // came into the world under water
        if !was {
            self.splashes();
            self.set_look(0.);
        }
        if !self.able() {
            self.drown(dt);
            return true;
        }
        let mut sp: f64 = hypot(wx, wz);
        let run: f64 = self.o.kind.get().run.get() * 0.45;
        self.set_look(self.look() - dt);
        let own: bool = !self.o.target().is_null() || self.o.flee() > 0. || Tame::own(self.o.up_to::<Actor>()) || self.o.crossing();
        if !own && self.o.kind.get() != actor::Kind::GATOR || sp < 0.1 && self.o.kind.get() != actor::Kind::GATOR && !Tame::own(self.o.up_to::<Actor>()) {
            if self.look() <= 0. {
                self.set_look(1.5);
                self.shore();
            }
            if self.shore_x() == self.shore_x() {
                let dx: f64 = self.shore_x() - m.x();
                let dz: f64 = self.shore_z() - m.z();
                let l: f64 = max(0.01, hypot(dx, dz));
                wx = dx / l * run;
                wz = dz / l * run;
                sp = run;
            }
        }
        let v: f64 = if self.o.kind.get() == actor::Kind::GATOR { self.o.kind.get().run.get() * 0.8 } else { max(1.5, min(3.4, run)) };
        if sp > v {
            wx *= v / sp;
            wz *= v / sp;
            sp = v;
        }
        if self.o.stun() > 0. {
            wx = { wz = 0.; wz };
        }
        self.o.steer(wx, wz, 3.5, dt);
        if sp > 0.15 || !face.is_nan() { self.o.turn_to(if sp > 0.15 { wx.atan2(wz) } else { face }, dt * 4.); }
        let up: f64 = if m.wet() > 0.95 { 1.3 } else if m.wet() > 0.6 { 0.35 } else { -0.5 };
        let out: bool = m.wet() < 0.2;
        if !out { m.set_vy(m.vy() + (up - m.vy()) * min(1., dt * 5.)); }
        if sp > 0.3 && m.wall() && !out && m.wet() < 0.95 { m.set_vy(6.4); }
        // up over the edge
        m.set_fell(0.);
        self.o.physics(dt, (if out { 22 } else { 0 }) as f64);
        m.set_fell(0.);
        self.set_splash(self.splash() - dt);
        if self.splash() < 0. && sp > 0.5 {
            self.set_splash(0.8 + self.o.rnd.next_double() * 0.5);
            if self.o.dist(&self.o.g.player.peek().a) < 24. { self.ripples(); }
        }
        true
    }
    /// Thrashes, sinks and is gone after about five seconds. Whoever pushed them in has beaten them.
    pub fn drown(&self, dt: f64) {
        let m: Ref<Mover> = self.o.m.clone();
        self.set_under(self.under() + dt);
        self.set_look(self.look() - dt);
        if self.look() <= 0. {
            self.set_look(1.);
            self.shore();
        }
        let a: f64 = if self.shore_x() == self.shore_x() { (self.shore_x() - m.x()).atan2(self.shore_z() - m.z()) } else { self.o.yaw() };
        self.o.steer(hpcore::exact::sin(a) * 0.8, hpcore::exact::cos(a) * 0.8, 2., dt);
        self.o.turn_to(a + hpcore::exact::sin(self.o.age() * 9.) * 0.5, dt * 6.);
        let up: f64 = if self.under() < 1.6 && m.wet() > 0.6 { 0.5 } else { -0.9 };
        m.set_vy(m.vy() + (up + hpcore::exact::sin(self.o.age() * 11.) * 0.5 - m.vy()) * min(1., dt * 5.));
        m.set_fell(0.);
        self.o.physics(dt, 0.);
        m.set_fell(0.);
        if self.o.dead() { return; }
        if self.o.rnd.next_double() < dt * 14. { self.bubbles(self.o.rnd.next_gaussian(), self.o.rnd.next_gaussian()); }
        self.set_bite(self.bite() - dt);
        if self.under() > 0.8 && self.bite() <= 0. {
            self.set_bite(0.5);
            self.chokes();
        }
    }
    // what is to be seen and heard, and what drowning does
    pub fn splashes(&self) {
        let m: Ref<Mover> = self.o.m.clone();
        self.o.g.sound.at(&s!("splash"), m.x(), m.y() + m.h() * 0.6, m.z(), min(0.8, 0.25 + m.w()), 1.);
        self.o.g.ring(m.x(), m.y() + m.h() * 0.5, m.z(), min(1.4, 0.7 + m.w()));
        self.o.g.fx.upright(&s!("Splash"), m.x(), m.y() + m.h() * 0.75, m.z(), 0.5 + m.w(), 0.7, 0xe0e4f4fa_u32 as i32, 0.6);
        self.o.g.fx.burst(Fx::SPARK, 18, m.x(), m.y() + m.h() * 0.7, m.z(), m.w(), 2.6, 0.11, 0.6, 0xffcfeef8_u32 as i32, 0.7, 9.);
    }
    pub fn ripples(&self) {
        let m: Ref<Mover> = self.o.m.clone();
        self.o.g.sound.at(&s!("splash"), m.x(), m.y() + m.h() * 0.6, m.z(), 0.14, 1.4);
        self.o.g.fx.burst(Fx::SPARK, 5, m.x() + hpcore::exact::sin(self.o.yaw()) * m.w(), m.y() + m.h() * 0.75, m.z()
            + hpcore::exact::cos(self.o.yaw()) * m.w(), m.w() * 0.6, 1.1, 0.07, 0.45, 0xffcfeef8_u32 as i32, 0.7, 9.);
    }
    pub fn bubbles(&self, a: f64, b: f64) {
        let m: Ref<Mover> = self.o.m.clone();
        self.o.g.fx.add(Fx::SPARK, m.x() + a * m.w() * 0.7, m.y() + m.h() * 0.9, m.z() + b * m.w() * 0.7, 0., if self.under() < 1.6 { 2.2 } else { 0.8 }, 0.,
            0.08, 0.6, 0xffcfeef8_u32 as i32, 0.7, if self.under() < 1.6 { 9. } else { -0.6 }, 0.);
    }
    pub fn chokes(&self) {
        let m: Ref<Mover> = self.o.m.clone();
        self.o.g.sound.at(&s!("splash"), m.x(), m.y() + m.h(), m.z(), 0.3, 1.2);
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.damage.set(self.o.max() * 0.13);
        b.push.set(0.);
        b.dy.set(1.);
        b.echo.set(true);
        b.magic.set(true);
        if self.o.last() == self.o.g.player.peek().a { b.by.set(self.o.last()); }
        self.o.take(&b);
    }
}

