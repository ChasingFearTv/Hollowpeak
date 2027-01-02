#[allow(unused_imports)]
use crate::prelude::*;

/// The person at the keyboard: movement, camera, harvesting, building by hand, and fighting.
#[derive(Default)]
#[repr(C)]
pub struct Player {
    pub g: Fin<Ref<Game>>,
    pub a: Fin<Ref<Actor>>,
    pub riding: Fin<Ref<Riding>>,
    pub radial: Fin<Ref<Radial>>,
    pub bag: Fin<Ref<Bag>>,
    pub slot: Var<i32>,
    pub yaw: Var<f64>,
    pub pitch: Var<f64>,
    pub spawn_x: Var<f64>,
    pub spawn_y: Var<f64>,
    pub spawn_z: Var<f64>,
    pub rush: Var<f64>,
    pub first: Var<bool>,
    pub sprinting: Var<bool>,
    pub crouch: Var<bool>,
    pub climbing: Var<bool>,
    pub gliding: Var<bool>,
    pub lock: Var<Ref<Actor>>,
    /// What the crosshair rests on, and how far breaking it has come (0 to 1).
    pub look: Var<Ref<space::Ray>>,
    pub progress: Var<f64>,
    pub facing: Var<Ref<Mob>>,
    /// Shape used when placing blocks by hand, see Build.SHAPES.
    pub shape: Var<i32>,
    pub breath: Var<f64>,
    pub regen: Var<f64>,
    pub eating: Var<f64>,
    pub combat: Var<f64>,
    pub prompt: Var<Str>,
    pub dist: Var<f64>,
    pub pivot_y: Var<f64>,
    pub shoulder: Var<f64>,
    pub fov_kick: Var<f64>,
    pub coyote: Var<f64>,
    pub jump_held: Var<f64>,
    pub wall_push: Var<f64>,
    pub hold_l: Var<f64>,
    pub place_t: Var<f64>,
    pub step_up: Var<f64>,
    pub swing_t: Var<f64>,
    pub mantle: Var<f64>,
    pub wx: Var<f64>,
    pub wz: Var<f64>,
    pub dig_t: Var<f64>,
    pub last_fx: Var<f64>,
    pub glide_lock: Var<f64>,
    pub side_step: Var<f64>,
    pub cam_x: Var<f64>,
    pub cam_y: Var<f64>,
    pub cam_z: Var<f64>,
    pub mx: Var<i32>,
    pub my: Var<i32>,
    pub mz: Var<i32>,
    pub heavy_done: Var<bool>,
    pub swing_id: Var<i32>,
    pub kick: Var<f32>,
    pub shake_amt: Var<f64>,
    pub bob: Var<f64>,
    /// One frame of control. active is false while a menu is open; the body keeps moving and animating.
    pub morph: Fin<Ref<Morph>>,
    pub arrow: Var<i32>,
    pub draw_time: Var<f64>,
    // ------------------------------------------------------------ holding on to somebody
    /// How far the mouse was just thrown to one side: with somebody locked it moves on to the next one there.
    pub flick: Var<f64>,
    pub flick_rest: Var<f64>,
    /// The boat the player is in, or null.
    pub boat: Var<Ref<Boat>>,
    pub boat_yaw: Var<f64>,
    /// The second jump of this flight is used up.
    pub air_step: Var<bool>,
    pub fox_step: Var<bool>,
    pub dodge_x: Var<f64>,
    pub dodge_z: Var<f64>,
    pub pull_t: Var<f64>,
    pub pull_for: Var<f64>,
    pub pull: Var<Arr<f64>>,
    /// The fallen body the hero looks at, when there is something to take.
    pub remains: Var<Ref<Mob>>,
    pub shooting: Var<f64>,
    // ------------------------------------------------------------ magic and clothing
    /// Magic power, how well each spell is known (0 not at all, up to 5), and the rest each still needs.
    pub mana: Var<f64>,
    pub knows: Fin<Arr<i32>>,
    pub rests: Fin<Arr<f64>>,
    pub spell: Var<Spell>,
    pub mana_rest: Var<f64>,
    /// The five skills in the order of Skill, with everything the cards add; 10 is ordinary.
    pub stats: Fin<Arr<i32>>,
    /// The skills the hero was born with. After changing them call limits().
    pub born: Fin<Arr<i32>>,
    pub growth: Fin<Ref<Growth>>,
    /// Recipes, enchantments and books the hero knows, and potions at work.
    pub lore: Fin<Ref<Lore>>,
    /// The cards of the hero, see Perk.
    pub perks: Fin<Ref<Perks>>,
    /// Small old things worn beside the armor.
    pub trinkets: Fin<Ref<trinket::Set>>,
    pub horn_t: Var<f64>,
    /// Steps of one HP or ten stamina/mana that level-ups have added to health, stamina and magic power.
    pub grown: Fin<Arr<i32>>,
    /// How much the armor slows its wearer, 0 for cloth.
    pub load: Var<f64>,
    pub paired: Var<bool>,
    pub mend: Var<f64>,
    pub effect_hit: Var<i32>,
    pub empty: Var<bool>,
    pub drawn: Var<Ref<items::Tool>>,
    pub last_phase: Var<f64>,
    /// The own arms as seen in first person.
    pub hands: Fin<Ref<Hands>>,
    pub within: Var<f64>,
    pub bow: Var<f64>,
    pub bow_to: Var<Arr<f64>>,
    pub near: Var<f64>,
}
impl rt::Obj for Player {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 347, name: "hp.Player", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.a, to);
        rt::cycles::see(&self.riding, to);
        rt::cycles::see(&self.radial, to);
        rt::cycles::see(&self.bag, to);
        rt::cycles::see(&self.lock, to);
        rt::cycles::see(&self.look, to);
        rt::cycles::see(&self.facing, to);
        rt::cycles::see(&self.morph, to);
        rt::cycles::see(&self.boat, to);
        rt::cycles::see(&self.pull, to);
        rt::cycles::see(&self.remains, to);
        rt::cycles::see(&self.knows, to);
        rt::cycles::see(&self.rests, to);
        rt::cycles::see(&self.spell, to);
        rt::cycles::see(&self.stats, to);
        rt::cycles::see(&self.born, to);
        rt::cycles::see(&self.growth, to);
        rt::cycles::see(&self.lore, to);
        rt::cycles::see(&self.perks, to);
        rt::cycles::see(&self.trinkets, to);
        rt::cycles::see(&self.grown, to);
        rt::cycles::see(&self.drawn, to);
        rt::cycles::see(&self.hands, to);
        rt::cycles::see(&self.bow_to, to);
    }
}
/// What all of `Player` share.
#[derive(Default)]
pub struct PlayerStatics { pub ROMAN: Fin<Arr<Str>>, }
static PLAYER_STATICS: rt::shared::Statics<PlayerStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Player {
    pub const CLOSEST: f32 = 1.6;
    pub const FARTHEST: f32 = 10.;
    #[inline]
    pub fn st() -> &'static PlayerStatics { PLAYER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlayerStatics) { Fin::init(&st.ROMAN, arr![s!(""), s!("I"), s!("II"), s!("III"), s!("IV"), s!("V")]); }
    pub fn new(g: &Ref<Game>, x: f64, y: f64, z: f64) -> Ref<Player> {
        let it = Ref::<Player>::alloc(); it.construct(g, x, y, z); it
    }
    pub fn construct(&self, g: &Ref<Game>, x: f64, y: f64, z: f64) {
        Fin::init(&self.radial, Radial::new(&me(self)));
        Fin::init(&self.bag, Bag::new_2(36, true));
        self.pitch.set(-0.12);
        self.breath.set(20.);
        self.eating.set(-1.);
        self.dist.set(4.);
        self.pivot_y.set(f64::NAN);
        self.shoulder.set(0.4);
        self.mz.set(i32::MIN);
        Fin::init(&self.morph, Morph::new(&me(self)));
        self.arrow.set(Items::ARROW);
        self.dodge_z.set(1.);
        self.pull_t.set(-1.);
        self.mana.set(60.);
        Fin::init(&self.knows, Arr::<i32>::new(Spell::values().len()));
        Fin::init(&self.rests, Arr::<f64>::new(Spell::values().len()));
        Fin::init(&self.stats, arr![10, 10, 10, 10, 10]);
        Fin::init(&self.born, arr![10, 10, 10, 10, 10]);
        Fin::init(&self.trinkets, trinket::Set::new(&me(self)));
        Fin::init(&self.grown, Arr::<i32>::new(3));
        self.effect_hit.set(-1);
        self.near.set(4.);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.riding, Riding::new(&me(self)));
        Fin::init(&self.a, Actor::new(g, actor::Kind::HERO, x, y, z));
        Fin::init(&self.hands, Hands::new(&me(self)));
        self.first.set(!g.opt.is_null() && g.opt.first.get());
        Fin::init(&self.growth, Growth::new(g));
        Fin::init(&self.lore, Lore::new(g));
        Fin::init(&self.perks, Perks::new(g));
        self.perks.lore.set(self.lore.clone());
        self.a.set_yaw(PI);
        self.a.looks(&Person::new());
        self.starter();
        self.spawn_x.set(x);
        self.spawn_y.set(y);
        self.spawn_z.set(z);
    }
    /// What the hero looks at: a kind of creature, a voxel as a number, or null.
    pub fn seen(&self) -> Any {
        if !self.facing.peek().is_null() { Any::of(self.facing.peek().kind.get()) } else if !self.g.decor.facing.peek().is_null() { Any::of(self.g.decor.facing.get()) } else if !self.look.peek().is_null() { Any::of(self.look.peek().v.get() & 0xffff) } else { Any::NULL }
    }
    /// Plain travelling clothes to begin with.
    pub fn starter(&self) {
        let made: Arr<i32> = arr![-1, 0, 1, 2, 1, -1];
        let dye: Arr<i32> = arr![0, 0x2f8a94, 0x5e4c3e, -1, 0xa83a32, -1];
        for k in wear::Slot::values().iter() {
            let i: i32 = k.ordinal();
            if made[i] < 0 { continue; }
            let w: Ref<Wear> = Wear::new(k, made[i], if k == wear::Slot::CLOAK { Rarity::UNCOMMON } else { Rarity::COMMON }, wear::Boon::NONE);
            w.dye.set(dye[i]);
            self.a.worn.set(i, w.clone());
        }
    }
    pub fn held(&self) -> Ref<items::Stack> { self.bag.s[self.slot.get()].clone() }
    pub fn tool(&self) -> Ref<items::Tool> {
        let s: Ref<items::Stack> = self.held();
        if s.is_null() { Ref::NULL } else { s.tool.get() }
    }
    pub fn shake(&self, v: f64) {
        if self.g.opt.shake.get() { self.shake_amt.set(min(1., self.shake_amt.get() + v)); }
    }
    pub fn bow(&self, dt: f64) {
        if Key::USE.hit(&self.g.win) {
            self.arrow.set(if self.arrow.get() == Items::VENOM_ARROW { Items::ARROW } else { self.arrow.get() + 1 });
        }
        {
            let mut i: i32 = 0;
            while i < 4 && !self.g.creative.get() && self.bag.count(self.arrow.get()) == 0 {
                self.arrow.set(if self.arrow.get() == Items::VENOM_ARROW { Items::ARROW } else { self.arrow.get() + 1 });
                i += 1;
            }
        }
        self.prompt.set(cat!(Items::st().DEF[self.arrow.get()].clone().name, "  ",
            if self.g.creative.get() { cat!(s!("")) } else { cat!(self.bag.count(self.arrow.get())) }, "    ", if self.draw_time.get() > 0. { cat!("Draw ",
            (100. * self.draw_time.get()) as i32, "%") } else { s!("Hold Attack to draw   Use to change tip") }));
        if Key::ATTACK.held(&self.g.win) { self.draw_time.set(min(1., self.draw_time.get() + dt * 1.25)); } else if self.draw_time.get() > 0. {
            if self.g.creative.get() || self.bag.take(self.arrow.get(), 1) {
                self.g.arrow(&self.a, &self.aim_point(90.), self.arrow.get(), self.draw_time.get());
                self.a.f.peek().play(&s!("loose"), &Style::st().CASTUP, &Motion::st().UPPER, 2.5);
            } else { self.g.toast(&s!("Out of arrows")); }
            self.draw_time.set(0.);
        }
    }
    pub fn update(&self, dt: f64, mut active: bool) {
        if self.g.creative.get() { self.replenish(); }
        self.morph.tick(dt);
        if !active || self.held().is_null() || self.held().id.get() != Items::BOW || self.a.dead() || self.a.stun() > 0. || self.g.build.on.get()
            || self.climbing.get() { self.draw_time.set(0.); }
        let w: Ref<Window> = self.g.win.clone();
        let f: Ref<Fighter> = self.a.f.get();
        let in_: Ref<Mover3> = Mover3::new();
        self.prompt.set(Str::NULL);
        self.a.set_stun(rt::names::max(0., self.a.stun() - dt));
        self.riding.companions(dt);
        if self.a.dead() {
            self.radial.update(dt, false);
            self.a.animate(dt);
            return;
        }
        if self.a.dead() { self.pull_t.set(-1.); } else {
            let wind: i32 = self.charm(Charm::RENEWAL);
            let owl: i32 = self.charm(Charm::OWL);
            let ward: i32 = self.charm(Charm::FIREWARD);
            if wind > 0 && self.a.hp() < self.a.max() / 3. { self.a.set_hp(min(self.a.max() / 3., self.a.hp() + dt * wind as f64 * 0.6)); }
            if ward > 0 && self.a.burning() > 0. { self.a.set_burning(self.a.burning() - dt * min(2., ward as f64 * 0.3)); }
            if owl > 0 && self.g.dark_at(&self.a) {
                self.g.light(self.a.m.x(), self.a.m.y() + 1.9, self.a.m.z(), 0.26 * owl as f64, 0.32 * owl as f64, 0.24 * owl as f64, (9 + 4 * owl) as f64);
            }
            self.growth.walked(&self.a.m, dt);
        }
        self.mend.add(dt);
        if self.mend.get() > 5. {
            self.mend.set(0.);
            self.clothes();
            for q in self.bag.s.iter() {
                if !q.is_null() && !q.tool.peek().is_null() && q.tool.peek().used.get() > 0 {
                    if Materials::mends(q.tool.peek()) { q.tool.peek().used.sub(1); }
                    if self.a.burning() > 0. && q.tool.get() == self.tool() && Materials::burns(q.tool.peek()) { self.wear(q.tool.peek(), 8); }
                }
            }
        }
        let h: Ref<items::Stack> = self.held();
        let t: Ref<items::Tool> = self.tool();
        if self.a.tool.get() != t {
            self.a.hold(&t);
            self.eating.set(-1.);
            self.g.sound.ui(&s!("click"), 0.25, 0.8);
        }
        self.pair(&t);
        let gun: Ref<Gun> = if t.is_null() { Ref::NULL } else { t.weapon.gun.get() };
        let building: bool = self.g.build.on.get();
        let want_aim: bool = !self.morph.active() && active && !gun.is_null() && Key::USE.held(&w) && !building;
        let melee: bool = !t.is_null() && gun.is_null();
        self.combat.set(rt::names::max(0., self.combat.get() - dt));
        let wheel: bool = self.radial.update(dt, active && !building);
        if wheel { active = false; }
        if active { self.look(&w, want_aim && !self.riding.mounted(), dt); }
        self.magic(dt, active);
        self.trinkets.update(dt);
        if self.riding.mounted() {
            if active { self.views(&w); }
            self.riding.update(dt, active);
            self.a.animate(dt);
            self.body(dt);
            self.camera(dt, false, false);
            return;
        }
        let mut ix: f64 = 0.;
        let mut iz: f64 = 0.;
        if active {
            ix = ((if Key::RIGHT.held(&w) { 1 } else { 0 }) - (if Key::LEFT.held(&w) { 1 } else { 0 })) as f64;
            iz = ((if Key::FORWARD.held(&w) { 1 } else { 0 }) - (if Key::BACK.held(&w) { 1 } else { 0 })) as f64;
        }
        if self.g.ease.onward(active) { iz = 1.; }
        let il: f64 = hypot(ix, iz);
        if il > 1. {
            ix /= il;
            iz /= il;
        }
        let fx: f64 = self.yaw.get().sin();
        let fz: f64 = -self.yaw.get().cos();
        let rx: f64 = self.yaw.get().cos();
        let rz: f64 = self.yaw.get().sin();
        in_.x.set(fx * iz + rx * ix);
        in_.z.set(fz * iz + rz * ix);
        in_.on.set(il > 0.);
        if active && !self.morph.active() { self.views(&w); }
        if active && Key::DECOR.hit(&w) && self.boat.peek().is_null() && !building { self.g.decor.toggle(); }
        if active && Key::STYLE.hit(&w) && !t.is_null() && gun.is_null() && !building {
            if Key::CROUCH.held(&w) && Player::light(&t) {
                self.paired.set(!self.paired.get());
                self.pair(&t);
                self.g.toast(&(if !self.paired.get() { s!("Single weapon") } else if self.a.second.peek().is_null() { s!("Dual wield on. Put a light weapon in the next slot and remove your shield") } else { cat!("Dual wielding ", self.a.second.peek().name.get()) }));
            } else if !self.a.second.peek().is_null() { self.g.toast(&s!("Sneak and change style to stop dual wielding")); } else {
                t.weapon.next_style();
                f.flow.change();
                self.g.style(&t.weapon.style());
            }
        } else if active && Key::STYLE.hit(&w) && gun.is_null() && !building {
            f.weapon.peek().next_style();
            f.flow.change();
            self.g.style(&f.weapon.peek().style());
        }
        if active && Key::LOCK.hit(&w) && !building { self.lock_on(); }
        self.g.ease.update(dt, active);
        if active && Key::PICK.hit(&w) && !building && !self.look.peek().is_null() { self.pick(Blocks::what(self.look.peek().v.get())); }
        self.set_held(dt);
        self.crouch.set(active && Key::CROUCH.held(&w) && !self.a.f.peek().travel.swim.get());
        f.travel.crouch.add(((if self.crouch.get() { 1 } else { 0 }) as f64 - f.travel.crouch.get()) * min(1., dt * 12.));
        let can: bool = f.stamina.get() > 1. && f.tired.get() <= 0.;
        self.sprinting.set(active && Key::SPRINT.held(&w) && in_.on.get() && can && !want_aim && !self.crouch.get() && f.attack.peek().is_null()
            && !f.guard.get());
        if self.sprinting.get() && !self.g.creative.get() {
            f.stamina.set(f.stamina.get() - dt * (26. * f.recover.get() + 6. * self.perks.less(perk::Bonus::SPRINT)));
        }
        // the fighter wins back 26 a second and more, so running costs 6
        self.travel(&in_, active, dt, want_aim, building);
        self.target();
        if self.morph.active() {
            f.guard.set(f.aiming.put(false));
            self.progress.set(0.);
            if active { self.morph.control(); }
        } else if !self.boat.peek().is_null() {
            self.progress.set(0.);
            f.guard.set(f.aiming.put(false));
        } else if active {
            if building {
                self.progress.set(0.);
                f.guard.set(false);
                f.aiming.set(false);
            } else if self.g.decor.control(true) {
                self.progress.set(0.);
                f.guard.set(f.aiming.put(false));
                if f.playing(&s!("dig")) { f.stop_play(); }
                if self.eating.get() >= 0. {
                    self.eating.set(-1.);
                    f.stop_play();
                }
            } else if !h.is_null() && h.id.get() == Items::BOW && !self.riding.mounted() && !self.climbing.get()
                && self.a.stun() <= 0. { self.bow(dt); } else { self.hands(&h, &t, &gun, melee, want_aim, dt); }
        } else {
            self.progress.set(0.);
            f.guard.set(f.aiming.put(false));
        }
        if !gun.is_null() {
            let ammo: i32 = if t.type_.get() == items::Type::SCATTER { Items::SHELLS } else { Items::SHOT };
            let spare: i32 = if self.g.creative.get() { 999 } else { self.bag.count(ammo) };
            let used: i32 = gun.reload_step(dt * (1. + self.perks.of(perk::Bonus::RELOAD)), spare);
            if used > 0 && !self.g.creative.get() { self.bag.take(ammo, used); }
        }
        if self.riding.mounted() {
            self.a.animate(dt);
            self.body(dt);
            self.camera(dt, false, false);
            return;
        }
        self.face(&in_, want_aim, building, dt);
        if !self.morph.active() {
            self.a.strikes(self.g.mobs.up_to::<Actor>());
            self.reap();
        }
        self.a.animate(dt);
        self.steps(dt);
        self.body(dt);
        self.camera(dt, want_aim, building);
    }
    pub fn look(&self, w: &Ref<Window>, aim: bool, dt: f64) {
        let s: f64 = self.g.opt.sensitivity.get() as f64 * 0.0021 * (if aim { 0.55 } else { 1. });
        self.yaw.add(w.dx.get() * s * (if !self.lock.peek().is_null() { 0.3 } else { 1. }));
        self.flick.set(self.flick.get() * (-dt * 7.).exp() + w.dx.get());
        self.pitch.sub(w.dy.get() * s * (if self.g.opt.invert_y.get() { -1 } else { 1 }) as f64);
        self.pitch.set(rt::names::max(-1.5, min(1.5, self.pitch.get())));
        self.yaw.set(Actor::wrap(self.yaw.get()));
        if !self.lock.peek().is_null() {
            let dx: f64 = self.lock.peek().m.x() - self.a.m.x();
            let dz: f64 = self.lock.peek().m.z() - self.a.m.z();
            let hd: f64 = hypot(dx, dz);
            let dy: f64 = self.lock.peek().m.y() + self.lock.peek().m.h() * 0.5 - self.a.m.y() - 1.6;
            let want: f64 = dx.atan2(-dz);
            let p: f64 = dy.atan2(rt::names::max(0.6, hd)) - (if self.first.get() { 0. } else { 0.10 });
            let k: f64 = (1. - (-dt * 9.).exp()) * rt::names::max(0., min(1., (hd - 0.3) / 0.8));
            self.yaw.set(Actor::wrap(self.yaw.get() + Actor::wrap(want - self.yaw.get()) * k));
            self.pitch.add((rt::names::max(-1.1, min(1.1, p)) - self.pitch.get()) * k);
        }
        if self.g.build.on.get() { return; }
        let wh: f64 = Key::turn(w);
        if self.morph.active() {
            if wh != 0. { self.morph.change(signum(wh) as i32); }
            return;
        }
        if wh != 0. && !self.g.decor.on.get() && !Key::ZOOM.held(w) {
            self.slot.set(floor_mod(self.slot.get() - signum(wh) as i32, 9));
            self.progress.set(0.);
        }
        for i in 0..9 {
            if Key::slot(i).hit(w) {
                self.slot.set(i);
                self.progress.set(0.);
            }
        }
        if Key::DROP.hit(w) && !self.held().is_null() {
            let h: Ref<items::Stack> = self.held();
            let d: Ref<items::Stack> = h.copy(if Key::WHOLE.held(w) { h.n.get() } else { 1 });
            h.n.sub(d.n.get());
            if !h.tool.peek().is_null() { d.tool.set(h.tool.get()); }
            if h.n.get() <= 0 { self.bag.s.set(self.slot.get(), Ref::NULL); }
            let cx: f64 = self.yaw.get().sin() * self.pitch.get().cos();
            let cz: f64 = -self.yaw.get().cos() * self.pitch.get().cos();
            let o: Ref<game::Drop> = self.g.drop_(&d, self.a.m.x() + cx * 0.4, self.a.m.y() + 1.2, self.a.m.z() + cz * 0.4, cx * 5., 2.
                + self.pitch.get().sin() * 3., cz * 5.);
            o.set_age(-1.2);
        }
    }
    pub fn locked_foe(&self) -> bool {
        let mut m: Ref<Mob> = Default::default();
        self.lock.peek().bind_to(&mut m) && m.fair() && !m.civil() && !Tame::own(m.up_to::<Actor>()) && (m.foe() || m.target() == self.a)
    }
    /// Foes gold, people green, companions pink, animals white.
    pub fn lock_tint(&self) -> i32 {
        let mut m: Ref<Mob> = Default::default();
        if self.locked_foe() { 0xffffd860_u32 as i32 } else if Tame::own(self.lock.peek()) { 0xffff9ec4_u32 as i32 } else if self.lock.peek().bind_to(&mut m)
            && m.civil() { 0xff8ff0b0_u32 as i32 } else { 0xfff4f0e0_u32 as i32 }
    }
    pub fn lock_on(&self) {
        if !self.lock.peek().is_null() {
            self.lock.set(Ref::NULL);
            return;
        }
        self.lock.set(if !self.facing.peek().is_null() { self.facing.get().up_to::<Actor>().clone() } else { self.choose(0).up_to::<Actor>().clone() });
        if !self.lock.peek().is_null() { self.g.sound.ui(&s!("lock"), 0.5, 1.); } else { self.g.toast(&s!("Nobody near to lock on to")); }
    }
    /// Whoever the hero most likely means: close to the middle of the view, and near; those who attack come first. side: 0 anybody, -1 or 1 only those left or
    /// right of the one who is locked.
    pub fn choose(&self, side: i32) -> Ref<Mob> {
        let mut best: Ref<Mob> = Ref::NULL;
        let mut bq: f64 = 1e9;
        for m in self.g.mobs.look() {
            if m.dead() || m.same_as(&self.lock.get()) { continue; }
            let d: f64 = m.dist(&self.a);
            if d > 22. { continue; }
            let off: f64 = Actor::wrap((m.m.x() - self.a.m.x()).atan2(-(m.m.z() - self.a.m.z())) - self.yaw.get());
            let angry: bool = m.target() == self.a && m.fair();
            if if side != 0 { (off * side as f64) < 0.04 || off.abs() > 1.5 } else { off.abs() > 0.9 && !angry } { continue; }
            let q: f64 = d * 0.5 + off.abs() * 14. - (if angry { 7 } else if m.foe() { 3 } else { 0 }) as f64;
            if q < bq && self.open(m.up_to::<Actor>()) {
                bq = q;
                best = m.clone();
            }
        }
        best
    }
    /// Nothing solid stands between the hero and somebody.
    pub fn open(&self, m: &Ref<Actor>) -> bool {
        let hx: f64 = self.a.m.x();
        let hy: f64 = self.a.m.y() + 1.5;
        let hz: f64 = self.a.m.z();
        let dx: f64 = m.m.x() - hx;
        let dy: f64 = m.m.y() + m.m.h() * 0.7 - hy;
        let dz: f64 = m.m.z() - hz;
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if l < 0.3 { return true; }
        let r: Ref<space::Ray> = self.g.space.peek().ray(hx, hy, hz, dx / l, dy / l, dz / l, l, false);
        r.is_null() || r.t.get() > l - m.m.w() - 0.3
    }
    pub fn set_held(&self, dt: f64) {
        self.flick_rest.sub(dt);
        if self.lock.peek().is_null() { return; }
        let mut m: Ref<Mob> = Default::default();
        if self.lock.peek().dead() || self.lock.peek().bind_to(&mut m) && !self.g.mobs.contains(&m) || self.lock.peek().dist(&self.a) > 26. {
            let fight: bool = self.lock.peek().dead() && self.a.hurt_by() < 8.;
            self.lock.set(Ref::NULL);
            if fight {
                for m in self.g.mobs.look() {
                    if !m.dead() && m.target() == self.a && m.fair() && m.dist(&self.a) < 12. && (self.lock.peek().is_null()
                        || m.dist(&self.a) < self.lock.peek().dist(&self.a)) { self.lock.set(m.up_to::<Actor>().clone()); }
                }
            }
            return;
        }
        if self.flick.get().abs() > 260. && self.flick_rest.get() <= 0. {
            let n: Ref<Mob> = self.choose(if self.flick.get() > 0. { 1 } else { -1 });
            self.flick.set(0.);
            self.flick_rest.set(0.35);
            if !n.is_null() {
                self.lock.set(n.up_to::<Actor>().clone());
                self.g.sound.ui(&s!("lock"), 0.4, 1.15);
            }
        }
    }
    pub fn pick(&self, mut id: i32) {
        if id >= Blocks::T_OAK && id <= Blocks::T_CHERRY { id += Blocks::LOG_OAK - Blocks::T_OAK; }
        if !Items::placeable(id) { return; }
        for i in 0..36 {
            if !self.bag.s[i].is_null() && self.bag.s[i].id.get() == id {
                if i < 9 { self.slot.set(i); } else {
                    let q: Ref<items::Stack> = self.bag.s[self.slot.get()].clone();
                    self.bag.s.set(self.slot.get(), self.bag.s[i].clone());
                    self.bag.s.set(i, q.clone());
                }
                return;
            }
        }
        if self.g.creative.get() { self.bag.s.set(self.slot.get(), items::Stack::new_2(id, 99)); }
    }
    // ------------------------------------------------------------ getting around
    pub fn travel(&self, in_: &Ref<Mover3>, active: bool, dt: f64, aim: bool, building: bool) {
        let m: Ref<Mover> = self.a.m.clone();
        let f: Ref<Fighter> = self.a.f.get();
        let t: Ref<motion::Travel> = f.travel.clone();
        let w: Ref<Window> = self.g.win.clone();
        let mut jump: bool = active && Key::JUMP.hit(&w);
        let hold: bool = active && Key::JUMP.held(&w);
        self.coyote.set(if m.ground() { 0.12 } else { self.coyote.get() - dt });
        self.step_up.sub(dt);
        self.mantle.sub(dt);
        self.glide_lock.sub(dt);
        let fx: f64 = self.a.yaw().sin();
        let fz: f64 = self.a.yaw().cos();
        let size: f64 = 1.;
        if self.g.fly.get() {
            let s: f64 = (if self.sprinting.get() { 22 } else { 10 }) as f64;
            self.a.steer(in_.x.get() * s, in_.z.get() * s, 9., dt);
            m.set_vy(m.vy() + ((if hold { s * 0.7 } else if self.crouch.get() { -s * 0.7 } else { 0. }) - m.vy()) * min(1., dt * 9.));
            t.swim.set(t.climb.put(t.glide.put(self.climbing.put(self.gliding.put(false)))));
            self.a.physics(dt, 0.);
            return;
        }
        if !self.a.seat.peek().is_null() {
            // sitting
            t.swim.set(t.climb.put(t.glide.put(self.climbing.put(self.gliding.put(self.sprinting.put(false))))));
            if self.a.sitting() {
                self.prompt.set(s!("[Jump]: get up   [Sprint]: let time pass"));
                if active && (Key::JUMP.hit(&w) || Key::CROUCH.hit(&w) || Key::FORWARD.hit(&w) || Key::BACK.hit(&w)) || !f.attack.peek().is_null()
                    || self.a.hurt_by() < 0.2 { self.a.stand(); } else {
                    self.a.set_hp(min(self.a.max(), self.a.hp() + dt * 0.4));
                    let mut calm: bool = true;
                    for o in self.g.mobs.look() {
                        if !o.dead() && o.foe() && o.dist(&self.a) < 16. {
                            calm = false;
                            break;
                        }
                    }
                    if active && Key::SPRINT.held(&w) {
                        if calm { self.g.hurry.set(min(1., self.g.hurry.get() + dt)); } else { self.prompt.set(s!("Not while enemies are near")); }
                    }
                }
            }
            self.a.physics(dt, 0.);
            return;
        }
        // water
        if !self.boat.peek().is_null() {
            // at the tiller
            let up: bool = active && Key::FORWARD.held(&w);
            let down: bool = active && Key::BACK.held(&w);
            let turn: f64 = (if active { (if Key::LEFT.held(&w) { 1 } else { 0 }) - (if Key::RIGHT.held(&w) { 1 } else { 0 }) } else { 0 }) as f64;
            self.boat.peek().update(&self.g, dt, turn, (if up { 1 } else if down { -1 } else { 0 }) as f64, active && Key::SPRINT.held(&w), true);
            let bs: f64 = self.boat.peek().yaw.get().sin();
            let bc: f64 = self.boat.peek().yaw.get().cos();
            m.set_x(self.boat.peek().x.get() - bs * 0.72);
            m.set_z(self.boat.peek().z.get() - bc * 0.72);
            m.set_y(self.boat.peek().y.get() + 0.02);
            m.set_vx(bs * self.boat.peek().speed.get());
            m.set_vz(bc * self.boat.peek().speed.get());
            m.set_vy(0.);
            m.set_ground(true);
            m.set_wet(0.);
            self.a.set_yaw(self.boat.peek().yaw.get());
            t.swim.set(t.climb.put(t.glide.put(self.climbing.put(self.gliding.put(false)))));
            self.sprinting.set(false);
            f.travel.crouch.set(1.);
            self.breath.set(20.);
            self.yaw.set(Actor::wrap(self.yaw.get() - Actor::wrap(self.boat.peek().yaw.get() - self.boat_yaw.get()) * 0.));
            if self.boat.peek().speed.get().abs() > 3. { self.goal_boat(); }
            self.boat_yaw.set(self.boat.peek().yaw.get());
            self.prompt.set(if self.g.hints.get() > 0 && self.boat.peek().sail.get() < 0.3 { s!("[Forward]/[Back]: row   [Left]/[Right]: steer   [Sprint]: set the sail   [Jump]: leave") } else { Str::NULL });
            if active && Key::JUMP.hit(&w) { self.leave(); }
            return;
        }
        let swim: bool = if t.swim.get() { m.wet() > 0.35 } else { m.wet() > 0.55 };
        if swim != t.swim.get() {
            if swim {
                self.g.sound.at(&s!("splash"), m.x(), m.y() + 1., m.z(), min(1., 0.25 + m.vy().abs() / 14.), 1.);
                self.g.fx.upright(&s!("Splash"), m.x(), m.y() + 1.5, m.z(), 1.1, 0.75, 0xe0e4f4fa_u32 as i32, 0.6);
                self.g.fx.burst(Fx::SPARK, 24, m.x(), m.y() + 1.2, m.z(), 0.4, 3., 0.12, 0.6, 0xffcfeef8_u32 as i32, 0.7, 9.);
            }
            t.swim.set(swim);
            f.flow.change();
            self.climbing.set(self.gliding.put(false));
        }
        let head_under: bool = self.g.space.peek().medium(m.x(), m.y() + m.h() * 0.9, m.z()) == 1;
        self.breath.set(if head_under {
            rt::names::max(-1., self.breath.get() - dt / (1. + 2. * self.perks.of(perk::Bonus::SWIM) + Charm::GILLS.part(self.charm(Charm::GILLS))))
        } else { min(20., self.breath.get() + dt * 8.) });
        if self.breath.get() < 0. {
            self.breath.set(1.);
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.why.set(s!("DROWN"));
            b.damage.set(2.);
            b.push.set(0.);
            self.a.take(&b);
        }
        if swim {
            t.climb.set(t.glide.put(false));
            let s: f64 = (if f.dodge.get() >= 0. { 6.5 } else if self.sprinting.get() { 4.8 } else { 3.1 }) * (1. + self.perks.of(perk::Bonus::SWIM));
            self.a.steer(in_.x.get() * s, in_.z.get() * s, 4., dt);
            let up: f64 = if hold { 2.7 } else if self.crouch.get() || active && Key::CROUCH.held(&w) { -2.8 } else if m.wet() > 0.95 { 1. } else if m.wet() > 0.6 { 0.35 } else { -0.5 };
            m.set_vy(m.vy() + (up - m.vy()) * min(1., dt * 5.));
            if hold && m.wall() && m.wet() < 0.95 { m.set_vy(7.2); }
            self.a.physics(dt, 0.);
            return;
        }
        // pulling oneself up over an edge
        if self.pull_t.get() >= 0. {
            self.pull_t.add(dt);
            let s: f64 = min(1., self.pull_t.get() / self.pull_for.get());
            let up: f64 = Motion::ss(0., 0.64, s);
            let on: f64 = Motion::ss(0.46, 0.96, s);
            m.set_x(self.pull.peek()[0] + (self.pull.peek()[3] - self.pull.peek()[0]) * on);
            m.set_z(self.pull.peek()[2] + (self.pull.peek()[5] - self.pull.peek()[2]) * on);
            m.set_y(self.pull.peek()[1] + (self.pull.peek()[4] - self.pull.peek()[1]) * up);
            m.set_vx(m.set_vy(m.set_vz(0.)));
            m.set_fell(0.);
            t.climb.set(s < 0.3);
            t.glide.set(false);
            if s >= 1. {
                self.pull_t.set(-1.);
                m.set_vx(self.wx.get() * 1.2);
                m.set_vz(self.wz.get() * 1.2);
                m.set_ground(true);
                self.coyote.set(0.12);
                self.wall_push.set(0.);
                f.flow.change();
                self.g.sound.at(&Harvest::step_sound(self.under(), false), m.x(), m.y(), m.z(), 0.6, 0.9);
            }
            return;
        }
        // climbing cliffs and ladders
        let pushing: bool = in_.on.get() && m.wall() && in_.x.get() * m.wall_x() + in_.z.get() * m.wall_z() > 0.5;
        let near: bool = !pushing && in_.on.get() && !self.climbing.get() && self.g.world.peek().solid_at(m.x() + in_.x.get() * 0.55, m.y() + 0.9, m.z()
            + in_.z.get() * 0.55);
        if near {
            let v: i32 = self.g.world.peek().get((m.x() + in_.x.get() * 0.55).floor() as i32, (m.y() + 0.9).floor() as i32, (m.z()
                + in_.z.get() * 0.55).floor() as i32);
            self.wx.set(in_.x.get());
            self.wz.set(in_.z.get());
            if Blocks::st().CUBIC.get() {
                if (in_.x.get().abs() > in_.z.get().abs()) == self.g.world.peek().solid_at(m.x() + signum(in_.x.get()) * 0.5, m.y() + 0.9, m.z())
                    || !self.g.world.peek().solid_at(m.x(), m.y() + 0.9, m.z() + signum(in_.z.get()) * 0.5) { self.wz.set(0.); } else { self.wx.set(0.); }
            } else if Blocks::smooth(v) {
                let n: Arr<f64> = self.g.space.peek().normal(m.x() + in_.x.get() * 0.45, m.y() + 0.9, m.z() + in_.z.get() * 0.45);
                if n[0] * in_.x.get() + n[2] * in_.z.get() < -0.1 {
                    self.wx.set(-n[0]);
                    self.wz.set(-n[2]);
                }
            }
            self.norm();
            self.wall_push.set(min(1., self.wall_push.get() + dt));
        } else if pushing {
            self.wall_push.set(min(1., self.wall_push.get() + dt));
            self.wx.set(m.wall_x());
            self.wz.set(m.wall_z());
        } else {
            self.wall_push.set(if in_.on.get() { rt::names::max(0., self.wall_push.get() - dt * 0.6) } else { 0. });
        }
        // rough cliffs touch only now and then
        if !self.climbing.get() && active && f.attack.peek().is_null() && f.dodge.get() < 0. && !self.crouch.get() {
            let cliff: bool = self.wall_push.get() > 0. && (!m.ground() && self.wall_push.get() > 0.06 || self.wall_push.get() > 0.24 && !self.block_wall())
                && f.stamina.get() > 12. && f.tired.get() <= 0. && in_.x.get() * self.wx.get() + in_.z.get() * self.wz.get() > 0.4 && self.solid_w(0.9, 1.)
                && self.solid_w(1.3, 1.5) && !self.walkable();
            if cliff || m.ladder() && in_.on.get() && (pushing || !m.ground()) {
                self.climbing.set(true);
                self.gliding.set(false);
                if m.ladder() {
                    self.wx.set(if pushing { m.wall_x() } else { fx });
                    self.wz.set(if pushing { m.wall_z() } else { fz });
                }
                self.norm();
                f.flow.change();
            }
        }
        if self.climbing.get() {
            let iz: f64 = (if active { (if Key::FORWARD.held(&w) { 1 } else { 0 }) - (if Key::BACK.held(&w) { 1 } else { 0 }) } else { 0 }) as f64;
            let ix: f64 = (if active { (if Key::RIGHT.held(&w) { 1 } else { 0 }) - (if Key::LEFT.held(&w) { 1 } else { 0 }) } else { 0 }) as f64;
            if m.wall() {
                self.wx.set(self.wx.get() + (m.wall_x() - self.wx.get()) * min(1., dt * 10.));
                self.wz.set(self.wz.get() + (m.wall_z() - self.wz.get()) * min(1., dt * 10.));
                self.norm();
            }
            self.a.turn_to(self.wx.get().atan2(self.wz.get()), dt * 12.);
            let boost: f64 = if self.mantle.get() > 0. { 2.6 } else { 1. };
            m.set_vx(self.wx.get() * 1.6 + -self.wz.get() * ix * 1.7);
            m.set_vz(self.wz.get() * 1.6 + self.wx.get() * ix * 1.7);
            m.set_vy(iz * 2. * boost);
            let top: bool = !self.solid_w(0.8, 1.15);
            let low: bool = self.solid_w(0.6, 0.25) || self.solid_w(0.7, 0.6);
            if !self.g.creative.get() && !m.ladder() {
                f.stamina.set(f.stamina.get() - dt * (26. + (if Player::il(ix, iz) { 6.5 * self.perks.less(perk::Bonus::CLIMB) } else { 0. })));
            }
            if (iz > 0. || jump && iz == 0.) && self.edge(if m.ladder() { 1.3 } else { 1.95 }) { return; }
            if jump && f.stamina.get() > 15. {
                if iz < 0. {
                    self.climbing.set(false);
                    m.set_vx(-self.wx.get() * 5.);
                    m.set_vz(-self.wz.get() * 5.);
                    m.set_vy(5.);
                } else {
                    self.mantle.set(0.32);
                    if !self.g.creative.get() { f.stamina.set(f.stamina.get() - 13. * self.perks.less(perk::Bonus::CLIMB)); }
                    self.g.sound.at(&s!("step_stone"), m.x(), m.y(), m.z(), 0.6, 0.8);
                }
            }
            if top && low && iz >= 0. && !m.ladder() {
                self.climbing.set(false);
                m.set_vy(5.6);
                m.set_vx(self.wx.get() * 2.8);
                m.set_vz(self.wz.get() * 2.8);
                self.mantle.set(0.);
            } else if !m.ladder() && !low && top { self.climbing.set(false); } else if self.crouch.get() && !m.ladder() || f.stamina.get() <= 0. && !m.ladder()
                && !self.g.creative.get() {
                self.climbing.set(false);
                if f.stamina.get() <= 0. { f.tired.set(1.2); }
            } else if m.ground() && iz < 0. || m.ground() && self.walkable() && !m.ladder() { self.climbing.set(false); } else if m.ladder() && top && !low
                && iz > 0. {
                m.set_vy(5.);
                self.climbing.set(false);
            }
            t.climb.set(self.climbing.get());
            if !self.climbing.get() { f.flow.change(); }
            self.a.physics(dt, 0.);
            return;
        }
        t.climb.set(false);
        // gliding
        if m.ground() { self.air_step.set(false); } else if jump && !self.gliding.get() && !self.air_step.get() && self.coyote.get() <= 0. && m.vy() < 6.
            && self.perks.has(Perk::AIR_STEP) && f.dodge.get() < 0. {
            self.air_step.set(true);
            jump = false;
            m.set_vy(7.6);
            self.g.sound.at(&s!("bigswing"), m.x(), m.y(), m.z(), 0.35, 1.8);
            self.g.fx.add(Fx::RING, m.x(), m.y(), m.z(), 0., -0.4, 0., 0.7, 0.35, 0xffcfe8ff_u32 as i32, 2., 0., 0.);
            self.g.fx.burst(Fx::PUFF, 8, m.x(), m.y(), m.z(), 0.2, 1.4, 0.3, 0.4, 0x80ffffff_u32 as i32, 1., 0.);
        }
        if self.gliding.get() && (m.ground() || self.crouch.get() || f.stamina.get() <= 0. && !self.g.creative.get()) {
            self.gliding.set(false);
            self.glide_lock.set(0.3);
            f.flow.change();
        }
        if jump && !m.ground() && self.coyote.get() <= 0. && m.vy() < 4. {
            if self.gliding.get() {
                self.gliding.set(false);
                f.flow.change();
            } else if self.glide_lock.get() <= 0. && (self.g.creative.get() || self.bag.count(Items::GLIDER) > 0) {
                self.gliding.set(true);
                f.flow.change();
                self.g.goal(&s!("glide"));
                self.g.sound.at(&s!("bigswing"), m.x(), m.y() + 2., m.z(), 0.6, 0.7);
                jump = false;
            }
        }
        t.glide.set(self.gliding.get());
        if self.gliding.get() {
            let s: f64 = 8.6;
            let lift: f64 = self.g.world.peek().main.isles.lift(m.x(), m.y(), m.z());
            let idle: f64 = (if lift > 0.5 { 0 } else { 3 }) as f64;
            let tx: f64 = if in_.on.get() { in_.x.get() * s } else { fx * idle };
            let tz: f64 = if in_.on.get() { in_.z.get() * s } else { fz * idle };
            self.a.steer(tx, tz, 1.5, dt);
            m.set_vy(m.vy() + ((if lift > 0.5 { lift } else { -1.75 }) - m.vy()) * min(1., dt * (if lift > 0.5 { 2.2 } else { 4.5 })));
            if !self.g.creative.get() && lift <= 0.5 { f.stamina.set(f.stamina.get() - dt * (26. + 3.5 * self.perks.less(perk::Bonus::GLIDE))); }
            self.a.physics(dt, 0.);
            return;
        }
        // on foot
        let mut s: f64 = if f.guard.get() || aim { 2.3 } else if self.crouch.get() { 2. } else if self.sprinting.get() { self.a.kind.get().run.get() * 1.12 } else { self.a.kind.get().walk.get() };
        if self.eating.get() >= 0. { s *= 0.55; }
        if f.dodge.get() >= 0. { self.a.set_webbed(0.); }
        if self.a.webbed() > 0. { s *= 0.35; }
        s *= Skill::feet(&self.stats) * self.perks.feet() * (if self.wears(wear::Boon::SWIFT) { 1.08 } else { 1. }) * (1. - min(0.3, self.load.get() * 0.8));
        if f.dodge.get() >= 0. {
            let d: f64 = f.drive();
            m.set_vx(self.dodge_x.get() * d);
            m.set_vz(self.dodge_z.get() * d);
        } else if !f.attack.peek().is_null() && m.ground() {
            let d: f64 = f.drive();
            if d > 0. {
                let k: f64 = if !self.lock.peek().is_null() && self.lock.peek().dist(&self.a) < 1.1 + self.lock.peek().m.w() { 0.15 } else { 1. };
                self.a.steer(fx * d * k, fz * d * k, 16., dt);
            } else {
                self.a.steer(in_.x.get() * s * (if f.attack.peek().heavy.get() { 0.1 } else { 0.38 }),
                    in_.z.get() * s * (if f.attack.peek().heavy.get() { 0.1 } else { 0.38 }), 10., dt);
            }
        } else if m.ground() { self.a.steer(in_.x.get() * s, in_.z.get() * s, (if in_.on.get() { 13 } else { 15 }) as f64, dt); } else {
            self.a.steer(in_.x.get() * rt::names::max(s, 3.6), in_.z.get() * rt::names::max(s, 3.6), if in_.on.get() { 2.6 } else { 0.5 }, dt);
        }
        if m.ground() { self.fox_step.set(false); }
        if active && Key::DODGE.hit(&w) && (m.ground() || (self.perks.has(Perk::VAULTING_FOX)
            && !self.fox_step.get() && !self.gliding.get() && !self.climbing.get() && m.wet() < 0.1)) {
            let side: bool = !self.lock.peek().is_null() && in_.on.get() && (in_.x.get() * self.yaw.get().sin() - in_.z.get() * self.yaw.get().cos()).abs() < 0.5;
            if f.dodge(!side) {
                if !m.ground() {
                    self.fox_step.set(true);
                    m.set_vy(4.);
                    self.g.fx.add(Fx::RING, m.x(), m.y(), m.z(), 0., -0.4, 0., 0.7, 0.35, 0xffef9542u32 as i32, 2., 0., 0.);
                }
                let l: f64 = hypot(in_.x.get(), in_.z.get());
                self.dodge_x.set(if l > 0. { in_.x.get() / l } else if !m.ground() { fx } else { -fx });
                self.dodge_z.set(if l > 0. { in_.z.get() / l } else if !m.ground() { fz } else { -fz });
                self.eating.set(-1.);
                if !side { self.a.set_yaw(self.dodge_x.get().atan2(self.dodge_z.get())); }
                self.g.sound.at(&s!("swing"), m.x(), m.y() + 0.6, m.z(), 0.4, 0.7);
            }
        }
        if jump && (m.ground() || self.coyote.get() > 0.) && f.dodge.get() < 0. {
            m.set_vy(8. * (1. + self.perks.of(perk::Bonus::JUMP) + Charm::LEAP.part(self.charm(Charm::LEAP))).sqrt());
            m.set_ground(false);
            self.coyote.set(0.);
            self.g.sound.at(&Harvest::step_sound(self.under(), m.wet() > 0.02), m.x(), m.y(), m.z(), 0.5, 0.8);
            if self.g.rnd.next_int_below(3) == 0 && self.a.person.peek().voice_set.get() == 0 { self.g.sound.at(&cat!("jump", self.a.sex()), m.x(), m.y()
                + 1.5, m.z(), 0.5, self.a.pitch()); }
            self.g.jumped.set(true);
        } else if self.g.opt.auto_jump.get() && pushing && m.ground() && self.wall_push.get() > 0.09 && self.step_up.get() < 0. && self.block_wall()
            && self.step(1.05) {
            m.set_vy(7.2);
            m.set_ground(false);
            self.step_up.set(0.35);
        }
        self.a.physics(dt, (if m.vy() > 0. && !hold && !m.ground() && self.step_up.get() < 0. { 30 } else { 22 }) as f64);
    }
    pub fn goal_boat(&self) { self.g.goal(&s!("sail")); }
    /// Steps out of the boat, onto the shore when there is one within reach.
    pub fn leave(&self) {
        let b: Ref<Boat> = self.boat.get();
        self.boat.set(Ref::NULL);
        let m: Ref<Mover> = self.a.m.clone();
        {
            let mut r: f64 = 1.4;
            while r < 4. {
                for i in 0..12 {
                    let q: f64 = b.yaw.get() + i as f64 * 0.5236;
                    let x: f64 = b.x.get() + q.sin() * r;
                    let z: f64 = b.z.get() + q.cos() * r;
                    let y: f64 = self.g.world.peek().floor(x, b.y.get() + 2.4, z);
                    if y > b.y.get() - 0.1 && y < b.y.get() + 2.2 && Boat::water(&self.g, x, z) <= y && m.free_3(x, y + 0.05, z) {
                        m.set_x(x);
                        m.set_y(y + 0.05);
                        m.set_z(z);
                        m.set_vx(m.set_vz(0.));
                        return;
                    }
                }
                r += 0.6;
            }
        }
        m.set_y(b.y.get() + 0.5);
        m.set_vy(5.);
        m.set_vx(b.yaw.get().cos() * 2.5);
        m.set_vz(-b.yaw.get().sin() * 2.5);
        m.set_ground(false);
    }
    /// The boat in front of the player.
    pub fn boat_near(&self) -> Ref<Boat> {
        let fx: f64 = self.yaw.get().sin();
        let fz: f64 = -self.yaw.get().cos();
        for b in self.g.boats.look() {
            let dx: f64 = b.x.get() - self.a.m.x();
            let dz: f64 = b.z.get() - self.a.m.z();
            let d: f64 = hypot(dx, dz);
            if d < 5.2 && (b.y.get() - self.a.m.y()).abs() < 2.6 && (d < 1.6 || (dx * fx + dz * fz) / d > 0.3) { return b.clone(); }
        }
        Ref::NULL
    }
    /// Launches a boat on the water the player looks at.
    pub fn launch(&self) -> bool {
        let cx: f64 = self.yaw.get().sin() * self.pitch.get().cos();
        let cy: f64 = self.pitch.get().sin();
        let cz: f64 = -self.yaw.get().cos() * self.pitch.get().cos();
        {
            let mut t: f64 = 1.;
            while t < 9. {
                let x: f64 = self.a.m.x() + cx * t;
                let y: f64 = self.a.m.y() + 1.5 + cy * t;
                let z: f64 = self.a.m.z() + cz * t;
                let l: f64 = Boat::water(&self.g, x, z);
                if l > 0. && y <= l + 0.1 {
                    let s: f64 = rt::names::max(min(t, 3.4), 2.2);
                    let mut X: f64 = self.a.m.x() + self.yaw.get().sin() * s;
                    let mut Z: f64 = self.a.m.z() - self.yaw.get().cos() * s;
                    if Boat::water(&self.g, X, Z) <= 0. {
                        X = x;
                        Z = z;
                    }
                    let b: Ref<Boat> = Boat::new(X, Z, self.yaw.get().sin().atan2(-self.yaw.get().cos()));
                    b.y.set(l);
                    self.g.boats.add(b.clone());
                    self.g.sound.at(&s!("splash"), X, l, Z, 0.7, 0.8);
                    return true;
                }
                t += 0.25;
            }
        }
        false
    }
    pub fn il(x: f64, z: f64) -> bool { x != 0. || z != 0. }
    pub fn norm(&self) {
        let l: f64 = hypot(self.wx.get(), self.wz.get());
        if l > 1e-6 {
            self.wx.div(l);
            self.wz.div(l);
        } else {
            self.wx.set(self.a.yaw().sin());
            self.wz.set(self.a.yaw().cos());
        }
    }
    /// Looks for an edge within reach of the hands with room to stand on it, and begins to pull the hero up over it. The last bit takes no strength that is
    /// not there.
    pub fn edge(&self, reach: f64) -> bool {
        let m: Ref<Mover> = self.a.m.clone();
        {
            let mut d: f64 = 0.55;
            while d < 1.2 {
                'c1: {
                    let x: f64 = m.x() + self.wx.get() * d;
                    let z: f64 = m.z() + self.wz.get() * d;
                    if self.g.world.peek().solid_at(x, m.y() + reach + 0.35, z) { break 'c1; }
                    let y: f64 = self.g.world.peek().floor(x, m.y() + reach + 0.3, z);
                    let h: f64 = y - m.y();
                    if h < 0.15 || h > reach || !m.free_3(x, y + 0.06, z) || !m.free_3(m.x(), y + 0.06, m.z()) { break 'c1; }
                    self.pull.set(arr![m.x(), m.y(), m.z(), x, y + 0.03, z]);
                    self.pull_t.set(0.);
                    self.pull_for.set(0.40 + 0.17 * h);
                    self.climbing.set(false);
                    self.mantle.set(0.);
                    let f: Ref<Fighter> = self.a.f.get();
                    f.play(&s!("pull"), &Style::st().PULL, &Motion::st().ALL, 0.72 / self.pull_for.get());
                    f.travel.climb.set(true);
                    self.a.set_yaw(self.wx.get().atan2(self.wz.get()));
                    self.g.sound.at(&s!("cloth"), m.x(), m.y() + 1., m.z(), 0.5, 1.);
                    return true;
                }
                d += 0.15;
            }
        }
        false
    }
    /// Smooth ground ahead that can simply be walked up is not a cliff.
    pub fn walkable(&self) -> bool {
        if Blocks::st().CUBIC.get() { return !self.solid_w(0.6, 1.4); }
        let v: i32 = self.g.world.peek().get((self.a.m.x() + self.wx.get() * 0.6).floor() as i32, (self.a.m.y() + 0.9).floor() as i32, (self.a.m.z()
            + self.wz.get() * 0.6).floor() as i32);
        if !Blocks::smooth(v) { return false; }
        let n: Arr<f64> = self.g.space.peek().normal(self.a.m.x() + self.wx.get() * 0.5, self.a.m.y() + 0.9, self.a.m.z() + self.wz.get() * 0.5);
        n[1] > 0.54
    }
    pub fn solid_w(&self, ahead: f64, up: f64) -> bool {
        self.g.world.peek().solid_at(self.a.m.x() + self.wx.get() * ahead, self.a.m.y() + up, self.a.m.z() + self.wz.get() * ahead)
    }
    /// Is the wall in front made of building blocks rather than rock?
    pub fn block_wall(&self) -> bool {
        let v: i32 = self.g.world.peek().get((self.a.m.x() + self.a.m.wall_x() * 0.5).floor() as i32, (self.a.m.y() + 0.7).floor() as i32, (self.a.m.z()
            + self.a.m.wall_z() * 0.5).floor() as i32);
        v & 255 != 0 && !Blocks::smooth(v)
    }
    pub fn step(&self, h: f64) -> bool {
        let x: f64 = self.a.m.x() + self.a.m.wall_x() * 0.25;
        let z: f64 = self.a.m.z() + self.a.m.wall_z() * 0.25;
        self.a.m.free_3(x, self.a.m.y() + h, z) && self.a.m.free_3(self.a.m.x(), self.a.m.y() + h, self.a.m.z())
    }
    pub fn face(&self, in_: &Ref<Mover3>, aim: bool, building: bool, dt: f64) {
        let f: Ref<Fighter> = self.a.f.get();
        let cam: f64 = self.yaw.get().sin().atan2(-self.yaw.get().cos());
        if self.climbing.get() { return; }
        let hold: bool = aim || f.guard.get() || self.first.get() || self.progress.get() > 0. || building && !in_.on.get() || self.shooting.get() > 0.
            || self.eating.get() >= 0.;
        self.shooting.sub(dt);
        if f.dodge.get() >= 0. {
            if f.rolling() { self.a.turn_to(self.dodge_x.get().atan2(self.dodge_z.get()), dt * 20.); } else { self.a.turn_to(cam, dt * 14.); }
        } else if !f.attack.peek().is_null() {
            if f.time.get() < f.attack.peek().to.get() {
                self.a.turn_to(self.aim_for(in_, cam), dt * (if f.time.get() < f.attack.peek().from.get() { 16 } else { 3 }) as f64);
            }
        } else if hold || !self.lock.peek().is_null() {
            let b: Ref<Mob> = if f.guard.get() && self.lock.peek().is_null() && !self.first.get() { self.near(cam, 4.5, 2.2) } else { Ref::NULL };
            self.a.turn_to(if !self.lock.peek().is_null() { self.a.yaw_to(self.lock.peek().m.x(), self.lock.peek().m.z()) } else if !b.is_null()
                && b.foe() { self.a.yaw_to(b.m.x(), b.m.z()) } else { cam }, dt * (if self.first.get() { 40 } else { 15 }) as f64);
        } else if in_.on.get() {
            let want: f64 = in_.x.get().atan2(in_.z.get());
            let d: f64 = Actor::wrap(want - self.a.yaw());
            f.travel.turn.add((rt::names::max(-1., min(1., d * 1.6)) - f.travel.turn.get()) * min(1., dt * 9.));
            self.a.turn_to(want, dt * (if self.a.m.ground() { 11. } else if self.gliding.get() { 2.6 } else { 5. }));
            return;
        }
        f.travel.turn.mul((-dt * 8.).exp());
    }
    /// Attacks lean towards the enemy the player most likely means.
    pub fn aim_for(&self, in_: &Ref<Mover3>, cam: f64) -> f64 {
        if !self.lock.peek().is_null() { return self.a.yaw_to(self.lock.peek().m.x(), self.lock.peek().m.z()); }
        let base: f64 = if in_.on.get() { in_.x.get().atan2(in_.z.get()) } else { cam };
        let b: Ref<Mob> = self.near(base, 4.2, 1.1);
        if b.is_null() { base } else { self.a.yaw_to(b.m.x(), b.m.z()) }
    }
    /// An animal or foe close to where the crosshair points: a click beside something small is meant for it, not for the ground below.
    pub fn game(&self) -> Ref<Mob> {
        let cx: f64 = self.yaw.get().sin() * self.pitch.get().cos();
        let cy: f64 = self.pitch.get().sin();
        let cz: f64 = -self.yaw.get().cos() * self.pitch.get().cos();
        let hy: f64 = self.a.m.y() + 1.5;
        let s: f64 = if self.first.get() { 0. } else {
            rt::names::max(0., (self.a.m.x() - self.g.cam.x.get()) * cx + (hy - self.g.cam.y.get()) * cy + (self.a.m.z() - self.g.cam.z.get()) * cz - 0.2)
        };
        let ox: f64 = self.g.cam.x.get() + cx * s;
        let oy: f64 = self.g.cam.y.get() + cy * s;
        let oz: f64 = self.g.cam.z.get() + cz * s;
        let mut best: Ref<Mob> = Ref::NULL;
        let mut bq: f64 = 1e9;
        for m in self.g.mobs.look() {
            if m.dead() || m.civil() || Tame::own(m.up_to::<Actor>()) { continue; }
            if hypot(m.m.x() - self.a.m.x(), m.m.z() - self.a.m.z()) - m.m.w() > 2.6 || (m.m.y() - self.a.m.y()).abs() > 2.4 { continue; }
            let dx: f64 = m.m.x() - ox;
            let dy: f64 = m.m.y() + m.m.h() * 0.5 - oy;
            let dz: f64 = m.m.z() - oz;
            let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
            let t: f64 = dx * cx + dy * cy + dz * cz;
            if t < 0. { continue; }
            let off: f64 = rt::names::max(0., d * d - t * t).sqrt() - rt::names::max(m.m.w(), m.m.h() * 0.5);
            if off < 0.45 && off + d * 0.2 < bq {
                bq = off + d * 0.2;
                best = m.clone();
            }
        }
        best
    }
    pub fn near(&self, dir: f64, r: f64, cone: f64) -> Ref<Mob> {
        let mut best: Ref<Mob> = Ref::NULL;
        let mut bq: f64 = 1e9;
        for m in self.g.mobs.look() {
            if m.dead() || m.civil() || Tame::own(m.up_to::<Actor>()) { continue; }
            let d: f64 = m.dist(&self.a) - m.m.w();
            if d > r { continue; }
            let off: f64 = Actor::wrap(self.a.yaw_to(m.m.x(), m.m.z()) - dir).abs();
            if off > cone && d > 1. { continue; }
            let q: f64 = d + off * 2.;
            if q < bq {
                bq = q;
                best = m.clone();
            }
        }
        best
    }
    // ------------------------------------------------------------ hands: hit, dig, place, use
    pub fn target(&self) {
        let cx: f64 = self.yaw.get().sin() * self.pitch.get().cos();
        let cy: f64 = self.pitch.get().sin();
        let cz: f64 = -self.yaw.get().cos() * self.pitch.get().cos();
        let hx: f64 = self.a.m.x();
        let hy: f64 = self.a.m.y() + 1.5;
        let hz: f64 = self.a.m.z();
        let s: f64 = if self.first.get() { 0. } else {
            rt::names::max(0., (hx - self.g.cam.x.get()) * cx + (hy - self.g.cam.y.get()) * cy + (hz - self.g.cam.z.get()) * cz - 0.2)
        };
        let ox: f64 = self.g.cam.x.get() + cx * s;
        let oy: f64 = self.g.cam.y.get() + cy * s;
        let oz: f64 = self.g.cam.z.get() + cz * s;
        let reach: f64 = if self.g.creative.get() { 8. } else { 5.2 };
        self.look.set(self.g.space.peek().ray(ox, oy, oz, cx, cy, cz, reach, true));
        if !self.look.peek().is_null() {
            let d: f64 = (Actor::sq(self.look.peek().px.get() - hx) + Actor::sq(self.look.peek().py.get() - hy)
                + Actor::sq(self.look.peek().pz.get() - hz)).sqrt();
            if d > reach { self.look.set(Ref::NULL); } else { self.look.peek().t.add(s); }
        }
        self.g.decor.facing.set(if self.g.decor.on.get() { Ref::NULL } else {
            self.g.decor.at(ox, oy, oz, cx, cy, cz, if self.look.peek().is_null() { reach } else { self.look.peek().t.get() - s + 0.06 })
        });
        if !self.g.decor.facing.peek().is_null() {
            let q: Ref<decor::Thing> = self.g.decor.facing.get();
            if (Actor::sq(q.cx.get() - hx) + Actor::sq(q.cy.get() - hy) + Actor::sq(q.cz.get() - hz)).sqrt() > reach
                + 0.5 { self.g.decor.facing.set(Ref::NULL); }
        }
        self.facing.set(Ref::NULL);
        self.remains.set(Ref::NULL);
        let mut best: f64 = if self.look.peek().is_null() { 6. } else { self.look.peek().t.get() - s + 0.3 };
        let mut near: f64 = if self.look.peek().is_null() { 6. } else { self.look.peek().t.get() - s + 0.55 };
        for m in self.g.mobs.look() {
            if !m.dead() && m.dist(&self.a) < 6. {
                let h: Ref<hits::Hit> = Hits::test(m.pose.peek(), m.model.peek().scale.get() * m.scale(), m.mask(), &arr![ox, oy, oz], &arr![ox + cx * 6., oy
                    + cy * 6., oz + cz * 6.], 0.10);
                if !h.is_null() && h.t.get() * 6. < best {
                    best = h.t.get() * 6.;
                    self.facing.set(m.clone());
                }
            }
        }
        let mut q: Ref<Mob> = Default::default();
        if self.lock.peek().bind_to(&mut q) && !q.dead() && q.dist(&self.a) < 6. { self.facing.set(q.clone()); } else if !(!self.facing.peek().is_null()
            && self.facing.peek().slumber() > 0.) {
            for m in self.g.mobs.look() {
                if m.slumber() > 0. && !m.dead() && hypot(m.m.x() - self.a.m.x(), m.m.z() - self.a.m.z()) - m.m.w() < 3.6
                    && (m.m.y() - self.a.m.y()).abs() < 4. && Actor::wrap(self.a.yaw_to(m.m.x(),
                    m.m.z()) - self.yaw.get().sin().atan2(-self.yaw.get().cos())).abs() < 0.7 { self.facing.set(m.clone()); }
            }
        }
        // a sleeper is hard to miss, whatever stands around it
        if !self.facing.peek().is_null() { return; }
        for m in self.g.mobs.look() {
            if m.dead() && m.rest() > 9. && m.die_age() > 0.7 && m.die_age() < m.rest() && !m.limps.is_empty() {
                let c: Arr<f64> = m.limps.at(0).r.peek().centre();
                let away: f64 = (Actor::sq(c[0] - self.a.m.x()) + Actor::sq(c[1] - self.a.m.y() - 0.4) + Actor::sq(c[2] - self.a.m.z())).sqrt();
                if away > 3.6 + m.m.w() { continue; }
                for l in m.limps.look() {
                    let h: Ref<hits::Hit> = Hits::test(l.p.peek(), m.model.peek().scale.get() * m.scale(), l.mask.get(), &arr![ox, oy, oz], &arr![ox + cx * 6.,
                        oy + cy * 6., oz + cz * 6.], 0.22);
                    if !h.is_null() && h.t.get() * 6. < near && Fallen::best(m.up_to::<Actor>()) >= 0 {
                        near = h.t.get() * 6.;
                        self.remains.set(m.clone());
                    }
                }
            }
        }
    }
    /// Hearts won from dragons, for ever.
    pub fn hearts(&self) -> i32 {
        let mut n: i32 = 0;
        while self.g.done.contains(&cat!("dragonheart", n)) { n += 1; }
        n
    }
    /// How much of the usual noise reaches foes: wraith cloth swallows steps.
    pub fn hush(&self) -> f64 {
        let mut k: f64 = 1.;
        for q in self.a.worn.slice() {
            if !q.is_null() && (q.guard().item == Items::WRAITHCLOTH || q.made.get() == Tree::G_SHADE) { k -= 0.10; }
        }
        k
    }
    /// Does the hero carry a light in the hand?
    pub fn lit(&self) -> bool {
        let s: Ref<items::Stack> = self.held();
        !s.is_null() && (!s.tool.peek().is_null() && s.tool.peek().gem.get() == 4 || Blocks::block(s.id.get())
            && rt::names::max(Blocks::st().EMW[s.id.get()] as i32, Blocks::st().EMC[s.id.get()] as i32) > 7)
    }
    /// Hearts of dragons and horns of the maze are used with the right button.
    pub fn keepsake(&self, id: i32) -> bool {
        if id == Items::DRAGONHEART {
            self.g.done.add(cat!("dragonheart", self.hearts()));
            self.limits();
            self.a.set_hp(self.a.max());
            self.spend();
            self.g.sound.ui(&s!("level"), 0.8, 0.8);
            self.g.hud.banner(&s!("The heart of a dragon"), &s!("You have one more heart, for ever"));
            self.g.fx.burst(Fx::STAR, 40, self.a.m.x(), self.a.m.y() + 1.1, self.a.m.z(), 0.3, 3.5, 0.2, 1.2, 0xffff6a5a_u32 as i32, 6., 0.);
            self.a.feel(face::Feel::JOY, 2.);
            return true;
        }
        if id == Items::GRAVEBELL {
            let mut n: i32 = 0;
            for m in self.g.mobs.look() {
                let mut q: Ref<Pet> = Default::default();
                if m.bind_to(&mut q) && !q.dead() {
                    q.beside();
                    n += 1;
                }
            }
            for m in List::copy_all(&self.g.pets.list).iter() {
                if !m.dead() && m.horse.peek().is_null() {
                    m.tame.peek().stay.set(false);
                    if !self.g.mobs.contains(&m) { self.g.mobs.add(m.clone()); }
                    m.tame.peek().beside();
                    n += 1;
                }
            }
            self.g.sound.ui(&s!("bell"), 0.7, 1.25);
            self.g.fx.burst(Fx::STAR, 20, self.a.m.x(), self.a.m.y() + 1.2, self.a.m.z(), 0.3, 2.5, 0.12, 0.9, 0xffd8c080_u32 as i32, 5., 0.);
            self.g.toast(&(if n == 0 { s!("Nobody comes. You have no pets yet") } else if n == 1 { s!("Your pet is here") } else { cat!("All ", n,
                " pets are here") }));
            return true;
        }
        if id == Items::MENDING {
            let mut n: i32 = 0;
            for w in self.a.worn.slice() {
                if !w.is_null() && w.used.get() > 0 {
                    w.used.set(rt::names::max(0, w.used.get() - rt::names::max(1, w.uses() / 3)));
                    n += 1;
                }
            }
            if n == 0 {
                self.g.toast(&s!("Nothing you wear needs mending"));
                return true;
            }
            self.spend();
            self.g.sound.ui(&s!("cloth"), 0.7, 1.);
            self.g.toast(&s!("Mended, stitch by stitch"));
            return true;
        }
        if id != Items::MINOHORN { return false; }
        if self.g.clock.get() < self.horn_t.get() {
            self.g.toast(&cat!("The horn needs ", (self.horn_t.get() - self.g.clock.get()).ceil() as i32, " more seconds"));
            return true;
        }
        self.horn_t.set(self.g.clock.get() + 60.);
        self.g.sound.at(&s!("horn"), self.a.m.x(), self.a.m.y() + 1.4, self.a.m.z(), 1., 1.);
        self.shake(0.25);
        self.g.fx.add(Fx::RING, self.a.m.x(), self.a.m.y() + 0.3, self.a.m.z(), 0., 0., 0., 18., 0.9, 0xffffd890_u32 as i32, 3., 0., 0.);
        self.a.act(Gesture::CHEER);
        let mut n: i32 = 0;
        for o in self.g.mobs.look() {
            if !o.dead() && o.foe() && o.kind.get().hp.get() < 70. && o.role() != Dungeon::BOSS && o.dist(&self.a) < 26. {
                o.set_scared(9.);
                o.set_target(&Ref::NULL);
                o.set_last(&Ref::NULL);
                o.bolt(self.a.m.x(), self.a.m.z(), false);
                o.set_flee(8.);
                n += 1;
            }
        }
        if n > 0 {
            self.g.toast(&(if n == 1 { s!("One foe runs for its life") } else { cat!(n, " foes run for their lives") }));
        }
        true
    }
    /// Levels of an enchantment on everything that is worn, added up.
    pub fn charm(&self, c: Charm) -> i32 {
        let mut n: i32 = 0;
        for q in self.a.worn.slice() {
            if !q.is_null() { n += q.charms[c.ordinal()] as i32; }
        }
        n
    }
    /// Sturdy things take only some of their wear.
    pub fn spared(&self, l: &Arr<i8>) -> bool {
        let n: i32 = l[Charm::STURDY.ordinal()] as i32;
        n > 0 && self.g.rnd.next_double() < Charm::STURDY.part(n) * 0.8
    }
    pub fn wears(&self, b: wear::Boon) -> bool {
        for q in self.a.worn.slice() {
            if !q.is_null() && q.boon.get() == b { return true; }
        }
        false
    }
    /// Share of blows the whole outfit keeps out, before the kind of blow is looked at.
    pub fn armor(&self) -> f64 {
        let mut t: f64 = 0.;
        for q in self.a.worn.slice() {
            if !q.is_null() { t += q.armor(); }
        }
        min(0.85, t)
    }
    pub fn max_mana(&self) -> f64 {
        (60 + self.grown[2] * 10 + (if self.wears(wear::Boon::ARCANE) { 30 } else { 0 })) as f64 + self.perks.of(perk::Bonus::MANA)
    }
    /// A quiet hour: healed, and well rested as after a night in bed.
    pub fn rest(&self) {
        self.a.set_hp(self.a.max());
        self.mana.set(self.max_mana());
        self.lore.rest();
    }
    pub fn luck(&self) -> f64 {
        let t: Ref<items::Tool> = self.tool();
        Skill::luck(&self.stats) + (if !t.is_null() && t.has(Power::FORTUNE) { 1 } else { 0 }) as f64 + (if self.wears(wear::Boon::LUCKY) { 0.8 } else { 0. })
            + self.perks.of(perk::Bonus::LUCK)
    }
    /// Share of a blow that gets through to the player.
    pub fn harm(&self, b: &Ref<actor::Blow>) -> f64 {
        let fire: bool = b.gem.get() == 2 || b.by.peek().is_null() && b.gem.get() == 0 && self.a.burning() > 0.;
        let mut k: f64 = (1. - min(0.8, Charm::FIREWARD.part(if fire { self.charm(Charm::FIREWARD) } else { 0 }))) * (1. - min(0.6,
            Charm::SPELLWARD.part(if b.magic.get() { self.charm(Charm::SPELLWARD) } else { 0 }))) * (if b.by.peek().is_null() { 1. } else { 1. - min(0.5,
            Charm::GUARD.part(self.charm(Charm::GUARD))) }) * (if self.g.magic.skin.get() > 0. { 0.5 } else { 1. }) * self.g.magic.warded(b.dx.get(), b.dz.get()) * Skill::hurt(&self.stats) * self.perks.felt(b) * (if fire { self.trinkets.fire() } else { 1. });
        if b.magic.get() { k *= (if self.wears(wear::Boon::WARD) { 0.6 } else { 1. }) * (1. - self.share(6) * 0.5); }
        if b.by.peek().is_null() && b.gem.get() == 0 { return k; }
        let stop: f64 = self.a.guards(b);
        if b.magic.get() && b.gem.get() == 0 { return k; }
        {
            let mut i: i32 = 0;
            while i < self.a.worn.len() {
                'c2: {
                    let w: Ref<Wear> = self.a.worn[i].clone();
                    if w.is_null() { break 'c2; }
                    if (w.boon.get() != wear::Boon::MENDING || self.g.rnd.next_int_below(3) == 0) && !self.spared(&w.charms) { w.used.add(1); }
                    self.worn(i);
                }
                i += 1;
            }
        }
        if !b.by.peek().is_null() && b.by.get() != self.a && !b.by.peek().dead() && !b.magic.get() && !b.bullet.get() && !b.at.peek().is_null() {
            let o: Ref<Actor> = b.by.get();
            let glow: f64 = self.share(9) + self.share(Tree::G_CINDER) * 1.6;
            let ice: f64 = self.share(Tree::G_WINTER) * 1.6;
            let dark: f64 = self.share(Tree::G_SHADE);
            if glow > 0. && self.g.rnd.next_double() < 0.3 + glow { o.set_burning(rt::names::max(o.burning(), 2.)); }
            if ice > 0. && self.g.rnd.next_double() < 0.3 + ice { o.set_frozen(rt::names::max(o.frozen(), 2.)); }
            if dark > 0. { self.a.set_hp(min(self.a.max(), self.a.hp() + b.damage.get() * 0.10 * dark)); }
            if self.wears(wear::Boon::THORNS) {
                let t: Ref<actor::Blow> = actor::Blow::new();
                t.by.set(self.a.clone());
                t.damage.set(rt::names::max(1., b.damage.get() * 0.3));
                t.dx.set(-b.dx.get());
                t.dz.set(-b.dz.get());
                t.push.set(1.5);
                t.magic.set(true);
                self.g.later(0.05, &{
                    let o = o.clone();
                    let t = t.clone();
                    fun!(move || {
                        if !o.dead() { o.take(&t); }
                    })
                });
            }
        }
        k * (1. - stop)
    }
    /// Something worn takes some wear.
    pub fn dent(&self, i: i32, n: i32) {
        let w: Ref<Wear> = self.a.worn[i].clone();
        if w.is_null() || self.g.creative.get() || self.spared(&w.charms) { return; }
        w.used.add(n);
        self.worn(i);
    }
    /// A piece that has been used up falls apart.
    pub fn worn(&self, i: i32) {
        let w: Ref<Wear> = self.a.worn[i].clone();
        if w.used.get() >= w.uses() && !self.g.creative.get() {
            self.a.worn.set(i, Ref::NULL);
            self.g.toast(&cat!(w.name.get(), " fell apart"));
            self.g.sound.ui(&s!("break"), 0.7, 1.);
            self.limits();
        }
    }
    /// How much of the outfit is made of a material (index in Materials.GUARDS), 0 to 1.
    pub fn share(&self, made: i32) -> f64 {
        let mut t: f64 = 0.;
        for q in self.a.worn.slice() {
            if !q.is_null() && q.made.get() == made { t += q.slot.get().share.get(); }
        }
        t
    }
    /// Share of a fall's harm that is felt.
    pub fn soft(&self) -> f64 {
        (if self.wears(wear::Boon::FEATHER) { 0.3 } else { 1. }) * (1. - self.share(12) * 0.7) * self.perks.less(perk::Bonus::FALL) * (1. - min(0.8,
            Charm::LEAP.part(self.charm(Charm::LEAP))))
    }
    /// What clothes do by themselves every five seconds: heartwood mends, iron rusts in water, moonsilver heals at night.
    pub fn clothes(&self) {
        {
            let mut i: i32 = 0;
            while i < self.a.worn.len() {
                'c3: {
                    let w: Ref<Wear> = self.a.worn[i].clone();
                    if w.is_null() { break 'c3; }
                    if (w.made.get() == 7 || w.made.get() == 22 || w.boon.get() == wear::Boon::MENDING) && w.used.get() > 0 { w.used.sub(1); }
                    if w.made.get() == 5 && self.a.m.wet() > 0.3 {
                        w.used.add(2);
                        self.worn(i);
                    }
                }
                i += 1;
            }
        }
        if self.share(11) > 0. && (self.g.sky.day.get() as f64) < 0.3 && self.a.hp() < self.a.max() { self.a.set_hp(min(self.a.max(), self.a.hp() + 0.2
            + self.share(11))); }
    }
    /// Puts on a piece from the bag; what was worn there comes back in its place.
    pub fn put_on(&self, i: i32) {
        if !self.bag.s[i].is_null() && !self.bag.s[i].wear.peek().is_null() {
            self.a.feel(if self.bag.s[i].wear.peek().rarity.get().ordinal() > 3 { face::Feel::JOY } else if self.bag.s[i].wear.peek().rarity.get().ordinal() > 1 { face::Feel::PROUD } else { face::Feel::GLAD }, 2.);
        }
        let s: Ref<items::Stack> = self.bag.s[i].clone();
        if s.is_null() || s.wear.peek().is_null() { return; }
        let k: i32 = s.wear.peek().slot.get().ordinal();
        let old: Ref<Wear> = self.a.worn[k].clone();
        self.a.worn.set(k, s.wear.get());
        self.bag.s.set(i, if old.is_null() { Ref::NULL } else { items::Stack::new_1(&old) });
        self.bag.changes.add(1);
        self.dressed();
    }
    /// After changing clothes: sounds, sparkles for precious pieces, new limits.
    pub fn dressed(&self) {
        let mut metal: bool = false;
        for q in self.a.worn.slice() { metal |= !q.is_null() && q.line() != wear::Line::CLOTH; }
        self.g.sound.ui(&(if metal { s!("buckle") } else { s!("cloth") }), 0.5, 1.);
        self.limits();
        self.g.goal(&s!("wear"));
    }
    /// Works out how much health and stamina there is, how heavy the armor feels and how quick the hands are.
    pub fn limits(&self) {
        for i in 0..5 { self.stats.set(i, self.born[i] + self.perks.raised(i)); }
        let m: f64 = (20 + self.grown[0] + (if self.wears(wear::Boon::HEARTY) { 2 } else { 0 })) as f64 + self.perks.of(perk::Bonus::HEALTH)
            + (self.hearts() * 2) as f64;
        let mut w: f64 = 0.;
        self.a.set_max(m);
        self.a.set_hp(min(self.a.hp(), m));
        for q in self.a.worn.slice() {
            if !q.is_null() { w += q.guard().weight * q.slot.get().share.get(); }
        }
        self.load.set(rt::names::max(0., w) * Skill::weight(&self.stats));
        self.a.f.peek().tempo.set(Skill::hands(&self.stats) * (1. + self.perks.of(perk::Bonus::TEMPO)));
        self.a.f.peek().dodging.set(self.perks.less(perk::Bonus::DODGE));
        self.a.f.peek().recover.set(Skill::breath(&self.stats));
        self.a.f.peek().max_stamina.set((100 + self.grown[1] * 10 + (if self.wears(wear::Boon::TIRELESS) { 25 } else { 0 })) as f64
            + self.perks.of(perk::Bonus::STAMINA));
    }
    /// Reads a spell book: learns the spell or knows it better.
    pub fn read(&self, s: Spell) -> bool {
        let i: i32 = s.ordinal();
        if self.knows[i] >= 5 {
            self.g.toast(&cat!("You know ", s.title, " by heart"));
            return false;
        }
        self.knows.add(i, 1);
        self.growth.gain(if self.knows[i] == 1 { Growth::SPELL } else { Growth::SPELL / 3. });
        if self.spell.get().is_null() || self.knows[i] == 1 { self.spell.set(s); }
        self.g.sound.ui(&s!("spell_soft"), 0.8, 1.);
        let c: i32 = 0xff000000_u32 as i32 | s.color.get();
        let p: Arr<f64> = self.a.hand(0, 1.);
        self.g.fx.burst(self.g.fx.or(&s!("Magic Glow"), Fx::STAR), 40, p[0], p[1] + 0.3, p[2], 0.3, 2., 0.16, 1., c, 5., -1.);
        self.g.fx.floor(&s!("Magic Circle"), self.a.m.x(), self.a.m.y() + 0.06, self.a.m.z(), 1.5, self.a.yaw(), 1.4, c, 3.);
        self.a.f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().ALL, 1.);
        self.g.hud.banner(&(if self.knows[i] == 1 { s.title.clone() } else { cat!(s.title, " ", Player::st().ROMAN[self.knows[i]].clone()) }),
            &(if self.knows[i] == 1 { s!("New spell. [Cast]: cast   [Spell]: next spell") } else { s!("The spell grows stronger") }));
        self.g.goal(&s!("spell"));
        true
    }
    pub fn magic(&self, dt: f64, active: bool) {
        for i in 0..self.rests.len() { self.rests.set(i, rt::names::max(0., self.rests[i] - dt)); }
        self.mana_rest.sub(dt);
        let top: f64 = self.max_mana();
        if self.mana_rest.get() < 0. {
            self.mana.set(min(top, self.mana.get() + dt * (3. + top * 0.045) * (1. + self.share(15) * 0.6) * Skill::clear(&self.stats) * (1.
                + self.perks.of(perk::Bonus::CLEAR))));
        }
        self.mana.set(min(self.mana.get(), top));
        if self.g.creative.get() { self.mana.set(top); }
        if !active || !self.boat.peek().is_null() { return; }
        let w: Ref<Window> = self.g.win.clone();
        if self.morph.active() {
            if Key::ABILITY.hit(&w) { self.morph.end(); }
            return;
        }
        if self.riding.mounted() {
            if Key::CAST.hit(&w) { self.cast(); }
            return;
        }
        if Key::CAST.hit(&w) { self.cast(); }
        if Key::ABILITY.hit(&w) {
            if Key::EXTRA.held(&w) { self.perks.swap(false); } else if !self.climbing.get() && !self.g.build.on.get() { self.perks.use_(); }
        }
    }
    /// Seconds a spell rests after it was cast.
    pub fn resting(&self, s: Spell) -> f64 { s.rest.get() * Skill::rest(&self.stats) * self.perks.less(perk::Bonus::REST) }
    /// Casts the chosen spell towards the crosshair.
    pub fn cast(&self) -> bool {
        if self.spell.get().is_null() {
            self.g.toast(&s!("You know no spells yet. Read a spell book"));
            return false;
        }
        let i: i32 = self.spell.get().ordinal();
        let rank: i32 = rt::names::max(1, self.knows[i]);
        if self.rests[i] > 0. {
            self.g.toast(&cat!(self.spell.get().title, " is recharging"));
            return false;
        }
        if self.a.stun() > 0. || self.climbing.get() || self.gliding.get() {
            self.g.toast(&(if self.a.stun() > 0. { s!("Stunned for a moment") } else { s!("Land before casting") }));
            return false;
        }
        let mut pays: f64 = self.spell.get().mana.get();
        if !self.g.creative.get() && self.mana.get() < pays && self.perks.has(Perk::BLOOD_MAGIC) {
            let blood: f64 = (pays - self.mana.get()) * 0.22;
            if self.a.hp() > blood + 1. {
                self.a.set_hp(self.a.hp() - blood);
                self.a.set_hurt(0.5);
                pays = self.mana.get();
                self.g.fx.burst(Fx::STAR, 10, self.a.m.x(), self.a.m.y() + 1.1, self.a.m.z(), 0.3, 1., 0.12, 0.6, 0xffff5a6a_u32 as i32, 4., 0.);
            }
        }
        if self.mana.get() < pays && !self.g.creative.get() {
            self.g.toast(&s!("Not enough magic power"));
            self.g.sound.ui(&s!("empty"), 0.5, 0.8);
            return false;
        }
        let up: bool = Magic::overhead(self.spell.get());
        let windup: f64 = Magic::windup(self.spell.get());
        let at: Arr<f64> = self.aim_point(60.);
        self.a.set_yaw(self.yaw.get().sin().atan2(-self.yaw.get().cos()));
        self.a.f.peek().play(&s!("cast"), &(if up { Style::st().CASTUP.clone() } else { Style::st().CAST.clone() }), &Motion::st().ALL, 1.15);
        let s: Spell = self.spell.get();
        let brim: bool = self.perks.has(Perk::OVERFLOW) && self.mana.get() >= self.max_mana() - 0.5;
        let paid: f64 = if self.g.creative.get() { 0. } else { pays };
        self.mana.sub(paid);
        self.rests.set(i, self.resting(s));
        self.mana_rest.set(1.2);
        self.combat.set(5.);
        let power: f64 = (1. + (rank - 1) as f64 * 0.18) * Skill::spell(&self.stats) * (1. + self.perks.of(perk::Bonus::SPELL)) * (if brim { 1.5 } else { 1. });
        self.g.magic.charge(s, &self.a, windup);
        self.g.later(windup, &{
            let at = at.clone();
            let this = me(self);
            fun!(move || {
                if this.a.dead() { return; }
                if this.g.magic.cast(s, &this.a, &at, power) { this.perks.casted(s, &at, power); } else {
                    this.mana.set(min(this.max_mana(), this.mana.get() + paid));
                    this.rests.set(s.ordinal(), 0.);
                }
            })
        });
        self.g.goal(&s!("cast"));
        true
    }
    /// Motes around precious weapons, and light from sunlit ones.
    pub fn sparkle(&self, dt: f64) {
        let t: Ref<items::Tool> = self.tool();
        if t.is_null() || self.a.dead() { return; }
        let q: i32 = t.rarity.get().ordinal();
        if t.has(Power::SUN) {
            let p: Arr<f64> = self.a.hand(0, 1.);
            self.g.light(p[0], p[1] + 0.4, p[2], 3.2, 2.7, 1.7, 15.);
        }
        if q < 3 { return; }
        let mut s: Arr<f64> = self.a.a1.clone();
        let mut e: Arr<f64> = self.a.b1.clone();
        if t.type_.get().gun() {
            s = self.a.hand(0, 1.);
            e = self.a.muzzle.clone();
        }
        let c: i32 = 0xff000000_u32 as i32 | Gear::shine(&t);
        if self.g.rnd.next_double() < dt * (if q == 4 { 26 } else { 9 }) as f64 {
            let k: f64 = self.g.rnd.next_double();
            self.g.fx.add(Fx::STAR, s[0] + (e[0] - s[0]) * k + self.g.rnd.next_gaussian() * 0.03, s[1] + (e[1] - s[1]) * k + self.g.rnd.next_gaussian() * 0.03,
                s[2] + (e[2] - s[2]) * k + self.g.rnd.next_gaussian() * 0.03, self.a.m.vx() * 0.4, 0.25 + self.g.rnd.next_double() * 0.3, self.a.m.vz() * 0.4,
                0.06, 0.8, c, 5., -0.2, 1.);
        }
        if q == 4 {
            let x: f64 = (s[0] + e[0]) / 2.;
            let y: f64 = (s[1] + e[1]) / 2.;
            let z: f64 = (s[2] + e[2]) / 2.;
            self.g.light(x, y, z, (c >> 16 & 255) as f64 / 210., (c >> 8 & 255) as f64 / 210., (c & 255) as f64 / 210., 5.);
        }
    }
    pub fn write(&self, o: &Output) {
        o.write_double(self.mana.get());
        o.write_int(self.knows.len());
        for k in self.knows.iter() { o.write_int(k); }
        o.write_int(if self.spell.get().is_null() { -1 } else { self.spell.get().ordinal() });
        for s in self.born.iter() { o.write_int(s); }
        for s in self.grown.iter() { o.write_int(s); }
        self.growth.write(o);
        self.perks.write(o);
        self.lore.write(o);
        for q in self.a.worn.slice() {
            let on: bool = !q.is_null() && !self.g.marks.laid();
            // already in the grave
            o.write_boolean(on);
            if on { Bag::wear_2(o, q); }
        }
        self.a.person.peek().write(o);
    }
    pub fn read_2(&self, i: &Input, places: i32) {
        self.mana.set(i.read_double());
        let n: i32 = i.read_int();
        for k in 0..n {
            let v: i32 = i.read_int();
            if k < self.knows.len() { self.knows.set(k, v); }
        }
        let s: i32 = i.read_int();
        self.spell.set(if s < 0 || s >= Spell::values().len() { Spell::NULL } else { Spell::values()[s] });
        for k in 0..5 { self.born.set(k, i.read_int()); }
        for k in 0..3 { self.grown.set(k, i.read_int()); }
        self.growth.read(i);
        self.perks.read(i);
        self.lore.read_1(i);
        for k in 0..places { self.a.worn.set(k, if i.read_boolean() { Bag::wear(i) } else { Ref::NULL }); }
        self.a.looks(&Person::read(i));
        self.limits();
    }
    pub fn hands(&self, h: &Ref<items::Stack>, t: &Ref<items::Tool>, gun: &Ref<Gun>, melee: bool, aim: bool, dt: f64) {
        let w: Ref<Window> = self.g.win.clone();
        let f: Ref<Fighter> = self.a.f.get();
        let L: bool = Key::ATTACK.held(&w);
        let R: bool = Key::USE.held(&w);
        let cl: bool = Key::ATTACK.hit(&w);
        let cr: bool = Key::USE.hit(&w);
        let id: i32 = if h.is_null() { 0 } else { h.id.get() };
        self.place_t.sub(dt);
        f.aiming.set(aim);
        if !h.is_null() && !Spell::of(id).is_null() && !self.crouch.get() {
            self.prompt.set(s!("[Use]: read the spell book"));
            if cr {
                if self.read(Spell::of(id)) { self.spend(); }
                return;
            }
        }
        if !self.facing.peek().is_null() && !self.facing.peek().horse.peek().is_null() && self.facing.peek().dist(&self.a) - self.facing.peek().m.w() < 3.6 {
            let offer: Str = self.riding.offer(self.facing.peek(), id);
            if !offer.is_null() {
                self.prompt.set(offer.clone());
                if cr {
                    self.riding.use_(&self.facing.get(), id);
                    return;
                }
                if !L && !cl {
                    f.guard.set(f.aiming.put(false));
                    return;
                }
            }
        }
        // guns
        if !gun.is_null() {
            let cam_yaw: f64 = self.yaw.get().sin().atan2(-self.yaw.get().cos());
            let at: Arr<f64> = self.aim_point(170.);
            let mz: Arr<f64> = self.a.muzzle.clone();
            let sx: f64 = self.a.m.x();
            let sy: f64 = self.a.m.y() + 1.42;
            let sz: f64 = self.a.m.z();
            let dx: f64 = at[0] - sx;
            let dy: f64 = at[1] - sy;
            let dz: f64 = at[2] - sz;
            f.aim_yaw.set(Actor::wrap(dx.atan2(dz) - self.a.yaw()));
            f.aim_pitch.set(dy.atan2(hypot(dx, dz)));
            let ammo: i32 = if t.type_.get() == items::Type::SCATTER { Items::SHELLS } else { Items::SHOT };
            let spare: i32 = if self.g.creative.get() { 999 } else { self.bag.count(ammo) };
            if (Key::RELOAD.hit(&w) || cl && gun.loaded.get() == 0) && gun.loaded.get() < gun.magazine.get() {
                if gun.start_reload(spare) { self.g.sound.ui(&s!("reload"), 0.7, 1.); } else if gun.reloading.get() < 0. {
                    self.g.sound.ui(&s!("empty"), 0.7, 1.);
                    if spare == 0 { self.g.toast(&cat!("Out of ", Items::st().DEF[ammo].name.to_lower_case())); }
                }
            }
            if f.attack.peek().is_null() && f.dodge.get() < 0. && gun.fire(L, dt) > 0 {
                self.shooting.set(0.9);
                self.g.shoot(&self.a, t, gun, &at, aim, hypot(self.a.m.vx(), self.a.m.vz()) / 5.);
                f.shot(gun.kick.get());
                self.kick.add(gun.kick.get() as f32);
                self.shake(if t.type_.get() == items::Type::PISTOL { 0.10 } else if t.type_.get() == items::Type::SCATTER { 0.3 } else { 0.12 });
                self.wear(t, 1);
                self.g.goal(&s!("gun"));
                if !self.g.creative.get() && self.g.rnd.next_int_below(10) < self.perks.n(Perk::SAVER) { gun.loaded.add(1); }
            }
            if Key::BASH.hit(&w) { f.press(1); }
            f.guard.set(false);
            return;
        }
        let mut q0: Ref<Mob> = Default::default();
        let foe: bool = self.lock.peek().bind_to(&mut q0) && !q0.civil() && !Tame::own(q0.up_to::<Actor>())
            || !self.near(self.yaw.get().sin().atan2(-self.yaw.get().cos()), 3.4, 0.9).is_null()
            && (self.near(self.yaw.get().sin().atan2(-self.yaw.get().cos()), 3.4, 0.9).foe() || !self.facing.peek().is_null() && !self.facing.peek().civil()
                && !Tame::own(self.facing.peek().up_to::<Actor>())) || !self.game().is_null();
        let digs: bool = t.is_null() || t.type_.get().digs() && self.a.second.peek().is_null() && !Key::HEAVY.hit(&w);
        // right button: people, doors and stations first, then eating, placing or guarding
        if cr && !self.facing.peek().is_null() && self.facing.peek().civil() && self.facing.peek().target() != self.a && self.facing.peek().dist(&self.a) < 4. {
            self.g.talk(&self.facing.get());
            return;
        }
        if !self.facing.peek().is_null() && self.facing.peek().civil() && self.facing.peek().dist(&self.a) < 4.
            && self.facing.peek().target() != self.a { self.prompt.set(cat!("[Use]: talk to ", self.facing.peek().name.get())); }
        let mut used: bool = false;
        if !self.facing.peek().is_null() && self.facing.peek().dist(&self.a) - self.facing.peek().m.w() < 3.6 && !(id == Items::DROWSE
            && self.facing.peek().slumber() <= 0.) {
            let o: Str = Tame::offer(self.facing.peek(), id);
            if !o.is_null() {
                self.prompt.set(cat!("[Use]: ", o, if !self.facing.peek().tame.peek().is_null() && !self.crouch.get() {
                    cat!("   sneak and [use]: ", if self.facing.peek().tame.peek().stay.get() { s!("come along") } else { s!("wait here") })
                } else { s!("") }));
                if cr {
                    Tame::act(self.facing.peek(), id);
                    self.g.goal(&(if !self.facing.peek().tame.peek().is_null() { s!("pet") } else { s!("drowse") }));
                    return;
                }
            }
        }
        if id == Items::DROWSE {
            if self.prompt.peek().is_null() { self.prompt.set(s!("[Use]: throw the drowse bread")); }
            if cr {
                let cx: f64 = self.yaw.get().sin() * self.pitch.get().cos();
                let cz: f64 = -self.yaw.get().cos() * self.pitch.get().cos();
                let o: Ref<game::Drop> = self.g.drop_(&items::Stack::new_2(id, 1), self.a.m.x() + cx * 0.6, self.a.m.y() + 1.4, self.a.m.z() + cz * 0.6,
                    cx * 11., self.pitch.get().sin() * 9. + 3.2, cz * 11.);
                self.spend();
                f.play(&s!("throw"), &Style::st().CAST, &Motion::st().ARMS, 1.3);
                self.g.sound.at(&s!("swing"), self.a.m.x(), self.a.m.y() + 1., self.a.m.z(), 0.5, 1.2);
                self.place_t.set(0.4);
                return;
            }
        }
        let mut q: Ref<Pet> = Default::default();
        if self.facing.peek().bind_to(&mut q) && q.dist(&self.a) < 4. {
            self.prompt.set(cat!("[Use]: pat ", q.name.get()));
            if cr {
                q.pat();
                self.g.goal(&s!("pet"));
                return;
            }
        }
        if !self.remains.peek().is_null() && self.facing.peek().is_null() && f.attack.peek().is_null() {
            self.prompt.set(cat!("[Use]: search ", if self.remains.peek().civil() { self.remains.peek().name.get() } else { cat!("the fallen ",
                Facts::pretty(self.remains.peek().kind.get()).to_lower_case()) }));
            if cr {
                self.g.menu.fallen.open(&self.remains.get());
                return;
            }
        }
        let nb: Ref<Boat> = if self.facing.peek().is_null() && self.remains.peek().is_null() { self.boat_near() } else { Ref::NULL };
        if !nb.is_null() {
            self.prompt.set(s!("[Use]: board the boat   [Attack]: pack it up"));
            if cr {
                self.boat.set(nb.clone());
                self.boat_yaw.set(nb.yaw.get());
                self.yaw.set(Actor::wrap(PI - nb.yaw.get()));
                self.g.sound.at(&s!("step_wood"), nb.x.get(), nb.y.get(), nb.z.get(), 0.8, 0.8);
                return;
            }
            if cl && !foe {
                self.g.boats.remove(&nb);
                self.g.drop_(&items::Stack::new_2(Items::BOAT, 1), self.a.m.x(), self.a.m.y() + 1., self.a.m.z(), 0., 2., 0.);
                self.g.sound.at(&s!("break"), nb.x.get(), nb.y.get(), nb.z.get(), 0.6, 0.8);
                return;
            }
        }
        if !self.g.decor.facing.peek().is_null() && self.facing.peek().is_null() && self.remains.peek().is_null() && f.attack.peek().is_null() {
            self.prompt.set(cat!("[Use]: take ", self.g.decor.facing.peek().s.peek().name()));
            if cr {
                self.g.decor.take(&self.g.decor.facing.get());
                self.place_t.set(0.3);
                return;
            }
        }
        if !h.is_null() && !h.wear.peek().is_null() {
            if self.prompt.peek().is_null() { self.prompt.set(s!("[Use]: put it on")); }
            if cr {
                self.put_on(self.slot.get());
                return;
            }
        }
        if !Trinket::of(id).is_null() {
            if self.prompt.peek().is_null() { self.prompt.set(s!("[Use]: wear it")); }
            if cr {
                self.trinkets.wear(&self.bag, self.slot.get());
                return;
            }
        }
        if id == Items::DRAGONHEART || id == Items::MINOHORN || id == Items::GRAVEBELL || id == Items::MENDING {
            if self.prompt.peek().is_null() {
                self.prompt.set(if id == Items::GRAVEBELL { s!("[Use]: ring for your pets") } else if id == Items::MENDING { s!("[Use]: mend what you wear") } else if id == Items::MINOHORN { s!("[Use]: blow the horn") } else { s!("[Use]: take it to heart") });
            }
            if cr {
                self.keepsake(id);
                return;
            }
        }
        if id == Items::BOAT {
            if self.prompt.peek().is_null() { self.prompt.set(s!("[Use.] on water: launch the boat")); }
            if cr {
                if self.launch() {
                    if !self.g.creative.get() { self.spend(); }
                } else { self.g.toast(&s!("Look at water that is wide enough")); }
                return;
            }
        }
        if !self.look.peek().is_null() && Openings::secondary(self.look.peek().v.get() & 255) && self.facing.peek().is_null() {
            self.prompt.set(cat!("[Use]: ", Home::word(self.look.peek().v.get() & 255), "   Sneak and [Use]: look inside"));
            if cr {
                if self.crouch.get() { self.g.menu.chest(self.look.peek().x.get(), self.look.peek().y.get(), self.look.peek().z.get()); } else {
                    self.g.rooms.use_(self.look.peek().v.get() & 255, self.look.peek().x.get(), self.look.peek().y.get(), self.look.peek().z.get());
                }
                return;
            }
        } else if !self.look.peek().is_null() && !self.crouch.get() {
            let mut p: Str = if !self.g.watch.gate_3(self.look.peek().x.get(), self.look.peek().y.get(),
                self.look.peek().z.get()).is_null() { s!("knock at the gate") } else { self.g.delve.use_(self.look.peek().x.get(), self.look.peek().y.get(),
                self.look.peek().z.get()) };
            if p.is_null() {
                p = self.g.heights.use_(self.look.peek().x.get(), self.look.peek().y.get(), self.look.peek().z.get());
            }
            if p.is_null() {
                p = self.g.places.use_(self.look.peek().x.get(), self.look.peek().y.get(), self.look.peek().z.get());
            }
            if p.is_null() {
                p = if Openings::storage(self.look.peek().v.get()) { s!("look inside") } else if Openings::window(self.look.peek().v.get()) { s!("open or close window") } else { Player::usable(self.look.peek().v.get() & 255) };
            }
            if !p.is_null() && self.facing.peek().is_null() {
                self.prompt.set(cat!("[Use]: ", p));
                if cr {
                    self.use_(&self.look.get());
                    used = true;
                    self.place_t.set(0.3);
                }
            }
        }
        let brew: Brew = if h.is_null() { Brew::NULL } else { Brew::of(id) };
        if !brew.is_null() && self.prompt.peek().is_null() { self.prompt.set(s!("[Use]: drink")); }
        if !used && R && !h.is_null() && (!brew.is_null() && (cr || self.eating.get() >= 0.) || !Items::st().FOOD[id].is_null() && (self.a.hp() < self.a.max()
            || f.stamina.get() < f.max_stamina.get() - 5. || self.eating.get() >= 0.)) && !(cr && !self.look.peek().is_null() && Items::placeable(id)) {
            if self.eating.get() < 0. {
                self.eating.set(0.);
                if !self.a.face.peek().is_null() { self.a.face.peek().chew(1.); }
                f.play(&s!("eat"), &Style::st().EAT, &Motion::st().ARMS, 1.);
            }
            self.eating.add(dt);
            if self.eating.get() > 0.35 && self.eating.get() - dt <= 0.35 || self.eating.get() > 0.7 && self.eating.get() - dt <= 0.7 {
                self.g.sound.ui(&(if !brew.is_null() { s!("drink") } else { s!("eat") }), 0.6, 1.);
                if brew.is_null() {
                    let p: Arr<f64> = self.a.pose.peek().tip(self.a.model.peek().rig.peek().id(&s!("head")), 1.);
                    self.g.fx.burst(Fx::CHUNK, 4, self.a.m.x() + self.a.yaw().sin() * 0.2, self.a.m.y() + 1.45, self.a.m.z() + self.a.yaw().cos() * 0.2, 0.03,
                        1., 0.04, 0.4, 0xffc89058_u32 as i32, 0., 9.);
                }
            }
            if self.eating.get() > 0.8 && !brew.is_null() {
                self.spend();
                self.eating.set(-1.);
                self.lore.drink(brew);
                self.a.feel(face::Feel::CURIOUS, 1.8);
            } else if self.eating.get() > 1. {
                let fd: Arr<f32> = Items::st().FOOD[id].clone();
                self.a.set_hp(min(self.a.max(), self.a.hp() + fd[0] as f64 * Skill::food(&self.stats) * (1. + self.perks.of(perk::Bonus::FOODS))));
                f.stamina.set(min(f.max_stamina.get(), f.stamina.get() + fd[1] as f64));
                f.tired.set(0.);
                self.perks.veil_meal(id);
                self.a.feel(face::Feel::GLAD, 1.8);
                self.spend();
                self.growth.deed(0.5);
                self.eating.set(-1.);
                self.g.goal(&s!("eat"));
            }
            return;
        } else if self.eating.get() >= 0. {
            self.eating.set(-1.);
            f.stop_play();
        }
        let block_item: bool = !h.is_null() && Items::placeable(id);
        if block_item && Key::SHAPE.hit(&w) && self.g.menu.chooser.open() { return; }
        if !used && block_item && !self.look.peek().is_null() {
            if self.prompt.peek().is_null() && self.g.hints.get() > 0 {
                self.prompt.set(if Build::building(id) {
                    cat!("[Use]: place   [Shape]: ", if self.shape.get() == 0 { s!("shape") } else { Shapes::st().NAMES[self.shape.get()].to_lower_case() },
                        "   [Build]: build walls, floors, roofs")
                } else { s!("[Use]: place   [Build]: build walls, floors, roofs") });
            }
            if R && self.place_t.get() <= 0. {
                self.place_t.set(if cr { 0.28 } else { 0.16 });
                if self.place_held(id) {
                    f.play(&s!("place"), &Style::st().PLACE, &Motion::st().RIGHT, 1.5);
                    if !self.g.creative.get() { self.spend(); }
                    self.growth.deed(0.1);
                    self.g.goal(&s!("place"));
                }
            }
        }
        f.guard.set(!used && R && melee && self.place_t.get() <= 0. && f.attack.peek().is_null() && self.a.m.ground());
        // left button: fight or dig
        if digs && !foe && f.attack.peek().is_null() && f.dodge.get() < 0. {
            if L && !self.look.peek().is_null() { self.dig(&self.look.get(), t, dt); } else {
                self.progress.set(0.);
                if f.playing(&s!("dig")) { f.stop_play(); }
                if cl && self.look.peek().is_null() { f.press(1); }
            }
            self.hold_l.set(0.);
            self.heavy_done.set(true);
        } else {
            self.progress.set(0.);
            if f.playing(&s!("dig")) { f.stop_play(); }
            if cl {
                f.press(1);
                self.hold_l.set(0.);
                self.heavy_done.set(false);
            }
            if L {
                self.hold_l.add(dt);
                if self.hold_l.get() > 0.30 && !self.heavy_done.get() {
                    self.heavy_done.set(true);
                    f.press(2);
                }
            } else { self.hold_l.set(0.); }
            if Key::HEAVY.hit(&w) { f.press(2); }
        }
        if !f.attack.peek().is_null() && f.swing.get() != self.swing_id.get() {
            self.swing_id.set(f.swing.get());
            self.combat.set(5.);
            if (f.attack.peek().heavy.get() || self.g.rnd.next_int_below(4) == 0) && !self.g.voices.yell(&s!("attack"),
                if f.attack.peek().heavy.get() { 0.7 } else { 0.45 }) {
                self.g.sound.at(&cat!("shout", self.a.sex()), self.a.m.x(), self.a.m.y() + 1.6, self.a.m.z(),
                    if f.attack.peek().heavy.get() { 0.6 } else { 0.35 }, self.a.pitch());
            }
            self.g.sound.at(&(if f.attack.peek().heavy.get() || f.weapon.peek().kind.get().two.get() { s!("bigswing") } else { s!("swing") }), self.a.m.x(),
                self.a.m.y() + 1.2, self.a.m.z(), 0.7, if f.weapon.peek().kind.get() == weapon::Kind::DAGGERS { 1.3 } else if f.weapon.peek().kind.get() == weapon::Kind::FISTS { 1.15 } else { 0.95 + self.g.rnd.next_double() * 0.1 });
            // heavy and enchanted blows leave a trail
            let tool: Ref<items::Tool> = self.tool();
            let gem: i32 = if tool.is_null() { 0 } else { tool.gem.get() };
            if f.weapon.peek().kind.get() != weapon::Kind::FISTS && (f.attack.peek().heavy.get() || gem > 0) { self.g.magic.swoosh(&self.a, gem == 2); }
        }
    }
    pub fn spend(&self) {
        let h: Ref<items::Stack> = self.held();
        if h.is_null() || self.g.creative.get() { return; }
        if h.n.dec() - 1 <= 0 { self.bag.s.set(self.slot.get(), Ref::NULL); }
        self.bag.changes.add(1);
    }
    pub fn light(t: &Ref<items::Tool>) -> bool {
        !t.is_null() && (match t.type_.get() {
            items::Type::AXE | items::Type::SWORD | items::Type::MACE | items::Type::RAPIER => { true }
            _ => { false }
        })
    }
    pub fn pair(&self, t: &Ref<items::Tool>) {
        let next: Ref<items::Stack> = self.bag.s[(self.slot.get() + 1) % 9].clone();
        let off: Ref<items::Tool> = if self.paired.get() && Player::light(t) && !next.is_null() && Player::light(next.tool.peek())
            && self.a.worn[wear::Slot::SHIELD.ordinal()].clone().is_null() { next.tool.get() } else { Ref::NULL };
        if off != self.a.second.get() {
            self.a.second.set(off.clone());
            self.a.f.peek().hold(&self.a.f.peek().weapon.get(), &(if off.is_null() { Ref::NULL } else { off.weapon.clone() }));
        }
    }
    pub fn wear(&self, t: &Ref<items::Tool>, mut n: i32) {
        if t.is_null() || self.g.creative.get() || t.has(Power::LASTING) { return; }
        let q: f64 = n as f64 * self.perks.less(perk::Bonus::LASTS) * (1. - Charm::STURDY.part(t.charm(Charm::STURDY)) * 0.8);
        n = q as i32 + (if self.g.rnd.next_double() < q - q as i32 as f64 { 1 } else { 0 });
        t.used.add(n);
        if t.used.get() >= t.uses() {
            {
                let mut i: i32 = 0;
                while i < self.bag.s.len() {
                    if !self.bag.s[i].is_null() && self.bag.s[i].tool.get() == *t { self.bag.s.set(i, Ref::NULL); }
                    i += 1;
                }
            }
            self.g.toast(&cat!(t.name.get(), " broke"));
            self.g.sound.ui(&s!("break"), 0.8, 1.4);
            let p: Arr<f64> = self.a.hand(0, 1.);
            self.g.fx.burst(Fx::CHUNK, 14, p[0], p[1], p[2], 0.1, 3., 0.06, 0.7, 0xff000000_u32 as i32 | Items::st().HEADS[t.head.get()].color, 0., 10.);
            self.a.hold(&Ref::NULL);
        }
    }
    /// Seconds a material holds out against bare hands (null) or a tool. The right tool is three times as fast as a fist even when it is only made of wood,
    /// better heads are faster still; a wrong one hardly helps, and rock that asks for a better pickaxe holds out longer for every step that is missing.
    pub fn time(t: &Ref<items::Tool>, id: i32) -> f64 {
        let need: i32 = Items::tool_for(id);
        let fits: bool = !t.is_null() && (need == 1 && (t.type_.get() == items::Type::PICK || t.type_.get() == items::Type::HAMMER) || need == 2
            && (t.type_.get() == items::Type::AXE || t.type_.get() == items::Type::GREATAXE) || need == 3 && (t.type_.get() == items::Type::SHOVEL
            || t.type_.get() == items::Type::HAMMER));
        let mut s: f64 = if need == 0 { 1.6 } else if fits {
            3. * t.dig_speed() / Items::st().HEADS[0].speed * (if t.type_.get() == items::Type::HAMMER { 0.42 } else { 1. })
        } else if !t.is_null() { 1.15 } else { 1. };
        if fits { s *= 1. + Charm::DIG.part(t.charm(Charm::DIG)); }
        let less: i32 = rt::names::max(0, Items::tier(id) - rt::names::max(1, if fits { t.tier() } else { 0 }));
        Items::hardness(id) * 2.2 * (1. + 0.6 * less as f64) / s
    }
    pub fn yields(t: &Ref<items::Tool>, id: i32) -> bool {
        let tier: i32 = Items::tier(id);
        tier == 0 || !t.is_null() && (t.type_.get() == items::Type::PICK || t.type_.get() == items::Type::HAMMER) && t.tier() >= tier
    }
    /// Whoever digs straight down shuffles over the block, so that they go down with the hole instead of standing across its rim.
    pub fn centre(&self, r: &Ref<space::Ray>, dt: f64) {
        let m: Ref<Mover> = self.a.m.clone();
        if self.pitch.get() > -1.2 || !m.ground() || r.y.get() != (m.y() - 0.1).floor() as i32 || hypot(m.vx(), m.vz()) > 0.6 { return; }
        let q: f64 = m.w() + 0.04;
        let x: f64 = rt::names::max(r.x.get() as f64 + q, min((r.x.get() + 1) as f64 - q, m.x())) - m.x();
        let z: f64 = rt::names::max(r.z.get() as f64 + q, min((r.z.get() + 1) as f64 - q, m.z())) - m.z();
        let l: f64 = hypot(x, z);
        if l < 1e-3 { return; }
        let k: f64 = min(1., dt * 1.8 / l);
        if m.free_3(m.x() + x * k, m.y() + 0.01, m.z() + z * k) {
            m.set_x(m.x() + x * k);
            m.set_z(m.z() + z * k);
        }
    }
    pub fn dig(&self, r: &Ref<space::Ray>, t: &Ref<items::Tool>, dt: f64) {
        self.centre(r, dt);
        let id: i32 = Blocks::what(r.v.get());
        if r.x.get() != self.mx.get() || r.y.get() != self.my.get() || r.z.get() != self.mz.get() {
            self.mx.set(r.x.get());
            self.my.set(r.y.get());
            self.mz.set(r.z.get());
            self.progress.set(0.);
            self.g.ease.tool(id);
        }
        if id == Blocks::BEDROCK { return; }
        if self.g.delve.fast(r.x.get(), r.y.get(), r.z.get()) {
            if self.progress.get() == 0. {
                self.progress.set(1e-6);
                self.g.toast(&s!("This is set fast into the rock. It can only be used"));
            }
            return;
        }
        let ok: bool = Player::yields(t, id);
        let mut time: f64 = Player::time(t, id) / Skill::dig(&self.stats) / self.perks.dig(Items::tool_for(id));
        if self.g.creative.get() { time = 0.12; }
        time = rt::names::max(0.05, time);
        let f: Ref<Fighter> = self.a.f.get();
        let kind: i32 = Items::tool_for(id);
        if !f.playing(&s!("dig")) {
            f.play(&s!("dig"), &(if !t.is_null() && t.type_.get() == items::Type::AXE { Style::st().CHOP.clone() } else if !t.is_null()
                && t.type_.get() == items::Type::SHOVEL { Style::st().DIG.clone() } else { Style::st().MINE.clone() }), &Motion::st().UPPER,
                if t.is_null() { 1.5 } else { 1.15 });
        }
        self.progress.add(dt / time);
        let at: f64 = f.play_time();
        let lands: bool = at >= 0.26 && self.dig_t.get() < 0.26;
        self.dig_t.set(at);
        // the moment the head meets the block
        if lands {
            self.g.harvest.strike(id, t, r.px.get(), r.py.get(), r.pz.get());
            if kind == 1 && !t.is_null() { self.shake(0.035); }
            let c: i32 = Harvest::color(id);
            for i in 0..5 {
                self.g.fx.add(if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32
                    || Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 { Fx::LEAF } else { Fx::CHUNK }, r.px.get(), r.py.get(), r.pz.get(),
                    r.n.peek()[0] * 2. + self.g.rnd.next_gaussian(), r.n.peek()[1] * 2. + 1. + self.g.rnd.next_gaussian() * 0.7, r.n.peek()[2] * 2.
                        + self.g.rnd.next_gaussian(), 0.06, 0.5, c, 0., 11., 0.5);
            }
            if kind == 1 && !t.is_null() {
                self.g.fx.burst(Fx::SPARK, 3, r.px.get(), r.py.get(), r.pz.get(), 0.02, 3., 0.04, 0.25, 0xffffe0a0_u32 as i32, 3., 8.);
            }
            if !ok && self.progress.get() > 0.15 && self.g.hints.get() > 0 {
                self.g.toast(&(if t.is_null() || t.type_.get() != items::Type::PICK
                    && t.type_.get() != items::Type::HAMMER { s!("Needs a pickaxe") } else { s!("Needs a better pickaxe") }));
            }
        }
        if self.progress.get() >= 1. {
            self.progress.set(0.);
            self.g.harvest.break_at(r.x.get(), r.y.get(), r.z.get(), t, ok);
            self.g.dug(id, ok, r.v.get() & Blocks::PLACED == 0);
            if !t.is_null() && Items::hardness(id) > 0.1 {
                self.wear(t, Materials::wear(t, materials::Body::NULL, Items::tool_for(id) == 1, false, self.a.m.wet() > 0.3));
            }
            if !t.is_null() && t.type_.get() == items::Type::HAMMER && !self.crouch.get() && Items::tool_for(id) != 2 {
                let sm: i32 = r.v.get() & Blocks::PLACED;
                self.g.world.get().begin();
                for p in -1..=1 {
                    for q in -1..=1 {
                        if p == 0 && q == 0 { continue; }
                        let X: i32 = r.x.get() + (if r.nx.get() != 0 { 0 } else { p });
                        let Y: i32 = r.y.get() + (if r.ny.get() != 0 { 0 } else if r.nx.get() != 0 { p } else { q });
                        let Z: i32 = r.z.get() + (if r.nz.get() != 0 { 0 } else { q });
                        let v: i32 = self.g.world.peek().get(X, Y, Z);
                        let i: i32 = Blocks::what(v);
                        let k: i32 = Blocks::kind(v);
                        if (k == Blocks::K_SMOOTH as i32 || k == Blocks::K_CUBE as i32) && i != Blocks::BEDROCK && v & Blocks::PLACED == sm
                            && Items::hardness(i) <= Items::hardness(id) * 1.6 && i != Blocks::CHEST && i != Blocks::FURNACE { self.g.harvest.break_at(X, Y, Z,
                            t, Player::yields(t, i)); }
                    }
                }
                self.g.world.get().end();
                self.wear(t, 3);
            }
        }
    }
    /// Swinging blades mow grass and flowers.
    pub fn trim_grass(&self, px: f64, pz: f64) {
        let x: i32 = px.floor() as i32;
        let z: i32 = pz.floor() as i32;
        {
            let mut y: i32 = self.a.m.y().floor() as i32 + 1;
            while y as f64 >= self.a.m.y() - 2.4 {
                let v: i32 = self.g.world.peek().get(x, y, z);
                if v == Blocks::GRASS {
                    self.g.world.get().set(x, y, z, Blocks::MOWN, 0);
                    self.g.fx.burst(Fx::CHUNK, 8, x as f64 + 0.5, (y + 1) as f64, z as f64 + 0.5, 0.32, 1.4, 0.045, 0.45, 0xff82ad4e_u32 as i32, 0., 6.);
                    return;
                }
                if v == Blocks::TALLGRASS { self.g.world.get().set(x, y, z, Blocks::AIR, 0); } else if Blocks::st().SOLID[v & 255] { return; }
                y -= 1;
            }
        }
    }
    pub fn reap(&self) {
        if !self.a.f.peek().live() || self.a.tool.peek().is_null() { return; }
        let held: Ref<items::Tool> = if self.a.f.peek().attack.peek().limb.get() == attack::Limb::OFFHAND
            && !self.a.second.peek().is_null() { self.a.second.get() } else { self.a.tool.get() };
        let sharp: bool = match held.type_.get() {
            items::Type::SWORD | items::Type::RAPIER | items::Type::DAGGERS | items::Type::GREATSWORD | items::Type::AXE | items::Type::GREATAXE | items::Type::SCYTHE | items::Type::HALBERD | items::Type::SPEAR => { true }
            _ => { false }
        };
        if self.effect_hit.get() != self.a.f.peek().hit_id() {
            self.effect_hit.set(self.a.f.peek().hit_id());
            let x: f64 = self.a.m.x() + self.a.yaw().sin() * 1.25;
            let z: f64 = self.a.m.z() + self.a.yaw().cos() * 1.25;
            let slam: bool = held.type_.get() == items::Type::HAMMER && self.a.f.peek().attack.peek().heavy.get();
            let color: i32 = match held.type_.get() {
                items::Type::STAFF => { 0xff77edce_u32 as i32 }
                items::Type::SCYTHE => { 0xffc8afff_u32 as i32 }
                items::Type::GREATSWORD | items::Type::HALBERD => { 0xff9fdfff_u32 as i32 }
                items::Type::AXE | items::Type::GREATAXE => { 0xffffa461_u32 as i32 }
                items::Type::DAGGERS | items::Type::RAPIER => { 0xfff2faff_u32 as i32 }
                _ => { 0xffffd28a_u32 as i32 }
            };
            if slam {
                self.g.later(0.15, &{
                    let this = me(self);
                    fun!(move || {
                        let y: f64 = this.g.world.peek().floor(x, this.a.m.y() + 1., z);
                        if y < 0. || (y - this.a.m.y()).abs() > 1.5 { return; }
                        this.g.fx.burst(Fx::CHUNK, 24, x, y + 0.08, z, 0.42, 3., 0.085, 0.55, 0xffac896b_u32 as i32, 0., 10.);
                        this.g.sound.at(&s!("smash"), x, y, z, 0.85, 0.7);
                        this.shake(0.21);
                    })
                });
            } else {
                self.g.fx.burst(Fx::SPARK, if self.a.f.peek().attack.peek().heavy.get() { 11 } else { 4 }, self.a.b1[0], self.a.b1[1], self.a.b1[2], 0.07, 1.3,
                    0.05, 0.22, color, 2., 1.);
            }
        }
        if !sharp { return; }
        self.g.world.get().begin();
        {
            let end = attempt(|| -> Flow<()> {
                self.cut_sweep();
                #[allow(unreachable_code)] Flow::On
            });
            self.g.world.get().end();
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
    pub fn cut_sweep(&self) {
        self.trim_grass(self.a.m.x(), self.a.m.z());
        for k in arr![0.35, 0.7, 1.].iter() {
            let x: i32 = (self.a.a1[0] + (self.a.b1[0] - self.a.a1[0]) * k).floor() as i32;
            let y: i32 = (self.a.a1[1] + (self.a.b1[1] - self.a.a1[1]) * k).floor() as i32;
            let z: i32 = (self.a.a1[2] + (self.a.b1[2] - self.a.a1[2]) * k).floor() as i32;
            self.trim_grass(x as f64, z as f64);
            for d in 0..2 {
                let id: i32 = self.g.world.peek().id(x, y - d, z);
                if id == Blocks::TALLGRASS || id == Blocks::FERN || id == Blocks::DEADBUSH || id == Blocks::REED || id == Blocks::BERRY || id >= Blocks::FL_RED
                    && id <= Blocks::MUSHROOM {
                    self.g.harvest.break_at(x, y - d, z, &Ref::NULL, true);
                    break;
                }
            }
        }
    }
    pub fn usable(id: i32) -> Str {
        if Openings::storage(id) { return s!("look inside"); }
        if Home::is(id) { return Home::word(id); }
        match id {
            Blocks::DOOR => { s!("open or close") }
            Blocks::BENCH => { s!("craft and forge") }
            Blocks::FURNACE => { s!("smelt and cook") }
            Blocks::CHEST => { s!("look inside") }
            Blocks::BED => { s!("sleep") }
            Props::CHAIR | Props::THRONE => { s!("sit down") }
            Blocks::SHELF => { s!("take out a book") }
            Props::LECTERN => { s!("read what lies here") }
            Props::CAULDRON => { s!("brew potions") }
            Props::ALTAR => { s!("enchant weapons, tools and armor") }
            Props::ANVIL => { s!("upgrade weapons, tools and armor") }
            _ => { Str::NULL }
        }
    }
    pub fn use_(&self, r: &Ref<space::Ray>) {
        if r.v.get() & 255 == Blocks::CHEST && Fiend::trap(&self.g, r.x.get(), r.y.get(), r.z.get()) { return; }
        if self.g.watch.knock(r.x.get(), r.y.get(), r.z.get()) || self.g.delve.used(r.x.get(), r.y.get(), r.z.get()) || self.g.heights.used(r.x.get(),
            r.y.get(), r.z.get()) || self.g.places.used(r.x.get(), r.y.get(), r.z.get()) { return; }
        let w: Ref<World> = self.g.world.get();
        let id: i32 = r.v.get() & 255;
        if Openings::window(r.v.get()) {
            Openings::window_2(&self.g, r);
            return;
        }
        if Openings::storage(r.v.get()) {
            self.g.menu.chest(r.x.get(), r.y.get(), r.z.get());
            return;
        }
        if Home::is(id) && self.g.rooms.use_(id, r.x.get(), r.y.get(), r.z.get()) { return; }
        match Home::as_(id) {
            Blocks::DOOR => {
                if !self.g.harvest.door(r.x.get(), r.y.get(), r.z.get()) { self.g.toast(&s!("Door blocked")); }
            }
            Blocks::BENCH => { self.g.menu.open(Menu::CRAFT, true); }
            Blocks::FURNACE => { self.g.menu.furnace(r.x.get(), r.y.get(), r.z.get()); }
            Blocks::CHEST => { self.g.menu.chest(r.x.get(), r.y.get(), r.z.get()); }
            Blocks::BED => { self.g.sleep(r.x.get(), r.y.get(), r.z.get()); }
            Props::CHAIR | Props::THRONE => {
                if (r.y.get() as f64 - self.a.m.y()).abs() < 1.2 {
                    if !self.a.sit(r.x.get(), r.y.get(), r.z.get(), r.v.get() >> 8 & 3, Props::seat(id)) { self.g.toast(&s!("Somebody sits here")); } else {
                        self.yaw.set(Actor::wrap(PI - self.a.seat.peek()[3]));
                        self.pitch.set(rt::names::max(-0.35, min(0.2, self.pitch.get())));
                        self.a.f.peek().flow.change();
                        self.g.sound.at(&s!("step_wood"), r.x.get() as f64 + 0.5, r.y.get() as f64 + 0.5, r.z.get() as f64 + 0.5, 0.4, 0.8);
                    }
                }
            }
            Blocks::SHELF | Props::LECTERN => {
                if r.v.get() & Blocks::PLACED != 0 { self.g.menu.journal.show(2); } else {
                    self.lore.read(Book::on(self.g.seed.get(), r.x.get(), r.y.get(), r.z.get()));
                    self.g.goal(&s!("book"));
                }
            }
            Props::CAULDRON => { self.g.menu.journal.cauldron(r.x.get(), r.y.get(), r.z.get()); }
            Props::ALTAR => { self.g.menu.journal.altar(r.x.get(), r.y.get(), r.z.get()); }
            Props::ANVIL => {
                self.g.menu.open(Menu::CRAFT, true);
                self.g.menu.anvil();
            }
            _ => {}
        }
    }
    /// How prices look for the hero: 1 is plain, less is cheaper. Friends give a little off.
    pub fn haggle(&self, m: &Ref<Mob>) -> f64 {
        Skill::price(&self.stats) - 0.006 * rt::names::max(-20., min(25., m.trust())) - self.perks.of(perk::Bonus::PRICE)
    }
    /// Where a block from the hand would go and as which voxel, or null: x, y, z, voxel.
    pub fn spot(&self, id: i32) -> Arr<i32> {
        let r: Ref<space::Ray> = self.look.get();
        if r.is_null() { return Arr::NULL; }
        let w: Ref<World> = self.g.world.get();
        let mut x: i32 = r.x.get() + r.nx.get();
        let mut y: i32 = r.y.get() + r.ny.get();
        let mut z: i32 = r.z.get() + r.nz.get();
        let k: i32 = Blocks::st().KIND[r.v.get() & 255] as i32;
        if k == Blocks::K_PLANT as i32 && r.v.get() & 255 != id {
            x = r.x.get();
            y = r.y.get();
            z = r.z.get();
        } else if r.smooth.get() {
            let px: i32 = (r.px.get() + r.n.peek()[0] * 0.5).floor() as i32;
            let py: i32 = (r.py.get() + r.n.peek()[1] * 0.5).floor() as i32;
            let pz: i32 = (r.pz.get() + r.n.peek()[2] * 0.5).floor() as i32;
            if !Blocks::smooth(w.get(px, py, pz)) {
                x = px;
                y = py;
                z = pz;
            }
        }
        let dir: i32 = if self.yaw.get().sin().abs() > self.yaw.get().cos().abs() { if self.yaw.get().sin() > 0. { 0 } else { 1 } } else if self.yaw.get().cos() > 0. { 3 } else { 2 };
        let mut v: i32 = if Build::building(id) { Build::clicked(id, self.shape.get(), self.yaw.get(), &r, x, y, z) } else { Build::voxel(id, 0, dir, false) };
        if id == Blocks::LADDER {
            let s: i32 = if r.nx.get() > 0 { 0 } else if r.nx.get() < 0 { 1 } else if r.nz.get() > 0 { 2 } else if r.nz.get() < 0 { 3 } else if dir == 0 { 1 } else if dir == 1 { 0 } else if dir == 2 { 3 } else { 2 };
            v = Blocks::LADDER | s << 8;
        }
        arr![x, y, z, v]
    }
    /// Shows how a shaped block would stand before it is placed.
    pub fn ghost(&self) {
        let h: Ref<items::Stack> = self.held();
        if h.is_null() || !h.tool.peek().is_null() || !h.wear.peek().is_null() || !Blocks::block(h.id.get()) || self.shape.get() == 0
            || !Build::building(h.id.get()) || self.g.build.on.get() || self.g.decor.on.get() || self.a.dead() || !self.boat.peek().is_null()
            || !self.facing.peek().is_null() || !self.remains.peek().is_null() || !self.g.decor.facing.peek().is_null() { return; }
        let c: Arr<i32> = self.spot(h.id.get());
        if !c.is_null() { self.g.build.ghost(c[0], c[1], c[2], c[3], !self.g.harvest.blocked(c[0], c[1], c[2], c[3])); }
    }
    pub fn place_held(&self, id: i32) -> bool {
        let c: Arr<i32> = self.spot(id);
        if c.is_null() { return false; }
        let w: Ref<World> = self.g.world.get();
        let x: i32 = c[0];
        let y: i32 = c[1];
        let z: i32 = c[2];
        let v: i32 = c[3];
        let dir: i32 = if self.yaw.get().sin().abs() > self.yaw.get().cos().abs() { if self.yaw.get().sin() > 0. { 0 } else { 1 } } else if self.yaw.get().cos() > 0. { 3 } else { 2 };
        let plant: bool = Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32;
        if plant && id != Blocks::LILY && !self.solid_below(x, y, z) { return false; }
        if id == Blocks::DOOR {
            let s: i32 = dir;
            if !self.g.harvest.place(x, y, z, Blocks::DOOR | s << 8, true) { return false; }
            if !self.g.harvest.place(x, y + 1, z, Blocks::DOOR | (s | 8) << 8, true) {
                w.set(x, y, z, Blocks::AIR, 0);
                return false;
            }
        } else if !self.g.harvest.place(x, y, z, v, true) { return false; }
        self.g.sound.at(&Harvest::laid(id), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 0.9, 0.9 + self.g.rnd.next_double() * 0.2);
        self.g.fx.burst(Fx::PUFF, 4, x as f64 + 0.5, y as f64 + 0.1, z as f64 + 0.5, 0.5, 0.7, 0.25, 0.35, 0x70e0d4c0, 0., 0.);
        true
    }
    pub fn solid_below(&self, x: i32, y: i32, z: i32) -> bool {
        let b: i32 = self.g.world.peek().get(x, y - 1, z);
        Blocks::smooth(b) || Blocks::full_opaque(b)
    }
    /// Where the crosshair points in the world, up to a distance.
    pub fn aim_point(&self, max: f64) -> Arr<f64> {
        let c: Ref<Camera> = self.g.cam.clone();
        if !self.lock.peek().is_null() && self.lock.peek().dist(&self.a) < max {
            let hx: f64 = self.a.m.x();
            let hy: f64 = self.a.m.y() + 1.5;
            let hz: f64 = self.a.m.z();
            let ty: f64 = self.lock.peek().m.y() + self.lock.peek().m.h() * 0.6;
            let dx: f64 = self.lock.peek().m.x() - hx;
            let dy: f64 = ty - hy;
            let dz: f64 = self.lock.peek().m.z() - hz;
            let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
            let r: Ref<space::Ray> = if l < 0.1 { Ref::NULL } else { self.g.space.peek().ray(hx, hy, hz, dx / l, dy / l, dz / l, l, false) };
            if r.is_null() || r.t.get() > l - self.lock.peek().m.w() - 0.3 { return arr![self.lock.peek().m.x(), ty, self.lock.peek().m.z()]; }
        }
        let fx: f64 = c.fx();
        let fy: f64 = c.fy();
        let fz: f64 = c.fz();
        let s: f64 = if self.first.get() { 0. } else { self.dist.get() * 0.9 };
        let r: Ref<space::Ray> = self.g.space.peek().ray(c.x.get() + fx * s, c.y.get() + fy * s, c.z.get() + fz * s, fx, fy, fz, max, false);
        let d: f64 = s + (if r.is_null() { max } else { r.t.get() });
        let o: Arr<f64> = arr![c.x.get() + fx * s, c.y.get() + fy * s, c.z.get() + fz * s];
        let mut e: Arr<f64> = arr![c.x.get() + fx * d, c.y.get() + fy * d, c.z.get() + fz * d];
        for m in self.g.mobs.look() {
            if !m.dead() {
                let q: f64 = hypot(m.m.x() - c.x.get(), m.m.z() - c.z.get());
                if q > d + 2. { continue; }
                let h: Ref<hits::Hit> = Hits::test(m.pose.peek(), m.model.peek().scale.get() * m.scale(), m.mask(), &o, &e, 0.02);
                if !h.is_null() { e = arr![h.x.get(), h.y.get(), h.z.get()]; }
            }
        }
        e
    }
    // ------------------------------------------------------------ health, footsteps, camera
    pub fn replenish(&self) {
        self.a.set_hp(self.a.max());
        self.a.f.peek().stamina.set(self.a.f.peek().max_stamina.get());
        self.a.f.peek().tired.set(0.);
        self.mana.set(self.max_mana());
        self.mana_rest.set(0.);
    }
    pub fn body(&self, dt: f64) {
        if self.g.creative.get() { self.replenish(); }
        if self.a.hurt_by() > 7. {
            self.regen.add(dt);
            if self.regen.get() > (if self.wears(wear::Boon::VITAL) { 1.6 } else { 3.2 }) / (1. + self.perks.of(perk::Bonus::REGEN))
                && self.a.hp() < self.a.max() {
                self.regen.set(0.);
                self.a.set_hp(min(self.a.max(), self.a.hp() + 1.));
            }
        } else { self.regen.set(0.); }
        self.a.f.peek().stamina.set(rt::names::max(0., min(self.a.f.peek().max_stamina.get(), self.a.f.peek().stamina.get())));
        if self.a.f.peek().stamina.get() < 0.5 && !self.empty.get() {
            self.empty.set(true);
            self.a.f.peek().tired.set(rt::names::max(self.a.f.peek().tired.get(), 1.1));
        } else if self.a.f.peek().stamina.get() > 12. { self.empty.set(false); }
    }
    /// A blade that is taken into the hand or put away can be heard.
    pub fn drawing(&self) {
        let h: Ref<items::Stack> = self.held();
        let t: Ref<items::Tool> = if h.is_null() { Ref::NULL } else { h.tool.get() };
        if t == self.drawn.get() { return; }
        let was: bool = Player::blade(self.drawn.peek());
        let is: bool = Player::blade(&t);
        self.drawn.set(t.clone());
        if is { self.g.sound.ui(&s!("draw"), 0.45, 0.96 + self.g.rnd.next_double() * 0.08); } else if was { self.g.sound.ui(&s!("sheathe"), 0.45, 1.); }
    }
    pub fn blade(t: &Ref<items::Tool>) -> bool { !t.is_null() && Materials::hit(t.type_.get()) == materials::Hit::CUT }
    /// The block somebody stands on.
    pub fn under(&self) -> i32 { self.a.under() }
    pub fn steps(&self, dt: f64) {
        self.drawing();
        let t: Ref<motion::Travel> = self.a.f.peek().travel.clone();
        let v: f64 = hypot(self.a.m.vx(), self.a.m.vz());
        let own: f64 = Avatar::gait(&self.a);
        let p: f64 = if own < 0. { t.phase.get() } else { own };
        let land: bool = p < self.last_phase.get() && self.last_phase.get() - p > 0.5 || p >= 0.5 && self.last_phase.get() < 0.5;
        self.last_phase.set(p);
        if !land || v < 0.8 && !self.climbing.get() || t.glide.get() || !self.a.m.ground() && !t.swim.get() && !self.climbing.get() { return; }
        let id: i32 = self.under();
        if t.swim.get() {
            if self.g.rnd.next_int_below(2) == 0 { self.g.sound.at(&s!("splash"), self.a.m.x(), self.a.m.y() + 1., self.a.m.z(), 0.18, 1.4); }
            return;
        }
        let s: Str = if self.climbing.get() { s!("step_stone") } else { Harvest::step_sound(id, self.a.m.wet() > 0.02) };
        let loud: f64 = if self.crouch.get() { 0.12 } else if self.sprinting.get() { 0.55 } else { 0.32 };
        self.g.sound.at(&s, self.a.m.x(), self.a.m.y(), self.a.m.z(), loud, 0.92 + self.g.rnd.next_double() * 0.16);
        let mut plate: i32 = 0;
        let mut hide: i32 = 0;
        for q in self.a.worn.slice() {
            if !q.is_null() {
                if q.line() == wear::Line::PLATE { plate += 1; } else { hide += 1; }
            }
        }
        if plate + hide > 0 {
            self.g.sound.at(&(if plate > 1 { s!("gear_metal") } else { s!("gear_leather") }), self.a.m.x(), self.a.m.y() + 0.8, self.a.m.z(),
                loud * (if plate > 1 { 0.8 } else { 0.6 }), 0.94 + self.g.rnd.next_double() * 0.12);
        }
        if self.a.m.wet() > 0. {
            self.g.fx.burst(Fx::SPARK, 6, self.a.m.x(), self.a.m.y() + 0.2, self.a.m.z(), 0.1, 1.6, 0.07, 0.4, 0xffcfeef8_u32 as i32, 0.7, 9.);
        } else if self.sprinting.get() {
            self.g.fx.burst(Fx::PUFF, 2, self.a.m.x(), self.a.m.y() + 0.05, self.a.m.z(), 0.1, 0.5, 0.22, 0.45,
                Harvest::color(if id == 0 { Blocks::DIRT } else { id }) & 0xffffff | 0x60000000, 0., 0.);
        }
    }
    /// V goes from far to close to first person; the wheel with Alt held, or Page up and Page down, move the camera freely.
    pub fn views(&self, w: &Ref<Window>) {
        let o: Ref<Options> = self.g.opt.clone();
        if Key::CAMERA.hit(w) {
            if self.first.get() {
                self.first.set(false);
                o.view.set(rt::names::max(o.view.get(), 5.5));
                self.g.toast(&s!("Third person, far"));
            } else if o.view.get() > 3. {
                o.view.set(2.3);
                self.g.toast(&s!("Third person, close"));
            } else {
                self.first.set(true);
                self.g.toast(&s!("First person"));
            }
            o.first.set(self.first.get());
        }
        let mut k: f64 = if Key::ZOOM.held(w) { Key::turn(w) } else { 0. };
        k += ((if Key::CLOSER.hit(w) { 1 } else { 0 }) - (if Key::AWAY.hit(w) { 1 } else { 0 })) as f64;
        if k != 0. { self.zoom(k); }
    }
    /// Moves the camera closer (more than 0) or away; closer than close is the view through the own eyes.
    pub fn zoom(&self, steps: f64) {
        let o: Ref<Options> = self.g.opt.clone();
        if self.first.get() {
            if steps < 0. {
                self.first.set(false);
                o.view.set(Player::CLOSEST);
            }
        } else {
            let v: f64 = o.view.get() as f64 * (0.86_f64).powf(steps);
            if steps > 0. && o.view.get() as f64 <= Player::CLOSEST as f64 + 0.01 { self.first.set(true); } else { o.view.set(rt::names::max(Player::CLOSEST as f64, min(Player::FARTHEST as f64, v)) as f32); }
        }
        o.first.set(self.first.get());
    }
    /// The camera is inside the head: the arms are drawn instead of the body.
    pub fn inside(&self) -> bool { self.first.get() && self.dist.get() < 0.35 && !self.a.dead() }
    /// How solid the body looks: it fades when the camera comes too close.
    pub fn solid(&self) -> f64 {
        if self.first.get() { rt::names::max(0., min(1., (self.near.get() - 0.5) / 0.6)) } else { rt::names::max(0., min(1., (self.near.get() - 0.42) / 0.5)) }
    }
    pub fn draw(&self) {
        if self.morph.active() {
            self.morph.draw();
            return;
        }
        let B: Ref<Bodies> = self.g.R.bodies.clone();
        if self.inside() {
            B.pass.set(Bodies::ONLY_SHADOW);
            self.a.draw_3(self.a.mask(), 1., false);
            B.pass.set(Bodies::NO_SHADOW);
            // only arms and what they hold: a body below the eyes gets in the way
            self.hands.draw();
            B.pass.set(0);
            return;
        }
        let s: f64 = self.solid();
        if s >= 0.99 { self.a.draw(false); } else {
            B.pass.set(Bodies::ONLY_SHADOW);
            self.a.draw_3(self.a.mask(), 1., false);
            B.pass.set(Bodies::NO_SHADOW);
            if s > 0.02 { self.a.draw_3(self.a.mask(), s, false); }
            B.pass.set(0);
        }
    }
    pub fn camera(&self, dt: f64, aim: bool, building: bool) {
        let c: Ref<Camera> = self.g.cam.clone();
        let m: Ref<Mover> = self.a.m.clone();
        let eye: f64 = if self.a.sitting() { 1.18 } else if self.climbing.get() { 1.35 } else if self.a.f.peek().travel.swim.get() { 1.25 } else if self.crouch.get() { 1.2 } else { 1.55 };
        let y: f64 = m.y() + self.a.rise() + eye;
        if self.pivot_y.get().is_nan() || (y - self.pivot_y.get()).abs() > 3. { self.pivot_y.set(y); }
        self.pivot_y.set(self.pivot_y.get() + (y - self.pivot_y.get()) * (1. - (-dt * (if m.ground() { 14 } else { 30 }) as f64).exp()));
        self.kick.mul((-dt * 7.).exp() as f32);
        let v: f64 = if self.morph.active() { rt::names::max(if self.morph.dragon() { 8.2 } else { 5. },
            self.g.opt.view.get() as f64) } else { self.g.opt.view.get() as f64 };
        let want: f64 = if self.first.get() { 0. } else if aim { min(1.7, v) } else if building { rt::names::max(5.4,
            v) } else if self.gliding.get() { v * 1.54 } else if !self.boat.peek().is_null() { rt::names::max(4.5, v * 1.64)
            + self.boat.peek().sail.get() * 1.6 } else if !self.lock.peek().is_null() { v * 1.18 } else if self.g.fly.get() { v * 1.4 } else { v };
        let sh: f64 = if self.first.get() { 0. } else if self.morph.dragon() { 1.95 } else if aim { 0.52 } else if building { 0.7 } else {
            (if !self.lock.peek().is_null() { 0.86 } else { 0.42 }) * rt::names::max(0., min(1., (self.pitch.get()
                + 1.35) / 0.35)) * (if v < 3. { 1.05 } else { rt::names::max(0.45, 1.12 - v * 0.05) })
        };
        self.dist.add((want - self.dist.get()) * (1. - (-dt * (if self.first.get() { 11 } else if aim { 14 } else { 6 }) as f64).exp()));
        self.within.add(((if self.first.get() { 1 } else { 0 }) as f64 - self.within.get()) * (1. - (-dt * 11.).exp()));
        self.shoulder.add((sh - self.shoulder.get()) * (1. - (-dt * 8.).exp()));
        let p: f64 = self.pitch.get() + self.kick.get() as f64 * 0.55;
        c.yaw.set(self.yaw.get());
        c.pitch.set(rt::names::max(-1.52, min(1.52, p)));
        let fx: f64 = c.fx();
        let fy: f64 = c.fy();
        let fz: f64 = c.fz();
        let rx: f64 = self.yaw.get().cos();
        let rz: f64 = self.yaw.get().sin();
        let mut px: f64 = m.x();
        let mut pz: f64 = m.z();
        let mut py: f64 = self.pivot_y.get() + (if self.morph.dragon() { 0.6 } else { 0. }) + (if aim { 0.06 } else { 0.12 + rt::names::max(0.,
            v - 3.9) * 0.05 }) * (1. - self.within.get()) + 0.02 * self.within.get();
        px += self.a.yaw().sin() * 0.10 * self.within.get();
        pz += self.a.yaw().cos() * 0.10 * self.within.get();
        let in_: bool = self.inside();
        let h: Ref<FirstPerson> = self.hands.f.clone();
        if in_ && self.g.opt.shake.get() {
            let bx: f64 = h.head_x.get();
            let by: f64 = h.head_y.get();
            px += rx * bx;
            pz += rz * bx;
            py += by;
            c.pitch.set(rt::names::max(-1.52, min(1.52, c.pitch.get() + h.head_pitch.get())));
        }
        let s: f64 = self.clear(px, py, pz, rx * self.shoulder.get(), 0., rz * self.shoulder.get());
        px += rx * self.shoulder.get() * s;
        pz += rz * self.shoulder.get() * s;
        let back: f64 = self.dist.get() * self.clear(px, py, pz, -fx * self.dist.get(), -fy * self.dist.get(), -fz * self.dist.get());
        self.near.set(back);
        px -= fx * back;
        py -= fy * back;
        pz -= fz * back;
        self.shake_amt.set(rt::names::max(0., self.shake_amt.get() - dt * 1.9));
        let q: f64 = self.shake_amt.get() * self.shake_amt.get() * 0.16;
        let t: f64 = self.g.clock.get() * 38.;
        c.x.set(px + t.sin() * q);
        c.y.set(py + (t * 1.27 + 1.).sin() * q);
        c.z.set(pz + (t * 0.9).cos() * q);
        c.roll.set((t * 0.8).sin() * q * 0.25 + (if in_ && self.g.opt.shake.get() { h.head_roll.get() } else { 0. }));
        let zoom: f64 = if aim { self.a.f.peek().weapon.peek().gun.peek().aim_zoom.get() } else { 1. };
        // Only build speed effects from actual ground motion, including acceleration and braking.
        let pace: f64 = if self.sprinting.get() && m.ground() && !self.g.fly.get() && !self.climbing.get() && !self.a.f.peek().travel.swim.get() {
            clamp((hypot(m.vx(), m.vz()) - self.a.kind.get().walk.get() * 0.9) / rt::names::max(1.,
                self.a.kind.get().run.get() - self.a.kind.get().walk.get()), 0., 1.)
        } else { 0. };
        self.rush.add((pace - self.rush.get()) * (1. - (-dt * 9.).exp()));
        self.fov_kick.add(((if self.gliding.get() { 1.08 } else { 1. + self.rush.get() * 0.125 }) * zoom - self.fov_kick.get()) * (1. - (-dt * 9.).exp()));
        if self.fov_kick.get() < 0.3 { self.fov_kick.set(1.); }
        c.fov.set(((self.g.R.q.fov.get() as f64) * 0.017453292519943295) * self.fov_kick.get());
        // bowing down to somebody who has fallen, to see what is taken from them
        let low: Ref<Mob> = if self.g.menu.screen.get() == Menu::LOOT { self.g.menu.fallen.body.get() } else { Ref::NULL };
        self.bow.add(((if !low.is_null() { 1 } else { 0 }) as f64 - self.bow.get()) * (1. - (-dt * 6.).exp()));
        if !low.is_null() && !low.limps.is_empty() { self.bow_to.set(low.limps.at(0).r.peek().centre()); }
        if self.bow.get() < 0.004 { self.bow.set(if low.is_null() { 0. } else { self.bow.get() }); } else if !self.bow_to.peek().is_null() {
            let k: f64 = self.bow.get() * self.bow.get() * (3. - 2. * self.bow.get());
            let mut dx: f64 = m.x() - self.bow_to.peek()[0];
            let mut dz: f64 = m.z() - self.bow_to.peek()[2];
            let mut l: f64 = hypot(dx, dz);
            if l < 0.3 {
                dx = -self.yaw.get().sin();
                dz = self.yaw.get().cos();
                l = 1.;
            }
            dx /= l;
            dz /= l;
            let hx: f64 = m.x();
            let hy: f64 = m.y() + 1.45;
            let hz: f64 = m.z();
            let mut tx: f64 = self.bow_to.peek()[0] + dx * 1.55;
            let mut ty: f64 = rt::names::max(self.bow_to.peek()[1] + 1.55, m.y() + 1.2);
            let mut tz: f64 = self.bow_to.peek()[2] + dz * 1.55;
            let q2: f64 = self.clear(hx, hy, hz, tx - hx, ty - hy, tz - hz);
            tx = hx + (tx - hx) * q2;
            ty = hy + (ty - hy) * q2;
            tz = hz + (tz - hz) * q2;
            let ax: f64 = self.bow_to.peek()[0] - tx;
            let ay: f64 = self.bow_to.peek()[1] + 0.1 - ty;
            let az: f64 = self.bow_to.peek()[2] - tz;
            let to_yaw: f64 = ax.atan2(-az) + 0.30;
            let to_pitch: f64 = ay.atan2(rt::names::max(0.05, hypot(ax, az)));
            c.x.add((tx - c.x.get()) * k);
            c.y.add((ty - c.y.get()) * k);
            c.z.add((tz - c.z.get()) * k);
            c.yaw.set(c.yaw.get() + Actor::wrap(to_yaw - c.yaw.get()) * k);
            c.pitch.add((to_pitch - c.pitch.get()) * k);
            self.near.set(min(self.near.get(), self.near.get() + (0.3 - self.near.get()) * min(1., k * 1.6)));
        }
        if in_ {
            self.hands.update(dt);
            self.a.eyes.set(self.hands.clone());
            self.g.R.arms.set(self.hands.far());
        } else {
            self.a.eyes.set(Ref::NULL);
            self.g.R.arms.set(0.);
        }
    }
    /// Nothing of the hero can be seen.
    pub fn hidden(&self) -> bool { self.g.marks.unseen() }
    /// Share of the way from a point along an offset that stays out of walls.
    pub fn clear(&self, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64) -> f64 {
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if l < 0.02 { return 1.; }
        let n: i32 = (l / 0.1).ceil() as i32;
        for i in 1..=n {
            let k: f64 = i as f64 / n as f64;
            let px: f64 = x + dx * k;
            let py: f64 = y + dy * k;
            let pz: f64 = z + dz * k;
            if self.bad(px, py, pz) { return rt::names::max(0., (i as f64 - 1.6) / n as f64); }
        }
        1.
    }
    pub fn bad(&self, x: f64, y: f64, z: f64) -> bool {
        let r: f64 = 0.17;
        let w: Ref<World> = self.g.world.get();
        w.solid_at(x, y, z) || w.solid_at(x + r, y, z) || w.solid_at(x - r, y, z) || w.solid_at(x, y, z + r) || w.solid_at(x, y, z - r) || w.solid_at(x, y + r,
            z) || w.solid_at(x, y - r, z)
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Mover3 {
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub on: Var<bool>,
}
impl rt::Obj for Mover3 {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 348, name: "hp.Player$Mover3", above: &[] };
}
#[allow(dead_code)]
impl Mover3 {
    pub fn new() -> Ref<Mover3> {
        let it = Ref::<Mover3>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

