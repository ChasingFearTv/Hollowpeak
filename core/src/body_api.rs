//! What Core.Stream in Java calls about bodies, rays and ways. Any thread may call these.
use crate::body::{Land, Mover, limp};
use crate::route;
use crate::stream_api::{Handle, safe};
use std::slice::{from_raw_parts, from_raw_parts_mut};

unsafe fn land<'a>(h: *const Handle) -> Option<Land<'a>> {
    Land::new(unsafe { (*h).world() })
}
/// Moves a body, see body.rs for its numbers. 0 when Java has to do it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_move(h: *const Handle, m: *mut Mover, dt: f64, gravity: f64, terminal: f64) -> i32 {
    safe(0, || {
        let Some(l) = (unsafe { land(h) }) else { return 0 };
        unsafe { (*m).go(&l, dt, gravity, terminal) };
        1
    })
}
/// Moves a limp body: seven numbers for each joint, four for each rod, two for the answer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_limp(h: *const Handle, p: *mut [f64; 7], n: i32, rods: *const [f64; 4], r: i32, steps: i32, out: *mut f64) -> i32 {
    let (p, rods, out) = unsafe { (from_raw_parts_mut(p, n as usize), from_raw_parts(rods, r as usize), from_raw_parts_mut(out, 2)) };
    safe(0, || {
        let Some(l) = (unsafe { land(h) }) else { return 0 };
        out.copy_from_slice(&limp(&l, p, rods, steps));
        1
    })
}
/// What a ray meets: cell, voxel, side, 1 for smooth ground, distance, normal. 1 hit, 0 nothing, -1 when Java has to look.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_ray(h: *const Handle, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, max: f64, plants: i32, out: *mut f64) -> i32 {
    let out = unsafe { from_raw_parts_mut(out, 12) };
    safe(-1, || {
        let Some(l) = (unsafe { land(h) }) else { return -1 };
        let Some(r) = l.ray([ox, oy, oz], [dx, dy, dz], max, plants != 0) else { return 0 };
        let whole = [r.at[0], r.at[1], r.at[2], r.v as i32, r.face[0], r.face[1], r.face[2], r.smooth as i32].map(f64::from);
        out[..8].copy_from_slice(&whole);
        out[8] = r.t;
        out[9..].copy_from_slice(&r.n);
        1
    })
}
/// The way from one place to another, x y z for each cell, as many as fit. Gives their number, 0 when there is none, -1 when Java has to look.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_route(h: *const Handle, ends: *const f64, gates: *const [i32; 3], n: i32, out: *mut [f64; 3], room: i32) -> i32 {
    let (e, gates, out) = unsafe { (from_raw_parts(ends, 6), from_raw_parts(gates, n as usize), from_raw_parts_mut(out, room as usize)) };
    safe(-1, || {
        let Some(l) = (unsafe { land(h) }) else { return -1 };
        let Some(w) = route::find(&l, [e[0], e[1], e[2]], [e[3], e[4], e[5]], gates) else { return 0 };
        if w.len() > out.len() {
            return -1;
        }
        out[..w.len()].copy_from_slice(&w);
        w.len() as i32
    })
}
