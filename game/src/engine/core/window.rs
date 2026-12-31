#[allow(unused_imports)]
use crate::{glfw, prelude::*};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, Ordering::SeqCst};

/// The game window, plus keyboard and mouse state for the current frame.
#[derive(Default)]
#[repr(C)]
pub struct Window {
    pub id: Fin<i64>,
    pub w: Var<i32>,
    pub h: Var<i32>,
    pub down: Fin<Arr<bool>>,
    pub hit: Fin<Arr<bool>>,
    pub mdown: Fin<Arr<bool>>,
    pub mhit: Fin<Arr<bool>>,
    pub mup: Fin<Arr<bool>>,
    pub mx: Var<f64>,
    pub my: Var<f64>,
    pub dx: Var<f64>,
    pub dy: Var<f64>,
    pub wheel: Var<f64>,
    pub lx: Var<f64>,
    pub ly: Var<f64>,
    pub captured: Var<bool>,
    pub focused: Var<bool>,
    pub typed: Fin<Text>,
    pub full: Var<bool>,
    pub saved: Var<Arr<i32>>,
    pub hidden: Fin<bool>,
}
impl rt::Obj for Window {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 60001, name: "engine.core.Window", above: &[] };
}
#[allow(dead_code)]
impl Window {
    /// Keys, mouse buttons and the wheel as one row of numbers: keys as GLFW counts them, then the buttons, then the wheel up and down.
    pub const MOUSE: i32 = 400;
    pub const WHEEL: i32 = 408;
    pub const CODES: i32 = 410;
    pub fn new(title: &Str, w: i32, h: i32, fullscreen: bool, hidden: bool, debug: bool) -> Ref<Window> {
        let it = Ref::<Window>::alloc(); it.construct(title, w, h, fullscreen, hidden, debug); it
    }
    pub fn construct(&self, title: &Str, w: i32, h: i32, fullscreen: bool, hidden: bool, debug: bool) { self.construct_7(title, w, h, fullscreen, hidden,
        debug, false); }
    pub fn new_7(title: &Str, w: i32, h: i32, fullscreen: bool, hidden: bool, debug: bool, defer: bool) -> Ref<Window> {
        let it = Ref::<Window>::alloc(); it.construct_7(title, w, h, fullscreen, hidden, debug, defer); it
    }
    pub fn construct_7(&self, title: &Str, w: i32, h: i32, fullscreen: bool, hidden: bool, _debug: bool, defer: bool) {
        Fin::init(&self.down, Arr::<bool>::new(400));
        Fin::init(&self.hit, Arr::<bool>::new(400));
        Fin::init(&self.mdown, Arr::<bool>::new(8));
        Fin::init(&self.mhit, Arr::<bool>::new(8));
        Fin::init(&self.mup, Arr::<bool>::new(8));
        self.lx.set(f64::NAN);
        self.focused.set(true);
        Fin::init(&self.typed, Text::new());
        Fin::init(&self.hidden, hidden);
        unsafe {
            if !glfw::there() { Ex::text(ExKind::Runtime, &s!("glfw.dll is missing beside the game")).throw(); }
            glfw::on_error(on_error);
            if glfw::init() == 0 { Ex::text(ExKind::Runtime, &s!("could not start the window system")).throw(); }
            glfw::default_hints();
            glfw::hint(0x22001, 0); // no OpenGL
            glfw::hint(0x20004, 0); // not to be seen yet
            if hidden {
                glfw::hint(0x20001, 0);
                glfw::hint(0x20005, 0);
            }
            let name = std::ffi::CString::new(title.as_str()).unwrap();
            let id = glfw::create(w, h, name.as_ptr(), null_mut(), null_mut());
            Fin::init(&self.id, id as i64);
            if id.is_null() {
                glfw::terminate();
                Ex::text(ExKind::Runtime, &s!("The window could not be opened.")).throw();
            }
            let (mut a, mut b) = (0, 0);
            glfw::framebuffer(id, &mut a, &mut b);
            Gl::start(glfw::win32(id), a, b, hidden);
            self.w.set(w);
            self.h.set(h);
            HERE.store(self as *const Window as *mut Window, SeqCst);
            glfw::on_key(id, on_key);
            glfw::on_button(id, on_button);
            glfw::on_cursor(id, on_cursor);
            glfw::on_scroll(id, on_scroll);
            glfw::on_char(id, on_char);
            glfw::on_size(id, on_size);
            glfw::on_focus(id, on_focus);
        }
        if !defer { self.reveal(fullscreen); }
    }
    fn win(&self) -> glfw::Win { self.id.get() as glfw::Win }
    pub fn reveal(&self, fullscreen: bool) {
        if self.hidden.get() { return; }
        if fullscreen { self.fullscreen(true); }
        let (mut a, mut b) = (0, 0);
        unsafe {
            glfw::show(self.win());
            glfw::focus(self.win());
            glfw::framebuffer(self.win(), &mut a, &mut b);
        }
        self.w.set(a);
        self.h.set(b);
    }
    /// The event thread owns the window; a thread of its own builds, while this one keeps answering Windows.
    pub fn load<T: Clone + Default + 'static>(&self, build: &Fun<dyn Fn() -> T>) -> T {
        let build = build.clone();
        let job: Task<T> = Task::of(fun!(move || build()));
        let (j, wake) = (job.clone(), fun!(move || unsafe { glfw::wake() }));
        let loader = Thread::new(fun!(move || { j.run(); wake(); }), &s!("asset-loader"));
        loader.start();
        let mut report_at = nano_time() + 15_000_000_000;
        while !job.is_done() {
            unsafe { glfw::wait(0.05) };
            if nano_time() > report_at {
                Log::info(&cat!("Still loading. ", Store::report()));
                report_at = nano_time() + 30_000_000_000;
            }
        }
        job.get()
    }
    /// Sets the picture in the title bar and the task bar from a PNG file. Does nothing when the file is missing.
    pub fn icon(&self, png: &Path) {
        if !Files::exists(png) { return; }
        let p = match pic::read(Files::read_all_bytes(png).as_u8()) {
            Ok(p) => p,
            Err(e) => return Log::error(&cat!("the window icon could not be read: ", e), &Ex::NULL),
        };
        let sizes = [48, 16].map(|n| p.smaller(n, n));
        let list = [0, 1].map(|i| glfw::Image { w: sizes[i].w as i32, h: sizes[i].h as i32, px: sizes[i].px.as_ptr() });
        unsafe { glfw::set_icon(self.win(), 2, list.as_ptr()) };
    }
    /// Borderless full screen on the monitor the window is on.
    pub fn fullscreen(&self, on: bool) {
        if self.hidden.get() || on == self.full.get() { return; }
        self.full.set(on);
        unsafe {
            if on {
                let (mut x, mut y, mut a, mut b) = (0, 0, 0, 0);
                glfw::get_pos(self.win(), &mut x, &mut y);
                glfw::get_size(self.win(), &mut a, &mut b);
                self.saved.set(arr![x, y, a, b]);
                let m = glfw::monitor();
                let v = &*glfw::video_mode(m);
                glfw::set_monitor(self.win(), m, 0, 0, v.w, v.h, v.rate);
            } else {
                let s = self.saved.get();
                glfw::set_monitor(self.win(), null_mut(), max(40, s[0]), max(40, s[1]), s[2], s[3], 0);
            }
        }
    }
    /// Size of the window when it does not fill the screen: at once, or when it leaves full screen. It never gets larger than the screen.
    pub fn size(&self, mut a: i32, mut b: i32) {
        if self.hidden.get() { return; }
        unsafe {
            let (mut x, mut y) = (40, 40);
            if let Some(v) = glfw::video_mode(glfw::monitor()).as_ref() {
                (a, b) = (min(a, v.w), min(b, v.h));
                (x, y) = (max(0, (v.w - a) / 2), max(30, (v.h - b) / 2));
            }
            if self.full.get() {
                self.saved.set(arr![x, y, a, b]);
                return;
            }
            glfw::restore(self.win());
            glfw::set_size(self.win(), a, b);
            glfw::set_pos(self.win(), x, y);
        }
    }
    pub fn vsync(&self, on: bool) { Gl::vsync(on); }
    pub fn poll(&self) {
        self.hit.fill(false);
        self.mhit.fill(false);
        self.mup.fill(false);
        self.dx.set(0.);
        self.dy.set(0.);
        self.wheel.set(0.);
        self.typed.set_len(0);
        unsafe { glfw::poll() };
        crate::engine::core::jobs::Jobs::tidy();
    }
    /// Answers Windows for a moment while something else goes on.
    pub fn wait(seconds: f64) { unsafe { glfw::wait(seconds) } }
    pub fn swap(&self) { Gl::swap(); }
    pub fn closing(&self) -> bool { unsafe { glfw::closing(self.win()) != 0 } }
    pub fn close(&self) { unsafe { glfw::set_closing(self.win(), 1) } }
    pub fn capture(&self, on: bool) {
        if on == self.captured.get() { return; }
        self.captured.set(on);
        if self.hidden.get() { return; }
        unsafe {
            glfw::input_mode(self.win(), 0x33001, if on { 0x34003 } else { 0x34001 });
            if on && glfw::raw_motion() != 0 { glfw::input_mode(self.win(), 0x33005, 1); }
            self.lx.set(f64::NAN);
            if !on { glfw::set_cursor(self.win(), self.w.get() as f64 / 2., self.h.get() as f64 / 2.); }
        }
    }
    pub fn key(&self, k: i32) -> bool { self.down[k] }
    pub fn pressed(&self, k: i32) -> bool { self.hit[k] }
    pub fn mouse(&self, b: i32) -> bool { self.mdown[b] }
    pub fn clicked(&self, b: i32) -> bool { self.mhit[b] }
    pub fn released(&self, b: i32) -> bool { self.mup[b] }
    pub fn holds(&self, c: i32) -> bool {
        c >= 0 && (if c < Window::MOUSE { self.down[c] } else { c < Window::WHEEL && self.mdown[c - Window::MOUSE] })
    }
    pub fn hits(&self, c: i32) -> bool {
        c >= 0 && (if c < Window::MOUSE { self.hit[c] } else if c < Window::WHEEL { self.mhit[c - Window::MOUSE] } else if c == Window::WHEEL { self.wheel.get() > 0. } else { self.wheel.get() < 0. })
    }
    /// What was pressed in this frame, or -1.
    pub fn any(&self) -> i32 {
        for c in 0..Window::CODES {
            if self.hits(c) { return c; }
        }
        -1
    }
    /// Feeds input from a script, used by automated play tests.
    pub fn fake(&self, key: i32, on: bool) {
        if on && !self.down[key] { self.hit.set(key, true); }
        self.down.set(key, on);
    }
    pub fn fake_mouse(&self, b: i32, on: bool) {
        if on && !self.mdown[b] { self.mhit.set(b, true); }
        if !on && self.mdown[b] { self.mup.set(b, true); }
        self.mdown.set(b, on);
    }
    pub fn fake_move(&self, x: f64, y: f64) {
        self.dx.add(x);
        self.dy.add(y);
    }
    pub fn fake_cursor(&self, x: f64, y: f64) {
        self.mx.set(x);
        self.my.set(y);
    }
    pub fn fake_wheel(&self, v: f64) { self.wheel.add(v); }
    pub fn fake_type(&self, s: &Str) { self.typed.append(s); }
    pub fn destroy(&self) {
        HERE.store(null_mut(), SeqCst);
        Gl::stop();
        unsafe {
            glfw::destroy(self.win());
            glfw::terminate();
        }
    }
}

/// The only window, for what GLFW reports.
static HERE: AtomicPtr<Window> = AtomicPtr::new(null_mut());
fn with(f: impl FnOnce(&Window)) {
    if let Some(w) = unsafe { HERE.load(SeqCst).as_ref() } { f(w) }
}
extern "C" fn on_error(code: i32, text: *const std::ffi::c_char) {
    Log::error(&cat!("window system 0x", say!(s!("%x"), code), " ", &*unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy()), &Ex::NULL);
}
extern "C" fn on_key(_: glfw::Win, k: i32, _: i32, a: i32, _: i32) {
    if !(0..400).contains(&k) { return; }
    with(|w| match a {
        1 => { w.down.set(k, true); w.hit.set(k, true); }
        0 => w.down.set(k, false),
        _ => if k == keyc::GLFW_KEY_BACKSPACE { w.hit.set(k, true) },
    })
}
extern "C" fn on_button(_: glfw::Win, b: i32, a: i32, _: i32) {
    if b >= 8 { return; }
    with(|w| if a == 1 { w.mdown.set(b, true); w.mhit.set(b, true); } else { w.mdown.set(b, false); w.mup.set(b, true); })
}
extern "C" fn on_cursor(_: glfw::Win, x: f64, y: f64) {
    with(|w| {
        if !w.lx.get().is_nan() {
            w.dx.add(x - w.lx.get());
            w.dy.add(y - w.ly.get());
        }
        w.lx.set(x);
        w.ly.set(y);
        w.mx.set(x);
        w.my.set(y);
    })
}
extern "C" fn on_scroll(_: glfw::Win, _: f64, y: f64) { with(|w| { w.wheel.add(y); }) }
extern "C" fn on_char(_: glfw::Win, c: u32) { with(|w| if c >= 32 && c < 0xffff { w.typed.append(c as u16); }) }
extern "C" fn on_size(_: glfw::Win, a: i32, b: i32) { with(|w| if a > 0 && b > 0 { w.w.set(a); w.h.set(b); }) }
extern "C" fn on_focus(_: glfw::Win, f: i32) {
    with(|w| {
        w.focused.set(f != 0);
        if f == 0 {
            w.down.fill(false);
            w.mdown.fill(false);
        }
    })
}
