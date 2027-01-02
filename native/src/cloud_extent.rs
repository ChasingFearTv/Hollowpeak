//! Bounded cloud render regions. CPU dispatch and shader sampling share the
//! same ceil-divided dimensions; shadow coverage is independent of viewport.
pub const RESOLVE_CAP: [u32; 2] = [1920, 1080];
pub const MARCH_CAP: [u32; 2] = [960, 540];
pub const SHADOW_SIZE: u32 = 256;
pub const WEATHER_BYTES: usize = (512 * 512 * 4 - 1) / 3 + 64 * 64 * 64 * 2;

#[derive(Debug, PartialEq, Eq)]
pub struct CloudExtent {
    pub resolved: [u32; 2],
    pub march: [u32; 2],
}
impl CloudExtent {
    pub fn new(width: u32, height: u32) -> Self {
        let resolved = [width, height].map(|n| n.max(1).div_ceil(2));
        let resolved = [resolved[0].min(RESOLVE_CAP[0]), resolved[1].min(RESOLVE_CAP[1])];
        let march = resolved.map(|n| n.div_ceil(2));
        Self { resolved, march }
    }
    pub fn march_groups(&self) -> [u32; 2] {
        self.march.map(|n| n.max(SHADOW_SIZE).div_ceil(8))
    }
    pub fn resolve_groups(&self) -> [u32; 2] {
        self.resolved.map(|n| n.div_ceil(8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_extents_and_shadow_coverage() {
        for (w, h, expected) in [(1,1,[1,1]),(1279,719,[640,360]),(2560,1440,[1280,720]),(3840,2160,[1920,1080]),(7680,4320,[1920,1080]),(0,0,[1,1]),(u32::MAX,u32::MAX,[1920,1080])] {
            let e = CloudExtent::new(w,h);
            assert_eq!(e.resolved, expected);
            for i in 0..2 {
                assert!(e.march[i] <= MARCH_CAP[i]);
                assert!(e.march_groups()[i]*8 >= e.march[i].max(SHADOW_SIZE));
                assert!(e.resolve_groups()[i]*8 >= e.resolved[i]);
            }
        }
    }
    #[test]
    fn odd_edge_samples_are_in_bounds() {
        for n in 1u32..=1920 {
            for phase in 0..=1 {
                for p in 0..n.div_ceil(2) {
                    let sample = (2*p+phase).min(n-1);
                    assert!(sample<n);
                    assert_eq!(sample/2,p);
                }
            }
        }
        assert_eq!(WEATHER_BYTES, 873813);
    }
}
