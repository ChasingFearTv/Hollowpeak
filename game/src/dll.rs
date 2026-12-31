//! Libraries of other makers that are loaded at start: OpenAL Soft and GLFW, the same files the game has always come with.
use std::ffi::{CString, c_char, c_void};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}

pub struct Dll(usize);
impl Dll {
    /// Looks beside the program and in the folder it was started from.
    pub fn open(name: &str) -> Option<Dll> {
        let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name)));
        let here = std::env::current_dir().ok().map(|d| d.join(name));
        for p in [beside, here].into_iter().flatten().filter(|p| p.is_file()) {
            let w: Vec<u16> = p.to_string_lossy().encode_utf16().chain([0]).collect();
            let l = unsafe { LoadLibraryW(w.as_ptr()) };
            if !l.is_null() {
                return Some(Dll(l as usize));
            }
        }
        None
    }
    /// 0 when there is no such function.
    pub fn find(&self, name: &str) -> usize {
        let n = CString::new(name).unwrap();
        unsafe { GetProcAddress(self.0 as *mut c_void, n.as_ptr()) as usize }
    }
}

/// Declares functions of a library: `$lib` gives the library, each function is looked up once.
#[macro_export]
macro_rules! outside {
    ($lib:path; $($(#[$m:meta])* $rust:ident = $name:literal ($($a:ident: $t:ty),*) $(-> $r:ty)?;)*) => { $(
        $(#[$m])*
        pub unsafe fn $rust($($a: $t),*) $(-> $r)? {
            static AT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
            let at = *AT.get_or_init(|| $lib().map_or(0, |l| l.find($name)));
            if at == 0 { rt::fail(rt::ExKind::Link, concat!($name, " is missing")) }
            unsafe { std::mem::transmute::<usize, extern "C" fn($($t),*) $(-> $r)?>(at)($($a),*) }
        }
    )* };
}
