//! Read-only spatial queries used by character motion. The static voxel world
//! is the first provider, not a requirement of the controller. Static dispatch
//! keeps the hot path allocation-free. Dynamic bodies are not implemented yet.
use crate::{smooth_contact::Contact, world::{World, key}};
use glam::{DVec3, Vec3};

pub(crate) trait MotionScene {
    fn body_blocked(&self, lo: DVec3, hi: DVec3) -> bool;
    fn sweep_body(&self, lo: DVec3, hi: DVec3, axis: usize, delta: f64) -> f64;
    fn smooth_body_clear(&self, feet: DVec3, width: f64, height: f64) -> bool;
    fn smooth_contact(&self, center: DVec3, radius: f64) -> Option<Contact>;
    fn has_smooth_terrain(&self) -> bool;
    fn terraced(&self, lo: DVec3, hi: DVec3) -> bool;
    fn loaded_at(&self, point: Vec3) -> bool;
    fn water_at_point(&self, point: Vec3) -> bool;
    fn floor_surface(&self, point: Vec3, depth: i32) -> Option<Vec3>;
    fn solid_at(&self, point: DVec3) -> bool;
}

impl MotionScene for World {
    #[inline]
    fn body_blocked(&self, lo: DVec3, hi: DVec3) -> bool { World::body_blocked(self, lo, hi) }
    #[inline]
    fn sweep_body(&self, lo: DVec3, hi: DVec3, axis: usize, delta: f64) -> f64 {
        World::sweep_body(self, lo, hi, axis, delta)
    }
    #[inline]
    fn smooth_body_clear(&self, feet: DVec3, width: f64, height: f64) -> bool {
        World::smooth_body_clear(self, feet, width, height)
    }
    #[inline]
    fn smooth_contact(&self, center: DVec3, radius: f64) -> Option<Contact> {
        World::smooth_contact(self, center, radius)
    }
    #[inline]
    fn has_smooth_terrain(&self) -> bool { World::has_smooth_terrain(self) }
    #[inline]
    fn terraced(&self, lo: DVec3, hi: DVec3) -> bool { World::terraced(self, lo, hi) }
    #[inline]
    fn loaded_at(&self, point: Vec3) -> bool {
        point.is_finite() && self.chunks.contains_key(&key(point.floor().as_ivec3()))
    }
    #[inline]
    fn water_at_point(&self, point: Vec3) -> bool { World::water_at_point(self, point) }
    #[inline]
    fn solid_at(&self, point: DVec3) -> bool { World::solid_at(self, point) }
    #[inline]
    fn floor_surface(&self, point: Vec3, depth: i32) -> Option<Vec3> {
        World::floor_surface(self, point, depth)
    }
}
