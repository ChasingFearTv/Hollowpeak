//! What engine/anim in Java calls, through hp/Bones.java. Every skeleton is handed in once; a pose belongs to whoever calls.
use super::channels::{C, Clip, Flow};
use super::fighter::{Fighter, Move, Style};
use super::hands::{Asked, Hands};
use super::place::{Each, Where};
use super::turn::{Q, V};
use super::walk::{Gaits, Travel, travel};
use super::{Rig, WIDE, body, crawler, hands, quad};
use crate::stream_api::safe;
use std::slice::{from_raw_parts, from_raw_parts_mut};

/// A skeleton from its table, see Rig.table. Null when it makes no sense.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rig(t: *const f64, n: i32, ids: *const i32, count: i32, hand: f64) -> *mut Rig {
    let (t, ids) = unsafe { (from_raw_parts(t, n as usize * WIDE), from_raw_parts(ids, count as usize)) };
    safe(std::ptr::null_mut(), || Rig::new(t, ids, hand).map_or(std::ptr::null_mut(), |r| Box::into_raw(Box::new(r))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rig_free(r: *mut Rig) {
    drop(unsafe { Box::from_raw(r) });
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_bend(r: *const Rig, c: *const C, w: *const body::With, out: *mut body::Bent) -> i32 {
    safe(0, || unsafe { (*r).bend(&*c, &*w, &mut *out) as i32 })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_quad(r: *const Rig, m: *const quad::Build, s: *mut quad::State, dt: f64, out: *mut quad::Bent) -> i32 {
    safe(0, || unsafe { (*r).four(&*m, &mut *s, dt, &mut *out) as i32 })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_crawl(r: *const Rig, m: *const crawler::Build, s: *mut crawler::State, dt: f64, out: *mut Q, n: i32) -> i32 {
    safe(0, || unsafe { (*r).many(&*m, &mut *s, dt, from_raw_parts_mut(out, n as usize)) as i32 })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_hands(h: *mut Hands, a: *const Asked, out: *mut [[Q; hands::BONES]; 2]) -> i32 {
    safe(0, || {
        unsafe { (*h).update(&*a, &mut *out) };
        1
    })
}
unsafe fn each<'a, const N: usize>(p: *const [f64; N], n: usize) -> Each<'a, N> {
    (!p.is_null()).then(|| unsafe { from_raw_parts(p, n) })
}
/// kept and most: smooths the turns first, see Pose.ease; kept may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_place(r: *const Rig, q: *const Q, root: *const V, w: *const Where, joint: *const V, size: *const V, had: *mut Q, wq: *mut Q, wp: *mut V) -> i32 {
    safe(0, || {
        unsafe {
            let n = (*r).count();
            (*r).place(from_raw_parts(q, n), *root, &*w, each(joint, n), each(size, n), from_raw_parts_mut(had, n), from_raw_parts_mut(wq, n), from_raw_parts_mut(wp, n));
        }
        1
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_ease(r: *const Rig, q: *mut Q, kept: *mut Q, most: f64) -> i32 {
    safe(0, || {
        unsafe { (*r).ease(from_raw_parts_mut(q, (*r).count()), from_raw_parts_mut(kept, (*r).count()), most) };
        1
    })
}
/// eye: where the camera is and how big the body is.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_skin(r: *const Rig, wq: *const Q, wp: *const V, eye: *const Q, size: *const V, shape: *const [f64; 6], sway: *const Q, out: *mut f32) -> i32 {
    safe(0, || {
        unsafe {
            let (n, e) = ((*r).count(), *eye);
            (*r).matrices(from_raw_parts(wq, n), from_raw_parts(wp, n), [e[0], e[1], e[2]], e[3], each(size, n), each(shape, n), each(sway, n), from_raw_parts_mut(out, n * 12));
        }
        1
    })
}
/// A movement from its times and key poses. It has to outlive the styles and tricks made with it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_clip(t: *const f64, k: *const C, n: i32) -> *mut Clip {
    let (t, k) = unsafe { (from_raw_parts(t, n as usize), from_raw_parts(k, n as usize)) };
    safe(std::ptr::null_mut(), || Box::into_raw(Box::new(Clip::new(t, k))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_clip_free(c: *mut Clip) {
    drop(unsafe { Box::from_raw(c) });
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_clip_at(c: *const Clip, x: f64, out: *mut C) -> i32 {
    safe(0, || {
        unsafe { *out = (*c).at(x) };
        1
    })
}
/// Six ways to stand, three to sit, walk, run, float and swim; the last two may be missing. Made once and kept.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_gaits(c: *const [*const Clip; 13]) -> *const Gaits<'static> {
    safe(std::ptr::null(), || {
        let c: [Option<&'static Clip>; 13] = unsafe { (*c).map(|p| p.as_ref()) };
        let all = || -> Option<Gaits<'static>> {
            Some(Gaits { stands: [c[0]?, c[1]?, c[2]?, c[3]?, c[4]?, c[5]?], sits: [c[6]?, c[7]?, c[8]?], walk: c[9]?, run: c[10]?, float: c[11], swim: c[12] })
        };
        all().map_or(std::ptr::null(), |t| Box::into_raw(Box::new(t)) as *const Gaits)
    })
}
/// A style: how many light, heavy, sprinting and airborne moves it has, then the clip and five numbers of each. Made once and kept.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_style(ready: *const C, guard: *const C, speed: f64, many: *const [i32; 4], clips: *const *const Clip, n: *const [f64; 5]) -> *const Style {
    safe(std::ptr::null(), || unsafe {
        let mut at = 0;
        let moves = (*many).map(|k| {
            let set = (at..at + k as usize).map(|i| {
                let [to, cancel, stamina, heavy, foot] = *n.add(i);
                Move { clip: &**clips.add(i), to, cancel, stamina, heavy: heavy != 0., foot: foot != 0. }
            });
            let set: Vec<Move> = set.collect();
            at += k as usize;
            set
        });
        if moves[0].is_empty() || moves[1].is_empty() {
            return std::ptr::null();
        }
        Box::into_raw(Box::new(Style { ready: *ready, guard: *guard, speed, moves })) as *const Style
    })
}
/// One frame of a fighter. attack and act may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_fight(t: *const Gaits, s: *const Style, attack: *const Clip, act: *const Clip, dodge: *const Clip, f: *mut Fighter, flow: *mut Flow, out: *mut C, dt: f64) -> i32 {
    safe(0, || {
        unsafe { (*f).update(&*t, &*s, attack.as_ref(), act.as_ref(), &*dodge, &mut *flow, &mut *out, dt) };
        1
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_travel(t: *const Gaits, s: *const Travel, stance: *const C, out: *mut C) -> i32 {
    safe(0, || {
        unsafe { travel(&*t, &*s, &*stance, &mut *out) };
        1
    })
}
