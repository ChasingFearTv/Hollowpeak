#[allow(unused_imports)]
use crate::prelude::*;

/// Every graphics option. Presets fill it in; single options can still be changed afterwards and are saved to a text file.
#[derive(Default)]
#[repr(C)]
pub struct Quality {
    pub preset: Var<i32>,
    pub rt_preset: Var<i32>,
    pub view_chunks: Var<i32>,
    pub shadow_size: Var<i32>,
    pub cloud_steps: Var<i32>,
    pub far_tiles: Var<i32>,
    pub horizon: Var<i32>,
    /// Radius of the coarsest ring in tiles of 4096 m.
    pub shadow_distance: Var<f32>,
    pub grass_distance: Var<f32>,
    pub foliage_distance: Var<f32>,
    pub grass_density: Var<f32>,
    pub ao: Var<bool>,
    pub shafts: Var<bool>,
    pub bloom: Var<bool>,
    pub outlines: Var<bool>,
    pub rt_light: Var<bool>,
    pub rt_shadows: Var<bool>,
    pub rt_reflections: Var<bool>,
    pub rt_rays: Var<i32>,
    pub rt_steps: Var<i32>,
    pub rt_filter: Var<i32>,
    pub rt_range: Var<f32>,
    pub rt_bounce: Var<f32>,
    /// Render size as a share of the window (percent). With dynamic on it is the upper limit and drops to hold targetFps.
    pub render_scale: Var<i32>,
    pub target_fps: Var<i32>,
    pub dynamic: Var<bool>,
    pub vsync: Var<bool>,
    pub fullscreen: Var<bool>,
    pub sharpen: Var<f32>,
    pub saturation: Var<f32>,
    pub brightness: Var<f32>,
    pub fov: Var<f32>,
    /// Air and light, as multiples of the normal look: distance haze, valley mist, sun rays, cloud amount and height, sun, light in the shade, glow around
    /// bright things.
    pub haze: Var<f32>,
    pub mist: Var<f32>,
    pub rays: Var<f32>,
    pub cloud_amount: Var<f32>,
    pub cloud_height: Var<f32>,
    pub sunlight: Var<f32>,
    pub skylight: Var<f32>,
    pub glow: Var<f32>,
    pub clouds: Var<bool>,
    pub cloud_shade: Var<bool>,
    /// What draws from the next start on: 0 whatever works best, 1 Vulkan, 2 OpenGL. See hp.Backend.
    pub renderer: Var<i32>,
    /// Most frames in a second, 0 for as many as there can be.
    pub frame_cap: Var<i32>,
    /// Size of the window when it does not fill the screen; 0 for whatever it was dragged to.
    pub window_width: Var<i32>,
    pub window_height: Var<i32>,
    /// Without: the sun shines through everything, and nothing is drawn for its shadows.
    pub sun_shadows: Var<bool>,
    /// How sharp ground and walls stay at a flat angle: 0 as each picture needs it, then 1, 2, 4, 8 and 16 samples.
    pub filtering: Var<i32>,
    /// 0 plain, 1 with light on the bed and what is on the screen mirrored, 2 also what is not on the screen.
    pub water: Var<i32>,
    /// Zero follows the preset, 1..3 select a specific material resolution.
    pub material_quality: Var<i32>,
    /// Pixels along one block: 0 follows the preset, then 256, 512 and 1024.
    pub block_textures: Var<i32>,
    /// Glass, crystal and ice: 0 follows the preset; 1 plain, 2 bends and blurs what is behind, 3 also colours the sunlight that falls through.
    pub glass_detail: Var<i32>,
    /// What glass mirrors: 0 follows the preset; 1 the sky, 2 what is on the screen, 3 also what is not, by ray tracing.
    pub glass_mirror: Var<i32>,
    /// Depth of surfaces: 0 by the preset, then flat, close by, everywhere.
    pub relief: Var<i32>,
    /// What smooth and wet surfaces mirror: 0 by the preset, then the sky, the picture on the screen, the world by ray tracing.
    pub shine: Var<i32>,
}
impl rt::Obj for Quality {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 108, name: "engine.gfx.Quality", above: &[] };
}
/// What all of `Quality` share.
#[derive(Default)]
pub struct QualityStatics {
    pub PRESETS: Fin<Arr<Str>>,
    pub RT: Fin<Arr<Str>>,
}
static QUALITY_STATICS: rt::shared::Statics<QualityStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Quality {
    #[inline]
    pub fn st() -> &'static QualityStatics { QUALITY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static QualityStatics) {
        Fin::init(&st.PRESETS, arr![s!("Low"), s!("Medium"), s!("High"), s!("Ultra")]);
        Fin::init(&st.RT, arr![s!("Off"), s!("Low"), s!("Medium"), s!("High"), s!("Ultra")]);
    }
    pub fn new() -> Ref<Quality> {
        let it = Ref::<Quality>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.preset.set(2);
        self.rt_preset.set(2);
        self.render_scale.set(100);
        self.target_fps.set(90);
        self.dynamic.set(true);
        self.vsync.set(false);
        self.fullscreen.set(true);
        self.sharpen.set(0.5);
        self.saturation.set(1.1);
        self.brightness.set(1.);
        self.fov.set(68.);
        self.haze.set(1.);
        self.mist.set(1.);
        self.rays.set(1.);
        self.cloud_amount.set(1.);
        self.cloud_height.set(1.);
        self.sunlight.set(1.);
        self.skylight.set(1.);
        self.glow.set(1.);
        self.clouds.set(true);
        self.cloud_shade.set(true);
        self.sun_shadows.set(true);
        self.water.set(2);
        self.preset(2);
        self.rt(2);
    }
    /// Back to the normal look of air and light.
    pub fn air(&self) {
        self.haze.set(self.mist.put(self.rays.put(self.cloud_amount.put(self.cloud_height.put(self.sunlight.put(self.skylight.put(self.glow.put(self.brightness.put(1.)))))))));
        self.saturation.set(1.1);
        self.clouds.set(self.cloud_shade.put(true));
    }
    pub fn preset(&self, p: i32) {
        self.preset.set(p);
        self.view_chunks.set(arr![7, 10, 12, 16][p]);
        self.far_tiles.set(arr![3, 4, 5, 5][p]);
        self.horizon.set(arr![1, 2, 3, 4][p]);
        self.shadow_size.set(arr![1024, 2048, 2048, 3072][p]);
        self.shadow_distance.set(arr![120., 220., 420., 520.][p]);
        self.grass_distance.set(arr![48., 80., 125., 175.][p]);
        self.grass_density.set(arr![0.45, 0.7, 1., 1.][p]);
        self.foliage_distance.set(arr![0.6, 0.8, 1., 1.5][p]);
        self.cloud_steps.set(arr![20, 32, 48, 72][p]);
        self.ao.set(p > 0);
        self.shafts.set(true);
        self.bloom.set(true);
        self.outlines.set(true);
    }
    pub fn preset_material_tier(&self) -> i32 { clamp_i(self.preset.get() as i64, 1, 3) }
    pub fn material_size(&self) -> i32 {
        let tier: i32 = if self.material_quality.get() >= 1 && self.material_quality.get() <= 3 { self.material_quality.get() } else { self.preset_material_tier() };
        512_i32 << tier
    }
    pub fn block_size(&self) -> i32 {
        if self.block_textures.get() >= 1 && self.block_textures.get() <= 3 { 128_i32 << self.block_textures.get() } else if self.preset.get() == 0 { 512 } else { 1024 }
    }
    pub fn glass_level(&self) -> i32 {
        if self.glass_detail.get() >= 1 && self.glass_detail.get() <= 3 { self.glass_detail.get() } else { clamp_i((self.preset.get() + 1) as i64, 1, 3) }
    }
    pub fn mirror_level(&self) -> i32 {
        if self.glass_mirror.get() >= 1 && self.glass_mirror.get() <= 3 { self.glass_mirror.get() } else { clamp_i((self.preset.get() + 1) as i64, 1, 3) }
    }
    pub fn relief_level(&self) -> i32 {
        if self.relief.get() >= 1 && self.relief.get() <= 3 { self.relief.get() - 1 } else if self.preset.get() == 0 { 1 } else { 2 }
    }
    pub fn shine_level(&self) -> i32 {
        if self.shine.get() >= 1 && self.shine.get() <= 3 { self.shine.get() - 1 } else { clamp_i(self.preset.get() as i64, 0, 2) }
    }
    pub fn rt(&self, p: i32) {
        self.rt_preset.set(p);
        self.rt_light.set(p > 0);
        self.rt_shadows.set(p > 1);
        self.rt_reflections.set(p > 1);
        self.rt_rays.set(arr![0, 1, 1, 2, 4][p]);
        self.rt_steps.set(arr![0, 40, 56, 72, 110][p]);
        self.rt_filter.set(arr![0, 3, 3, 4, 4][p]);
        self.rt_range.set(arr![0., 60., 85., 105., 120.][p]);
        self.rt_bounce.set(1.1);
    }
    pub fn save(&self, f: &Path) { crate::hand::save(f, &self.fields(), "could not save settings"); }
    /// Everything that is kept, under the names the files have always had.
    fn fields(&self) -> Vec<(&'static str, &dyn crate::hand::Setting)> {
        vec![("preset", &self.preset), ("rtPreset", &self.rt_preset), ("viewChunks", &self.view_chunks), ("shadowSize", &self.shadow_size), ("cloudSteps",
            &self.cloud_steps), ("farTiles", &self.far_tiles), ("horizon", &self.horizon), ("shadowDistance", &self.shadow_distance), ("grassDistance",
            &self.grass_distance), ("foliageDistance", &self.foliage_distance), ("grassDensity", &self.grass_density), ("ao", &self.ao), ("shafts",
            &self.shafts), ("bloom", &self.bloom), ("outlines", &self.outlines), ("rtLight", &self.rt_light), ("rtShadows", &self.rt_shadows),
            ("rtReflections", &self.rt_reflections), ("rtRays", &self.rt_rays), ("rtSteps", &self.rt_steps), ("rtFilter", &self.rt_filter), ("rtRange",
            &self.rt_range), ("rtBounce", &self.rt_bounce), ("renderScale", &self.render_scale), ("targetFps", &self.target_fps), ("dynamic", &self.dynamic),
            ("vsync", &self.vsync), ("fullscreen", &self.fullscreen), ("sharpen", &self.sharpen), ("saturation", &self.saturation), ("brightness",
            &self.brightness), ("fov", &self.fov), ("haze", &self.haze), ("mist", &self.mist), ("rays", &self.rays), ("cloudAmount", &self.cloud_amount),
            ("cloudHeight", &self.cloud_height), ("sunlight", &self.sunlight), ("skylight", &self.skylight), ("glow", &self.glow), ("clouds", &self.clouds),
            ("cloudShade", &self.cloud_shade), ("renderer", &self.renderer), ("frameCap", &self.frame_cap), ("windowWidth", &self.window_width),
            ("windowHeight", &self.window_height), ("sunShadows", &self.sun_shadows), ("filtering", &self.filtering), ("water", &self.water),
            ("materialQuality", &self.material_quality), ("blockTextures", &self.block_textures), ("glassDetail", &self.glass_detail), ("glassMirror",
            &self.glass_mirror), ("surfaceRelief", &self.relief), ("surfaceShine", &self.shine)]
    }
    pub fn load(&self, f: &Path) {
        crate::hand::load(f, &self.fields(), "could not read settings");
        // 1.0.6 let people choose Vulkan (1) or OpenGL (2). Only Vulkan is left, and the options would look for a name that is gone.
        self.renderer.set(0);
    }
}

