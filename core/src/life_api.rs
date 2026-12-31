//! What Minds.java calls. Only the thread that plays may call these.
use crate::body::Land;
use crate::creature::Creature;
use crate::harm::Blow;
use crate::items;
use crate::life::{Kind, Scene, learn};
use crate::stream_api::{Handle, safe};
use std::slice::from_raw_parts;

/// Runs something for one creature in one moment. 0 when Java has to do it.
unsafe fn with(h: *const Handle, c: *mut Creature, s: *mut Scene, f: impl FnOnce(&Land, &mut Creature, &mut Scene) -> i32) -> i32 {
    safe(0, || {
        let Some(l) = Land::new(unsafe { (*h).world() }) else { return 0 };
        let s = unsafe { &mut *s };
        s.happened = 0;
        f(&l, unsafe { &mut *c }, s)
    })
}
/// Names of all kinds with a blank between them, and their numbers. 0 when Rust knows others.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_kinds(names: *const u8, length: i32, stats: *const Kind, n: i32) -> i32 {
    safe(0, || {
        let names = std::str::from_utf8(unsafe { from_raw_parts(names, length as usize) }).unwrap_or("");
        learn(names, unsafe { from_raw_parts(stats, n as usize) })
    })
}
/// The sizes of a scene and of a blow, so that Java can see that both mean the same.
#[unsafe(no_mangle)]
pub extern "C" fn hp_scene_size() -> i32 {
    (size_of::<Scene>() / 8 * 100 + size_of::<Blow>() / 8) as i32
}
/// Mob.go. 1 when done, 2 when Java has to see to a fall and then call hp_swum.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_go(h: *const Handle, c: *mut Creature, s: *mut Scene) -> i32 {
    unsafe { with(h, c, s, |l, c, s| c.go(l, s)) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_swum(h: *const Handle, c: *mut Creature, s: *mut Scene) -> i32 {
    unsafe {
        with(h, c, s, |_, c, s| {
            c.swum(s);
            1
        })
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mind(h: *const Handle, c: *mut Creature, s: *mut Scene) -> i32 {
    unsafe {
        with(h, c, s, |l, c, s| {
            c.mind(l, s);
            1
        })
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_roam(h: *const Handle, c: *mut Creature, s: *mut Scene) -> i32 {
    unsafe {
        with(h, c, s, |l, c, s| {
            c.roam(l, s);
            1
        })
    }
}
/// 1 when done, 2 when Java shall try a blow of its own first and then ask again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_duel(h: *const Handle, c: *mut Creature, s: *mut Scene) -> i32 {
    unsafe { with(h, c, s, |l, c, s| c.duel(l, s)) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_sees(h: *const Handle, c: *const Creature, o: *const Creature, r: f64) -> i32 {
    safe(-1, || {
        let Some(l) = Land::new(unsafe { (*h).world() }) else { return -1 };
        unsafe { (*c).sees(&l, &*o, r) as i32 }
    })
}
/// See items::step. -2 when Java has to do it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_items(h: *const Handle, s: *const Scene, from: i32, phase: i32, reach: f64) -> i32 {
    safe(-2, || {
        let Some(l) = Land::new(unsafe { (*h).world() }) else { return -2 };
        items::step(&l, unsafe { &*s }, from, phase, reach)
    })
}
/// Actor.wound, Actor.hit and Actor.ails, see harm.rs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_wound(_: *const Handle, c: *mut Creature, b: *mut Blow) -> i32 {
    safe(0, || {
        unsafe { (*c).wound(&mut *b) };
        1
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_strike(_: *const Handle, c: *mut Creature, b: *mut Blow) -> i32 {
    safe(0, || {
        unsafe { (*c).hit(&*b) };
        1
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_ails(_: *const Handle, c: *mut Creature, b: *mut Blow) -> i32 {
    safe(0, || unsafe { (*c).ails(&mut *b) })
}
