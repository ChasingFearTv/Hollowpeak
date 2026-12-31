use crate::prelude::*;

/// What the player sees and may choose before the game window opens. Works without the game's assets, so that even a cold driver or shader cache has a window
/// that answers.
#[derive(Default)]
pub struct Startup {
    start: Fin<i64>,
    pub board: Fin<Option<std::sync::Arc<crate::launcher::Board>>>,
}
impl rt::Obj for Startup {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 60003, name: "hp.Startup", above: &[] };
}
impl Startup {
    pub fn new() -> Ref<Startup> {
        let it = Ref::<Startup>::alloc();
        Fin::init(&it.start, nano_time());
        it
    }
    fn elapsed(&self) -> i64 { (nano_time() - self.start.get()) / 1_000_000 }
    /// Checks a required asset, which may have stayed a pointer to the real file, before any library reads it.
    pub fn check_icon(icon: &Path) {
        if std::fs::read(icon.real()).is_ok_and(|b| b.starts_with(b"\x89PNG\r\n\x1a\n")) { return; }
        Ex::text(ExKind::Io, &cat!("Missing or damaged game files (", icon, "). Extract the entire Windows game ZIP. For a source checkout, run git lfs pull.")).throw();
    }
    pub fn begin(&self, visible: bool, icon: &Path) {
        Log::info(&cat!("Startup on ", std::env::consts::OS, " / ", std::env::consts::ARCH, " / Rust / ", rt::threads::cores(), " logical CPUs"));
        Fin::init(&self.board, visible.then(|| crate::launcher::Board::open(icon)));
    }
    pub fn step(&self, percent: i32, text: &Str) {
        if let Some(b) = &*self.board { b.step(percent, text.as_str()) }
        Log::info(&cat!("[", self.elapsed(), " ms] ", text));
    }
    pub fn tier(gpu: &Str, video: i32, cpu: i32) -> i32 {
        let id = gpu.to_lower_case();
        let id = id.as_str();
        if cpu <= 4 || video > 0 && video < 4096 || id.contains("intel") && !id.contains("arc") || ["radeon(tm) graphics", "radeon graphics", "llvmpipe", "software"].iter().any(|n| id.contains(n)) { return 0; }
        if video >= 8192 && cpu >= 8 { 2 } else { 1 }
    }
    pub fn configure(q: &Quality, preset: i32, safe: bool) {
        q.preset(preset);
        if safe { q.material_quality.set(0); }
        q.rt(if preset == 2 { 2 } else { 0 });
        q.fullscreen.set(preset == 2);
        q.dynamic.set(true);
        q.target_fps.set(if preset == 2 { 90 } else { 60 });
        q.render_scale.set(if preset == 0 { 77 } else { 100 });
        if safe { for v in [&q.clouds, &q.cloud_shade, &q.bloom, &q.shafts] { v.set(false); } }
    }
    pub fn graphics(&self, q: &Quality, fresh: bool, safe: bool) {
        let gpu = Gl::gl_get_string(glc::GL_RENDERER);
        let mb = Gl::gl_get_integer(0x9047) / 1024;
        Log::info(&cat!(Gl::gl_get_string(glc::GL_VERSION), " / ", Gl::gl_get_string(glc::GL_VENDOR), " / ", gpu, if mb > 0 { cat!(" / ", mb, " MiB dedicated") } else { s!(" / VRAM unknown") }));
        if safe || fresh { Startup::configure(q, if safe { 0 } else { Startup::tier(&gpu, mb, rt::threads::cores()) }, safe); }
        Log::info(&cat!(if safe { "Safe mode" } else if fresh { "Automatic" } else { "Saved" }, " preset ", q.preset.get(), " / scale ", q.render_scale.get(), "% / RT ", q.rt_preset.get(), " / fullscreen ", q.fullscreen.get()));
    }
    /// The hidden game has drawn its first frame. The windows of both keep answering until the player wants to begin.
    pub fn await_play(&self) {
        if let Some(b) = &*self.board {
            b.ready();
            while !b.wants_to_play() { Window::wait(0.05); }
        }
    }
    pub fn close(&self) { if let Some(b) = &*self.board { b.close() } }
}
