//! Systems of the game that used to be Java, called through src/hp/Core.java. Each one gives exactly the same result as
//! the Java it replaces: test/RustCheck.java compares them bit for bit.
//! Every pointer comes from Core.java, which passes whole Java arrays of the sizes named here.
pub mod anim;
pub mod blocks;
pub mod body;
pub mod body_api;
pub mod build;
pub mod chasms;
pub mod chunk;
pub mod cover;
pub mod craters;
pub mod creature;
pub mod cube;
pub mod drainage;
pub mod ecology;
pub mod exact;
pub mod far;
pub mod frontier;
pub mod gen_rng;
pub mod ground;
pub mod grove;
pub mod gzip;
pub mod isles;
pub mod java_random;
pub mod harm;
pub mod items;
pub mod land;
pub mod life;
pub mod life_api;
pub mod light;
pub mod mesh_detail;
pub mod mesh_finish;
pub mod mesh_stage;
pub mod mesher;
pub mod mind;
pub mod noise;
pub mod realm;
pub mod rivers;
pub mod route;
pub mod rules;
pub mod spawn;
pub mod stream;
pub mod stream_api;
pub mod terrain;
pub mod trees;
pub mod water_mesh;
pub mod waters;
pub mod world;
pub mod writer;

use build::facts::Facts;
use build::plan::Plan;
use chunk::Chunk;
use mesher::Mesher;
use noise::Noise;
use rules::Rules;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::slice::{from_raw_parts, from_raw_parts_mut};
use world::{Col, World};
use terrain::{Column, LAT, Lattice};

/// Raised whenever a function here changes its meaning. Core.java refuses any other.
#[unsafe(no_mangle)]
pub extern "C" fn hp_version() -> i32 {
    18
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

/// A world: its noise and what Java knows about its kind, see land.rs. Lives until hp_world_free. Null when the numbers make no sense.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_world(n: *const Noise, style: *const f64, numbers: i32, facts: *const u8) -> *const World {
    let (n, style, facts) = unsafe { ((*n).clone(), from_raw_parts(style, numbers as usize), from_raw_parts(facts, Facts::SIZE)) };
    catch_unwind(AssertUnwindSafe(|| Arc::into_raw(Arc::new(World::new(n, land::Style::read(style), Facts::read(facts)))))).unwrap_or(null())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_world_free(w: *const World) {
    drop(unsafe { Arc::from_raw(w) });
}

/// The land at count places (x, z), Col::OUT numbers for each. With water: rivers, lakes and banks as well. 0 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_columns(w: *const World, places: *const f64, count: i32, water: i32, out: *mut f64) -> i32 {
    let (w, places, out) = unsafe { (&*w, from_raw_parts(places, count as usize * 2), from_raw_parts_mut(out, count as usize * Col::OUT)) };
    let work = || {
        w.walk(|m| {
            let mut o = Col::DRY;
            for (at, to) in places.as_chunks::<2>().0.iter().zip(out.as_chunks_mut().0) {
                if water != 0 { w.column(m, at[0], at[1], &mut o) } else { w.land(m, at[0], at[1], &mut o) }
                *to = o.numbers();
            }
        })
    };
    i32::from(catch_unwind(AssertUnwindSafe(work)).is_ok())
}

/// The waterfalls that touch a chunk, as many as fit into out. Gives their number, or -1 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_falls(w: *const World, x0: i32, z0: i32, out: *mut f32, room: i32) -> i32 {
    let (w, out) = unsafe { (&*w, from_raw_parts_mut(out, room as usize * rivers::FALL)) };
    let work = || {
        let falls = w.walk(|m| w.falls(m, x0, z0));
        for (to, from) in out.as_chunks_mut().0.iter_mut().zip(&falls) {
            *to = *from;
        }
        falls.len() as i32
    };
    catch_unwind(AssertUnwindSafe(work)).unwrap_or(-1)
}

/// What blocks, shapes and furnishings look like: four tables of 65536 voxels, then numbers in the order of rules.rs.
/// Null when they make no sense.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rules(voxels: *const u8, numbers: *const f64, n: i32) -> *const Rules {
    let (voxels, numbers) = unsafe { (from_raw_parts(voxels, 4 * rules::VOX), from_raw_parts(numbers, n as usize)) };
    catch_unwind(|| Arc::into_raw(Arc::new(Rules::read(voxels, numbers)))).unwrap_or(null())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_rules_free(r: *const Rules) {
    drop(unsafe { Arc::from_raw(r) });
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

/// A tile of distant land, see far.rs, kept for hp_mesh_take. With single trees, or without.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_far(m: *mut Mesher, w: *const World, rules: *const Rules, x0: i32, z0: i32, step: i32, n: i32, single: i32) -> i32 {
    let (m, w, rules) = unsafe { (&mut *m, &*w, &*rules) };
    let work = || {
        let mut trees = Vec::new();
        if single != 0 {
            let c = n * step / 16;
            w.walk(|k| (0..c * c).for_each(|q| trees.extend(w.trees_for(k, ((x0 >> 4) + q % c, (z0 >> 4) + q / c)).iter())));
        }
        far::tile(w, rules, &mut m.w, x0, z0, step, n as usize, &trees);
        m.plain();
    };
    i32::from(catch_unwind(AssertUnwindSafe(work)).is_ok())
}

/// A plan as Java reads it: its numbers, see plan.rs, and its box of voxels.
pub struct Shown(Arc<Plan>, Vec<f64>);

/// Tells a world about its past, before anybody asks it for land: the chunks (x, z) changed before there were lairs, then those from
/// before the lizard folk came. bare: nothing is built at all.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_world_before(w: *const World, chunks: *const i32, old: i32, older: i32, bare: i32) {
    let (w, l) = unsafe { (&*w, from_raw_parts(chunks.cast::<(i32, i32)>(), (old + older) as usize)) };
    let (a, b) = l.split_at(old as usize);
    let _ = w.before.set((a.iter().copied().collect(), b.iter().copied().collect(), bare != 0));
}

/// Where a dungeon lies, by its kind (see World::den), or a town for kind 3: ten numbers. 0 when there is none, -1 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_site(w: *const World, kind: i32, gx: i32, gz: i32, out: *mut f64) -> i32 {
    let (w, out) = unsafe { (&*w, from_raw_parts_mut(out, 11)) };
    let work = || {
        w.walk(|m| match kind {
            3 => w.site(m, (gx, gz)).map(|s| s.numbers()),
            4 => w.ruin(m, (gx, gz)).map(|s| s.numbers()),
            0..=2 => w.den(m, kind, (gx, gz)).map(|s| s.numbers()),
            _ => w.den(m, kind - 2, (gx, gz)).map(|s| s.numbers()),
        })
    };
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(Some(n)) => {
            out[..n.len()].copy_from_slice(&n);
            1
        }
        Ok(None) => 0,
        Err(_) => -1,
    }
}

/// Where a new hero starts, see spawn.rs: four numbers. 0 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_spawn(w: *const World, north: i32, out: *mut f64) -> i32 {
    let (w, out) = unsafe { (&*w, from_raw_parts_mut(out, 4)) };
    i32::from(catch_unwind(AssertUnwindSafe(|| out.copy_from_slice(&w.walk(|m| w.spawn(m, north != 0))))).is_ok())
}

/// What stands in a cell, by the numbers of Gen.FC. Null when there is nothing; size[0] is -1 when it cannot be done, otherwise
/// how many numbers and voxels there are. Lives until hp_plan_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_plan(w: *const World, t: i32, gx: i32, gz: i32, size: *mut i32) -> *mut Shown {
    let (w, size) = unsafe { (&*w, from_raw_parts_mut(size, 2)) };
    let Ok(plan) = catch_unwind(AssertUnwindSafe(|| w.walk(|m| w.plan(m, t, (gx, gz))))) else {
        size[0] = -1;
        return null_mut();
    };
    let Some(plan) = plan else {
        size[0] = 0;
        return null_mut();
    };
    let numbers = plan.numbers();
    (size[0], size[1]) = (numbers.len() as i32, plan.vol.as_ref().map_or(0, |v| v.v.len() as i32));
    Box::into_raw(Box::new(Shown(plan, numbers)))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_plan_take(p: *const Shown, numbers: *mut f64, v: *mut u16, r: *mut i8) {
    let p = unsafe { &*p };
    unsafe { from_raw_parts_mut(numbers, p.1.len()) }.copy_from_slice(&p.1);
    if let Some(b) = &p.0.vol {
        unsafe { from_raw_parts_mut(v, b.v.len()) }.copy_from_slice(&b.v);
        unsafe { from_raw_parts_mut(r, b.r.len()) }.copy_from_slice(&b.r);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_plan_free(p: *mut Shown) {
    drop(unsafe { Box::from_raw(p) });
}

/// The puzzle of a deep place of realm/: what a use (act, or -1 for none) makes of its state, see Vault::turn. The state may be empty, which is
/// how it stands at first. Gives how many numbers there are; when that is more than fit, nothing was written. -1 when there is no puzzle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_turn(w: *const World, t: i32, gx: i32, gz: i32, state: *const u8, len: i32, act: i32, out: *mut f64, room: i32) -> i32 {
    let (w, state, out) = unsafe { (&*w, from_raw_parts(state, len as usize), from_raw_parts_mut(out, room as usize)) };
    let work = || {
        let plan = w.walk(|m| w.plan(m, t, (gx, gz)))?;
        let build::plan::About::Vault(v) = &plan.about else { return None };
        Some(v.turn(state, act))
    };
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(Some(n)) => {
            if n.len() <= out.len() {
                out[..n.len()].copy_from_slice(&n);
            }
            n.len() as i32
        }
        _ => -1,
    }
}

/// Fills chunks for one thread at a time. Lives until hp_chunk_free.
#[unsafe(no_mangle)]
pub extern "C" fn hp_chunk() -> *mut Chunk {
    Box::into_raw(Box::new(Chunk::new()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_chunk_free(c: *mut Chunk) {
    drop(unsafe { Box::from_raw(c) });
}

/// Fills a chunk: ground, buildings, then everything that grows. Gives the numbers of its waterfalls and of the people who live there.
/// 0 when it cannot be done.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_chunk_fill(c: *mut Chunk, w: *const World, rules: *const Rules, cx: i32, cz: i32, cubic: i32, counts: *mut i32) -> i32 {
    let (c, w, rules, counts) = unsafe { (&mut *c, &*w, &*rules, from_raw_parts_mut(counts, 2)) };
    let work = || {
        w.walk(|m| {
            c.ground(w, m, rules, cx, cz, cubic != 0);
            c.build(w, m);
            c.grow(w, m);
        });
        counts.copy_from_slice(&[c.falls.len() as i32, c.folk.len() as i32]);
    };
    i32::from(catch_unwind(AssertUnwindSafe(work)).is_ok())
}

/// Copies the blocks, their density and the people.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_chunk_blocks(c: *const Chunk, t: *mut u16, d: *mut i8, folk: *mut i32) {
    let c = unsafe { &*c };
    unsafe {
        from_raw_parts_mut(t, c.t.len()).copy_from_slice(&c.t);
        from_raw_parts_mut(d, c.d.len()).copy_from_slice(&c.d);
        from_raw_parts_mut(folk, c.folk.len() * build::plan::FOLK).copy_from_slice(c.folk.as_flattened());
    }
}

/// Copies what belongs to the columns of the finished chunk, and its waterfalls.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_chunk_columns(c: *const Chunk, tint: *mut u8, map: *mut u8, bio: *mut u8, level: *mut i16, fx: *mut i8, fz: *mut i8, foam: *mut u8, falls: *mut f32) {
    fn copy<T: Copy>(from: &[T], to: *mut T) {
        unsafe { from_raw_parts_mut(to, from.len()) }.copy_from_slice(from);
    }
    let c = unsafe { &*c };
    copy(&c.tint, tint);
    copy(&c.map, map);
    copy(&c.bio, bio);
    copy(&c.level, level);
    copy(&c.flow[0], fx);
    copy(&c.flow[1], fz);
    copy(&c.foam, foam);
    copy(c.falls.as_flattened(), falls);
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

/// Copies the finished lists into arrays of exactly those lengths, and the light of the chunk's own blocks unless light is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hp_mesh_take(m: *const Mesher, day_v: *mut u32, day_i: *mut u32, deep_v: *mut u32, deep_i: *mut u32, grass: *mut u32, leaves: *mut u32, light: *mut u16) {
    let d = unsafe { &(*m).done };
    for (from, to) in [(&d.day[0], day_v), (&d.day[1], day_i), (&d.deep[0], deep_v), (&d.deep[1], deep_i), (&d.grass, grass), (&d.leaves, leaves)] {
        unsafe { from_raw_parts_mut(to, from.len()) }.copy_from_slice(from);
    }
    if light.is_null() {
        return;
    }
    let light = unsafe { from_raw_parts_mut(light, mesh_stage::LIGHT) };
    for (to, from) in light.chunks_exact_mut(mesh_stage::H).zip(d.light.chunks_exact(d.lid)) {
        to[..d.lid].copy_from_slice(from);
        to[d.lid..].fill(mesh_stage::OPEN);
    }
}
