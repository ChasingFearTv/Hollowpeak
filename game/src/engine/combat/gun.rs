#[allow(unused_imports)]
use crate::prelude::*;

/// Firearm rules: rate, spread, recoil, magazine and reload. The game asks fire() every frame and gets the number of shots to release.
#[derive(Default)]
#[repr(C)]
pub struct Gun {
    pub mode: Fin<Mode>,
    pub rate: Fin<f64>,
    pub spread: Fin<f64>,
    pub kick: Fin<f64>,
    pub reload: Fin<f64>,
    pub speed: Fin<f64>,
    pub range: Fin<f64>,
    pub magazine: Fin<i32>,
    pub pellets: Fin<i32>,
    pub aim_zoom: Var<f64>,
    pub bloom: Var<f64>,
    pub cool: Var<f64>,
    pub reloading: Var<f64>,
    pub loaded: Var<i32>,
    pub burst: Var<i32>,
    pub held: Var<bool>,
}
impl rt::Obj for Gun {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 76, name: "engine.combat.Gun", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.mode, to); }
}
#[allow(dead_code)]
impl Gun {
    /// rate is shots per second, spread in radians, kick in radians per shot, speed in metres per second (0 hits instantly).
    pub fn new(m: Mode, rate: f64, spread: f64, kick: f64, magazine: i32, reload: f64, pellets: i32, speed: f64, range: f64) -> Ref<Gun> {
        let it = Ref::<Gun>::alloc(); it.construct(m, rate, spread, kick, magazine, reload, pellets, speed, range); it
    }
    pub fn construct(&self, m: Mode, rate: f64, spread: f64, kick: f64, magazine: i32, reload: f64, pellets: i32, speed: f64, range: f64) {
        self.aim_zoom.set(0.7);
        self.reloading.set(-1.);
        Fin::init(&self.mode, m);
        Fin::init(&self.rate, rate);
        Fin::init(&self.spread, spread);
        Fin::init(&self.kick, kick);
        Fin::init(&self.magazine, magazine);
        Fin::init(&self.reload, reload);
        Fin::init(&self.pellets, pellets);
        Fin::init(&self.speed, speed);
        Fin::init(&self.range, range);
        self.loaded.set(magazine);
    }
    pub fn copy(&self) -> Ref<Gun> {
        let g: Ref<Gun> = Gun::new(self.mode.get(), self.rate.get(), self.spread.get(), self.kick.get(), self.magazine.get(), self.reload.get(),
            self.pellets.get(), self.speed.get(), self.range.get());
        g.aim_zoom.set(self.aim_zoom.get());
        g
    }
    /// Returns 1 when a shot leaves the barrel this frame.
    pub fn fire(&self, trigger: bool, dt: f64) -> i32 {
        self.cool.set(max(0., self.cool.get() - dt));
        self.bloom.set(max(0., self.bloom.get() - dt * 2.2));
        let pull: bool = trigger && !self.held.get();
        self.held.set(trigger);
        if self.reloading.get() >= 0. { return 0; }
        if self.mode.get() == Mode::BURST && pull && self.burst.get() == 0 && self.loaded.get() > 0 { self.burst.set(3); }
        let want: bool = if self.mode.get() == Mode::AUTO { trigger } else if self.mode.get() == Mode::BURST { self.burst.get() > 0 } else { pull };
        if !want || self.cool.get() > 0. || self.loaded.get() <= 0 {
            if self.loaded.get() <= 0 { self.burst.set(0); }
            return 0;
        }
        self.loaded.sub(1);
        if self.burst.get() > 0 { self.burst.sub(1); }
        self.cool.set(1. / self.rate.get());
        self.bloom.set(min(1., self.bloom.get() + 0.28));
        1
    }
    pub fn start_reload(&self, spare: i32) -> bool {
        if self.reloading.get() >= 0. || self.loaded.get() >= self.magazine.get() || spare <= 0 { return false; }
        self.reloading.set(0.);
        self.burst.set(0);
        true
    }
    /// Returns how many rounds to take from the bag when the reload finishes, otherwise 0.
    pub fn reload_step(&self, dt: f64, spare: i32) -> i32 {
        if self.reloading.get() < 0. { return 0; }
        self.reloading.add(dt);
        if self.reloading.get() < self.reload.get() { return 0; }
        let n: i32 = min(spare, self.magazine.get() - self.loaded.get());
        self.loaded.add(n);
        self.reloading.set(-1.);
        n
    }
    pub fn cone(&self, aiming: bool, moving: f64) -> f64 {
        self.spread.get() * (if aiming { 0.35 } else { 1. }) * (1. + self.bloom.get() * 1.6 + moving * 0.6)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Mode(pub i16);
#[derive(Default)]
pub struct ModeData {}
rt::kinds!(Mode, ModeData, ModeStatics, "engine.combat.Gun.Mode", ["SINGLE", "AUTO", "BURST", "PUMP"]);
/// What all of `Mode` share.
#[derive(Default)]
pub struct ModeStatics { pub all: rt::shared::Kinds<Mode, ModeData>, }
static MODE_STATICS: rt::shared::Statics<ModeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Mode {
    pub const SINGLE: Mode = Mode(0);
    pub const AUTO: Mode = Mode(1);
    pub const BURST: Mode = Mode(2);
    pub const PUMP: Mode = Mode(3);
    #[inline]
    pub fn st() -> &'static ModeStatics { MODE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ModeStatics) { st.all.make(4, Mode); }
    pub fn construct(self) {}
}

