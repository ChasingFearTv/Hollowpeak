#[allow(unused_imports)]
use crate::prelude::*;

/// The lizard folk of Deepwell: five kinds, seven feet tall, a little taller than the tallest human. They walk upright and carry a long heavy
/// tail.
pub struct Lizard;
/// What all of `Lizard` share.
#[derive(Default)]
pub struct LizardStatics {
    pub NAMES: Fin<Arr<Str>>,
    pub BODY: Fin<Arr<Ref<Biped>>>,
    pub CALLED: Fin<Arr<Str>>,
}
static LIZARD_STATICS: rt::shared::Statics<LizardStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Lizard {
    /// Seven feet.
    pub const TALL: f64 = 2.134;
    #[inline]
    pub fn st() -> &'static LizardStatics { LIZARD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LizardStatics) {
        Fin::init(&st.NAMES, arr![s!("Basalt Mason"), s!("Glowcap Tender"), s!("Cistern Keeper"), s!("Ember Potter"), s!("Echo Elder")]);
        Fin::init(&st.BODY, Arr::<Ref<Biped>>::new(5));
        {
            for i in 0..5 {
                let b: Ref<Biped> = Lizard::st().BODY.put(i, Biped::new());
                b.leg.set(1.067);
                b.torso.set(0.65);
                b.neck.set(0.13);
                b.head.set(0.28);
                b.shoulder.set(0.29);
                b.arm.set(0.65);
                b.hip_w.set(0.155);
                b.foot.set(0.27);
                b.hand.set(1.6);
                b.knee.set(0.5);
                b.ankle.set(0.17);
                b.cape.set(b.tail.put(false));
                Models::measure(&Lizard::st().NAMES[i].clone(), &b);
            }
        }
        Fin::init(&st.CALLED, arr![s!("Sskarn"), s!("Ithka"), s!("Orrusk"), s!("Tessik"), s!("Vash"), s!("Quillu"), s!("Rhazz"), s!("Nimsa"), s!("Korrith"),
            s!("Ossel"), s!("Zekka"), s!("Marruk"), s!("Ishaal"), s!("Threnn"), s!("Uzzo"), s!("Sessaly"), s!("Drask"), s!("Yllith"), s!("Hakku"),
            s!("Pirrsa")]);
    }
    pub fn key(i: i32) -> Str { cat!("lizard", i) }
    /// The bones; the skin comes from art/models, where tools/lizards.sh has put it.
    pub fn body(i: i32) -> Ref<cast::Model> {
        let b: Ref<Biped> = Lizard::st().BODY[i].clone();
        let r: Ref<Rig> = b.rig();
        r.place(&Models::joints(&Lizard::st().NAMES[i].clone()));
        let sh: f64 = b.leg.get() + b.torso.get();
        let top: f64 = sh + b.neck.get() + b.head.get();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0xa04a52);
        s.group_2(0.03, Sculpt::LEATHER).ball(&s!("chest"), 0., sh - 0.15, 0., 0.2, 0.3, 0.15, 0x5a5048, 0.1).ball(&s!("head"), 0., top - 0.15, 0.05, 0.1,
            0.15, 0.15, 0x5a5048, 0.02).cone(&s!("hips"), 0., b.leg.get() + 0.1, 0., 0., b.leg.get() - 0.1, 0., 0.15, 0.16, 0x5a5048, 0.02);
        Cast::model(&r, &s, Lizard::TALL)
    }
    /// Their own names; a human who lives among them keeps theirs.
    pub fn name(seed: i32, n: i32, scaly: bool, human: &Str) -> Str {
        if scaly { Lizard::st().CALLED[floor_mod(seed * 7 + n * 3, Lizard::st().CALLED.len())].clone() } else { human.clone() }
    }
    /// The long tail swings against the hips, faster when they walk, and never lies still for long. Under low lintels they bow their heads.
    pub fn live(a: &Ref<Mob>, dt: f64) {
        let r: Ref<Rig> = a.model.peek().rig.get();
        if a.pose.peek().is_null() || a.dead() { return; }
        let low: bool = a.g.world.get().solid_at(a.m.x(), a.m.y() + 2.12, a.m.z()) || a.g.world.get().solid_at(a.m.x() + a.yaw().sin() * 0.35, a.m.y() + 2.12,
            a.m.z() + a.yaw().cos() * 0.35);
        a.set_bow(a.bow() + ((if low { 1 } else { 0 }) as f64 - a.bow()) * min(1., dt * 7.));
        if a.bow() > 0.01 {
            let s: i32 = r.find(&s!("spine"));
            let h: i32 = r.find(&s!("head"));
            if s >= 0 { a.pose.peek().q.set(s, Q::mul(&a.pose.peek().q[s].clone(), &Q::euler(0.42 * a.bow(), 0., 0.))); }
            if h >= 0 { a.pose.peek().q.set(h, Q::mul(&a.pose.peek().q[h].clone(), &Q::euler(-0.20 * a.bow(), 0., 0.))); }
        }
        // the tail: swings against the steps, sinks to rest, lashes when they are angry, and flies out straight when they whirl
        let go: f64 = min(1., hypot(a.m.vx(), a.m.vz()) / 1.5);
        let ph: f64 = a.f.peek().travel.phase.get() * 6.2832;
        let t: f64 = a.age() + a.phase();
        let angry: f64 = (if !a.target().is_null() { 1 } else { 0 }) as f64;
        let w: f64 = if a.f.get().playing(&s!("whip")) { (min(1., a.f.get().play_time() / 0.66) * PI).sin() } else { 0. };
        for i in 0..4 {
            let k: i32 = r.find(&cat!("tail", i + 1));
            if k < 0 { continue; }
            let lag: f64 = i as f64 * 0.75;
            let y: f64 = (ph - lag).sin() * 0.11 * go + (t * (0.9 + angry * 1.8) - lag).sin() * (0.05 + 0.05 * angry + i as f64 * 0.025) * (1. - go * 0.5);
            let x: f64 = (t * 0.6 - lag).sin() * 0.02 + go * 0.05 + angry * (if i == 0 { 0.10 } else { 0.03 });
            a.pose.peek().q.set(k, Q::euler(x * (1. - w) + w * (if i == 0 { 0.42 } else { 0.10 }), y * (1. - w) - w * (if i == 0 { 0.10 } else { 0.24 }), 0.));
        }
    }
    /// How far round they are in a blow with the tail.
    pub fn whirl(a: &Ref<Mob>) -> f64 {
        if a.f.peek().is_null() || !a.f.get().playing(&s!("whip")) { return 0.; }
        let u: f64 = max(0., min(1., (a.f.get().play_time() - 0.16) / 0.42));
        6.2832 * u * u * (3. - 2. * u)
    }
}

