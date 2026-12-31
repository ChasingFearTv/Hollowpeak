#[allow(unused_imports)]
use crate::prelude::*;

/// What draws: Vulkan, always. The choice of OpenGL ended with the Java version.
pub struct Backend;
#[derive(Default)]
pub struct BackendStatics {
    pub NAMES: Fin<Arr<Str>>,
}
static BACKEND: rt::shared::Statics<BackendStatics> = rt::shared::Statics::new();
impl Backend {
    pub fn st() -> &'static BackendStatics { BACKEND.get(|s| Fin::init(&s.NAMES, arr![s!("Vulkan")])) }
    pub fn choose(_home: &Path, _settings: &Path, safe: bool) {
        Log::info(&cat!("Renderer: Vulkan", if safe { s!(", safe mode") } else { s!("") }));
    }
    pub fn starting() {}
    pub fn started() {}
    pub fn again(_args: &Arr<Str>, _settings: &Path) -> bool { false }
    pub fn forget(_home: &Path) {}
    pub fn hint(_now: i32) -> Str { Str::NULL }
}
