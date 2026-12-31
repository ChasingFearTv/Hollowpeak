#[allow(unused_imports)]
use crate::prelude::*;

/// Finished geometry for one static scene object, ready to be copied to the GPU.
#[derive(Default)]
#[repr(C)]
pub struct MeshData {
    /// Vertices, indices (solid, cut-out, water), grass tufts and leaf cards in the packed formats of MeshWriter.
    pub v: Var<Arr<i32>>,
    pub i: Var<Arr<i32>>,
    pub g: Var<Arr<i32>>,
    pub l: Var<Arr<i32>>,
    /// The same four lists outside Java's memory, used instead when it is there. They only have to last until the mesh is uploaded.
    pub raw: Var<Arr<Ints>>,
    pub nv: Var<i32>,
    pub n_solid: Var<i32>,
    pub n_cut: Var<i32>,
    pub n_water: Var<i32>,
    pub ng: Var<i32>,
    pub nl: Var<i32>,
    /// Solid triangles that no daylight reaches, such as caves, as a mesh of their own, or null. Only needed near the camera; an object made of it is drawn
    /// only when in sight and casts no sun shadow.
    pub deep: Var<Ref<MeshData>>,
    /// Is this such a part?
    pub dark: Var<bool>,
    /// Heights that everything lies between.
    pub y0: Var<f32>,
    pub y1: Var<f32>,
    /// Faces that let light through, and those of them that stand in water.
    pub glass: Var<i32>,
    pub wet_glass: Var<i32>,
    pub ref_: Var<i32>,
    pub version: Var<i32>,
    /// Optional light volume: sky << 12 | warm << 8 | cool << 4 | open.
    pub light: Var<Arr<i16>>,
}
impl rt::Obj for MeshData {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 102, name: "engine.gfx.MeshData", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.i, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.l, to);
        rt::cycles::see(&self.raw, to);
        rt::cycles::see(&self.deep, to);
        rt::cycles::see(&self.light, to);
    }
}
#[allow(dead_code)]
impl MeshData {
    pub fn new() -> Ref<MeshData> {
        let it = Ref::<MeshData>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn size(&self, k: i32) -> i32 {
        if !self.raw.peek().is_null() { self.raw.peek()[k].capacity() } else {
            (if k == 0 { self.v.get() } else if k == 1 { self.i.get() } else if k == 2 { self.g.get() } else { self.l.get() }).len()
        }
    }
}

