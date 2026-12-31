#[allow(unused_imports)]
use crate::prelude::*;

/// Every drawing call of the engine goes through here, under its OpenGL name. OpenGL is the default; -Dengine.backend=vulkan sends the calls to
/// the Rust library instead. Files that draw import this class in place of GL46C, so both renderers run the same passes, shaders and game.
/// A function that is missing here would reach OpenGL without a context: GlCheck finds those.
#[derive(Default)]
#[repr(C)]
pub struct Gl {}
impl rt::Obj for Gl {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 98, name: "engine.gfx.Gl", above: &[] };
}
/// What all of `Gl` share.
#[derive(Default)]
pub struct GlStatics {
    pub align: Var<i32>,
    pub error: Var<i32>,
    pub used: Var<i32>,
    pub queries: Var<i32>,
    pub far: Var<f32>,
    pub back: Fin<Arr<f32>>,
    pub few: Fin<Arr<f32>>,
    pub one: Fin<Arr<i32>>,
}
static GL_STATICS: rt::shared::Statics<GlStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gl {
    /// Which renderer runs. Fixed at start, so the choice costs nothing while playing.
    pub const VULKAN: bool = true;
    #[inline]
    pub fn st() -> &'static GlStatics { GL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GlStatics) {
        st.align.set(4);
        st.far.set(1.);
        Fin::init(&st.back, Arr::<f32>::new(4));
        Fin::init(&st.few, Arr::<f32>::new(4));
        Fin::init(&st.one, Arr::<i32>::new(2));
    }
    pub fn ints(p: i32, l: i32, v: &Arr<i32>, n: i32) {
        if l >= 0 {
            { unsafe { crate::native::vk_uniform(p as _, l as _, (n * 4) as _, Seg::of(v).ptr() as _) }; }
        }
    }
    pub fn floats(p: i32, l: i32, v: &Arr<f32>, n: i32) {
        if l >= 0 {
            { unsafe { crate::native::vk_uniform(p as _, l as _, (n * 4) as _, Seg::of(v).ptr() as _) }; }
        }
    }
    pub fn store(b: i32, bytes: i64, v: &Seg, host: bool) {
        {
            if (unsafe { crate::native::vk_buffer_storage(b as _, bytes as _, v.ptr() as _,
                (if host { 1 } else { 0 }) as _) }) as i32 == 0 { Gl::st().error.set(glc::GL_OUT_OF_MEMORY); }
        }
    }
    pub fn put(b: i32, at: i64, v: &Seg) {
        { unsafe { crate::native::vk_buffer_put(b as _, at as _, v.byte_size() as _, v.ptr() as _) }; }
    }
    pub fn put_11(x: i32, level: i32, a: i32, b: i32, c: i32, w: i32, h: i32, d: i32, format: i32, type_: i32, v: &Seg) {
        {
            unsafe {
                crate::native::vk_texture_put(x as _, level as _, a as _, b as _, c as _, w as _, h as _, d as _, format as _, type_ as _,
                    Gl::st().align.get() as _, v.ptr() as _)
            };
        }
    }
    /// Starts Vulkan in a window without an OpenGL context.
    pub fn start(hwnd: i64, w: i32, h: i32, hidden: bool) {
        Vk::start(hwnd, w, h);
        if hidden {
            { unsafe { crate::native::vk_hide() }; }
        }
    }
    pub fn swap() {
        { unsafe { crate::native::vk_swap() }; }
    }
    pub fn vsync(on: bool) {
        { unsafe { crate::native::vk_vsync((if on { 1 } else { 0 }) as _) }; }
    }
    pub fn stop() {
        { unsafe { crate::native::vk_stop() }; }
    }
    /// What the processor waited for since the start, for tests: milliseconds and counts.
    pub fn spent() -> Arr<f64> {
        let v: Arr<f64> = Arr::<f64>::new(9);
        {
            for i in 0..9 {
                v.set(i, (unsafe { crate::native::vk_number((i + 3) as _) }) as i64 as f64 / (if i < 5 { 1e6 } else { 1. }));
            }
        }
        v
    }
    pub fn program(defs: &Str, files: &Arr<Str>) -> i32 { Vk::program(defs, files) }
    // ---- state
    pub fn gl_enable(c: i32) {
        { unsafe { crate::native::vk_enable(c as _, 1 as _) }; }
    }
    pub fn gl_disable(c: i32) {
        { unsafe { crate::native::vk_enable(c as _, 0 as _) }; }
    }
    pub fn gl_depth_func(f: i32) {
        { unsafe { crate::native::vk_depth(f as _, -1 as _) }; }
    }
    pub fn gl_depth_mask(on: bool) {
        { unsafe { crate::native::vk_depth(0 as _, (if on { 1 } else { 0 }) as _) }; }
    }
    pub fn gl_polygon_offset(slope: f32, units: f32) {
        { unsafe { crate::native::vk_offset(slope as _, units as _) }; }
    }
    pub fn gl_blend_func(a: i32, b: i32) {
        { unsafe { crate::native::vk_blend(a as _, b as _, a as _, b as _) }; }
    }
    pub fn gl_blend_func_separate(a: i32, b: i32, c: i32, d: i32) {
        { unsafe { crate::native::vk_blend(a as _, b as _, c as _, d as _) }; }
    }
    pub fn gl_viewport(x: i32, y: i32, w: i32, h: i32) {
        { unsafe { crate::native::vk_viewport(x as _, y as _, w as _, h as _) }; }
    }
    pub fn gl_clip_control(origin: i32, depth: i32) {
        // Vulkan always counts depth from 0 to 1
    }
    pub fn gl_pixel_storei(name: i32, v: i32) {
        if name == glc::GL_UNPACK_ALIGNMENT { Gl::st().align.set(v); }
    }
    pub fn gl_memory_barrier(bits: i32) {
        { unsafe { crate::native::vk_barrier() }; }
    }
    pub fn gl_finish() {
        { unsafe { crate::native::vk_finish() }; }
    }
    pub fn gl_get_error() -> i32 {
        let e: i32 = Gl::st().error.get();
        Gl::st().error.set(0);
        e
    }
    pub fn gl_get_string(name: i32) -> Str {
        Vk::about(if name == glc::GL_RENDERER { 0 } else if name == glc::GL_VERSION { 1 } else { 2 })
    }
    pub fn gl_get_integer(name: i32) -> i32 {
        {
            return (unsafe {
                crate::native::vk_number((if name == glc::GL_SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT { 1 } else { 0 }) as _)
            }) as i64 as i32;
        }
    }
    pub fn gl_create_vertex_arrays() -> i32 { 1 }
    pub fn gl_bind_vertex_array(a: i32) {
        // only the index buffer below matters
    }
    pub fn gl_vertex_array_element_buffer(a: i32, b: i32) {
        {
            unsafe { crate::native::vk_bind_buffer(glc::GL_ELEMENT_ARRAY_BUFFER as _, 0 as _, b as _, 0 as _, -1 as _) };
        }
    }
    pub fn gl_get_integeri(name: i32, i: i32) -> i32 {
        { return (unsafe { crate::native::vk_unit(i as _) }) as i32; }
    }
    pub fn gl_get_texture_level_parameteri(x: i32, level: i32, name: i32) -> i32 {
        {
            return max(1, (unsafe { crate::native::vk_texture_size(x as _, (if name == glc::GL_TEXTURE_WIDTH { 0 } else { 1 }) as _) }) as i32 >> level);
        }
    }
    pub fn gl_flush() {
        {
            let done: i32 = (unsafe { crate::native::vk_wait((unsafe { crate::native::vk_fence() }) as i64 as _, 1 as _, 0 as _) }) as i32;
        }
    }
    // ---- programs
    pub fn gl_use_program(p: i32) {
        {
            Gl::st().used.set(p);
            unsafe { crate::native::vk_use(p as _) };
        }
    }
    pub fn gl_get_uniform_location(p: i32, n: &Str) -> i32 { Vk::at(p, &n.clone()) }
    pub fn gl_program_uniform1i(p: i32, l: i32, v: i32) {
        Gl::st().one.set(0, v);
        Gl::ints(p, l, &Gl::st().one, 1);
    }
    pub fn gl_uniform2i(l: i32, a: i32, b: i32) {
        Gl::st().one.set(0, a);
        Gl::st().one.set(1, b);
        Gl::ints(Gl::st().used.get(), l, &Gl::st().one, 2);
    }
    pub fn gl_program_uniform1f(p: i32, l: i32, a: f32) {
        Gl::st().few.set(0, a);
        Gl::floats(p, l, &Gl::st().few, 1);
    }
    pub fn gl_program_uniform2f(p: i32, l: i32, a: f32, b: f32) {
        Gl::st().few.set(0, a);
        Gl::st().few.set(1, b);
        Gl::floats(p, l, &Gl::st().few, 2);
    }
    pub fn gl_program_uniform3f(p: i32, l: i32, a: f32, b: f32, c: f32) {
        Gl::st().few.set(0, a);
        Gl::st().few.set(1, b);
        Gl::st().few.set(2, c);
        Gl::floats(p, l, &Gl::st().few, 3);
    }
    pub fn gl_program_uniform4f(p: i32, l: i32, a: f32, b: f32, c: f32, d: f32) {
        Gl::st().few.set(0, a);
        Gl::st().few.set(1, b);
        Gl::st().few.set(2, c);
        Gl::st().few.set(3, d);
        Gl::floats(p, l, &Gl::st().few, 4);
    }
    pub fn gl_program_uniform4fv(p: i32, l: i32, v: &Arr<f32>) { Gl::floats(p, l, v, v.len()); }
    // ---- buffers
    pub fn gl_create_buffers() -> i32 {
        { return (unsafe { crate::native::vk_buffer() }) as i32; }
    }
    pub fn gl_named_buffer_storage(b: i32, bytes: i64, flags: i32) { Gl::store(b, bytes, &Vk::st().NONE, flags & glc::GL_MAP_PERSISTENT_BIT != 0); }
    pub fn gl_named_buffer_storage_3(b: i32, v: &Arr<i32>, flags: i32) { Gl::store(b, v.len() as i64 * 4, &Seg::of(v), true); }
    pub fn gl_map_named_buffer_range(b: i32, at: i64, bytes: i64, flags: i32) -> Buf {
        {
            let p: i64 = (unsafe { crate::native::vk_buffer_map(b as _) }) as i64;
            return if p == 0 { Default::default() } else { Buf::at((p + at) as usize, bytes as i32) };
        }
    }
    pub fn gl_unmap_named_buffer(b: i32) -> bool { true }
    pub fn gl_named_buffer_sub_data(b: i32, at: i64, v: &Buf) { Gl::put(b, at, &Vk::of(v)); }
    pub fn gl_named_buffer_sub_data_3(b: i32, at: i64, v: &Arr<i32>) { Gl::put(b, at, &Seg::of(v)); }
    pub fn gl_copy_named_buffer_sub_data(a: i32, b: i32, from: i64, to: i64, bytes: i64) {
        { unsafe { crate::native::vk_buffer_copy(a as _, b as _, from as _, to as _, bytes as _) }; }
    }
    pub fn gl_clear_named_buffer_data(b: i32, f: i32, format: i32, type_: i32, v: &Buf) {
        if !v.is_null() { Ex::new(ExKind::Unsupported).throw(); }
        { unsafe { crate::native::vk_buffer_clear(b as _, 0 as _, -1 as _) }; }
    }
    pub fn gl_clear_named_buffer_sub_data(b: i32, f: i32, at: i64, bytes: i64, format: i32, type_: i32, v: &Buf) {
        if !v.is_null() { Ex::new(ExKind::Unsupported).throw(); }
        { unsafe { crate::native::vk_buffer_clear(b as _, at as _, bytes as _) }; }
    }
    pub fn gl_delete_buffers(b: i32) {
        { unsafe { crate::native::vk_buffer_delete(b as _) }; }
    }
    pub fn gl_delete_buffers_1(a: &Arr<i32>) {
        for b in a.iter() { Gl::gl_delete_buffers(b); }
    }
    pub fn gl_bind_buffer(target: i32, b: i32) {
        { unsafe { crate::native::vk_bind_buffer(target as _, 0 as _, b as _, 0 as _, -1 as _) }; }
    }
    pub fn gl_bind_buffer_base(target: i32, slot: i32, b: i32) {
        { unsafe { crate::native::vk_bind_buffer(target as _, slot as _, b as _, 0 as _, -1 as _) }; }
    }
    pub fn gl_bind_buffer_range(target: i32, slot: i32, b: i32, at: i64, bytes: i64) {
        { unsafe { crate::native::vk_bind_buffer(target as _, slot as _, b as _, at as _, bytes as _) }; }
    }
    // ---- pictures
    pub fn gl_create_textures(target: i32) -> i32 {
        { return (unsafe { crate::native::vk_texture(target as _) }) as i32; }
    }
    pub fn gl_texture_storage2_d(x: i32, levels: i32, f: i32, w: i32, h: i32) {
        {
            unsafe { crate::native::vk_texture_storage(x as _, f as _, w as _, h as _, 1 as _, levels as _, 1 as _) };
        }
    }
    pub fn gl_texture_storage3_d(x: i32, levels: i32, f: i32, w: i32, h: i32, d: i32) {
        {
            unsafe { crate::native::vk_texture_storage(x as _, f as _, w as _, h as _, d as _, levels as _, 1 as _) };
        }
    }
    pub fn gl_texture_parameteri(x: i32, name: i32, v: i32) {
        { unsafe { crate::native::vk_texture_param(x as _, name as _, v as f32 as _) }; }
    }
    pub fn gl_texture_parameterf(x: i32, name: i32, v: f32) {
        { unsafe { crate::native::vk_texture_param(x as _, name as _, v as _) }; }
    }
    pub fn gl_texture_sub_image2_d(x: i32, level: i32, a: i32, b: i32, w: i32, h: i32, format: i32, type_: i32, v: &Buf) { Gl::put_11(x, level, a, b, 0, w, h,
        1, format, type_, &Vk::of(v)); }
    pub fn gl_texture_sub_image2_d_9(x: i32, level: i32, a: i32, b: i32, w: i32, h: i32, format: i32, type_: i32, v: &Floats) { Gl::put_11(x, level, a, b, 0,
        w, h, 1, format, type_, &Seg::of_buf(v)); }
    pub fn gl_texture_sub_image2_d_iiiiiiiiis(x: i32, level: i32, a: i32, b: i32, w: i32, h: i32, format: i32, type_: i32, v: &Arr<i32>) { Gl::put_11(x, level,
        a, b, 0, w, h, 1, format, type_, &Seg::of(v)); }
    pub fn gl_texture_sub_image3_d(x: i32, level: i32, a: i32, b: i32, c: i32, w: i32, h: i32, d: i32, format: i32, type_: i32, v: &Buf) { Gl::put_11(x, level,
        a, b, c, w, h, d, format, type_, &Vk::of(v)); }
    pub fn gl_texture_sub_image3_d_11(x: i32, level: i32, a: i32, b: i32, c: i32, w: i32, h: i32, d: i32, format: i32, type_: i32,
        v: &Arr<i16>) { Gl::put_11(x, level, a, b, c, w, h, d, format, type_, &Seg::of(v)); }
    pub fn gl_texture_sub_image3_d_iiiiiiiiiiis(x: i32, level: i32, a: i32, b: i32, c: i32, w: i32, h: i32, d: i32, format: i32, type_: i32,
        v: &Arr<i32>) { Gl::put_11(x, level, a, b, c, w, h, d, format, type_, &Seg::of(v)); }
    pub fn gl_clear_tex_image(x: i32, level: i32, format: i32, type_: i32, v: &Buf) {
        {
            unsafe { crate::native::vk_texture_clear(x as _, level as _, format as _, type_ as _, Vk::of(v).ptr() as _) };
        }
    }
    pub fn gl_clear_tex_image_5(x: i32, level: i32, format: i32, type_: i32, v: &Arr<f32>) {
        {
            unsafe { crate::native::vk_texture_clear(x as _, level as _, format as _, type_ as _, Seg::of(v).ptr() as _) };
        }
    }
    pub fn gl_generate_texture_mipmap(x: i32) {
        { unsafe { crate::native::vk_texture_mips(x as _) }; }
    }
    pub fn gl_copy_image_sub_data(a: i32, ta: i32, la: i32, xa: i32, ya: i32, za: i32, b: i32, tb: i32, lb: i32, xb: i32, yb: i32, zb: i32, w: i32, h: i32,
        d: i32) {
        { unsafe { crate::native::vk_texture_copy(a as _, b as _, w as _, h as _) }; }
    }
    pub fn gl_get_texture_image(x: i32, level: i32, format: i32, type_: i32, v: &Buf) {
        { unsafe { crate::native::vk_texture_read(x as _, Vk::of(v).ptr() as _) }; }
    }
    pub fn gl_read_pixels(x: i32, y: i32, w: i32, h: i32, format: i32, type_: i32, v: &Buf) {
        { unsafe { crate::native::vk_texture_read(0 as _, Vk::of(v).ptr() as _) }; }
    }
    pub fn gl_read_buffer(b: i32) {
        // reading always takes the finished picture
    }
    pub fn gl_delete_textures(x: i32) {
        { unsafe { crate::native::vk_texture_delete(x as _) }; }
    }
    pub fn gl_delete_textures_1(a: &Arr<i32>) {
        for x in a.iter() { Gl::gl_delete_textures(x); }
    }
    pub fn gl_bind_texture_unit(unit: i32, x: i32) {
        { unsafe { crate::native::vk_bind_texture(unit as _, x as _) }; }
    }
    pub fn gl_bind_image_texture(unit: i32, x: i32, level: i32, layered: bool, layer: i32, access: i32, f: i32) {
        { unsafe { crate::native::vk_bind_image(unit as _, x as _, level as _) }; }
    }
    // ---- where drawing goes; a multisampled picture stands in for a renderbuffer
    pub fn gl_create_framebuffers() -> i32 {
        { return (unsafe { crate::native::vk_target() }) as i32; }
    }
    pub fn gl_named_framebuffer_texture(f: i32, part: i32, x: i32, level: i32) {
        { unsafe { crate::native::vk_target_part(f as _, part as _, x as _, 0 as _) }; }
    }
    pub fn gl_named_framebuffer_texture_layer(f: i32, part: i32, x: i32, level: i32, layer: i32) {
        { unsafe { crate::native::vk_target_part(f as _, part as _, x as _, layer as _) }; }
    }
    pub fn gl_named_framebuffer_draw_buffers(f: i32, parts: &Arr<i32>) {
        // always all of them
    }
    pub fn gl_named_framebuffer_draw_buffer(f: i32, part: i32) {
        // always all of them
    }
    pub fn gl_named_framebuffer_read_buffer(f: i32, part: i32) {
        // only the first one is ever read
    }
    pub fn gl_check_named_framebuffer_status(f: i32, target: i32) -> i32 { glc::GL_FRAMEBUFFER_COMPLETE }
    pub fn gl_delete_framebuffers(f: i32) {
        { unsafe { crate::native::vk_target_delete(f as _) }; }
    }
    pub fn gl_delete_framebuffers_1(a: &Arr<i32>) {
        for f in a.iter() { Gl::gl_delete_framebuffers(f); }
    }
    pub fn gl_bind_framebuffer(target: i32, f: i32) {
        if target == glc::GL_READ_FRAMEBUFFER { return; }
        { unsafe { crate::native::vk_bind_target(f as _) }; }
    }
    pub fn gl_create_renderbuffers() -> i32 { Gl::gl_create_textures(glc::GL_TEXTURE_2D) }
    pub fn gl_named_renderbuffer_storage_multisample(x: i32, samples: i32, f: i32, w: i32, h: i32) {
        {
            unsafe { crate::native::vk_texture_storage(x as _, f as _, w as _, h as _, 1 as _, 1 as _, samples as _) };
        }
    }
    pub fn gl_named_framebuffer_renderbuffer(f: i32, part: i32, target: i32, x: i32) { Gl::gl_named_framebuffer_texture(f, part, x, 0); }
    pub fn gl_delete_renderbuffers(x: i32) { Gl::gl_delete_textures(x); }
    pub fn gl_clear_color(r: f32, g: f32, b: f32, a: f32) {
        Gl::st().back.set(0, r);
        Gl::st().back.set(1, g);
        Gl::st().back.set(2, b);
        Gl::st().back.set(3, a);
    }
    pub fn gl_clear_depth(z: f64) { Gl::st().far.set(z as f32); }
    pub fn gl_clear(bits: i32) {
        {
            unsafe {
                crate::native::vk_clear((if bits & glc::GL_DEPTH_BUFFER_BIT != 0 { 1 } else { 0 }) as _,
                    (if bits & glc::GL_COLOR_BUFFER_BIT != 0 { -2 } else { -1 }) as _, Gl::st().far.get() as _, Gl::st().back[0] as _, Gl::st().back[1] as _,
                    Gl::st().back[2] as _, Gl::st().back[3] as _)
            };
        }
    }
    pub fn gl_clear_named_framebufferfv(f: i32, what: i32, which: i32, v: &Arr<f32>) {
        if what != glc::GL_COLOR { Ex::new(ExKind::Unsupported).throw(); }
        {
            unsafe { crate::native::vk_bind_target(f as _) };
            unsafe { crate::native::vk_clear(0 as _, which as _, 0. as _, v[0] as _, v[1] as _, v[2] as _, v[3] as _) };
        }
    }
    pub fn gl_blit_named_framebuffer(a: i32, b: i32, x0: i32, y0: i32, x1: i32, y1: i32, X0: i32, Y0: i32, X1: i32, Y1: i32, bits: i32, filter: i32) {
        { unsafe { crate::native::vk_resolve(a as _, b as _) }; }
    }
    // ---- work
    pub fn gl_dispatch_compute(x: i32, y: i32, z: i32) {
        { unsafe { crate::native::vk_dispatch(x as _, y as _, z as _) }; }
    }
    pub fn gl_draw_arrays(mode: i32, first: i32, n: i32) {
        { unsafe { crate::native::vk_draw(first as _, n as _) }; }
    }
    pub fn gl_multi_draw_elements_indirect_count(mode: i32, type_: i32, at: i64, count: i64, most: i32, stride: i32) {
        { unsafe { crate::native::vk_draw_many(1 as _, at as _, count as _, most as _, stride as _) }; }
    }
    pub fn gl_multi_draw_arrays_indirect_count(mode: i32, at: i64, count: i64, most: i32, stride: i32) {
        { unsafe { crate::native::vk_draw_many(0 as _, at as _, count as _, most as _, stride as _) }; }
    }
    pub fn gl_multi_draw_elements_indirect(mode: i32, type_: i32, at: i64, n: i32, stride: i32) {
        { unsafe { crate::native::vk_draw_many(1 as _, at as _, -1 as _, n as _, stride as _) }; }
    }
    // ---- waiting and timing
    pub fn gl_fence_sync(c: i32, flags: i32) -> i64 {
        { return (unsafe { crate::native::vk_fence() }) as i64; }
    }
    pub fn gl_delete_sync(f: i64) {
        // a fence is only a number
    }
    pub fn gl_client_wait_sync(f: i64, flags: i32, nanos: i64) -> i32 {
        {
            return if (unsafe {
                crate::native::vk_wait(f as _, (if flags & glc::GL_SYNC_FLUSH_COMMANDS_BIT != 0 { 1 } else { 0 }) as _, nanos as _)
            }) as i32 != 0 { glc::GL_ALREADY_SIGNALED } else { glc::GL_TIMEOUT_EXPIRED };
        }
    }
    pub fn gl_create_queries(target: i32, a: &Arr<i32>) {
        for i in 0..a.len() { a.set(i, Gl::st().queries.inc()); }
    }
    pub fn gl_query_counter(q: i32, what: i32) {
        { unsafe { crate::native::vk_stamp(q as _) }; }
    }
    pub fn gl_get_query_objecti(q: i32, what: i32) -> i32 {
        { return (unsafe { crate::native::vk_stamp_ready(q as _) }) as i32; }
    }
    pub fn gl_get_query_objecti64(q: i32, what: i32) -> i64 {
        { return (unsafe { crate::native::vk_stamp_value(q as _) }) as i64; }
    }
}

