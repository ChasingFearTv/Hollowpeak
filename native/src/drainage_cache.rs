//! Bounded, demand-filled height cache. A cold flood query must not generate
//! 4096 unrelated heights. Full-block consumers complete only missing samples.
use super::{column_grid::{self, DRAIN_COUNT, DRAIN_WIDTH}, terrain_base::BaseLand};
const CAPACITY: usize = 64;
const MASK_WORDS: usize = DRAIN_COUNT / 64;
type Block = [f32; DRAIN_COUNT];
type World = (i32, usize, bool);
struct Slot {
    key: [i32; 2],
    used: u64,
    values: Box<Block>,
    valid: [u64; MASK_WORDS],
    count: usize,
}
impl Slot {
    fn new(key: [i32; 2]) -> Self {
        Self { key, used: 0, values: Box::new([0.; DRAIN_COUNT]), valid: [0; MASK_WORDS], count: 0 }
    }
    fn reset(&mut self, key: [i32; 2]) {
        self.key = key;
        self.valid.fill(0);
        self.count = 0;
    }
    fn sample(&mut self, index: usize, compute: impl FnOnce([i32; 2]) -> f32) -> f32 {
        let word = index / 64;
        let bit = 1u64 << (index % 64);
        if self.valid[word] & bit == 0 {
            self.values[index] = compute(column_grid::block_point(self.key, index));
            self.valid[word] |= bit;
            self.count += 1;
        }
        self.values[index]
    }
    fn complete(&mut self, mut compute: impl FnMut([i32; 2]) -> f32) -> &Block {
        if self.count != DRAIN_COUNT {
            // Iterate only missing bits, in the original row-major order.
            for word in 0..MASK_WORDS {
                let mut missing = !self.valid[word];
                while missing != 0 {
                    let index = word * 64 + missing.trailing_zeros() as usize;
                    self.sample(index, &mut compute);
                    missing &= missing - 1;
                }
            }
        }
        &self.values
    }
}
#[derive(Default)]
pub(super) struct HeightCache {
    world: Option<World>,
    slots: Vec<Slot>,
    last: Option<usize>,
    tick: u64,
}
impl HeightCache {
    fn slot(&mut self, world: World, key: [i32; 2]) -> &mut Slot {
        if self.world != Some(world) {
            self.world = Some(world);
            self.slots.clear();
            self.last = None;
            self.tick = 0;
        }
        if self.tick == u64::MAX {
            for slot in &mut self.slots { slot.used = 0; }
            self.tick = 0;
        }
        self.tick += 1;
        let hit = self.last.filter(|&i| self.slots[i].key == key)
            .or_else(|| self.slots.iter().position(|s| s.key == key));
        let i = if let Some(i) = hit { i } else if self.slots.len() < CAPACITY {
            self.slots.push(Slot::new(key));
            self.slots.len() - 1
        } else {
            let i = self.slots.iter().enumerate().min_by_key(|(_, s)| s.used).unwrap().0;
            self.slots[i].reset(key);
            i
        };
        self.last = Some(i);
        self.slots[i].used = self.tick;
        &mut self.slots[i]
    }
    pub(super) fn block(&mut self, land: &mut BaseLand, world: World, key: [i32; 2]) -> &Block {
        self.slot(world, key).complete(|p| column_grid::drainage_height(land, world.0, p, world.1, world.2))
    }
    pub(super) fn height(&mut self, land: &mut BaseLand, world: World, p: [i32; 2]) -> f32 {
        let width = DRAIN_WIDTH as i32;
        let key = p.map(|v| v.div_euclid(width));
        let i = p[0].rem_euclid(width) as usize + p[1].rem_euclid(width) as usize * DRAIN_WIDTH;
        self.slot(world, key).sample(i, |q| column_grid::drainage_height(land, world.0, q, world.1, world.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cold_sample_and_dense_completion_do_only_missing_work() {
        let mut slot = Slot::new([-1, -2]);
        let mut calls = 0;
        let mut compute = |p: [i32; 2]| { calls += 1; (p[0] ^ p[1]) as f32 };
        for i in [0, 63, 64, 4095, 0, 63] {
            let [x, z] = column_grid::block_point(slot.key, i);
            assert_eq!(slot.sample(i, &mut compute), (x ^ z) as f32);
        }
        assert_eq!(slot.count, 4);
        let block = slot.complete(&mut compute);
        for (i, &v) in block.iter().enumerate() {
            let [x, z] = column_grid::block_point([-1, -2], i);
            assert_eq!(v, (x ^ z) as f32);
        }
        slot.complete(&mut compute);
        assert_eq!(calls, DRAIN_COUNT);
        slot.reset([0, 0]);
        assert_eq!(slot.count, 0);
        assert_eq!(slot.sample(4095, |_| -123.), -123.);
    }
    #[test]
    fn eviction_and_world_identity() {
        let mut cache = HeightCache::default();
        let mut land = BaseLand::new(5);
        let world = (5, 0, false);
        let p = [-1, -65];
        let first = cache.height(&mut land, world, p).to_bits();
        assert_eq!(cache.slots[0].count, 1);
        for i in 1..CAPACITY {
            cache.slot(world, [i as i32, 0]).sample(4095, |_| -999.);
        }
        cache.slot(world, [100, 100]);
        assert_eq!(cache.slots.len(), CAPACITY);
        assert!(!cache.slots.iter().any(|s| s.key == [-1, -2]));
        assert_eq!(cache.height(&mut land, world, p).to_bits(), first);
        let mut expected = [0.; DRAIN_COUNT];
        column_grid::drainage_heights(&mut land, 5, [-1, -2], 1, true, &mut expected);
        assert_eq!(cache.height(&mut land, (5, 1, true), p).to_bits(), expected[DRAIN_COUNT-1].to_bits());
        assert_eq!(cache.slots.len(), 1);
        assert_eq!(cache.slots[0].count, 1);
        assert_eq!(cache.block(&mut land, (5, 1, true), [-1, -2]).map(f32::to_bits), expected.map(f32::to_bits));
    }
    #[test]
    fn sparse_then_dense_matches_original_java_blocks() {
        let mut cache = HeightCache::default();
        for line in include_str!("../tools/drainage_height_fixtures.txt").lines() {
            let mut p = line.split_whitespace();
            let seed: i32 = p.next().unwrap().parse().unwrap();
            let style: usize = p.next().unwrap().parse().unwrap();
            let frontier = p.next().unwrap() == "1";
            let key = std::array::from_fn(|_| p.next().unwrap().parse::<i32>().unwrap());
            let want = u64::from_str_radix(p.next().unwrap(), 16).unwrap();
            let world = (seed, style, frontier);
            let mut land = BaseLand::new(seed);
            for i in (0..DRAIN_COUNT).step_by(31).rev() {
                let point = column_grid::block_point(key, i);
                cache.height(&mut land, world, point);
            }
            let block = cache.block(&mut land, world, key);
            let got = block.iter().fold(0xcbf29ce484222325u64, |h,v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100000001b3));
            assert_eq!(got, want, "seed {seed}, style {style}, key {key:?}");
        }
    }
}
