//! What engine/anim in Java calls, through hp/Bones.java. Every skeleton is handed in once; a pose belongs to whoever calls.
use super::hands::{Asked, Hands};
use super::place::{Each, Where};
use super::turn::{Q, V};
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
pub unsafe extern "C" fn hp_bend(r: *const Rig, c: *const [f64; body::CHANNELS], w: *const body::With, out: *mut body::Bent) -> i32 {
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
