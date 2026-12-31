//! The small window that is there while the game loads and waits until the player wants to begin. It has a thread of its own and needs neither the graphics
//! card nor the game's files, so that it answers even while a cold driver makes everybody wait.
use crate::hp::installer::Installer;
use crate::hp::updates::{Found, Package, Updates};
use crate::prelude::*;
use crate::web::wide;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const WIDE: i32 = 512;
pub const HIGH: i32 = 214;
const PLAY: usize = 1; // what Enter presses
const UPDATE: usize = 10;
/// Where the two buttons are: x, y, width, height.
const PLACES: [(usize, [i32; 4]); 2] = [(PLAY, [30, 116, 219, 45]), (UPDATE, [263, 116, 219, 45])];

/// What the window shows.
#[derive(Clone)]
pub struct View {
    pub stage: String,
    pub progress: i32,
    pub seconds: u64,
    pub long: bool,
    /// Under the buttons, once they are there.
    pub status: Option<String>,
}
/// How a button looks at the moment.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub hot: bool,
    pub pressed: bool,
    pub focus: bool,
    pub off: bool,
}

// ------------------------------------------------------------ Windows
type Hwnd = usize;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Default)]
struct Msg {
    w: Hwnd,
    m: u32,
    a: usize,
    b: isize,
    time: u32,
    at: Point,
    more: u32,
}
#[repr(C)]
struct Class {
    n: u32,
    style: u32,
    proc_: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
    more: i32,
    more_w: i32,
    module: usize,
    icon: usize,
    cursor: usize,
    brush: usize,
    menu: *const u16,
    name: *const u16,
    small: usize,
}
#[repr(C)]
struct Paint {
    dc: usize,
    erase: i32,
    r: Rect,
    restore: i32,
    update: i32,
    rest: [u8; 32],
}
#[repr(C)]
struct DrawItem {
    kind: u32,
    id: u32,
    item: u32,
    action: u32,
    state: u32,
    w: Hwnd,
    dc: usize,
    r: Rect,
    data: usize,
}
/// A picture of 32 bits, the first row on top.
#[repr(C)]
struct Head {
    n: u32,
    w: i32,
    h: i32,
    planes: u16,
    bits: u16,
    way: u32,
    size: u32,
    px: i32,
    py: i32,
    used: u32,
    needed: u32,
    colour: u32,
}
impl Head {
    fn of(w: i32, h: i32) -> Head { Head { n: 40, w, h: -h, planes: 1, bits: 32, way: 0, size: 0, px: 0, py: 0, used: 0, needed: 0, colour: 0 } }
}
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, above: Hwnd, id: usize, module: usize, p: usize) -> Hwnd;
    fn DestroyWindow(w: Hwnd) -> i32;
    fn DefWindowProcW(w: Hwnd, m: u32, a: usize, b: isize) -> isize;
    fn GetMessageW(m: *mut Msg, w: Hwnd, from: u32, to: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn IsDialogMessageW(w: Hwnd, m: *const Msg) -> i32;
    fn PostMessageW(w: Hwnd, m: u32, a: usize, b: isize) -> i32;
    fn SendMessageW(w: Hwnd, m: u32, a: usize, b: isize) -> isize;
    fn PostQuitMessage(r: i32);
    fn SetTimer(w: Hwnd, id: usize, ms: u32, f: usize) -> usize;
    fn InvalidateRect(w: Hwnd, r: *const Rect, erase: i32) -> i32;
    fn BeginPaint(w: Hwnd, p: *mut Paint) -> usize;
    fn EndPaint(w: Hwnd, p: *const Paint) -> i32;
    fn GetClientRect(w: Hwnd, r: *mut Rect) -> i32;
    fn SetWindowPos(w: Hwnd, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn SetWindowTextW(w: Hwnd, s: *const u16) -> i32;
    fn EnableWindow(w: Hwnd, on: i32) -> i32;
    fn ShowWindow(w: Hwnd, how: i32) -> i32;
    fn SetForegroundWindow(w: Hwnd) -> i32;
    fn SetFocus(w: Hwnd) -> Hwnd;
    fn GetDlgItem(w: Hwnd, id: i32) -> Hwnd;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn WindowFromPoint(p: Point) -> Hwnd;
    fn LoadCursorW(module: usize, id: usize) -> usize;
    fn SetCursor(c: usize) -> usize;
    fn AdjustWindowRectExForDpi(r: *mut Rect, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
    fn GetDpiForWindow(w: Hwnd) -> u32;
    fn GetDpiForSystem() -> u32;
    fn SetThreadDpiAwarenessContext(c: isize) -> isize;
    fn SystemParametersInfoW(what: u32, a: u32, p: *mut Rect, save: u32) -> i32;
    fn CreateIconFromResourceEx(b: *const u8, n: u32, icon: i32, version: u32, w: i32, h: i32, flags: u32) -> usize;
    fn MessageBoxW(w: Hwnd, text: *const u16, title: *const u16, kind: u32) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: usize) -> usize;
    fn DeleteDC(dc: usize) -> i32;
    fn CreateDIBSection(dc: usize, h: *const Head, usage: u32, bits: *mut *mut u32, section: usize, from: u32) -> usize;
    fn SelectObject(dc: usize, o: usize) -> usize;
    fn DeleteObject(o: usize) -> i32;
    fn CreateFontW(h: i32, w: i32, turn: i32, lean: i32, weight: i32, italic: u32, under: u32, strike: u32, set: u32, out: u32, clip: u32, quality: u32, pitch: u32, name: *const u16) -> usize;
    fn SetBkMode(dc: usize, mode: i32) -> i32;
    fn SetTextColor(dc: usize, c: u32) -> u32;
    fn SetTextAlign(dc: usize, a: u32) -> u32;
    fn TextOutW(dc: usize, x: i32, y: i32, s: *const u16, n: i32) -> i32;
    fn GdiFlush() -> i32;
    fn SetDIBitsToDevice(dc: usize, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, first: u32, lines: u32, bits: *const u32, head: *const Head, usage: u32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(w: Hwnd, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
}

// ------------------------------------------------------------ how it looks
/// A picture as large as the window, as 0xAARRGGBB.
pub struct Sheet {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}
enum Side {
    Left,
    Middle,
    Right,
}
struct Words<'a> {
    text: &'a str,
    font: &'a str,
    size: f64,
    bold: bool,
    colour: u32,
    /// Where the line begins, is centred or ends, and where it stands.
    x: f64,
    y: f64,
    side: Side,
}
fn ink(c: u32) -> Ink { Ink::Flat((0xff00_0000 | c) as i32) }
fn many(p: &[(f64, f64)]) -> Contour {
    let c = Contour::new();
    c.move_to(p[0].0, p[0].1);
    p[1..].iter().for_each(|p| c.line_to(p.0, p.1));
    c.close();
    c
}
/// Shapes first, then Windows writes the words on top.
fn finish(b: &Board_, scale: f64, words: &[Words]) -> Sheet {
    let mut px: Vec<u32> = b.p.slice().iter().map(|c| *c as u32).collect();
    unsafe {
        let dc = CreateCompatibleDC(0);
        let mut bits = std::ptr::null_mut();
        let map = CreateDIBSection(dc, &Head::of(b.w, b.h), 0, &mut bits, 0, 0);
        if map != 0 && !bits.is_null() {
            std::ptr::copy_nonoverlapping(px.as_ptr(), bits, px.len());
            let was = SelectObject(dc, map);
            SetBkMode(dc, 1);
            for t in words {
                const CLEAR_TYPE: u32 = 5;
                let font = CreateFontW(-(t.size * scale).round() as i32, 0, 0, 0, if t.bold { 700 } else { 400 }, 0, 0, 0, 1, 0, 0, CLEAR_TYPE, 0, wide(t.font).as_ptr());
                let old = SelectObject(dc, font);
                SetTextColor(dc, t.colour >> 16 & 255 | t.colour & 0xff00 | (t.colour & 255) << 16);
                const BASELINE: u32 = 24;
                SetTextAlign(dc, BASELINE | match t.side { Side::Left => 0, Side::Right => 2, Side::Middle => 6 });
                let s: Vec<u16> = t.text.encode_utf16().collect();
                TextOutW(dc, (t.x * scale).round() as i32, (t.y * scale).round() as i32, s.as_ptr(), s.len() as i32);
                SelectObject(dc, old);
                DeleteObject(font);
            }
            GdiFlush();
            std::ptr::copy_nonoverlapping(bits, px.as_mut_ptr(), px.len());
            SelectObject(dc, was);
            DeleteObject(map);
        }
        DeleteDC(dc);
    }
    px.iter_mut().for_each(|c| *c |= 0xff00_0000);
    Sheet { w: b.w, h: b.h, px }
}
use crate::canvas::Board as Board_;

/// Everything but the buttons.
pub fn picture(v: &View, scale: f64) -> Sheet {
    let (w, h) = (WIDE as f64, HIGH as f64);
    let b = Board_::new((w * scale).round() as i32, (h * scale).round() as i32);
    let g = b.canvas();
    g.scale(scale, scale);
    g.set_ink(&Ink::between(0., 0., &ink(0x183947), 0., h as f32, &ink(0x0b1622)));
    g.fill(&Contour::rect(0., 0., w, h));
    g.set_ink(&ink(0x20404a));
    g.fill(&many(&[(0., 107.), (80., 57.), (136., 103.), (190., 72.), (256., 25.), (362., 107.), (409., 65.), (512., 123.), (512., 214.), (0., 214.)]));
    g.set_ink(&ink(0x132933));
    g.fill(&many(&[(0., 75.), (108., 115.), (238., 89.), (319., 112.), (402., 78.), (512., 113.), (512., 214.), (0., 214.)]));
    g.set_ink(&ink(0xd3ac67));
    g.set_pen(&Pen::new(1., 2, 0));
    g.draw(&Contour::rect(7.5, 7.5, w - 15., h - 15.));
    let mut t = vec![Words { text: "Hollowpeak", font: "Times New Roman", size: 38., bold: true, colour: 0xffedc9, x: w / 2., y: 74., side: Side::Middle }];
    let words = |text, size, colour, x, y, side| Words { text, font: "Segoe UI", size, bold: false, colour, x, y, side };
    let seconds = format!("{} s", v.seconds);
    if let Some(s) = &v.status {
        t.push(words(s, 14., 0xc6dae0, w / 2., 187., Side::Middle));
        return finish(&b, scale, &t);
    }
    g.set_ink(&ink(0x365562));
    g.fill(&Contour::round(30., 143., w - 60., 6., 6., 6.));
    let bar = (w - 60.) * v.progress.clamp(0, 100) as f64 / 100.;
    g.set_ink(&ink(0x52d7c6));
    if bar >= 1. { g.fill(&Contour::round(30., 143., bar, 6., 6., 6.)); }
    g.set_ink(&ink(0xffcf79));
    g.fill(&Contour::ellipse(26. + bar, 142., 8., 8.));
    t.push(words(&v.stage, 16., 0xffedc9, 30., 127., Side::Left));
    t.push(words(&seconds, 16., 0xffedc9, w - 30., 127., Side::Right));
    t.push(words(if v.long { "Still loading. First launch can take longer on this PC." } else { "Preparing your journey" }, 13., 0xbad1d9, 30., 180., Side::Left));
    finish(&b, scale, &t)
}
/// One of the buttons, with what lies behind its round corners.
pub fn button(id: usize, title: &str, look: Look, behind: &Sheet, scale: f64) -> Sheet {
    let at = PLACES.iter().find(|p| p.0 == id).unwrap().1;
    let [x, y, w, h] = at.map(|v| (v as f64 * scale).round() as i32);
    let b = Board_::new(w, h);
    for j in 0..h.min(behind.h - y) {
        for i in 0..w.min(behind.w - x) { b.set_rgb(i, j, behind.px[((y + j) * behind.w + x + i) as usize] as i32); }
    }
    let g = b.canvas();
    g.scale(scale, scale);
    let (first, hot) = (id == PLAY, look.hot && !look.off);
    let (w, h) = (at[2] as f64 - 1., at[3] as f64 - 1.);
    let top = match (first, hot) { (true, true) => 0x309384, (true, false) => 0x237369, (false, true) => 0x375868, (false, false) => 0x244251 };
    g.set_ink(&if look.pressed { ink(0x102831) } else { Ink::between(0., 0., &ink(top), 0., h as f32, &ink(if first { 0x123f40 } else { 0x122735 })) });
    g.fill(&Contour::round(0., 0., w, h, 12., 12.));
    g.set_ink(&ink(if first { 0x63e5cb } else { 0xd3ac67 }));
    g.set_pen(&Pen::new(1., 2, 0));
    g.draw(&Contour::round(0.5, 0.5, w - 0.5, h - 0.5, 12., 12.));
    if look.focus { g.draw(&Contour::round(3.5, 3.5, w - 6.5, h - 6.5, 9., 9.)); }
    finish(&b, scale, &[Words { text: title, font: "Segoe UI", size: 15., bold: true, colour: if look.off { 0x8a9ba0 } else { 0xffedc9 }, x: (w + 1.) / 2., y: 28., side: Side::Middle }])
}

// ------------------------------------------------------------ the window
struct Now {
    stage: String,
    progress: i32,
    began: Instant,
    since: Instant,
    status: Option<String>,
    update: Option<Package>,
    /// Something is being asked for or put in place.
    busy: bool,
    play: bool,
    w: Hwnd,
    hot: Hwnd,
    scale: f64,
}
static NOW: Mutex<Option<Now>> = Mutex::new(None);
/// Never hold on to it while Windows is asked for something: that may come right back here.
fn now<R>(f: impl FnOnce(&mut Now) -> R) -> Option<R> {
    let mut n: MutexGuard<Option<Now>> = NOW.lock().unwrap_or_else(|e| e.into_inner());
    n.as_mut().map(f)
}
const READY: u32 = 0x8001;
const CLOSE: u32 = 0x8002;
const SAID: u32 = 0x8003;
const FOUND: u32 = 0x8004;

fn view() -> Option<(View, f64)> {
    now(|n| (View { stage: n.stage.clone(), progress: n.progress, seconds: n.began.elapsed().as_secs(), long: n.since.elapsed() > Duration::from_secs(12), status: n.status.clone() }, n.scale))
}
fn title(id: usize) -> &'static str { if id == PLAY { "PLAY GAME" } else if now(|n| n.update.is_some()) == Some(true) { "Update" } else { "Check for Update" } }
unsafe fn show(dc: usize, s: &Sheet) { unsafe { SetDIBitsToDevice(dc, 0, 0, s.w as u32, s.h as u32, 0, 0, 0, s.h as u32, s.px.as_ptr(), &Head::of(s.w, s.h), 0) }; }
/// Buttons go where they belong at this size.
unsafe fn place(w: Hwnd, scale: f64) {
    for (id, at) in PLACES {
        let b = unsafe { GetDlgItem(w, id as i32) };
        let [x, y, cx, cy] = at.map(|v| (v as f64 * scale).round() as i32);
        if b != 0 { unsafe { SetWindowPos(b, 0, x, y, cx, cy, 0x4 | 0x10) }; }
    }
}
unsafe fn refresh(w: Hwnd) {
    unsafe {
        InvalidateRect(w, std::ptr::null(), 0);
        for (id, _) in PLACES {
            let b = GetDlgItem(w, id as i32);
            if b != 0 { InvalidateRect(b, std::ptr::null(), 0); }
        }
    }
}
/// The player pressed the right button: asks GitHub, or puts the version in place that was found before.
unsafe fn ask(w: Hwnd) {
    let Some(release) = now(|n| {
        if n.busy || n.play { return None; }
        n.busy = true;
        n.status = Some(if n.update.is_none() { "Checking GitHub for updates…" } else { "Preparing update…" }.into());
        Some(n.update.clone())
    }).flatten() else { return };
    unsafe {
        EnableWindow(GetDlgItem(w, UPDATE as i32), 0);
        if release.is_some() { EnableWindow(GetDlgItem(w, PLAY as i32), 0); }
        refresh(w);
    }
    let _ = std::thread::Builder::new().name("updates".into()).spawn(move || {
        let r = match release { None => Updates::check(Updates::installed().as_str()), Some(p) => install(w, p) };
        now(|n| {
            n.status = Some(r.message);
            n.update = r.update;
            n.busy = false;
        });
        unsafe { PostMessageW(w, FOUND, 0, 0) };
    });
}
fn install(w: Hwnd, p: Package) -> Found {
    if !p.automatic() || !Installer::packaged(&Installer::home()) {
        browse(&p.page());
        return Found::new("Open the Windows ZIP on GitHub to update manually.", Some(p));
    }
    let r = Installer::start(&p, &|s| {
        now(|n| n.status = Some(s.into()));
        unsafe { PostMessageW(w, SAID, 0, 0) };
    });
    match r {
        Ok(()) => std::process::exit(0), // the copy waits until this program lets go of its files
        Err(e) => Log::info(&cat!("Update failed: ", Str::from(e.to_string()))),
    }
    Found::new("Update failed. Your current game is unchanged.", Some(p))
}
fn browse(page: &str) { unsafe { ShellExecuteW(0, wide("open").as_ptr(), wide(page).as_ptr(), std::ptr::null(), std::ptr::null(), 1) }; }

unsafe extern "system" fn told(w: Hwnd, m: u32, a: usize, b: isize) -> isize {
    unsafe {
        match m {
            0x0f => { // paint
                let mut p: Paint = std::mem::zeroed();
                let dc = BeginPaint(w, &mut p);
                if let Some((v, scale)) = view() { show(dc, &picture(&v, scale)); }
                EndPaint(w, &p);
            }
            0x14 => return 1, // nothing to wipe
            0x2b => { // a button
                let d = &*(b as *const DrawItem);
                if let Some((v, scale)) = view() {
                    let look = Look { hot: now(|n| n.hot == d.w) == Some(true), pressed: d.state & 1 != 0, off: d.state & 4 != 0, focus: d.state & 16 != 0 };
                    show(d.dc, &button(d.id as usize, title(d.id as usize), look, &picture(&v, scale), scale));
                }
                return 1;
            }
            0x113 => { // timer
                let mut p = Point::default();
                GetCursorPos(&mut p);
                let on = WindowFromPoint(p);
                if let Some((was, is, loading)) = now(|n| {
                    let was = n.hot;
                    n.hot = if n.status.is_some() && PLACES.iter().any(|q| GetDlgItem(w, q.0 as i32) == on) { on } else { 0 };
                    (was, n.hot, n.status.is_none())
                }) {
                    if was != is { for q in [was, is] { if q != 0 { InvalidateRect(q, std::ptr::null(), 0); } } }
                    if loading { InvalidateRect(w, std::ptr::null(), 0); }
                }
            }
            0x20 if a != w => { // over a button
                SetCursor(LoadCursorW(0, 32649));
                return 1;
            }
            0x111 if a >> 16 == 0 => match a & 0xffff {
                PLAY => { now(|n| if n.status.is_some() && !(n.busy && n.update.is_some()) { n.play = true }); }
                UPDATE => ask(w),
                _ => {}
            },
            0x10 => {
                let s = now(|n| n.stage.clone()).unwrap_or_default();
                Log::info(&cat!("Startup cancelled during ", Str::from(s)));
                std::process::exit(0);
            }
            0x2e0 => { // another screen, another size
                let scale = (a & 0xffff) as f64 / 96.;
                now(|n| n.scale = scale);
                let r = *(b as *const Rect);
                SetWindowPos(w, 0, r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0, 0x4 | 0x10);
                place(w, scale);
                refresh(w);
            }
            READY => {
                let scale = now(|n| {
                    n.status = Some(format!("Version {}", Updates::installed()));
                    n.scale
                }).unwrap_or(1.);
                for (id, _) in PLACES { CreateWindowExW(0, wide("BUTTON").as_ptr(), wide(title(id)).as_ptr(), 0x5001_000b, 0, 0, 1, 1, w, id, 0, 0); }
                place(w, scale);
                SetFocus(GetDlgItem(w, PLAY as i32));
                refresh(w);
            }
            SAID => refresh(w),
            FOUND => {
                let u = GetDlgItem(w, UPDATE as i32);
                SetWindowTextW(u, wide(title(UPDATE)).as_ptr());
                EnableWindow(u, 1);
                EnableWindow(GetDlgItem(w, PLAY as i32), 1);
                refresh(w);
            }
            CLOSE => { DestroyWindow(w); }
            2 => PostQuitMessage(0),
            _ => return DefWindowProcW(w, m, a, b),
        }
        0
    }
}
fn run(icon: Vec<u8>, up: std::sync::mpsc::Sender<bool>) {
    unsafe {
        SetThreadDpiAwarenessContext(-4);
        const STYLE: u32 = 0x00ca_0000 | 0x0200_0000; // a title, a menu, smaller; children are not painted over
        let (module, name) = (GetModuleHandleW(std::ptr::null()), wide("HollowpeakStart"));
        RegisterClassExW(&Class { n: size_of::<Class>() as u32, style: 0, proc_: told, more: 0, more_w: 0, module, icon: 0, cursor: LoadCursorW(0, 32512), brush: 0, menu: std::ptr::null(), name: name.as_ptr(), small: 0 });
        let dpi = GetDpiForSystem().max(96);
        let size = |dpi: u32| {
            let s = dpi as f64 / 96.;
            let mut r = Rect { x0: 0, y0: 0, x1: (WIDE as f64 * s).round() as i32, y1: (HIGH as f64 * s).round() as i32 };
            AdjustWindowRectExForDpi(&mut r, STYLE, 0, 0, dpi);
            (r.x1 - r.x0, r.y1 - r.y0)
        };
        let mut desk = Rect::default();
        SystemParametersInfoW(0x30, 0, &mut desk, 0);
        let (cx, cy) = size(dpi);
        let (x, y) = ((desk.x0 + desk.x1 - cx) / 2, (desk.y0 + desk.y1 - cy) / 2);
        let w = CreateWindowExW(0, name.as_ptr(), wide("Hollowpeak").as_ptr(), STYLE, x, y, cx, cy, 0, 0, module, 0);
        if w == 0 {
            let _ = up.send(false);
            return;
        }
        let real = GetDpiForWindow(w).max(96);
        now(|n| {
            n.w = w;
            n.scale = real as f64 / 96.;
        });
        if real != dpi {
            let (cx, cy) = size(real);
            SetWindowPos(w, 0, x, y, cx, cy, 0x4);
        }
        for (kind, px) in [(0, 16), (1, 32)] {
            let px = (px * real / 96) as i32;
            let i = CreateIconFromResourceEx(icon.as_ptr(), icon.len() as u32, 1, 0x0003_0000, px, px, 0);
            if i != 0 { SendMessageW(w, 0x80, kind, i as isize); }
        }
        SetTimer(w, 1, 80, 0);
        ShowWindow(w, 5);
        SetForegroundWindow(w);
        let _ = up.send(true);
        let mut m = Msg::default();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if IsDialogMessageW(w, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}

pub struct Board {
    /// Without a window nobody can press Play: then the game begins by itself.
    there: bool,
}
impl Board {
    pub fn open(icon: &Path) -> Arc<Board> {
        let t = Instant::now();
        *NOW.lock().unwrap_or_else(|e| e.into_inner()) = Some(Now { stage: "Opening Hollowpeak".into(), progress: 3, began: t, since: t, status: None, update: None, busy: false, play: false, w: 0, hot: 0, scale: 1. });
        let icon = std::fs::read(icon.real()).unwrap_or_default();
        let (up, is) = std::sync::mpsc::channel();
        let began = std::thread::Builder::new().name("start window".into()).spawn(move || run(icon, up)).is_ok();
        Arc::new(Board { there: began && is.recv().unwrap_or(false) })
    }
    fn post(&self, m: u32) {
        if let Some(w) = now(|n| n.w).filter(|w| *w != 0) { unsafe { PostMessageW(w, m, 0, 0) }; }
    }
    pub fn step(&self, percent: i32, text: &str) {
        now(|n| {
            n.stage = text.into();
            n.progress = percent;
            n.since = Instant::now();
        });
    }
    /// The game is there: shows the buttons.
    pub fn ready(&self) { self.post(READY) }
    pub fn wants_to_play(&self) -> bool { !self.there || now(|n| n.play).unwrap_or(true) }
    pub fn close(&self) { self.post(CLOSE) }
    /// For checks: presses a button and tells what the window says.
    pub fn press(&self, play: bool) {
        if let Some(w) = now(|n| n.w) { unsafe { PostMessageW(w, 0x111, if play { PLAY } else { UPDATE }, 0) }; }
    }
    pub fn says(&self) -> Option<(String, bool)> { now(|n| n.status.clone().map(|s| (s, n.busy))).flatten() }
}
/// A message the player has to close.
pub fn message(text: &Str) { unsafe { MessageBoxW(0, wide(text.as_str()).as_ptr(), wide("Hollowpeak").as_ptr(), 0x10) }; }
