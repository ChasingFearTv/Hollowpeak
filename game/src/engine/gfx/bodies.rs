#[allow(unused_imports)]
use crate::prelude::*;

/// Skinned meshes: characters, creatures, tools, dropped items. Each draw() adds one instance for this frame.
#[derive(Default)]
#[repr(C)]
pub struct Bodies {
    pub verts: Var<i32>,
    pub index: Var<i32>,
    pub nv: Var<i32>,
    pub ni: Var<i32>,
    pub max_v: Var<i32>,
    pub max_i: Var<i32>,
    pub inst: Fin<Ref<gpu::Stream>>,
    pub bone: Fin<Ref<gpu::Stream>>,
    pub cmd: Fin<Ref<gpu::Stream>>,
    pub ib: Var<Buf>,
    pub bb: Var<Buf>,
    pub n: Var<i32>,
    pub nb: Var<i32>,
    pub order: Fin<List<Ref<Mesh>>>,
    pub spheres: Fin<List<Arr<f32>>>,
    pub from: Fin<Arr<i32>>,
    pub many: Fin<Arr<i32>>,
    pub at: Fin<Arr<f32>>,
    /// Added to everything drawn from now on: things only the shadows see, or that cast none.
    pub pass: Var<i32>,
    /// Shape of the head of everything drawn from now on (sixty numbers of six bits, see head.glsl) and 1 + the face set it is measured in, 0 for none.
    pub head: Fin<Arr<i32>>,
    pub head_set: Var<i32>,
    pub full: Var<bool>,
}
impl rt::Obj for Bodies {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 91, name: "engine.gfx.Bodies", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.inst, to);
        rt::cycles::see(&self.bone, to);
        rt::cycles::see(&self.cmd, to);
        rt::cycles::see(&self.ib, to);
        rt::cycles::see(&self.bb, to);
        rt::cycles::see(&self.order, to);
        rt::cycles::see(&self.spheres, to);
        rt::cycles::see(&self.from, to);
        rt::cycles::see(&self.many, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.head, to);
    }
}
#[allow(dead_code)]
impl Bodies {
    pub const VERT: i32 = 9;
    /// Every pass draws only what it can see: 0 is the picture, 1 to 3 are the shadow maps.
    pub const PASSES: i32 = 4;
    pub const HEART: f32 = 0.9;
    pub const NO_SHADOW: i32 = 1_i32 << 16;
    pub const ONLY_SHADOW: i32 = 1_i32 << 17;
    pub fn new() -> Ref<Bodies> {
        let it = Ref::<Bodies>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.max_v.set(3000000);
        self.max_i.set(9000000);
        Fin::init(&self.inst, gpu::Stream::new((160 * 8192) as i64));
        Fin::init(&self.bone, gpu::Stream::new(48 * 160000));
        Fin::init(&self.cmd, gpu::Stream::new((20 * 8192 * Bodies::PASSES) as i64));
        Fin::init(&self.order, List::new());
        Fin::init(&self.spheres, List::new());
        Fin::init(&self.from, Arr::<i32>::new(Bodies::PASSES));
        Fin::init(&self.many, Arr::<i32>::new(Bodies::PASSES));
        Fin::init(&self.at, Arr::<f32>::new(4 * 8192));
        Fin::init(&self.head, Arr::<i32>::new(12));
        self.verts.set(Gpu::local(self.max_v.get() as i64 * 36));
        self.index.set(Gpu::local(self.max_i.get() as i64 * 4));
        self.ib.set(self.inst.next());
        self.bb.set(self.bone.next());
    }
    pub fn grown(b: i32, used: i64, size: i64) -> i32 {
        let n: i32 = Gpu::local(size);
        Gl::gl_copy_named_buffer_sub_data(b, n, 0, 0, used);
        Gl::gl_delete_buffers(b);
        n
    }
    pub fn upload(&self, m: &Ref<Mesh>) -> bool {
        if m.ready.get() { return true; }
        if self.nv.get() + m.v.peek().len() / Bodies::VERT > self.max_v.get() || self.ni.get() + m.i.peek().len() > self.max_i.get() {
            let v: i32 = max(self.max_v.get(), min(24000000, max(self.max_v.get() * 3 / 2, self.nv.get() + m.v.peek().len() / Bodies::VERT)));
            let i: i32 = max(self.max_i.get(), min(72000000, max(self.max_i.get() * 3 / 2, self.ni.get() + m.i.peek().len())));
            if self.nv.get() + m.v.peek().len() / Bodies::VERT > v || self.ni.get() + m.i.peek().len() > i {
                if !self.full.get() { Log::error(&s!("skinned mesh memory is full"), &Ex::NULL); }
                self.full.set(true);
                return false;
            }
            self.verts.set(Bodies::grown(self.verts.get(), self.nv.get() as i64 * 36, v as i64 * 36));
            self.index.set(Bodies::grown(self.index.get(), self.ni.get() as i64 * 4, i as i64 * 4));
            self.max_v.set(v);
            self.max_i.set(i);
        }
        let mut far: f32 = 0.;
        {
            let mut i: i32 = 0;
            while i < m.v.peek().len() {
                let a: f32 = f32::from_bits(m.v.peek()[i] as u32);
                let b: f32 = f32::from_bits(m.v.peek()[i + 1] as u32) - Bodies::HEART;
                let c: f32 = f32::from_bits(m.v.peek()[i + 2] as u32);
                far = max(far, a * a + b * b + c * c);
                i += Bodies::VERT;
            }
        }
        m.reach.set((far as f64).sqrt() as f32);
        m.base.set(self.nv.get());
        m.first.set(self.ni.get());
        m.count.set(m.i.peek().len());
        Gpu::put(self.verts.get(), self.nv.get() as i64 * 36, m.v.peek());
        Gpu::put(self.index.get(), self.ni.get() as i64 * 4, m.i.peek());
        self.nv.add(m.v.peek().len() / Bodies::VERT);
        self.ni.add(m.i.peek().len());
        m.v.set(m.i.put(Arr::NULL));
        m.ready.set(true);
        true
    }
    /// Bones hold 12 floats each (3 rows of a 3x4 matrix) taking rest-pose positions to camera-relative ones. fx: hurt flash, dissolve, extra glow, fixed
    /// light or -1.
    pub fn draw(&self, m: &Ref<Mesh>, bones: &Arr<f32>, mask: i32, cuts: i32, face: i32, tint_a: i32, tint_b: i32, hurt: f32, dissolve: f32, glow: f32,
        light: f32) -> bool {
        self.draw_15(m, bones, mask, cuts, face, &Arr::NULL, tint_a, tint_b, 0, hurt, dissolve, glow, light, 0, 0)
    }
    /// Also with a third tint, a bit mask of zones to leave out (see Sculpt.zone), and marks: patterns painted on skin in the third colour. face is 0 for
    /// things without a face, otherwise 1 + the face set in Renderer.faceRects; look then holds four numbers of expression (Face.pack) and four of appearance
    /// (Face.look).
    pub fn draw_15(&self, m: &Ref<Mesh>, bones: &Arr<f32>, mask: i32, cuts: i32, face: i32, look: &Arr<i32>, tint_a: i32, tint_b: i32, tint_c: i32, hurt: f32,
        dissolve: f32, glow: f32, light: f32, hide: i32, marks: i32) -> bool {
        if self.n.get() >= 8192 || self.nb.get() + m.bones.get() > 160000 || !self.upload(m) { return false; }
        Floats::of(self.bb.peek()).write_part(bones, 0, m.bones.get() * 12);
        self.bb.peek().set_position(self.bb.peek().position() + m.bones.get() * 48);
        for k in 0..3 { self.at.set(self.n.get() * 4 + k, bones[k * 4 + 1] * Bodies::HEART + bones[k * 4 + 3]); }
        self.at.set(self.n.get() * 4 + 3, ((bones[0] * bones[0] + bones[4] * bones[4] + bones[8] * bones[8]) as f64).sqrt() as f32 * m.reach.get() * 1.5
            + 0.25);
        self.ib.peek().put_int(self.nb.get()).put_int(mask).put_int(cuts).put_int(if look.is_null() { 0 } else { face });
        self.tint(tint_a);
        self.tint(tint_b);
        self.ib.peek().put_float(hurt).put_float(dissolve).put_float(glow).put_float(light);
        self.ib.peek().put_int(m.base.get()).put_int(marks).put_int(tint_c).put_int(hide | self.pass.get() | self.head_set.get() << 18);
        for i in 0..8 { self.ib.peek().put_int(if look.is_null() { 0 } else { look[i] }); }
        for i in 0..12 { self.ib.peek().put_int(if self.head_set.get() == 0 { 0 } else { self.head[i] }); }
        self.order.add(m.clone());
        self.nb.add(m.bones.get());
        self.n.add(1);
        true
    }
    /// Light along the edges of precious things for the marks of draw(): strength 0 to 4 and its colour.
    pub fn aura(strength: i32, rgb: i32) -> i32 {
        if strength <= 0 { 0 } else { min(4, strength) << 8 | (rgb >> 17 & 127) << 25 | (rgb >> 9 & 127) << 18 | (rgb >> 1 & 127) << 11 }
    }
    pub fn tint(&self, c: i32) {
        self.ib.peek().put_float((c >> 16 & 255) as f32 / 255.).put_float((c >> 8 & 255) as f32 / 255.).put_float((c & 255) as f32 / 255.).put_float((if (c as u32 >> 24) as i32 == 0xfe { 2 } else { 1 }) as f32);
        // 2: a painted thing only leans towards this colour
    }
    pub fn prepare(&self) { self.prepare_2(&Arr::NULL, &Arr::NULL); }
    /// Lists what every pass draws. view: from camera-relative places to the screen; shade: to the square 0 to 1 of each shadow map.
    pub fn prepare_2(&self, view: &Arr<f32>, shade: &Arr<Arr<f32>>) {
        let c: Buf = self.cmd.next();
        let all: Arr<Ref<Mesh>> = self.order.to_arr();
        let mut total: i32 = 0;
        for p in 0..Bodies::PASSES {
            self.from.set(p, total);
            if p > 0 && shade.is_null() {
                self.many.set(p, 0);
                continue;
            }
            {
                let mut i: i32 = 0;
                while i < self.n.get() {
                    'c1: {
                        let mut m: Ref<Mesh> = all[i].clone();
                        let x: f32 = self.at[i * 4];
                        let y: f32 = self.at[i * 4 + 1];
                        let z: f32 = self.at[i * 4 + 2];
                        let r: f32 = self.at[i * 4 + 3];
                        if p == 0 {
                            if !view.is_null() && Bodies::hidden(view, x, y, z, r) { break 'c1; }
                        } else {
                            let s: Arr<f32> = shade[p - 1].clone();
                            let e: f32 = ((s[0] * s[0] + s[4] * s[4] + s[8] * s[8]) as f64).sqrt() as f32 * r;
                            let u: f32 = s[0] * x + s[4] * y + s[8] * z + s[12];
                            let v: f32 = s[1] * x + s[5] * y + s[9] * z + s[13];
                            if u < -e || u > 1. + e || v < -e || v > 1. + e || p > 1 && e < 0.0016 { break 'c1; }
                            if !m.lite.peek().is_null() && (p > 1 || x * x + y * y + z * z > 49.) && self.upload(m.lite.peek()) { m = m.lite.get(); }
                        }
                        c.put_int(m.count.get()).put_int(1).put_int(m.first.get()).put_int(m.base.get()).put_int(i);
                        total += 1;
                    }
                    i += 1;
                }
            }
            self.many.set(p, total - self.from[p]);
        }
    }
    /// Whether a ball lies wholly beside, above, below or behind what the camera sees.
    pub fn hidden(m: &Arr<f32>, x: f32, y: f32, z: f32, r: f32) -> bool {
        for k in 0..4 {
            let a: i32 = k >> 1;
            let s: f32 = (if k & 1 == 0 { 1 } else { -1 }) as f32;
            let A: f32 = m[3] + s * m[a];
            let B: f32 = m[7] + s * m[4 + a];
            let C: f32 = m[11] + s * m[8 + a];
            let D: f32 = m[15] + s * m[12 + a];
            if A * x + B * y + C * z + D < -r * ((A * A + B * B + C * C) as f64).sqrt() as f32 { return true; }
        }
        false
    }
    pub fn render(&self) { self.set_render(0); }
    pub fn set_render(&self, pass: i32) {
        if self.many[pass] == 0 { return; }
        self.inst.bind(10);
        self.bone.bind(11);
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 12, self.verts.get());
        Gl::gl_bind_buffer(glc::GL_ELEMENT_ARRAY_BUFFER, self.index.get());
        Gl::gl_bind_buffer(glc::GL_DRAW_INDIRECT_BUFFER, self.cmd.id.get());
        Gl::gl_multi_draw_elements_indirect(glc::GL_TRIANGLES, glc::GL_UNSIGNED_INT, self.cmd.offset() + self.from[pass] as i64 * 20, self.many[pass], 0);
    }
    pub fn end_frame(&self) {
        self.n.set(self.nb.put(self.pass.put(self.head_set.put(0))));
        self.order.clear();
        self.ib.set(self.inst.next());
        self.bb.set(self.bone.next());
    }
    /// Starts a separate small batch, for example the item icons.
    pub fn flush_as(&self, r: &Fun<dyn Fn()>) {
        self.prepare();
        (r)();
        self.end_frame();
        Gl::gl_finish();
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Mesh {
    pub base: Var<i32>,
    pub first: Var<i32>,
    pub count: Var<i32>,
    pub bones: Var<i32>,
    pub radius: Var<f32>,
    /// A simpler mesh on the same bones that may cast the shadow of this one from further away.
    pub lite: Var<Ref<Mesh>>,
    /// How far it reaches from HEART in its rest pose.
    pub reach: Var<f32>,
    pub v: Var<Arr<i32>>,
    pub i: Var<Arr<i32>>,
    pub ready: Var<bool>,
}
impl rt::Obj for Mesh {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 92, name: "engine.gfx.Bodies$Mesh", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.lite, to);
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.i, to);
    }
}
#[allow(dead_code)]
impl Mesh {
    pub fn new(v: &Arr<i32>, i: &Arr<i32>, bones: i32) -> Ref<Mesh> {
        let it = Ref::<Mesh>::alloc(); it.construct(v, i, bones); it
    }
    pub fn construct(&self, v: &Arr<i32>, i: &Arr<i32>, bones: i32) {
        self.radius.set(1.5);
        self.v.set(v.clone());
        self.i.set(i.clone());
        self.bones.set(bones);
    }
}

