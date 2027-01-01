#[allow(unused_imports)]
use crate::prelude::*;

/// Draws one frame: GPU culling, cascaded shadows, deferred cel shading, optional ray-traced light, water, effects, temporal upscaling and the interface.
/// A game fills scene (static geometry), vox (ray-traced world), bodies (characters), fx and ui, moves cam and sky, then calls frame().
#[derive(Default)]
#[repr(C)]
pub struct Renderer {
    pub q: Fin<Ref<Quality>>,
    pub scene: Var<Ref<Scene>>,
    pub vox: Fin<Ref<Voxels>>,
    pub bodies: Fin<Ref<Bodies>>,
    pub fx: Fin<Ref<Fx>>,
    pub ui: Fin<Ref<Ui>>,
    pub cam: Fin<Ref<Camera>>,
    pub sky: Fin<Ref<Sky>>,
    /// Per-frame game inputs: light in hand (rgb, radius, position), selected block, player position, screen effects.
    pub held: Fin<Arr<f32>>,
    pub held_pos: Fin<Arr<f32>>,
    pub select: Fin<Arr<f32>>,
    pub player: Fin<Arr<f32>>,
    pub hurt: Var<f32>,
    pub fade: Var<f32>,
    pub grey: Var<f32>,
    /// Distant land shows the blocks it is made of.
    pub blocky: Var<bool>,
    /// Texture arrays the game paints: building blocks and cut-out plants, faces, and close-up natural ground (0 = plain).
    pub block_textures: Var<i32>,
    pub ground_textures: Var<i32>,
    pub surface_maps: Var<i32>,
    /// Materials: occlusion with height and smoothness with the rest, then all four maps in full size; see labpbr.rs.
    pub materials: Var<[i32; 6]>,
    /// What water, falls and foam are drawn with: colour with opacity, slope.
    pub water_pictures: Var<[i32; 2]>,
    /// Rings on water, newest last: place, time, size. And how hard it rains.
    pub rings: std::cell::RefCell<Vec<[f32; 8]>>,
    pub rain: Var<f32>,
    /// What the water holds, for the same places as mist_tex.
    pub tint_tex: Fin<i32>,
    /// Wetness and puddles a test scene asks for, 0 to 1. In play the weather alone decides, see weather_live.
    pub wet: Var<f32>,
    pub puddles: Var<f32>,
    pub looks_buf: Fin<i32>,
    pub face_rects: Fin<Arr<f32>>,
    pub flat: Var<bool>,
    pub mask: Fin<Arr<i8>>,
    pub mask_dirty: Var<bool>,
    pub gpu_ms: Var<f64>,
    pub scale_now: Var<f64>,
    pub W: Var<i32>,
    pub H: Var<i32>,
    pub frame: Var<i32>,
    pub reset: Var<i32>,
    pub ubo: Fin<i32>,
    pub vao: Fin<i32>,
    pub paint: Fin<i32>,
    pub noise3: Fin<i32>,
    pub mask_tex: Fin<i32>,
    pub hiz: Fin<i32>,
    pub cloud_sh: Fin<i32>,
    pub u: Fin<Buf>,
    pub cull: Fin<Ref<gpu::Prog>>,
    pub hiz_p: Fin<Ref<gpu::Prog>>,
    pub solid: Fin<Ref<gpu::Prog>>,
    pub cut: Fin<Ref<gpu::Prog>>,
    pub water: Fin<Ref<gpu::Prog>>,
    pub glass: Fin<Ref<gpu::Prog>>,
    pub grass: Fin<Ref<gpu::Prog>>,
    pub leaf: Fin<Ref<gpu::Prog>>,
    pub body: Fin<Ref<gpu::Prog>>,
    pub sh_solid: Fin<Ref<gpu::Prog>>,
    pub sh_cut: Fin<Ref<gpu::Prog>>,
    pub sh_leaf: Fin<Ref<gpu::Prog>>,
    pub sh_body: Fin<Ref<gpu::Prog>>,
    pub light: Fin<Ref<gpu::Prog>>,
    pub clouds: Fin<Ref<gpu::Prog>>,
    pub cloud_sh_p: Fin<Ref<gpu::Prog>>,
    pub ao: Fin<Ref<gpu::Prog>>,
    pub rt: Fin<Ref<gpu::Prog>>,
    pub atrous: Fin<Ref<gpu::Prog>>,
    pub fx_p: Fin<Ref<gpu::Prog>>,
    pub taa: Fin<Ref<gpu::Prog>>,
    pub bloom_p: Fin<Ref<gpu::Prog>>,
    pub post: Fin<Ref<gpu::Prog>>,
    pub sets: Var<Arr<Ref<Targets>>>,
    pub step: Var<i32>,
    pub hist: Var<Arr<i32>>,
    pub bl: Var<Arr<i32>>,
    pub bl_w: Var<Arr<i32>>,
    pub bl_h: Var<Arr<i32>>,
    pub shadow_tex: Var<i32>,
    pub shadow_fbo: Var<i32>,
    pub shadow_res: Var<i32>,
    pub prev_gi: Var<i32>,
    pub prev_sh: Var<i32>,
    pub prev_cloud: Var<i32>,
    pub prev_cam: Var<Arr<f64>>,
    pub prev_vp: Var<Arr<f32>>,
    pub casc: Fin<Arr<Arr<f64>>>,
    pub hold: Var<f64>,
    pub acc: Var<f64>,
    pub cnt: Var<i32>,
    pub filtered: Fin<Arr<i32>>,
    pub make_surfaces: Fin<Ref<gpu::Prog>>,
    pub surface_texture: Var<i32>,
    pub surface_size: Var<i32>,
    /// First layer of the material library among the block textures, 0 without it.
    pub library_layer: Var<i32>,
    pub cloud_fbo: Fin<i32>,
    pub lut_t: Fin<i32>,
    pub lut_m: Fin<i32>,
    pub lut_s: Fin<i32>,
    pub clear: Fin<i32>,
    pub mist_tex: Fin<i32>,
    pub air_lut: Fin<Ref<gpu::Prog>>,
    pub fog_vol: Fin<Ref<gpu::Prog>>,
    pub luts_done: Var<bool>,
    pub fog_tex: Fin<Arr<i32>>,
    pub fog_w: Var<i32>,
    pub fog_h: Var<i32>,
    pub fog_d: Var<i32>,
    pub fog_fresh: Var<i32>,
    pub mist_at: Fin<Arr<f64>>,
    /// Farthest reach of the viewer's own arms (see Bodies.pass), drawn small right in front of the camera; 0 without.
    pub arms: Var<f32>,
    pub tread: Fin<Arr<f32>>,
    pub treads: Var<i32>,
    pub tread_d: Fin<Arr<f64>>,
    pub glow: Fin<Arr<f32>>,
    pub glows: Var<i32>,
    /// Draws very small and fast, for tests that only look now and then.
    pub sketch: Var<bool>,
    pub ico_tex: Var<i32>,
    pub ico_f: Var<i32>,
    pub ico_g: Var<i32>,
    pub ico_ms: Var<i32>,
    pub ico_md: Var<i32>,
    pub ico_one: Var<i32>,
    pub ico_p: Var<Ref<gpu::Prog>>,
    pub ico_b: Fin<Buf>,
    pub por_f: Var<i32>,
    pub por_g: Var<i32>,
    pub por_ms: Var<i32>,
    pub por_md: Var<i32>,
    pub por_w: Var<i32>,
    pub por_h: Var<i32>,
    pub por_p: Var<Ref<gpu::Prog>>,
    pub ico_dirty: Var<bool>,
}
impl rt::Obj for Renderer {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 109, name: "engine.gfx.Renderer", above: &[] };
    const WALL: u8 = 2;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.scene, to);
        rt::cycles::see(&self.vox, to);
        rt::cycles::see(&self.bodies, to);
        rt::cycles::see(&self.fx, to);
        rt::cycles::see(&self.ui, to);
        rt::cycles::see(&self.cam, to);
        rt::cycles::see(&self.sky, to);
        rt::cycles::see(&self.held, to);
        rt::cycles::see(&self.held_pos, to);
        rt::cycles::see(&self.select, to);
        rt::cycles::see(&self.player, to);
        rt::cycles::see(&self.face_rects, to);
        rt::cycles::see(&self.mask, to);
        rt::cycles::see(&self.u, to);
        rt::cycles::see(&self.cull, to);
        rt::cycles::see(&self.hiz_p, to);
        rt::cycles::see(&self.solid, to);
        rt::cycles::see(&self.cut, to);
        rt::cycles::see(&self.water, to);
        rt::cycles::see(&self.glass, to);
        rt::cycles::see(&self.grass, to);
        rt::cycles::see(&self.leaf, to);
        rt::cycles::see(&self.body, to);
        rt::cycles::see(&self.sh_solid, to);
        rt::cycles::see(&self.sh_cut, to);
        rt::cycles::see(&self.sh_leaf, to);
        rt::cycles::see(&self.sh_body, to);
        rt::cycles::see(&self.light, to);
        rt::cycles::see(&self.clouds, to);
        rt::cycles::see(&self.cloud_sh_p, to);
        rt::cycles::see(&self.ao, to);
        rt::cycles::see(&self.rt, to);
        rt::cycles::see(&self.atrous, to);
        rt::cycles::see(&self.fx_p, to);
        rt::cycles::see(&self.taa, to);
        rt::cycles::see(&self.bloom_p, to);
        rt::cycles::see(&self.post, to);
        rt::cycles::see(&self.sets, to);
        rt::cycles::see(&self.hist, to);
        rt::cycles::see(&self.bl, to);
        rt::cycles::see(&self.bl_w, to);
        rt::cycles::see(&self.bl_h, to);
        rt::cycles::see(&self.prev_cam, to);
        rt::cycles::see(&self.prev_vp, to);
        rt::cycles::see(&self.casc, to);
        rt::cycles::see(&self.filtered, to);
        rt::cycles::see(&self.make_surfaces, to);
        rt::cycles::see(&self.air_lut, to);
        rt::cycles::see(&self.fog_vol, to);
        rt::cycles::see(&self.fog_tex, to);
        rt::cycles::see(&self.mist_at, to);
        rt::cycles::see(&self.tread, to);
        rt::cycles::see(&self.tread_d, to);
        rt::cycles::see(&self.glow, to);
        rt::cycles::see(&self.ico_p, to);
        rt::cycles::see(&self.ico_b, to);
        rt::cycles::see(&self.por_p, to);
    }
}
/// What all of `Renderer` share.
#[derive(Default)]
pub struct RendererStatics { pub STEP: Fin<Arr<f64>>, }
static RENDERER_STATICS: rt::shared::Statics<RendererStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Renderer {
    /// How a block texture layer behaves. The low byte is gloss; add the flags that apply.
    pub const BOARDS: i32 = 0x100;
    pub const EDGE_TINT: i32 = 0x200;
    pub const FULL_TINT: i32 = 0x400;
    pub const CRYSTAL: i32 = 0x800;
    pub const SOLID_CUT: i32 = 0x1000;
    pub const GLOW_LIGHT: i32 = 0x2000;
    pub const GLOW_RUNE: i32 = 0x4000;
    pub const GLOW_FIRE: i32 = 0x8000;
    /// Side length of the mist map.
    pub const MIST: i32 = 128;
    /// Rebuilds geometry memory for the current view distance; the game must then upload its meshes again.
    pub const NEAR: f64 = 0.02;
    /// How far the fog volume reaches, in metres.
    pub const FOG_RANGE: f64 = 520.;
    pub const ICO: i32 = 160;
    #[inline]
    pub fn st() -> &'static RendererStatics { RENDERER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RendererStatics) { Fin::init(&st.STEP, arr![1., 0.87, 0.77, 0.67, 0.58, 0.5, 0.2]); }
    pub fn new(q: &Ref<Quality>) -> Ref<Renderer> {
        let it = Ref::<Renderer>::alloc(); it.construct(q); it
    }
    pub fn construct(&self, q: &Ref<Quality>) {
        Fin::init(&self.cam, Camera::new());
        Fin::init(&self.sky, Sky::new());
        Fin::init(&self.held, Arr::<f32>::new(4));
        Fin::init(&self.held_pos, Arr::<f32>::new(3));
        Fin::init(&self.select, arr![0., 0., 0., -1.]);
        Fin::init(&self.player, Arr::<f32>::new(3));
        Fin::init(&self.looks_buf, Gpu::buffer(6144 + 24 * 32));
        Fin::init(&self.face_rects, Arr::<f32>::new(64));
        Fin::init(&self.mask, Arr::<i8>::new(64 * 64));
        self.mask_dirty.set(true);
        self.scale_now.set(1.);
        self.reset.set(2);
        Fin::init(&self.u, Buf::new_big(16384).little());
        self.sets.set(Arr::<Ref<Targets>>::new(Renderer::st().STEP.len()));
        self.hist.set(Arr::<i32>::new(2));
        self.bl.set(Arr::<i32>::new(0));
        self.prev_cam.set(Arr::NULL);
        Fin::init(&self.casc, Arr::<Arr<f64>>::new(4));
        Fin::init(&self.filtered, Arr::<i32>::new(5));
        Fin::init(&self.fog_tex, Arr::<i32>::new(3));
        self.fog_fresh.set(2);
        Fin::init(&self.mist_at, arr![0., 0., 1., 0.]);
        Fin::init(&self.tread, Arr::<f32>::new(96));
        Fin::init(&self.tread_d, Arr::<f64>::new(24));
        Fin::init(&self.glow, Arr::<f32>::new(64));
        Fin::init(&self.ico_b, Buf::new(Renderer::ICO * Renderer::ICO * 4));
        Fin::init(&self.make_surfaces, Gpu::prog(&s!(""), &arr![s!("surfaces.comp")]));
        Fin::init(&self.q, q.clone());
        self.update_surfaces();
        Fin::init(&self.vao, Gl::gl_create_vertex_arrays());
        Gl::gl_bind_vertex_array(self.vao.get());
        Gl::gl_clip_control(glc::GL_LOWER_LEFT, glc::GL_ZERO_TO_ONE);
        Gl::gl_enable(glc::GL_TEXTURE_CUBE_MAP_SEAMLESS);
        Fin::init(&self.ubo, Gpu::buffer(16384));
        Fin::init(&self.lut_t, Gpu::tex(glc::GL_RGBA16F, 256, 64, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.lut_m, Gpu::tex(glc::GL_RGBA16F, 32, 32, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.lut_s, Gpu::tex(glc::GL_RGBA16F, 192, 128, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.clear, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_RGBA16F, 1, 1, 1, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Gl::gl_clear_tex_image_5(self.clear.get(), 0, glc::GL_RGBA, glc::GL_FLOAT, &arr![0., 0., 0., 1.]);
        Fin::init(&self.tint_tex, Gpu::tex(glc::GL_RGBA8, Renderer::MIST, Renderer::MIST, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.mist_tex, Gpu::tex(glc::GL_RG16F, Renderer::MIST, Renderer::MIST, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.air_lut, Gpu::prog(&s!(""), &arr![s!("airlut.comp")]));
        Fin::init(&self.fog_vol, Gpu::prog(&s!(""), &arr![s!("fogvol.comp")]));
        Fin::init(&self.paint, Paint::paint());
        Fin::init(&self.noise3, Paint::volume());
        Fin::init(&self.mask_tex, Gpu::tex(glc::GL_R8UI, 64, 64, 1, glc::GL_NEAREST, glc::GL_REPEAT));
        Fin::init(&self.hiz, Gpu::tex(glc::GL_R32F, 1024, 512, 10, glc::GL_NEAREST, glc::GL_CLAMP_TO_EDGE));
        Fin::init(&self.cloud_sh, Gpu::tex(glc::GL_R8, 1024, 1024, 1, glc::GL_LINEAR, glc::GL_REPEAT));
        Fin::init(&self.cull, Gpu::prog(&s!(""), &arr![s!("cull.comp")]));
        Fin::init(&self.hiz_p, Gpu::prog(&s!(""), &arr![s!("hiz.comp")]));
        Fin::init(&self.solid, Gpu::prog(&s!(""), &arr![s!("mesh.vert"), s!("gbuf.frag")]));
        Fin::init(&self.cut, self.solid.clone());
        Fin::init(&self.water, Gpu::prog(&s!(""), &arr![s!("mesh.vert"), s!("water.frag")]));
        Fin::init(&self.glass, Gpu::prog(&s!("GLASS"), &arr![s!("mesh.vert"), s!("glass.frag")]));
        Fin::init(&self.grass, Gpu::prog(&s!("GRASS"), &arr![s!("foliage.vert"), s!("foliage.frag")]));
        Fin::init(&self.leaf, Gpu::prog(&s!("LEAF"), &arr![s!("foliage.vert"), s!("foliage.frag")]));
        Fin::init(&self.body, Gpu::prog(&s!(""), &arr![s!("body.vert"), s!("body.frag")]));
        Fin::init(&self.sh_solid, Gpu::prog(&s!("SHADOW"), &arr![s!("mesh.vert"), s!("shadow.frag")]));
        Fin::init(&self.sh_cut, self.sh_solid.clone());
        Fin::init(&self.sh_leaf, Gpu::prog(&s!("SHADOW LEAF"), &arr![s!("foliage.vert"), s!("foliage.frag")]));
        Fin::init(&self.sh_body, Gpu::prog(&s!("SHADOW"), &arr![s!("body.vert"), s!("body.frag")]));
        Fin::init(&self.light, Gpu::prog(&s!(""), &arr![s!("fs.vert"), s!("light.frag")]));
        Fin::init(&self.clouds, Gpu::prog(&s!(""), &arr![s!("clouds.comp")]));
        Fin::init(&self.cloud_sh_p, Gpu::prog(&s!(""), &arr![s!("fs.vert"), s!("cloudsh.frag")]));
        Fin::init(&self.ao, Gpu::prog(&s!(""), &arr![s!("ao.comp")]));
        Fin::init(&self.rt, Gpu::prog(&s!(""), &arr![s!("rt.comp")]));
        Fin::init(&self.atrous, Gpu::prog(&s!(""), &arr![s!("atrous.comp")]));
        Fin::init(&self.fx_p, Gpu::prog(&s!(""), &arr![s!("fx.vert"), s!("fx.frag")]));
        Fin::init(&self.taa, Gpu::prog(&s!(""), &arr![s!("taa.comp")]));
        Fin::init(&self.bloom_p, Gpu::prog(&s!(""), &arr![s!("bloom.comp")]));
        Fin::init(&self.post, Gpu::prog(&s!(""), &arr![s!("fs.vert"), s!("post.frag")]));
        Fin::init(&self.vox, Voxels::new());
        Fin::init(&self.bodies, Bodies::new());
        Fin::init(&self.fx, Fx::new());
        self.fx.paint();
        Fin::init(&self.ui, Ui::new());
        Fin::init(&self.cloud_fbo, Gpu::fbo(0, &arr![self.cloud_sh.get()]));
        self.new_scene();
    }
    /// Whatever is painted like fire glows.
    pub fn looks(&self, per_layer: &Arr<i32>) { Gl::gl_named_buffer_sub_data_3(self.looks_buf.get(), 0, &per_layer.copy_of(512)); }
    /// The small copies of all materials, and the large ones of those close by: colour, slope, occlusion with height, smoothness with the rest.
    pub fn set_materials(&self, base: [i32; 4], large: [i32; 4]) {
        self.block_textures.set(base[0]);
        self.surface_maps.set(base[1]);
        self.materials.set([base[2], base[3], large[0], large[1], large[2], large[3]]);
    }
    /// Where each material lies: layer of the small copy << 16, how far the large one is faded in << 8, its place plus one.
    pub fn material_slots(&self, t: &[i32]) { Gl::gl_named_buffer_sub_data_3(self.looks_buf.get(), 2048, &Arr::from_vec(t.to_vec())); }
    /// A ring spreads on the water at a place: 0.2 for a hand, 1 for somebody who jumps in.
    pub fn ripple(&self, x: f64, y: f64, z: f64, size: f64) {
        let mut r = self.rings.borrow_mut();
        if r.len() >= 24 {
            r.remove(0);
        }
        r.push([x as f32, y as f32, z as f32, (self.sky.clock.get() as f64 % 3600.) as f32, size as f32, 0., 0., 0.]);
    }
    /// Gives the rings that still spread to the shaders; returns what they want to know as well.
    fn spread(&self) -> Arr<f64> {
        let now = (self.sky.clock.get() as f64 % 3600.) as f32;
        let mut r = self.rings.borrow_mut();
        r.retain(|q| now >= q[3] && now - q[3] < 1.6 + q[4]);
        if !r.is_empty() {
            let bits: Vec<i32> = r.iter().flatten().map(|v| v.to_bits() as i32).collect();
            Gl::gl_named_buffer_sub_data_3(self.looks_buf.get(), 6144, &Arr::from_vec(bits));
        }
        arr![r.len() as f64, self.rain.get() as f64, if self.water_pictures.get()[0] != 0 { 1. } else { 0. }, 0.]
    }
    pub fn material_means(&self, t: &[i32]) { Gl::gl_named_buffer_sub_data_3(self.looks_buf.get(), 4096, &Arr::from_vec(t.to_vec())); }
    pub fn bind_materials(&self) {
        Renderer::tex(0, self.block_textures.get());
        Renderer::tex(29, self.surface_maps.get());
        for (i, t) in self.materials.get().into_iter().enumerate() { Renderer::tex(35 + i as i32, t); }
        let w = self.water_pictures.get();
        for i in 0..2 { Renderer::tex(42 + i, if w[0] != 0 { w[i as usize] } else { self.surface_maps.get() }); }
        Gl::gl_bind_buffer_base(glc::GL_SHADER_STORAGE_BUFFER, 13, self.looks_buf.get());
    }
    /// Sets how ground and walls are filtered, whenever the option or one of the pictures is another.
    pub fn filter(&self) {
        let now: Arr<i32> = arr![self.q.filtering.get(), self.block_textures.get(), self.ground_textures.get(), self.surface_maps.get(),
            self.surface_texture.get()];
        let usual: Arr<i32> = arr![0, 8, 8, 4, 4];
        if Arr::same_all(&now, &self.filtered) { return; }
        now.copy_to(0, &self.filtered, 0, 5);
        for i in 1..5 {
            if now[i] != 0 {
                Gl::gl_texture_parameterf(now[i], glc::GL_TEXTURE_MAX_ANISOTROPY,
                    (if self.q.filtering.get() == 0 { usual[i] } else { self.q.filtering.get() }) as f32);
            }
        }
    }
    // Unit 32 is independent of the colour/trim sheets on 10 and 18.
    pub fn update_surfaces(&self) {
        let size: i32 = self.q.material_size();
        if size == self.surface_size.get() { return; }
        let levels: i32 = trailing_zeros(size) + 1;
        let next: i32 = Gpu::tex(glc::GL_RGBA8, size, size, levels, glc::GL_LINEAR, glc::GL_REPEAT);
        Gl::gl_texture_parameterf(next, glc::GL_TEXTURE_MAX_ANISOTROPY, 4.);
        // Read once per quality change. Release the source after baking the four channels.
        let mut source: i32 = 0;
        {
            let end = attempt(|| -> Flow<()> {
                let pixels: Buf = Gpu::picture(&Gpu::st().res.peek().resolve(&s!("surfaces.png")));
                {
                    let end = attempt(|| -> Flow<()> {
                        let side: i32 = ((pixels.remaining() / 4) as f64).sqrt() as i32;
                        if side * side * 4 != pixels.remaining() || side < 64 { Ex::text(ExKind::Io,
                            &s!("Expected four material swatches in a square")).throw(); }
                        source = Gpu::tex(glc::GL_RGBA8, side, side, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE);
                        Gl::gl_texture_sub_image2_d(source, 0, 0, 0, side, side, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &pixels);
                        Renderer::tex(34, source);
                        #[allow(unreachable_code)] Flow::On
                    });
                    ();
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::info(&cat!("Using procedural materials: ", e.get_message())); }
                Err(e) => e.throw(),
            }
        }
        self.make_surfaces.use_().i(&s!("hasSwatches"), if source == 0 { 0 } else { 1 });
        Renderer::img(0, next, glc::GL_RGBA8);
        Gpu::dispatch(size, size);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_UPDATE_BARRIER_BIT | glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        if source != 0 { Gl::gl_delete_textures(source); }
        Gl::gl_generate_texture_mipmap(next);
        Renderer::tex(32, next);
        if self.surface_texture.get() != 0 { Gl::gl_delete_textures(self.surface_texture.get()); }
        self.surface_texture.set(next);
        self.surface_size.set(size);
        self.cut();
        Log::info(&cat!("Shared model materials: ", size, " px, four packed channels"));
    }
    pub fn copy_scene(&self, T: &Ref<Targets>) {
        Gl::gl_copy_image_sub_data(T.hdr.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.hdr_c.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.w.get(), T.h.get(), 1);
        Renderer::tex(11, T.hdr_c.get());
    }
    /// Glass, crystal and ice on one side of the water: 0 what is seen through its surface, 1 the rest. First what has a body and hides
    /// things (it reads the copied scene), then the light all clear panes let through, then what they throw back. The last two give the same result in any
    /// order.
    pub fn glass(&self, side: i32) {
        self.bind_materials();
        // the fog uses one of these places too
        self.scene.peek().bind();
        Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
        Gl::gl_enable(glc::GL_CULL_FACE);
        for mode in 0..3 {
            if mode == 1 {
                Gl::gl_depth_mask(false);
                Gl::gl_enable(glc::GL_BLEND);
                Gl::gl_blend_func(glc::GL_ZERO, glc::GL_SRC_COLOR);
            }
            if mode == 2 { Gl::gl_blend_func(glc::GL_ONE, glc::GL_ONE); }
            self.glass.use_().i(&s!("uMode"), mode).i(&s!("uSide"), side).i(&s!("uClear"), self.q.glass_level()).i(&s!("uMirror"), self.q.mirror_level());
            self.scene.peek().draw_indexed(0, 2);
            self.scene.peek().draw_indexed(1, 2);
        }
        Gl::gl_depth_mask(true);
        Gl::gl_disable(glc::GL_BLEND);
        Gl::gl_disable(glc::GL_CULL_FACE);
    }
    /// Tells the fog where valleys and damp places are: height of the valley floor and dampness (0 to 1) for MIST x MIST points of a square with the given
    /// corner and size.
    pub fn mist(&self, floor_and_damp: &Arr<f32>, tint: &Arr<i8>, x: f64, z: f64, size: f64) {
        Gl::gl_texture_sub_image2_d(self.tint_tex.get(), 0, 0, 0, Renderer::MIST, Renderer::MIST, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &Buf::of(tint));
        let b: Floats = Floats::of(&Buf::new_big(floor_and_damp.len() * 4).little()).write(floor_and_damp).flip();
        Gl::gl_texture_sub_image2_d_9(self.mist_tex.get(), 0, 0, 0, Renderer::MIST, Renderer::MIST, glc::GL_RG, glc::GL_FLOAT, &b);
        self.mist_at.set(0, x);
        self.mist_at.set(1, z);
        self.mist_at.set(2, size);
        self.mist_at.set(3, 1.);
    }
    pub fn fog(&self, f: i32) {
        if !self.q.shafts.get() || self.sky.underwater.get() {
            Renderer::tex(28, self.clear.get());
            self.fog_fresh.set(2);
            return;
        }
        let w: i32 = arr![96, 128, 160, 192][self.q.preset.get()];
        let h: i32 = w * 9 / 16;
        let d: i32 = arr![40, 56, 64, 80][self.q.preset.get()];
        if w != self.fog_w.get() || d != self.fog_d.get() {
            if self.fog_tex[0] != 0 { Gl::gl_delete_textures_1(&self.fog_tex); }
            for i in 0..3 {
                self.fog_tex.set(i, Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_RGBA16F, w, h, d, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            }
            self.fog_w.set(w);
            self.fog_h.set(h);
            self.fog_d.set(d);
            self.fog_fresh.set(2);
        }
        self.fog_vol.use_().i(&s!("uMode"), 0).i(&s!("uFresh"), if self.fog_fresh.get() > 0 { 1 } else { 0 }).i(&s!("uSprays"),
            self.sky.sprays.get()).fv4(&s!("uSpray"), &self.sky.spray);
        for i in 0..8 { self.fog_vol.f(&cat!("uSprayD[", i, "]"), &arr![self.sky.spray_density[i] as f64]); }
        if self.fog_fresh.get() > 0 { self.fog_fresh.sub(1); }
        Renderer::tex(29, self.fog_tex[1 - f]);
        Renderer::tex(30, self.mist_tex.get());
        Gl::gl_bind_image_texture(0, self.fog_tex[f], 0, true, 0, glc::GL_WRITE_ONLY, glc::GL_RGBA16F);
        Gpu::dispatch(w, h);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        self.fog_vol.i(&s!("uMode"), 1);
        Renderer::tex(29, self.fog_tex[f]);
        Gl::gl_bind_image_texture(0, self.fog_tex[2], 0, true, 0, glc::GL_WRITE_ONLY, glc::GL_RGBA16F);
        Gpu::dispatch(w, h);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Renderer::tex(28, self.fog_tex[2]);
    }
    /// Grass gives way around this point (relative to the camera); lying presses it flat. Only the 24 nearest count; call every frame.
    pub fn tread(&self, x: f64, y: f64, z: f64, r: f64, lying: bool) {
        let d: f64 = x * x + y * y + z * z;
        if d > (34 * 34) as f64 { return; }
        let mut at: i32 = self.treads.get();
        if at == 24 {
            at = 0;
            for i in 1..24 {
                if self.tread_d[i] > self.tread_d[at] { at = i; }
            }
            if self.tread_d[at] < d { return; }
        } else { self.treads.add(1); }
        self.tread_d.set(at, d);
        self.tread.set(at * 4, x as f32);
        self.tread.set(at * 4 + 1, y as f32);
        self.tread.set(at * 4 + 2, z as f32);
        self.tread.set(at * 4 + 3, (if lying { -r } else { r }) as f32);
    }
    pub fn untread(&self) { self.treads.set(0); }
    pub fn new_scene(&self) {
        if !self.scene.peek().is_null() { self.scene.peek().dispose(); }
        // The heaps grow as needed. Avoid reserving a full cave budget just to show the title.
        let factor: f64 = if self.q.preset.get() == 0 { 0.32 } else if self.q.preset.get() == 1 { 0.60 } else { 1. };
        let n: f64 = PI * (self.q.view_chunks.get() as f64 + 1.5).powf(2.) * factor;
        self.scene.set(Scene::new(6144, (n * 26000. + factor * 16000000.) as i64, (n * 39000. + factor * 24000000.) as i64, (n * 9000. + 200000.) as i64,
            (n * 2600. + 1500000.) as i64));
        // a chunk needs about 20000 vertices, and 100000 more near the camera for its caves
    }
    pub fn resize(&self, w: i32, h: i32) {
        if w == self.W.get() && h == self.H.get() || w <= 0 || h <= 0 { return; }
        self.W.set(w);
        self.H.set(h);
        for i in 0..6 {
            if !self.sets.peek()[i].is_null() {
                self.sets.peek()[i].free();
                self.sets.peek().set(i, Ref::NULL);
            }
        }
        if self.hist.peek()[0] != 0 { Gl::gl_delete_textures_1(self.hist.peek()); }
        if self.bl.peek().len() > 0 { Gl::gl_delete_textures_1(self.bl.peek()); }
        for i in 0..2 { self.hist.get().set(i, Gpu::tex(glc::GL_RGBA16F, w, h, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE)); }
        self.bl.set(Arr::<i32>::new(11));
        self.bl_w.set(Arr::<i32>::new(6));
        self.bl_h.set(Arr::<i32>::new(6));
        for i in 0..6 {
            self.bl_w.peek().set(i, max(1, w >> i + 1));
            self.bl_h.peek().set(i, max(1, h >> i + 1));
            self.bl.get().set(i, Gpu::tex(glc::GL_R11F_G11F_B10F, self.bl_w.peek()[i], self.bl_h.peek()[i], 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            if i < 5 {
                self.bl.get().set(6 + i, Gpu::tex(glc::GL_R11F_G11F_B10F, self.bl_w.peek()[i], self.bl_h.peek()[i], 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            }
        }
        self.reset.set(2);
        self.prev_gi.set(self.prev_cloud.put(0));
    }
    pub fn cut(&self) {
        self.reset.set(2);
        self.prev_gi.set(0);
        self.prev_cloud.set(0);
        self.prev_cam.set(Arr::NULL);
    }
    pub fn targets(&self, dt: f64) -> Ref<Targets> {
        // dynamic resolution: watch GPU time and step down before frames are missed, step up only with clear headroom
        let budget: f64 = 1000. / self.q.target_fps.get() as f64 * 0.86;
        let m: Map<Str, f64> = Gpu::timings();
        let mut t: f64 = 0.;
        for v in m.values().iter() { t += v; }
        self.gpu_ms.set(t);
        let mut base: i32 = 0;
        while base < 5 && Renderer::st().STEP[base] * 100. > self.q.render_scale.get() as f64 + 0.5 { base += 1; }
        if !self.q.dynamic.get() { self.step.set(base); } else {
            self.step.set(max(self.step.get(), base));
            self.hold.add(dt);
            if self.hold.get() > 0.35 && self.frame.get() > 60 {
                if t > budget && self.step.get() < 5 {
                    self.step.add(1);
                    self.hold.set(-0.4);
                } else if self.step.get() > base && t * (Renderer::st().STEP[self.step.get() - 1] / Renderer::st().STEP[self.step.get()]).powf(1.75) < budget * 0.88 && self.hold.get() > 1.4 {
                    self.step.sub(1);
                    self.hold.set(-0.4);
                }
            }
        }
        if self.sketch.get() { self.step.set(Renderer::st().STEP.len() - 1); }
        self.scale_now.set(Renderer::st().STEP[self.step.get()]);
        if self.sets.peek()[self.step.get()].is_null() {
            self.sets.get().set(self.step.get(), Targets::new(round(self.W.get() as f64 * Renderer::st().STEP[self.step.get()]) as i32,
                round(self.H.get() as f64 * Renderer::st().STEP[self.step.get()]) as i32));
        }
        self.sets.peek()[self.step.get()].clone()
    }
    pub fn v4(&self, a: f64, b: f64, c: f64, d: f64) { self.u.put_float(a as f32).put_float(b as f32).put_float(c as f32).put_float(d as f32); }
    pub fn m4(&self, m: &Arr<f32>) {
        for f in m.iter() { self.u.put_float(f); }
    }
    pub fn hal(mut i: i32, b: i32) -> f64 {
        let mut f: f64 = 1.;
        let mut r: f64 = 0.;
        while i > 0 {
            f /= b as f64;
            r += f * (i % b) as f64;
            i /= b;
        }
        r
    }
    /// Adds a moving light for the next frame (up to eight; the farthest are left out). Position relative to the camera, colour in light units, reach in
    /// metres.
    pub fn glow(&self, x: f64, y: f64, z: f64, r: f64, g: f64, b: f64, reach: f64) {
        let mut k: i32 = self.glows.get();
        if k == 8 {
            let mut far: f64 = x * x + y * y + z * z;
            k = -1;
            for i in 0..8 {
                let d: f64 = (self.glow[i * 8] * self.glow[i * 8] + self.glow[i * 8 + 1] * self.glow[i * 8 + 1] + self.glow[i * 8 + 2] * self.glow[i * 8
                    + 2]) as f64;
                if d > far {
                    far = d;
                    k = i;
                }
            }
            if k < 0 { return; }
        } else { self.glows.add(1); }
        k *= 8;
        self.glow.set(k, x as f32);
        self.glow.set(k + 1, y as f32);
        self.glow.set(k + 2, z as f32);
        self.glow.set(k + 3, reach as f32);
        self.glow.set(k + 4, r as f32);
        self.glow.set(k + 5, g as f32);
        self.glow.set(k + 6, b as f32);
    }
    pub fn frame(&self, dt: f64) {
        self.update_surfaces();
        self.filter();
        let T: Ref<Targets> = self.targets(dt);
        self.frame.add(1);
        self.sky.clock.add(dt);
        let hw: i32 = T.hw.get();
        let hh: i32 = T.hh.get();
        let cx: f64 = self.cam.x.get();
        let cy: f64 = self.cam.y.get();
        let cz: f64 = self.cam.z.get();
        if self.shadow_res.get() != self.q.shadow_size.get() {
            if self.shadow_tex.get() != 0 { Gl::gl_delete_textures(self.shadow_tex.get()); }
            self.shadow_res.set(self.q.shadow_size.get());
            self.shadow_tex.set(Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_DEPTH_COMPONENT32F, self.shadow_res.get(), self.shadow_res.get(), 4, 1,
                glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            Gl::gl_texture_parameteri(self.shadow_tex.get(), glc::GL_TEXTURE_COMPARE_MODE, glc::GL_COMPARE_REF_TO_TEXTURE);
            Gl::gl_texture_parameteri(self.shadow_tex.get(), glc::GL_TEXTURE_COMPARE_FUNC, glc::GL_LEQUAL);
            if self.shadow_fbo.get() == 0 { self.shadow_fbo.set(Gl::gl_create_framebuffers()); }
            Gl::gl_named_framebuffer_draw_buffer(self.shadow_fbo.get(), glc::GL_NONE);
            self.casc.fill(Arr::NULL);
        }
        // ---- camera and cascades
        let P: Arr<f32> = M4::persp(self.cam.fov.get(), self.W.get() as f64 / self.H.get() as f64, Renderer::NEAR);
        let V: Arr<f32> = M4::view(self.cam.yaw.get(), self.cam.pitch.get(), self.cam.roll.get());
        let VPn: Arr<f32> = M4::mul(&P, &V);
        let jn: i32 = self.frame.get() % 16 + 1;
        let jx: f64 = Renderer::hal(jn, 2) - 0.5;
        let jy: f64 = Renderer::hal(jn, 3) - 0.5;
        let Pj: Arr<f32> = P.copy();
        Pj.set(8, (-2. * jx / T.w.get() as f64) as f32);
        Pj.set(9, (-2. * jy / T.h.get() as f64) as f32);
        let VP: Arr<f32> = M4::mul(&Pj, &V);
        let prev: Arr<f32> = if self.prev_cam.peek().is_null() { VPn.clone() } else {
            M4::mul(self.prev_vp.peek(), &M4::translate(cx - self.prev_cam.peek()[0], cy - self.prev_cam.peek()[1], cz - self.prev_cam.peek()[2]))
        };
        let L: Arr<f32> = self.sky.sun.clone();
        let r: Arr<f64> = arr![L[2] as f64, 0., -L[0] as f64];
        let n: f64 = hypot(r[0], r[2]);
        if n < 1e-4 {
            r.set(0, 1.);
            r.set(2, 0.);
        } else {
            r.div(0, n);
            r.div(2, n);
        }
        let up: Arr<f64> = arr![L[1] as f64 * r[2], L[2] as f64 * r[0] - L[0] as f64 * r[2], -L[1] as f64 * r[0]];
        let ext: Arr<f64> = arr![(if self.q.shadow_distance.get() > 200. { 17 } else { 14 }) as f64, 52., 160., max(self.q.shadow_distance.get(), 170.) as f64];
        let draw: Arr<bool> = Arr::<bool>::new(4);
        let sh: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(4);
        for i in 0..4 {
            if !self.q.sun_shadows.get() {
                // no place lies in this one, so nothing is in its shade
                self.casc.set(i, Arr::NULL);
                sh.set(i, Arr::<f32>::new(16));
                sh[i].set(12, 9.);
                sh[i].set(15, 1.);
                continue;
            }
            draw.set(i, i < 2 || self.casc[i].is_null() || i == 2 && self.frame.get() % 3 == 1 || i == 3 && self.frame.get() % 9 == 2);
            if draw[i] {
                let k: f64 = ext[i] * (if i < 3 { 0.62 } else { 0.3 });
                let ax: f64 = cx + self.cam.fx() * k;
                let ay: f64 = cy + self.cam.fy() * k * 0.6;
                let az: f64 = cz + self.cam.fz() * k;
                let tx: f64 = 2. * ext[i] / self.shadow_res.get() as f64;
                let mut a: f64 = ax * r[0] + az * r[2];
                let mut b: f64 = ax * up[0] + ay * up[1] + az * up[2];
                let d: f64 = ax * L[0] as f64 + ay * L[1] as f64 + az * L[2] as f64;
                a = (a / tx).floor() * tx;
                b = (b / tx).floor() * tx;
                self.casc.set(i, arr![a, b, d, r[0], r[2], up[0], up[1], up[2], L[0] as f64, L[1] as f64, L[2] as f64]);
            }
            let c: Arr<f64> = self.casc[i].clone();
            let e: f64 = 2. * ext[i];
            let D: f64 = ext[i] * 2. + 260.;
            let m: Arr<f32> = Arr::<f32>::new(16);
            m.set(0, (c[3] / e) as f32);
            m.set(8, (c[4] / e) as f32);
            m.set(12, ((cx * c[3] + cz * c[4] - c[0]) / e + 0.5) as f32);
            m.set(1, (c[5] / e) as f32);
            m.set(5, (c[6] / e) as f32);
            m.set(9, (c[7] / e) as f32);
            m.set(13, ((cx * c[5] + cy * c[6] + cz * c[7] - c[1]) / e + 0.5) as f32);
            m.set(2, (-c[8] / D) as f32);
            m.set(6, (-c[9] / D) as f32);
            m.set(10, (-c[10] / D) as f32);
            m.set(14, (-(cx * c[8] + cy * c[9] + cz * c[10] - c[2]) / D + 0.5) as f32);
            m.set(15, 1.);
            sh.set(i, m.clone());
        }
        let ix: i32 = cx.floor() as i32;
        let iy: i32 = cy.floor() as i32;
        let iz: i32 = cz.floor() as i32;
        self.u.clear();
        self.m4(&VP);
        self.m4(&VPn);
        self.m4(&M4::inv(&VP));
        self.m4(&prev);
        for m in sh.slice() { self.m4(m); }
        self.v4(cx, cy, cz, self.sky.clock.get() % 3600.);
        self.v4(cx - ix as f64, cy - iy as f64, cz - iz as f64, if self.arms.get() > 0. { Renderer::NEAR / self.arms.get() as f64 } else { 0. });
        self.u.put_int(ix).put_int(iy).put_int(iz).put_int(self.frame.get());
        self.v4(L[0] as f64, L[1] as f64, L[2] as f64, self.sky.day.get() as f64);
        self.f3_2(&self.sky.sun_col, self.q.sunlight.get() as f64);
        self.f3_2(&self.sky.amb, self.q.skylight.get() as f64);
        self.f3_2(&self.sky.gnd, self.q.skylight.get() as f64);
        self.f3(&self.sky.zen);
        self.f3(&self.sky.hor);
        self.f3(&self.sky.glow);
        self.v4(self.sky.sun_real[0] as f64, self.sky.sun_real[1] as f64, self.sky.sun_real[2] as f64, self.sky.stars.get() as f64);
        self.v4(0., self.sky.cave.get() as f64, (if self.sky.underwater.get() { 1 } else { 0 }) as f64, (self.q.rays.get() * self.sky.shaft.get()) as f64);
        self.v4(self.held[0] as f64, self.held[1] as f64, self.held[2] as f64, self.held[3] as f64);
        self.v4(self.held_pos[0] as f64, self.held_pos[1] as f64, self.held_pos[2] as f64, self.glows.get() as f64);
        self.v4(self.select[0] as f64, self.select[1] as f64, self.select[2] as f64, self.select[3] as f64);
        self.v4(self.sky.wind_dir.get().cos(), self.sky.wind_dir.get().sin(), self.sky.wind.get() as f64, (if self.flat.get() { 1 } else { 0 }) as f64);
        self.v4(T.w.get() as f64, T.h.get() as f64, 1. / T.w.get() as f64, 1. / T.h.get() as f64);
        self.v4(self.q.grass_distance.get() as f64, self.q.foliage_distance.get() as f64, self.q.brightness.get() as f64, 0.);
        self.v4((if self.q.rt_light.get() { 1 } else { 0 }) as f64, (if self.q.rt_shadows.get() && self.q.sun_shadows.get() { 1 } else { 0 }) as f64,
            (if self.q.rt_reflections.get() { 1 } else { 0 }) as f64, if self.q.ao.get() { if self.q.rt_light.get() { 0.7 } else { 1. } } else { 0. });
        self.v4(self.q.rt_rays.get() as f64, self.q.rt_steps.get() as f64, self.q.rt_bounce.get() as f64, self.q.rt_range.get() as f64);
        self.v4(if self.q.bloom.get() { 0.16 * self.q.glow.get() as f64 } else { 0. }, self.q.saturation.get() as f64, self.q.sharpen.get() as f64,
            (if self.q.outlines.get() { 1 } else { 0 }) as f64);
        self.v4(self.sky.sea_level.get() as f64, if self.q.clouds.get() { max(0., min(1.2,
            (self.sky.cloud_cover.get() * self.q.cloud_amount.get()) as f64)) } else { 0. }, self.sky.cloud_base.get() as f64, (self.sky.cloud_base.get()
            + (self.sky.cloud_top.get() - self.sky.cloud_base.get()) * self.q.cloud_height.get()) as f64);
        self.v4(self.player[0] as f64, self.player[1] as f64, self.player[2] as f64, self.library_layer.get() as f64);
        self.v4((self.sky.haze.get() * self.q.haze.get()) as f64, (self.sky.mist.get() * self.q.mist.get()) as f64, self.sky.mist_height.get() as f64,
            self.sky.rays.get() as f64 * (0.35 + 0.65 * self.q.rays.get() as f64));
        self.v4(Renderer::FOG_RANGE, if self.q.cloud_shade.get() { 0.85 } else { 0. }, if self.q.clouds.get() { self.sky.cirrus.get() as f64 * min(1.5,
            self.q.cloud_amount.get() as f64) } else { 0. }, (if self.blocky.get() { 1 } else { 0 }) as f64);
        self.v4(self.mist_at[0], self.mist_at[1], 1. / self.mist_at[2], self.mist_at[3]);
        for i in (0..64).step_by(4) {
            self.v4(self.glow[i] as f64, self.glow[i + 1] as f64, self.glow[i + 2] as f64, self.glow[i + 3] as f64);
        }
        self.v4(self.wet.get() as f64, self.puddles.get() as f64, self.q.relief_level() as f64, self.q.shine_level() as f64);
        self.glows.set(0);
        crate::weather_live::uniforms(self);
        self.u.flip();
        Gl::gl_named_buffer_sub_data(self.ubo.get(), 0, &self.u);
        Gl::gl_bind_buffer_base(glc::GL_UNIFORM_BUFFER, 0, self.ubo.get());
        if self.mask_dirty.get() {
            let mb: Buf = Buf::new_big(4096).put_bytes(&self.mask).flip();
            Gl::gl_texture_sub_image2_d(self.mask_tex.get(), 0, 0, 0, 64, 64, glc::GL_RED_INTEGER, glc::GL_UNSIGNED_BYTE, &mb);
            self.mask_dirty.set(false);
        }
        self.vox.update(ix, iz);
        Gl::gl_bind_vertex_array(self.vao.get());
        Gl::gl_bind_vertex_array(self.vao.get());
        Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
        Renderer::tex(0, self.block_textures.get());
        Renderer::tex(1, self.paint.get());
        Renderer::tex(2, self.shadow_tex.get());
        Renderer::tex(17, self.mask_tex.get());
        if self.ground_textures.get() == 0 {
            self.ground_textures.set(Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, 1, 1, 32, 1, glc::GL_LINEAR, glc::GL_REPEAT));
            Gl::gl_clear_tex_image_5(self.ground_textures.get(), 0, glc::GL_RGBA, glc::GL_FLOAT, &arr![0.5, 0.5, 0.5, 0.5]);
        }
        Renderer::tex(24, self.ground_textures.get());
        self.bind_materials();
        Renderer::tex(19, self.cloud_sh.get());
        Renderer::tex(20, self.noise3.get());
        self.vox.bind();
        Gl::gl_disable(glc::GL_BLEND);
        Gl::gl_enable(glc::GL_DEPTH_TEST);
        self.bodies.prepare_2(&VP, &sh);
        // ---- culling and shadows
        Gpu::time(&s!("shadows"));
        self.scene.peek().order(cx, cz);
        self.scene.peek().bind();
        self.scene.peek().clear_counts();
        Gl::gl_memory_barrier(glc::GL_ALL_BARRIER_BITS);
        self.scene.peek().cull(&self.cull, 0, 0.);
        for i in 0..4 {
            if draw[i] { self.scene.peek().cull(&self.cull, i + 2, ext[i] * 3.2); }
        }
        Gl::gl_memory_barrier(glc::GL_COMMAND_BARRIER_BIT | glc::GL_SHADER_STORAGE_BARRIER_BIT);
        Gl::gl_enable(glc::GL_DEPTH_CLAMP);
        Gl::gl_enable(glc::GL_POLYGON_OFFSET_FILL);
        Gl::gl_polygon_offset(1.6, 2.);
        Gl::gl_depth_func(glc::GL_LESS);
        Gl::gl_depth_mask(true);
        Gl::gl_disable(glc::GL_CULL_FACE);
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, self.shadow_fbo.get());
        Gl::gl_viewport(0, 0, self.shadow_res.get(), self.shadow_res.get());
        Gl::gl_clear_depth(1.);
        let yaw: f64 = (L[0] as f64).atan2(-L[2] as f64);
        for i in 0..4 {
            if draw[i] {
                Gl::gl_named_framebuffer_texture_layer(self.shadow_fbo.get(), glc::GL_DEPTH_ATTACHMENT, self.shadow_tex.get(), 0, i);
                Gl::gl_clear(glc::GL_DEPTH_BUFFER_BIT);
                self.scene.peek().bind();
                Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
                self.sh_solid.use_().i(&s!("uCascade"), i);
                self.scene.peek().draw_indexed(i + 2, 0);
                if i < 3 { self.scene.peek().draw_indexed(i + 2, 1); }
                self.sh_leaf.use_().i(&s!("uCascade"), i).f(&s!("uRight"), &arr![r[0], r[1], r[2]]).f(&s!("uUp"), &arr![up[0], up[1], up[2]]);
                self.scene.peek().draw_pieces(i + 2, 4);
                if i < 3 {
                    self.sh_body.use_().fv4(&s!("uFaceRect"), &self.face_rects).i(&s!("uCascade"), i);
                    self.bodies.set_render(i + 1);
                }
            }
        }
        Gl::gl_disable(glc::GL_POLYGON_OFFSET_FILL);
        Gl::gl_disable(glc::GL_DEPTH_CLAMP);
        // ---- visible surfaces, in two passes: what was visible last frame, then whatever the new depth buffer does not hide
        Gpu::time(&s!("surfaces"));
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, T.f_g.get());
        Gl::gl_viewport(0, 0, T.w.get(), T.h.get());
        Gl::gl_clear_depth(0.);
        Gl::gl_depth_func(glc::GL_GREATER);
        Gl::gl_clear_named_framebufferfv(T.f_g.get(), glc::GL_COLOR, 0, &Arr::<f32>::new(4));
        Gl::gl_clear(glc::GL_DEPTH_BUFFER_BIT);
        let cr: Arr<f64> = arr![self.cam.yaw.get().cos(), 0., self.cam.yaw.get().sin()];
        let cu: Arr<f64> = arr![-self.cam.yaw.get().sin() * self.cam.pitch.get().sin(), self.cam.pitch.get().cos(),
            self.cam.yaw.get().cos() * self.cam.pitch.get().sin()];
        for v in 0..2 {
            if v == 1 {
                self.hiz_p.use_().i(&s!("uFirst"), 1);
                Renderer::tex(3, T.depth.get());
                Gl::gl_bind_image_texture(1, self.hiz.get(), 0, false, 0, glc::GL_WRITE_ONLY, glc::GL_R32F);
                Gpu::dispatch(1024, 512);
                self.hiz_p.i(&s!("uFirst"), 0);
                for l in 1..10 {
                    Gl::gl_memory_barrier(glc::GL_SHADER_IMAGE_ACCESS_BARRIER_BIT);
                    Gl::gl_bind_image_texture(0, self.hiz.get(), l - 1, false, 0, glc::GL_READ_ONLY, glc::GL_R32F);
                    Gl::gl_bind_image_texture(1, self.hiz.get(), l, false, 0, glc::GL_WRITE_ONLY, glc::GL_R32F);
                    Gpu::dispatch(1024_i32 >> l, 512_i32 >> l);
                }
                Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
                Renderer::tex(21, self.hiz.get());
                self.scene.peek().bind();
                self.scene.peek().cull(&self.cull, 1, 0.);
                Gl::gl_memory_barrier(glc::GL_COMMAND_BARRIER_BIT | glc::GL_SHADER_STORAGE_BARRIER_BIT);
            }
            self.scene.peek().bind();
            Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
            Gl::gl_enable(glc::GL_CULL_FACE);
            self.solid.use_();
            self.scene.peek().draw_indexed(v, 0);
            Gl::gl_disable(glc::GL_CULL_FACE);
            if v == 0 {
                self.body.use_().fv4(&s!("uFaceRect"), &self.face_rects);
                self.bodies.render();
                self.scene.peek().bind();
                Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
                self.solid.use_();
            }
            self.scene.peek().draw_indexed(v, 1);
            self.leaf.use_().f(&s!("uRight"), &arr![cr[0], cr[1], cr[2]]).f(&s!("uUp"), &arr![cu[0], cu[1], cu[2]]);
            self.scene.peek().draw_pieces(v, 4);
            self.grass.use_().i(&s!("uTreads"), self.treads.get());
            if self.treads.get() > 0 { self.grass.fv4(&s!("uTread"), &self.tread); }
            self.scene.peek().draw_pieces(v, 3);
        }
        // ---- screen-space and ray-traced light
        Renderer::tex(3, T.depth.get());
        Renderer::tex(4, T.g0.get());
        Renderer::tex(5, T.g1.get());
        Renderer::tex(6, T.g2.get());
        Renderer::tex(41, T.g3.get());
        Renderer::tex(12, T.depth_c.get());
        Gpu::time(&s!("sky"));
        if !self.luts_done.get() {
            self.luts_done.set(true);
            self.air_lut.use_().i(&s!("uMode"), 0);
            Renderer::img(0, self.lut_t.get(), glc::GL_RGBA16F);
            Gpu::dispatch(256, 64);
            Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
            Renderer::tex(26, self.lut_t.get());
            self.air_lut.i(&s!("uMode"), 1);
            Renderer::img(0, self.lut_m.get(), glc::GL_RGBA16F);
            Gpu::dispatch(32, 32);
            Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        }
        Renderer::tex(26, self.lut_t.get());
        Renderer::tex(27, self.lut_m.get());
        self.air_lut.use_().i(&s!("uMode"), 2);
        Renderer::img(0, self.lut_s.get(), glc::GL_RGBA16F);
        Gpu::dispatch(192, 128);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Renderer::tex(25, self.lut_s.get());
        Gpu::time(&s!("clouds"));
        if self.frame.get() % 16 == 1 || self.frame.get() < 8 {
            Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, self.cloud_fbo.get());
            Gl::gl_viewport(0, 0, 1024, 1024);
            Gl::gl_disable(glc::GL_DEPTH_TEST);
            self.cloud_sh_p.use_();
            Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, 3);
        }
        let f: i32 = self.frame.get() & 1;
        Renderer::tex(16, if self.prev_cloud.get() == 0 { T.cl.peek()[1 - f] } else { self.prev_cloud.get() });
        if self.prev_cloud.get() == 0 {
            Gl::gl_clear_tex_image_5(T.cl.peek()[1 - f], 0, glc::GL_RGBA, glc::GL_FLOAT, &arr![0., 0., 0., 1.]);
        }
        Renderer::img(0, T.cl_low.get(), glc::GL_RGBA16F);
        self.clouds.use_().i(&s!("uSteps"), if self.q.clouds.get() { crate::weather_live::steps(self.q.cloud_steps.get()) } else { 0 }).i(&s!("uMode"), 0);
        Gpu::dispatch((hw + 1) / 2, (hh + 1) / 2);
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Renderer::tex(31, T.cl_low.get());
        self.clouds.i(&s!("uMode"), 1);
        Renderer::img(0, T.cl.peek()[f], glc::GL_RGBA16F);
        Gpu::dispatch(hw, hh);
        self.prev_cloud.set(T.cl.peek()[f]);
        Renderer::tex(9, T.cl.peek()[f]);
        Gpu::time(&s!("fog"));
        self.fog(f);
        Gpu::time(&s!("occlusion"));
        if self.q.ao.get() {
            self.ao.use_().i(&s!("uBlur"), 0);
            Renderer::img(0, T.ao2.get(), glc::GL_R8);
            Gpu::dispatch(hw, hh);
            Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
            Renderer::tex(7, T.ao2.get());
            self.ao.i(&s!("uBlur"), 1);
            Renderer::img(0, T.ao.get(), glc::GL_R8);
            Gpu::dispatch(hw, hh);
        }
        Renderer::tex(7, T.ao.get());
        Gpu::time(&s!("ray tracing"));
        if self.q.rt_light.get() || self.q.rt_shadows.get() && self.q.sun_shadows.get() {
            self.rt.use_();
            if self.prev_gi.get() == 0 {
                Gl::gl_clear_tex_image(T.gi.peek()[1 - f], 0, glc::GL_RGBA, glc::GL_FLOAT, &Default::default());
                self.prev_gi.set(T.gi.peek()[1 - f]);
                self.prev_sh.set(T.sh.peek()[1 - f]);
            }
            Renderer::tex(16, self.prev_gi.get());
            Renderer::tex(24, self.prev_sh.get());
            Renderer::img(0, T.gi.peek()[f], glc::GL_RGBA16F);
            Renderer::img(1, T.sh.peek()[f], glc::GL_RGBA16F);
            Gpu::dispatch(hw, hh);
            self.prev_gi.set(T.gi.peek()[f]);
            self.prev_sh.set(T.sh.peek()[f]);
            let mut src: i32 = f;
            self.atrous.use_();
            {
                let mut k: i32 = 0;
                while k < self.q.rt_filter.get() {
                    Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
                    Renderer::tex(8, T.gi.peek()[src]);
                    Renderer::tex(22, T.sh.peek()[src]);
                    let dst: i32 = 2 + (k & 1);
                    self.atrous.i(&s!("uStep"), 1_i32 << k);
                    Renderer::img(0, T.gi.peek()[dst], glc::GL_RGBA16F);
                    Renderer::img(1, T.sh.peek()[dst], glc::GL_RGBA16F);
                    Gpu::dispatch(hw, hh);
                    src = dst;
                    k += 1;
                }
            }
            Renderer::tex(8, T.gi.peek()[src]);
            Renderer::tex(22, T.sh.peek()[src]);
        } else {
            self.prev_gi.set(0);
            Renderer::tex(8, T.gi.peek()[0]);
            Renderer::tex(22, T.sh.peek()[0]);
        }
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        Gpu::time(&s!("lighting"));
        Gl::gl_disable(glc::GL_DEPTH_TEST);
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, T.f_l.get());
        Gl::gl_viewport(0, 0, T.w.get(), T.h.get());
        let rings = self.spread();
        self.light.use_().f(&s!("uRings"), &rings).i(&s!("uStained"), if self.scene.peek().glass.get() && self.q.glass_level() > 2 { 1 } else { 0 });
        Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, 3);
        Gpu::time(&s!("water"));
        Gl::gl_copy_image_sub_data(T.hdr.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.hdr_c.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.w.get(), T.h.get(), 1);
        Gl::gl_copy_image_sub_data(T.depth.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.depth_c.get(), glc::GL_TEXTURE_2D, 0, 0, 0, 0, T.w.get(), T.h.get(), 1);
        Renderer::tex(11, T.hdr_c.get());
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, T.f_w.get());
        Gl::gl_enable(glc::GL_DEPTH_TEST);
        if self.scene.peek().wet_glass.get() {
            self.glass(0);
            self.copy_scene(&T);
            Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, T.f_w.get());
        }
        Gl::gl_enable(glc::GL_BLEND);
        Gl::gl_blend_func(glc::GL_SRC_ALPHA, glc::GL_ONE_MINUS_SRC_ALPHA);
        self.scene.peek().bind();
        Gl::gl_vertex_array_element_buffer(self.vao.get(), self.scene.peek().index.id.get());
        Renderer::tex(44, self.tint_tex.get());
        self.water.use_().i(&s!("uWaterLook"), self.q.water.get()).f(&s!("uRings"), &rings);
        self.scene.peek().draw_indexed(0, 2);
        self.scene.peek().draw_indexed(1, 2);
        Gpu::time(&s!("glass"));
        // also without any, else its last time would count forever
        if self.scene.peek().glass.get() {
            Gl::gl_disable(glc::GL_BLEND);
            self.copy_scene(&T);
            Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, T.f_w.get());
            self.glass(1);
            Gl::gl_enable(glc::GL_BLEND);
            Gl::gl_blend_func(glc::GL_SRC_ALPHA, glc::GL_ONE_MINUS_SRC_ALPHA);
        }
        Gl::gl_depth_mask(false);
        self.fx_p.use_();
        self.fx.render();
        Gl::gl_depth_mask(true);
        Gl::gl_disable(glc::GL_BLEND);
        // ---- resolve to window size
        Gpu::time(&s!("resolve"));
        Gl::gl_disable(glc::GL_DEPTH_TEST);
        let o: i32 = self.frame.get() & 1;
        Renderer::tex(11, T.hdr.get());
        Renderer::tex(16, self.hist.peek()[1 - o]);
        Renderer::img(0, self.hist.peek()[o], glc::GL_RGBA16F);
        self.taa.use_().f(&s!("uJit"), &arr![jx, jy]).i(&s!("uReset"), if self.reset.get() > 0 { 1 } else { 0 });
        if self.reset.get() > 0 { self.reset.sub(1); }
        Gpu::dispatch(self.W.get(), self.H.get());
        Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
        if self.q.bloom.get() {
            self.bloom_p.use_();
            for i in 0..6 {
                self.bloom_p.i(&s!("uMode"), if i == 0 { 0 } else { 1 });
                Renderer::tex(0, if i == 0 { self.hist.peek()[o] } else { self.bl.peek()[i - 1] });
                Renderer::img(0, self.bl.peek()[i], glc::GL_R11F_G11F_B10F);
                Gpu::dispatch(self.bl_w.peek()[i], self.bl_h.peek()[i]);
                Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
            }
            self.bloom_p.i(&s!("uMode"), 2);
            for i in (0..=4).rev() {
                Renderer::tex(0, if i == 4 { self.bl.peek()[5] } else { self.bl.peek()[6 + i + 1] });
                Renderer::tex(1, self.bl.peek()[i]);
                Renderer::img(0, self.bl.peek()[6 + i], glc::GL_R11F_G11F_B10F);
                Gpu::dispatch(self.bl_w.peek()[i], self.bl_h.peek()[i]);
                Gl::gl_memory_barrier(glc::GL_TEXTURE_FETCH_BARRIER_BIT);
            }
        }
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, 0);
        Gl::gl_viewport(0, 0, self.W.get(), self.H.get());
        self.post.use_().f(&s!("uFx"), &arr![self.hurt.get() as f64, self.fade.get() as f64, (if self.sky.underwater.get() { 1 } else { 0 }) as f64,
            self.grey.get() as f64]);
        Renderer::tex(0, self.hist.peek()[o]);
        Renderer::tex(1, if self.q.bloom.get() { self.bl.peek()[6] } else { self.bl.peek()[5] });
        Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, 3);
        Gpu::time(&s!("interface"));
        self.ui.flush(self.W.get(), self.H.get());
        Gpu::end_frame();
        self.scene.peek().end_frame();
        self.bodies.end_frame();
        self.fx.end_frame();
        self.prev_cam.set(arr![cx, cy, cz]);
        self.prev_vp.set(VPn.clone());
    }
    /// Surfaces of things made from pictures: pairs of colour + glow and of slope, recolouring and shine (half as large). Frees the pictures.
    pub fn sheets(&self, p: &Arr<Buf>, n: i32, read: i32) {
        // the first ones were read from files, the others put together here
        let S: i32 = round((p[0].remaining() as f64 / 4.).sqrt()) as i32;
        let t: Arr<i32> = Arr::<i32>::new(2);
        for k in 0..2 {
            let s: i32 = S >> k;
            t.set(k, Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, s, s, n, 7, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            Gl::gl_texture_parameterf(t[k], glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
            Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
            for i in 0..n {
                let b: Buf = p[i * 2 + k].clone();
                Gl::gl_texture_sub_image3_d(t[k], 0, 0, 0, i, s, s, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
                if i < read { (); } else { (); }
            }
            Gl::gl_generate_texture_mipmap(t[k]);
        }
        Renderer::tex(10, t[0]);
        Renderer::tex(18, t[1]);
    }
    pub fn f3_2(&self, f: &Arr<f32>, k: f64) { self.v4(f[0] as f64 * k, f[1] as f64 * k, f[2] as f64 * k, 0.); }
    pub fn f3(&self, f: &Arr<f32>) { self.v4(f[0] as f64, f[1] as f64, f[2] as f64, 0.); }
    pub fn tex(s: i32, t: i32) {
        if t != 0 { Gl::gl_bind_texture_unit(s, t); }
    }
    pub fn img(s: i32, t: i32, fmt: i32) { Gl::gl_bind_image_texture(s, t, 0, false, 0, glc::GL_WRITE_ONLY, fmt); }
    /// Renders a small picture of whatever draw queues in bodies (about 1.6 units large, more is fine) into one cell of the icon atlas (32 per row). It is
    /// painted once to see how much room it takes and then again so that it fills the cell; dark things get a pale rim. Call outside frame().
    pub fn icon(&self, cell: i32, draw: &Fun<dyn Fn()>) {
        if self.ico_tex.get() == 0 {
            let S: i32 = 32 * Renderer::ICO;
            self.ico_tex.set(Gpu::tex(glc::GL_RGBA8, S, S, 4, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            Gl::gl_clear_tex_image(self.ico_tex.get(), 0, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &Default::default());
            self.ico_one.set(Gpu::tex(glc::GL_RGBA8, Renderer::ICO, Renderer::ICO, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            self.ico_ms.set(Gl::gl_create_renderbuffers());
            self.ico_md.set(Gl::gl_create_renderbuffers());
            Gl::gl_named_renderbuffer_storage_multisample(self.ico_ms.get(), 8, glc::GL_RGBA8, Renderer::ICO, Renderer::ICO);
            Gl::gl_named_renderbuffer_storage_multisample(self.ico_md.get(), 8, glc::GL_DEPTH_COMPONENT24, Renderer::ICO, Renderer::ICO);
            self.ico_f.set(Gl::gl_create_framebuffers());
            Gl::gl_named_framebuffer_renderbuffer(self.ico_f.get(), glc::GL_COLOR_ATTACHMENT0, glc::GL_RENDERBUFFER, self.ico_ms.get());
            Gl::gl_named_framebuffer_renderbuffer(self.ico_f.get(), glc::GL_DEPTH_ATTACHMENT, glc::GL_RENDERBUFFER, self.ico_md.get());
            self.ico_g.set(Gpu::fbo(0, &arr![self.ico_one.get()]));
            self.ico_p.set(Gpu::prog(&s!("ICON"), &arr![s!("body.vert"), s!("icon.frag")]));
            self.ui.icons.set(self.ico_tex.get());
        }
        let mut z: f64 = 0.48;
        let mut cx: f64 = 0.;
        let mut cy: f64 = 0.;
        for pass in 0..3 {
            self.icon_pass(z, cx, cy, draw);
            let mut x0: i32 = Renderer::ICO;
            let mut x1: i32 = -1;
            let mut y0: i32 = Renderer::ICO;
            let mut y1: i32 = -1;
            for i in 0..Renderer::ICO * Renderer::ICO {
                if self.ico_b.get_at(i * 4 + 3) as i32 & 255 > 100 {
                    let x: i32 = i % Renderer::ICO;
                    let y: i32 = i / Renderer::ICO;
                    x0 = min(x0, x);
                    x1 = max(x1, x);
                    y0 = min(y0, y);
                    y1 = max(y1, y);
                }
            }
            if pass == 2 || x1 < 0 { break; }
            // The fine branches of plants can first become visible at the final resolution.
            if pass == 1 && x0 >= 6 && y0 >= 6 && x1 < Renderer::ICO - 6 && y1 < Renderer::ICO - 6 { break; }
            let f: f64 = 0.85 * Renderer::ICO as f64 / max(6, max(x1 - x0 + 1, y1 - y0 + 1)) as f64;
            cx = (((x0 + x1) as f64 + 1.) / Renderer::ICO as f64 - 1.) * f;
            cy = (((y0 + y1) as f64 + 1.) / Renderer::ICO as f64 - 1.) * f;
            z *= f;
        }
        self.finish_icon();
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        Gl::gl_texture_sub_image2_d(self.ico_tex.get(), 0, cell % 32 * Renderer::ICO, cell / 32 * Renderer::ICO, Renderer::ICO, Renderer::ICO, glc::GL_RGBA,
            glc::GL_UNSIGNED_BYTE, &self.ico_b);
        self.ico_dirty.set(true);
    }
    /// A finished picture for a cell, ICO by ICO, its first row at the bottom.
    pub fn icon_2(&self, cell: i32, rgba: &Arr<i8>) {
        if self.ico_tex.get() == 0 { self.icon(0, &fun!(move || {})); }
        self.ico_b.clear();
        self.ico_b.put_bytes(rgba).flip();
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        Gl::gl_texture_sub_image2_d(self.ico_tex.get(), 0, cell % 32 * Renderer::ICO, cell / 32 * Renderer::ICO, Renderer::ICO, Renderer::ICO, glc::GL_RGBA,
            glc::GL_UNSIGNED_BYTE, &self.ico_b);
        self.ico_b.clear();
        self.ico_dirty.set(true);
    }
    pub fn icon_pass(&self, zoom: f64, cx: f64, cy: f64, draw: &Fun<dyn Fn()>) {
        self.u.clear();
        for i in 0..4 { self.m4(&M4::id()); }
        let V: Arr<f32> = M4::view(-0.62, -0.52, 0.);
        let O: Arr<f32> = M4::id();
        O.set(0, O.put(5, (zoom / 0.82) as f32));
        O.set(12, -cx as f32);
        O.set(13, -cy as f32);
        O.set(10, -0.1);
        O.set(14, 0.5);
        self.m4(&M4::mul(&O, &V));
        self.u.set_position(0).set_limit(896);
        Gl::gl_named_buffer_sub_data(self.ubo.get(), 0, &self.u);
        Gl::gl_bind_buffer_base(glc::GL_UNIFORM_BUFFER, 0, self.ubo.get());
        Gl::gl_bind_vertex_array(self.vao.get());
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, self.ico_f.get());
        Gl::gl_viewport(0, 0, Renderer::ICO, Renderer::ICO);
        Gl::gl_clear_color(0., 0., 0., 0.);
        Gl::gl_clear_depth(1.);
        Gl::gl_depth_mask(true);
        Gl::gl_clear(glc::GL_COLOR_BUFFER_BIT | glc::GL_DEPTH_BUFFER_BIT);
        Gl::gl_enable(glc::GL_DEPTH_TEST);
        Gl::gl_depth_func(glc::GL_LESS);
        Gl::gl_disable(glc::GL_CULL_FACE);
        Gl::gl_disable(glc::GL_BLEND);
        Gl::gl_enable(glc::GL_MULTISAMPLE);
        Renderer::tex(0, self.block_textures.get());
        Renderer::tex(1, self.paint.get());
        self.vox.bind();
        self.ico_p.peek().use_();
        (draw)();
        self.bodies.prepare();
        self.bodies.render();
        self.bodies.end_frame();
        Gl::gl_blit_named_framebuffer(self.ico_f.get(), self.ico_g.get(), 0, 0, Renderer::ICO, Renderer::ICO, 0, 0, Renderer::ICO, Renderer::ICO,
            glc::GL_COLOR_BUFFER_BIT, glc::GL_NEAREST);
        Gl::gl_pixel_storei(glc::GL_PACK_ALIGNMENT, 4);
        Gl::gl_get_texture_image(self.ico_one.get(), 0, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &self.ico_b);
    }
    /// Clean borders, enough light in dark things, and a thin rim that sets the picture off from whatever is behind it.
    pub fn finish_icon(&self) {
        let N: i32 = Renderer::ICO * Renderer::ICO;
        let p: Arr<i32> = Arr::<i32>::new(N);
        let hist: Arr<i32> = Arr::<i32>::new(256);
        let mut n: i32 = 0;
        for i in 0..N {
            p.set(i, self.ico_b.get_int_at(i * 4));
            let al: i32 = self.ico_b.get_at(i * 4 + 3) as i32 & 255;
            if al == 255 {
                let l: i32 = (self.ico_b.get_at(i * 4) as i32 & 255) * 77 + (self.ico_b.get_at(i * 4 + 1) as i32 & 255) * 151 + (self.ico_b.get_at(i * 4
                    + 2) as i32 & 255) * 28 >> 8;
                hist.add(l, 1);
                n += 1;
            }
        }
        if n == 0 { return; }
        let mut l80: i32 = 0;
        {
            let mut s: i32 = 0;
            while l80 < 255 && (({ s += hist[l80]; s }) as f64) < n as f64 * 0.8 { l80 += 1; }
        }
        let mut g: f64 = if l80 >= 92 { 1. } else { max(0.52, (92_f64 / 255.).ln() / (max(8, l80) as f64 / 255.).ln()) };
        // Fine stems, fabric and wire silhouettes need a light edge against dark inventory slots.
        let mut shadows: i32 = 0;
        for j in 0..62 { shadows += hist[j]; }
        let pale: bool = l80 < 82 || (n as f64) < N as f64 * 0.265 || shadows as f64 > n as f64 * 0.44;
        if shadows as f64 > n as f64 * 0.44 { g = min(g, 0.78); }
        let lift: Arr<i8> = Arr::<i8>::new(256);
        for i in 0..256 { lift.set(i, round(255. * (i as f64 / 255.).powf(g)) as i8); }
        let rim: Arr<i32> = if pale { arr![128, 155, 168] } else { arr![9, 13, 17] };
        let power: f64 = if pale { 0.62 } else { 0.80 };
        let reach: f64 = if pale { if (n as f64) < N as f64 * 0.05 { 4.2 } else { 2.4 } } else { 2.8 };
        let R: i32 = reach.ceil() as i32;
        let A: Arr<i8> = Arr::<i8>::new(N);
        for i in 0..N { A.set(i, self.ico_b.get_at(i * 4 + 3)); }
        for i in 0..N {
            let al: i32 = A[i] as i32 & 255;
            if al == 255 {
                if g < 1. {
                    for k in 0..3 { self.ico_b.put_at(i * 4 + k, lift[self.ico_b.get_at(i * 4 + k) as i32 & 255]); }
                }
                continue;
            }
            let x: i32 = i % Renderer::ICO;
            let y: i32 = i / Renderer::ICO;
            let mut near: f64 = 0.;
            for b in -R..=R {
                for a in -R..=R {
                    let X: i32 = x + a;
                    let Y: i32 = y + b;
                    if X < 0 || Y < 0 || X >= Renderer::ICO || Y >= Renderer::ICO { continue; }
                    let q: i32 = A[X + Y * Renderer::ICO] as i32 & 255;
                    if q > 0 {
                        near = max(near, q as f64 / 255. * max(0., min(1., reach + 0.5 - ((a * a + b * b) as f64).sqrt())));
                    }
                }
            }
            let a: f64 = al as f64 / 255.;
            let e: f64 = near * power * (1. - a);
            let t: f64 = a + e;
            if t < 0.004 {
                self.ico_b.put_int_at(i * 4, 0);
                continue;
            }
            for k in 0..3 {
                let c: f64 = (if a > 0. { lift[min(255., (self.ico_b.get_at(i * 4 + k) as i32 & 255) as f64 / a) as i32] as i32 & 255 } else { 0 }) as f64;
                self.ico_b.put_at(i * 4 + k, round((c * a + rim[k] as f64 * e) / t) as i32 as i8);
            }
            self.ico_b.put_at(i * 4 + 3, round(255. * t) as i32 as i8);
        }
    }
    /// Paints whatever draw queues in bodies into ui.portrait, seen from the front (from +z towards -z): tall units high around height mid. Call outside
    /// frame().
    pub fn portrait(&self, w: i32, h: i32, tall: f64, mid: f64, draw: &Fun<dyn Fn()>) {
        if self.por_w.get() != w || self.por_h.get() != h {
            if self.por_w.get() > 0 {
                Gl::gl_delete_textures(self.ui.portrait.get());
                Gl::gl_delete_renderbuffers(self.por_ms.get());
                Gl::gl_delete_renderbuffers(self.por_md.get());
                Gl::gl_delete_framebuffers(self.por_f.get());
                Gl::gl_delete_framebuffers(self.por_g.get());
            }
            self.por_w.set(w);
            self.por_h.set(h);
            self.ui.portrait.set(Gpu::tex(glc::GL_RGBA8, w, h, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
            self.por_ms.set(Gl::gl_create_renderbuffers());
            self.por_md.set(Gl::gl_create_renderbuffers());
            Gl::gl_named_renderbuffer_storage_multisample(self.por_ms.get(), 8, glc::GL_RGBA8, w, h);
            Gl::gl_named_renderbuffer_storage_multisample(self.por_md.get(), 8, glc::GL_DEPTH_COMPONENT24, w, h);
            self.por_f.set(Gl::gl_create_framebuffers());
            Gl::gl_named_framebuffer_renderbuffer(self.por_f.get(), glc::GL_COLOR_ATTACHMENT0, glc::GL_RENDERBUFFER, self.por_ms.get());
            Gl::gl_named_framebuffer_renderbuffer(self.por_f.get(), glc::GL_DEPTH_ATTACHMENT, glc::GL_RENDERBUFFER, self.por_md.get());
            self.por_g.set(Gpu::fbo(0, &arr![self.ui.portrait.get()]));
            if self.por_p.peek().is_null() { self.por_p.set(Gpu::prog(&s!("PORTRAIT"), &arr![s!("body.vert"), s!("body.frag")])); }
        }
        self.u.clear();
        for i in 0..4 { self.m4(&M4::id()); }
        let O: Arr<f32> = M4::id();
        O.set(5, (2. / tall) as f32);
        O.set(0, O[5] * h as f32 / w as f32);
        O.set(13, (-mid * O[5] as f64) as f32);
        O.set(10, -0.1);
        O.set(14, 0.5);
        self.m4(&O);
        self.u.set_position(0).set_limit(320);
        Gl::gl_named_buffer_sub_data(self.ubo.get(), 0, &self.u);
        self.u.clear();
        Gl::gl_bind_buffer_base(glc::GL_UNIFORM_BUFFER, 0, self.ubo.get());
        Gl::gl_bind_vertex_array(self.vao.get());
        Gl::gl_bind_framebuffer(glc::GL_FRAMEBUFFER, self.por_f.get());
        Gl::gl_viewport(0, 0, w, h);
        Gl::gl_clear_color(0., 0., 0., 0.);
        Gl::gl_clear_depth(1.);
        Gl::gl_depth_mask(true);
        Gl::gl_clear(glc::GL_COLOR_BUFFER_BIT | glc::GL_DEPTH_BUFFER_BIT);
        Gl::gl_enable(glc::GL_DEPTH_TEST);
        Gl::gl_depth_func(glc::GL_LESS);
        Gl::gl_disable(glc::GL_CULL_FACE);
        Gl::gl_disable(glc::GL_BLEND);
        Gl::gl_enable(glc::GL_MULTISAMPLE);
        Renderer::tex(0, self.block_textures.get());
        Renderer::tex(1, self.paint.get());
        self.vox.bind();
        self.por_p.peek().use_().fv4(&s!("uFaceRect"), &self.face_rects);
        (draw)();
        self.bodies.prepare();
        self.bodies.render();
        self.bodies.end_frame();
        Gl::gl_blit_named_framebuffer(self.por_f.get(), self.por_g.get(), 0, 0, w, h, 0, 0, w, h, glc::GL_COLOR_BUFFER_BIT, glc::GL_NEAREST);
    }
    /// Refreshes the smaller sizes after new icons were drawn.
    pub fn icons_done(&self) {
        if self.ico_dirty.get() {
            Gl::gl_generate_texture_mipmap(self.ico_tex.get());
            self.ico_dirty.set(false);
        }
        Gl::gl_clear_color(0., 0., 0., 0.);
    }
    /// Saves what is on screen. Call after frame() and before swapping.
    pub fn screenshot(&self, file: &Path) {
        let d: Buf = Buf::new_big(self.W.get() * self.H.get() * 4);
        Gl::gl_bind_framebuffer(glc::GL_READ_FRAMEBUFFER, 0);
        Gl::gl_read_buffer(glc::GL_BACK);
        Gl::gl_read_pixels(0, 0, self.W.get(), self.H.get(), glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &d);
        let im: Board = Board::new(self.W.get(), self.H.get());
        {
            let mut y: i32 = 0;
            while y < self.H.get() {
                {
                    let mut x: i32 = 0;
                    while x < self.W.get() {
                        let i: i32 = (x + (self.H.get() - 1 - y) * self.W.get()) * 4;
                        im.set_rgb(x, y, (d.get_at(i) as i32 & 255) << 16 | (d.get_at(i + 1) as i32 & 255) << 8 | d.get_at(i + 2) as i32 & 255);
                        x += 1;
                    }
                }
                y += 1;
            }
        }
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(&file.to_absolute_path().get_parent());
                &im.save(&file.clone());
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("screenshot"), &e); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn width(&self) -> i32 { self.W.get() }
    pub fn height(&self) -> i32 { self.H.get() }
}

#[derive(Default)]
#[repr(C)]
pub struct Targets {
    pub w: Var<i32>,
    pub h: Var<i32>,
    pub hw: Var<i32>,
    pub hh: Var<i32>,
    pub depth: Var<i32>,
    pub depth_c: Var<i32>,
    pub g0: Var<i32>,
    pub g1: Var<i32>,
    pub g2: Var<i32>,
    /// Reflectance or metal, porosity or light inside, wetness, and whether these count.
    pub g3: Var<i32>,
    pub hdr: Var<i32>,
    pub hdr_c: Var<i32>,
    pub ao: Var<i32>,
    pub ao2: Var<i32>,
    pub cl_low: Var<i32>,
    pub gi: Var<Arr<i32>>,
    pub sh: Var<Arr<i32>>,
    pub cl: Var<Arr<i32>>,
    pub f_g: Var<i32>,
    pub f_l: Var<i32>,
    pub f_w: Var<i32>,
}
impl rt::Obj for Targets {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 110, name: "engine.gfx.Renderer$Targets", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.gi, to);
        rt::cycles::see(&self.sh, to);
        rt::cycles::see(&self.cl, to);
    }
}
#[allow(dead_code)]
impl Targets {
    pub fn new(w: i32, h: i32) -> Ref<Targets> {
        let it = Ref::<Targets>::alloc(); it.construct(w, h); it
    }
    pub fn construct(&self, w: i32, h: i32) {
        self.gi.set(Arr::<i32>::new(4));
        self.sh.set(Arr::<i32>::new(4));
        self.cl.set(Arr::<i32>::new(2));
        self.w.set(w);
        self.h.set(h);
        self.hw.set((w + 1) / 2);
        self.hh.set((h + 1) / 2);
        let L: i32 = glc::GL_LINEAR;
        let N: i32 = glc::GL_NEAREST;
        let C: i32 = glc::GL_CLAMP_TO_EDGE;
        self.depth.set(Gpu::tex(glc::GL_DEPTH_COMPONENT32F, w, h, 1, N, C));
        self.depth_c.set(Gpu::tex(glc::GL_DEPTH_COMPONENT32F, w, h, 1, N, C));
        self.g0.set(Gpu::tex(glc::GL_RGBA8, w, h, 1, N, C));
        self.g1.set(Gpu::tex(glc::GL_RGBA16F, w, h, 1, N, C));
        self.g2.set(Gpu::tex(glc::GL_RGBA8, w, h, 1, N, C));
        self.g3.set(Gpu::tex(glc::GL_RGBA8, w, h, 1, N, C));
        self.hdr.set(Gpu::tex(glc::GL_RGBA16F, w, h, 1, L, C));
        self.hdr_c.set(Gpu::tex(glc::GL_RGBA16F, w, h, 1, L, C));
        self.ao.set(Gpu::tex(glc::GL_R8, self.hw.get(), self.hh.get(), 1, L, C));
        self.ao2.set(Gpu::tex(glc::GL_R8, self.hw.get(), self.hh.get(), 1, L, C));
        self.cl_low.set(Gpu::tex(glc::GL_RGBA16F, (self.hw.get() + 1) / 2, (self.hh.get() + 1) / 2, 1, L, C));
        for i in 0..4 {
            self.gi.get().set(i, Gpu::tex(glc::GL_RGBA16F, self.hw.get(), self.hh.get(), 1, if i < 2 { L } else { N }, C));
            self.sh.get().set(i, Gpu::tex(glc::GL_RGBA16F, self.hw.get(), self.hh.get(), 1, if i < 2 { L } else { N }, C));
            Gl::gl_clear_tex_image(self.gi.peek()[i], 0, glc::GL_RGBA, glc::GL_FLOAT, &Default::default());
            Gl::gl_clear_tex_image(self.sh.peek()[i], 0, glc::GL_RGBA, glc::GL_FLOAT, &Default::default());
        }
        for i in 0..2 { self.cl.get().set(i, Gpu::tex(glc::GL_RGBA16F, self.hw.get(), self.hh.get(), 1, L, C)); }
        self.f_g.set(Gpu::fbo(self.depth.get(), &arr![self.g0.get(), self.g1.get(), self.g2.get(), self.g3.get()]));
        self.f_l.set(Gpu::fbo(0, &arr![self.hdr.get()]));
        self.f_w.set(Gpu::fbo(self.depth.get(), &arr![self.hdr.get()]));
    }
    pub fn free(&self) {
        Gl::gl_delete_textures_1(&arr![self.depth.get(), self.depth_c.get(), self.g0.get(), self.g1.get(), self.g2.get(), self.g3.get(), self.hdr.get(), self.hdr_c.get(),
            self.ao.get(), self.ao2.get(), self.cl_low.get(), self.gi.peek()[0], self.gi.peek()[1], self.gi.peek()[2], self.gi.peek()[3], self.sh.peek()[0],
            self.sh.peek()[1], self.sh.peek()[2], self.sh.peek()[3], self.cl.peek()[0], self.cl.peek()[1]]);
        Gl::gl_delete_framebuffers_1(&arr![self.f_g.get(), self.f_l.get(), self.f_w.get()]);
    }
}

