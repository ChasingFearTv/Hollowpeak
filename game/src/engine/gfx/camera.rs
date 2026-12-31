#[allow(unused_imports)]
use crate::prelude::*;

/// View position in world units and angles in radians. Yaw 0 looks towards -z; turning right and looking up are positive.
#[derive(Default)]
#[repr(C)]
pub struct Camera {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub yaw: Var<f64>,
    pub pitch: Var<f64>,
    pub roll: Var<f64>,
    pub fov: Var<f64>,
}
impl rt::Obj for Camera {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 93, name: "engine.gfx.Camera", above: &[] };
}
#[allow(dead_code)]
impl Camera {
    pub fn new() -> Ref<Camera> {
        let it = Ref::<Camera>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.y.set(80.);
        self.fov.set((68. * 0.017453292519943295));
    }
    pub fn fx(&self) -> f64 { self.yaw.get().sin() * self.pitch.get().cos() }
    pub fn fy(&self) -> f64 { self.pitch.get().sin() }
    pub fn fz(&self) -> f64 { -self.yaw.get().cos() * self.pitch.get().cos() }
}

