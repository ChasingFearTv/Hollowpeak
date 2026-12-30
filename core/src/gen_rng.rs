//! From ItzAngel90's native port of the game. Noise.Rng.
pub(crate) struct Rng(pub(crate) u32);
impl Rng {
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.
    }
    pub(crate) fn index(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}
