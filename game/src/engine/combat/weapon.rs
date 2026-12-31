#[allow(unused_imports)]
use crate::prelude::*;

/// What a weapon does, separate from how it looks. A game makes one per item; unset values come from the kind.
#[derive(Default)]
#[repr(C)]
pub struct Weapon {
    pub name: Fin<Str>,
    pub kind: Fin<Kind>,
    pub damage: Var<f64>,
    pub speed: Var<f64>,
    pub reach: Var<f64>,
    pub sever: Var<f64>,
    pub thickness: Var<f64>,
    pub effort: Var<f64>,
    /// Stamina each attack costs, 1 = normal.
    pub gun: Var<Ref<Gun>>,
    pub style: Var<i32>,
    pub primary: Var<Str>,
}
impl rt::Obj for Weapon {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 81, name: "engine.combat.Weapon", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.kind, to);
        rt::cycles::see(&self.gun, to);
    }
}
#[allow(dead_code)]
impl Weapon {
    pub fn new(n: &Str, k: Kind, dmg: f64) -> Ref<Weapon> {
        let it = Ref::<Weapon>::alloc(); it.construct(n, k, dmg); it
    }
    pub fn construct(&self, n: &Str, k: Kind, dmg: f64) {
        self.reach.set(1.);
        self.thickness.set(0.11);
        self.effort.set(1.);
        Fin::init(&self.name, n.clone());
        Fin::init(&self.kind, k);
        self.damage.set(dmg);
        self.speed.set(k.speed.get());
        self.sever.set(k.sever.get());
    }
    pub fn gun(&self, g: &Ref<Gun>) -> Ref<Weapon> {
        self.gun.set(g.clone());
        me(self)
    }
    pub fn style(&self) -> Ref<Style> {
        if !self.primary.peek().is_null() && self.style.get() == 0 { return Style::get(self.primary.peek()); }
        Style::get(&self.kind.get().styles[floor_mod(self.style.get(), self.kind.get().styles.len())])
    }
    pub fn next_style(&self) { self.style.set((self.style.get() + 1) % self.kind.get().styles.len()); }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Kind(pub i16);
#[derive(Default)]
pub struct KindData {
    pub styles: Fin<Arr<Str>>,
    /// Distance along the weapon where it starts and stops hurting, and where the second hand holds it.
    pub from: Fin<f64>,
    pub to: Fin<f64>,
    pub grip: Fin<f64>,
    pub speed: Fin<f64>,
    pub sever: Fin<f64>,
    pub two: Fin<bool>,
}
rt::kinds!(Kind, KindData, KindStatics, "engine.combat.Weapon.Kind", ["FISTS", "SWORD", "RAPIER", "GREATSWORD", "DAGGERS", "AXE", "GREATAXE", "HAMMER", "MACE",
    "SPEAR", "STAFF", "SCYTHE", "PISTOL", "RIFLE", "SHOTGUN", "HALBERD", "FLAIL"]);
/// What all of `Kind` share.
#[derive(Default)]
pub struct KindStatics { pub all: rt::shared::Kinds<Kind, KindData>, }
static KIND_STATICS: rt::shared::Statics<KindStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Kind {
    pub const FISTS: Kind = Kind(0);
    pub const SWORD: Kind = Kind(1);
    pub const RAPIER: Kind = Kind(2);
    pub const GREATSWORD: Kind = Kind(3);
    pub const DAGGERS: Kind = Kind(4);
    pub const AXE: Kind = Kind(5);
    pub const GREATAXE: Kind = Kind(6);
    pub const HAMMER: Kind = Kind(7);
    pub const MACE: Kind = Kind(8);
    pub const SPEAR: Kind = Kind(9);
    pub const STAFF: Kind = Kind(10);
    pub const SCYTHE: Kind = Kind(11);
    pub const PISTOL: Kind = Kind(12);
    pub const RIFLE: Kind = Kind(13);
    pub const SHOTGUN: Kind = Kind(14);
    pub const HALBERD: Kind = Kind(15);
    pub const FLAIL: Kind = Kind(16);
    #[inline]
    pub fn st() -> &'static KindStatics { KIND_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static KindStatics) {
        st.all.make(17, Kind);
        Kind::FISTS.construct(&arr![s!("Brawler"), s!("Crane")], 0., 0.1, 0., 0.9, 0.15, false);
        Kind::SWORD.construct(&arr![s!("Wayfarer"), s!("Duelist")], 0.12, 0.95, 0.10, 1., 1., false);
        Kind::RAPIER.construct(&arr![s!("Duelist"), s!("Wayfarer")], 0.12, 1.05, 0.10, 1.1, 0.5, false);
        Kind::GREATSWORD.construct(&arr![s!("Colossus")], 0.20, 1.45, -0.20, 0.95, 1.6, true);
        Kind::DAGGERS.construct(&arr![s!("Tempest")], 0.06, 0.50, 0., 1.15, 0.7, false);
        Kind::AXE.construct(&arr![s!("Ravager"), s!("Wayfarer")], 0.35, 0.75, -0.18, 0.95, 1.6, false);
        Kind::GREATAXE.construct(&arr![s!("Timberfall"), s!("Colossus")], 0.55, 1.20, -0.25, 0.9, 2., true);
        Kind::HAMMER.construct(&arr![s!("Quake"), s!("Colossus")], 0.55, 1.05, -0.25, 0.85, 0.5, true);
        Kind::MACE.construct(&arr![s!("Iron guard")], 0.40, 0.78, -0.15, 0.95, 0.3, false);
        Kind::SPEAR.construct(&arr![s!("Longreach")], 0.55, 1.55, 0.55, 1.05, 0.6, true);
        Kind::STAFF.construct(&arr![s!("Willow"), s!("Colossus")], 0.20, 1.10, 0.45, 1.1, 0.1, true);
        Kind::SCYTHE.construct(&arr![s!("Reaper"), s!("Colossus")], 0.60, 1.25, 0.40, 0.92, 2.2, true);
        Kind::PISTOL.construct(&arr![s!("Gunslinger")], 0., 0.30, 0., 1., 0.2, false);
        Kind::RIFLE.construct(&arr![s!("Marksman")], 0., 0.9, 0.38, 1., 0.3, true);
        Kind::SHOTGUN.construct(&arr![s!("Breach")], 0., 0.8, 0.34, 1., 0.8, true);
        Kind::HALBERD.construct(&arr![s!("Vanguard"), s!("Colossus")], 0.92, 1.42, 0.45, 0.93, 1.9, true);
        Kind::FLAIL.construct(&arr![s!("Orbit")], 0.35, 0.92, -0.12, 0.92, 0.35, false);
    }
    pub fn construct(self, s: &Arr<Str>, f: f64, t: f64, g: f64, sp: f64, sv: f64, w: bool) {
        Fin::init(&self.styles, s.clone());
        Fin::init(&self.from, f);
        Fin::init(&self.to, t);
        Fin::init(&self.grip, g);
        Fin::init(&self.speed, sp);
        Fin::init(&self.sever, sv);
        Fin::init(&self.two, w);
    }
    /// Leaves the left arm free for a shield.
    pub fn one_hand(self) -> bool { !self.two.get() && !self.gun() && self != Kind::DAGGERS }
    pub fn gun(self) -> bool { self == Kind::PISTOL || self == Kind::RIFLE || self == Kind::SHOTGUN }
}

