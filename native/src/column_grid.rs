//! Prepared climate and river windows, independent of JVM and GPU.
//! Java still owns discovery and ordering of canonical river tiles, sites and islands.
use super::{noise::Noise, river::{self, Segment}, terrain_base::BaseLand, world_hash::hash};

pub(super) const WIDTH: usize = 34;
pub(super) const COUNT: usize = WIDTH * WIDTH;

pub(super) fn point(origin: [i32; 2], index: usize) -> [f64; 2] {
    debug_assert!(index < COUNT);
    [f64::from(origin[0].wrapping_add((index % WIDTH) as i32).wrapping_sub(1)) + 0.5,
     f64::from(origin[1].wrapping_add((index / WIDTH) as i32).wrapping_sub(1)) + 0.5]
}

/// Full padded window in original row-major order. Scratch belongs to caller.
pub(super) fn base(land: &mut BaseLand, origin: [i32; 2], style: usize, frontier: i32,
                   out: &mut [[f64; 14]; COUNT]) {
    for (i, row) in out.iter_mut().enumerate() {
        let [x, z] = point(origin, i);
        *row = land.land(x, z, style, frontier != 0);
        if frontier == 2 { row[12] = land.trees; }
    }
}

/// One row segment using the original ordered river tile. Dry ocean columns
/// must not be shaped, even if they share a tile with a wet land column.
pub(super) fn rivers(n: &Noise, origin: [i32; 2], start: usize, rows: &[[f64; 14]],
                     tile: &[Segment], out: &mut [[f64; 10]]) {
    debug_assert_eq!(rows.len(), out.len());
    debug_assert!(start < COUNT && rows.len() <= WIDTH - start % WIDTH);
    for (i, (row, result)) in rows.iter().zip(out).enumerate() {
        let [x,z] = point(origin, start + i);
        *result = if row[7] > 0.02 && !tile.is_empty() {
            river::shape(n, x, z, row[0], row[1], row[8], tile)
        } else {
            [row[0], row[8], -1., 99., 0., 0., 0., 0., 0., 0.]
        };
    }
}

/// Canonical Rivers.height cache block. Java's grid point jitter and narrowing
/// to float are preserved; the caller owns the cache and its eviction policy.
pub(super) fn drainage_point(seed:i32, p:[i32;2]) -> [f64;2] {
    [(f64::from(p[0]) + (hash(seed,p[0],p[1],801)-0.5)*0.7)*24.,
     (f64::from(p[1]) + (hash(seed,p[0],p[1],802)-0.5)*0.7)*24.]
}
pub(super) const DRAIN_WIDTH: usize = 64;
pub(super) const DRAIN_COUNT: usize = DRAIN_WIDTH * DRAIN_WIDTH;
#[cfg(test)]
pub(super) fn drainage_heights(land: &mut BaseLand, seed: i32, block: [i32;2],
                               style: usize, frontier: bool, out: &mut [f32; DRAIN_COUNT]) {
    for (q, value) in out.iter_mut().enumerate() {
        *value = drainage_height(land, seed, block_point(block, q), style, frontier);
    }
}

/// Canonical wrapping grid address, shared by dense and demand-filled caches.
pub(super) fn block_point(block: [i32; 2], q: usize) -> [i32; 2] {
    debug_assert!(q < DRAIN_COUNT);
    [block[0].wrapping_mul(DRAIN_WIDTH as i32).wrapping_add((q % DRAIN_WIDTH) as i32),
     block[1].wrapping_mul(DRAIN_WIDTH as i32).wrapping_add((q / DRAIN_WIDTH) as i32)]
}
pub(super) fn drainage_height(land: &mut BaseLand, seed: i32, point: [i32; 2],
                               style: usize, frontier: bool) -> f32 {
    let [x, z] = drainage_point(seed, point);
    land.land(x, z, style, frontier)[0] as f32
}
