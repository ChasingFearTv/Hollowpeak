#[allow(unused_imports)]
use crate::prelude::*;

/// Resolve horizontal overlaps only where both actors have room to step.
pub struct Separation;
#[allow(dead_code)]
impl Separation {
    pub fn resolve(g: &Ref<Game>) {
        let mount: Ref<Mob> = g.player.peek().riding.current();
        {
            let mut i: i32 = 0;
            while i < g.mobs.size() {
                'c1: {
                    let b: Ref<Mob> = g.mobs.get(i);
                    if b.dead() || b.dist(&g.player.peek().a) > 42. || b == mount { break 'c1; }
                    Separation::separate(&(if mount.is_null() { g.player.peek().a.clone() } else { mount.up_to::<Actor>().clone() }), b.up_to::<Actor>());
                    for j in 0_i32..i {
                        let a: Ref<Mob> = g.mobs.get(j);
                        if a != mount && !a.dead() && (a.x() - b.x()).abs() < 2.5 { Separation::separate(a.up_to::<Actor>(), b.up_to::<Actor>()); }
                    }
                }
                i += 1;
            }
        }
    }
    pub fn fixed(a: &Ref<Actor>) -> bool {
        let mut m: Ref<Mob> = Default::default();
        a.sitting() || a.bind_to(&mut m) && (m.slumber() > 0. || !m.life.peek().is_null() && m.life.peek().asleep() || !m.horse.peek().is_null()
            && (m.horse.peek().busy.get() || !m.tame.peek().is_null() && !m.running()))
    }
    pub fn separate(a: &Ref<Actor>, b: &Ref<Actor>) {
        if a.dead() || a.y() + a.m.h() <= b.y() + 0.06 || b.y() + b.m.h() <= a.y() + 0.06 { return; }
        let mut dx: f64 = b.x() - a.x();
        let mut dz: f64 = b.z() - a.z();
        let r: f64 = a.m.w() + b.m.w();
        let d2: f64 = dx * dx + dz * dz;
        if d2 >= r * r { return; }
        let A: bool = Separation::fixed(a);
        let B: bool = Separation::fixed(b);
        if A && B { return; }
        let d: f64 = d2.sqrt();
        if d < 1e-6 {
            dx = 1.;
            dz = 0.;
        } else {
            dx /= d;
            dz /= d;
        }
        let amount: f64 = min(0.23, r - d);
        let mut share: f64 = if B { 1. } else if A { 0. } else { 0.5 };
        if !A && !Separation::push(a, -dx * amount * share, -dz * amount * share) { share = 0.; }
        if !B && !Separation::push(b, dx * amount * (1. - share), dz * amount * (1. - share)) && !A { Separation::push(a, -dx * amount * (1. - share),
            -dz * amount * (1. - share)); }
    }
    pub fn push(a: &Ref<Actor>, dx: f64, dz: f64) -> bool {
        if !a.m.free_3(a.x() + dx, a.y() + 0.002, a.z() + dz) { return false; }
        a.m.set_x(a.m.x() + dx);
        a.m.set_z(a.m.z() + dz);
        true
    }
}

