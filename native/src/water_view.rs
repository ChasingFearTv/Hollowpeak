//! Shared fallback medium query for camera, movement and breath. The wire carries
//! voxel IDs but not exact natural surface heights; use Space.medium's 0.88
//! fallback until the producer supplies column water levels.
pub(crate) fn submerged(water: bool, above_water: bool, fraction: f32) -> bool {
    water && fraction.is_finite() && (0.0..1.0).contains(&fraction)
        && (above_water || fraction <= 0.88)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_camera_uses_top_surface_and_rejects_bad_coordinates() {
        for i in 0..1000 {
            let y = i as f32 / 1000.;
            assert_eq!(submerged(true, false, y), y <= 0.88);
            assert!(submerged(true, true, y));
            assert!(!submerged(false, true, y));
        }
        for y in [f32::NAN, f32::INFINITY, -0.1, 1.] {
            assert!(!submerged(true, true, y));
        }
    }
}
