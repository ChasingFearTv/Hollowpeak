#[allow(unused_imports)]
use crate::prelude::*;

/// The hero's own arms and whatever they hold, as seen in first person. They are drawn a third as large and a third as far away, which looks the
/// same but never reaches into a wall. hand() and muzzle() tell where they seem to be, so that magic and shots start there.
#[derive(Default)]
#[repr(C)]
pub struct Hands {
    /// How much smaller and nearer everything is: a third at most, less close to a wall.
    pub S: Var<f64>,
    pub room: Var<f64>,
    pub g: Fin<Ref<Game>>,
    pub p: Fin<Ref<Player>>,
    pub pose: Var<Ref<Pose>>,
    pub fingers: Fin<Ref<Fingers>>,
    pub f: Fin<Ref<FirstPerson>>,
    pub last_yaw: Var<f64>,
    pub last_pitch: Var<f64>,
    pub age: Var<f64>,
    pub last_tool: Var<Ref<items::Tool>>,
    pub last_id: Var<i32>,
    pub at: Var<Arr<f64>>,
    pub q: Var<Arr<f64>>,
    pub ready: Var<bool>,
    pub chain: Fin<Ref<Flail>>,
    pub chain_age: Var<f64>,
    pub trail: Fin<List<Arr<f64>>>,
    pub trail_age: Var<f64>,
    pub ads: Var<f64>,
}
impl rt::Obj for Hands {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 256, name: "hp.Hands", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.pose, to);
        rt::cycles::see(&self.fingers, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.last_tool, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.chain, to);
        rt::cycles::see(&self.trail, to);
    }
}
#[allow(dead_code)]
impl Hands {
    pub fn new(p: &Ref<Player>) -> Ref<Hands> {
        let it = Ref::<Hands>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Player>) {
        self.S.set(0.30);
        self.room.set(9.);
        Fin::init(&self.fingers, Fingers::new());
        Fin::init(&self.f, FirstPerson::new());
        self.last_id.set(-1);
        self.at.set(Arr::<f64>::new(3));
        self.q.set(Q::id());
        Fin::init(&self.chain, Flail::new());
        Fin::init(&self.trail, List::new());
        Fin::init(&self.p, p.clone());
        Fin::init(&self.g, p.g.clone());
    }
    /// The farthest any of it can be from the eyes.
    pub fn far(&self) -> f32 { (self.S.get() * 2.2) as f32 }
    pub fn a(&self) -> Ref<Actor> { self.p.a.clone() }
    /// Call after the camera has moved.
    pub fn update(&self, dt: f64) {
        let a: Ref<Actor> = self.a();
        let r: Ref<Rig> = a.model.peek().rig.get();
        if self.pose.peek().is_null() || self.pose.peek().rig != r { self.pose.set(Pose::new(&r)); }
        self.pose.peek().like(a.pose.peek());
        let new: bool = Avatar::begin(&a, &self.pose.get());
        let c: Ref<Camera> = self.g.cam.clone();
        self.age.add(dt);
        let h: Ref<items::Stack> = self.p.held();
        let id: i32 = if h.is_null() { 0 } else { h.id.get() };
        if a.tool.get() != self.last_tool.get() { self.ads.set(0.); }
        if a.tool.get() != self.last_tool.get() || !h.is_null() && h.tool.peek().is_null() && id != self.last_id.get() || h.is_null()
            && self.last_id.get() != 0 { self.f.draw(); }
        self.last_tool.set(a.tool.get());
        self.last_id.set(id);
        let k: first_person::Hold = if self.g.build.on.get() || self.boat() { first_person::Hold::EMPTY } else if !a.tool.peek().is_null() { first_person::Hold::WEAPON } else if h.is_null() || !h.tool.peek().is_null() { first_person::Hold::EMPTY } else if Blocks::block(id) && Hands::solid(id) { first_person::Hold::BLOCK } else { first_person::Hold::ITEM };
        let staff: bool = !a.tool.peek().is_null() && a.tool.peek().type_.get() == items::Type::STAFF;
        // where the eyes are beside the shoulders: a little higher and farther back with a weapon in hand
        let blade: bool = !a.tool.peek().is_null() && !a.tool.peek().type_.get().gun();
        let e: [f64; 3] = [if staff { 0.12 } else { 0. }, if staff { 0.155 } else if blade { 0.08 } else { 0. }, -FirstPerson::BACK - (if staff { 0.24 } else if blade { 0.13 } else { 0. })];
        let arm: f64 = Hands::arm(&r);
        self.f.eye.set(0, e[0] / arm);
        self.f.eye.set(1, FirstPerson::EYE + e[1] / arm);
        self.f.eye.set(2, e[2] / arm);
        self.f.wide.set(r.get(r.id(&s!("armL"))).x.get().abs() / arm);
        for i in 0..2 { self.f.long.set(i, self.sweet(i) / arm); }
        let mut ch: Arr<f64> = self.f.update(dt, a.f.peek(), k, Actor::wrap(self.last_yaw.get() - c.yaw.get()), c.pitch.get() - self.last_pitch.get(),
            self.p.sprinting.get());
        self.last_yaw.set(c.yaw.get());
        self.last_pitch.set(c.pitch.get());
        if id == Items::BOW && !self.g.build.on.get() && !self.p.climbing.get() {
            ch = ch.copy();
            let pull: f64 = self.p.draw_time.get();
            ch.set(Motion::RX, -0.26 + 0.125 * pull);
            ch.set(Motion::RY, 1.29 + 0.085 * pull);
            ch.set(Motion::RZ, 0.48 + 0.115 * pull);
            ch.set(Motion::BX, 0.02);
            ch.set(Motion::BY, 0.98);
            ch.set(Motion::BZ, 0.10);
            ch.set(Motion::LX, 0.30 - 0.33 * pull);
            ch.set(Motion::LY, 1.04 + 0.29 * pull);
            ch.set(Motion::LZ, 0.22 - 0.22 * pull);
            ch.set(Motion::ER, 0.15);
            ch.set(Motion::EL, 0.2);
            ch.set(Motion::LON, 0.);
        }
        a.thick(&self.pose.get());
        if !a.tool.peek().is_null() {
            {
                let to = self.pose.peek().thick.clone(); let was = to[0]; to.set(0, was * Hands::hand_scale(a.tool.peek()));
            };
            {
                let to = self.pose.peek().thick.clone(); let was = to[1]; to.set(1,
                    was * Hands::hand_scale(&(if a.second.peek().is_null() { a.tool.get() } else { a.second.get() })));
            };
        } else if id == Items::BOW { self.pose.peek().thick.mul(0, 0.80); }
        Motion::solve(self.pose.peek(), &ch, a.support() * Hands::hand_scale(a.tool.peek()), &Arr::NULL, self.f.edge.peek());
        self.room(dt);
        // from here to the end of this the old hands count
        if new { self.pose.peek().body.peek().live.set(false); }
        self.q.set(Q::mul(&Q::mul(&Q::axis(0., 1., 0., PI - c.yaw.get() + self.f.yaw.get()), &Q::axis(1., 0., 0., -c.pitch.get() - self.f.pitch.get())),
            &Q::axis(0., 0., 1., self.f.roll.get())));
        let e: Arr<f64> = Q::rot(self.q.peek(), e[0], Hands::eye(&r) + e[1], e[2]);
        let s: f64 = self.size();
        for i in 0..3 { self.at.peek().set(i, -e[i] * s); }
        for i in 0..2 {
            self.fingers.held.set(i, if k == first_person::Hold::EMPTY && !self.p.boat.peek().is_null() { Fingers::st().GRIP.clone() } else if a.f.peek().travel.climb.get() || a.f.peek().travel.swim.get() || a.f.peek().travel.glide.get() { Arr::NULL } else { a.f.peek().hand(i, k == first_person::Hold::WEAPON, ch[Motion::LON]) });
            if !self.fingers.held[i].is_null() && !a.tool.peek().is_null() { self.fingers.held.set(i, Fingers::around(&self.fingers.held[i],
                self.pose.peek().thick[i])); }
        }
        if self.fingers.held[0].is_null() && (k == first_person::Hold::ITEM || k == first_person::Hold::BLOCK) && !a.f.peek().playing(&s!("place")) {
            self.fingers.held.set(0, if id == Items::BOW { Fingers::around(&Fingers::st().GRIP,
                self.pose.peek().thick[0]) } else if k == first_person::Hold::ITEM { Fingers::st().PINCH.clone() } else { Fingers::st().HOLD.clone() });
        }
        self.fingers.update(self.pose.peek(), &ch, dt, s);
        self.pose.peek().solve(self.at.peek()[0], self.at.peek()[1], self.at.peek()[2], self.q.peek(), s);
        self.ready.set(true);
        if !a.tool.peek().is_null() && a.tool.peek().type_.get().gun() {
            let l: Ref<gear::Look> = self.g.gear.tool(&a.tool.get());
            self.ads.set(clamp(self.ads.get() + (if a.f.peek().aiming.get() && a.f.peek().dodge.get() < 0. { 1 } else { -1 }) as f64 * dt * 7., 0., 1.));
            if self.ads.get() > 0. {
                let blend: f64 = self.ads.get() * self.ads.get() * (3. - 2. * self.ads.get());
                let axis: Arr<f64> = self.view();
                let corrected: Arr<f64> = Q::mul(&Q::mul(&axis, &Q::inv(&self.pose.peek().held(0))), self.q.peek());
                let rot: Arr<f64> = Q::lerp(self.q.peek(), &corrected, blend);
                self.pose.peek().solve(self.at.peek()[0], self.at.peek()[1], self.at.peek()[2], &rot, s);
                let hand: Arr<f64> = self.grip(0);
                let goal: Arr<f64> = Q::rot(&axis, 0., -(l.cy.get() as f64 + l.dy.get() * 0.5 + 0.012) * a.size() * self.S.get(), max(0.46,
                    0.20 - l.cz.get() as f64 + l.dz.get() * 0.5) * self.S.get());
                self.pose.peek().solve(self.at.peek()[0] + (goal[0] - hand[0]) * blend, self.at.peek()[1] + (goal[1] - hand[1]) * blend, self.at.peek()[2]
                    + (goal[2] - hand[2]) * blend, &rot, s);
            }
            if new { Avatar::eyes(&me(self), &a, &self.pose.get(), dt); }
            let m: Arr<f64> = self.grip(0);
            let o: Arr<f64> = Q::rot(&self.pose.peek().held(0), 0., l.muzzle_y.get(), l.muzzle_z.get());
            a.muzzle.set(0, c.x.get() + m[0] / self.S.get() + o[0]);
            a.muzzle.set(1, c.y.get() + m[1] / self.S.get() + o[1]);
            a.muzzle.set(2, c.z.get() + m[2] / self.S.get() + o[2]);
        } else if new { Avatar::eyes(&me(self), &a, &self.pose.get(), dt); }
    }
    /// Finds out how much room there is towards the hands and the tip of what they hold.
    pub fn room(&self, dt: f64) {
        let mut want: f64 = 0.30;
        if self.ready.get() {
            let a: Ref<Actor> = self.a();
            let c: Ref<Camera> = self.g.cam.clone();
            let w: Ref<Weapon> = a.f.peek().weapon.get();
            let len: f64 = if a.tool.peek().is_null() { 0.25 } else if a.tool.peek().type_.get().gun() { 0.7 } else { w.kind.get().to.get() * w.reach.get() };
            for i in 0..2 {
                let o: Arr<f64> = self.grip(i);
                let d: Arr<f64> = Q::rot(&self.turn(i), 0., 0., 1.);
                for k in i..2 {
                    let u: f64 = if k == 0 { len } else { 0.1 };
                    let x: f64 = o[0] / self.S.get() + d[0] * u;
                    let y: f64 = o[1] / self.S.get() + d[1] * u;
                    let z: f64 = o[2] / self.S.get() + d[2] * u;
                    let l: f64 = (x * x + y * y + z * z).sqrt();
                    if l < 0.1 { continue; }
                    let r: Ref<space::Ray> = self.g.space.peek().ray(c.x.get(), c.y.get(), c.z.get(), x / l, y / l, z / l, l + 0.1, false);
                    if !r.is_null() { want = min(want, max(0.075, (r.t.get() - 0.02) / l)); }
                }
            }
            let r: Ref<space::Ray> = self.g.space.peek().ray(c.x.get(), c.y.get(), c.z.get(), c.fx(), c.fy(), c.fz(), 2., false);
            if !r.is_null() { want = min(want, max(0.075, r.t.get() * 0.5)); }
        }
        self.S.set(if want < self.S.get() { want } else { self.S.get() + (want - self.S.get()) * min(1., dt * 8.) });
    }
    /// What lies on the open hand is not stiff: blocks turn slowly all the way round, other things (many are flat) sway from side to side, and both rise and
    /// sink a little. Turn and height.
    pub fn idle(age: f64, block: bool) -> (f64, f64) {
        (if block { 0.62 + age * 0.55 } else { 0.38 * (age * 0.9).sin() }, 0.006 + 0.004 * (age * 1.7).sin())
    }
    pub fn hand_scale(t: &Ref<items::Tool>) -> f64 {
        if t.is_null() || t.type_.get().gun() || t.type_.get() == items::Type::FLAIL { return 1.; }
        if t.type_.get() == items::Type::STAFF { 0.64 } else { 0.85 }
    }
    pub fn boat(&self) -> bool { !self.p.boat.peek().is_null() }
    pub fn solid(id: i32) -> bool {
        let k: i8 = Blocks::st().KIND[id];
        k as i32 != Blocks::K_PLANT as i32
    }
    pub fn eye(r: &Ref<Rig>) -> f64 {
        r.get(r.id(&s!("armL"))).y.get() + (FirstPerson::EYE - 1.385) * Hands::arm(r)
    }
    /// How long the arms are, 1 for those the motions were made for.
    pub fn arm(r: &Ref<Rig>) -> f64 { (Hands::len(r, &s!("armL"), &s!("foreL")) + Hands::len(r, &s!("foreL"), &s!("handL"))) / 0.525 }
    /// How far from a fist, 0 right and 1 left, the weapon in it meets what it strikes.
    pub fn sweet(&self, side: i32) -> f64 {
        let f: Ref<Fighter> = self.a().f.get();
        let w: Ref<Weapon> = if side == 1 && !f.off.peek().is_null() { f.off.get() } else { f.weapon.get() };
        if self.a().tool.peek().is_null() || w.kind.get() == weapon::Kind::FISTS { 0. } else { w.kind.get().to.get() * w.reach.get() * 0.8 }
    }
    /// For the checks: where the right or left weapon or fist strikes, seen from the eyes: to the left, up and ahead.
    pub fn strikes_at(&self, side: i32) -> Arr<f64> {
        let g: Arr<f64> = self.grip(side);
        let l: f64 = self.sweet(side) * self.size();
        let d: Arr<f64> = Q::rot(&self.turn(side), 0., 0., l);
        Q::rot(&Q::inv(&self.view()), g[0] + d[0], g[1] + d[1], g[2] + d[2])
    }
    pub fn len(r: &Ref<Rig>, a: &Str, b: &Str) -> f64 {
        let p: Ref<rig::Bone> = r.get(r.id(a));
        let q: Ref<rig::Bone> = r.get(r.id(b));
        ((p.x.get() - q.x.get()) * (p.x.get() - q.x.get()) + (p.y.get() - q.y.get()) * (p.y.get() - q.y.get())
            + (p.z.get() - q.z.get()) * (p.z.get() - q.z.get())).sqrt()
    }
    pub fn size(&self) -> f64 { self.a().model.peek().scale.get() * self.a().scale() * self.S.get() }
    /// Middle of the fist, relative to the camera and as small as it is drawn.
    pub fn grip(&self, side: i32) -> Arr<f64> { self.pose.peek().grip(side, self.size()) }
    /// Where the hand seems to be in the world.
    pub fn hand(&self, side: i32) -> Arr<f64> {
        if !self.ready.get() { return self.a().grip(side, self.a().model.peek().scale.get() * self.a().scale()); }
        let o: Arr<f64> = self.grip(side);
        arr![self.g.cam.x.get() + o[0] / self.S.get(), self.g.cam.y.get() + o[1] / self.S.get(), self.g.cam.z.get() + o[2] / self.S.get()]
    }
    pub fn turn(&self, side: i32) -> Arr<f64> { self.pose.peek().held(side) }
    pub fn draw(&self) {
        if !self.ready.get() { return; }
        let a: Ref<Actor> = self.a();
        let B: Ref<Bodies> = self.g.R.bodies.clone();
        let gone: f32 = (1. - a.vis()) as f32;
        let hurt: f32 = (if a.hurt() > 0.35 { 1. } else { a.hurt() * 1.5 }) as f32;
        let arms: i32 = 1_i32 << 2 | 1_i32 << 3 | 1_i32 << 4 | 1_i32 << 5;
        if !self.pose.peek().body.peek().is_null() { Avatar::show(&self.pose.get(), 0., 0., 0., self.size(), a.person.peek().female.get(), -1); }
        Figure::draw(&B, &self.g.cast, &a.model.get(), a.fit(), &a.person.get(), &a.worn, &a.wear.get(), &self.pose.peek().matrices(0., 0., 0., self.size()),
            arms, 0, &a.looks, a.tint_a.get(), a.tint_b.get(), hurt, gone, a.ghost.get(), -1., true);
        let t: Ref<items::Tool> = a.tool.get();
        let h: Ref<items::Stack> = self.p.held();
        let sh: Ref<Wear> = a.worn[wear::Slot::SHIELD.ordinal()].clone();
        if !sh.is_null() && a.f.peek().weapon.peek().kind.get().one_hand() && (h.is_null() || !h.tool.peek().is_null()) && !self.g.build.on.get()
            && !self.p.gliding.get() && !self.p.climbing.get() && !a.f.peek().travel.swim.get() && self.p.boat.peek().is_null() {
            let o: Arr<Arr<f64>> = Actor::shield_8(&self.pose.peek().rig, self.pose.peek(), true, true, self.size(), a.size() * self.S.get(), 0.55
                + 0.45 * a.f.peek().guarding(), false);
            self.g.gear.hold_9(&self.g.gear.shield(&sh), o[0][0], o[0][1], o[0][2], &o[1].clone(), a.size() * self.S.get() * 0.86, hurt, gone, 0.);
        }
        if self.g.build.on.get() || self.p.gliding.get() || a.f.peek().travel.swim.get() && t.is_null() || self.p.climbing.get() { return; }
        if !t.is_null() {
            let l: Ref<gear::Look> = self.g.gear.tool(&t);
            if t.type_.get() == items::Type::FLAIL {
                let o: Arr<f64> = self.grip(0);
                let e: Arr<f64> = Q::rot(&self.turn(0), 0., 0., l.ring_z.get() * a.size() * self.S.get());
                for i in 0..3 { o.add(i, e[i]); }
                self.chain.step(&o, a.size() * self.S.get(), max(0., min(0.05, self.age.get() - self.chain_age.get())), &Actor::st().FALL);
                self.chain_age.set(self.age.get());
                self.chain.draw(&self.g.gear, &self.g.gear.ball(&t), &self.g.gear.link(), &Arr::<f64>::new(3), a.size() * self.S.get(), hurt, gone, 0.);
            }
            {
                let mut i: i32 = 0;
                while i < (if l.pair.get() || !a.second.peek().is_null() { 2 } else { 1 }) {
                    let o: Arr<f64> = self.grip(i);
                    self.g.gear.hold_9(&(if i == 1 && !a.second.peek().is_null() { self.g.gear.tool(&a.second.get()) } else { l.clone() }), o[0], o[1], o[2],
                        &self.turn(i), a.size() * self.S.get() * Hands::hand_scale(&(if i == 1
                        && !a.second.peek().is_null() { a.second.get() } else { t.clone() })), hurt, gone, 0.);
                    i += 1;
                }
            }
            if !t.type_.get().gun() { self.gleam(&t); }
            self.trail(&t);
        } else if !h.is_null() && h.id.get() == Items::BOW {
            let o: Arr<f64> = self.grip(0);
            let axis: Arr<f64> = Q::mul(&self.view(), &Q::axis(0., 0., 1., 0.29 - 0.13 * self.p.draw_time.get()));
            Bow::held(&self.g, &self.p, o[0], o[1], o[2], &axis, self.S.get() * 0.80, hurt, gone);
        } else if !h.is_null() && h.tool.peek().is_null() {
            let o: Arr<f64> = self.grip(0);
            let w: Arr<f64> = self.turn(0);
            let block: bool = Blocks::block(h.id.get()) && Hands::solid(h.id.get());
            let up: Arr<f64> = Q::rot(&w, 0., if block { 0.125 } else { 0.082 }, if block { 0.03 } else if Blocks::block(h.id.get()) { 0.11 } else { 0.075 });
            let z: f64 = if block { 0.19 } else if Blocks::block(h.id.get()) { 0.30 } else { 0.165 };
            // the new body carries things above the open palm, no larger than the hand, and they turn there a little
            let new: bool = !self.pose.peek().body.peek().is_null();
            // (thin ones, such as a torch, a little larger)
            let z: f64 = if new { z * (if !block && Blocks::block(h.id.get()) { 0.46 } else { 0.36 }) } else { z };
            let (spin, high): (f64, f64) = if new { Hands::idle(self.age.get(), block) } else { (0., 0.) };
            let up: Arr<f64> = if new { Q::rot(&w, 0., z * 0.5 + 0.008 + high, 0.) } else { up };
            let spin: Arr<f64> = Q::axis(0., 1., 0., spin);
            self.g.gear.draw(&(if block && self.p.shape.get() != 0 && Build::building(h.id.get()) { self.g.gear.form(h.id.get(),
                self.p.shape.get()) } else { self.g.gear.of(&h) }), o[0] + up[0] * self.S.get(), o[1] + up[1] * self.S.get(), o[2] + up[2] * self.S.get(),
                &(if new && block { Q::mul(&w, &spin) } else if block { Q::mul(self.q.peek(), &Q::euler(-0.12, 0.62, 0.)) } else if h.id.get() == Items::JELLY { Q::mul(&self.view(), &Q::euler(0.3, 0.,
                0.)) } else { Q::mul(&Q::mul(&w, &spin), &Q::euler(-0.35, 0., 0.)) }), z * self.S.get(), 0., -1.);
        }
    }
    /// Light around precious weapons.
    pub fn gleam(&self, t: &Ref<items::Tool>) {
        let rq: i32 = t.rarity.get().ordinal();
        if rq == 0 { return; }
        let k: weapon::Kind = self.a().f.peek().weapon.peek().kind.get();
        let s: Arr<f64> = self.hand(0);
        let d: Arr<f64> = Q::rot(&self.turn(0), 0., 0., 1.);
        let pu: f64 = 0.85 + 0.15 * (self.age.get() * 2.6).sin();
        let len: f64 = k.to.get() * self.a().f.peek().weapon.peek().reach.get();
        for i in 0..5 {
            let u: f64 = (0.18 + i as f64 * 0.2) * len;
            self.g.fx.flash(s[0] + d[0] * u, s[1] + d[1] * u, s[2] + d[2] * u, (0.12 + len * 0.10 + rq as f64 * 0.025) * pu, 6
                + rq * 9 << 24 | t.rarity.get().color.get(), 1. + rq as f64 * 0.7);
        }
    }
    /// The light a swing leaves behind, kept in front of the eyes while the head turns.
    pub fn trail(&self, t: &Ref<items::Tool>) {
        let dt: f64 = min(0.1, self.age.get() - self.trail_age.get());
        self.trail_age.set(self.age.get());
        let x: Ref<Fighter> = self.a().f.get();
        for i in (0..=self.trail.size() - 1).rev() {
            self.trail.at(i).sub(6, dt * 6.);
            if self.trail.at(i)[6] <= 0. { self.trail.remove_at(i); }
        }
        let k: Ref<Attack> = x.attack.get();
        let back: Arr<f64> = Q::inv(&self.view());
        if !k.is_null() && (k.limb.get() == attack::Limb::WEAPON || k.limb.get() == attack::Limb::OFFHAND) && x.time.get() > k.from.get() - 0.05
            && x.time.get() < k.to.get() + 0.04 {
            let side: i32 = if k.limb.get() == attack::Limb::WEAPON { 0 } else { 1 };
            let o: Arr<f64> = self.grip(side);
            let d: Arr<f64> = Q::rot(&self.turn(side), 0., 0., 1.);
            let to: f64 = x.weapon.peek().kind.get().to.get() * x.weapon.peek().reach.get();
            let from: f64 = to * 0.45;
            let n: Arr<f64> = Q::rot(&back, o[0] / self.S.get() + d[0] * from, o[1] / self.S.get() + d[1] * from, o[2] / self.S.get() + d[2] * from);
            let e: Arr<f64> = Q::rot(&back, o[0] / self.S.get() + d[0] * to, o[1] / self.S.get() + d[1] * to, o[2] / self.S.get() + d[2] * to);
            self.trail.add(arr![n[0], n[1], n[2], e[0], e[1], e[2], 1.]);
        }
        if self.trail.size() < 2 { return; }
        let v: Arr<f64> = self.view();
        let l: List<Arr<f64>> = List::new();
        let c: Ref<Camera> = self.g.cam.clone();
        for s in self.trail.iter() {
            let n: Arr<f64> = Q::rot(&v, s[0], s[1], s[2]);
            let e: Arr<f64> = Q::rot(&v, s[3], s[4], s[5]);
            l.add(arr![c.x.get() + n[0], c.y.get() + n[1], c.z.get() + n[2], c.x.get() + e[0], c.y.get() + e[1], c.z.get() + e[2], s[6]]);
        }
        self.g.fx.ribbon(&l, self.a().streak(), 1.2 + (if t.gem.get() > 0 { 1.2 } else { 0. }) + t.rarity.get().ordinal() as f64 * 0.5);
    }
    pub fn view(&self) -> Arr<f64> {
        let c: Ref<Camera> = self.g.cam.clone();
        Q::mul(&Q::axis(0., 1., 0., PI - c.yaw.get()), &Q::axis(1., 0., 0., -c.pitch.get()))
    }
}

