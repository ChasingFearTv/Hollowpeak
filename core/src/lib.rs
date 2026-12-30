//! Systems of the game that used to be Java, called through src/hp/Core.java. Each one gives exactly the same result as
//! the Java it replaces: test/RustCheck.java compares them bit for bit.
//! Every pointer comes from Core.java, which passes whole Java arrays of the sizes named here.
mod cube;
mod exact;
mod gen_rng;
mod ground;
mod land;
mod light;
mod mesh_detail;
mod mesh_finish;
mod mesh_stage;
mod mesher;
mod noise;
mod rules;
mod terrain;
mod water_mesh;
mod writer;

use mesher::Mesher;
use noise::Noise;
use rules::Rules;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null_mut;
use std::slice::{from_raw_parts, from_raw_parts_mut};
use terrain::{Column, LAT, Lattice};

/// Raised whenever a function here changes its meaning. Core.java refuses any other.
#[unsafe(no_mangle)]
pub extern "C" fn hp_version() -> i32 {
    6
}

/// The tables of a world's noise. Lives until hp_noise_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_noise(p: *const i32, gx: *const f64, gy: *const f64, g3: *const i32, mix: i32) -> *mut Noise {
    let n = unsafe { Noise::new(from_raw_parts(p, 512), from_raw_parts(gx, 256), from_raw_parts(gy, 256), from_raw_parts(g3, 768), mix) };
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

/// The land without fresh water at count places, see land.rs. cells: first square and size (i, j, w, h) of the continents, then of the
/// islands; both follow each other in `planet`. 0 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_land(n: *const Noise, style: *const f64, numbers: i32, cells: *const i32, planet: *const f64, places: *const f64, count: i32, out: *mut f64) -> i32 {
    let (style, c) = unsafe { (from_raw_parts(style, numbers as usize), from_raw_parts(cells, 8)) };
    let (masses, isles) = ((c[2] * c[3]) as usize, (c[6] * c[7]) as usize);
    let (planet, places, out) = unsafe { (from_raw_parts(planet, masses * 6 + isles * 3), from_raw_parts(places, count as usize * land::IN), from_raw_parts_mut(out, count as usize * land::OUT)) };
    let work = AssertUnwindSafe(|| {
        let (m, i) = planet.split_at(masses * 6);
        let world = land::World {
            n: unsafe { &*n },
            style: land::Style::read(style),
            masses: land::Cells { i: c[0], j: c[1], w: c[2], cells: m.as_chunks().0 },
            isles: land::Cells { i: c[4], j: c[5], w: c[6], cells: i.as_chunks().0 },
        };
        for (at, o) in places.as_chunks().0.iter().zip(out.as_chunks_mut().0) {
            world.land(at, o);
        }
    });
    i32::from(catch_unwind(work).is_ok())
}

/// What blocks, shapes and furnishings look like: four tables of 65536 voxels, then numbers in the order of rules.rs.
/// Null when they make no sense.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rules(voxels: *const u8, numbers: *const f64, n: i32) -> *mut Rules {
    let (voxels, numbers) = unsafe { (from_raw_parts(voxels, 4 * rules::VOX), from_raw_parts(numbers, n as usize)) };
    catch_unwind(|| Box::into_raw(Box::new(Rules::read(voxels, numbers)))).unwrap_or(null_mut())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rules_free(r: *mut Rules) {
    drop(unsafe { Box::from_raw(r) });
}

/// Builds meshes for one thread at a time. Lives until hp_mesher_free.
#[unsafe(no_mangle)]
pub extern "C" fn hp_mesher() -> *mut Mesher {
    Box::into_raw(Box::new(Mesher::new()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesher_free(m: *mut Mesher) {
    drop(unsafe { Box::from_raw(m) });
}

/// Looks how high one of the nine chunks is. After hp_mesh_start, and for all of them before hp_mesh_tile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_cover(m: *mut Mesher, blocks: *const u16, level: *const i16) {
    unsafe { (*m).cover(from_raw_parts(blocks, mesh_stage::LIGHT), from_raw_parts(level, 32 * 32)) }
}

/// Copies chunk k of the nine that a mesh is made from; 4 is the one in the middle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_tile(m: *mut Mesher, k: i32, blocks: *const u16, density: *const i8, tint: *const u8, level: *const i16, fx: *const i8, fz: *const i8, foam: *const u8) -> i32 {
    const COLS: usize = 32 * 32;
    unsafe {
        let flow = [from_raw_parts(fx, COLS), from_raw_parts(fz, COLS)];
        (*m).tile(k as usize, from_raw_parts(blocks, mesh_stage::LIGHT), from_raw_parts(density, mesh_stage::LIGHT), from_raw_parts(tint, COLS * 3), from_raw_parts(level, COLS), flow, from_raw_parts(foam, COLS)) as i32
    }
}

/// The regions and waterfalls of the chunk in the middle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_start(m: *mut Mesher, bio: *const u8, falls: *const f32, n: i32) {
    unsafe { (*m).start(from_raw_parts(bio, 32 * 32), from_raw_parts(falls, n as usize)) }
}

/// Builds the mesh and keeps it for hp_mesh_take. This is the long part and touches nothing of Java's, so it is called the
/// ordinary way and other threads need not wait for it. 0 when it failed: Java then does the work itself.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh(m: *mut Mesher, rules: *const Rules, noise: *const Noise, cx: i32, cz: i32, cubic: i32, deep: i32) -> i32 {
    let (m, rules, noise) = unsafe { (&mut *m, &*rules, &*noise) };
    catch_unwind(AssertUnwindSafe(|| m.mesh(rules, noise, cx, cz, cubic != 0, deep != 0))).unwrap_or(false) as i32
}

/// Lengths of the six lists, then the ten counts of mesher.rs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_sizes(m: *const Mesher, out: *mut i32) {
    let d = unsafe { &(*m).done };
    let out = unsafe { from_raw_parts_mut(out, 16) };
    let lists = [&d.day[0], &d.day[1], &d.deep[0], &d.deep[1], &d.grass, &d.leaves];
    out[..6].copy_from_slice(&lists.map(|l| l.len() as i32));
    out[6..].copy_from_slice(&d.counts);
}

/// Copies the finished lists into arrays of exactly those lengths, and the light of the chunk's own blocks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_take(m: *const Mesher, day_v: *mut u32, day_i: *mut u32, deep_v: *mut u32, deep_i: *mut u32, grass: *mut u32, leaves: *mut u32, light: *mut u16) {
    let d = unsafe { &(*m).done };
    for (from, to) in [(&d.day[0], day_v), (&d.day[1], day_i), (&d.deep[0], deep_v), (&d.deep[1], deep_i), (&d.grass, grass), (&d.leaves, leaves)] {
        unsafe { from_raw_parts_mut(to, from.len()) }.copy_from_slice(from);
    }
    let light = unsafe { from_raw_parts_mut(light, mesh_stage::LIGHT) };
    for (to, from) in light.chunks_exact_mut(mesh_stage::H).zip(d.light.chunks_exact(d.lid)) {
        to[..d.lid].copy_from_slice(from);
        to[d.lid..].fill(mesh_stage::OPEN);
    }
}
