//! java.util.Random, for what used to be drawn with it.
pub struct Random(u64);

impl Random {
    pub fn new(seed: i64) -> Random {
        Random((seed as u64 ^ 0x5DEECE66D) & ((1 << 48) - 1))
    }
    fn bits(&mut self, n: u32) -> i32 {
        self.0 = self.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB) & ((1 << 48) - 1);
        (self.0 >> (48 - n)) as i64 as i32
    }
    /// nextInt(n)
    pub fn index(&mut self, n: i32) -> i32 {
        assert!(n > 0);
        let mut r = self.bits(31);
        let m = n - 1;
        if n & m == 0 {
            return ((n as i64 * r as i64) >> 31) as i32;
        }
        loop {
            let u = r;
            r = u % n;
            if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                return r;
            }
            r = self.bits(31);
        }
    }
    /// nextDouble()
    pub fn next(&mut self) -> f64 {
        let high = (self.bits(26) as i64) << 27;
        (high + self.bits(27) as i64) as f64 * (1. / (1u64 << 53) as f64)
    }
    /// nextInt()
    pub fn int(&mut self) -> i32 {
        self.bits(32)
    }
    /// Collections.shuffle
    pub fn shuffle<T>(&mut self, l: &mut [T]) {
        for i in (2..=l.len()).rev() {
            l.swap(i - 1, self.index(i as i32) as usize);
        }
    }
    /// nextBoolean()
    pub fn yes(&mut self) -> bool {
        self.bits(1) != 0
    }
}
