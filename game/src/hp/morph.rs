#[allow(unused_imports)]
use crate::prelude::*;

/// A visual body with no AI. Keep saves, equipment and health on the hero.
#[derive(Default)]
#[repr(C)]
pub struct Morph {
    pub p: Fin<Ref<Player>>,
    pub body: Var<Ref<Mob>>,
    pub index: Var<i32>,
    pub time: Var<f64>,
    pub recover: Var<f64>,
    pub cool: Var<f64>,
    pub first: Var<bool>,
    pub breath_time: Var<f64>,
    pub spirits: Fin<List<Ref<Mob>>>,
    pub summon_time: Var<f64>,
}
impl rt::Obj for Morph {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 321, name: "hp.Morph", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.body, to);
        rt::cycles::see(&self.spirits, to);
    }
}
/// What all of `Morph` share.
#[derive(Default)]
pub struct MorphStatics { pub forms: Fin<Arr<actor::Kind>>, }
static MORPH_STATICS: rt::shared::Statics<MorphStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Morph {
    #[inline]
    pub fn st() -> &'static MorphStatics { MORPH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MorphStatics) {
        {
            let all: Set<actor::Kind> = Set::copy_linked(&List::of([actor::Kind::DRAGON, actor::Kind::QUEEN, actor::Kind::GOLEM, actor::Kind::LICH,
                actor::Kind::WRAITH, actor::Kind::BARROW, actor::Kind::GARGOYLE, actor::Kind::GRUK, actor::Kind::GLOB, actor::Kind::BONELING,
                actor::Kind::WOLF, actor::Kind::MIMIC, actor::Kind::WEAVER, actor::Kind::HOUND]));
            for kind in actor::Kind::values().iter() {
                if Fiend::is(kind) { all.add(kind); }
            }
            for place in place::Type::values().iter() {
                if !place.lord.get().is_null() { all.add(place.lord.get()); }
            }
            Fin::init(&Morph::st().forms, all.to_arr());
        }
    }
    pub fn new(p: &Ref<Player>) -> Ref<Morph> {
        let it = Ref::<Morph>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Player>) {
        Fin::init(&self.spirits, List::new());
        Fin::init(&self.p, p.clone());
    }
    pub fn active(&self) -> bool { !self.body.peek().is_null() }
    pub fn count(&self) -> i32 { Morph::st().forms.len() }
    pub fn start(&self) {
        self.first.set(self.p.first.get());
        self.time.set(24.);
        self.cool.set(self.recover.put(0.));
        self.change(0);
    }
    pub fn change(&self, step: i32) {
        if self.time.get() <= 0. { return; }
        self.clear_move();
        self.index.set(floor_mod(self.index.get() + step, Morph::st().forms.len()));
        let a: Ref<Actor> = self.p.a.clone();
        self.body.set(Mob::of(&self.p.g, Morph::st().forms[self.index.get()], a.m.x(), a.m.y(), a.m.z()));
        // Shrink dungeon giants to a size that fits the camera.
        let fit: f64 = min(1., 2.7 / self.body.peek().m.h());
        let mut f: Ref<Fiend> = Default::default();
        if self.body.peek().bind_to(&mut f) {
            f.asleep.set(false);
            f.stone.set(false);
        }
        self.body.peek().set_scale(self.body.peek().scale() * fit);
        self.body.peek().set_size(self.body.peek().size() * fit);
        self.body.peek().set_lord(true);
        self.body.peek().m.set_h(self.body.peek().m.h() * fit);
        self.body.peek().m.set_w(self.body.peek().m.w() * fit);
        self.p.first.set(false);
        self.p.draw_time.set(0.);
        self.sync(0.016);
        self.p.g.fx.burst(Fx::STAR, 18, a.m.x(), a.m.y() + 1., a.m.z(), 0.5, 2., 0.1, 0.5, 0xff8cf8ef_u32 as i32, 3., 0.);
    }
    pub fn end(&self) {
        if !self.body.peek().is_null() { self.p.first.set(self.first.get()); }
        self.clear_move();
        self.body.set(Ref::NULL);
        self.time.set(0.);
    }
    pub fn sync(&self, dt: f64) {
        let a: Ref<Actor> = self.p.a.clone();
        self.body.peek().set_yaw(PI - self.p.yaw.get());
        self.body.peek().m.set_x(a.m.x());
        self.body.peek().m.set_y(a.m.y());
        self.body.peek().m.set_z(a.m.z());
        self.body.peek().m.set_vx(a.m.vx());
        self.body.peek().m.set_vz(a.m.vz());
        self.body.peek().m.set_vy(a.m.vy());
        self.body.peek().m.set_ground(a.m.ground());
        if !self.body.peek().c.peek().is_null() && self.body.peek().c.peek().attack.get() >= 0.
            && self.body.peek().c.peek().attack.put(self.body.peek().c.peek().attack.get() + dt) > 0.95 { self.body.peek().c.peek().attack.set(-1.); }
        let mut f: Ref<Fiend> = Default::default();
        if self.body.peek().bind_to(&mut f) { f.morph_tick(dt); }
        self.body.get().animate(dt);
    }
    pub fn tick(&self, dt: f64) {
        if !self.active() { return; }
        if self.time.put(self.time.get() - dt) <= 0. || self.p.a.dead() || !self.p.perks.has(Perk::MORPH) || self.p.riding.mounted() {
            self.end();
            return;
        }
        self.recover.sub(dt);
        self.cool.sub(dt);
        self.p.first.set(false);
        self.sync(dt);
        let mut f: Ref<Fiend> = Default::default();
        if self.breath_time.get() > 0. && self.body.peek().bind_to(&mut f) {
            if self.p.a.stun() <= 0. && self.p.a.frozen() <= 0. {
                // In third person the crosshair can pass above a shorter foe
                // between the dragon's feet and its head.
                let close: List<Ref<Mob>> = self.targets(4., 0.85, false);
                f.breathe_as_hero(dt, &(if close.is_empty() || self.p.pitch.get().abs() > 0.42 { self.p.aim_point(20.) } else { close.get_first().mid() }));
            }
            if self.breath_time.put(self.breath_time.get() - dt) <= 0. { f.close_jaws(); }
        }
        self.allies(dt);
    }
    pub fn skill(&self) -> Move {
        match self.body.peek().kind.get() {
            actor::Kind::DRAGON => { Move::BREATH }
            actor::Kind::QUEEN => { Move::BROOD }
            actor::Kind::GOLEM => { Move::QUAKE }
            actor::Kind::LICH => { Move::RAISE }
            actor::Kind::WRAITH => { Move::SAP }
            actor::Kind::BARROW => { Move::CHARGE }
            actor::Kind::GARGOYLE => { Move::DIVE }
            actor::Kind::GRUK => { Move::BUTT }
            actor::Kind::GLOB => { Move::BOUNCE }
            actor::Kind::BONELING => { Move::SHOVE }
            actor::Kind::WOLF => { Move::POUNCE }
            actor::Kind::MIMIC => { Move::TRAP }
            actor::Kind::WEAVER => { Move::WEB }
            actor::Kind::HOUND => { Move::SHAKE }
            actor::Kind::OGRE => { Move::OGRE }
            actor::Kind::TROLL => { Move::REGEN }
            actor::Kind::BULL => { Move::HORNS }
            actor::Kind::WIDOW => { Move::RAZOR }
            actor::Kind::BASILISK => { Move::STONE }
            actor::Kind::TOAD => { Move::TONGUE }
            actor::Kind::COLOSSUS => { Move::ROOTS }
            actor::Kind::TOLLKEEPER => { Move::BELL }
            actor::Kind::HYDRA => { Move::HYDRA }
            actor::Kind::MANTICORE => { Move::STING }
            actor::Kind::DRAKE => { Move::WINGS }
            actor::Kind::HAG => { Move::BRIAR }
            actor::Kind::SALT => { Move::HOOK }
            actor::Kind::LYNX => { Move::FROST }
            actor::Kind::MOON => { Move::DUST }
            actor::Kind::SEXTON => { Move::GRAVE }
            actor::Kind::GUTTER => { Move::LUNGE }
            actor::Kind::WAX => { Move::FIRE }
            actor::Kind::SKITTER => { Move::SKITTER }
            _ => { Ex::text(ExKind::IllegalArgument, &cat!("No form for ", self.body.peek().kind.get())).throw(); }
        }
    }
    pub fn power_name(&self) -> Str {
        if self.body.peek().kind.get() == actor::Kind::DRAGON { cat!(self.body.get().down_to::<Fiend>().breath.get().name().to_lower_case(),
            " breath") } else { self.skill().title.clone() }
    }
    pub fn dragon(&self) -> bool { !self.body.peek().is_null() && self.body.peek().kind.get() == actor::Kind::DRAGON }
    pub fn draw(&self) {
        self.body.get().draw(false);
        for spirit in self.spirits.iter() { spirit.draw(false); }
    }
    pub fn clear_move(&self) {
        self.spirits.clear();
        self.breath_time.set(0.);
    }
    pub fn control(&self) {
        let g: Ref<Game> = self.p.g.clone();
        self.p.prompt.set(cat!(Epitaph::called(self.body.peek().up_to::<Actor>()), "  ", self.time.get().ceil() as i32, "s   Scroll to change   Attack   Use ",
            self.power_name(), if self.cool.get() > 0. { cat!(" ", self.cool.get().ceil() as i32, "s") } else { s!("") }));
        if Key::USE.hit(&g.win) { self.attack(true, false); } else if Key::HEAVY.hit(&g.win) { self.attack(false,
            true); } else if Key::ATTACK.held(&g.win) { self.attack(false, false); }
    }
    // Delayed impacts must belong to the same living player and form.
    pub fn after(&self, delay: f64, action: &Fun<dyn Fn()>) {
        let owner: Ref<Mob> = self.body.get();
        self.p.g.later(delay, &{
            let owner = owner.clone();
            let action = action.clone();
            let this = me(self);
            fun!(move || {
                if this.body.get() == owner && !this.p.a.dead() && this.p.a.stun() <= 0. && this.p.a.frozen() <= 0. { (action)(); }
            })
        });
    }
    pub fn pose(&self, clip: &Str, kind: i32, heavy: bool) {
        if !self.body.peek().q.peek().is_null() {
            self.body.peek().q.peek().kind.set(kind);
            self.body.peek().q.peek().attack.set(0.);
        }
        if !self.body.peek().c.peek().is_null() {
            self.body.peek().c.peek().kind.set(if clip.equals(&s!("web")) { 1 } else { 0 });
            self.body.peek().c.peek().attack.set(0.);
        }
        if !self.body.peek().f.peek().is_null() {
            if clip.equals(&s!("weapon")) { self.body.peek().f.peek().press(if heavy { 2 } else { 1 }); } else {
                self.body.peek().f.peek().play(&s!("morph"), &(if clip.equals(&s!("cast")) { Style::st().CASTUP.clone() } else { Wild::way(clip) }),
                    &Motion::st().ALL, 1.15);
            }
        }
    }
    pub fn valid(&self, o: &Ref<Mob>) -> bool {
        o.foe() && !o.dead() && o.emerging() <= 0. && !Tame::own(o.up_to::<Actor>()) && self.p.g.mobs.contains(o)
    }
    pub fn clear(&self, o: &Ref<Mob>) -> bool {
        let a: Arr<f64> = self.p.a.mid();
        let b: Arr<f64> = o.mid();
        let x: f64 = b[0] - a[0];
        let y: f64 = b[1] - a[1];
        let z: f64 = b[2] - a[2];
        let d: f64 = (x * x + y * y + z * z).sqrt();
        d < 0.01 || self.p.g.space.peek().ray(a[0], a[1], a[2], x / d, y / d, z / d, d, false).is_null()
    }
    pub fn targets(&self, reach: f64, cosine: f64, ranged: bool) -> List<Ref<Mob>> {
        let hit: List<Ref<Mob>> = List::new();
        for o in self.p.g.mobs.iter() {
            let x: f64 = o.m.x() - self.p.a.m.x();
            let z: f64 = o.m.z() - self.p.a.m.z();
            let d: f64 = hypot(x, z);
            if d > reach + o.m.w() || x * self.p.yaw.get().sin() - z * self.p.yaw.get().cos() < cosine * d || !self.valid(&o)
                || (if ranged { (o.m.y() - self.p.a.m.y()).abs() > reach || !self.clear(&o) } else { !o.reachable_from(&self.p.a) }) { continue; }
            hit.add(o.clone());
        }
        hit.sort(rt::list::by_double(|o: &Ref<Mob>| o.dist(&self.p.a)));
        hit
    }
    pub fn strike(&self, o: &Ref<Mob>, damage: f64, push: f64, magic: bool) {
        let a: Ref<Actor> = self.p.a.clone();
        let g: Ref<Game> = self.p.g.clone();
        let x: f64 = o.m.x() - a.m.x();
        let z: f64 = o.m.z() - a.m.z();
        let d: f64 = hypot(x, z) + 1e-6;
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(a.clone());
        b.magic.set(magic);
        b.damage.set(damage);
        b.push.set(push);
        b.dx.set(x / d);
        b.dz.set(z / d);
        b.heavy.set(push >= 6.);
        b.fists.set(!magic);
        o.take(&b);
        g.hud.target.set(o.up_to::<Actor>().clone());
        g.hud.target_t.set(3.);
        g.hud.hit(false);
        g.fx.burst(Fx::SPARK, 7, o.m.x(), o.m.y() + 0.55 * o.m.h(), o.m.z(), 0.16, 2., 0.09, 0.25,
            if magic { 0xffadf3ee_u32 as i32 } else { 0xffffcf86_u32 as i32 }, 2., 0.);
    }
    pub fn contact(&self, o: &Ref<Mob>) {
        let a: Ref<Actor> = self.p.a.clone();
        match self.body.peek().kind.get() {
            actor::Kind::HAG | actor::Kind::TOAD | actor::Kind::HYDRA | actor::Kind::WEAVER => { o.venom(&a, 4.); }
            actor::Kind::SEXTON => { a.set_hp(min(a.max(), a.hp() + 2.)); }
            actor::Kind::SALT | actor::Kind::LYNX => { o.set_frozen(max(o.frozen(), 0.9)); }
            actor::Kind::WIDOW => { o.set_bleeding(max(o.bleeding(), 4.)); }
            actor::Kind::WAX | actor::Kind::DRAKE => { o.set_burning(max(o.burning(), 2.)); }
            actor::Kind::MIMIC => { o.set_webbed(max(o.webbed(), 0.8)); }
            actor::Kind::MANTICORE => {
                if !self.body.peek().q.peek().is_null() && self.body.peek().q.peek().kind.get() == Wild::TAIL { o.venom(&a, 7.); }
            }
            _ => {}
        }
    }
    pub fn melee(&self, heavy: bool) {
        if self.body.peek().kind.get() == actor::Kind::LICH {
            self.pose(&s!("cast"), 0, heavy);
            self.p.g.magic.cast(if heavy { Spell::CHAIN } else { Spell::BOLT }, &self.p.a, &self.p.aim_point(40.), 1.12);
            return;
        }
        let kind: i32 = if self.body.peek().q.peek().is_null() { 0 } else if heavy && (self.body.peek().kind.get() == actor::Kind::DRAGON
            || self.body.peek().kind.get() == actor::Kind::HYDRA || self.body.peek().kind.get() == actor::Kind::MANTICORE
            || self.body.peek().kind.get() == actor::Kind::BASILISK) { Wild::TAIL } else { Wild::blow(self.body.peek(), 1.) };
        self.pose(&(if self.body.peek().kind.get() == actor::Kind::TROLL || self.body.peek().kind.get() == actor::Kind::HAG { s!("rake") } else { s!("weapon") }), kind, heavy);
        self.after(if self.body.peek().q.peek().is_null() { if heavy { 0.39 } else { 0.23 } } else { Wild::lands(kind) }, &{
            let this = me(self);
            fun!(move || {
                for o in this.targets(2. + this.body.peek().m.w(), if kind == Wild::TAIL { -1. } else if heavy { 0.12 } else { 0.50 }, false).iter() {
                    this.strike(&o, (5. + this.body.peek().kind.get().dmg.get() * 0.65) * (if heavy { 1.45 } else { 1. }), (if heavy { 7 } else { 3 }) as f64,
                        false);
                    this.contact(&o);
                    if !heavy { break; }
                }
            })
        });
    }
    pub fn attack(&self, power: bool, heavy: bool) {
        let a: Ref<Actor> = self.p.a.clone();
        let g: Ref<Game> = self.p.g.clone();
        if a.stun() > 0. || a.frozen() > 0. || self.recover.get() > 0. || power && self.cool.get() > 0. { return; }
        self.recover.set(if power { 0.87 } else if heavy { 1.02 } else { 0.65 });
        g.sound.at(&(if power { s!("spell_earth") } else { s!("slice") }), a.m.x(), a.m.y() + 1., a.m.z(), 0.75, if power { 0.85 } else { 1. });
        if !power {
            self.melee(heavy);
            return;
        }
        self.cool.set(4.5);
        let move_: Move = self.skill();
        match move_ {
            Move::BREATH => {
                self.breath_time.set(1.8);
                self.recover.set(1.8);
                g.sound.at(&s!("breath"), a.m.x(), a.m.y() + 1., a.m.z(), 1., 1.);
            }
            Move::WEB | Move::RAZOR => {
                self.pose(&s!("web"), 0, false);
                self.after(0.32, &{
                    let a = a.clone();
                    let g = g.clone();
                    let this = me(self);
                    fun!(move || {
                        let close: List<Ref<Mob>> = this.targets(5., 0.92, true);
                        let origin: Arr<f64> = a.mid();
                        let to: Arr<f64> = if close.is_empty() || this.p.pitch.get().abs() > 0.42 { this.p.aim_point(25.) } else { close.get_first().mid() };
                        let x: f64 = to[0] - origin[0];
                        let y: f64 = to[1] - origin[1];
                        let z: f64 = to[2] - origin[2];
                        let t: f64 = max(0.05, (x * x + y * y + z * z).sqrt() / 19.);
                        g.web_8(&a, origin[0], origin[1], origin[2], x / t, y / t + 4.9 * t, z / t, move_ == Move::RAZOR);
                    })
                });
            }
            Move::RAISE | Move::BROOD | Move::BELL => {
                self.pose(&s!("cast"), Wild::CALL, true);
                if move_ == Move::BELL {
                    g.sound.at(&s!("bell"), a.m.x(), a.m.y() + 1., a.m.z(), 1., 0.7);
                    self.impact(move_);
                }
                self.after(0.4, &{
                    let this = me(self);
                    fun!(move || {
                        this.summon(if move_ == Move::BROOD { actor::Kind::SKITTER } else { actor::Kind::BONELING }, if move_ == Move::RAISE { 4 } else { 3 });
                    })
                });
            }
            Move::REGEN => {
                self.pose(&s!("roar"), Wild::CALL, true);
                for i in 1..=5 {
                    self.after(i as f64 * 0.48, &{
                        let a = a.clone();
                        let g = g.clone();
                        fun!(move || {
                            if a.burning() <= 0. {
                                a.set_hp(min(a.max(), a.hp() + 1.4));
                                g.fx.burst(Fx::STAR, 8, a.m.x(), a.m.y() + 1., a.m.z(), 0.5, 1., 0.14, 0.45, 0xff86f087_u32 as i32, 3., 0.);
                            }
                        })
                    });
                }
            }
            Move::BRIAR | Move::GRAVE => {
                self.pose(&s!("cast"), 0, true);
                for o in self.targets((if move_ == Move::GRAVE { 10 } else { 13 }) as f64, 0.72, true).iter() {
                    let x: f64 = o.m.x();
                    let y: f64 = o.m.y();
                    let z: f64 = o.m.z();
                    g.fx.floor(&s!("Magic Circle"), x, y + 0.08, z, 1.4, 0., 0.68,
                        if move_ == Move::GRAVE { 0xffa695dd_u32 as i32 } else { 0xff73ae52_u32 as i32 }, 3.);
                    self.after(0.63, &{
                        let o = o.clone();
                        let g = g.clone();
                        let this = me(self);
                        fun!(move || {
                            if !this.valid(&o) || !this.clear(&o) || hypot(o.m.x() - x, o.m.z() - z) > 1.5 || (o.m.y() - y).abs() > 1. { return; }
                            this.strike(&o, 13., 0., true);
                            o.set_webbed(2.8);
                            this.contact(&o);
                            g.fx.burst(Fx::CHUNK, 24, x, y + 0.2, z, 0.65, 4., 0.13, 0.64, 0xff776941_u32 as i32, 0., 6.);
                        })
                    });
                }
            }
            Move::HYDRA => {
                self.pose(&s!("weapon"), Wild::BITE, true);
                for i in 0..3 {
                    let head: i32 = i;
                    self.after(0.16 + 0.23 * i as f64, &{
                        let this = me(self);
                        fun!(move || {
                            if head < 2 { this.body.get().down_to::<Fiend>().snap.set(head, 0.5); }
                            for o in this.targets(3.7, 0.24, false).iter() {
                                this.strike(&o, 7., 1., false);
                                this.contact(&o);
                                break;
                            }
                        })
                    });
                }
            }
            Move::TONGUE | Move::HOOK => {
                self.pose(&s!("whip"), Wild::BITE, true);
                self.after(0.28, &{
                    let this = me(self);
                    fun!(move || {
                        let near: List<Ref<Mob>> = this.targets((if move_ == Move::HOOK { 10 } else { 8 }) as f64, 0.94, false);
                        let o: Ref<Mob> = if near.is_empty() { Ref::NULL } else { near.get_first() };
                        this.body.get().down_to::<Fiend>().morph_pull(o.up_to::<Actor>());
                        if !o.is_null() {
                            this.strike(&o, 11., 0., false);
                            this.contact(&o);
                            o.set_webbed(1.3);
                        }
                    })
                });
            }
            _ => {
                let rush: bool = match move_ {
                    Move::CHARGE | Move::HORNS | Move::DIVE | Move::STING | Move::LUNGE | Move::POUNCE | Move::FROST | Move::BOUNCE | Move::SKITTER => { true }
                    _ => { false }
                };
                let clip: Str = match move_ {
                    Move::WINGS => { s!("buffet") }
                    Move::BUTT | Move::HORNS | Move::SHOVE => { s!("butt") }
                    Move::SAP => { s!("cast") }
                    _ => { if rush { s!("lunge") } else { s!("slam") } }
                };
                self.pose(&clip, if rush { Wild::RAM } else if move_ == Move::SHAKE { Wild::SHAKE } else { Wild::STOMP }, true);
                if rush {
                    let speed: f64 = (if move_ == Move::LUNGE { 10 } else { 16 }) as f64;
                    a.m.set_vx(self.p.yaw.get().sin() * speed);
                    a.m.set_vz(-self.p.yaw.get().cos() * speed);
                    if move_ != Move::HORNS && move_ != Move::CHARGE && move_ != Move::LUNGE { a.m.set_vy((if move_ == Move::DIVE
                        || move_ == Move::STING { 5 } else { 3 }) as f64); }
                }
                self.after(if rush { 0.25 } else { 0.39 }, &{
                    let this = me(self);
                    fun!(move || { this.impact(move_); })
                });
            }
        }
    }
    pub fn impact(&self, move_: Move) {
        let a: Ref<Actor> = self.p.a.clone();
        let g: Ref<Game> = self.p.g.clone();
        let ranged: bool = move_ == Move::STONE || move_ == Move::DUST || move_ == Move::SAP || move_ == Move::BELL;
        let ring: bool = match move_ {
            Move::ROOTS | Move::OGRE | Move::QUAKE | Move::FIRE | Move::BOUNCE | Move::BELL | Move::DUST => { true }
            _ => { false }
        };
        let color: i32 = match move_ {
            Move::FIRE => { 0xffff7c24_u32 as i32 }
            Move::STONE => { 0xff9cffe4_u32 as i32 }
            Move::DUST => { 0xffd4ed85_u32 as i32 }
            Move::SAP => { 0xffb187fd_u32 as i32 }
            Move::FROST => { 0xff85ddff_u32 as i32 }
            Move::ROOTS => { 0xff8cba56_u32 as i32 }
            _ => { 0xffffc782_u32 as i32 }
        };
        let range: f64 = if move_ == Move::STONE { 13. } else if ranged { 8. } else if ring { 4.5 } else if move_ == Move::WINGS { 6. } else { 3.3 };
        if ring {
            g.fx.floor(&s!("Magic Circle"), a.m.x(), a.m.y() + 0.08, a.m.z(), range, self.p.yaw.get(), 0.48, color, 3.);
        }
        g.fx.burst(if move_ == Move::FIRE { g.fx.or(&s!("Fire"), Fx::SPARK) } else { Fx::PUFF }, 24, a.m.x(), a.m.y() + 0.35, a.m.z(), 0.7, 4., 0.18, 0.46,
            color, 2., 0.);
        for o in self.targets(range, if ring { -1. } else if move_ == Move::STONE { 0.8 } else { 0.18 }, ranged).iter() {
            self.strike(&o, if move_ == Move::BELL { 6. } else { 12. + self.body.peek().kind.get().dmg.get() * 0.7 },
                (if move_ == Move::WINGS { 12 } else if ring { 7 } else if ranged { 0 } else { 4 }) as f64, ranged);
            match move_ {
                Move::SAP => {
                    self.p.mana.set(min(self.p.max_mana(), self.p.mana.get() + 7.));
                    o.set_stun(1.2);
                }
                Move::STONE => {
                    o.set_frozen(3.2);
                    g.fx.burst(Fx::STAR, 18, o.m.x(), o.m.y() + 1., o.m.z(), 0.3, 2., 0.14, 0.8, color, 4., 0.);
                }
                Move::STING => { o.venom(&a, 7.); }
                Move::DUST => {
                    o.set_stun(2.7);
                    o.set_webbed(2.7);
                }
                Move::FROST => {
                    o.set_frozen(2.);
                    g.magic.snow(o.m.x(), o.m.y() + 0.4, o.m.z(), 1., 15);
                }
                Move::FIRE => { o.set_burning(4.); }
                Move::TRAP => {
                    o.set_webbed(3.);
                    o.set_bleeding(2.);
                }
                Move::SHAKE => {
                    o.set_bleeding(3.);
                    o.set_stun(1.);
                }
                Move::LUNGE => {
                    let n: i32 = min(2, o.purse());
                    if n > 0 && !o.dead() {
                        o.purse.sub(n);
                        self.p.bag.add(&items::Stack::new_2(Items::PESO, n));
                    }
                }
                Move::ROOTS => {
                    o.set_webbed(2.4);
                    o.m.set_vy(5.);
                }
                Move::BOUNCE => {
                    o.set_webbed(1.4);
                    o.m.set_vy(6.);
                }
                Move::CHARGE | Move::HORNS => {
                    o.m.set_vy(4.);
                    o.set_stun(1.6);
                }
                Move::WINGS => { o.m.set_vy(5.); }
                Move::SKITTER => { o.set_bleeding(2.); }
                Move::DIVE | Move::QUAKE | Move::OGRE => {
                    o.set_stun(1.4);
                    o.m.set_vy(6.);
                }
                _ => { o.set_stun(1.); }
            }
        }
    }
    // Short-lived spectral allies have no loot, save entries or independent AI.
    pub fn summon(&self, kind: actor::Kind, number: i32) {
        self.spirits.clear();
        self.summon_time.set(2.8);
        let a: Ref<Actor> = self.p.a.clone();
        for i in 0..number {
            let angle: f64 = self.p.yaw.get() + PI * 2. * i as f64 / number as f64;
            let mut x: f64 = a.m.x() + angle.sin() * 1.3;
            let mut z: f64 = a.m.z() - angle.cos() * 1.3;
            if self.p.g.world.peek().solid_at(x, a.m.y() + 0.6, z) {
                x = a.m.x();
                z = a.m.z();
            }
            let s: Ref<Mob> = Mob::of(&self.p.g, kind, x, a.m.y(), z);
            s.ghost.set(2.);
            s.set_vis(0.8);
            s.set_scale(s.scale() * 0.75);
            s.set_cool(0.);
            self.spirits.add(s.clone());
            s.animate(0.016);
        }
    }
    pub fn allies(&self, dt: f64) {
        if self.spirits.is_empty() { return; }
        if self.summon_time.put(self.summon_time.get() - dt) <= 0. {
            self.spirits.clear();
            return;
        }
        let mut i: i32 = 0;
        let near: List<Ref<Mob>> = self.targets(10., -1., false);
        for s in self.spirits.iter() {
            if !near.is_empty() {
                let o: Ref<Mob> = near.get(rt::num::inc(&mut i) % near.size());
                let x: f64 = o.m.x() - s.m.x();
                let z: f64 = o.m.z() - s.m.z();
                let d: f64 = hypot(x, z) + 1e-6;
                s.set_yaw(x.atan2(z));
                if d > 1.1 {
                    let step: f64 = min(dt * 7., d - 1.);
                    if self.p.g.space.peek().ray(s.m.x(), s.m.y() + 0.6, s.m.z(), x / d, 0., z / d, step + 0.1, false).is_null() {
                        s.m.set_x(s.m.x() + step * x / d);
                        s.m.set_z(s.m.z() + step * z / d);
                    }
                } else if s.cool() <= 0. && self.valid(&o) && o.reachable_from(s.up_to::<Actor>()) {
                    if !s.f.peek().is_null() { s.f.peek().press(1); }
                    if !s.c.peek().is_null() { s.c.peek().attack.set(0.); }
                    self.strike(&o, 6., 1., true);
                    s.set_cool(0.8);
                }
            }
            s.set_cool(max(0., s.cool() - dt));
            s.animate(dt);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move(pub i16);
#[derive(Default)]
pub struct MoveData { pub title: Fin<Str>, }
rt::kinds!(Move, MoveData, MoveStatics, "hp.Morph.Move", ["BREATH", "BROOD", "QUAKE", "RAISE", "SAP", "CHARGE", "DIVE", "BUTT", "BOUNCE", "SHOVE", "POUNCE",
    "TRAP", "WEB", "SHAKE", "OGRE", "REGEN", "HORNS", "RAZOR", "STONE", "TONGUE", "ROOTS", "BELL", "HYDRA", "STING", "WINGS", "BRIAR", "HOOK", "FROST", "DUST",
    "GRAVE", "LUNGE", "FIRE", "SKITTER"]);
/// What all of `Move` share.
#[derive(Default)]
pub struct MoveStatics { pub all: rt::shared::Kinds<Move, MoveData>, }
static MOVE_STATICS: rt::shared::Statics<MoveStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Move {
    pub const BREATH: Move = Move(0);
    pub const BROOD: Move = Move(1);
    pub const QUAKE: Move = Move(2);
    pub const RAISE: Move = Move(3);
    pub const SAP: Move = Move(4);
    pub const CHARGE: Move = Move(5);
    pub const DIVE: Move = Move(6);
    pub const BUTT: Move = Move(7);
    pub const BOUNCE: Move = Move(8);
    pub const SHOVE: Move = Move(9);
    pub const POUNCE: Move = Move(10);
    pub const TRAP: Move = Move(11);
    pub const WEB: Move = Move(12);
    pub const SHAKE: Move = Move(13);
    pub const OGRE: Move = Move(14);
    pub const REGEN: Move = Move(15);
    pub const HORNS: Move = Move(16);
    pub const RAZOR: Move = Move(17);
    pub const STONE: Move = Move(18);
    pub const TONGUE: Move = Move(19);
    pub const ROOTS: Move = Move(20);
    pub const BELL: Move = Move(21);
    pub const HYDRA: Move = Move(22);
    pub const STING: Move = Move(23);
    pub const WINGS: Move = Move(24);
    pub const BRIAR: Move = Move(25);
    pub const HOOK: Move = Move(26);
    pub const FROST: Move = Move(27);
    pub const DUST: Move = Move(28);
    pub const GRAVE: Move = Move(29);
    pub const LUNGE: Move = Move(30);
    pub const FIRE: Move = Move(31);
    pub const SKITTER: Move = Move(32);
    #[inline]
    pub fn st() -> &'static MoveStatics { MOVE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MoveStatics) {
        st.all.make(33, Move);
        Move::BREATH.construct(&s!("Breath"));
        Move::BROOD.construct(&s!("Hatch brood"));
        Move::QUAKE.construct(&s!("Quake"));
        Move::RAISE.construct(&s!("Raise dead"));
        Move::SAP.construct(&s!("Drain magic"));
        Move::CHARGE.construct(&s!("Tusk rush"));
        Move::DIVE.construct(&s!("Stone dive"));
        Move::BUTT.construct(&s!("Headbutt"));
        Move::BOUNCE.construct(&s!("Slime burst"));
        Move::SHOVE.construct(&s!("Shield bash"));
        Move::POUNCE.construct(&s!("Pack leap"));
        Move::TRAP.construct(&s!("Snap shut"));
        Move::WEB.construct(&s!("Spit silk"));
        Move::SHAKE.construct(&s!("Bone shake"));
        Move::OGRE.construct(&s!("Hammer slam"));
        Move::REGEN.construct(&s!("Regrow"));
        Move::HORNS.construct(&s!("Horn charge"));
        Move::RAZOR.construct(&s!("Razor silk"));
        Move::STONE.construct(&s!("Stone gaze"));
        Move::TONGUE.construct(&s!("Tongue lash"));
        Move::ROOTS.construct(&s!("Root shock"));
        Move::BELL.construct(&s!("Death knell"));
        Move::HYDRA.construct(&s!("Triple bite"));
        Move::STING.construct(&s!("Scorpion dive"));
        Move::WINGS.construct(&s!("Wing buffet"));
        Move::BRIAR.construct(&s!("Briar snare"));
        Move::HOOK.construct(&s!("Anchor hook"));
        Move::FROST.construct(&s!("Frost pounce"));
        Move::DUST.construct(&s!("Sleep dust"));
        Move::GRAVE.construct(&s!("Grave snare"));
        Move::LUNGE.construct(&s!("Cutpurse lunge"));
        Move::FIRE.construct(&s!("Wax eruption"));
        Move::SKITTER.construct(&s!("Barbed leap"));
    }
    pub fn construct(self, name: &Str) { Fin::init(&self.title, name.clone()); }
}

