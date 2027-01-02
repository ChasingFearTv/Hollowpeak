#[allow(unused_imports)]
use crate::prelude::*;

/// The options: graphics, game, controls, credits. Everything that changes the picture is on one long page, which can stand at the side, so that the land
/// behind it shows every change at once.
#[derive(Default)]
#[repr(C)]
pub struct Settings {
    pub m: Fin<Ref<Menu>>,
    pub tab: Var<i32>,
    /// The page of graphics stands at the side.
    pub aside: Var<bool>,
    pub down: Var<f32>,
    pub length: Var<f32>,
    // ------------------------------------------------------------ keys
    /// The key that is being changed.
    pub catching: Var<Key>,
    /// The click of this frame was meant for that key.
    pub ate: Var<bool>,
    pub said: Var<Str>,
}
impl rt::Obj for Settings {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 370, name: "hp.Settings", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.catching, to);
    }
}
/// What all of `Settings` share.
#[derive(Default)]
pub struct SettingsStatics {
    pub TABS: Fin<Arr<Str>>,
    /// Ready-made airs: haze, mist, rays, cloud amount, cloud height, sunlight, light in the shade, glow, brightness, colour.
    pub AIRS: Fin<Arr<Str>>,
    pub AIR: Fin<Arr<Arr<f32>>>,
    pub CHUNKS: Fin<Arr<i32>>,
    pub PACE: Fin<Arr<i32>>,
    /// Frames in a second; the second one waits for the screen.
    pub PACES: Fin<Arr<Str>>,
    pub SIZE: Fin<Arr<Str>>,
    pub SIZES: Fin<Arr<Arr<i32>>>,
    // ------------------------------------------------------------ thanks
    /// Those whose recordings and music are in the game, read from res/sounds/CREDITS.txt, so that nobody is forgotten when sounds change.
    pub thanks: Var<Str>,
}
static SETTINGS_STATICS: rt::shared::Statics<SettingsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Settings {
    pub const GRAPHICS: i32 = 0;
    pub const GAME: i32 = 1;
    pub const CONTROLS: i32 = 2;
    pub const CREDITS: i32 = 3;
    pub const ROW: f32 = 45.;
    #[inline]
    pub fn st() -> &'static SettingsStatics { SETTINGS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SettingsStatics) {
        Fin::init(&st.TABS, arr![s!("Graphics"), s!("Game"), s!("Controls"), s!("Credits")]);
        Fin::init(&st.AIRS, arr![s!("Natural"), s!("Clear"), s!("Dreamy"), s!("Vivid"), s!("Brooding")]);
        Fin::init(&st.AIR, arr![arr![1., 1., 1., 1., 1., 1., 1., 1., 1., 1.1], arr![0.35, 0.3, 0.7, 0.6, 1.2, 1.08, 1.05, 0.8, 1.03, 1.12], arr![1.7, 2.2, 1.8,
            1.1, 0.9, 1.05, 1.25, 2., 1.05, 1.02], arr![0.7, 0.8, 1.3, 0.85, 1., 1.12, 1.2, 1.2, 1.06, 1.38], arr![1.9, 2., 1.2, 1.9, 0.7, 0.8, 0.85, 0.9,
            0.92, 0.82]]);
        Fin::init(&st.CHUNKS, arr![5, 7, 10, 12, 16]);
        Fin::init(&st.PACE, arr![0, 0, 30, 60, 90, 120, 144, 165, 240]);
        Fin::init(&st.PACES, arr![s!("Uncapped"), s!("V-Sync"), s!("At most 30"), s!("At most 60"), s!("At most 90"), s!("At most 120"), s!("At most 144"),
            s!("At most 165"), s!("At most 240")]);
        Fin::init(&st.SIZE, arr![s!("1280 x 720"), s!("1600 x 900"), s!("1920 x 1080"), s!("2560 x 1440"), s!("3840 x 2160")]);
        Fin::init(&st.SIZES, arr![arr![1280, 720], arr![1600, 900], arr![1920, 1080], arr![2560, 1440], arr![3840, 2160]]);
    }
    pub fn new(m: &Ref<Menu>) -> Ref<Settings> {
        let it = Ref::<Settings>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        self.said.set(s!(""));
        Fin::init(&self.m, m.clone());
    }
    pub fn aside(&self) -> bool { self.aside.get() && self.tab.get() == Settings::GRAPHICS }
    pub fn q(&self) -> Ref<Quality> { self.m.game().R.q.clone() }
    /// Draws the page; true when it wants to be closed.
    pub fn draw(&self, W: f32, H: f32) -> bool {
        let side: bool = self.aside();
        let w: f32 = (if side { 640 } else { 1240 }) as f32;
        let h: f32 = 800.;
        let x: f32 = if side { 40. } else { W / 2. - w / 2. };
        let y: f32 = H / 2. - h / 2.;
        let u: Ref<Ui> = self.m.ui();
        self.m.lists(true);
        self.m.frame(x, y, w, h, &s!("Options"));
        let mut tx: f32 = x + 40.;
        let ty: f32 = y + 76.;
        let gap: f32 = 8.;
        let tw: f32 = (w - 80. - 4. * gap) / 5.;
        for i in 0..Settings::st().TABS.len() {
            let on: bool = self.tab.get() == i;
            let o: bool = self.m.over(tx, ty, tw, 42.);
            u.trim(tx, ty, tw, 42., if on { 0xff214446_u32 as i32 } else if o { 0xff233945_u32 as i32 } else { 0xf0101e27_u32 as i32 },
                if on { Hud::TEAL } else if o { Hud::GOLD } else { 0x505f7a80 }, 6.);
            if on { u.rect(tx + 12., ty + 40., tw - 24., 2., 1., Hud::TEAL); }
            u.text(&Settings::st().TABS[i].clone(), tx + tw / 2., ty + 28., (if side { 16 } else { 19 }) as f32, if on { Hud::TEAL } else { Hud::CREAM }, 0.5,
                0);
            if self.m.pressed(&Settings::st().TABS[i], tx, ty, tw, 42.) {
                self.tab.set(i);
                self.m.unroll();
            }
            tx += tw + gap;
        }
        if self.m.button(&s!("Guide"), tx, ty, tw, 42., true) {
            self.m.unroll();
            self.m.guide(&Any::NULL);
            return false;
        }
        if self.tab.get() == Settings::GAME { u.rect(x + w / 2., y + 144., 1., h - 247., 0., 0x506b898b); }
        u.rect(x + 42., y + h - 85., w - 84., 1., 0., 0x7087a7a4);
        match self.tab.get() {
            Settings::GRAPHICS => { self.page(x + 50., y + 132., w - 100., h - 222.); }
            Settings::GAME => { self.game(x + 50., y + 148., w - 100.); }
            Settings::CREDITS => { self.credits(x + 50., y + 148., w - 100.); }
            _ => { self.controls(x + 50., y + 150., w - 100.); }
        }
        let g: Ref<Game> = self.m.game();
        if self.tab.get() < Settings::CONTROLS {
            u.text(&(if side { say!(&s!("%.0f FPS"), g.hud.fps()) } else {
                say!(&s!("%d x %d      /      %.0f FPS      /      GPU %.1f ms      /      Render scale %.0f%%"), g.R.width(), g.R.height(), g.hud.fps(),
                    g.R.gpu_ms.get(), g.R.scale_now.get() * 100.)
            }), x + 50., y + h - 40., 18., Hud::DIM, 0., 0);
        }
        if self.tab.get() == Settings::GRAPHICS && self.m.button(&(if side { s!("Whole page") } else { s!("See the land") }), x
            + w - (if side { 420 } else { 470 }) as f32, y + h - 70., (if side { 180 } else { 210 }) as f32, 48., true) {
            self.aside.set(!self.aside.get());
            self.down.set(0.);
            self.m.unroll();
        }
        let done: bool = self.m.button(&s!("Done"), x + w - (if side { 230 } else { 250 }) as f32, y + h - 70., (if side { 180 } else { 210 }) as f32, 48.,
            true);
        if done { self.m.unroll(); }
        self.m.lists(false);
        done
    }
    /// The page of graphics: two columns, or one at the side, and longer than its window.
    pub fn page(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.m.ui();
        let most: f32 = max(0., self.length.get() - h);
        if self.m.over(x - 20., y, w + 40., h) && self.m.game().win.wheel.get() != 0. {
            self.down.set(self.down.get() - self.m.game().win.wheel.get() as f32 * 70.);
            self.m.unroll();
        }
        self.down.set(max(0., min(most, self.down.get())));
        u.clip(x - 12., y, w + 40., h);
        self.m.within(y, y + h);
        let top: f32 = y + 18. - self.down.get();
        let mut r: f32 = top;
        if self.aside.get() {
            r = self.performance(x, r, w) + 34.;
            r = self.display(x, r, w) + 34.;
            r = self.land(x, r, w) + 34.;
            r = self.light(x, r, w) + 34.;
            r = self.air(x, r, w);
            r = self.sky(x, r, w);
            r = self.sun(x, r, w) + 34.;
            r = self.weather(x, r, w);
            r = self.storms(x, r, w);
        } else {
            let cw: f32 = (w - 50.) / 2.;
            let b: f32 = x + cw + 50.;
            r = max(self.performance(x, r, cw), self.display(b, r, cw)) + 34.;
            r = max(self.land(x, r, cw), self.light(b, r, cw)) + 34.;
            r = self.air(x, r, w);
            r = max(self.sky(x, r, cw), self.sun(b, r, cw)) + 34.;
            r = max(self.weather(x, r, cw), self.storms(b, r, cw));
            u.rect(x + w / 2., y, 1., h, 0., 0x306b898b);
        }
        self.length.set(r - top + 26.);
        u.no_clip();
        self.m.within(-1e9, 1e9);
        if most > 0. {
            let bar: f32 = max(40., h * h / self.length.get());
            u.rect(x + w + 22., y, 5., h, 2., 0xff1b2a33_u32 as i32);
            u.rect(x + w + 22., y + (h - bar) * self.down.get() / most, 5., bar, 2., Hud::TEAL);
        }
    }
    pub fn title(&self, s: &Str, x: f32, y: f32) -> f32 {
        self.m.ui().text(s, x, y, 20., Hud::GOLD, 0., 1);
        y + 14.
    }
    pub fn performance(&self, a: f32, mut r: f32, cw: f32) -> f32 {
        let g: Ref<Game> = self.m.game();
        let q: Ref<Quality> = self.q();
        r = self.title(&s!("Performance"), a, r);
        let p: i32 = self.m.choice(&s!("Quality"), &Quality::st().PRESETS, q.preset.get(), a, r, cw);
        if p != q.preset.get() {
            let v: i32 = q.view_chunks.get();
            let z: i32 = q.horizon.get();
            q.preset(p);
            if q.view_chunks.get() != v || q.horizon.get() != z { self.rebuild(); }
        }
        r += Settings::ROW;
        let t: i32 = self.m.choice(&s!("Ray tracing"), &Quality::st().RT, q.rt_preset.get(), a, r, cw);
        if t != q.rt_preset.get() {
            q.rt(t);
            g.R.cut();
        }
        r += Settings::ROW;
        let z: i32 = self.m.choice(&s!("View distance"), &arr![s!("4 km"), s!("8 km"), s!("12 km"), s!("16 km")], max(0, min(3, q.horizon.get() - 1)), a, r,
            cw);
        if z != q.horizon.get() - 1 {
            q.horizon.set(z + 1);
            self.rebuild();
        }
        r += Settings::ROW;
        // the land beyond is drawn as well, up to the view distance, only simpler
        let c: i32 = self.pick(&s!("Render distance"), &Settings::st().CHUNKS, &s!(""), q.view_chunks.get(), a, r, cw);
        if c != q.view_chunks.get() {
            q.view_chunks.set(c);
            self.rebuild();
        }
        r += Settings::ROW;
        let mut cap: i32 = if q.vsync.get() { 1 } else { 0 };
        {
            let mut i: i32 = 2;
            while i < Settings::st().PACE.len() && cap == 0 {
                if q.frame_cap.get() == Settings::st().PACE[i] { cap = i; }
                i += 1;
            }
        }
        let n: i32 = self.m.list_7(&s!("Frame pacing"), &Settings::st().PACES, cap, &cat!("At most ", q.frame_cap.get()), a, r, cw);
        if n != cap {
            q.frame_cap.set(Settings::st().PACE[n]);
            if q.vsync.get() != (n == 1) {
                q.vsync.set(n == 1);
                g.win.vsync(q.vsync.get());
            }
        }
        r += Settings::ROW;
        q.target_fps.set(self.pick(&s!("Hold frame rate"), &arr![60, 90, 120, 165], &s!(""), q.target_fps.get(), a, r, cw));
        r += Settings::ROW;
        q.dynamic.set(self.m.toggle(&s!("Adapt resolution"), q.dynamic.get(), a, r, cw));
        r += Settings::ROW;
        q.render_scale.set(self.pick(&s!("Render scale"), &arr![58, 67, 77, 87, 100], &s!("%"), q.render_scale.get(), a, r, cw));
        r += Settings::ROW;
        g.opt.show_fps.set(self.m.toggle(&s!("Show frame rate"), g.opt.show_fps.get(), a, r, cw));
        r + Settings::ROW
    }
    pub fn display(&self, b: f32, mut r: f32, cw: f32) -> f32 {
        let g: Ref<Game> = self.m.game();
        let q: Ref<Quality> = self.q();
        r = self.title(&s!("Display"), b, r);
        let fs: bool = self.m.toggle(&s!("Full screen"), q.fullscreen.get(), b, r, cw);
        if fs != q.fullscreen.get() {
            q.fullscreen.set(fs);
            g.win.fullscreen(fs);
        }
        r += Settings::ROW;
        let mut size: i32 = -1;
        for i in 0..Settings::st().SIZES.len() {
            if !q.fullscreen.get() && g.win.w.get() == Settings::st().SIZES[i][0] && g.win.h.get() == Settings::st().SIZES[i][1] { size = i; }
        }
        let s: i32 = self.m.list_7(&s!("Window resolution"), &Settings::st().SIZE, size,
            &(if q.fullscreen.get() { s!("Full screen") } else { cat!(g.win.w.get(), " x ", g.win.h.get()) }), b, r, cw);
        if s != size {
            // choosing a size means a window
            q.window_width.set(Settings::st().SIZES[s][0]);
            q.window_height.set(Settings::st().SIZES[s][1]);
            g.win.size(q.window_width.get(), q.window_height.get());
            if q.fullscreen.get() {
                q.fullscreen.set(false);
                g.win.fullscreen(false);
            }
        }
        r += Settings::ROW;
        let by: i32 = self.m.list_7(&s!("Renderer"), &Backend::st().NAMES, q.renderer.get(), &s!(""), b, r, cw);
        if by != q.renderer.get() {
            q.renderer.set(by);
            Backend::forget(&g.home);
        }
        r += Settings::ROW;
        let hint: Str = Backend::hint(q.renderer.get());
        if !hint.is_null() {
            self.m.ui().text(&hint, b, r + 2., 16., Hud::GOLD, 0., 0);
            r += 32.;
        }
        q.fov.set(self.m.slider(&s!("Field of view"), q.fov.get(), 50., 110., &s!("%.0f"), b, r, cw));
        r += Settings::ROW;
        q.brightness.set(self.m.slider(&s!("Brightness"), q.brightness.get(), 0.7, 1.5, &s!("%.2f"), b, r, cw));
        r += Settings::ROW;
        q.saturation.set(self.m.slider(&s!("Colour"), q.saturation.get(), 0.4, 1.6, &s!("%.2f"), b, r, cw));
        r += Settings::ROW;
        q.sharpen.set(self.m.slider(&s!("Sharpness"), q.sharpen.get(), 0., 1., &s!("%.2f"), b, r, cw));
        r += Settings::ROW;
        q.outlines.set(self.m.toggle(&s!("Drawn outlines"), q.outlines.get(), b, r, cw));
        r += Settings::ROW;
        g.opt.shake.set(self.m.toggle(&s!("Camera shake"), g.opt.shake.get(), b, r, cw));
        r += Settings::ROW;
        if Avatar::kit().is_some() {
            g.opt.hero.set(self.m.toggle(&s!("New character"), g.opt.hero.get(), b, r, cw));
            r += Settings::ROW;
        }
        self.m.interface_size(&s!("Interface size"), b, r, cw);
        r + Settings::ROW
    }
    /// One of some numbers; none of them is marked when it is another.
    pub fn pick(&self, label: &Str, of: &Arr<i32>, unit: &Str, now: i32, x: f32, y: f32, w: f32) -> i32 {
        let s: Arr<Str> = Arr::<Str>::new(of.len());
        let mut k: i32 = -1;
        for i in 0..of.len() {
            s.set(i, cat!(of[i], unit));
            if of[i] == now { k = i; }
        }
        k = self.m.choice(label, &s, k, x, y, w);
        if k < 0 { now } else { of[k] }
    }
    pub fn land(&self, a: f32, mut r: f32, cw: f32) -> f32 {
        let g: Ref<Game> = self.m.game();
        let q: Ref<Quality> = self.q();
        r = self.title(&s!("Land and pictures"), a, r);
        self.look(&g, a, r, cw);
        r += Settings::ROW;
        let px: i32 = self.m.choice(&s!("Terrain textures"), &arr![cat!("Auto (", if q.preset.get() == 0 { 512 } else { 1024 }, ")"), s!("256"), s!("512"),
            s!("1024")], clamp_i(q.block_textures.get() as i64, 0, 3), a, r, cw);
        if px != q.block_textures.get() {
            q.block_textures.set(px);
            Textures::resize(&g.R);
        }
        r += Settings::ROW;
        let f: i32 = if q.filtering.get() == 0 { 0 } else { 1 + trailing_zeros(clamp_i(q.filtering.get() as i64, 1, 16)) };
        let k: i32 = self.m.choice(&s!("Anisotropic filtering"), &arr![s!("Auto"), s!("1"), s!("2"), s!("4"), s!("8"), s!("16")], f, a, r, cw);
        if k != f { q.filtering.set(if k == 0 { 0 } else { 1_i32 << k - 1 }); }
        r += Settings::ROW;
        let auto: Str = cat!("Auto (", 1_i32 << q.preset_material_tier() - 1, "K)");
        q.material_quality.set(self.m.choice(&s!("Model materials"), &arr![auto.clone(), s!("1K"), s!("2K"), s!("4K")],
            clamp_i(q.material_quality.get() as i64, 0, 3), a, r, cw));
        r += Settings::ROW;
        q.relief.set(self.m.choice(&s!("Surface depth"), &arr![s!("Auto"), s!("Flat"), s!("Close by"), s!("Further")], clamp_i(q.relief.get() as i64, 0, 3),
            a, r, cw));
        r += Settings::ROW;
        q.shine.set(self.m.choice(&s!("Surface shine"), &arr![s!("Auto"), s!("Sky"), s!("Screen"), s!("Ray traced")], clamp_i(q.shine.get() as i64, 0, 3),
            a, r, cw));
        r += Settings::ROW;
        q.grass_distance.set(self.m.slider(&s!("Grass distance"), q.grass_distance.get(), 0., 175., &s!("%.0f m"), a, r, cw));
        r += Settings::ROW;
        q.grass_density.set(self.m.slider(&s!("Grass thickness"), q.grass_density.get(), 0.2, 1., &s!("%.2f"), a, r, cw));
        r + Settings::ROW
    }
    pub fn light(&self, b: f32, mut r: f32, cw: f32) -> f32 {
        let g: Ref<Game> = self.m.game();
        let q: Ref<Quality> = self.q();
        r = self.title(&s!("Shadows, water and glass"), b, r);
        let sun: Arr<i32> = arr![0, 1024, 2048, 3072, 4096];
        let was: i32 = if q.sun_shadows.get() { q.shadow_size.get() } else { 0 };
        let mut now: i32 = 0;
        for i in 1..5 {
            if sun[i] == was { now = i; }
        }
        let k: i32 = self.m.choice(&s!("Sun shadows"), &arr![s!("Off"), s!("1024"), s!("2048"), s!("3072"), s!("4096")], now, b, r, cw);
        if k != now {
            q.sun_shadows.set(k > 0);
            if k > 0 { q.shadow_size.set(sun[k]); }
            g.R.cut();
        }
        r += Settings::ROW;
        q.shadow_distance.set(self.m.slider(&s!("Shadows reach"), q.shadow_distance.get(), 80., 520., &s!("%.0f m"), b, r, cw));
        r += Settings::ROW;
        q.ao.set(self.m.toggle(&s!("Contact shadows"), q.ao.get(), b, r, cw));
        r += Settings::ROW;
        q.water.set(self.m.choice(&s!("Water quality"), &arr![s!("Simple"), s!("Detailed"), s!("Reflecting")], clamp_i(q.water.get() as i64, 0, 2), b, r, cw));
        r += Settings::ROW;
        q.glass_detail.set(self.m.choice(&s!("Glass and ice"), &arr![s!("Auto"), s!("Plain"), s!("Refracting"), s!("Coloured")],
            clamp_i(q.glass_detail.get() as i64, 0, 3), b, r, cw));
        r += Settings::ROW;
        q.glass_mirror.set(self.m.choice(&s!("Glass reflections"), &arr![s!("Auto"), s!("Sky"), s!("Screen"), s!("Ray traced")],
            clamp_i(q.glass_mirror.get() as i64, 0, 3), b, r, cw));
        r + Settings::ROW
    }
    /// Whether the land is made of blocks or smooth.
    pub fn look(&self, g: &Ref<Game>, x: f32, y: f32, w: f32) {
        let o: Ref<Options> = g.opt.clone();
        let k: i32 = self.m.choice(&s!("Look of the land"), &arr![s!("Blocks"), s!("Smooth")], if o.blocks.get() { 0 } else { 1 }, x, y, w);
        if (k == 0) != o.blocks.get() {
            o.blocks.set(k == 0);
            g.look();
        }
    }
    pub fn rebuild(&self) {
        let g: Ref<Game> = self.m.game();
        if !g.world.peek().is_null() {
            g.R.new_scene();
            g.world.peek().remesh_all();
        }
    }
    /// Ready-made moods of the sky; the options below are what they change.
    pub fn air(&self, x: f32, mut r: f32, w: f32) -> f32 {
        let q: Ref<Quality> = self.q();
        r = self.title(&s!("Sky and light"), x, r);
        let bw: f32 = (w - (4 * 8) as f32) / 5.;
        for i in 0..Settings::st().AIRS.len() {
            let v: Arr<f32> = Settings::st().AIR[i].clone();
            if self.m.button(&Settings::st().AIRS[i].clone(), x + i as f32 * (bw + 8.), r, bw, 38., !Settings::same(&q, &v)) {
                q.air();
                q.haze.set(v[0]);
                q.mist.set(v[1]);
                q.rays.set(v[2]);
                q.cloud_amount.set(v[3]);
                q.cloud_height.set(v[4]);
                q.sunlight.set(v[5]);
                q.skylight.set(v[6]);
                q.glow.set(v[7]);
                q.brightness.set(v[8]);
                q.saturation.set(v[9]);
            }
        }
        r + 52.
    }
    pub fn sky(&self, x: f32, mut r: f32, w: f32) -> f32 {
        let q: Ref<Quality> = self.q();
        q.clouds.set(self.m.toggle(&s!("Volumetric clouds"), q.clouds.get(), x, r, w));
        r += Settings::ROW;
        q.cloud_amount.set(self.m.slider(&s!("Cloud amount"), q.cloud_amount.get(), 0., 2., &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.cloud_height.set(self.m.slider(&s!("Cloud height"), q.cloud_height.get(), 0.5, 2., &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.cloud_shade.set(self.m.toggle(&s!("Cloud shadows"), q.cloud_shade.get(), x, r, w));
        r += Settings::ROW;
        q.haze.set(self.m.slider(&s!("Distance haze"), q.haze.get(), 0., 3., &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.mist.set(self.m.slider(&s!("Valley mist"), q.mist.get(), 0., 3., &s!("%.2f"), x, r, w));
        r + Settings::ROW
    }
    pub fn sun(&self, x: f32, mut r: f32, w: f32) -> f32 {
        let q: Ref<Quality> = self.q();
        q.sunlight.set(self.m.slider(&s!("Sunlight"), q.sunlight.get(), 0.4, 1.6, &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.skylight.set(self.m.slider(&s!("Light in the shade"), q.skylight.get(), 0.4, 2.2, &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.shafts.set(self.m.toggle(&s!("Sun rays"), q.shafts.get(), x, r, w));
        r += Settings::ROW;
        q.rays.set(self.m.slider(&s!("Strength of rays"), q.rays.get(), 0., 2.5, &s!("%.2f"), x, r, w));
        r += Settings::ROW;
        q.bloom.set(self.m.toggle(&s!("Glow"), q.bloom.get(), x, r, w));
        r += Settings::ROW;
        q.glow.set(self.m.slider(&s!("Strength of glow"), q.glow.get(), 0., 2.5, &s!("%.2f"), x, r, w));
        r + Settings::ROW
    }
    /// One of the weather's own options, see weather_live; they lie in a file of their own.
    fn wx(&self, i: usize, label: &Str, of: &Arr<Str>, from: usize, x: f32, r: f32, w: f32) -> f32 {
        let (g, n) = (self.m.game(), of.len() as usize);
        let was: usize = crate::weather_live::option(&g, i);
        // Auto stands first here and last in the file
        let now: i32 = self.m.choice(label, of, ((was + from) % n) as i32, x, r, w);
        crate::weather_live::set_option(&g, i, (now as usize + n - from) % n);
        r + Settings::ROW
    }
    pub fn weather(&self, x: f32, mut r: f32, w: f32) -> f32 {
        r = self.title(&s!("Weather"), x, r);
        let steps: Arr<Str> = arr![s!("Auto"), s!("Low"), s!("Medium"), s!("High"), s!("Ultra")];
        for (i, label) in [s!("Cloud detail"), s!("Rain and snow"), s!("Cloud shadow detail"), s!("Weather fog")].iter().enumerate() { r = self.wx(i, label, &steps, 1, x, r, w); }
        r
    }
    pub fn storms(&self, x: f32, mut r: f32, w: f32) -> f32 {
        let g: Ref<Game> = self.m.game();
        r = self.title(&s!("Storms and preview"), x, r);
        r = self.wx(7, &s!("Lightning"), &arr![s!("Off"), s!("Reduced"), s!("Full")], 0, x, r, w);
        for (i, label) in [(4, s!("Wet reflections")), (8, s!("Thunder captions"))] {
            let on: bool = self.m.toggle(&label, crate::weather_live::option(&g, i) > 0, x, r, w);
            crate::weather_live::set_option(&g, i, on as usize);
            r += Settings::ROW;
        }
        if g.world.peek().is_null() { return r; }
        // only to look at: the world's own weather goes on underneath and comes back
        let mut all: Vec<Str> = vec![s!("Natural")];
        for n in crate::weather_live::names() { all.push(Str::from(n[..1].to_uppercase() + &n[1..])); }
        let was: i32 = crate::weather_live::trying().map_or(0, |k| k as i32 + 1);
        let now: i32 = self.m.list_7(&s!("Preview weather"), &Arr::from_vec(all), was, &s!(""), x, r, w);
        if now != was { crate::weather_live::try_out(if now > 0 { Some(now as usize - 1) } else { None }, false); }
        r += Settings::ROW;
        if self.m.button(&s!("Show every weather in two minutes"), x, r, w, 38., true) {
            crate::weather_live::try_out(Some(0), true);
            self.m.close();
        }
        r + Settings::ROW
    }
    pub fn same(q: &Ref<Quality>, v: &Arr<f32>) -> bool {
        Settings::near(q.haze.get(), v[0]) && Settings::near(q.mist.get(), v[1]) && Settings::near(q.rays.get(), v[2]) && Settings::near(q.cloud_amount.get(),
            v[3]) && Settings::near(q.cloud_height.get(), v[4]) && Settings::near(q.sunlight.get(), v[5]) && Settings::near(q.skylight.get(), v[6])
            && Settings::near(q.glow.get(), v[7]) && Settings::near(q.brightness.get(), v[8]) && Settings::near(q.saturation.get(), v[9]) && q.clouds.get()
            && q.cloud_shade.get()
    }
    pub fn near(a: f32, b: f32) -> bool { (a - b).abs() < 0.005 }
    pub fn game(&self, x: f32, y: f32, w: f32) {
        let g: Ref<Game> = self.m.game();
        let o: Ref<Options> = g.opt.clone();
        let cw: f32 = (w - 50.) / 2.;
        let a: f32 = x;
        let b: f32 = x + cw + 50.;
        let st: f32 = 47.;
        let mut r: f32 = y;
        let u: Ref<Ui> = self.m.ui();
        u.text(&s!("Gameplay"), a, r, 20., Hud::GOLD, 0., 1);
        u.text(&s!("Sound and help"), b, r, 20., Hud::GOLD, 0., 1);
        r += 14.;
        let R: f32 = r;
        o.sensitivity.set(self.m.slider(&s!("Mouse speed"), o.sensitivity.get(), 0.2, 3., &s!("%.2f"), a, r, cw));
        r += st;
        o.invert_y.set(self.m.toggle(&s!("Invert mouse"), o.invert_y.get(), a, r, cw));
        r += st;
        o.difficulty.set(self.m.choice(&s!("Enemies"), &Options::st().DIFFICULTY, o.difficulty.get(), a, r, cw));
        r += st;
        o.auto_jump.set(self.m.toggle(&s!("Hop up blocks"), o.auto_jump.get(), a, r, cw));
        r += st;
        o.level_ups.set(self.m.toggle(&s!("Open level-ups"), o.level_ups.get(), a, r, cw));
        r += st;
        o.dismember.set(self.m.toggle(&s!("Severed limbs"), o.dismember.get(), a, r, cw));
        r += st;
        o.refill.set(self.m.toggle(&s!("Fill the empty hand"), o.refill.get(), a, r, cw));
        r += st;
        o.right_tool.set(self.m.toggle(&s!("Pick the right tool"), o.right_tool.get(), a, r, cw));
        r += st;
        o.words.set(self.m.toggle(&s!("Write what people say"), o.words.get(), a, r, cw));
        r += st;
        o.remarks.set(self.m.toggle(&s!("My hero talks"), o.remarks.get(), a, r, cw));
        r = R;
        r = self.m.sound_output(b, r, cw);
        o.master.set(self.m.slider(&s!("Volume"), o.master.get(), 0., 1., &s!("%.2f"), b, r, cw));
        r += st;
        o.effects.set(self.m.slider(&s!("Effects"), o.effects.get(), 0., 1., &s!("%.2f"), b, r, cw));
        r += st;
        for (i, label) in [(6, s!("Rain and wind")), (5, s!("Thunder"))] {
            let v: f32 = crate::weather_live::option(&g, i) as f32 * 0.2;
            crate::weather_live::set_option(&g, i, (self.m.slider(&label, v, 0., 1., &s!("%.1f"), b, r, cw) * 5.).round() as usize);
            r += st;
        }
        o.music.set(self.m.slider(&s!("Music"), o.music.get(), 0., 1., &s!("%.2f"), b, r, cw));
        r += st;
        o.voices.set(self.m.slider(&s!("Voices"), o.voices.get(), 0., 1., &s!("%.2f"), b, r, cw));
        r += st;
        o.names.set(self.m.toggle(&s!("Name what I see"), o.names.get(), b, r, cw));
        r += st;
        o.quiet.set(self.m.toggle(&s!("Quiet screen in peace"), o.quiet.get(), b, r, cw));
        r += st;
        o.nearby.set(self.m.toggle(&s!("Craft from chests nearby"), o.nearby.get(), b, r, cw));
        r += st;
        let song: Str = g.sound.current_song();
        let half: f32 = (cw - 10.) / 2.;
        if self.m.button(&s!("Hide current song"), b, r, half, 40., !song.is_null()) && !song.is_null()
            && !g.sound.hide_song(&song) { g.toast(&s!("Could not save music settings")); }
        if self.m.button(&s!("Restore hidden songs"), b + half + 10., r, half, 40., g.sound.hidden_songs())
            && !g.sound.hide_song(&Str::NULL) { g.toast(&s!("Could not save music settings")); }
    }
    pub fn thanks() -> Str {
        if !Settings::st().thanks.peek().is_null() { return Settings::st().thanks.get(); }
        let l: Set<Str> = Set::sorted_by(|a: &Str, b: &Str| a.compare_ignore_case(b));
        {
            let end = attempt(|| -> Flow<()> {
                let q: Matcher = Pattern::compile(&s!(" by (\\S+)\\s+https://opengameart")).matcher(&Files::read_string(&Path::of_parts([&rt::text::setting_or(&s!("engine.res"), &s!("res")), &s!("sounds"), &s!("CREDITS.txt")])));
                while q.find() {
                    let n: Str = q.group(1).replace(&s!("1gmailcom"), &s!(""));
                    l.add(if n.equals(&s!("kenney")) { s!("Kenney") } else { n.clone() });
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("credits"), &e); }
                Err(e) => e.throw(),
            }
        }
        Settings::st().thanks.put(Str::join(&s!(",  "), &l.to_list()))
    }
    pub fn credits(&self, x: f32, y: f32, w: f32) {
        let u: Ref<Ui> = self.m.ui();
        let cw: f32 = (w - 60.) / 2.;
        let b: f32 = x + cw + 60.;
        let mut r: f32 = y;
        r = self.part(&s!("3D models and movements"), &s!("Models made with Tripo AI (tripo3d.ai), movements of people with Meshy (meshy.ai)."), x, r, cw);
        r = self.part(&s!("Voices and new music"), &s!("Spoken by voices made with Suno AI (suno.com), together with many pieces of music, for this game."), x,
            r, cw);
        r = self.part(&s!("Pictures"), &s!("Textures, cards and menu art made with ChatGPT for this game."), x, r, cw);
        r = self.part(&s!("Sounds that ask for credit"), &s!("\"Pig grunt\" by Erdie, Wikimedia Commons. \"Mining Pick\" by spookymodem, OpenGameArt. Both Creative Commons Attribution 3.0 (creativecommons.org/licenses/by/3.0), cut and made as loud as the others."), x, r, cw);
        r = self.part(&s!("Wild voices"), &s!("Wolves, elk, owls, streams, wind and the sea were recorded by the U.S. National Park Service. Horse, hens, rabbit and one of the pigs: alys, stilgar, kessir and others on Wikimedia Commons."), x, r, cw);
        self.part(&s!("Programs"), &s!("Java by OpenJDK and Eclipse Adoptium. LWJGL 3, GLFW, OpenAL Soft, jemalloc and stb."), x, r, cw);
        r = self.part(&s!("Sounds and music from OpenGameArt"), &s!("Given to everybody for free (CC0). Thank you!"), b, y, cw);
        r = u.wrap(&Settings::thanks(), b, r, cw, 18., Hud::CREAM, 0) + 30.;
        self.part(&s!("Playing and sharing"), &s!("Hollowpeak is free: made to play and share, not to sell. Titles and links for every sound are in CREDITS.txt in the game's folder."), b, r, cw);
    }
    pub fn part(&self, title: &Str, s: &Str, x: f32, y: f32, w: f32) -> f32 {
        let u: Ref<Ui> = self.m.ui();
        u.text(title, x, y, 20., Hud::GOLD, 0., 1);
        u.wrap(s, x, y + 28., w, 18., Hud::CREAM, 0) + 22.
    }
    /// Waits for the new key; true while it does, so that nothing else reacts.
    pub fn take(&self, w: &Ref<Window>) -> bool {
        if self.catching.get().is_null() { return false; }
        let c: i32 = w.any();
        if c < 0 { return true; }
        self.ate.set(true);
        let k: Key = self.catching.get();
        self.catching.set(Key::NULL);
        if c == keyc::GLFW_KEY_ESCAPE {
            self.said.set(s!(""));
            return true;
        }
        k.now.set(c);
        self.m.game().sound.ui(&s!("click"), 0.5, 1.2);
        let l: List<Key> = k.clash();
        self.said.set(if l.is_empty() { s!("") } else {
            cat!(k.label(), " is also used for: ", Str::join(&s!("; "), &l.clone().map(|&q: &Key| Settings::name(q).to_lower_case())))
        });
        true
    }
    pub fn name(k: Key) -> Str {
        if k.ordinal() >= Key::SLOT1.ordinal() && k.ordinal() <= Key::SLOT9.ordinal() { cat!("Place ", k.title) } else { k.title.clone() }
    }
    pub fn controls(&self, x: f32, y: f32, w: f32) {
        self.keys(x, y - 4., w, 566., true);
        let u: Ref<Ui> = self.m.ui();
        u.text(&(if !self.catching.get().is_null() { s!("Press a key, a mouse button or turn the wheel. Esc cancels.") } else if self.said.peek().is_empty() { s!("Click a key to change it. Esc always opens the menu.") } else { self.said.get() }), x, y + 610., 18., if !self.catching.get().is_null() { Hud::TEAL } else if self.said.peek().is_empty() { Hud::DIM } else { Hud::RED }, 0., 0);
        if self.m.button(&s!("Reset all keys"), x + w - 420., y + 580., 200., 48., true) {
            Key::usual();
            self.said.set(s!(""));
        }
    }
    /// All keys in three columns, to read or to change.
    pub fn keys(&self, x: f32, y: f32, w: f32, h: f32, change: bool) {
        let u: Ref<Ui> = self.m.ui();
        let gap: f32 = 34.;
        let cw: f32 = (w - 2. * gap) / 3.;
        let st: f32 = h / 18.;
        let bw: f32 = 118.;
        let bh: f32 = st - 4.;
        for c in 0..3 {
            let a: f32 = x + c as f32 * (cw + gap);
            let mut r: f32 = y;
            for o in Key::st().PAGE[c].clone().iter() {
                let mut s: Str = Default::default();
                if o.bind_to(&mut s) {
                    u.text(&s, a, r + st * 0.72, 19., Hud::GOLD, 0., 1);
                    r += st;
                    continue;
                }
                let k: Key = o.take::<Key>();
                let i: i32 = k.ordinal() - Key::SLOT1.ordinal();
                if i >= 0 && i < 9 {
                    let q: f32 = (cw - 12.) / 3.;
                    for n in 0..3 {
                        let e: Key = Key::slot(i + n);
                        u.text(&e.title, a + n as f32 * (q + 6.), r + st * 0.70, 16., Hud::CREAM, 0., 0);
                        self.box_(e, a + n as f32 * (q + 6.) + 16., r + 2., q - 16., bh, change);
                    }
                } else {
                    u.text(&k.title, a, r + st * 0.70, 17., Hud::CREAM, 0., 0);
                    self.box_(k, a + cw - bw, r + 2., bw, bh, change);
                }
                r += st;
            }
        }
    }
    pub fn box_(&self, k: Key, x: f32, y: f32, w: f32, h: f32, change: bool) {
        let u: Ref<Ui> = self.m.ui();
        let on: bool = change && self.catching.get() == k;
        let o: bool = change && self.m.over(x, y, w, h);
        u.trim(x, y, w, h, if on { 0xff214446_u32 as i32 } else if o { 0xff233945_u32 as i32 } else { 0xff142a36_u32 as i32 },
            if on { Hud::TEAL } else if !k.clash().is_empty() { Hud::RED } else if o { Hud::GOLD } else { 0x91d9b468_u32 as i32 }, 5.);
        let s: Str = if on { if w < 100. { s!("...") } else { s!("Press a key") } } else { k.label() };
        let mut z: f32 = 16.;
        while z > 10. && u.width(&s, z, 0) > w - 8. { z -= 0.5; }
        u.text(&s, x + w / 2., y + h / 2. + 6., z, if on { Hud::TEAL } else if k.now.get() != k.usual.get() { Hud::CREAM } else { Hud::GOLD }, 0.5, 0);
        if change && self.m.pressed(&cat!("Key ", Settings::name(k)), x, y, w, h) {
            self.catching.set(k);
            self.said.set(s!(""));
        }
    }
}

