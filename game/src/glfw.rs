//! GLFW, the library that opens the window and reads keys and mouse.
use crate::dll::Dll;
use std::ffi::{c_char, c_void};

fn lib() -> Option<&'static Dll> {
    static LIB: std::sync::OnceLock<Option<Dll>> = std::sync::OnceLock::new();
    LIB.get_or_init(|| Dll::open("glfw.dll")).as_ref()
}
pub fn there() -> bool {
    lib().is_some()
}
#[repr(C)]
pub struct Mode {
    pub w: i32,
    pub h: i32,
    pub red: i32,
    pub green: i32,
    pub blue: i32,
    pub rate: i32,
}
#[repr(C)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: *const u8,
}
pub type Win = *mut c_void;
crate::outside! { lib;
    init = "glfwInit"() -> i32;
    terminate = "glfwTerminate"();
    on_error = "glfwSetErrorCallback"(f: extern "C" fn(i32, *const c_char)) -> *mut c_void;
    default_hints = "glfwDefaultWindowHints"();
    hint = "glfwWindowHint"(what: i32, v: i32);
    create = "glfwCreateWindow"(w: i32, h: i32, title: *const c_char, monitor: *mut c_void, share: Win) -> Win;
    destroy = "glfwDestroyWindow"(w: Win);
    win32 = "glfwGetWin32Window"(w: Win) -> i64;
    framebuffer = "glfwGetFramebufferSize"(w: Win, x: *mut i32, y: *mut i32);
    get_pos = "glfwGetWindowPos"(w: Win, x: *mut i32, y: *mut i32);
    get_size = "glfwGetWindowSize"(w: Win, x: *mut i32, y: *mut i32);
    set_pos = "glfwSetWindowPos"(w: Win, x: i32, y: i32);
    set_size = "glfwSetWindowSize"(w: Win, x: i32, y: i32);
    restore = "glfwRestoreWindow"(w: Win);
    show = "glfwShowWindow"(w: Win);
    focus = "glfwFocusWindow"(w: Win);
    monitor = "glfwGetPrimaryMonitor"() -> *mut c_void;
    video_mode = "glfwGetVideoMode"(m: *mut c_void) -> *const Mode;
    set_monitor = "glfwSetWindowMonitor"(w: Win, m: *mut c_void, x: i32, y: i32, a: i32, b: i32, rate: i32);
    set_icon = "glfwSetWindowIcon"(w: Win, n: i32, i: *const Image);
    poll = "glfwPollEvents"();
    wait = "glfwWaitEventsTimeout"(seconds: f64);
    wake = "glfwPostEmptyEvent"();
    closing = "glfwWindowShouldClose"(w: Win) -> i32;
    set_closing = "glfwSetWindowShouldClose"(w: Win, v: i32);
    input_mode = "glfwSetInputMode"(w: Win, what: i32, v: i32);
    raw_motion = "glfwRawMouseMotionSupported"() -> i32;
    set_cursor = "glfwSetCursorPos"(w: Win, x: f64, y: f64);
    key_name = "glfwGetKeyName"(key: i32, scan: i32) -> *const c_char;
    on_key = "glfwSetKeyCallback"(w: Win, f: extern "C" fn(Win, i32, i32, i32, i32)) -> *mut c_void;
    on_button = "glfwSetMouseButtonCallback"(w: Win, f: extern "C" fn(Win, i32, i32, i32)) -> *mut c_void;
    on_cursor = "glfwSetCursorPosCallback"(w: Win, f: extern "C" fn(Win, f64, f64)) -> *mut c_void;
    on_scroll = "glfwSetScrollCallback"(w: Win, f: extern "C" fn(Win, f64, f64)) -> *mut c_void;
    on_char = "glfwSetCharCallback"(w: Win, f: extern "C" fn(Win, u32)) -> *mut c_void;
    on_size = "glfwSetFramebufferSizeCallback"(w: Win, f: extern "C" fn(Win, i32, i32)) -> *mut c_void;
    on_focus = "glfwSetWindowFocusCallback"(w: Win, f: extern "C" fn(Win, i32)) -> *mut c_void;
}
/// What stands on a key, as the keyboard is set up; nothing for keys without a sign.
pub fn glfw_get_key_name(key: i32, scan: i32) -> crate::prelude::Str {
    if !there() {
        return Default::default();
    }
    let p = unsafe { key_name(key, scan) };
    if p.is_null() { Default::default() } else { crate::prelude::Str::from(&*unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy()) }
}
