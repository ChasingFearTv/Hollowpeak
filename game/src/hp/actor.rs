#[allow(unused_imports)]
use crate::prelude::*;

/// Anyone who lives in the world: the player, villagers, animals and monsters. Holds the body, its animation, health, and its ragdolls once it has died.
#[derive(Default)]
#[repr(C)]
pub struct Actor {
    pub purse: Var<i32>,
    /// The numbers of this one, which Rust reads and writes as well.
    pub body: Fin<Ref<crate::engine::phys::body::Body>>,
    pub rec: Fin<i64>,
    pub g: Fin<Ref<Game>>,
    pub kind: Fin<Kind>,
    pub m: Fin<Ref<Mover>>,
    pub model: Var<Ref<cast::Model>>,
    /// Movement of many-legged bodies, and of wings, or null.
    pub c: Var<Ref<crawler::State>>,
    pub wings: Var<Ref<Wings>>,
    pub pose: Var<Ref<Pose>>,
    pub soft: Var<Ref<Soft>>,
    /// Muscles and soft parts that swing, or null.
    pub flesh: Var<Ref<Flesh>>,
    /// The body under a villager's clothes (1 slim, 2 stout) and which clothes are gone, see Figure.
    pub cut: Var<i32>,
    pub bared: Var<i32>,
    pub held: Fin<Arr<Ref<Wear>>>,
    pub weighed: Var<bool>,
    pub f: Var<Ref<Fighter>>,
    pub q: Var<Ref<quad::State>>,
    pub tool: Var<Ref<items::Tool>>,
    pub tint_a: Var<i32>,
    pub tint_b: Var<i32>,
    /// Simple hats and scarves of villagers.
    pub wear: Var<Arr<Str>>,
    /// The living face of heroes and villagers, null for everyone else.
    pub face: Var<Ref<Face>>,
    pub looks: Fin<Arr<i32>>,
    pub gaze: Fin<Arr<f64>>,
    pub gazing: Var<bool>,
    pub idle: Var<f64>,
    pub idle_at: Var<f64>,
    pub swing_seen: Var<i32>,
    /// Clothing and armor by place on the body.
    pub worn: Fin<Arr<Ref<Wear>>>,
    /// Looks of the hero and of villagers, null for everyone else.
    pub person: Var<Ref<Person>>,
    pub limps: Fin<List<Ref<Limp>>>,
    pub seen: Var<bool>,
    pub glow: Var<f64>,
    /// 0 for the living; ghosts have 2 plus the number of their colour in body.frag.
    pub ghost: Var<f32>,
    pub trail: Fin<List<Arr<f64>>>,
    pub a0: Fin<Arr<f64>>,
    pub a1: Fin<Arr<f64>>,
    pub b0: Fin<Arr<f64>>,
    pub b1: Fin<Arr<f64>>,
    pub muzzle: Fin<Arr<f64>>,
    pub aim_dir: Fin<Arr<f64>>,
    pub had: Var<bool>,
    pub last_hit_id: Var<i32>,
    pub struck: Fin<Set<Ref<Actor>>>,
    pub rnd: Fin<Random>,
    pub hop: Var<f64>,
    pub squash: Var<f64>,
    pub squash_v: Var<f64>,
    pub chan: Fin<Arr<f64>>,
    pub wing: Var<f64>,
    pub peck: Var<f64>,
    pub ground_t: Var<f64>,
    pub last_chan: Var<Arr<f64>>,
    /// Somebody has seen that this one was robbed.
    pub robbed: Var<bool>,
    pub ribbon_age: Fin<Arr<f64>>,
    pub last_step: Var<f64>,
    /// Hands the actor a tool or weapon (null for bare hands).
    pub second: Var<Ref<items::Tool>>,
    pub poisoned_by: Var<Str>,
    /// Seconds left of a cry, how far the jaws are open, and when it yawned last.
    pub cry: Var<f64>,
    pub jaw: Var<f64>,
    pub yawn: Var<f64>,
    pub breath: Var<f64>,
    pub look_yaw: Var<f64>,
    pub look_up: Var<f64>,
    pub phase: Var<f64>,
    pub shine_t: Var<f64>,
    pub shine: Var<i32>,
    /// Where somebody sits: x, floor, z, the way they look, how high the seat is; and the cell of the thing itself.
    pub seat: Var<Arr<f64>>,
    pub seat_t: Var<f64>,
    pub up: Var<bool>,
    pub from: Var<Arr<f64>>,
    pub last_y: Var<f64>,
    pub fingers: Var<Ref<Fingers>>,
    pub portrait_fingers: Var<Ref<Fingers>>,
    /// The arms the hero sees while looking through their own eyes, otherwise null.
    pub eyes: Var<Ref<Hands>>,
    pub tread: Var<f64>,
    pub swung: Var<bool>,
    /// Draws some parts of the body; seen fades it out, extra adds the shine of the weapon and the streak of a swing.
    pub clad: Var<bool>,
    pub shift_x: Var<f64>,
    pub shift_z: Var<f64>,
    pub flail: Var<Ref<Flail>>,
    pub flail_age: Var<f64>,
    pub portrait_flail: Var<Ref<Flail>>,
    pub portrait_age: Var<f64>,
    pub portrait_pose: Var<Ref<Pose>>,
    pub portrait_soft: Var<Ref<Soft>>,
    pub portrait_flesh: Var<Ref<Flesh>>,
    pub portrait_f: Var<Ref<Fighter>>,
    // Draws the person standing at the origin for a portrait, breathing and looking around, with what they wear and hold.
    /// Stands still for whoever is changing how they look.
    pub still: Var<bool>,
    pub still_t: Var<f64>,
}
impl rt::Obj for Actor {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 126, name: "hp.Actor", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.body, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.kind, to);
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.model, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.wings, to);
        rt::cycles::see(&self.pose, to);
        rt::cycles::see(&self.soft, to);
        rt::cycles::see(&self.flesh, to);
        rt::cycles::see(&self.held, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.tool, to);
        rt::cycles::see(&self.wear, to);
        rt::cycles::see(&self.face, to);
        rt::cycles::see(&self.looks, to);
        rt::cycles::see(&self.gaze, to);
        rt::cycles::see(&self.worn, to);
        rt::cycles::see(&self.person, to);
        rt::cycles::see(&self.limps, to);
        rt::cycles::see(&self.trail, to);
        rt::cycles::see(&self.a0, to);
        rt::cycles::see(&self.a1, to);
        rt::cycles::see(&self.b0, to);
        rt::cycles::see(&self.b1, to);
        rt::cycles::see(&self.muzzle, to);
        rt::cycles::see(&self.aim_dir, to);
        rt::cycles::see(&self.struck, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.chan, to);
        rt::cycles::see(&self.last_chan, to);
        rt::cycles::see(&self.ribbon_age, to);
        rt::cycles::see(&self.second, to);
        rt::cycles::see(&self.seat, to);
        rt::cycles::see(&self.from, to);
        rt::cycles::see(&self.fingers, to);
        rt::cycles::see(&self.portrait_fingers, to);
        rt::cycles::see(&self.eyes, to);
        rt::cycles::see(&self.flail, to);
        rt::cycles::see(&self.portrait_flail, to);
        rt::cycles::see(&self.portrait_pose, to);
        rt::cycles::see(&self.portrait_soft, to);
        rt::cycles::see(&self.portrait_flesh, to);
        rt::cycles::see(&self.portrait_f, to);
    }
}
/// What all of `Actor` share.
#[derive(Default)]
pub struct ActorStatics {
    pub DOWN: Fin<Arr<f64>>,
    pub LIMP: Fin<Arr<f64>>,
    pub FALL: Fin<Arr<f64>>,
}
static ACTOR_STATICS: rt::shared::Statics<ActorStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Actor {
    #[inline]
    pub fn st() -> &'static ActorStatics { ACTOR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ActorStatics) {
        Fin::init(&st.DOWN, arr![0., -1., 0.]);
        Fin::init(&st.LIMP, Motion::rest());
        Fin::init(&st.FALL, arr![0., -1., 0.]);
    }
    pub fn new(g: &Ref<Game>, k: Kind, x: f64, y: f64, z: f64) -> Ref<Actor> {
        let it = Ref::<Actor>::alloc(); it.construct(g, k, x, y, z); it
    }
    pub fn construct(&self, g: &Ref<Game>, k: Kind, x: f64, y: f64, z: f64) {
        self.purse.set(-1);
        Fin::init(&self.body, crate::engine::phys::body::Body::new());
        Fin::init(&self.rec, self.body.at.get());
        {
            self.set_scale(1.);
            self.set_size(1.);
            self.set_die_age(-1.);
            self.set_hurt_by(99.);
        }
        Fin::init(&self.held, Arr::<Ref<Wear>>::new(wear::Slot::values().len()));
        self.tint_a.set(0xffffff);
        self.tint_b.set(0xffffff);
        self.wear.set(Arr::<Str>::new(0));
        Fin::init(&self.looks, Arr::<i32>::new(8));
        Fin::init(&self.gaze, Arr::<f64>::new(3));
        self.idle_at.set(9.);
        Fin::init(&self.worn, Arr::<Ref<Wear>>::new(wear::Slot::values().len()));
        { self.set_fit(-1); }
        Fin::init(&self.limps, List::new());
        { self.set_vis(1.); }
        Fin::init(&self.trail, List::new());
        Fin::init(&self.a0, Arr::<f64>::new(3));
        Fin::init(&self.a1, Arr::<f64>::new(3));
        Fin::init(&self.b0, Arr::<f64>::new(3));
        Fin::init(&self.b1, Arr::<f64>::new(3));
        Fin::init(&self.muzzle, Arr::<f64>::new(3));
        Fin::init(&self.aim_dir, arr![0., 0., 1.]);
        self.last_hit_id.set(-1);
        Fin::init(&self.struck, Set::new());
        self.squash.set(1.);
        Fin::init(&self.chan, Arr::<f64>::new(0));
        { self.set_rest(9.); }
        Fin::init(&self.ribbon_age, Arr::<f64>::new(1));
        self.poisoned_by.set(s!(""));
        self.phase.set(-1.);
        self.shine_t.set(-9.);
        self.last_y.set(f64::NAN);
        self.fingers.set(Fingers::new());
        self.portrait_fingers.set(Fingers::new());
        self.portrait_age.set(-1.);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.kind, k);
        Fin::init(&self.rnd, Dice::new(&self.body, g.rnd.next_long()));
        Fin::init(&self.m, Mover::new_2(&Fun::of(std::sync::Arc::new(g.space.peek().clone())), &self.body));
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 49, k.ordinal() as i64);
        self.m.set_x(x);
        self.m.set_y(y);
        self.m.set_z(z);
        self.m.set_w(k.w.get());
        self.m.set_h(k.h.get());
        self.set_hp(self.set_max(k.hp.get()));
        self.model(&g.cast.get(&k.model));
        if !self.model.peek().quad.peek().is_null() { self.q.set(quad::State::new()); } else if self.model.peek().rig.peek().find(&s!("handL")) >= 0 { self.f.set(Fighter::new(&Weapon::new(&s!("Fists"), weapon::Kind::FISTS, k.dmg.get()))); }
        if !self.q.peek().is_null() { self.q.peek().seed.set(self.rnd.next_double() * 50.); }
        if !self.f.peek().is_null() { self.f.peek().travel.seed.set(self.rnd.next_double() * 50.); }
    }
    /// The pesoGems this one carries, see Peso.
    pub fn purse(&self) -> i32 {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.purse_own(); }
        if let Some(it) = rt::shared::under::<_, Mob>(self) { return it.purse_own(); }
        self.purse_own()
    }
    /// `purse` as `Actor` does it.
    pub fn purse_own(&self) -> i32 {
        if self.purse.get() < 0 { self.purse.set(Peso::purse(self.kind.get(), self.might(), &self.rnd)); }
        self.purse.get()
    }
    pub fn hp(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 20) }
    pub fn set_hp(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 20, v) }
    pub fn max(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 21) }
    pub fn set_max(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 21, v) }
    pub fn yaw(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 22) }
    pub fn set_yaw(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 22, v) }
    pub fn hurt(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 23) }
    pub fn set_hurt(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 23, v) }
    pub fn scale(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 24) }
    pub fn set_scale(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 24, v) }
    pub fn size(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 25) }
    pub fn set_size(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 25, v) }
    pub fn stun(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 26) }
    pub fn set_stun(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 26, v) }
    pub fn frozen(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 27) }
    pub fn set_frozen(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 27, v) }
    pub fn burning(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 28) }
    pub fn set_burning(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 28, v) }
    pub fn bleeding(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 29) }
    pub fn set_bleeding(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 29, v) }
    pub fn age(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 30) }
    pub fn set_age(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 30, v) }
    pub fn die_age(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 31) }
    pub fn set_die_age(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 31, v) }
    pub fn hurt_by(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 32) }
    pub fn set_hurt_by(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 32, v) }
    /// Seconds of poison in the blood, and of sticking in a web.
    pub fn poison(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 33) }
    pub fn set_poison(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 33, v) }
    pub fn webbed(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 34) }
    pub fn set_webbed(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 34, v) }
    pub fn scorched(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 35) as i32 }
    pub fn set_scorched(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 35, v as i64);
        v
    }
    pub fn mask(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 36) as i32 }
    pub fn set_mask(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 36, v as i64);
        v
    }
    pub fn cuts(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 37) as i32 }
    pub fn set_cuts(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 37, v as i64);
        v
    }
    /// Which body the clothes are cut for: 0 hero, 1 slim and 2 stout villagers, -1 wears none.
    pub fn fit(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 38) as i32 }
    pub fn set_fit(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 38, v as i64);
        v
    }
    pub fn dead(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 39) }
    pub fn set_dead(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 39, v) }
    /// 0 for ordinary foes, up to 3 for bosses: stronger and with better loot.
    pub fn might(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 40) }
    pub fn set_might(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 40, v) }
    pub fn vis(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 41) }
    pub fn set_vis(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 41, v) }
    /// Hostile to people.
    pub fn foe(&self) -> bool {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.foe_own(); }
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.foe_own(); }
        if let Some(it) = rt::shared::under::<_, Mob>(self) { return it.foe_own(); }
        self.foe_own()
    }
    /// `foe` as `Actor` does it.
    pub fn foe_own(&self) -> bool { self.kind.get().foe() }
    /// One of the people, who are not to be hurt.
    pub fn civil(&self) -> bool {
        if let Some(it) = rt::shared::under::<_, Mob>(self) { return it.civil_own(); }
        self.civil_own()
    }
    /// `civil` as `Actor` does it.
    pub fn civil_own(&self) -> bool { self.kind.get() == Kind::FOLK }
    /// Factor on every blow, by difficulty for foes.
    pub fn force(&self) -> f64 {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.force_own(); }
        if let Some(it) = rt::shared::under::<_, Mob>(self) { return it.force_own(); }
        self.force_own()
    }
    /// `force` as `Actor` does it.
    pub fn force_own(&self) -> f64 { self.g.foe_damage() }
    /// When a dead body begins to fade: later when there is something to take from it, see Fallen.
    pub fn rest(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 42) }
    pub fn set_rest(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 42, v) }
    pub fn model(&self, md: &Ref<cast::Model>) {
        self.model.set(md.clone());
        self.pose.set(Pose::new(md.rig.peek()));
        let mut sf: bool = false;
        for b in md.rig.peek().bones.look() { sf |= b.soft.get(); }
        self.soft.set(if sf { Soft::new(md.rig.peek()) } else { Ref::NULL });
        self.flesh.set(Flesh::new(md.rig.peek()));
        if !self.flesh.peek().any() { self.flesh.set(Ref::NULL); }
        self.weighed.set(false);
        self.set_mask(md.rig.peek().all_parts());
        if md.set.get() > 0 && self.face.peek().is_null() {
            self.face.set(Face::new(self.rnd.next_long()));
            Person::new().looks(&self.looks);
        }
        if !self.face.peek().is_null() && !self.person.peek().is_null() { self.face.peek().rest(self.person.peek().rest()); }
    }
    pub fn hold(&self, t: &Ref<items::Tool>) {
        if *t == self.tool.get() && !self.f.peek().weapon.peek().is_null() { return; }
        self.tool.set(t.clone());
        self.second.set(Ref::NULL);
        let w: Ref<Weapon> = if t.is_null() {
            Weapon::new(&s!("Fists"), weapon::Kind::FISTS, if self.kind.get() == Kind::HERO { 3. } else { self.kind.get().dmg.get() })
        } else { t.weapon.clone() };
        self.f.peek().hold(&w, &Ref::NULL);
        self.trail.clear();
        self.had.set(false);
    }
    pub fn x(&self) -> f64 { self.m.x() }
    pub fn y(&self) -> f64 { self.m.y() }
    pub fn z(&self) -> f64 { self.m.z() }
    pub fn mid(&self) -> Arr<f64> { arr![self.m.x(), self.m.y() + self.m.h() * 0.55, self.m.z()] }
    pub fn dist(&self, o: &Ref<Actor>) -> f64 {
        (Actor::sq(self.m.x() - o.m.x()) + Actor::sq(self.m.y() - o.m.y()) + Actor::sq(self.m.z() - o.m.z())).sqrt()
    }
    pub fn sq(v: f64) -> f64 { v * v }
    pub fn wrap(mut a: f64) -> f64 {
        while a > PI { a -= 2. * PI; }
        while a < -PI { a += 2. * PI; }
        a
    }
    pub fn turn_to(&self, t: f64, rate: f64) {
        let d: f64 = Actor::wrap(t - self.yaw());
        self.set_yaw(Actor::wrap(self.yaw() + max(-rate, min(rate, d))));
    }
    pub fn yaw_to(&self, x: f64, z: f64) -> f64 { (x - self.m.x()).atan2(z - self.m.z()) }
    /// How much of a blow gets through, what became of the guard (0 none, 1 parried, 2 held, 3 broken), and the breath that is left. harm.rs does the same:
    /// change both.
    pub fn wound(&self, b: &Ref<Blow>, starter: bool, head: bool, guards: bool, fit: f64, weak: f64, kept: f64, deal: f64, plate: f64, cost: f64) -> Arr<f64> {
        let mut d: f64 = b.damage.get();
        if starter {
            // Keep starter hits useful while curbing high-tier one-hit kills.
            d = if d <= 6. { d * 1.08 } else { 6.48 + (d - 6.) * 0.78 };
            if !b.magic.get() && !b.fists.get() { d *= 0.68 + 0.20 * min(1., self.g.player.peek().growth.level.get() as f64 / 18.); }
        }
        d *= fit;
        d *= weak;
        d *= kept;
        d *= deal;
        if head { d *= if b.bullet.get() { 2. } else { 1.4 }; }
        if !guards || hpcore::exact::cos(self.yaw()) * b.dz.get() + hpcore::exact::sin(self.yaw()) * b.dx.get() >= 0.3 { return arr![d, 0., 0.]; }
        if self.f.peek().guard_time.get() < (if plate < 0. { 0.24 } else { 0.30 }) { return arr![d, 1., self.f.peek().stamina.get()]; }
        let left: f64 = self.f.peek().stamina.get() - (6. + d * 2.2) * (if plate < 0. { 1. } else { 0.55 - plate * 1.6 }) * cost;
        if left <= 0. { return arr![d, 3., 0.]; }
        d *= if plate < 0. { 0.2 } else { 0.05 };
        if plate >= 0. { b.push.mul(0.5); }
        b.push.mul(0.5);
        b.lift.set(0.);
        arr![d, 2., left]
    }
    /// The blow lands.
    pub fn hit(&self, b: &Ref<Blow>, d: f64) {
        self.set_hp(self.hp() - d);
        let inv: f64 = if self.kind.get() == Kind::DRAGON || self.kind.get() == Kind::QUEEN { 0.05 } else if self.kind.get() == Kind::GOLEM { 0.15 } else if self.kind.get() == Kind::COLOSSUS { 0.08 } else if self.kind.get() == Kind::OGRE || self.kind.get() == Kind::TROLL || self.kind.get() == Kind::BULL || self.kind.get() == Kind::BARROW || self.kind.get() == Kind::TOLLKEEPER || self.kind.get() == Kind::MANTICORE || self.kind.get() == Kind::WIDOW { 0.3 } else if self.kind.get() == Kind::HYDRA { 0.08 } else if self.kind.get() == Kind::BEAR { 0.3 } else if self.kind.get() == Kind::DEER || self.kind.get().large() || self.kind.get() == Kind::GATOR { 0.6 } else { 1. };
        self.m.set_vx(self.m.vx() + b.dx.get() * b.push.get() * inv);
        self.m.set_vz(self.m.vz() + b.dz.get() * b.push.get() * inv);
        if b.lift.get() > 0. {
            self.m.set_vy(max(self.m.vy(), b.lift.get() * inv));
            self.m.set_ground(false);
        }
        if b.gem.get() == 2 { self.set_burning(max(self.burning(), 3.)); }
        if b.gem.get() == 3 { self.set_frozen(max(self.frozen(), 3.)); }
    }
    /// Share of a blow that worn armor keeps out, by the kind of blow and what each piece is made of.
    pub fn guards(&self, b: &Ref<Blow>) -> f64 {
        if b.by.peek().is_null() && b.gem.get() == 0 || b.magic.get() && b.gem.get() == 0 { return 0.; }
        let way: i32 = if b.gem.get() == 2 { 3 } else if b.gem.get() == 3 { 4 } else if b.tool.peek().is_null() { 1 } else {
            match Materials::hit(b.tool.peek().type_.get()) { materials::Hit::CUT => { 0 } materials::Hit::BLUNT => { 1 } _ => { 2 } }
        };
        let mut stop: f64 = 0.;
        for w in self.worn.slice() {
            if !w.is_null() { stop += w.armor() * max(0., min(1.6, 2. - w.guard().lets[way])); }
        }
        min(0.85, stop)
    }
    pub fn emerging(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 43) }
    pub fn set_emerging(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 43, v) }
    pub fn venom(&self, from: &Ref<Actor>, mut seconds: f64) {
        if self.kind.get() == Kind::HERO && !from.is_null() && !from.can_attack_hero() { return; }
        if self.kind.get() == Kind::HERO { seconds *= 1. - 0.30 * self.g.player.peek().perks.n(Perk::ANTIDOTE) as f64; }
        if seconds >= self.poison() {
            self.poisoned_by.set(if from.is_null() { s!("") } else { Epitaph::called(from) });
            self.set_poison(seconds);
        }
    }
    // Ground distance alone cannot establish contact up a cliff or through a wall.
    // Check render readiness, not whether the player is facing the attacker.
    pub fn can_attack_hero(&self) -> bool {
        let mut mob: Ref<Mob> = Default::default();
        if !me(self).bind_to(&mut mob) { return true; }
        if self.dead() || mob.left() || self.emerging() > 0. || !(self.vis() >= 0.2) || self.mask() == 0 || !(self.scale() > 0.) || self.model.peek().is_null()
            || self.model.peek().near.peek().is_null() || !self.g.world.peek().ready(self.m.x(), self.m.z()) || !self.g.mobs.contains(&mob) { return false; }
        if self.kind.get() == Kind::FOLK && self.fit() == 0 && !self.person.peek().is_null() && !self.clad.get() { return false; }
        let mut f: Ref<Fiend> = Default::default();
        !(mob.bind_to(&mut f) && (f.asleep.get() || f.stone.get()))
    }
    pub fn reachable_from(&self, o: &Ref<Actor>) -> bool {
        if me(self) == self.g.player.peek().a && !o.can_attack_hero() { return false; }
        if o.dead() || o.model.peek().is_null() || o.model.peek().near.peek().is_null() || o.emerging() > 0. || o.vis() < 0.2 || o.mask() == 0
            || !self.g.world.peek().ready(o.m.x(), o.m.z()) { return false; }
        if self.m.y() > o.m.y() + o.m.h() + 0.12 || o.m.y() > self.m.y() + self.m.h() + 0.12 { return false; }
        let x: f64 = self.m.x() - o.m.x();
        let y: f64 = self.m.y() + 0.58 * self.m.h() - o.m.y() - 0.58 * o.m.h();
        let z: f64 = self.m.z() - o.m.z();
        let d: f64 = (x * x + y * y + z * z).sqrt();
        d < 0.04 || self.g.space.peek().ray(o.m.x(), o.m.y() + 0.58 * o.m.h(), o.m.z(), x / d, y / d, z / d, d, false).is_null()
    }
    pub fn take(&self, b: &Ref<Blow>) {
        let mut source: Ref<Mob> = Default::default();
        if self.emerging() > 0. || me(self) == self.g.player.peek().a && b.by.peek().bind_to(&mut source) && (!source.can_attack_hero() || !b.bullet.get()
            && !b.magic.get() && !self.reachable_from(source.up_to::<Actor>())) { return; }
        if self.dead() { return; }
        let hero: bool = me(self) == self.g.player.peek().a;
        let cards: Ref<Perks> = self.g.player.peek().perks.clone();
        if hero && (self.g.creative.get() || self.g.shelter.get() > 0. || cards.caught(b)) { return; }
        let mut fit: f64 = 1.;
        let mut charm: f64 = 1.;
        let mut weak: f64 = 1.;
        let mut kept: f64 = 1.;
        let mut deal: f64 = 1.;
        let starter: bool = !hero && b.by.get() == self.g.player.peek().a && !b.echo.get();
        let body: materials::Body = Materials::body(self.kind.get());
        if !b.tool.peek().is_null() && !b.by.peek().is_null() {
            fit = Materials::versus(b.tool.peek(), body) * Materials::mood(b.tool.peek(), b.by.peek().m.wet() > 0.3 || self.m.wet() > 0.3,
                self.g.warmth(self.m.x(), self.m.z()), self.g.dark_at(b.by.peek()));
            if b.tool.peek().has(Power::SUN) && (self.g.sky.day.get() as f64) < 0.3 { fit *= 1.33; }
            if b.tool.peek().has(Power::GIANT) && (self.m.h() > 2.1 || self.might() >= 1.) { fit *= 1.4; }
            charm = Charm::blow(b.tool.peek(), &me(self), &self.rnd);
            if !b.echo.get() { b.push.set(b.push.get() * (1. + Charm::SHOVE.part(b.tool.peek().charm(Charm::SHOVE)))); }
        }
        let mut q: Ref<Mob> = Default::default();
        if me(self).bind_to(&mut q) { weak = q.weak(b); }
        let mut q: Ref<Mob> = Default::default();
        if b.by.peek().bind_to(&mut q) && !b.magic.get() && !b.echo.get() {
            if q.breed.get() == dungeon::Breed::EMBER { self.set_burning(max(self.burning(), 2.)); }
            if q.breed.get() == dungeon::Breed::FROST { self.set_frozen(max(self.frozen(), 1.6)); }
        }
        if hero { kept = self.g.player.get().harm(b); } else if me(self).fit() >= 0 { kept = 1. - self.guards(b); }
        let mut q: Ref<Mob> = Default::default();
        if b.by.get() == self.g.player.peek().a && me(self).bind_to(&mut q) { deal = cards.deal(&q, b); }
        let part: i32 = if b.at.peek().is_null() { 0 } else { b.at.peek().part.get() };
        let head_hit: bool = !b.at.peek().is_null() && (!self.model.peek().rig.peek().cut_1(part).is_null() && part == 1);
        let guards: bool = !self.f.peek().is_null() && self.f.peek().guard.get() && self.f.peek().attack.peek().is_null() && (!b.bullet.get()
            || self.f.peek().shield.get() && self.f.peek().weapon.peek().kind.get().one_hand());
        let plate: Ref<Wear> = if guards && self.f.peek().shield.get() && self.f.peek().weapon.peek().kind.get().one_hand() { self.worn[wear::Slot::SHIELD.ordinal()].clone() } else { Ref::NULL };
        let shield: f64 = if plate.is_null() { -1. } else { plate.armor() };
        let cost: f64 = if hero { max(0.2, 1. - 0.3 * cards.n(Perk::BULWARK) as f64) } else { 1. };
        let mut w0: Arr<f64> = self.g.minds.wound(&me(self), b, starter, head_hit, guards, fit * charm, weak, kept, deal, shield, cost);
        if w0.is_null() { w0 = self.wound(b, starter, head_hit, guards, fit * charm, weak, kept, deal, shield, cost); }
        let d: f64 = w0[0];
        let held: i32 = w0[1] as i32;
        if held != 0 {
            let parry: bool = held == 1;
            self.f.peek().stamina.set(w0[2]);
            self.g.fx.burst(Fx::SPARK, if parry { 26 } else { 10 }, self.m.x() - b.dx.get() * 0.5, self.m.y() + self.m.h() * 0.7,
                self.m.z() - b.dz.get() * 0.5, 0.05, if parry { 6. } else { 3.5 }, 0.07, 0.35, 0xfffff0c0_u32 as i32, 3., 8.);
            self.g.fx.upright(&s!("Block"), self.m.x() - b.dx.get() * 0.5, self.m.y() + self.m.h() * 0.7, self.m.z() - b.dz.get() * 0.5,
                if parry { 0.9 } else { 0.55 }, 0.22, 0xfffff0c0_u32 as i32, 4.);
            self.g.sound.at(&(if parry { s!("parry") } else { s!("clang") }), self.m.x(), self.m.y() + 1., self.m.z(), 1., 1.);
            if parry {
                if hero { cards.parried(); }
                if !b.by.peek().is_null() {
                    b.by.peek().stagger(1.4);
                    self.g.slow(0.35, 0.35);
                }
                return;
            }
            if held == 3 { self.stagger(1.1); } else if !plate.is_null() && hero { self.g.player.peek().dent(wear::Slot::SHIELD.ordinal(), 1
                + (d * 0.5) as i32); }
        }
        let mut w: Ref<Fiend> = Default::default();
        if b.by.peek().bind_to(&mut w) && !w.same_as(&me(self)) { w.harmed(&me(self), d); }
        let mut enemy: Ref<Mob> = Default::default();
        if hero && d > 0. && b.by.peek().bind_to(&mut enemy) {
            self.g.hud.attacker.set(enemy.clone());
            self.g.hud.incoming.set(self.g.clock.get() + 2.1);
        }
        self.set_hurt(1.);
        self.set_hurt_by(0.);
        self.stand();
        if !self.g.minds.hit(&me(self), b, d) { self.hit(b, d); }
        let hx: f64 = if b.at.peek().is_null() { self.m.x() } else { b.at.peek().x.get() };
        let hy: f64 = if b.at.peek().is_null() { self.m.y() + self.m.h() * 0.6 } else { b.at.peek().y.get() };
        let hz: f64 = if b.at.peek().is_null() { self.m.z() } else { b.at.peek().z.get() };
        self.splash(hx, hy, hz, b.dx.get(), b.dy.get(), b.dz.get(), 6 + min(18., d * 1.6) as i32);
        self.g.number(hx, hy + 0.3, hz, d, if head_hit { 1 } else if fit >= 1.2 { 2 } else if fit <= 0.8 { 3 } else { 0 });
        if fit <= 0.7 && b.by.get() == self.g.player.peek().a { self.g.advise(body); }
        if !b.tool.peek().is_null() {
            self.traits(b, body);
            Charm::mark(b.tool.peek(), &me(self), &self.rnd);
        }
        if !b.tool.peek().is_null() && !b.by.peek().is_null() && !b.echo.get() { self.powers(b, d); }
        let mut q: Ref<Mob> = Default::default();
        if b.by.get() == self.g.player.peek().a && me(self).bind_to(&mut q) { cards.dealt(&q, b, d); }
        if hero { cards.struck(b, d); }
        if hero && self.hp() <= 0. && (self.g.player.peek().trinkets.saves() || cards.rise()) { return; }
        let mut q: Ref<Mob> = Default::default();
        if b.by.get() == self.g.player.peek().a && me(self).bind_to(&mut q) && !b.echo.get() && !b.aid.get() { self.g.player.peek().trinkets.hit(&q,
            !b.bullet.get() && !b.magic.get()); }
        if !self.face.peek().is_null() {
            self.face.peek().feel_4(face::Feel::HURT, 0.30 + min(0.5, d * 0.05), 1., 0.03);
            if me(self).is_a::<Mob>() { self.face.peek().feel(face::Feel::FEAR, 0.1); }
        }
        if self.kind.get() != Kind::HERO || !self.g.voices.yell(&s!("hurt"), 0.9) {
            self.g.sound.at(&self.voice(true), self.m.x(), self.m.y() + self.m.h() * 0.8, self.m.z(), 1., (0.9 + self.rnd.next_double() * 0.25) * self.pitch());
        }
        if !self.flesh.peek().is_null() {
            let k: f64 = min(1.5, 0.35 + d * 0.06) * (if b.heavy.get() { 1.4 } else { 1. });
            self.flesh.peek().knock(b.dx.get() * k, 0.25 * k, b.dz.get() * k);
        }
        if hero && !self.eyes.peek().is_null() {
            // the view through one's own eyes
            let s: f64 = min(1.6, 0.5 + d * 0.08);
            let rx: f64 = self.yaw().cos();
            let rz: f64 = -self.yaw().sin();
            self.eyes.peek().f.jolt((b.dx.get() * rx + b.dz.get() * rz) * s, -0.25 * s, -0.45 * s);
        }
        if !self.f.peek().is_null() && self.hp() > 0. {
            let hard: bool = d > self.max() * 0.22 || b.heavy.get();
            if self.kind.get() != Kind::GOLEM || hard { self.f.peek().flinch(hard && self.kind.get() != Kind::HERO || d >= 6.); }
            if hard && self.kind.get() != Kind::HERO { self.set_stun(max(self.stun(), 0.55)); }
        }
        if !self.q.peek().is_null() && self.hp() > 0. { self.q.peek().hurt.set(0.); }
        if self.hp() > 0. && self.kind.get() == Kind::BONELING && part > 1 && b.sever.get() * self.rnd.next_double() > 0.75
            && !self.model.peek().rig.peek().cut_1(part).is_null() {
            self.sever(part, b);
            if part == 4 || part == 5 { self.drop_tool(); }
        }
        if self.hp() <= 0. { self.die(b); } else {
            let mut mob: Ref<Mob> = Default::default();
            if me(self).bind_to(&mut mob) { mob.provoked(b.by.peek()); }
        }
    }
    /// The special powers of rare and better weapons.
    pub fn powers(&self, b: &Ref<Blow>, d: f64) {
        let by: Ref<Actor> = b.by.get();
        let t: Ref<items::Tool> = b.tool.get();
        if t.has(Power::LEECH) && by.hp() > 0. {
            by.set_hp(min(by.max(), by.hp() + d * 0.10));
            if self.rnd.next_double() < 0.5 {
                self.g.fx.burst(Fx::STAR, 4, by.m.x(), by.m.y() + 1.1, by.m.z(), 0.3, 0.6, 0.10, 0.6, 0xffff6a7a_u32 as i32, 4., -1.);
            }
        }
        if t.has(Power::SPELL) && by == self.g.player.peek().a {
            self.g.player.peek().mana.set(min(self.g.player.peek().max_mana(), self.g.player.peek().mana.get() + 4.));
        }
        if t.has(Power::THUNDER) && self.rnd.next_int_below(4) == 0 {
            let hit: Set<Ref<Actor>> = Set::new();
            hit.add(me(self));
            let mut n: Ref<Actor> = Ref::NULL;
            let mut q: f64 = 8.;
            for o in self.g.mobs.look() {
                if !o.same_as(&me(self)) && !o.dead() && self.g.hostile(&by, o.up_to::<Actor>()) && o.dist(&me(self)) < q {
                    q = o.dist(&me(self));
                    n = o.up_to::<Actor>().clone();
                }
            }
            if !n.is_null() {
                self.g.magic.chain(&by, &n, &arr![self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z()], 3, d * 0.6, &hit);
            } else {
                self.set_stun(max(self.stun(), 0.5));
                self.g.fx.burst(Fx::SPARK, 16, self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z(), self.m.w(), 4., 0.05, 0.3, 0xffd8c8ff_u32 as i32, 6., 0.);
            }
        }
        if t.has(Power::ECHO) && self.rnd.next_int_below(5) == 0 {
            let e: Ref<Blow> = Blow::new();
            e.by.set(by.clone());
            e.damage.set(b.damage.get());
            e.dx.set(b.dx.get());
            e.dz.set(b.dz.get());
            e.dy.set(b.dy.get());
            e.push.set(0.6);
            e.at.set(b.at.get());
            e.tool.set(t.clone());
            e.bullet.set(b.bullet.get());
            e.sever.set(b.sever.get());
            e.echo.set(true);
            self.g.later(0.13, &{
                let e = e.clone();
                let this = me(self);
                fun!(move || {
                    if !this.dead() {
                        this.g.fx.burst(Fx::STAR, 10, this.m.x(), this.m.y() + this.m.h() * 0.6, this.m.z(), 0.2, 3., 0.16, 0.3, 0xfff0e0ff_u32 as i32, 6., 0.);
                        this.take(&e);
                    }
                })
            });
        }
    }
    /// What the weapon's material does to the one it hits.
    pub fn traits(&self, b: &Ref<Blow>, body: materials::Body) {
        let wet: bool = self.m.wet() > 0.3 || !b.by.peek().is_null() && b.by.peek().m.wet() > 0.3;
        match Items::st().HEADS[b.tool.peek().head.get()].trait_ {
            materials::Trait::EMBER => {
                if !wet && self.g.warmth(self.m.x(), self.m.z()) > -0.55 { self.set_burning(max(self.burning(), 3.)); }
            }
            materials::Trait::FROST => {
                if self.g.warmth(self.m.x(), self.m.z()) < 0.55 { self.set_frozen(max(self.frozen(), 2.6)); }
            }
            materials::Trait::BLEEDS => {
                if body == materials::Body::FLESH { self.set_bleeding(max(self.bleeding(), 5.)); }
            }
            materials::Trait::VENOM => {
                if body == materials::Body::FLESH { self.venom(b.by.peek(), 6.); }
            }
            materials::Trait::SPARKS => {
                if body == materials::Body::JELLY || wet {
                    self.set_stun(max(self.stun(), 0.7));
                    self.g.fx.burst(Fx::SPARK, 12, self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z(), self.m.w(), 3., 0.05, 0.3, 0xffa8e0ff_u32 as i32, 5.,
                        0.);
                }
            }
            materials::Trait::HEAVY => {
                if !self.f.peek().is_null() && self.f.peek().guard.get() {
                    self.f.peek().guard.set(false);
                    self.stagger(0.9);
                }
            }
            materials::Trait::SHADE => {
                if body != materials::Body::BONE && !b.by.peek().is_null() && !b.by.peek().dead() {
                    b.by.peek().set_hp(min(b.by.peek().max(), b.by.peek().hp() + b.damage.get() * 0.07));
                    if self.rnd.next_int_below(3) == 0 {
                        self.g.fx.burst(Fx::STAR, 6, self.m.x(), self.m.y() + self.m.h() * 0.6, self.m.z(), self.m.w(), 1.6, 0.12, 0.6, 0xffa07aff_u32 as i32,
                            5., -0.6);
                    }
                }
            }
            materials::Trait::WINTER => {
                self.set_frozen(max(self.frozen(), 3.2));
                for o in self.g.mobs.look() {
                    if !o.same_as(&me(self)) && !o.dead() && !b.by.peek().is_null() && self.g.hostile(b.by.peek(), o.up_to::<Actor>())
                        && o.dist(&me(self)) < 2.6 { o.set_frozen(max(o.frozen(), 1.6)); }
                }
                self.g.fx.burst(Fx::STAR, 7, self.m.x(), self.m.y() + self.m.h() * 0.5, self.m.z(), self.m.w(), 2., 0.10, 0.6, 0xffb8ecff_u32 as i32, 5., 1.);
            }
            materials::Trait::CINDER => {
                if self.kind.get() != Kind::DRAGON && !wet { self.set_burning(max(self.burning(), 4.)); }
                if self.set_scorched(self.scorched() + 1) % 3 == 0 && !b.by.peek().is_null() && !b.echo.get() {
                    self.g.fx.burst(Fx::STAR, 26, self.m.x(), self.m.y() + self.m.h() * 0.5, self.m.z(), 0.3, 4.5, 0.20, 0.5, 0xffff8a30_u32 as i32, 6., -1.);
                    self.g.sound.at(&s!("fire"), self.m.x(), self.m.y() + 1., self.m.z(), 0.7, 1.1);
                    for o in List::copy_all(&self.g.mobs).iter() {
                        if !o.same_as(&me(self)) && !o.dead() && self.g.hostile(b.by.peek(), o.up_to::<Actor>())
                            && o.dist(&me(self)) < 2.8 { o.set_burning(max(o.burning(), 2.5)); }
                    }
                }
            }
            _ => {}
        }
    }
    /// Knocks a fighter off balance.
    pub fn stagger(&self, t: f64) {
        self.set_stun(max(self.stun(), t));
        if !self.f.peek().is_null() {
            self.f.peek().attack.set(Ref::NULL);
            self.f.peek().play(&s!("hurt"), &Style::st().STAGGER, &Motion::st().ALL, max(0.6, 0.75 / t));
            self.f.peek().guard.set(false);
        }
        if !self.q.peek().is_null() {
            self.q.peek().attack.set(-1.);
            self.q.peek().hurt.set(0.);
        }
    }
    pub fn blood(&self) -> i32 {
        match self.kind.get() {
            Kind::BONELING => { 0xffe8dcc0_u32 as i32 }
            Kind::GOLEM => { 0xff9a968e_u32 as i32 }
            Kind::GLOB => { 0xff000000_u32 as i32 | self.tint_a.get() }
            Kind::GRUK => { 0xff8a4a78_u32 as i32 }
            Kind::TROLL => { 0xff4c7a58_u32 as i32 }
            Kind::WEAVER => { 0xff90b85a_u32 as i32 }
            Kind::SKITTER | Kind::QUEEN => { 0xffe0b040_u32 as i32 }
            Kind::WRAITH => { 0xff9adcff_u32 as i32 }
            Kind::GARGOYLE => { 0xff9a968e_u32 as i32 }
            Kind::MIMIC | Kind::COLOSSUS => { 0xffa07a50_u32 as i32 }
            Kind::LICH => { 0xffb89aff_u32 as i32 }
            Kind::SEXTON => { 0xffe8dcc0_u32 as i32 }
            Kind::WAX => { 0xfff0d890_u32 as i32 }
            Kind::TOLLKEEPER => { 0xffc8a058_u32 as i32 }
            _ => { 0xffc03a3a_u32 as i32 }
        }
    }
    pub fn splash(&self, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, n: i32) {
        let c: i32 = self.blood();
        for i in 0..n {
            let s: f64 = 1.2 + self.rnd.next_double() * 3.2;
            self.g.fx.add(Fx::CHUNK, x, y, z, dx * s + self.rnd.next_gaussian() * 0.9, dy * s + 1. + self.rnd.next_double() * 1.8, dz * s
                + self.rnd.next_gaussian() * 0.9, 0.03 + self.rnd.next_double() * 0.05, 0.5 + self.rnd.next_double() * 0.6, c, 0., 11., 0.6);
        }
        self.g.fx.burst(self.g.fx.or(&s!("Blood"), Fx::PUFF), 3, x, y, z, 0.05, 0.7, 0.22, 0.3,
            c & 0xffffff | (if self.g.fx.has(&s!("Blood")) { 0xd0000000_u32 as i32 } else { 0x70000000 }), 0., 0.);
    }
    /// People sound higher or lower by nature.
    pub fn pitch(&self) -> f64 {
        if self.person.peek().is_null() { 1. } else {
            (1. + self.person.peek().voice.get() * 0.12) * (if self.person.peek().child.get() { 1.32 } else { 1. })
        }
    }
    /// Ending of the names of voices.
    pub fn sex(&self) -> Str {
        if !self.person.peek().is_null() && self.person.peek().female.get() { s!("_f") } else { s!("_m") }
    }
    /// Different for everybody, 0 to 6.
    pub fn phase(&self) -> f64 {
        if self.phase.get() < 0. { self.phase.set(((me(self).ref_id() as i32) & 0xffff) as f64 / 65536. * 6.); }
        self.phase.get()
    }
    /// How fast the jaws move in a cry.
    pub fn trill(&self) -> f64 {
        match self.kind.get() {
            Kind::SHEEP => { 26. }
            Kind::HEN | Kind::SKITTER | Kind::GUTTER => { 34. }
            Kind::WOLF | Kind::HOUND => { 17. }
            Kind::COW | Kind::BEAR | Kind::OGRE | Kind::DRAGON | Kind::TROLL => { 7. }
            _ => { 14. }
        }
    }
    /// Its voice, and its mouth moves along.
    pub fn voice(&self, pain: bool) -> Str {
        self.cry.set(max(self.cry.get(), if pain { 0.4 } else { 0.75 }));
        if !pain && self.kind.get() == Kind::WOLF {
            return if self.rnd.next_int_below(3) == 0 { s!("bark") } else if self.rnd.next_int_below(2) == 0 { s!("snarl") } else { s!("growl") };
        }
        if !pain && self.kind.get() == Kind::HOUND { return if self.rnd.next_int_below(3) == 0 { s!("bark") } else { s!("snarl") }; }
        if self.kind.get() == Kind::TOAD { return s!("croak"); }
        if !pain && self.kind.get() == Kind::LYNX { return if self.rnd.next_boolean() { s!("cat") } else { s!("hiss") }; }
        if !pain && self.kind.get() == Kind::GUTTER { return if self.rnd.next_boolean() { s!("chitter") } else { s!("hiss") }; }
        self.voices(pain)
    }
    pub fn voices(&self, pain: bool) -> Str {
        match self.kind.get() {
            Kind::SHEEP => { s!("sheep") }
            Kind::BOAR => { s!("boar") }
            Kind::HEN => { s!("hen") }
            Kind::WOLF => { if pain { s!("yelp") } else { s!("growl") } }
            Kind::GLOB => { s!("blob") }
            Kind::GRUK => { if pain { s!("grukhurt") } else { s!("gruk") } }
            Kind::BONELING => { s!("bones") }
            Kind::GOLEM => { s!("rock") }
            Kind::DEER => { s!("deer") }
            Kind::COW => { s!("cow") }
            Kind::PIG => { s!("pig") }
            Kind::RABBIT => { if pain { s!("squeak") } else { s!("sniff") } }
            Kind::GATOR => { s!("gator") }
            Kind::HORSE => { s!("horse") }
            Kind::DONKEY => { s!("donkey") }
            Kind::CAMEL => { s!("camel") }
            Kind::BEAR => { s!("bear") }
            Kind::CAT => { if pain { s!("yelp") } else { s!("cat") } }
            Kind::OGRE => { s!("ogre") }
            Kind::TROLL => { s!("troll") }
            Kind::BULL => { s!("bull") }
            Kind::MIMIC => { s!("creak") }
            Kind::WEAVER => { s!("hiss") }
            Kind::SKITTER | Kind::QUEEN => { s!("chitter") }
            Kind::WRAITH => { s!("wraith") }
            Kind::GARGOYLE => { s!("rock") }
            Kind::DRAGON => { s!("dragon") }
            Kind::HOUND => { if pain { s!("yelp") } else { s!("howl") } }
            Kind::LYNX => { if pain { s!("yelp") } else { s!("cat") } }
            Kind::BARROW => { s!("boar") }
            Kind::COLOSSUS => { s!("creak") }
            Kind::TOLLKEEPER => { s!("bell") }
            Kind::LICH => { s!("wraith") }
            Kind::HAG => { s!("creak") }
            Kind::SEXTON => { s!("bones") }
            Kind::GUTTER => { if pain { s!("squeak") } else { s!("chitter") } }
            Kind::WAX => { s!("blob") }
            Kind::WIDOW => { s!("chitter") }
            Kind::SALT => { s!("ogre") }
            Kind::TOAD => { s!("blob") }
            Kind::BASILISK => { s!("hiss") }
            Kind::DRAKE => { s!("dragon") }
            Kind::MANTICORE => { s!("cat") }
            Kind::HYDRA => { if pain { s!("hiss") } else { s!("dragon") } }
            Kind::MOON => { s!("flap") }
            Kind::PAL => {
                let mut o: Ref<Mob> = Default::default();
                if me(self).bind_to(&mut o) && !o.kin.peek().is_null() { Kin::voice(o.kin.peek(), pain) } else { s!("sniff") }
            }
            Kind::HERO => { cat!(if pain { s!("oof") } else { s!("shout") }, self.sex()) }
            _ => { cat!(if pain { s!("folkhurt") } else { s!("shout") }, self.sex()) }
        }
    }
    /// A hand that is cut off lets go of its weapon.
    pub fn drop_tool(&self) {
        if !self.tool.peek().is_null() && self.kind.get() != Kind::HERO {
            if Fallen::may(&me(self)) {
                let t: Ref<items::Tool> = self.tool.peek().copy();
                t.used.set((t.uses() as f64 * (0.3 + self.rnd.next_double() * 0.4)) as i32);
                self.g.drop_(&items::Stack::new(&t), self.m.x(), self.m.y() + 1., self.m.z(), 0., 2., 0.);
            }
            self.hold(&Ref::NULL);
        }
    }
    /// Changes the weapon of somebody who has fallen.
    pub fn hold2(&self, t: &Ref<items::Tool>) { self.tool.set(t.clone()); }
    /// Back on their feet after death, whole again.
    pub fn revive(&self, x: f64, y: f64, z: f64) {
        self.set_dead(false);
        self.set_die_age(-1.);
        self.set_rest(9.);
        self.robbed.set(false);
        self.set_hp(self.max());
        self.limps.clear();
        self.set_mask(self.model.peek().rig.peek().all_parts());
        self.set_cuts(0);
        self.set_hurt(0.);
        self.set_hurt_by(99.);
        self.set_burning(self.set_frozen(self.set_stun(self.set_bleeding(self.set_poison(self.set_webbed(0.))))));
        self.pose.set(Pose::new(self.model.peek().rig.peek()));
        if !self.person.peek().is_null() { self.person.peek().into_(self.pose.peek()); }
        self.m.set_x(x);
        self.m.set_y(y);
        self.m.set_z(z);
        self.m.set_vx(self.m.set_vy(self.m.set_vz(0.)));
        self.f.set(Fighter::new(&Ref::NULL));
        self.tool.set(Ref::NULL);
        // whatever was in the hand lies in the grave
        self.hold(&Ref::NULL);
        if !self.soft.peek().is_null() { self.soft.set(Soft::new(self.model.peek().rig.peek())); }
    }
    /// Cuts a part off; it becomes its own limp body.
    pub fn sever(&self, part: i32, b: &Ref<Blow>) -> Ref<Limp> {
        if !self.g.opt.dismember.get() && self.kind.get() != Kind::BONELING && self.kind.get() != Kind::GOLEM { return Ref::NULL; }
        let r: Ref<Rig> = self.model.peek().rig.get();
        let c: Ref<rig::Cut> = r.cut_1(part);
        let mut sub: i32 = r.subtree(part) & self.mask();
        if c.is_null() || self.mask() >> part & 1 == 0 || sub == 0 { return Ref::NULL; }
        let mut src: Ref<Limp> = Ref::NULL;
        if self.dead() {
            for l in self.limps.look() {
                // what the living have lost before is no longer part of them
                if l.mask.get() >> part & 1 != 0 { src = l.clone(); }
            }
        }
        if !src.is_null() { sub &= src.mask.get(); }
        let l: Ref<Limp> = Limp::new();
        l.mask.set(sub);
        l.cuts.set(1_i32 << part);
        l.p.set(Pose::new(&r));
        l.p.peek().like(self.pose.peek());
        let from: Ref<Pose> = if src.is_null() { self.pose.get() } else { src.p.get() };
        l.p.peek().copy(&from);
        for i in 0..2 { l.p.peek().slant.set(i, from.slant[i].clone()); }
        {
            let mut i: i32 = 0;
            while i < r.size() {
                l.p.peek().wq.set(i, from.wq[i].copy());
                l.p.peek().wp.set(i, from.wp[i].copy());
                i += 1;
            }
        }
        l.r.set(Ragdoll::new(l.p.peek(), self.model.peek().scale.get() * self.scale(), sub, &arr![self.m.vx(), self.m.vy(), self.m.vz()], &Ref::NULL));
        let j: Arr<f64> = l.r.peek().joint(c.bone.get());
        let k: f64 = if b.is_null() { 2. } else { 2.4 + b.push.get() * 0.7 };
        l.r.peek().hit(j[0], j[1], j[2], (if b.is_null() { 0. } else { b.dx.get() }) * k + self.rnd.next_gaussian() * 0.6, 2.4 + self.rnd.next_double() * 1.8,
            (if b.is_null() { 0. } else { b.dz.get() }) * k + self.rnd.next_gaussian() * 0.6, 0.35);
        l.spray.set(1.2);
        self.limps.add(l.clone());
        if !src.is_null() {
            src.mask.and(!sub);
            src.cuts.or(1_i32 << part);
            src.r.set(Ragdoll::new(src.p.peek(), self.model.peek().scale.get() * self.scale(), src.mask.get(), &Arr::<f64>::new(3), src.r.peek()));
        } else {
            self.set_mask(self.mask() & !sub);
            self.set_cuts(self.cuts() | 1_i32 << part);
        }
        self.splash(j[0], j[1], j[2], if b.is_null() { 0. } else { b.dx.get() }, 0.6, if b.is_null() { 0. } else { b.dz.get() }, 22);
        self.g.sound.at(&s!("slice"), j[0], j[1], j[2], 1., 1.);
        l
    }
    pub fn die(&self, b: &Ref<Blow>) {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.die_own(b); }
        self.die_own(b)
    }
    /// `die` as `Actor` does it.
    pub fn die_own(&self, b: &Ref<Blow>) {
        if self.g.creative.get() && me(self) == self.g.player.peek().a {
            self.set_hp(self.max());
            return;
        }
        if self.dead() { return; }
        self.set_dead(true);
        self.set_hp(0.);
        self.set_die_age(0.);
        if me(self) == self.g.player.peek().a {
            self.g.marks.fell(&(if b.is_null() { Ref::NULL } else { b.by.get() }));
            self.g.menu.epitaph.set(Epitaph::about(b, &self.rnd));
            self.g.menu.cause.set(Epitaph::by(b));
        }
        if !self.face.peek().is_null() { self.face.peek().set(face::Feel::ASHEN); }
        if !self.f.peek().is_null() { self.f.peek().attack.set(Ref::NULL); }
        if self.kind.get() != Kind::HERO { Fallen::fell(&me(self)); }
        let body: Ref<Limp> = Limp::new();
        body.p.set(self.pose.get());
        // from now on the falling bones lead
        if !self.pose.peek().body.peek().is_null() { self.pose.peek().body.peek().live.set(false); }
        let k: f64 = if b.is_null() { 0. } else { b.push.get() * 0.55 };
        body.r.set(Ragdoll::new(self.pose.peek(), self.model.peek().scale.get() * self.scale(), self.mask(), &arr![self.m.vx() * 0.7, max(self.m.vy(), -8.),
            self.m.vz() * 0.7], &Ref::NULL));
        body.mask.set(self.mask());
        body.cuts.set(self.cuts());
        if !b.is_null() {
            let hx: f64 = if b.at.peek().is_null() { self.m.x() } else { b.at.peek().x.get() };
            let hy: f64 = if b.at.peek().is_null() { self.m.y() + self.m.h() * 0.7 } else { b.at.peek().y.get() };
            let hz: f64 = if b.at.peek().is_null() { self.m.z() } else { b.at.peek().z.get() };
            body.r.peek().hit(hx, hy, hz, b.dx.get() * k + b.dx.get() * 1.2, 1.4 + b.lift.get() * 0.5 + self.rnd.next_double(), b.dz.get() * k
                + b.dz.get() * 1.2, 0.45 * self.m.h());
        }
        self.limps.insert(0, body.clone());
        self.set_mask(0);
        if !b.is_null() && !b.at.peek().is_null() && b.at.peek().part.get() > 0 {
            let p: f64 = b.sever.get() * (if b.heavy.get() { 1.5 } else { 1. }) * (if self.kind.get() == Kind::BONELING { 1.6 } else { 1. });
            self.set_mask(body.mask.get());
            if self.rnd.next_double() < p * 0.55 { self.cut_limp(b.at.peek().part.get(), b); }
            if p > 1.6 && self.rnd.next_double() < 0.5 { self.cut_limp(1 + self.rnd.next_int_below(self.model.peek().rig.peek().cuts.size()), b); }
            self.set_mask(0);
        }
        if self.kind.get() == Kind::BONELING || self.kind.get() == Kind::GOLEM || self.kind.get() == Kind::GARGOYLE {
            self.set_mask(body.mask.get());
            let n: i32 = if self.kind.get() == Kind::BONELING { 2 } else { 5 };
            for i in 0..n { self.cut_limp(1 + self.rnd.next_int_below(self.model.peek().rig.peek().cuts.size()), b); }
            self.set_mask(0);
        }
        let human: bool = self.kind.get() == Kind::HERO || self.kind.get() == Kind::FOLK;
        if self.kind.get() != Kind::HERO || !self.g.voices.yell(&s!("die"), 1.) {
            self.g.sound.at(&(if self.kind.get() == Kind::GOLEM { s!("crumble") } else if human { cat!("die", self.sex()) } else { self.voice(true) }),
                self.m.x(), self.m.y() + 1., self.m.z(), 1., if human { self.pitch() } else { 0.8 });
        }
        let mut y: Ref<Fiend> = Default::default();
        if self.kind.get() != Kind::HERO && !Tame::own(&me(self)) && !(me(self).bind_to(&mut y) && y.young.get()) {
            let teeth: bool = !b.is_null() && b.by.get() == self.g.player.peek().a && !self.g.player.peek().tool().is_null()
                && Materials::st().HANDLES[self.g.player.peek().tool().handle.get()].clone().item == Items::MIMICWOOD;
            let mut mob: Ref<Mob> = Default::default();
            let slots: Arr<i32> = arr![if me(self).bind_to(&mut mob) && (mob.lord() || mob.role() == Dungeon::BOSS || self.kind.get() == Kind::DRAGON
                || self.kind.get() == Kind::QUEEN || self.kind.get() == Kind::LICH) { 99 } else if self.purse() > 0 { 3 } else { 4 }];
            {
                let mut i: i32 = 0;
                while i < self.kind.get().drops.len() {
                    if slots[0] > 0 && self.rnd.next_int_below(100) < self.kind.get().drops[i + 3] {
                        slots.sub(0, 1);
                        let n: i32 = self.kind.get().drops[i + 1] + self.rnd.next_int_below(self.kind.get().drops[i + 2] - self.kind.get().drops[i + 1] + 1);
                        let mut id: i32 = self.kind.get().drops[i];
                        let mut undead: Ref<Mob> = Default::default();
                        if me(self).bind_to(&mut undead) && undead.zombie.get() && id == Items::SHOT { id = Items::FIBER; }
                        if self.burning() > 0. { id = Meat::cook(id); }
                        self.g.drop_(&items::Stack::new_2(id, n), self.m.x(), self.m.y() + self.m.h() * 0.5, self.m.z(), self.rnd.next_gaussian() * 1.2, 3.
                            + self.rnd.next_double() * 1.5, self.rnd.next_gaussian() * 1.2);
                    }
                    i += 4;
                }
            }
            let mut coins: i32 = if self.foe() {
                round(self.purse() as f64 * (if teeth { 1.5 } else { 1. }) * (1. + self.g.player.peek().perks.of(perk::Bonus::PURSE))) as i32
            } else { self.purse() };
            if self.kind.get() == Kind::BONELING { coins = min(5, coins); }
            if coins > 0 {
                self.g.drop_(&items::Stack::new_2(Items::PESO, coins), self.m.x(), self.m.y() + self.m.h() * 0.5, self.m.z(), 0., 3., 0.);
            }
            Loot::fallen(&self.g, &me(self), &{
                let slots = slots.clone();
                let this = me(self);
                fun!(move |s: &Ref<items::Stack>| {
                    if slots.dec(0) > 0 {
                        this.g.drop_(s, this.m.x(), this.m.y() + this.m.h() * 0.5, this.m.z(), this.rnd.next_gaussian(), 3.6, this.rnd.next_gaussian());
                    }
                })
            });
            self.g.killed(&me(self), &(if b.is_null() { Ref::NULL } else { b.by.get() }));
        }
    }
    /// Best rarity on this body, looked up twice a second.
    pub fn shine_of(&self) -> i32 {
        if self.die_age() - self.shine_t.get() > 0.5 {
            self.shine_t.set(self.die_age());
            self.shine.set(max(0, Fallen::best(&me(self))));
            if self.rest() > 9. && self.die_age() < self.rest() - Fallen::AFTER && Fallen::best(&me(self)) < 0 { self.set_rest(self.die_age()
                + Fallen::AFTER); }
        }
        self.shine.get()
    }
    pub fn cut_limp(&self, part: i32, b: &Ref<Blow>) {
        let body: Ref<Limp> = self.limps.get(0);
        let mut at: i32 = -1;
        {
            let mut i: i32 = 0;
            while i < self.limps.size() {
                if self.limps.at(i).mask.get() >> part & 1 != 0 { at = i; }
                i += 1;
            }
        }
        if at < 0 { return; }
        let keep: i32 = self.mask();
        self.set_mask(-1);
        let s: Ref<Limp> = self.sever(part, b);
        self.set_mask(keep);
        if !s.is_null() { self.set_mask(self.mask() & !s.mask.get()); }
    }
    // ------------------------------------------------------------ moving and animating
    /// Steers towards a ground velocity in world axes.
    pub fn steer(&self, tx: f64, tz: f64, accel: f64, dt: f64) {
        let k: f64 = 1. - hpcore::exact::exp(-accel * dt);
        self.m.set_vx(self.m.vx() + (tx - self.m.vx()) * k);
        self.m.set_vz(self.m.vz() + (tz - self.m.vz()) * k);
    }
    /// Sits down on a chair, a bench, a bed or a throne in this cell. False if it is taken.
    pub fn sit(&self, x: i32, y: i32, z: i32, side: i32, high: f64) -> bool {
        if !self.seat.peek().is_null() || self.f.peek().is_null() { return false; }
        for o in self.g.mobs.look() {
            if !o.same_as(&me(self)) && Actor::taken(o.up_to::<Actor>(), x, y, z) { return false; }
        }
        if me(self) != self.g.player.peek().a && Actor::taken(&self.g.player.peek().a, x, y, z) { return false; }
        let dx: f64 = (if side == 0 { -1 } else if side == 1 { 1 } else { 0 }) as f64;
        let dz: f64 = (if side == 2 { -1 } else if side == 3 { 1 } else { 0 }) as f64;
        let on: f64 = if high > 0.6 { 0.5 } else { 0.32 };
        self.seat.set(arr![x as f64 + 0.5 + dx * on, y as f64, z as f64 + 0.5 + dz * on, dx.atan2(dz), high, x as f64, y as f64, z as f64, x as f64 + 0.5
            + dx * 0.95, z as f64 + 0.5 + dz * 0.95]);
        let by: Arr<f64> = Actor::beside_6(&self.g, &self.m, x, y, z, side);
        if !by.is_null() {
            self.seat.peek().set(8, by[0]);
            self.seat.peek().set(9, by[1]);
        }
        self.from.set(arr![self.m.x(), self.m.y(), self.m.z()]);
        self.seat_t.set(0.);
        self.up.set(false);
        true
    }
    /// Where somebody of that size stands before sitting down and after getting up: in front of the seat or, when a table is there, at its side. Null when
    /// there is no room.
    pub fn beside_6(g: &Ref<Game>, m: &Ref<Mover>, x: i32, y: i32, z: i32, side: i32) -> Arr<f64> {
        let dx: i32 = if side == 0 { -1 } else if side == 1 { 1 } else { 0 };
        let dz: i32 = if side == 2 { -1 } else if side == 3 { 1 } else { 0 };
        for d in arr![arr![dx, dz], arr![dz, dx], arr![-dz, -dx], arr![-dx, -dz]].iter() {
            let X: f64 = x as f64 + 0.5 + d[0] as f64 * 0.95;
            let Z: f64 = z as f64 + 0.5 + d[1] as f64 * 0.95;
            if m.free_3(X, y as f64 + 0.06, Z) && g.world.peek().solid_at(X, y as f64 - 0.3, Z) { return arr![X, Z]; }
        }
        Arr::NULL
    }
    pub fn taken(o: &Ref<Actor>, x: i32, y: i32, z: i32) -> bool {
        !o.seat.peek().is_null() && o.seat.peek()[5] == x as f64 && o.seat.peek()[6] == y as f64 && o.seat.peek()[7] == z as f64
    }
    /// Gets up again.
    pub fn stand(&self) {
        if !self.seat.peek().is_null() && !self.up.get() {
            self.up.set(true);
            self.from.set(arr![self.seat.peek()[8], self.seat.peek()[1] + 0.02, self.seat.peek()[9]]);
            if self.g.world.peek().solid_at(self.seat.peek()[8], self.seat.peek()[1] + 0.5, self.seat.peek()[9])
                || self.g.world.peek().solid_at(self.seat.peek()[8], self.seat.peek()[1] + 1.4, self.seat.peek()[9]) {
                self.from.set(arr![self.seat.peek()[0], self.seat.peek()[1] + self.seat.peek()[4] + 0.05, self.seat.peek()[2]]);
            }
        }
    }
    pub fn sitting(&self) -> bool { !self.seat.peek().is_null() && !self.up.get() }
    pub fn seated(&self, dt: f64) {
        self.seat_t.set(max(0., min(1., self.seat_t.get() + (if self.up.get() { -dt } else { dt }) / 0.55)));
        let k: f64 = Motion::ss(0., 1., self.seat_t.get());
        self.m.set_x(self.from.peek()[0] + (self.seat.peek()[0] - self.from.peek()[0]) * k);
        self.m.set_y(self.from.peek()[1] + (self.seat.peek()[1] - self.from.peek()[1]) * k);
        self.m.set_z(self.from.peek()[2] + (self.seat.peek()[2] - self.from.peek()[2]) * k);
        self.m.set_vx(self.m.set_vy(self.m.set_vz(0.)));
        self.m.set_fell(0.);
        self.m.set_ground(true);
        self.set_yaw(Actor::wrap(self.yaw() + Actor::wrap(self.seat.peek()[3] - self.yaw()) * (1. - (-dt * 14.).exp())));
        self.f.peek().travel.seat.set(k);
        self.f.peek().travel.seat_y.set(self.seat.peek()[4] / (self.model.peek().scale.get() * self.scale()));
        if self.up.get() && self.seat_t.get() <= 0. || self.dead() {
            self.seat.set(Arr::NULL);
            self.f.peek().travel.seat.set(0.);
        }
    }
    pub fn physics(&self, dt: f64, gravity: f64) {
        if !self.seat.peek().is_null() {
            self.seated(dt);
            return;
        }
        let was: bool = self.m.ground();
        self.m.move_(dt, gravity, 38.);
        self.fallen(was, dt);
    }
    /// What becomes of somebody who has moved.
    pub fn fallen(&self, was: bool, dt: f64) {
        if self.m.ground() && !was && self.m.fell() < -5. { self.landed(-self.m.fell()); }
        if self.m.lava() && self.age() % 0.5 < dt {
            let b: Ref<Blow> = Blow::new();
            b.why.set(s!("LAVA"));
            b.damage.set(3.);
            b.push.set(0.);
            b.gem.set(2);
            self.take(&b);
        }
        if self.m.y() < -20. { self.m.set_y(200.); }
    }
    pub fn landed(&self, v: f64) {
        if !self.f.peek().is_null() { self.f.peek().travel.landing.set(min(1., v / 14.)); }
        self.g.fx.burst(Fx::PUFF, 6, self.m.x(), self.m.y() + 0.05, self.m.z(), 0.2, 1.2, 0.3, 0.5, 0x80d8ccb0_u32 as i32, 0., 0.);
        self.g.sound.at(&s!("land"), self.m.x(), self.m.y(), self.m.z(), min(1., v / 14.), 1.);
        if me(self) == self.g.player.peek().a {
            self.g.player.peek().perks.landed(v);
            self.g.magic.landing(&me(self), v);
        }
        if v > 14. && self.m.wet() < 0.3 {
            let b: Ref<Blow> = Blow::new();
            b.why.set(s!("FALL"));
            b.damage.set((v - 14.) * 1.1 * (if me(self) == self.g.player.peek().a { self.g.player.peek().soft() } else { 1. }));
            b.push.set(0.);
            self.take(&b);
        }
        self.squash_v.sub(v * 0.5);
    }
    pub fn under_2(&self, x: f64, z: f64) -> f64 {
        if self.rise() != 0. || Blocks::st().CUBIC.get() {
            let t: f64 = self.top(x, z);
            if t != 0. || self.rise() != 0. { return max(-0.42, min(0.5, t - self.rise())); }
        }
        let mut lo: f64 = self.m.y() - 0.5;
        let mut hi: f64 = self.m.y() + 0.5;
        if !self.g.world.peek().solid_at(x, lo, z) { return f64::NAN; }
        for i in 0..6 {
            let c: f64 = (lo + hi) / 2.;
            if self.g.world.peek().solid_at(x, c, z) { lo = c; } else { hi = c; }
        }
        hi - self.m.y()
    }
    /// On terraced ground a body steps up a whole block at once. What is drawn climbs evenly: this is how far it is away from the feet of m.
    pub fn rise(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 44) }
    pub fn rise_1(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 44, v) }
    pub fn appear(&self, dt: f64) {
        let d: f64 = self.m.y() - self.last_y.get();
        self.last_y.set(self.m.y());
        if !Blocks::st().CUBIC.get() || !(d.abs() < 1.4) {
            self.rise_1(0.);
            return;
        }
        if !self.m.ground() {
            self.rise_1(self.rise() * (-dt * 9.).exp());
            return;
        }
        if d.abs() > 0.3 { self.rise_1(self.rise() - d); }
        let sp: f64 = hypot(self.m.vx(), self.m.vz());
        let mut to: f64 = 0.;
        if sp > 0.4 {
            let k: f64 = max(0.5, self.m.w() + 0.15);
            let ux: f64 = self.m.vx() / sp;
            let uz: f64 = self.m.vz() / sp;
            for i in -2_i32..3 {
                if i != 0 {
                    let a: f64 = (i.abs() as f64 - 0.5) / 2. * k * signum(i as f32) as f64 * 1.33;
                    let h: f64 = self.top(self.m.x() + ux * a, self.m.z() + uz * a);
                    to += h / 4.;
                }
            }
            to *= min(1., (sp - 0.4) / 1.2);
        }
        self.rise_1(self.rise() + (to - self.rise()) * (1. - (-dt * (if sp > 0.4 { 16 } else { 11 }) as f64).exp()));
        if self.rise().abs() < 0.002 { self.rise_1(0.); }
    }
    /// Ground at a place next to the body, up to one step higher or lower than its feet.
    pub fn top(&self, x: f64, z: f64) -> f64 {
        let bx: i32 = x.floor() as i32;
        let bz: i32 = z.floor() as i32;
        let by: i32 = (self.m.y() + 0.02).floor() as i32;
        if !Blocks::smooth(self.g.world.peek().get(bx, by, bz)) && Blocks::boxes(self.g.world.peek().get(bx, by, bz)).len() > 0 { return 0.; }
        if self.g.world.peek().solid_at(x, by as f64 + 1.5, z) { return 0.; }
        if self.g.world.peek().solid_at(x, by as f64 + 0.5, z) { return (by + 1) as f64 - self.m.y(); }
        if self.g.world.peek().solid_at(x, by as f64 - 0.5, z) { return by as f64 - self.m.y(); }
        if self.g.world.peek().solid_at(x, by as f64 - 1.5, z) { (by - 1) as f64 - self.m.y() } else { 0. }
    }
    /// Wounds, poison, fire, dizziness and frost. harm.rs does the same: change both.
    pub fn ails(&self, dt: f64) {
        if self.bleeding() > 0. {
            self.set_bleeding(self.bleeding() - dt);
            if self.rnd.next_double() < dt * 9. { self.shows(1, self.rnd.next_gaussian(), self.rnd.next_gaussian(), 0.); }
            if self.bleeding() as i32 != (self.bleeding() + dt) as i32 {
                self.ail(&s!("BLEED"), 1.);
                if self.dead() { return; }
            }
        }
        if self.webbed() > 0. { self.set_webbed(self.webbed() - dt); }
        if self.poison() > 0. {
            self.set_poison(self.poison() - dt);
            if self.rnd.next_double() < dt * 10. { self.shows(3, self.rnd.next_gaussian(), self.rnd.next_double(), self.rnd.next_gaussian()); }
            if self.poison() as i32 != (self.poison() + dt) as i32 {
                self.ail(&s!("POISON"), 1. + self.max() * 0.006);
                if self.dead() { return; }
            }
        }
        if self.burning() > 0. {
            self.set_burning(self.burning() - dt);
            if self.rnd.next_double() < dt * (if self.g.fx.has(&s!("Fire")) { 16 } else { 30 }) as f64 { self.shows(5, self.rnd.next_gaussian(),
                self.rnd.next_double(), self.rnd.next_gaussian()); }
            if (self.burning() * 2.) as i32 != ((self.burning() + dt) * 2.) as i32 {
                self.ail(&s!("FIRE"), 1.2);
                if self.dead() { return; }
            }
            if self.m.wet() > 0.3 { self.set_burning(0.); }
        }
        if self.stun() > 0.35 && !self.dead() && self.g.fx.has(&s!("Stun")) && self.rnd.next_double() < dt * 7. { self.shows(7, self.rnd.next_double(), 0.,
            0.); }
        if self.frozen() > 0. {
            self.set_frozen(self.frozen() - dt);
            if self.rnd.next_double() < dt * 14. { self.shows(8, self.rnd.next_gaussian(), self.rnd.next_double(), self.rnd.next_gaussian()); }
        }
    }
    pub fn ail(&self, why: &Str, damage: f64) {
        let b: Ref<Blow> = Blow::new();
        b.why.set(why.clone());
        b.damage.set(damage);
        b.push.set(0.);
        b.dy.set(1.);
        self.take(&b);
    }
    /// What is to be seen of it.
    pub fn shows(&self, what: i32, a: f64, b: f64, c: f64) {
        let x: f64 = self.m.x() + a * self.m.w() * 0.6;
        let y: f64 = self.m.y() + b * self.m.h();
        let z: f64 = self.m.z() + c * self.m.w() * 0.6;
        match what {
            1 => {
                self.g.fx.add(Fx::CHUNK, self.m.x(), self.m.y() + self.m.h() * 0.55, self.m.z(), a * 0.5, 0.4, b * 0.5, 0.035, 0.6, self.blood(), 0., 11., 0.6);
            }
            3 => {
                self.g.fx.add(self.g.fx.or(&s!("Poison"), Fx::STAR), x, y, z, 0., 0.5, 0., 0.09, 0.7, 0xffa0e050_u32 as i32, 2., -0.3, 1.);
            }
            5 => {
                self.g.fx.add(self.g.fx.or(&s!("Fire"), Fx::SPARK), x, y, z, 0., 1.5, 0., 0.12, 0.5, 0xffffa040_u32 as i32, 3., -1., 1.);
            }
            7 => {
                let q: f64 = a * 6.283;
                let w: f64 = self.m.w() * 0.7 + 0.12;
                self.g.fx.add(self.g.fx.or(&s!("Stun"), Fx::STAR), self.m.x() + q.sin() * w, self.m.y() + self.m.h() + 0.12, self.m.z() + q.cos() * w,
                    q.cos() * 0.8, 0.05, -q.sin() * 0.8, 0.09, 0.6, 0xffffe070_u32 as i32, 4., 0., 0.);
            }
            _ => {
                self.g.fx.add(self.g.fx.or(&s!("Frost"), Fx::STAR), self.m.x() + a * self.m.w(), y, self.m.z() + c * self.m.w(), 0., -0.3, 0., 0.08, 0.7,
                    0xffb0e4ff_u32 as i32, 2., 0., 1.);
            }
        }
    }
    pub fn animate(&self, mut dt: f64) {
        self.set_age(self.age() + dt);
        self.set_hurt(max(0., self.hurt() - dt * 5.));
        self.set_hurt_by(self.hurt_by() + dt);
        let sc: f64 = self.model.peek().scale.get() * self.scale();
        if self.dead() {
            self.set_die_age(self.die_age() + dt);
            if !self.f.peek().is_null() && self.die_age() < 3. {
                self.fingers.peek().held.set(0, if !self.tool.peek().is_null() { Fingers::around(&Fingers::st().GRIP,
                    self.pose.peek().thick[0]) } else { Arr::NULL });
                self.fingers.peek().held.set(1, Arr::NULL);
                self.fingers.peek().update(self.pose.peek(), &Actor::st().LIMP, dt, sc);
            }
            for l in self.limps.look() {
                l.r.peek().update(dt, &Fun::of(std::sync::Arc::new(self.g.space.peek().clone())));
                l.r.peek().apply(l.p.peek());
                if l.p.get() == self.pose.get() && l.r.peek().quiet.get() < 1.5 && self.dist(&self.g.player.peek().a) < 24. { self.flesh(self.pose.peek(), sc,
                    dt); }
                l.spray.sub(dt);
                if l.r.peek().impact.get() > 4. {
                    self.g.sound.at(&s!("thud"), l.r.peek().centre()[0], l.r.peek().centre()[1], l.r.peek().centre()[2], min(0.7,
                        l.r.peek().impact.get() / 14.), 0.8 + self.rnd.next_double() * 0.4);
                }
                if l.spray.get() > 0. && l.cuts.get() != 0 && self.kind.get() != Kind::BONELING && self.kind.get() != Kind::GOLEM {
                    for c in 1..31 {
                        if l.cuts.get() >> c & 1 != 0 {
                            let j: Arr<f64> = l.r.peek().joint(self.model.peek().rig.peek().cut_1(c).bone.get());
                            if !j.is_null() && self.rnd.next_double() < dt * 40. {
                                self.g.fx.add(Fx::CHUNK, j[0], j[1], j[2], self.rnd.next_gaussian() * 0.5, 0.8 + self.rnd.next_double(),
                                    self.rnd.next_gaussian() * 0.5, 0.04, 0.6, self.blood(), 0., 11., 0.5);
                            }
                        }
                    }
                }
            }
            if self.rest() > 9. && self.die_age() > 2. && self.die_age() < self.rest() && self.rnd.next_double() < dt * (0.8 + 1.1 * self.shine_of() as f64)
                && self.dist(&self.g.player.peek().a) < 28. {
                let c: Arr<f64> = self.limps.at(0).r.peek().centre();
                let o: i32 = self.shine_of();
                self.g.fx.add(Fx::STAR, c[0] + self.rnd.next_gaussian() * 0.28, c[1] + 0.08 + self.rnd.next_double() * 0.25, c[2]
                    + self.rnd.next_gaussian() * 0.28, 0., 0.22 + 0.06 * o as f64, 0., 0.045 + 0.016 * o as f64, 1.3,
                    0xff000000_u32 as i32 | (if o == 0 { 0xfff0d0 } else { Rarity::at(o).color.get() }), 2.2 + o as f64, -0.05, 1.);
            }
            if self.die_age() > self.rest() && self.die_age() < self.rest() + 2. && self.rnd.next_double() < dt * 30. {
                let l: Ref<Limp> = self.limps.get(self.rnd.next_int_below(self.limps.size()));
                let c: Arr<f64> = l.r.peek().centre();
                self.g.fx.add(Fx::SPARK, c[0] + self.rnd.next_gaussian() * 0.3, c[1] + self.rnd.next_double() * 0.3, c[2] + self.rnd.next_gaussian() * 0.3, 0.,
                    0.8, 0., 0.06, 1.2, 0xffb8f0ff_u32 as i32, 2.5, -0.6, 1.);
            }
            return;
        }
        for l in self.limps.look() {
            l.r.peek().update(dt, &Fun::of(std::sync::Arc::new(self.g.space.peek().clone())));
            l.r.peek().apply(l.p.peek());
            l.spray.sub(dt);
        }
        self.limps.remove_if(|l: &Ref<Limp>| l.r.peek().age.get() > 14.);
        if (self.bleeding() > 0. || self.webbed() > 0. || self.poison() > 0. || self.burning() > 0. || self.stun() > 0.35 || self.frozen() > 0.)
            && !self.g.minds.ails(&me(self), dt) { self.ails(dt); }
        if self.dead() { return; }
        let d: f64 = (Actor::sq(self.m.x() - self.g.cam.x.get()) + Actor::sq(self.m.y() - self.g.cam.y.get())
            + Actor::sq(self.m.z() - self.g.cam.z.get())).sqrt();
        let near: bool = d < 34.;
        self.appear(dt);
        let fx: f64 = self.yaw().sin();
        let fz: f64 = self.yaw().cos();
        let fw: f64 = self.m.vx() * fx + self.m.vz() * fz;
        let lf: f64 = self.m.vx() * fz - self.m.vz() * fx;
        let mut z: Ref<Mob> = Default::default();
        let mut fq: Arr<f64> = Q::axis(0., 1., 0., if me(self).bind_to(&mut z) && z.lizard() >= 0 { self.yaw() + Lizard::whirl(&z) } else { self.yaw() });
        let mut z: Ref<Fiend> = Default::default();
        let slow: f64 = if me(self).bind_to(&mut z) && z.stone.get() { 0. } else if self.frozen() > 0. { 0.45 } else { 1. };
        dt *= slow;
        if !self.f.peek().is_null() {
            self.f.peek().shield.set(!self.worn[wear::Slot::SHIELD.ordinal()].clone().is_null() && self.mask() >> 3 & 1 != 0);
            let t: Ref<motion::Travel> = self.f.peek().travel.clone();
            t.steady.set(self.kind.get() == Kind::HERO);
            let stride_scale: f64 = if t.steady.get() && !t.swim.get() && !t.climb.get() && !t.glide.get() { sc } else { self.size() };
            t.left.set(lf / stride_scale);
            t.forward.set(fw / stride_scale);
            t.vy.set(self.m.vy());
            t.ground.set(self.m.ground() || self.m.vy() > -1.2 && self.ground_t.get() < 0.12);
            self.ground_t.set(if self.m.ground() { 0. } else { self.ground_t.get() + dt });
            if d < 45. { self.faces(dt); }
            let mut c: Arr<f64> = self.alive(&self.f.peek().update(dt, if self.kind.get() == Kind::HERO { self.g.player.peek().sprinting.get()
                && fw > 4.8 } else { fw > 3.6 * self.size() }, !self.m.ground() && self.ground_t.get() > 0.12 && !t.swim.get() && !t.climb.get()),
                if !self.f.peek().attack.peek().is_null() || t.swim.get() { 0.25 } else { 1. });
            let riding: bool = self.kind.get() == Kind::HERO && !self.g.player.peek().is_null() && me(self) == self.g.player.peek().a
                && self.g.player.peek().riding.mounted();
            let mut o: Ref<Mob> = Default::default();
            let sleeper: Ref<Folk> = if me(self).bind_to(&mut o) && !o.life.peek().is_null() && o.life.peek().reclining() { o.life.get() } else { Ref::NULL };
            c = if !sleeper.is_null() { Motion::rest() } else if riding { self.g.player.peek().riding.pose() } else { Wild::stand(&me(self), &c) };
            self.last_chan.set(c.clone());
            let mut lift: Arr<f64> = Arr::NULL;
            if sleeper.is_null() && !riding && near && self.m.ground() && c[Motion::HPIT].abs() < 1.4 && c[Motion::TUCK] < 0.1 {
                let k: f64 = self.model.peek().rig.peek().get(self.model.peek().rig.peek().id(&s!("legL"))).y.get() / 0.90 * sc;
                lift = self.f.peek().lift.clone();
                for i in 0..2 {
                    let px: f64 = (if i == 0 { 0.1 + c[Motion::FLX] } else { -0.1 + c[Motion::FRX] }) * k;
                    let pz: f64 = (if i == 0 { c[Motion::FLZ] } else { c[Motion::FRZ] }) * k + 0.03;
                    let mut u: f64 = self.under_2(self.m.x() + px * fz + pz * fx, self.m.z() - px * fx + pz * fz);
                    if u.is_nan() { u = -0.; }
                    lift.add(i, (u / sc - lift[i]) * min(1., dt * 18.));
                }
            }
            self.thick(&self.pose.get());
            let new: bool = Avatar::begin(self, &self.pose.get());
            Motion::solve(self.pose.peek(), &c, self.support(), &lift, &(if self.f.peek().weapon.peek().kind.get().gun() { Actor::st().DOWN.clone() } else if self.f.peek().live() || !self.f.peek().attack.peek().is_null() { self.f.peek().edge.clone() } else { Arr::NULL }));
            let mut z: Ref<Fiend> = Default::default();
            if me(self).bind_to(&mut z) { z.limbs(dt); }
            self.f.peek().travel.full.set(!self.tool.peek().is_null() && self.mask() >> 5 & 1 != 0);
            self.grasp(self.fingers.peek(), self.f.peek(), self.pose.peek(), &c, self.f.peek().travel.full.get());
            self.fingers.peek().update(self.pose.peek(), &c, if d < 60. { dt } else { 0. }, sc);
            Wild::live(&me(self), dt);
            if !sleeper.is_null() { sleeper.lie(sc, dt); } else { self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), &fq, sc); }
            if new { Avatar::world(self, &self.pose.get(), &self.f.get(), dt, [self.m.x(), self.m.y() + self.rise(), self.m.z()], &fq, sc, &lift, false); }
        } else if !self.q.peek().is_null() {
            self.q.peek().speed.set(hypot(self.m.vx(), self.m.vz()) / sc);
            self.q.peek().air.set(if self.m.ground() { 0. } else { min(1., self.q.peek().air.get() + dt * 6.) });
            if self.q.peek().attack.get() >= 0. {
                self.q.peek().attack.add(dt);
                if self.q.peek().attack.get() > 0.95 { self.q.peek().attack.set(-1.); }
            }
            if self.q.peek().hurt.get() >= 0. {
                self.q.peek().hurt.add(dt);
                if self.q.peek().hurt.get() > 0.35 { self.q.peek().hurt.set(-1.); }
            }
            if near && self.m.ground() {
                let k: Ref<Quad> = self.model.peek().quad.get();
                for i in 0..4 {
                    let px: f64 = (if i % 2 == 0 { k.width.get() } else { -k.width.get() }) * sc;
                    let pz: f64 = (if i > 1 { k.len.get() / 2. } else { -k.len.get() / 2. }) * sc;
                    let mut u: f64 = self.under_2(self.m.x() + px * fz + pz * fx, self.m.z() - px * fx + pz * fz);
                    if u.is_nan() { u = 0.; }
                    self.q.peek().lift.add(i, (u / sc - self.q.peek().lift[i]) * min(1., dt * 14.));
                }
            }
            Wild::bear(&me(self), self.q.peek(), dt);
            self.model.peek().quad.peek().pose(self.pose.peek(), self.q.peek(), dt);
            if self.q.peek().spin.get() != 0. { fq = Q::axis(0., 1., 0., self.yaw() + self.q.peek().spin.get()); }
            let mut z: Ref<Fiend> = Default::default();
            if me(self).bind_to(&mut z) { z.limbs(dt); }
            Wild::live(&me(self), dt);
            self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), &fq, sc);
        } else if !self.model.peek().crawl.peek().is_null() { self.crawl(dt, near, &fq, sc, fx, fz); } else if self.kind.get() == Kind::MIMIC
            || self.kind.get() == Kind::MOON {
            me(self).down_to::<Fiend>().limbs(dt);
            Wild::live(&me(self), dt);
            self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), &fq, sc);
        } else if self.model.peek().rig.peek().find(&s!("flapL")) >= 0 {
            Kin::flutter(&me(self), dt);
            Wild::live(&me(self), dt);
            self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), &fq, sc);
        } else if self.kind.get() == Kind::HEN || self.kind.get() == Kind::PAL { self.hen(dt, &fq, sc); } else { self.glob(dt, &fq, sc); }
        if !self.soft.peek().is_null() {
            self.soft.peek().over(if !self.worn[wear::Slot::CLOAK.ordinal()].clone().is_null() { 0.034 } else { 0. });
            if d < 45. {
                self.soft.get().update(&self.pose.get(), sc, dt, self.g.sky.wind_dir.get().cos() * self.g.sky.wind.get() as f64 * 2.2,
                    self.g.sky.wind_dir.get().sin() * self.g.sky.wind.get() as f64 * 2.2);
            }
        }
        if d < 30. { self.flesh(self.pose.peek(), sc, dt); } else if !self.flesh.peek().is_null() && !self.pose.peek().sway.peek().is_null() {
            self.pose.peek().sway.set(Arr::NULL);
            self.pose.peek().swell.set(Arr::NULL);
            self.flesh.peek().reset();
        }
        if !self.f.peek().is_null() { self.weapon_points(dt, &fq, sc); }
    }
    pub fn support(&self) -> f64 {
        if self.tool.peek().is_null() { self.f.peek().weapon.peek().kind.get().grip.get() } else { Grips::support(self.tool.peek()) }
    }
    /// Tells the hands how thick the handle in them is.
    pub fn thick(&self, p: &Ref<Pose>) {
        let factor: f64 = self.size() / (self.model.peek().scale.get() * self.scale() * self.model.peek().rig.peek().hand.get());
        p.thick.set(0, if self.tool.peek().is_null() { Pose::THIN } else { self.g.gear.tool(&self.tool.get()).thick() * factor });
        p.thick.set(1, if self.second.peek().is_null() { p.thick[0] } else { self.g.gear.tool(&self.second.get()).thick() * factor });
        if self.tool.peek().is_null() && self.kind.get() == Kind::HERO && me(self) == self.g.player.peek().a && !self.g.player.peek().held().is_null()
            && self.g.player.peek().held().id.get() == Items::BOW {
            p.thick.set(0, Bow::GRIP / (self.model.peek().scale.get() * self.scale() * self.model.peek().rig.peek().hand.get()));
        }
    }
    /// What the hands hold decides how they close; free hands do what the body wants.
    pub fn grasp(&self, h: &Ref<Fingers>, f: &Ref<Fighter>, p: &Ref<Pose>, c: &Arr<f64>, armed: bool) {
        for i in 0..2 {
            let s: Arr<f64> = f.hand(i, armed, c[Motion::LON]);
            h.held.set(i, if s.is_null() || !armed { s.clone() } else { Fingers::around(&s, p.thick[i]) });
        }
        if h.held[0].is_null() && self.kind.get() == Kind::HERO && me(self) == self.g.player.peek().a && !f.travel.climb.get() && !f.travel.swim.get()
            && !f.travel.glide.get() && !self.g.build.on.get() {
            let s: Ref<items::Stack> = self.g.player.peek().held();
            if !s.is_null() && s.tool.peek().is_null() && !f.playing(&s!("place")) && !f.playing(&s!("eat")) {
                h.held.set(0, if s.id.get() == Items::BOW { Fingers::around(&Fingers::st().GRIP, p.thick[0]) } else { Fingers::st().HOLD.clone() });
            }
        }
    }
    /// Many legs, each on its own piece of ground.
    pub fn crawl(&self, dt: f64, near: bool, fq: &Arr<f64>, sc: f64, fx: f64, fz: f64) {
        let k: Ref<Crawler> = self.model.peek().crawl.get();
        self.c.peek().speed.set(hypot(self.m.vx(), self.m.vz()) / sc);
        if near && self.m.ground() {
            {
                let mut i: i32 = 0;
                while i < k.pairs.get() {
                    for s in 0..2 {
                        let e: Arr<f64> = k.foot(i);
                        let px: f64 = (if s == 0 { e[0] } else { -e[0] }) * sc;
                        let pz: f64 = e[2] * sc;
                        let mut u: f64 = self.under_2(self.m.x() + px * fz + pz * fx, self.m.z() - px * fx + pz * fz);
                        if u.is_nan() { u = -0.2; }
                        self.c.peek().lift.add(i * 2 + s, (u / sc - self.c.peek().lift[i * 2 + s]) * min(1., dt * 14.));
                    }
                    i += 1;
                }
            }
        }
        k.pose(self.pose.peek(), self.c.peek(), dt);
        Wild::live(&me(self), dt);
        self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), fq, sc);
    }
    pub fn hen(&self, dt: f64, fq: &Arr<f64>, sc: f64) {
        let v: f64 = hypot(self.m.vx(), self.m.vz()) / sc;
        let t: f64 = self.age() + self.rnd(3);
        self.wing.set(self.wing.get() + ((if self.m.ground() { if self.hurt_by() < 1.5
            || v > 2.4 { 1 } else { 0 } } else { 1 }) as f64 - self.wing.get()) * min(1., dt * 10.));
        self.hop.add(v * dt * 5.2);
        let w: f64 = (self.hop.get() * 1.7).sin();
        let on: f64 = min(1., v * 2.);
        self.peck.set(if v < 0.1 && (t * 0.7).sin() > 0.55 { min(1., self.peck.get() + dt * 5.) } else { max(0., self.peck.get() - dt * 5.) });
        self.pose.peek().clear();
        self.pose.peek().root.set(1, w.abs() * 0.012 * on - self.peck.get() * 0.02);
        self.pose.peek().set(&s!("hips"), self.peck.get() * 0.55 + 0.05 * on, 0., w * 0.10 * on);
        let bob: f64 = (self.hop.get() * 3.4).sin() * 0.16 * on;
        self.pose.peek().set(&s!("neck"), bob + self.peck.get() * (0.9 + (t * 16.).sin() * 0.18), (t * 1.3).sin() * 0.5 * (1. - on) * (1. - self.peck.get()),
            0.);
        self.pose.peek().set(&s!("head"), -bob * 0.8, signum((t * 2.1).sin()) * 0.4 * (1. - self.peck.get()), 0.);
        self.pose.peek().set(&s!("legL"), w * 0.75 * on, 0., 0.);
        self.pose.peek().set(&s!("legR"), -w * 0.75 * on, 0., 0.);
        let fl: f64 = self.wing.get() * (0.8 + (self.age() * 34.).sin() * 0.7);
        self.pose.peek().set(&s!("wingL"), 0., 0., fl);
        self.pose.peek().set(&s!("wingR"), 0., 0., -fl);
        Wild::live(&me(self), dt);
        self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), fq, sc);
    }
    pub fn rnd(&self, k: i32) -> f64 { (me(self).hash_code() >> k * 4 & 255) as f64 * 0.07 }
    pub fn glob(&self, dt: f64, fq: &Arr<f64>, sc: f64) {
        if self.pose.peek().stretch.peek().is_null() {
            self.pose.peek().stretch.set(grid![f64; self.pose.peek().q.len(), 3]);
        }
        let mut tg: f64 = if self.m.ground() { 1. + (self.age() * 2.6 + self.rnd(2)).sin() * 0.05 } else { 1. + max(-0.25, min(0.35, self.m.vy() * 0.05)) };
        if self.want_hop() > 0. { tg = 1. - self.want_hop() * 0.4; }
        self.squash_v.add(((tg - self.squash.get()) * 190. - self.squash_v.get() * 11.) * dt);
        self.squash.add(self.squash_v.get() * dt);
        self.squash.set(max(0.5, min(1.6, self.squash.get())));
        let wd: f64 = 1. / self.squash.get().sqrt();
        self.pose.peek().clear();
        let wob: f64 = (self.age() * 3.1 + self.rnd(1)).sin() * 0.05;
        self.pose.peek().set(&s!("mid"), -self.m.vy() * 0.01, 0., wob);
        self.pose.peek().set(&s!("top"), (self.age() * 2.3).sin() * 0.08, 0., wob * 2.);
        Wild::live(&me(self), dt);
        self.pose.peek().ease(dt).solve(self.m.x(), self.m.y() + self.rise(), self.m.z(), fq, sc);
        for i in 0..3 {
            self.pose.peek().stretch.peek()[i].clone().set(0, self.pose.peek().stretch.peek()[i].put(2, wd));
            self.pose.peek().stretch.peek()[i].set(1, self.squash.get());
            self.pose.peek().wp[i].clone().set(1, self.m.y() + (self.pose.peek().wp[i][1] - self.m.y()) * self.squash.get());
        }
    }
    pub fn want_hop(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 45) }
    pub fn set_want_hop(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 45, v) }
    /// World positions of the weapon's striking part, the muzzle, and the glowing trail behind a swing.
    pub fn weapon_points(&self, dt: f64, fq: &Arr<f64>, sc: f64) {
        let r: Ref<Rig> = self.model.peek().rig.get();
        let at: Ref<Attack> = self.f.peek().attack.get();
        let s: Arr<Arr<f64>> = self.strike(sc);
        self.a1.copy_to(0, &self.a0, 0, 3);
        self.b1.copy_to(0, &self.b0, 0, 3);
        s[0].clone().copy_to(0, &self.a1, 0, 3);
        s[1].clone().copy_to(0, &self.b1, 0, 3);
        if !self.had.get() {
            self.a1.copy_to(0, &self.a0, 0, 3);
            self.b1.copy_to(0, &self.b0, 0, 3);
            self.had.set(true);
        }
        let loc: Arr<f64> = Q::rot(&Q::inv(fq), self.b1[0] - self.m.x(), self.b1[1] - self.m.y(), self.b1[2] - self.m.z());
        self.f.peek().track_edge(&loc, dt);
        let cuts0: bool = !at.is_null() && at.live(self.f.peek().time.get());
        if self.swung.get() && !cuts0 { self.sweep(); }
        self.swung.set(cuts0);
        for i in (0..=self.trail.size() - 1).rev() {
            self.trail.at(i).sub(6, dt * 5.5);
            if self.trail.at(i)[6] <= 0. { self.trail.remove_at(i); }
        }
        if !at.is_null() && at.live(self.f.peek().time.get()) || !at.is_null() && self.f.peek().time.get() > at.from.get() - 0.04
            && self.f.peek().time.get() < at.to.get() + 0.03 {
            let w: f64 = if at.limb.get() == attack::Limb::WEAPON || at.limb.get() == attack::Limb::OFFHAND { 0.45 } else { 0. };
            if !self.tool.peek().is_null() && self.tool.peek().type_.get() == items::Type::FLAIL && !self.flail.peek().is_null() && self.eyes.peek().is_null() {
                let q: Arr<f64> = self.flail.peek().ball();
                let h: Arr<f64> = self.grip(0, sc);
                let l: f64 = ((q[0] - h[0]) * (q[0] - h[0]) + (q[1] - h[1]) * (q[1] - h[1]) + (q[2] - h[2]) * (q[2] - h[2])).sqrt() + 1e-6;
                let i0: f64 = 1. - 0.10 * self.size() / l;
                let i1: f64 = 1. + 0.13 * self.size() / l;
                self.trail.add(arr![h[0] + (q[0] - h[0]) * i0, h[1] + (q[1] - h[1]) * i0, h[2] + (q[2] - h[2]) * i0, h[0] + (q[0] - h[0]) * i1, h[1]
                    + (q[1] - h[1]) * i1, h[2] + (q[2] - h[2]) * i1, 1.]);
            } else {
                self.trail.add(arr![self.a1[0] + (self.b1[0] - self.a1[0]) * w, self.a1[1] + (self.b1[1] - self.a1[1]) * w, self.a1[2]
                    + (self.b1[2] - self.a1[2]) * w, self.b1[0], self.b1[1], self.b1[2], 1.]);
            }
        }
        if self.f.peek().weapon.peek().kind.get().gun() && !self.tool.peek().is_null() {
            let l: Ref<gear::Look> = self.g.gear.tool(&self.tool.get());
            let p: Arr<f64> = self.grip(0, sc);
            let o: Arr<f64> = Q::rot(&self.pose.peek().held(0), 0., l.muzzle_y.get() * self.size(), l.muzzle_z.get() * self.size());
            for i in 0..3 { self.muzzle.set(i, p[i] + o[i]); }
        }
    }
    /// Where a hand is; for the hero in first person where the own arm seems to be.
    pub fn hand(&self, side: i32, sc: f64) -> Arr<f64> {
        if !self.eyes.peek().is_null() { self.eyes.peek().hand(side) } else { self.grip(side, sc) }
    }
    pub fn grip(&self, side: i32, sc: f64) -> Arr<f64> { self.grip_3(self.pose.peek(), side, sc) }
    pub fn grip_3(&self, pose: &Ref<Pose>, side: i32, sc: f64) -> Arr<f64> { pose.grip(side, sc) }
    pub fn strike(&self, sc: f64) -> Arr<Arr<f64>> {
        let a: Ref<Attack> = self.f.peek().attack.get();
        let mut l: attack::Limb = if a.is_null() { attack::Limb::WEAPON } else { a.limb.get() };
        let r: Ref<Rig> = self.model.peek().rig.get();
        let k: weapon::Kind = self.f.peek().weapon.peek().kind.get();
        if l == attack::Limb::WEAPON || l == attack::Limb::OFFHAND {
            if k != weapon::Kind::FISTS {
                let side: i32 = if l == attack::Limb::OFFHAND { 1 } else { 0 };
                let p: Arr<f64> = self.grip(side, sc);
                let o: Arr<f64> = Q::rot(&self.pose.peek().held(side), 0., 0., 1.);
                let used: Ref<Weapon> = if side == 1 && !self.f.peek().off.peek().is_null() { self.f.peek().off.get() } else { self.f.peek().weapon.get() };
                let from: f64 = used.kind.get().from.get() * self.size();
                let to: f64 = used.kind.get().to.get() * self.size() * used.reach.get();
                return arr![arr![p[0] + o[0] * from, p[1] + o[1] * from, p[2] + o[2] * from], arr![p[0] + o[0] * to, p[1] + o[1] * to, p[2] + o[2] * to]];
            }
            l = attack::Limb::FIST_R;
        }
        let e: i32 = r.id(&(if l == attack::Limb::FIST_L { s!("handL") } else if l == attack::Limb::FIST_R { s!("handR") } else if l == attack::Limb::FOOT_L { s!("footL") } else { s!("footR") }));
        arr![self.pose.peek().wp[r.bones.at(e).parent.get()].clone().copy(), self.pose.peek().tip(e, sc)]
    }
    pub fn faces(&self, dt: f64) {
        if self.face.peek().is_null() { return; }
        if me(self) == self.g.player.peek().a { Moods::hero(&self.g, &me(self), dt); } else {
            let mut o: Ref<Mob> = Default::default();
            if me(self).bind_to(&mut o) { Moods::folk(&self.g, &o, dt); }
        }
        if self.gazing.get() {
            let e: Arr<f64> = self.eye();
            let dx: f64 = self.gaze[0] - e[0];
            let dy: f64 = self.gaze[1] - e[1];
            let dz: f64 = self.gaze[2] - e[2];
            self.face.peek().look(Actor::wrap(dx.atan2(dz) - self.yaw()), -dy.atan2(hypot(dx, dz)));
        } else { self.face.peek().wander(); }
        self.face.peek().update(dt);
    }
    /// Lets the head follow the eyes, and the chest shake with laughter.
    pub fn alive(&self, c: &Arr<f64>, on: f64) -> Arr<f64> {
        let mut c = c.clone();
        if self.face.peek().is_null() { return c.clone(); }
        c = c.copy();
        c.add(Motion::NYAW, self.face.peek().turn.get() * on);
        c.add(Motion::CYAW, self.face.peek().turn.get() * 0.16 * on);
        c.add(Motion::NPIT, self.face.peek().nod.get() * on);
        c.add(Motion::NROL, self.face.peek().lean.get() * on);
        c.add(Motion::CPIT, self.face.peek().shake.get() * 0.040 * on);
        c.add(Motion::LY, self.face.peek().shake.get() * 0.010 * on);
        c.add(Motion::RY, self.face.peek().shake.get() * 0.010 * on);
        c.clone()
    }
    /// Between the eyes.
    pub fn eye(&self) -> Arr<f64> {
        let h: i32 = self.model.peek().rig.peek().find(&s!("head"));
        let p: Arr<f64> = if h < 0 || self.dead() || self.pose.peek().wp[h][1] == 0. { Arr::NULL } else { self.pose.peek().wp[h].clone() };
        if p.is_null() { arr![self.m.x(), self.m.y() + self.m.h() * 0.88, self.m.z()] } else { arr![p[0], p[1] + 0.11 * self.m.h() / 1.7, p[2]] }
    }
    /// Turns eyes and head towards someone, a place, or nothing in particular (null).
    pub fn watch(&self, o: &Ref<Actor>) {
        if o.is_null() {
            self.gazing.set(false);
            return;
        }
        let e: Arr<f64> = o.eye();
        self.watch_3(e[0], e[1], e[2]);
    }
    pub fn watch_3(&self, x: f64, y: f64, z: f64) {
        self.gazing.set(true);
        self.gaze.set(0, x);
        self.gaze.set(1, y);
        self.gaze.set(2, z);
    }
    /// Shows a feeling on the face for some seconds.
    pub fn feel(&self, k: face::Feel, t: f64) {
        if !self.face.peek().is_null() { self.face.peek().feel(k, t); }
    }
    /// Moves the lips as if speaking.
    pub fn say(&self, t: f64) {
        if !self.face.peek().is_null() { self.face.peek().say(t); }
    }
    /// A gesture with the whole upper body and the face that belongs to it.
    pub fn act(&self, k: Gesture) {
        if self.f.peek().is_null() || self.dead() { return; }
        let way: Ref<motion::Clip> = k.any(&self.rnd);
        if self.f.peek().attack.peek().is_null() && !self.f.peek().guard.get() {
            self.f.peek().play(&k.name(), &way, &(if hypot(self.m.vx(), self.m.vz()) > 0.4 { Motion::st().ARMS.clone() } else if k.recorded.get() { Motion::st().ALL.clone() } else { Motion::st().UPPER.clone() }), 1.);
            if !self.portrait_f.peek().is_null() {
                self.portrait_f.peek().play(&k.name(), &way, &(if k.recorded.get() { Motion::st().ALL.clone() } else { Motion::st().UPPER.clone() }), 1.);
            }
        }
        self.feel(k.feel.get(), k.seconds.get());
    }
    pub fn up(p: &Arr<f64>, y: f64) -> Arr<f64> { arr![p[0], p[1] + y, p[2]] }
    /// The block under the feet, or a step lower when there is only a rug or a plant.
    pub fn under(&self) -> i32 {
        let x: i32 = self.m.x().floor() as i32;
        let z: i32 = self.m.z().floor() as i32;
        let mut id: i32 = self.g.world.peek().id(x, (self.m.y() + 0.02).floor() as i32, z);
        if id == Props::RUG { return id; }
        id = self.g.world.peek().id(x, (self.m.y() - 0.25).floor() as i32, z);
        if id != Blocks::AIR { id } else { self.g.world.peek().id(x, (self.m.y() - 0.8).floor() as i32, z) }
    }
    /// People and monsters on two legs are heard walking, each on what they walk on.
    pub fn treads(&self) {
        if self.f.peek().is_null() || self.dead() || !self.m.ground() || self.dist(&self.g.player.peek().a) > 15. { return; }
        let p: f64 = self.f.peek().travel.phase.get();
        let v: f64 = hypot(self.m.vx(), self.m.vz());
        let land: bool = p < self.tread.get() && self.tread.get() - p > 0.5 || p >= 0.5 && self.tread.get() < 0.5;
        self.tread.set(p);
        if land && v > 0.5 {
            self.g.sound.at(&Harvest::step_sound(self.under(), self.m.wet() > 0.02), self.m.x(), self.m.y(), self.m.z(), min(0.45,
                (if v > 3. { 0.24 } else { 0.13 }) * (0.6 + self.m.w() * 1.4)), max(0.6, 1.12 - self.m.w() * 0.35) + self.rnd.next_double() * 0.12);
        }
    }
    /// The hero's blows are generous: what stands within reach where the swing passes is struck, however low or small it is, unless something solid is between.
    pub fn set_sweep(&self, o: &Ref<Actor>) -> Ref<hits::Hit> {
        let dist: f64 = hypot(o.m.x() - self.m.x(), o.m.z() - self.m.z());
        let reach: f64 = max(1.35, max(hypot(self.b1[0] - self.m.x(), self.b1[2] - self.m.z()), hypot(self.a1[0] - self.m.x(), self.a1[2] - self.m.z())))
            + 0.45;
        if dist - o.m.w() > reach || o.m.y() > self.m.y() + 2.2 || o.m.y() + o.m.h() < self.m.y() - 1.4 { return Ref::NULL; }
        let to: f64 = self.yaw_to(o.m.x(), o.m.z());
        let room: f64 = 0.40 + (o.m.w() + 0.25).atan2(max(0.3, dist));
        if Actor::wrap(to - self.yaw()).abs() > room && Actor::wrap(to - (self.b1[0] - self.m.x()).atan2(self.b1[2] - self.m.z())).abs() > room { return Ref::NULL; }
        let e: Arr<f64> = arr![self.m.x(), self.m.y() + self.m.h() * 0.75, self.m.z()];
        let c: Arr<f64> = o.mid();
        let dx: f64 = c[0] - e[0];
        let dy: f64 = c[1] - e[1];
        let dz: f64 = c[2] - e[2];
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        {
            let mut t: f64 = 0.3;
            while t < l - 0.3 {
                if self.g.world.peek().solid_at(e[0] + dx / l * t, e[1] + dy / l * t, e[2] + dz / l * t) { return Ref::NULL; }
                t += 0.2;
            }
        }
        Hits::test(o.pose.peek(), o.model.peek().scale.get() * o.scale(), o.mask(), &e, &c, 0.5)
    }
    /// The painted crescent of a swing, laid through the way the blade has just gone. Thrusts have none.
    pub fn sweep(&self) {
        let n: i32 = self.trail.size();
        if n < 4 || !self.g.fx.has(&s!("Slash")) || self.dist(&self.g.player.peek().a) > 40. { return; }
        let a: Arr<f64> = self.trail.get(0);
        let b: Arr<f64> = self.trail.get(n - 1);
        let q: Arr<f64> = self.trail.get(n / 2);
        let c: Arr<f64> = Arr::<f64>::new(3);
        let u: Arr<f64> = Arr::<f64>::new(3);
        let v: Arr<f64> = Arr::<f64>::new(3);
        let mut l: f64 = 0.;
        let mut d: f64 = 0.;
        let mut k: f64 = 0.;
        for i in 0..3 {
            u.set(i, (b[3 + i] - a[3 + i]) / 2.);
            c.set(i, (a[3 + i] + b[3 + i]) / 2.);
            v.set(i, q[3 + i] - (a[i] + b[i] + q[i]) / 3.);
            l += u[i] * u[i];
            d += u[i] * v[i];
        }
        if l < 0.16 { return; }
        for i in 0..3 {
            v.sub(i, u[i] * d / l);
            k += v[i] * v[i];
        }
        if k < 0.01 { return; }
        let h: f64 = l.sqrt() * 1.12;
        let s: f64 = l.sqrt();
        let e: f64 = k.sqrt();
        let at: Arr<f64> = Arr::<f64>::new(3);
        for i in 0..3 {
            u.mul(i, h / s);
            v.mul(i, h / e);
            at.set(i, q[3 + i] - v[i] * 0.72);
        }
        self.g.fx.plane(&s!("Slash"), at[0], at[1], at[2], &u, &v, 0.17, self.streak(), 2.2);
    }
    /// Tests this actor's live attack against others; returns each new contact once per swing.
    pub fn strikes(&self, others: &List<Ref<Actor>>) {
        if self.f.peek().is_null() || !self.f.peek().live() || self.dead() { return; }
        let id: i32 = self.f.peek().hit_id();
        if id != self.last_hit_id.get() {
            self.last_hit_id.set(id);
            self.struck.clear();
        }
        let at: Ref<Attack> = self.f.peek().attack.get();
        let used: Ref<items::Tool> = if at.limb.get() == attack::Limb::OFFHAND && !self.second.peek().is_null() { self.second.get() } else { self.tool.get() };
        let hand: Ref<Weapon> = if used.is_null() { self.f.peek().weapon.get() } else { used.weapon.clone() };
        let thick: f64 = (hand.thickness.get() + (if at.limb.get() == attack::Limb::WEAPON { 0.05 } else { 0.10 })) * self.size();
        for o in others.iter() {
            if o == me(self) || o.dead() || self.struck.contains(&o) || !self.g.hostile(&me(self), &o) { continue; }
            let rr: f64 = 2.6 * self.size() + o.m.h();
            if Actor::sq(o.m.x() - self.m.x()) + Actor::sq(o.m.z() - self.m.z()) > rr * rr || (o.m.y() - self.m.y()).abs() > 3. { continue; }
            let lift: f64 = if self.kind.get() == Kind::HERO { max(-1.3, min(1.3, o.m.y() - self.m.y())) } else { (o.m.y() - self.m.y()) * 0.6 };
            let mut h: Ref<hits::Hit> = Hits::sweep(o.pose.peek(), o.model.peek().scale.get() * o.scale(), o.mask(), &Actor::up(&self.a0, lift),
                &Actor::up(&self.b0, lift), &Actor::up(&self.a1, lift), &Actor::up(&self.b1, lift), thick);
            // on slopes the blow follows the target
            if h.is_null() && at.limb.get() == attack::Limb::WEAPON {
                h = Hits::test(o.pose.peek(), o.model.peek().scale.get() * o.scale(), o.mask(), &arr![self.m.x(), self.m.y() + self.m.h() * 0.65, self.m.z()],
                    &Actor::up(&self.b1, lift), thick);
            }
            if h.is_null() && self.kind.get() == Kind::HERO { h = self.set_sweep(&o); }
            if h.is_null() { continue; }
            self.struck.add(o.clone());
            if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
                self.g.dodged(&o, &me(self));
                continue;
            }
            let b: Ref<Blow> = Blow::new();
            b.by.set(me(self));
            b.at.set(h.clone());
            let sx: f64 = self.b1[0] - self.b0[0];
            let sy: f64 = self.b1[1] - self.b0[1];
            let sz: f64 = self.b1[2] - self.b0[2];
            let l: f64 = (sx * sx + sy * sy + sz * sz).sqrt() + 1e-6;
            let ox: f64 = o.m.x() - self.m.x();
            let oz: f64 = o.m.z() - self.m.z();
            let ol: f64 = hypot(ox, oz) + 1e-6;
            let mix: f64 = if l > 0.01 { 0.4 } else { 0. };
            b.dx.set(ox / ol * (1. - mix) + sx / l * mix);
            b.dz.set(oz / ol * (1. - mix) + sz / l * mix);
            let n: f64 = hypot(b.dx.get(), b.dz.get()) + 1e-6;
            b.dx.div(n);
            b.dz.div(n);
            b.dy.set(0.25);
            b.damage.set(hand.damage.get() * at.damage.get() * (0.9 + self.rnd.next_double() * 0.2) * (if self.kind.get() == Kind::HERO { Skill::melee(&self.g.player.peek().stats) } else { self.force() }));
            b.push.set(3.2 * at.push.get() * (if self.f.peek().weapon.peek().kind.get().two.get() { 1.3 } else { 1. }));
            b.lift.set(at.lift.get() + (if at.heavy.get() { 1.6 } else { 0. }));
            b.sever.set(hand.sever.get() * at.sever.get());
            b.heavy.set(at.heavy.get());
            b.gem.set(if used.is_null() { 0 } else { used.gem.get() });
            b.tool.set(used.clone());
            if !used.is_null() { b.push.set(b.push.get() * Materials::push(&used)); }
            o.take(&b);
            self.f.peek().hit_stop(if at.heavy.get() { 0.10 } else { 0.055 });
            if self.kind.get() == Kind::HERO { self.g.struck(&o, &b); } else if o.kind.get() == Kind::HERO { self.g.shake(0.25 + b.damage.get() * 0.04); }
            self.g.fx.burst(Fx::STAR, if at.heavy.get() { 7 } else { 4 }, h.x.get(), h.y.get(), h.z.get(), 0.04, 3.5, 0.16, 0.22,
                if b.gem.get() == 2 { 0xffffa040_u32 as i32 } else if b.gem.get() == 3 { 0xff90d8ff_u32 as i32 } else { 0xfffff4c8_u32 as i32 }, 4., 0.);
            if self.g.fx.has(&s!("Hit")) {
                self.g.fx.add(self.g.fx.or(&s!("Hit"), Fx::STAR), h.x.get(), h.y.get(), h.z.get(), 0., 0., 0., if at.heavy.get() { 0.75 } else { 0.5 }, 0.16,
                    if b.gem.get() == 2 { 0xffffc070_u32 as i32 } else if b.gem.get() == 3 { 0xffb0e4ff_u32 as i32 } else { 0xfffff8e0_u32 as i32 }, 5., 0.,
                    0.);
            }
            self.g.sound.at(&(if self.f.peek().weapon.peek().kind.get() == weapon::Kind::FISTS { s!("punch") } else if self.f.peek().weapon.peek().sever.get() < 0.4 { s!("smash") } else { s!("hit") }), h.x.get(), h.y.get(), h.z.get(), 1., 0.9 + self.rnd.next_double() * 0.2);
        }
    }
    // ------------------------------------------------------------ drawing
    pub fn draw(&self, headless: bool) {
        if self.emerging() <= 0. {
            self.draw_3(if headless { self.mask() & !2 } else { self.mask() }, 1., true);
            return;
        }
        let y: f64 = self.g.cam.y.get();
        {
            let end = attempt(|| -> Flow<()> {
                self.g.cam.y.set(self.g.cam.y.get() + self.m.h() * self.emerging());
                self.draw_3(self.mask(), 1., true);
                #[allow(unreachable_code)] Flow::On
            });
            self.g.cam.y.set(y);
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
    pub fn draw_3(&self, mask: i32, seen: f64, extra: bool) {
        if !self.clad.get() && self.kind.get() == Kind::FOLK && self.fit() == 0 && !self.person.peek().is_null() && !self.clad.put(Figure::ready(&self.g.cast,
            0, &self.person.get(), &self.worn, Avatar::on(self))) { return; }
        // nobody is seen before their clothes are sewn
        let B: Ref<Bodies> = self.g.R.bodies.clone();
        let c: Ref<Camera> = self.g.cam.clone();
        let sc: f64 = self.model.peek().scale.get() * self.scale();
        let dx: f64 = self.m.x() - c.x.get();
        let dy: f64 = self.m.y() + self.m.h() * 0.5 - c.y.get();
        let dz: f64 = self.m.z() - c.z.get();
        let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if d > (if self.kind.get() == Kind::DRAGON { 420 } else { 150 }) as f64 || dx * c.fx() + dy * c.fy() + dz * c.fz() < -7. {
            if !self.dead() { return; }
        }
        let nr: bool = d < 20. * max(1., self.m.h());
        if !self.face.peek().is_null() { self.face.peek().pack(&self.looks); }
        let fl: f32 = (if self.hurt() > 0.35 { 1. } else { self.hurt() * 1.5 }) as f32;
        let gl: f32 = if self.ghost.get() > 0. { self.ghost.get() } else { (if self.frozen() > 0. { 0.06 } else { 0. }) as f32 };
        let mut ds: f32 = if self.dead() && self.die_age() > self.rest() { min(1.,
            (self.die_age() - self.rest()) / 2.) as f32 } else { (1. - self.vis() * seen) as f32 };
        for l in self.limps.iter() {
            let dd: f32 = if self.dead() { ds } else { max(0., min(1., (l.r.peek().age.get() - 12.) / 2.)) as f32 };
            let mt: Arr<f32> = l.p.peek().matrices(c.x.get(), c.y.get(), c.z.get(), sc);
            self.shown(&l.p.get(), c.x.get(), c.y.get(), c.z.get(), sc, l.mask.get());
            if self.kind.get() == Kind::GLOB && !l.p.peek().stretch.peek().is_null() {
                for i in 0..3 {
                    for k in 0..3 { l.p.peek().stretch.peek()[i].set(k, 1.); }
                }
            }
            self.body_8(&B, &mt, l.mask.get(), l.cuts.get(), fl, dd, gl, nr);
        }
        if self.dead() && !self.tool.peek().is_null() && !self.f.peek().is_null() && (self.kind.get() != Kind::HERO
            || self.g.player.peek().tool() == self.tool.get()) {
            // the dead hand still holds it
            let l: Ref<gear::Look> = self.g.gear.tool(&self.tool.get());
            if self.tool.peek().type_.get() == items::Type::FLAIL {
                for q in self.limps.iter() {
                    if q.mask.get() >> 5 & 1 != 0 { self.chain(&q.p.get(), &l, sc, fl, ds, gl); }
                }
            }
            {
                let mut h: i32 = 0;
                while h < (if l.pair.get() { 2 } else { 1 }) {
                    for q in self.limps.look() {
                        if q.mask.get() >> (if h == 0 { 5 } else { 3 }) & 1 != 0 {
                            let p: Arr<f64> = self.grip_3(q.p.peek(), h, sc);
                            self.g.gear.hold_9(&l, p[0] - c.x.get(), p[1] - c.y.get(), p[2] - c.z.get(), &q.p.peek().held(h), self.size(), fl, ds, gl);
                            break;
                        }
                    }
                    h += 1;
                }
            }
        }
        if self.dead() {
            if !self.f.peek().is_null() {
                for q in self.limps.iter() {
                    if q.mask.get() & 1 != 0 { self.shield(&q.p.get(), q.mask.get() >> 3 & 1 != 0, sc, 0., fl, ds, gl); }
                }
            }
            return;
        }
        let mt: Arr<f32> = self.pose.peek().matrices(c.x.get() - self.shift_x.get(), c.y.get(), c.z.get() - self.shift_z.get(), sc);
        self.shown(&self.pose.get(), c.x.get() - self.shift_x.get(), c.y.get(), c.z.get() - self.shift_z.get(), sc, self.mask());
        if seen < 1. && self.vis() >= 1. { ds = (seen - 1.) as f32; }
        self.body_8(&B, &mt, mask, self.cuts(), fl, ds, gl, nr);
        if !self.f.peek().is_null() {
            self.shield(&self.pose.get(), mask >> 3 & 1 != 0, sc, self.f.peek().guarding(), fl, if self.ghost.get() > 0. || seen < 1. { ds } else { 0. }, gl);
        }
        if !self.tool.peek().is_null() && !self.f.peek().is_null() {
            let l: Ref<gear::Look> = self.g.gear.tool(&self.tool.get());
            if self.tool.peek().type_.get() == items::Type::FLAIL && mask >> 5 & 1 != 0 {
                self.chain(&self.pose.get(), &l, sc, fl, if self.ghost.get() > 0. || seen < 1. { ds } else { 0. }, gl);
            }
            {
                let mut h: i32 = 0;
                while h < (if l.pair.get() || !self.second.peek().is_null() { 2 } else { 1 }) {
                    'c1: {
                        if mask >> (if h == 0 { 5 } else { 3 }) & 1 == 0 { break 'c1; }
                        let p: Arr<f64> = self.grip(h, sc);
                        self.g.gear.hold_9(&(if h == 1 && !self.second.peek().is_null() { self.g.gear.tool(&self.second.get()) } else { l.clone() }),
                            p[0] - c.x.get(), p[1] - c.y.get(), p[2] - c.z.get(), &self.pose.peek().held(h), self.size(), fl, if self.ghost.get() > 0.
                            || seen < 1. { ds } else { 0. }, gl);
                        let rq: i32 = self.tool.peek().rarity.get().ordinal();
                        if extra && rq > 0 && d < 40. {
                            let mut s0: Arr<f64> = if h == 0 { self.a1.clone() } else { p.clone() };
                            let mut e0: Arr<f64> = if h == 0 && !self.tool.peek().type_.get().gun() { self.b1.clone() } else { Q::rot(&self.pose.peek().held(h), 0., 0., 0.35) };
                            if !(h == 0 && !self.tool.peek().type_.get().gun()) {
                                s0 = p.clone();
                                e0 = arr![p[0] + e0[0], p[1] + e0[1], p[2] + e0[2]];
                            }
                            let pu: f64 = 0.85 + 0.15 * (self.age() * 2.6).sin();
                            let len: f64 = (Actor::sq(e0[0] - s0[0]) + Actor::sq(e0[1] - s0[1]) + Actor::sq(e0[2] - s0[2])).sqrt();
                            if len < 4. {
                                for k in 0..5 {
                                    let t: f64 = 0.15 + k as f64 * 0.2;
                                    self.g.fx.flash(s0[0] + (e0[0] - s0[0]) * t, s0[1] + (e0[1] - s0[1]) * t, s0[2] + (e0[2] - s0[2]) * t, (0.10 + len * 0.10
                                        + rq as f64 * 0.025) * pu, 8 + rq * 11 << 24 | self.tool.peek().rarity.get().color.get(), 1. + rq as f64 * 0.7);
                                }
                            }
                        }
                    }
                    h += 1;
                }
            }
        }
        if extra && self.trail.size() > 1 {
            let col: i32 = self.streak();
            self.g.fx.arc(&self.trail, col, 1.2 + (if self.tool.peek().is_null() { 0. } else {
                (if self.tool.peek().gem.get() > 0 { 1.2 } else { 0. }) + self.tool.peek().rarity.get().ordinal() as f64 * 0.5
            }));
        }
    }
    /// Ball and chain of a flail.
    pub fn chain(&self, p: &Ref<Pose>, l: &Ref<gear::Look>, sc: f64, fl: f32, ds: f32, gl: f32) {
        if self.flail.peek().is_null() { self.flail.set(Flail::new()); }
        let h: Arr<f64> = self.grip_3(p, 0, sc);
        let o: Arr<f64> = Q::rot(&p.held(0), 0., 0., l.ring_z.get() * self.size());
        for i in 0..3 { h.add(i, o[i]); }
        self.flail.peek().step(&h, self.size(), max(0., min(0.05, self.age() - self.flail_age.get())), &Actor::st().FALL);
        self.flail_age.set(self.age());
        self.flail.get().draw(&self.g.gear, &self.g.gear.ball(&self.tool.get()), &self.g.gear.link(), &arr![self.g.cam.x.get(), self.g.cam.y.get(),
            self.g.cam.z.get()], self.size(), fl, ds, gl);
    }
    pub fn shield(&self, p: &Ref<Pose>, arm: bool, sc: f64, up: f64, fl: f32, ds: f32, gl: f32) {
        let w: Ref<Wear> = self.worn[wear::Slot::SHIELD.ordinal()].clone();
        if w.is_null() { return; }
        let t: Arr<Arr<f64>> = Actor::shield_8(self.model.peek().rig.peek(), p, self.f.peek().weapon.peek().kind.get().one_hand() && (arm || !self.dead()),
            arm, sc, self.size(), up, !self.worn[wear::Slot::CLOAK.ordinal()].clone().is_null());
        if !t.is_null() {
            self.g.gear.hold_9(&self.g.gear.shield(&w), t[0][0] - self.g.cam.x.get(), t[0][1] - self.g.cam.y.get(), t[0][2] - self.g.cam.z.get(),
                &t[1].clone(), self.size(), fl, ds, gl);
        }
    }
    /// Where a shield is and how it is turned: strapped to the left forearm, before the body when the guard is up, or on the back while both hands are busy.
    pub fn shield_8(r: &Ref<Rig>, p: &Ref<Pose>, held: bool, arm: bool, sc: f64, size: f64, up: f64, cloak: bool) -> Arr<Arr<f64>> {
        let ch: i32 = r.id(&s!("chest"));
        let F: Arr<f64> = Q::rot(&p.wq[ch], 0., 0., 1.);
        let L: Arr<f64> = Q::rot(&p.wq[ch], 1., 0., 0.);
        let U: Arr<f64> = Q::rot(&p.wq[ch], 0., 1., 0.);
        let n: Arr<f64> = Arr::<f64>::new(3);
        let at: Arr<f64> = Arr::<f64>::new(3);
        if !held {
            let b: Ref<rig::Bone> = r.get(ch);
            let o: Arr<f64> = p.point(ch, b.x.get(), b.y.get() + 0.04, b.z.get(), sc);
            for i in 0..3 {
                n.set(i, -F[i]);
                at.set(i, o[i] - F[i] * (if cloak { 0.235 } else { 0.175 }) * size);
                U.add(i, L[i] * 0.35);
            }
            return arr![at.clone(), Q::frame(&n, &U)];
        }
        if !arm { return Arr::NULL; }
        let e: Arr<f64> = p.wp[r.id(&s!("foreL"))].clone();
        let h: Arr<f64> = p.wp[r.id(&s!("handL"))].clone();
        let dx: f64 = h[0] - e[0];
        let dy: f64 = h[1] - e[1];
        let dz: f64 = h[2] - e[2];
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt() + 1e-9;
        let mut k: f64 = 0.;
        let d: Arr<f64> = arr![dx / l, dy / l, dz / l];
        for i in 0..3 {
            n.set(i, F[i] * (0.25 + 0.95 * up) + L[i] * (0.95 - 0.72 * up));
            k += n[i] * d[i];
        }
        let mut q: f64 = 0.;
        for i in 0..3 {
            n.sub(i, k * d[i] * (1. - 0.55 * up));
            q += n[i] * n[i];
        }
        q = q.sqrt() + 1e-9;
        for i in 0..3 {
            n.div(i, q);
            at.set(i, e[i] * 0.38 + h[i] * 0.62 + n[i] * 0.062 * size);
            U.set(i, U[i] * 0.3 + (if i == 1 { 0.7 } else { 0. }));
        }
        arr![at.clone(), Q::frame(&n, &U)]
    }
    /// Colour of the streak behind a swing.
    pub fn streak(&self) -> i32 {
        if self.tool.peek().is_null() { 0x90fff4d0_u32 as i32 } else if self.tool.peek().rarity.get().ordinal() >= 3 { 0xd0000000_u32 as i32 | Gear::shine(self.tool.peek()) } else {
            match self.tool.peek().gem.get() {
                1 => { 0xc0ffc860_u32 as i32 }
                2 => { 0xd0ff7a40_u32 as i32 }
                3 => { 0xd080c8ff_u32 as i32 }
                4 => { 0xc080ffe0_u32 as i32 }
                5 => { 0xc0d0f8ff_u32 as i32 }
                _ => { 0xb0f4faff_u32 as i32 }
            }
        }
    }
    /// Draws only the right arm, moved away from where it belongs: the many hands of a spirit.
    pub fn arm(&self, dx: f64, dy: f64, dz: f64, gone: f32) {
        let c: Ref<Camera> = self.g.cam.clone();
        let mt: Arr<f32> = self.pose.peek().matrices(c.x.get() - dx, c.y.get() - dy, c.z.get() - dz, self.model.peek().scale.get() * self.scale());
        self.shown(&self.pose.get(), c.x.get() - dx, c.y.get() - dy, c.z.get() - dz, self.model.peek().scale.get() * self.scale(), -1);
        self.body_8(&self.g.R.bodies, &mt, 1_i32 << 4 | 1_i32 << 5, 0, 0., gone, self.ghost.get(), true);
    }
    /// Draws the figure around the origin for the picture on a card: the point c goes to the middle, everything k times as large and turned by q.
    pub fn miniature(&self, c: &Arr<f64>, k: f64, q: &Arr<f64>) {
        let sc: f64 = self.model.peek().scale.get() * self.scale();
        let mt: Arr<f32> = self.pose.peek().matrices(c[0], c[1], c[2], sc).copy();
        let r: Arr<Arr<f64>> = arr![Q::rot(q, 1., 0., 0.), Q::rot(q, 0., 1., 0.), Q::rot(q, 0., 0., 1.)];
        self.shown(&self.pose.get(), c[0], c[1], c[2], sc, self.mask());
        let own: Arr<f32> = Avatar::shown();
        for mt in [mt.clone(), if own.is_null() { Arr::<f32>::new(0) } else { own }] {
            let mut b: i32 = 0;
            while b + 12 <= mt.len() {
                for i in 0..4 {
                    let x: f64 = mt[b + i] as f64;
                    let y: f64 = mt[b + 4 + i] as f64;
                    let z: f64 = mt[b + 8 + i] as f64;
                    for j in 0..3 { mt.set(b + j * 4 + i, (k * (x * r[0][j] + y * r[1][j] + z * r[2][j])) as f32); }
                }
                b += 12;
            }
        }
        Figure::draw(&self.g.R.bodies, &self.g.cast, &self.model.get(), self.fit(), &self.person.get(), &self.worn, &self.wear.get(), &mt, self.mask(), 0,
            &self.looks, self.tint_a.get(), self.tint_b.get(), 0., 0., self.ghost.get(), 1., true);
        if !self.tool.peek().is_null() {
            let l: Ref<gear::Look> = self.g.gear.tool(&self.tool.get());
            let p: Arr<f64> = self.hand(0, sc);
            let o: Arr<f64> = Q::rot(q, (p[0] - c[0]) * k, (p[1] - c[1]) * k, (p[2] - c[2]) * k);
            self.g.gear.hold_9(&l, o[0], o[1], o[2], &Q::mul(q, &self.pose.peek().held(0)), self.size() * k, 0., 0., self.ghost.get());
        }
    }
    pub fn portrait(&self, dt: f64, turn: f64, look_x: f64, look_y: f64) {
        if self.portrait_pose.peek().is_null() || self.portrait_pose.peek().rig != self.model.peek().rig.get() {
            self.portrait_pose.set(Pose::new(self.model.peek().rig.peek()));
            self.portrait_soft.set(Soft::new(self.model.peek().rig.peek()));
        }
        if self.portrait_f.peek().is_null() || self.portrait_f.peek().weapon.get() != self.f.peek().weapon.get() { self.portrait_f.set(Fighter::new(self.f.peek().weapon.peek())); }
        let p: Ref<Pose> = self.portrait_pose.get();
        p.like(self.pose.peek());
        let sc: f64 = self.model.peek().scale.get() * self.scale();
        self.portrait_f.peek().travel.ground.set(true);
        self.portrait_f.peek().shield.set(!self.worn[wear::Slot::SHIELD.ordinal()].clone().is_null());
        if !self.face.peek().is_null() && self.portrait_age.get() == self.age() {
            self.face.peek().look(if self.still.get() { 0. } else { look_x - turn }, if self.still.get() { 0. } else { look_y });
            self.face.peek().follow.set(if self.still.get() { 0. } else { 0.38 });
            self.face.peek().still.set(self.still.get());
            self.face.peek().update(min(dt, 0.05));
            self.face.peek().follow.set(0.82);
        }
        self.portrait_age.set(self.age());
        let mut c: Arr<f64> = self.alive(&self.portrait_f.peek().update(min(dt, 0.05), false, false), 1.);
        if self.still.get() { c = Motion::poise(self.still_t.put(self.still_t.get() + dt)); }
        self.thick(&p);
        let new: bool = Avatar::begin(self, &p);
        Motion::solve(&p, &c, self.support(), &Arr::NULL, &(if self.f.peek().weapon.peek().kind.get().gun() { Actor::st().DOWN.clone() } else { Arr::NULL }));
        self.portrait_f.peek().travel.full.set(!self.tool.peek().is_null());
        self.grasp(self.portrait_fingers.peek(), self.portrait_f.peek(), &p, &c, !self.tool.peek().is_null());
        self.portrait_fingers.peek().update(&p, &c, min(dt, 0.05), sc);
        p.solve(0., 0., 0., &Q::axis(0., 1., 0., turn), sc);
        if new { Avatar::world(self, &p, &self.portrait_f.get(), min(dt, 0.05), [0.; 3], &Q::axis(0., 1., 0., turn), sc, &Arr::NULL, true); }
        self.portrait_soft.peek().over(if !self.worn[wear::Slot::CLOAK.ordinal()].clone().is_null() { 0.034 } else { 0. });
        self.portrait_soft.get().update(&p, sc, min(dt, 0.05), 0., 0.);
        if !self.person.peek().is_null() && !self.person.peek().child.get() && !self.flesh.peek().is_null() {
            if self.portrait_flesh.peek().is_null() || self.portrait_flesh.peek().ids().len() != self.flesh.peek().ids().len() { self.portrait_flesh.set(Flesh::new(self.model.peek().rig.peek())); }
            self.person.peek().weight(self.portrait_flesh.peek(), self.model.peek().rig.peek());
            Person::hold(self.portrait_flesh.peek(), self.model.peek().rig.peek(), &self.worn);
            self.portrait_flesh.peek().update(&p, sc, min(dt, 0.05));
        }
        let mt: Arr<f32> = p.matrices(0., 0., 0., sc);
        self.shown(&p, 0., 0., 0., sc, -1);
        if !self.face.peek().is_null() { self.face.peek().pack(&self.looks); }
        self.body_8(&self.g.R.bodies, &mt, self.model.peek().rig.peek().all_parts(), 0, 0., 0., 0., true);
        if !self.worn[wear::Slot::SHIELD.ordinal()].clone().is_null() {
            let t: Arr<Arr<f64>> = Actor::shield_8(self.model.peek().rig.peek(), &p, self.f.peek().weapon.peek().kind.get().one_hand(), true, sc, self.size(),
                0., !self.worn[wear::Slot::CLOAK.ordinal()].clone().is_null());
            self.g.gear.hold(&self.g.gear.shield(&self.worn[wear::Slot::SHIELD.ordinal()].clone()), t[0][0], t[0][1], t[0][2], &t[1].clone(), self.size(), 0.);
        }
        if !self.tool.peek().is_null() {
            let l: Ref<gear::Look> = self.g.gear.tool(&self.tool.get());
            if self.tool.peek().type_.get() == items::Type::FLAIL {
                let o: Arr<f64> = p.grip(0, sc);
                let e: Arr<f64> = Q::rot(&p.held(0), 0., 0., l.ring_z.get() * self.size());
                for i in 0..3 { o.add(i, e[i]); }
                if self.portrait_flail.peek().is_null() { self.portrait_flail.set(Flail::new()); }
                self.portrait_flail.peek().step(&o, self.size(), min(dt, 0.05), &Actor::st().FALL);
                self.portrait_flail.get().draw(&self.g.gear, &self.g.gear.ball(&self.tool.get()), &self.g.gear.link(), &Arr::<f64>::new(3), self.size(), 0.,
                    0., 0.);
            }
            {
                let mut h: i32 = 0;
                while h < (if l.pair.get() { 2 } else { 1 }) {
                    let o: Arr<f64> = p.grip(h, sc);
                    self.g.gear.hold(&l, o[0], o[1], o[2], &p.held(h), self.size(), 0.);
                    h += 1;
                }
            }
        }
    }
    /// The next figure drawn has the new body, if this one has it. mask: the parts it still has.
    pub fn shown(&self, p: &Ref<Pose>, cx: f64, cy: f64, cz: f64, sc: f64, mask: i32) {
        if Avatar::on(self) { Avatar::show(p, cx, cy, cz, sc, self.person.peek().female.get(), mask); }
    }
    /// Height of the middle of the face when standing.
    pub fn face_y(&self) -> f64 {
        self.g.cast.face_rects[max(0, self.model.peek().set.get() - 1) * 4 + 1] as f64 * self.model.peek().scale.get() * self.scale()
    }
    pub fn body_8(&self, B: &Ref<Bodies>, mt: &Arr<f32>, mk: i32, cut: i32, fl: f32, ds: f32, gl: f32, near: bool) {
        Figure::draw_20(B, &self.g.cast, &self.model.get(), self.fit(), self.cut.get(), self.bared.get(), &self.person.get(), &self.worn, &self.wear.get(), mt,
            mk, cut, &self.looks, self.tint_a.get(), self.tint_b.get(), fl, ds, gl, -1., near);
    }
    /// Uses someone's looks: size, build and face.
    pub fn looks(&self, p: &Ref<Person>) {
        self.person.set(p.clone());
        p.looks(&self.looks);
        if !self.face.peek().is_null() { self.face.peek().rest(p.rest()); }
        self.set_fit(0);
        self.set_scale(p.scale());
        p.into_(self.pose.peek());
        self.weighed.set(false);
    }
    /// Lets muscle, fat and everything else that is soft swing with the body.
    pub fn flesh(&self, p: &Ref<Pose>, sc: f64, dt: f64) {
        if self.flesh.peek().is_null() || !self.person.peek().is_null() && self.person.peek().child.get() { return; }
        let mut same: bool = self.weighed.get();
        {
            let mut i: i32 = 0;
            while i < self.held.len() && same {
                same = self.held[i].clone() == self.worn[i].clone();
                i += 1;
            }
        }
        if !same {
            self.weighed.set(true);
            self.worn.copy_to(0, &self.held, 0, self.held.len());
            if !self.person.peek().is_null() { self.person.peek().weight(self.flesh.peek(), self.model.peek().rig.peek()); } else {
                self.flesh.peek().firm.set(if self.kind.get() == Kind::OGRE { 0.15 } else if self.kind.get() == Kind::BULL { 0.75 } else { 0.45 });
                self.flesh.peek().heft.fill(if self.kind.get() == Kind::OGRE { 1.6 } else { 1. });
            }
            Person::hold(self.flesh.peek(), self.model.peek().rig.peek(), &self.worn);
            if self.kind.get() == Kind::FOLK {
                {
                    let mut i: i32 = 0;
                    while i < self.flesh.peek().held.len() {
                        self.flesh.peek().held.set(i, max(self.flesh.peek().held[i], if self.bared.get() & Figure::TOP != 0 { 0. } else { 0.25 }));
                        i += 1;
                    }
                }
            }
        }
        self.flesh.peek().update(p, sc, dt);
    }
}

/// Creature types: model, health, walking and running speed, damage, body width and height, and what they drop (item, least, most, chance in percent).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Kind(pub i16);
#[derive(Default)]
pub struct KindData {
    pub model: Fin<Str>,
    pub hp: Fin<f64>,
    pub walk: Fin<f64>,
    pub run: Fin<f64>,
    pub dmg: Fin<f64>,
    pub w: Fin<f64>,
    pub h: Fin<f64>,
    pub drops: Fin<Arr<i32>>,
}
rt::kinds!(Kind, KindData, KindStatics, "hp.Actor.Kind", ["HERO", "FOLK", "SHEEP", "BOAR", "DEER", "HEN", "WOLF", "GLOB", "GRUK", "BONELING", "GOLEM", "COW",
    "PIG", "RABBIT", "GATOR", "DONKEY", "HORSE", "CAMEL", "BEAR", "CAT", "OGRE", "TROLL", "BULL", "MIMIC", "WEAVER", "SKITTER", "QUEEN", "WRAITH", "GARGOYLE",
    "DRAGON", "HOUND", "LYNX", "BARROW", "COLOSSUS", "TOLLKEEPER", "LICH", "HAG", "SEXTON", "GUTTER", "WAX", "WIDOW", "SALT", "TOAD", "BASILISK", "DRAKE",
    "MANTICORE", "HYDRA", "MOON", "PAL"]);
/// What all of `Kind` share.
#[derive(Default)]
pub struct KindStatics { pub all: rt::shared::Kinds<Kind, KindData>, }
static KIND_STATICS: rt::shared::Statics<KindStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Kind {
    pub const HERO: Kind = Kind(0);
    pub const FOLK: Kind = Kind(1);
    pub const SHEEP: Kind = Kind(2);
    pub const BOAR: Kind = Kind(3);
    pub const DEER: Kind = Kind(4);
    pub const HEN: Kind = Kind(5);
    pub const WOLF: Kind = Kind(6);
    pub const GLOB: Kind = Kind(7);
    pub const GRUK: Kind = Kind(8);
    pub const BONELING: Kind = Kind(9);
    pub const GOLEM: Kind = Kind(10);
    pub const COW: Kind = Kind(11);
    pub const PIG: Kind = Kind(12);
    pub const RABBIT: Kind = Kind(13);
    pub const GATOR: Kind = Kind(14);
    pub const DONKEY: Kind = Kind(15);
    pub const HORSE: Kind = Kind(16);
    pub const CAMEL: Kind = Kind(17);
    pub const BEAR: Kind = Kind(18);
    pub const CAT: Kind = Kind(19);
    // the great monsters, see Fiend
    pub const OGRE: Kind = Kind(20);
    pub const TROLL: Kind = Kind(21);
    pub const BULL: Kind = Kind(22);
    pub const MIMIC: Kind = Kind(23);
    pub const WEAVER: Kind = Kind(24);
    pub const SKITTER: Kind = Kind(25);
    pub const QUEEN: Kind = Kind(26);
    pub const WRAITH: Kind = Kind(27);
    pub const GARGOYLE: Kind = Kind(28);
    pub const DRAGON: Kind = Kind(29);
    pub const HOUND: Kind = Kind(30);
    pub const LYNX: Kind = Kind(31);
    pub const BARROW: Kind = Kind(32);
    pub const COLOSSUS: Kind = Kind(33);
    pub const TOLLKEEPER: Kind = Kind(34);
    pub const LICH: Kind = Kind(35);
    pub const HAG: Kind = Kind(36);
    pub const SEXTON: Kind = Kind(37);
    pub const GUTTER: Kind = Kind(38);
    pub const WAX: Kind = Kind(39);
    pub const WIDOW: Kind = Kind(40);
    pub const SALT: Kind = Kind(41);
    pub const TOAD: Kind = Kind(42);
    pub const BASILISK: Kind = Kind(43);
    pub const DRAKE: Kind = Kind(44);
    pub const MANTICORE: Kind = Kind(45);
    pub const HYDRA: Kind = Kind(46);
    pub const MOON: Kind = Kind(47);
    // companions of cottages and gardens, see Kin
    pub const PAL: Kind = Kind(48);
    #[inline]
    pub fn st() -> &'static KindStatics { KIND_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static KindStatics) {
        st.all.make(49, Kind);
        Kind::HERO.construct(&s!("hero"), 20., 4.4, 6.9, 1., 0.30, 1.70, &Arr::<i32>::new(0));
        Kind::FOLK.construct(&s!("folk0"), 24., 1.3, 4.6, 1., 0.30, 1.35, &Arr::<i32>::new(0));
        Kind::SHEEP.construct(&s!("sheep"), 10., 0.8, 4.2, 1., 0.36, 0.95, &arr![Blocks::WOOL, 1, 3, 100, Meat::MEAT0 + 0, 1, 2, 100]);
        Kind::BOAR.construct(&s!("boar"), 20., 0.9, 5.6, 3., 0.38, 0.85, &arr![Meat::MEAT0 + 2, 1, 3, 100, Items::HIDE, 1, 2, 80, Items::FANG, 1, 1, 40]);
        Kind::DEER.construct(&s!("deer"), 12., 1., 8., 1., 0.36, 1.5, &arr![Meat::MEAT0 + 4, 2, 3, 100, Items::HIDE, 1, 2, 100, Items::ANTLER, 1, 1, 50]);
        Kind::HEN.construct(&s!("hen"), 4., 0.7, 3.4, 1., 0.16, 0.45, &arr![Items::FEATHER, 1, 3, 100, Meat::MEAT0 + 6, 1, 1, 100, Items::EGG, 1, 1, 30]);
        Kind::WOLF.construct(&s!("wolf"), 20., 1.3, 6.8, 3., 0.36, 0.95, &arr![Items::HIDE, 1, 2, 90, Items::FANG, 1, 2, 70]);
        Kind::GLOB.construct(&s!("glob"), 14., 1.4, 3., 2.5, 0.34, 0.62, &arr![Items::JELLY, 1, 3, 100]);
        Kind::GRUK.construct(&s!("gruk"), 26., 1.5, 4.6, 3., 0.30, 1.15, &arr![Items::RAW_COPPER, 1, 2, 35, Items::MEAT, 1, 1, 30, Items::SHROOM, 1, 2, 25]);
        Kind::BONELING.construct(&s!("boneling"), 22., 1.4, 4.2, 3.5, 0.28, 1.60, &arr![Items::BONES, 1, 3, 100, Items::SHOT, 2, 6, 25]);
        Kind::GOLEM.construct(&s!("golem"), 172., 1.2, 2.6, 7., 0.62, 2.35, &arr![Items::CORE, 1, 1, 100, Blocks::COBBLE, 4, 9, 100, Items::LUMINITE_GEM, 1, 2,
            60, Items::DIAMOND_GEM, 1, 1, 30]);
        Kind::COW.construct(&s!("cow"), 24., 0.8, 4.6, 1., 0.44, 1.35, &arr![Meat::MEAT0 + 8, 2, 4, 100, Items::HIDE, 1, 3, 100]);
        Kind::PIG.construct(&s!("pig"), 14., 0.9, 4.8, 1., 0.32, 0.65, &arr![Meat::MEAT0 + 10, 2, 3, 100]);
        Kind::RABBIT.construct(&s!("rabbit"), 4., 1., 6.4, 1., 0.16, 0.38, &arr![Meat::MEAT0 + 12, 1, 1, 100, Items::HIDE, 1, 1, 40]);
        Kind::GATOR.construct(&s!("gator"), 34., 0.7, 5.4, 5., 0.46, 0.50, &arr![Meat::MEAT0 + 14, 2, 4, 100, Items::HIDE, 2, 3, 100, Items::FANG, 1, 3, 70]);
        Kind::DONKEY.construct(&s!("donkey"), 22., 1., 6.2, 3., 0.34, 1.25, &arr![Meat::MEAT0 + 16, 2, 3, 100, Items::HIDE, 1, 2, 100]);
        Kind::HORSE.construct(&s!("horse"), 28., 1.2, 9.4, 1., 0.40, 1.70, &arr![Meat::MEAT0 + 18, 2, 4, 100, Items::HIDE, 1, 3, 100]);
        Kind::CAMEL.construct(&s!("camel"), 30., 1., 7., 3., 0.42, 1.80, &arr![Meat::MEAT0 + 20, 2, 4, 100, Items::HIDE, 1, 2, 100, Blocks::WOOL, 1, 2, 80]);
        Kind::BEAR.construct(&s!("bear"), 72., 1., 6., 7., 0.50, 1.20, &arr![Meat::MEAT0 + 22, 3, 5, 100, Items::HIDE, 2, 4, 100, Items::FANG, 1, 2, 80]);
        Kind::CAT.construct(&s!("cat"), 32., 1.4, 8.2, 5., 0.38, 1.00, &arr![Items::HIDE, 2, 3, 100, Items::FANG, 2, 3, 100]);
        Kind::OGRE.construct(&s!("ogre"), 145., 1.2, 4.2, 8., 0.55, 2.10, &arr![Items::OGREBONE, 1, 3, 100, Items::HIDE, 2, 4, 100, Items::MEAT, 1, 3, 60]);
        Kind::TROLL.construct(&s!("troll"), 106., 1.4, 5.4, 6., 0.48, 1.95, &arr![Items::SINEW, 1, 3, 100, Items::BONES, 1, 3, 60, Items::LIVINGSTONE, 1, 1,
            25]);
        Kind::BULL.construct(&s!("bull"), 125., 1.4, 5., 8., 0.48, 1.95, &arr![Items::MINOHORN, 1, 1, 30, Items::HIDE, 2, 4, 100, Meat::MEAT0 + 8, 1, 3, 100]);
        Kind::MIMIC.construct(&s!("mimic"), 60., 0.9, 4.4, 6., 0.46, 0.85, &arr![Items::MIMICWOOD, 2, 4, 100]);
        Kind::WEAVER.construct(&s!("weaver"), 36., 1.3, 5.6, 4., 0.55, 0.75, &arr![Items::SILK, 1, 3, 100, Items::VENOMFANG, 1, 1, 55]);
        Kind::SKITTER.construct(&s!("skitter"), 14., 1.6, 6., 2., 0.34, 0.50, &arr![Items::CHITIN, 1, 1, 65]);
        Kind::QUEEN.construct(&s!("queen"), 198., 1., 3.6, 6., 0.85, 1.40, &arr![Items::ROYALJELLY, 1, 2, 100, Items::CHITIN, 4, 8, 100, Items::HONEY, 2, 5,
            100]);
        Kind::WRAITH.construct(&s!("wraith"), 48., 1.3, 4.6, 5., 0.32, 1.80, &arr![Items::WRAITHCLOTH, 1, 2, 100]);
        Kind::GARGOYLE.construct(&s!("gargoyle"), 72., 1.2, 5.4, 5., 0.42, 1.65, &arr![Items::LIVINGSTONE, 1, 3, 100]);
        Kind::DRAGON.construct(&s!("dragon"), 396., 1.6, 6.4, 9., 1.05, 2.10, &arr![Items::DRAGONSCALE, 5, 9, 100, Items::DRAGONTOOTH, 2, 4, 100,
            Items::DRAGONHEART, 1, 1, 100]);
        Kind::HOUND.construct(&s!("crypt hound"), 34., 1.5, 7.2, 4., 0.34, 1.00, &arr![Items::BONES, 1, 3, 100, Items::FANG, 1, 2, 60, Items::WRAITHCLOTH, 1,
            1, 15]);
        Kind::LYNX.construct(&s!("rime lynx"), 55., 1.4, 8., 5., 0.42, 1.15, &arr![Items::HIDE, 2, 3, 100, Items::FANG, 1, 2, 80, Items::SAPPHIRE_GEM, 1, 1,
            7]);
        Kind::BARROW.construct(&s!("barrow boar"), 224., 1.1, 5.8, 8., 0.72, 1.55, &arr![Items::HIDE, 3, 5, 100, Items::FANG, 2, 3, 100, Items::BONES, 3, 6,
            100, Items::GOLD_BAR, 1, 1, 15]);
        Kind::COLOSSUS.construct(&s!("root colossus"), 304., 1., 2.8, 9., 0.70, 2.80, &arr![Items::LIVINGSTONE, 2, 4, 100, Items::AMBER_GEM, 2, 4, 100,
            Blocks::SAPLING, 2, 5, 100, Items::LUMINITE_GEM, 1, 2, 60]);
        Kind::TOLLKEEPER.construct(&s!("tollkeeper"), 125., 1.2, 4.4, 7., 0.40, 2.05, &arr![Items::WRAITHCLOTH, 1, 2, 60, Items::GOLD_BAR, 1, 2, 80,
            Items::COPPER_BAR, 2, 4, 100]);
        Kind::LICH.construct(&s!("vesper lich"), 198., 1.1, 4., 6., 0.36, 2.20, &arr![Items::WRAITHCLOTH, 2, 3, 100, Items::MOON_BAR, 1, 2, 70,
            Items::LUMINITE_GEM, 1, 3, 100]);
        Kind::HAG.construct(&s!("briar hag"), 112., 1., 4.2, 5., 0.40, 1.80, &arr![Items::SHROOM, 2, 5, 100, Blocks::MOONBLOOM, 1, 3, 80, Blocks::SAPLING, 1,
            3, 60]);
        Kind::SEXTON.construct(&s!("pale sexton"), 119., 1.1, 4.4, 6., 0.34, 1.85, &arr![Items::BONES, 2, 4, 100, Items::WRAITHCLOTH, 1, 1, 50,
            Items::GOLD_BAR, 1, 1, 40]);
        Kind::GUTTER.construct(&s!("gutterkin"), 24., 1.6, 6.8, 2.5, 0.28, 1.12, &arr![Items::HIDE, 1, 1, 50, Items::BREAD, 1, 1, 40, Items::FANG, 1, 1, 40]);
        Kind::WAX.construct(&s!("wax pilgrim"), 84., 0.8, 3.2, 4., 0.36, 1.80, &arr![Props::CANDLES, 1, 2, 100, Blocks::COMB, 1, 3, 100, Items::HONEY, 1, 1,
            40]);
        Kind::WIDOW.construct(&s!("iron widow"), 158., 1.3, 5.4, 6., 0.62, 1.30, &arr![Items::SILK, 2, 4, 100, Items::IRON_BAR, 3, 6, 100, Items::RUBY_GEM, 1,
            2, 60]);
        Kind::SALT.construct(&s!("saltbound"), 119., 0.9, 3.4, 6., 0.38, 1.90, &arr![Items::PESO, 6, 18, 100, Items::SHOT, 4, 10, 60, Items::SILK, 1, 2, 40]);
        Kind::TOAD.construct(&s!("mire toad"), 99., 1., 4.8, 5., 0.58, 0.95, &arr![Items::SHROOM, 2, 4, 100, Items::JELLY, 2, 4, 100, Items::HIDE, 1, 2, 60]);
        Kind::BASILISK.construct(&s!("glass basilisk"), 139., 1.1, 4.6, 6., 0.58, 0.95, &arr![Blocks::GLASS, 3, 7, 100, Items::FANG, 1, 2, 80,
            Items::LUMINITE_GEM, 1, 2, 60]);
        Kind::DRAKE.construct(&s!("belfry drake"), 106., 1.3, 5.4, 5., 0.42, 1.95, &arr![Items::DRAGONSCALE, 1, 1, 22, Items::COPPER_BAR, 2, 4, 100,
            Items::FANG, 1, 2, 80]);
        Kind::MANTICORE.construct(&s!("cave manticore"), 185., 1.3, 7.2, 7., 0.60, 1.55, &arr![Items::VENOMFANG, 1, 3, 100, Items::HIDE, 2, 4, 100,
            Items::FANG, 2, 3, 100]);
        Kind::HYDRA.construct(&s!("catacomb hydra"), 343., 1., 4.2, 6., 0.85, 2.05, &arr![Items::VENOMFANG, 2, 4, 100, Items::HIDE, 3, 5, 100, Items::RUBY_GEM,
            1, 3, 100, Items::DRAGONTOOTH, 1, 1, 50]);
        Kind::MOON.construct(&s!("moon eater"), 72., 1.2, 4.4, 4., 0.45, 1.40, &arr![Items::SILK, 2, 4, 100, Blocks::MOONBLOOM, 1, 3, 100, Items::LUMINITE_GEM,
            1, 1, 50]);
        Kind::PAL.construct(&s!("loaf cat"), 12., 1., 5.2, 1., 0.22, 0.50, &Arr::<i32>::new(0));
    }
    pub fn construct(self, m: &Str, hp: f64, wk: f64, rn: f64, d: f64, w: f64, h: f64, dr: &Arr<i32>) {
        Fin::init(&self.model, m.clone());
        Fin::init(&self.hp, hp);
        Fin::init(&self.walk, wk);
        Fin::init(&self.run, rn);
        Fin::init(&self.dmg, d);
        Fin::init(&self.w, w);
        Fin::init(&self.h, h);
        Fin::init(&self.drops, dr.clone());
    }
    pub fn foe(self) -> bool {
        self.hunter() || self == Kind::GLOB || self == Kind::GRUK || self == Kind::BONELING || self == Kind::GOLEM || self.ordinal() >= Kind::OGRE.ordinal()
            && self != Kind::PAL
    }
    /// Predators: they hunt because they are hungry, not because they hate anybody.
    pub fn hunter(self) -> bool { self == Kind::WOLF || self == Kind::GATOR || self == Kind::BEAR || self == Kind::CAT }
    pub fn beast(self) -> bool { self.prey() || self.hunter() }
    /// Animals that predators live on.
    pub fn prey(self) -> bool {
        self == Kind::SHEEP || self == Kind::BOAR || self == Kind::DEER || self == Kind::HEN || self == Kind::COW || self == Kind::PIG || self == Kind::RABBIT
            || self == Kind::DONKEY || self == Kind::HORSE || self == Kind::CAMEL
    }
    /// Leaves everybody alone, but fights back.
    pub fn proud(self) -> bool { self == Kind::BOAR || self == Kind::DONKEY || self == Kind::CAMEL }
    /// Too big for a wolf.
    pub fn large(self) -> bool {
        self == Kind::BOAR || self == Kind::COW || self == Kind::HORSE || self == Kind::DONKEY || self == Kind::CAMEL
    }
}

/// One limp piece of a dead body.
#[derive(Default)]
#[repr(C)]
pub struct Limp {
    pub r: Var<Ref<Ragdoll>>,
    pub p: Var<Ref<Pose>>,
    pub mask: Var<i32>,
    pub cuts: Var<i32>,
    pub spray: Var<f64>,
}
impl rt::Obj for Limp {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 128, name: "hp.Actor$Limp", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.p, to);
    }
}
#[allow(dead_code)]
impl Limp {
    pub fn new() -> Ref<Limp> {
        let it = Ref::<Limp>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

// ------------------------------------------------------------ taking hits
/// Everything about one blow.
#[derive(Default)]
#[repr(C)]
pub struct Blow {
    pub by: Var<Ref<Actor>>,
    /// What did it when nobody did, see Epitaph.
    pub why: Var<Str>,
    pub damage: Var<f64>,
    pub dx: Var<f64>,
    pub dy: Var<f64>,
    pub dz: Var<f64>,
    pub push: Var<f64>,
    pub lift: Var<f64>,
    pub sever: Var<f64>,
    pub at: Var<Ref<hits::Hit>>,
    pub gem: Var<i32>,
    pub tool: Var<Ref<items::Tool>>,
    pub heavy: Var<bool>,
    pub bullet: Var<bool>,
    pub fists: Var<bool>,
    pub magic: Var<bool>,
    pub echo: Var<bool>,
    /// Struck by one of the hero's helpers, not by the hero.
    pub aid: Var<bool>,
}
impl rt::Obj for Blow {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 129, name: "hp.Actor$Blow", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.by, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.tool, to);
    }
}
#[allow(dead_code)]
impl Blow {
    pub fn new() -> Ref<Blow> {
        let it = Ref::<Blow>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.push.set(3.); }
}

