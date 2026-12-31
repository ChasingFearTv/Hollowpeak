#[allow(unused_imports)]
use crate::prelude::*;

/// Small helpers for test scenes that need to know things inside the game's own package.
#[derive(Default)]
#[repr(C)]
pub struct Look {}
impl rt::Obj for Look {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 456, name: "hp.Look", above: &[] };
}
#[allow(dead_code)]
impl Look {
    pub fn new() -> Ref<Look> {
        let it = Ref::<Look>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    /// A place in the rising wind of a floating isle near a point: x, ground, z.
    pub fn wind(g: &Ref<Game>, x: f64, z: f64) -> Arr<f64> {
        let mut best: Arr<f64> = Arr::NULL;
        let mut bd: f64 = 1e9;
        for i in -6..=6 {
            for k in -6..=6 {
                for s in g.world.peek().main.isles.near(x + (i * 500) as f64, z + (k * 500) as f64, 260.).iter() {
                    if s.ug.get() > 0. {
                        let d: f64 = hypot(s.ux.get() - x, s.uz.get() - z);
                        if d < bd {
                            bd = d;
                            best = arr![s.ux.get(), s.ug.get(), s.uz.get(), s.y.get()];
                        }
                    }
                }
            }
        }
        best
    }
    /// Paints a thing turned some way (yaw and tip, or lying across the slot when yaw is over 90) as a picture of its own.
    pub fn turned(g: &Ref<Game>, s: &Ref<items::Stack>, yaw: f64, tip: f64) -> i32 {
        g.gear.picture(&cat!("turn ", s.name(), yaw, " ", tip), &{
            let g = g.clone();
            let s = s.clone();
            fun!(move || !g.gear.of(&s).is_null())
        }, &{
            let g = g.clone();
            let s = s.clone();
            fun!(move || {
                g.gear.paint_3(&s, &g.gear.of(&s), &(if yaw > 90. { Q::mul(&Gear::tilt(), &Q::axis(0., 0., 1., yaw - 100.)) } else { Gear::front(yaw, tip) }));
            })
        })
    }
    /// The animal finds nothing for a long while.
    pub fn idle(p: &Ref<Pet>) { p.job.set(1e6); }
    /// Has lost courage and runs.
    pub fn routed(m: &Ref<Mob>) -> bool { m.routed() }
    pub fn guard(name: &Str) -> i32 {
        for i in 0..Materials::st().GUARDS.len() {
            if Materials::st().GUARDS[i].name.equals(name) { return i; }
        }
        -1
    }
}

