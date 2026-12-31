#[allow(unused_imports)]
use crate::prelude::*;

/// The 256 x 512 x 256 voxel window the ray tracer reads. It wraps, so moving only uploads the chunks that enter it. Chunks are 32 x 512 x 32 with y fastest,
/// then x, then z.
#[derive(Default)]
#[repr(C)]
pub struct Voxels {
    pub vox: Fin<i32>,
    pub den: Fin<i32>,
    pub lit: Fin<i32>,
    pub brick: Fin<i32>,
    pub pal: Fin<i32>,
    pub cells: Fin<i32>,
    pub lights: Fin<i32>,
    pub slot: Fin<Arr<i64>>,
    pub brick_p: Fin<Ref<gpu::Prog>>,
    pub cell_data: Fin<Arr<i32>>,
    pub light_count: Var<i32>,
    pub lx: Var<i32>,
    pub lz: Var<i32>,
    pub lights_dirty: Var<bool>,
    /// Point lights by chunk key: x, y, z, rgb | level << 24 repeated.
    pub src: Fin<Map<i64, Arr<i32>>>,
    pub db: Var<Buf>,
    /// No density in the texture.
    pub bare: Var<bool>,
    pub shown: Fin<Arr<i32>>,
    pub pack: Var<Arr<i32>>,
}
impl rt::Obj for Voxels {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 117, name: "engine.gfx.Voxels", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.slot, to);
        rt::cycles::see(&self.brick_p, to);
        rt::cycles::see(&self.cell_data, to);
        rt::cycles::see(&self.src, to);
        rt::cycles::see(&self.db, to);
        rt::cycles::see(&self.shown, to);
        rt::cycles::see(&self.pack, to);
    }
}
#[allow(dead_code)]
impl Voxels {
    pub const CS: i32 = 32;
    pub const H: i32 = 512;
    pub const N: i32 = 8;
    pub const ROW: i32 = 512;
    pub fn new() -> Ref<Voxels> {
        let it = Ref::<Voxels>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.slot, Arr::<i64>::new(Voxels::N * Voxels::N));
        Fin::init(&self.cell_data, Arr::<i32>::new(32 * 64 * 32 * 16));
        self.lx.set(1_i32 << 30);
        self.lights_dirty.set(true);
        Fin::init(&self.src, Map::new());
        self.bare.set(true);
        Fin::init(&self.shown, Arr::<i32>::new(32 * 64 * 32 * 16));
        self.pack.set(Arr::<i32>::new(Voxels::ROW * 256));
        Fin::init(&self.vox, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_R16UI, Voxels::H, 256, 256, 1, glc::GL_NEAREST, glc::GL_REPEAT));
        Fin::init(&self.den, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_R8_SNORM, Voxels::H, 256, 256, 1, glc::GL_LINEAR, glc::GL_REPEAT));
        Fin::init(&self.lit, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_RGBA4, Voxels::H, 256, 256, 1, glc::GL_LINEAR, glc::GL_REPEAT));
        Fin::init(&self.brick, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_R8UI, Voxels::H / 4, 64, 64, 1, glc::GL_NEAREST, glc::GL_REPEAT));
        Gl::gl_texture_parameteri(self.den.get(), glc::GL_TEXTURE_WRAP_S, glc::GL_CLAMP_TO_EDGE);
        Gl::gl_texture_parameteri(self.lit.get(), glc::GL_TEXTURE_WRAP_S, glc::GL_CLAMP_TO_EDGE);
        Gl::gl_clear_tex_image(self.vox.get(), 0, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_SHORT, &Default::default());
        Gl::gl_clear_tex_image(self.den.get(), 0, glc::GL_RED, glc::GL_BYTE, &Buf::new_big(4).put_at(0, -127));
        Gl::gl_clear_tex_image(self.lit.get(), 0, glc::GL_RGBA, glc::GL_UNSIGNED_SHORT_4_4_4_4, &Buf::new_big(4).little().put_short_at(0, 0xf00f_i32 as i16));
        Gl::gl_clear_tex_image(self.brick.get(), 0, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_BYTE, &Default::default());
        Fin::init(&self.pal, Gpu::buffer(3072));
        Fin::init(&self.cells, Gpu::local(self.cell_data.len() as i64 * 4));
        Gl::gl_clear_named_buffer_data(self.cells.get(), glc::GL_R32UI, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_INT, &Default::default());
        Fin::init(&self.lights, Gpu::local((16 * 8192) as i64));
        self.slot.fill(i64::MIN);
        Fin::init(&self.brick_p, Gpu::prog(&s!(""), &arr![s!("brick.comp")]));
    }
    /// Two ints per voxel id, then for every library material (see pid in trace.glsl): rgb | type << 24, then emitted rgb | level << 24 (see trace.glsl).
    pub fn palette(&self, p: &Arr<i32>) { Gl::gl_named_buffer_sub_data_3(self.pal.get(), 0, p); }
    pub fn at(cx: i32, cz: i32) -> i32 { (cx & Voxels::N - 1) + (cz & Voxels::N - 1) * Voxels::N }
    pub fn has(&self, cx: i32, cz: i32) -> bool { self.slot[Voxels::at(cx, cz)] == (cx as i64) << 32 | cz as i64 & 0xffffffff }
    pub fn forget(&self, cx: i32, cz: i32) {
        if self.has(cx, cz) { self.slot.set(Voxels::at(cx, cz), i64::MIN); }
    }
    /// Blocks, density of the smooth ground (null when the ground is made of blocks as well) and light of one chunk.
    pub fn upload(&self, cx: i32, cz: i32, T: &Arr<i16>, D: &Arr<i8>, L: &Arr<i16>) {
        self.slot.set(Voxels::at(cx, cz), (cx as i64) << 32 | cz as i64 & 0xffffffff);
        let x: i32 = (cx & Voxels::N - 1) * Voxels::CS;
        let z: i32 = (cz & Voxels::N - 1) * Voxels::CS;
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 1);
        Gl::gl_texture_sub_image3_d_11(self.vox.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_SHORT, T);
        if !D.is_null() {
            if self.db.peek().is_null() { self.db.set(Buf::new_big(D.len())); }
            self.db.peek().clear();
            self.db.peek().put_bytes(D).flip();
            Gl::gl_texture_sub_image3_d(self.den.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RED, glc::GL_BYTE, self.db.peek());
            self.bare.set(false);
        } else if !self.bare.get() {
            self.bare.set(true);
            Gl::gl_clear_tex_image(self.den.get(), 0, glc::GL_RED, glc::GL_BYTE, &Buf::new_big(4).put_at(0, -127));
        }
        if !L.is_null() {
            Gl::gl_texture_sub_image3_d_11(self.lit.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RGBA, glc::GL_UNSIGNED_SHORT_4_4_4_4, L);
        }
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_UPDATE_BARRIER_BIT | glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Gl::gl_bind_texture_unit(13, self.vox.get());
        Gl::gl_bind_texture_unit(14, self.den.get());
        Gl::gl_bind_image_texture(0, self.brick.get(), 0, true, 0, glc::GL_WRITE_ONLY, glc::GL_R8UI);
        self.brick_p.use_();
        Gl::gl_uniform2i(self.brick_p.at(&s!("uAt")), x / 4 - 1, z / 4 - 1);
        Gl::gl_dispatch_compute(Voxels::H / 32, 3, 3);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
    }
    /// The same from memory outside Java.
    pub fn upload_5(&self, cx: i32, cz: i32, T: &Buf, D: &Buf, L: &Buf) {
        self.slot.set(Voxels::at(cx, cz), (cx as i64) << 32 | cz as i64 & 0xffffffff);
        let x: i32 = (cx & Voxels::N - 1) * Voxels::CS;
        let z: i32 = (cz & Voxels::N - 1) * Voxels::CS;
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 1);
        Gl::gl_texture_sub_image3_d(self.vox.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_SHORT, T);
        if !D.is_null() {
            Gl::gl_texture_sub_image3_d(self.den.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RED, glc::GL_BYTE, D);
            self.bare.set(false);
        } else if !self.bare.get() {
            self.bare.set(true);
            Gl::gl_clear_tex_image(self.den.get(), 0, glc::GL_RED, glc::GL_BYTE, &Buf::new_big(4).put_at(0, -127));
        }
        if !L.is_null() {
            Gl::gl_texture_sub_image3_d(self.lit.get(), 0, 0, x, z, Voxels::H, Voxels::CS, Voxels::CS, glc::GL_RGBA, glc::GL_UNSIGNED_SHORT_4_4_4_4, L);
        }
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_UPDATE_BARRIER_BIT | glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Gl::gl_bind_texture_unit(13, self.vox.get());
        Gl::gl_bind_texture_unit(14, self.den.get());
        Gl::gl_bind_image_texture(0, self.brick.get(), 0, true, 0, glc::GL_WRITE_ONLY, glc::GL_R8UI);
        self.brick_p.use_();
        Gl::gl_uniform2i(self.brick_p.at(&s!("uAt")), x / 4 - 1, z / 4 - 1);
        Gl::gl_dispatch_compute(Voxels::H / 32, 3, 3);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
    }
    pub fn light(&self, cx: i32, cz: i32, L: &Arr<i16>) {
        if !self.has(cx, cz) { return; }
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 1);
        Gl::gl_texture_sub_image3_d_11(self.lit.get(), 0, 0, (cx & Voxels::N - 1) * Voxels::CS, (cz & Voxels::N - 1) * Voxels::CS, Voxels::H, Voxels::CS,
            Voxels::CS, glc::GL_RGBA, glc::GL_UNSIGNED_SHORT_4_4_4_4, L);
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
    }
    pub fn light_3(&self, cx: i32, cz: i32, L: &Buf) {
        if !self.has(cx, cz) { return; }
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 1);
        Gl::gl_texture_sub_image3_d(self.lit.get(), 0, 0, (cx & Voxels::N - 1) * Voxels::CS, (cz & Voxels::N - 1) * Voxels::CS, Voxels::H, Voxels::CS,
            Voxels::CS, glc::GL_RGBA, glc::GL_UNSIGNED_SHORT_4_4_4_4, L);
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
    }
    pub fn set_lights(&self, cx: i32, cz: i32, l: &Arr<i32>) {
        let k: i64 = (cx as i64) << 32 | cz as i64 & 0xffffffff;
        let o: Arr<i32> = if l.len() == 0 { self.src.remove(&k) } else { self.src.put(k, l.clone()) };
        if l.len() > 0 || !o.is_null() { self.lights_dirty.set(true); }
    }
    pub fn drop_lights(&self, cx: i32, cz: i32) {
        if !self.src.remove(&((cx as i64) << 32 | cz as i64 & 0xffffffff)).is_null() { self.lights_dirty.set(true); }
    }
    pub fn update(&self, cam_x: i32, cam_z: i32) {
        let cx: i32 = cam_x >> 4;
        let cz: i32 = cam_z >> 4;
        if !self.lights_dirty.get() && cx == self.lx.get() && cz == self.lz.get() { return; }
        self.lights_dirty.set(false);
        self.lx.set(cx);
        self.lz.set(cz);
        self.cell_data.fill(0);
        let all: List<Arr<i32>> = List::new();
        for a in self.src.values().iter() {
            for i in (0_i32..a.len()).step_by(4) {
                let dx: i32 = a[i] - cam_x;
                let dz: i32 = a[i + 2] - cam_z;
                if dx.abs() < 118 && dz.abs() < 118 { all.add(arr![dx * dx + dz * dz, a[i], a[i + 1], a[i + 2], a[i + 3]]); }
            }
        }
        all.sort(rt::list::by_int(|q: &Arr<i32>| q[0]));
        let n: i32 = min(all.size(), 8192);
        let out: Arr<i32> = Arr::<i32>::new(n * 4);
        for k in 0..n {
            let q: Arr<i32> = all.get(k);
            q.copy_to(1, &out, k * 4, 4);
            let r: i32 = min(15, (q[4] as u32 >> 24) as i32);
            {
                let mut z: i32 = q[3] - r >> 3;
                while z <= q[3] + r >> 3 {
                    {
                        let mut y: i32 = max(0, q[2] - r >> 3);
                        while y <= min(63, q[2] + r >> 3) {
                            {
                                let mut x: i32 = q[1] - r >> 3;
                                while x <= q[1] + r >> 3 {
                                    let c: i32 = ((x & 31) + 32 * (y + 64 * (z & 31))) * 16;
                                    if self.cell_data[c] < 15 { self.cell_data.set(c + (self.cell_data.inc(c) + 1), k); }
                                    x += 1;
                                }
                            }
                            y += 1;
                        }
                    }
                    z += 1;
                }
            }
        }
        Gpu::put(self.lights.get(), 0, &out);
        self.rows();
        self.light_count.set(n);
    }
    /// Sends only the rows of the light grid that changed; most of it is always empty.
    pub fn rows(&self) {
        let n: i32 = self.shown.len() / Voxels::ROW;
        let mut m: i32 = 0;
        let at: Arr<i32> = Arr::<i32>::new(n);
        for r in 0..n {
            if self.cell_data.mismatch(r * Voxels::ROW, r * Voxels::ROW + Voxels::ROW, &self.shown, r * Voxels::ROW, r * Voxels::ROW + Voxels::ROW) >= 0 {
                if (m + 1) * Voxels::ROW > self.pack.peek().len() { self.pack.set(self.pack.get().copy_of(self.pack.peek().len() * 2)); }
                self.cell_data.copy_to(r * Voxels::ROW, &self.pack.get(), m * Voxels::ROW, Voxels::ROW);
                self.cell_data.copy_to(r * Voxels::ROW, &self.shown, r * Voxels::ROW, Voxels::ROW);
                at.set(rt::num::inc(&mut m), r);
            }
        }
        if m == 0 { return; }
        let t: i32 = Gl::gl_create_buffers();
        Gl::gl_named_buffer_storage_3(t, &self.pack.get().copy_of(m * Voxels::ROW), 0);
        {
            let mut i: i32 = 0;
            while i < m {
                let mut e: i32 = i + 1;
                while e < m && at[e] == at[e - 1] + 1 { e += 1; }
                Gl::gl_copy_named_buffer_sub_data(t, self.cells.get(), (i * Voxels::ROW) as i64 * 4, (at[i] * Voxels::ROW) as i64 * 4,
                    ((e - i) * Voxels::ROW) as i64 * 4);
                i = e;
            }
        }
        Gl::gl_delete_buffers(t);
    }
    pub fn light_count(&self) -> i32 { self.light_count.get() }
    pub fn bind(&self) {
        Gl::gl_bind_texture_unit(13, self.vox.get());
        Gl::gl_bind_texture_unit(14, self.den.get());
        Gl::gl_bind_texture_unit(15, self.brick.get());
        Gl::gl_bind_texture_unit(23, self.lit.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 9, self.pal.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 6, self.cells.get());
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 7, self.lights.get());
    }
}

