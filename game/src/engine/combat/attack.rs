#[allow(unused_imports)]
use crate::prelude::*;

/// One move of a fighting style: how it looks, when it can hit and what it does. Times are in seconds at normal speed.
#[derive(Default)]
#[repr(C)]
pub struct Attack {
    pub name: Fin<Str>,
    pub clip: Fin<Ref<motion::Clip>>,
    pub from: Fin<f64>,
    pub to: Fin<f64>,
    pub cancel: Fin<f64>,
    /// Damage and knock-back multipliers, step speed while striking, and how likely a finishing blow cuts a limb off.
    pub damage: Var<f64>,
    pub push: Var<f64>,
    pub step: Var<f64>,
    pub sever: Var<f64>,
    pub lift: Var<f64>,
    pub stamina: Var<f64>,
    pub reach: Var<f64>,
    pub limb: Var<Limb>,
    pub heavy: Var<bool>,
    pub spin: Var<bool>,
    pub again: Var<f64>,
    pub again_to: Var<f64>,
}
impl rt::Obj for Attack {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 71, name: "engine.combat.Attack", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.clip, to);
        rt::cycles::see(&self.limb, to);
    }
}
#[allow(dead_code)]
impl Attack {
    /// The move hurts between from and to; the next move may begin at cancel.
    pub fn new(n: &Str, c: &Ref<motion::Clip>, from: f64, to: f64, cancel: f64) -> Ref<Attack> {
        let it = Ref::<Attack>::alloc(); it.construct(n, c, from, to, cancel); it
    }
    pub fn construct(&self, n: &Str, c: &Ref<motion::Clip>, from: f64, to: f64, cancel: f64) {
        self.damage.set(1.);
        self.push.set(1.);
        self.step.set(2.);
        self.sever.set(1.);
        self.lift.set(0.);
        self.stamina.set(5.5);
        self.reach.set(0.);
        self.limb.set(Limb::WEAPON);
        self.again.set(-1.);
        Fin::init(&self.name, n.clone());
        Fin::init(&self.clip, c.clone());
        Fin::init(&self.from, from);
        Fin::init(&self.to, to);
        Fin::init(&self.cancel, cancel);
    }
    pub fn damage(&self, v: f64) -> Ref<Attack> {
        self.damage.set(v);
        me(self)
    }
    pub fn push(&self, v: f64) -> Ref<Attack> {
        self.push.set(v);
        me(self)
    }
    pub fn step(&self, v: f64) -> Ref<Attack> {
        self.step.set(v);
        me(self)
    }
    pub fn sever(&self, v: f64) -> Ref<Attack> {
        self.sever.set(v);
        me(self)
    }
    pub fn lift(&self, v: f64) -> Ref<Attack> {
        self.lift.set(v);
        me(self)
    }
    pub fn stamina(&self, v: f64) -> Ref<Attack> {
        self.stamina.set(v);
        me(self)
    }
    pub fn limb(&self, l: Limb) -> Ref<Attack> {
        self.limb.set(l);
        me(self)
    }
    pub fn heavy(&self) -> Ref<Attack> {
        self.heavy.set(true);
        self.stamina.set(15.);
        me(self)
    }
    pub fn reach(&self, v: f64) -> Ref<Attack> {
        self.reach.set(v);
        me(self)
    }
    /// A second hit window in the same move.
    pub fn twice(&self, a: f64, b: f64) -> Ref<Attack> {
        self.again.set(a);
        self.again_to.set(b);
        me(self)
    }
    pub fn live(&self, t: f64) -> bool {
        t >= self.from.get() && t <= self.to.get() || self.again.get() >= 0. && t >= self.again.get() && t <= self.again_to.get()
    }
    pub fn window(&self, t: f64) -> i32 { if self.again.get() >= 0. && t >= self.again.get() - 0.02 { 2 } else { 1 } }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Limb(pub i16);
#[derive(Default)]
pub struct LimbData {}
rt::kinds!(Limb, LimbData, LimbStatics, "engine.combat.Attack.Limb", ["WEAPON", "OFFHAND", "FIST_L", "FIST_R", "FOOT_L", "FOOT_R", "BODY"]);
/// What all of `Limb` share.
#[derive(Default)]
pub struct LimbStatics { pub all: rt::shared::Kinds<Limb, LimbData>, }
static LIMB_STATICS: rt::shared::Statics<LimbStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Limb {
    pub const WEAPON: Limb = Limb(0);
    pub const OFFHAND: Limb = Limb(1);
    pub const FIST_L: Limb = Limb(2);
    pub const FIST_R: Limb = Limb(3);
    pub const FOOT_L: Limb = Limb(4);
    pub const FOOT_R: Limb = Limb(5);
    pub const BODY: Limb = Limb(6);
    #[inline]
    pub fn st() -> &'static LimbStatics { LIMB_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LimbStatics) { st.all.make(7, Limb); }
    pub fn construct(self) {}
}

