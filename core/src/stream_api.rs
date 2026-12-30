//! What Core.Stream in Java calls. Only the thread that draws may call these, except where it says otherwise.
use crate::blocks::H;
use crate::build::plan::FOLK;
use crate::chunk::Chunk;
use crate::rivers::FALL;
use crate::rules::Rules;
use crate::stream::{Mesh, Next, Shared, Stream};
use crate::world::World;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::slice::{from_raw_parts, from_raw_parts_mut};
use std::sync::Arc;

pub struct Handle {
    s: Stream,
    shared: Arc<Shared>,
    /// Numbers on their way to Java.
    list: Vec<i32>,
}
/// Java cannot catch what goes wrong here, so it is said and the game goes on.
pub fn safe<R>(or: R, f: impl FnOnce() -> R) -> R {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(or)
}
impl Handle {
    pub fn world(&self) -> &Shared {
        &self.shared
    }
}
unsafe fn arc<T>(p: *const T) -> Arc<T> {
    unsafe {
        Arc::increment_strong_count(p);
        Arc::from_raw(p)
    }
}
unsafe fn text<'a>(p: *const u8, n: i32) -> &'a Path {
    Path::new(std::str::from_utf8(unsafe { from_raw_parts(p, n as usize) }).unwrap_or(""))
}
fn say(h: &mut Handle, e: String) -> i32 {
    h.list = e.bytes().map(i32::from).collect();
    -1
}

#[unsafe(no_mangle)]
pub extern "C" fn hp_stream(threads: i32) -> *mut Handle {
    let s = Stream::new(threads);
    Box::into_raw(Box::new(Handle { shared: s.s.clone(), s, list: Vec::new() }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_free(h: *mut Handle) {
    let mut h = unsafe { Box::from_raw(h) };
    h.s.close();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_close(h: *mut Handle) {
    unsafe { (*h).s.close() }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_look(h: *mut Handle, rules: *const Rules, cubic: i32) {
    unsafe { (*h).s.look(arc(rules), cubic != 0) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_open(h: *mut Handle, w: *const World) {
    unsafe { (*h).s.open(arc(w)) }
}
/// Any thread: voxel | density << 16, or -1 where there is no chunk. y lies in the world.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_get(h: *const Handle, x: i32, y: i32, z: i32) -> i32 {
    let s = unsafe { &*(&raw const (*h).shared) };
    let i = y as usize + H * ((x & 31) + 32 * (z & 31)) as usize;
    s.plot((x >> 5, z >> 5)).map_or(-1, |p| p.read(|c| c.t[i] as i32 | (c.d[i] as u8 as i32) << 16))
}
/// Where the cells of a chunk are until an event says that they moved: voxels, density, light or 0, the mark that it is used.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_cells(h: *const Handle, cx: i32, cz: i32, out: *mut i64) -> i32 {
    let (h, out) = unsafe { (&*h, from_raw_parts_mut(out, 4)) };
    let Some(p) = h.s.plot(cx * 32, cz * 32) else { return 0 };
    p.used.store(1, std::sync::atomic::Ordering::Relaxed);
    p.read(|c| out.copy_from_slice(&[c.t.as_ptr() as i64, c.d.as_ptr() as i64, c.light.as_ref().map_or(0, |l| l.as_ptr() as i64), p.used.as_ptr() as i64]));
    1
}
/// Copies what belongs to the columns of a chunk. Room for 64 falls; the people come as a list, whose length is the answer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_land(h: *mut Handle, cx: i32, cz: i32, tint: *mut u8, map: *mut u8, bio: *mut u8, level: *mut i16, fx: *mut i8, fz: *mut i8, foam: *mut u8, falls: *mut f32, count: *mut i32) -> i32 {
    fn copy<T: Copy>(from: &[T], to: *mut T) {
        unsafe { from_raw_parts_mut(to, from.len()) }.copy_from_slice(from);
    }
    let h = unsafe { &mut *h };
    let Some(p) = h.s.plot(cx * 32, cz * 32).cloned() else { return -1 };
    copy(&p.tint, tint);
    copy(&p.map, map);
    copy(&p.bio, bio);
    copy(&p.level, level);
    copy(&p.flow[0], fx);
    copy(&p.flow[1], fz);
    copy(&p.foam, foam);
    let n = p.falls.len().min(64);
    copy(p.falls[..n].as_flattened(), falls);
    unsafe { *count = n as i32 };
    h.list = p.folk.clone();
    h.list.len() as i32
}
/// Hands in a chunk that Java made.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_give(h: *mut Handle, cx: i32, cz: i32, t: *const u16, d: *const i8, tint: *const u8, map: *const u8, bio: *const u8, level: *const i16, fx: *const i8, fz: *const i8, foam: *const u8, falls: *const f32, n: i32, folk: *const i32, people: i32) {
    fn copy<T: Copy>(from: *const T, to: &mut [T]) {
        to.copy_from_slice(unsafe { from_raw_parts(from, to.len()) });
    }
    let mut c = Chunk::new();
    (c.cx, c.cz) = (cx, cz);
    copy(t, &mut c.t);
    copy(d, &mut c.d);
    copy(tint, &mut c.tint);
    copy(map, &mut c.map);
    copy(bio, &mut c.bio);
    copy(level, &mut c.level);
    copy(fx, &mut c.flow[0]);
    copy(fz, &mut c.flow[1]);
    copy(foam, &mut c.foam);
    c.falls = unsafe { from_raw_parts(falls, n as usize) }.as_chunks::<FALL>().0.to_vec();
    c.folk = unsafe { from_raw_parts(folk, people as usize) }.as_chunks::<FOLK>().0.to_vec();
    safe((), || unsafe { (*h).s.give(&mut c) });
}

// Each of these says how many numbers of events are waiting.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_set(h: *mut Handle, x: i32, y: i32, z: i32, v: i32, density: i32) -> i32 {
    let s = unsafe { &mut (*h).s };
    safe((), || s.set(x, y, z, v as u16, density as i8));
    s.events.len() as i32
}
/// Begins (1) or ends (0) changes that belong together.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_group(h: *mut Handle, on: i32) -> i32 {
    let s = unsafe { &mut (*h).s };
    safe((), || if on != 0 { s.begin() } else { s.end() });
    s.events.len() as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_update(h: *mut Handle, x: f64, z: f64, view: i32) -> i32 {
    let s = unsafe { &mut (*h).s };
    safe((), || s.update(x, z, view));
    s.events.len() as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_plan(h: *mut Handle, x: f64, z: f64, far: i32, horizon: i32) -> i32 {
    let s = unsafe { &mut (*h).s };
    safe((), || s.plan(x, z, far, horizon));
    s.events.len() as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_taken(h: *mut Handle, id: i32, low: i32) -> i32 {
    let s = unsafe { &mut (*h).s };
    safe((), || s.taken(id, low));
    s.events.len() as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_events(h: *mut Handle, out: *mut i32, n: i32) {
    let e = unsafe { &mut (*h).s.events };
    unsafe { from_raw_parts_mut(out, n as usize) }.copy_from_slice(&e[..n as usize]);
    e.clear();
}
/// The next mesh for the graphics card: 0 none, 1 a chunk, 2 to 4 far land of level 1 to 3. out: x and z of the chunk or tile,
/// address and length of the lists (lit corners and indices, dark ones, grass, leaves), five counts, and four heights as bits.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_next(h: *mut Handle, out: *mut i64) -> i32 {
    let (s, out) = unsafe { (&mut (*h).s, from_raw_parts_mut(out, 23)) };
    let (kind, x, z) = match safe(None, || s.next().map(|n| match *n { Next::Chunk((x, z)) => (1, x, z), Next::Tile((l, x, z)) => (1 + l, x, z) })) {
        Some(n) => n,
        None => return 0,
    };
    let Some(Mesh { day, deep, grass, leaves, counts, span }) = s.offer() else { return 0 };
    (out[0], out[1]) = (x as i64, z as i64);
    for (o, l) in out[2..14].chunks_exact_mut(2).zip([&day[0], &day[1], &deep[0], &deep[1], grass, leaves]) {
        o.copy_from_slice(&[l.as_ptr() as i64, l.len() as i64]);
    }
    out[14..19].copy_from_slice(&counts.map(i64::from));
    out[19..].copy_from_slice(&[span[0][0], span[0][1], span[1][0], span[1][1]].map(|v| v.to_bits() as i64));
    kind
}
/// Puts numbers up for hp_stream_list: 0 lights and 1 furniture of the chunk that was taken last, 2 all changes, 3 changed chunks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_ask(h: *mut Handle, what: i32) -> i32 {
    let h = unsafe { &mut *h };
    h.list = match what {
        0 => std::mem::take(&mut h.s.last.0),
        1 => std::mem::take(&mut h.s.last.1),
        2 => h.s.changes(),
        _ => h.s.changed(),
    };
    h.list.len() as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_list(h: *mut Handle, out: *mut i32) {
    let l = std::mem::take(unsafe { &mut (*h).list });
    unsafe { from_raw_parts_mut(out, l.len()) }.copy_from_slice(&l);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_again(h: *mut Handle) {
    unsafe { (*h).s.again() }
}
/// Meshed chunks, all chunks, settled or not, packed chunks and their mean size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_counts(h: *const Handle, out: *mut i32, all: i32) {
    let (s, out) = unsafe { (&(*h).s, from_raw_parts_mut(out, 5)) };
    (out[0], out[1]) = (s.meshed, s.count());
    if all != 0 {
        out[2] = i32::from(s.settled());
        let [n, _, size] = s.packing();
        (out[3], out[4]) = (n as i32, size as i32);
    }
}
/// 1 when blocks of the material library are among the changes, 0 when not. Below 0 it failed, and hp_stream_list says why.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_save(h: *mut Handle, path: *const u8, n: i32, seed: i32, why: *mut i32) -> i32 {
    let (h, p) = unsafe { (&mut *h, text(path, n)) };
    let r = safe(Err("something went wrong".into()), || h.s.save(p, seed));
    let r = r.map_or_else(|e| say(h, e), i32::from);
    unsafe { *why = h.list.len() as i32 };
    r
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_stream_load(h: *mut Handle, path: *const u8, n: i32, seed: i32, why: *mut i32) -> i32 {
    let (h, p) = unsafe { (&mut *h, text(path, n)) };
    let r = safe(Err("something went wrong".into()), || h.s.load(p, seed));
    let r = r.map_or_else(|e| say(h, e), |_| 0);
    unsafe { *why = h.list.len() as i32 };
    r
}
