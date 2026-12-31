#[allow(unused_imports)]
use crate::prelude::*;

/// All static geometry, kept in a few large GPU buffers and drawn with GPU-generated commands.
#[derive(Default)]
#[repr(C)]
pub struct Scene {
    pub verts: Fin<Ref<Heap>>,
    pub index: Fin<Ref<Heap>>,
    pub grass: Fin<Ref<Heap>>,
    pub leaves: Fin<Ref<Heap>>,
    pub max: Fin<i32>,
    pub obj_buf: Fin<i32>,
    pub cmd_buf: Fin<i32>,
    pub cnt_buf: Fin<i32>,
    pub vis_buf: Fin<i32>,
    pub order_buf: Fin<i32>,
    pub keys: Var<Arr<i64>>,
    pub live: Var<i32>,
    pub objs: Fin<Arr<Ref<Obj>>>,
    pub free_ids: Fin<Deque<i32>>,
    pub high: Var<i32>,
    pub count: Var<i32>,
    pub ring: Fin<Buf>,
    pub ring_id: Fin<i32>,
    pub ring_size: Fin<i64>,
    pub head: Var<i64>,
    pub frame_start: Var<i64>,
    pub budget: Var<i64>,
    pub fences: Fin<Deque<Arr<i64>>>,
    pub tail: Var<i64>,
    pub tmp: Fin<Buf>,
    pub full: Var<bool>,
    /// Is there glass close enough to be drawn as such, and does any of it stand in water?
    pub glass: Var<bool>,
    pub wet_glass: Var<bool>,
}
impl rt::Obj for Scene {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 111, name: "engine.gfx.Scene", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.verts, to);
        rt::cycles::see(&self.index, to);
        rt::cycles::see(&self.grass, to);
        rt::cycles::see(&self.leaves, to);
        rt::cycles::see(&self.keys, to);
        rt::cycles::see(&self.objs, to);
        rt::cycles::see(&self.free_ids, to);
        rt::cycles::see(&self.ring, to);
        rt::cycles::see(&self.fences, to);
        rt::cycles::see(&self.tmp, to);
    }
}
#[allow(dead_code)]
impl Scene {
    pub const VIEWS: i32 = 6;
    pub const LISTS: i32 = 5;
    pub const OBJ: i32 = 112;
    pub const GLASS: i64 = 420;
    pub fn new(max_objects: i32, vertex_count: i64, index_count: i64, tufts: i64, cards: i64) -> Ref<Scene> {
        let it = Ref::<Scene>::alloc(); it.construct(max_objects, vertex_count, index_count, tufts, cards); it
    }
    pub fn construct(&self, max_objects: i32, vertex_count: i64, index_count: i64, tufts: i64, cards: i64) {
        self.keys.set(Arr::<i64>::new(1024));
        Fin::init(&self.free_ids, Deque::new());
        Fin::init(&self.fences, Deque::new());
        Fin::init(&self.tmp, Buf::new_big(Scene::OBJ).little());
        Fin::init(&self.max, max_objects);
        Fin::init(&self.objs, Arr::<Ref<Obj>>::new(self.max.get()));
        Fin::init(&self.verts, Heap::new(&s!("vertices"), vertex_count, 28));
        Fin::init(&self.index, Heap::new(&s!("indices"), index_count, 4));
        Fin::init(&self.grass, Heap::new(&s!("grass"), tufts, 16));
        Fin::init(&self.leaves, Heap::new(&s!("leaves"), cards, 20));
        Fin::init(&self.obj_buf, Gpu::local(self.max.get() as i64 * Scene::OBJ as i64));
        Fin::init(&self.cmd_buf, Gpu::local(Scene::VIEWS as i64 * Scene::LISTS as i64 * self.max.get() as i64 * 20));
        Fin::init(&self.cnt_buf, Gpu::local(256));
        Fin::init(&self.vis_buf, Gpu::local(self.max.get() as i64 * 4));
        Fin::init(&self.order_buf, Gpu::buffer(self.max.get() as i64 * 4));
        Gl::gl_clear_named_buffer_data(self.vis_buf.get(), glc::GL_R32UI, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_INT, &Default::default());
        Gl::gl_clear_named_buffer_data(self.obj_buf.get(), glc::GL_R32UI, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_INT, &Default::default());
        for i in (0..=self.max.get() - 1).rev() { self.free_ids.add_first(i); }
        Fin::init(&self.ring_size, (if vertex_count < 12000000 { 96 } else { 192 }) << 20);
        Fin::init(&self.ring_id, Gl::gl_create_buffers());
        let fl: i32 = glc::GL_MAP_WRITE_BIT | glc::GL_MAP_PERSISTENT_BIT | glc::GL_MAP_COHERENT_BIT;
        Gl::gl_named_buffer_storage(self.ring_id.get(), self.ring_size.get(), fl);
        Fin::init(&self.ring, Gl::gl_map_named_buffer_range(self.ring_id.get(), 0, self.ring_size.get(), fl));
        if self.ring.is_null() {
            Ex::text(ExKind::IllegalState, &s!("Graphics memory unavailable for world uploads. Try Safe Mode.")).throw();
        }
        self.ring.little();
    }
    pub fn dispose(&self) {
        for fence in self.fences.iter() { Gl::gl_delete_sync(fence[0]); }
        self.fences.clear();
        Gl::gl_unmap_named_buffer(self.ring_id.get());
        Gl::gl_delete_buffers_1(&arr![self.verts.id.get(), self.index.id.get(), self.grass.id.get(), self.leaves.id.get(), self.obj_buf.get(),
            self.cmd_buf.get(), self.cnt_buf.get(), self.vis_buf.get(), self.order_buf.get(), self.ring_id.get()]);
    }
    /// Call once per frame before adding meshes. maxBytes limits how much is uploaded, which keeps frame times even.
    pub fn begin_frame(&self, max_bytes: i64) {
        self.budget.set(max_bytes);
        while !self.fences.is_empty() {
            let f: Arr<i64> = self.fences.peek();
            let r: i32 = Gl::gl_client_wait_sync(f[0], 0, 0);
            if r == glc::GL_TIMEOUT_EXPIRED { break; }
            Gl::gl_delete_sync(f[0]);
            self.tail.set(f[1]);
            self.fences.poll();
        }
    }
    pub fn end_frame(&self) {
        if self.head.get() != self.frame_start.get() {
            self.fences.add(arr![Gl::gl_fence_sync(glc::GL_SYNC_GPU_COMMANDS_COMPLETE, 0), self.head.get()]);
            self.frame_start.set(self.head.get());
        }
    }
    pub fn stage(&self, mut bytes: i64) -> i64 {
        bytes = bytes + 255 & !255;
        let h: i64 = self.head.get() % self.ring_size.get();
        if h + bytes > self.ring_size.get() { self.head.add(self.ring_size.get() - h); }
        if self.head.get() + bytes - self.tail.get() > self.ring_size.get() { return -1; }
        let o: i64 = self.head.get() % self.ring_size.get();
        self.head.add(bytes);
        o
    }
    pub fn bytes(m: &Ref<MeshData>) -> i64 { 4 * (m.size(0) + m.size(1) + m.size(2) + m.size(3)) as i64 }
    /// Uploads a mesh. Returns its handle, or -1 when this frame's budget is spent (try again next frame).
    pub fn add(&self, m: &Ref<MeshData>, ox: i32, oy: i32, oz: i32, scale_xz: f32, lod: i32) -> i32 { if self.budget.get() <= 0 { -1 } else { self.force(m, ox,
        oy, oz, scale_xz, lod) } }
    /// The same for a second part that has to appear in the same frame as the first one, whatever is left of the budget.
    pub fn force(&self, m: &Ref<MeshData>, ox: i32, oy: i32, oz: i32, scale_xz: f32, lod: i32) -> i32 {
        let b: i64 = Scene::bytes(m);
        if self.free_ids.is_empty() { return -1; }
        let h0: i64 = self.head.get();
        let at: i64 = if b == 0 { 0 } else { self.stage(b) };
        if at < 0 {
            self.head.set(h0);
            return -1;
        }
        let o: Ref<Obj> = Obj::new();
        o.nv.set(m.nv.get());
        o.glass.set(m.glass.get());
        o.wet.set(m.wet_glass.get());
        o.ni.set(m.size(1));
        o.ng.set(m.ng.get());
        o.nl.set(m.nl.get());
        o.v.set(self.verts.take(o.nv.get() as i64));
        o.i.set(self.index.take(o.ni.get() as i64));
        o.g.set(self.grass.take(o.ng.get() as i64));
        o.l.set(self.leaves.take(o.nl.get() as i64));
        if o.v.get() < 0 || o.i.get() < 0 || o.g.get() < 0 || o.l.get() < 0 {
            if o.v.get() >= 0 { self.verts.release(o.v.get(), o.nv.get() as i64); }
            if o.i.get() >= 0 { self.index.release(o.i.get(), o.ni.get() as i64); }
            if o.g.get() >= 0 { self.grass.release(o.g.get(), o.ng.get() as i64); }
            if o.l.get() >= 0 { self.leaves.release(o.l.get(), o.nl.get() as i64); }
            if !self.full.get() {
                self.full.set(true);
                Log::error(&cat!("geometry memory is full: ", self.usage()), &Ex::NULL);
            }
            return -1;
        }
        self.budget.sub(b);
        let mut p: i64 = at;
        p = self.put(m, 0, p, &self.verts, o.v.get());
        p = self.put(m, 1, p, &self.index, o.i.get());
        p = self.put(m, 2, p, &self.grass, o.g.get());
        self.put(m, 3, p, &self.leaves, o.l.get());
        let id: i32 = self.free_ids.pop();
        self.objs.set(id, o.clone());
        self.high.set(rt::names::max(self.high.get(), id + 1));
        self.count.add(1);
        let ext: f32 = if lod == 0 { 33.5 } else { (if lod == 1 { 262 } else if lod == 2 { 1030 } else { 4110 }) as f32 };
        o.lod.set(lod);
        o.x.set((ox as f32 + ext / 2.) as f64);
        o.z.set((oz as f32 + ext / 2.) as f64);
        self.describe(id, &o, m, ox, oy, oz, scale_xz);
        id
    }
    /// Writes the GPU's record of an object, see Obj in common.glsl.
    pub fn describe(&self, id: i32, o: &Ref<Obj>, m: &Ref<MeshData>, ox: i32, oy: i32, oz: i32, scale_xz: f32) {
        let ext: f32 = if o.lod.get() == 0 { 33.5 } else { (if o.lod.get() == 1 { 262 } else if o.lod.get() == 2 { 1030 } else { 4110 }) as f32 };
        let e0: f32 = if o.lod.get() == 0 { -1.5 } else { -6. };
        self.tmp.clear();
        self.tmp.put_int(ox).put_int(oy).put_int(oz).put_int(o.lod.get());
        self.tmp.put_float(1. / scale_xz).put_float(1. / MeshWriter::YS as f32).put_float(1. / scale_xz).put_float(1.);
        self.tmp.put_float(e0).put_float(m.y0.get() - 0.5).put_float(e0).put_float(0.);
        self.tmp.put_float(ext).put_float(m.y1.get() + 0.5).put_float(ext).put_float(0.);
        self.tmp.put_int(o.v.get() as i32).put_int(o.i.get() as i32).put_int(m.n_solid.get()).put_int(m.n_cut.get()).put_int(m.n_water.get()).put_int(o.g.get() as i32).put_int(o.ng.get()).put_int(o.l.get() as i32).put_int(o.nl.get()).put_int(if m.dark.get() { 1 } else { 0 }).put_int(0).put_int(0);
        self.tmp.flip();
        let ob: Arr<i32> = Arr::<i32>::new(Scene::OBJ / 4);
        Ints::of(&self.tmp).read(&ob);
        Gpu::put(self.obj_buf.get(), id as i64 * Scene::OBJ as i64, &ob);
        Gl::gl_clear_named_buffer_sub_data(self.vis_buf.get(), glc::GL_R32UI, id as i64 * 4, 4, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_INT, &Default::default());
    }
    pub fn put(&self, m: &Ref<MeshData>, k: i32, at: i64, h: &Ref<Heap>, o: i64) -> i64 {
        let n: i32 = m.size(k);
        if n == 0 { return at; }
        let b: Ints = Ints::of(&self.ring);
        if !m.raw.peek().is_null() { b.write_from((at / 4) as i32, &m.raw.peek()[k].clone(), 0, n); } else {
            b.write_at((at / 4) as i32, &(if k == 0 { m.v.get() } else if k == 1 { m.i.get() } else if k == 2 { m.g.get() } else { m.l.get() }));
        }
        Gl::gl_copy_named_buffer_sub_data(self.ring_id.get(), h.id.get(), at, o * h.stride.get() as i64, n as i64 * 4);
        at + n as i64 * 4
    }
    pub fn remove(&self, id: i32) {
        let o: Ref<Obj> = self.objs[id].clone();
        if o.is_null() { return; }
        self.verts.release(o.v.get(), o.nv.get() as i64);
        self.index.release(o.i.get(), o.ni.get() as i64);
        self.grass.release(o.g.get(), o.ng.get() as i64);
        self.leaves.release(o.l.get(), o.nl.get() as i64);
        self.forget(id);
        self.count.sub(1);
        self.full.set(false);
    }
    pub fn forget(&self, id: i32) {
        self.objs.set(id, Ref::NULL);
        self.free_ids.add_first(id);
        Gl::gl_clear_named_buffer_sub_data(self.obj_buf.get(), glc::GL_R32UI, id as i64 * Scene::OBJ as i64, Scene::OBJ as i64, glc::GL_RED_INTEGER,
            glc::GL_UNSIGNED_INT, &Default::default());
    }
    pub fn usage(&self) -> Str {
        let s: Text = Text::new();
        for h in arr![self.verts.clone(), self.index.clone(), self.grass.clone(), self.leaves.clone()].iter() {
            s.append(&say!(&s!("%s %d/%d MB  "), h.name, h.used.get() * h.stride.get() as i64 >> 20, h.cap.get() * h.stride.get() as i64 >> 20));
        }
        s.to_str()
    }
    pub fn bind(&self) {
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 1, self.obj_buf.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 2, self.verts.id.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 4, self.cmd_buf.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 5, self.cnt_buf.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 8, self.vis_buf.get());
        Gl::gl_bind_buffer(glc::GL_DRAW_INDIRECT_BUFFER, self.cmd_buf.get());
        Gl::gl_bind_buffer(glc::GL_PARAMETER_BUFFER, self.cnt_buf.get());
    }
    /// Lists all objects from near to far, so that what is close hides the rest before it is shaded. Finer rings come before coarser ones.
    pub fn order(&self, cx: f64, cz: f64) {
        let mut n: i32 = 0;
        self.glass.set(self.wet_glass.put(false));
        if self.keys.peek().len() < self.high.get() { self.keys.set(Arr::<i64>::new(rt::names::max(self.high.get(), self.keys.peek().len() * 2))); }
        {
            let mut id: i32 = 0;
            while id < self.high.get() {
                'c1: {
                    let o: Ref<Obj> = self.objs[id].clone();
                    if o.is_null() { break 'c1; }
                    let d: i64 = (hypot(o.x.get() - cx, o.z.get() - cz) * 16.) as i64;
                    if o.glass.get() > 0 && d < Scene::GLASS * 16 {
                        self.glass.set(true);
                        self.wet_glass.or(o.wet.get() > 0);
                    }
                    self.keys.get().set(rt::num::inc(&mut n), (o.lod.get() as i64) << 60 | min(d, 0xffffffff) << 24 | id as i64);
                }
                id += 1;
            }
        }
        self.keys.get().sort_range(0, n);
        let ids: Arr<i32> = Arr::<i32>::new(rt::names::max(1, n));
        for i in 0..n { ids.set(i, (self.keys.peek()[i] & 0xffffff as i64) as i32); }
        // written every frame: making a new buffer for it would let the processor wait for the driver
        self.live.set(n);
        Gl::gl_named_buffer_sub_data_3(self.order_buf.get(), 0, &ids);
    }
    pub fn clear_counts(&self) {
        Gl::gl_clear_named_buffer_data(self.cnt_buf.get(), glc::GL_R32UI, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_INT, &Default::default());
    }
    pub fn cull(&self, p: &Ref<gpu::Prog>, view: i32, shadow_dist: f64) {
        p.use_().i(&s!("uView"), view).i(&s!("uCount"), self.live.get()).i(&s!("uMax"), self.max.get()).f(&s!("uShadowDist"), &arr![shadow_dist]);
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 14, self.order_buf.get());
        Gl::gl_dispatch_compute((self.live.get() + 63) / 64, 1, 1);
    }
    pub fn draw_indexed(&self, view: i32, list: i32) {
        let l: i32 = view * Scene::LISTS + list;
        Gl::gl_multi_draw_elements_indirect_count(glc::GL_TRIANGLES, glc::GL_UNSIGNED_INT, l as i64 * self.max.get() as i64 * 20, l as i64 * 4,
            self.high.get(), 20);
    }
    pub fn draw_pieces(&self, view: i32, list: i32) {
        let l: i32 = view * Scene::LISTS + list;
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 3, if list == 3 { self.grass.id.get() } else { self.leaves.id.get() });
        Gl::gl_multi_draw_arrays_indirect_count(glc::GL_TRIANGLES, l as i64 * self.max.get() as i64 * 20, l as i64 * 4, self.high.get(), 20);
    }
}

/// First-fit allocator with merging of free neighbours. Sizes are in elements.
#[derive(Default)]
#[repr(C)]
pub struct Heap {
    pub id: Var<i32>,
    pub stride: Fin<i32>,
    pub cap: Var<i64>,
    pub used: Var<i64>,
    pub free: Fin<Map<i64, i64>>,
    pub name: Fin<Str>,
}
impl rt::Obj for Heap {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 112, name: "engine.gfx.Scene$Heap", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.free, to); }
}
#[allow(dead_code)]
impl Heap {
    pub fn new(n: &Str, elems: i64, stride: i32) -> Ref<Heap> {
        let it = Ref::<Heap>::alloc(); it.construct(n, elems, stride); it
    }
    pub fn construct(&self, n: &Str, elems: i64, stride: i32) {
        Fin::init(&self.free, Map::sorted());
        Fin::init(&self.name, n.clone());
        Fin::init(&self.stride, stride);
        self.cap.set(min(elems, 2040 * 1024 * 1024 / stride as i64));
        self.id.set(Gpu::local(self.cap.get() * stride as i64));
        self.free.put_quiet(0, self.cap.get());
    }
    pub fn alloc(&self, n: i64) -> i64 {
        if n == 0 { return 0; }
        for e in self.free.entries().iter() {
            if e.get_value() >= n {
                let o: i64 = e.get_key();
                let s: i64 = e.get_value();
                self.free.remove(&o);
                if s > n { self.free.put_quiet(o + n, s - n); }
                self.used.add(n);
                return o;
            }
        }
        -1
    }
    /// Makes room for n more elements by moving everything to a larger buffer. False when the limit is reached.
    pub fn grow(&self, n: i64) -> bool {
        let most: i64 = 2040 * 1024 * 1024 / self.stride.get() as i64;
        let c: i64 = min(most, rt::names::max(self.cap.get() + n, self.cap.get() + self.cap.get() / 2));
        if c < self.cap.get() + n { return false; }
        let b: i32 = Gpu::local(c * self.stride.get() as i64);
        if b == 0 || Gl::gl_get_error() == glc::GL_OUT_OF_MEMORY { return false; }
        Gl::gl_copy_named_buffer_sub_data(self.id.get(), b, 0, 0, self.cap.get() * self.stride.get() as i64);
        Gl::gl_delete_buffers(self.id.get());
        self.id.set(b);
        let o: i64 = self.cap.get();
        let add: i64 = c - self.cap.get();
        self.cap.set(c);
        self.used.add(add);
        self.release(o, add);
        Log::info(&cat!(self.name, " memory grew to ", c * self.stride.get() as i64 >> 20, " MB"));
        true
    }
    pub fn take(&self, n: i64) -> i64 {
        let o: i64 = self.alloc(n);
        if o >= 0 || !self.grow(n) { o } else { self.alloc(n) }
    }
    pub fn release(&self, mut o: i64, mut n: i64) {
        if n == 0 { return; }
        self.used.sub(n);
        let a: Entry<i64, i64> = self.free.floor_entry(&o);
        if !a.is_null() && a.get_key() + a.get_value() == o {
            self.free.remove(&a.get_key());
            o = a.get_key();
            n += a.get_value();
        }
        let b: Option<i64> = self.free.remove(&(o + n));
        if !b.is_none() { n += b.unwrap_or_else(|| rt::shared::null()); }
        self.free.put_quiet(o, n);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Obj {
    pub v: Var<i64>,
    pub i: Var<i64>,
    pub g: Var<i64>,
    pub l: Var<i64>,
    pub nv: Var<i32>,
    pub ni: Var<i32>,
    pub ng: Var<i32>,
    pub nl: Var<i32>,
    pub lod: Var<i32>,
    pub glass: Var<i32>,
    pub wet: Var<i32>,
    pub x: Var<f64>,
    pub z: Var<f64>,
}
impl rt::Obj for Obj {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 113, name: "engine.gfx.Scene$Obj", above: &[] };
}
#[allow(dead_code)]
impl Obj {
    pub fn new() -> Ref<Obj> {
        let it = Ref::<Obj>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

