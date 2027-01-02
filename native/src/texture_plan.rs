//! HPM3 mip residency policy. Source bytes and logical material IDs never change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MipPlan {
    pub edge: u32,
    pub levels: u32,
    pub skipped_bytes: u64,
    pub resident_bytes: u64,
}
impl MipPlan {
    pub fn new(source_edge: u32, skip: u32) -> Option<Self> {
        if !source_edge.is_power_of_two() || source_edge > 16384 || skip > source_edge.ilog2() {
            return None;
        }
        let levels = source_edge.ilog2() + 1 - skip;
        let edge = source_edge >> skip;
        // A complete RGBA8 power-of-two chain includes its 1x1 level.
        let chain = |n: u32| (u64::from(n) * u64::from(n) * 4 - 1) / 3 * 4;
        let resident_bytes = chain(edge);
        Some(Self { edge, levels, skipped_bytes: chain(source_edge) - resident_bytes, resident_bytes })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_chains_and_offsets() {
        for exponent in 0..=14 {
            let edge = 1u32 << exponent;
            for skip in 0..=exponent {
                let p = MipPlan::new(edge, skip).unwrap();
                let bytes = |level| 4 * u64::from(edge >> level).pow(2);
                assert_eq!(p.skipped_bytes, (0..skip).map(bytes).sum::<u64>());
                assert_eq!(p.resident_bytes, (skip..=exponent).map(bytes).sum::<u64>());
                assert_eq!(p.levels, exponent + 1 - skip);
            }
        }
        assert_eq!(MipPlan::new(512, 0).unwrap().resident_bytes, 1398100);
        assert_eq!(MipPlan::new(1024, 0).unwrap().resident_bytes, 5592404);
        assert!(MipPlan::new(0, 0).is_none());
        assert!(MipPlan::new(3, 0).is_none());
        assert!(MipPlan::new(512, 10).is_none());
    }
}
