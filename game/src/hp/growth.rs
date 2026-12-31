#[allow(unused_imports)]
use crate::prelude::*;

/// Experience and levels. Fights, finds, work and good deeds count; making peace is worth as much as winning a fight.
#[derive(Default)]
#[repr(C)]
pub struct Growth {
    pub g: Fin<Ref<Game>>,
    pub level: Var<i32>,
    pub xp: Var<f64>,
    /// Level-ups whose choices are still open.
    pub open: Var<i32>,
    /// The latest gain, for the display.
    pub gained: Var<f64>,
    pub gained_t: Var<f64>,
    pub burst: Var<f64>,
    pub asked: Var<bool>,
    /// Enchantment Points, spent at the Enchanter.
    pub ep: Var<f64>,
    /// The latest gain of them, for the display.
    pub ep_gained: Var<f64>,
    pub ep_t: Var<f64>,
    pub way: Var<f64>,
    pub wx: Var<f64>,
    pub wz: Var<f64>,
}
impl rt::Obj for Growth {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 252, name: "hp.Growth", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.g, to); }
}
/// What all of `Growth` share.
#[derive(Default)]
pub struct GrowthStatics { pub COLORS: Fin<Arr<i32>>, }
static GROWTH_STATICS: rt::shared::Statics<GrowthStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Growth {
    /// The highest level.
    pub const MAX: i32 = 50;
    // ------------------------------------------------------------ what is worth how much
    pub const GOAL: f64 = 15.;
    pub const LAND: f64 = 20.;
    pub const TOWN: f64 = 25.;
    pub const PLACE: f64 = 25.;
    pub const PAGES: f64 = 20.;
    pub const SPELL: f64 = 25.;
    pub const FIRST: f64 = 4.;
    pub const TREE: f64 = 2.;
    #[inline]
    pub fn st() -> &'static GrowthStatics { GROWTH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GrowthStatics) {
        Fin::init(&st.COLORS, arr![0xffffe08a_u32 as i32, 0xffff9ec4_u32 as i32, 0xff9ae4ff_u32 as i32, 0xffc8ff9a_u32 as i32, 0xffffffff_u32 as i32]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Growth> {
        let it = Ref::<Growth>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.level.set(1);
        self.burst.set(-1.);
        self.asked.set(true);
        self.wx.set(f64::NAN);
        Fin::init(&self.g, g.clone());
    }
    /// Everything the hero does brings Enchantment Points, also small things that teach nothing new.
    pub fn deed(&self, mut v: f64) {
        if v <= 0. || self.g.state.get() != Game::PLAY || self.g.creative.get() { return; }
        v *= 0.22;
        self.ep.add(v);
        self.ep_gained.set(if self.ep_t.get() > 0. { self.ep_gained.get() + v } else { v });
        self.ep_t.set(2.6);
    }
    /// Pays for an enchantment.
    pub fn pay(&self, n: i32) -> bool {
        if self.g.creative.get() { return true; }
        if (self.ep.get() as i32) < n { return false; }
        self.ep.sub(n as f64);
        true
    }
    /// A point for every hundred metres on one's own feet, wings or boat.
    pub fn walked(&self, m: &Ref<Mover>, dt: f64) {
        let d: f64 = if self.wx.get().is_nan() { 0. } else { hypot(m.x() - self.wx.get(), m.z() - self.wz.get()) };
        self.wx.set(m.x());
        self.wz.set(m.z());
        if d < 40. * dt + 0.5 { self.way.add(d); }
        if self.way.get() > 100. {
            self.way.sub(100.);
            self.deed(1.);
        }
    }
    /// Experience needed to leave a level: every one takes longer than the one before, and the late ones much longer.
    pub fn need(level: i32) -> i32 {
        let n: f64 = (min(level, Growth::MAX) - 1) as f64;
        round(80. + 50. * n + 8. * n * n) as i32
    }
    pub fn done(&self) -> bool { self.level.get() >= Growth::MAX }
    pub fn share(&self) -> f64 {
        if self.g.creative.get() || self.done() { 1. } else { min(1., self.xp.get() / Growth::need(self.level.get()) as f64) }
    }
    pub fn foe(m: &Ref<Mob>) -> f64 {
        let v: f64 = if m.foe() { m.kind.get().hp.get() * 0.5 } else { (if m.kind.get() == actor::Kind::FOLK { 0 } else { 2 }) as f64 };
        v * (1. + max(0., m.might())) * (if m.role() == Dungeon::BOSS { 4 } else if m.role() == Dungeon::WARDEN { 2 } else { 1 }) as f64
    }
    /// The end of a dungeon, by sword or by peace.
    pub fn quiet(might: f64) -> f64 { 90. + might * 170. }
    pub fn ore(id: i32) -> f64 {
        match id {
            Blocks::COAL | Blocks::PESO_ORE => { 1. }
            Blocks::COPPER | Blocks::IRON | Blocks::AMBER => { 2. }
            Blocks::PESO_DEEP => { 3. }
            Blocks::GOLD | Blocks::RUBY | Blocks::SAPPHIRE | Blocks::LUMINITE | Blocks::FROSTSTEEL => { 5. }
            Blocks::DIAMOND | Blocks::MOONSILVER | Blocks::SKYSILVER | Blocks::NIGHTGLASS | Blocks::EMBERITE => { 8. }
            Blocks::STARMETAL => { 14. }
            _ => { 0. }
        }
    }
    pub fn work(r: Rarity) -> f64 { arr![5., 9., 16., 28., 50.][r.ordinal()] }
    // ------------------------------------------------------------ growing
    pub fn gain(&self, v: f64) { self.gain_2(v, v); }
    // Large milestones award extra experience without inflating enchanting income.
    pub fn milestone(&self, xp: f64) { self.gain_2(xp, Growth::GOAL); }
    pub fn gain_2(&self, mut v: f64, credit: f64) {
        if v <= 0. || self.g.state.get() != Game::PLAY || self.g.creative.get() { return; }
        self.deed(credit * 0.6);
        if self.done() { return; }
        v *= 1. + self.g.player.peek().perks.of(perk::Bonus::LEARN);
        self.xp.add(v);
        self.gained.set(if self.gained_t.get() > 0. { self.gained.get() + v } else { v });
        self.gained_t.set(2.6);
        while !self.done() && self.xp.get() >= Growth::need(self.level.get()) as f64 {
            self.xp.set(self.xp.get() - Growth::need(self.level.get()) as f64);
            self.level.add(1);
            self.open.add(1);
            self.burst.set(0.);
            self.asked.set(false);
        }
        if self.done() { self.xp.set(0.); }
    }
    /// Something new was discovered.
    pub fn find(&self, v: f64) { self.gain(v * (1. + self.g.player.peek().perks.of(perk::Bonus::FINDS))); }
    /// Stars burst out of the hero; the choice opens as soon as nobody is attacking.
    pub fn update(&self, dt: f64) {
        self.gained_t.sub(dt);
        self.ep_t.sub(dt);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if self.burst.get() >= 0. {
            if self.burst.get() == 0. { self.explode(&a); }
            self.burst.add(dt);
            let k: f64 = self.burst.get() / 1.5;
            for i in 0..3 {
                let q: f64 = self.burst.get() * 7. + i as f64 * 2.094;
                let r: f64 = 0.75 - k * 0.35;
                self.g.fx.add(Fx::STAR, a.m.x() + q.cos() * r, a.m.y() + k * 2.1, a.m.z() + q.sin() * r, 0., 0.5, 0., 0.16, 0.8, Growth::st().COLORS[i], 6.,
                    -0.3, 1.);
            }
            self.g.light(a.m.x(), a.m.y() + 1.1, a.m.z(), 1.5 * (1. - k), 1.2 * (1. - k), 0.7 * (1. - k), 9.);
            if self.burst.get() > 1.5 { self.burst.set(-1.); }
            return;
        }
        if !self.g.creative.get() && self.open.get() > 0 && !self.asked.get() && self.g.opt.level_ups.get() && self.calm() {
            self.asked.set(true);
            self.g.menu.open(Menu::LEVEL, false);
        }
    }
    pub fn calm(&self) -> bool {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        !self.g.fighting() && !self.g.menu.is_open() && !a.dead() && (a.m.ground() || !self.g.player.peek().boat.peek().is_null()) && !self.g.build.on.get()
            && !self.g.player.peek().locked_foe()
    }
    pub fn explode(&self, a: &Ref<Actor>) {
        let x: f64 = a.m.x();
        let y: f64 = a.m.y() + 1.05;
        let z: f64 = a.m.z();
        for c in 0..Growth::st().COLORS.len() {
            self.g.fx.burst(Fx::STAR, 26, x, y, z, 0.25, 3.2 + c as f64 * 0.9, 0.20, 1.3, Growth::st().COLORS[c], 7., 0.9);
            self.g.fx.burst(Fx::SPARK, 14, x, y, z, 0.2, (5 + c) as f64, 0.05, 0.9, Growth::st().COLORS[c], 6., 3.);
        }
        self.g.fx.add(Fx::RING, x, a.m.y() + 0.15, z, 0., 0., 0., 1.1, 0.6, 0xffffe8a0_u32 as i32, 3., 0., 0.);
        self.g.fx.upright(&s!("Level Up"), x, y + 0.3, z, 1.9, 1.2, 0xffffe8a0_u32 as i32, 5.);
        a.act(Gesture::CHEER);
        a.feel(face::Feel::JOY, 3.);
        a.set_hp(a.max());
        a.f.peek().stamina.set(a.f.peek().max_stamina.get());
        self.g.player.peek().mana.set(self.g.player.peek().max_mana());
        self.g.sound.ui(&s!("level"), 0.8, 1.);
        self.g.later(0.8, &{
            let this = me(self);
            fun!(move || { this.g.voices.remark(&s!("level")); })
        });
        self.g.slow(0.45, 0.5);
        let more: i32 = Perks::set_places(self.level.get()) - Perks::set_places(self.level.get() - 1);
        self.g.hud.banner(&cat!("Level ", self.level.get()), &(if more > 0 { cat!("You can carry ", more,
            " more cards") } else if self.done() { s!("Nobody stands above you") } else { s!("You feel stronger") }));
    }
    /// One level-up is decided: one more HP (0), ten stamina (1) or magic power (2). Skills grow through cards.
    pub fn choose(&self, gauge: i32) {
        if self.g.creative.get() {
            if !self.done() { self.level.add(1); }
        } else {
            if self.open.get() <= 0 { return; }
            self.open.sub(1);
        }
        let p: Ref<Player> = self.g.player.get();
        p.grown.add(gauge, 1);
        p.limits();
        p.a.set_hp(p.a.max());
        p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get());
        p.mana.set(p.max_mana());
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.level.get());
        o.write_double(self.xp.get());
        o.write_int(self.open.get());
    }
    pub fn read(&self, i: &Input) {
        self.level.set(i.read_int());
        self.xp.set(i.read_double());
        self.open.set(i.read_int());
    }
}

