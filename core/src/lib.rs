//! Systems of the game that used to be Java, called through src/hp/Core.java. Each one gives exactly the same result as
//! the Java it replaces: test/RustCheck.java compares them bit for bit.
//! Every pointer comes from Core.java, which passes whole Java arrays of the sizes named here.
mod cube;
mod light;
mod mesh_finish;
mod noise;
mod terrain;

use light::{Light, Tables};
use noise::Noise;
use std::slice::{from_raw_parts, from_raw_parts_mut};
use terrain::{Column, LAT, Lattice};

/// Raised whenever a function here changes its meaning. Core.java refuses any other.
#[unsafe(no_mangle)]
pub extern "C" fn hp_version() -> i32 {
    2
}

/// The tables of a world's noise. Lives until hp_noise_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_noise(p: *const i32, gx: *const f64, gy: *const f64, g3: *const i32) -> *mut Noise {
    let n = unsafe { Noise::new(from_raw_parts(p, 512), from_raw_parts(gx, 256), from_raw_parts(gy, 256), from_raw_parts(g3, 768)) };
    Box::into_raw(Box::new(n))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_noise_free(n: *mut Noise) {
    drop(unsafe { Box::from_raw(n) });
}

/// Fills the coarse grids that a chunk's rock and caves are read from.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_lattice(n: *const Noise, x0: i32, z0: i32, ny: i32, a: *mut f64, b: *mut f64, c: *mut f64, d: *mut f64) {
    let grid = |p: *mut f64| unsafe { from_raw_parts_mut(p, LAT) };
    terrain::lattice(unsafe { &*n }, x0, z0, ny as usize, [grid(a), grid(b), grid(c), grid(d)]);
}

/// The density of one column up to height yg, and whether each place lies in the open.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_column(n: *const Noise, a: *const f64, b: *const f64, c: *const f64, d: *const f64, column: *const f64, chasms: *const f64, count: i32, x: i32, z: i32, ny: i32, yg: i32, mode: i32, hold: i32, raw: *mut f64, open: *mut u8) {
    let grid = |p: *const f64| unsafe { from_raw_parts(p, LAT) };
    let v = unsafe { from_raw_parts(column, 6) };
    let col = Column { h: v[0], a: v[1], inv: v[2], rough: v[3], heart: v[4], halls: v[5], open: mode & 1 != 0, tight: mode & 2 != 0, hold };
    let lat: Lattice = [grid(a), grid(b), grid(c), grid(d)];
    let (raw, open, chasms) = unsafe { (from_raw_parts_mut(raw, terrain::H + 2), from_raw_parts_mut(open, terrain::H + 2), from_raw_parts(chasms, count as usize * 3)) };
    terrain::column(unsafe { &*n }, &lat, &col, chasms, x, z, ny as usize, yg as usize, raw, open);
}

/// Spreads daylight, warm and cool light through a chunk and what surrounds it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_light(blocks: *const i16, solid: *const u8, fade: *const i8, warmth: *const i8, coolness: *const i8, sky: *mut i8, warm: *mut i8, cool: *mut i8, top: *mut i32, low: *mut i32) {
    unsafe {
        let t = Tables { solid: &*solid.cast(), fade: &*fade.cast(), warm: &*warmth.cast(), cool: &*coolness.cast() };
        light::light(&*blocks.cast(), &t, Light { sky: &mut *sky.cast(), warm: &mut *warm.cast(), cool: &mut *cool.cast(), top: &mut *top.cast(), low: &mut *low.cast() });
    }
}

/// Splits a mesh into what daylight reaches and the rest, and drops unused vertices. Counts: vertices and solid indices of the
/// lit part, then of the dark one. False when the mesh is broken or too large.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_finish_plan(shallow: i32, v: *const u32, vn: i32, s: *const u32, sn: i32, c: *const u32, cn: i32, w: *const u32, wn: i32, maps: *mut u32, counts: *mut u32) -> i32 {
    let read = |p: *const u32, n: i32| unsafe { from_raw_parts(p, n as usize) };
    let maps = unsafe { from_raw_parts_mut(maps, vn as usize / 7 * 2) };
    let Some(k) = mesh_finish::plan(shallow != 0, read(v, vn), [read(s, sn), read(c, cn), read(w, wn)], maps) else { return 0 };
    unsafe { from_raw_parts_mut(counts, 4) }.copy_from_slice(&k);
    1
}

/// Writes both parts into arrays of exactly the planned sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_finish(shallow: i32, v: *const u32, vn: i32, s: *const u32, sn: i32, c: *const u32, cn: i32, w: *const u32, wn: i32, maps: *const u32, counts: *const u32, day_v: *mut u32, day_i: *mut u32, deep_v: *mut u32, deep_i: *mut u32) -> i32 {
    let read = |p: *const u32, n: i32| unsafe { from_raw_parts(p, n as usize) };
    let k: [u32; 4] = read(counts, 4).try_into().unwrap();
    let write = |p: *mut u32, n: usize| unsafe { from_raw_parts_mut(p, n) };
    let groups = [read(s, sn), read(c, cn), read(w, wn)];
    let vertices = [write(day_v, k[0] as usize * 7), write(deep_v, k[2] as usize * 7)];
    let indices = [write(day_i, k[1] as usize + (cn + wn) as usize), write(deep_i, k[3] as usize)];
    mesh_finish::emit(shallow != 0, read(v, vn), groups, read(maps, vn / 7 * 2), k, vertices, indices) as i32
}
