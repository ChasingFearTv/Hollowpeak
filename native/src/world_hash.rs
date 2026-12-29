//! Original hp.Noise.hash: Java's signed ints wrap, then shift logically.
/// Shared by terrain generation and plant selection; no RNG state or allocation.
pub(crate) fn hash(seed: i32, a: i32, b: i32, c: i32) -> f64 {
    let mix = ((seed as u32) ^ 0x5bd1e995).wrapping_mul(1540483477);
    let mut h = (a as u32).wrapping_mul(374761393)
        ^ (b as u32).wrapping_mul(668265263)
        ^ (c as u32).wrapping_mul(1274126177)
        ^ mix;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    f64::from(h) / 4294967296.0
}
